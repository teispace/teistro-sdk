//! `sdk.almanac`: a panchanga — the five limbs of a day and its periods,
//! for a day or a run of them.

use serde::Serialize;
use teistro_astro::crescent::Sighting;
use teistro_astro::day_sky::{DaySky, SkyStep, day_sky};
use teistro_astro::eclipse::{Eclipses, EclipsesHere, ShadowRule};
use teistro_astro::terrain::{HorizonProfile, VisibleDay, visible_day};
use teistro_calendar::CalendarDate;
use teistro_calendar::CalendarSystem;
use teistro_calendar::FixedDay;
use teistro_calendar::hijri::HijriOffset;
use teistro_calendar::hijri_sighted::SightedMonths;
use teistro_calendar::lunisolar::MonthKind;
use teistro_chart::foundation::Founder;
use teistro_core::catalogue::{Calendar, Masa};
use teistro_core::envelope::{Convention, Envelope, Hash, Provenance, content_hash};
use teistro_core::error::{Error, Status};
use teistro_core::interval::Interval;
use teistro_core::quantity::{JulianDay, Place, Utc};
use teistro_core::settings::LunarMonth;
use teistro_core::time::{LocalClock, UtcOffset};
#[cfg(feature = "muhurta")]
use teistro_muhurta::Answer;
#[cfg(feature = "change-packs")]
use teistro_panchanga::ChangePack;
#[cfg(feature = "sunrise-packs")]
use teistro_panchanga::SunrisePack;
use teistro_panchanga::almanac::{Almanac, Panchanga};
use teistro_panchanga::ashauch::{
    Ashauch, AshauchRequest, AshauchTable, Household, HouseholdAnswer,
};
use teistro_panchanga::death_time::{DeathTime, DeathTimeTable};
#[cfg(feature = "signed-packs")]
use teistro_panchanga::festival::PublishedSet;
use teistro_panchanga::festival::{
    Anniversary, AnniversaryKind, DatedRule, EkadashiRule, FestivalDay, FestivalGroup,
    FestivalRule, GroupSpan, HolidaySet, InAdhika, InSamsarpa, KeptHoliday, MetaFilter,
    Observances, Origin, anniversaries, apply_published, dated, dated_with, ekadashis, following,
    group_spans, observances,
};
use teistro_panchanga::first_year::{FirstYear, FirstYearSchedule};
use teistro_panchanga::nepal_sambat::NepalSambatDate;
use teistro_panchanga::omen::PRINTED_CONVENTIONS;
use teistro_panchanga::sankalpa::{AyanaReckoning, Sankalpa};
use teistro_panchanga::span::Span;
use teistro_panchanga::vedha::with_vedhas;
use teistro_panchanga::year::LunarYear;
use teistro_time::DayState;

use teistro_port_ephemeris::{EphemerisProvider, Horizon, Horizons};
use teistro_time::ZoneSpec;
use teistro_time::local_day::local_midnight;

use crate::area::{drik_sun, system_of};
use crate::context::Context;
use crate::ephemeris::no_ephemeris;
use crate::festival_request::FestivalRequest;
#[cfg(feature = "muhurta")]
use crate::muhurta_request::MuhurtaRequest;

/// The change pack a context's almanac reads (`03-design/change-packs.md`
/// §4): what [`AlmanacArea::change_pack`] answers.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ChangePackInfo {
    /// The run it holds; a day outside it is computed.
    pub run: Interval,
    /// The sky it was written over, which is this context's.
    pub sky: Hash,
    /// The SHA-256 of its bytes: which pack it is.
    pub hash: Hash,
}

/// The sunrise pack a context's days read (`03-design/sunrise-packs.md`
/// §4): what [`AlmanacArea::sunrise_pack`] answers.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SunrisePackInfo {
    /// The first and the last instant of its days, at the prime meridian; a
    /// day outside it is computed.
    pub run: Interval,
    /// How many places it holds; another place's days are computed.
    pub places: usize,
    /// The sky and horizon it was written over, which are this context's.
    pub sky: Hash,
    /// The SHA-256 of its bytes: which pack it is.
    pub hash: Hash,
}

/// `sdk.almanac`: what a Nepali or Indian almanac prints — each day's
/// tithi, nakshatra, yoga, karana and vara, and the periods that divide
/// it.
///
/// **A run of days is the shape, and one day is the run of one.** A
/// chart is consulted once; a panchanga every morning. Consecutive days
/// share a boundary — day n's next sunrise is day n+1's sunrise — so a
/// week asked for together costs much less than seven days asked for
/// separately, which is why `of` takes a range.
#[derive(Clone, Copy)]
pub struct AlmanacArea<'a> {
    context: &'a Context,
    /// The clock a zone gave, in place of the offset a call names
    /// ([`AlmanacArea::in_zone`]).
    clock: Option<&'a dyn LocalClock>,
}

impl core::fmt::Debug for AlmanacArea<'_> {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.debug_struct("AlmanacArea")
            .field("context", &self.context)
            .field("clock", &self.clock.map(LocalClock::describe))
            .finish()
    }
}

mod about;
mod anniversaries;
mod cells;
mod changes;
mod day_plan;
mod digest;
mod disagreement;
mod limb_details;
mod range_spans;
mod sun_crossings;
// The finders (A2-1): an election search, an observance under each
// tradition, and a day for many people.
#[cfg(feature = "muhurta")]
pub(crate) mod elect;
mod feed;
#[cfg(feature = "muhurta")]
mod muhurta;
mod next;
pub(crate) mod observance;
mod occurrences;
mod pack;
#[cfg(all(feature = "chart", feature = "muhurta"))]
pub(crate) mod people;
mod reasons;
mod sait;
mod sankalpa_words;
mod sentences;
// The sky state at a place and some instants (#558).
mod sky_state;
// A day's full series from sunrise to sunrise (#556).
mod day_series;

pub use about::FestivalAbout;
#[cfg(feature = "schema")]
pub(crate) use anniversaries::AnniversariesAsked;
pub use anniversaries::{AnniversariesRequest, MOST_ANNIVERSARIES, MOST_YEARS};
#[cfg(feature = "schema")]
pub(crate) use cells::CellsAsked;
pub use cells::{CellsRequest, DayCells};
#[cfg(feature = "schema")]
pub(crate) use changes::ChangesAsked;
pub use changes::{ChangesRequest, DayClock};
#[cfg(feature = "schema")]
pub(crate) use digest::DigestAsked;
pub use digest::{
    DIGEST_DEFAULT_DAYS, DIGEST_FLAG_FAST, DIGEST_FLAG_PUBLISHED, DIGEST_FORMAT_MAJOR,
    DIGEST_FORMAT_MINOR, DIGEST_MAX_DAYS, DIGEST_NO_NAME, DIGEST_NO_TIME, DIGEST_SCHEMA,
    DigestRequest, DigestSpan, digest_schema,
};
#[cfg(feature = "schema")]
pub(crate) use disagreement::DisagreementAsked;
pub use disagreement::{
    DayDisagreement, DayDisagreements, DisagreementReason, DisagreementRequest, Disagreements,
    EkadashiDisagreement, FestivalDisagreement, FestivalDisagreements, LimbChange,
    LimbDisagreement, MonthDisagreement, ReckonedLimb, ReckonedMonth,
};
#[cfg(feature = "schema")]
pub(crate) use feed::FestivalCalendarAsked;
pub use feed::{
    FeedForm, FeedHint, FeedOptions, FeedSelector, FestivalCalendarRequest, SuppliedEvent,
};
#[cfg(feature = "schema")]
pub(crate) use next::NextAsked;
pub use next::{NextOccurrence, NextRequest, NextTarget};
#[cfg(feature = "schema")]
pub(crate) use occurrences::OccurrencesAsked;
pub use occurrences::{
    MOST_OCCURRENCE_YEARS, OccurrenceDay, OccurrenceYear, Occurrences, OccurrencesRequest,
};
#[cfg(feature = "schema")]
pub(crate) use pack::PackAsked;
pub use pack::{PackForm, PackListing, PackRequest, PackRow};
#[cfg(feature = "schema")]
pub(crate) use reasons::ReasonsAsked;
pub use reasons::{
    ChangeTried, PublishedCause, PublishedReason, PublishedReasons, PublishedReasonsRequest,
    ReckonedPlace,
};
pub use sankalpa_words::{
    HIMAVATKHANDE, Pitris, SANKALPA_TRADITIONS, SankalpaFor, SankalpaWords, sankalpa_params,
};
#[cfg(feature = "schema")]
pub(crate) use sentences::SentencesAsked;
pub use sentences::{DaySentence, DaySentences, SentencesRequest};
#[cfg(feature = "schema")]
pub(crate) use sun_crossings::SunCrossingsAsked;
pub use sun_crossings::SunCrossingsRequest;
// The spans of a range of days, by kind (#555).
#[cfg(feature = "schema")]
pub(crate) use range_spans::RangeSpansAsked;
pub use range_spans::RangeSpansRequest;
// Each day's limbs explained over a range (#557).
#[cfg(feature = "schema")]
pub(crate) use limb_details::LimbDetailsAsked;
pub use limb_details::LimbDetailsRequest;
// The sky state at a place and some instants (#558).
#[cfg(feature = "schema")]
pub(crate) use sky_state::SkyStateAsked;
pub use sky_state::SkyStateRequest;
// A day's full series from sunrise to sunrise (#556).
#[cfg(feature = "schema")]
pub(crate) use day_series::DaySeriesAsked;
pub use day_series::DaySeriesRequest;

impl<'a> AlmanacArea<'a> {
    pub(crate) fn of_context(context: &'a Context) -> AlmanacArea<'a> {
        AlmanacArea {
            context,
            clock: None,
        }
    }

    /// The context this area was read off.
    #[must_use]
    pub fn context(self) -> &'a Context {
        self.context
    }

    /// Every day from one date to another, inclusive, at a place — in
    /// **one crossing**.
    ///
    /// # Errors
    ///
    /// A context with no ephemeris, a calendar the SDK does not ship, a
    /// range the wrong way round, or the first day the almanac refuses.
    pub fn of(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<Vec<Panchanga>>, Error> {
        let days = self.unsealed(from, to, place, offset)?;
        Ok(Envelope::sealing(days.value, days.provenance))
    }

    /// As [`AlmanacArea::of`], with **each day's own content hash** beside
    /// the range's, from the one serialisation that seals the range: what
    /// a caller handing out one day at a time stamps it with, since the
    /// range's provenance hashes the list.
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of`].
    pub fn of_each(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<(Envelope<Vec<Panchanga>>, Vec<Hash>), Error> {
        let days = self.unsealed(from, to, place, offset)?;
        Ok(Envelope::sealing_each(days.value, days.provenance))
    }

    /// The days, **not yet sealed**: each public call seals once, over the
    /// value it publishes.
    fn unsealed(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<Vec<Panchanga>>, Error> {
        self.with_almanac(from.calendar, offset, |almanac| {
            almanac.between(from, to, place)
        })
    }

    /// [`AlmanacArea::asked`] with the days on a zone's clock
    /// (`03-design/time-and-timezone.md` §3.4): each day read on its own
    /// offset, across a change, every answer's provenance naming the zone,
    /// its database and its era, and each day its `clock`.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use teistro::catalogue::Calendar;
    /// use teistro::quantity::{Altitude, Latitude, Longitude, Place};
    /// use teistro::{AlmanacRequest, CalendarDate, Context, Ephemeris, ZoneSpec};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1400.0)?);
    /// let day = CalendarDate::defined(Calendar::Gregorian, 2026, 11, 1);
    /// let zone = ZoneSpec::iana("Asia/Kathmandu");
    /// let answer = sdk.almanac().in_zone(&day, &day, &kathmandu, &zone, &AlmanacRequest::new())?;
    /// let clock = answer.days.provenance.time.clock.ok_or("a clock")?;
    /// assert_eq!(clock.offset.seconds(), 20_700);
    /// # }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::asked`]; a zone the database does not have; and
    /// `INVALID_ARG` on `zone` for anything asked beside the days over a
    /// range whose clock changes, since those sections reckon on one
    /// offset.
    pub fn in_zone(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        zone: &ZoneSpec,
        request: &AlmanacRequest,
    ) -> Result<AlmanacAnswer, Error> {
        let clock = zone.clock(self.context.zones())?;
        let offset = Self::steady_offset(from, to, &clock, request.is_days_alone())?;
        self.on(&clock).asked(from, to, place, offset, request)
    }

    /// This area with every almanac on `clock`: a zone's, for a chart's
    /// day read on the zone it was founded on.
    pub(crate) fn on<'c>(self, clock: &'c dyn LocalClock) -> AlmanacArea<'c>
    where
        'a: 'c,
    {
        AlmanacArea {
            context: self.context,
            clock: Some(clock),
        }
    }

    /// Runs `work` on a request's clock (`03-design/time-and-timezone.md`
    /// §3.4): a stated offset exactly as it always ran, or a zone over this
    /// context's database, every almanac then reading each instant at the
    /// zone's offset then. `work` is handed the offset at `at`, the
    /// instant the request is anchored on, for what reckons on one; `at`
    /// is only reckoned for a zone.
    ///
    /// # Errors
    ///
    /// A zone the database does not have, on `zone`; what `at` and `work`
    /// refuse.
    pub(crate) fn clocked<T>(
        self,
        clock: &crate::DayClock,
        at: impl FnOnce() -> Result<JulianDay<Utc>, Error>,
        work: impl FnOnce(AlmanacArea<'_>, UtcOffset) -> Result<T, Error>,
    ) -> Result<T, Error> {
        match clock {
            crate::DayClock::Offset(offset) => work(self, *offset),
            crate::DayClock::Zone(zone) => {
                let read = zone.clock(self.context.zones())?;
                let offset = read.offset_at(at()?);
                work(self.on(&read), offset)
            }
        }
    }

    /// [`AlmanacArea::clocked`] for an answer: a zone is joined to the
    /// input hash the reckoning wrote on the one offset it was handed, so a
    /// request by zone and one by that offset seal apart, and a stated
    /// offset leaves the hash as it was (C1252).
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::clocked`].
    pub(crate) fn clocked_sealed<T>(
        self,
        clock: &crate::DayClock,
        at: impl FnOnce() -> Result<JulianDay<Utc>, Error>,
        work: impl FnOnce(AlmanacArea<'_>, UtcOffset) -> Result<Envelope<T>, Error>,
    ) -> Result<Envelope<T>, Error> {
        let mut answer = self.clocked(clock, at, work)?;
        clock.seal_answer(&mut answer.provenance);
        Ok(answer)
    }

    /// This area with no clock of its own, as a request on its own clock
    /// starts: a stated offset is then read as stated.
    pub(crate) const fn unclocked(self) -> AlmanacArea<'a> {
        AlmanacArea {
            context: self.context,
            clock: None,
        }
    }

    /// The clock this area's almanacs read: the zone's when it is on one,
    /// `offset` otherwise.
    pub(crate) fn clock_or<'s>(&'s self, offset: &'s UtcOffset) -> &'s dyn LocalClock {
        match self.clock {
            Some(clock) => clock,
            None => offset,
        }
    }

    /// [`AlmanacArea::clocked`] for a range, anchored at its first day's
    /// noon: the days are read on the zone each, and what reckons on one
    /// offset reckons on the first day's (C1252).
    pub(crate) fn clocked_from<T>(
        self,
        clock: &crate::DayClock,
        from: &CalendarDate,
        work: impl FnOnce(AlmanacArea<'_>, UtcOffset) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.clocked(clock, || Self::noon_of_date(from), work)
    }

    /// The festivals over a range on `clock`, from no clock of this area's
    /// own: what a request reckoning several places, skies or contexts
    /// asks each of them.
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::festivals`]; a zone the database does not have.
    pub(crate) fn festivals_on(
        self,
        (from, to): (&CalendarDate, &CalendarDate),
        place: &Place,
        clock: &crate::DayClock,
        request: &FestivalRequest,
    ) -> Result<Envelope<Observances>, Error> {
        self.unclocked()
            .clocked_from(clock, from, |almanac, offset| {
                almanac.festivals(from, to, place, offset, request)
            })
    }

    /// [`AlmanacArea::clocked`] for a range whose whole reckoning runs on
    /// one offset, as a muhurta search does: a zone that changes its clock
    /// inside the range is refused on `zone`, as a range's sections are.
    #[cfg(feature = "muhurta")]
    pub(crate) fn clocked_steady<T>(
        self,
        clock: &crate::DayClock,
        (from, to): (&CalendarDate, &CalendarDate),
        work: impl FnOnce(AlmanacArea<'_>, UtcOffset) -> Result<T, Error>,
    ) -> Result<T, Error> {
        match clock {
            crate::DayClock::Offset(offset) => work(self, *offset),
            crate::DayClock::Zone(zone) => {
                let read = zone.clock(self.context.zones())?;
                let offset = Self::steady_offset(from, to, &read, false)?;
                work(self.on(&read), offset)
            }
        }
    }

    /// The offset a range's sections reckon on: the first day's. Sections
    /// take one offset, so over a change they are refused unless no
    /// section was asked.
    fn steady_offset(
        from: &CalendarDate,
        to: &CalendarDate,
        clock: &dyn LocalClock,
        days_alone: bool,
    ) -> Result<UtcOffset, Error> {
        let calendar = system_of(from.calendar)?;
        let (first, last) = (calendar.fixed_of(from)?, calendar.fixed_of(to)?);
        let noon =
            |day: FixedDay| -> Result<UtcOffset, Error> { Ok(clock.offset_at(noon_of(day)?)) };
        let offset = noon(first)?;
        if !days_alone {
            for step in 1..=first.days_until(last) {
                if noon(first.plus_days(step))? != offset {
                    return Err(Error::invalid_arg(format!(
                        "{} changes its clock in this range, and a section asked beside the days reckons on one offset",
                        clock.describe()
                    ))
                    .with_field("zone")
                    .with_hint("ask the sections over each side of the change"));
                }
            }
        }
        Ok(offset)
    }

    /// The noon of a date's day, in UTC: the instant a range's clock is
    /// read at, away from any midnight change.
    pub(crate) fn noon_of_date(date: &CalendarDate) -> Result<JulianDay<Utc>, Error> {
        noon_of(system_of(date.calendar)?.fixed_of(date)?)
    }

    /// Work over this context's almanac on the Gregorian calendar and
    /// UTC: what reads instants rather than days, as its coverage
    /// (`Context::coverage`).
    pub(crate) fn with_utc_almanac<T>(
        self,
        work: impl for<'f> FnOnce(&Almanac<'f, dyn EphemerisProvider + 'f>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        self.with_almanac(Calendar::Gregorian, UtcOffset::UTC, work)
    }

    /// Runs `work` over this context's almanac for a range written in
    /// `from`'s calendar, on `offset`'s clock.
    pub(crate) fn with_almanac<T>(
        self,
        calendar: Calendar,
        offset: UtcOffset,
        work: impl for<'f> FnOnce(&Almanac<'f, dyn EphemerisProvider + 'f>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let calendar = system_of(calendar)?;
        let model = drik_sun(self.context, provider);
        let pack = self.context.change_pack();
        work(
            &Almanac::new(
                provider,
                self.context.resolved(),
                &model,
                calendar,
                self.clock.unwrap_or(&offset),
                self.context.precession()?,
                self.context.delta_t(),
            )
            .with_changes(pack.as_deref())
            .with_last_month(Some(self.context.last_month())),
        )
    }

    /// The days a set of festival rules falls on between two dates,
    /// inclusive, at a place (`03-design/festival-rules.md`): each with
    /// the case between the tithi's two days and the guard that decided.
    ///
    /// A tithi beginning the day before `from` can fall on it, and one on
    /// `to` is judged against the day after (two, when it holds two
    /// sunrises). So the days are founded from the day before `from` to
    /// two after `to`, once, and the provenance says so in its
    /// `applied_conventions`.
    ///
    /// ```no_run
    /// use teistro::{CalendarDate, Context, FestivalPack, FestivalRequest};
    /// use teistro::catalogue::Calendar;
    /// use teistro::quantity::{Altitude, Latitude, Longitude, Place};
    /// use teistro::UtcOffset;
    ///
    /// let sdk = Context::builder().build()?;
    /// let delhi = Place::new(Latitude::try_new(28.6139)?, Longitude::try_new(77.209)?, Altitude::try_new(216.0)?);
    /// let (from, to) = (
    ///     CalendarDate::defined(Calendar::Gregorian, 2026, 1, 1),
    ///     CalendarDate::defined(Calendar::Gregorian, 2026, 12, 31),
    /// );
    /// let found = sdk.almanac().festivals(&from, &to, &delhi, UtcOffset::literal(5, 30, 0),
    ///     &FestivalRequest::from(FestivalPack::Dharmasindhu))?;
    /// for observance in &found.value.observances {
    ///     println!("{} on {} ({:?})", observance.rule, observance.day, observance.case);
    /// }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A request [`FestivalRequest::check`] refuses, naming its field
    /// under `rules`; a context with no ephemeris; a calendar the SDK does
    /// not ship; or a range the almanac refuses.
    pub fn festivals(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
        request: &FestivalRequest,
    ) -> Result<Envelope<Observances>, Error> {
        request.check()?;
        let days = self.with_almanac(from.calendar, offset, |almanac| {
            almanac.festival_days(from, to, place)
        })?;
        self.reckoning(from, to, place, offset, request, days)
    }

    /// As [`AlmanacArea::festivals`], with the range's days beside the
    /// answer, founded once and sealed as [`AlmanacArea::of_each`] seals
    /// them: what a consumer shows the observances on. The clock is an
    /// offset or a zone, a zone as [`AlmanacArea::in_zone`] reads a range
    /// with festivals beside it.
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::festivals`].
    pub fn festivals_with_days(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        clock: impl Into<crate::DayClock>,
        request: &FestivalRequest,
    ) -> Result<FestivalDays, Error> {
        let asked = AlmanacRequest::new().with_festivals(request.clone());
        let AlmanacAnswer {
            days,
            day_hashes,
            festivals,
            ..
        } = clock.into().asked_on(self, (from, to), place, &asked)?;
        let answer = festivals.ok_or_else(|| {
            Error::internal("a request with festivals answered none, which cannot happen")
        })?;
        Ok(FestivalDays {
            days,
            day_hashes,
            answer,
        })
    }

    /// Fills what a day's view holds only for a rule that reads it: a
    /// moonrise is most of a day's requests, the Sun's nakshatra at each
    /// midnight or sunrise is read for a rule kept on its entry into one,
    /// and the
    /// Moon's stay in a share of a nakshatra for a parana that bars it.
    fn searched(
        self,
        calendar: Calendar,
        offset: UtcOffset,
        place: &Place,
        request: &FestivalRequest,
        viewed: &mut [FestivalDay],
    ) -> Result<(), Error> {
        if request.rules().iter().any(FestivalRule::reads_moonrise) {
            self.with_almanac(calendar, offset, |almanac| almanac.moonrises(viewed, place))?;
        }
        if request.dated().iter().any(DatedRule::reads_sun_entry) {
            self.with_almanac(calendar, offset, |almanac| {
                almanac.sun_entries(viewed, place)
            })?;
        }
        if request.dated().iter().any(DatedRule::reads_sunrise_entry) {
            self.with_almanac(calendar, offset, |almanac| {
                almanac.sunrise_entries(viewed, place)
            })?;
        }
        let mut arcs = Vec::new();
        let rules = request.rules().iter().flat_map(FestivalRule::moon_arcs);
        for arc in rules.chain(request.ekadashis().iter().flat_map(EkadashiRule::moon_arcs)) {
            if !arcs.contains(&arc) {
                arcs.push(arc);
            }
        }
        if !arcs.is_empty() {
            self.with_almanac(calendar, offset, |almanac| {
                almanac.moon_arcs(viewed, place, &arcs)
            })?;
        }
        Ok(())
    }

    /// The sighted Hijri months over the viewed days at the place, for a
    /// request with a rule on `calendar.HIJRI_SIGHTED` and for no other
    /// (`03-design/hijri-sighted.md` §4), the crescent test they were
    /// reckoned by named in `provenance`. Where they cannot be reckoned,
    /// because the place has an evening without a sunset or the year of
    /// months before the days reaches past the sky's coverage, the answer
    /// is `None` and `provenance` says why: the request's other rules are
    /// still answered, and its sighted ones give no day (§5).
    fn sighted(
        self,
        (calendar, offset, place): (&dyn CalendarSystem, UtcOffset, &Place),
        request: &FestivalRequest,
        viewed: &[FestivalDay],
        provenance: &mut Provenance,
    ) -> Result<Option<SightedMonths>, Error> {
        let (Some(first), Some(last)) = (viewed.first(), viewed.last()) else {
            return Ok(None);
        };
        if !request.dated().iter().any(DatedRule::reads_sighted_hijri) {
            return Ok(None);
        }
        let span = (
            calendar.fixed_of(&first.date)?,
            calendar.fixed_of(&last.date)?,
        );
        let reckoned = self.with_almanac(calendar.id(), offset, |almanac| {
            almanac.sighted_hijri(span.0, span.1, place)
        });
        let settings = self.context.settings();
        let sighting = Sighting::new(
            settings.calendars.hijri_criterion,
            settings.calendars.hijri_zone,
        )?;
        match reckoned {
            Ok(months) => {
                sighted_convention(provenance, sighting, None);
                Ok(Some(months))
            }
            // No crescent is judged where the chain of months reaches past the
            // coverage, or where the criterion's evening does not happen (a
            // polar day): every other rule is still answered.
            Err(refused)
                if matches!(
                    refused.status,
                    Status::Limit | Status::OutOfRange | Status::Unsupported
                ) =>
            {
                sighted_convention(provenance, sighting, Some(&refused.message));
                Ok(None)
            }
            Err(refused) => Err(refused),
        }
    }

    /// Each anniversary's days over the viewed days, its origin found at
    /// the place and, for a date, in the date's own calendar, refused
    /// under `field[i].origin` (`03-design/shraddha.md` §3.1).
    fn kept_anniversaries(
        self,
        calendar: Calendar,
        offset: UtcOffset,
        place: &Place,
        (list, field): (&[Anniversary], &str),
        viewed: &[FestivalDay],
    ) -> Result<Observances, Error> {
        let mut asked = Vec::with_capacity(list.len());
        for (index, anniversary) in list.iter().enumerate() {
            let calendar = match &anniversary.origin {
                Origin::Date { date } => date.calendar,
                _ => calendar,
            };
            let found = self
                .with_almanac(calendar, offset, |almanac| {
                    almanac.origin(&anniversary.origin, place)
                })
                .map_err(|why| why.under(&format!("{field}[{index}].origin")))?;
            asked.push((anniversary.clone(), found));
        }
        // A samsarpa is looked for only when an anniversary would keep a
        // day in it.
        let samsarpas = if asked
            .iter()
            .any(|(anniversary, _)| anniversary.in_samsarpa == InSamsarpa::Also)
            && viewed.iter().any(|day| day.month.kind == MonthKind::Adhika)
        {
            self.with_almanac(calendar, offset, |almanac| almanac.samsarpas(viewed, place))?
        } else {
            Vec::new()
        };
        anniversaries(&asked, viewed, &samsarpas)
    }

    /// The spans of `request`'s groups that reach the range `first` to
    /// `last`, from the answer `found` over the days `seen`
    /// (`03-design/festival-groups.md` §4). A member whose main day may
    /// lie past the days seen, or a span missing a member near their
    /// edge, is reckoned for over [`FestivalGroup::MOST_REACH_DAYS`] more
    /// on that side, the request cut to the groups' members; twice at
    /// most, which reaches every member of a main day found the first
    /// time.
    fn grouped(
        self,
        request: &FestivalRequest,
        found: &Observances,
        (calendar_id, place, offset): (Calendar, &Place, UtcOffset),
        (first, last): (FixedDay, FixedDay),
        (mut seen_first, mut seen_last): (FixedDay, FixedDay),
    ) -> Result<Vec<GroupSpan>, Error> {
        const REACH: i64 = FestivalGroup::MOST_REACH_DAYS;
        let calendar = system_of(calendar_id)?;
        let members: Vec<&str> = request
            .groups()
            .iter()
            .flat_map(|group| group.members.iter().map(String::as_str))
            .collect();
        let narrowed = request.narrowed_by(&members, Vec::new());
        let mut seen = found.clone();
        for _ in 0..2 {
            let (spans, loose) = group_spans(request.groups(), &seen, calendar)?;
            let (mut before, mut after) = (false, false);
            let mut near = |from: FixedDay, to: FixedDay| {
                before |= seen_first.days_until(from) < REACH;
                after |= to.days_until(seen_last) < REACH;
            };
            for day in loose {
                near(day, day);
            }
            for span in spans.iter().filter(|span| !span.is_whole()) {
                near(
                    calendar.fixed_of(&span.first)?,
                    calendar.fixed_of(&span.last)?,
                );
            }
            if !before && !after {
                break;
            }
            // From the range's own edge: the days seen past it judge only
            // the occurrences their own widening reaches.
            for (wanted, from, to) in [
                (before, seen_first.plus_days(-REACH), first.plus_days(-1)),
                (after, last.plus_days(1), seen_last.plus_days(REACH)),
            ] {
                if wanted {
                    let more = self.festivals(
                        &calendar.date_of(from)?,
                        &calendar.date_of(to)?,
                        place,
                        offset,
                        &narrowed,
                    )?;
                    seen = seen.merged(more.value);
                }
            }
            if before {
                seen_first = seen_first.plus_days(-REACH);
            }
            if after {
                seen_last = seen_last.plus_days(REACH);
            }
        }
        let (mut spans, _) = group_spans(request.groups(), &seen, calendar)?;
        let mut reaches = Vec::with_capacity(spans.len());
        for span in &spans {
            let (from, to) = (
                calendar.fixed_of(&span.first)?,
                calendar.fixed_of(&span.last)?,
            );
            let kept = request
                .groups()
                .iter()
                .find(|group| group.key == span.group)
                .is_some_and(|group| request.keeps_group(group));
            reaches.push(kept && from <= last && to >= first);
        }
        let mut reach = reaches.into_iter();
        spans.retain(|_| reach.next().unwrap_or(false));
        Ok(spans)
    }

    /// The holidays of `set` with a day from `first` to `last`, on the
    /// days `found` gives (`03-design/nepal-gazette-holidays.md` §7). In a
    /// year without a notice a break reaching past the range is placed by
    /// festivals outside it, so their days are reckoned a leap month and a
    /// break to each side.
    fn kept_holidays(
        self,
        (set, request): (HolidaySet, &FestivalRequest),
        found: &Observances,
        (calendar, place, offset): (&dyn CalendarSystem, &Place, UtcOffset),
        (first, last): (FixedDay, FixedDay),
        answered: Answered,
    ) -> Result<Vec<KeptHoliday>, Error> {
        const REACH: i64 = 45;
        let mut seen = found.clone();
        // The days past the range are judged by a part of their window.
        trim(&mut seen, calendar, (first, last), (None, None));
        let (from, to) = (first.plus_days(-REACH), last.plus_days(REACH));
        if !set.lists(from, to)? {
            let breaks = request
                .narrowed_by(&set.break_festivals(), Vec::new())
                .keeping(MetaFilter::default());
            for (from, to) in [(from, first.plus_days(-1)), (last.plus_days(1), to)] {
                if let Some((from, to)) = answered_run(answered, from, to) {
                    let more = self.festivals(
                        &calendar.date_of(from)?,
                        &calendar.date_of(to)?,
                        place,
                        offset,
                        &breaks,
                    )?;
                    seen = seen.merged(more.value);
                }
            }
        }
        set.kept(&seen, calendar, (first, last))
    }

    /// The observances over the range's own `days`, stamped with their
    /// provenance. The widening is founded as runs of its own on each
    /// side, so the range's run is exactly the one [`AlmanacArea::of_each`]
    /// founds and seals, and nothing is founded twice; and it is founded
    /// as festival days ([`Almanac::festival_days`]), the parts of a day
    /// the rules read and nothing else.
    fn reckoning(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
        request: &FestivalRequest,
        days: Envelope<Vec<FestivalDay>>,
    ) -> Result<Envelope<Observances>, Error> {
        let calendar = system_of(from.calendar)?;
        let (first, last) = (calendar.fixed_of(from)?, calendar.fixed_of(to)?);
        let (back, ahead) = widening(request);
        // The widening is cut to the days the ephemeris answers (SR-136,
        // C2248): a range near an end of its coverage is reckoned from the
        // days there are, as a rule at the edge of any range is.
        let answered =
            self.with_almanac(from.calendar, offset, |almanac| almanac.answered(place))?;
        let earlier_run = answered_run(answered, first.plus_days(-back), first.plus_days(-1));
        let later_run = answered_run(answered, last.plus_days(1), last.plus_days(ahead));
        let (before, after) = (
            calendar.date_of(earlier_run.map_or(first, |run| run.0))?,
            (
                calendar.date_of(last.plus_days(1))?,
                calendar.date_of(later_run.map_or(last, |run| run.1))?,
            ),
        );
        let (earlier, later) = self.with_almanac(from.calendar, offset, |almanac| {
            let founded = |run: Option<(FixedDay, FixedDay)>| -> Result<Vec<FestivalDay>, Error> {
                match run {
                    Some((a, b)) => Ok(almanac
                        .festival_days(&calendar.date_of(a)?, &calendar.date_of(b)?, place)?
                        .value),
                    None => Ok(Vec::new()),
                }
            };
            Ok((founded(earlier_run)?, founded(later_run)?))
        })?;
        let Envelope {
            value: range,
            mut provenance,
        } = days;
        // The observances read none of a day's printed conventions, so
        // their answer names none, whichever path founded the days.
        without_printed(&mut provenance);
        let viewed: Vec<FestivalDay> = earlier.into_iter().chain(range).chain(later).collect();
        let (found, (before, after)) = self.reckoned_over(
            (from.calendar, first, last),
            (place, offset, answered),
            request,
            (viewed, (before, after.1)),
            &mut provenance,
        )?;
        provenance.input_hash = content_hash(&FestivalInput {
            from: from.to_string(),
            to: to.to_string(),
            place: *place,
            utc_offset_seconds: offset.seconds(),
            request,
        });
        event_convention(&mut provenance, request.anniversaries());
        hijri_convention(&mut provenance, request.hijri_offset());
        provenance
            .applied_conventions
            .push(widened_days(&before, &after));
        Ok(Envelope::sealing(found, provenance))
    }

    /// The observances from `first` to `last` in `calendar`, reckoned over
    /// `viewed`, the days founded from `founded.0` to `founded.1`
    /// ([`widening`]'s days before `first` and after `last`): what
    /// [`AlmanacArea::reckoning`] answers a range with and what a span of
    /// years is read from (`03-design/rule-years.md`), so a year read from
    /// a span is the year's own reckoning. The days reach into an adhika
    /// lunation beside either edge ([`AlmanacArea::beside_doubled`]); the
    /// groups' spans are read before the trim, so a span reaching past the
    /// range is whole; and the readings the context's observer leaves out
    /// are dropped after it. Answers the observances and the days founded,
    /// as widened.
    pub(crate) fn reckoned_over(
        self,
        (calendar, first, last): (Calendar, FixedDay, FixedDay),
        (place, offset, answered): (&Place, UtcOffset, Answered),
        request: &FestivalRequest,
        (mut viewed, founded): (Vec<FestivalDay>, (CalendarDate, CalendarDate)),
        provenance: &mut Provenance,
    ) -> Result<(Observances, (CalendarDate, CalendarDate)), Error> {
        let system = system_of(calendar)?;
        let inside = |date: &CalendarDate| {
            system
                .fixed_of(date)
                .is_ok_and(|day| first.days_until(day) >= 0 && day.days_until(last) >= 0)
        };
        let (start, end) = (
            viewed
                .iter()
                .find(|day| inside(&day.date))
                .map(|day| day.sunrise.get()),
            viewed
                .iter()
                .rev()
                .find(|day| inside(&day.date))
                .map(|day| day.next_sunrise.get()),
        );
        // The groups judge a span by the days the widening founded, not
        // by an adhika lunation laid beside them.
        let seen = (system.fixed_of(&founded.0)?, system.fixed_of(&founded.1)?);
        let founded = self.beside_doubled(
            (calendar, system),
            (offset, answered),
            place,
            &mut viewed,
            founded,
        )?;
        self.searched(calendar, offset, place, request, &mut viewed)?;
        let sighted = self.sighted((system, offset, place), request, &viewed, provenance)?;
        let karmakala = observances(request.rules(), &viewed)?;
        let counted = following(request.following(), &karmakala.observances, &viewed)?;
        let mut found = karmakala
            .merged(counted)
            .merged(ekadashis(request.ekadashis(), &viewed)?)
            .merged(match &sighted {
                Some(months) => dated_with(
                    request.dated(),
                    &viewed,
                    request.hijri_offset(),
                    Some(months),
                )?,
                None => dated(
                    &request
                        .dated()
                        .iter()
                        .filter(|rule| !rule.reads_sighted_hijri())
                        .cloned()
                        .collect::<Vec<_>>(),
                    &viewed,
                    request.hijri_offset(),
                )?,
            })
            .merged(self.kept_anniversaries(
                calendar,
                offset,
                place,
                (request.anniversaries(), "festivals.anniversaries"),
                &viewed,
            )?);
        // Laid over before the trim, so a day published across the
        // range's edge moves in or out with its occurrence.
        apply_published(&mut found, request.published(), calendar, (first, last))?;
        // Before the trim, so a span reaching past the range is whole.
        if !request.groups().is_empty() {
            found.groups = self.grouped(
                request,
                &found,
                (calendar, place, offset),
                (first, last),
                seen,
            )?;
        }
        if let Some(set) = request.holidays() {
            found.holidays = self.kept_holidays(
                (set, request),
                &found,
                (system, place, offset),
                (first, last),
                answered,
            )?;
        }
        trim(&mut found, system, (first, last), (start, end));
        // The readings the context's observer leaves out, chosen on the
        // answer as `only` is, so every rule is still reckoned
        // (`03-design/festival-traditions.md` §4).
        let left = request.left_by(self.context.resolved().settings.festivals.observer);
        found.keep(|key| request.keeps(key) && !left.contains(key));
        // On the days as published, after the trim, so only the range's
        // observances pay for a founded day.
        self.with_saits(&mut found, request, calendar, (place, offset))?;
        Ok((found, founded))
    }

    /// Widens `viewed` into the lunation beside its first day's, or its
    /// last day's, when that lunation is an adhika month doubling the name
    /// an occurrence there could take, so that an observance near either
    /// edge says whether the year doubled its month (SR-93,
    /// `03-design/festival-malamasa.md` §3) whatever range was asked. One
    /// day of each lunation is founded to ask; the rest only when it is
    /// adhika. Answers the days' new first and last dates.
    ///
    /// The lunation before begins at most a tithi's span per tithi before
    /// the first day's sunrise tithi, at most 1.08 days each, so the day
    /// `id + 5` before it lies in the lunation before and not the one
    /// before that, which runs at least 29.2 days; the lunation after
    /// likewise from the last day.
    fn beside_doubled(
        self,
        (calendar, system): (Calendar, &dyn CalendarSystem),
        (offset, answered): (UtcOffset, Answered),
        place: &Place,
        viewed: &mut Vec<FestivalDay>,
        (mut before, mut after): (CalendarDate, CalendarDate),
    ) -> Result<(CalendarDate, CalendarDate), Error> {
        const PAST_THE_TITHIS: i64 = 5;
        let fixed = |day: &FestivalDay| system.fixed_of(&day.date);
        let tithi = |day: &FestivalDay| {
            day.tithi
                .first()
                .map_or(0, |span| i64::from(span.member.id()))
        };
        // A lunation beside that the coverage does not hold is not looked
        // into (SR-136, C2248).
        let one = |at: FixedDay| -> Result<Option<FestivalDay>, Error> {
            if answered_run(answered, at, at).is_none() {
                return Ok(None);
            }
            let date = system.date_of(at)?;
            self.with_almanac(calendar, offset, |almanac| {
                Ok(almanac
                    .festival_days(&date, &date, place)?
                    .value
                    .into_iter()
                    .next())
            })
        };
        let adhika_of = |day: &Option<FestivalDay>, name: Masa| {
            day.as_ref()
                .is_some_and(|day| day.month.kind == MonthKind::Adhika && day.month.amanta == name)
        };
        if let Some(first) = viewed
            .first()
            .filter(|day| day.month.kind != MonthKind::Adhika)
        {
            let start = fixed(first)?;
            let probe = start.plus_days(-(tithi(first) + PAST_THE_TITHIS));
            if adhika_of(&one(probe)?, first.month.amanta) {
                before = system.date_of(probe)?;
                let to = system.date_of(start.plus_days(-1))?;
                let mut widened = self
                    .with_almanac(calendar, offset, |almanac| {
                        almanac.festival_days(&before, &to, place)
                    })?
                    .value;
                widened.append(viewed);
                *viewed = widened;
            }
        }
        if let Some(last) = viewed
            .last()
            .filter(|day| day.month.kind != MonthKind::Adhika)
        {
            let end = fixed(last)?;
            let probe = end.plus_days(29 - tithi(last) + PAST_THE_TITHIS);
            let next =
                Masa::from_id((last.month.amanta.id() + 1) % 12).unwrap_or(last.month.amanta);
            if adhika_of(&one(probe)?, next) {
                let from = system.date_of(end.plus_days(1))?;
                after = system.date_of(probe)?;
                viewed.extend(
                    self.with_almanac(calendar, offset, |almanac| {
                        almanac.festival_days(&from, &after, place)
                    })?
                    .value,
                );
            }
        }
        Ok((before, after))
    }

    /// Every day of a range with whatever `request` asks beside it — a
    /// muhurta search, festivals, the lunar years, the eclipses, the
    /// Nepal Sambat dates — over the days **founded
    /// once**, sealed as [`AlmanacArea::of_each`] seals them. What the C
    /// boundary answers a panchanga request with.
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of_each`], and whatever each thing asked refuses.
    pub fn asked(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
        request: &AlmanacRequest,
    ) -> Result<AlmanacAnswer, Error> {
        if let Some(festivals) = &request.festivals {
            festivals.check()?;
        }
        #[cfg(feature = "muhurta")]
        let searched = request.muhurta.is_some();
        #[cfg(not(feature = "muhurta"))]
        let searched = false;
        if request.days == Days::Omitted
            && !searched
            && !request.nepal_sambat
            && request.sky.is_none()
            && request.visible.is_none()
        {
            return self.beside_no_days(from, to, place, offset, request);
        }
        #[cfg(feature = "muhurta")]
        let (muhurta, days) = match &request.muhurta {
            Some(asked) => {
                let (answer, days) = self.searching(from, to, place, offset, asked, |almanac| {
                    almanac.between(from, to, place)
                })?;
                (Some(answer), days)
            }
            None => (None, self.unsealed(from, to, place, offset)?),
        };
        #[cfg(not(feature = "muhurta"))]
        let days = self.unsealed(from, to, place, offset)?;
        let mut days = days;
        if request.days == Days::Handed {
            self.with_day_sections(&mut days.value, from.calendar, place, offset, request)?;
        }
        let festivals = request
            .festivals
            .as_ref()
            .map(|asked| {
                let viewed = days.value.iter().map(FestivalDay::from).collect();
                let provenance = days.provenance.clone();
                self.reckoning(
                    from,
                    to,
                    place,
                    offset,
                    asked,
                    Envelope::new(viewed, provenance),
                )
            })
            .transpose()?;
        let years = request
            .years
            .then(|| self.years(from, to, place, offset))
            .transpose()?;
        let eclipses = request
            .eclipses
            .then(|| self.eclipses(from, to, place, offset))
            .transpose()?;
        let nepal_sambat = request.nepal_sambat.then(|| {
            Envelope::sealing(
                days.value.iter().map(Panchanga::nepal_sambat).collect(),
                days.provenance.clone(),
            )
        });
        let sky = request
            .sky
            .map(|step| self.sky_of(&days, place, offset, step))
            .transpose()?;
        let visible = request
            .visible
            .as_ref()
            .map(|profile| self.visible_of(&days, place, offset, profile))
            .transpose()?;
        let (days, day_hashes) = if request.days == Days::Omitted {
            (Envelope::sealing(Vec::new(), days.provenance), Vec::new())
        } else {
            Envelope::sealing_each(days.value, days.provenance)
        };
        Ok(AlmanacAnswer {
            days,
            day_hashes,
            #[cfg(feature = "muhurta")]
            muhurta,
            festivals,
            years,
            eclipses,
            nepal_sambat,
            sky,
            visible,
        })
    }

    /// Each day's visible sunrise, sunset, moonrise and moonset behind the
    /// terrain of `profile` (`03-design/terrain-horizon.md`, SR-91), beside
    /// the level horizon's, each searched from the day's local midnight
    /// under the day's own conventions: `day.sunrise` for the Sun,
    /// `day.moonrise` for the Moon. The days themselves are
    /// unchanged: a panchanga day still opens at its astronomical sunrise.
    fn visible_of(
        self,
        days: &Envelope<Vec<Panchanga>>,
        place: &Place,
        offset: UtcOffset,
        profile: &HorizonProfile,
    ) -> Result<Envelope<Vec<VisibleDay>>, Error> {
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let settings = self.context.settings();
        let delta_t = self.context.delta_t();
        let source = self.context.completion_over(provider);
        let horizons = Horizons::of(settings);
        let visible = days
            .value
            .iter()
            .map(|day| {
                let calendar = system_of(day.day.date.calendar)?;
                let midnight = local_midnight(&offset, calendar.fixed_of(&day.day.date)?)?;
                visible_day(
                    &source,
                    *place,
                    horizons,
                    delta_t,
                    midnight.relabel(),
                    profile,
                )
            })
            .collect::<Result<Vec<VisibleDay>, Error>>()?;
        let mut provenance = days.provenance.clone();
        provenance.applied_conventions.push(Convention {
            knob: String::from("visible.horizon"),
            value: format!("{profile}, linear in azimuth"),
            reason: String::from(
                "the terrain's elevation at the body's azimuth is the horizon of the visible rise and set, the refraction carried to it by Bennett's formula; the day's convention keeps its disc point and air, and the days themselves open at the astronomical sunrise; UT1 read as UTC",
            ),
        });
        Ok(Envelope::sealing(visible, provenance))
    }

    /// Each day's sky (`03-design/day-sky.md`), over its window, sealed
    /// under the days' provenance with the window's reading named. The
    /// rises and sets are found under the horizons the day's own are: the
    /// Sun's under `day.sunrise`, the Moon's under `day.moonrise`.
    fn sky_of(
        self,
        days: &Envelope<Vec<Panchanga>>,
        place: &Place,
        offset: UtcOffset,
        step: SkyStep,
    ) -> Result<Envelope<Vec<DaySky>>, Error> {
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let settings = self.context.settings();
        let delta_t = self.context.delta_t();
        let source = self.context.completion_over(provider);
        let horizons = Horizons::of(settings);
        let skies = days
            .value
            .iter()
            .map(|day| {
                let window = if day.day.state == DayState::Normal {
                    day.window
                } else {
                    let calendar = system_of(day.day.date.calendar)?;
                    let midnight = local_midnight(&offset, calendar.fixed_of(&day.day.date)?)?;
                    Interval::new(midnight, JulianDay::try_new(midnight.get() + 1.0)?)?
                };
                day_sky(
                    &source,
                    *place,
                    horizons,
                    delta_t,
                    (window.from.relabel(), window.to.relabel()),
                    step,
                )
            })
            .collect::<Result<Vec<DaySky>, Error>>()?;
        let mut provenance = days.provenance.clone();
        provenance.applied_conventions.push(Convention {
            knob: String::from("sky.window"),
            value: format!("{} minutes", step.minutes()),
            reason: String::from(
                "a day's sky runs over the day's window, or over the civil day on a polar day, whose synthesised window lies at another date; UT1 read as UTC",
            ),
        });
        Ok(Envelope::sealing(skies, provenance))
    }

    /// Each day's lagna table, laid into the day: the signs rising over
    /// its sunrise-to-sunrise arc, each the `whole` span its edges give
    /// and the part `inside` the arc, as a limb's span is (C681). A sign
    /// whose edge the search did not reach in a day (inside a polar
    /// circle) is bounded by the arc there.
    /// The sections a request adds to each day handed back: the lagnas,
    /// the homa ahuti, the markers, the Gowri periods and the times' band
    /// from Delta T.
    fn with_day_sections(
        self,
        days: &mut [Panchanga],
        calendar: Calendar,
        place: &Place,
        offset: UtcOffset,
        request: &AlmanacRequest,
    ) -> Result<(), Error> {
        if request.lagnas {
            self.with_lagnas(days, place, offset)?;
        }
        if request.homa_ahuti {
            self.with_almanac(calendar, offset, |almanac| almanac.homa_ahuti(days, place))?;
        }
        if request.markers {
            days.iter_mut().for_each(Panchanga::mark);
        }
        if request.gowri {
            for day in days.iter_mut() {
                day.divide_gowri()?;
            }
        }
        if request.velas {
            for day in days.iter_mut() {
                day.divide_velas()?;
            }
        }
        if request.uncertainty {
            self.with_almanac(calendar, offset, |almanac| almanac.uncertainty(days))?;
        }
        Ok(())
    }

    fn with_lagnas(
        self,
        days: &mut [Panchanga],
        place: &Place,
        offset: UtcOffset,
    ) -> Result<(), Error> {
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let resolved = self.context.resolved();
        let calendar = system_of(resolved.settings.calendars.civil_calendar)?;
        let model = drik_sun(self.context, provider);
        let founder = Founder::new(
            provider,
            resolved,
            &model,
            calendar,
            &offset,
            self.context.precession()?,
            self.context.delta_t(),
        );
        for day in days.iter_mut() {
            let arc = Interval::new(day.day.sunrise, day.day.next_sunrise)?;
            day.lagnas = founder
                .lagna_table(arc, place)?
                .into_iter()
                .filter_map(|risen| {
                    let whole =
                        Interval::new(risen.rose.unwrap_or(arc.from), risen.sets.unwrap_or(arc.to))
                            .ok()?;
                    Span::new(risen.sign, whole, arc)
                })
                .collect();
        }
        Ok(())
    }

    /// [`AlmanacArea::asked`] without the days, when nothing asked reads
    /// whole days: festivals over festival days, the years and the
    /// eclipses as they are, and no days, stamped as the range's.
    fn beside_no_days(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
        request: &AlmanacRequest,
    ) -> Result<AlmanacAnswer, Error> {
        let days = self.with_almanac(from.calendar, offset, |almanac| {
            almanac.festival_days(from, to, place)
        })?;
        let provenance = days.provenance.clone();
        let festivals = request
            .festivals
            .as_ref()
            .map(|asked| self.reckoning(from, to, place, offset, asked, days))
            .transpose()?;
        let years = request
            .years
            .then(|| self.years(from, to, place, offset))
            .transpose()?;
        let eclipses = request
            .eclipses
            .then(|| self.eclipses(from, to, place, offset))
            .transpose()?;
        Ok(AlmanacAnswer {
            days: Envelope::sealing(Vec::new(), provenance),
            day_hashes: Vec::new(),
            #[cfg(feature = "muhurta")]
            muhurta: None,
            festivals,
            years,
            eclipses,
            nepal_sambat: None,
            sky: None,
            visible: None,
        })
    }

    /// The lunar years a range's days fall in, each with the name the
    /// sixty-year cycle gives it under `calendars.samvatsara` and the
    /// Jovian years that ran in it (`03-design/samvatsara-measured.md`).
    ///
    /// A year runs from the sunrise opening Chaitra Shukla Pratipada to
    /// the next year's, so a day's year is the one holding its sunrise.
    ///
    /// ```no_run
    /// use teistro::{CalendarDate, Context, UtcOffset};
    /// use teistro::catalogue::{Calendar, Samvatsara};
    /// use teistro::quantity::{Altitude, Latitude, Longitude, Place};
    ///
    /// let sdk = Context::builder().profile("nepali-drik").build()?;
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1400.0)?);
    /// let day = CalendarDate::defined(Calendar::Gregorian, 2021, 6, 1);
    /// let years = sdk.almanac().years(&day, &day, &kathmandu, UtcOffset::literal(5, 45, 0))?;
    /// // Ananda began and ended inside VS 2077, so 2078 is Rakshasa.
    /// assert_eq!(years.value[0].samvatsara, Samvatsara::Rakshasa);
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of`], and a place whose sunrise the polar policy
    /// leaves undefined on a pratipada.
    pub fn years(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<Vec<LunarYear>>, Error> {
        let years = self.with_almanac(from.calendar, offset, |almanac| {
            almanac.years(from, to, place)
        })?;
        Ok(Envelope::sealing(years.value, years.provenance))
    }

    /// Every eclipse whose greatest moment falls in a range of civil
    /// days, from the first day's local midnight to the midnight after
    /// the last, each with how `place` sees it (`03-design/eclipses.md`).
    ///
    /// The shadow is `panchanga.eclipse_shadow`'s, and a body is seen
    /// while it stands above `panchanga.eclipse_horizon`'s horizon, the
    /// eye's by default: the upper limb, with refraction. A lunar eclipse comes back
    /// with its contacts and the Moon's altitude at each; a solar one with
    /// the place's own contacts and magnitude. `seen` on each view is
    /// `None` where the place does not see it, which is what a sutak asks,
    /// and each eclipse the place sees carries its `vedha`, the sutak,
    /// under `panchanga.eclipse_vedha` (`muhurta.md` §4.1.1).
    ///
    /// ```no_run
    /// use teistro::{CalendarDate, Context, UtcOffset};
    /// use teistro::catalogue::Calendar;
    /// use teistro::quantity::{Altitude, Latitude, Longitude, Place};
    ///
    /// let sdk = Context::builder().profile("nepali-drik").build()?;
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1400.0)?);
    /// let (from, to) = (
    ///     CalendarDate::defined(Calendar::Gregorian, 2025, 1, 1),
    ///     CalendarDate::defined(Calendar::Gregorian, 2025, 12, 31),
    /// );
    /// let year = sdk.almanac().eclipses(&from, &to, &kathmandu, UtcOffset::literal(5, 45, 0))?;
    /// for lunar in &year.value.lunar {
    ///     if let Some(seen) = lunar.here.seen {
    ///         println!("{:?} seen from {:?} to {:?}", lunar.eclipse.kind, seen.from, seen.to);
    ///     }
    /// }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A context with no ephemeris or a classical one (whose eclipse is
    /// its own method, C188), a calendar the SDK does not ship, a range
    /// the wrong way round, or an instant the ephemeris cannot answer.
    pub fn eclipses(
        self,
        from: &CalendarDate,
        to: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<EclipsesHere>, Error> {
        let provider = self.context.ephemeris().ok_or_else(no_ephemeris)?;
        let calendar = system_of(from.calendar)?;
        let start = local_midnight(&offset, calendar.fixed_of(from)?)?;
        let end = local_midnight(&offset, calendar.fixed_of(to)?.plus_days(1))?;
        let settings = self.context.settings();
        let delta_t = self.context.delta_t();
        let sky = self.context.completion_over(provider);
        let horizon = Horizon::of(settings.panchanga.eclipse_horizon, settings);
        let found = Eclipses::new(&sky, delta_t)
            .with_shadow(ShadowRule::of_setting(settings.panchanga.eclipse_shadow)?)
            .here_between(start.relabel(), end.relabel(), *place, &horizon)?;
        // The sutak is the almanac's, so every build answers it (SR-132).
        let mut found = found;
        let vedha = settings.panchanga.eclipse_vedha;
        self.with_almanac(from.calendar, offset, |almanac| {
            with_vedhas(&mut found, vedha, calendar, &offset, |date| {
                Ok(almanac.day(date, place)?.value)
            })
        })?;
        let mut provenance = self.context.stamped(
            content_hash(&EclipseInput {
                from: from.to_string(),
                to: to.to_string(),
                place: *place,
                utc_offset_seconds: offset.seconds(),
            }),
            sky.apparent_frame(),
            Vec::new(),
        );
        provenance.applied_conventions.push(Convention {
            knob: String::from("eclipse.window"),
            value: format!("JD {} to {}", start.get(), end.get()),
            reason: String::from(
                "an eclipse belongs to the range when its greatest moment falls between the first day's local midnight and the midnight after the last, UT1 read as UTC",
            ),
        });
        Ok(Envelope::sealing(found, provenance))
    }

    /// The time a sankalpa recites at an instant and a place
    /// (`03-design/sankalpa.md`): the year, ayana, ritu and lunar month
    /// as the sunrise of the day holding the instant has them, and the
    /// paksha, tithi, nakshatra, yoga, karana and the Sun's, Moon's and
    /// Jupiter's signs as they stand at the instant itself.
    ///
    /// The day is the one whose sunrise the instant follows, so a rite
    /// before dawn recites the day before's year, month and season. The
    /// ayana is reckoned as `ayana` says, since almanacs differ on it;
    /// the month and the season follow the profile.
    ///
    /// ```no_run
    /// use teistro::{AyanaReckoning, Context, UtcOffset};
    /// use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    ///
    /// let sdk = Context::builder().profile("nepali-drik").build()?;
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1400.0)?);
    /// // 2026-01-15 08:00 Nepal time, 02:15 UTC.
    /// let at = JulianDay::try_new(2_461_055.593_75)?;
    /// let sankalpa = sdk.almanac().sankalpa(at, &kathmandu, UtcOffset::literal(5, 45, 0), AyanaReckoning::Sidereal)?;
    /// println!("{:?} {:?} {:?}", sankalpa.value.year.samvatsara, sankalpa.value.month, sankalpa.value.tithi);
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of`], and an instant outside the window of its
    /// civil day and of the day before (a polar place whose sunrise the
    /// policy leaves undefined).
    pub fn sankalpa(
        self,
        at: JulianDay<Utc>,
        place: &Place,
        offset: UtcOffset,
        ayana: AyanaReckoning,
    ) -> Result<Envelope<Sankalpa>, Error> {
        let found = self.with_almanac(Calendar::Gregorian, offset, |almanac| {
            almanac.sankalpa(at, place, ayana)
        })?;
        Ok(Envelope::sealing(found.value, found.provenance))
    }

    /// The period of impurity after a birth or a death
    /// (`03-design/ashauch.md`): from when, until when, and by which
    /// clause of `table`, counted in the place's sunrise days.
    ///
    /// The event's day is day 1, a night event belongs to the day before
    /// or after by the table's night rule, and `n` days end at the sunrise
    /// beginning day `n + 1`. The full period is the request's number
    /// (ten when left out); nothing asks a caste.
    ///
    /// ```no_run
    /// use teistro::ashauch::{AshauchEvent, AshauchRequest, AshauchTable, Deceased, Nearness, Relation};
    /// use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    /// use teistro::{Context, UtcOffset};
    ///
    /// let sdk = Context::builder().profile("nepali-drik").build()?;
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1337.0)?);
    /// // A grandfather's death at 10:00 Nepal time on 11 January 2026.
    /// let request = AshauchRequest {
    ///     key: "grandfather".to_owned(),
    ///     event: AshauchEvent::Death { at: JulianDay::try_new(2_461_051.677_083)?, cremated_at: None, ahitagni: false, deceased: Deceased::default() },
    ///     relation: Relation::Sapinda,
    ///     heard_at: None,
    ///     abroad: false,
    ///     nearness: Nearness::SameVillage,
    ///     full_days: None,
    ///     during: Vec::new(),
    ///     fire_giver: false,
    /// };
    /// let found = sdk.almanac().ashauch(&AshauchTable::dharmasindhu(), &request, &kathmandu, UtcOffset::literal(5, 45, 0))?;
    /// println!("{:?} to {:?}: {:?}", found.value.day_one, found.value.last_day, found.value.clause);
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of`]; a table or request that cannot be counted;
    /// a relation the table names no row for (`UNSUPPORTED`); a fact of
    /// the deceased a band needs and the request leaves out
    /// (`INVALID_ARG`, named by its field); an instant on a polar day.
    pub fn ashauch(
        self,
        table: &AshauchTable,
        request: &AshauchRequest,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<Ashauch>, Error> {
        let found = self.with_almanac(Calendar::Gregorian, offset, |almanac| {
            almanac.ashauch(table, request, place)
        })?;
        Ok(Envelope::sealing(found.value, found.provenance))
    }

    /// A household's periods at a place (`03-design/ashauch.md` §11):
    /// several events and observers, each observer's overlaps resolved in
    /// the order the news reached them.
    ///
    /// ```no_run
    /// use teistro::ashauch::{AshauchEvent, AshauchTable, Deceased, Household, HouseholdEvent, HouseholdObserver, HouseholdTie, Nearness, Relation};
    /// use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    /// use teistro::{Context, UtcOffset};
    ///
    /// let sdk = Context::builder().profile("nepali-drik").build()?;
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1337.0)?);
    /// let household = Household {
    ///     events: vec![HouseholdEvent {
    ///         key: String::from("grandfather"),
    ///         event: AshauchEvent::Death { at: JulianDay::try_new(2_461_051.677_083)?, cremated_at: None, ahitagni: false, deceased: Deceased::default() },
    ///     }],
    ///     observers: vec![HouseholdObserver {
    ///         key: String::from("son"),
    ///         ties: vec![HouseholdTie { event: String::from("grandfather"), relation: Relation::Child, heard_at: None, abroad: false, nearness: Nearness::SameVillage, full_days: None, fire_giver: true }],
    ///     }],
    /// };
    /// let found = sdk.almanac().household(&AshauchTable::dharmasindhu(), &household, &kathmandu, UtcOffset::literal(5, 45, 0))?;
    /// assert_eq!(found.value.observers.len(), 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::ashauch`] for each tie; a household that does
    /// not hold together (`INVALID_ARG`).
    pub fn household(
        self,
        table: &AshauchTable,
        household: &Household,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<HouseholdAnswer>, Error> {
        let found = self.with_almanac(Calendar::Gregorian, offset, |almanac| {
            almanac.household(table, household, place)
        })?;
        Ok(Envelope::sealing(found.value, found.provenance))
    }

    /// The death-time check at a place (`03-design/death-time.md`): the
    /// panchaka, the nakshatra's feet and the pushkara yogas at a death
    /// and its cremation, and the rites the texts tie to them.
    ///
    /// ```no_run
    /// use teistro::death_time::DeathTimeTable;
    /// use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    /// use teistro::{Context, UtcOffset};
    ///
    /// let sdk = Context::builder().profile("nepali-drik").build()?;
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1337.0)?);
    /// let at = JulianDay::try_new(2_461_051.677_083)?;
    /// let found = sdk.almanac().death_time(&DeathTimeTable::dharmasindhu(), at, None, &kathmandu, UtcOffset::literal(5, 45, 0))?;
    /// println!("{:?} {:?}", found.value.death.nakshatra, found.value.rites);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of`]; an instant the almanac cannot hold.
    pub fn death_time(
        self,
        table: &DeathTimeTable,
        at: JulianDay<Utc>,
        cremated_at: Option<JulianDay<Utc>>,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<DeathTime>, Error> {
        let found = self.with_almanac(Calendar::Gregorian, offset, |almanac| {
            almanac.death_time(table, at, cremated_at, place)
        })?;
        Ok(Envelope::sealing(found.value, found.provenance))
    }

    /// A death's first year at a place (`03-design/shraddha.md` §3.3): the
    /// *Dharmasindhu*'s sixteen shraddhas in its order, each with its own
    /// day, its form and the day it is drawn forward to, the sapindana,
    /// and the first abdika. Its eleventh day is the ashauch's day one plus
    /// ten under the same night rule, and every day kept on a tithi is the
    /// festival evaluator's.
    ///
    /// ```no_run
    /// use teistro::first_year::{FirstYear, Rite};
    /// use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    /// use teistro::{Context, UtcOffset};
    ///
    /// let sdk = Context::builder().profile("nepali-drik").build()?;
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1337.0)?);
    /// // A grandfather's death at 10:00 Nepal time on 11 January 2026, read as Nepal reads it.
    /// let asked = FirstYear::nepal("GRANDFATHER", JulianDay::try_new(2_461_051.677_083)?);
    /// let year = sdk.almanac().first_year(&asked, &kathmandu, UtcOffset::literal(5, 45, 0))?;
    /// for rite in &year.value.rites {
    ///     println!("{} {:?} {:?}", rite.day, rite.rite, rite.form);
    /// }
    /// assert!(year.value.rites.iter().any(|rite| rite.rite == Rite::Sapindana));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of`]; a request with an empty key; a death on a
    /// polar day, or a rite's occurrence no day can be given to
    /// (`OUT_OF_RANGE`).
    pub fn first_year(
        self,
        request: &FirstYear,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<FirstYearSchedule>, Error> {
        let found = self.with_almanac(Calendar::Gregorian, offset, |almanac| {
            almanac.first_year(request, place)
        })?;
        Ok(Envelope::sealing(found.value, found.provenance))
    }

    /// The navatara chakra of a birth star (`03-design/navatara-chakra.md`):
    /// the 27 stars in the order the count from the birth star reaches
    /// them, each with its count, tara, round of nine and the special star
    /// *Muhurta Chintamani* names at that count. It reads no sky, so it
    /// asks nothing of the context.
    ///
    /// ```
    /// use teistro::Context;
    /// use teistro::catalogue::Nakshatra;
    /// use teistro::muhurta::tara::{SpecialStar, Tara};
    ///
    /// let sdk = Context::builder().build()?;
    /// let chakra = sdk.almanac().navatara(Nakshatra::Ashwini);
    /// // Magha is the 10th: the anujanma round's Janma, the karma star.
    /// let magha = chakra.iter().find(|row| row.nakshatra == Nakshatra::Magha);
    /// assert_eq!(magha.map(|row| (row.tara, row.special)), Some((Tara::Janma, Some(SpecialStar::Karma))));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[cfg(feature = "muhurta")]
    #[must_use]
    pub fn navatara(
        self,
        birth: teistro_core::catalogue::Nakshatra,
    ) -> [teistro_muhurta::tara::NavataraRow; 27] {
        teistro_muhurta::tara::navatara(birth)
    }

    /// A building's measure read by remainders under one vastu text
    /// (`03-design/aayadi.md`): each quantity the system reckons, the
    /// vyaya's kind and the owner's tara where it reads them, and each
    /// clause it judges, never one verdict. It reads no sky, so it asks
    /// nothing of the context.
    ///
    /// ```
    /// use teistro::{AayadiRequest, Context};
    /// use teistro::catalogue::{Nakshatra, VastuYoni};
    /// use teistro::muhurta::aayadi::AayadiSystem;
    ///
    /// let sdk = Context::builder().build()?;
    /// let asked = AayadiRequest { system: AayadiSystem::Chintamani, length: 29, breadth: 7, owner: None, measure: None };
    /// let reading = sdk.almanac().aayadi(&asked)?;
    /// assert_eq!((reading.yoni(), reading.nakshatra()), (Some(VastuYoni::Simha), Some(Nakshatra::Rohini)));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`AayadiRequest::answer`](crate::AayadiRequest::answer).
    #[cfg(feature = "muhurta")]
    pub fn aayadi(
        self,
        asked: &crate::AayadiRequest,
    ) -> Result<teistro_muhurta::aayadi::Aayadi, Error> {
        asked.answer()
    }

    /// A publisher's set read from a signed pack, as
    /// [`PublishedSet::from_signed`] reads it: under the almanac, where
    /// every binding finds it, beside the festivals the set corrects
    /// (`03-design/published-overrides.md` §5). The caller fixes the
    /// publisher's key at its own build; the SDK embeds none.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let sdk = Context::builder().build()?;
    /// // A key whose y-coordinate, 2, has no curve point is refused before
    /// // any signature is checked.
    /// let mut key = [0_u8; 32];
    /// key[0] = 2;
    /// let refused = sdk.almanac().published_from_signed(b"{}", &[0; 64], &key, 0).unwrap_err();
    /// assert_eq!(refused.field(), Some("key"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`PublishedSet::from_signed`].
    #[cfg(feature = "signed-packs")]
    pub fn published_from_signed(
        self,
        pack: &[u8],
        signature: &[u8],
        key: &[u8],
        at_least: u32,
    ) -> Result<PublishedSet, Error> {
        PublishedSet::from_signed(pack, signature, key, at_least)
    }

    /// The change pack this context reads its days from, when it holds one
    /// (`03-design/change-packs.md`). A pack changes no value, only how soon
    /// a day is answered, so no answer names it.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let sdk = Context::builder().build()?;
    /// assert_eq!(sdk.almanac().change_pack(), None);
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn change_pack(self) -> Option<ChangePackInfo> {
        self.context.change_pack().map(|pack| ChangePackInfo {
            run: pack.run(),
            sky: pack.sky(),
            hash: pack.hash(),
        })
    }

    /// Writes the change pack of this context's sky over a run: every end of
    /// a tithi, karana, nakshatra, yoga and sign, and every new moon, a day
    /// of the run could read (`03-design/change-packs.md`). Its bytes are
    /// [`ChangePack::to_bytes`], for a publisher to sign.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use teistro::{ChangePack, Context, Ephemeris, Interval};
    ///
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let pack = sdk.almanac().write_change_pack(Interval::literal(2_460_310.5, 2_460_340.5))?;
    /// assert_eq!(ChangePack::from_bytes(&pack.to_bytes())?, pack);
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `CAPABILITY` with no ephemeris; `INVALID_ARG` on `panchanga.centre`
    /// for a topocentric almanac, whose Moon moves with the place; otherwise
    /// the ephemeris's own.
    #[cfg(feature = "change-packs")]
    pub fn write_change_pack(self, run: Interval) -> Result<ChangePack, Error> {
        self.with_utc_almanac(|almanac| almanac.change_pack(run))
    }

    /// Puts a signed change pack under this context's almanac, as
    /// [`ChangePack::from_signed`] reads it, and answers what it holds. The
    /// caller fixes the publisher's key at its own build. A refused pack
    /// leaves the context as it was, and a second one replaces the first.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let sdk = Context::builder().build()?;
    /// // A key whose y-coordinate, 2, has no curve point is refused before
    /// // any signature is checked.
    /// let mut key = [0_u8; 32];
    /// key[0] = 2;
    /// let refused = sdk.almanac().load_change_pack(b"", &[0; 64], &key).unwrap_err();
    /// assert_eq!(refused.field(), Some("key"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`ChangePack::from_signed`]; `INVALID_ARG` on `sky` for a pack of
    /// another sky than this context's; `CAPABILITY` with no ephemeris.
    #[cfg(all(feature = "change-packs", feature = "signed-packs"))]
    pub fn load_change_pack(
        self,
        pack: &[u8],
        signature: &[u8],
        key: &[u8],
    ) -> Result<ChangePackInfo, Error> {
        let pack = std::sync::Arc::new(ChangePack::from_signed(pack, signature, key)?);
        self.context.install_change_pack(pack)?;
        self.change_pack()
            .ok_or_else(|| Error::internal("a change pack installed and not held"))
    }

    /// The sunrise pack this context reads its places' sunrises from, when
    /// it holds one (`03-design/sunrise-packs.md`). As a change pack, it
    /// changes no value and no answer names it.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let sdk = Context::builder().build()?;
    /// assert_eq!(sdk.almanac().sunrise_pack(), None);
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn sunrise_pack(self) -> Option<SunrisePackInfo> {
        self.context.sunrise_pack().map(|pack| {
            let (first, last) = pack.run();
            // The days of a pack are far below 2^53.
            #[allow(clippy::cast_precision_loss, reason = "a day number")]
            let midnight = |day: FixedDay| day.get() as f64 + FixedDay::JD_EPOCH;
            SunrisePackInfo {
                run: Interval::literal(midnight(first), midnight(last.plus_days(1))),
                places: pack.places(),
                sky: pack.sky(),
                hash: pack.hash(),
            }
        })
    }

    /// Writes the pack of some places' sunrises and sunsets for the days
    /// from one date to another, both included, under this context's sky,
    /// sunrise convention and horizon (`03-design/sunrise-packs.md`). Two
    /// days more are held at each end, since a day reads its neighbours'
    /// sunrises. Its bytes are [`SunrisePack::to_bytes`], for a publisher to
    /// sign.
    ///
    /// A day reads the pack for a place of exactly these coordinates, the
    /// altitude included, and computes any other's.
    ///
    /// ```
    /// # #[cfg(feature = "builtin-ephemeris")] {
    /// use teistro::catalogue::Calendar;
    /// use teistro::quantity::{Altitude, Latitude, Longitude, Place};
    /// use teistro::{CalendarDate, Context, Ephemeris, SunrisePack};
    ///
    /// let kathmandu = Place::new(Latitude::try_new(27.7172)?, Longitude::try_new(85.324)?, Altitude::try_new(1300.0)?);
    /// let day = |day| CalendarDate::defined(Calendar::Gregorian, 2026, 1, day);
    /// let sdk = Context::builder().ephemeris([Ephemeris::Builtin]).build()?;
    /// let pack = sdk.almanac().write_sunrise_pack(&[kathmandu], &day(1), &day(9))?;
    /// assert_eq!(SunrisePack::from_bytes(&pack.to_bytes())?, pack);
    /// # }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `CAPABILITY` with no ephemeris; a calendar the SDK does not ship, or a
    /// date it does not hold; otherwise as [`SunrisePack::found`].
    #[cfg(feature = "sunrise-packs")]
    pub fn write_sunrise_pack(
        self,
        places: &[Place],
        from: &CalendarDate,
        to: &CalendarDate,
    ) -> Result<SunrisePack, Error> {
        const NEIGHBOURS: i64 = 2;
        let first = system_of(from.calendar)?.fixed_of(from)?;
        let last = system_of(to.calendar)?.fixed_of(to)?;
        self.with_utc_almanac(|almanac| {
            almanac.sunrise_pack(
                places,
                first.plus_days(-NEIGHBOURS),
                last.plus_days(NEIGHBOURS),
            )
        })
    }

    /// Puts a signed sunrise pack under this context, as
    /// [`SunrisePack::from_signed`] reads it, and answers what it holds: the
    /// same terms as [`AlmanacArea::load_change_pack`], beside it.
    ///
    /// ```
    /// use teistro::Context;
    ///
    /// let sdk = Context::builder().build()?;
    /// // A key whose y-coordinate, 2, has no curve point is refused before
    /// // any signature is checked.
    /// let mut key = [0_u8; 32];
    /// key[0] = 2;
    /// let refused = sdk.almanac().load_sunrise_pack(b"", &[0; 64], &key).unwrap_err();
    /// assert_eq!(refused.field(), Some("key"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`SunrisePack::from_signed`]; `INVALID_ARG` on `sky` for a pack of
    /// another sky or horizon than this context's; `CAPABILITY` with no
    /// ephemeris.
    #[cfg(all(feature = "sunrise-packs", feature = "signed-packs"))]
    pub fn load_sunrise_pack(
        self,
        pack: &[u8],
        signature: &[u8],
        key: &[u8],
    ) -> Result<SunrisePackInfo, Error> {
        let pack = std::sync::Arc::new(SunrisePack::from_signed(pack, signature, key)?);
        self.context.install_sunrise_pack(pack)?;
        self.sunrise_pack()
            .ok_or_else(|| Error::internal("a sunrise pack installed and not held"))
    }

    /// One day: the run of one, unwrapped.
    ///
    /// # Errors
    ///
    /// As [`AlmanacArea::of`].
    pub fn day(
        self,
        date: &CalendarDate,
        place: &Place,
        offset: UtcOffset,
    ) -> Result<Envelope<Panchanga>, Error> {
        let Envelope { value, provenance } = self.unsealed(date, date, place, offset)?;
        let Some(one) = value.into_iter().next() else {
            return Err(Error::internal(
                "a range of one day answered no panchanga, which cannot happen",
            ));
        };
        // Sealed over the day, as `chart().found` is and for the same
        // reason: the hash belongs to the value this envelope holds, and a
        // day is not a range of one — which is never hashed at all.
        Ok(Envelope::sealing(one, provenance))
    }
}

/// What an almanac is asked beside its days
/// ([`AlmanacArea::asked`]): each is optional, and asking for none is
/// [`AlmanacArea::of_each`].
///
/// ```
/// use teistro::{AlmanacRequest, FestivalPack, FestivalRequest, MuhurtaRequest};
/// use teistro::muhurta::ActivityRules;
///
/// let asked = AlmanacRequest::new()
///     .with_muhurta(MuhurtaRequest::new(ActivityRules::raman_marriage()))
///     .with_festivals(FestivalRequest::from(FestivalPack::Dharmasindhu));
/// assert!(asked.muhurta().is_some() && asked.festivals().is_some());
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each bool is a section asked beside the days, independent of the others and named by its own `with_` method"
)]
pub struct AlmanacRequest {
    #[cfg(feature = "muhurta")]
    muhurta: Option<MuhurtaRequest>,
    festivals: Option<FestivalRequest>,
    years: bool,
    eclipses: bool,
    nepal_sambat: bool,
    lagnas: bool,
    homa_ahuti: bool,
    markers: bool,
    gowri: bool,
    velas: bool,
    uncertainty: bool,
    sky: Option<SkyStep>,
    visible: Option<HorizonProfile>,
    days: Days,
}

/// Whether an answer hands out the days ([`AlmanacRequest::without_days`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Days {
    #[default]
    Handed,
    Omitted,
}

impl AlmanacRequest {
    /// Nothing beside the days.
    #[must_use]
    pub fn new() -> AlmanacRequest {
        AlmanacRequest::default()
    }

    /// With a muhurta search over the days.
    #[cfg(feature = "muhurta")]
    #[must_use]
    pub fn with_muhurta(mut self, request: MuhurtaRequest) -> AlmanacRequest {
        self.muhurta = Some(request);
        self
    }

    /// With the days festival rules fall on.
    #[must_use]
    pub fn with_festivals(mut self, request: FestivalRequest) -> AlmanacRequest {
        self.festivals = Some(request);
        self
    }

    /// With the lunar years the days fall in ([`AlmanacArea::years`]).
    #[must_use]
    pub fn with_years(mut self) -> AlmanacRequest {
        self.years = true;
        self
    }

    /// With the eclipses of the days and the place's view of each
    /// ([`AlmanacArea::eclipses`]).
    #[must_use]
    pub fn with_eclipses(mut self) -> AlmanacRequest {
        self.eclipses = true;
        self
    }

    /// With each day's Nepal Sambat date, which its lunar month and its
    /// sunrise settle ([`Panchanga::nepal_sambat`],
    /// `03-design/calendar-indian-lunisolar.md` §11).
    #[must_use]
    pub fn with_nepal_sambat(mut self) -> AlmanacRequest {
        self.nepal_sambat = true;
        self
    }

    /// With each day's lagna table ([`Panchanga::lagnas`]): every sign
    /// rising from sunrise to the next sunrise, from the ascendant
    /// `panchanga.lagna_table` names (`03-design/amrit-kalam-and-lagnas.md`
    /// §2). A table costs some four hundred ascendants a day, so only a
    /// request that asks pays for it; a day without days handed out has
    /// no table to carry.
    ///
    /// ```
    /// use teistro::AlmanacRequest;
    ///
    /// assert!(AlmanacRequest::new().with_lagnas().lagnas());
    /// ```
    #[must_use]
    pub fn with_lagnas(mut self) -> AlmanacRequest {
        self.lagnas = true;
        self
    }

    /// With each day's homa ahuti ([`Panchanga::homa_ahuti`]): the graha
    /// whose mouth an oblation falls in, by the Moon's nakshatra counted
    /// from the Sun's in threes (Muhurta Chintamani, Nakshatra-prakarana
    /// v. 35; crux C751). The Sun's stars cost a search a day does not
    /// otherwise make, so only a request that asks pays for it.
    ///
    /// ```
    /// use teistro::AlmanacRequest;
    ///
    /// assert!(AlmanacRequest::new().with_homa_ahuti().homa_ahuti());
    /// ```
    #[must_use]
    pub fn with_homa_ahuti(mut self) -> AlmanacRequest {
        self.homa_ahuti = true;
        self
    }

    /// With each day's markers from the Moon alone ([`Panchanga::markers`],
    /// `03-design/day-markers.md` §3): ganda mula, gandanta and vinchudo.
    /// Read from spans the day already holds, and asked so that a day's
    /// answer grows only for a caller who wants them.
    ///
    /// ```
    /// use teistro::AlmanacRequest;
    ///
    /// assert!(AlmanacRequest::new().with_markers().markers());
    /// assert!(!AlmanacRequest::new().markers());
    /// ```
    #[must_use]
    pub fn with_markers(mut self) -> AlmanacRequest {
        self.markers = true;
        self
    }

    /// With each day's Gowri panchangam ([`Panchanga::gowri`],
    /// `03-design/gowri-panchangam.md`): eight Gowri of the daylight and
    /// eight of the night, a printed reading (crux C1052). Asked so that a
    /// day's answer grows only for a caller who wants it.
    ///
    /// ```
    /// use teistro::AlmanacRequest;
    ///
    /// assert!(AlmanacRequest::new().with_gowri().gowri());
    /// assert!(!AlmanacRequest::new().gowri());
    /// ```
    #[must_use]
    pub fn with_gowri(mut self) -> AlmanacRequest {
        self.gowri = true;
        self
    }

    /// With each day's vara vela, kaala vela and kaala ratri
    /// ([`Panchanga::velas`], #533, crux C2448): the stretches an almanac
    /// marks beside the choghadiya, in which nothing auspicious is begun.
    /// Asked so that a day's answer grows only for a caller who wants it.
    ///
    /// ```
    /// use teistro::AlmanacRequest;
    ///
    /// assert!(AlmanacRequest::new().with_velas().velas());
    /// assert!(!AlmanacRequest::new().velas());
    /// ```
    #[must_use]
    pub fn with_velas(mut self) -> AlmanacRequest {
        self.velas = true;
        self
    }

    /// With each day's times' ± band from Delta T
    /// ([`Panchanga::uncertainty`](teistro_panchanga::Panchanga::uncertainty),
    /// SR-104): the Delta T the day was reckoned under, where its
    /// uncertainty comes from, and the one-sigma band the limbs' ends
    /// (all of it) and the sunrise and moonrise (a 365th and a 26th part)
    /// take on. Asked so that a day's answer grows only for a caller who
    /// wants it.
    ///
    /// ```
    /// use teistro::AlmanacRequest;
    ///
    /// assert!(AlmanacRequest::new().with_uncertainty().uncertainty());
    /// assert!(!AlmanacRequest::new().uncertainty());
    /// ```
    #[must_use]
    pub fn with_uncertainty(mut self) -> AlmanacRequest {
        self.uncertainty = true;
        self
    }

    /// With each day's sky ([`AlmanacAnswer::sky`],
    /// `03-design/day-sky.md`): the paths of the Sun and the Moon over the
    /// day's window at `step`, their rises, transits and sets as exact
    /// points on them with their altitudes, and on every point of the
    /// Moon's path her lit shape as the place sees it. A polar day says
    /// `ALWAYS_ABOVE` or `ALWAYS_BELOW`. Only a request that asks pays for
    /// it, and the days themselves are unchanged by it. Without days
    /// handed out the days are still founded, and the sky answered.
    ///
    /// ```
    /// use teistro::AlmanacRequest;
    /// use teistro::day_sky::SkyStep;
    ///
    /// assert_eq!(AlmanacRequest::new().sky(), None);
    /// let asked = AlmanacRequest::new().with_sky(SkyStep::of_minutes(30)?);
    /// assert_eq!(asked.sky(), Some(SkyStep::of_minutes(30)?));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn with_sky(mut self, step: SkyStep) -> AlmanacRequest {
        self.sky = Some(step);
        self
    }

    /// With each day's sunrise, sunset, moonrise and moonset **behind the
    /// terrain** of `profile` ([`AlmanacAnswer::visible`],
    /// `03-design/terrain-horizon.md`): the first instant the limb clears
    /// the skyline at the body's azimuth and the first after it that it
    /// sinks behind it, beside the level horizon's rise and set. The days
    /// themselves are unchanged by it: a panchanga day still opens at the
    /// astronomical sunrise.
    ///
    /// ```
    /// use teistro::AlmanacRequest;
    /// use teistro::terrain::{HorizonProfile, HorizonSample};
    ///
    /// assert!(AlmanacRequest::new().visible().is_none());
    /// let hills = HorizonProfile::try_new(vec![HorizonSample { azimuth_deg: 90.0, elevation_deg: 2.0 }])?;
    /// let asked = AlmanacRequest::new().with_visible(hills.clone());
    /// assert_eq!(asked.visible(), Some(&hills));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn with_visible(mut self, profile: HorizonProfile) -> AlmanacRequest {
        self.visible = Some(profile);
        self
    }

    /// **Without the days**: what is asked beside them, and the days
    /// themselves left out of the answer, which holds none. Festivals
    /// alone are then founded as only what their rules read
    /// ([`AlmanacArea::festivals`]), which is what a festival list costs
    /// across the boundary; a muhurta search or the Nepal Sambat dates
    /// still read whole days, founded and not handed out.
    #[must_use]
    pub fn without_days(mut self) -> AlmanacRequest {
        self.days = Days::Omitted;
        self
    }

    /// Whether the days are left out of the answer.
    #[must_use]
    pub fn days_omitted(&self) -> bool {
        self.days == Days::Omitted
    }

    /// The muhurta search asked, if any.
    #[cfg(feature = "muhurta")]
    #[must_use]
    pub fn muhurta(&self) -> Option<&MuhurtaRequest> {
        self.muhurta.as_ref()
    }

    /// The festival rules asked, if any.
    #[must_use]
    pub fn festivals(&self) -> Option<&FestivalRequest> {
        self.festivals.as_ref()
    }

    /// Whether nothing but the days was asked for.
    pub(crate) fn is_days_alone(&self) -> bool {
        #[cfg(feature = "muhurta")]
        let searched = self.muhurta.is_some();
        #[cfg(not(feature = "muhurta"))]
        let searched = false;
        !searched
            && self.festivals.is_none()
            && !self.years
            && !self.eclipses
            && !self.lagnas
            && self.sky.is_none()
            && self.visible.is_none()
            && self.days == Days::Handed
    }

    /// Whether the lunar years were asked.
    #[must_use]
    pub fn years(&self) -> bool {
        self.years
    }

    /// Whether the eclipses were asked.
    #[must_use]
    pub fn eclipses(&self) -> bool {
        self.eclipses
    }

    /// Whether the days' Nepal Sambat dates were asked.
    #[must_use]
    pub fn nepal_sambat(&self) -> bool {
        self.nepal_sambat
    }

    /// Whether the days' lagna tables were asked.
    #[must_use]
    pub fn lagnas(&self) -> bool {
        self.lagnas
    }

    /// Whether the days' homa ahuti was asked.
    #[must_use]
    pub fn homa_ahuti(&self) -> bool {
        self.homa_ahuti
    }

    /// Whether the days' markers were asked.
    #[must_use]
    pub fn markers(&self) -> bool {
        self.markers
    }

    /// Whether the days' Gowri panchangam was asked.
    #[must_use]
    pub fn gowri(&self) -> bool {
        self.gowri
    }

    /// Whether the days' vara vela, kaala vela and kaala ratri were asked.
    #[must_use]
    pub fn velas(&self) -> bool {
        self.velas
    }

    /// Whether the days' ± band from Delta T was asked.
    #[must_use]
    pub fn uncertainty(&self) -> bool {
        self.uncertainty
    }

    /// The step of the days' sky, when it was asked.
    #[must_use]
    pub fn sky(&self) -> Option<SkyStep> {
        self.sky
    }

    /// The terrain the days' visible rises and sets are asked behind, when
    /// they were asked.
    #[must_use]
    pub fn visible(&self) -> Option<&HorizonProfile> {
        self.visible.as_ref()
    }
}

/// The days of a range and what was asked beside them: what
/// [`AlmanacArea::asked`] gives.
#[derive(Clone, Debug, PartialEq)]
pub struct AlmanacAnswer {
    /// Every day of the range, sealed as [`AlmanacArea::of_each`] seals it.
    pub days: Envelope<Vec<Panchanga>>,
    /// Each day's own content hash, in the range's order.
    pub day_hashes: Vec<Hash>,
    /// The muhurta search's answer, when one was asked.
    #[cfg(feature = "muhurta")]
    pub muhurta: Option<Envelope<Answer>>,
    /// The observances, when festivals were asked.
    pub festivals: Option<Envelope<Observances>>,
    /// The lunar years the days fall in, when they were asked.
    pub years: Option<Envelope<Vec<LunarYear>>>,
    /// The eclipses of the days with the place's view of each, when they
    /// were asked.
    pub eclipses: Option<Envelope<EclipsesHere>>,
    /// Each day's Nepal Sambat date, in the days' order, when they were
    /// asked: read off the days themselves, so sealed under their
    /// provenance.
    pub nepal_sambat: Option<Envelope<Vec<NepalSambatDate>>>,
    /// Each day's sky, in the days' order, when it was asked: under the
    /// days' provenance, with the window's reading named.
    pub sky: Option<Envelope<Vec<DaySky>>>,
    /// Each day's rises and sets behind the terrain, in the days' order,
    /// when a profile was asked: under the days' provenance, with the
    /// profile's reading named.
    pub visible: Option<Envelope<Vec<VisibleDay>>>,
}

/// What was asked beside a range's days, each section written as a
/// binding holds it: its catalogue members in full and its envelope
/// sealed over that value, so its content hash is the hash of what a
/// binding reads (`03-design/muhurta-at-the-boundary.md` §4). What
/// [`AlmanacAnswer::sections`] gives; a section not asked is `None`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct AlmanacSections {
    /// The muhurta search's answer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub muhurta: Option<Envelope<serde_json::Value>>,
    /// The observances.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub festivals: Option<Envelope<serde_json::Value>>,
    /// The lunar years.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub years: Option<Envelope<serde_json::Value>>,
    /// The eclipses and the place's view of each.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eclipses: Option<Envelope<serde_json::Value>>,
    /// Each day's Nepal Sambat date.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nepal_sambat: Option<Envelope<serde_json::Value>>,
    /// Each day's sky.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sky: Option<Envelope<serde_json::Value>>,
    /// Each day's rises and sets behind the terrain.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visible: Option<Envelope<serde_json::Value>>,
}

impl AlmanacAnswer {
    /// The sections answered beside the days, each written in full and
    /// sealed over what is written: the one writer the C boundary's
    /// blob and the agent server's `almanac.days` share.
    ///
    /// # Errors
    ///
    /// `INTERNAL` if a section does not serialise, which a value the
    /// façade built cannot do.
    pub fn sections(&self) -> Result<AlmanacSections, Error> {
        Ok(AlmanacSections {
            #[cfg(feature = "muhurta")]
            muhurta: sealed(self.muhurta.as_ref(), teistro_muhurta::spelling::in_full)?,
            #[cfg(not(feature = "muhurta"))]
            muhurta: None,
            festivals: sealed(self.festivals.as_ref(), Observances::in_full)?,
            years: sealed(self.years.as_ref(), |years| LunarYear::in_full(years))?,
            eclipses: sealed(self.eclipses.as_ref(), EclipsesHere::in_full)?,
            nepal_sambat: sealed(self.nepal_sambat.as_ref(), |dates| {
                NepalSambatDate::in_full(dates)
            })?,
            sky: sealed(self.sky.as_ref(), |skies| {
                serde_json::to_value(skies).map_err(|error| {
                    Error::internal(format!("a day's sky did not serialise: {error}"))
                })
            })?,
            visible: sealed(self.visible.as_ref(), |days| {
                serde_json::to_value(days).map_err(|error| {
                    Error::internal(format!("a day's visible rises did not serialise: {error}"))
                })
            })?,
        })
    }
}

/// A section written by `in_full` and sealed over what it wrote, or
/// `None` when it was not asked.
fn sealed<T>(
    answer: Option<&Envelope<T>>,
    in_full: impl FnOnce(&T) -> Result<serde_json::Value, Error>,
) -> Result<Option<Envelope<serde_json::Value>>, Error> {
    answer
        .map(|answer| {
            Ok(Envelope::sealing(
                in_full(&answer.value)?,
                answer.provenance.clone(),
            ))
        })
        .transpose()
}

/// A festival reckoning's answer beside the range's days: what
/// [`AlmanacArea::festivals_with_days`] gives.
#[derive(Clone, Debug, PartialEq)]
pub struct FestivalDays {
    /// Every day of the range, sealed as [`AlmanacArea::of_each`] seals it.
    pub days: Envelope<Vec<Panchanga>>,
    /// Each day's own content hash, in the range's order.
    pub day_hashes: Vec<Hash>,
    /// The observances.
    pub answer: Envelope<Observances>,
}

#[cfg(feature = "muhurta")]
/// A muhurta search's answer beside the days it searched: what
/// [`AlmanacArea::muhurta_with_days`] gives.
#[derive(Clone, Debug, PartialEq)]
pub struct MuhurtaDays {
    /// Every day of the range, sealed as [`AlmanacArea::of_each`] seals it.
    pub days: Envelope<Vec<Panchanga>>,
    /// Each day's own content hash, in the range's order.
    pub day_hashes: Vec<Hash>,
    /// The search's answer.
    pub answer: Envelope<Answer>,
}

/// What a muhurta answer is a function of, beside the settings: its hash
/// is the answer's input hash.
#[cfg(feature = "muhurta")]
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
struct MuhurtaInput<'r> {
    from: String,
    to: String,
    place: Place,
    utc_offset_seconds: i32,
    request: &'r MuhurtaRequest,
}

/// What an eclipse answer is a function of, beside the settings.
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
struct EclipseInput {
    from: String,
    to: String,
    place: Place,
    utc_offset_seconds: i32,
}

/// What a festival answer is a function of, beside the settings.
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
struct FestivalInput<'r> {
    from: String,
    to: String,
    place: Place,
    utc_offset_seconds: i32,
    request: &'r FestivalRequest,
}

/// Keeps what falls inside the range asked, `first` to `last`, and the
/// unjudged occurrences whose tithi overlaps its days, `start` to `end`.
fn trim(
    found: &mut Observances,
    calendar: &dyn CalendarSystem,
    (first, last): (FixedDay, FixedDay),
    (start, end): (Option<f64>, Option<f64>),
) {
    let inside = |date: &CalendarDate| {
        calendar
            .fixed_of(date)
            .is_ok_and(|day| first.days_until(day) >= 0 && day.days_until(last) >= 0)
    };
    found
        .observances
        .retain(|observance| inside(&observance.day));
    found.ekadashis.retain(|fast| inside(&fast.day));
    found.dated.retain(|kept| inside(&kept.day));
    found
        .anniversaries
        .retain(|kept| inside(&kept.observance.day));
    found.unjudged.retain(|unjudged| {
        start.is_some_and(|start| unjudged.tithi.to.get() > start)
            && end.is_some_and(|end| unjudged.tithi.from.get() < end)
    });
}

/// The days a festival range founds before its first day and after its
/// last, as `(back, ahead)`: two each side, which the rules' own pairs
/// need, and as many again as a rule counts from another's day — before,
/// so a day counted into the range finds the observance it counts from;
/// after, so an observance in the range always reaches its count rather
/// than leaving the counted one unjudged. A rule kept in a doubled month's
/// adhika alone reads the lunation beside its own (C606): the one before,
/// under amanta, which ends at most a lunar month and a day before the
/// occurrence's day, or, for a purnimanta dark fortnight, the one after.
/// Only a request with such a rule pays for the month.
pub(crate) fn widening(request: &FestivalRequest) -> (i64, i64) {
    const LUNATION: i64 = 31;
    let widen = 2 + i64::from(request.reach());
    let firsts = || {
        request
            .rules()
            .iter()
            .filter(|rule| rule.in_adhika == InAdhika::First)
    };
    let back = widen
        + if firsts().next().is_some() || !request.anniversaries().is_empty() {
            LUNATION
        } else {
            0
        };
    let ahead = widen
        + if firsts().any(|rule| rule.convention == LunarMonth::Purnimanta) {
            LUNATION
        } else {
            0
        };
    (back, ahead)
}

/// The convention naming the days a range was widened to.
fn widened_days(before: &CalendarDate, after: &CalendarDate) -> Convention {
    Convention {
        knob: String::from("festival.days"),
        value: format!("{before}..{after}"),
        reason: String::from(
            "a tithi beginning the day before the range can fall in it, and an 11th beginning then is pierced or not at an arunodaya in the night before; one at its end is judged against the day after, or two when it holds two sunrises; a rule counted from another's day reaches as many days as it counts; and the days reach into the lunation beside the range's first or last when it is an adhika month, which says whether the year doubled an observance's month (SR-93)",
        ),
    }
}

/// Takes out the printed conventions a founded day's provenance names: the
/// observances read none of them.
fn without_printed(provenance: &mut Provenance) {
    provenance.applied_conventions.retain(|applied| {
        !PRINTED_CONVENTIONS
            .iter()
            .any(|printed| printed.knob == applied.knob)
    });
}

/// Names the event anniversary's reading when one was asked: no text rules
/// on it (`03-design/anniversary-span.md` §2.3, C911).
fn event_convention(provenance: &mut Provenance, asked: &[Anniversary]) {
    if asked.iter().any(|a| a.kind == AnniversaryKind::Event) {
        provenance.applied_conventions.push(Convention {
            knob: String::from("anniversary.event"),
            value: String::from("SUNRISE_BY_SHARE"),
            reason: String::from(
                "no text rules on a family's own event: it is read as a janma tithi is, in the ordinary month, at the window stated (sunrise by default), by Dharmasindhu p. 266's shares",
            ),
        });
    }
    if asked.iter().any(|a| a.kind == AnniversaryKind::Vrata) {
        provenance.applied_conventions.push(Convention {
            knob: String::from("anniversary.vrata"),
            value: String::from("SUNRISE"),
            reason: String::from(
                "no text in hand rules on a family's own vow: it is kept by the tithi at sunrise, the earlier when both sunrises hold it, in the ordinary month, as a janma tithi is",
            ),
        });
    }
}

/// Names a request's move of the tabular Hijri calendar, when it moves
/// it (`03-design/published-overrides.md` §7).
fn hijri_convention(provenance: &mut Provenance, offset: HijriOffset) {
    if !offset.is_none() {
        provenance.applied_conventions.push(Convention {
            knob: String::from("festivals.hijriOffset"),
            value: offset.to_string(),
            reason: String::from(
                "the request moved the tabular Hijri calendar toward a sighting: each day of a rule kept on a Hijri date is read as the table reads the day that many days on; a published set's day still lays over it",
            ),
        });
    }
}

/// Names the crescent test the sighted Hijri months were reckoned by,
/// when a rule read them (`03-design/hijri-sighted.md` §4).
fn sighted_convention(provenance: &mut Provenance, sighting: Sighting, unreckoned: Option<&str>) {
    let reason = match unreckoned {
        None => String::from(
            "a rule on HIJRI_SIGHTED reads months begun the day after the evening the crescent is seen at the request's place, judged at the sunset plus four ninths of the lag; a month whose 29th sees none completes thirty days",
        ),
        Some(why) => format!(
            "the sighted months were not reckoned at the request's place, so its rules on HIJRI_SIGHTED give no day and every other rule is answered: {why}"
        ),
    };
    provenance.applied_conventions.push(Convention {
        knob: String::from("calendars.hijri_criterion"),
        value: sighting.describe(),
        reason,
    });
}

/// The noon of a day, in UTC: where a day's clock is read, away from any
/// midnight change (`03-design/time-and-timezone.md` §3.4).
pub(crate) fn noon_of(day: FixedDay) -> Result<JulianDay<Utc>, Error> {
    Ok(JulianDay::try_new(day.jd_at_midnight()?.get() + 0.5)?)
}

/// The first and last days an almanac answers at a place
/// ([`Almanac::answered`]).
pub(crate) type Answered = (Option<FixedDay>, Option<FixedDay>);

/// A run of days cut to those answered, or `None` when none is.
pub(crate) fn answered_run(
    (first, last): Answered,
    from: FixedDay,
    to: FixedDay,
) -> Option<(FixedDay, FixedDay)> {
    let from = first.map_or(from, |first| from.max(first));
    let to = last.map_or(to, |last| to.min(last));
    (from <= to).then_some((from, to))
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests fail by panicking")]

    use teistro_astro::terrain::HorizonSample;

    use super::*;

    /// A request asks for days alone until any other section is asked for,
    /// and each section reads back as it was asked.
    #[test]
    fn a_request_is_days_alone_until_a_section_is_asked() {
        let plain = AlmanacRequest::new();
        assert!(plain.is_days_alone());
        assert!(!plain.days_omitted() && plain.festivals().is_none());
        let step = SkyStep::of_minutes(30).unwrap();
        let hills = HorizonProfile::try_new(vec![HorizonSample {
            azimuth_deg: 90.0,
            elevation_deg: 2.0,
        }])
        .unwrap();
        let sections = [
            AlmanacRequest::new().with_festivals(FestivalRequest::new(Vec::new())),
            AlmanacRequest::new().with_years(),
            AlmanacRequest::new().with_eclipses(),
            AlmanacRequest::new().with_lagnas(),
            AlmanacRequest::new().with_sky(step),
            AlmanacRequest::new().with_visible(hills.clone()),
            AlmanacRequest::new().without_days(),
        ];
        for asked in &sections {
            assert!(!asked.is_days_alone(), "{asked:?}");
        }
        let [festivals, years, eclipses, lagnas, sky, visible, omitted] = sections;
        assert!(festivals.festivals().is_some());
        assert!(years.years() && eclipses.eclipses() && lagnas.lagnas());
        assert_eq!((sky.sky(), visible.visible()), (Some(step), Some(&hills)));
        assert!(omitted.days_omitted());
        // The flags that change what a day carries, not whether days alone
        // are asked.
        let flags = AlmanacRequest::new()
            .with_nepal_sambat()
            .with_homa_ahuti()
            .with_markers()
            .with_gowri()
            .with_uncertainty();
        assert!(flags.nepal_sambat() && flags.homa_ahuti() && flags.markers());
        assert!(flags.gowri() && flags.uncertainty());
    }
}
