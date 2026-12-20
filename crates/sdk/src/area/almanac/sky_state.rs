//! The sky state at a place and some instants, as a request (#558): the
//! Sun's and the Moon's altitude and azimuth, and the Moon's phase, lit
//! fraction and bright limb, for a "sky now" card or a tithi card's moon.

use serde::{Deserialize, Serialize};
use teistro_core::catalogue::Calendar;
use teistro_core::envelope::Envelope;
use teistro_core::error::{Error, Status};
use teistro_core::quantity::{JulianDay, Place, Utc};
use teistro_core::time::UtcOffset;
use teistro_panchanga::almanac::SkyMoment;
use teistro_port_ephemeris::Astronomy;
use teistro_time::ZoneSpec;

use super::AlmanacArea;
use crate::DayClock;
use crate::asked::{instant, place_of};
use crate::ephemeris::no_ephemeris;

/// The field a sky-state request's refusals are named under.
const SKY_STATE: &str = "skyState";

/// The sky state at a place and some instants, asked.
///
/// ```
/// use teistro::SkyStateRequest;
///
/// let asked = SkyStateRequest::from_json(
///     r#"{"instants": [2461388.25, 2461388.5], "latitudeDeg": 27.7172, "longitudeDeg": 85.324,
///         "altitudeM": 1400, "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#,
/// )?;
/// assert_eq!(asked.instants.len(), 2);
/// let none = SkyStateRequest::from_json(
///     r#"{"instants": [], "latitudeDeg": 27.7, "longitudeDeg": 85.3, "utcOffsetSeconds": 20700}"#,
/// )
/// .unwrap_err();
/// assert_eq!(none.field(), Some("skyState.instants"));
/// # Ok::<(), teistro::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SkyStateRequest {
    /// The instants, UTC: one to
    /// [`MOST_SKY_INSTANTS`](teistro_panchanga::almanac::MOST_SKY_INSTANTS).
    pub instants: Vec<JulianDay<Utc>>,
    /// Where the sky is seen from.
    pub place: Place,
    /// The clock whose offset each instant's answer states.
    pub clock: DayClock,
}

/// The request as a binding writes it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "SkyStateRequest"))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct SkyStateAsked {
    /// The instants, UTC Julian days: one to 64.
    instants: Vec<f64>,
    /// The place's latitude, degrees north positive.
    latitude_deg: f64,
    /// The place's longitude, degrees east positive.
    longitude_deg: f64,
    /// The place's height above sea level in metres, 0 when left out.
    #[serde(default)]
    altitude_m: f64,
    /// The clock's offset; or `zone`, not both.
    #[serde(default)]
    utc_offset_seconds: Option<i32>,
    /// The zone, each instant on its own offset; or `utcOffsetSeconds`,
    /// not both.
    #[serde(default)]
    zone: Option<ZoneSpec>,
}

impl SkyStateRequest {
    /// The record a binding sends, as JSON: `instants`, UTC Julian days;
    /// `latitudeDeg`, `longitudeDeg` and `altitudeM` (0 when left out);
    /// and `utcOffsetSeconds` or `zone`.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on text that is not the record, a key it does not
    /// read, no instants or more than 64, an instant that is not finite, a
    /// place or offset out of range, or both or neither of the clock's
    /// fields; each named under `skyState`.
    pub fn from_json(text: &str) -> Result<SkyStateRequest, Error> {
        let asked: SkyStateAsked = teistro_core::strict::read(text, SKY_STATE)?;
        asked.request().map_err(|why| why.under(SKY_STATE))
    }
}

impl SkyStateAsked {
    fn request(self) -> Result<SkyStateRequest, Error> {
        teistro_panchanga::almanac::check_sky_instants(self.instants.len())?;
        Ok(SkyStateRequest {
            instants: self
                .instants
                .iter()
                .map(|at| instant(*at, "instants"))
                .collect::<Result<_, _>>()?,
            place: place_of(self.latitude_deg, self.longitude_deg, self.altitude_m)?,
            clock: DayClock::asked(self.utc_offset_seconds, self.zone)?,
        })
    }
}

impl AlmanacArea<'_> {
    /// **The sky state at a place at each asked instant** (#558): the
    /// Sun's and the Moon's topocentric altitude (airless and refracted)
    /// and azimuth from north through east, and the Moon's phase angle,
    /// lit fraction, bright limb's position angle and parallactic angle,
    /// each instant with the clock's offset then.
    ///
    /// The places are the sky view's (`docs/03-design/sky-view.md`); the
    /// Moon's light is geocentric, as Meeus's *Astronomical Algorithms*
    /// ch. 48 and an almanac state it.
    ///
    /// ```no_run
    /// use teistro::{Context, SkyStateRequest};
    ///
    /// let sdk = Context::builder().build()?;
    /// let asked = SkyStateRequest::from_json(
    ///     r#"{"instants": [2461388.25], "latitudeDeg": 27.7172, "longitudeDeg": 85.324,
    ///         "utcOffsetSeconds": 20700}"#,
    /// )?;
    /// for now in sdk.almanac().sky_state(&asked)?.value {
    ///     println!(
    ///         "Moon {:.1}° up at {:.1}°, {:.0}% lit",
    ///         now.moon.refracted_altitude_deg,
    ///         now.moon.azimuth_deg,
    ///         now.moon_light.lit_fraction * 100.0
    ///     );
    /// }
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `CAPABILITY` for a context with no ephemeris; `UNSUPPORTED` for a
    /// classical one, whose places are a text's and not where to look
    /// (C1185); a zone the database does not have; an instant the provider
    /// refuses.
    pub fn sky_state(self, asked: &SkyStateRequest) -> Result<Envelope<Vec<SkyMoment>>, Error> {
        let provider = self.context().ephemeris().ok_or_else(no_ephemeris)?;
        if provider.capabilities().astronomy == Astronomy::Classical {
            return Err(Error::new(
                Status::Unsupported,
                "a classical text's places are its own reckoning, not where the Sun and the Moon are seen (C1185)",
            )
            .with_hint("ask the sky state of a context over a modern ephemeris"));
        }
        let first = asked.instants.first().copied();
        self.unclocked().clocked_sealed(
            &asked.clock,
            || first.ok_or_else(|| Error::invalid_arg("no instants").with_field("instants")),
            |almanac, offset| almanac.sky_state_on(asked, offset),
        )
    }

    /// [`AlmanacArea::sky_state`] on `offset`, or on the zone this area is
    /// on.
    fn sky_state_on(
        self,
        asked: &SkyStateRequest,
        offset: UtcOffset,
    ) -> Result<Envelope<Vec<SkyMoment>>, Error> {
        self.with_almanac(Calendar::Gregorian, offset, |almanac| {
            almanac.sky_state(&asked.instants, &asked.place)
        })
    }
}
