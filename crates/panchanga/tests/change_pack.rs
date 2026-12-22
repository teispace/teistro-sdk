//! A day read from a change pack is the day computed, to the bit, inside
//! the pack's run, across its ends and outside it
//! (`docs/03-design/change-packs.md` §5).

#![allow(
    clippy::unwrap_used,
    clippy::print_stdout,
    reason = "tests fail by panicking and print measurements under --nocapture"
)]

use std::time::Instant;

use teistro_astro::delta_t::DeltaTModel;
use teistro_astro::precession::PrecessionModel;
use teistro_calendar::solar::drik::DrikSun;
use teistro_calendar::{CalendarSystem as _, FixedDay, Gregorian};
use teistro_core::catalogue::Ayanamsha;
use teistro_core::interval::Interval;
use teistro_core::quantity::{Altitude, Latitude, Longitude, Place};
use teistro_core::settings::{DEFAULT_PROFILE, OverridePolicy, Profile, SettingsPatch, Sunrise};
use teistro_core::time::UtcOffset;
use teistro_ephemeris_builtin::provider::Builtin;
use teistro_panchanga::{Almanac, ChangePack};

fn with_almanac<T>(patch: &str, run: impl FnOnce(&Almanac<'_, Builtin>) -> T) -> T {
    let provider = Builtin::new();
    let resolved = Profile::shipped(DEFAULT_PROFILE)
        .unwrap()
        .resolve(&SettingsPatch::from_json(patch).unwrap())
        .unwrap();
    let (delta_t, precession) = (DeltaTModel::TableThenModel, PrecessionModel::Vondrak2011);
    let model = DrikSun::new(
        &provider,
        Ayanamsha::Lahiri,
        Sunrise::CentreNoRefraction.into(),
        OverridePolicy::PreferNative,
        delta_t,
    );
    let clock = UtcOffset::literal(5, 45, 0);
    run(&Almanac::new(
        &provider, &resolved, &model, &Gregorian, &clock, precession, delta_t,
    ))
}

const PLACES: [(f64, f64); 3] = [(27.7172, 85.324), (28.6139, 77.209), (-33.8688, 151.2093)];

fn place((latitude, longitude): (f64, f64)) -> Place {
    Place::new(
        Latitude::literal(latitude),
        Longitude::literal(longitude),
        Altitude::literal(100.0),
    )
}

/// 2026, with a few days either side asked for beyond the pack's run.
const RUN: (f64, f64) = (2_461_041.5, 2_461_406.5);

/// The first of January 2026, the run's first midnight.
const FIRST_DAY: i64 = 739_617;

#[test]
fn a_day_from_a_pack_is_the_day_computed() {
    with_almanac("{}", |almanac| {
        let found = almanac
            .change_pack(Interval::literal(RUN.0, RUN.1))
            .unwrap();
        let bytes = found.to_bytes();
        let pack = ChangePack::from_bytes(&bytes).unwrap();
        assert_eq!(pack, found);
        assert_eq!(pack.sky(), almanac.sky().unwrap());
        println!("{} bytes for a year", bytes.len());
        let packed = almanac.with_changes(Some(&pack));
        let (mut computing, mut reading) = (0.0, 0.0);
        for at in PLACES {
            let place = place(at);
            for step in 0..125 {
                // Every third day, from three before the run to past it.
                let day = FixedDay::new(FIRST_DAY - 3 + step * 3);
                let date = Gregorian.date_of(day).unwrap();
                let start = Instant::now();
                let computed = almanac.day(&date, &place).unwrap();
                computing += start.elapsed().as_secs_f64();
                let start = Instant::now();
                let read = packed.day(&date, &place).unwrap();
                reading += start.elapsed().as_secs_f64();
                assert_eq!(read, computed, "{date:?}");
            }
        }
        println!(
            "a day: {:.3} ms computed, {:.3} ms from the pack",
            computing / 0.375,
            reading / 0.375
        );
    });
}

#[test]
fn a_topocentric_panchanga_has_no_pack() {
    with_almanac(r#"{"panchanga":{"centre":"TOPOCENTRIC"}}"#, |almanac| {
        let refused = almanac
            .change_pack(Interval::literal(RUN.0, RUN.0 + 10.0))
            .unwrap_err();
        assert_eq!(refused.field(), Some("panchanga.centre"));
    });
}

#[test]
fn another_ayanamsha_is_another_sky() {
    let sky = |patch: &str| with_almanac(patch, |almanac| almanac.sky().unwrap());
    let lahiri = sky("{}");
    assert_ne!(
        sky(r#"{"frame":{"ayanamsha":{"kind":"CATALOGUED","id":"RAMAN"}}}"#),
        lahiri
    );
    // What a day's periods read is no part of the sky.
    assert_eq!(sky(r#"{"panchanga":{"durmuhurta":"RAMAN"}}"#), lahiri);
}
