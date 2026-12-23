//! What reaches past the muhurta family (`03-design/panchanga-reach.md`):
//! the panchanga's own longitudes at instants (SR-137), the season's
//! blackouts by profile (SR-138), and an eclipse's vedha in every build
//! (SR-132), each read back against the almanac it must agree with.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::float_cmp,
    reason = "tests fail by panicking, index what they asked for and compare bits"
)]

use teistro::catalogue::{BlackoutKind, Calendar};
use teistro::period::muhurta_of;
use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
use teistro::{CalendarDate, Context, Ephemeris, MonthKind, Panchanga, Status, UtcOffset};

/// A context on a profile, with a settings patch laid over it; the
/// committee's sky is the text's, opened over its own provider.
fn context(profile: &str, patch: Option<&str>) -> Context {
    let sky = if profile == "nepali-committee" {
        Ephemeris::SuryaSiddhanta
    } else {
        Ephemeris::Builtin
    };
    let builder = Context::builder().profile(profile).ephemeris([sky]);
    match patch {
        Some(json) => builder.settings_json(json),
        None => builder,
    }
    .build()
    .unwrap()
}

fn kathmandu() -> Place {
    Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1400.0),
    )
}

const NEPAL: UtcOffset = UtcOffset::literal(5, 45, 0);

fn date(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::defined(Calendar::Gregorian, year, month, day)
}

/// The search finds a crossing to a ten-millionth of a day
/// (`teistro_astro::events::TOLERANCE_DAYS`); the Moon less or plus the
/// Sun moves under sixteen degrees a day, so an instant the search found
/// stands within this of its line.
const ON_THE_GRID_DEG: f64 = 1e-7 * 16.0;

/// How far an angle stands from the nearest line of a grid of `step`.
fn off_grid(deg: f64, step: f64) -> f64 {
    let k = (deg / step).round();
    (deg - k * step).abs().min((deg - k * step - 360.0).abs())
}

/// Every limb end the days hold, with the grid its angle sits on and which
/// angle that is: the tithis' and karanas' ends on the elongation, the
/// nakshatras' on the Moon, the yogas' on the sum.
fn ends(days: &[Panchanga]) -> Vec<(JulianDay<Utc>, f64, &'static str)> {
    let mut found = Vec::new();
    for day in days {
        for span in &day.limbs.tithi {
            found.push((span.whole.to, 12.0, "elongation"));
        }
        for span in &day.limbs.karana {
            found.push((span.whole.to, 6.0, "elongation"));
        }
        for span in &day.limbs.nakshatra {
            found.push((span.whole.to, 360.0 / 27.0, "moon"));
        }
        for span in &day.limbs.yoga {
            found.push((span.whole.to, 360.0 / 27.0, "yoga"));
        }
    }
    found
}

/// At every limb end a month's days found, the angles sit on the limb's
/// grid: the worst distance, degrees.
fn worst_off_grid(sdk: &Context, from: &CalendarDate, to: &CalendarDate) -> f64 {
    let days = sdk
        .almanac()
        .of(from, to, &kathmandu(), NEPAL)
        .unwrap()
        .value;
    let ends = ends(&days);
    let instants: Vec<JulianDay<Utc>> = ends.iter().map(|(at, _, _)| *at).collect();
    let angles = sdk
        .almanac()
        .limb_angles(&instants, &kathmandu())
        .unwrap()
        .value;
    assert_eq!(angles.len(), ends.len());
    ends.iter()
        .zip(&angles)
        .map(|((at, step, which), read)| {
            assert_eq!(read.at, *at);
            let deg = match *which {
                "elongation" => read.elongation_deg,
                "moon" => read.moon_deg,
                _ => read.yoga_deg,
            };
            off_grid(deg, *step)
        })
        .fold(0.0, f64::max)
}

#[test]
fn every_limb_end_the_search_found_sits_on_the_grid_under_drik_and_the_committee() {
    for profile in ["nepali-drik", "nepali-committee"] {
        let sdk = context(profile, None);
        for (from, to) in [
            (date(2026, 11, 1), date(2026, 11, 30)),
            (date(1900, 3, 1), date(1900, 3, 30)),
        ] {
            let worst = worst_off_grid(&sdk, &from, &to);
            assert!(
                worst <= ON_THE_GRID_DEG,
                "{profile} from {from}: {worst}° off the grid"
            );
        }
    }
}

#[test]
fn every_knob_the_limbs_read_the_angles_read_too() {
    // Each knob the brief names, the one the old road through `positions`
    // could not express among them: a true basis, true places, a
    // topocentric panchanga and a custom ayanamsha.
    for patch in [
        r#"{"frame": {"ayanamsha_basis": "MEAN"}}"#,
        r#"{"frame": {"ayanamsha_basis": "TRUE"}}"#,
        r#"{"frame": {"positions": "TRUE"}}"#,
        r#"{"panchanga": {"centre": "TOPOCENTRIC"}}"#,
        r#"{"frame": {"ayanamsha": {"kind": "CUSTOM", "epoch_jd_tt": 2451545.0, "value_deg": 23.85, "rate_deg_per_year": 0.013969}}}"#,
    ] {
        let sdk = context("nepali-drik", Some(patch));
        let worst = worst_off_grid(&sdk, &date(2026, 6, 1), &date(2026, 6, 15));
        assert!(worst <= ON_THE_GRID_DEG, "{patch}: {worst}° off the grid");
    }
}

#[test]
fn the_angles_name_the_limb_the_day_holds() {
    let sdk = context("nepali-drik", None);
    let day = sdk
        .almanac()
        .of(
            &date(2026, 11, 25),
            &date(2026, 11, 25),
            &kathmandu(),
            NEPAL,
        )
        .unwrap()
        .value
        .remove(0);
    let tithi = &day.limbs.tithi[0];
    let yoga = &day.limbs.yoga[0];
    let star = &day.limbs.nakshatra[0];
    // The middle of each span, where the member is held whole.
    let middle = |from: JulianDay<Utc>, to: JulianDay<Utc>| {
        JulianDay::<Utc>::literal(f64::midpoint(from.get(), to.get()))
    };
    let angles = sdk
        .almanac()
        .limb_angles(
            &[
                middle(tithi.whole.from, tithi.whole.to),
                middle(yoga.whole.from, yoga.whole.to),
                middle(star.whole.from, star.whole.to),
            ],
            &kathmandu(),
        )
        .unwrap();
    assert_eq!(angles.value[0].tithi(), tithi.member);
    assert_eq!(angles.value[1].yoga(), yoga.member);
    assert_eq!(angles.value[2].nakshatra(), star.member);
    // The answer is sealed over its value.
    assert_eq!(
        angles.provenance.content_hash,
        teistro::content_hash(&angles.value)
    );
}

#[test]
fn the_angles_refuse_no_instants_and_a_context_with_no_sky() {
    let sdk = context("nepali-drik", None);
    let none = sdk.almanac().limb_angles(&[], &kathmandu()).unwrap_err();
    assert_eq!(
        (none.status, none.field()),
        (Status::InvalidArg, Some("instants"))
    );
    let skyless = Context::builder()
        .ephemeris([Ephemeris::None])
        .build()
        .unwrap();
    let at = JulianDay::<Utc>::literal(2_461_345.25);
    assert_eq!(
        skyless
            .almanac()
            .limb_angles(&[at], &kathmandu())
            .unwrap_err()
            .status,
        Status::Capability
    );
}

/// The intervals of a kind, as raw instants.
fn spans_of(found: &[teistro::Blackout], kind: BlackoutKind) -> Vec<(f64, f64)> {
    found
        .iter()
        .filter(|b| b.kind == kind)
        .map(|b| (b.at.from.get(), b.at.to.get()))
        .collect()
}

#[test]
fn the_malmas_is_the_run_of_days_the_almanac_marks_adhika() {
    for profile in ["nepali-drik", "nepali-committee"] {
        let sdk = context(profile, None);
        let (first, last) = (date(2026, 4, 1), date(2026, 7, 31));
        let season = sdk
            .almanac()
            .blackouts(&first, &last, NEPAL, &[BlackoutKind::AdhikaMasa])
            .unwrap()
            .value;
        // 2026's adhika Jyeshtha, one span.
        let malmas = spans_of(&season, BlackoutKind::AdhikaMasa);
        assert_eq!(malmas.len(), 1, "{profile}: {malmas:?}");
        let (from, to) = malmas[0];
        // Read back from the almanac: a day is adhika exactly when its
        // sunrise falls inside the span.
        let days = sdk
            .almanac()
            .of(&first, &last, &kathmandu(), NEPAL)
            .unwrap()
            .value;
        for day in &days {
            let sunrise = day.day.sunrise.get();
            let inside = from <= sunrise && sunrise < to;
            assert_eq!(
                day.month.kind == MonthKind::Adhika,
                inside,
                "{profile} {}",
                day.day.date
            );
        }
    }
}

#[test]
fn kharmas_is_the_sun_in_dhanu_and_meena_and_chaturmas_spans_its_eleventh_to_eleventh() {
    let sdk = context("nepali-drik", None);
    let (first, last) = (date(2026, 1, 1), date(2026, 12, 31));
    let year = sdk.almanac().blackouts(&first, &last, NEPAL, &[]).unwrap();
    let season = &year.value;
    // Every kind found is one the Sun and the Moon make, in order.
    assert!(season.iter().all(|b| teistro::SKY_KINDS.contains(&b.kind)));
    assert!(
        season
            .windows(2)
            .all(|pair| pair[0].at.from.get() <= pair[1].at.from.get())
    );
    // Kharmas: the Sun's Dhanu clipped at the year's start, its Meena, and
    // its Dhanu again in December.
    let kharmas = spans_of(season, BlackoutKind::Kharmas);
    assert_eq!(kharmas.len(), 3, "{kharmas:?}");
    // Chaturmas: Ashadha's bright eleventh to Kartika's, about four months.
    let chaturmas = spans_of(season, BlackoutKind::Chaturmas);
    assert_eq!(chaturmas.len(), 1);
    let (from, to) = chaturmas[0];
    assert!((115.0..150.0).contains(&(to - from)), "{chaturmas:?}");
    // Each end is where the day holding it opens or runs in the eleventh.
    let days = sdk
        .almanac()
        .of(&first, &last, &kathmandu(), NEPAL)
        .unwrap()
        .value;
    for at in [from, to] {
        let holding = days
            .iter()
            .flat_map(|day| &day.limbs.tithi)
            .find(|span| span.whole.from.get() <= at && at < span.whole.to.get())
            .unwrap();
        assert_eq!(holding.member, teistro::catalogue::Tithi::ShuklaEkadashi);
        assert!((holding.whole.from.get() - at).abs() < 1e-6);
    }
    // One kind asked, one kind answered; the same spans.
    let only = sdk
        .almanac()
        .blackouts(&first, &last, NEPAL, &[BlackoutKind::Chaturmas])
        .unwrap()
        .value;
    assert_eq!(spans_of(&only, BlackoutKind::Chaturmas), chaturmas);
    assert_eq!(only.len(), 1);
}

#[test]
fn a_kind_the_sun_and_the_moon_do_not_make_is_refused() {
    let sdk = context("nepali-drik", None);
    let asta = sdk
        .almanac()
        .blackouts(
            &date(2026, 1, 1),
            &date(2026, 1, 31),
            NEPAL,
            &[BlackoutKind::ShukraAsta],
        )
        .unwrap_err();
    assert_eq!(
        (asta.status, asta.field()),
        (Status::InvalidArg, Some("kinds"))
    );
    let reversed = sdk
        .almanac()
        .blackouts(&date(2026, 2, 1), &date(2026, 1, 1), NEPAL, &[])
        .unwrap_err();
    assert_eq!(reversed.status, Status::InvalidArg);
}

#[test]
fn the_blackouts_record_writes_each_kind_in_full_and_seals_a_zone_apart() {
    let sdk = context("nepali-drik", None);
    let record = teistro::records::record("almanac.blackouts").unwrap();
    let by_offset = record
        .answer(
            &sdk,
            r#"{"first": {"year": 2026, "month": 12, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
                "utcOffsetSeconds": 20700, "kinds": ["KHARMAS"]}"#,
        )
        .unwrap();
    assert_eq!(by_offset.value[0]["kind"], "blackout_kind.KHARMAS");
    let by_zone = record
        .answer(
            &sdk,
            r#"{"first": {"year": 2026, "month": 12, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
                "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}, "kinds": ["KHARMAS"]}"#,
        )
        .unwrap();
    assert_eq!(by_zone.value, by_offset.value);
    let hash =
        |answered: &teistro::records::Answered| answered.provenance.as_ref().unwrap().input_hash;
    assert_ne!(hash(&by_zone), hash(&by_offset));
}

#[test]
fn the_limb_angles_record_answers_each_instant_in_order() {
    let sdk = context("nepali-drik", None);
    let record = teistro::records::record("almanac.limbAngles").unwrap();
    let answered = record
        .answer(
            &sdk,
            r#"{"instants": [2461345.25, 2461345.75], "latitudeDeg": 27.7172, "longitudeDeg": 85.324}"#,
        )
        .unwrap();
    let list = answered.value.as_array().unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[1]["at"], 2_461_345.75);
}

#[test]
fn every_seen_eclipse_carries_its_vedha_in_every_build() {
    // The vedha is the almanac's (SR-132): a build without the muhurta
    // family answers it as the full build does.
    let sdk = context("nepali-drik", None);
    let year = sdk
        .almanac()
        .eclipses(&date(2025, 1, 1), &date(2025, 12, 31), &kathmandu(), NEPAL)
        .unwrap()
        .value;
    let seen: Vec<_> = year
        .lunar
        .iter()
        .filter(|lunar| lunar.here.umbral_seen.is_some())
        .collect();
    assert_ne!(seen.len(), 0);
    for lunar in seen {
        let vedha = lunar.vedha.unwrap();
        let first = lunar.here.umbral_seen.unwrap().from.get();
        // Three or four praharas before the first moment seen.
        assert!(vedha.from.get() < first && first - vedha.from.get() < 1.0);
    }
}

/// The Sun's crossings at Kathmandu on 14 December 2026 against NOAA's
/// solar calculator (its equations, after Meeus, good to about a minute
/// for these dates), at the three altitudes a twilight table and a
/// golden hour read; and two polar days (#547).
#[test]
fn the_suns_crossings_match_an_independent_reckoning_and_name_polar_days() {
    use teistro::{CrossingState, SunCrossingsRequest};
    let sdk = context("nepali-drik", None);
    let asked = SunCrossingsRequest::from_json(
        r#"{"first": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172,
            "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700,
            "altitudesDeg": [-18, -6, 6]}"#,
    )
    .unwrap();
    let day = &sdk.almanac().sun_crossings(&asked).unwrap().value[0];
    // NOAA's equations at the same place and date, UTC Julian days.
    let reference = [
        (-18.0, 2_461_388.484_399, 2_461_389.033_959),
        (-6.0, 2_461_388.524_536, 2_461_388.993_820),
        (6.0, 2_461_388.566_666, 2_461_388.951_688),
    ];
    let minute = 1.0 / 1440.0;
    for (crossing, (altitude, rise, set)) in day.altitudes.iter().zip(reference) {
        assert_eq!(crossing.altitude_deg, altitude);
        assert_eq!(crossing.state, CrossingState::Crosses);
        assert_eq!(
            (crossing.rises.len(), crossing.sets.len()),
            (1, 1),
            "{altitude}"
        );
        assert!(
            (crossing.rises[0].get() - rise).abs() < 1.5 * minute,
            "{altitude} rise"
        );
        assert!(
            (crossing.sets[0].get() - set).abs() < 1.5 * minute,
            "{altitude} set"
        );
    }
    // Tromsø: in midwinter the Sun's noon is some three degrees below the
    // horizon, so it crosses −6° and never reaches +6°; at midsummer its
    // midnight is some three degrees above it (69.65 + 23.44 − 90), so it
    // never sinks to −6° and still dips below +6°.
    let tromso = |month: u8, day: u8| {
        let asked = SunCrossingsRequest::from_json(&format!(
            r#"{{"first": {{"year": 2026, "month": {month}, "day": {day}}}, "latitudeDeg": 69.65,
                "longitudeDeg": 18.96, "utcOffsetSeconds": 3600, "altitudesDeg": [-18, -6, 6]}}"#
        ))
        .unwrap();
        sdk.almanac().sun_crossings(&asked).unwrap().value[0]
            .altitudes
            .iter()
            .map(|crossing| crossing.state)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        tromso(12, 21),
        [
            CrossingState::Crosses,
            CrossingState::Crosses,
            CrossingState::AlwaysBelow
        ]
    );
    assert_eq!(
        tromso(6, 21),
        [
            CrossingState::AlwaysAbove,
            CrossingState::AlwaysAbove,
            CrossingState::Crosses
        ]
    );
}

/// The sky state against independent reckonings (#558), with the
/// tolerances the issue sets: the lit fraction within 0.005, the bright
/// limb within 1°, the altitudes and azimuths within 0.1°.
///
/// The Moon's light is Meeus's worked examples 48.a and 48.b
/// (*Astronomical Algorithms*, 1992 April 12 at 0h TD: k = 0.6786,
/// χ = 285.0°). The places at Palomar at that instant are reckoned in
/// Python from Meeus's own apparent places of the Sun and the Moon then
/// (examples 47.a and 48.a), with his sidereal time (12.4), nutation,
/// parallax (ch. 40) and transformation (13.5, 13.6). The Sun at
/// Kathmandu on 14 December 2026 is NOAA's solar equations'.
#[test]
fn the_sky_state_matches_meeus_and_noaa() {
    use teistro::SkyStateRequest;
    let sdk = context("nepali-drik", None);
    let state = |instants: &str, place: &str| {
        let asked = SkyStateRequest::from_json(&format!(
            r#"{{"instants": [{instants}], {place}, "utcOffsetSeconds": 0}}"#
        ))
        .unwrap();
        sdk.almanac().sky_state(&asked).unwrap().value
    };
    let near = |found: f64, reference: f64, within: f64, what: &str| {
        let off = (found - reference + 540.0).rem_euclid(360.0) - 180.0;
        assert!(off.abs() < within, "{what}: {found} against {reference}");
    };
    // 1992 April 12, 0h TD, less Delta T's 59 s.
    let at = 2_448_724.5 - 59.0 / 86_400.0;
    let palomar = r#""latitudeDeg": 33.356111, "longitudeDeg": -116.8625, "altitudeM": 1706"#;
    let meeus = state(&at.to_string(), palomar)[0];
    let light = meeus.moon_light;
    assert!(
        (light.lit_fraction - 0.6786).abs() < 0.005,
        "{}",
        light.lit_fraction
    );
    near(light.bright_limb_deg, 285.0, 1.0, "the bright limb");
    near(light.phase_angle_deg, 69.0756, 0.6, "the phase angle");
    near(
        meeus.sun.altitude_deg,
        27.519_813,
        0.1,
        "the Sun's altitude",
    );
    near(meeus.sun.azimuth_deg, 262.016_811, 0.1, "the Sun's azimuth");
    near(
        meeus.moon.altitude_deg,
        38.836_582,
        0.1,
        "the Moon's altitude",
    );
    near(
        meeus.moon.azimuth_deg,
        100.068_645,
        0.1,
        "the Moon's azimuth",
    );
    assert!(meeus.sun.refracted_altitude_deg > meeus.sun.altitude_deg);
    // NOAA's equations at Kathmandu: 08:09, 11:45 and 14:09 local time.
    let kathmandu = r#""latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400"#;
    let noaa = [
        (2_461_388.6, 14.857_317, 126.856_450),
        (2_461_388.75, 38.971_639, 176.085_284),
        (2_461_388.85, 30.095_755, 214.994_547),
    ];
    let instants = noaa.map(|(at, _, _)| at.to_string()).join(", ");
    for (moment, (at, altitude, azimuth)) in state(&instants, kathmandu).iter().zip(noaa) {
        near(
            moment.sun.altitude_deg,
            altitude,
            0.1,
            &format!("{at} altitude"),
        );
        near(
            moment.sun.azimuth_deg,
            azimuth,
            0.1,
            &format!("{at} azimuth"),
        );
    }
}

/// The Moon's light follows the month: nearly whole at a full Moon and
/// nearly dark at a new one, its bright limb to the west while it waxes
/// and to the east while it wanes (#558).
#[test]
fn the_moons_light_follows_the_month() {
    use teistro::SkyStateRequest;
    let sdk = context("nepali-drik", None);
    // The mean lunation's phases from the new Moon of 6 January 2000
    // (JD 2451550.26, 29.530589 days): a last quarter, a new Moon, a first
    // quarter and a full Moon of December 2026 and January 2027. A true
    // phase falls within some fourteen hours of the mean one.
    let asked = SkyStateRequest::from_json(
        r#"{"instants": [2461376.56, 2461383.95, 2461391.33, 2461398.71],
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700}"#,
    )
    .unwrap();
    let light: Vec<_> = sdk
        .almanac()
        .sky_state(&asked)
        .unwrap()
        .value
        .iter()
        .map(|moment| moment.moon_light)
        .collect();
    let (last_quarter, new, first_quarter, full) = (light[0], light[1], light[2], light[3]);
    assert!(
        new.lit_fraction < 0.01 && full.lit_fraction > 0.97,
        "{light:?}"
    );
    for quarter in [last_quarter, first_quarter] {
        assert!((0.3..0.7).contains(&quarter.lit_fraction), "{quarter:?}");
    }
    // Waxing, the bright limb faces west; waning, east.
    assert!(
        (180.0..360.0).contains(&first_quarter.bright_limb_deg),
        "{first_quarter:?}"
    );
    assert!(
        (0.0..180.0).contains(&last_quarter.bright_limb_deg),
        "{last_quarter:?}"
    );
}

/// The limbs explained (#557) over two months at Kathmandu: every member
/// and time is the day's own; the tithi of the sunrise stands where the
/// elongation then is; the padas divide each nakshatra without a gap;
/// and the run shows a vriddhi, a tithi named by two sunrises that names
/// the next day too, and a kshaya, a tithi that names no day.
#[test]
fn the_limbs_explained_are_the_days_own_and_show_a_vriddhi_and_a_kshaya() {
    use teistro::LimbDetailsRequest;
    use teistro::Sunrises;
    let sdk = context("nepali-drik", None);
    let (from, to) = (
        CalendarDate::defined(Calendar::Gregorian, 2026, 11, 1),
        CalendarDate::defined(Calendar::Gregorian, 2026, 12, 31),
    );
    let asked = LimbDetailsRequest::from_json(
        r#"{"first": {"year": 2026, "month": 11, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700}"#,
    )
    .unwrap();
    let explained = sdk.almanac().limb_details(&asked).unwrap().value;
    let days = sdk
        .almanac()
        .of(&from, &to, &kathmandu(), NEPAL)
        .unwrap()
        .value;
    assert_eq!(explained.len(), days.len());
    let (mut vriddhi, mut kshaya) = (0, 0);
    for (index, (read, day)) in explained.iter().zip(&days).enumerate() {
        assert_eq!(read.sunrise, day.day.sunrise);
        let members = |details: &[teistro::LimbDetail<teistro::catalogue::Tithi>]| {
            details
                .iter()
                .map(|detail| (detail.member, detail.whole))
                .collect::<Vec<_>>()
        };
        let own: Vec<_> = day
            .limbs
            .tithi
            .iter()
            .map(|span| (span.member, span.whole))
            .collect();
        assert_eq!(members(&read.tithi), own, "{}", read.date);
        let stars: Vec<_> = read.nakshatra.iter().map(|detail| detail.member).collect();
        let own_stars: Vec<_> = day.limbs.nakshatra.iter().map(|span| span.member).collect();
        assert_eq!(stars, own_stars, "{}", read.date);
        // The sunrise's tithi stands where the elongation is.
        let opening = &read.tithi[0];
        assert!(
            (opening.from_deg..opening.to_deg).contains(&read.at_sunrise.elongation_deg),
            "{}: {} not in {}..{}",
            read.date,
            read.at_sunrise.elongation_deg,
            opening.from_deg,
            opening.to_deg
        );
        // Each nakshatra's padas meet end to end, from its start to its end.
        for star in &read.nakshatra {
            let padas = &star.padas;
            assert_eq!(padas.len(), 4);
            assert!((padas[0].at.from.get() - star.whole.from.get()).abs() < 1e-6);
            assert!((padas[3].at.to.get() - star.whole.to.get()).abs() < 1e-6);
            for pair in padas.windows(2) {
                assert!((pair[0].at.to.get() - pair[1].at.from.get()).abs() < 1e-6);
            }
        }
        for tithi in &read.tithi {
            match tithi.sunrises {
                Sunrises::Both => {
                    // A vriddhi names the next day too.
                    vriddhi += 1;
                    if let Some(next) = explained.get(index + 1) {
                        assert_eq!(next.tithi[0].member, tithi.member, "{}", read.date);
                    }
                }
                Sunrises::Neither => {
                    // A kshaya names no day: neither this one nor the next.
                    kshaya += 1;
                    assert_ne!(read.tithi[0].member, tithi.member, "{}", read.date);
                    if let Some(next) = explained.get(index + 1) {
                        assert_ne!(next.tithi[0].member, tithi.member, "{}", read.date);
                    }
                }
                _ => {}
            }
        }
    }
    assert!(
        vriddhi > 0 && kshaya > 0,
        "{vriddhi} vriddhi, {kshaya} kshaya"
    );
}

/// A day series' window as a test compares it: kind, member, number,
/// from and to.
type Expected = (teistro::WindowKind, Option<String>, Option<u8>, f64, f64);

/// Each span's part inside the day, as a window of `kind`.
fn spans<T: teistro::catalogue::Catalogued>(
    kind: teistro::WindowKind,
    spans: &[teistro::Span<T>],
) -> Vec<Expected> {
    spans
        .iter()
        .map(|span| {
            (
                kind,
                Some(span.member.full_key()),
                None,
                span.inside.from.get(),
                span.inside.to.get(),
            )
        })
        .collect()
}

/// The windows a day's series must hold, written out from the day's own
/// fields, in no order.
fn expected_windows(day: &Panchanga) -> Vec<Expected> {
    use teistro::WindowKind;
    let mut expected: Vec<Expected> = Vec::new();
    let mut put = |kind, member: Option<String>, number, at: teistro::Interval| {
        expected.push((kind, member, number, at.from.get(), at.to.get()));
    };
    let (mut daylight, mut night) = (0_u8, 0_u8);
    for part in &day.choghadiya {
        let number = if part.is_daytime {
            daylight += 1;
            daylight
        } else {
            night += 1;
            night
        };
        put(
            WindowKind::Choghadiya,
            Some(part.choghadiya.full_key().to_owned()),
            Some(number),
            part.at,
        );
    }
    let named =
        |daytime, number| muhurta_of(daytime, number).map(|muhurta| muhurta.full_key().to_owned());
    for (daytime, half) in [(true, &day.muhurtas.daylight), (false, &day.muhurtas.night)] {
        for (number, at) in (1_u8..).zip(half) {
            put(
                WindowKind::Muhurta,
                named(daytime, number),
                Some(number),
                *at,
            );
        }
    }
    for kaala in &day.kaalas {
        let kind = match kaala.kaala.key() {
            "RAHU_KAALA" => WindowKind::RahuKaala,
            "YAMAGHANDA" => WindowKind::Yamaghanda,
            _ => WindowKind::GulikaKaala,
        };
        put(
            kind,
            Some(kaala.kaala.full_key().to_owned()),
            None,
            kaala.at,
        );
    }
    put(
        WindowKind::Abhijit,
        None,
        None,
        day.muhurtas.abhijit.unwrap(),
    );
    put(
        WindowKind::BrahmaMuhurta,
        None,
        None,
        day.muhurtas.brahma.unwrap(),
    );
    for durmuhurta in &day.durmuhurtas {
        put(
            WindowKind::Durmuhurta,
            named(durmuhurta.is_daytime, durmuhurta.number),
            Some(durmuhurta.number),
            durmuhurta.at,
        );
    }
    put(WindowKind::Godhuli, None, None, day.godhuli.unwrap());
    for hora in &day.horas {
        put(
            WindowKind::Hora,
            Some(hora.lord.full_key().to_owned()),
            Some(hora.number),
            teistro::Interval::literal(hora.start.get(), hora.end.get()),
        );
    }
    for vela in &day.velas {
        let kind = match vela.vela.key() {
            "VARA_VELA" => WindowKind::VaraVela,
            "KAALA_VELA" => WindowKind::KaalaVela,
            _ => WindowKind::KaalaRatri,
        };
        put(kind, Some(vela.vela.full_key().to_owned()), None, vela.at);
    }
    expected.extend(spans(WindowKind::Varjyam, &day.omens.varjyam));
    expected.extend(spans(WindowKind::AmritKalam, &day.omens.amrit_kalam));
    expected.extend(spans(WindowKind::AgniVasa, &day.agni_vasa()));
    expected.extend(spans(WindowKind::ShivaVasa, &day.shiva_vasa));
    expected.extend(spans(WindowKind::ChandraVasa, &day.chandra_vasa()));
    expected.extend(spans(WindowKind::RahuVasa, &day.rahu_vasa()));
    expected.extend(spans(WindowKind::BhadraVasa, &day.bhadra_vasa()));

    expected
}

/// Each window of a series carries a nature only where the catalogue
/// gives one, a count only for a vasa, and `daytime` exactly when it
/// begins between the day's sunrise and sunset.
fn holds_natures_counts_and_halves(series: &teistro::DaySeries, day: &Panchanga) {
    use teistro::{VasaCount, WindowKind};
    for window in &series.windows {
        // A choghadiya's and a kaala's nature is the catalogue's and a
        // hora's its lord's; no other window carries one.
        let natured = matches!(
            window.kind,
            WindowKind::Choghadiya
                | WindowKind::RahuKaala
                | WindowKind::Yamaghanda
                | WindowKind::GulikaKaala
                | WindowKind::Hora
        );
        assert_eq!(window.nature.is_some(), natured, "{:?}", window.kind);
        // Only a vasa says how it is counted.
        let counted = match window.kind {
            WindowKind::AgniVasa => Some(VasaCount::TithiAndVara),
            WindowKind::ShivaVasa => Some(VasaCount::TithiPrinted),
            WindowKind::ChandraVasa => Some(VasaCount::MoonSign),
            WindowKind::RahuVasa => Some(VasaCount::DaylightEighths),
            WindowKind::BhadraVasa => Some(VasaCount::MoonSignInVishti),
            _ => None,
        };
        assert_eq!(window.counted, counted, "{:?}", window.kind);
        assert_eq!(
            window.daytime,
            window.from.get() >= day.day.sunrise.get() && window.from.get() < day.day.sunset.get(),
            "{:?} {:?}",
            window.kind,
            window.number
        );
    }
}

/// A day's series (#556) holds every window the day's own answers hold,
/// and nothing else: on 14 December 2026 at Kathmandu each choghadiya,
/// muhurta, kaala, Abhijit, Brahma muhurta, durmuhurta, varjyam, amrit
/// kalam, hora, vela and vasa of the series is the interval of the same
/// member in the day asked on its own, with its velas.
#[test]
fn the_day_series_is_the_days_own_windows_in_order() {
    use teistro::{AlmanacRequest, DaySeriesRequest, WindowKind, ZoneSpec};
    let sdk = context("nepali-drik", None);
    let asked = DaySeriesRequest::from_json(
        r#"{"date": {"year": 2026, "month": 12, "day": 14}, "latitudeDeg": 27.7172,
            "longitudeDeg": 85.324, "altitudeM": 1400,
            "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}"#,
    )
    .unwrap();
    let series = sdk.almanac().day_series(&asked).unwrap().value;
    let on = date(2026, 12, 14);
    let day = sdk
        .almanac()
        .in_zone(
            &on,
            &on,
            &kathmandu(),
            &ZoneSpec::iana("Asia/Kathmandu"),
            &AlmanacRequest::new().with_velas(),
        )
        .unwrap()
        .days
        .value
        .remove(0);
    assert_eq!(
        (series.sunrise, series.sunset, series.next_sunrise),
        (day.day.sunrise, day.day.sunset, day.day.next_sunrise)
    );

    assert!(day.muhurtas.abhijit_effective, "a Monday");
    assert!(!day.velas.is_empty(), "asked for");
    let mut expected = expected_windows(&day);
    let mut found: Vec<Expected> = series
        .windows
        .iter()
        .map(|w| (w.kind, w.member.clone(), w.number, w.from.get(), w.to.get()))
        .collect();
    let order = |a: &Expected, b: &Expected| {
        a.0.cmp(&b.0)
            .then(a.3.total_cmp(&b.3))
            .then(a.1.cmp(&b.1))
            .then(a.2.cmp(&b.2))
    };
    found.sort_by(order);
    expected.sort_by(order);
    assert_eq!(found, expected);
    // The day holds each kind the issue names, and the vasas it computes.
    for kind in [
        WindowKind::Choghadiya,
        WindowKind::Muhurta,
        WindowKind::RahuKaala,
        WindowKind::Yamaghanda,
        WindowKind::GulikaKaala,
        WindowKind::Abhijit,
        WindowKind::BrahmaMuhurta,
        WindowKind::Durmuhurta,
        WindowKind::Godhuli,
        WindowKind::Hora,
        WindowKind::AgniVasa,
        WindowKind::ShivaVasa,
        WindowKind::ChandraVasa,
        WindowKind::RahuVasa,
    ] {
        assert!(
            series.windows.iter().any(|w| w.kind == kind),
            "{kind:?} missing"
        );
    }

    // In the order they begin, from Brahma muhurta to the night's last.
    assert!(
        series
            .windows
            .windows(2)
            .all(|pair| pair[0].from.get() <= pair[1].from.get())
    );
    assert_eq!(series.windows[0].kind, WindowKind::BrahmaMuhurta);
    holds_natures_counts_and_halves(&series, &day);
    let nature = |member: &str| {
        series
            .windows
            .iter()
            .find(|w| w.member.as_deref() == Some(member))
            .and_then(|w| w.nature)
            .map(teistro::catalogue::PeriodNature::key)
    };
    assert_eq!(nature("kaala.RAHU_KAALA"), Some("BAD"));
    assert_eq!(nature("kaala.GULIKA_KAALA"), Some("NEUTRAL"));
    assert_eq!(nature("graha.JUPITER"), Some("GOOD"));
    assert_eq!(nature("graha.SATURN"), Some("BAD"));
}

/// One kind's parts of each day, read straight from the day's answer:
/// the part inside the day and the member it carries, as a range's spans
/// name it.
fn day_parts(kind: teistro::RangeSpanKind, day: &Panchanga) -> Vec<(Option<String>, f64, f64)> {
    use teistro::RangeSpanKind;
    use teistro::catalogue::{Karana, Rashi, TithiClass};
    let part = |member: Option<String>, inside: teistro::Interval| {
        (member, inside.from.get(), inside.to.get())
    };
    match kind {
        RangeSpanKind::Panchaka => day
            .omens
            .panchaka
            .iter()
            .map(|star| {
                let named = day
                    .named_panchaka
                    .as_ref()
                    .map(|named| named.member.full_key().to_owned());
                part(named, star.inside)
            })
            .collect(),
        RangeSpanKind::Bhadra => day
            .limbs
            .karana
            .iter()
            .filter(|span| span.member == Karana::Vishti)
            .map(|span| part(None, span.inside))
            .collect(),
        RangeSpanKind::Kharmas => day
            .sun
            .signs
            .iter()
            .filter(|span| matches!(span.member, Rashi::Sagittarius | Rashi::Pisces))
            .map(|span| part(Some(span.member.full_key().to_owned()), span.inside))
            .collect(),
        RangeSpanKind::Rikta => day
            .limbs
            .tithi
            .iter()
            .filter(|span| span.member.attributes().class == TithiClass::Rikta)
            .map(|span| part(Some(span.member.full_key().to_owned()), span.inside))
            .collect(),
        RangeSpanKind::Malmas => Vec::new(),
    }
    .into_iter()
    .filter(|(_, from, to)| from < to)
    .collect()
}

/// One kind's spans held to the days' parts: every part in exactly one
/// span with its member, every span exactly the parts it holds, and no two
/// spans with one member touching.
fn holds_to_the_parts(
    kind: teistro::RangeSpanKind,
    spans: &[teistro::RangeSpan],
    days: &[Panchanga],
) {
    let tolerance = 1e-9;
    let of_kind: Vec<_> = spans.iter().filter(|span| span.kind == kind).collect();
    assert!(!of_kind.is_empty(), "{kind:?}");
    let parts: Vec<_> = days.iter().flat_map(|day| day_parts(kind, day)).collect();
    // Every part lies in exactly one span, with the span's member.
    for (member, from, to) in &parts {
        let holding: Vec<_> = of_kind
            .iter()
            .filter(|span| span.from.get() - tolerance <= *from && *to <= span.to.get() + tolerance)
            .collect();
        assert_eq!(holding.len(), 1, "{kind:?} {member:?} {from} {to}");
        assert_eq!(&holding[0].member, member, "{kind:?} at {from}");
    }
    // Every span is exactly the parts it holds: their lengths sum to
    // its own, so they tile it with no gap.
    for span in &of_kind {
        let covered: f64 = parts
            .iter()
            .filter(|(_, from, to)| {
                span.from.get() - tolerance <= *from && *to <= span.to.get() + tolerance
            })
            .map(|(_, from, to)| to - from)
            .sum();
        let length = span.to.get() - span.from.get();
        assert!(
            (covered - length).abs() < 1e-7,
            "{kind:?} {span:?}: {covered} of {length}"
        );
    }
    // Joined as far as they go: two spans with one member never touch.
    for pair in of_kind.windows(2) {
        assert!(pair[0].to.get() <= pair[1].from.get(), "{kind:?} in order");
        assert!(
            pair[0].member != pair[1].member || pair[0].to.get() < pair[1].from.get(),
            "{kind:?} {pair:?}"
        );
    }
}

/// Kharmas and malmas read back against the season's own blackouts,
/// found by a search of their own, over 2026.
fn agrees_with_the_season(
    sdk: &Context,
    spans: &[teistro::RangeSpan],
    (opened, closed): (f64, f64),
) {
    use teistro::RangeSpanKind;
    let (first, last) = (date(2026, 1, 1), date(2026, 12, 31));
    // Read back against the season's own blackouts, found by a search of
    // their own: kharmas and the adhika month to a minute. The season is
    // clipped to civil days and the spans to sunrises, so both are held
    // inside the narrower of the two, the range less its last day.
    let season = sdk
        .almanac()
        .blackouts(
            &first,
            &last,
            NEPAL,
            &[BlackoutKind::Kharmas, BlackoutKind::AdhikaMasa],
        )
        .unwrap()
        .value;
    let minute = 1.0 / 1440.0;
    for (kind, blackout) in [
        (RangeSpanKind::Kharmas, BlackoutKind::Kharmas),
        (RangeSpanKind::Malmas, BlackoutKind::AdhikaMasa),
    ] {
        let held = |(from, to): (f64, f64)| (from.max(opened), to.min(closed - 1.0));
        let ours: Vec<(f64, f64)> = spans
            .iter()
            .filter(|span| span.kind == kind)
            .map(|span| held((span.from.get(), span.to.get())))
            .filter(|(from, to)| from < to)
            .collect();
        let theirs: Vec<(f64, f64)> = spans_of(&season, blackout)
            .into_iter()
            .map(held)
            .filter(|(from, to)| from < to)
            .collect();
        assert_eq!(ours.len(), theirs.len(), "{kind:?}: {ours:?} {theirs:?}");
        for ((a, b), (c, d)) in ours.iter().zip(&theirs) {
            assert!(
                (a - c).abs() < minute && (b - d).abs() < minute,
                "{kind:?}: {a} {b} against {c} {d}"
            );
        }
    }
}

/// A year at Kathmandu: every span of every kind covers exactly the
/// per-day parts it joins, no two of a kind with one member touch, and
/// kharmas and malmas agree with the season's own blackouts (#555).
#[test]
fn a_years_spans_cover_exactly_the_parts_of_its_days() {
    use teistro::{RangeSpanKind, RangeSpansRequest};
    let sdk = context(
        "nepali-drik",
        Some(r#"{"panchanga": {"panchaka_name": "WEEKDAY"}}"#),
    );
    let asked = RangeSpansRequest::from_json(
        r#"{"first": {"year": 2026, "month": 1, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
            "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"},
            "kinds": ["PANCHAKA", "BHADRA", "KHARMAS", "MALMAS", "RIKTA"]}"#,
    )
    .unwrap();
    let answer = sdk.almanac().range_spans(&asked).unwrap();
    assert_eq!(
        answer.provenance.content_hash,
        teistro::content_hash(&answer.value)
    );
    let spans = answer.value;
    let (first, last) = (date(2026, 1, 1), date(2026, 12, 31));
    let days = sdk
        .almanac()
        .of(&first, &last, &kathmandu(), NEPAL)
        .unwrap()
        .value;
    let (opened, closed) = (
        days[0].window.from.get(),
        days[days.len() - 1].window.to.get(),
    );
    // The kinds come in the order asked, each in the order its spans begin.
    let order: Vec<RangeSpanKind> = spans.iter().map(|span| span.kind).collect();
    let mut kinds = order.clone();
    kinds.dedup();
    assert_eq!(
        kinds,
        [
            RangeSpanKind::Panchaka,
            RangeSpanKind::Bhadra,
            RangeSpanKind::Kharmas,
            RangeSpanKind::Malmas,
            RangeSpanKind::Rikta
        ]
    );
    for span in &spans {
        assert!(
            opened <= span.from.get() && span.from.get() < span.to.get() && span.to.get() <= closed,
            "{span:?}"
        );
    }
    for kind in [
        RangeSpanKind::Panchaka,
        RangeSpanKind::Bhadra,
        RangeSpanKind::Kharmas,
        RangeSpanKind::Rikta,
    ] {
        holds_to_the_parts(kind, &spans, &days);
    }
    // The panchaka: one span a run, some thirteen a year, each four to
    // five and a half days long unless the range cuts it.
    let runs: Vec<_> = spans
        .iter()
        .filter(|span| span.kind == RangeSpanKind::Panchaka)
        .collect();
    assert!((12..=15).contains(&runs.len()), "{}", runs.len());
    for run in &runs {
        let length = run.to.get() - run.from.get();
        let cut = run.from.get() == opened || run.to.get() == closed;
        assert!(cut || (3.5..6.0).contains(&length), "{run:?}: {length}");
    }
    // The malmas: 2026's adhika Jyeshtha, new moon to new moon, holding
    // the opening of every day the almanac marks adhika and no other.
    let malmas: Vec<_> = spans
        .iter()
        .filter(|span| span.kind == RangeSpanKind::Malmas)
        .collect();
    assert_eq!(malmas.len(), 1, "{malmas:?}");
    assert_eq!(malmas[0].member.as_deref(), Some("masa.JYESHTHA"));
    for day in &days {
        let opens = day.window.from.get();
        let inside = malmas[0].from.get() <= opens && opens < malmas[0].to.get();
        assert_eq!(
            day.month.kind == MonthKind::Adhika,
            inside,
            "{}",
            day.day.date
        );
    }
    agrees_with_the_season(&sdk, &spans, (opened, closed));
}

/// Under `panchanga.panchaka_name: NONE` a panchaka is still one span a
/// run, the same runs, with no member (#555, the consumer's D-388).
#[test]
fn an_unnamed_panchaka_is_still_one_span_a_run() {
    use teistro::{RangeSpanKind, RangeSpansRequest};
    let asked = RangeSpansRequest::from_json(
        r#"{"first": {"year": 2026, "month": 11, "day": 1}, "last": {"year": 2026, "month": 12, "day": 31},
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
            "utcOffsetSeconds": 20700, "kinds": ["PANCHAKA"]}"#,
    )
    .unwrap();
    let runs = |name: &str| {
        let sdk = context(
            "nepali-drik",
            Some(&format!(
                r#"{{"panchanga": {{"panchaka_name": "{name}"}}}}"#
            )),
        );
        let answer = sdk.almanac().range_spans(&asked).unwrap();
        let named = answer
            .provenance
            .applied_conventions
            .iter()
            .any(|convention| convention.knob == "panchanga.panchaka_name");
        (answer.value, named)
    };
    let (weekday, named) = runs("WEEKDAY");
    let (none, unnamed) = runs("NONE");
    assert!(named && !unnamed);
    assert!(weekday.len() >= 2, "{weekday:?}");
    assert_eq!(weekday.len(), none.len());
    for (named, bare) in weekday.iter().zip(&none) {
        assert_eq!(
            (named.kind, named.from, named.to),
            (RangeSpanKind::Panchaka, bare.from, bare.to)
        );
        assert_eq!(bare.member, None);
    }
    assert!(weekday.iter().any(|run| run.member.is_some()));
}

/// The kinds are refused empty, unknown or misspelt, by name (#555).
#[test]
fn a_range_spans_request_refuses_what_it_cannot_answer() {
    use teistro::RangeSpansRequest;
    let with = |kinds: &str| {
        RangeSpansRequest::from_json(&format!(
            r#"{{"first": {{"year": 2026, "month": 12, "day": 1}}, "latitudeDeg": 27.7172,
                "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "kinds": {kinds}}}"#
        ))
    };
    for kinds in ["[]", r#"["WEDDING_DAYS"]"#, r#"["panchaka"]"#] {
        let refused = with(kinds).unwrap_err();
        assert_eq!(refused.status, Status::InvalidArg, "{kinds}");
        assert!(
            refused
                .field()
                .is_some_and(|field| field.starts_with("rangeSpans")),
            "{kinds}: {:?}",
            refused.field()
        );
    }
    let sdk = context("nepali-drik", None);
    let long = RangeSpansRequest::from_json(
        r#"{"first": {"year": 2026, "month": 1, "day": 1}, "last": {"year": 2027, "month": 1, "day": 2},
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700, "kinds": ["RIKTA"]}"#,
    )
    .unwrap();
    assert_eq!(
        sdk.almanac().range_spans(&long).unwrap_err().status,
        Status::OutOfRange
    );
}
