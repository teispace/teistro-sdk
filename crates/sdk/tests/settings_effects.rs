//! The frame knobs' effect notes, measured (SR-110,
//! `03-design/settings-and-profiles.md` §3.5): each note's number is
//! what the built-in ephemeris gives over 1900 to 2100, sampled every
//! 3.1 days (a step that walks through every hour of the day and every
//! phase of the Moon). The measurement takes a minute and a half in a
//! release build, so it is ignored by default and run as
//! `cargo test --release -p teistro --test settings_effects -- --ignored`;
//! what always runs is a coarse sample held under each note's bound.
#![cfg(feature = "builtin-ephemeris")]
#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "tests fail by panicking"
)]
#![allow(
    clippy::print_stdout,
    reason = "a measurement prints what it measured, for the note it backs"
)]

use teistro::{Context, Ephemeris};
use teistro_astro::{DeltaTModel, delta_t};
use teistro_core::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Ut1, Utc};
use teistro_core::settings::{KNOB_EFFECTS, KnobEffect};
use teistro_panchanga::almanac::MOST_ANGLE_INSTANTS;
use teistro_port_ephemeris::{Body, Centre, Corrections, Frame, PositionRequest, TimeScale};

/// `knob`'s row of the effect table settings.explain reports.
fn row(knob: &str) -> &'static KnobEffect {
    KNOB_EFFECTS
        .iter()
        .find(|effect| effect.knob == knob)
        .unwrap_or_else(|| panic!("{knob} has no row in KNOB_EFFECTS"))
}

/// Whether a measurement is its table row, to a hundredth of the row.
fn holds(knob: &str, typical: f64, largest: f64) {
    let effect = row(knob);
    let near = |measured: f64, declared: f64| (measured - declared).abs() <= declared / 100.0;
    assert!(
        near(typical, effect.typical) && near(largest, effect.largest),
        "{knob}: measured {typical} and {largest}, the table says {} and {}",
        effect.typical,
        effect.largest
    );
}

/// 1900 to 2100 every `step` days.
fn instants(step: f64) -> Vec<f64> {
    let (first, last) = (2_415_020.5, 2_488_069.5);
    core::iter::successors(Some(first), |jd| {
        Some(jd + step).filter(|next| *next < last)
    })
    .collect()
}

/// The measurement's step.
const FINE: f64 = 3.1;
/// The step of the sample that always runs.
const COARSE: f64 = 61.3;

fn context() -> Context {
    Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .build()
        .expect("the built-in ephemeris")
}

/// The longitudes of `bodies` at every instant, in `frame`.
fn longitudes(
    sdk: &Context,
    jds: &[f64],
    bodies: &[Body],
    frame: Frame,
    at: Option<Place>,
) -> Vec<f64> {
    let mut request = PositionRequest::new(jds, TimeScale::Ut1, bodies, frame);
    request.observer = at;
    sdk.positions(&request)
        .expect("the built-in sky")
        .value
        .columns
        .lon
}

/// Every separation in longitude, in degrees, between two grids, for
/// one body of `bodies`.
fn separations(a: &[f64], b: &[f64], body: usize, bodies: usize) -> Vec<f64> {
    a.iter()
        .zip(b)
        .enumerate()
        .filter(|(i, _)| i % bodies == body)
        .map(|(_, (x, y))| {
            let d = (x - y).rem_euclid(360.0);
            d.min(360.0 - d)
        })
        .collect()
}

/// The largest separation in longitude, in degrees, between two grids.
fn largest(a: &[f64], b: &[f64], body: usize, bodies: usize) -> f64 {
    separations(a, b, body, bodies)
        .into_iter()
        .fold(0.0, f64::max)
}

/// The typical separation: the median, in degrees (SR-117's `typical`).
fn typical(a: &[f64], b: &[f64], body: usize, bodies: usize) -> f64 {
    let mut all = separations(a, b, body, bodies);
    all.sort_by(f64::total_cmp);
    all[all.len() / 2]
}

/// The true node's largest and typical distance from the mean one,
/// arcminutes.
fn node(step: f64) -> (f64, f64) {
    let sdk = context();
    let jds = instants(step);
    let both = longitudes(
        &sdk,
        &jds,
        &[Body::MeanNode, Body::TrueNode],
        Frame::CANONICAL,
        None,
    );
    let mean: Vec<f64> = both.iter().step_by(2).copied().collect();
    let true_node: Vec<f64> = both.iter().skip(1).step_by(2).copied().collect();
    (
        largest(&mean, &true_node, 0, 1) * 60.0,
        typical(&mean, &true_node, 0, 1) * 60.0,
    )
}

/// `frame.node`: the true node stands up to 1°58′ from the mean one
/// (measured 117.96′).
#[test]
#[ignore = "a measurement: a minute in a release build"]
fn the_true_node_stands_up_to_two_degrees_from_the_mean() {
    let (arcmin, typical) = node(FINE);
    println!("frame.node: largest {arcmin:.2}′ typical {typical:.2}′");
    holds("frame.node", typical, arcmin);
    assert!(
        (117.0..=118.0).contains(&arcmin),
        "{arcmin}′, the note says up to 1°58′"
    );
}

/// `frame.positions`: apparent against true moves the Sun by 21″, the
/// Moon by under 1″ and a planet by up to 61″, Mercury (measured 20.9,
/// 0.8, 60.7, 49.3, 41.6, 33.4 and 28.8″ for the Sun to Saturn).
#[test]
#[ignore = "a measurement: a minute in a release build"]
fn apparent_positions_stand_seconds_from_true_ones() {
    let sdk = context();
    let jds = instants(FINE);
    let bodies = [
        Body::Sun,
        Body::Moon,
        Body::Mercury,
        Body::Venus,
        Body::Mars,
        Body::Jupiter,
        Body::Saturn,
    ];
    let apparent = longitudes(&sdk, &jds, &bodies, Frame::CANONICAL, None);
    let geometric = Frame {
        corrections: Corrections {
            light_time: false,
            aberration: false,
            deflection: false,
            nutation: true,
        },
        ..Frame::CANONICAL
    };
    let true_places = longitudes(&sdk, &jds, &bodies, geometric, None);
    let arcsec: Vec<f64> = (0..bodies.len())
        .map(|body| largest(&apparent, &true_places, body, bodies.len()) * 3600.0)
        .collect();
    let typical: Vec<f64> = (0..bodies.len())
        .map(|body| typical(&apparent, &true_places, body, bodies.len()) * 3600.0)
        .collect();
    println!("frame.positions: {bodies:?} largest {arcsec:.1?}″ typical {typical:.1?}″");
    // The table's row is Mercury's, the most moved.
    holds("frame.positions", typical[2], arcsec[2]);
    assert!((20.5..=21.0).contains(&arcsec[0]), "the Sun {}″", arcsec[0]);
    assert!(arcsec[1] < 1.0, "the Moon {}″", arcsec[1]);
    let worst = arcsec.iter().copied().fold(0.0, f64::max);
    assert!(
        (60.0..=61.0).contains(&worst),
        "the worst {worst}″, the note says up to 61″"
    );
}

/// The Moon from Kathmandu against the Earth's centre, largest and
/// typical, arcminutes.
fn centre(step: f64) -> (f64, f64) {
    let sdk = context();
    let jds = instants(step);
    let geocentric = longitudes(&sdk, &jds, &[Body::Moon], Frame::CANONICAL, None);
    let topocentric = longitudes(
        &sdk,
        &jds,
        &[Body::Moon],
        Frame::CANONICAL.with_centre(Centre::Topocentric),
        Some(kathmandu()),
    );
    (
        largest(&geocentric, &topocentric, 0, 1) * 60.0,
        typical(&geocentric, &topocentric, 0, 1) * 60.0,
    )
}

/// `frame.centre`: from Kathmandu the Moon stands up to 61′ from where
/// the Earth's centre sees it (measured 61.42′).
#[test]
#[ignore = "a measurement: a minute in a release build"]
fn the_place_moves_the_moon_by_up_to_a_degree() {
    let (arcmin, typical) = centre(FINE);
    println!("frame.centre: largest {arcmin:.2}′ typical {typical:.2}′");
    holds("frame.centre", typical, arcmin);
    assert!(
        (61.0..=62.0).contains(&arcmin),
        "{arcmin}′, the note says up to 61′"
    );
}

/// Kathmandu, where a place matters.
fn kathmandu() -> Place {
    Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1400.0),
    )
}

/// The Moon's sidereal longitude where the panchanga reads it, at every
/// instant, under `sdk`'s settings: what a frame knob moves in a day's
/// nakshatra and tithi.
fn panchanga_moon(sdk: &Context, jds: &[f64]) -> Vec<f64> {
    let place = kathmandu();
    jds.chunks(MOST_ANGLE_INSTANTS)
        .flat_map(|chunk| {
            let instants: Vec<JulianDay<Utc>> =
                chunk.iter().map(|jd| JulianDay::literal(*jd)).collect();
            sdk.almanac()
                .limb_angles(&instants, &place)
                .expect("the built-in sky")
                .value
                .into_iter()
                .map(|angles| angles.moon_deg)
        })
        .collect()
}

/// A frame knob's effect on the panchanga's Moon: the root's value
/// against `patch`'s, largest and typical, in `per_degree` units.
fn frame_knob(patch: &str, step: f64, per_degree: f64) -> (f64, f64) {
    let root = context();
    let other = root.with_patch_json(patch, None).expect("the patch");
    let jds = instants(step);
    let (a, b) = (panchanga_moon(&root, &jds), panchanga_moon(&other, &jds));
    (
        largest(&a, &b, 0, 1) * per_degree,
        typical(&a, &b, 0, 1) * per_degree,
    )
}

/// The frame knobs measured through the panchanga's Moon: each knob's
/// patch to the measured value and the units a degree is.
///
/// Not here: `frame.precession`, which leaves the panchanga's sidereal
/// Moon where it was (measured 0.0000″ for IAU 2006 against Vondrák
/// 2011) because Lahiri's ayanamsha carries its own precession, while
/// charts, muhurtas and mundane work read it; and `frame.nutation` and
/// `frame_bias`, whose other values the built-in ephemeris refuses as a
/// completion it does not implement. Their notes say their size.
const FRAME_KNOBS: [(&str, &str, f64); 2] = [
    // Krishnamurti's ayanamsha against Lahiri's, the commonest pair.
    (
        "frame.ayanamsha",
        r#"{"frame": {"ayanamsha": {"kind": "CATALOGUED", "id": "KRISHNAMURTI"}}}"#,
        60.0,
    ),
    // The mean ayanamsha against the true: the nutation in longitude.
    (
        "frame.ayanamsha_basis",
        r#"{"frame": {"ayanamsha_basis": "MEAN"}}"#,
        3600.0,
    ),
    (
        "frame.precession",
        r#"{"frame": {"precession": "IAU_2006"}}"#,
        3600.0,
    ),
    (
        "frame.nutation",
        r#"{"frame": {"nutation": "IAU_1980"}}"#,
        3600.0,
    ),
    (
        "frame.frame_bias",
        r#"{"frame": {"frame_bias": "NONE"}}"#,
        3600.0,
    ),
];

/// `frame.ayanamsha` and `ayanamsha_basis`: each moves the panchanga's
/// Moon by what its row says.
#[test]
#[ignore = "a measurement: minutes in a release build"]
fn each_frame_knob_moves_the_panchangas_moon_by_its_row() {
    // Every knob measured and printed before any is held, so a first run
    // gives the whole table.
    let measured: Vec<(&str, f64, f64)> = FRAME_KNOBS
        .iter()
        .map(|(knob, patch, per_degree)| {
            let (largest, typical) = frame_knob(patch, FINE, *per_degree);
            println!("{knob}: largest {largest:.4} typical {typical:.4}");
            (*knob, typical, largest)
        })
        .collect();
    for (knob, typical, largest) in measured {
        holds(knob, typical, largest);
    }
}

/// `time.delta_t`: Espenak and Meeus's model against the measured table
/// then the model, seconds of time.
#[test]
#[ignore = "a measurement: seconds in a release build"]
fn espenak_and_meeus_part_from_the_table_by_seconds() {
    let parted: Vec<f64> = instants(FINE)
        .into_iter()
        .map(|jd| {
            let at = JulianDay::<Ut1>::literal(jd);
            let table = delta_t(at, DeltaTModel::TableThenModel).unwrap().seconds;
            let model = delta_t(at, DeltaTModel::EspenakMeeus2006).unwrap().seconds;
            (table - model).abs()
        })
        .collect();
    let mut sorted = parted.clone();
    sorted.sort_by(f64::total_cmp);
    let (largest, typical) = (sorted[sorted.len() - 1], sorted[sorted.len() / 2]);
    println!("time.delta_t: largest {largest:.3}s typical {typical:.3}s");
    holds("time.delta_t", typical, largest);
}

/// What always runs: a coarse sample never passes a note's bound, and
/// comes near it.
#[test]
fn a_coarse_sample_stays_inside_each_note() {
    let (node, _) = node(COARSE);
    assert!(
        (90.0..=row("frame.node").largest).contains(&node),
        "frame.node {node}′"
    );
    let (centre, _) = centre(COARSE);
    assert!(
        (40.0..=row("frame.centre").largest).contains(&centre),
        "frame.centre {centre}′"
    );
}
