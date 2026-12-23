//! The holidays of any year, on the days the festivals fall
//! (`03-design/nepal-gazette-holidays.md` §7, #580, #535): a year with a
//! notice answers the notice, and any other the clauses of the nearest
//! one, on that year's own days, marked as no notice's.
//!
//! A clause of several days ("from Phulpati to dwadashi") names its ends
//! by festivals, so its days are found from theirs ([`Break`]). A holiday
//! tied to an event is left out of the years before it began, where a
//! source says when; where none does, a year before the notices says so.

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use teistro_calendar::{BikramSambat, CalendarDate, CalendarSystem, FixedDay};
use teistro_core::catalogue::HolidayScope;
use teistro_core::error::Error;

use super::group::days_by_key;
use super::holiday::{Holiday, HolidaySet, Listed, Listing};
use super::{FestivalGroup, Observances};

/// A holiday of several days, its ends placed by festivals: from `from`'s
/// day to `after` days past `to`'s. The notices say it in words ("फूलपातीदेखि
/// द्वादशीसम्म"), and every printed span is held to it by a test.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Break {
    /// The festival group it is the holiday of.
    pub group: String,
    /// The festival its first day is.
    pub from: String,
    /// The festival its last day is counted from.
    pub to: String,
    /// How many days after `to`'s day its last is.
    pub after: u8,
    /// The first festival past a leap month standing inside it, when one
    /// can: Kartik's, between Lakshmi Puja and the bright fortnight.
    #[serde(default)]
    pub resumes: Option<String>,
}

/// What a holiday's days in a year rest on.
///
/// ```
/// use teistro_panchanga::festival::HolidayBasis;
///
/// assert_eq!(serde_json::to_string(&HolidayBasis::Expected).unwrap(), "\"EXPECTED\"");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HolidayBasis {
    /// The year's own notice lists it.
    Published,
    /// The year has no notice read; the nearest notice's clause, on the
    /// year's own days.
    Expected,
    /// As [`HolidayBasis::Expected`], in a year before the notices for
    /// which no source read says whether the holiday was yet kept.
    Unattested,
}

/// Days in a row of one holiday.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct HolidayRun {
    /// The first day.
    pub first: CalendarDate,
    /// The last, `first` for a single day.
    pub last: CalendarDate,
}

/// A holiday on its days in one year.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct KeptHoliday {
    /// What its days rest on.
    pub basis: HolidayBasis,
    /// The Bikram Sambat year whose notice's clause it follows, for one no
    /// notice of its own year lists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub follows: Option<i32>,
    /// The holiday: of an expected one, the followed clause with `year`
    /// the year asked and no printed days.
    pub holiday: Holiday,
    /// Its days, in order: one run, or two where a leap month parts a
    /// break.
    pub runs: Vec<HolidayRun>,
    /// Whether a leap month parts it. No notice read lists such a year, so
    /// how the days between are granted is not known.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub parted: bool,
}

/// Years a source says a holiday was kept, or was not
/// (`03-design/nepal-gazette-holidays.md` §7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HolidayEra {
    /// The first Bikram Sambat year it speaks of; absent for every year up
    /// to `last`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first: Option<i32>,
    /// The last year.
    pub last: i32,
    /// Whether it was a holiday in them.
    pub kept: bool,
    /// Whom it was for, where the source says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<HolidayScope>,
    /// What says so.
    pub source: String,
    /// The address it was read at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
}

/// Since when a festival's day has been a holiday, for the years before
/// the notices; a year no era covers is unknown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HolidaySince {
    /// The festival, by key.
    pub festival: String,
    /// Its eras, in order.
    pub eras: Vec<HolidayEra>,
}

/// Nepal's, as shipped.
const NEPAL_SINCE_FILE: &str = include_str!("../../data/np-holidays/since.json");

/// Nepal's, read once.
static NEPAL_SINCE: LazyLock<Vec<HolidaySince>> = LazyLock::new(|| {
    #[allow(
        clippy::expect_used,
        reason = "embedded data, read by a test on every build"
    )]
    serde_json::from_str(NEPAL_SINCE_FILE).expect("the shipped eras read")
});

/// The days each festival falls on in one year, by key.
type YearDays<'a> = BTreeMap<&'a str, Vec<FixedDay>>;

impl HolidaySet {
    /// Since when its holidays have been kept, for the years before its
    /// notices, by festival; one no source dates is left out.
    ///
    /// ```
    /// use teistro_panchanga::festival::HolidaySet;
    ///
    /// let since = HolidaySet::NepalGazette.since();
    /// let republic = since.iter().find(|held| held.festival == "REPUBLIC_DAY").ok_or("dated")?;
    /// assert_eq!((republic.eras[0].last, republic.eras[0].kept), (2065, false));
    /// # Ok::<(), &str>(())
    /// ```
    #[must_use]
    pub fn since(self) -> Vec<HolidaySince> {
        match self {
            HolidaySet::NepalGazette => NEPAL_SINCE.clone(),
        }
    }

    /// The festivals its holidays of several days are placed by.
    ///
    /// ```
    /// use teistro_panchanga::festival::HolidaySet;
    ///
    /// assert!(HolidaySet::NepalGazette.break_festivals().contains(&"PHULPATI"));
    /// ```
    #[must_use]
    pub fn break_festivals(self) -> Vec<&'static str> {
        let mut keys: Vec<&str> = self
            .notices()
            .iter()
            .flat_map(|notice| &notice.listed)
            .filter_map(|listed| listed.row.span.as_ref())
            .flat_map(|span| {
                [Some(&span.from), Some(&span.to), span.resumes.as_ref()]
                    .into_iter()
                    .flatten()
            })
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// Whether every day from `first` to `last` lies in a year it lists.
    ///
    /// # Errors
    ///
    /// A day the Bikram Sambat calendar does not reach.
    pub fn lists(self, first: FixedDay, last: FixedDay) -> Result<bool, Error> {
        let (from, to) = (year_of(first)?, year_of(last)?);
        Ok((from..=to).all(|year| self.notice(year).is_some()))
    }

    /// The holidays with a day from `first` to `last`, each whole, on the
    /// days `found` gives their festivals, in the order of their days and
    /// written in `calendar`.
    ///
    /// A year with a notice answers it, a clause that prints no day on its
    /// festival's; any other follows the nearest notice. A clause whose
    /// festivals `found` does not give has no day and is left out, as is a
    /// holiday a source says was not yet kept.
    ///
    /// ```
    /// use teistro_calendar::{CalendarDate, CalendarSystem, Gregorian};
    /// use teistro_core::catalogue::Calendar;
    /// use teistro_panchanga::festival::{HolidayBasis, HolidaySet, Observances};
    ///
    /// let on = |month, day| {
    ///     Gregorian.fixed_of(&CalendarDate::defined(Calendar::Gregorian, 2026, month, day))
    /// };
    /// // Asoj 31 to Kartik 6, 2083: the notice's own Dashain.
    /// let kept = HolidaySet::NepalGazette.kept(
    ///     &Observances::default(), &Gregorian, (on(10, 20)?, on(10, 21)?))?;
    /// assert_eq!(kept.len(), 1);
    /// assert_eq!(kept[0].basis, HolidayBasis::Published);
    /// assert_eq!(kept[0].holiday.group.as_deref(), Some("DASHAIN"));
    /// assert_eq!(kept[0].runs[0].first.to_string(), "GREGORIAN 2026-10-17");
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A day the Bikram Sambat calendar does not reach.
    pub fn kept(
        self,
        found: &Observances,
        calendar: &dyn CalendarSystem,
        (first, last): (FixedDay, FixedDay),
    ) -> Result<Vec<KeptHoliday>, Error> {
        let days = Self::festival_years(found, calendar)?;
        let none = YearDays::new();
        let mut kept = Vec::new();
        for year in year_of(first)?..=year_of(last)? {
            let on = days.get(&year).unwrap_or(&none);
            match self.notice(year) {
                Some(notice) => self.published(notice, on, &mut kept)?,
                None => {
                    if let Some(notice) = self.nearest(year) {
                        self.following(notice, year, on, &mut kept);
                    }
                }
            }
        }
        written(kept, calendar, (first, last))
    }

    /// The holidays of `year` as the notice of `follows` would give them,
    /// on the days `found` gives, whether or not `year` has its own notice:
    /// what [`HolidaySet::kept`] answers a year without one, and how a
    /// clause's reading is held to the notices that print their days. None
    /// for a `follows` it does not list.
    ///
    /// # Errors
    ///
    /// A day the Bikram Sambat calendar does not reach.
    pub fn expected(
        self,
        year: i32,
        follows: i32,
        found: &Observances,
        calendar: &dyn CalendarSystem,
    ) -> Result<Vec<KeptHoliday>, Error> {
        let Some(notice) = self.notice(follows) else {
            return Ok(Vec::new());
        };
        let days = Self::festival_years(found, calendar)?;
        let mut kept = Vec::new();
        if let Some(on) = days.get(&year) {
            self.following(notice, year, on, &mut kept);
        }
        written(
            kept,
            calendar,
            (FixedDay::new(i64::MIN), FixedDay::new(i64::MAX)),
        )
    }

    /// Each festival's days `found` gives, by Bikram Sambat year.
    fn festival_years<'a>(
        found: &'a Observances,
        calendar: &dyn CalendarSystem,
    ) -> Result<BTreeMap<i32, YearDays<'a>>, Error> {
        let mut years: BTreeMap<i32, YearDays<'a>> = BTreeMap::new();
        for (key, date) in days_by_key(found) {
            let day = calendar.fixed_of(date)?;
            let days = years
                .entry(year_of(day)?)
                .or_default()
                .entry(key)
                .or_default();
            if !days.contains(&day) {
                days.push(day);
            }
        }
        for days in years.values_mut().flat_map(BTreeMap::values_mut) {
            days.sort_unstable();
        }
        Ok(years)
    }

    /// The notice nearest a year without one: the earliest for a year
    /// before them, the latest for one after.
    fn nearest(self, year: i32) -> Option<&'static Listing> {
        self.notices()
            .iter()
            .min_by_key(|notice| (i64::from(notice.year) - i64::from(year)).abs())
    }

    /// A notice's own holidays, on its printed days or, for a clause that
    /// prints none, its festival's.
    fn published(
        self,
        notice: &Listing,
        on: &YearDays<'_>,
        kept: &mut Vec<Placed>,
    ) -> Result<(), Error> {
        let bikram = BikramSambat::shipped();
        let mut place = |holiday: Holiday, runs| {
            kept.push(Placed {
                basis: HolidayBasis::Published,
                follows: None,
                holiday,
                runs,
                parted: false,
            });
        };
        for holiday in notice.holidays(self, &notice.listed) {
            if let Some(first) = &holiday.first {
                let from = bikram.fixed_of(&first.date())?;
                let to = match &holiday.last {
                    Some(last) => bikram.fixed_of(&last.date())?,
                    None => from,
                };
                place(holiday, vec![(from, to)]);
            } else {
                for day in own_days(&holiday.festivals, &[], on) {
                    place(holiday.clone(), vec![(day, day)]);
                }
            }
        }
        Ok(())
    }

    /// A notice's clauses on another year's days. A holiday a later
    /// decision added was that year's alone, and what one changed is read
    /// as the clause had it.
    fn following(self, notice: &Listing, year: i32, on: &YearDays<'_>, kept: &mut Vec<Placed>) {
        for listed in &notice.listed {
            if listed.row.clause.is_none() {
                continue;
            }
            let Some(basis) = self.basis(listed, year) else {
                continue;
            };
            let mut holiday = listed.row.holiday(self, year, listed);
            (holiday.first, holiday.last) = (None, None);
            holiday.changes.clear();
            if let Some(scope) = listed.changes.iter().find_map(|change| change.scope_before) {
                holiday.scope = scope;
            }
            holiday.source.clone_from(&listed.clause_source);
            let mut place = |runs, parted| {
                kept.push(Placed {
                    basis,
                    follows: Some(notice.year),
                    holiday: holiday.clone(),
                    runs,
                    parted,
                });
            };
            if let Some(span) = &listed.row.span {
                if let Some((runs, parted)) = span.runs(on) {
                    place(runs, parted);
                }
            } else {
                for day in own_days(&listed.row.festivals, &listed.row.apart, on) {
                    place(vec![(day, day)], false);
                }
            }
        }
    }

    /// What a clause followed in `year` rests on, `None` when a source
    /// says no festival it names was yet a holiday.
    fn basis(self, listed: &Listed, year: i32) -> Option<HolidayBasis> {
        let before = self
            .notices()
            .first()
            .is_some_and(|notice| year < notice.year);
        if !before {
            return Some(HolidayBasis::Expected);
        }
        let since = match self {
            HolidaySet::NepalGazette => &*NEPAL_SINCE,
        };
        let known: Vec<Option<bool>> = listed
            .row
            .festivals
            .iter()
            .map(|key| {
                since
                    .iter()
                    .filter(|held| held.festival == *key)
                    .flat_map(|held| &held.eras)
                    .find(|era| era.first.is_none_or(|first| first <= year) && year <= era.last)
                    .map(|era| era.kept)
            })
            .collect();
        if known.contains(&Some(true)) {
            Some(HolidayBasis::Expected)
        } else if !known.is_empty() && known.iter().all(|kept| *kept == Some(false)) {
            None
        } else {
            Some(HolidayBasis::Unattested)
        }
    }
}

/// The days a clause without an own span is kept on: those of the first
/// festival naming its day that the year has, and of each festival in
/// `apart`, which has a day of its own. Festivals of one day give it once.
fn own_days(festivals: &[String], apart: &[String], on: &YearDays<'_>) -> Vec<FixedDay> {
    let days = |key: &String| on.get(key.as_str());
    let named = festivals
        .iter()
        .filter(|key| !apart.contains(key))
        .find_map(days);
    let mut kept: Vec<FixedDay> = named
        .into_iter()
        .chain(apart.iter().filter_map(days))
        .flatten()
        .copied()
        .collect();
    kept.sort_unstable();
    kept.dedup();
    kept
}

impl Break {
    /// Its days in a year, and whether a leap month parts them.
    fn runs(&self, on: &YearDays<'_>) -> Option<(Vec<(FixedDay, FixedDay)>, bool)> {
        let days = |key: &str| on.get(key).map_or(&[][..], Vec::as_slice);
        let from = *days(&self.from).first()?;
        let to = *days(&self.to).iter().find(|day| **day >= from)?;
        let last = to.plus_days(i64::from(self.after));
        if from.days_until(to) <= FestivalGroup::MOST_REACH_DAYS {
            return Some((vec![(from, last)], false));
        }
        let resumed = self
            .resumes
            .iter()
            .flat_map(|key| days(key))
            .copied()
            .find(|day| *day > from && *day <= to)
            .unwrap_or(to);
        Some((vec![(from, from), (resumed, last)], true))
    }
}

/// A holiday placed on fixed days, not yet written in a calendar.
struct Placed {
    basis: HolidayBasis,
    follows: Option<i32>,
    holiday: Holiday,
    runs: Vec<(FixedDay, FixedDay)>,
    parted: bool,
}

/// The holidays with a day from `first` to `last`, by their first days, in
/// `calendar`.
fn written(
    mut placed: Vec<Placed>,
    calendar: &dyn CalendarSystem,
    (first, last): (FixedDay, FixedDay),
) -> Result<Vec<KeptHoliday>, Error> {
    placed.retain(|held| {
        held.runs
            .iter()
            .any(|&(from, to)| from <= last && to >= first)
    });
    placed.sort_by_key(|held| held.runs.first().copied());
    placed
        .into_iter()
        .map(|held| {
            Ok(KeptHoliday {
                basis: held.basis,
                follows: held.follows,
                holiday: held.holiday,
                runs: held
                    .runs
                    .into_iter()
                    .map(|(from, to)| {
                        Ok(HolidayRun {
                            first: calendar.date_of(from)?,
                            last: calendar.date_of(to)?,
                        })
                    })
                    .collect::<Result<Vec<_>, Error>>()?,
                parted: held.parted,
            })
        })
        .collect()
}

/// The Bikram Sambat year a day is in.
fn year_of(day: FixedDay) -> Result<i32, Error> {
    Ok(BikramSambat::shipped().date_of(day)?.year)
}
