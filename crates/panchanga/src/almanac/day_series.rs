//! A day's full series from sunrise to sunrise in one answer (#556,
//! SR-175): its choghadiya, muhurtas, kaalas, Abhijit and Brahma
//! muhurta, durmuhurtas, godhuli, varjyam and amrit kalam, horas, velas and vasas,
//! each a window with its kind, its member, its start and end and its
//! nature, in the order they begin.
//!
//! Nothing here reckons. The series is read off the day the almanac
//! answers ([`Almanac::day`]) with its velas divided, so each window is
//! the very interval the day's own field holds.

use serde::Serialize;
use teistro_calendar::CalendarDate;
use teistro_core::catalogue::{Catalogued, Kaala, Nakshatra, PeriodNature, Vela};
use teistro_core::envelope::{Envelope, content_hash};
use teistro_core::error::Error;
use teistro_core::interval::Interval;
use teistro_core::quantity::{JulianDay, Place, Utc};
use teistro_port_ephemeris::EphemerisProvider;

use super::{Almanac, Panchanga};
use crate::period::{hora_nature, muhurta_of};
use crate::span::Span;

/// A day's windows from its sunrise to the next, in the order they begin.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DaySeries {
    /// The day, in the calendar it was asked in.
    pub date: CalendarDate,
    /// The day's sunrise, UTC, under the profile's `day.sunrise`.
    pub sunrise: JulianDay<Utc>,
    /// Its sunset, UTC.
    pub sunset: JulianDay<Utc>,
    /// The next day's sunrise, UTC, where the day ends.
    pub next_sunrise: JulianDay<Utc>,
    /// Every window, by its start; windows that begin together keep the
    /// order of [`WindowKind`].
    pub windows: Vec<DayWindow>,
}

/// One window of a day's series.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DayWindow {
    /// What the window is.
    pub kind: WindowKind,
    /// The catalogue member it is, as a full key (`choghadiya.AMRIT`,
    /// `muhurta.ABHIJIT` for a muhurta and a durmuhurta, `graha.MOON` for a hora's lord, `nakshatra.ROHINI` for a varjyam's
    /// star, `direction.EAST` for a vasa's quarter). Absent where the
    /// kind says it all: Abhijit, Brahma muhurta and godhuli.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub member: Option<String>,
    /// Its number in its half, from one, where the day counts one: a
    /// choghadiya 1 to 8 and a muhurta or a durmuhurta 1 to 15, the
    /// daylight's from sunrise and the night's from sunset; a hora 1 to 24
    /// from sunrise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u8>,
    /// When it begins, UTC. A span read from a limb (a varjyam, an amrit
    /// kalam, a vasa) gives the part of it inside the day.
    pub from: JulianDay<Utc>,
    /// When it ends, UTC.
    pub to: JulianDay<Utc>,
    /// Whether it begins in the daylight, between sunrise and sunset.
    pub daytime: bool,
    /// Its nature where a source gives one (`period_nature`): a
    /// choghadiya's, a kaala's and a hora's, by its lord. Absent for the
    /// rest, which are given none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nature: Option<PeriodNature>,
    /// How a vasa is counted; absent for every other kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub counted: Option<VasaCount>,
}

/// What a window of a day's series is.
///
/// ```
/// use teistro_panchanga::almanac::WindowKind;
///
/// assert_eq!(serde_json::to_string(&WindowKind::RahuKaala)?, "\"RAHU_KAALA\"");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WindowKind {
    /// A choghadiya, eight of the daylight and eight of the night.
    Choghadiya,
    /// A muhurta, fifteen of the daylight and fifteen of the night.
    Muhurta,
    /// Rahu kaala, an eighth of the daylight.
    RahuKaala,
    /// Yamaghanda, an eighth of the daylight.
    Yamaghanda,
    /// Gulika kaala, an eighth of the daylight.
    GulikaKaala,
    /// Abhijit, the daylight's eighth muhurta: left out on a Wednesday,
    /// when it is not effective and the almanacs print none.
    Abhijit,
    /// Brahma muhurta, the fourteenth muhurta of the night that ends at
    /// the day's sunrise, so the one window before it.
    BrahmaMuhurta,
    /// A durmuhurta, under `panchanga.durmuhurta`.
    Durmuhurta,
    /// Godhuli, about sunset, under `panchanga.godhuli`; none under
    /// `NONE`.
    Godhuli,
    /// A varjyam, under `panchanga.varjyam`.
    Varjyam,
    /// An amrit kalam, under `panchanga.amrit_kalam`.
    AmritKalam,
    /// A hora, twenty-four from sunrise, under `day.hora_reckoning`.
    Hora,
    /// The vara vela, an eighth of the daylight.
    VaraVela,
    /// A kaala vela, the daylight's eighth ruled by Saturn.
    KaalaVela,
    /// A kaala ratri, the night's eighth ruled by Mercury.
    KaalaRatri,
    /// Where fire dwells, for a kamya homa.
    AgniVasa,
    /// Where Shiva dwells, a printed convention under
    /// `panchanga.shiva_vasa`; none under `NONE`.
    ShivaVasa,
    /// The direction the Moon dwells in.
    ChandraVasa,
    /// The direction Rahu walks, over the daylight only.
    RahuVasa,
    /// Where Bhadra dwells, while the vishti karana holds.
    BhadraVasa,
}

/// How a vasa of the series is counted.
///
/// ```
/// use teistro_panchanga::almanac::VasaCount;
///
/// assert_eq!(serde_json::to_string(&VasaCount::TithiAndVara)?, "\"TITHI_AND_VARA\"");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VasaCount {
    /// From the tithi with the day's vara, one span a tithi (Muhurta
    /// Chintamani, Nakshatra-prakarana v. 36): the agni vasa.
    TithiAndVara,
    /// From the tithi t, 1 to 30 from Shukla Pratipada, as (2t + 5) mod 7,
    /// one span a tithi: the Shiva vasa under `panchanga.shiva_vasa`
    /// `PRINTED`, a printed convention, and none under `NONE`.
    TithiPrinted,
    /// From the sign the Moon stands in, one span a sign: the chandra
    /// vasa.
    MoonSign,
    /// An eighth of sunrise to sunset each, from the east (*Jyotirnibandha*
    /// p. 337): the Rahu vasa, none at night.
    DaylightEighths,
    /// From the sign the Moon stands in while the vishti karana holds
    /// (Muhurta Chintamani, Shubhashubha-prakarana v. 45): the Bhadra
    /// vasa, none on a day without vishti.
    MoonSignInVishti,
}

/// What a day series answer is a function of.
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct SeriesInput {
    /// What is answered, so the series and the day it is read from cache
    /// apart.
    answer: &'static str,
    date: String,
    latitude_deg: f64,
    longitude_deg: f64,
    altitude_m: f64,
}

impl<P: EphemerisProvider + ?Sized> Almanac<'_, P> {
    /// **A day's full series from sunrise to sunrise** (#556): every
    /// choghadiya, muhurta, kaala, durmuhurta, varjyam, amrit kalam, hora,
    /// vela and vasa the day holds, with Abhijit and Brahma muhurta, in
    /// the order they begin, each read off [`Almanac::day`] with its velas
    /// divided.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::{CalendarDate, Gregorian};
    /// # use teistro_core::catalogue::{Ayanamsha, Calendar};
    /// # use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::Almanac;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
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
    /// use teistro_panchanga::almanac::WindowKind;
    ///
    /// let day = CalendarDate::defined(Calendar::Gregorian, 2026, 12, 14);
    /// let series = almanac.day_series(&day, &kathmandu)?.value;
    /// let count = |kind| series.windows.iter().filter(|w| w.kind == kind).count();
    /// assert_eq!((count(WindowKind::Choghadiya), count(WindowKind::Muhurta), count(WindowKind::Hora)), (16, 30, 24));
    /// // In the order they begin.
    /// assert!(series.windows.windows(2).all(|pair| pair[0].from.get() <= pair[1].from.get()));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Almanac::day`].
    pub fn day_series(
        &self,
        date: &CalendarDate,
        place: &Place,
    ) -> Result<Envelope<DaySeries>, Error> {
        let Envelope {
            value: mut day,
            mut provenance,
        } = self.day(date, place)?;
        day.divide_velas()?;
        provenance.input_hash = content_hash(&SeriesInput {
            answer: "daySeries",
            date: date.to_string(),
            latitude_deg: place.latitude.get(),
            longitude_deg: place.longitude.get(),
            altitude_m: place.altitude.get(),
        });
        Ok(Envelope::new(DaySeries::of(&day), provenance))
    }
}

impl DaySeries {
    /// The series a day holds, read off its fields: what
    /// [`Almanac::day_series`] answers, for a day already in hand. Its
    /// velas are read as the day holds them, none unless divided
    /// ([`Panchanga::divide_velas`]).
    #[must_use]
    pub fn of(day: &Panchanga) -> DaySeries {
        let mut windows = Vec::new();
        divisions(day, &mut windows);
        named(day, &mut windows);
        limbs(day, &mut windows);
        windows.sort_by(|a, b| {
            a.from
                .get()
                .total_cmp(&b.from.get())
                .then(a.kind.cmp(&b.kind))
        });
        DaySeries {
            date: day.day.date.clone(),
            sunrise: day.day.sunrise,
            sunset: day.day.sunset,
            next_sunrise: day.day.next_sunrise,
            windows,
        }
    }
}

/// The equal divisions of a day: choghadiya, muhurtas, kaalas and horas.
fn divisions(day: &Panchanga, windows: &mut Vec<DayWindow>) {
    let sunset = day.day.sunset.get();
    let (mut by_daylight, mut by_night) = (0_u8, 0_u8);
    for part in &day.choghadiya {
        let half = if part.is_daytime {
            &mut by_daylight
        } else {
            &mut by_night
        };
        *half = half.saturating_add(1);
        windows.push(DayWindow {
            member: Some(part.choghadiya.full_key().to_owned()),
            number: Some(*half),
            nature: Some(part.choghadiya.attributes().nature),
            ..window(WindowKind::Choghadiya, part.at, part.is_daytime)
        });
    }
    for (daytime, half) in [(true, &day.muhurtas.daylight), (false, &day.muhurtas.night)] {
        for (number, at) in (1_u8..).zip(half) {
            windows.push(DayWindow {
                member: muhurta_key(daytime, number),
                number: Some(number),
                ..window(WindowKind::Muhurta, *at, daytime)
            });
        }
    }
    for kaala in &day.kaalas {
        let kind = match kaala.kaala {
            Kaala::RahuKaala => WindowKind::RahuKaala,
            Kaala::Yamaghanda => WindowKind::Yamaghanda,
            Kaala::GulikaKaala => WindowKind::GulikaKaala,
            _ => continue,
        };
        windows.push(DayWindow {
            member: Some(kaala.kaala.full_key().to_owned()),
            nature: Some(kaala.kaala.attributes().nature),
            ..window(kind, kaala.at, true)
        });
    }
    for hora in &day.horas {
        let at = Interval {
            from: hora.start,
            to: hora.end,
        };
        windows.push(DayWindow {
            member: Some(hora.lord.full_key().to_owned()),
            number: Some(hora.number),
            nature: hora_nature(hora.lord),
            ..window(WindowKind::Hora, at, hora.start.get() < sunset)
        });
    }
}

/// The full key of a half's muhurta by its number.
fn muhurta_key(daytime: bool, number: u8) -> Option<String> {
    muhurta_of(daytime, number).map(|muhurta| muhurta.full_key().to_owned())
}

/// The named windows: Abhijit, Brahma muhurta, the durmuhurtas, godhuli
/// and the velas.
fn named(day: &Panchanga, windows: &mut Vec<DayWindow>) {
    if let Some(at) = day
        .muhurtas
        .abhijit
        .filter(|_| day.muhurtas.abhijit_effective)
    {
        windows.push(window(WindowKind::Abhijit, at, true));
    }
    if let Some(at) = day.muhurtas.brahma {
        windows.push(window(WindowKind::BrahmaMuhurta, at, false));
    }
    for durmuhurta in &day.durmuhurtas {
        windows.push(DayWindow {
            member: muhurta_key(durmuhurta.is_daytime, durmuhurta.number),
            number: Some(durmuhurta.number),
            ..window(WindowKind::Durmuhurta, durmuhurta.at, durmuhurta.is_daytime)
        });
    }
    if let Some(at) = day.godhuli {
        windows.push(window(
            WindowKind::Godhuli,
            at,
            at.from.get() < day.day.sunset.get(),
        ));
    }
    for vela in &day.velas {
        let kind = match vela.vela {
            Vela::VaraVela => WindowKind::VaraVela,
            Vela::KaalaVela => WindowKind::KaalaVela,
            Vela::KaalaRatri => WindowKind::KaalaRatri,
            _ => continue,
        };
        windows.push(DayWindow {
            member: Some(vela.vela.full_key().to_owned()),
            ..window(kind, vela.at, vela.is_daytime)
        });
    }
}

/// The windows read from the limbs, each the part of its span inside the
/// day: varjyam, amrit kalam and the vasas.
fn limbs(day: &Panchanga, windows: &mut Vec<DayWindow>) {
    let sunset = day.day.sunset.get();
    let by_day = |at: JulianDay<Utc>| at.get() < sunset;
    let limbs = |kind, spans: &[Span<Nakshatra>]| {
        spans
            .iter()
            .map(|span| spanned(kind, span, by_day(span.inside.from), None))
            .collect::<Vec<_>>()
    };
    windows.extend(limbs(WindowKind::Varjyam, &day.omens.varjyam));
    windows.extend(limbs(WindowKind::AmritKalam, &day.omens.amrit_kalam));
    vasas(
        windows,
        WindowKind::AgniVasa,
        &day.agni_vasa(),
        VasaCount::TithiAndVara,
        by_day,
    );
    vasas(
        windows,
        WindowKind::ShivaVasa,
        &day.shiva_vasa,
        VasaCount::TithiPrinted,
        by_day,
    );
    vasas(
        windows,
        WindowKind::ChandraVasa,
        &day.chandra_vasa(),
        VasaCount::MoonSign,
        by_day,
    );
    vasas(
        windows,
        WindowKind::RahuVasa,
        &day.rahu_vasa(),
        VasaCount::DaylightEighths,
        by_day,
    );
    vasas(
        windows,
        WindowKind::BhadraVasa,
        &day.bhadra_vasa(),
        VasaCount::MoonSignInVishti,
        by_day,
    );
}

/// A window with no member, number, nature or count.
const fn window(kind: WindowKind, at: Interval, daytime: bool) -> DayWindow {
    DayWindow {
        kind,
        member: None,
        number: None,
        from: at.from,
        to: at.to,
        daytime,
        nature: None,
        counted: None,
    }
}

/// The part of a limb's span inside the day, as a window.
fn spanned<T: Catalogued>(
    kind: WindowKind,
    span: &Span<T>,
    daytime: bool,
    counted: Option<VasaCount>,
) -> DayWindow {
    DayWindow {
        member: Some(span.member.full_key()),
        counted,
        ..window(kind, span.inside, daytime)
    }
}

/// A vasa's spans, each the part inside the day, counted as `counted`
/// says.
fn vasas<T: Catalogued>(
    windows: &mut Vec<DayWindow>,
    kind: WindowKind,
    spans: &[Span<T>],
    counted: VasaCount,
    by_day: impl Fn(JulianDay<Utc>) -> bool,
) {
    windows.extend(
        spans
            .iter()
            .map(|span| spanned(kind, span, by_day(span.inside.from), Some(counted))),
    );
}
