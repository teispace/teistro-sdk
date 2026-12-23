//! A day assembled end to end, over the analytic test provider.
//!
//! The provider's numbers are a plausible sky and not the sky, so nothing
//! here compares an instant with an almanac; `baseline.rs` does that
//! against the corpus for everything that does not need positions. What
//! is checked here is what only the assembled value can show: that the
//! parts agree with each other, and that they agree with the design's own
//! claims.
//!
//! Those claims are: the periods divide the arcs of the very day they are
//! reported with; the window is the day and moves with `day.day_boundary`;
//! the same date asked for twice, or reached from an instant inside it, is
//! the same value; a range is its days; and a day's own accessors answer
//! about the day.

#![allow(
    clippy::panic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::print_stdout,
    reason = "tests fail by panicking, index fixed lists and print measurements under --nocapture"
)]

use teistro_astro::delta_t::DeltaTModel;
use teistro_astro::precession::PrecessionModel;
use teistro_calendar::solar::drik::DrikSun;
use teistro_calendar::{CalendarDate, Gregorian};
use teistro_core::catalogue::{Ayanamsha, Calendar};
use teistro_core::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
use teistro_core::settings::{
    DayBoundary, MoonEvents, OverridePolicy, PanchakaStart, Profile, Resolved, SettingsPatch,
    Sunrise,
};
use teistro_core::time::UtcOffset;
use teistro_panchanga::{Almanac, LastMonth, Panchanga};
use teistro_port_ephemeris::test_provider::TestProvider;

/// Kathmandu, where the corpus's own charts are.
fn place() -> Place {
    Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.3240),
        Altitude::literal(1400.0),
    )
}

fn date(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::defined(Calendar::Gregorian, year, month, day)
}

fn resolved(patch: &SettingsPatch) -> Resolved {
    Profile::shipped(teistro_core::settings::DEFAULT_PROFILE)
        .unwrap_or_else(|| panic!("the default profile"))
        .resolve(patch)
        .unwrap_or_else(|e| panic!("{e}"))
}

/// Runs a closure with an almanac over the test provider.
fn with_almanac<T>(patch: &SettingsPatch, run: impl FnOnce(&Almanac<'_, TestProvider>) -> T) -> T {
    let provider = TestProvider;
    let resolved = resolved(patch);
    let model = DrikSun::new(
        &provider,
        Ayanamsha::Lahiri,
        Sunrise::CentreNoRefraction.into(),
        OverridePolicy::PreferNative,
        DeltaTModel::TableThenModel,
    );
    let clock = UtcOffset::literal(5, 45, 0);
    let almanac = Almanac::new(
        &provider,
        &resolved,
        &model,
        &Gregorian,
        &clock,
        PrecessionModel::Vondrak2011,
        DeltaTModel::TableThenModel,
    );
    run(&almanac)
}

/// One day of the plausible sky at Kathmandu.
fn day() -> Panchanga {
    with_almanac(&SettingsPatch::default(), |almanac| {
        almanac
            .day(&date(2024, 6, 21), &place())
            .unwrap_or_else(|e| panic!("{e}"))
            .value
    })
}

/// The month carries its kind, and an ordinary day's is ordinary.
///
/// The mark itself — that a month with no sankranti is the one the
/// corpus calls adhika — is held by `check-lunisolar` over all
/// fifty-five recorded days, because it needs a sky the crate's own
/// tests do not build. What this holds is that the almanac **carries**
/// what the calendar decided, which nothing else would notice if it
/// stopped doing.
#[test]
fn the_month_carries_its_kind() {
    use teistro_calendar::lunisolar::MonthKind;
    use teistro_core::catalogue::Masa;
    use teistro_core::settings::LunarMonth;

    let day = day();
    assert_eq!(
        day.month.kind,
        MonthKind::Nija,
        "21 June 2024 is an ordinary month"
    );
    // And the mark sits beside the name rather than replacing it: an
    // ordinary month names itself under both conventions as before.
    assert_eq!(day.month.amanta, Masa::Jyeshtha);
    assert_eq!(day.month.under(LunarMonth::Amanta), day.month.amanta);
}

#[test]
fn a_day_is_assembled_whole() {
    let day = day();
    println!(
        "{}: {} tithis, {} nakshatras, {} yogas, {} karanas, {} choghadiya, {} horas",
        day.day.date,
        day.limbs.tithi.len(),
        day.limbs.nakshatra.len(),
        day.limbs.yoga.len(),
        day.limbs.karana.len(),
        day.choghadiya.len(),
        day.horas.len()
    );
    assert_eq!(day.horas.len(), 24);
    assert_eq!(day.choghadiya.len(), 16);
    assert_eq!(day.kaalas.len(), 3);
    assert_eq!(day.muhurtas.daylight.len(), 15);
    assert_eq!(day.muhurtas.night.len(), 15);
    assert!(day.muhurtas.abhijit.is_some());
    assert!(!day.limbs.tithi.is_empty(), "`day.limbs.tithi` is empty");
    assert!(
        !day.limbs.nakshatra.is_empty(),
        "`day.limbs.nakshatra` is empty"
    );
    assert!(!day.limbs.yoga.is_empty(), "`day.limbs.yoga` is empty");
    assert!(!day.limbs.karana.is_empty(), "`day.limbs.karana` is empty");
    assert!(!day.sun.signs.is_empty(), "`day.sun.signs` is empty");
    assert!(!day.moon.signs.is_empty(), "`day.moon.signs` is empty");
}

#[test]
fn every_period_divides_the_arc_of_the_day_it_is_reported_with() {
    let day = day();
    let sunrise = day.day.sunrise.get();
    let sunset = day.day.sunset.get();
    let next = day.day.next_sunrise.get();

    // The eighths and the first eight choghadiya are of the daylight.
    for kaala in &day.kaalas {
        assert!(
            kaala.at.from.get() >= sunrise && kaala.at.to.get() <= sunset,
            "{:?} is not inside the daylight",
            kaala.kaala
        );
        assert!(
            (kaala.at.days() - (sunset - sunrise) / 8.0).abs() < 1e-9,
            "an eighth of the daylight"
        );
    }
    let daytime: Vec<_> = day
        .choghadiya
        .iter()
        .filter(|part| part.is_daytime)
        .collect();
    assert_eq!(daytime.len(), 8);
    assert!((daytime[0].at.from.get() - sunrise).abs() < 1e-9);
    assert!((daytime[7].at.to.get() - sunset).abs() < 1e-9);
    let night: Vec<_> = day
        .choghadiya
        .iter()
        .filter(|part| !part.is_daytime)
        .collect();
    assert!((night[0].at.from.get() - sunset).abs() < 1e-9);
    assert!((night[7].at.to.get() - next).abs() < 1e-9);

    // The horas run sunrise to sunrise, twelve and twelve.
    assert!((day.horas[0].start.get() - sunrise).abs() < 1e-9);
    assert!((day.horas[11].end.get() - sunset).abs() < 1e-9);
    assert!((day.horas[23].end.get() - next).abs() < 1e-9);

    // And Brahma muhurta is before this sunrise, not after it.
    let brahma = day.muhurtas.brahma.expect("yesterday's arc is known");
    assert!(brahma.to.get() <= sunrise, "it ends before sunrise");
    assert!(brahma.from.get() > sunrise - 0.5, "and inside that night");
}

#[test]
fn the_window_is_the_day_and_the_limbs_fill_it() {
    let day = day();
    assert_eq!(day.window.from, day.day.sunrise);
    assert_eq!(day.window.to, day.day.next_sunrise);
    let tithis = &day.limbs.tithi;
    assert_eq!(tithis[0].inside.from, day.window.from);
    assert_eq!(tithis[tithis.len() - 1].inside.to, day.window.to);
    // The Moon's events are searched in that same window by default.
    assert_eq!(day.moon.window, day.window);
}

#[test]
fn a_midnight_boundary_moves_the_window_and_not_the_periods() {
    let mut patch = SettingsPatch::default();
    patch.day.day_boundary = Some(DayBoundary::Midnight);
    let midnight = with_almanac(&patch, |almanac| {
        almanac
            .day(&date(2024, 6, 21), &place())
            .unwrap_or_else(|e| panic!("{e}"))
            .value
    });
    let sunrise = day();

    // The window moved.
    assert_ne!(midnight.window.from, sunrise.window.from);
    assert!(
        (midnight.window.days() - 1.0).abs() < 1e-9,
        "a civil day is a day long"
    );
    // The arcs, and so every period, did not: a choghadiya divides the
    // daylight whatever the window is.
    assert_eq!(midnight.day.sunrise, sunrise.day.sunrise);
    assert_eq!(midnight.choghadiya.len(), sunrise.choghadiya.len());
    assert_eq!(
        midnight.choghadiya[0].at.from,
        sunrise.choghadiya[0].at.from
    );
    assert_eq!(midnight.horas[0].start, sunrise.horas[0].start);
}

#[test]
fn the_moon_events_knob_moves_the_window_they_are_found_in() {
    let mut patch = SettingsPatch::default();
    patch.panchanga.moon_events = Some(MoonEvents::CivilDay);
    let civil = with_almanac(&patch, |almanac| {
        almanac
            .day(&date(2024, 6, 21), &place())
            .unwrap_or_else(|e| panic!("{e}"))
            .value
    });
    let day = day();
    assert_ne!(civil.moon.window, day.moon.window);
    assert!(
        (civil.moon.window.days() - 2.0).abs() < 1e-9,
        "from the civil midnight, two days: the first rise and set can be the next day's"
    );
    // And the reading names the first of each.
    assert!(civil.moon.rises.len() <= 1 && civil.moon.sets.len() <= 1);
    // Everything else is untouched: the knob is about two fields.
    assert_eq!(civil.limbs, day.limbs);
    assert_eq!(civil.choghadiya, day.choghadiya);
}

/// Panchaka begins where the Moon enters Aquarius, or with Dhanishtha
/// itself under the recording engine's reading (crux C158); nothing else
/// moves.
///
/// The day is found rather than named: the first of a lunar month's
/// days at Kathmandu with Dhanishtha running across the Moon's entry
/// into Aquarius.
#[test]
fn panchaka_begins_where_the_start_knob_says() {
    use teistro_core::catalogue::{Nakshatra, Panchaka as Kind, Rashi};

    let mut engine = SettingsPatch::default();
    engine.panchanga.panchaka_start = Some(PanchakaStart::Dhanishtha);
    let days: Vec<(Panchanga, Panchanga)> = (1..=30)
        .map(|d| {
            let on = date(2024, 6, d);
            let ours = with_almanac(&SettingsPatch::default(), |a| {
                a.day(&on, &place()).unwrap().value
            });
            let theirs = with_almanac(&engine, |a| a.day(&on, &place()).unwrap().value);
            (ours, theirs)
        })
        .collect();
    let (ours, theirs) = days
        .iter()
        .find(|(ours, _)| {
            ours.moon
                .signs
                .iter()
                .any(|s| s.member == Rashi::Aquarius && ours.window.contains(s.whole.from))
                && ours
                    .limbs
                    .nakshatra
                    .iter()
                    .any(|n| n.member == Nakshatra::Dhanishtha)
        })
        .expect("a month has a day with the Moon entering Aquarius in Dhanishtha");

    let entry = ours
        .moon
        .signs
        .iter()
        .find(|s| s.member == Rashi::Aquarius)
        .unwrap()
        .whole
        .from;
    let dhanishtha = ours
        .limbs
        .nakshatra
        .iter()
        .find(|n| n.member == Nakshatra::Dhanishtha)
        .unwrap();
    let mrityu = |day: &Panchanga| {
        *day.omens
            .panchaka
            .iter()
            .find(|p| p.member == Kind::Mrityu)
            .expect("Dhanishtha's second half is in the day")
    };
    assert_eq!(
        mrityu(theirs).inside,
        dhanishtha.inside,
        "the engine's: the whole nakshatra"
    );
    assert!(
        (mrityu(ours).inside.from.get() - entry.get()).abs() < 1e-9,
        "Raman's: from the Moon's entry into Aquarius, {} against {}",
        mrityu(ours).inside.from.get(),
        entry.get()
    );
    assert!(mrityu(ours).inside.from.get() > dhanishtha.inside.from.get());
    assert_eq!(mrityu(ours).inside.to, dhanishtha.inside.to);
    // The knob is about one span.
    assert_eq!(ours.limbs, theirs.limbs);
    assert_eq!(
        ours.omens
            .panchaka
            .iter()
            .filter(|p| p.member != Kind::Mrityu)
            .collect::<Vec<_>>(),
        theirs
            .omens
            .panchaka
            .iter()
            .filter(|p| p.member != Kind::Mrityu)
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_day_reached_from_an_instant_inside_it_is_the_same_day() {
    with_almanac(&SettingsPatch::default(), |almanac| {
        let by_date = almanac
            .day(&date(2024, 6, 21), &place())
            .unwrap_or_else(|e| panic!("{e}"))
            .value;
        // Noon of that day, which is inside its arc.
        let noon = JulianDay::<Utc>::literal(by_date.day.sunrise.get() + 0.25);
        let by_instant = almanac
            .at(noon, &place())
            .unwrap_or_else(|e| panic!("{e}"))
            .value;
        assert_eq!(by_instant, by_date, "the same day, reached two ways");

        // And an instant before sunrise belongs to the day before, which
        // is the crux `crates/chart`'s day module exists for.
        let small_hours = JulianDay::<Utc>::literal(by_date.day.sunrise.get() - 0.05);
        let earlier = almanac
            .at(small_hours, &place())
            .unwrap_or_else(|e| panic!("{e}"))
            .value;
        assert_ne!(earlier.day.date, by_date.day.date);
        assert!(
            earlier.day.next_sunrise.get() <= by_date.day.sunrise.get() + 1e-9,
            "yesterday's day ends where today's begins"
        );
    });
}

#[test]
fn a_range_is_its_days_and_is_bounded() {
    with_almanac(&SettingsPatch::default(), |almanac| {
        let range = almanac
            .between(&date(2024, 6, 21), &date(2024, 6, 25), &place())
            .unwrap_or_else(|e| panic!("{e}"))
            .value;
        assert_eq!(range.len(), 5, "both ends included");
        for (offset, value) in range.iter().enumerate() {
            let day = u8::try_from(21 + offset).expect("a day of the month");
            let alone = almanac
                .day(&date(2024, 6, day), &place())
                .unwrap_or_else(|e| panic!("{e}"))
                .value;
            assert_eq!(*value, alone, "day {day} in a range and alone");
        }
        // Consecutive windows share an instant, which is what makes a
        // range cheaper than its days.
        for pair in range.windows(2) {
            assert_eq!(pair[0].window.to, pair[1].window.from);
        }
        // A range that ends before it begins, and one too long, are
        // refused by name.
        assert!(
            almanac
                .between(&date(2024, 6, 25), &date(2024, 6, 21), &place())
                .is_err()
        );
        let long = almanac.between(&date(2020, 1, 1), &date(2024, 1, 1), &place());
        assert!(long.is_err(), "four years is more than the limit");
    });
}

#[test]
fn a_long_range_is_its_days_to_the_bit_across_lunations() {
    // Four lunations and the adhika Shravana of 2023, so a range reads
    // its lunation and its previous nights from the day before across
    // every change of month, an intercalary one among them.
    with_almanac(&SettingsPatch::default(), |almanac| {
        let range = almanac
            .between(&date(2023, 6, 10), &date(2023, 9, 20), &place())
            .unwrap_or_else(|e| panic!("{e}"))
            .value;
        assert_eq!(range.len(), 103);
        let mut months = Vec::new();
        for value in &range {
            let alone = almanac
                .day(&value.day.date, &place())
                .unwrap_or_else(|e| panic!("{e}"))
                .value;
            assert_eq!(*value, alone, "{} in a range and alone", value.day.date);
            if months.last() != Some(&value.month) {
                months.push(value.month);
            }
        }
        assert!(months.len() >= 4, "{months:?}");
    });
}

/// An almanac that keeps its last lunar month answers each day as one that
/// keeps none, in whatever order the days and the places come: the next
/// day, a day of another month, the day before, the same day elsewhere.
#[test]
fn a_kept_month_changes_no_day() {
    // Far north, and still with a sunrise in June.
    let reykjavik = Place::new(
        Latitude::literal(64.1466),
        Longitude::literal(-21.9426),
        Altitude::literal(10.0),
    );
    let months = LastMonth::default();
    with_almanac(&SettingsPatch::default(), |almanac| {
        let remembering = almanac.with_last_month(Some(&months));
        let mut asked: Vec<(CalendarDate, Place)> = (1..=30)
            .chain((1..=30).rev())
            .map(|day| (date(2024, 6, day), place()))
            .collect();
        asked.extend([
            (date(2024, 6, 1), reykjavik),
            (date(2024, 6, 1), place()),
            (date(1950, 1, 1), place()),
            (date(2024, 6, 2), place()),
            (date(2024, 6, 2), reykjavik),
        ]);
        for (day, at) in asked {
            assert_eq!(
                remembering.day(&day, &at).unwrap(),
                almanac.day(&day, &at).unwrap(),
                "{day} at {}",
                at.latitude.get()
            );
        }
    });
}

#[test]
fn a_day_answers_about_itself() {
    let day = day();
    let noon = JulianDay::<Utc>::literal(day.day.sunrise.get() + 0.25);
    assert!(day.tithi_at(noon).is_some());
    assert!(day.nakshatra_at(noon).is_some());
    let hora = day.hora_at(noon).expect("a hora holds noon");
    assert!((1..=24).contains(&hora.number));
    let choghadiya = day.choghadiya_at(noon).expect("a choghadiya holds noon");
    assert!(choghadiya.is_daytime, "noon is in the daylight");
    // The first hora's lord is the day's own vara's.
    assert_eq!(day.horas[0].lord, day.vara().attributes().lord);
    // An instant outside the day belongs to no part of it.
    let far = JulianDay::<Utc>::literal(day.window.to.get() + 10.0);
    assert!(day.hora_at(far).is_none());
    assert!(day.choghadiya_at(far).is_none());
    assert!(!day.is_inauspicious(far));
}

#[test]
fn the_stamp_carries_the_profile_and_the_settings_hash() {
    with_almanac(&SettingsPatch::default(), |almanac| {
        let envelope = almanac
            .day(&date(2024, 6, 21), &place())
            .unwrap_or_else(|e| panic!("{e}"));
        let stamp = &envelope.provenance;
        assert_eq!(stamp.profile, teistro_core::settings::DEFAULT_PROFILE);
        assert_ne!(stamp.settings_hash.bytes(), &[0_u8; 32]);
        assert_ne!(stamp.input_hash.bytes(), &[0_u8; 32]);
        // Two days of the same date hash the same input; two dates do not.
        let again = almanac
            .day(&date(2024, 6, 21), &place())
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(again.provenance.input_hash, stamp.input_hash);
        let other = almanac
            .day(&date(2024, 6, 22), &place())
            .unwrap_or_else(|e| panic!("{e}"));
        assert_ne!(other.provenance.input_hash, stamp.input_hash);
    });
}

/// The day's panchaka is named by the vara it began on (C821), one name
/// over the whole panchaka whichever of its days is asked; the knob's
/// `NONE` names none, and a convention in force is stamped on the answer.
///
/// June 2024 at Kathmandu holds a whole panchaka, so the day it began on
/// is among the days asked and gives the vara.
#[test]
fn a_panchaka_is_named_by_the_vara_it_began_on() {
    use teistro_core::catalogue::Panchaka as Kind;
    use teistro_core::settings::{PanchakaName, ShivaVasaReading};
    use teistro_panchanga::omen::panchaka_by_vara;

    let month: Vec<_> = (1..=30)
        .map(|d| {
            with_almanac(&SettingsPatch::default(), |a| {
                a.day(&date(2024, 6, d), &place()).unwrap()
            })
        })
        .collect();
    let spans: Vec<_> = month
        .iter()
        .flat_map(|a| a.value.omens.panchaka.iter().copied())
        .collect();
    let mut named = 0;
    for answer in &month {
        let day = &answer.value;
        let knobs: Vec<_> = answer
            .provenance
            .applied_conventions
            .iter()
            .map(|c| c.knob.as_str())
            .collect();
        assert!(knobs.contains(&"panchanga.panchaka_name"), "{knobs:?}");
        assert!(knobs.contains(&"panchanga.shiva_vasa"), "{knobs:?}");
        assert_eq!(day.shiva_vasa.len(), day.limbs.tithi.len());
        let Some(first) = day.omens.panchaka.first() else {
            assert_eq!(day.named_panchaka, None, "no panchaka, no name");
            continue;
        };
        // The panchaka's first instant: the last Mrityu to begin by the
        // day's first span, and the day that holds it; a panchaka begun
        // before the month is not judged.
        let Some(start) = spans
            .iter()
            .filter(|p| p.member == Kind::Mrityu && p.whole.from.get() <= first.whole.from.get())
            .map(|p| p.whole.from)
            .next_back()
        else {
            continue;
        };
        let Some(began) = month.iter().find(|a| a.value.window.contains(start)) else {
            continue;
        };
        let name = panchaka_by_vara(began.value.day.vara);
        assert_eq!(day.named_panchaka.map(|p| p.member), name);
        if let Some(span) = day.named_panchaka {
            assert_eq!(span.whole.from, start, "from the panchaka's first instant");
            let roga = spans
                .iter()
                .find(|p| p.member == Kind::Roga && p.whole.from.get() > start.get())
                .unwrap();
            assert_eq!(span.whole.to, roga.whole.to, "to the Moon's leaving Revati");
            named += 1;
        }
    }
    assert!(named > 0, "June 2024's panchaka is named");

    let mut none = SettingsPatch::default();
    none.panchanga.panchaka_name = Some(PanchakaName::None);
    none.panchanga.shiva_vasa = Some(ShivaVasaReading::None);
    let quiet = with_almanac(&none, |a| {
        a.between(&date(2024, 6, 1), &date(2024, 6, 30), &place())
            .unwrap()
    });
    assert!(
        quiet
            .provenance
            .applied_conventions
            .iter()
            .all(|c| c.knob != "panchanga.shiva_vasa" && c.knob != "panchanga.panchaka_name")
    );
    assert!(
        quiet
            .value
            .iter()
            .all(|d| d.named_panchaka.is_none() && d.shiva_vasa.is_empty())
    );
}

/// A panchaka begun in a polar day is named all the same: under
/// `NEAREST_EVENT` the day's bounds lie where its first instant is not,
/// so the name takes the civil date's vara rather than refusing the day.
#[test]
fn a_polar_day_names_its_panchaka() {
    use teistro_core::settings::PolarDayPolicy;

    let mut polar = SettingsPatch::default();
    polar.day.polar_day_policy = Some(PolarDayPolicy::NearestEvent);
    let tromso = Place::new(
        Latitude::literal(69.6492),
        Longitude::literal(18.9553),
        Altitude::literal(0.0),
    );
    let days = with_almanac(&polar, |a| {
        a.between(&date(2024, 7, 1), &date(2024, 7, 31), &tromso)
            .unwrap()
    });
    let held: Vec<_> = days
        .value
        .iter()
        .filter(|d| !d.omens.panchaka.is_empty())
        .collect();
    assert!(!held.is_empty(), "July holds a panchaka");
    assert!(held.iter().any(|d| d.named_panchaka.is_some()));
}

/// A day of the ayana sankrantis above the polar circle has a season
/// under the default month start, whatever stands in for its sunrise: the
/// Karka sankranti falls in the Arctic's midnight sun and the Antarctic's
/// polar night, the Makara the other way round, and a day that lacks an arc
/// takes the row's own (C930). Each month's season turns once.
#[test]
fn a_polar_sankranti_keeps_its_season_under_every_synthesising_policy() {
    use teistro_core::catalogue::Ritu;
    use teistro_core::settings::PolarDayPolicy;

    let places = [(69.6492, 18.9553), (-77.8419, 166.6863)];
    for policy in [PolarDayPolicy::NearestEvent, PolarDayPolicy::CivilMidnight] {
        for (latitude, longitude) in places {
            let mut patch = SettingsPatch::default();
            patch.day.polar_day_policy = Some(policy);
            let place = Place::new(
                Latitude::literal(latitude),
                Longitude::literal(longitude),
                Altitude::literal(0.0),
            );
            for month in [1, 7] {
                let days = with_almanac(&patch, |a| {
                    a.between(&date(2024, month, 10), &date(2024, month, 20), &place)
                        .unwrap()
                });
                let ritus: Vec<Ritu> = days.value.iter().map(|d| d.sun.ritu).collect();
                let turns = ritus.windows(2).filter(|w| w[0] != w[1]).count();
                assert_eq!(turns, 1, "{policy:?} at {latitude} in {month}: {ritus:?}");
            }
        }
    }
}

/// A day started from the month the last question ended in is the day asked
/// for alone, to the bit: forwards, back over a month's end, at another
/// place between, for the Earth's centre and for the place, and after a
/// range.
#[test]
fn a_day_started_from_the_last_month_is_the_day_alone() {
    use teistro_core::settings::Centre;
    use teistro_panchanga::LastMonth;

    let delhi = Place::new(
        Latitude::literal(28.6139),
        Longitude::literal(77.209),
        Altitude::literal(216.0),
    );
    for centre in [Centre::Geocentric, Centre::Topocentric] {
        let mut patch = SettingsPatch::default();
        patch.frame.centre = Some(centre);
        with_almanac(&patch, |alone| {
            let months = LastMonth::default();
            let started = alone.with_last_month(Some(&months));
            let asked = [
                (6, 3, place()),
                (6, 4, place()),
                (6, 5, delhi),
                (6, 6, place()),
                (6, 7, place()),
                (7, 6, place()),
                (7, 5, place()),
                (6, 6, place()),
            ];
            for (month, day, place) in asked {
                let date = date(2024, month, day);
                assert_eq!(
                    started.day(&date, &place).unwrap(),
                    alone.day(&date, &place).unwrap(),
                    "{date} at {place}, {centre:?}"
                );
            }
            let (from, to) = (date(2024, 6, 28), date(2024, 7, 9));
            assert_eq!(
                started.between(&from, &to, &place()).unwrap(),
                alone.between(&from, &to, &place()).unwrap()
            );
            let next = date(2024, 7, 10);
            assert_eq!(
                started.day(&next, &place()).unwrap(),
                alone.day(&next, &place()).unwrap()
            );
        });
    }
}

/// `UNDEFINED` stands nothing in: the day itself is refused, by the day's
/// own reason, before a month is asked for.
#[test]
fn an_undefined_polar_day_is_refused_with_the_policy_named() {
    use teistro_core::settings::PolarDayPolicy;

    let mut patch = SettingsPatch::default();
    patch.day.polar_day_policy = Some(PolarDayPolicy::Undefined);
    let tromso = Place::new(
        Latitude::literal(69.6492),
        Longitude::literal(18.9553),
        Altitude::literal(0.0),
    );
    let refused = with_almanac(&patch, |a| a.day(&date(2024, 7, 16), &tromso).unwrap_err());
    assert_eq!(refused.field(), Some("day.polar_day_policy"));
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(24))]

    /// SR-95: every limb span of a day carries its margin, and the margin
    /// is its end less the nearer of the day's two sunrises, to 0.1 s,
    /// at any date, place and day boundary.
    #[test]
    fn a_limb_s_margin_is_its_end_less_the_nearer_sunrise(
        year in 2000_i32..2050,
        month in 1_u8..=12,
        day in 1_u8..=28,
        latitude in -60.0_f64..60.0,
        longitude in -180.0_f64..180.0,
        midnight in proptest::bool::ANY,
    ) {
        let mut patch = SettingsPatch::default();
        if midnight {
            patch.day.day_boundary = Some(DayBoundary::Midnight);
        }
        let at = Place::new(
            Latitude::literal(latitude),
            Longitude::literal(longitude),
            Altitude::literal(0.0),
        );
        let answer = with_almanac(&patch, |a| a.day(&date(year, month, day), &at).unwrap()).value;
        let (sunrise, next) = (answer.day.sunrise.get(), answer.day.next_sunrise.get());
        let limbs = &answer.limbs;
        let ends = limbs.tithi.iter().map(|s| (s.whole.to, s.margin_minutes))
            .chain(limbs.nakshatra.iter().map(|s| (s.whole.to, s.margin_minutes)))
            .chain(limbs.yoga.iter().map(|s| (s.whole.to, s.margin_minutes)))
            .chain(limbs.karana.iter().map(|s| (s.whole.to, s.margin_minutes)));
        for (end, margin) in ends {
            let margin = margin.unwrap_or_else(|| panic!("a limb ending {end} has no margin"));
            let (own, after) = (end.get() - sunrise, end.get() - next);
            let nearer = if after.abs() < own.abs() { after } else { own };
            let seconds = (margin * 60.0 - nearer * 86_400.0).abs();
            proptest::prop_assert!(seconds <= 0.1, "{end}: {margin} min, {seconds} s off");
            proptest::prop_assert!(margin.abs() <= own.abs().min(after.abs()) * 1440.0 + 1e-6);
        }
    }
}

/// Every range-span kind over a year, a kind asked twice answered once,
/// each kind's spans in order and apart, and the panchaka's name among
/// the conventions only when it is named (#555).
#[test]
fn a_year_of_range_spans_is_every_kind_once_in_order() {
    use teistro_core::settings::PanchakaName;
    use teistro_panchanga::almanac::RangeSpanKind;
    let kinds = [
        RangeSpanKind::Malmas,
        RangeSpanKind::Panchaka,
        RangeSpanKind::Bhadra,
        RangeSpanKind::Kharmas,
        RangeSpanKind::Rikta,
        RangeSpanKind::Panchaka,
    ];
    let mut unnamed = SettingsPatch::default();
    unnamed.panchanga.panchaka_name = Some(PanchakaName::None);
    for (patch, named) in [(SettingsPatch::default(), true), (unnamed, false)] {
        with_almanac(&patch, |almanac| {
            // Ending on a new moon's day and after it, so the piece after
            // the last day's new moon is read from the next day.
            for last in [date(2026, 12, 19), date(2026, 12, 20)] {
                let found = almanac
                    .range_spans(&date(2025, 12, 21), &last, &place(), &kinds)
                    .unwrap_or_else(|e| panic!("{e}"));
                let spans = found.value;
                let order: Vec<_> =
                    spans
                        .iter()
                        .map(|span| span.kind)
                        .fold(Vec::new(), |mut seen, kind| {
                            if seen.last() != Some(&kind) {
                                seen.push(kind);
                            }
                            seen
                        });
                assert!(
                    order.len() <= 5 && order.windows(2).all(|pair| pair[0] != pair[1]),
                    "{order:?}"
                );
                for kind in &order {
                    let of: Vec<_> = spans.iter().filter(|span| span.kind == *kind).collect();
                    assert!(
                        of.windows(2)
                            .all(|pair| pair[0].to.get() <= pair[1].from.get() + 1e-6),
                        "{kind:?}"
                    );
                }
                for kind in [
                    RangeSpanKind::Panchaka,
                    RangeSpanKind::Bhadra,
                    RangeSpanKind::Kharmas,
                    RangeSpanKind::Rikta,
                ] {
                    assert!(
                        spans.iter().any(|span| span.kind == kind),
                        "a year holds a {kind:?} span"
                    );
                }
                let knobs: Vec<_> = found
                    .provenance
                    .applied_conventions
                    .iter()
                    .map(|convention| convention.knob.as_str())
                    .collect();
                assert_eq!(
                    knobs.contains(&"panchanga.panchaka_name"),
                    named,
                    "{knobs:?}"
                );
            }
        });
    }
}

/// A range with no kinds asked has no spans.
#[test]
fn no_kinds_hold_no_spans() {
    with_almanac(&SettingsPatch::default(), |almanac| {
        let found = almanac
            .range_spans(&date(2026, 12, 1), &date(2026, 12, 3), &place(), &[])
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(found.value, []);
    });
}
