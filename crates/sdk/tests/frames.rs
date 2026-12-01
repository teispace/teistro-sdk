//! The frame knobs over the built-in ephemeris (SR-111,
//! `03-design/frame-knobs.md` §6): a heliocentric place from the
//! completion, J2000 against the equinox of date, and mean planets.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "tests fail by panicking"
)]

use teistro::{Context, Ephemeris};
use teistro_astro::mean_planets::mean_longitude;
use teistro_core::quantity::{JulianDay, Tt};
use teistro_port_ephemeris::{
    Body, Centre, Corrections, Equinox, Frame, PositionRequest, TimeScale,
};

fn context() -> Context {
    Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("the built-in ephemeris")
}

/// A year of instants from 2024, every ten days.
fn year() -> Vec<f64> {
    (0..37).map(|i| 2_460_310.5 + 10.0 * f64::from(i)).collect()
}

const GEOMETRIC: Frame = Frame {
    corrections: Corrections::GEOMETRIC,
    ..Frame::CANONICAL
};

#[test]
fn a_heliocentric_venus_keeps_her_orbit() {
    // Venus's orbit is the roundest: 0.718 to 0.728 au from the Sun,
    // while from the Earth she stands 0.26 to 1.74 au away.
    let sdk = context();
    let jds = year();
    let frame = Frame {
        centre: Centre::Heliocentric,
        ..GEOMETRIC
    };
    let mut request = PositionRequest::new(&jds, TimeScale::Tt, &[Body::Venus, Body::Mars], frame);
    request.speeds = true;
    let answer = sdk.positions(&request).expect("a heliocentric grid").value;
    let columns = &answer.columns;
    for (i, dist) in columns.dist.iter().enumerate() {
        if i % 2 == 0 {
            assert!((0.717..0.729).contains(dist), "Venus {dist}");
        } else {
            assert!((1.38..1.67).contains(dist), "Mars {dist}");
        }
    }
    // Seen from the Sun a planet never runs backwards.
    assert!(columns.lon_speed.iter().all(|speed| *speed > 0.0));
    // An apparent heliocentric place is refused, not guessed.
    let apparent = PositionRequest::new(
        &jds,
        TimeScale::Tt,
        &[Body::Venus],
        Frame::CANONICAL.with_centre(Centre::Heliocentric),
    );
    assert!(sdk.positions(&apparent).is_err());
}

#[test]
fn j2000_stands_behind_the_equinox_of_date_by_the_precession() {
    // From J2000 to 2024 the equinox has moved 24 years of general
    // precession, 50.29″ a year: 0.335°.
    let sdk = context();
    let jds = [2_460_310.5];
    let bodies = [Body::Sun, Body::Mars];
    let of_date = sdk
        .positions(&PositionRequest::new(
            &jds,
            TimeScale::Tt,
            &bodies,
            GEOMETRIC,
        ))
        .unwrap()
        .value;
    for corrections in [
        Corrections::GEOMETRIC,
        Corrections {
            nutation: false,
            ..Corrections::APPARENT
        },
    ] {
        let fixed = Frame {
            equinox: Equinox::J2000,
            corrections,
            ..GEOMETRIC
        };
        let j2000 = sdk
            .positions(&PositionRequest::new(&jds, TimeScale::Tt, &bodies, fixed))
            .unwrap()
            .value;
        let date = if corrections == Corrections::GEOMETRIC {
            of_date.columns.lon.clone()
        } else {
            let mean_apparent = Frame {
                corrections,
                ..GEOMETRIC
            };
            sdk.positions(&PositionRequest::new(
                &jds,
                TimeScale::Tt,
                &bodies,
                mean_apparent,
            ))
            .unwrap()
            .value
            .columns
            .lon
        };
        for (fixed, of_date) in j2000.columns.lon.iter().zip(&date) {
            let moved = (of_date - fixed).rem_euclid(360.0);
            assert!((0.330..0.340).contains(&moved), "{corrections:?}: {moved}");
        }
    }
}

#[test]
fn a_mean_sun_stands_within_the_equation_of_centre_of_the_true_one() {
    // The equation of centre is at most 1.92°: the mean Sun never stands
    // farther from the true one, and does reach 1.9° in a year.
    let sdk = context();
    let jds = year();
    let frame = Frame {
        corrections: Corrections {
            nutation: false,
            ..Corrections::GEOMETRIC
        },
        ..Frame::CANONICAL
    };
    let request = PositionRequest::new(&jds, TimeScale::Tt, &[Body::Sun], frame);
    let true_sun = sdk.positions(&request).unwrap().value.columns.lon;
    let mut widest: f64 = 0.0;
    for (jd, sun) in jds.iter().zip(&true_sun) {
        let (mean, _) = mean_longitude(Body::Sun, JulianDay::<Tt>::literal(*jd)).unwrap();
        let apart = (mean - sun + 180.0).rem_euclid(360.0) - 180.0;
        assert!(apart.abs() < 1.93, "{jd}: {apart}");
        widest = widest.max(apart.abs());
    }
    assert!(widest > 1.85, "{widest}");
}
