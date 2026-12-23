//! What the packs save (`03-design/change-packs.md` §6): a day, and a
//! month's 42-day grid, computed, from a change pack, and from both packs.
//!
//! Each iteration takes the next day or month of ten years, so no answer is
//! one a cache already holds.

#![allow(
    missing_docs,
    clippy::expect_used,
    reason = "a benchmark binary stops on a bad fixture"
)]

use std::hint::black_box;
use std::sync::Arc;

use criterion::{Criterion, criterion_group, criterion_main};
use teistro::catalogue::Calendar;
use teistro::quantity::{Altitude, Latitude, Longitude, Place};
use teistro::{CalendarDate, Context, ContextBuilder, Ephemeris, Interval, UtcOffset};

/// Ten years of dates, each month's days to the 28th.
fn date(at: usize) -> CalendarDate {
    let (month, day) = (at / 28, at % 28);
    let part = |value: usize| u8::try_from(value + 1).expect("a month or a day");
    let year = 2025 + i32::try_from(month / 12 % 10).expect("a year");
    CalendarDate::defined(Calendar::Gregorian, year, part(month % 12), part(day))
}

fn packs(c: &mut Criterion) {
    let place = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1_300.0),
    );
    let offset = UtcOffset::literal(5, 45, 0);
    let builder = || -> ContextBuilder {
        Context::builder()
            .profile("nepali-drik")
            .ephemeris([Ephemeris::Builtin])
    };
    let computed = builder().build().expect("a context");
    let written = computed.almanac();
    // 2024-12-01 to 2035-03-01, about the days asked.
    let change = written
        .write_change_pack(Interval::literal(2_460_645.5, 2_464_387.5))
        .expect("ten years of the built-in sky");
    let ends = [
        CalendarDate::defined(Calendar::Gregorian, 2024, 12, 1),
        CalendarDate::defined(Calendar::Gregorian, 2035, 3, 1),
    ];
    let sunrise = written
        .write_sunrise_pack(&[place], &ends[0], &ends[1])
        .expect("ten years of one place");
    let (change, sunrise) = (Arc::new(change), Arc::new(sunrise));
    let boundaries = builder()
        .change_pack(Arc::clone(&change))
        .build()
        .expect("a pack of this sky");
    let both = builder()
        .change_pack(change)
        .sunrise_pack(sunrise)
        .build()
        .expect("packs of this sky");
    for (name, sdk) in [
        ("computed", &computed),
        ("change pack", &boundaries),
        ("both packs", &both),
    ] {
        let mut at = 0_usize;
        c.bench_function(&format!("day, {name}"), |b| {
            b.iter(|| {
                at += 1;
                sdk.almanac()
                    .day(black_box(&date(at)), &place, offset)
                    .expect("a day")
            });
        });
        let mut at = 0_usize;
        c.bench_function(&format!("month grid, {name}"), |b| {
            b.iter(|| {
                at += 1;
                // The last grid that starts and ends within the ten years.
                let first = at % 118 * 28;
                let (from, to) = (date(first), date(first + 41));
                sdk.almanac()
                    .of(black_box(&from), &to, &place, offset)
                    .expect("a grid")
            });
        });
    }
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .sample_size(20)
        .warm_up_time(std::time::Duration::from_millis(500))
        .measurement_time(std::time::Duration::from_secs(3));
    targets = packs
}
criterion_main!(benches);
