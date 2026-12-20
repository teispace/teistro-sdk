//! Each day's limbs explained over a range of dates, as a request (#557):
//! the angles at the sunrise, each limb's place, arc, times and sunrises,
//! and the nakshatra's padas.

use serde::{Deserialize, Serialize};
use teistro_calendar::CalendarDate;
use teistro_core::catalogue::Calendar;
use teistro_core::envelope::Envelope;
use teistro_core::error::Error;
use teistro_core::quantity::Place;
use teistro_core::time::UtcOffset;
use teistro_panchanga::almanac::LimbDetailDay;
use teistro_time::ZoneSpec;

use super::AlmanacArea;
use crate::DayClock;
use crate::asked::{DayAsked, place_of};

/// The field a limb-details request's refusals are named under.
const LIMB_DETAILS: &str = "limbDetails";

/// Each day's limbs explained over a range of dates, asked.
///
/// ```
/// use teistro::LimbDetailsRequest;
///
/// let asked = LimbDetailsRequest::from_json(
///     r#"{"first": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172,
///         "longitudeDeg": 85.324, "altitudeM": 1400, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#,
/// )?;
/// assert_eq!(asked.first, asked.last);
/// let both = LimbDetailsRequest::from_json(
///     r#"{"first": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7, "longitudeDeg": 85.3,
///         "utcOffsetSeconds": 20700, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#,
/// )
/// .unwrap_err();
/// assert!(both.field().is_some_and(|field| field.starts_with("limbDetails")));
/// # Ok::<(), teistro::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct LimbDetailsRequest {
    /// The range's first date.
    pub first: CalendarDate,
    /// Its last date, the first again for one; at most
    /// [`MOST_DAYS`](teistro_panchanga::almanac::MOST_DAYS) dates in all.
    pub last: CalendarDate,
    /// Where the days are reckoned: their sunrises, and the Moon's place
    /// in a topocentric frame.
    pub place: Place,
    /// The clock whose civil days the dates name.
    pub clock: DayClock,
}

/// The request as a binding writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "LimbDetailsRequest"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LimbDetailsAsked {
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
}

impl LimbDetailsRequest {
    /// The record a binding sends, as JSON: `first` and optional `last` as
    /// `{year, month, day}` in `calendar` (Gregorian when left out);
    /// `latitudeDeg`, `longitudeDeg` and `altitudeM`; and
    /// `utcOffsetSeconds` or `zone`.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read, a place or offset out of range, or both or neither of the
    /// clock's fields; each named under `limbDetails`.
    pub fn from_json(text: &str) -> Result<LimbDetailsRequest, Error> {
        let asked: LimbDetailsAsked = teistro_core::strict::read(text, LIMB_DETAILS)?;
        asked.request().map_err(|why| why.under(LIMB_DETAILS))
    }
}

impl LimbDetailsAsked {
    fn request(self) -> Result<LimbDetailsRequest, Error> {
        let calendar = self.calendar.unwrap_or(Calendar::Gregorian);
        Ok(LimbDetailsRequest {
            first: self.first.in_calendar(calendar),
            last: self.last.unwrap_or(self.first).in_calendar(calendar),
            place: place_of(self.latitude_deg, self.longitude_deg, self.altitude_m)?,
            clock: DayClock::asked(self.utc_offset_seconds, self.zone)?,
        })
    }
}

impl AlmanacArea<'_> {
    /// **Each day's limbs explained, over a range of dates** (#557): the
    /// Sun's and the Moon's angles at the sunrise; each tithi, nakshatra,
    /// yoga and karana the day holds with its place in its cycle, the arc
    /// of the angle it stands for, when it ran, and which of the day's two
    /// sunrises it held (`BOTH` a vriddhi, `NEITHER` a kshaya); and each
    /// nakshatra's four padas with their times and navamsha signs.
    ///
    /// The members and times are the day's own, as
    /// [`AlmanacArea::day`](crate::AlmanacArea::day) gives them; the
    /// reference facts a limb page shows beside them are the catalogue's
    /// attributes of the members named.
    ///
    /// ```no_run
    /// use teistro::{Context, LimbDetailsRequest};
    ///
    /// let sdk = Context::builder().build()?;
    /// let asked = LimbDetailsRequest::from_json(
    ///     r#"{"first": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172,
    ///         "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}"#,
    /// )?;
    /// for day in sdk.almanac().limb_details(&asked)?.value {
    ///     for tithi in day.tithi {
    ///         println!("{} {} of {}: {:?}", day.date, tithi.index, tithi.count, tithi.sunrises);
    ///     }
    /// }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `OUT_OF_RANGE` on `to` past 366 dates; a zone the database does not
    /// have; a date the provider refuses.
    pub fn limb_details(
        self,
        asked: &LimbDetailsRequest,
    ) -> Result<Envelope<Vec<LimbDetailDay>>, Error> {
        self.unclocked().clocked_sealed(
            &asked.clock,
            || Self::noon_of_date(&asked.first),
            |almanac, offset| almanac.limb_details_on(asked, offset),
        )
    }

    /// [`AlmanacArea::limb_details`] on `offset`, or on the zone this area
    /// is on.
    fn limb_details_on(
        self,
        asked: &LimbDetailsRequest,
        offset: UtcOffset,
    ) -> Result<Envelope<Vec<LimbDetailDay>>, Error> {
        self.with_almanac(asked.first.calendar, offset, |almanac| {
            almanac.limb_details(&asked.first, &asked.last, &asked.place)
        })
    }
}
