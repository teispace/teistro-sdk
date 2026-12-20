//! A range of days and what is asked beside them, read whole from one
//! JSON record (`03-design/mcp-server.md`, step 2): what
//! [`AlmanacArea::asked`](crate::AlmanacArea::asked) takes, spelt as every
//! other request record is, so the agent server's `almanac.days` reads it
//! and nothing else composes the request.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use teistro_astro::day_sky::SkyStep;
use teistro_astro::terrain::{HorizonProfile, HorizonSample};
use teistro_calendar::CalendarDate;
use teistro_core::catalogue::Calendar;
use teistro_core::envelope::Convention;
use teistro_core::error::Error;
use teistro_core::quantity::Place;
use teistro_core::strict;
use teistro_time::ZoneSpec;

use crate::area::DayClock;
use crate::asked::{DayAsked, Where};
use crate::{AlmanacRequest, FestivalRequest};

/// A range of days read from JSON: the first and last day, the place and
/// clock, and what is asked beside the days.
///
/// ```
/// use teistro::DaysRequest;
///
/// let days = DaysRequest::from_json(
///     r#"{"first": {"year": 2026, "month": 10, "day": 10}, "latitudeDeg": 27.7172,
///         "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "years": true}"#,
/// )?;
/// assert_eq!(days.first, days.last);
/// assert!(days.beside.years());
/// # Ok::<(), teistro::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct DaysRequest {
    /// The range's first day.
    pub first: CalendarDate,
    /// Its last day, the first again for one day.
    pub last: CalendarDate,
    /// Where the days are reckoned.
    pub place: Place,
    /// The clock they are reckoned on.
    pub clock: DayClock,
    /// What is asked beside the days.
    pub beside: AlmanacRequest,
    /// Where the observer's height came from, for days on a resolved
    /// `place` (`03-design/geo-port.md` §6a): `almanac.days` adds it to
    /// the provenance. `None` for a place written out.
    pub height: Option<Convention>,
}

impl DaysRequest {
    /// What a JSON days request is, for a caller choosing it by name (the
    /// agent server's `almanac.days`).
    pub const DESCRIPTION: &'static str = "`request` is a range of days: `first` and optional `last` as `{year, month, day}` in `calendar` (a catalogue key, Gregorian when left out), `latitudeDeg`, `longitudeDeg`, `altitudeM` (optional) and `utcOffsetSeconds`, or `zone`, a zone as `time.resolve` takes it, each day then read on its own offset and carrying its `clock`, or in place of the coordinates and the zone a `place` as `geo.resolve` answers it (its zone or `utcOffsetSeconds` where it has none, and its ground height as the observer's for the sunrise unless `altitudeM` states one, the provenance naming where the height came from); and beside the days, optionally, a `muhurta` search and a `festivals` reckoning, each the record its area reads, and `true` flags for the lunar `years`, the `eclipses`, each day's `nepalSambat` date and `uncertainty`, its times' ± band from Delta T (a limb's end takes on Delta T's whole uncertainty, a sunrise a 365th of it), and `sky` each day's paths of the Sun and the Moon with their rises, transits and sets and the Moon's lit shape, at `skyStepMinutes` (1 to 240, 10 when left out), and `horizonProfile`, the terrain's apparent elevation by azimuth as `[{azimuthDeg, elevationDeg}]` (azimuths from north through east in [0, 360), strictly increasing, read linearly between samples and round through north; elevations above -5 and below 45 degrees; 1 to 36000 samples), which answers in `visible` each day's Sun and Moon `rise` and `set` on the level horizon beside their `visibleRise` and `visibleSet` behind the terrain and a `visibleState` that says why a day has neither, the days themselves still opening at the astronomical sunrise. The answer's `days` are every day's panchanga, and each section asked is its own `{value, provenance}`.";

    /// The request a binding writes for a range of days, read and checked;
    /// a refusal names the field as written, a record's from the record's
    /// own root (`festivals.packs`).
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read or a value out of range; `CAPABILITY` for a `muhurta` search in
    /// a build without the family.
    pub fn from_json(text: &str) -> Result<DaysRequest, Error> {
        let Value::Object(mut fields) = strict::parse(text, "")? else {
            return Err(Error::invalid_arg("a days request is a JSON object").with_hint(
                "e.g. {\"first\": {\"year\": 2026, \"month\": 10, \"day\": 10}, \"latitudeDeg\": 27.7, \"longitudeDeg\": 85.3, \"utcOffsetSeconds\": 20700}",
            ));
        };
        let mut beside = AlmanacRequest::new();
        if let Some(muhurta) = fields.remove(MUHURTA) {
            beside = with_muhurta(beside, &muhurta.to_string())?;
        }
        if let Some(festivals) = fields.remove(FESTIVALS) {
            beside = beside.with_festivals(FestivalRequest::from_json(&festivals.to_string())?);
        }
        let asked: Asked = strict::read_value(&Value::Object(fields), "")?;
        let calendar = asked.calendar.unwrap_or(Calendar::Gregorian);
        let flags: [(bool, Asking); 9] = [
            (asked.years, AlmanacRequest::with_years),
            (asked.eclipses, AlmanacRequest::with_eclipses),
            (asked.nepal_sambat, AlmanacRequest::with_nepal_sambat),
            (asked.lagnas, AlmanacRequest::with_lagnas),
            (asked.homa_ahuti, AlmanacRequest::with_homa_ahuti),
            (asked.markers, AlmanacRequest::with_markers),
            (asked.gowri, AlmanacRequest::with_gowri),
            (asked.velas, AlmanacRequest::with_velas),
            (asked.uncertainty, AlmanacRequest::with_uncertainty),
        ];
        for (asked, add) in flags {
            if asked {
                beside = add(beside);
            }
        }
        match (asked.sky, asked.sky_step_minutes) {
            (true, step) => {
                beside = beside.with_sky(step.map_or(Ok(SkyStep::default()), SkyStep::of_minutes)?);
            }
            (false, Some(_)) => {
                return Err(
                    Error::invalid_arg("a sky step asks for no sky without `sky`")
                        .with_field("skyStepMinutes"),
                );
            }
            (false, None) => {}
        }
        if let Some(samples) = asked.horizon_profile {
            beside = beside.with_visible(
                HorizonProfile::try_new(samples).map_err(|error| error.under(HORIZON_PROFILE))?,
            );
        }
        let placed = Where {
            latitude_deg: asked.latitude_deg,
            longitude_deg: asked.longitude_deg,
            altitude_m: asked.altitude_m,
            utc_offset_seconds: asked.utc_offset_seconds,
            zone: asked.zone,
            place: asked.place.as_ref(),
        }
        .placed()?;
        Ok(DaysRequest {
            first: asked.first.in_calendar(calendar),
            last: asked.last.unwrap_or(asked.first).in_calendar(calendar),
            place: placed.place,
            clock: placed.clock,
            beside,
            height: placed.height,
        })
    }
}

/// A section asked beside the days, as the request adds it.
type Asking = fn(AlmanacRequest) -> AlmanacRequest;

/// The record a muhurta search is written as.
const MUHURTA: &str = "muhurta";

/// The record a festival reckoning is written as.
const FESTIVALS: &str = "festivals";

/// The field a terrain's horizon profile is written as, which a refusal
/// of one of its samples is named under (`horizonProfile[2].azimuthDeg`).
const HORIZON_PROFILE: &str = "horizonProfile";

/// `beside` with the muhurta search `json` asks for.
#[cfg(feature = "muhurta")]
fn with_muhurta(beside: AlmanacRequest, json: &str) -> Result<AlmanacRequest, Error> {
    Ok(beside.with_muhurta(crate::MuhurtaRequest::from_json(json)?))
}

/// A muhurta search, refused by a build without the family.
#[cfg(not(feature = "muhurta"))]
fn with_muhurta(_beside: AlmanacRequest, _json: &str) -> Result<AlmanacRequest, Error> {
    Err(Error::left_out(MUHURTA).with_field(MUHURTA))
}

/// The records a range of days carries inside it by name, and the
/// resolved place, each a part a tool list names rather than states.
#[cfg(feature = "schema")]
pub(crate) const PARTS: [&str; 3] = [MUHURTA, FESTIVALS, crate::asked::PLACE];

/// What `almanac.days` answers: the days, their own hashes, and each
/// section asked beside them, laid flat.
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub(crate) struct DaysWritten<'a> {
    pub(crate) days: &'a [teistro_panchanga::Panchanga],
    pub(crate) day_hashes: &'a [teistro_core::envelope::Hash],
    #[serde(flatten)]
    pub(crate) sections: crate::AlmanacSections,
}

/// The record's schema: the request as [`Asked`] reads it, with the
/// muhurta search and the festival reckoning beside it.
#[cfg(feature = "schema")]
pub(crate) fn schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
    #[cfg(feature = "muhurta")]
    let muhurta = generator.subschema_for::<crate::muhurta_request::Asked>();
    #[cfg(not(feature = "muhurta"))]
    let muhurta = crate::records::unstated(MUHURTA);
    let festivals = generator.subschema_for::<crate::festival_request::Asked>();
    crate::records::beside::<Asked>(generator, vec![(MUHURTA, muhurta), (FESTIVALS, festivals)])
}

/// The request as a binding writes it, the records taken out.
#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "the record a binding writes, each bool a section it names by key"
)]
pub(crate) struct Asked {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    calendar: Option<Calendar>,
    first: DayAsked,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last: Option<DayAsked>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    latitude_deg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    longitude_deg: Option<f64>,
    /// The observer's height, metres; over a resolved `place`'s own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    altitude_m: Option<f64>,
    /// A place as `geo.resolve` answered it, in place of `latitudeDeg`,
    /// `longitudeDeg` and `zone`: its coordinates, its zone, and its ground
    /// height as the observer's unless `altitudeM` states one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    place: Option<teistro_port_geo::ResolvedPlace>,
    #[serde(default)]
    utc_offset_seconds: Option<i32>,
    /// The zone, in place of `utcOffsetSeconds`.
    #[serde(default)]
    zone: Option<ZoneSpec>,
    #[serde(default)]
    years: bool,
    #[serde(default)]
    eclipses: bool,
    #[serde(default)]
    nepal_sambat: bool,
    #[serde(default)]
    lagnas: bool,
    #[serde(default)]
    homa_ahuti: bool,
    #[serde(default)]
    markers: bool,
    #[serde(default)]
    gowri: bool,
    /// Each day's vara vela, kaala vela and kaala ratri (#533).
    #[serde(default)]
    velas: bool,
    /// Each day's times' ± band from Delta T (SR-104).
    #[serde(default)]
    uncertainty: bool,
    #[serde(default)]
    sky: bool,
    /// The sky's step, minutes; ten when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sky_step_minutes: Option<u16>,
    /// The terrain's apparent elevation by azimuth, for each day's visible
    /// rises and sets behind it (`03-design/terrain-horizon.md`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    horizon_profile: Option<Vec<HorizonSample>>,
}
