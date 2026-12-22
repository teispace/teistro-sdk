//! A rashifal through the façade: one period of civil days at a place,
//! read for each of the twelve signs (`03-design/rashifal.md`).

use serde::{Deserialize, Serialize};
use teistro_calendar::{CalendarDate, FixedDay};
use teistro_core::catalogue::{Calendar, Graha, Rashi};
use teistro_core::error::Error;
use teistro_core::quantity::{JulianDay, Place, Utc};
use teistro_gochar::Transit;
use teistro_rashifal::baseline::{BaselineScore, Panchanga, Period, ScoreBands};
use teistro_rashifal::{PeriodEvent, RashiReading};

use teistro_time::ZoneSpec;

use crate::DayClock;
use crate::asked::{DayAsked, place_of};

/// The instant a period's sky is read at (C358).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(tag = "at", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Snapshot {
    /// Sunrise at the place on the reference day, as the context reckons
    /// it.
    #[default]
    Sunrise,
    /// A clock time on the reference day on the request's clock: the
    /// baseline engine's is 06:00.
    Clock {
        /// The hour, 0 to 23.
        hour: u8,
        /// The minute, 0 to 59.
        minute: u8,
    },
}

/// Every graha a period reports the ingresses and stations of unless asked
/// otherwise: all but the Moon, whose ingresses come every two and a half
/// days (C360).
pub const EVENT_GRAHAS: [Graha; 8] = [
    Graha::Sun,
    Graha::Mars,
    Graha::Mercury,
    Graha::Jupiter,
    Graha::Venus,
    Graha::Saturn,
    Graha::Rahu,
    Graha::Ketu,
];

/// A period of civil days at a place, to read for each of the twelve signs.
///
/// ```
/// use teistro::CalendarDate;
/// use teistro::catalogue::Calendar;
/// use teistro::quantity::{Altitude, Latitude, Longitude, Place};
/// use teistro::{RashifalRequest, Snapshot, UtcOffset};
///
/// let kathmandu = Place::new(
///     Latitude::literal(27.7172),
///     Longitude::literal(85.324),
///     Altitude::literal(1400.0),
/// );
/// let week = RashifalRequest::between(
///     CalendarDate::defined(Calendar::Gregorian, 2026, 10, 4),
///     CalendarDate::defined(Calendar::Gregorian, 2026, 10, 10),
///     kathmandu,
///     UtcOffset::literal(5, 45, 0),
/// );
/// assert_eq!(week.snapshot(), Snapshot::Sunrise);
/// let as_the_baseline = week.at(Snapshot::Clock { hour: 6, minute: 0 });
/// assert_eq!(as_the_baseline.snapshot(), Snapshot::Clock { hour: 6, minute: 0 });
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RashifalRequest {
    first: CalendarDate,
    last: CalendarDate,
    place: Place,
    clock: DayClock,
    snapshot: Snapshot,
    events: Vec<Graha>,
    spells: Vec<u8>,
}

impl RashifalRequest {
    /// The days from `first` to `last`, inclusive, at `place`, whose civil
    /// days run on `clock`, an offset or a zone each day is read on: read
    /// at sunrise on the middle day, with every graha's events but the
    /// Moon's and C149's spells.
    #[must_use]
    pub fn between(
        first: CalendarDate,
        last: CalendarDate,
        place: Place,
        clock: impl Into<DayClock>,
    ) -> RashifalRequest {
        RashifalRequest {
            first,
            last,
            place,
            clock: clock.into(),
            snapshot: Snapshot::Sunrise,
            events: EVENT_GRAHAS.to_vec(),
            spells: teistro_gochar::sade_sati::DEFAULT_SPELLS.to_vec(),
        }
    }

    /// One day.
    #[must_use]
    pub fn day(date: CalendarDate, place: Place, clock: impl Into<DayClock>) -> RashifalRequest {
        RashifalRequest::between(date.clone(), date, place, clock)
    }

    /// Read at another instant than sunrise.
    #[must_use]
    pub const fn at(mut self, snapshot: Snapshot) -> RashifalRequest {
        self.snapshot = snapshot;
        self
    }

    /// The grahas whose ingresses and stations the period reports. A
    /// score counts C360's set whatever is asked here (C2331).
    #[must_use]
    pub fn with_events(mut self, grahas: impl IntoIterator<Item = Graha>) -> RashifalRequest {
        self.events = grahas.into_iter().collect();
        self
    }

    /// The houses from a sign counted as Saturn's smaller spells (C149).
    #[must_use]
    pub fn with_spells(mut self, houses: impl IntoIterator<Item = u8>) -> RashifalRequest {
        self.spells = houses.into_iter().collect();
        self
    }

    /// The first day.
    #[must_use]
    pub const fn first(&self) -> &CalendarDate {
        &self.first
    }

    /// The last day.
    #[must_use]
    pub const fn last(&self) -> &CalendarDate {
        &self.last
    }

    /// The place.
    #[must_use]
    pub const fn place(&self) -> &Place {
        &self.place
    }

    /// The clock the civil days run on: an offset stated, or a zone.
    ///
    /// ```
    /// use teistro::CalendarDate;
    /// use teistro::catalogue::Calendar;
    /// use teistro::quantity::Place;
    /// use teistro::{DayClock, RashifalRequest, ZoneSpec};
    ///
    /// let place = Place::try_from_degrees(27.7172, 85.324, 1400.0)?;
    /// let day = CalendarDate::defined(Calendar::Gregorian, 2026, 10, 4);
    /// let zoned = RashifalRequest::day(day, place, DayClock::Zone(ZoneSpec::iana("Asia/Kathmandu")));
    /// assert_eq!(zoned.clock().zone(), Some(&ZoneSpec::iana("Asia/Kathmandu")));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub const fn clock(&self) -> &DayClock {
        &self.clock
    }

    /// The instant the sky is read at.
    #[must_use]
    pub const fn snapshot(&self) -> Snapshot {
        self.snapshot
    }

    /// The grahas whose events are reported.
    #[must_use]
    pub fn events(&self) -> &[Graha] {
        &self.events
    }

    /// The houses counted as Saturn's smaller spells.
    #[must_use]
    pub fn spells(&self) -> &[u8] {
        &self.spells
    }

    /// Refuses what no period can be: a day its calendar does not have, a
    /// last day before the first, a clock time off the clock, a spell
    /// outside 1 to 12 or one of Sade Sati's own, or a graha asked twice.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` naming the field.
    pub fn check(&self) -> Result<(), Error> {
        if let Snapshot::Clock { hour, minute } = self.snapshot
            && (hour > 23 || minute > 59)
        {
            return Err(
                Error::invalid_arg(format!("{hour:02}:{minute:02} is not a time of day"))
                    .with_field("snapshot"),
            );
        }
        self.days()?;
        teistro_gochar::sade_sati::check_houses(&self.spells)
            .map_err(|refused| refused.with_field("spells"))?;
        for (at, graha) in self.events.iter().enumerate() {
            if self.events.iter().skip(at + 1).any(|other| other == graha) {
                return Err(
                    Error::invalid_arg(format!("{} is asked for twice", graha.key()))
                        .with_field("events"),
                );
            }
        }
        Ok(())
    }
}

impl RashifalRequest {
    /// The first and last days as fixed days, and how many days the period
    /// holds, at least one.
    pub(crate) fn days(&self) -> Result<(FixedDay, FixedDay, u32), Error> {
        let calendar = crate::area::system_of(self.first.calendar)?;
        let first = calendar
            .fixed_of(&self.first)
            .map_err(|why| why.with_field("first"))?;
        let last = calendar
            .fixed_of(&self.last)
            .map_err(|why| why.with_field("last"))?;
        let days = u32::try_from(first.days_until(last) + 1)
            .ok()
            .filter(|days| *days > 0)
            .ok_or_else(|| {
                Error::invalid_arg("a period's last day comes before its first").with_field("last")
            })?;
        Ok((first, last, days))
    }

    /// The period's months in its own calendar, each clipped to the
    /// period and read as this request reads, with no events reported:
    /// what a year is scored from (C2422). A month runs while the date's
    /// year, month and leap month stay the same, so a calendar that
    /// repeats a month counts each.
    pub(crate) fn months(&self) -> Result<Vec<RashifalRequest>, Error> {
        let calendar = crate::area::system_of(self.first.calendar)?;
        let (first, _, days) = self.days()?;
        let month_of = |date: &CalendarDate| {
            (
                date.year,
                date.month,
                date.leap.is_some_and(teistro_calendar::Leap::month),
            )
        };
        let mut months: Vec<(CalendarDate, CalendarDate)> = Vec::new();
        for at in 0..i64::from(days) {
            let date = calendar.date_of(first.plus_days(at))?;
            match months.last_mut() {
                Some((opened, closed)) if month_of(opened) == month_of(&date) => *closed = date,
                _ => months.push((date.clone(), date)),
            }
        }
        Ok(months
            .into_iter()
            .map(|(opened, closed)| RashifalRequest {
                first: opened,
                last: closed,
                events: Vec::new(),
                ..self.clone()
            })
            .collect())
    }
}

/// One period read for each of the twelve signs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct RashifalPeriod {
    /// The period's first day.
    pub first: CalendarDate,
    /// Its last day.
    pub last: CalendarDate,
    /// The day it is read at, the middle one (C359).
    pub reference: CalendarDate,
    /// The instant it is read at (C358).
    pub instant: JulianDay<Utc>,
    /// Each graha's place then, the Sun to Ketu.
    pub transits: [Transit; 9],
    /// Whether each was moving backwards then, the Sun to Ketu.
    pub retrograde: [bool; 9],
    /// What the baseline's score reads of the reference day's panchanga.
    pub panchanga: Panchanga,
    /// Each sign's reading, Aries to Pisces, its events those the request
    /// asked to be reported.
    pub readings: [RashiReading; 12],
    /// The period's events a score counts: C360's set, every graha's but
    /// the Moon's, whatever the request asked to be reported, so that
    /// asking to hear of an event never moves a score (C2331).
    pub scored: Vec<PeriodEvent>,
}

impl RashifalPeriod {
    /// One sign's reading.
    #[must_use]
    pub fn of(&self, rashi: Rashi) -> &RashiReading {
        let [aries, ..] = &self.readings;
        self.readings
            .iter()
            .find(|one| one.rashi == rashi)
            .unwrap_or(aries)
    }

    /// The baseline engine's score of one sign's reading for `period`,
    /// `BASELINE` and unsourced (C361), counting the [`scored`](Self::scored)
    /// events, its overall banded by `bands`: a
    /// context's are `settings().rashifal.score_bands`, which a batch
    /// ([`ChartArea::rashifal_answers`](crate::ChartArea::rashifal_answers))
    /// bands by.
    #[must_use]
    pub fn baseline_score(&self, rashi: Rashi, period: Period, bands: ScoreBands) -> BaselineScore {
        teistro_rashifal::baseline::baseline_score(
            self.of(rashi),
            &self.scored,
            &self.retrograde,
            self.panchanga,
            period,
            bands,
        )
    }
}

/// The record a binding writes a rashifal as, which a refusal is named
/// under.
const RASHIFAL: &str = "rashifal";

/// One period as a binding writes it, camel-cased as every request record
/// is: the days, the place and the offset, and optionally the snapshot,
/// the grahas whose events are reported and Saturn's spells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
struct PeriodAsked {
    #[serde(default)]
    calendar: Option<Calendar>,
    first: DayAsked,
    #[serde(default)]
    last: Option<DayAsked>,
    latitude_deg: f64,
    longitude_deg: f64,
    #[serde(default)]
    altitude_m: f64,
    /// The offset from UTC the place's civil days run at, in seconds,
    /// east positive; or `zone`, not both.
    #[serde(default)]
    utc_offset_seconds: Option<i32>,
    /// The zone each instant is read on, at its offset then; or
    /// `utcOffsetSeconds`, not both.
    #[serde(default)]
    zone: Option<ZoneSpec>,
    #[serde(default)]
    snapshot: Option<Snapshot>,
    #[serde(default)]
    events: Option<Vec<Graha>>,
    #[serde(default)]
    spells: Option<Vec<u8>>,
}

/// Many periods as a binding writes them, the period the baseline
/// engine's score is read for, when it is asked, and whether each sign's
/// reading is said in words.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) struct BatchAsked {
    periods: Vec<PeriodAsked>,
    #[serde(default)]
    baseline: Option<Period>,
    /// Whether each sign's reading is composed into a narrative plan.
    #[serde(default)]
    plans: bool,
    /// Whether each sign's period is said in the reading voice, for the
    /// period `baseline` names (`03-design/rashifal-reading.md`).
    #[serde(default)]
    readings: bool,
    /// Whether each sign's Sade Satis and smaller spells reaching into the
    /// period are answered, whole and with their phases' dates.
    #[serde(default)]
    sade_sati: bool,
}

/// Periods to read, as a binding asks them: each a [`RashifalRequest`],
/// and the baseline engine's score for each sign when `baseline` names
/// the period it is read for, and each sign's plan when `plans` asks.
#[derive(Clone, Debug, PartialEq)]
pub struct RashifalBatch {
    /// The periods, in the order they are answered.
    pub periods: Vec<RashifalRequest>,
    /// The period the baseline's score is read for, or none. A `YEARLY`
    /// score's overall, areas and band are the mean of the period's
    /// months in its calendar, each read as `MONTHLY` (C2422).
    pub baseline: Option<Period>,
    /// Whether each sign's reading is said in words, as
    /// [`InterpretArea::rashifal`](crate::InterpretArea::rashifal) says it.
    pub plans: bool,
    /// Whether each sign's period is said in the reading voice
    /// (`03-design/rashifal-reading.md`, SR-152), for the period
    /// [`baseline`](Self::baseline) names, which it then needs.
    pub readings: bool,
    /// Whether each sign's Sade Satis and smaller spells (each period's
    /// [`spells`](RashifalRequest::spells)) reaching into the period are
    /// answered, as
    /// [`ChartArea::sade_sati_of_signs`](crate::ChartArea::sade_sati_of_signs)
    /// answers them; a period may run for years.
    pub sade_sati: bool,
}

impl RashifalBatch {
    /// The record a binding sends, as JSON: `periods`, each with `first`
    /// (and `last`, the first when left out) as `{"year", "month",
    /// "day"}` in `calendar` (Gregorian when left out), `latitudeDeg`,
    /// `longitudeDeg`, `altitudeM` and `utcOffsetSeconds` or a `zone`, and
    /// optionally
    /// `snapshot`, `events` and `spells`; and `baseline`, a
    /// [`Period`](teistro_rashifal::baseline::Period), when the baseline
    /// engine's score is wanted; and `plans: true` for each sign's reading
    /// in words; and `readings: true` for each sign in the reading voice,
    /// for the period `baseline` names; and `sadeSati: true` for each sign's
    /// Sade Satis and smaller spells over the period, with their dates.
    ///
    /// ```
    /// use teistro::{RashifalBatch, Snapshot};
    ///
    /// let asked = RashifalBatch::from_json(
    ///     r#"{"periods": [{"first": {"year": 2026, "month": 10, "day": 4},
    ///         "last": {"year": 2026, "month": 10, "day": 10},
    ///         "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
    ///         "utcOffsetSeconds": 20700, "snapshot": {"at": "CLOCK", "hour": 6, "minute": 0},
    ///         "events": ["SATURN", "graha.JUPITER"]}], "baseline": "WEEKLY"}"#,
    /// )?;
    /// assert_eq!(asked.periods[0].snapshot(), Snapshot::Clock { hour: 6, minute: 0 });
    /// assert_eq!(asked.periods[0].events().len(), 2);
    /// assert!(!asked.plans, "words only when asked for");
    /// assert!(!asked.readings, "the reading voice only when asked for");
    /// let typo = RashifalBatch::from_json(
    ///     r#"{"periods": [{"first": {"year": 2026, "month": 10, "day": 4},
    ///         "latitudeDeg": 27.7, "longitudeDeg": 85.3, "utcOffsetSeconds": 20700, "spell": [4]}]}"#,
    /// )
    /// .unwrap_err();
    /// assert_eq!(typo.field(), Some("rashifal.periods[0].spell"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read, no period at all, a place or offset out of range, both or
    /// neither of `utcOffsetSeconds` and `zone`, `readings` with no
    /// `baseline` period to read them for, and whatever [`RashifalRequest::check`] refuses, each named under
    /// `rashifal`.
    pub fn from_json(text: &str) -> Result<RashifalBatch, Error> {
        let asked: BatchAsked = teistro_core::strict::read(text, RASHIFAL)?;
        if asked.periods.is_empty() {
            return Err(Error::invalid_arg("no period to read").with_field("rashifal.periods"));
        }
        let periods = asked
            .periods
            .into_iter()
            .enumerate()
            .map(|(at, one)| {
                let under = format!("{RASHIFAL}.periods[{at}]");
                one.request()
                    .and_then(|request| request.check().map(|()| request))
                    .map_err(|why| why.under(&under))
            })
            .collect::<Result<Vec<_>, Error>>()?;
        if asked.readings && asked.baseline.is_none() {
            return Err(Error::invalid_arg(
                "a reading is said for a period: name it in `baseline`",
            )
            .with_field("rashifal.readings"));
        }
        Ok(RashifalBatch {
            periods,
            baseline: asked.baseline,
            plans: asked.plans,
            readings: asked.readings,
            sade_sati: asked.sade_sati,
        })
    }
}

impl PeriodAsked {
    fn request(self) -> Result<RashifalRequest, Error> {
        let calendar = self.calendar.unwrap_or(Calendar::Gregorian);
        let mut request = RashifalRequest::between(
            self.first.in_calendar(calendar),
            self.last.unwrap_or(self.first).in_calendar(calendar),
            place_of(self.latitude_deg, self.longitude_deg, self.altitude_m)?,
            DayClock::asked(self.utc_offset_seconds, self.zone)?,
        );
        if let Some(snapshot) = self.snapshot {
            request = request.at(snapshot);
        }
        if let Some(events) = self.events {
            request = request.with_events(events);
        }
        if let Some(spells) = self.spells {
            request = request.with_spells(spells);
        }
        Ok(request)
    }
}

/// One period's answer as a binding reads it: the period, the baseline
/// engine's score of each sign, Aries to Pisces, when it was asked, and
/// each sign's plan, Aries to Pisces, when that was.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct RashifalAnswer {
    /// The period read.
    pub period: RashifalPeriod,
    /// The baseline engine's score of each sign, `BASELINE` (C361); for
    /// a `YEARLY` baseline, its overall, areas and band the rounded mean
    /// of the period's months in its calendar, each scored `MONTHLY`
    /// (C2422).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub baseline: Option<Vec<BaselineScore>>,
    /// What each sign's reading says, Aries to Pisces: one plan a sign,
    /// its message keys and slots, which `sdk.intl` renders in any locale
    /// (`03-design/rashifal.md`, "Said in words").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plans: Option<Vec<crate::Plan>>,
    /// Each sign's period in the reading voice, Aries to Pisces, when the
    /// batch asked for it: intents a reading pack words, each naming the
    /// facts it rests on (`03-design/rashifal-reading.md`, SR-152).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub readings: Option<Vec<teistro_interpret::rashifal_reading::ReadingPlan>>,
    /// Each sign's Sade Satis and smaller spells reaching into the period,
    /// Aries to Pisces, when the batch asked for them: each whole, with
    /// its phases' dates (#542).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sade_sati: Option<Vec<teistro_gochar::sade_sati::Report>>,
}
