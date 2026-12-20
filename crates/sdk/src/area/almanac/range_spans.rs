//! The spans of a range of days, by kind, as a request (#555): a month
//! view's bands (panchaka, bhadra, kharmas, malmas, the rikta tithis) in
//! one call, each joined across midnight and clipped to the range.

use serde::{Deserialize, Serialize};
use teistro_calendar::CalendarDate;
use teistro_core::catalogue::Calendar;
use teistro_core::envelope::Envelope;
use teistro_core::error::Error;
use teistro_core::quantity::Place;
use teistro_core::time::UtcOffset;
use teistro_panchanga::almanac::{RangeSpan, RangeSpanKind};
use teistro_time::ZoneSpec;

use super::AlmanacArea;
use crate::DayClock;
use crate::asked::{DayAsked, place_of};

/// The field a range-spans request's refusals are named under.
const RANGE_SPANS: &str = "rangeSpans";

/// The spans of some kinds over a range of dates, asked.
///
/// ```
/// use teistro::{RangeSpanKind, RangeSpansRequest};
///
/// let asked = RangeSpansRequest::from_json(
///     r#"{"first": {"year": 2026, "month": 12, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
///         "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
///         "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}, "kinds": ["PANCHAKA", "BHADRA"]}"#,
/// )?;
/// assert_eq!(asked.kinds, [RangeSpanKind::Panchaka, RangeSpanKind::Bhadra]);
/// let none = RangeSpansRequest::from_json(
///     r#"{"first": {"year": 2026, "month": 12, "day": 1}, "latitudeDeg": 27.7, "longitudeDeg": 85.3,
///         "utcOffsetSeconds": 20700, "kinds": []}"#,
/// )
/// .unwrap_err();
/// assert_eq!(none.field(), Some("rangeSpans.kinds"));
/// # Ok::<(), teistro::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct RangeSpansRequest {
    /// The range's first date.
    pub first: CalendarDate,
    /// Its last date, the first again for one; at most
    /// [`MOST_DAYS`](teistro_panchanga::almanac::MOST_DAYS) dates in all.
    pub last: CalendarDate,
    /// The place the days are reckoned at.
    pub place: Place,
    /// The clock whose days the range names.
    pub clock: DayClock,
    /// The kinds answered, in this order; at least one.
    pub kinds: Vec<RangeSpanKind>,
}

/// The request as a binding writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "RangeSpansRequest"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct RangeSpansAsked {
    first: DayAsked,
    /// The last date; the first when left out. At most 366 dates in all.
    #[serde(default)]
    last: Option<DayAsked>,
    /// The calendar the dates are written in; Gregorian when left out.
    #[serde(default)]
    calendar: Option<Calendar>,
    latitude_deg: f64,
    longitude_deg: f64,
    #[serde(default)]
    altitude_m: f64,
    /// The clock's offset; or `zone`, not both.
    #[serde(default)]
    utc_offset_seconds: Option<i32>,
    /// The zone, each date on its own offset; or `utcOffsetSeconds`, not
    /// both.
    #[serde(default)]
    zone: Option<ZoneSpec>,
    /// The kinds of span to answer, in the order answered: `PANCHAKA`,
    /// `BHADRA`, `KHARMAS`, `MALMAS`, `RIKTA`. At least one; a kind named
    /// twice is answered once.
    kinds: Vec<RangeSpanKind>,
}

impl RangeSpansRequest {
    /// The record a binding sends, as JSON: `first` and optional `last` as
    /// `{year, month, day}` in `calendar` (Gregorian when left out);
    /// `latitudeDeg`, `longitudeDeg` and `altitudeM`; `utcOffsetSeconds` or
    /// `zone`; and `kinds`.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read, a kind it does not know, a place or offset out of range,
    /// both or neither of the clock's fields, or no kinds; each named
    /// under `rangeSpans`.
    pub fn from_json(text: &str) -> Result<RangeSpansRequest, Error> {
        let asked: RangeSpansAsked = teistro_core::strict::read(text, RANGE_SPANS)?;
        asked.request().map_err(|why| why.under(RANGE_SPANS))
    }
}

impl RangeSpansAsked {
    fn request(self) -> Result<RangeSpansRequest, Error> {
        if self.kinds.is_empty() {
            return Err(Error::invalid_arg(
                "a range's spans are asked of at least one kind, and none was named",
            )
            .with_field("kinds"));
        }
        let calendar = self.calendar.unwrap_or(Calendar::Gregorian);
        Ok(RangeSpansRequest {
            first: self.first.in_calendar(calendar),
            last: self.last.unwrap_or(self.first).in_calendar(calendar),
            place: place_of(self.latitude_deg, self.longitude_deg, self.altitude_m)?,
            clock: DayClock::asked(self.utc_offset_seconds, self.zone)?,
            kinds: self.kinds,
        })
    }
}

impl AlmanacArea<'_> {
    /// **The spans of each asked kind over a range of dates** (#555): the
    /// panchaka as one span a run, bhadra (the vishti karana), kharmas
    /// (the Sun in Sagittarius or Pisces), malmas (the adhika month) and
    /// the rikta tithis, each joined across the days' boundaries where the
    /// same member runs on and clipped to the range, from the first day's
    /// opening to the last day's close. A month view's bands are one call.
    ///
    /// The spans are assembled from the days [`AlmanacArea::of`]
    /// answers, not reckoned again, so each covers exactly the parts of
    /// those days it joins. A panchaka's member is its name under
    /// `panchanga.panchaka_name`, and under `NONE` the run is still a
    /// span, without one.
    ///
    /// ```no_run
    /// use teistro::{Context, RangeSpansRequest};
    ///
    /// let sdk = Context::builder().build()?;
    /// let asked = RangeSpansRequest::from_json(
    ///     r#"{"first": {"year": 2026, "month": 12, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
    ///         "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
    ///         "kinds": ["PANCHAKA", "BHADRA", "RIKTA"]}"#,
    /// )?;
    /// for span in sdk.almanac().range_spans(&asked)?.value {
    ///     println!("{:?} {:?}: {} to {}", span.kind, span.member, span.from.get(), span.to.get());
    /// }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`RangeSpansRequest::from_json`] for the kinds; `OUT_OF_RANGE`
    /// on `to` past 366 dates; a zone the database does not have; a date
    /// the provider refuses.
    pub fn range_spans(self, asked: &RangeSpansRequest) -> Result<Envelope<Vec<RangeSpan>>, Error> {
        let answer = self.unclocked().clocked_sealed(
            &asked.clock,
            || Self::noon_of_date(&asked.first),
            |almanac, offset| almanac.range_spans_on(asked, offset),
        )?;
        Ok(Envelope::sealing(answer.value, answer.provenance))
    }

    /// [`AlmanacArea::range_spans`] on `offset`, or on the zone this area
    /// is on.
    fn range_spans_on(
        self,
        asked: &RangeSpansRequest,
        offset: UtcOffset,
    ) -> Result<Envelope<Vec<RangeSpan>>, Error> {
        self.with_almanac(asked.first.calendar, offset, |almanac| {
            almanac.range_spans(&asked.first, &asked.last, &asked.place, &asked.kinds)
        })
    }
}
