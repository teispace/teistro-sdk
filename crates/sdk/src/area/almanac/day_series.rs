//! A day's full series from sunrise to sunrise, as a request (#556,
//! SR-175): the choghadiya, muhurtas, kaalas, horas, velas and vasas of
//! one day in one call, each window read off the day itself.

use serde::{Deserialize, Serialize};
use teistro_calendar::CalendarDate;
use teistro_core::catalogue::Calendar;
use teistro_core::envelope::Envelope;
use teistro_core::error::Error;
use teistro_core::quantity::Place;
use teistro_core::time::UtcOffset;
use teistro_panchanga::almanac::DaySeries;
use teistro_time::ZoneSpec;

use super::AlmanacArea;
use crate::DayClock;
use crate::asked::{DayAsked, place_of};

/// The field a day series request's refusals are named under.
const DAY_SERIES: &str = "daySeries";

/// A day's full series, asked.
///
/// ```
/// use teistro::DaySeriesRequest;
///
/// let asked = DaySeriesRequest::from_json(
///     r#"{"date": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172,
///         "longitudeDeg": 85.324, "altitudeM": 1400, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#,
/// )?;
/// assert_eq!(asked.date.day, 14);
/// let both = DaySeriesRequest::from_json(
///     r#"{"date": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7, "longitudeDeg": 85.3,
///         "utcOffsetSeconds": 20700, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#,
/// )
/// .unwrap_err();
/// assert!(both.field().is_some_and(|field| field.starts_with("daySeries")));
/// # Ok::<(), teistro::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct DaySeriesRequest {
    /// The day.
    pub date: CalendarDate,
    /// Where it is reckoned.
    pub place: Place,
    /// The clock its civil day runs on.
    pub clock: DayClock,
}

/// The request as a binding writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "DaySeriesRequest"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct DaySeriesAsked {
    /// The day.
    date: DayAsked,
    /// The calendar `date` is written in; Gregorian when left out.
    #[serde(default)]
    calendar: Option<Calendar>,
    latitude_deg: f64,
    longitude_deg: f64,
    #[serde(default)]
    altitude_m: f64,
    /// The clock's offset; or `zone`, not both.
    #[serde(default)]
    utc_offset_seconds: Option<i32>,
    /// The zone, the day on its offset then; or `utcOffsetSeconds`, not
    /// both.
    #[serde(default)]
    zone: Option<ZoneSpec>,
}

impl DaySeriesRequest {
    /// The record a binding sends, as JSON: `date` as `{year, month, day}`
    /// in `calendar` (Gregorian when left out); `latitudeDeg`,
    /// `longitudeDeg` and `altitudeM`; and `utcOffsetSeconds` or `zone`.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read, a place or offset out of range, or both or neither of the
    /// clock's fields; each named under `daySeries`.
    pub fn from_json(text: &str) -> Result<DaySeriesRequest, Error> {
        let asked: DaySeriesAsked = teistro_core::strict::read(text, DAY_SERIES)?;
        asked.request().map_err(|why| why.under(DAY_SERIES))
    }
}

impl DaySeriesAsked {
    fn request(self) -> Result<DaySeriesRequest, Error> {
        Ok(DaySeriesRequest {
            date: self
                .date
                .in_calendar(self.calendar.unwrap_or(Calendar::Gregorian)),
            place: place_of(self.latitude_deg, self.longitude_deg, self.altitude_m)?,
            clock: DayClock::asked(self.utc_offset_seconds, self.zone)?,
        })
    }
}

impl AlmanacArea<'_> {
    /// **A day's full series from sunrise to sunrise** (#556): its
    /// sixteen choghadiya and thirty muhurtas, Rahu kaala, Yamaghanda and
    /// Gulika kaala, Abhijit and Brahma muhurta, the durmuhurtas, varjyam
    /// and amrit kalam, the twenty-four horas, the vara vela, kaala vela
    /// and kaala ratri, and the agni, Shiva, chandra, Rahu and Bhadra
    /// vasas, each with its kind, member, start, end and nature, in the
    /// order they begin.
    ///
    /// Every window is the interval the day's own answer holds
    /// ([`AlmanacArea::of`] with its velas), so the series and the day
    /// never disagree.
    ///
    /// ```no_run
    /// use teistro::{Context, DaySeriesRequest};
    ///
    /// let sdk = Context::builder().build()?;
    /// let asked = DaySeriesRequest::from_json(
    ///     r#"{"date": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172,
    ///         "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}"#,
    /// )?;
    /// for window in sdk.almanac().day_series(&asked)?.value.windows {
    ///     println!("{:?} {:?}: {} to {}", window.kind, window.member, window.from, window.to);
    /// }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`DaySeriesRequest::from_json`]; a zone the database does not
    /// have; what the day itself refuses.
    pub fn day_series(self, asked: &DaySeriesRequest) -> Result<Envelope<DaySeries>, Error> {
        self.unclocked().clocked_sealed(
            &asked.clock,
            || Self::noon_of_date(&asked.date),
            |almanac, offset| almanac.day_series_on(asked, offset),
        )
    }

    /// [`AlmanacArea::day_series`] on `offset`, or on the zone this area
    /// is on.
    fn day_series_on(
        self,
        asked: &DaySeriesRequest,
        offset: UtcOffset,
    ) -> Result<Envelope<DaySeries>, Error> {
        self.with_almanac(asked.date.calendar, offset, |almanac| {
            almanac.day_series(&asked.date, &asked.place)
        })
    }
}
