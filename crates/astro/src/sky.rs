//! The sky above raw positions: the obliquity record the SDK computes
//! itself, the rotation between the ecliptic and the equator, apparent
//! sidereal time at a place, and the apparent equatorial position of a
//! body that the rise and set solver reads.

use teistro_core::angle::{difference_deg, normalise_deg};
use teistro_core::coverage::Coverage;
use teistro_core::error::Error;
use teistro_core::math;
use teistro_core::quantity::{JulianDay, Longitude, Place, Tt, Ut1};
use teistro_port_ephemeris::{Body, HorizonRequest, Obliquity};

use crate::delta_t::{DeltaTModel, delta_t};
use crate::iau::vector::Vector3;
use crate::iau::{self, DEG2RAD, RAD2DEG};
use crate::scale::tt_from_ut1;

/// A spherical position: longitude or right ascension and latitude or
/// declination, degrees.
///
/// ```
/// use teistro_astro::sky::{Spherical, ecliptic_to_equatorial};
///
/// // The summer solstice point: right ascension 90°, declination the obliquity.
/// let solstice = ecliptic_to_equatorial(Spherical { lon_deg: 90.0, lat_deg: 0.0 }, 23.44);
/// assert!((solstice.lon_deg - 90.0).abs() < 1e-9 && (solstice.lat_deg - 23.44).abs() < 1e-9);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spherical {
    /// Longitude or right ascension, degrees.
    pub lon_deg: f64,
    /// Latitude or declination, degrees.
    pub lat_deg: f64,
}

/// The SDK's own obliquity and nutation at a TT instant, degrees: the
/// IAU 2006 mean obliquity and the IAU 2000B nutation.
///
/// ```
/// use teistro_astro::sky::obliquity;
/// use teistro_core::quantity::{JulianDay, Tt};
///
/// let at = JulianDay::<Tt>::literal(2_451_545.0);
/// let eps = obliquity(at);
/// assert!((eps.mean_deg - 23.439_279_444).abs() < 1e-8);
/// assert!(eps.nutation_lon_deg.abs() < 0.01);
/// ```
#[must_use]
pub fn obliquity(tt: JulianDay<Tt>) -> Obliquity {
    obliquity_parts(tt).0
}

/// The obliquity record and the two radian values it was built from, the
/// mean obliquity and the nutation in longitude, which apparent sidereal
/// time reads too.
pub(crate) fn obliquity_parts(tt: JulianDay<Tt>) -> (Obliquity, f64, f64) {
    let (date1, date2) = tt.split();
    let mean = iau::obl06(date1, date2);
    let nutation = iau::nutation(date1, date2);
    let record = Obliquity {
        mean_deg: mean * RAD2DEG,
        true_deg: (mean + nutation.deps) * RAD2DEG,
        nutation_lon_deg: nutation.dpsi * RAD2DEG,
        nutation_obl_deg: nutation.deps * RAD2DEG,
    };
    (record, mean, nutation.dpsi)
}

/// Local apparent sidereal time at a longitude, degrees, and the obliquity
/// record, from one sum of the nutation series: [`sidereal_time_deg`] and
/// [`obliquity`] bit for bit, for the caller that needs both (the angles
/// of a chart, asked a thousand times a day by a lagna search).
///
/// ```
/// use teistro_astro::sky::{obliquity, sidereal_time_and_obliquity, sidereal_time_deg};
/// use teistro_core::quantity::{JulianDay, Longitude, Tt, Ut1};
///
/// let ut1 = JulianDay::<Ut1>::literal(2_460_483.25);
/// let tt = JulianDay::<Tt>::literal(2_460_483.250_8);
/// let at = Longitude::literal(85.324);
/// let (armc, eps) = sidereal_time_and_obliquity(ut1, tt, at);
/// assert_eq!(armc.to_bits(), sidereal_time_deg(ut1, tt, at).to_bits());
/// assert_eq!(eps, obliquity(tt));
/// ```
#[must_use]
pub fn sidereal_time_and_obliquity(
    ut1: JulianDay<Ut1>,
    tt: JulianDay<Tt>,
    longitude: Longitude,
) -> (f64, Obliquity) {
    let (record, mean, dpsi) = obliquity_parts(tt);
    let (uta, utb) = ut1.split();
    let (tta, ttb) = tt.split();
    let greenwich = normalise_deg(iau::gst06b_with(uta, utb, tta, ttb, mean, dpsi) * RAD2DEG);
    (normalise_deg(greenwich + longitude.get()), record)
}

/// Greenwich apparent sidereal time, degrees, from the UT1 instant (the
/// Earth's rotation) and the TT instant (the precession and nutation):
/// the IAU 2006 mean sidereal time plus the equation of the equinoxes
/// with the IAU 2006 mean obliquity and the IAU 2000B nutation, the
/// equinox-based expression of IERS Conventions 2010 (ERFA's `gst06a`
/// differs by the IAU 2000A nutation, under a milliarcsecond), so the
/// meridian agrees with the precession the frames are built with.
///
/// ```
/// use teistro_astro::sky::greenwich_sidereal_time_deg;
/// use teistro_astro::iau::{RAD2DEG, gst06b};
/// use teistro_core::quantity::{JulianDay, Tt, Ut1};
///
/// // ERFA's gst06b, in degrees.
/// let (ut1, tt) = (JulianDay::<Ut1>::literal(2_453_736.5), JulianDay::<Tt>::literal(2_453_736.5));
/// let expected = gst06b(2_453_736.5, 0.0, 2_453_736.5, 0.0) * RAD2DEG;
/// assert!((greenwich_sidereal_time_deg(ut1, tt) - expected).abs() < 1e-9);
/// // About 100.5° at 2006 January 1, 0h.
/// assert!((greenwich_sidereal_time_deg(ut1, tt) - 100.5).abs() < 0.1);
/// ```
#[must_use]
pub fn greenwich_sidereal_time_deg(ut1: JulianDay<Ut1>, tt: JulianDay<Tt>) -> f64 {
    let (uta, utb) = ut1.split();
    let (tta, ttb) = tt.split();
    normalise_deg(iau::gst06b(uta, utb, tta, ttb) * RAD2DEG)
}

/// The local mean midnight that begins the local mean day an instant
/// falls in, at a longitude: the instant whose local mean time (UT1 plus
/// four minutes a degree of longitude) is 0h. The day the panchanga, the
/// rise and set solver's `day` and the visibility scan all reckon by.
///
/// ```
/// use teistro_astro::sky::local_mean_midnight;
/// use teistro_core::quantity::{JulianDay, Longitude, Ut1};
///
/// // 2024-06-21 12:00 UT at Kathmandu (85.324° E): the local day began
/// // at 2024-06-20 18:18:42 UT.
/// let noon = JulianDay::<Ut1>::literal(2_460_483.0);
/// let midnight = local_mean_midnight(noon, Longitude::literal(85.324));
/// assert!((midnight.get() - (2_460_482.5 - 85.324 / 360.0)).abs() < 1e-9);
/// ```
#[must_use]
pub fn local_mean_midnight(at: JulianDay<Ut1>, longitude: Longitude) -> JulianDay<Ut1> {
    let offset = longitude.get() / 360.0;
    let local = at.get() + offset;
    let midnight_local = (local - 0.5).floor() + 0.5;
    JulianDay::try_new(midnight_local - offset).unwrap_or(at)
}

/// Local apparent sidereal time at a longitude, degrees.
///
/// ```
/// use teistro_astro::sky::sidereal_time_deg;
/// use teistro_core::quantity::{JulianDay, Longitude, Place, Tt, Ut1};
///
/// // ERFA's reference instant, 2006-01-15 21:24:37.5 UTC as UT1 and TT alike.
/// let ut1 = JulianDay::<Ut1>::literal(2_400_000.5 + 53_736.0);
/// let tt = JulianDay::<Tt>::literal(2_400_000.5 + 53_736.0);
/// let greenwich = sidereal_time_deg(ut1, tt, Longitude::literal(0.0));
/// // ERFA's `gst06a` at that instant, which the IAU 2000A nutation
/// // separates from the SDK's 2000B by 0.3 milliarcseconds.
/// assert!((greenwich - 1.754_166_137_675_019_159f64.to_degrees()).abs() < 3e-7);
/// ```
#[must_use]
pub fn sidereal_time_deg(ut1: JulianDay<Ut1>, tt: JulianDay<Tt>, longitude: Longitude) -> f64 {
    normalise_deg(greenwich_sidereal_time_deg(ut1, tt) + longitude.get())
}

/// Where an observer stands and how fast the Earth's rotation carries
/// them, in the frame the sky's own positions are in: the true equator
/// and equinox of date, astronomical units and astronomical units a day,
/// measured from the centre of the Earth.
///
/// ```
/// use teistro_astro::sky::observer;
/// use teistro_core::quantity::{JulianDay, Place, Tt, Ut1};
///
/// // On the equator the station moves about 465 m/s, 0.000269 au a day.
/// let place = Place::try_from_degrees(0.0, 0.0, 0.0)?;
/// let at = observer(place, JulianDay::<Ut1>::J2000, JulianDay::<Tt>::literal(2_451_545.0));
/// let speed = at.velocity_au_per_day.iter().map(|c| c * c).sum::<f64>().sqrt();
/// assert!((speed - 465.101 * 86_400.0 / 149_597_870_700.0).abs() < 1e-9);
/// // And accelerates towards the axis.
/// assert_eq!(at.acceleration_au_per_day2[2], 0.0);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observer {
    /// The station's geocentric position, astronomical units.
    pub position_au: Vector3,
    /// Its velocity, astronomical units a day.
    pub velocity_au_per_day: Vector3,
    /// Its acceleration, astronomical units a day squared. A station on
    /// a turning Earth is always accelerating towards the axis, and the
    /// aberration its velocity causes turns with it: two arcseconds a
    /// day, which is what a topocentric speed would be wrong by if this
    /// were left out.
    pub acceleration_au_per_day2: Vector3,
}

/// The observer at a place and an instant ([`Observer`]), from ERFA's
/// station routine on the WGS84 ellipsoid with Greenwich apparent
/// sidereal time for the rotation angle, so the answer is in the same
/// true equator and equinox of date as the positions it is subtracted
/// from.
///
/// The pole's coordinates and the TIO locator are passed as zero: the
/// SDK holds no Earth orientation parameters, and polar motion moves a
/// station by under fifteen metres, which turns the Moon's direction by
/// eight milliarcseconds and a planet's by less than a microarcsecond.
/// A consumer who has them can call [`iau::earth::pvtob`] with them.
///
/// ```
/// use teistro_astro::sky::observer;
/// use teistro_core::quantity::{JulianDay, Place, Tt, Ut1};
///
/// let place = Place::try_from_degrees(27.7172, 85.324, 1_400.0).expect("Kathmandu");
/// let at = observer(place, JulianDay::<Ut1>::J2000, JulianDay::<Tt>::literal(2_451_545.0));
/// // A station stands about an Earth radius out, 4.3e-5 astronomical units.
/// let radius = at.position_au.iter().map(|c| c * c).sum::<f64>().sqrt();
/// assert!((radius - 4.26e-5).abs() < 2e-7, "{radius}");
/// ```
#[must_use]
pub fn observer(place: Place, ut1: JulianDay<Ut1>, tt: JulianDay<Tt>) -> Observer {
    observer_at(place, greenwich_sidereal_time_deg(ut1, tt) * DEG2RAD)
}

/// [`observer`] at a Greenwich sidereal angle already reckoned, radians.
pub(crate) fn observer_at(place: Place, theta: f64) -> Observer {
    let pv = iau::earth::pvtob(
        place.longitude.get() * DEG2RAD,
        place.latitude.get() * DEG2RAD,
        place.altitude.get(),
        0.0,
        0.0,
        0.0,
        theta,
    );
    let position_au = pv[0].map(|m| m / iau::DAU);
    let turn = iau::earth::ROTATION_RATE * iau::DAYSEC;
    Observer {
        position_au,
        velocity_au_per_day: pv[1].map(|m| m * iau::DAYSEC / iau::DAU),
        // The rotation is rigid, so the acceleration is the centripetal
        // one about the polar axis and needs no differencing.
        acceleration_au_per_day2: [
            -turn * turn * position_au[0],
            -turn * turn * position_au[1],
            0.0,
        ],
    }
}

/// Where the Earth is and how fast, as the aberration needs it.
///
/// ```
/// use teistro_astro::sky::earth_at;
/// use teistro_core::quantity::{JulianDay, Tt, Ut1};
///
/// // Near perihelion in early January: 0.983 au, moving about 30 km/s.
/// let at = earth_at(JulianDay::<Tt>::literal(2_451_545.0));
/// assert!((at.sun_distance_au - 0.9833).abs() < 1e-3);
/// let speed = at.velocity_au_per_day.iter().map(|c| c * c).sum::<f64>().sqrt();
/// assert!((speed * 149_597_870.7 / 86_400.0 - 30.0).abs() < 0.5);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarthAt {
    /// The Earth's barycentric velocity in the true equator and equinox
    /// of date, astronomical units a day: the velocity the annual
    /// aberration is computed from.
    pub velocity_au_per_day: Vector3,
    /// The Sun's distance from the Earth, astronomical units, which the
    /// aberration's own gravitational term is divided by.
    pub sun_distance_au: f64,
    /// The Earth's heliocentric position in the true equator and equinox
    /// of date, astronomical units: the direction the Sun's light
    /// deflection is measured from.
    ///
    /// It is the same vector `sun_distance_au` is the length of, kept
    /// beside it because deflection needs the direction and aberration
    /// needs the length, and computing the state twice to get both would
    /// be two answers to one question.
    pub heliocentric_au: Vector3,
}

/// The Earth's barycentric velocity and the Sun's distance at an
/// instant.
///
/// `eraEpv00` answers in the celestial frame, so the IAU 2006
/// bias-precession matrix and the IAU 2000B nutation matrix carry it to
/// the frame the positions it is used with are in. It is the velocity
/// the annual aberration is computed from: the completion's topocentric
/// step takes that aberration off a provider's apparent direction before
/// displacing it and puts it back after, which is worth a third of an
/// arcsecond on the Moon and nothing on anything else
/// (`docs/03-design/topocentric-measured.md`, §2).
///
/// ```
/// use teistro_astro::sky::earth_at;
/// use teistro_core::quantity::{JulianDay, Tt};
///
/// let at = earth_at(JulianDay::<Tt>::literal(2_451_545.0));
/// // The Earth travels about 0.0172 astronomical units a day, and stood
/// // 0.983 astronomical units from the Sun at perihelion in 2000.
/// let speed = at.velocity_au_per_day.iter().map(|c| c * c).sum::<f64>().sqrt();
/// assert!((speed - 0.0172).abs() < 3e-4, "{speed}");
/// assert!((at.sun_distance_au - 0.9833).abs() < 1e-3, "{}", at.sun_distance_au);
/// ```
#[must_use]
pub fn earth_at(tt: JulianDay<Tt>) -> EarthAt {
    let (date1, date2) = tt.split();
    let state = iau::epv00::epv00(date1, date2);
    // The series itself, not the grid: this state is fitted by its own
    // Chebyshev segments ([`earth_at_fitted`]), which the grid's seams
    // every twelve hours would cost their 1e-11.
    let nutation = iau::nut00b(date1, date2);
    let to_of_date = iau::vector::rxr(
        &iau::apparent::numat(iau::obl06(date1, date2), nutation.dpsi, nutation.deps),
        &iau::p06::pmat06(date1, date2),
    );
    EarthAt {
        velocity_au_per_day: iau::vector::rxp(&to_of_date, &state.barycentric.velocity),
        sun_distance_au: iau::vector::pm(&state.heliocentric.position),
        heliocentric_au: iau::vector::rxp(&to_of_date, &state.heliocentric.position),
    }
}

/// The length of a segment [`earth_at_fitted`] fits, days: the longest
/// whose fit stays within the instant's own resolution, 1e-11 of the
/// velocity and the position (`tests`). Two days fit within 3.3e-12, four
/// within 7.1e-12, eight 1.9e-9 (`03-design/planet-fits.md` §2). Each
/// fit sums `eraEpv00` nine times, and in an almanac over the built-in
/// series that was a quarter of the time.
const EARTH_SEGMENT_DAYS: f64 = 4.0;

/// The values a segment of [`earth_at_fitted`] is fitted through.
const EARTH_NODES: usize = 9;

/// How many of the Earth's segments a thread's store grows to hold
/// ([`teistro_core::chebyshev::Segments::growing`]): 4,096 days,
/// eleven years. An almanac's rules look years around the days asked
/// (a year's festivals, its eras, the next eclipse), and a call over a
/// few days in 2026 asks the Earth from 2023 to 2027. At a fixed 256
/// slots each call evicted half of the last one's segments and fitted
/// them again: twenty calls took 2.01 s natively, and 0.89 s at 1,024
/// slots. The store starts at 256 and grows only when a segment would
/// evict another, so the most, 440 kB, is paid by a thread that asks
/// across years.
const EARTH_SLOTS: usize = 1_024;

thread_local! {
    /// The segments of the Earth's state this thread has fitted, from
    /// J2000: the velocity, then the heliocentric position.
    static EARTH: core::cell::RefCell<teistro_core::chebyshev::Segments<EARTH_NODES, 6>> =
        const {
            core::cell::RefCell::new(
                teistro_core::chebyshev::Segments::growing(
                    2_451_545.0,
                    EARTH_SEGMENT_DAYS,
                    teistro_core::chebyshev::SLOTS,
                    EARTH_SLOTS,
                ),
            )
        };
}

/// [`earth_at`], answered from a Chebyshev series fitted through nine of
/// its values over a four-day segment
/// ([`teistro_core::chebyshev::Segments`]).
///
/// `eraEpv00` is hundreds of terms with a cosine each, and the
/// completion asks for it at every instant it turns from geometric to
/// apparent: with a series provider that was most of an almanac's time.
/// The state is a smooth arc over four days — its shortest periods are the
/// Moon's pull on the Earth, a month, and the nutation's, five and a half
/// days — so the fit is within 1e-11 of the velocity and of the position,
/// measured in `tests`, which is the resolution of the instant itself and
/// a ten-millionth of a milliarcsecond of aberration.
/// The segments are a fixed grid from J2000, so an instant's answer is
/// the same bits whatever was asked before it.
///
/// ```
/// use teistro_astro::sky::{earth_at, earth_at_fitted};
/// use teistro_core::quantity::{JulianDay, Tt, Ut1};
///
/// let tt = JulianDay::<Tt>::literal(2_460_483.25);
/// let (exact, fitted) = (earth_at(tt), earth_at_fitted(tt));
/// assert!((exact.sun_distance_au - fitted.sun_distance_au).abs() < 1e-10);
/// assert!(exact.velocity_au_per_day.iter().zip(fitted.velocity_au_per_day).all(|(a, b)| (a - b).abs() < 1e-10));
/// ```
#[must_use]
pub fn earth_at_fitted(tt: JulianDay<Tt>) -> EarthAt {
    let state = |jd: f64| {
        let at = earth_at(JulianDay::<Tt>::literal(jd));
        let [vx, vy, vz] = at.velocity_au_per_day;
        let [hx, hy, hz] = at.heliocentric_au;
        [vx, vy, vz, hx, hy, hz]
    };
    let fitted = EARTH.with(|segments| segments.borrow_mut().at(tt.get(), state));
    let Some(([vx, vy, vz, hx, hy, hz], _)) = fitted else {
        return earth_at(tt);
    };
    let heliocentric_au = [hx, hy, hz];
    EarthAt {
        velocity_au_per_day: [vx, vy, vz],
        sun_distance_au: iau::vector::pm(&heliocentric_au),
        heliocentric_au,
    }
}

/// Rotates ecliptic longitude and latitude to right ascension and
/// declination with an obliquity, all degrees.
///
/// ```
/// use teistro_astro::sky::{Spherical, ecliptic_to_equatorial};
///
/// // The ecliptic's north pole stands at right ascension 270°, declination 90° less the obliquity.
/// let pole = ecliptic_to_equatorial(Spherical { lon_deg: 0.0, lat_deg: 89.999_999 }, 23.44);
/// assert!((pole.lat_deg - (90.0 - 23.44)).abs() < 1e-5 && (pole.lon_deg - 270.0).abs() < 1e-3);
/// ```
#[must_use]
pub fn ecliptic_to_equatorial(p: Spherical, obliquity_deg: f64) -> Spherical {
    ecliptic_to_equatorial_by(p, math::sin_cos(obliquity_deg * DEG2RAD))
}

/// [`ecliptic_to_equatorial`] with the obliquity's sine and cosine, for a
/// caller that turns several places by one obliquity.
pub(crate) fn ecliptic_to_equatorial_by(p: Spherical, (se, ce): (f64, f64)) -> Spherical {
    let (sl, cl) = math::sin_cos(p.lon_deg * DEG2RAD);
    let (sb, cb) = math::sin_cos(p.lat_deg * DEG2RAD);
    let ra = math::atan2(sl * ce - (sb / cb) * se, cl);
    let dec = math::asin(sb * ce + cb * se * sl);
    Spherical {
        lon_deg: normalise_deg(ra * RAD2DEG),
        lat_deg: dec * RAD2DEG,
    }
}

/// Rotates right ascension and declination to ecliptic longitude and
/// latitude with an obliquity, all degrees.
///
/// ```
/// use teistro_astro::sky::{Spherical, ecliptic_to_equatorial, equatorial_to_ecliptic};
///
/// let star = Spherical { lon_deg: 201.3, lat_deg: -11.2 };
/// let back = equatorial_to_ecliptic(ecliptic_to_equatorial(star, 23.44), 23.44);
/// assert!((back.lon_deg - star.lon_deg).abs() < 1e-9 && (back.lat_deg - star.lat_deg).abs() < 1e-9);
/// ```
#[must_use]
pub fn equatorial_to_ecliptic(p: Spherical, obliquity_deg: f64) -> Spherical {
    equatorial_to_ecliptic_by(p, math::sin_cos(obliquity_deg * DEG2RAD))
}

/// [`equatorial_to_ecliptic`] with the obliquity's sine and cosine, for a
/// caller that turns several places by one obliquity.
pub(crate) fn equatorial_to_ecliptic_by(p: Spherical, (se, ce): (f64, f64)) -> Spherical {
    let (sa, ca) = math::sin_cos(p.lon_deg * DEG2RAD);
    let (sd, cd) = math::sin_cos(p.lat_deg * DEG2RAD);
    let lon = math::atan2(sa * ce + (sd / cd) * se, ca);
    let lat = math::asin(sd * ce - cd * se * sa);
    Spherical {
        lon_deg: normalise_deg(lon * RAD2DEG),
        lat_deg: lat * RAD2DEG,
    }
}

/// The geometric altitude of a body's centre above the horizon, degrees,
/// read from a chart's own angles rather than a clock: its ecliptic
/// position, the midheaven's longitude and the obliquity they share, all
/// of one date and one equinox, and the observer's latitude.
///
/// The midheaven stands on the meridian, so its right ascension is the
/// sidereal time the chart was cast for, and a body's hour angle is the
/// difference. Nothing here refracts or lifts a limb: zero is the true
/// horizon, which inside the polar circles is not the Ascendant's.
///
/// ```
/// use teistro_astro::sky::{Spherical, altitude_by_midheaven_deg};
///
/// // A body on the midheaven of the equator culminates at the zenith less
/// // its declination: the March equinox point, overhead.
/// let point = Spherical { lon_deg: 0.0, lat_deg: 0.0 };
/// assert!((altitude_by_midheaven_deg(point, 0.0, 23.44, 0.0) - 90.0).abs() < 1e-9);
/// // Six hours on, it sets.
/// assert!(altitude_by_midheaven_deg(point, 90.0, 23.44, 0.0).abs() < 1e-9);
/// ```
#[must_use]
pub fn altitude_by_midheaven_deg(
    body: Spherical,
    midheaven_deg: f64,
    obliquity_deg: f64,
    latitude_deg: f64,
) -> f64 {
    let at = ecliptic_to_equatorial(body, obliquity_deg);
    let meridian = ecliptic_to_equatorial(
        Spherical {
            lon_deg: midheaven_deg,
            lat_deg: 0.0,
        },
        obliquity_deg,
    );
    let hour_angle = (meridian.lon_deg - at.lon_deg) * DEG2RAD;
    let (sd, cd) = math::sin_cos(at.lat_deg * DEG2RAD);
    let (sp, cp) = math::sin_cos(latitude_deg * DEG2RAD);
    math::asin((sp * sd + cp * cd * math::cos(hour_angle)).clamp(-1.0, 1.0)) * RAD2DEG
}

/// The apparent geocentric equatorial position of a body: what an
/// observer's horizon is reckoned against.
///
/// ```
/// # use teistro_astro::completion::Completion;
/// # use teistro_astro::delta_t::DeltaTModel;
/// # use teistro_core::quantity::{JulianDay, Ut1};
/// # use teistro_core::settings::OverridePolicy;
/// # use teistro_port_ephemeris::{Body, TestProvider};
/// #
/// # let provider = TestProvider::new();
/// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
///
/// use teistro_astro::sky::ApparentPositions;
///
/// // The test provider's analytic Sun at the June solstice of 2024: within
/// // a tenth of a degree of the obliquity north, at its fixed one au.
/// let sun = sky.apparent(Body::Sun, JulianDay::<Ut1>::literal(2_460_483.4))?;
/// assert!((sun.dec_deg - 23.44).abs() < 0.1);
/// assert_eq!(sun.distance_au, 1.0);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Apparent {
    /// Right ascension, degrees, of date.
    pub ra_deg: f64,
    /// Declination, degrees, of date.
    pub dec_deg: f64,
    /// Distance from the Earth's centre, astronomical units.
    pub distance_au: f64,
}

/// A source of apparent geocentric equatorial positions of date: the
/// frame completion over a provider, or a classical model.
///
/// ```
/// # use teistro_astro::completion::Completion;
/// # use teistro_astro::delta_t::DeltaTModel;
/// # use teistro_core::quantity::{JulianDay, Ut1};
/// # use teistro_core::settings::OverridePolicy;
/// # use teistro_port_ephemeris::{Body, TestProvider};
/// #
/// # let provider = TestProvider::new();
/// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
///
/// use teistro_astro::sky::ApparentPositions;
///
/// // A grid answers what one instant at a time answers, to the bit.
/// let instants: Vec<JulianDay<Ut1>> = (0..3).map(|d| JulianDay::literal(2_460_000.5 + f64::from(d))).collect();
/// let mut grid = Vec::new();
/// sky.apparent_many(Body::Moon, &instants, &mut grid)?;
/// for (at, row) in instants.iter().zip(&grid) {
///     assert_eq!(*row, sky.apparent(Body::Moon, *at)?);
/// }
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
pub trait ApparentPositions: Send + Sync {
    /// The body's apparent position at a UT1 instant.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::quantity::{JulianDay, Ut1};
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::{Body, TestProvider};
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::sky::ApparentPositions;
    ///
    /// // The Moon on the equator of date: a declination within the Moon's reach.
    /// let moon = sky.apparent(Body::Moon, JulianDay::<Ut1>::J2000)?;
    /// assert!(moon.dec_deg.abs() < 29.0 && (0.0..360.0).contains(&moon.ra_deg));
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// An instant the source cannot answer for.
    fn apparent(&self, body: Body, ut1: JulianDay<Ut1>) -> Result<Apparent, Error>;

    /// The body's apparent position at **many instants at once**, written
    /// into `out` in the order asked.
    ///
    /// A horizon search's scan walks its window in fixed steps and knows
    /// every instant it will visit before it visits the first, so a
    /// source that can answer a grid in one request does so here; the
    /// default reads them one at a time, as every source did before this
    /// existed.
    ///
    /// **The contract an override takes on** is the one
    /// [`crate::events::Longitudes::longitudes_and_speeds`] takes: the
    /// grid answers what the walk would have answered, value for value,
    /// to the bit. A source whose grid disagreed with its own scalar
    /// reading would move every rise and set the SDK publishes and
    /// nothing would say so.
    ///
    /// `out` is cleared first, and is a buffer rather than a return so
    /// that a scan reuses one allocation across its chunks.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::quantity::{JulianDay, Ut1};
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::{Body, TestProvider};
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::sky::ApparentPositions;
    ///
    /// let hours: Vec<JulianDay<Ut1>> = (0..6).map(|h| JulianDay::literal(2_451_545.0 + f64::from(h) / 24.0)).collect();
    /// let mut grid = Vec::new();
    /// sky.apparent_many(Body::Sun, &hours, &mut grid)?;
    /// // The grid answers the walk, to the bit.
    /// for (at, place) in hours.iter().zip(&grid) {
    ///     assert_eq!(*place, sky.apparent(Body::Sun, *at)?);
    /// }
    /// # Ok::<(), teistro_core::error::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// An instant the source cannot answer for.
    fn apparent_many(
        &self,
        body: Body,
        ut1: &[JulianDay<Ut1>],
        out: &mut Vec<Apparent>,
    ) -> Result<(), Error> {
        out.clear();
        out.reserve(ut1.len());
        for at in ut1 {
            out.push(self.apparent(body, *at)?);
        }
        Ok(())
    }

    /// The source's name for provenance stamps.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::quantity::{JulianDay, Ut1};
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::{Body, TestProvider};
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::sky::ApparentPositions;
    ///
    /// assert!(ApparentPositions::describe(&sky).starts_with("test-provider"));
    /// ```
    fn describe(&self) -> String;

    /// The engine's own search for a rise or a set, when the policy lets
    /// it answer one (the rise and set override): `None` to have the
    /// SDK's solver search, as every source but an engine's does.
    ///
    /// A source answering it keeps the request's horizon, its model
    /// included; it answers with its own conventions, which it stamps on
    /// the request in place of the solver's.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Ut1};
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::{Body, Conventions, Horizon, HorizonEventKind, HorizonRequest, TestProvider};
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::PreferNative, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::sky::ApparentPositions;
    ///
    /// let request = HorizonRequest {
    ///     body: Body::Sun,
    ///     kind: HorizonEventKind::Rise,
    ///     place: Place::new(Latitude::literal(27.7), Longitude::literal(85.3), Altitude::literal(1400.0)),
    ///     from: JulianDay::<Ut1>::J2000,
    ///     window_days: 1.0,
    ///     horizon: Horizon::UPPER_LIMB_REFRACTION,
    ///     conventions: Conventions::STANDARD,
    /// };
    /// // The test provider declares no override: the SDK's solver searches.
    /// assert!(sky.native_horizon_event(&request).is_none());
    /// ```
    fn native_horizon_event(
        &self,
        request: &HorizonRequest,
    ) -> Option<Result<Option<JulianDay<Ut1>>, Error>> {
        let _ = request;
        None
    }

    /// The instants the source answers, UT1 (SR-136, C2242): a horizon
    /// search is cut to them rather than reading past an end.
    /// Unbounded unless the source says otherwise.
    ///
    /// ```
    /// # use teistro_astro::completion::Completion;
    /// # use teistro_astro::delta_t::DeltaTModel;
    /// # use teistro_core::settings::OverridePolicy;
    /// # use teistro_port_ephemeris::TestProvider;
    /// #
    /// # let provider = TestProvider::new();
    /// # let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
    ///
    /// use teistro_astro::sky::ApparentPositions;
    ///
    /// assert_eq!(ApparentPositions::coverage(&sky), sky.coverage());
    /// ```
    fn coverage(&self) -> Coverage {
        Coverage::UNBOUNDED
    }
}

impl<S: ApparentPositions + ?Sized> ApparentPositions for &S {
    fn coverage(&self) -> Coverage {
        (**self).coverage()
    }

    fn native_horizon_event(
        &self,
        request: &HorizonRequest,
    ) -> Option<Result<Option<JulianDay<Ut1>>, Error>> {
        (**self).native_horizon_event(request)
    }

    fn apparent(&self, body: Body, ut1: JulianDay<Ut1>) -> Result<Apparent, Error> {
        (**self).apparent(body, ut1)
    }

    fn describe(&self) -> String {
        (**self).describe()
    }
    fn apparent_many(
        &self,
        body: Body,
        ut1: &[JulianDay<Ut1>],
        out: &mut Vec<Apparent>,
    ) -> Result<(), Error> {
        (**self).apparent_many(body, ut1, out)
    }
}

/// The equation of time at a UT1 instant, seconds: apparent solar time less
/// mean solar time, from the Greenwich apparent sidereal time and the Sun's
/// apparent right ascension in `sky`. Positive when the sundial is ahead
/// of the clock (about +16.4 minutes in early November, −14.2 in
/// mid-February).
///
/// ```
/// use teistro_astro::sky::equation_of_time_seconds;
/// use teistro_astro::{Completion, DeltaTModel};
/// use teistro_core::quantity::{JulianDay, Ut1};
/// use teistro_core::settings::OverridePolicy;
/// use teistro_port_ephemeris::TestProvider;
///
/// let provider = TestProvider::new();
/// let sky = Completion::new(&provider, OverridePolicy::SdkOnly, DeltaTModel::TableThenModel);
/// let e = equation_of_time_seconds(&sky, JulianDay::<Ut1>::J2000, DeltaTModel::TableThenModel).expect("the Sun");
/// assert!(e.abs() < 17.0 * 60.0);
/// ```
///
/// # Errors
///
/// The sky's error for the Sun, or a Delta T model that cannot answer.
pub fn equation_of_time_seconds(
    sky: &dyn ApparentPositions,
    ut1: JulianDay<Ut1>,
    delta_t_model: DeltaTModel,
) -> Result<f64, Error> {
    let tt = tt_from_ut1(ut1, &delta_t(ut1, delta_t_model)?);
    let sidereal = greenwich_sidereal_time_deg(ut1, tt);
    // The hour angle of the mean Sun at Greenwich: the time since midnight.
    let since_midnight_deg = (ut1.get() + 0.5).rem_euclid(1.0) * 360.0;
    let sun = sky.apparent(Body::Sun, ut1)?;
    // The true Sun's hour angle less the mean Sun's, folded to a half turn,
    // at four minutes a degree.
    let apart_deg = difference_deg(sidereal - sun.ra_deg, since_midnight_deg + 180.0);
    Ok(apart_deg * 240.0)
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::panic, clippy::unwrap_used, reason = "tests fail by panicking")]

    use teistro_core::angle::difference_deg;

    use super::*;

    /// The fitted Earth against `eraEpv00` itself at instants spread over
    /// 1800 to 2400, seams included: the velocity and the heliocentric
    /// position within 1e-11 of their size, and the Sun's distance with
    /// them. The bound is the instant's own: a Julian day is an `f64`
    /// good to 40 microseconds, in which the velocity turns by 8e-12.
    #[test]
    fn the_fitted_earth_is_the_series_to_a_part_in_a_hundred_billion() {
        let (mut velocity, mut position) = (0.0_f64, 0.0_f64);
        for i in 0..4_000 {
            let jd = 2_378_497.0 + f64::from(i) * 54.789_123;
            for at in [jd, jd.floor() + 0.5] {
                let tt = JulianDay::<Tt>::literal(at);
                let (exact, fitted) = (earth_at(tt), earth_at_fitted(tt));
                let off = |a: Vector3, b: Vector3| {
                    iau::vector::pm(&[a[0] - b[0], a[1] - b[1], a[2] - b[2]]) / iau::vector::pm(&a)
                };
                velocity = velocity.max(off(exact.velocity_au_per_day, fitted.velocity_au_per_day));
                position = position.max(off(exact.heliocentric_au, fitted.heliocentric_au));
                let distance = (exact.sun_distance_au - fitted.sun_distance_au).abs();
                assert!(distance < 1e-12, "the Sun's distance at {at}: {distance}");
            }
        }
        assert!(velocity < 1e-11, "the velocity, {velocity}");
        assert!(position < 1e-11, "the position, {position}");
    }

    /// How long the Earth's segments can be: the fit of [`earth_at`] on
    /// segments of 2 to 32 days against the series, as the test above
    /// measures it. A measurement for `03-design/planet-fits.md`, run with
    /// `--ignored --nocapture`.
    #[test]
    #[ignore = "a measurement for the design page, not a check"]
    #[expect(clippy::print_stdout, reason = "it prints the table the page records")]
    fn the_earth_against_segment_length() {
        for length in [2.0, 4.0, 8.0, 16.0, 32.0] {
            let mut store: teistro_core::chebyshev::Segments<EARTH_NODES, 6> =
                teistro_core::chebyshev::Segments::new(2_451_545.0, length);
            let (mut velocity, mut position) = (0.0_f64, 0.0_f64);
            for i in 0..8_000 {
                let jd = 2_378_497.0 + f64::from(i) * 27.394_561;
                let exact = earth_at(JulianDay::<Tt>::literal(jd));
                let ([vx, vy, vz, hx, hy, hz], _) = store
                    .at(jd, |at| {
                        let e = earth_at(JulianDay::<Tt>::literal(at));
                        let ([vx, vy, vz], [hx, hy, hz]) =
                            (e.velocity_au_per_day, e.heliocentric_au);
                        [vx, vy, vz, hx, hy, hz]
                    })
                    .unwrap();
                let off = |a: Vector3, b: Vector3| {
                    iau::vector::pm(&[a[0] - b[0], a[1] - b[1], a[2] - b[2]]) / iau::vector::pm(&a)
                };
                velocity = velocity.max(off(exact.velocity_au_per_day, [vx, vy, vz]));
                position = position.max(off(exact.heliocentric_au, [hx, hy, hz]));
            }
            println!("| {length} | {velocity:.1e} | {position:.1e} |");
        }
    }

    #[test]
    fn rotation_round_trips_and_keeps_the_ecliptic_pole() {
        let eps = obliquity(JulianDay::literal(2_460_000.5)).true_deg;
        for (lon, lat) in [(0.0, 0.0), (123.456, -5.5), (359.9, 4.2), (270.0, 60.0)] {
            let eq = ecliptic_to_equatorial(
                Spherical {
                    lon_deg: lon,
                    lat_deg: lat,
                },
                eps,
            );
            let back = equatorial_to_ecliptic(eq, eps);
            assert!(
                difference_deg(back.lon_deg, lon).abs() < 1e-11,
                "{lon} {}",
                back.lon_deg
            );
            assert!((back.lat_deg - lat).abs() < 1e-11);
        }
        let pole = ecliptic_to_equatorial(
            Spherical {
                lon_deg: 90.0,
                lat_deg: 0.0,
            },
            eps,
        );
        assert!((pole.lat_deg - eps).abs() < 1e-11);
    }

    #[test]
    fn sidereal_time_advances_a_degree_in_four_minutes() {
        let ut1 = JulianDay::<Ut1>::literal(2_451_545.0);
        let tt = JulianDay::<Tt>::literal(2_451_545.0 + 64.184 / 86_400.0);
        let now = sidereal_time_deg(ut1, tt, Longitude::literal(85.324));
        let later = sidereal_time_deg(
            ut1.plus_days(4.0 / 1440.0).unwrap(),
            tt.plus_days(4.0 / 1440.0).unwrap(),
            Longitude::literal(85.324),
        );
        let advance = difference_deg(later, now);
        assert!((advance - 1.002_738).abs() < 1e-4, "{advance}");
        // Greenwich at J2000.0: GMST 280.46°, the textbook value.
        let greenwich = greenwich_sidereal_time_deg(ut1, tt);
        assert!((greenwich - 280.46).abs() < 0.01, "{greenwich}");
    }
}
