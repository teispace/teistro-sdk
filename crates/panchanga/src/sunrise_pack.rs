//! The sunrises and sunsets of a list of places over a run of days, found
//! once and read back (`03-design/sunrise-packs.md`, SR-121): a day read
//! from a pack is the day computed, to the bit.
//!
//! What is held is the solar model's own answer, [`SolarModel::day_light`]
//! of a local mean day, so nothing a clock or a calendar decides is in it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

use teistro_calendar::FixedDay;
use teistro_calendar::solar::{DayArc, DayLight, SolarModel};
use teistro_core::coverage::Coverage;
use teistro_core::envelope::Hash;
use teistro_core::error::Error;
use teistro_core::quantity::{JulianDay, Place};
use teistro_core::settings::SunriseConvention;

use crate::packed::{HASH_BYTES, Reader, opened, push_series, push_varint, refused, sealed};

/// The first bytes of a pack, its format and version.
const MAGIC: [u8; 8] = *b"TSTRSP\x00\x01";

/// The largest pack read, in bytes: a country's places over decades.
const LARGEST_PACK: usize = 64 << 20;

/// The most days a pack runs over, a little past the six centuries an
/// engine's data commonly covers.
const MOST_DAYS: u32 = 250_000;

/// The most days a pack holds over all its places. A run without a sunrise
/// takes a few bytes however long it is, so the bytes alone do not bound the
/// work of reading a pack.
const MOST_PLACE_DAYS: u64 = 64 << 20;

/// What `DayLight::AlwaysUp` and `DayLight::NeverUp` are written as.
const ALWAYS_UP: u8 = 1;
const NEVER_UP: u8 = 2;

/// A place's coordinates, to the bit.
type Key = [u64; 3];

fn key_of(place: &Place) -> Key {
    [
        place.latitude.get().to_bits(),
        place.longitude.get().to_bits(),
        place.altitude.get().to_bits(),
    ]
}

/// One place's days: its bytes, read into lights when it is first asked for.
#[derive(Debug)]
struct Entry {
    key: Key,
    bytes: Vec<u8>,
    lights: OnceLock<Vec<DayLight>>,
}

/// Sunrises and sunsets of a list of places over a run of days.
///
/// ```
/// # use teistro_astro::delta_t::DeltaTModel;
/// # use teistro_astro::precession::PrecessionModel;
/// # use teistro_calendar::solar::drik::DrikSun;
/// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
/// # use teistro_core::catalogue::{Ayanamsha, Calendar};
/// # use teistro_core::interval::Interval;
/// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
/// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
/// # use teistro_core::time::UtcOffset;
/// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
/// # use teistro_port_ephemeris::TestProvider;
/// #
/// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
/// # // elements that need no engine. A real provider reads the real sky.
/// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
/// # let provider = TestProvider;
/// # let resolved = Profile::shipped(DEFAULT_PROFILE)
/// #     .ok_or("a shipped profile")?
/// #     .resolve(&SettingsPatch::default())
/// #     .map_err(|d| format!("{d:?}"))?;
/// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
/// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
/// # let clock = UtcOffset::literal(5, 45, 0);
/// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
/// // January 2026, as local mean days.
/// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
/// let pack = almanac.sunrise_pack(&[kathmandu], first, last)?;
/// // Written once, and read wherever the same sky is asked about.
/// assert_eq!(SunrisePack::from_bytes(&pack.to_bytes())?, pack);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct SunrisePack {
    sky: Hash,
    provider_defines: bool,
    first: FixedDay,
    days: u32,
    /// In the order of their keys.
    places: Vec<Entry>,
    hash: Hash,
}

/// Two packs are one when they are written alike.
impl PartialEq for SunrisePack {
    fn eq(&self, other: &SunrisePack) -> bool {
        self.hash == other.hash
    }
}

fn held_to_its_size(places: u64, days: u32) -> Result<(), Error> {
    if places.saturating_mul(u64::from(days)) <= MOST_PLACE_DAYS {
        return Ok(());
    }
    Err(Error::limit(format!(
        "a sunrise pack of {places} places over {days} days is past the {MOST_PLACE_DAYS} this SDK reads"
    ))
    .with_field("places"))
}

/// A place's lights as written: the runs of days without a sunrise, then the
/// sunrises and the sunsets of the others.
fn written(lights: &[DayLight]) -> Vec<u8> {
    let mut runs: Vec<(u64, u64, u8)> = Vec::new();
    let (mut rises, mut sets) = (Vec::new(), Vec::new());
    let mut since = 0_u64;
    let mut open = None;
    for light in lights {
        let kind = match light {
            DayLight::Arc(arc) => {
                rises.push(arc.sunrise.get());
                sets.push(arc.sunset.get());
                open = None;
                since += 1;
                continue;
            }
            DayLight::AlwaysUp => ALWAYS_UP,
            DayLight::NeverUp => NEVER_UP,
        };
        match runs.last_mut() {
            Some((_, length, _)) if open == Some(kind) => *length += 1,
            _ => runs.push((since, 1, kind)),
        }
        open = Some(kind);
        since = 0;
    }
    let mut out = Vec::new();
    push_varint(&mut out, runs.len() as u64);
    for (skipped, length, kind) in runs {
        push_varint(&mut out, skipped);
        push_varint(&mut out, length);
        out.push(kind);
    }
    push_series(&mut out, &rises);
    push_series(&mut out, &sets);
    out
}

/// The lights [`written`] wrote, for a run of `days`.
fn read(bytes: &[u8], days: u32) -> Result<Vec<DayLight>, Error> {
    const FIELD: &str = "places";
    let past = || {
        refused(
            "a place's days without a sunrise run past the pack's",
            FIELD,
        )
    };
    let days = days as usize;
    let mut reader = Reader::over(bytes);
    let count = usize::try_from(reader.varint(FIELD)?).map_err(|_| past())?;
    // The days with a sunrise are filled in after, from the two series.
    let mut lights: Vec<Option<DayLight>> = Vec::new();
    for _ in 0..count {
        let skipped = usize::try_from(reader.varint(FIELD)?).map_err(|_| past())?;
        let length = usize::try_from(reader.varint(FIELD)?).map_err(|_| past())?;
        let [kind] = reader.array::<1>(FIELD)?;
        let light = match kind {
            ALWAYS_UP => DayLight::AlwaysUp,
            NEVER_UP => DayLight::NeverUp,
            _ => return Err(refused(format!("no day is of kind {kind}"), FIELD)),
        };
        // An empty run would let a few bytes ask for any amount of work.
        let end = lights
            .len()
            .checked_add(skipped)
            .and_then(|start| start.checked_add(length))
            .filter(|end| length > 0 && *end <= days)
            .ok_or_else(past)?;
        lights.resize(end - length, None);
        lights.resize(end, Some(light));
    }
    lights.resize(days, None);
    let arcs = lights.iter().filter(|light| light.is_none()).count();
    let rises = reader.series(arcs, FIELD)?;
    let sets = reader.series(arcs, FIELD)?;
    reader.finished()?;
    let mut found = rises.into_iter().zip(sets);
    lights
        .into_iter()
        .map(|light| {
            if let Some(light) = light {
                return Ok(light);
            }
            let (rise, set) = found
                .next()
                .filter(|(rise, set)| rise.is_finite() && set.is_finite())
                .ok_or_else(|| refused("a place's sunrise is no instant", FIELD))?;
            Ok(DayLight::Arc(DayArc {
                sunrise: JulianDay::literal(rise),
                sunset: JulianDay::literal(set),
            }))
        })
        .collect()
}

impl SunrisePack {
    /// A pack of what a model answers for each place from `first` to `last`,
    /// both included, as local mean days (the days
    /// [`SolarModel::day_light`] is asked for).
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::interval::Interval;
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
    /// # // elements that need no engine. A real provider reads the real sky.
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
    /// let pack = SunrisePack::found(almanac.sunrise_sky(), &model, &[kathmandu], first, last)?;
    /// assert_eq!(pack, almanac.sunrise_pack(&[kathmandu], first, last)?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on `places` for none, and on `run` for a run that ends
    /// before it begins; `LIMIT` on `run` past 250,000 days, and on `places`
    /// for more places than a pack of that run holds; otherwise the
    /// model's, for a day its data does not cover.
    pub fn found(
        sky: Hash,
        model: &dyn SolarModel,
        places: &[Place],
        first: FixedDay,
        last: FixedDay,
    ) -> Result<SunrisePack, Error> {
        if places.is_empty() {
            return Err(refused("a sunrise pack of no places", "places"));
        }
        let days = first
            .days_until(last)
            .checked_add(1)
            .filter(|days| *days > 0)
            .ok_or_else(|| refused("a pack's run ends before it begins", "run"))?;
        let days = u32::try_from(days)
            .ok()
            .filter(|days| *days <= MOST_DAYS)
            .ok_or_else(|| {
                Error::limit(format!("a sunrise pack runs over at most {MOST_DAYS} days"))
                    .with_field("run")
            })?;
        held_to_its_size(places.len() as u64, days)?;
        let asked: Vec<FixedDay> = (0..i64::from(days))
            .map(|day| first.plus_days(day))
            .collect();
        let mut entries = Vec::with_capacity(places.len());
        for place in places {
            let lights = model
                .day_lights(&asked, place)
                .into_iter()
                .collect::<Result<Vec<_>, _>>()?;
            let bytes = written(&lights);
            // Read back, so a pack this SDK would refuse is never made.
            read(&bytes, days)?;
            entries.push(Entry {
                key: key_of(place),
                bytes,
                lights: OnceLock::new(),
            });
        }
        // A place listed twice is held once.
        entries.sort_by_key(|entry| entry.key);
        entries.dedup_by_key(|entry| entry.key);
        let mut pack = SunrisePack {
            sky,
            // Read after the days are found: a provider that refuses the
            // convention is known only once it has been asked.
            provider_defines: model.defines_sunrise(),
            first,
            days,
            places: entries,
            hash: Hash::of(&[]),
        };
        let body = pack.body();
        // Never written past what is read.
        if body.len() + HASH_BYTES > LARGEST_PACK {
            return Err(Error::limit(format!(
                "a sunrise pack of {} bytes is past the {LARGEST_PACK} this SDK reads",
                body.len() + HASH_BYTES
            ))
            .with_field("places"));
        }
        pack.hash = Hash::of(&body);
        Ok(pack)
    }

    /// Everything a pack writes but its closing hash.
    fn body(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend_from_slice(self.sky.bytes());
        out.push(u8::from(self.provider_defines));
        out.extend_from_slice(&self.first.get().to_le_bytes());
        out.extend_from_slice(&self.days.to_le_bytes());
        push_varint(&mut out, self.places.len() as u64);
        for entry in &self.places {
            for part in entry.key {
                out.extend_from_slice(&part.to_le_bytes());
            }
            push_varint(&mut out, entry.bytes.len() as u64);
            out.extend_from_slice(&entry.bytes);
        }
        out
    }

    /// The pack's bytes, which [`SunrisePack::from_bytes`] reads.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::interval::Interval;
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
    /// # // elements that need no engine. A real provider reads the real sky.
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// // January 2026, as local mean days.
    /// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
    /// let pack = almanac.sunrise_pack(&[kathmandu], first, last)?;
    /// assert!(pack.to_bytes().starts_with(b"TSTRSP"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        sealed(self.body())
    }

    /// A pack from its bytes and the publisher's detached Ed25519 signature
    /// over them, as [`crate::ChangePack::from_signed`] reads a change pack.
    ///
    /// ```
    /// use teistro_panchanga::SunrisePack;
    ///
    /// // A key whose y-coordinate, 2, has no curve point is refused before
    /// // any signature is checked.
    /// let mut key = [0_u8; 32];
    /// key[0] = 2;
    /// let refused = SunrisePack::from_signed(b"", &[0; 64], &key).unwrap_err();
    /// assert_eq!(refused.field(), Some("key"));
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on `key` and `signature`, as
    /// [`teistro_core::signed::verify`]; otherwise as
    /// [`SunrisePack::from_bytes`].
    #[cfg(feature = "signed-packs")]
    pub fn from_signed(pack: &[u8], signature: &[u8], key: &[u8]) -> Result<SunrisePack, Error> {
        teistro_core::signed::verify(pack, signature, key)?;
        SunrisePack::from_bytes(pack)
    }

    /// A pack from its bytes, unsigned: for a caller whose own transport has
    /// checked who wrote them. Every place is read once here and not kept,
    /// so a bad one refuses the pack and never a later answer.
    ///
    /// ```
    /// use teistro_panchanga::SunrisePack;
    ///
    /// let refused = SunrisePack::from_bytes(b"{}").unwrap_err();
    /// assert_eq!(refused.field(), Some("format"));
    /// ```
    ///
    /// # Errors
    ///
    /// `LIMIT` on `pack` past 64 MiB, and on `places` past what a pack
    /// holds; `INVALID_ARG` on `format` for a format
    /// this SDK does not read, on `hash` for bytes that are not the ones
    /// written, on `run` for a run that is not one, and on `places` for a
    /// place that is not one or is out of its order.
    pub fn from_bytes(bytes: &[u8]) -> Result<SunrisePack, Error> {
        let (mut reader, hash) = opened(bytes, MAGIC, LARGEST_PACK, "sunrise pack")?;
        let sky = Hash::from_bytes(reader.array("sky")?);
        let provider_defines = match reader.array::<1>("format")? {
            [0] => false,
            [1] => true,
            _ => return Err(refused("the pack's flag is neither of its two", "format")),
        };
        let first = i64::from_le_bytes(reader.array("run")?);
        let days = u32::from_le_bytes(reader.array("run")?);
        // Far inside what a day number counts, so no day of the run overflows.
        if !(1..=MOST_DAYS).contains(&days) || first.unsigned_abs() > 1 << 40 {
            return Err(refused("the pack's run is no run of days", "run"));
        }
        let count = reader.varint("places")?;
        held_to_its_size(count, days)?;
        let mut places: Vec<Entry> = Vec::new();
        for _ in 0..count {
            let mut key: Key = [0; 3];
            for part in &mut key {
                *part = u64::from_le_bytes(reader.array("places")?);
            }
            if places.last().is_some_and(|before| before.key >= key) {
                return Err(refused("the pack's places are out of order", "places"));
            }
            let length = usize::try_from(reader.varint("places")?)
                .map_err(|_| refused("a place runs past the pack", "places"))?;
            let bytes = reader.take(length, "places")?.to_vec();
            read(&bytes, days)?;
            places.push(Entry {
                key,
                bytes,
                lights: OnceLock::new(),
            });
        }
        reader.finished()?;
        Ok(SunrisePack {
            sky,
            provider_defines,
            first: FixedDay::new(first),
            days,
            places,
            hash,
        })
    }

    /// The light of a day at a place, where the pack holds both. The place
    /// is met to the bit: the nearest one's sunrise is another place's.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::interval::Interval;
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
    /// # // elements that need no engine. A real provider reads the real sky.
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// // January 2026, as local mean days.
    /// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
    /// let pack = almanac.sunrise_pack(&[kathmandu], first, last)?;
    /// use teistro_calendar::solar::SolarModel;
    ///
    /// assert_eq!(pack.light(last, &kathmandu), Some(model.day_light(last, &kathmandu)?));
    /// assert_eq!(pack.light(last.plus_days(1), &kathmandu), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn light(&self, day: FixedDay, place: &Place) -> Option<DayLight> {
        let index = usize::try_from(self.first.days_until(day)).ok()?;
        if index >= self.days as usize {
            return None;
        }
        let key = key_of(place);
        let at = self
            .places
            .binary_search_by_key(&key, |entry| entry.key)
            .ok()?;
        let entry = self.places.get(at)?;
        entry
            .lights
            // Read once already, by the reader or by the writer, so there is
            // nothing here to refuse; were there, the day would be computed.
            .get_or_init(|| read(&entry.bytes, self.days).unwrap_or_default())
            .get(index)
            .copied()
    }

    /// The first and the last local mean day it answers for.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::interval::Interval;
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
    /// # // elements that need no engine. A real provider reads the real sky.
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// // January 2026, as local mean days.
    /// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
    /// let pack = almanac.sunrise_pack(&[kathmandu], first, last)?;
    /// assert_eq!(pack.run(), (first, last));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn run(&self) -> (FixedDay, FixedDay) {
        (self.first, self.first.plus_days(i64::from(self.days) - 1))
    }

    /// How many places it holds.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::interval::Interval;
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
    /// # // elements that need no engine. A real provider reads the real sky.
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// // January 2026, as local mean days.
    /// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
    /// let pack = almanac.sunrise_pack(&[kathmandu], first, last)?;
    /// assert_eq!(pack.places(), 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn places(&self) -> usize {
        self.places.len()
    }

    /// The sky it was found in: the hash of all that shapes a sunrise.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::interval::Interval;
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
    /// # // elements that need no engine. A real provider reads the real sky.
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// // January 2026, as local mean days.
    /// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
    /// let pack = almanac.sunrise_pack(&[kathmandu], first, last)?;
    /// assert_eq!(pack.sky(), almanac.sunrise_sky());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn sky(&self) -> Hash {
        self.sky
    }

    /// The hash its bytes close with.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::interval::Interval;
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
    /// # // elements that need no engine. A real provider reads the real sky.
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// // January 2026, as local mean days.
    /// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
    /// let pack = almanac.sunrise_pack(&[kathmandu], first, last)?;
    /// assert!(pack.to_bytes().ends_with(pack.hash().bytes()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn hash(&self) -> Hash {
        self.hash
    }
}

/// A solar model whose days are read from a pack where it holds them, and
/// computed otherwise. The pack is taken to be of the model's own sky, which
/// [`crate::Almanac::sunrise_sky`] and [`SunrisePack::sky`] tell once for a
/// context rather than here for every day.
///
/// ```
/// # use teistro_astro::delta_t::DeltaTModel;
/// # use teistro_astro::precession::PrecessionModel;
/// # use teistro_calendar::solar::drik::DrikSun;
/// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
/// # use teistro_core::catalogue::{Ayanamsha, Calendar};
/// # use teistro_core::interval::Interval;
/// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
/// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
/// # use teistro_core::time::UtcOffset;
/// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
/// # use teistro_port_ephemeris::TestProvider;
/// #
/// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
/// # // elements that need no engine. A real provider reads the real sky.
/// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
/// # let provider = TestProvider;
/// # let resolved = Profile::shipped(DEFAULT_PROFILE)
/// #     .ok_or("a shipped profile")?
/// #     .resolve(&SettingsPatch::default())
/// #     .map_err(|d| format!("{d:?}"))?;
/// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
/// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
/// # let clock = UtcOffset::literal(5, 45, 0);
/// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
/// // January 2026, as local mean days.
/// let (first, last) = (FixedDay::new(739_617), FixedDay::new(739_647));
/// let pack = almanac.sunrise_pack(&[kathmandu], first, last)?;
/// use std::sync::Arc;
/// use teistro_calendar::solar::SolarModel;
///
/// let computed = model.day_light(first, &kathmandu)?;
/// let sun = PackedSun::new(model, Some(Arc::new(pack)));
/// assert_eq!(sun.day_light(first, &kathmandu)?, computed);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct PackedSun<M> {
    model: M,
    pack: Option<Arc<SunrisePack>>,
    /// Whether a day has been read from the pack, whose word on who defined
    /// the sunrise then stands for the model's, which was not asked.
    read: AtomicBool,
}

impl<M: SolarModel> PackedSun<M> {
    /// A model over a pack, or over none.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, FixedDay, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::interval::Interval;
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::{Almanac, ChangePack, PackedSun, SunrisePack};
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # // Kathmandu on the Nepal clock, over the analytic test provider: fixed
    /// # // elements that need no engine. A real provider reads the real sky.
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// use teistro_calendar::solar::SolarModel;
    ///
    /// // Over no pack, it is the model.
    /// let described = model.describe();
    /// assert_eq!(PackedSun::new(model, None).describe(), described);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub const fn new(model: M, pack: Option<Arc<SunrisePack>>) -> PackedSun<M> {
        PackedSun {
            model,
            pack,
            read: AtomicBool::new(false),
        }
    }

    fn held(&self, day: FixedDay, place: &Place) -> Option<DayLight> {
        let light = self.pack.as_ref()?.light(day, place)?;
        self.read.store(true, Ordering::Relaxed);
        Some(light)
    }
}

impl<M: SolarModel> SolarModel for PackedSun<M> {
    fn sidereal_sun_deg(&self, jd_ut: f64) -> Result<f64, Error> {
        self.model.sidereal_sun_deg(jd_ut)
    }

    fn day_light(&self, day: FixedDay, place: &Place) -> Result<DayLight, Error> {
        match self.held(day, place) {
            Some(light) => Ok(light),
            None => self.model.day_light(day, place),
        }
    }

    /// The days the pack lacks are asked together, so a range past its end
    /// keeps the model's own way of sharing a search.
    fn day_lights(&self, days: &[FixedDay], place: &Place) -> Vec<Result<DayLight, Error>> {
        let held: Vec<Option<DayLight>> = days.iter().map(|day| self.held(*day, place)).collect();
        let missing: Vec<FixedDay> = days
            .iter()
            .zip(&held)
            .filter(|(_, light)| light.is_none())
            .map(|(day, _)| *day)
            .collect();
        let mut computed = if missing.is_empty() {
            Vec::new()
        } else {
            self.model.day_lights(&missing, place)
        }
        .into_iter();
        held.into_iter()
            .map(|light| match light {
                Some(light) => Ok(light),
                None => computed.next().unwrap_or_else(|| {
                    Err(Error::internal(
                        "a model answered fewer days than it was asked",
                    ))
                }),
            })
            .collect()
    }

    fn describe(&self) -> String {
        self.model.describe()
    }

    fn convention(&self) -> SunriseConvention {
        self.model.convention()
    }

    fn defines_sunrise(&self) -> bool {
        match &self.pack {
            Some(pack) if self.read.load(Ordering::Relaxed) => pack.provider_defines,
            _ => self.model.defines_sunrise(),
        }
    }

    fn coverage(&self) -> Coverage {
        self.model.coverage()
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
#[allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "a test fails by panicking"
)]
mod tests {
    use teistro_core::quantity::{Altitude, Latitude, Longitude};
    use teistro_core::settings::Sunrise;

    use super::*;

    const FIRST: FixedDay = FixedDay::new(739_617);

    /// A year with a polar night, then a polar day, north of 60 degrees.
    struct Toy;

    impl SolarModel for Toy {
        fn sidereal_sun_deg(&self, _jd_ut: f64) -> Result<f64, Error> {
            Ok(0.0)
        }

        fn day_light(&self, day: FixedDay, place: &Place) -> Result<DayLight, Error> {
            let n = FIRST.days_until(day);
            if place.latitude.get() > 60.0 {
                match n {
                    0..5 => return Ok(DayLight::NeverUp),
                    5..9 | 20..22 => return Ok(DayLight::AlwaysUp),
                    _ => {}
                }
            }
            #[expect(clippy::cast_precision_loss, reason = "a small day number")]
            let noon = 2_461_042.0 + n as f64 - place.longitude.get() / 360.0;
            let half = 0.25 + (noon * 0.0172).sin() * 0.03;
            Ok(DayLight::Arc(DayArc {
                sunrise: JulianDay::literal(noon - half),
                sunset: JulianDay::literal(noon + half),
            }))
        }

        fn describe(&self) -> String {
            "toy".to_owned()
        }

        fn convention(&self) -> SunriseConvention {
            Sunrise::UpperLimbRefraction.into()
        }
    }

    fn place(latitude: f64, longitude: f64) -> Place {
        Place::new(
            Latitude::literal(latitude),
            Longitude::literal(longitude),
            Altitude::literal(10.0),
        )
    }

    fn pack() -> SunrisePack {
        // Out of order, and one twice.
        let places = [place(69.6, 18.9), place(27.7, 85.3), place(69.6, 18.9)];
        SunrisePack::found(
            Hash::of(b"a sky"),
            &Toy,
            &places,
            FIRST,
            FIRST.plus_days(39),
        )
        .unwrap()
    }

    #[test]
    fn a_pack_reads_back_every_light_to_the_bit() {
        let found = pack();
        let read = SunrisePack::from_bytes(&found.to_bytes()).unwrap();
        assert_eq!(read, found);
        assert_eq!(read.places(), 2);
        assert_eq!(read.run(), (FIRST, FIRST.plus_days(39)));
        for place in [place(69.6, 18.9), place(27.7, 85.3)] {
            for n in 0..40 {
                let day = FIRST.plus_days(n);
                let light = Some(Toy.day_light(day, &place).unwrap());
                assert_eq!(read.light(day, &place), light, "{n}");
            }
        }
    }

    #[test]
    fn a_near_miss_is_not_held() {
        let pack = pack();
        let kathmandu = place(27.7, 85.3);
        assert!(pack.light(FIRST, &kathmandu).is_some());
        assert_eq!(pack.light(FIRST.plus_days(-1), &kathmandu), None);
        assert_eq!(pack.light(FIRST.plus_days(40), &kathmandu), None);
        let nudged = |value: f64| f64::from_bits(value.to_bits() + 1);
        for near in [
            place(nudged(27.7), 85.3),
            place(27.7, nudged(85.3)),
            Place::new(
                kathmandu.latitude,
                kathmandu.longitude,
                Altitude::literal(nudged(10.0)),
            ),
        ] {
            assert_eq!(pack.light(FIRST, &near), None);
        }
    }

    #[test]
    fn a_model_over_a_pack_answers_as_the_model() {
        let sun = PackedSun::new(Toy, Some(Arc::new(pack())));
        // Past both ends of the run, and a place the pack lacks.
        let days: Vec<FixedDay> = (-3..45).map(|n| FIRST.plus_days(n)).collect();
        for place in [place(69.6, 18.9), place(27.7, 85.3), place(10.0, 10.0)] {
            let lights = |model: &dyn SolarModel| {
                model
                    .day_lights(&days, &place)
                    .into_iter()
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap()
            };
            assert_eq!(lights(&sun), lights(&Toy));
        }
    }

    #[test]
    fn a_pack_that_is_not_one_is_refused_by_name() {
        let good = pack().to_bytes();
        let body = &good[..good.len() - 32];
        let field = |bytes: &[u8]| {
            SunrisePack::from_bytes(bytes)
                .unwrap_err()
                .field()
                .map(str::to_string)
        };
        let named = |name: &str| Some(name.to_string());
        let altered = |at: usize, byte: u8| {
            let mut body = body.to_vec();
            body[at] = byte;
            field(&sealed(body))
        };
        assert_eq!(field(b"TSTRCP\x00\x01"), named("format"));
        let mut changed = good.clone();
        changed[60] ^= 1;
        assert_eq!(field(&changed), named("hash"));
        // The magic, the sky, the flag, the first day, the count of days.
        assert_eq!(altered(40, 2), named("format"));
        assert_eq!(altered(48, 0x7f), named("run"));
        assert_eq!(altered(52, 0xff), named("run"));
        // One place more than there is, and a run longer than its places'.
        assert_eq!(altered(53, 3), named("places"));
        assert_eq!(altered(49, 41), named("places"));
        // The two places the other way round.
        assert_eq!(altered(61, 0xff), named("places"));
        let mut longer = body.to_vec();
        longer.push(0);
        assert_eq!(field(&sealed(longer)), named("pack"));
        // More places than a run that long may have.
        let mut crowded = body[..49].to_vec();
        crowded.extend_from_slice(&MOST_DAYS.to_le_bytes());
        push_varint(&mut crowded, 269);
        assert_eq!(field(&sealed(crowded)), named("places"));
    }

    #[test]
    fn a_places_days_that_are_none_are_refused() {
        // One run without a sunrise: the days before it, its length, its kind.
        let run = |skipped: u8, length: u8, kind: u8| read(&[1, skipped, length, kind, 0, 0], 4);
        assert_eq!(run(0, 4, NEVER_UP).unwrap(), [DayLight::NeverUp; 4]);
        assert!(run(0, 4, 3).is_err(), "a kind there is not");
        assert!(run(0, 0, ALWAYS_UP).is_err(), "an empty run");
        assert!(run(1, 4, ALWAYS_UP).is_err(), "a run past the pack's");
        let day = |rise: f64, set: f64| {
            let mut bytes = vec![0];
            push_series(&mut bytes, &[rise]);
            push_series(&mut bytes, &[set]);
            read(&bytes, 1)
        };
        assert!(day(2_461_042.0, 2_461_042.5).is_ok());
        assert!(day(f64::NAN, 2_461_042.5).is_err());
        assert!(day(2_461_042.0, f64::INFINITY).is_err());
    }

    #[test]
    fn who_defined_the_sunrise_is_the_packs_word_once_it_is_read() {
        let good = pack().to_bytes();
        let mut body = good[..good.len() - HASH_BYTES].to_vec();
        body[40] = 1;
        let defined = SunrisePack::from_bytes(&sealed(body)).unwrap();
        let sun = PackedSun::new(Toy, Some(Arc::new(defined)));
        let kathmandu = place(27.7, 85.3);
        sun.day_light(FIRST.plus_days(-1), &kathmandu).unwrap();
        assert!(!sun.defines_sunrise(), "the model answered");
        sun.day_light(FIRST, &kathmandu).unwrap();
        assert!(sun.defines_sunrise(), "the pack answered");
        assert!(!PackedSun::new(Toy, None).defines_sunrise());
    }

    #[test]
    fn a_run_or_a_list_that_is_none_is_refused() {
        let found = |places: &[Place], days: i64| {
            SunrisePack::found(
                Hash::of(b"a sky"),
                &Toy,
                places,
                FIRST,
                FIRST.plus_days(days),
            )
            .unwrap_err()
            .field()
            .map(str::to_string)
        };
        assert_eq!(found(&[], 3).as_deref(), Some("places"));
        assert_eq!(found(&[place(1.0, 1.0)], -1).as_deref(), Some("run"));
        assert_eq!(found(&[place(1.0, 1.0)], 300_000).as_deref(), Some("run"));
        let crowd = vec![place(1.0, 1.0); 269];
        let longest = i64::from(MOST_DAYS) - 1;
        assert_eq!(found(&crowd, longest).as_deref(), Some("places"));
    }
}
