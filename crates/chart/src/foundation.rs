//! The foundation itself: one moment at one place, with everything above
//! it needs and nothing it can compute for itself.
//!
//! The three modules beneath this one each answer a question that is easy
//! to get wrong — which day the moment belongs to ([`crate::day`]), which
//! zodiac it is measured in ([`crate::zodiac`]), and where a graha falls
//! between the bhavas ([`crate::bhava`]). This one asks each of them
//! once, asks the provider once, and hands the answers on stamped.
//!
//! The rule it is built on: **the foundation holds what is needed to
//! compute, never what is computed.** A field belongs here when more than
//! one module above needs it and no module above can produce it. That is
//! why the vargas, the arudhas, the upagrahas and the dashas' bhayat and
//! bhabhoga are not here even though the recording engine put them in its
//! own foundation — each depends on a module that depends on this one.

use serde::{Deserialize, Serialize};
use teistro_astro::completion::{Completed, Completion, Implementation};
use teistro_astro::delta_t::DeltaTModel;
use teistro_astro::events::{Direction, Lattice, Longitudes, Quantity, Search, StationKind};
use teistro_astro::houses::{
    ChartFrame, Input as HouseInput, cusps_from_angles, houses, houses_and_obliquity_at, houses_at,
};
use teistro_astro::precession::PrecessionModel;
use teistro_astro::scale::tt_of;
use teistro_astro::sidereal::Sidereal;
use teistro_calendar::CalendarSystem;
use teistro_calendar::solar::SolarModel;
use teistro_core::angle::declination_deg;
use teistro_core::catalogue::{ChartKind, Graha, HouseSystem};
use teistro_core::envelope::Version;
use teistro_core::envelope::{Deviation, Envelope, Hash, Provenance, content_hash};
use teistro_core::error::Error;
use teistro_core::interval::Interval;
use teistro_core::quantity::{JulianDay, Place, Tt, Ut1, Utc};
use teistro_core::settings::{
    GhatiReckoning, HoraReckoning, LagnaTable, Node, OverridePolicy, Planets, PolarPolicy,
    Resolved, Settings, Siddhanta, Zodiac,
};
use teistro_core::time::{ClockReading, LocalClock, ZoneSource};
use teistro_port_ephemeris::columns::{Cell, CellStatus};
use teistro_port_ephemeris::{
    Angles, AnglesRequest, Astronomy, Body, Conventions, EphemerisProvider, Frame, MeanSky, Models,
    Overrides, PositionRequest, ProviderError, TimeScale,
};
use teistro_time::ghati::{self, GhatiPala};
use teistro_time::hora::{self, Hora};

/// What the birth timing is, taken from the day's arc and the profile's
/// reckonings.
///
/// Bhayat and bhabhoga are **not** here, and the recording engine's own
/// foundation is misleading about them: they are the duration of the
/// Moon's traversal of its nakshatra and the elapsed part of it, which
/// the corpus settles to within 0.39 minutes over all 55 charts. They
/// belong to `dasha`, the only module that needs them.
///
/// ```
/// let foundation = teistro_chart::sample::foundation()?;
/// // 05:45 in Kathmandu in June is about half an hour after sunrise.
/// let timing = foundation.timing;
/// assert!(timing.ishtakaal.ghati < 3);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct BirthTiming {
    /// The ishtakaal: how far into the day the moment is, in ghati, pala
    /// and vipala, measured from the sunrise that opened **the chart's
    /// day** — which for a birth before dawn is the previous morning's.
    pub ishtakaal: GhatiPala,
    /// How that count was reckoned.
    pub ghati_reckoning: GhatiReckoning,
    /// The planetary hour holding the moment, with its lord.
    pub hora: Hora,
    /// How the horas were reckoned.
    pub hora_reckoning: HoraReckoning,
}

use crate::bhava::{Bhavas, Chalit, Placement};
use crate::day::{ChartDay, chart_day};
use crate::moment::{RisingSign, risings};
use crate::zodiac::{ChartZodiac, sign_frame};

/// A chart's angles at an instant, in its own zodiac, with the obliquity of
/// the date they were built on.
///
/// ```
/// use teistro_chart::sample::{self, Sample};
/// let sample = Sample::new();
/// let founder = sample.founder();
/// let foundation = sample::foundation()?;
/// let angles = founder.angles_at(sample::INSTANT, &sample::place(), &foundation.zodiac)?;
/// assert!((angles.ascendant_deg - foundation.lagna_deg).abs() < 1e-9);
/// assert!((23.4..23.5).contains(&angles.obliquity_deg));
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ChartAngles {
    /// The ascendant, degrees.
    pub ascendant_deg: f64,
    /// The midheaven, degrees.
    pub midheaven_deg: f64,
    /// The true obliquity of the ecliptic, degrees.
    pub obliquity_deg: f64,
}

impl ChartAngles {
    /// A provider's tropical angles measured in a chart's zodiac.
    fn in_zodiac(angles: &Angles, zodiac: &ChartZodiac) -> ChartAngles {
        ChartAngles {
            ascendant_deg: zodiac.of_tropical(angles.ascendant_deg),
            midheaven_deg: zodiac.of_tropical(angles.midheaven_deg),
            obliquity_deg: angles.obliquity_deg,
        }
    }
}

/// Where one graha is, in the chart's own zodiac.
///
/// Both readings are kept and neither is recomputed: a module that wanted
/// the other one and converted it itself would use a different ayanamsha
/// than the chart did, the day someone changed the setting.
///
/// ```
/// use teistro_core::catalogue::Graha;
///
/// let foundation = teistro_chart::sample::foundation()?;
/// let sun = foundation.graha(Graha::Sun).ok_or("the Sun is placed")?;
/// assert!((0.0..360.0).contains(&sun.longitude_deg));
/// assert!((sun.tropical_deg - foundation.zodiac.to_tropical(sun.longitude_deg)).abs() < 1e-9);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GrahaPosition {
    /// Which graha.
    pub graha: Graha,
    /// Longitude in the chart's zodiac, degrees.
    pub longitude_deg: f64,
    /// The same longitude in the tropical zodiac of date, degrees.
    pub tropical_deg: f64,
    /// Ecliptic latitude, degrees.
    pub latitude_deg: f64,
    /// Distance, astronomical units; zero for a point that has none.
    pub distance_au: f64,
    /// Motion in the chart's longitude, degrees a day; negative when
    /// retrograde. In a sidereal chart it is the tropical motion less the
    /// ayanamsha's own rate, so it is the rate of [`longitude_deg`] and
    /// not of [`tropical_deg`].
    ///
    /// [`longitude_deg`]: GrahaPosition::longitude_deg
    /// [`tropical_deg`]: GrahaPosition::tropical_deg
    pub speed_deg_per_day: f64,
    /// Where it falls under the chart's chalit.
    pub placement: Placement,
    /// Where it falls under the chart's placement system, which is the
    /// one that answers "in the seventh" for most of the tradition.
    pub house: Placement,
}

impl GrahaPosition {
    /// Whether the graha is moving backwards through the zodiac.
    ///
    /// ```
    /// use teistro_core::catalogue::Graha;
    ///
    /// let foundation = teistro_chart::sample::foundation()?;
    /// let sun = foundation.graha(Graha::Sun).ok_or("the Sun is placed")?;
    /// // The Sun never turns back.
    /// assert!(!sun.is_retrograde());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn is_retrograde(&self) -> bool {
        self.speed_deg_per_day < 0.0
    }

    /// The sign it occupies, 0 for Aries.
    ///
    /// ```
    /// use teistro_core::catalogue::Graha;
    ///
    /// let foundation = teistro_chart::sample::foundation()?;
    /// let moon = foundation.graha(Graha::Moon).ok_or("the Moon is placed")?;
    /// assert_eq!(f64::from(moon.sign_index()), (moon.longitude_deg / 30.0).floor());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a normalised longitude over thirty is 0 to 11"
    )]
    pub fn sign_index(&self) -> u8 {
        (self.longitude_deg.rem_euclid(360.0) / 30.0) as u8
    }
}

/// Which of the Moon's two apogees a chart places as the Black Moon
/// Lilith (`03-design/lilith.md`).
///
/// Both are the far end of the Moon's orbit, read two ways. The **mean**
/// apogee is the lunar theory's mean perigee turned half a circle, a
/// polynomial that advances 40.69° a year and never turns back (crux
/// C439). The **osculating** apogee is the far end of the two-body
/// ellipse that matches the Moon's position and velocity at the instant,
/// which the Sun swings by tens of degrees over a month (crux C440).
/// Later practice calls the second the "true" Lilith; the SDK keeps the
/// astronomical name, which says what was computed.
///
/// ```
/// use teistro_chart::foundation::Apogee;
/// use teistro_port_ephemeris::Body;
///
/// assert_eq!(Apogee::Mean.body(), Body::MeanApogee);
/// assert_eq!(Apogee::Osculating.body(), Body::OsculatingApogee);
/// assert_eq!(Apogee::Osculating.key(), "OSCULATING");
/// assert_eq!(Apogee::ALL.len(), 2);
/// ```
///
/// Non-exhaustive because a third reading exists in later practice, an
/// apogee smoothed out of the osculating one, which the SDK does not
/// compute (crux C440); a match on this has a fallback arm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[non_exhaustive]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Apogee {
    /// The mean lunar apogee: ELP2000-82B's mean perigee plus 180°.
    Mean,
    /// The osculating lunar apogee: the apogee of the instantaneous
    /// Keplerian ellipse.
    Osculating,
}

impl Apogee {
    /// Both, the mean first.
    pub const ALL: [Apogee; 2] = [Apogee::Mean, Apogee::Osculating];

    /// The body the ephemeris port computes it as.
    ///
    /// ```
    /// use teistro_chart::foundation::Apogee;
    /// use teistro_port_ephemeris::Body;
    ///
    /// assert_eq!(Apogee::Mean.body(), Body::MeanApogee);
    /// ```
    #[must_use]
    pub const fn body(self) -> Body {
        match self {
            Apogee::Mean => Body::MeanApogee,
            Apogee::Osculating => Body::OsculatingApogee,
        }
    }

    /// The key a document spells it with, as serde writes it.
    ///
    /// ```
    /// use teistro_chart::foundation::Apogee;
    ///
    /// assert_eq!(Apogee::Mean.key(), "MEAN");
    /// ```
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Apogee::Mean => "MEAN",
            Apogee::Osculating => "OSCULATING",
        }
    }
}

/// Where the Black Moon Lilith is, in the chart's own zodiac: the lunar
/// apogee the chart was asked for (`03-design/lilith.md`).
///
/// The fields are a [`GrahaPosition`]'s, read the same way, because a
/// Western reader asks the same questions of it: its sign, its house,
/// whether it is moving backwards. It is not a graha (crux C438): the
/// port names no graha for an apogee, and every reader of
/// [`ChartFoundation::grahas`] counts nine.
///
/// ```
/// use teistro_chart::bhava::Placement;
/// use teistro_chart::foundation::{Apogee, LilithPosition};
/// use teistro_core::catalogue::HouseSystem;
///
/// let placement = Placement {
///     bhava: 7,
///     method: HouseSystem::WholeSign,
///     through: 0.3,
///     from_madhya_deg: -6.0,
/// };
/// let lilith = LilithPosition {
///     apogee: Apogee::Mean,
///     longitude_deg: 309.14,
///     tropical_deg: 309.14,
///     latitude_deg: 0.0,
///     distance_au: 0.0,
///     speed_deg_per_day: 0.1114,
///     placement,
///     house: placement,
/// };
/// assert!((lilith.perigee_deg() - 129.14).abs() < 1e-9);
/// assert!(!lilith.is_retrograde());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct LilithPosition {
    /// Which apogee.
    pub apogee: Apogee,
    /// Longitude in the chart's zodiac, degrees.
    pub longitude_deg: f64,
    /// The same longitude in the tropical zodiac of date, degrees.
    pub tropical_deg: f64,
    /// Ecliptic latitude, degrees: zero for the mean apogee, which the
    /// SDK answers as a direction on the ecliptic, and the orbit's own for
    /// the osculating one.
    pub latitude_deg: f64,
    /// Distance, astronomical units: zero for the mean apogee, which has
    /// none, and the osculating ellipse's apogee distance, `a(1 + e)`,
    /// for the osculating one.
    pub distance_au: f64,
    /// Motion in the chart's longitude, degrees a day; negative when
    /// retrograde, which only the osculating apogee ever is.
    pub speed_deg_per_day: f64,
    /// Where it falls under the chart's chalit.
    pub placement: Placement,
    /// Where it falls under the chart's placement system.
    pub house: Placement,
}

impl LilithPosition {
    /// The lunar perigee in the chart's zodiac, degrees: the apogee turned
    /// half a circle, which both apogees are by definition. The mean one
    /// is the theory's mean perigee plus 180°, and the osculating one the
    /// far end of the ellipse's line of apsides.
    ///
    /// ```
    /// # use teistro_chart::bhava::Placement;
    /// # use teistro_chart::foundation::{Apogee, LilithPosition};
    /// # use teistro_core::catalogue::HouseSystem;
    /// # let placement = Placement { bhava: 1, method: HouseSystem::WholeSign, through: 0.5, from_madhya_deg: 0.0 };
    /// let lilith = LilithPosition {
    ///     apogee: Apogee::Osculating,
    ///     longitude_deg: 300.0,
    ///     tropical_deg: 300.0,
    ///     latitude_deg: 5.1,
    ///     distance_au: 0.0027,
    ///     speed_deg_per_day: 3.2,
    ///     placement,
    ///     house: placement,
    /// };
    /// // Half a circle on, past the start of the zodiac.
    /// assert!((lilith.perigee_deg() - 120.0).abs() < 1e-9);
    /// ```
    #[must_use]
    pub fn perigee_deg(&self) -> f64 {
        (self.longitude_deg + 180.0).rem_euclid(360.0)
    }

    /// Whether it is moving backwards through the zodiac.
    ///
    /// ```
    /// # use teistro_chart::bhava::Placement;
    /// # use teistro_chart::foundation::{Apogee, LilithPosition};
    /// # use teistro_core::catalogue::HouseSystem;
    /// # let placement = Placement { bhava: 1, method: HouseSystem::WholeSign, through: 0.5, from_madhya_deg: 0.0 };
    /// let lilith = LilithPosition {
    ///     apogee: Apogee::Osculating,
    ///     longitude_deg: 300.0,
    ///     tropical_deg: 300.0,
    ///     latitude_deg: 5.1,
    ///     distance_au: 0.0027,
    ///     speed_deg_per_day: -4.5,
    ///     placement,
    ///     house: placement,
    /// };
    /// // The osculating apogee swings back for days at a time.
    /// assert!(lilith.is_retrograde());
    /// ```
    #[must_use]
    pub fn is_retrograde(&self) -> bool {
        self.speed_deg_per_day < 0.0
    }

    /// A cell the provider placed, in the chart's zodiac and both
    /// divisions, moving at the chart's rate as the grahas do.
    fn placed(
        apogee: Apogee,
        cell: Cell,
        turning: f64,
        zodiac: &ChartZodiac,
        (houses, chalit): (&Bhavas, &Bhavas),
    ) -> LilithPosition {
        let tropical_deg = cell.lon.rem_euclid(360.0);
        let longitude_deg = zodiac.of_tropical(tropical_deg);
        LilithPosition {
            apogee,
            longitude_deg,
            tropical_deg,
            latitude_deg: cell.lat,
            distance_au: cell.dist,
            speed_deg_per_day: cell.lon_speed - turning,
            placement: chalit.place(longitude_deg),
            house: houses.place(longitude_deg),
        }
    }
}

/// One moment at one place, founded.
///
/// ```
/// let foundation = teistro_chart::sample::foundation()?;
/// assert_eq!(foundation.grahas.len(), 9);
/// assert!(foundation.outer.is_empty() && foundation.lilith.is_none());
/// assert_eq!(foundation.houses.madhya.len(), 12);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct ChartFoundation {
    /// The instant.
    pub instant: JulianDay<Utc>,
    /// The place.
    pub place: Place,
    /// What kind of chart this is.
    pub kind: ChartKind,
    /// The day it belongs to, which is not always its civil date.
    pub day: ChartDay,
    /// The zodiac it is measured in.
    pub zodiac: ChartZodiac,
    /// The lagna at the instant, in the chart's zodiac, degrees.
    pub lagna_deg: f64,
    /// The lagna at the sunrise that opened the day: what the arudhas,
    /// the birth timing's proportions and the Lagna dashas measure from,
    /// and for a birth before dawn the previous morning's.
    pub day_lagna_deg: f64,
    /// The bhavas a graha is placed in for "which house is it in".
    pub houses: Bhavas,
    /// The bhavas of the chart's chalit, which is a different question
    /// and often a different answer.
    pub chalit: Bhavas,
    /// When in its day the moment falls, and which planetary hour holds
    /// it.
    pub timing: BirthTiming,
    /// The grahas, in the catalogue's order.
    pub grahas: Vec<GrahaPosition>,
    /// Uranus, Neptune and Pluto, in the catalogue's order, when the chart
    /// was asked to place them ([`OuterPlanets::Placed`]); empty, and left
    /// out of the document, when it was not
    /// (`03-design/western-outer-planets.md`). Beside the nine rather than
    /// among them, because every reader of [`ChartFoundation::grahas`]
    /// counts nine.
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub outer: Vec<GrahaPosition>,
    /// The Black Moon Lilith, when the chart was asked to place it
    /// ([`Carried::lilith`]); absent, and left out of the document, when
    /// it was not (`03-design/lilith.md`).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub lilith: Option<LilithPosition>,
    /// The clock the chart was founded on, read at its instant, for a chart
    /// founded on a zone or on local mean time: each chart of a batch has
    /// its own, since a zone's offset changes (Kathmandu was +05:30 in 1985
    /// and is +05:45 now). Left out for a chart founded on an offset the
    /// caller stated, which the caller already holds
    /// (`03-design/time-and-timezone.md` §3.4).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub clock: Option<ClockReading>,
    /// What the provider and the completion did, for the stamp.
    pub steps: Vec<String>,
}

/// Parts in a sentence, with its verb: `the zodiac is`, `the zodiac and the
/// day are`, `the zodiac, the places and the day are`.
fn listed(parts: &[&str]) -> String {
    match parts.split_last() {
        None => String::new(),
        Some((only, [])) => format!("{only} is"),
        Some((last, rest)) => format!("{} and {last} are", rest.join(", ")),
    }
}

/// The step a foundation stamps with who gave its angles.
const ANGLES_STEP: &str = "angles";

impl ChartFoundation {
    /// Whether its angles are its provider's own reckoning rather than the
    /// sphere's: a classical astronomy that defines them
    /// (`03-design/classical-chart.md` §5), stamped `angles:NATIVE`. Such a
    /// chart's angles cannot be recomputed without that provider.
    ///
    /// ```
    /// let foundation = teistro_chart::sample::foundation()?;
    /// // A modern provider: the sphere gave the angles.
    /// assert!(!foundation.angles_are_the_providers());
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    #[must_use]
    pub fn angles_are_the_providers(&self) -> bool {
        let native = format!("{ANGLES_STEP}:{}", Implementation::Native.key());
        self.steps.contains(&native)
    }

    /// One graha, by name: one of the nine, or an outer planet the chart
    /// placed.
    ///
    /// ```
    /// use teistro_core::catalogue::Graha;
    ///
    /// let foundation = teistro_chart::sample::foundation()?;
    /// assert!(foundation.graha(Graha::Ketu).is_some());
    /// // The outer planets only when the chart was asked to place them.
    /// assert!(foundation.graha(Graha::Uranus).is_none());
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    #[must_use]
    pub fn graha(&self, graha: Graha) -> Option<&GrahaPosition> {
        self.grahas
            .iter()
            .chain(&self.outer)
            .find(|position| position.graha == graha)
    }

    /// The lagna's sign, 0 for Aries.
    ///
    /// ```
    /// let foundation = teistro_chart::sample::foundation()?;
    /// assert_eq!(f64::from(foundation.lagna_sign_index()), (foundation.lagna_deg / 30.0).floor());
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    #[must_use]
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a normalised longitude over thirty is 0 to 11"
    )]
    pub fn lagna_sign_index(&self) -> u8 {
        (self.lagna_deg.rem_euclid(360.0) / 30.0) as u8
    }
}

/// What a foundation was asked for, hashed into its stamp so that two
/// results of the same question can be told apart from two of different
/// ones.
#[derive(serde::Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct Input {
    jd_utc: f64,
    latitude_deg: f64,
    longitude_deg: f64,
    altitude_m: f64,
    kind: &'static str,
    /// Whether the outer planets were asked for; left out when not, so a
    /// chart that does not ask hashes as it always did.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    outer: bool,
    /// Which apogee was asked for as the Black Moon Lilith; left out when
    /// none was, so a chart that does not ask hashes as it always did.
    #[serde(skip_serializing_if = "Option::is_none")]
    lilith: Option<&'static str>,
}

/// The same, for a batch.
#[derive(serde::Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct BatchInput {
    jds_utc: Vec<f64>,
    latitude_deg: f64,
    longitude_deg: f64,
    altitude_m: f64,
    kind: &'static str,
    /// Whether the outer planets were asked for; left out when not, so a
    /// chart that does not ask hashes as it always did.
    #[serde(skip_serializing_if = "core::ops::Not::not")]
    outer: bool,
    /// Which apogee was asked for as the Black Moon Lilith; left out when
    /// none was, so a chart that does not ask hashes as it always did.
    #[serde(skip_serializing_if = "Option::is_none")]
    lilith: Option<&'static str>,
}

/// One event of a transit search ([`Founder::transit_events`]).
///
/// ```
/// use teistro_chart::sample::{self, Sample};
/// use teistro_chart::foundation::TransitEventKind;
/// use teistro_core::catalogue::Graha;
/// use teistro_core::quantity::JulianDay;
/// use teistro_port_ephemeris::Lattice;
///
/// let sample = Sample::new();
/// let founder = sample.founder();
/// let month = (sample::INSTANT, JulianDay::literal(sample::INSTANT.get() + 30.0));
/// let events = founder.transit_events(&sample::place(), &[Graha::Moon], &[Lattice::SIGNS], false, month)?;
/// // The Moon goes once round the twelve signs in a little over 27 days.
/// assert!(events.value.len() >= 12);
/// assert!(matches!(events.value[0].kind, TransitEventKind::Crossing { lattice: 0, .. }));
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransitEvent {
    /// Whose.
    pub graha: Graha,
    /// When.
    pub instant: JulianDay<Utc>,
    /// What.
    pub kind: TransitEventKind,
}

/// What a transit event was.
///
/// ```
/// use teistro_chart::sample::{self, Sample};
/// use teistro_chart::foundation::TransitEventKind;
/// use teistro_core::catalogue::Graha;
/// use teistro_core::quantity::JulianDay;
/// use teistro_port_ephemeris::Lattice;
///
/// let sample = Sample::new();
/// let founder = sample.founder();
/// let month = (sample::INSTANT, JulianDay::literal(sample::INSTANT.get() + 30.0));
/// let events = founder.transit_events(&sample::place(), &[Graha::Sun], &[Lattice::SIGNS], true, month)?;
/// let crossings = events.value.iter().filter(|event| matches!(event.kind, TransitEventKind::Crossing { .. }));
/// // The Sun crosses one sign line a month, and never stands still.
/// assert_eq!(crossings.count(), 1);
/// assert!(events.value.iter().all(|event| !matches!(event.kind, TransitEventKind::Station { .. })));
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransitEventKind {
    /// The graha's longitude reached a line of the `lattice`th lattice.
    Crossing {
        /// Which of the lattices asked for.
        lattice: usize,
        /// The line reached, degrees in the chart's zodiac.
        boundary_deg: f64,
        /// Which way it was passed: falling is a retrograde re-crossing.
        direction: Direction,
    },
    /// The graha stood still in longitude.
    Station {
        /// Which way it turned.
        kind: StationKind,
        /// Where, degrees in the chart's zodiac.
        longitude_deg: f64,
    },
}

/// An exact aspect between two planets found by
/// [`Founder::contact_events`]: their separation reached a multiple of
/// 30°.
///
/// ```
/// use teistro_chart::sample::{self, Sample};
/// use teistro_core::catalogue::Graha;
/// use teistro_core::quantity::JulianDay;
///
/// let sample = Sample::new();
/// let founder = sample.founder();
/// let month = (sample::INSTANT, JulianDay::literal(sample::INSTANT.get() + 30.0));
/// let ahead = founder.contact_events(&sample::place(), &[Graha::Moon, Graha::Sun], &[], month)?;
/// // The Moon gains a sign's width on the Sun about every two and a half days.
/// assert!(ahead.value.contacts.len() >= 11);
/// assert!(ahead.value.contacts.iter().all(|contact| (contact.separation_deg / 30.0).fract().abs() < 1e-6 || (contact.separation_deg / 30.0).fract() > 1.0 - 1e-6));
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactEvent {
    /// The two, in the order asked.
    pub planets: [Graha; 2],
    /// When.
    pub instant: JulianDay<Utc>,
    /// The first's longitude less the second's there, degrees in `[0,
    /// 360)`: the multiple of 30° reached.
    pub separation_deg: f64,
}

/// What lies ahead of a figure ([`Founder::contact_events`]).
///
/// ```
/// use teistro_chart::foundation::ContactEvents;
///
/// let nothing = ContactEvents::default();
/// assert!(nothing.contacts.is_empty() && nothing.stations.is_empty());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContactEvents {
    /// Every contact, in time order.
    pub contacts: Vec<ContactEvent>,
    /// Every station of the planets asked after, in time order, each a
    /// [`TransitEventKind::Station`].
    pub stations: Vec<TransitEvent>,
}

/// The nine grahas, the outer planets and the Lilith a chart was asked
/// for, and the steps that placed them.
type Placed = (
    Vec<GrahaPosition>,
    Vec<GrahaPosition>,
    Option<LilithPosition>,
    Vec<String>,
);

/// The bodies a chart asks the provider for, and the graha each answers
/// for.
///
/// Rahu is whichever node `frame.node` names; Ketu is not asked for,
/// because no body is Ketu — it is Rahu's opposite point in the same
/// frame (`05-testing/01-golden-vectors.md`, entry 6).
///
/// ```
/// use teistro_chart::{foundation, sample};
///
/// let bodies = foundation::bodies_of(&sample::resolved().settings);
/// // Eight bodies for nine grahas: Ketu is Rahu turned.
/// assert_eq!(bodies.len(), 8);
/// ```
#[must_use]
pub fn bodies_of(settings: &Settings) -> Vec<Body> {
    [
        Graha::Sun,
        Graha::Moon,
        Graha::Mars,
        Graha::Mercury,
        Graha::Jupiter,
        Graha::Venus,
        Graha::Saturn,
        Graha::Rahu,
    ]
    .into_iter()
    .filter_map(|graha| body_of(graha, settings).map(|(body, _)| body))
    .collect()
}

/// The outer planets a chart places when asked, in the catalogue's order.
///
/// ```
/// use teistro_chart::foundation::OUTER;
/// use teistro_core::catalogue::Graha;
///
/// assert_eq!(OUTER[0], Graha::Uranus);
/// ```
pub const OUTER: [Graha; 3] = [Graha::Uranus, Graha::Neptune, Graha::Pluto];

/// Whether a chart places the outer planets beside the nine
/// (`03-design/western-outer-planets.md`).
///
/// ```
/// use teistro_chart::foundation::OuterPlanets;
///
/// assert_eq!(OuterPlanets::default(), OuterPlanets::Left);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OuterPlanets {
    /// The nine alone, as every chart was before.
    #[default]
    Left,
    /// Uranus, Neptune and Pluto as well, in [`ChartFoundation::outer`].
    Placed,
}

/// What a chart places beside the nine when asked: the outer planets and
/// the Black Moon Lilith. The default asks for neither, which is the
/// chart every chart was before either existed, to the byte and to the
/// hash.
///
/// ```
/// use teistro_chart::foundation::{Apogee, Carried, OuterPlanets};
///
/// let western = Carried {
///     outer: OuterPlanets::Placed,
///     lilith: Some(Apogee::Mean),
/// };
/// assert_ne!(western, Carried::default());
/// assert_eq!(Carried::default().lilith, None);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Carried {
    /// Whether Uranus, Neptune and Pluto are placed.
    pub outer: OuterPlanets,
    /// Which lunar apogee is placed as the Black Moon Lilith, if any, in
    /// [`ChartFoundation::lilith`] (`03-design/lilith.md`).
    pub lilith: Option<Apogee>,
}

/// The body a graha is read from, and how far to turn it: Ketu is the
/// node the settings name turned half a circle, and every other graha is
/// its own body unturned. The one place a graha names its body, so a
/// search reaches the outer planets as it reaches the seven.
///
/// ```
/// use teistro_chart::{foundation, sample};
/// use teistro_core::catalogue::Graha;
///
/// let settings = sample::resolved().settings;
/// let (rahu, unturned) = foundation::body_of(Graha::Rahu, &settings).ok_or("Rahu is placed")?;
/// let (ketu, turned) = foundation::body_of(Graha::Ketu, &settings).ok_or("Ketu is placed")?;
/// assert_eq!((rahu, unturned, turned), (ketu, 0.0, 180.0));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn body_of(graha: Graha, settings: &Settings) -> Option<(Body, f64)> {
    let node = if settings.frame.node == Node::True {
        Body::TrueNode
    } else {
        Body::MeanNode
    };
    Some(match graha {
        Graha::Sun => (Body::Sun, 0.0),
        Graha::Moon => (Body::Moon, 0.0),
        Graha::Mars => (Body::Mars, 0.0),
        Graha::Mercury => (Body::Mercury, 0.0),
        Graha::Jupiter => (Body::Jupiter, 0.0),
        Graha::Venus => (Body::Venus, 0.0),
        Graha::Saturn => (Body::Saturn, 0.0),
        Graha::Rahu => (node, 0.0),
        Graha::Ketu => (node, 180.0),
        Graha::Uranus => (Body::Uranus, 0.0),
        Graha::Neptune => (Body::Neptune, 0.0),
        Graha::Pluto => (Body::Pluto, 0.0),
        _ => return None,
    })
}

/// Founds charts: one construction, many moments.
///
/// Batch is the primary shape (principle 5), so the service is built once
/// with the provider and the settings and then asked for as many
/// foundations as are wanted; [`Founder::found_one`] is the convenience
/// over it and not the other way round.
///
/// ```
/// use teistro_chart::sample::{self, Sample};
/// use teistro_core::catalogue::ChartKind;
///
/// let sample = Sample::new();
/// let founder = sample.founder();
/// let chart = founder.found_one(sample::INSTANT, &sample::place(), ChartKind::Natal)?;
/// assert_eq!(chart.value.kind, ChartKind::Natal);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
pub struct Founder<'a, P: EphemerisProvider + ?Sized> {
    provider: &'a P,
    resolved: &'a Resolved,
    model: &'a dyn SolarModel,
    calendar: &'a dyn CalendarSystem,
    clock: &'a dyn LocalClock,
    precession: PrecessionModel,
    delta_t: DeltaTModel,
    /// Whether the provider defines the angles, decided once: a founding
    /// asks at every cusp set and every Lagna, and deciding each time
    /// read the provider's capabilities at each.
    angles_defined: Result<bool, Error>,
}

impl<P: EphemerisProvider + ?Sized> core::fmt::Debug for Founder<'_, P> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Founder")
            .field("model", &self.model.describe())
            .field("precession", &self.precession)
            .finish_non_exhaustive()
    }
}

impl<'a, P: EphemerisProvider + ?Sized> Founder<'a, P> {
    /// A founder over a provider, a solar model for the day's arcs, a
    /// calendar and a clock.
    ///
    /// ```
    /// use teistro_astro::delta_t::DeltaTModel;
    /// use teistro_astro::precession::PrecessionModel;
    /// use teistro_calendar::Gregorian;
    /// use teistro_calendar::solar::drik::DrikSun;
    /// use teistro_chart::foundation::Founder;
    /// use teistro_chart::sample;
    /// use teistro_core::catalogue::{Ayanamsha, ChartKind};
    /// use teistro_core::time::UtcOffset;
    /// use teistro_port_ephemeris::TestProvider;
    ///
    /// let provider = TestProvider::new();
    /// let resolved = sample::resolved();
    /// let settings = &resolved.settings;
    /// let sun = DrikSun::new(&provider, Ayanamsha::Lahiri, settings.day.sunrise, settings.provider.overrides, DeltaTModel::default());
    /// let nepal = UtcOffset::literal(5, 45, 0);
    /// let founder = Founder::new(
    ///     &provider,
    ///     &resolved,
    ///     &sun,
    ///     &Gregorian,
    ///     &nepal,
    ///     PrecessionModel::default(),
    ///     DeltaTModel::default(),
    /// );
    /// let chart = founder.found_one(sample::INSTANT, &sample::place(), ChartKind::Natal)?;
    /// assert_eq!(chart.value, sample::foundation()?);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    pub fn new(
        provider: &'a P,
        resolved: &'a Resolved,
        model: &'a dyn SolarModel,
        calendar: &'a dyn CalendarSystem,
        clock: &'a dyn LocalClock,
        precession: PrecessionModel,
        delta_t: DeltaTModel,
    ) -> Founder<'a, P> {
        let angles_defined =
            Completion::new(provider, resolved.settings.provider.overrides, delta_t)
                .defines(Overrides::ANGLES, "angles")
                .map_err(Error::from);
        Founder {
            provider,
            resolved,
            model,
            calendar,
            clock,
            precession,
            delta_t,
            angles_defined,
        }
    }

    /// The resolved settings every part reads.
    const fn settings(&self) -> &Settings {
        &self.resolved.settings
    }

    /// Founds one chart.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::catalogue::ChartKind;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let chart = founder.found_one(sample::INSTANT, &sample::place(), ChartKind::Natal)?;
    /// // The answer carries its stamp, naming the profile it was founded under.
    /// assert_eq!(chart.provenance.profile, sample.resolved().profile.as_str());
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The day's own refusals (a polar day under `UNDEFINED`, a date the
    /// calendar lacks), an ayanamsha the catalogue cannot evaluate at the
    /// instant, a provider that cannot answer for the instant or a body,
    /// or a house system that cannot be built and has no substitute under
    /// the profile's polar policy.
    pub fn found_one(
        &self,
        instant: JulianDay<Utc>,
        place: &Place,
        kind: ChartKind,
    ) -> Result<Envelope<ChartFoundation>, Error> {
        let chart = self.value(instant, place, kind, Carried::default())?;
        let provenance = self.provenance(&chart);
        Ok(Envelope::new(chart, provenance))
    }

    /// The foundation without its stamp, which the batch shares.
    fn value(
        &self,
        instant: JulianDay<Utc>,
        place: &Place,
        kind: ChartKind,
        carried: Carried,
    ) -> Result<ChartFoundation, Error> {
        let ut1 = JulianDay::<Ut1>::literal(instant.get());
        let (tt, _) = tt_of(ut1, self.delta_t)?;
        let completion = self.completion();
        let (zodiac, turning, zodiac_from) = self.zodiac(&completion, tt)?;
        let day = self.day_at(instant, place)?;

        // Two divisions, each read the way its own system is read. The
        // chalit is built from the cusps of the system it *reads*, which
        // for Sripati is Porphyry's.
        let placement = self.settings().houses.placement_system;
        let (cusps, built) = self.cusps(placement, ut1, tt, place, &zodiac)?;
        let houses = Bhavas::of(Chalit::of(built), &cusps);
        let chalit = self.chalit(ut1, tt, place, &zodiac)?;

        let lagna_deg = self.lagna(ut1, tt, place, &zodiac)?;
        let day_ut1 = JulianDay::<Ut1>::literal(day.lagna_sunrise().get());
        let (day_tt, _) = tt_of(day_ut1, self.delta_t)?;
        let day_lagna_deg = self.lagna(day_ut1, day_tt, place, &zodiac)?;

        let timing = self.timing(&day, instant)?;
        let (grahas, outer, lilith, mut steps) = self.grahas(
            &completion,
            ut1,
            place,
            (&zodiac, turning),
            (&houses, &chalit),
            carried,
        )?;
        steps.push(format!("zodiac:{}", zodiac_from.key()));
        let angles_from = if self.defined_angles(ut1, place)?.is_some() {
            Implementation::Native
        } else {
            Implementation::Sdk
        };
        steps.push(format!("{ANGLES_STEP}:{}", angles_from.key()));
        let day_from = if self.model.defines_sunrise() {
            Implementation::Native
        } else {
            Implementation::Sdk
        };
        steps.push(format!("day:{}", day_from.key()));
        Ok(ChartFoundation {
            instant,
            place: *place,
            kind,
            day,
            zodiac,
            lagna_deg,
            day_lagna_deg,
            houses,
            chalit,
            timing,
            grahas,
            outer,
            lilith,
            clock: Some(self.clock.reading(instant))
                .filter(|clock| clock.source != ZoneSource::Manual),
            steps,
        })
    }

    /// Where in its day the moment falls, and which hora holds it.
    ///
    /// Both are measured over the arc of the day the chart belongs to,
    /// so a birth before dawn is counted from the previous morning's
    /// sunrise, which is what the corpus records.
    fn timing(&self, day: &ChartDay, instant: JulianDay<Utc>) -> Result<BirthTiming, Error> {
        let ghati_reckoning = self.settings().day.ghati_reckoning;
        let hora_reckoning = self.settings().day.hora_reckoning;
        Ok(BirthTiming {
            ishtakaal: ghati::ghati_pala(&day.day, instant, ghati_reckoning.try_into()?)?,
            ghati_reckoning,
            hora: hora::hora_at(&day.day, instant, hora_reckoning.try_into()?)?,
            hora_reckoning,
        })
    }

    /// What produced a foundation, stamped as every result of the SDK is.
    ///
    /// The provider's own stamp comes from the completion that answered,
    /// so a foundation says which ephemeris placed its grahas, in which
    /// frame, and which steps the SDK completed itself.
    fn provenance(&self, chart: &ChartFoundation) -> Provenance {
        self.stamp(
            content_hash(&Input {
                jd_utc: chart.instant.get(),
                latitude_deg: chart.place.latitude.get(),
                longitude_deg: chart.place.longitude.get(),
                altitude_m: chart.place.altitude.get(),
                kind: chart.kind.key(),
                outer: !chart.outer.is_empty(),
                lilith: chart.lilith.map(|at| at.apogee.key()),
            }),
            chart.zodiac.request,
            chart.steps.clone(),
            Some(chart.instant),
        )
    }

    /// The stamp over an input, the frame the provider was asked in and
    /// the steps that answered: what a foundation and the grahas' places
    /// alone ([`Founder::longitudes`]) both say of themselves.
    ///
    /// Delta T is stated at `at`, the first instant the answer was
    /// computed at, when it has one.
    fn stamp(
        &self,
        input_hash: Hash,
        frame: Frame,
        steps: Vec<String>,
        at: Option<JulianDay<Utc>>,
    ) -> Provenance {
        let mut provenance = self.resolved.provenance(
            Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version::new(0, 0, 0)),
            input_hash,
        );
        provenance.deviation = self.deviation(&steps);
        provenance.provider = self.provider.capabilities().identity.stamp(frame, steps);
        self.placing().stamp_time(
            &mut provenance.time,
            at.map(|at| JulianDay::<Ut1>::literal(at.get())),
        );
        provenance.time.leap_table = teistro_time::leap::version().to_string();
        provenance
    }

    /// What a classical astronomy defined of a chart, where it defined
    /// anything: the envelope's `deviation`, so a reader of a stored chart
    /// can tell the text's chart from a modern one without the provider.
    fn deviation(&self, steps: &[String]) -> Option<Deviation> {
        const PARTS: [(&str, &str); 4] = [
            ("zodiac", "the zodiac"),
            ("corrections", "the places"),
            (ANGLES_STEP, "the angles"),
            ("day", "the day"),
        ];
        let capabilities = self.provider.capabilities();
        if capabilities.astronomy != Astronomy::Classical {
            return None;
        }
        let native = Implementation::Native.key();
        let defined: Vec<&str> = PARTS
            .iter()
            .filter(|(step, _)| steps.contains(&format!("{step}:{native}")))
            .map(|(_, part)| *part)
            .collect();
        (!defined.is_empty()).then(|| Deviation {
            model: capabilities.identity.name.to_uppercase().replace('-', "_"),
            detail: format!("{} the provider's own", listed(&defined)),
        })
    }

    /// Founds many charts at one place, sharing the settings and the
    /// solar model.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::catalogue::ChartKind;
    /// use teistro_core::quantity::JulianDay;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let hourly: Vec<_> = (0..3).map(|hour| JulianDay::literal(sample::INSTANT.get() + f64::from(hour) / 24.0)).collect();
    /// let charts = founder.found(&hourly, &sample::place(), ChartKind::Natal)?;
    /// assert_eq!(charts.value.len(), 3);
    /// assert_eq!(charts.value[0], sample::foundation()?);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::found_one`], on the first instant that refuses.
    pub fn found(
        &self,
        instants: &[JulianDay<Utc>],
        place: &Place,
        kind: ChartKind,
    ) -> Result<Envelope<Vec<ChartFoundation>>, Error> {
        self.found_with(instants, place, kind, OuterPlanets::Left)
    }

    /// [`Founder::found`], placing the outer planets beside the nine when
    /// asked, in the same request to the provider.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_chart::foundation::OuterPlanets;
    /// use teistro_core::catalogue::ChartKind;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let charts = founder.found_with(&[sample::INSTANT], &sample::place(), ChartKind::Natal, OuterPlanets::Placed)?;
    /// assert_eq!(charts.value[0].outer.len(), 3);
    /// assert_eq!(charts.value[0].grahas.len(), 9);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::found`], and a provider that cannot place an outer
    /// planet asked for.
    pub fn found_with(
        &self,
        instants: &[JulianDay<Utc>],
        place: &Place,
        kind: ChartKind,
        outer: OuterPlanets,
    ) -> Result<Envelope<Vec<ChartFoundation>>, Error> {
        self.found_carrying(
            instants,
            place,
            kind,
            Carried {
                outer,
                lilith: None,
            },
        )
    }

    /// [`Founder::found`], placing what `carried` asks for beside the
    /// nine — the outer planets, the Black Moon Lilith — in the same
    /// request to the provider (`03-design/lilith.md`).
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_chart::foundation::{Apogee, Carried, OuterPlanets};
    /// use teistro_core::catalogue::ChartKind;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let outer = Carried { outer: OuterPlanets::Placed, lilith: None };
    /// let charts = founder.found_carrying(&[sample::INSTANT], &sample::place(), ChartKind::Natal, outer)?;
    /// assert_eq!(charts.value[0].outer.len(), 3);
    /// // The test provider computes no lunar apogee, and says so by name.
    /// let lilith = Carried { outer: OuterPlanets::Left, lilith: Some(Apogee::Mean) };
    /// let refused = founder.found_carrying(&[sample::INSTANT], &sample::place(), ChartKind::Natal, lilith);
    /// assert_eq!(refused.unwrap_err().field(), Some("lilith"));
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::found_with`]; and `UNSUPPORTED` on `lilith`, naming
    /// the apogee, when the provider cannot place the one asked for.
    pub fn found_carrying(
        &self,
        instants: &[JulianDay<Utc>],
        place: &Place,
        kind: ChartKind,
        carried: Carried,
    ) -> Result<Envelope<Vec<ChartFoundation>>, Error> {
        let charts: Vec<ChartFoundation> = instants
            .iter()
            .map(|instant| self.value(*instant, place, kind, carried))
            .collect::<Result<_, _>>()?;
        // One stamp over the batch: the settings, the provider and the
        // steps are the same for every chart in it, and the input hash is
        // of the whole request rather than of one instant.
        let mut provenance = charts.first().map_or_else(
            || self.empty_provenance(place, kind),
            |first| self.provenance(first),
        );
        provenance.input_hash = content_hash(&BatchInput {
            jds_utc: instants.iter().map(|jd| jd.get()).collect(),
            latitude_deg: place.latitude.get(),
            longitude_deg: place.longitude.get(),
            altitude_m: place.altitude.get(),
            kind: kind.key(),
            outer: carried.outer == OuterPlanets::Placed,
            lilith: carried.lilith.map(Apogee::key),
        });
        Ok(Envelope::new(charts, provenance))
    }

    /// The nine grahas' places at many instants, **without founding the
    /// charts**: each row their longitudes in the chart's zodiac, indexed
    /// by the graha (the Sun at 0 to Ketu at 8), and each equal to the bit
    /// to what a chart founded at that instant would place.
    ///
    /// What asks only where the grahas stand — gochar over a year of days,
    /// a transit calendar — pays for no day, houses or lagna, and asks the
    /// provider for every instant in one request rather than one each
    /// (`03-design/gochar.md` §6). The stamp's steps say what was done, so
    /// they name no day or angles.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::catalogue::Graha;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let rows = founder.longitudes(&[sample::INSTANT], &sample::place())?;
    /// let foundation = sample::foundation()?;
    /// let moon = foundation.graha(Graha::Moon).ok_or("placed")?;
    /// // To the bit what the founded chart places.
    /// assert_eq!(rows.value[0][1], moon.longitude_deg);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::found_one`]'s zodiac and places: an ayanamsha the
    /// catalogue cannot evaluate at an instant, or a provider that cannot
    /// place a graha.
    pub fn longitudes(
        &self,
        instants: &[JulianDay<Utc>],
        place: &Place,
    ) -> Result<Envelope<Vec<[f64; 9]>>, Error> {
        let completion = self.placing();
        let mut jds = Vec::with_capacity(instants.len());
        let mut zodiacs = Vec::with_capacity(instants.len());
        let mut zodiac_from = Implementation::Sdk;
        for instant in instants {
            let ut1 = JulianDay::<Ut1>::literal(instant.get());
            let (tt, _) = tt_of(ut1, self.delta_t)?;
            let (zodiac, _, from) = self.zodiac(&completion, tt)?;
            jds.push(ut1.get());
            zodiacs.push(zodiac);
            zodiac_from = from;
        }
        let input_hash = content_hash(&BatchInput {
            jds_utc: instants.iter().map(|jd| jd.get()).collect(),
            latitude_deg: place.latitude.get(),
            longitude_deg: place.longitude.get(),
            altitude_m: place.altitude.get(),
            kind: "LONGITUDES",
            outer: false,
            lilith: None,
        });
        let Some(first) = zodiacs.first() else {
            return Ok(Envelope::new(
                Vec::new(),
                self.stamp(input_hash, sign_frame(self.settings())?, Vec::new(), None),
            ));
        };
        let bodies = bodies_of(self.settings());
        let mut request = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, first.request);
        if first.needs_observer() {
            request.observer = Some(*place);
        }
        let completed: Completed = self.madhyama(completion.positions(&request)?, &request)?;
        let mut rows = Vec::with_capacity(zodiacs.len());
        for (row, zodiac) in zodiacs.iter().enumerate() {
            let mut places = [0.0; 9];
            let mut rahu_tropical = None;
            for (index, body) in bodies.iter().enumerate() {
                let cell = placed_cell(&completed, row, index, *body)?;
                let graha = body
                    .graha()
                    .ok_or_else(|| Error::internal(format!("{} is not a graha", body.key())))?;
                // As `Founder::position` reduces it, so the places agree to
                // the bit.
                let tropical = cell.lon.rem_euclid(360.0);
                if graha == Graha::Rahu {
                    rahu_tropical = Some(tropical);
                }
                if let Some(slot) = places.get_mut(graha as usize) {
                    *slot = zodiac.of_tropical(tropical);
                }
            }
            // Ketu as `Founder::grahas` places it: Rahu's opposite point.
            let rahu = rahu_tropical.ok_or_else(|| Error::internal("no node was placed"))?;
            if let Some(slot) = places.get_mut(Graha::Ketu as usize) {
                *slot = zodiac.of_tropical((rahu + 180.0).rem_euclid(360.0));
            }
            rows.push(places);
        }
        let mut steps = completed.step_keys();
        steps.push(format!("zodiac:{}", zodiac_from.key()));
        Ok(Envelope::new(
            rows,
            self.stamp(input_hash, first.request, steps, instants.first().copied()),
        ))
    }

    /// Some grahas' longitudes at one instant, in a zodiac the caller
    /// holds, unstamped: what a caller judging thousands of instants of one
    /// chart's sky needs, where [`Founder::longitudes`] would place all
    /// nine and seal each answer.
    ///
    /// The zodiac is taken rather than computed at the instant, as for
    /// [`Founder::ascendant_at`]: a chart is measured in one ayanamsha
    /// throughout. Ketu is Rahu's opposite point, as the founding places
    /// it.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::catalogue::Graha;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let foundation = sample::foundation()?;
    /// let nodes = founder.longitudes_in(sample::INSTANT, &sample::place(), &foundation.zodiac, &[Graha::Rahu, Graha::Ketu])?;
    /// assert!(((nodes[0] - nodes[1]).rem_euclid(360.0) - 180.0).abs() < 1e-9);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// An instant outside the Delta T model's range, a graha the settings
    /// do not place, or a provider that cannot place one.
    pub fn longitudes_in(
        &self,
        at: JulianDay<Utc>,
        place: &Place,
        zodiac: &ChartZodiac,
        grahas: &[Graha],
    ) -> Result<Vec<f64>, Error> {
        let completion = self.placing();
        let ut1 = JulianDay::<Ut1>::literal(at.get());
        let asked: Vec<(Graha, Body)> = grahas
            .iter()
            .map(|&graha| {
                let placed = if graha == Graha::Ketu {
                    Graha::Rahu
                } else {
                    graha
                };
                body_of(placed, self.settings())
                    .map(|(body, _)| (graha, body))
                    .ok_or_else(|| {
                        Error::unsupported(format!("the settings place no {}", graha.key()))
                            .with_field("grahas")
                    })
            })
            .collect::<Result<_, Error>>()?;
        let bodies: Vec<Body> = asked.iter().map(|&(_, body)| body).collect();
        let jds = [ut1.get()];
        let mut request = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, zodiac.request);
        if zodiac.needs_observer() {
            request.observer = Some(*place);
        }
        let completed: Completed = self.madhyama(completion.positions(&request)?, &request)?;
        asked
            .iter()
            .enumerate()
            .map(|(index, &(graha, body))| {
                let cell = placed_cell(&completed, 0, index, body)?;
                let tropical = cell.lon.rem_euclid(360.0);
                let tropical = if graha == Graha::Ketu {
                    (tropical + 180.0).rem_euclid(360.0)
                } else {
                    tropical
                };
                Ok(zodiac.of_tropical(tropical))
            })
            .collect()
    }

    /// Some grahas' declinations at many instants, unstamped: each row the
    /// asked grahas' distances from the equator, degrees north, in their
    /// order. Each is turned from the tropical longitude and ecliptic
    /// latitude a chart founded there would place, by the true obliquity
    /// its angles carry, so it is the declination that chart's reading
    /// gives; Ketu is Rahu's opposite point, its latitude turned too. One
    /// request asks for every instant.
    ///
    /// The zodiac is taken, as [`Founder::longitudes_in`] takes it, for
    /// the frame the provider is asked in; a declination does not depend
    /// on it.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::catalogue::Graha;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let foundation = sample::foundation()?;
    /// let rows = founder.declinations_at(&[sample::INSTANT], &sample::place(), &foundation.zodiac, &[Graha::Sun])?;
    /// // No further from the equator than the ecliptic's tilt and a little latitude.
    /// assert!(rows[0][0].abs() < 24.5);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// An instant outside the Delta T model's range, a graha the settings
    /// do not place, or a provider that cannot place one.
    pub fn declinations_at(
        &self,
        instants: &[JulianDay<Utc>],
        place: &Place,
        zodiac: &ChartZodiac,
        grahas: &[Graha],
    ) -> Result<Vec<Vec<f64>>, Error> {
        let asked: Vec<(Body, f64)> = grahas
            .iter()
            .map(|&graha| {
                body_of(graha, self.settings()).ok_or_else(|| {
                    Error::unsupported(format!("the settings place no {}", graha.key()))
                        .with_field("grahas")
                })
            })
            .collect::<Result<_, Error>>()?;
        let mut jds = Vec::with_capacity(instants.len());
        let mut obliquities = Vec::with_capacity(instants.len());
        for instant in instants {
            let ut1 = JulianDay::<Ut1>::literal(instant.get());
            let (tt, _) = tt_of(ut1, self.delta_t)?;
            jds.push(ut1.get());
            obliquities.push(teistro_astro::sky::obliquity(tt).true_deg);
        }
        let bodies: Vec<Body> = asked.iter().map(|&(body, _)| body).collect();
        let mut request = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, zodiac.request);
        if zodiac.needs_observer() {
            request.observer = Some(*place);
        }
        let completed: Completed = self.madhyama(self.placing().positions(&request)?, &request)?;
        obliquities
            .iter()
            .enumerate()
            .map(|(row, &obliquity)| {
                asked
                    .iter()
                    .enumerate()
                    .map(|(index, &(body, turn))| {
                        let cell = placed_cell(&completed, row, index, body)?;
                        // Turned half a circle, a point's latitude turns
                        // with it, as the founding places Ketu.
                        let (longitude, latitude) = if turn == 0.0 {
                            (cell.lon, cell.lat)
                        } else {
                            (cell.lon + turn, -cell.lat)
                        };
                        Ok(declination_deg(
                            longitude.rem_euclid(360.0),
                            latitude,
                            obliquity,
                        ))
                    })
                    .collect()
            })
            .collect()
    }

    /// Every crossing of the grahas' longitudes over `lattices`, and every
    /// station when asked, between two instants: the events a transit hit
    /// list reads (`03-design/transit-hit-list.md`), in time order and each
    /// named by its graha and lattice.
    ///
    /// Read in the **chart's** zodiac — the settings' ayanamsha on its
    /// basis, nutated under `TRUE` — so a crossing's sign is the one a
    /// chart founded there would give, and not a frame's mean-ayanamsha
    /// reading 18″ away. Ketu, always Rahu's opposite point, is Rahu's
    /// search on its lattice turned half a circle, not a second one.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::catalogue::Graha;
    /// use teistro_core::quantity::JulianDay;
    /// use teistro_port_ephemeris::Lattice;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let month = (sample::INSTANT, JulianDay::literal(sample::INSTANT.get() + 30.0));
    /// let events = founder.transit_events(&sample::place(), &[Graha::Moon], &[Lattice::NAKSHATRAS], false, month)?;
    /// // Every star of the twenty-seven, and a few again.
    /// assert!(events.value.len() >= 27);
    /// assert!(events.value.windows(2).all(|pair| pair[0].instant.get() <= pair[1].instant.get()));
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The search's own: a window that does not run forward, or a provider
    /// that cannot place a body inside it.
    pub fn transit_events(
        &self,
        place: &Place,
        grahas: &[Graha],
        lattices: &[Lattice],
        stations: bool,
        (from, to): (JulianDay<Utc>, JulianDay<Utc>),
    ) -> Result<Envelope<Vec<TransitEvent>>, Error> {
        let (start, end) = (
            JulianDay::<Ut1>::literal(from.get()),
            JulianDay::<Ut1>::literal(to.get()),
        );
        let (events, frame) = self.searching(place, from, |source| {
            let mut events = Vec::new();
            for graha in grahas {
                // Ketu is Rahu turned half a circle.
                let (body, turned) = body_of(*graha, self.settings()).ok_or_else(|| {
                    Error::invalid_arg(format!("{} has no transit to search", graha.key()))
                        .with_field("grahas")
                })?;
                // One scan of the graha's longitude, tested against every
                // lattice at each sample: the signs, the nakshatras and every
                // natal point's aspects cost one walk over the window.
                let mut shifted = lattices.iter().map(|lattice| Lattice {
                    origin_deg: lattice.origin_deg - turned,
                    step_deg: lattice.step_deg,
                });
                let crossings = match shifted.next() {
                    Some(first) => Search::each(source, Quantity::Longitude(body), first, shifted)
                        .between_each(start, end)?,
                    None => Vec::new(),
                };
                for (index, found) in crossings.into_iter().enumerate() {
                    for event in found {
                        events.push(TransitEvent {
                            graha: *graha,
                            instant: JulianDay::<Utc>::literal(event.instant.get()),
                            kind: TransitEventKind::Crossing {
                                lattice: index,
                                boundary_deg: (event.boundary_deg + turned).rem_euclid(360.0),
                                direction: event.direction,
                            },
                        });
                    }
                }
                if stations {
                    for station in teistro_astro::events::stations(source, body, start, end, 1e-6)?
                    {
                        events.push(TransitEvent {
                            graha: *graha,
                            instant: JulianDay::<Utc>::literal(station.instant.get()),
                            kind: TransitEventKind::Station {
                                kind: station.kind,
                                longitude_deg: (station.longitude_deg + turned).rem_euclid(360.0),
                            },
                        });
                    }
                }
            }
            events.sort_by(|a, b| a.instant.get().total_cmp(&b.instant.get()));
            Ok(events)
        })?;
        Ok(self.searched(events, place, (from, to), "TRANSIT_EVENTS", frame))
    }

    /// Every instant the Moon's elongation from the Sun — the Moon's
    /// longitude less the Sun's — reaches a line of `lattices`, between
    /// two instants: the lunar phases and a chart's phase returns a
    /// transit hit list reads (`03-design/transit-hit-list.md` §7), in time
    /// order, each a [`TransitEventKind::Crossing`] of the Moon naming its
    /// lattice.
    ///
    /// The quantity is the tithi's (`Quantity::ELONGATION`) and the search
    /// the one a tithi's ends are found by, all the lattices tested against
    /// one scan. It is read as [`Founder::transit_events`] reads a
    /// longitude, in the chart's frame: the same in any zodiac, since the
    /// ayanamsha cancels, and seen from `place` under a topocentric
    /// profile, as the charts are.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::quantity::JulianDay;
    /// use teistro_port_ephemeris::Lattice;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let month = (sample::INSTANT, JulianDay::literal(sample::INSTANT.get() + 30.0));
    /// let tithis = founder.elongation_events(&sample::place(), &[Lattice::TITHIS], month)?;
    /// // About one tithi ends a day.
    /// assert!((25..=35).contains(&tithis.value.len()));
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// The search's own: a window that does not run forward, or a provider
    /// that cannot place the Sun or the Moon inside it.
    pub fn elongation_events(
        &self,
        place: &Place,
        lattices: &[Lattice],
        (from, to): (JulianDay<Utc>, JulianDay<Utc>),
    ) -> Result<Envelope<Vec<TransitEvent>>, Error> {
        let (start, end) = (
            JulianDay::<Ut1>::literal(from.get()),
            JulianDay::<Ut1>::literal(to.get()),
        );
        let (events, frame) = self.searching(place, from, |source| {
            let mut lattices = lattices.iter().copied();
            let Some(first) = lattices.next() else {
                return Ok(Vec::new());
            };
            let crossings = Search::each(source, Quantity::ELONGATION, first, lattices)
                .between_each(start, end)?;
            let mut events = Vec::new();
            for (index, found) in crossings.into_iter().enumerate() {
                for event in found {
                    events.push(TransitEvent {
                        graha: Graha::Moon,
                        instant: JulianDay::<Utc>::literal(event.instant.get()),
                        kind: TransitEventKind::Crossing {
                            lattice: index,
                            boundary_deg: event.boundary_deg.rem_euclid(360.0),
                            direction: event.direction,
                        },
                    });
                }
            }
            events.sort_by(|a, b| a.instant.get().total_cmp(&b.instant.get()));
            Ok(events)
        })?;
        Ok(self.searched(events, place, (from, to), "ELONGATION_EVENTS", frame))
    }

    /// Every instant two of `planets` stand a multiple of 30° apart, and
    /// every station of each of `stations_of`,
    /// between two instants: what lies ahead of a horary figure
    /// (`03-design/hellenistic-perfection.md`). Each pair's separation is
    /// scanned once over the lattice, so the semisextiles and quincunxes
    /// come too, for the reader to keep or drop; a station is a
    /// [`TransitEventKind::Station`].
    ///
    /// Read in the chart's zodiac, as [`Founder::transit_events`] reads
    /// it: a separation is the same in any zodiac, a station's longitude
    /// is not.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::catalogue::Graha;
    /// use teistro_core::quantity::JulianDay;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let month = (sample::INSTANT, JulianDay::literal(sample::INSTANT.get() + 30.0));
    /// let ahead = founder.contact_events(&sample::place(), &[Graha::Sun, Graha::Moon], &[Graha::Sun], month)?;
    /// assert!(!ahead.value.contacts.is_empty());
    /// assert!(ahead.value.stations.is_empty());
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A planet outside the seven, named `planets`; and the search's own,
    /// as [`Founder::transit_events`].
    pub fn contact_events(
        &self,
        place: &Place,
        planets: &[Graha],
        stations_of: &[Graha],
        (from, to): (JulianDay<Utc>, JulianDay<Utc>),
    ) -> Result<Envelope<ContactEvents>, Error> {
        let body = |graha: Graha| -> Result<Body, Error> {
            match graha {
                Graha::Rahu | Graha::Ketu => None,
                other if OUTER.contains(&other) => None,
                other => body_of(other, self.settings()).map(|(body, _)| body),
            }
            .ok_or_else(|| {
                Error::invalid_arg(format!("{} is not one of the seven", graha.key()))
                    .with_field("planets")
            })
        };
        let (start, end) = (
            JulianDay::<Ut1>::literal(from.get()),
            JulianDay::<Ut1>::literal(to.get()),
        );
        let pairs: Vec<[(Graha, Body, f64); 2]> = planets
            .iter()
            .enumerate()
            .flat_map(|(k, &first)| {
                planets
                    .iter()
                    .skip(k + 1)
                    .map(move |&second| (first, second))
            })
            .map(|(first, second)| Ok([(first, body(first)?, 0.0), (second, body(second)?, 0.0)]))
            .collect::<Result<_, Error>>()?;
        let (found, frame) = self.searching(place, from, |source| {
            let mut found = ContactEvents {
                contacts: pair_crossings(source, &pairs, 30.0, (start, end))?,
                stations: Vec::new(),
            };
            for &graha in stations_of {
                for station in
                    teistro_astro::events::stations(source, body(graha)?, start, end, 1e-6)?
                {
                    found.stations.push(TransitEvent {
                        graha,
                        instant: JulianDay::<Utc>::literal(station.instant.get()),
                        kind: TransitEventKind::Station {
                            kind: station.kind,
                            longitude_deg: station.longitude_deg,
                        },
                    });
                }
            }
            found
                .stations
                .sort_by(|a, b| a.instant.get().total_cmp(&b.instant.get()));
            Ok(found)
        })?;
        Ok(self.searched(found, place, (from, to), "CONTACT_EVENTS", frame))
    }

    /// Every instant each of `pairs` stands a multiple of `step_deg` apart
    /// between two instants, in time order: the contacts two moving
    /// planets make with each other, a progressed chart's planets among
    /// themselves (`03-design/western-progressions.md`). Any graha the
    /// settings place may stand in a pair, the outer planets and the nodes
    /// among them; Ketu is Rahu's search with its lattice turned half a
    /// circle.
    ///
    /// Read in the chart's zodiac, as [`Founder::transit_events`] reads
    /// it; a separation is the same in any zodiac.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::catalogue::Graha;
    /// use teistro_core::quantity::JulianDay;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let month = (sample::INSTANT, JulianDay::literal(sample::INSTANT.get() + 30.0));
    /// let squares = founder.separation_events(&sample::place(), &[[Graha::Moon, Graha::Sun]], 90.0, month)?;
    /// // New, first quarter, full and last quarter: four a month, or five.
    /// assert!((4..=5).contains(&squares.value.len()));
    /// // A step that does not divide the circle is refused.
    /// assert!(founder.separation_events(&sample::place(), &[[Graha::Moon, Graha::Sun]], 7.0, month).is_err());
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A graha the settings do not place, named `grahas`; a step that is
    /// not a positive number of degrees dividing 360 a whole number of
    /// times, named `step`; and the search's own, as
    /// [`Founder::transit_events`].
    pub fn separation_events(
        &self,
        place: &Place,
        pairs: &[[Graha; 2]],
        step_deg: f64,
        (from, to): (JulianDay<Utc>, JulianDay<Utc>),
    ) -> Result<Envelope<Vec<ContactEvent>>, Error> {
        let whole = 360.0 / step_deg;
        if !(step_deg > 0.0 && whole.is_finite() && (whole - whole.round()).abs() < 1e-9) {
            return Err(Error::invalid_arg(format!(
                "a lattice's step divides 360° a whole number of times, and {step_deg}° does not"
            ))
            .with_field("step"));
        }
        let placed = |graha: Graha| {
            body_of(graha, self.settings())
                .map(|(body, turn)| (graha, body, turn))
                .ok_or_else(|| {
                    Error::unsupported(format!("the settings place no {}", graha.key()))
                        .with_field("grahas")
                })
        };
        let pairs: Vec<[(Graha, Body, f64); 2]> = pairs
            .iter()
            .map(|&[first, second]| Ok([placed(first)?, placed(second)?]))
            .collect::<Result<_, Error>>()?;
        let window = (
            JulianDay::<Ut1>::literal(from.get()),
            JulianDay::<Ut1>::literal(to.get()),
        );
        let (found, frame) = self.searching(place, from, |source| {
            pair_crossings(source, &pairs, step_deg, window)
        })?;
        Ok(self.searched(found, place, (from, to), "SEPARATION_EVENTS", frame))
    }

    /// Runs a search over the longitudes a chart founded at `place` would
    /// read, in its zodiac — the provider's own where it defines it — and
    /// topocentric under a topocentric frame; and the frame searched.
    fn searching<R>(
        &self,
        place: &Place,
        from: JulianDay<Utc>,
        search: impl FnOnce(&dyn Longitudes) -> Result<R, Error>,
    ) -> Result<(R, Frame), Error> {
        let settings = self.settings();
        let completion = self.placing();
        let (tt, _) = tt_of(JulianDay::<Ut1>::literal(from.get()), self.delta_t)?;
        let searched =
            ChartZodiac::searched(&completion, settings, tt, (self.precession, self.delta_t))?;
        let frame = searched.frame;
        let mut longitudes = completion.longitudes(frame);
        if frame.centre == teistro_port_ephemeris::Centre::Topocentric {
            longitudes = longitudes.with_observer(*place);
        }
        let source = Sidereal::over(&longitudes, searched.zodiac);
        Ok((search(&source)?, frame))
    }

    /// A search's answer, stamped with its window and place.
    fn searched<T>(
        &self,
        value: T,
        place: &Place,
        (from, to): (JulianDay<Utc>, JulianDay<Utc>),
        kind: &'static str,
        frame: Frame,
    ) -> Envelope<T> {
        let input_hash = content_hash(&BatchInput {
            jds_utc: vec![from.get(), to.get()],
            latitude_deg: place.latitude.get(),
            longitude_deg: place.longitude.get(),
            altitude_m: place.altitude.get(),
            kind,
            outer: false,
            lilith: None,
        });
        let steps = vec![format!("crossings:{}", Implementation::Sdk.key())];
        Envelope::new(value, self.stamp(input_hash, frame, steps, Some(from)))
    }

    /// The stamp of a batch that founded nothing, which still says under
    /// which settings nothing was founded.
    fn empty_provenance(&self, place: &Place, kind: ChartKind) -> Provenance {
        self.resolved.provenance(
            Version::parse(env!("CARGO_PKG_VERSION")).unwrap_or(Version::new(0, 0, 0)),
            content_hash(&BatchInput {
                jds_utc: Vec::new(),
                latitude_deg: place.latitude.get(),
                longitude_deg: place.longitude.get(),
                altitude_m: place.altitude.get(),
                kind: kind.key(),
                outer: false,
                lilith: None,
            }),
        )
    }

    /// A house system's cusps in the chart's zodiac, and the system that
    /// actually produced them — which inside the polar circle may be the
    /// substitute the profile's policy names.
    fn cusps(
        &self,
        system: HouseSystem,
        ut1: JulianDay<Ut1>,
        tt: JulianDay<Tt>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<([f64; 12], HouseSystem), Error> {
        if let Some(angles) = self.defined_angles(ut1, place)? {
            let tropical = cusps_from_angles(
                system,
                angles.ascendant_deg,
                angles.midheaven_deg,
                zodiac.offset_deg,
            )?;
            return Ok((tropical.map(|cusp| zodiac.of_tropical(cusp)), system));
        }
        cusps_in(
            system,
            ut1,
            tt,
            place,
            zodiac,
            self.settings().houses.polar_policy,
        )
    }

    /// The day an instant belongs to at a place, as a chart founded here
    /// reckons it: the same solar model, calendar, clock and polar policy,
    /// so an instant before sunrise is in the night of the day before.
    ///
    /// What a caller judging many instants of one chart's sky needs
    /// beside [`Founder::ascendant_at`]: rectification asks it for every
    /// instant it judges, and its pranapada and Gulika are read off the
    /// day this answers.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let day = founder.day_at(sample::INSTANT, &sample::place())?;
    /// assert_eq!(day, sample::foundation()?.day);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`chart_day`].
    pub fn day_at(&self, at: JulianDay<Utc>, place: &Place) -> Result<ChartDay, Error> {
        chart_day(
            self.model,
            self.calendar,
            self.clock,
            place,
            at,
            self.settings().day.polar_day_policy,
        )
    }

    /// The ascendant at an instant, in the zodiac of a chart founded
    /// here — the founder's own lagna, for a caller who needs one at an
    /// instant that is not the birth.
    ///
    /// **Saturn's eighth is what needs it.** `points` divides the day's
    /// arc into eighths and asks for the ascendant at each division
    /// (`03-design/derived-points.md`), which is why `Points::of` takes
    /// an `Ascendant`; and the ascendant it must ask for is *this
    /// chart's* — the same house system, the same polar policy, the same
    /// zodiac — or the eighth would be read off a different chart than
    /// the one it belongs to.
    ///
    /// The zodiac is taken rather than recomputed, because a chart is
    /// measured in one ayanamsha throughout and the caller holding the
    /// foundation holds the one it was founded in
    /// (`03-design/chart-reading.md` §2). `ChartZodiac::of` would answer
    /// with the ayanamsha at *this* instant, which for a division eight
    /// hours away is a different number.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let foundation = sample::foundation()?;
    /// let lagna = founder.ascendant_at(sample::INSTANT, &sample::place(), &foundation.zodiac)?;
    /// assert!((lagna - foundation.lagna_deg).abs() < 1e-9);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Whatever the house computation refuses: an instant outside the
    /// Delta T model's range, or a degenerate chart under a polar policy
    /// that refuses one.
    pub fn ascendant_at(
        &self,
        at: JulianDay<Utc>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<f64, Error> {
        let ut1 = JulianDay::<Ut1>::literal(at.get());
        let (tt, _) = tt_of(ut1, self.delta_t)?;
        self.lagna(ut1, tt, place, zodiac)
    }

    /// The sphere's ascendant at an instant in a zodiac, **whatever the
    /// provider defines**: [`Founder::ascendant_at`] without the
    /// provider's own angles, for a table that reads the modern
    /// ascendant beside a classical sky (a patro printed in Nepal, whose
    /// lagna table is the sphere's under Lahiri, C680).
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let foundation = sample::foundation()?;
    /// let lagna = founder.spheres_ascendant_at(sample::INSTANT, &sample::place(), &foundation.zodiac)?;
    /// // Over a modern provider the sphere's is the chart's own.
    /// assert!((lagna - foundation.lagna_deg).abs() < 1e-9);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::ascendant_at`].
    pub fn spheres_ascendant_at(
        &self,
        at: JulianDay<Utc>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<f64, Error> {
        let ut1 = JulianDay::<Ut1>::literal(at.get());
        let (tt, _) = tt_of(ut1, self.delta_t)?;
        Ok(angles_in(ut1, tt, place, zodiac, self.settings().houses.polar_policy)?.ascendant_deg)
    }

    /// A day's lagna table: every sign rising over `within` (sunrise to
    /// the next sunrise) with when it rose and sets, from the ascendant
    /// `panchanga.lagna_table` names (crux C680): this founder's own
    /// chart ascendant under `CHART`, the sphere's in the named
    /// ayanamsha under `SPHERE`. The zodiac is the one at the window's
    /// middle, as a chart is measured in one ayanamsha throughout; over a
    /// day it moves by a fifth of an arcsecond.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// use teistro_core::interval::Interval;
    /// use teistro_core::quantity::JulianDay;
    ///
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let day = founder.day_at(sample::INSTANT, &sample::place())?;
    /// let morning = day.lagna_sunrise();
    /// let within = Interval::new(morning, JulianDay::literal(morning.get() + 1.0))?;
    /// let table = founder.lagna_table(within, &sample::place())?;
    /// // Every sign rises once a day, and the first is the one rising at dawn.
    /// assert!((12..=13).contains(&table.len()));
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::ascendant_at`], and an instant outside the Delta T
    /// model's range.
    pub fn lagna_table(&self, within: Interval, place: &Place) -> Result<Vec<RisingSign>, Error> {
        let middle = JulianDay::<Utc>::literal(f64::midpoint(within.from.get(), within.to.get()));
        risings(within, self.lagna_table_ascendant(middle, place)?)
    }

    /// The ascendant a lagna table reads (crux C680), as a function of
    /// the instant: this founder's chart ascendant under `CHART`, the
    /// sphere's in the named ayanamsha under `SPHERE`, both in the zodiac
    /// at `near`. Whatever else times the rising signs of a day, a
    /// festival's sait among them, reads this one so it agrees with the
    /// day's printed table.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let place = sample::place();
    /// let ascendant = founder.lagna_table_ascendant(sample::INSTANT, &place)?;
    /// let lagna = ascendant(sample::INSTANT)?;
    /// // The sample's table is the chart's own, so it reads the chart's lagna.
    /// assert!((lagna - sample::foundation()?.lagna_deg).abs() < 1e-9);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::ascendant_at`], and an instant outside the Delta T
    /// model's range.
    pub fn lagna_table_ascendant<'s>(
        &'s self,
        near: JulianDay<Utc>,
        place: &'s Place,
    ) -> Result<impl Fn(JulianDay<Utc>) -> Result<f64, Error> + 's, Error> {
        let (tt, _) = tt_of(JulianDay::<Ut1>::literal(near.get()), self.delta_t)?;
        let (zodiac, sphere) = match self.settings().panchanga.lagna_table {
            LagnaTable::Chart => (self.zodiac(&self.completion(), tt)?.0, false),
            LagnaTable::Sphere { ayanamsha } => {
                let mut settings = self.settings().clone();
                settings.frame.zodiac = Zodiac::Sidereal;
                settings.frame.ayanamsha = ayanamsha;
                let zodiac = ChartZodiac::of(&settings, tt, self.precession, self.delta_t)?;
                (zodiac, true)
            }
        };
        Ok(move |at| {
            if sphere {
                self.spheres_ascendant_at(at, place, &zodiac)
            } else {
                self.ascendant_at(at, place, &zodiac)
            }
        })
    }

    /// The ascendant, the midheaven and the true obliquity at an instant,
    /// the angles in the zodiac of a chart founded here.
    ///
    /// For a caller that measures from the angles themselves rather than
    /// from the bhavas — the Shadbala's Dig bala, which BPHS ch. 27 v. 7
    /// takes from the ascendant, the nadir, the descendant and the midheaven
    /// whatever the house system — and wants the obliquity they were built
    /// on. The zodiac is taken rather than recomputed, as for
    /// [`Founder::ascendant_at`].
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let foundation = sample::foundation()?;
    /// let angles = founder.angles_at(sample::INSTANT, &sample::place(), &foundation.zodiac)?;
    /// assert!((0.0..360.0).contains(&angles.midheaven_deg));
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::ascendant_at`].
    pub fn angles_at(
        &self,
        at: JulianDay<Utc>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<ChartAngles, Error> {
        let ut1 = JulianDay::<Ut1>::literal(at.get());
        let (tt, _) = tt_of(ut1, self.delta_t)?;
        self.angles(ut1, tt, place, zodiac)
    }

    /// The chart's chalit at an instant, as a chart founded then would
    /// carry it ([`ChartFoundation::chalit`]): the bhavas of the settings'
    /// chalit system, in the zodiac taken rather than recomputed, as for
    /// [`Founder::ascendant_at`]. What the birth-time sensitivity reads
    /// the bhava middles from (`03-design/rectification.md`, C1141).
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let foundation = sample::foundation()?;
    /// let chalit = founder.chalit_at(sample::INSTANT, &sample::place(), &foundation.zodiac)?;
    /// assert_eq!(chalit, foundation.chalit);
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Founder::ascendant_at`].
    pub fn chalit_at(
        &self,
        at: JulianDay<Utc>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<Bhavas, Error> {
        let ut1 = JulianDay::<Ut1>::literal(at.get());
        let (tt, _) = tt_of(ut1, self.delta_t)?;
        self.chalit(ut1, tt, place, zodiac)
    }

    /// The chalit: built from the cusps of the system it *reads*, which for
    /// Sripati is Porphyry's, and reported as itself when the polar policy
    /// substituted the division it is built from.
    fn chalit(
        &self,
        ut1: JulianDay<Ut1>,
        tt: JulianDay<Tt>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<Bhavas, Error> {
        let wanted = Chalit::of(self.settings().houses.chalit_system);
        let (cusps, built) = self.cusps(wanted.source, ut1, tt, place, zodiac)?;
        Ok(Bhavas::of(
            Chalit {
                // A substituted division is still reported as itself.
                method: if built == wanted.source {
                    wanted.method
                } else {
                    built
                },
                source: built,
                reading: if built == wanted.source {
                    wanted.reading
                } else {
                    Chalit::of(built).reading
                },
            },
            &cusps,
        ))
    }

    /// The solar model the day's arcs were found with, for a caller that
    /// needs the Sun's own events — a sankranti — on the same reckoning.
    ///
    /// ```
    /// use teistro_chart::sample::Sample;
    ///
    /// let sample = Sample::new();
    /// assert!(sample.founder().solar_model().describe().starts_with("drik"));
    /// ```
    #[must_use]
    pub fn solar_model(&self) -> &'a dyn SolarModel {
        self.model
    }

    /// A graha grid's places made mean under `frame.planets: MEAN`
    /// (SR-111c): each graha with a mean place takes its mean longitude
    /// on the equinox the grid is asked on (the nutation in longitude
    /// added on the true equinox of date), no latitude, and its mean rate;
    /// the nodes and the apogees keep their own. Under true planets the
    /// grid is returned as it came.
    ///
    /// Under a classical siddhanta the mean places are the text's own
    /// madhyama ([`Founder::texts_madhyama`]), not the modern ones.
    fn madhyama(
        &self,
        mut completed: Completed,
        request: &PositionRequest<'_>,
    ) -> Result<Completed, Error> {
        let frame = &self.settings().frame;
        if frame.planets != Planets::Mean {
            return Ok(completed);
        }
        if frame.siddhanta != Siddhanta::Drik {
            return self.texts_madhyama(completed, request);
        }
        for (row, jd) in request.jds.iter().enumerate() {
            let (tt, _) = tt_of(JulianDay::<Ut1>::literal(*jd), self.delta_t)?;
            let nutation_deg = if request.frame.corrections.nutation {
                let (date1, date2) = tt.split();
                teistro_astro::iau::nutation(date1, date2).dpsi.to_degrees()
            } else {
                0.0
            };
            for (index, body) in request.bodies.iter().enumerate() {
                let Some((mean_deg, rate)) = teistro_astro::mean_planets::mean_longitude(*body, tt)
                else {
                    continue;
                };
                let Some(cell) = completed.columns.at(row, index).filter(Cell::is_ok) else {
                    continue;
                };
                completed.columns.set_at(
                    row,
                    index,
                    Cell {
                        lon: teistro_core::angle::normalise_deg(mean_deg + nutation_deg),
                        lat: 0.0,
                        lon_speed: rate,
                        lat_speed: 0.0,
                        ..cell
                    },
                );
            }
        }
        Ok(completed)
    }

    /// A grid's places made the text's mean ones under a classical
    /// siddhanta (`03-design/frame-knobs.md` §3.4): the provider's
    /// [`EphemerisProvider::mean_positions`] completed into the grid's
    /// frame by the same steps as its true places ([`MeanSky`]), each
    /// graha taking the mean longitude, latitude and motion the text
    /// gives and keeping its true distance. A body the text gives no mean
    /// place of keeps its true one.
    fn texts_madhyama(
        &self,
        mut completed: Completed,
        request: &PositionRequest<'_>,
    ) -> Result<Completed, Error> {
        let sky = MeanSky(self.provider);
        let mean = Completion::new(&sky, self.settings().provider.overrides, self.delta_t)
            .with_precession(self.precession)
            .with_models(Models::of(self.settings()))
            .positions(request)
            .map_err(|error| {
                Error::unsupported(format!(
                    "mean planets under a classical siddhanta are its own madhyama, which its provider does not give ({})",
                    Error::from(error)
                ))
                .with_field("settings.frame.planets")
                .with_hint("set frame.planets to TRUE, or choose a siddhanta whose provider gives its mean planets (SURYA)")
            })?;
        for row in 0..request.jds.len() {
            for index in 0..request.bodies.len() {
                let (Some(true_cell), Some(mean_cell)) = (
                    completed.columns.at(row, index).filter(Cell::is_ok),
                    mean.columns.at(row, index).filter(Cell::is_ok),
                ) else {
                    continue;
                };
                completed.columns.set_at(
                    row,
                    index,
                    Cell {
                        lon: mean_cell.lon,
                        lat: mean_cell.lat,
                        lon_speed: mean_cell.lon_speed,
                        lat_speed: mean_cell.lat_speed,
                        ..true_cell
                    },
                );
            }
        }
        Ok(completed)
    }

    /// The ascendant at an instant, in the chart's zodiac.
    fn lagna(
        &self,
        ut1: JulianDay<Ut1>,
        tt: JulianDay<Tt>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<f64, Error> {
        Ok(self.angles(ut1, tt, place, zodiac)?.ascendant_deg)
    }

    /// The angles and the obliquity at an instant, in the chart's zodiac.
    fn angles(
        &self,
        ut1: JulianDay<Ut1>,
        tt: JulianDay<Tt>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<ChartAngles, Error> {
        if let Some(angles) = self.defined_angles(ut1, place)? {
            return Ok(ChartAngles::in_zodiac(&angles, zodiac));
        }
        angles_in(ut1, tt, place, zodiac, self.settings().houses.polar_policy)
    }

    /// A chart's angles from this founder's provider **only**, for a
    /// chart whose angles were its provider's own reckoning
    /// ([`ChartFoundation::angles_are_the_providers`]): the sphere would
    /// give such a chart a modern ascendant and midheaven beside the
    /// text's grahas.
    ///
    /// ```
    /// use teistro_chart::sample::{self, Sample};
    /// let sample = Sample::new();
    /// let founder = sample.founder();
    /// let foundation = sample::foundation()?;
    /// // A modern provider does not define the angles.
    /// assert!(founder.providers_angles_at(sample::INSTANT, &sample::place(), &foundation.zodiac).is_err());
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `UNSUPPORTED` on the `ephemeris` field when this provider does not
    /// define the angles, naming it; whatever the provider refuses.
    pub fn providers_angles_at(
        &self,
        at: JulianDay<Utc>,
        place: &Place,
        zodiac: &ChartZodiac,
    ) -> Result<ChartAngles, Error> {
        let ut1 = JulianDay::<Ut1>::literal(at.get());
        self.defined_angles(ut1, place)?
            .map(|angles| ChartAngles::in_zodiac(&angles, zodiac))
            .ok_or_else(|| {
                Error::unsupported(format!(
                    "this chart's angles are its provider's own reckoning, and {} does not \
                     define angles; open the context over the provider it was founded with",
                    self.provider.capabilities().identity.name
                ))
                .with_field("ephemeris")
            })
    }

    /// The provider's own angles at an instant, where it **defines**
    /// them (a classical astronomy, `03-design/classical-chart.md` §5);
    /// `None` where the SDK's sphere gives them.
    ///
    /// A place the provider's reckoning has no answer for — a day with
    /// no sunrise, for a text that counts the Lagna from one — falls back
    /// to the sphere under `prefer-native`, as a sunrise it refuses does,
    /// and is refused under `native-only`.
    fn defined_angles(&self, ut1: JulianDay<Ut1>, place: &Place) -> Result<Option<Angles>, Error> {
        if !self.angles_defined.clone()? {
            return Ok(None);
        }
        match self.provider.angles(&AnglesRequest {
            jd: ut1.get(),
            scale: TimeScale::Ut1,
            place: *place,
            conventions: self.conventions(),
        }) {
            Ok(angles) => Ok(Some(angles)),
            Err(ProviderError::Unsupported { .. })
                if self.settings().provider.overrides != OverridePolicy::NativeOnly =>
            {
                Ok(None)
            }
            Err(error) => Err(error.into()),
        }
    }

    /// The completion every step of a founding asks the provider
    /// through, under the profile's override policy.
    fn completion(&self) -> Completion<'a, P> {
        self.placing()
            // A graha's speed is reported, so it is the derivative of its
            // place rather than a rate carried through the steps.
            .deriving_speeds()
    }

    /// The completion for places alone, whose speeds nobody reads: the
    /// same places as [`Founder::completion`]'s, which completes them
    /// first and then replaces only the speeds, without the second
    /// request either side of each instant.
    fn placing(&self) -> Completion<'a, P> {
        Completion::new(
            self.provider,
            self.settings().provider.overrides,
            self.delta_t,
        )
        .with_precession(self.precession)
        .with_models(Models::of(self.settings()))
    }

    /// The conventions every question to the provider is asked under:
    /// the context's Delta T and models.
    fn conventions(&self) -> Conventions {
        Conventions {
            delta_t: self.delta_t,
            models: Models::of(self.settings()),
        }
    }

    /// The chart's zodiac at an instant, its rate against the tropical
    /// one, and who gave it: the provider where it **defines** the
    /// ayanamsha (a classical astronomy), the catalogue otherwise.
    fn zodiac(
        &self,
        completion: &Completion<'_, P>,
        tt: JulianDay<Tt>,
    ) -> Result<(ChartZodiac, f64, Implementation), Error> {
        if let Some((zodiac, rate)) = ChartZodiac::defined(completion, self.settings(), tt)? {
            return Ok((zodiac, rate, Implementation::Native));
        }
        Ok((
            ChartZodiac::of(self.settings(), tt, self.precession, self.delta_t)?,
            ChartZodiac::rate_deg_per_day(self.settings(), tt, self.precession, self.delta_t)?,
            Implementation::Sdk,
        ))
    }

    /// The grahas, placed, each moving in the chart's zodiac: the zodiac
    /// comes with its rate against the tropical one.
    fn grahas(
        &self,
        completion: &Completion<'_, P>,
        ut1: JulianDay<Ut1>,
        place: &Place,
        (zodiac, turning): (&ChartZodiac, f64),
        (houses, chalit): (&Bhavas, &Bhavas),
        carried: Carried,
    ) -> Result<Placed, Error> {
        // The outer planets and the apogee ride in the nine's grid: more
        // cells, not a second request. The apogee goes last, after every
        // body that is a graha.
        let mut bodies = bodies_of(self.settings());
        if carried.outer == OuterPlanets::Placed {
            bodies.extend([Body::Uranus, Body::Neptune, Body::Pluto]);
        }
        let graha_cells = bodies.len();
        if let Some(apogee) = carried.lilith {
            // Refused here, by name, rather than as the provider's refusal
            // of the whole grid, which would not say that Lilith asked.
            if !self.provider.capabilities().has_body(apogee.body()) {
                return Err(lilith_refused(apogee, "does not compute it"));
            }
            bodies.push(apogee.body());
        }
        let jds = [ut1.get()];
        let mut request = PositionRequest::new(&jds, TimeScale::Ut1, &bodies, zodiac.request);
        if zodiac.needs_observer() {
            request.observer = Some(*place);
        }
        let completed: Completed = self.madhyama(completion.positions(&request)?, &request)?;

        let mut grahas = Vec::with_capacity(graha_cells + 1);
        let mut placed_outer = Vec::new();
        for (index, body) in bodies.iter().enumerate().take(graha_cells) {
            let cell = placed_cell(&completed, 0, index, *body)?;
            let graha = body
                .graha()
                .ok_or_else(|| Error::internal(format!("{} is not a graha", body.key())))?;
            let position = Self::position(
                graha,
                cell.lon,
                cell.lat,
                cell.dist,
                cell.lon_speed - turning,
                zodiac,
                houses,
                chalit,
            );
            if OUTER.contains(&graha) {
                placed_outer.push(position);
            } else {
                grahas.push(position);
            }
        }

        // Ketu: Rahu's opposite point in the same frame, with the same
        // speed (entry 6) and the same distance: the node line's, which an
        // engine gives both ends of and a chart must not report as none.
        if let Some(rahu) = grahas.iter().find(|g| g.graha == Graha::Rahu).copied() {
            grahas.push(Self::position(
                Graha::Ketu,
                rahu.tropical_deg + 180.0,
                -rahu.latitude_deg,
                rahu.distance_au,
                rahu.speed_deg_per_day,
                zodiac,
                houses,
                chalit,
            ));
        }
        let lilith = carried
            .lilith
            .map(|apogee| {
                lilith_cell(&completed, graha_cells, apogee).map(|cell| {
                    LilithPosition::placed(apogee, cell, turning, zodiac, (houses, chalit))
                })
            })
            .transpose()?;
        Ok((grahas, placed_outer, lilith, completed.step_keys()))
    }

    /// One graha's position, placed in both divisions.
    #[expect(
        clippy::too_many_arguments,
        reason = "one value assembled from its parts"
    )]
    fn position(
        graha: Graha,
        tropical_deg: f64,
        latitude_deg: f64,
        distance_au: f64,
        speed_deg_per_day: f64,
        zodiac: &ChartZodiac,
        houses: &Bhavas,
        chalit: &Bhavas,
    ) -> GrahaPosition {
        let tropical_deg = tropical_deg.rem_euclid(360.0);
        let longitude_deg = zodiac.of_tropical(tropical_deg);
        GrahaPosition {
            graha,
            longitude_deg,
            tropical_deg,
            latitude_deg,
            distance_au,
            speed_deg_per_day,
            placement: chalit.place(longitude_deg),
            house: houses.place(longitude_deg),
        }
    }
}

/// Every instant each pair's separation crosses a multiple of `step_deg`,
/// in time order, each pair a graha, its body and how far that body is
/// turned (Ketu's half circle). The separation of the turned points is the
/// bodies' plus the first's turn less the second's, so the bodies' lattice
/// is the asked one moved back by that difference.
fn pair_crossings(
    source: &dyn Longitudes,
    pairs: &[[(Graha, Body, f64); 2]],
    step_deg: f64,
    (start, end): (JulianDay<Ut1>, JulianDay<Ut1>),
) -> Result<Vec<ContactEvent>, Error> {
    let mut found = Vec::new();
    for &[
        (first, first_body, first_turn),
        (second, second_body, second_turn),
    ] in pairs
    {
        let turn = first_turn - second_turn;
        let lattice = Lattice {
            origin_deg: (-turn).rem_euclid(step_deg),
            step_deg,
        };
        let quantity = Quantity::separation(first_body, second_body);
        for event in Search::new(source, quantity, lattice).between(start, end)? {
            found.push(ContactEvent {
                planets: [first, second],
                instant: JulianDay::<Utc>::literal(event.instant.get()),
                separation_deg: (event.boundary_deg + turn).rem_euclid(360.0),
            });
        }
    }
    // Stable, so contacts at one instant keep the pairs' order.
    found.sort_by(|a, b| a.instant.get().total_cmp(&b.instant.get()));
    Ok(found)
}

/// The `index`th body's cell in the `row`th instant's row of a grid, when
/// the provider placed it.
fn placed_cell(completed: &Completed, row: usize, index: usize, body: Body) -> Result<Cell, Error> {
    let cell = completed
        .columns
        .at(row, index)
        .ok_or_else(|| Error::internal(format!("the grid has no cell for {}", body.key())))?;
    if cell.status != CellStatus::Ok {
        return Err(Error::unsupported(format!(
            "the provider could not place {}: {:?}",
            body.key(),
            cell.status
        ))
        .with_field("bodies"));
    }
    Ok(cell)
}

/// The apogee's cell, the `index`th of the founding's grid, when the
/// provider placed it; refused on `lilith`, naming the apogee, when it did
/// not.
fn lilith_cell(completed: &Completed, index: usize, apogee: Apogee) -> Result<Cell, Error> {
    let cell = completed.columns.at(0, index).ok_or_else(|| {
        Error::internal(format!("the grid has no cell for {}", apogee.body().key()))
    })?;
    if cell.status != CellStatus::Ok {
        return Err(lilith_refused(
            apogee,
            &format!("could not place it: {:?}", cell.status),
        ));
    }
    Ok(cell)
}

/// The refusal of a Lilith the provider cannot place: `UNSUPPORTED` on
/// `lilith`, naming the apogee and what the provider did.
fn lilith_refused(apogee: Apogee, why: &str) -> Error {
    Error::unsupported(format!(
        "the Black Moon Lilith asked for is {}, and the provider {why}",
        apogee.body().key()
    ))
    .with_field("lilith")
    .with_hint(
        "found the chart over an ephemeris that computes the lunar apogees, as the built-in \
         one does, or leave Lilith out",
    )
}

/// The angles and the obliquity at an instant, in a chart's zodiac: the
/// one computation behind [`Founder::angles_at`] and [`angles_of`].
fn angles_in(
    ut1: JulianDay<Ut1>,
    tt: JulianDay<Tt>,
    place: &Place,
    zodiac: &ChartZodiac,
    policy: PolarPolicy,
) -> Result<ChartAngles, Error> {
    zodiac.angles_defined()?;
    let frame = ChartFrame {
        sidereal_offset_deg: zodiac.offset_deg,
        sun_declination_deg: None,
    };
    let (built, obliquity) =
        houses_and_obliquity_at(HouseSystem::WholeSign, ut1, tt, place, &frame, policy)?;
    Ok(ChartAngles {
        ascendant_deg: zodiac.of_tropical(built.angles.ascendant_deg),
        midheaven_deg: zodiac.of_tropical(built.angles.midheaven_deg),
        obliquity_deg: obliquity.true_deg,
    })
}

/// A house system's cusps on the sphere, in the chart's zodiac, and the
/// system that produced them under the polar policy.
fn cusps_in(
    system: HouseSystem,
    ut1: JulianDay<Ut1>,
    tt: JulianDay<Tt>,
    place: &Place,
    zodiac: &ChartZodiac,
    policy: PolarPolicy,
) -> Result<([f64; 12], HouseSystem), Error> {
    zodiac.angles_defined()?;
    let frame = ChartFrame {
        sidereal_offset_deg: zodiac.offset_deg,
        sun_declination_deg: None,
    };
    let built = houses_at(system, ut1, tt, place, &frame, policy)?;
    Ok((
        built.cusps.map(|cusp| zodiac.of_tropical(cusp)),
        built.system,
    ))
}

/// A founded chart's cusps under any house system, in its own zodiac, and
/// the system that actually produced them — which inside the polar circle
/// may be the substitute `policy` names.
///
/// For a module whose source names its own division whatever the chart
/// was founded with: KP reads Placidus's cusps (`03-design/kp.md`). Like
/// [`angles_of`] it needs **no ephemeris**, so a stored chart answers it.
///
/// ```
/// use teistro_astro::delta_t::DeltaTModel;
/// use teistro_chart::{foundation, sample};
/// use teistro_core::catalogue::HouseSystem;
/// use teistro_core::settings::PolarPolicy;
///
/// let chart = sample::foundation()?;
/// let (cusps, built) = foundation::cusps_of(&chart, HouseSystem::Placidus, DeltaTModel::default(), PolarPolicy::Error)?;
/// assert_eq!(built, HouseSystem::Placidus);
/// // Placidus's first cusp is the lagna.
/// assert!((cusps[0] - chart.lagna_deg).abs() < 1e-9);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// As [`angles_of`], and a system the polar policy refuses at the
/// chart's latitude, named `houses.polar_policy`.
pub fn cusps_of(
    foundation: &ChartFoundation,
    system: HouseSystem,
    delta_t: DeltaTModel,
    policy: PolarPolicy,
) -> Result<([f64; 12], HouseSystem), Error> {
    refuse_providers_angles(foundation)?;
    let ut1 = JulianDay::<Ut1>::literal(foundation.instant.get());
    let (tt, _) = tt_of(ut1, delta_t)?;
    cusps_in(
        system,
        ut1,
        tt,
        &foundation.place,
        &foundation.zodiac,
        policy,
    )
}

/// A house system's cusps at a chart's place and moment with the meridian
/// turned until the ascendant stands at `ascendant_deg` in the chart's
/// zodiac, and the system that produced them.
///
/// What KP horary needs (`03-design/kp.md`, crux C156): the querent's
/// number fixes the lagna, and the other cusps are read from a table of
/// houses for the place's latitude at that ascendant — the sidereal time
/// that raises it, at the moment's obliquity and ayanamsha. The meridian
/// is the first, turning forward from the chart's own, that raises it.
///
/// Where every point of the ecliptic rises — a latitude under 90° less the
/// obliquity — the ascendant goes once round the circle as the meridian
/// does, so the meridian is found by bisection over the whole turn.
/// Beyond it the ascendant jumps across the arcs that never rise or never
/// set, a turn is no longer one sweep, and one bisection brackets the jump
/// rather than the crossing: there the turn is scanned in quarter-degree
/// steps and the first step that crosses the target, rather than jumping
/// over it, is bisected. Either way the answer is checked, and an
/// ascendant no meridian gives is refused rather than guessed.
///
/// ```
/// use teistro_astro::delta_t::DeltaTModel;
/// use teistro_chart::{foundation, sample};
/// use teistro_core::catalogue::HouseSystem;
/// use teistro_core::settings::PolarPolicy;
///
/// let chart = sample::foundation()?;
/// let (cusps, _) = foundation::cusps_raising(&chart, HouseSystem::Placidus, 100.0, DeltaTModel::default(), PolarPolicy::Error)?;
/// assert!((cusps[0] - 100.0).abs() < 1e-6);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// As [`cusps_of`]; `UNSUPPORTED` on `place.latitude` where no meridian
/// raises the ascendant to within a nanodegree.
pub fn cusps_raising(
    foundation: &ChartFoundation,
    system: HouseSystem,
    ascendant_deg: f64,
    delta_t: DeltaTModel,
    policy: PolarPolicy,
) -> Result<([f64; 12], HouseSystem), Error> {
    refuse_providers_angles(foundation)?;
    let ut1 = JulianDay::<Ut1>::literal(foundation.instant.get());
    let (tt, _) = tt_of(ut1, delta_t)?;
    let zodiac = &foundation.zodiac;
    let latitude_deg = foundation.place.latitude.get();
    let obliquity_deg = teistro_astro::sky::obliquity(tt).true_deg;
    let input = |armc_deg: f64| HouseInput {
        armc_deg: armc_deg.rem_euclid(360.0),
        latitude_deg,
        obliquity_deg,
        sun_declination_deg: None,
        sidereal_offset_deg: zodiac.offset_deg,
    };
    // The angles do not depend on the division, so the search builds the
    // cheapest one.
    let ascendant = |armc_deg: f64| -> Result<f64, Error> {
        let built = houses(HouseSystem::WholeSign, &input(armc_deg), policy)?;
        Ok(zodiac.of_tropical(built.angles.ascendant_deg))
    };
    let forward = |from: f64, to: f64| (to - from).rem_euclid(360.0);
    let start = teistro_astro::sky::sidereal_time_deg(ut1, tt, foundation.place.longitude);
    let turned = if latitude_deg.abs() < 90.0 - obliquity_deg {
        let rising = ascendant(start)?;
        let wanted = forward(rising, ascendant_deg);
        bisect(0.0, 360.0, |turn| {
            Ok(forward(rising, ascendant(start + turn)?) < wanted)
        })?
    } else {
        // The ascendant less the target, in (−180°, 180°].
        let short = |turn: f64| -> Result<f64, Error> {
            let apart = forward(ascendant_deg, ascendant(start + turn)?);
            Ok(if apart > 180.0 { apart - 360.0 } else { apart })
        };
        polar_turn(short)?.unwrap_or(0.0)
    };
    let armc_deg = start + turned;
    let reached = ascendant(armc_deg)?;
    let miss = forward(ascendant_deg, reached).min(forward(reached, ascendant_deg));
    if miss > 1e-9 {
        return Err(Error::unsupported(format!(
            "no meridian at latitude {}° raises the ascendant to {ascendant_deg}°: the nearest \
             reaches {reached}°",
            foundation.place.latitude.get()
        ))
        .with_field("place.latitude"));
    }
    let built = houses(system, &input(armc_deg), policy)?;
    Ok((
        built.cusps.map(|cusp| zodiac.of_tropical(cusp)),
        built.system,
    ))
}

/// The steps a polar search divides the meridian's turn into: a quarter of a
/// degree each.
const POLAR_STEPS: u32 = 1440;

/// The point of `[low, high]` where `below` turns from true to false, to
/// the last bit a double halves to in 64 steps.
fn bisect(
    mut low: f64,
    mut high: f64,
    below: impl Fn(f64) -> Result<bool, Error>,
) -> Result<f64, Error> {
    for _ in 0..64 {
        let middle = f64::midpoint(low, high);
        if below(middle)? {
            low = middle;
        } else {
            high = middle;
        }
    }
    Ok(f64::midpoint(low, high))
}

/// The first turn of the meridian, forward, at which `short` — the
/// ascendant less its target, in `(−180°, 180°]` — crosses zero, or none.
///
/// A step whose two ends lie either side of the target is a crossing only
/// when they are near it: across the arcs that never rise or never set the
/// ascendant jumps by about a half-circle, which also changes the sign.
fn polar_turn(short: impl Fn(f64) -> Result<f64, Error>) -> Result<Option<f64>, Error> {
    let step = 360.0 / f64::from(POLAR_STEPS);
    let mut before = short(0.0)?;
    for k in 1..=POLAR_STEPS {
        let (from, to) = (step * f64::from(k - 1), step * f64::from(k));
        let now = short(to)?;
        if (before < 0.0) != (now < 0.0) && (now - before).abs() < 90.0 {
            let rising = before < 0.0;
            return bisect(from, to, |turn| Ok((short(turn)? < 0.0) == rising)).map(Some);
        }
        before = now;
    }
    Ok(None)
}

/// Refuses a chart whose angles were its provider's own reckoning, which
/// the sphere does not reproduce.
fn refuse_providers_angles(foundation: &ChartFoundation) -> Result<(), Error> {
    if foundation.angles_are_the_providers() {
        return Err(Error::unsupported(
            "this chart's angles are its provider's own reckoning, which the sphere does not \
             reproduce; ask the provider it was founded over (`Founder::angles_at`)",
        )
        .with_field("chart"));
    }
    Ok(())
}

/// A founded chart's own angles — its ascendant and **midheaven** — with
/// the obliquity they were built on, in its own zodiac.
///
/// What [`Founder::angles_at`] answers at the chart's instant, for a
/// caller holding only the chart: the foundation carries its bhavas and
/// not its midheaven, and a module whose source names its own division
/// needs the midheaven to build it — the Tajika sahams read a house's
/// Sripati mid-point whatever chalit a profile gives the chart
/// (`03-design/tajika-sahams.md`). Needs **no ephemeris**: the angles
/// are the instant, the place and the chart's own ayanamsha offset, so a
/// stored chart answers it with nothing else to hand.
///
/// ```
/// use teistro_chart::sample::{self, Sample};
/// use teistro_astro::delta_t::DeltaTModel;
/// use teistro_chart::foundation;
/// use teistro_core::settings::PolarPolicy;
///
/// let sample = Sample::new();
/// let founder = sample.founder();
/// let chart = sample::foundation()?;
/// let stored = foundation::angles_of(&chart, DeltaTModel::default(), PolarPolicy::Error)?;
/// // What the founder answers, with no provider to hand.
/// assert_eq!(stored, founder.angles_at(chart.instant, &chart.place, &chart.zodiac)?);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// An instant outside the Delta T model's range, or a chart the polar
/// policy refuses; `UNSUPPORTED` for a chart whose angles were its
/// provider's ([`ChartFoundation::angles_are_the_providers`]), which a
/// stored chart cannot answer without that provider.
pub fn angles_of(
    foundation: &ChartFoundation,
    delta_t: DeltaTModel,
    policy: PolarPolicy,
) -> Result<ChartAngles, Error> {
    refuse_providers_angles(foundation)?;
    let ut1 = JulianDay::<Ut1>::literal(foundation.instant.get());
    let (tt, _) = tt_of(ut1, delta_t)?;
    angles_in(ut1, tt, &foundation.place, &foundation.zodiac, policy)
}
