//! Mean planets (SR-111c, `03-design/frame-knobs.md` §4): each body's
//! **mean longitude** on the mean equinox of date, with no equation of
//! centre and no perturbation.
//!
//! The planets are the IERS Conventions 2003's statement of Simon et al.
//! 1994 (A&A 282, 663): a J2000 mean longitude linear in time
//! ([`iau::fame03`] to [`iau::fane03`]) carried to the equinox of date by
//! the general precession in longitude ([`iau::fapa03`]). The Sun is the
//! Earth's mean longitude and half a turn. The Moon is Delaunay's
//! `L = F + Ω`, whose arguments are of date already. Mercury and Venus
//! take the mean Sun, as the Indian texts give the inferior planets their
//! madhyama and as the cheshta bala reads them (C2435): their own
//! heliocentric mean motion is not the mean place a text means.
//!
//! ```
//! use teistro_astro::mean_planets::mean_longitude;
//! use teistro_core::quantity::{JulianDay, Tt};
//! use teistro_port_ephemeris::Body;
//!
//! let j2000 = JulianDay::<Tt>::literal(2_451_545.0);
//! let (sun, rate) = mean_longitude(Body::Sun, j2000).unwrap();
//! // The mean Sun of J2000, 280.46646°, at 0.9856° a day.
//! assert!((sun - 280.466_457).abs() < 1e-5 && (rate - 0.985_647_36).abs() < 1e-8);
//! // Mercury's madhyama is the mean Sun's.
//! assert_eq!(mean_longitude(Body::Mercury, j2000), Some((sun, rate)));
//! // A node keeps its own setting.
//! assert_eq!(mean_longitude(Body::MeanNode, j2000), None);
//! ```

use teistro_core::angle::normalise_deg;
use teistro_core::quantity::{JulianDay, Tt};
use teistro_port_ephemeris::Body;

use crate::iau;

/// Days in a Julian century.
const DAYS_PER_CENTURY: f64 = 36_525.0;

/// Arcseconds in a degree.
const ARCSEC_PER_DEG: f64 = 3_600.0;

/// A body's mean longitude on the mean equinox of date, degrees, and its
/// rate, degrees a day; `None` for a body with no mean place here (Pluto,
/// the nodes and the apogees: the nodes keep `frame.node`).
///
/// ```
/// use teistro_astro::mean_planets::mean_longitude;
/// use teistro_core::quantity::{JulianDay, Tt};
/// use teistro_port_ephemeris::Body;
///
/// // Mercury and Venus keep the mean Sun, 280.46° at J2000, about 0.9856° a day.
/// let sun = mean_longitude(Body::Sun, JulianDay::<Tt>::J2000).ok_or("a mean place")?;
/// assert!((sun.0 - 280.46).abs() < 0.01 && (sun.1 - 0.9856).abs() < 1e-4, "{sun:?}");
/// assert_eq!(mean_longitude(Body::Venus, JulianDay::<Tt>::J2000), Some(sun));
/// assert_eq!(mean_longitude(Body::Pluto, JulianDay::<Tt>::J2000), None);
/// # Ok::<(), &str>(())
/// ```
#[must_use]
pub fn mean_longitude(body: Body, tt: JulianDay<Tt>) -> Option<(f64, f64)> {
    let t = (tt.get() - 2_451_545.0) / DAYS_PER_CENTURY;
    let (argument, per_century, turn): (fn(f64) -> f64, f64, f64) = match body {
        Body::Moon => return Some(moon(t)),
        // The mean Sun: the Earth's mean longitude and half a turn.
        Body::Sun | Body::Mercury | Body::Venus => (iau::fae03, 628.307_584_999_1, 180.0),
        Body::Mars => (iau::fama03, 334.061_242_670_0, 0.0),
        Body::Jupiter => (iau::faju03, 52.969_096_264_1, 0.0),
        Body::Saturn => (iau::fasa03, 21.329_910_496_0, 0.0),
        Body::Uranus => (iau::faur03, 7.478_159_856_7, 0.0),
        Body::Neptune => (iau::fane03, 3.813_303_563_8, 0.0),
        _ => return None,
    };
    // `p_A` = 0.024 381 750 t + 0.000 005 386 91 t² radians.
    let precession_rate = 2.0f64.mul_add(0.000_005_386_91 * t, 0.024_381_750);
    let longitude = (argument(t) + iau::fapa03(t)).to_degrees() + turn;
    let rate = (per_century + precession_rate).to_degrees() / DAYS_PER_CENTURY;
    Some((normalise_deg(longitude), rate))
}

/// The Moon's mean longitude `F + Ω` and its rate, from the two
/// polynomials' own derivatives (arcseconds a century).
fn moon(t: f64) -> (f64, f64) {
    let longitude = (iau::faf03(t) + iau::faom03(t)).to_degrees();
    let f_rate = 1_739_527_262.847_8
        + t * (2.0 * -12.751_2 + t * (3.0 * -0.001_037 + t * 4.0 * 0.000_004_17));
    let node_rate =
        -6_962_890.543_1 + t * (2.0 * 7.472_2 + t * (3.0 * 0.007_702 + t * 4.0 * -0.000_059_39));
    let rate = (f_rate + node_rate) / ARCSEC_PER_DEG / DAYS_PER_CENTURY;
    (normalise_deg(longitude), rate)
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests fail by panicking")]

    use super::*;

    #[test]
    fn the_rates_are_the_longitudes_own() {
        // Each rate is the central difference of its longitude, to a part
        // in a million: a polynomial and its derivative cannot disagree.
        let at = |jd: f64| JulianDay::<Tt>::literal(jd);
        for body in [
            Body::Sun,
            Body::Moon,
            Body::Mars,
            Body::Jupiter,
            Body::Saturn,
            Body::Uranus,
            Body::Neptune,
        ] {
            for jd in [2_415_020.5, 2_451_545.0, 2_488_069.5] {
                let (_, rate) = mean_longitude(body, at(jd)).unwrap();
                let (behind, _) = mean_longitude(body, at(jd - 0.5)).unwrap();
                let (ahead, _) = mean_longitude(body, at(jd + 0.5)).unwrap();
                let moved = (ahead - behind).rem_euclid(360.0);
                assert!(
                    (moved - rate).abs() < 1e-6 * rate.abs().max(1.0),
                    "{body:?} {jd}: {moved} {rate}"
                );
            }
        }
    }

    #[test]
    fn the_mean_moon_and_planets_stand_where_the_mean_elements_put_them() {
        // Meeus, Astronomical Algorithms, ch. 47 and 31: the mean Moon at
        // J2000 is 218.3164477°, Mars's mean longitude 355.433°, both on
        // the mean equinox of date. Meeus's Moon is Chapront's ELP
        // constant; Simon et al.'s `F + Ω` stands 0.71″ from it
        // (218.3166456°), two theories' epochs, not an error.
        let j2000 = JulianDay::<Tt>::literal(2_451_545.0);
        let (moon, rate) = mean_longitude(Body::Moon, j2000).unwrap();
        assert!((moon - 218.316_447_7).abs() < 2.5e-4, "{moon}");
        assert!((rate - 13.176_396_5).abs() < 1e-6, "{rate}");
        let (mars, _) = mean_longitude(Body::Mars, j2000).unwrap();
        assert!((mars - 355.433).abs() < 1e-3, "{mars}");
        assert_eq!(mean_longitude(Body::Pluto, j2000), None);
    }
}
