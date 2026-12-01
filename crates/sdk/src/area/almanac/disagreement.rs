//! Where two reckonings of the same days disagree, and why
//! (`03-design/setup-disagreements.md`): the official day an app shows
//! beside the modern one, with the instants that explain each difference,
//! and on every row a reason from a closed set and the margin it turned on
//! (§7, SR-94).

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use teistro_calendar::lunisolar::{MonthKind, MonthMargin};
use teistro_calendar::{CalendarDate, FixedDay};
use teistro_core::catalogue::{
    Calendar, Karana, Kind, Masa, Nakshatra, Tithi, Yoga, write_in_full,
};
use teistro_core::envelope::{Envelope, Hash, Provenance};
use teistro_core::error::Error;
use teistro_core::interval::Interval;
use teistro_core::quantity::{JulianDay, Place, Utc};
use teistro_core::settings::{Moves, SettingsQuery};
use teistro_panchanga::almanac::Panchanga;
use teistro_panchanga::festival::{EkadashiFast, Observance, Observances};
use teistro_panchanga::month::LunarMonth;
use teistro_panchanga::span::Span;
use teistro_time::ZoneSpec;

use super::AlmanacArea;
use crate::DayClock;
use crate::area::system_of;
use crate::asked::{DayAsked, place_of};
use crate::context::Context;
use crate::festival_request::FestivalRequest;

/// Minutes in a day.
const MINUTES: f64 = 1440.0;

/// Seconds in a day.
const SECONDS: f64 = 86_400.0;

/// Two instants within this many seconds are one instant to the reason
/// (C2430): two contexts over one engine share a sunrise to the bit, and
/// two engines' sunrises differ by some 0.03 to 3 s, which must not read
/// as a sunrise that moved a limb.
const SAME_SECONDS: f64 = 1.0;

/// Two skies' new moons of one lunation lie hours apart and of
/// neighbouring lunations a month apart: a pair nearer than this, in
/// days, opens one lunation.
const ONE_LUNATION_DAYS: f64 = 14.0;

/// Why two reckonings disagree on a row of a comparison, from a closed
/// set (`03-design/setup-disagreements.md` §7, C2430). Each is localised
/// in the settings messages, a label and a one-line note
/// ([`DisagreementReason::label_key`], [`DisagreementReason::note_key`]).
///
/// ```
/// use teistro::DisagreementReason;
///
/// let reason = DisagreementReason::LimbAtSunrise;
/// assert_eq!(reason.key(), "LIMB_AT_SUNRISE");
/// assert_eq!(reason.label_key(), "sdk.settings.reason.limbAtSunrise.label");
/// assert_eq!(serde_json::to_value(reason)?, "LIMB_AT_SUNRISE");
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DisagreementReason {
    /// The two decide a lunar month otherwise: one keeps an adhika or a
    /// kshaya month the other does not, so the lunation is named or
    /// marked apart (SR-92).
    MonthDecision,
    /// A limb's end moved across the sunrise both share: the two skies
    /// place the end on opposite sides of it.
    LimbAtSunrise,
    /// The sunrise moved across a limb's end: the end alone, against the
    /// other's sunrise, would fall on the other side.
    Sunrise,
    /// The two skies differ in a way no single instant at sunrise names:
    /// a member one sky skips, or a festival's own window (aparahna,
    /// pradosha, nishitha) the sky moved.
    Model,
    /// The same sky and sunrise, read by another rule: a scheme, a
    /// table, or a festival's rule.
    Rule,
}

impl DisagreementReason {
    /// The five, in the order they are written.
    ///
    /// ```
    /// use teistro::DisagreementReason;
    ///
    /// assert_eq!(
    ///     DisagreementReason::ALL.map(DisagreementReason::key),
    ///     ["MONTH_DECISION", "LIMB_AT_SUNRISE", "SUNRISE", "MODEL", "RULE"]
    /// );
    /// ```
    pub const ALL: [DisagreementReason; 5] = [
        DisagreementReason::MonthDecision,
        DisagreementReason::LimbAtSunrise,
        DisagreementReason::Sunrise,
        DisagreementReason::Model,
        DisagreementReason::Rule,
    ];

    /// The code as the record writes it, `"MONTH_DECISION"`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            DisagreementReason::MonthDecision => "MONTH_DECISION",
            DisagreementReason::LimbAtSunrise => "LIMB_AT_SUNRISE",
            DisagreementReason::Sunrise => "SUNRISE",
            DisagreementReason::Model => "MODEL",
            DisagreementReason::Rule => "RULE",
        }
    }

    /// The name its messages are kept under, `monthDecision`.
    const fn message(self) -> &'static str {
        match self {
            DisagreementReason::MonthDecision => "monthDecision",
            DisagreementReason::LimbAtSunrise => "limbAtSunrise",
            DisagreementReason::Sunrise => "sunrise",
            DisagreementReason::Model => "model",
            DisagreementReason::Rule => "rule",
        }
    }

    /// The key of its short label in the locale packs,
    /// `sdk.settings.reason.<reason>.label`.
    ///
    /// ```
    /// use teistro::{Context, DisagreementReason, Ephemeris, Params};
    ///
    /// let sdk = Context::builder().locale("en-Latn").ephemeris([Ephemeris::None]).build()?;
    /// let label = sdk.intl().render(&DisagreementReason::Sunrise.label_key(), &Params::new());
    /// assert_eq!(label.text, "Sunrise");
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn label_key(self) -> String {
        format!("sdk.settings.reason.{}.label", self.message())
    }

    /// The key of its one-line note in the locale packs,
    /// `sdk.settings.reason.<reason>.note`.
    ///
    /// ```
    /// use teistro::DisagreementReason;
    ///
    /// assert_eq!(DisagreementReason::Rule.note_key(), "sdk.settings.reason.rule.note");
    /// ```
    #[must_use]
    pub fn note_key(self) -> String {
        format!("sdk.settings.reason.{}.note", self.message())
    }
}

/// Whether two instants are one, to [`SAME_SECONDS`].
fn same(a: JulianDay<Utc>, b: JulianDay<Utc>) -> bool {
    ((a.get() - b.get()) * SECONDS).abs() <= SAME_SECONDS
}

/// The nearer of two signed distances, its sign kept: the first on a tie.
fn nearer(a: f64, b: f64) -> f64 {
    if b.abs() < a.abs() { b } else { a }
}

/// Minutes from a sunrise to an instant, negative before it.
fn minutes_from(sunrise: JulianDay<Utc>, at: JulianDay<Utc>) -> f64 {
    (at.get() - sunrise.get()) * MINUTES
}

/// One limb of one day as one reckoning names it at its sunrise.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "Reckoned{T}"))]
#[serde(rename_all = "camelCase")]
pub struct ReckonedLimb<T> {
    /// The member standing at this reckoning's sunrise.
    pub member: T,
    /// That member's own span under this reckoning's sky.
    pub span: Interval,
    /// This reckoning's sunrise.
    pub sunrise: JulianDay<Utc>,
    /// Where the two reckonings' members meet under this sky, when one
    /// follows the other: the reason, as an instant against the sunrise.
    pub change: Option<LimbChange>,
}

/// The instant one reckoning's member gives way to the other's, under one
/// sky.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LimbChange {
    /// The instant.
    pub at: JulianDay<Utc>,
    /// Minutes from that sky's sunrise to it, negative before sunrise.
    pub minutes_from_sunrise: f64,
}

/// One limb both reckonings name differently at sunrise.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "{T}Disagreement"))]
#[serde(rename_all = "camelCase")]
pub struct LimbDisagreement<T> {
    /// As the first context reckons it: the day the app shows.
    pub official: ReckonedLimb<T>,
    /// As the context it is compared with reckons it.
    pub other: ReckonedLimb<T>,
    /// Why: `LIMB_AT_SUNRISE` when the end moved across one sunrise,
    /// `SUNRISE` when the sunrise moved across one end, `MODEL` for two
    /// members that do not follow each other, `RULE` when the two skies
    /// and sunrises are one (C2430).
    pub reason: DisagreementReason,
    /// The minutes the difference turned on, signed as
    /// `minutes_from_sunrise` is: the nearer of the two sides' changes to
    /// its sunrise, or, with no change, the nearer edge of either side's
    /// span to its own sunrise.
    pub margin_minutes: f64,
}

/// One lunar month as one reckoning decides it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ReckonedMonth {
    /// Its amanta name: new moon to new moon.
    pub amanta: Masa,
    /// Whether it is ordinary, adhika or kshaya.
    pub kind: MonthKind,
    /// How near its decision came to another kind: the Sun against the
    /// nearest sign boundary at each of its new moons (SR-92).
    pub margin: MonthMargin,
}

/// A lunation both reckonings name or decide differently, over the run of
/// compared days it holds: a month one keeps adhika or kshaya and the
/// other does not, and each month after it named apart until the two
/// meet again.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct MonthDisagreement {
    /// The first compared day of the lunation.
    pub first: CalendarDate,
    /// The last, inclusive.
    pub last: CalendarDate,
    /// The month as the first context decides it.
    pub official: ReckonedMonth,
    /// As the context it is compared with does.
    pub other: ReckonedMonth,
    /// Why: always `MONTH_DECISION`.
    pub reason: DisagreementReason,
    /// The minutes the decision turned on: of the four new moons, the
    /// one nearest its sankranti, the new moon less the sankranti, so
    /// negative when the sankranti came after it.
    pub margin_minutes: f64,
}

/// A day on which some limb's member at sunrise differs.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DayDisagreement {
    /// The civil day.
    pub date: CalendarDate,
    /// The tithi, when it differs.
    pub tithi: Option<LimbDisagreement<Tithi>>,
    /// The nakshatra, when it differs.
    pub nakshatra: Option<LimbDisagreement<Nakshatra>>,
    /// The nitya yoga, when it differs.
    pub yoga: Option<LimbDisagreement<Yoga>>,
    /// The karana, when it differs.
    pub karana: Option<LimbDisagreement<Karana>>,
}

/// The days two reckonings disagree on, and what the other one was.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct DayDisagreements {
    /// The profile the other context resolved.
    pub other_profile: String,
    /// The other context's settings hash, so a stored comparison is known
    /// stale when either side's settings change.
    pub other_settings_hash: Hash,
    /// How many days were compared.
    pub compared: usize,
    /// The lunations named or decided apart, in order. A day whose
    /// sunrise falls between the two skies' new moons is in another
    /// lunation under each: that is its tithi's difference, a day row,
    /// not a month's. A month whose new moons the ephemeris's coverage cut
    /// off carries no margin and is not compared.
    pub months: Vec<MonthDisagreement>,
    /// The days that differ, in order.
    pub days: Vec<DayDisagreement>,
}

/// One rule's occurrence both reckonings give a different day or file
/// under a different month, or one gives and the other does not.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct FestivalDisagreement {
    /// The rule's key.
    pub rule: String,
    /// The occurrence's amanta month as the first context names it, or as
    /// the other does when only it gives one. Each side's own is in its
    /// record: the two differ where the skies place an adhika month apart.
    pub month: Masa,
    /// Whether that month is adhika, the same way.
    pub adhika: bool,
    /// The first context's day and why, with each day's extent of the
    /// rite's window, which is the reason; absent when it gives none.
    pub official: Option<Observance>,
    /// The other context's.
    pub other: Option<Observance>,
    /// Why (C2430): `RULE` when the two skies and sunrises are one;
    /// `MONTH_DECISION` when a month row holds either side's day; else the
    /// reason of the first tithi row between the two days; else `MODEL`,
    /// the festival's own window or a tithi one sky skips.
    pub reason: DisagreementReason,
    /// The minutes the difference turned on: the month row's or the day
    /// row's it was read from, signed as theirs are, or the lesser of the
    /// two sides' `marginSeconds`, in minutes.
    pub margin_minutes: f64,
}

/// One Ekadashi both reckonings fast on another day or name for another
/// month, or one fasts and the other does not.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct EkadashiDisagreement {
    /// The rule's key.
    pub rule: String,
    /// The Ekadashi.
    pub tithi: Tithi,
    /// Its amanta month as the first context names it, or as the other
    /// does when only it fasts; each side's own is in its record.
    pub month: Masa,
    /// Whether that month is adhika, the same way.
    pub adhika: bool,
    /// The first context's fast, with the vedha and excess that decided.
    pub official: Option<EkadashiFast>,
    /// The other context's.
    pub other: Option<EkadashiFast>,
    /// Why, as a festival row's.
    pub reason: DisagreementReason,
    /// The minutes the difference turned on, as a festival row's.
    pub margin_minutes: f64,
}

/// The festivals two reckonings disagree on.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct FestivalDisagreements {
    /// The profile the other context resolved.
    pub other_profile: String,
    /// The other context's settings hash.
    pub other_settings_hash: Hash,
    /// How many observances and fasts the first context gave.
    pub compared: usize,
    /// The observances that differ, in the first context's order, then
    /// the ones only the other gives.
    pub observances: Vec<FestivalDisagreement>,
    /// The Ekadashi fasts that differ, the same way.
    pub ekadashis: Vec<EkadashiDisagreement>,
}

/// Why one limb differs and the minutes it turned on (C2430), from the
/// two sides' instants alone: nothing is reckoned again.
fn explained<T>(
    official: &ReckonedLimb<T>,
    other: &ReckonedLimb<T>,
    skies: bool,
) -> (DisagreementReason, f64) {
    let (Some(a), Some(b)) = (official.change, other.change) else {
        // No instant names the difference: how far each side's sunrise
        // stands inside its own member is what a sky would have to move.
        let edge = |side: &ReckonedLimb<T>| {
            nearer(
                minutes_from(side.sunrise, side.span.from),
                minutes_from(side.sunrise, side.span.to),
            )
        };
        let reason = if skies {
            DisagreementReason::Model
        } else {
            DisagreementReason::Rule
        };
        return (reason, nearer(edge(official), edge(other)));
    };
    let reason = if !skies {
        DisagreementReason::Rule
    } else if same(official.sunrise, other.sunrise) {
        DisagreementReason::LimbAtSunrise
    } else if same(a.at, b.at) {
        DisagreementReason::Sunrise
    } else {
        // Both moved: the official end against the other's sunrise. If
        // the sunrise alone puts it on the other side, the sunrise is
        // the reason; if it does not, the end's move is.
        let ahead = |sunrise: JulianDay<Utc>| a.at.get() >= sunrise.get();
        if ahead(official.sunrise) == ahead(other.sunrise) {
            DisagreementReason::LimbAtSunrise
        } else {
            DisagreementReason::Sunrise
        }
    };
    (
        reason,
        nearer(a.minutes_from_sunrise, b.minutes_from_sunrise),
    )
}

/// One reckoning's spans of a limb from its sunrise on, with that sunrise.
type Reckoned<'a, T> = (&'a [Span<T>], JulianDay<Utc>);

/// One limb's disagreement on a day, or none when both name one member.
fn limb<T: Copy + PartialEq>(
    (ours, ours_sunrise): Reckoned<'_, T>,
    (theirs, theirs_sunrise): Reckoned<'_, T>,
    skies: bool,
) -> Option<LimbDisagreement<T>> {
    let (mine, other) = (ours.first()?, theirs.first()?);
    if mine.member == other.member {
        return None;
    }
    let change = |at: JulianDay<Utc>, sunrise: JulianDay<Utc>| LimbChange {
        at,
        minutes_from_sunrise: minutes_from(sunrise, at),
    };
    // Which side runs ahead: the other names the member after ours (ours
    // still stands at our sunrise, and had ended by theirs), or the one
    // before. A pair that is neither -- a member one sky skips -- has no
    // single instant to blame.
    let (official, theirs_change) = if ours.get(1).is_some_and(|s| s.member == other.member) {
        (
            Some(change(mine.whole.to, ours_sunrise)),
            Some(change(other.whole.from, theirs_sunrise)),
        )
    } else if theirs.get(1).is_some_and(|s| s.member == mine.member) {
        (
            Some(change(mine.whole.from, ours_sunrise)),
            Some(change(other.whole.to, theirs_sunrise)),
        )
    } else {
        (None, None)
    };
    let official = ReckonedLimb {
        member: mine.member,
        span: mine.whole,
        sunrise: ours_sunrise,
        change: official,
    };
    let other = ReckonedLimb {
        member: other.member,
        span: other.whole,
        sunrise: theirs_sunrise,
        change: theirs_change,
    };
    let (reason, margin_minutes) = explained(&official, &other, skies);
    Some(LimbDisagreement {
        official,
        other,
        reason,
        margin_minutes,
    })
}

/// The disagreement of one day, or none; `skies` says whether the two
/// contexts' skies or sunrises differ at all.
fn day(ours: &Panchanga, theirs: &Panchanga, skies: bool) -> Option<DayDisagreement> {
    let (a, b) = (ours.day.sunrise, theirs.day.sunrise);
    let found = DayDisagreement {
        date: ours.day.date.clone(),
        tithi: limb((&ours.limbs.tithi, a), (&theirs.limbs.tithi, b), skies),
        nakshatra: limb(
            (&ours.limbs.nakshatra, a),
            (&theirs.limbs.nakshatra, b),
            skies,
        ),
        yoga: limb((&ours.limbs.yoga, a), (&theirs.limbs.yoga, b), skies),
        karana: limb((&ours.limbs.karana, a), (&theirs.limbs.karana, b), skies),
    };
    (found.tithi.is_some()
        || found.nakshatra.is_some()
        || found.yoga.is_some()
        || found.karana.is_some())
    .then_some(found)
}

/// A day's month as its reckoning decided it, or none for a month the
/// coverage cut off, which knows no new moons.
fn reckoned(month: &LunarMonth) -> Option<ReckonedMonth> {
    Some(ReckonedMonth {
        amanta: month.amanta,
        kind: month.kind,
        margin: month.margin?,
    })
}

/// The nearer of a month's two new moons to its sankranti, minutes,
/// signed.
fn signed_least(margin: &MonthMargin) -> f64 {
    nearer(margin.opening.minutes, margin.closing.minutes)
}

/// The lunations two reckonings of the same days name or decide apart,
/// each over its run of days: each day with its month under either.
fn months<'a>(
    days: impl Iterator<Item = (&'a CalendarDate, &'a LunarMonth, &'a LunarMonth)>,
) -> Vec<MonthDisagreement> {
    let mut found: Vec<MonthDisagreement> = Vec::new();
    for (date, a, b) in days {
        let (Some(mine), Some(other)) = (reckoned(a), reckoned(b)) else {
            continue;
        };
        let one_lunation =
            (mine.margin.opening.new_moon.get() - other.margin.opening.new_moon.get()).abs()
                < ONE_LUNATION_DAYS;
        if !one_lunation || (mine.amanta, mine.kind) == (other.amanta, other.kind) {
            continue;
        }
        match found.last_mut() {
            Some(row) if row.official == mine && row.other == other => {
                row.last = date.clone();
            }
            _ => found.push(MonthDisagreement {
                first: date.clone(),
                last: date.clone(),
                official: mine,
                other,
                reason: DisagreementReason::MonthDecision,
                margin_minutes: nearer(signed_least(&mine.margin), signed_least(&other.margin)),
            }),
        }
    }
    found
}

/// Whether two spans of one occurrence, one under each sky, overlap: the
/// two reckonings move a tithi by minutes or hours, never by a day, so the
/// same occurrence overlaps itself and the next one does not.
pub(super) fn overlap(a: Interval, b: Interval) -> bool {
    a.from.get() < b.to.get() && b.from.get() < a.to.get()
}

/// One occurrence under both reckonings, or under the one that gives it.
enum Pair<A> {
    /// Both give it, differently.
    Both(A, A),
    /// Only the first context gives it.
    Official(A),
    /// Only the context it is compared with does.
    Other(A),
}

/// Pairs each of `ours` with the occurrence of `theirs` it is (`same`),
/// and keeps the pairs that differ (`differs`) and the unpaired on either
/// side.
fn paired<A: Clone>(
    ours: &[A],
    theirs: &[A],
    same: impl Fn(&A, &A) -> bool,
    differs: impl Fn(&A, &A) -> bool,
) -> Vec<Pair<A>> {
    let mut taken = vec![false; theirs.len()];
    let mut found = Vec::new();
    for mine in ours {
        let partner = theirs
            .iter()
            .zip(taken.iter_mut())
            .find(|(other, taken)| !**taken && same(mine, other));
        match partner {
            Some((other, taken)) => {
                *taken = true;
                if differs(mine, other) {
                    found.push(Pair::Both(mine.clone(), other.clone()));
                }
            }
            None => found.push(Pair::Official(mine.clone())),
        }
    }
    for (other, _) in theirs.iter().zip(&taken).filter(|(_, taken)| !**taken) {
        found.push(Pair::Other(other.clone()));
    }
    found
}

/// What a festival row's reason reads of one side's occurrence.
trait Occurrence: Clone {
    /// The day it is kept on.
    fn day(&self) -> &CalendarDate;
    /// How far the place can move before the day does, seconds.
    fn margin_seconds(&self) -> f64;
}

impl Occurrence for Observance {
    fn day(&self) -> &CalendarDate {
        &self.day
    }
    fn margin_seconds(&self) -> f64 {
        self.margin_seconds
    }
}

impl Occurrence for EkadashiFast {
    fn day(&self) -> &CalendarDate {
        &self.day
    }
    fn margin_seconds(&self) -> f64 {
        self.margin_seconds
    }
}

impl<A: Occurrence> Pair<A> {
    /// The side that is there: the first context's when both are.
    fn known(&self) -> &A {
        match self {
            Pair::Both(side, _) | Pair::Official(side) | Pair::Other(side) => side,
        }
    }

    /// The sides that are there.
    fn sides(&self) -> impl Iterator<Item = &A> {
        let (official, other) = match self {
            Pair::Both(a, b) => (Some(a), Some(b)),
            Pair::Official(a) => (Some(a), None),
            Pair::Other(b) => (None, Some(b)),
        };
        official.into_iter().chain(other)
    }

    /// The first context's side and the other's, each absent where that
    /// reckoning does not give it.
    fn into_sides(self) -> (Option<A>, Option<A>) {
        match self {
            Pair::Both(a, b) => (Some(a), Some(b)),
            Pair::Official(a) => (Some(a), None),
            Pair::Other(b) => (None, Some(b)),
        }
    }
}

/// A civil day as a count, so days of any calendar compare.
fn fixed(date: &CalendarDate) -> Result<FixedDay, Error> {
    system_of(date.calendar)?.fixed_of(date)
}

/// What a festival row's reason is read from (C2430): whether the skies
/// differ, and the month and tithi rows of the days between the
/// festivals' days.
struct Explainer {
    /// Whether the two contexts' skies or sunrises differ at all.
    skies: bool,
    /// Each month row's first and last day and its margin.
    months: Vec<(FixedDay, FixedDay, f64)>,
    /// Each tithi row's day, reason and margin.
    tithis: Vec<(FixedDay, DisagreementReason, f64)>,
}

impl Explainer {
    fn of(skies: bool, days: Option<&DayDisagreements>) -> Result<Explainer, Error> {
        let (mut months, mut tithis) = (Vec::new(), Vec::new());
        if let Some(found) = days {
            for month in &found.months {
                months.push((
                    fixed(&month.first)?,
                    fixed(&month.last)?,
                    month.margin_minutes,
                ));
            }
            for day in &found.days {
                if let Some(tithi) = &day.tithi {
                    tithis.push((fixed(&day.date)?, tithi.reason, tithi.margin_minutes));
                }
            }
        }
        Ok(Explainer {
            skies,
            months,
            tithis,
        })
    }

    /// The reason and margin of one festival row.
    fn explain<A: Occurrence>(&self, pair: &Pair<A>) -> Result<(DisagreementReason, f64), Error> {
        let least = pair
            .sides()
            .map(|side| side.margin_seconds().abs() / 60.0)
            .fold(f64::INFINITY, f64::min);
        if !self.skies {
            return Ok((DisagreementReason::Rule, least));
        }
        let days = pair
            .sides()
            .map(|side| fixed(side.day()))
            .collect::<Result<Vec<_>, Error>>()?;
        let (Some(&low), Some(&high)) = (days.iter().min(), days.iter().max()) else {
            return Ok((DisagreementReason::Model, least));
        };
        if let Some(&(_, _, margin)) = self
            .months
            .iter()
            .find(|(first, last, _)| days.iter().any(|day| first <= day && day <= last))
        {
            return Ok((DisagreementReason::MonthDecision, margin));
        }
        Ok(self
            .tithis
            .iter()
            .find(|(day, ..)| low <= *day && *day <= high)
            .map_or(
                (DisagreementReason::Model, least),
                |&(_, reason, margin)| (reason, margin),
            ))
    }
}

/// The observances and fasts two answers give differently, unexplained.
fn festivals(
    ours: &Observances,
    theirs: &Observances,
) -> (Vec<Pair<Observance>>, Vec<Pair<EkadashiFast>>) {
    let observances = paired(
        &ours.observances,
        &theirs.observances,
        // One occurrence is one rule over one tithi, whatever month each sky
        // files it under: in 2028 the text has an adhika Kartika the modern
        // sky lacks, and every month to January 2029 is named one apart.
        // Paired by label, each fast there read as two one-sided ones.
        |a, b| a.rule == b.rule && overlap(a.tithi, b.tithi),
        |a, b| a.day != b.day || a.month != b.month || a.adhika != b.adhika,
    );
    let ekadashis = paired(
        &ours.ekadashis,
        &theirs.ekadashis,
        |a, b| a.rule == b.rule && a.tithi == b.tithi && overlap(a.tithis[1], b.tithis[1]),
        |a, b| a.day != b.day || a.month != b.month || a.adhika != b.adhika,
    );
    (observances, ekadashis)
}

impl AlmanacArea<'_> {
    /// Whether this context's sky or sunrise differs from another's: a
    /// knob that moves either (`Moves::Sky`, `Moves::Sunrise`), or
    /// another engine. Where neither does, every difference is a rule's.
    fn skies_differ(
        self,
        other: &Context,
        ours: &Provenance,
        theirs: &Provenance,
    ) -> Result<bool, Error> {
        let engine = |provenance: &Provenance| {
            let provider = &provenance.provider;
            (
                provider.name.clone(),
                provider.version.clone(),
                provider.data_version.clone(),
            )
        };
        if engine(ours) != engine(theirs) {
            return Ok(true);
        }
        let diff = self
            .context
            .diff_settings(other, &SettingsQuery::default())?;
        Ok(diff
            .knobs
            .iter()
            .any(|knob| matches!(knob.moves, Moves::Sky | Moves::Sunrise)))
    }

    /// **Where this reckoning and another disagree**, day by day: the days
    /// between two dates, inclusive, on which the two name another member
    /// of some limb at sunrise, each limb with the member each names, its
    /// span, the sunrise, and the instant the two members meet under each
    /// sky; and the lunations the two name or decide apart
    /// (`03-design/setup-disagreements.md`). Every row carries a reason
    /// and the minutes it turned on (§7).
    ///
    /// The app's reckoning is this context's, `official` in the record;
    /// `other` is the one it explains. Both are reckoned at one place on
    /// one clock, each in one crossing.
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of`], for either context: a range of more than
    /// 366 days among them.
    pub fn disagreements(
        self,
        other: &Context,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        clock: impl Into<DayClock>,
    ) -> Result<Envelope<DayDisagreements>, Error> {
        let clock = clock.into();
        let days = |area: AlmanacArea<'_>| {
            area.unclocked()
                .clocked_from(&clock, from, |almanac, offset| {
                    almanac.of(from, to, place, offset)
                })
        };
        let mut ours = days(self)?;
        let theirs = days(other.almanac())?;
        clock.seal_answer(&mut ours.provenance);
        let skies = self.skies_differ(other, &ours.provenance, &theirs.provenance)?;
        let days = ours
            .value
            .iter()
            .zip(&theirs.value)
            .filter_map(|(a, b)| day(a, b, skies))
            .collect();
        Ok(Envelope::sealing(
            DayDisagreements {
                other_profile: other.profile().to_owned(),
                other_settings_hash: other.settings_hash(),
                compared: ours.value.len(),
                months: months(
                    ours.value
                        .iter()
                        .zip(&theirs.value)
                        .map(|(a, b)| (&a.day.date, &a.month, &b.month)),
                ),
                days,
            },
            ours.provenance,
        ))
    }

    /// **Where this reckoning and another put a festival on another day**:
    /// one festival request under both contexts, and each occurrence whose
    /// day differs or which only one of them gives, with each side's
    /// observance, its reason and the minutes it turned on
    /// (`03-design/setup-disagreements.md` §7). An observance carries the
    /// extent of the rite's window the tithi held on each of its two days.
    ///
    /// Where the skies differ, the reason is read from the days between
    /// each occurrence's two days, compared as
    /// [`AlmanacArea::disagreements`] compares them over the span the
    /// moved occurrences take inside the range.
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::festivals`], for either context.
    pub fn festival_disagreements(
        self,
        other: &Context,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        clock: impl Into<DayClock>,
        request: &FestivalRequest,
    ) -> Result<Envelope<FestivalDisagreements>, Error> {
        self.festivals_explained(other, (from, to), place, &clock.into(), request, None)
    }

    /// [`AlmanacArea::festival_disagreements`], reading the reasons from
    /// `days` when the days of the same range were compared already.
    fn festivals_explained(
        self,
        other: &Context,
        (from, to): (&CalendarDate, &CalendarDate),
        place: &Place,
        clock: &DayClock,
        request: &FestivalRequest,
        days: Option<&DayDisagreements>,
    ) -> Result<Envelope<FestivalDisagreements>, Error> {
        let mut ours = self.festivals_on((from, to), place, clock, request)?;
        let theirs = other
            .almanac()
            .festivals_on((from, to), place, clock, request)?;
        clock.seal_answer(&mut ours.provenance);
        let skies = self.skies_differ(other, &ours.provenance, &theirs.provenance)?;
        let (observances, ekadashis) = festivals(&ours.value, &theirs.value);
        let days = match days {
            Some(days) => Some(Cow::Borrowed(days)),
            None if skies => {
                let dates = observances
                    .iter()
                    .flat_map(Pair::sides)
                    .map(Occurrence::day)
                    .chain(ekadashis.iter().flat_map(Pair::sides).map(Occurrence::day));
                match span_of(dates, (from, to))? {
                    Some((first, last)) => Some(Cow::Owned(
                        self.disagreements(other, &first, &last, place, clock.clone())?
                            .value,
                    )),
                    None => None,
                }
            }
            None => None,
        };
        let explainer = Explainer::of(skies, days.as_deref())?;
        let observances = observances
            .into_iter()
            .map(|pair| {
                let (reason, margin_minutes) = explainer.explain(&pair)?;
                let known = pair.known();
                let (rule, month, adhika) = (known.rule.clone(), known.month, known.adhika);
                let (official, other) = pair.into_sides();
                Ok(FestivalDisagreement {
                    rule,
                    month,
                    adhika,
                    official,
                    other,
                    reason,
                    margin_minutes,
                })
            })
            .collect::<Result<_, Error>>()?;
        let ekadashis = ekadashis
            .into_iter()
            .map(|pair| {
                let (reason, margin_minutes) = explainer.explain(&pair)?;
                let known = pair.known();
                let (rule, tithi, month, adhika) =
                    (known.rule.clone(), known.tithi, known.month, known.adhika);
                let (official, other) = pair.into_sides();
                Ok(EkadashiDisagreement {
                    rule,
                    tithi,
                    month,
                    adhika,
                    official,
                    other,
                    reason,
                    margin_minutes,
                })
            })
            .collect::<Result<_, Error>>()?;
        Ok(Envelope::sealing(
            FestivalDisagreements {
                other_profile: other.profile().to_owned(),
                other_settings_hash: other.settings_hash(),
                compared: ours.value.observances.len() + ours.value.ekadashis.len(),
                observances,
                ekadashis,
            },
            ours.provenance,
        ))
    }
}

/// A bound of a span of days: its day number with the date it names.
type Bound<'d> = (FixedDay, &'d CalendarDate);

/// The first and last of some days, each held inside the range, or
/// none for no days.
fn span_of<'d>(
    dates: impl Iterator<Item = &'d CalendarDate>,
    (from, to): (&CalendarDate, &CalendarDate),
) -> Result<Option<(CalendarDate, CalendarDate)>, Error> {
    let (first, last) = (fixed(from)?, fixed(to)?);
    let mut found: Option<(Bound<'_>, Bound<'_>)> = None;
    for date in dates {
        let at = fixed(date)?;
        let held = if at < first {
            (first, from)
        } else if at > last {
            (last, to)
        } else {
            (at, date)
        };
        found = Some(match found {
            None => (held, held),
            Some((low, high)) => (
                if held.0 < low.0 { held } else { low },
                if held.0 > high.0 { held } else { high },
            ),
        });
    }
    Ok(found.map(|((_, low), (_, high))| (low.clone(), high.clone())))
}

/// The record's name where a binding sends it, which a refusal is named
/// under.
const DISAGREEMENTS: &str = "disagreements";

/// Where each catalogue member of a [`DayDisagreements`] sits, written in
/// full at the boundary as every other section's are.
const DAY_MEMBERS: [(&str, &str, Kind); 16] = [
    ("months", "first.calendar", Kind::Calendar),
    ("months", "first.era.era", Kind::Era),
    ("months", "last.calendar", Kind::Calendar),
    ("months", "last.era.era", Kind::Era),
    ("months", "official.amanta", Kind::Masa),
    ("months", "other.amanta", Kind::Masa),
    ("days", "date.calendar", Kind::Calendar),
    ("days", "date.era.era", Kind::Era),
    ("days", "tithi.official.member", Kind::Tithi),
    ("days", "tithi.other.member", Kind::Tithi),
    ("days", "nakshatra.official.member", Kind::Nakshatra),
    ("days", "nakshatra.other.member", Kind::Nakshatra),
    ("days", "yoga.official.member", Kind::Yoga),
    ("days", "yoga.other.member", Kind::Yoga),
    ("days", "karana.official.member", Kind::Karana),
    ("days", "karana.other.member", Kind::Karana),
];

impl DayDisagreements {
    /// The record as JSON, every catalogue member written as its full key:
    /// what the boundary carries and seals.
    ///
    /// # Errors
    ///
    /// `INTERNAL` if the record does not serialise, which one this crate
    /// built cannot do.
    pub fn in_full(&self) -> Result<Value, Error> {
        let mut value = serde_json::to_value(self).map_err(|error| {
            Error::internal(format!("the day disagreements did not serialise: {error}"))
        })?;
        for (list, path, kind) in DAY_MEMBERS {
            if let Some(items) = value.get_mut(list) {
                write_in_full(items, path, kind);
            }
        }
        Ok(value)
    }
}

impl FestivalDisagreements {
    /// The record as JSON, every catalogue member written as its full key,
    /// each side's observance or fast as the festival answer writes it:
    /// what the boundary carries and seals.
    ///
    /// # Errors
    ///
    /// `INTERNAL` if the record does not serialise, which one this crate
    /// built cannot do.
    pub fn in_full(&self) -> Result<Value, Error> {
        let mut value = serde_json::to_value(self).map_err(|error| {
            Error::internal(format!(
                "the festival disagreements did not serialise: {error}"
            ))
        })?;
        for list in ["observances", "ekadashis"] {
            let Some(items) = value.get_mut(list) else {
                continue;
            };
            write_in_full(items, "month", Kind::Masa);
            if list == "ekadashis" {
                write_in_full(items, "tithi", Kind::Tithi);
            }
            for (within, path, kind) in Observances::MEMBERS {
                if within == list {
                    write_in_full(items, &format!("official.{path}"), kind);
                    write_in_full(items, &format!("other.{path}"), kind);
                }
            }
        }
        Ok(value)
    }
}

/// Both comparisons of two reckonings a binding asks at once
/// (`03-design/setup-disagreements.md` §5): the days, the festivals, or
/// both, over one range at one place on one clock.
#[derive(Clone, Debug, PartialEq)]
pub struct DisagreementRequest {
    /// The first day.
    pub from: CalendarDate,
    /// The last day, inclusive.
    pub to: CalendarDate,
    /// The place both reckonings are at.
    pub place: Place,
    /// The clock its civil days run on: an offset stated, or a zone each
    /// instant is read at the offset of then.
    pub clock: DayClock,
    /// Whether the days are compared.
    pub days: bool,
    /// The festivals compared, when asked.
    pub festivals: Option<FestivalRequest>,
}

/// The request as a binding writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "DisagreementRequest"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DisagreementAsked {
    #[serde(default)]
    calendar: Option<Calendar>,
    first: DayAsked,
    #[serde(default)]
    last: Option<DayAsked>,
    latitude_deg: f64,
    longitude_deg: f64,
    #[serde(default)]
    altitude_m: f64,
    /// The offset from UTC the civil days run at, in seconds, east
    /// positive; or `zone`, not both.
    #[serde(default)]
    utc_offset_seconds: Option<i32>,
    /// The zone each instant is read on, at its offset then; or
    /// `utcOffsetSeconds`, not both.
    #[serde(default)]
    zone: Option<ZoneSpec>,
    /// Whether the days are compared; true when left out.
    #[serde(default = "compared")]
    days: bool,
    /// The festivals to compare, as a festival request; none when left
    /// out.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "Option<crate::festival_request::Asked>")
    )]
    festivals: Option<Value>,
}

/// The days are compared unless a request says not.
const fn compared() -> bool {
    true
}

impl DisagreementRequest {
    /// The record a binding sends, as JSON: `first` (and `last`, the first
    /// when left out) as `{"year", "month", "day"}` in `calendar`
    /// (Gregorian when left out), `latitudeDeg`, `longitudeDeg`,
    /// `altitudeM` and `utcOffsetSeconds`; `days`, true when left out; and
    /// `festivals`, a festival request, optional.
    ///
    /// ```
    /// use teistro::DisagreementRequest;
    ///
    /// let asked = DisagreementRequest::from_json(
    ///     r#"{"first": {"year": 2025, "month": 10, "day": 1},
    ///         "last": {"year": 2025, "month": 10, "day": 31},
    ///         "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
    ///         "days": false, "festivals": {"rules": "NEPAL"}}"#,
    /// )?;
    /// assert!(!asked.days && asked.festivals.is_some());
    /// let nothing = DisagreementRequest::from_json(
    ///     r#"{"first": {"year": 2025, "month": 10, "day": 1},
    ///         "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
    ///         "days": false}"#,
    /// )
    /// .unwrap_err();
    /// assert_eq!(nothing.field(), Some("disagreements.days"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read, a place or offset out of range, a festival request its own
    /// reader refuses, or a request that compares nothing, each named
    /// under `disagreements`.
    pub fn from_json(text: &str) -> Result<DisagreementRequest, Error> {
        let asked: DisagreementAsked = teistro_core::strict::read(text, DISAGREEMENTS)?;
        asked.request().map_err(|why| why.under(DISAGREEMENTS))
    }
}

impl DisagreementAsked {
    fn request(self) -> Result<DisagreementRequest, Error> {
        let calendar = self.calendar.unwrap_or(Calendar::Gregorian);
        let festivals = self
            .festivals
            .map(|asked| FestivalRequest::from_json(&asked.to_string()))
            .transpose()?;
        if !self.days && festivals.is_none() {
            return Err(Error::invalid_arg(
                "a comparison asks for the days, the festivals or both",
            )
            .with_field("days"));
        }
        Ok(DisagreementRequest {
            from: self.first.in_calendar(calendar),
            to: self.last.unwrap_or(self.first).in_calendar(calendar),
            place: place_of(self.latitude_deg, self.longitude_deg, self.altitude_m)?,
            clock: DayClock::asked(self.utc_offset_seconds, self.zone)?,
            days: self.days,
            festivals,
        })
    }
}

/// What a [`DisagreementRequest`] answers: each comparison it asked,
/// sealed by the first context's provenance, as the boundary writes it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Disagreements {
    /// The days, full-keyed, when asked.
    pub days: Option<Envelope<Value>>,
    /// The festivals, full-keyed, when asked.
    pub festivals: Option<Envelope<Value>>,
}

impl AlmanacArea<'_> {
    /// As [`AlmanacArea::disagreements`] and
    /// [`AlmanacArea::festival_disagreements`], for a request a binding
    /// sent: each record written in full and sealed as the boundary
    /// carries it.
    ///
    /// # Errors
    ///
    /// As the two comparisons, for either context.
    pub fn disagreements_request(
        self,
        other: &Context,
        asked: &DisagreementRequest,
    ) -> Result<Disagreements, Error> {
        let days = if asked.days {
            Some(self.disagreements(
                other,
                &asked.from,
                &asked.to,
                &asked.place,
                asked.clock.clone(),
            )?)
        } else {
            None
        };
        // The festivals' reasons read the days just compared, which cover
        // the whole range, rather than reckoning their span again.
        let festivals = match &asked.festivals {
            Some(request) => {
                let Envelope { value, provenance } = self.festivals_explained(
                    other,
                    (&asked.from, &asked.to),
                    &asked.place,
                    &asked.clock,
                    request,
                    days.as_ref().map(|days| &days.value),
                )?;
                Some(Envelope::sealing(value.in_full()?, provenance))
            }
            None => None,
        };
        let days = match days {
            Some(Envelope { value, provenance }) => {
                Some(Envelope::sealing(value.in_full()?, provenance))
            }
            None => None,
        };
        Ok(Disagreements { days, festivals })
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "tests fail by panicking"
    )]

    use super::*;

    fn jd(at: f64) -> JulianDay<Utc> {
        JulianDay::try_new(at).unwrap()
    }

    fn span<T>(member: T, from: f64, to: f64) -> Span<T> {
        let whole = Interval {
            from: jd(from),
            to: jd(to),
        };
        Span {
            member,
            whole,
            inside: whole,
            margin_minutes: None,
            clipped: None,
        }
    }

    /// Our side and theirs, each with its sunrise, the official span.
    fn both<'a, T>(
        ours: &'a [Span<T>],
        rise: f64,
        theirs: &'a [Span<T>],
        their_rise: f64,
    ) -> (Reckoned<'a, T>, Reckoned<'a, T>) {
        ((ours, jd(rise)), (theirs, jd(their_rise)))
    }

    #[test]
    fn one_member_on_both_sides_is_no_disagreement() {
        let ours = [span(Tithi::ShuklaDashami, 0.0, 1.0)];
        let (a, b) = both(&ours, 0.5, &ours, 0.5);
        assert_eq!(limb(a, b, true), None);
    }

    #[test]
    fn a_reckoning_running_ahead_is_blamed_on_its_own_start_and_the_others_end() {
        // Ours already has the 11th at our sunrise (began 0.2 before it);
        // theirs still has the 10th, ending 0.1 after theirs.
        let ours = [span(Tithi::ShuklaEkadashi, 10.3, 11.3)];
        let theirs = [
            span(Tithi::ShuklaDashami, 9.6, 10.6),
            span(Tithi::ShuklaEkadashi, 10.6, 11.6),
        ];
        let (x, y) = both(&ours, 10.5, &theirs, 10.5);
        let found = limb(x, y, true).unwrap();
        assert_eq!(found.official.member, Tithi::ShuklaEkadashi);
        assert_eq!(found.other.member, Tithi::ShuklaDashami);
        let (a, b) = (found.official.change.unwrap(), found.other.change.unwrap());
        assert_eq!(a.at, jd(10.3));
        assert_eq!(b.at, jd(10.6));
        assert!((a.minutes_from_sunrise + 0.2 * MINUTES).abs() < 1e-6);
        assert!((b.minutes_from_sunrise - 0.1 * MINUTES).abs() < 1e-6);
        // One sunrise, two ends: the end moved, by the nearer 0.1 day.
        assert_eq!(found.reason, DisagreementReason::LimbAtSunrise);
        assert!((found.margin_minutes - 0.1 * MINUTES).abs() < 1e-6);
    }

    #[test]
    fn a_reckoning_running_behind_is_blamed_on_its_own_end_and_the_others_start() {
        let ours = [
            span(Tithi::ShuklaDashami, 9.6, 10.6),
            span(Tithi::ShuklaEkadashi, 10.6, 11.6),
        ];
        let theirs = [span(Tithi::ShuklaEkadashi, 10.3, 11.3)];
        let (x, y) = both(&ours, 10.5, &theirs, 10.5);
        let found = limb(x, y, true).unwrap();
        assert_eq!(found.official.change.unwrap().at, jd(10.6));
        assert_eq!(found.other.change.unwrap().at, jd(10.3));
    }

    #[test]
    fn members_that_do_not_follow_each_other_name_no_instant() {
        let ours = [span(Tithi::ShuklaDashami, 9.6, 10.6)];
        let theirs = [span(Tithi::ShuklaDwadashi, 10.3, 11.3)];
        let (x, y) = both(&ours, 10.5, &theirs, 10.5);
        let found = limb(x, y, true).unwrap();
        assert_eq!((found.official.change, found.other.change), (None, None));
        // The sky skipped a member; ours ends 0.1 day after its sunrise,
        // theirs began 0.2 before, so 0.1 day is the nearer edge.
        assert_eq!(found.reason, DisagreementReason::Model);
        assert!((found.margin_minutes - 0.1 * MINUTES).abs() < 1e-6);
        let (x, y) = both(&ours, 10.5, &theirs, 10.5);
        assert_eq!(limb(x, y, false).unwrap().reason, DisagreementReason::Rule);
    }

    #[test]
    fn one_end_and_two_sunrises_is_the_sunrise() {
        // The 10th ends at 10.5 under both skies; our sunrise is before
        // it and theirs after.
        let ours = [
            span(Tithi::ShuklaDashami, 9.5, 10.5),
            span(Tithi::ShuklaEkadashi, 10.5, 11.5),
        ];
        let theirs = [span(Tithi::ShuklaEkadashi, 10.5, 11.5)];
        let (x, y) = both(&ours, 10.49, &theirs, 10.51);
        let found = limb(x, y, true).unwrap();
        assert_eq!(found.reason, DisagreementReason::Sunrise);
        let (x, y) = both(&ours, 10.49, &theirs, 10.51);
        assert_eq!(limb(x, y, false).unwrap().reason, DisagreementReason::Rule);
    }

    #[test]
    fn two_ends_and_two_sunrises_ask_which_one_alone_flips_the_order() {
        // Ours ends at 10.50 after our sunrise at 10.49; theirs ends at
        // 10.495 before their sunrise at 10.51. Our end against their
        // sunrise is before it: the sunrise alone flips the order.
        let ours = [
            span(Tithi::ShuklaDashami, 9.5, 10.5),
            span(Tithi::ShuklaEkadashi, 10.5, 11.5),
        ];
        let theirs = [span(Tithi::ShuklaEkadashi, 10.495, 11.5)];
        let (x, y) = both(&ours, 10.49, &theirs, 10.51);
        assert_eq!(
            limb(x, y, true).unwrap().reason,
            DisagreementReason::Sunrise
        );
        // Our end at 10.60, after both sunrises: the end's move flips it.
        let ours = [
            span(Tithi::ShuklaDashami, 9.5, 10.6),
            span(Tithi::ShuklaEkadashi, 10.6, 11.5),
        ];
        let (x, y) = both(&ours, 10.49, &theirs, 10.51);
        assert_eq!(
            limb(x, y, true).unwrap().reason,
            DisagreementReason::LimbAtSunrise
        );
    }

    #[test]
    fn instants_a_second_apart_are_one() {
        assert!(same(jd(10.0), jd(10.0 + 0.9 / SECONDS)));
        assert!(!same(jd(10.0), jd(10.0 + 1.5 / SECONDS)));
        assert_eq!(nearer(-3.0, 2.0), 2.0);
        assert_eq!(nearer(-2.0, 2.0), -2.0);
    }

    #[test]
    fn pairing_keeps_moved_and_unpaired_occurrences_and_drops_agreeing_ones() {
        // (rule, day, start): the same occurrence overlaps itself.
        type Row = (&'static str, u8, f64);
        let ours: [Row; 3] = [("a", 1, 0.0), ("b", 5, 4.0), ("c", 9, 8.0)];
        let theirs: [Row; 3] = [("a", 1, 0.1), ("b", 6, 4.2), ("d", 12, 11.0)];
        let found: Vec<_> = paired(
            &ours,
            &theirs,
            |x, y| x.0 == y.0 && (x.2 - y.2).abs() < 0.5,
            |x, y| x.1 != y.1,
        )
        .into_iter()
        .map(|pair| match pair {
            Pair::Both(a, b) => (a.0, Some(a.1), Some(b.1)),
            Pair::Official(a) => (a.0, Some(a.1), None),
            Pair::Other(b) => (b.0, None, Some(b.1)),
        })
        .collect();
        assert_eq!(
            found,
            [
                ("b", Some(5), Some(6)),
                ("c", Some(9), None),
                ("d", None, Some(12))
            ]
        );
    }

    /// A festival side: its day of November 2025 and its margin.
    #[derive(Clone)]
    struct Kept(CalendarDate, f64);

    impl Occurrence for Kept {
        fn day(&self) -> &CalendarDate {
            &self.0
        }
        fn margin_seconds(&self) -> f64 {
            self.1
        }
    }

    fn november(day: u8) -> CalendarDate {
        CalendarDate::defined(Calendar::Gregorian, 2025, 11, day)
    }

    fn fixed_on(day: u8) -> FixedDay {
        fixed(&november(day)).unwrap()
    }

    #[test]
    fn a_festival_row_takes_the_first_reason_that_holds() {
        let explainer = Explainer {
            skies: true,
            months: vec![(fixed_on(20), fixed_on(25), -42.0)],
            tithis: vec![(fixed_on(10), DisagreementReason::Sunrise, 3.0)],
        };
        let moved = Pair::Both(Kept(november(9), 600.0), Kept(november(10), -120.0));
        assert_eq!(
            explainer.explain(&moved).unwrap(),
            (DisagreementReason::Sunrise, 3.0)
        );
        let in_a_month = Pair::Official(Kept(november(21), 60.0));
        assert_eq!(
            explainer.explain(&in_a_month).unwrap(),
            (DisagreementReason::MonthDecision, -42.0)
        );
        // No row between the days: the festival's own window moved, and
        // the lesser margin is in minutes.
        let window = Pair::Other(Kept(november(3), -180.0));
        assert_eq!(
            explainer.explain(&window).unwrap(),
            (DisagreementReason::Model, 3.0)
        );
        let one_sky = Explainer {
            skies: false,
            ..explainer
        };
        assert_eq!(
            one_sky.explain(&moved).unwrap(),
            (DisagreementReason::Rule, 2.0)
        );
    }

    /// A month of a lunation opening at `new_moon`, its nearer new moon
    /// `minutes` from its sankranti.
    fn month(amanta: Masa, kind: MonthKind, new_moon: f64, minutes: f64) -> LunarMonth {
        use teistro_calendar::lunisolar::NewMoonMargin;
        let at = |new_moon: f64, minutes: f64| NewMoonMargin {
            new_moon: jd(new_moon),
            degrees: minutes / 1440.0,
            minutes,
        };
        teistro_panchanga::month::of(
            amanta,
            Tithi::ShuklaDashami,
            teistro_core::settings::LunarMonth::Amanta,
            kind,
        )
        .with_margin(MonthMargin::of(
            at(new_moon, minutes),
            at(new_moon + 29.5, 600.0),
            420,
        ))
    }

    #[test]
    fn a_lunation_decided_apart_is_one_row_over_its_days() {
        let adhika = month(Masa::Kartika, MonthKind::Adhika, 100.0, -25.0);
        let nija = month(Masa::Kartika, MonthKind::Nija, 100.1, 63.0);
        let next = month(Masa::Margashirsha, MonthKind::Nija, 129.6, 63.0);
        let named_back = month(Masa::Kartika, MonthKind::Nija, 129.5, 63.0);
        let unmargined = LunarMonth {
            margin: None,
            ..nija
        };
        let days = [
            // Agreeing: no row.
            (november(1), nija, nija),
            (november(2), adhika, nija),
            (november(3), adhika, nija),
            // A day between the two skies' new moons: a tithi's, not a month's.
            (november(4), adhika, next),
            // A month with no margin is not compared.
            (november(5), adhika, unmargined),
            (november(6), named_back, next),
        ];
        let found = months(days.iter().map(|(date, a, b)| (date, a, b)));
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!((found[0].first.day, found[0].last.day), (2, 3));
        assert_eq!(found[0].reason, DisagreementReason::MonthDecision);
        assert_eq!(found[0].margin_minutes, -25.0);
        assert_eq!(found[0].official.kind, MonthKind::Adhika);
        assert_eq!(
            (
                found[1].first.day,
                found[1].other.amanta,
                found[1].margin_minutes
            ),
            (6, Masa::Margashirsha, 63.0)
        );
    }

    #[test]
    fn a_span_of_days_is_held_inside_the_range() {
        let range = (&november(5), &november(20));
        let dates = [november(9), november(3), november(12)];
        assert_eq!(
            span_of(dates.iter(), range).unwrap(),
            Some((november(5), november(12)))
        );
        let late = [november(25), november(10)];
        assert_eq!(
            span_of(late.iter(), range).unwrap(),
            Some((november(10), november(20)))
        );
        assert_eq!(span_of([].iter(), range).unwrap(), None);
    }

    #[test]
    fn a_pair_reads_its_sides_in_order() {
        let pair = Pair::Both(Kept(november(1), 1.0), Kept(november(2), 2.0));
        assert_eq!(pair.known().0, november(1));
        assert_eq!(pair.sides().count(), 2);
        let (a, b) = Pair::Other(Kept(november(3), 1.0)).into_sides();
        assert!(a.is_none() && b.is_some_and(|kept| kept.0 == november(3)));
    }
}
