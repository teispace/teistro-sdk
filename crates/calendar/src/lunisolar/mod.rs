//! The Indian lunisolar month: which month a moment falls in, and
//! whether that month is intercalary or omitted.
//!
//! A lunar month runs from one new moon to the next and takes its name
//! from the solar month it belongs to. A lunar month is about 29.53 days
//! and a solar month about 30.44, so it usually holds exactly one
//! sankranti — the Sun's entry into a sign — and takes that month's name.
//!
//! Usually. **The rule is the count**: a month holding none is
//! [`MonthKind::Adhika`], intercalary, and the name repeats; one holding
//! two is [`MonthKind::Kshaya`], omitted, and the next name is skipped.
//! Measured over 12 368 months of a millennium — 388 adhika, 11 961
//! ordinary, 19 kshaya, none with three — and it reproduces the corpus's
//! marking on all fifty-five recorded days
//! (`03-design/calendar-indian-lunisolar-measured.md`).
//!
//! This is **the mark and not dates**, and the design page's §6 is why: a
//! lunisolar date's day is the tithi at sunrise, which repeats one day in
//! forty-four and is skipped one in twenty-six, so `(year, month, day)`
//! is not a key and a date needs two flags `CalendarDate` does not carry.
//! `panchanga` needs the mark; nothing yet needs the date.
//!
//! Everything here runs on a model rather than an ephemeris. The Surya
//! Siddhanta's own Sun and Moon give both the new moons and the
//! sankrantis, so a calendar can be asked for a month without a provider
//! — which is a decision and not only a convenience: a calendar is a rule
//! *about* the sky rather than a measurement *of* it.

use serde::{Deserialize, Serialize};
use teistro_astro::solve::{Caps, next_crossing};
use teistro_core::catalogue::Masa;
use teistro_core::error::{Error, Status};
use teistro_core::quantity::{JulianDay, Utc};

use crate::fixed::FixedDay;
use crate::solar::{SolarModel, find_sankranti};

mod margin;

pub use margin::{MonthMargin, NewMoonMargin, month_margin, new_moon_margin};

/// The Moon a lunisolar calendar needs, beside the Sun a [`SolarModel`]
/// gives.
///
/// A trait of its own rather than a method on [`SolarModel`]: a solar
/// calendar needs no Moon, and five implementations of that trait — three
/// of them test doubles — would have to grow one for nothing.
///
/// An implementation must answer in the **same sky** as the [`SolarModel`]
/// it is used with. Nothing in the types can hold a caller to that, so
/// [`month_at`] takes both together and says so; passing the Surya
/// Siddhanta for one and a modern ephemeris for the other gives a month
/// bounded by one sky and named by another.
///
/// ```
/// use teistro_siddhanta::SuryaSiddhanta;
/// use teistro_calendar::lunisolar::{LunarModel, next_new_moon};
/// use teistro_core::quantity::{JulianDay, Utc};
///
/// // The text's own Moon: nought at its new moon.
/// let text = SuryaSiddhanta::text();
/// let new_moon = next_new_moon(&text, JulianDay::<Utc>::try_new(2_460_310.5)?)?;
/// let elongation = text.elongation_deg(new_moon.get())?;
/// assert!(elongation < 1e-3 || elongation > 360.0 - 1e-3, "{elongation}");
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
pub trait LunarModel: Send + Sync {
    /// The Moon's elongation from the Sun, degrees in `[0, 360)`, which
    /// is nought at a new moon.
    ///
    /// ```
    /// use teistro_siddhanta::SuryaSiddhanta;
    /// use teistro_calendar::lunisolar::LunarModel;
    ///
    /// let text = SuryaSiddhanta::text();
    /// // About twelve degrees a day.
    /// let gain = (text.elongation_deg(2_460_311.5)? - text.elongation_deg(2_460_310.5)?).rem_euclid(360.0);
    /// assert!((10.0..15.0).contains(&gain), "{gain}");
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// An instant the model cannot answer for; the classical model never
    /// fails.
    fn elongation_deg(&self, jd_ut: f64) -> Result<f64, Error>;
}

impl<T: LunarModel + ?Sized> LunarModel for &T {
    fn elongation_deg(&self, jd_ut: f64) -> Result<f64, Error> {
        (**self).elongation_deg(jd_ut)
    }
}

/// What a lunar month is, beyond its name.
///
/// ```
/// use teistro_siddhanta::SuryaSiddhanta;
/// use teistro_calendar::lunisolar::{MonthKind, month_at};
/// use teistro_core::quantity::{JulianDay, Utc};
///
/// // August 1947 was an adhika Shravana; January 1964 held a kshaya month.
/// let text = SuryaSiddhanta::text();
/// let kind = |jd| month_at(&text, &text, JulianDay::<Utc>::literal(jd)).map(|month| month.kind);
/// assert_eq!(kind(2_432_412.5)?, MonthKind::Adhika);
/// assert_eq!(kind(2_438_395.0)?, MonthKind::Kshaya);
/// assert_eq!(kind(2_451_545.0)?, MonthKind::Nija);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum MonthKind {
    /// One sankranti: the ordinary month.
    Nija,
    /// None: intercalary, and the name repeats — the next month takes it
    /// too, as the *nija* one.
    Adhika,
    /// Two: the second name is skipped this year.
    Kshaya,
}

impl MonthKind {
    /// The kind a count of sankrantis names.
    ///
    /// More than two cannot happen — a solar month is longer than a lunar
    /// one, so two boundaries is the most that fit — and a count that
    /// large is a model answering nonsense rather than a fourth case, so
    /// it is refused rather than named.
    ///
    /// ```
    /// use teistro_calendar::lunisolar::MonthKind;
    ///
    /// assert_eq!(MonthKind::of(0), Some(MonthKind::Adhika));
    /// assert_eq!(MonthKind::of(2), Some(MonthKind::Kshaya));
    /// assert_eq!(MonthKind::of(3), None);
    /// ```
    #[must_use]
    pub const fn of(sankrantis: usize) -> Option<MonthKind> {
        match sankrantis {
            0 => Some(MonthKind::Adhika),
            1 => Some(MonthKind::Nija),
            2 => Some(MonthKind::Kshaya),
            _ => None,
        }
    }

    /// The key the catalogue would spell it with.
    ///
    /// ```
    /// use teistro_calendar::lunisolar::MonthKind;
    ///
    /// assert_eq!(MonthKind::Adhika.key(), "ADHIKA");
    /// ```
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            MonthKind::Nija => "NIJA",
            MonthKind::Adhika => "ADHIKA",
            MonthKind::Kshaya => "KSHAYA",
        }
    }
}

/// The lunar month a moment falls in.
///
/// ```
/// use teistro_siddhanta::SuryaSiddhanta;
/// use teistro_calendar::lunisolar::{SYNODIC_DAYS, month_at};
/// use teistro_core::quantity::{JulianDay, Utc};
///
/// let text = SuryaSiddhanta::text();
/// let month = month_at(&text, &text, JulianDay::<Utc>::literal(2_432_412.5))?;
/// // The Sun in Karka (sign 3) at its new moon: Shravana.
/// assert_eq!(month.sign, 3);
/// assert!(((month.to.get() - month.from.get()) - SYNODIC_DAYS).abs() < 1.0);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LunarMonthSpan {
    /// The new moon that opened it.
    pub from: JulianDay<Utc>,
    /// The new moon that closes it.
    pub to: JulianDay<Utc>,
    /// The sign the Sun stood in at [`LunarMonthSpan::from`], which names
    /// the month: Chaitra opens with the Sun in Meena, so the masa is one
    /// past the sign.
    ///
    /// An adhika month needs no rule of its own here. The Sun stands in
    /// the same sign at its new moon as at the following nija month's —
    /// that is what having no sankranti between them means — so both take
    /// the same name from this one field.
    pub sign: u8,
    /// Whether it is ordinary, intercalary or omitted.
    pub kind: MonthKind,
}

/// How many lunar months past an adhika month a kshaya month is looked
/// for, so the adhika is known to be or not to be the *samsarpa* before
/// one (*Dharmasindhu* p. 3): the muhurta season reads it, and so does an
/// anniversary kept in the samsarpa too. The lunisolar pass measures the
/// gap from a kshaya month back to the adhika before it over a millennium
/// (at most five months) and fails if this does not cover it
/// (`calendar-indian-lunisolar-measured.md` §5).
pub const SAMSARPA_REACH_MONTHS: u8 = 6;

/// A synodic month, days: the mean interval between new moons.
pub const SYNODIC_DAYS: f64 = 29.530_588_9;

/// The Moon's mean gain on the Sun, degrees per day: a full circle in a
/// synodic month, and the rate the crossing search is guided by.
pub const MEAN_ELONGATION_RATE_DEG_PER_DAY: f64 = 360.0 / SYNODIC_DAYS;

/// The tolerance a new moon is found to, days: under a tenth of a second,
/// which is far inside the half-hour the text and a modern reckoning
/// differ by anyway.
pub const TOLERANCE_DAYS: f64 = 1e-6;

/// The first new moon at or after an instant.
///
/// ```
/// use teistro_siddhanta::SuryaSiddhanta;
/// use teistro_calendar::lunisolar::{SYNODIC_DAYS, next_new_moon};
/// use teistro_core::quantity::{JulianDay, Utc};
///
/// let text = SuryaSiddhanta::text();
/// let first = next_new_moon(&text, JulianDay::<Utc>::try_new(2_460_310.5)?)?;
/// let second = next_new_moon(&text, JulianDay::<Utc>::try_new(first.get() + 1.0)?)?;
/// assert!(((second.get() - first.get()) - SYNODIC_DAYS).abs() < 1.0);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// The model's own refusal, or a search that does not converge, which
/// cannot happen for a real sky and is `NOT_CONVERGED` naming the
/// instant.
pub fn next_new_moon(moon: &dyn LunarModel, from: JulianDay<Utc>) -> Result<JulianDay<Utc>, Error> {
    let crossing = next_crossing(
        |jd| moon.elongation_deg(jd),
        0.0,
        from.get(),
        MEAN_ELONGATION_RATE_DEG_PER_DAY,
        TOLERANCE_DAYS,
        Caps::DEFAULT,
    )
    .map_err(|error| error.into_error(|| format!("the new moon after {from}")))?;
    JulianDay::try_new(crossing.instant).map_err(Error::from)
}

/// The sign the Sun stands in at an instant, 0 for Mesha.
fn sign_at(sun: &dyn SolarModel, jd: f64) -> Result<u8, Error> {
    let longitude = sun.sidereal_sun_deg(jd)?;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a normalised longitude over thirty is 0 to 11"
    )]
    let index = (longitude.rem_euclid(360.0) / 30.0) as u8;
    Ok(index.min(11))
}

/// Every sankranti inside a half-open span, as the signs entered.
///
/// The Sun runs forwards, so the next sankranti after an instant is its
/// entry into the sign after the one it stands in; asking for that in
/// turn walks the span without a scan.
fn sankrantis_in(sun: &dyn SolarModel, from: f64, to: f64) -> Result<Vec<u8>, Error> {
    if from < to && to - from < SHORT_SPAN_DAYS && to <= sun.coverage().to {
        let end = sun.sidereal_sun_deg(to)?.rem_euclid(30.0);
        if (CLEAR_DEG..=30.0 - CLEAR_DEG).contains(&end) {
            return Ok(entered_between(sign_at(sun, from)?, sign_at(sun, to)?));
        }
    }
    sankrantis_searched(sun, from, to)
}

/// [`sankrantis_in`] by each sankranti's own instant.
fn sankrantis_searched(sun: &dyn SolarModel, from: f64, to: f64) -> Result<Vec<u8>, Error> {
    let mut found = Vec::new();
    let mut at = from;
    let last = sun.coverage().to;
    // A solar month is 30.44 days and a lunar one 29.53, so two entries
    // is the most that fit; a third would be the model answering
    // nonsense, and the loop stops rather than running away on it.
    while found.len() <= 2 {
        let sign = sign_at(sun, at)?;
        if at + SANKRANTI_REACH_DAYS > last {
            // The search ahead could step past the last instant the model
            // answers (SR-136, C2246): the Sun runs forwards and less than
            // a sign in a month, so the signs it entered by the span's end
            // are the ones between the sign it stands in now and the one
            // it stands in then, read at the two instants alone.
            found.extend(entered_between(sign, sign_at(sun, to.min(last))?));
            break;
        }
        let next = (sign + 1) % 12;
        let sankranti = find_sankranti(sun, next, JulianDay::try_new(at).map_err(Error::from)?)?;
        let instant = sankranti.instant.get();
        if instant >= to {
            break;
        }
        found.push(sankranti.sign);
        // Past the entry, so the next search cannot find it again.
        at = instant + TOLERANCE_DAYS;
    }
    Ok(found)
}

/// The signs the Sun entered going from one to another, three at most.
fn entered_between(from: u8, to: u8) -> Vec<u8> {
    let steps = (to + 12 - from) % 12;
    (1..=steps.min(3)).map(|step| (from + step) % 12).collect()
}

/// The longest span whose sankrantis are counted from the Sun at its two
/// ends, days: he goes about two signs in it, far short of the circle that
/// would make two readings one.
const SHORT_SPAN_DAYS: f64 = 60.0;

/// How far from a sign boundary the Sun stands at a span's end for the two
/// ends to count its sankrantis, degrees: a minute and a half of his
/// motion, where a search places a sankranti to within a tenth of a second.
/// Nearer than this the sankranti is searched for and its instant compared.
const CLEAR_DEG: f64 = 0.001;

/// How far ahead the search for the next sankranti may read, days: the
/// Sun at his slowest takes 31.6 days over a sign, and the bracketing
/// step oversteps by a day at most.
const SANKRANTI_REACH_DAYS: f64 = 34.0;

/// How far a lunar month the coverage cut runs past its edge (SR-136,
/// C2246): the new moon the coverage does not hold lies between `least`
/// and `most` days beyond it, which the Moon's age at the edge and her
/// least and greatest rates bound.
///
/// ```
/// use teistro_calendar::lunisolar::Beyond;
///
/// // The Sun 14° short of a sign, 20 to 26 days from the new moon: he
/// // crosses it (14° < 0.95 × 20) and not the one after (44° > 1.03 × 26).
/// assert_eq!(Beyond { least: 20.0, most: 26.0 }.sankrantis(14.0), Some(1));
/// // 2° short and up to 3 days: he may or may not.
/// assert_eq!(Beyond { least: 1.0, most: 3.0 }.sankrantis(2.0), None);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beyond {
    /// The fewest days the month can run past the edge.
    pub least: f64,
    /// The most.
    pub most: f64,
}

impl Beyond {
    /// The same reach, from an edge `days` further in.
    ///
    /// ```
    /// use teistro_calendar::lunisolar::Beyond;
    ///
    /// assert_eq!(Beyond { least: 1.0, most: 3.0 }.and(2.0), Beyond { least: 3.0, most: 5.0 });
    /// ```
    #[must_use]
    pub fn and(self, days: f64) -> Beyond {
        Beyond {
            least: self.least + days,
            most: self.most + days,
        }
    }

    /// How many sign boundaries the Sun passes in the stretch past the
    /// edge, the first `distance_deg` from where he stands there, when
    /// his least and greatest rates settle it; `None` when they do not.
    ///
    /// ```
    /// use teistro_calendar::lunisolar::Beyond;
    ///
    /// // 40° to the first boundary and at most 10 days: he passes none.
    /// assert_eq!(Beyond { least: 5.0, most: 10.0 }.sankrantis(40.0), Some(0));
    /// ```
    #[must_use]
    pub fn sankrantis(self, distance_deg: f64) -> Option<usize> {
        let sun = teistro_port_ephemeris::Body::Sun;
        let slowest = teistro_astro::events::least_rate(sun)?;
        let fastest = teistro_astro::events::greatest_rate(sun);
        let (surely, at_most) = (slowest * self.least, fastest * self.most);
        let passed = |reach: f64| {
            (0..3)
                .take_while(|k| distance_deg + 30.0 * f64::from(*k) <= reach)
                .count()
        };
        let certain = passed(surely);
        (certain == passed(at_most)).then_some(certain)
    }
}

/// [`kind_of`] for a month the coverage may have cut: the sankrantis
/// counted inside the span, and those past an open end counted from the
/// Sun at the edge when his rates settle them (SR-136, C2246). A span
/// that reaches past the model's own coverage is cut there the same way.
///
/// ```
/// use teistro_siddhanta::SuryaSiddhanta;
/// use teistro_calendar::lunisolar::{kind_of, kind_within, month_at};
/// use teistro_core::quantity::{JulianDay, Utc};
///
/// // Uncut, it is the month's own kind.
/// let text = SuryaSiddhanta::text();
/// let month = month_at(&text, &text, JulianDay::<Utc>::literal(2_432_412.5))?;
/// assert_eq!(kind_within(&text, month.from, month.to, None, None)?, kind_of(&text, month.from, month.to)?);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// As [`kind_of`], and `OUT_OF_RANGE` on `date` when a sankranti may or
/// may not fall in a stretch the coverage does not hold, so that the
/// kind cannot be known from inside it.
pub fn kind_within(
    sun: &dyn SolarModel,
    from: JulianDay<Utc>,
    to: JulianDay<Utc>,
    before: Option<Beyond>,
    after: Option<Beyond>,
) -> Result<MonthKind, Error> {
    let coverage = sun.coverage();
    let past = |reach: Option<Beyond>, days: f64| match reach {
        _ if days <= 0.0 => reach,
        Some(reach) => Some(reach.and(days)),
        None => Some(Beyond {
            least: days,
            most: days,
        }),
    };
    let (start, end) = (from.get().max(coverage.from), to.get().min(coverage.to));
    let before = past(before, start - from.get());
    let after = past(after, to.get() - end);
    let mut count = sankrantis_in(sun, start, end)?.len();
    let outside = |count: Option<usize>, side: &str| {
        count.ok_or_else(|| {
            Error::new(Status::OutOfRange, format!(
                "the lunar month from {from} to {to} may hold a sankranti {side} the ephemeris's coverage, so its kind is not known"
            ))
            .with_field("date")
        })
    };
    if let Some(reach) = before {
        let into = sun.sidereal_sun_deg(start)?.rem_euclid(30.0);
        count += outside(reach.sankrantis(into), "before")?;
    }
    if let Some(reach) = after {
        let short = 30.0 - sun.sidereal_sun_deg(end)?.rem_euclid(30.0);
        count += outside(reach.sankrantis(short), "after")?;
    }
    MonthKind::of(count).ok_or_else(|| {
        Error::new(
            Status::Internal,
            format!(
                "the lunar month from {from} to {to} holds {count} sankrantis, and a month cannot hold more than two"
            ),
        )
    })
}

/// What kind of month a span is, from the sankrantis inside it.
///
/// Split out of [`month_at`] because a caller that already knows the
/// month's bounds — `panchanga` finds them for the limbs anyway — should
/// not find them twice, and because the rule is then one function whether
/// the sky is the text's or a provider's.
///
/// ```
/// use teistro_siddhanta::SuryaSiddhanta;
/// use teistro_calendar::lunisolar::{kind_of, month_at};
/// use teistro_core::quantity::{JulianDay, Utc};
///
/// // Given the bounds, the kind is the month's own.
/// let text = SuryaSiddhanta::text();
/// let month = month_at(&text, &text, JulianDay::<Utc>::literal(2_432_412.5))?;
/// assert_eq!(kind_of(&text, month.from, month.to)?, month.kind);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// The model's own refusal, or — impossibly for a real sky — a span
/// holding more than two sankrantis, which is `INTERNAL` rather than a
/// fourth kind.
pub fn kind_of(
    sun: &dyn SolarModel,
    from: JulianDay<Utc>,
    to: JulianDay<Utc>,
) -> Result<MonthKind, Error> {
    let sankrantis = sankrantis_in(sun, from.get(), to.get())?;
    MonthKind::of(sankrantis.len()).ok_or_else(|| {
        Error::new(
            Status::Internal,
            format!(
                "the lunar month from {from} to {to} holds {} sankrantis, and a month cannot hold more than two",
                sankrantis.len()
            ),
        )
    })
}

/// The lunar month a moment falls in, and what kind of month it is.
///
/// The two models must answer in the same sky: the month is bounded by
/// the Moon's new moons and named by the Sun's signs, and mixing a
/// classical Moon with a modern Sun gives a month bounded by one and
/// named by the other. `SuryaSiddhanta` implements both, so the ordinary
/// call passes it twice.
///
/// ```
/// use teistro_siddhanta::SuryaSiddhanta;
/// use teistro_calendar::lunisolar::month_at;
/// use teistro_core::quantity::{JulianDay, Utc};
///
/// let text = SuryaSiddhanta::text();
/// let at = JulianDay::<Utc>::literal(2_451_545.0);
/// let month = month_at(&text, &text, at)?;
/// assert!(month.from.get() <= at.get() && at.get() < month.to.get());
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// Either model's own refusal, a search that does not converge, or —
/// impossibly for a real sky — a month holding more than two sankrantis,
/// which is `INTERNAL` rather than a fourth kind.
pub fn month_at(
    sun: &dyn SolarModel,
    moon: &dyn LunarModel,
    at: JulianDay<Utc>,
) -> Result<LunarMonthSpan, Error> {
    // The month is bounded by the new moon at or before `at` and the one
    // after it. Searching backwards for the *first* new moon in a window
    // finds the wrong one whenever two fall in it, so the search runs
    // forwards from `at` and steps back one month from what it finds.
    let after = next_new_moon(moon, at)?;
    let (from, to) = if after.get() - at.get() < TOLERANCE_DAYS {
        // `at` is itself a new moon, so it opens the month rather than
        // closing the one before.
        (after, next_new_moon(moon, forward(after, 1.0)?)?)
    } else {
        (
            next_new_moon(moon, back(after, SYNODIC_DAYS + 1.0)?)?,
            after,
        )
    };
    let kind = kind_of(sun, from, to)?;
    Ok(LunarMonthSpan {
        from,
        to,
        sign: sign_at(sun, from.get())?,
        kind,
    })
}

/// An instant so many days earlier.
fn back(at: JulianDay<Utc>, days: f64) -> Result<JulianDay<Utc>, Error> {
    JulianDay::try_new(at.get() - days).map_err(Error::from)
}

/// An instant so many days later.
fn forward(at: JulianDay<Utc>, days: f64) -> Result<JulianDay<Utc>, Error> {
    JulianDay::try_new(at.get() + days).map_err(Error::from)
}

/// The month of a Kartikadi year an amanta month is, 1 for Kartika to 12
/// for Ashwina: the count Nepal Sambat and the Vira Nirvana Samvat both
/// number their years by, each opening at Kartika Shukla Pratipada.
///
/// ```
/// use teistro_calendar::lunisolar::kartikadi_month;
/// use teistro_core::catalogue::Masa;
///
/// assert_eq!(kartikadi_month(Masa::Kartika), 1);
/// assert_eq!(kartikadi_month(Masa::Chaitra), 6);
/// assert_eq!(kartikadi_month(Masa::Ashwina), 12);
/// ```
#[must_use]
#[allow(clippy::cast_possible_truncation, reason = "at most 12")]
pub const fn kartikadi_month(amanta: Masa) -> u8 {
    ((amanta.id() + 12 - Masa::Kartika.id()) % 12 + 1) as u8
}

/// An estimate of the middle of the Kartikadi year a day in an amanta
/// month falls in: its sunrise moved by the months between.
///
/// An adhika month moves the estimate by a month at most, and the middle
/// stands about four months from either end of its civil year: that is
/// the margin a count of years by the civil year the middle falls in has
/// for the sidereal months' drift through the civil year, a day in
/// seventy years (`03-design/nepal-sambat-measured.md`).
///
/// ```
/// use teistro_calendar::lunisolar::kartikadi_middle;
/// use teistro_calendar::{CalendarSystem, Gregorian};
/// use teistro_core::catalogue::Masa;
/// use teistro_core::quantity::JulianDay;
///
/// // The Kartikadi year opening in November 2026 has its middle in 2027.
/// let middle = kartikadi_middle(Masa::Kartika, JulianDay::literal(2_461_369.5));
/// assert_eq!(Gregorian.date_of(middle)?.year, 2027);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[must_use]
pub fn kartikadi_middle(amanta: Masa, sunrise: JulianDay<Utc>) -> FixedDay {
    let (day, _) = FixedDay::from_jd(sunrise);
    let to_middle = (5.5 - f64::from(kartikadi_month(amanta) - 1)) * SYNODIC_DAYS;
    #[allow(
        clippy::cast_possible_truncation,
        reason = "at most six months of days"
    )]
    day.plus_days(to_middle.round() as i64)
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::expect_used,
        clippy::panic,
        clippy::unwrap_used,
        reason = "a test fails by panicking and names the month at fault"
    )]

    use super::{LunarModel, MonthKind, month_at, sankrantis_in, sankrantis_searched, sign_at};
    use crate::solar::sankranti::find_sankranti;
    use teistro_core::quantity::{JulianDay, Utc};
    use teistro_siddhanta::{Parameters, SuryaSiddhanta, Trig};

    fn text() -> SuryaSiddhanta {
        SuryaSiddhanta::new(Parameters::TEXT, Trig::Exact)
    }

    /// The two months the corpus marks adhika are the two the rule finds.
    ///
    /// Delhi in August 1947 and Fairbanks in June 2015 are the only
    /// adhika months the corpus records, and they are the whole of the
    /// evidence it can give: it records the answer and none of the
    /// inputs, so it can falsify a wrong rule and cannot derive the right
    /// one (`calendar-indian-lunisolar-measured.md` §2).
    #[test]
    fn the_two_recorded_adhika_months_are_found() {
        let model = text();
        for (jd, what) in [
            (2_432_412.5, "Delhi, 15 August 1947"),
            (2_457_194.5, "Fairbanks, 21 June 2015"),
        ] {
            let month = month_at(&model, &model, JulianDay::<Utc>::literal(jd))
                .unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(month.kind, MonthKind::Adhika, "{what}");
        }
    }

    /// An adhika month and the nija month after it share a name.
    ///
    /// The design's §4: the Sun stands in the same sign at both new
    /// moons, so the naming rule needs no case for the intercalary month.
    /// August 1947 is Shravana twice over.
    #[test]
    fn an_adhika_month_and_the_next_share_a_sign() {
        let model = text();
        let adhika = month_at(&model, &model, JulianDay::<Utc>::literal(2_432_412.5))
            .expect("the adhika month");
        let next = month_at(
            &model,
            &model,
            JulianDay::<Utc>::literal(adhika.to.get() + 1.0),
        )
        .expect("the month after it");
        assert_eq!(adhika.kind, MonthKind::Adhika);
        assert_eq!(next.kind, MonthKind::Nija);
        assert_eq!(
            adhika.sign, next.sign,
            "the intercalary month and the true one take the same name"
        );
    }

    /// A run of months is contiguous, and every one is classified.
    ///
    /// The classification is total — the measurement found no month in
    /// 12 368 holding three sankrantis — so a walk over a year must find
    /// a kind for each and no gap between them.
    #[test]
    fn a_year_of_months_is_contiguous_and_classified() {
        let model = text();
        let mut at = JulianDay::<Utc>::literal(2_451_545.0);
        let mut previous_end: Option<f64> = None;
        for step in 0..13 {
            let month =
                month_at(&model, &model, at).unwrap_or_else(|e| panic!("month {step}: {e}"));
            assert!(month.from.get() <= at.get() && at.get() < month.to.get());
            assert!(month.sign < 12);
            if let Some(end) = previous_end {
                assert!(
                    (month.from.get() - end).abs() < 1e-3,
                    "month {step} opens where the last closed"
                );
            }
            previous_end = Some(month.to.get());
            at = JulianDay::literal(month.to.get() + 1.0);
        }
    }

    /// Counting a span's sankrantis from the Sun at its two ends is
    /// counting the ones a search finds: for every length a lunar month
    /// has and more, and with either end close about a sankranti, where the
    /// two readings alone would not do.
    #[test]
    fn two_readings_count_the_sankrantis_a_search_finds() {
        let model = text();
        let same = |from: f64, to: f64| {
            assert_eq!(
                sankrantis_in(&model, from, to).unwrap(),
                sankrantis_searched(&model, from, to).unwrap(),
                "{from} to {to}"
            );
        };
        let mut near = 0;
        for step in 0..400_u32 {
            let from = 2_440_000.5 + f64::from(step) * 7.3;
            same(from, from + 29.53);
            same(from, from + f64::from(step % 60) + 0.5);
            let sign = (sign_at(&model, from).unwrap() + 1) % 12;
            let entry = find_sankranti(&model, sign, JulianDay::literal(from))
                .unwrap()
                .instant
                .get();
            for off in [-2e-3, -5e-4, -1e-5, 0.0, 1e-5, 5e-4, 2e-3] {
                same(entry + off - 29.53, entry + off);
                same(entry + off, entry + off + 29.53);
                near += 1;
            }
        }
        assert_eq!(near, 2_800);
        same(2_440_000.5, 2_440_000.5);
        same(2_440_000.5, 2_440_100.5);
    }

    /// A kshaya month is found where the measurement says one is.
    ///
    /// The corpus records none, so this is the rule held to the
    /// measurement rather than to an authority — which is what the design
    /// page says the state of it is. The month is the one the pass finds
    /// around January 1964.
    #[test]
    fn a_kshaya_month_is_found_where_the_measurement_says() {
        let model = text();
        let month = month_at(&model, &model, JulianDay::<Utc>::literal(2_438_395.0))
            .expect("the month of January 1964");
        assert_eq!(
            month.kind,
            MonthKind::Kshaya,
            "the measurement puts a kshaya month here"
        );
    }

    /// The Moon a model gives is the Moon the month is bounded by.
    #[test]
    fn the_elongation_is_nought_at_a_month_boundary() {
        let model = text();
        let month =
            month_at(&model, &model, JulianDay::<Utc>::literal(2_451_545.0)).expect("a month");
        for edge in [month.from.get(), month.to.get()] {
            let elongation = model.elongation_deg(edge).expect("the text answers");
            let from_zero = elongation.min(360.0 - elongation);
            assert!(
                from_zero < 1e-3,
                "a month boundary is a new moon, not {elongation}°"
            );
        }
    }
}
