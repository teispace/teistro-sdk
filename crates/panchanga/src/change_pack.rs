//! The ends of a sky's tithis, karanas, nakshatras, yogas and signs over a
//! run of years, found once and read back (`03-design/change-packs.md`,
//! SR-119): a day read from a pack is the day computed, to the bit.
//!
//! None of these quantities ever goes backwards, so a stream is its
//! first boundary's place on the lattice and its instants in order. The
//! instants are kept whole: their bits, differenced, in variable-length
//! integers.

use teistro_core::envelope::Hash;
use teistro_core::error::Error;
use teistro_core::interval::Interval;

use crate::packed::{opened, push_series, push_varint, refused, sealed};

/// The first bytes of a pack, its format and version.
const MAGIC: [u8; 8] = *b"TSTRCP\x00\x01";

/// The largest pack read, in bytes.
const LARGEST_PACK: usize = 16 << 20;

/// How many streams a pack holds.
pub(crate) const STREAM_COUNT: usize = 6;

/// The streams a pack holds, in the order they are written, each with how
/// many boundaries its circle has.
pub(crate) const STREAMS: [(&str, u32); STREAM_COUNT] = [
    ("elongation", 60),
    ("nakshatra", 27),
    ("yoga", 27),
    ("moon_signs", 12),
    ("sun_signs", 12),
    // Not the elongation's boundary at nought: the month looks for its new
    // moons on a coarser grid, and the two refine to different last bits.
    ("new_moons", 1),
];

/// One quantity's crossings: the lattice place of the first, each later one
/// being the next place, and their instants.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Stream {
    pub(crate) first: u32,
    pub(crate) at: Vec<f64>,
}

impl Stream {
    /// The crossings from `from` to `to`, both ends included, with the
    /// lattice place of the first of them.
    pub(crate) fn within(&self, from: f64, to: f64, places: u32) -> (u32, &[f64]) {
        let start = self.at.partition_point(|at| *at < from);
        let end = self.at.partition_point(|at| *at <= to).max(start);
        // A pack's count is far inside 32 bits: `LARGEST_PACK` bounds it.
        let skipped = u32::try_from(start).unwrap_or(0) % places;
        (
            (self.first + skipped) % places,
            self.at.get(start..end).unwrap_or_default(),
        )
    }
}

/// A sky's change points over a run of years.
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
/// // January 2026.
/// let run = Interval::literal(2_461_041.5, 2_461_072.5);
/// let pack = almanac.change_pack(run)?;
/// // Written once, and read wherever the same sky is asked about.
/// assert_eq!(ChangePack::from_bytes(&pack.to_bytes())?, pack);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ChangePack {
    sky: Hash,
    run: Interval,
    streams: [Stream; STREAM_COUNT],
    hash: Hash,
}

impl ChangePack {
    /// A pack over what was found, for the writer.
    pub(crate) fn of(
        sky: Hash,
        run: Interval,
        streams: [Stream; STREAM_COUNT],
    ) -> Result<ChangePack, Error> {
        let mut pack = ChangePack {
            sky,
            run,
            streams,
            hash: Hash::of(&[]),
        };
        let bytes = pack.body();
        pack.hash = Hash::of(&bytes);
        pack.check()?;
        Ok(pack)
    }

    /// Everything a pack writes but its closing hash.
    fn body(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        out.extend_from_slice(self.sky.bytes());
        out.extend_from_slice(&self.run.from.get().to_le_bytes());
        out.extend_from_slice(&self.run.to.get().to_le_bytes());
        for stream in &self.streams {
            push_varint(&mut out, stream.at.len() as u64);
            push_varint(&mut out, u64::from(stream.first));
            push_series(&mut out, &stream.at);
        }
        out
    }

    /// The pack's bytes, which [`ChangePack::from_bytes`] reads. Sealed over
    /// what is written here rather than with the hash read: one instant has
    /// more than one spelling, and another writer's need not be this one's.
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
    /// // January 2026.
    /// let run = Interval::literal(2_461_041.5, 2_461_072.5);
    /// let pack = almanac.change_pack(run)?;
    /// assert!(pack.to_bytes().starts_with(b"TSTRCP"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        sealed(self.body())
    }

    /// A pack from its bytes and the publisher's detached Ed25519 signature
    /// over them, against the key the caller fixes at its own build (the SDK
    /// embeds none). The signature is checked before a byte is read. There
    /// is no oldest version to hold it to, as a zone pack has: every pack of
    /// a sky holds the instants the SDK would find, so a replayed one only
    /// covers other years.
    ///
    /// ```
    /// use teistro_panchanga::ChangePack;
    ///
    /// // A key whose y-coordinate, 2, has no curve point is refused before
    /// // any signature is checked.
    /// let mut key = [0_u8; 32];
    /// key[0] = 2;
    /// let refused = ChangePack::from_signed(b"", &[0; 64], &key).unwrap_err();
    /// assert_eq!(refused.field(), Some("key"));
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on `key` and `signature`, as
    /// [`teistro_core::signed::verify`]; otherwise as
    /// [`ChangePack::from_bytes`].
    #[cfg(feature = "signed-packs")]
    pub fn from_signed(pack: &[u8], signature: &[u8], key: &[u8]) -> Result<ChangePack, Error> {
        teistro_core::signed::verify(pack, signature, key)?;
        ChangePack::from_bytes(pack)
    }

    /// A pack from its bytes, unsigned: for a caller whose own transport
    /// has checked who wrote them. The closing hash is checked here, and
    /// every instant is read, so a bad stream refuses the pack and never a
    /// later answer.
    ///
    /// ```
    /// use teistro_panchanga::ChangePack;
    ///
    /// let refused = ChangePack::from_bytes(b"{}").unwrap_err();
    /// assert_eq!(refused.field(), Some("format"));
    /// ```
    ///
    /// # Errors
    ///
    /// `LIMIT` on `pack` past 16 MiB; `INVALID_ARG` on `format` for a
    /// format this SDK does not read, on `hash` for bytes that are not the
    /// ones written, on `run` for a run that is not one, and on the
    /// stream's name for a stream that is not one.
    pub fn from_bytes(bytes: &[u8]) -> Result<ChangePack, Error> {
        let (mut reader, hash) = opened(bytes, MAGIC, LARGEST_PACK, "change pack")?;
        let sky = Hash::from_bytes(reader.array("sky")?);
        let from = f64::from_le_bytes(reader.array("run")?);
        let to = f64::from_le_bytes(reader.array("run")?);
        if !(from.is_finite() && to.is_finite() && from < to) {
            return Err(refused("a pack's run ends after it begins", "run"));
        }
        let mut streams = STREAMS.map(|_| Stream {
            first: 0,
            at: Vec::new(),
        });
        for (stream, (name, places)) in streams.iter_mut().zip(STREAMS) {
            let count = usize::try_from(reader.varint(name)?)
                .ok()
                // Each instant is a byte at least, so a count past what is
                // left is refused before anything is allocated for it.
                .filter(|count| *count <= reader.left())
                .ok_or_else(|| {
                    refused(format!("`{name}` counts more than the pack holds"), name)
                })?;
            stream.first = u32::try_from(reader.varint(name)?)
                .ok()
                .filter(|first| *first < places)
                .ok_or_else(|| {
                    refused(format!("`{name}` begins past its {places} places"), name)
                })?;
            stream.at = reader.series(count, name)?;
        }
        reader.finished()?;
        let pack = ChangePack {
            sky,
            run: Interval::literal(from, to),
            streams,
            hash,
        };
        pack.check()?;
        Ok(pack)
    }

    /// Refuses a stream whose instants are not finite and increasing.
    fn check(&self) -> Result<(), Error> {
        for (stream, (name, _)) in self.streams.iter().zip(STREAMS) {
            let rising = stream.at.iter().all(|at| at.is_finite())
                && stream
                    .at
                    .windows(2)
                    .all(|pair| matches!(pair, [a, b] if a < b));
            if !rising {
                return Err(refused(
                    format!("`{name}`'s instants do not increase"),
                    name,
                ));
            }
        }
        Ok(())
    }

    /// The days it answers for.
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
    /// // January 2026.
    /// let run = Interval::literal(2_461_041.5, 2_461_072.5);
    /// let pack = almanac.change_pack(run)?;
    /// assert_eq!(pack.run(), run);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn run(&self) -> Interval {
        self.run
    }

    /// The sky it was found in: the hash of all that shapes one.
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
    /// // January 2026.
    /// let run = Interval::literal(2_461_041.5, 2_461_072.5);
    /// let pack = almanac.change_pack(run)?;
    /// assert_eq!(pack.sky(), almanac.sky()?);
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
    /// // January 2026.
    /// let run = Interval::literal(2_461_041.5, 2_461_072.5);
    /// let pack = almanac.change_pack(run)?;
    /// assert!(pack.to_bytes().ends_with(pack.hash().bytes()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn hash(&self) -> Hash {
        self.hash
    }

    pub(crate) const fn streams(&self) -> &[Stream; STREAM_COUNT] {
        &self.streams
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
    use super::*;
    use crate::packed::HASH_BYTES;

    fn stream(first: u32, step: f64, count: u32) -> Stream {
        Stream {
            first,
            at: (0..count)
                .map(|n| 2_415_020.5 + f64::from(n) * step + (f64::from(n) * 0.7).sin() * 0.03)
                .collect(),
        }
    }

    fn pack() -> ChangePack {
        ChangePack::of(
            Hash::of(b"a sky"),
            Interval::literal(2_415_022.5, 2_415_100.5),
            [
                stream(59, 0.49, 200),
                stream(3, 1.01, 100),
                stream(26, 0.94, 100),
                stream(0, 2.3, 40),
                stream(11, 30.4, 4),
                stream(0, 29.5, 6),
            ],
        )
        .unwrap()
    }

    #[test]
    fn a_pack_reads_back_to_the_bit() {
        let pack = pack();
        assert_eq!(ChangePack::from_bytes(&pack.to_bytes()).unwrap(), pack);
    }

    #[test]
    fn a_cut_begins_at_its_own_place() {
        let stream = stream(59, 1.0, 10);
        let (first, at) = stream.within(stream.at[2], stream.at[4], 60);
        assert_eq!((first, at), (1, &stream.at[2..=4]));
        assert_eq!(stream.within(0.0, 1.0, 60).1, [0.0; 0]);
        assert_eq!(stream.within(5.0, 1.0, 60).1, [0.0; 0]);
    }

    #[test]
    fn a_month_is_read_between_the_new_moons_either_side() {
        let pack = pack();
        let [.., moons] = pack.streams();
        let month = |from: f64| {
            crate::limb::lunar_month_packed(&pack, Interval::literal(from, from + 1.0))
                .map(|month| (month.span.from.get(), month.span.to.get()))
        };
        let (one, two) = (moons.at[1], moons.at[2]);
        assert_eq!(month(one), Some((one, two)));
        assert_eq!(month(two - 0.25), Some((one, two)));
        assert_eq!(month(two), Some((two, moons.at[3])));
        // Outside the run the month is searched for, whatever the stream
        // holds there.
        assert_eq!(month(2_415_021.5), None);
        assert_eq!(month(2_415_101.5), None);
    }

    #[test]
    fn a_pack_that_is_not_one_is_refused_by_name() {
        let good = pack().to_bytes();
        let field = |bytes: &[u8]| {
            ChangePack::from_bytes(bytes)
                .unwrap_err()
                .field()
                .map(str::to_string)
        };
        assert_eq!(field(b"{}").as_deref(), Some("format"));
        assert_eq!(field(&good[..20]).as_deref(), Some("hash"));
        let mut changed = good.clone();
        changed[100] ^= 1;
        assert_eq!(field(&changed).as_deref(), Some("hash"));

        let body = &good[..good.len() - HASH_BYTES];
        // The run is 8 + 32 bytes in, and the first stream 16 past it.
        let mut backwards = body.to_vec();
        backwards[40..48].copy_from_slice(&9e9_f64.to_le_bytes());
        assert_eq!(field(&sealed(backwards)).as_deref(), Some("run"));
        let mut counted = body[..56].to_vec();
        push_varint(&mut counted, u64::MAX);
        assert_eq!(field(&sealed(counted)).as_deref(), Some("elongation"));
        let mut long = body.to_vec();
        long.push(0);
        assert_eq!(field(&sealed(long)).as_deref(), Some("pack"));
        let mut falling = pack();
        falling.streams[1].at.reverse();
        assert_eq!(field(&sealed(falling.body())).as_deref(), Some("nakshatra"));
        let mut endless = pack();
        endless.streams[1].at[0] = f64::NAN;
        assert_eq!(field(&sealed(endless.body())).as_deref(), Some("nakshatra"));
        // Past the first stream's count, which takes two bytes: the place it
        // begins at, of sixty, and the order of its differences.
        for (at, byte) in [(58, 60), (59, 7)] {
            let mut altered = body.to_vec();
            altered[at] = byte;
            assert_eq!(field(&sealed(altered)).as_deref(), Some("elongation"));
        }
        for end in 56..body.len() {
            assert!(ChangePack::from_bytes(&sealed(body[..end].to_vec())).is_err());
        }
    }
}
