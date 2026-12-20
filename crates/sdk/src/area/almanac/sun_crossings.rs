//! The Sun's crossings of any altitude over a range of dates, as a request
//! (#547): the twilights and the golden hour's edge in one call, without a
//! context per altitude.

use serde::{Deserialize, Serialize};
use teistro_calendar::CalendarDate;
use teistro_core::catalogue::Calendar;
use teistro_core::envelope::Envelope;
use teistro_core::error::Error;
use teistro_core::quantity::Place;
use teistro_core::time::UtcOffset;
use teistro_panchanga::almanac::SunCrossingDay;
use teistro_time::ZoneSpec;

use super::AlmanacArea;
use crate::DayClock;
use crate::asked::{DayAsked, place_of};

/// The field a crossings request's refusals are named under.
const SUN_CROSSINGS: &str = "sunCrossings";

/// The Sun's crossings of some altitudes over a range of dates, asked.
///
/// ```
/// use teistro::SunCrossingsRequest;
///
/// let asked = SunCrossingsRequest::from_json(
///     r#"{"first": {"year": 2026, "month": 12, "day": 13}, "last": {"year": 2026, "month": 12, "day": 14},
///         "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
///         "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}, "altitudesDeg": [-6, 6]}"#,
/// )?;
/// assert_eq!(asked.altitudes_deg, [-6.0, 6.0]);
/// let none = SunCrossingsRequest::from_json(
///     r#"{"first": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7, "longitudeDeg": 85.3,
///         "utcOffsetSeconds": 20700, "altitudesDeg": []}"#,
/// )
/// .unwrap_err();
/// assert_eq!(none.field(), Some("sunCrossings.altitudes"));
/// # Ok::<(), teistro::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SunCrossingsRequest {
    /// The range's first date.
    pub first: CalendarDate,
    /// Its last date, the first again for one; at most
    /// [`MOST_DAYS`](teistro_panchanga::almanac::MOST_DAYS) dates in all.
    pub last: CalendarDate,
    /// Where the Sun is seen from.
    pub place: Place,
    /// The clock whose civil days the crossings are found in.
    pub clock: DayClock,
    /// The altitudes of the Sun's centre, degrees, geometric: one to
    /// [`MOST_CROSSING_ALTITUDES`](teistro_panchanga::almanac::MOST_CROSSING_ALTITUDES).
    pub altitudes_deg: Vec<f64>,
}

/// The request as a binding writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "SunCrossingsRequest"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SunCrossingsAsked {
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
    /// The altitudes of the Sun's centre, degrees, geometric and without
    /// refraction: −6, −12 and −18 for the civil, nautical and
    /// astronomical twilights, +6 for the golden hour's edge. One to 16.
    altitudes_deg: Vec<f64>,
}

impl SunCrossingsRequest {
    /// The record a binding sends, as JSON: `first` and optional `last` as
    /// `{year, month, day}` in `calendar` (Gregorian when left out);
    /// `latitudeDeg`, `longitudeDeg` and `altitudeM`; `utcOffsetSeconds` or
    /// `zone`; and `altitudesDeg`.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read, a place or offset out of range, both or neither of the
    /// clock's fields, or no altitudes, more than 16 or one outside −90°
    /// to 90°; each named under `sunCrossings`.
    pub fn from_json(text: &str) -> Result<SunCrossingsRequest, Error> {
        let asked: SunCrossingsAsked = teistro_core::strict::read(text, SUN_CROSSINGS)?;
        asked.request().map_err(|why| why.under(SUN_CROSSINGS))
    }
}

impl SunCrossingsAsked {
    fn request(self) -> Result<SunCrossingsRequest, Error> {
        teistro_panchanga::almanac::check_crossing_altitudes(&self.altitudes_deg)?;
        let calendar = self.calendar.unwrap_or(Calendar::Gregorian);
        Ok(SunCrossingsRequest {
            first: self.first.in_calendar(calendar),
            last: self.last.unwrap_or(self.first).in_calendar(calendar),
            place: place_of(self.latitude_deg, self.longitude_deg, self.altitude_m)?,
            clock: DayClock::asked(self.utc_offset_seconds, self.zone)?,
            altitudes_deg: self.altitudes_deg,
        })
    }
}

impl AlmanacArea<'_> {
    /// **The Sun's crossings of each asked altitude on every date of a
    /// range** (#547): for each date and altitude, the instants the Sun's
    /// centre rises and sets through it in the date's civil day, or whether
    /// it stays above or below. One call gives a year's twilight table.
    ///
    /// The altitude is the geometric altitude of the disc's centre,
    /// without refraction, as the twilights are defined: −6° civil, −12°
    /// nautical, −18° astronomical, and +6° the golden hour's edge. The
    /// day's own sunrise, under the profile's `day.sunrise`, is not moved.
    ///
    /// ```no_run
    /// use teistro::{Context, SunCrossingsRequest};
    ///
    /// let sdk = Context::builder().build()?;
    /// let asked = SunCrossingsRequest::from_json(
    ///     r#"{"first": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172,
    ///         "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "altitudesDeg": [-6, 6]}"#,
    /// )?;
    /// for day in sdk.almanac().sun_crossings(&asked)?.value {
    ///     for crossing in day.altitudes {
    ///         println!("{} {}°: {:?} {:?}", day.date, crossing.altitude_deg, crossing.rises, crossing.sets);
    ///     }
    /// }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`SunCrossingsRequest::from_json`] for the altitudes;
    /// `OUT_OF_RANGE` on `to` past 366 dates; a zone the database does not
    /// have; a date the provider refuses.
    pub fn sun_crossings(
        self,
        asked: &SunCrossingsRequest,
    ) -> Result<Envelope<Vec<SunCrossingDay>>, Error> {
        self.unclocked().clocked_sealed(
            &asked.clock,
            || Self::noon_of_date(&asked.first),
            |almanac, offset| almanac.sun_crossings_on(asked, offset),
        )
    }

    /// [`AlmanacArea::sun_crossings`] on `offset`, or on the zone this
    /// area is on.
    fn sun_crossings_on(
        self,
        asked: &SunCrossingsRequest,
        offset: UtcOffset,
    ) -> Result<Envelope<Vec<SunCrossingDay>>, Error> {
        self.with_almanac(asked.first.calendar, offset, |almanac| {
            almanac.sun_crossings(
                &asked.first,
                &asked.last,
                &asked.place,
                &asked.altitudes_deg,
            )
        })
    }
}
