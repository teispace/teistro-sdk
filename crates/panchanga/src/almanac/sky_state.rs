//! The sky state at a place and some instants (#558): where the Sun and
//! the Moon stand in the local sky, and how much of the Moon is lit and
//! on which side, for a "sky now" card or a tithi card's moon drawing.
//!
//! The altitudes and azimuths are topocentric, apparent and of date, read
//! as the sky view reads them (`docs/03-design/sky-view.md`): the airless
//! altitude, the one Sæmundsson's refraction lifts under the standard
//! atmosphere, and the azimuth from north through east. The Moon's phase
//! angle, lit fraction and bright limb are geocentric, as an almanac
//! states them and as Meeus defines them (*Astronomical Algorithms*,
//! ch. 48), from the Sun's and the Moon's apparent right ascensions,
//! declinations and distances; the place moves them by less than a
//! degree and a hundredth of the disc.

use serde::Serialize;
use teistro_astro::sky::{Apparent, ApparentPositions};
use teistro_astro::sky_view::{Atmosphere, Seen, SkyViewOptions, sky_view};
use teistro_core::angle::{difference_deg, normalise_deg};
use teistro_core::catalogue::Graha;
use teistro_core::envelope::{Envelope, content_hash};
use teistro_core::error::Error;
use teistro_core::math;
use teistro_core::quantity::{JulianDay, Place, Ut1, Utc};
use teistro_port_ephemeris::{Body, EphemerisProvider};

use super::Almanac;

/// The most instants one sky-state query reads.
///
/// ```
/// assert_eq!(teistro_panchanga::almanac::MOST_SKY_INSTANTS, 64);
/// ```
pub const MOST_SKY_INSTANTS: usize = 64;

/// The sky at one instant: the Sun and the Moon in the local sky, and the
/// Moon's light.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SkyMoment {
    /// The instant, a UTC Julian day, read as UT1.
    pub at: JulianDay<Utc>,
    /// The clock's offset from UTC at the instant, seconds: the local time
    /// a card shows is `at` moved by it.
    pub utc_offset_seconds: i32,
    /// Where the Sun's centre stands.
    pub sun: SkyBody,
    /// Where the Moon's centre stands.
    pub moon: SkyBody,
    /// How much of the Moon is lit, and on which side.
    pub moon_light: MoonLight,
}

/// Where a body's centre stands in the local sky, topocentric.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct SkyBody {
    /// The altitude without the air, degrees: negative below the horizon.
    pub altitude_deg: f64,
    /// The altitude Sæmundsson's refraction lifts it to under the
    /// standard atmosphere (1010 hPa, 10 °C), degrees; the airless one
    /// below the horizon's refraction floor.
    pub refracted_altitude_deg: f64,
    /// The azimuth, degrees from north through east, in `[0, 360)`.
    pub azimuth_deg: f64,
}

/// The Moon's light, geocentric (Meeus, *Astronomical Algorithms*,
/// ch. 48).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct MoonLight {
    /// The phase angle, degrees from 0 (full) to 180 (new): the angle at
    /// the Moon between the Sun and the Earth.
    pub phase_angle_deg: f64,
    /// The lit fraction of the disc, 0 (new) to 1 (full): `(1 + cos i) / 2`.
    pub lit_fraction: f64,
    /// The position angle of the bright limb's midpoint, degrees from the
    /// north point of the disc through east, in `[0, 360)`: near 270 (the
    /// west, towards the evening Sun) while the Moon waxes, near 90 while
    /// it wanes.
    pub bright_limb_deg: f64,
    /// The Moon's parallactic angle at the place, degrees: the angle from
    /// the north point of the disc to the zenith, through east.
    /// `bright_limb_deg − parallactic_angle_deg` is the bright limb's
    /// angle from the zenith, as a drawing of the sky turns the disc.
    pub parallactic_angle_deg: f64,
}

/// What a sky-state answer is a function of.
#[derive(Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
struct SkyStateInput {
    jds_utc: Vec<f64>,
    latitude_deg: f64,
    longitude_deg: f64,
    altitude_m: f64,
    /// The clock's offset at each instant, which the answer states.
    utc_offsets_seconds: Vec<i32>,
}

impl<P: EphemerisProvider + ?Sized> Almanac<'_, P> {
    /// **The sky state at each instant** (#558): the Sun's and the Moon's
    /// topocentric altitude and azimuth at `place`, and the Moon's phase
    /// angle, lit fraction and bright limb.
    ///
    /// ```
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_astro::precession::PrecessionModel;
    /// # use teistro_calendar::solar::drik::DrikSun;
    /// # use teistro_calendar::Gregorian;
    /// # use teistro_core::catalogue::Ayanamsha;
    /// # use teistro_core::quantity::{Altitude, JulianDay, Latitude, Longitude, Place};
    /// # use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
    /// # use teistro_core::time::UtcOffset;
    /// # use teistro_panchanga::Almanac;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let kathmandu = Place::new(Latitude::literal(27.7172), Longitude::literal(85.324), Altitude::literal(1400.0));
    /// # let provider = TestProvider;
    /// # let resolved = Profile::shipped(DEFAULT_PROFILE)
    /// #     .ok_or("a shipped profile")?
    /// #     .resolve(&SettingsPatch::default())
    /// #     .map_err(|d| format!("{d:?}"))?;
    /// # let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    /// # let model = DrikSun::new(&provider, Ayanamsha::Lahiri, Sunrise::CentreNoRefraction.into(), OverridePolicy::PreferNative, delta_t);
    /// # let clock = UtcOffset::literal(5, 45, 0);
    /// # let almanac = Almanac::new(&provider, &resolved, &model, &Gregorian, &clock, precession, delta_t);
    /// let at = JulianDay::literal(2_461_388.25);
    /// let [now] = almanac.sky_state(&[at], &kathmandu)?.value[..] else { panic!("one instant") };
    /// assert_eq!(now.utc_offset_seconds, 20_700);
    /// assert!((0.0..=1.0).contains(&now.moon_light.lit_fraction));
    /// assert!((0.0..360.0).contains(&now.sun.azimuth_deg));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on `instants` for none or more than
    /// [`MOST_SKY_INSTANTS`]; an instant the provider refuses.
    pub fn sky_state(
        &self,
        instants: &[JulianDay<Utc>],
        place: &Place,
    ) -> Result<Envelope<Vec<SkyMoment>>, Error> {
        let first = instants
            .first()
            .copied()
            .filter(|_| instants.len() <= MOST_SKY_INSTANTS)
            .ok_or_else(|| refused(instants.len()))?;
        let completion = self.completion();
        let options = SkyViewOptions {
            // The coarsest steps: the ecliptic and the horizon are not read.
            ecliptic_step_deg: SkyViewOptions::MOST_STEP_DEG,
            horizon_step_deg: SkyViewOptions::MOST_STEP_DEG,
            atmosphere: Atmosphere::STANDARD,
            grahas: vec![Graha::Sun, Graha::Moon],
            stars: Vec::new(),
        };
        let latitude_deg = place.latitude.get();
        let value = instants
            .iter()
            .map(|at| {
                let ut1: JulianDay<Ut1> = at.relabel();
                let view = sky_view(
                    &completion,
                    *place,
                    ut1,
                    self.delta_t,
                    self.settings().frame.node,
                    &options,
                )?;
                let seen = |graha| {
                    view.graha(graha).map(|placed| placed.seen).ok_or_else(|| {
                        Error::internal(format!("the sky view placed no {}", graha.key()))
                    })
                };
                let (sun, moon) = (seen(Graha::Sun)?, seen(Graha::Moon)?);
                let mut light = moon_light(
                    &completion.apparent(Body::Sun, ut1)?,
                    &completion.apparent(Body::Moon, ut1)?,
                );
                light.parallactic_angle_deg =
                    parallactic_deg(view.sidereal_time_deg, &moon, latitude_deg);
                Ok(SkyMoment {
                    at: *at,
                    utc_offset_seconds: self.clock.offset_at(*at).seconds(),
                    sun: body_of(&sun),
                    moon: body_of(&moon),
                    moon_light: light,
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let provenance = self.provenance_at(
            content_hash(&SkyStateInput {
                jds_utc: instants.iter().map(|at| at.get()).collect(),
                latitude_deg,
                longitude_deg: place.longitude.get(),
                altitude_m: place.altitude.get(),
                utc_offsets_seconds: value
                    .iter()
                    .map(|moment| moment.utc_offset_seconds)
                    .collect(),
            }),
            completion.apparent_frame(),
            Some(first),
        );
        Ok(Envelope::new(value, provenance))
    }
}

/// The count of instants asked, checked: one to [`MOST_SKY_INSTANTS`].
///
/// ```
/// use teistro_panchanga::almanac::check_sky_instants;
///
/// assert!(check_sky_instants(1).is_ok());
/// assert_eq!(check_sky_instants(65).unwrap_err().field(), Some("instants"));
/// ```
///
/// # Errors
///
/// `INVALID_ARG` on `instants` for none or more than
/// [`MOST_SKY_INSTANTS`].
pub fn check_sky_instants(count: usize) -> Result<(), Error> {
    if count == 0 || count > MOST_SKY_INSTANTS {
        return Err(refused(count));
    }
    Ok(())
}

/// The refusal of a count of instants outside one to
/// [`MOST_SKY_INSTANTS`].
fn refused(count: usize) -> Error {
    Error::invalid_arg(format!(
        "the sky state is asked at one to {MOST_SKY_INSTANTS} instants, not {count}"
    ))
    .with_field("instants")
    .with_hint("ask in several calls")
}

/// A body's place in the answer, from the sky view's.
const fn body_of(seen: &Seen) -> SkyBody {
    SkyBody {
        altitude_deg: seen.altitude_deg,
        refracted_altitude_deg: seen.refracted_altitude_deg,
        azimuth_deg: seen.azimuth_deg,
    }
}

/// The Moon's phase angle, lit fraction and bright limb from the Sun's and
/// the Moon's apparent geocentric places (Meeus 48.2, 48.3, 48.1 and
/// 48.5), the parallactic angle left at nought for the caller.
fn moon_light(sun: &Apparent, moon: &Apparent) -> MoonLight {
    use teistro_astro::iau::{DEG2RAD, RAD2DEG};
    let (sin_sun, cos_sun) = math::sin_cos(sun.dec_deg * DEG2RAD);
    let (sin_moon, cos_moon) = math::sin_cos(moon.dec_deg * DEG2RAD);
    let (sin_da, cos_da) = math::sin_cos((sun.ra_deg - moon.ra_deg) * DEG2RAD);
    // The geocentric elongation, and the phase angle at the Moon from the
    // triangle of the Sun, the Earth and the Moon.
    let elongation =
        math::acos((sin_sun * sin_moon + cos_sun * cos_moon * cos_da).clamp(-1.0, 1.0));
    let (sin_e, cos_e) = math::sin_cos(elongation);
    let phase = math::atan2(
        sun.distance_au * sin_e,
        moon.distance_au - sun.distance_au * cos_e,
    );
    let bright_limb = math::atan2(
        cos_sun * sin_da,
        sin_sun * cos_moon - cos_sun * sin_moon * cos_da,
    );
    MoonLight {
        phase_angle_deg: phase * RAD2DEG,
        lit_fraction: f64::midpoint(1.0, math::cos(phase)),
        bright_limb_deg: normalise_deg(bright_limb * RAD2DEG),
        parallactic_angle_deg: 0.0,
    }
}

/// A body's parallactic angle at a latitude, degrees, from the local
/// sidereal time and its topocentric place (Meeus 14.1).
fn parallactic_deg(sidereal_deg: f64, seen: &Seen, latitude_deg: f64) -> f64 {
    use teistro_astro::iau::{DEG2RAD, RAD2DEG};
    let hour_angle = difference_deg(sidereal_deg, seen.ra_deg) * DEG2RAD;
    let (sin_h, cos_h) = math::sin_cos(hour_angle);
    let (sin_d, cos_d) = math::sin_cos(seen.dec_deg * DEG2RAD);
    let (sin_p, cos_p) = math::sin_cos(latitude_deg * DEG2RAD);
    math::atan2(sin_h * cos_p, sin_p * cos_d - cos_p * sin_d * cos_h) * RAD2DEG
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use teistro_astro::sky::Apparent;

    use super::{MOST_SKY_INSTANTS, check_sky_instants, moon_light};

    /// Meeus's examples 48.a and 48.b, 1992 April 12 at 0h TD: the Sun and
    /// the Moon as example 47.a and 25 give them, the lit fraction 0.6786
    /// and the bright limb 285.0°.
    #[test]
    fn the_moons_light_is_meeuss_worked_example() {
        let km_per_au = 149_597_870.7;
        let sun = Apparent {
            ra_deg: 20.6579,
            dec_deg: 8.6964,
            distance_au: 149_971_520.0 / km_per_au,
        };
        let moon = Apparent {
            ra_deg: 134.688_470,
            dec_deg: 13.768_368,
            distance_au: 368_409.7 / km_per_au,
        };
        let light = moon_light(&sun, &moon);
        assert!((light.phase_angle_deg - 69.0756).abs() < 1e-3, "{light:?}");
        assert!((light.lit_fraction - 0.6786).abs() < 1e-4, "{light:?}");
        assert!((light.bright_limb_deg - 285.0).abs() < 0.05, "{light:?}");
    }

    #[test]
    fn the_instants_are_counted() {
        assert!(check_sky_instants(MOST_SKY_INSTANTS).is_ok());
        for bad in [0, MOST_SKY_INSTANTS + 1] {
            let field = check_sky_instants(bad)
                .err()
                .and_then(|error| error.field().map(str::to_owned));
            assert_eq!(field.as_deref(), Some("instants"), "{bad}");
        }
    }
}
