//! How long a planet's Chebyshev segment can be (`03-design/planet-fits.md`
//! §4): each planet's VSOP87A position fitted on segments of 2 to 256 days,
//! degree 8, against the series summed at the instant, over 1800–2400.
//!
//! Ignored: it measures a proposal and prints the table the design page
//! records. Run it with `cargo test -p teistro-ephemeris-builtin --test
//! planet_fits -- --ignored --nocapture`.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "a measurement indexes its own columns and prints the worst \
              figures it found for the design page"
)]

use teistro_core::chebyshev::Segments;
use teistro_ephemeris_builtin::series::{J2000, millennia, sum, sum_and_rate};
use teistro_ephemeris_builtin::tables::PLANETS;

/// The first and last Julian days of the provider's span, 1800–2400.
const SPAN: (f64, f64) = (2_378_496.5, 2_597_641.5);

/// Instants sampled, spread over the span by the golden ratio so that
/// they fall at every place within a segment.
const INSTANTS: u32 = 1_500;

/// Days in a VSOP87 millennium: the series' rate is per millennium.
const DAYS_PER_MILLENNIUM: f64 = 365_250.0;

/// Each planet's least distance from the Earth, au: an error in its
/// heliocentric position is largest, seen from the Earth, then.
const CLOSEST: [(&str, f64); 7] = [
    ("Mercury", 0.53),
    ("Venus", 0.26),
    ("Mars", 0.37),
    ("Jupiter", 3.9),
    ("Saturn", 7.9),
    ("Uranus", 17.2),
    ("Neptune", 28.7),
];

const LENGTHS: [f64; 8] = [2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0, 256.0];

fn norm(v: [f64; 3]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

#[test]
#[ignore = "a measurement for the design page, not a check"]
fn worst_error_against_segment_length() {
    let golden = 0.5 * (5.0_f64.sqrt() - 1.0);
    println!("| planet | segment, days | position, arcsec | rate, deg/day |");
    println!("|---|---:|---:|---:|");
    for (name, terms) in PLANETS.iter().filter(|(name, _)| *name != "Earth") {
        let closest = CLOSEST.iter().find(|(n, _)| n == name).unwrap().1;
        for length in LENGTHS {
            let mut store: Segments<9, 3> = Segments::new(J2000, length);
            let (mut position, mut rate) = (0.0_f64, 0.0_f64);
            for k in 0..INSTANTS {
                let fraction = (f64::from(k) * golden).fract();
                let jd = (SPAN.1 - SPAN.0).mul_add(fraction, SPAN.0);
                let (fitted, fitted_rate) = store
                    .at(jd, |at| terms.map(|series| sum(series, millennia(at))))
                    .unwrap();
                let t = millennia(jd);
                let exact = terms.map(|series| sum_and_rate(series, t));
                let dp = [0, 1, 2].map(|i| fitted[i] - exact[i].0);
                let dr = [0, 1, 2].map(|i| fitted_rate[i] - exact[i].1 / DAYS_PER_MILLENNIUM);
                position = position.max(norm(dp));
                rate = rate.max(norm(dr));
            }
            let arcsec = (position / closest).to_degrees() * 3600.0;
            let degrees_a_day = (rate / closest).to_degrees();
            println!("| {name} | {length} | {arcsec:.1e} | {degrees_a_day:.1e} |");
        }
    }
}

/// The Earth's and the Moon's fits measured as the planets' are: the
/// Earth's heliocentric position as the Sun's direction from 0.983 au,
/// the Moon's geocentric position from its least distance, 356,400 km.
#[test]
#[ignore = "a measurement for the design page, not a check"]
fn the_earth_and_the_moon_against_segment_length() {
    use teistro_ephemeris_builtin::{elp, tables};
    let golden = 0.5 * (5.0_f64.sqrt() - 1.0);
    let earth = PLANETS.iter().find(|(name, _)| *name == "Earth").unwrap().1;
    println!("| body | segment, days | position, arcsec | rate, deg/day |");
    println!("|---|---:|---:|---:|");
    for length in &LENGTHS[..5] {
        let mut sun: Segments<9, 3> = Segments::new(J2000, *length);
        let mut moon: Segments<9, 3> = Segments::new(J2000, *length);
        let (mut sp, mut sr, mut mp, mut mr) = (0.0_f64, 0.0_f64, 0.0_f64, 0.0_f64);
        for k in 0..INSTANTS * 4 {
            let fraction = (f64::from(k) * golden).fract();
            let jd = (SPAN.1 - SPAN.0).mul_add(fraction, SPAN.0);
            let (fitted, fitted_rate) = sun
                .at(jd, |at| earth.map(|series| sum(series, millennia(at))))
                .unwrap();
            let exact = earth.map(|series| sum_and_rate(series, millennia(jd)));
            sp = sp.max(norm([0, 1, 2].map(|i| fitted[i] - exact[i].0)));
            sr = sr.max(norm(
                [0, 1, 2].map(|i| fitted_rate[i] - exact[i].1 / DAYS_PER_MILLENNIUM),
            ));
            let (fitted, fitted_rate) = moon
                .at(jd, |at| {
                    elp::position_from(&tables::MOON_MAIN, &tables::MOON_PERTURBATIONS, at)
                })
                .unwrap();
            let (exact, exact_rate) =
                elp::position_and_rate_from(&tables::MOON_MAIN, &tables::MOON_PERTURBATIONS, jd);
            mp = mp.max(norm([0, 1, 2].map(|i| fitted[i] - exact[i])));
            mr = mr.max(norm([0, 1, 2].map(|i| fitted_rate[i] - exact_rate[i])));
        }
        let row = |body: &str, p: f64, r: f64, d: f64| {
            println!(
                "| {body} | {length} | {:.1e} | {:.1e} |",
                (p / d).to_degrees() * 3600.0,
                (r / d).to_degrees()
            );
        };
        row("Sun", sp, sr, 0.983);
        row("Moon", mp, mr, 356_400.0);
    }
}
