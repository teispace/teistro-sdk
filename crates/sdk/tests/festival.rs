//! Festival rules through the façade (`03-design/festival-rules.md` §4.3):
//! a year's observances over days founded once, each rule once, nothing
//! left unjudged, the widening declared, and a bad rule refused by the
//! place it holds in the request.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "tests fail by panicking and index what they asked for"
)]

use std::collections::BTreeSet;

use teistro::catalogue::Calendar;
use teistro::festival::{
    Edge, FestivalRule, FollowingRule, Guard, MalamasaClause, Predicate, Which,
};
use teistro::muhurta::ActivityRules;
use teistro::quantity::{Altitude, Latitude, Longitude, Place};
use teistro::{
    AlmanacRequest, CalendarDate, Context, Ephemeris, FestivalPack, FestivalRequest,
    MuhurtaRequest, UtcOffset,
};

fn context() -> Context {
    Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .build()
        .unwrap()
}

fn delhi() -> Place {
    Place::new(
        Latitude::literal(28.6139),
        Longitude::literal(77.209),
        Altitude::literal(216.0),
    )
}

fn year(year: i32) -> (CalendarDate, CalendarDate) {
    (
        CalendarDate::defined(Calendar::Gregorian, year, 1, 1),
        CalendarDate::defined(Calendar::Gregorian, year, 12, 31),
    )
}

#[test]
fn a_year_holds_each_shipped_rule_once_in_its_season() {
    let (from, to) = year(2026);
    let found = context()
        .almanac()
        .festivals(
            &from,
            &to,
            &delhi(),
            UtcOffset::literal(5, 30, 0),
            &FestivalRequest::from(FestivalPack::Nepal),
        )
        .unwrap();
    assert!(
        found.value.unjudged.is_empty(),
        "{:?}",
        found.value.unjudged
    );
    // Each in the Gregorian months its lunar month reaches.
    // The pack's rules of one month, less the monthly full-moon fast.
    let (shipped, counted) = (
        FestivalRule::nepal()
            .into_iter()
            .filter(|rule| rule.month.is_some())
            .collect::<Vec<_>>(),
        FollowingRule::nepal(),
    );
    let seasons = [
        ("RAMA_NAVAMI", 3..=4),
        ("JANMASHTAMI", 8..=9),
        ("VIJAYA_DASHAMI", 9..=10),
        ("LAKSHMI_PUJA", 10..=11),
        ("HARITALIKA", 8..=9),
        ("NAVARATRA_ARAMBHA", 9..=10),
        ("YAMA_DWITIYA", 10..=11),
        ("SHIVARATRI", 2..=3),
        ("RAKSHABANDHAN", 7..=8),
        ("BALI_PRATIPADA", 10..=11),
        ("HOLIKA", 2..=3),
        ("UPAKARMA_MADHYANDINA", 7..=8),
        ("UPAKARMA_TAITTIRIYA", 7..=8),
        ("UPAKARMA_SAMAVEDI", 8..=9),
        ("HOLI_HILLS", 2..=3),
        ("HOLI_TERAI", 2..=3),
    ];
    assert_eq!(
        seasons.iter().map(|(rule, _)| *rule).collect::<Vec<_>>(),
        shipped
            .iter()
            .map(|rule| rule.key.as_str())
            .chain(counted.iter().map(|rule| rule.key.as_str()))
            .collect::<Vec<_>>(),
        "every shipped rule has its season here"
    );
    for (rule, months) in seasons {
        let days: Vec<_> = found
            .value
            .observances
            .iter()
            .filter(|observance| observance.rule == rule)
            .collect();
        assert_eq!(days.len(), 1, "{rule}: {days:?}");
        assert!(
            months.contains(&days[0].day.month),
            "{rule} on {}",
            days[0].day
        );
    }
    // Two Ekadashis a lunar month, so 24 to 26 a year, the same number
    // under each observer.
    for rule in [
        "EKADASHI_VAISHNAVA",
        "EKADASHI_SMARTA",
        "EKADASHI_SMARTA_RENUNCIANT",
    ] {
        let fasts = found
            .value
            .ekadashis
            .iter()
            .filter(|fast| fast.rule == rule)
            .count();
        assert!((24..=26).contains(&fasts), "{rule}: {fasts}");
    }
    // The hills keep Holi on the fire's day, the Terai on the day after.
    let day = |rule: &str| {
        found
            .value
            .observances
            .iter()
            .find(|observance| observance.rule == rule)
            .map(|observance| observance.day.clone())
            .unwrap()
    };
    assert_eq!(day("HOLI_HILLS"), day("HOLIKA"));
    assert_eq!(day("HOLI_TERAI").day, day("HOLIKA").day + 1);
    let widened = found
        .provenance
        .applied_conventions
        .iter()
        .find(|convention| convention.knob == "festival.days")
        .unwrap();
    assert_eq!(widened.value, "GREGORIAN 2025-12-29..GREGORIAN 2027-01-03");
}

#[test]
fn a_rule_is_refused_by_its_place_in_the_request() {
    let (from, to) = year(2026);
    let mut rules = FestivalRule::dharmasindhu();
    rules[2].decide.push(Guard::new(
        [Predicate::Lasts {
            day: Which::Later,
            from: Edge::Sunset,
            ghatis: 0,
        }],
        teistro::festival::Choice::Later,
    ));
    let error = context()
        .almanac()
        .festivals(
            &from,
            &to,
            &delhi(),
            UtcOffset::literal(5, 30, 0),
            &FestivalRequest::new(rules),
        )
        .unwrap_err();
    assert_eq!(error.field(), Some("rules[2].decide.when.ghatis"));
}

#[test]
fn the_answer_alone_and_beside_its_days_agree_and_the_days_are_the_almanacs() {
    let sdk = context();
    let (from, to) = (
        CalendarDate::defined(Calendar::Gregorian, 2026, 10, 15),
        CalendarDate::defined(Calendar::Gregorian, 2026, 11, 10),
    );
    let clock = UtcOffset::literal(5, 30, 0);
    let asked = FestivalRequest::from(FestivalPack::Dharmasindhu);
    let alone = sdk
        .almanac()
        .festivals(&from, &to, &delhi(), clock, &asked)
        .unwrap();
    let beside = sdk
        .almanac()
        .festivals_with_days(&from, &to, &delhi(), clock, &asked)
        .unwrap();
    assert_eq!(beside.answer, alone);
    let rules: Vec<&str> = alone
        .value
        .observances
        .iter()
        .map(|o| o.rule.as_str())
        .collect();
    assert_eq!(
        rules,
        [
            "MAHA_NAVAMI",
            "VIJAYA_DASHAMI",
            "DEVI_VISARJAN",
            "SANKASHTA_CHATURTHI",
            "KARAKA_CHATURTHI",
            "LAKSHMI_PUJA",
            "BALI_PRATIPADA"
        ]
    );
    let (days, each) = sdk.almanac().of_each(&from, &to, &delhi(), clock).unwrap();
    assert_eq!(beside.days, days);
    assert_eq!(beside.day_hashes, each);

    // The input hash covers the rules: another rule is another input.
    let mut earlier = FestivalRule::dharmasindhu().remove(3);
    earlier.decide.clear();
    let other = sdk
        .almanac()
        .festivals(&from, &to, &delhi(), clock, &asked.with_rule(earlier))
        .unwrap();
    assert_ne!(other.provenance.input_hash, alone.provenance.input_hash);
}

#[test]
fn muhurta_and_festivals_asked_together_answer_as_each_alone_over_one_run_of_days() {
    let sdk = context();
    let (from, to) = (
        CalendarDate::defined(Calendar::Gregorian, 2026, 10, 15),
        CalendarDate::defined(Calendar::Gregorian, 2026, 11, 10),
    );
    let clock = UtcOffset::literal(5, 30, 0);
    let muhurta = MuhurtaRequest::new(ActivityRules::raman_marriage()).with_windows_on(2);
    let festivals = FestivalRequest::from(FestivalPack::Dharmasindhu);
    let asked = AlmanacRequest::new()
        .with_muhurta(muhurta.clone())
        .with_festivals(festivals.clone());
    let both = sdk
        .almanac()
        .asked(&from, &to, &delhi(), clock, &asked)
        .unwrap();
    let (days, each) = sdk.almanac().of_each(&from, &to, &delhi(), clock).unwrap();
    assert_eq!(both.days, days);
    assert_eq!(both.day_hashes, each);
    assert_eq!(
        both.muhurta,
        Some(
            sdk.almanac()
                .muhurta(&from, &to, &delhi(), clock, &muhurta)
                .unwrap()
        )
    );
    assert_eq!(
        both.festivals,
        Some(
            sdk.almanac()
                .festivals(&from, &to, &delhi(), clock, &festivals)
                .unwrap()
        )
    );

    // Asked for neither, it is the days alone.
    let neither = sdk
        .almanac()
        .asked(&from, &to, &delhi(), clock, &AlmanacRequest::new())
        .unwrap();
    assert_eq!(
        (neither.days, neither.muhurta, neither.festivals),
        (days, None, None)
    );
}

#[test]
fn a_kshaya_eleventh_pierced_at_sunrise_splits_the_three_observers() {
    // 2023's bright 11th of Bhadrapada at Delhi began after the 25th's
    // sunrise and ended before the 26th's: pierced at sunrise, holding no
    // sunrise of its own. The published almanac gives the Smarta fast the
    // 25th and the renunciant's and the Vaishnava's the 26th, as the text's
    // S8 does.
    let (from, to) = (
        CalendarDate::defined(Calendar::Gregorian, 2023, 9, 20),
        CalendarDate::defined(Calendar::Gregorian, 2023, 9, 30),
    );
    let found = context()
        .almanac()
        .festivals(
            &from,
            &to,
            &delhi(),
            UtcOffset::literal(5, 30, 0),
            &FestivalRequest::from(FestivalPack::Dharmasindhu),
        )
        .unwrap()
        .value;
    let days: Vec<(&str, u8)> = found
        .ekadashis
        .iter()
        .map(|fast| (fast.rule.as_str(), fast.day.day))
        .collect();
    assert_eq!(
        days,
        [
            ("EKADASHI_VAISHNAVA", 26),
            ("EKADASHI_SMARTA", 25),
            ("EKADASHI_SMARTA_RENUNCIANT", 26),
        ]
    );
    let fast = &found.ekadashis[0];
    assert_eq!(fast.pierced_at, Some(teistro::festival::Vedha::Sunrise));
    assert_eq!(fast.days.each_ref().map(|day| day.day), [25, 26]);
}

/// *Dharmasindhu* p. 9's Sankashta chaturthi, the dark 4th at moonrise,
/// over 2025 at Delhi: the twelve days a published almanac lists for New
/// Delhi (rank 3), and p. 76's Karaka chaturthi on Ashvina's, Karva Chauth
/// on 10 October. Each moonrise read is the day's panchanga's first, to the
/// bit.
#[test]
fn the_dark_fourth_at_moonrise_is_the_almanacs_sankashta_every_month() {
    let sdk = context();
    let (from, to) = year(2025);
    let clock = UtcOffset::literal(5, 30, 0);
    let found = sdk
        .almanac()
        .festivals(
            &from,
            &to,
            &delhi(),
            clock,
            &FestivalRequest::from(FestivalPack::Dharmasindhu),
        )
        .unwrap()
        .value;
    let on = |rule: &str| -> Vec<(u8, u8)> {
        found
            .observances
            .iter()
            .filter(|observance| observance.rule == rule)
            .map(|observance| (observance.day.month, observance.day.day))
            .collect()
    };
    assert!(found.unjudged.is_empty(), "{:?}", found.unjudged);
    assert_eq!(
        on("SANKASHTA_CHATURTHI"),
        [
            (1, 17),
            (2, 16),
            (3, 17),
            (4, 16),
            (5, 16),
            (6, 14),
            (7, 14),
            (8, 12),
            (9, 10),
            (10, 10),
            (11, 8),
            (12, 7)
        ]
    );
    assert_eq!(on("KARAKA_CHATURTHI"), [(10, 10)]);

    // The moonrise each day was judged by is its panchanga's first.
    let day = CalendarDate::defined(Calendar::Gregorian, 2025, 3, 17);
    let panchanga = sdk
        .almanac()
        .of(&day, &day, &delhi(), clock)
        .unwrap()
        .value
        .remove(0);
    let bhalachandra = found
        .observances
        .iter()
        .find(|observance| {
            observance.rule == "SANKASHTA_CHATURTHI"
                && (observance.day.month, observance.day.day) == (3, 17)
        })
        .unwrap();
    assert_eq!(bhalachandra.extents[0].window.from, panchanga.moon.rises[0]);

    // The answer carries the moonrise it was kept at, and where (SR-60):
    // the kept day's own, at Delhi, 3.5 to 4.6 minutes before the time the
    // list prints beside each day (C1083).
    let printed = [
        (21, 13),
        (21, 43),
        (21, 22),
        (22, 5),
        (22, 44),
        (22, 12),
        (21, 59),
        (21, 4),
        (20, 11),
        (20, 18),
        (20, 4),
        (20, 0),
    ];
    let sankashtas = found
        .observances
        .iter()
        .filter(|observance| observance.rule == "SANKASHTA_CHATURTHI");
    let mut offs = Vec::new();
    for (observance, (hour, minute)) in sankashtas.zip(printed) {
        let seen = observance.moonrise.unwrap();
        assert_eq!(seen.place, delhi());
        let kept =
            &observance.extents[usize::from(observance.choice == teistro::festival::Choice::Later)];
        assert_eq!(seen.at, kept.window.from, "{}", observance.day);
        let local = (seen.at.get() + 0.5 + 5.5 / 24.0).rem_euclid(1.0) * 1440.0;
        offs.push(local - f64::from(hour * 60 + minute));
    }
    // One lead through the year: every print 3 to 5 minutes after the
    // SDK's moonrise, the twelve inside a minute and a half of each other.
    assert_eq!(offs.len(), 12);
    assert!(
        offs.iter().all(|off| (-5.0..-3.0).contains(off)),
        "{offs:.1?}"
    );
    let (low, high) = offs.iter().fold((f64::MAX, f64::MIN), |(low, high), off| {
        (low.min(*off), high.max(*off))
    });
    assert!(high - low < 1.5, "{offs:.1?}");
}

/// *Dharmasindhu* p. 44's Ashunya-shayana vrata at Delhi in July 2022: the
/// dark 2nd began on the 14th before its moonrise and ended at 16:39 on the
/// 15th, before that day's, so the text's moonrise rule keeps the 14th.
/// A published almanac for North India prints the 15th, the 2nd's sunrise
/// day, against its own table's tithi end and moonrise (rank 3, C1082): no
/// printed day agrees with the text yet, so this pins the rule's reading,
/// not an acceptance value. The answer carries the moonrise it is broken
/// at, and the pack's listing says the fast: a nakta broken at moonrise,
/// then Hemadri's other two ways.
#[test]
fn the_ashunya_shayana_is_kept_and_broken_at_its_moonrise() {
    let found = context()
        .almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, 2022, 7, 1),
            &CalendarDate::defined(Calendar::Gregorian, 2022, 7, 31),
            &delhi(),
            UtcOffset::literal(5, 30, 0),
            &FestivalRequest::from(FestivalPack::Dharmasindhu),
        )
        .unwrap()
        .value;
    let ashunya = found
        .observances
        .iter()
        .find(|observance| observance.rule == "ASHUNYA_SHAYANA")
        .unwrap();
    assert_eq!((ashunya.day.month, ashunya.day.day), (7, 14));
    assert_eq!(ashunya.case, teistro::festival::Case::EarlierOnly);
    assert!(ashunya.moonrise.is_some_and(|seen| seen.place == delhi()));
    let row = FestivalPack::Dharmasindhu
        .listing()
        .rules
        .into_iter()
        .find(|row| row.key == "ASHUNYA_SHAYANA")
        .unwrap();
    let ends: Vec<_> = row.meta.fast.iter().map(|fast| fast.end).collect();
    assert_eq!(
        ends,
        [Some(teistro::festival::FastEnd::Moonrise), None, None]
    );
    assert_eq!(row.unsourced, ["communities", "regions", "fast.start"]);
}

#[test]
fn a_doubled_jyeshtha_keeps_dashahara_in_its_adhika_month_however_short_the_range() {
    let sdk = Context::builder().nepal_official([]).build().unwrap();
    let kathmandu = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1400.0),
    );
    // The range alone never leaves the month it asks about: the SDK reads
    // the lunation beside it, so a short range answers as a year does.
    let dashahara = |from: (i32, u8, u8), to: (i32, u8, u8)| {
        let answer = sdk
            .almanac()
            .festivals(
                &CalendarDate::defined(Calendar::Gregorian, from.0, from.1, from.2),
                &CalendarDate::defined(Calendar::Gregorian, to.0, to.1, to.2),
                &kathmandu,
                UtcOffset::literal(5, 45, 0),
                &FestivalRequest::from(FestivalPack::NepalPanchanga),
            )
            .unwrap()
            .value;
        assert!(
            answer
                .unjudged
                .iter()
                .all(|row| row.rule != "GANGA_DASHAHARA"),
            "{:?}",
            answer.unjudged
        );
        answer
            .observances
            .into_iter()
            .filter(|kept| kept.rule == "GANGA_DASHAHARA")
            .map(|kept| (kept.day.year, kept.day.month, kept.day.day))
            .collect::<Vec<_>>()
    };
    // VS 2083 p. 5 prints it on 26 May, the adhika Jyeshtha's bright 10th;
    // the nija month's, a lunation later, keeps none.
    assert_eq!(dashahara((2026, 5, 24), (2026, 5, 28)), [(2026, 5, 26)]);
    assert_eq!(dashahara((2026, 6, 20), (2026, 6, 28)), []);
    // VS 2082 doubles no month, so the nija Jyeshtha keeps it.
    assert_eq!(dashahara((2025, 6, 1), (2025, 6, 10)).len(), 1);
}

/// The rules `NEPAL_PANCHANGA` keeps in an adhika month alone, at
/// Kathmandu: none in VS 2082, which has no adhika month, and in VS 2083's
/// adhika Jyeshtha Padmini ekadashi (p. 5), Anala punhi (p. 5) and Parama
/// ekadashi (p. 6) on the printed days (C607, C694).
#[test]
fn the_adhika_month_alone_keeps_its_own_rules() {
    let sdk = Context::builder().nepal_official([]).build().unwrap();
    let kathmandu = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1400.0),
    );
    let adhika = |from: (i32, u8, u8), to: (i32, u8, u8)| -> Vec<(String, (i32, u8, u8))> {
        sdk.almanac()
            .festivals(
                &CalendarDate::defined(Calendar::Gregorian, from.0, from.1, from.2),
                &CalendarDate::defined(Calendar::Gregorian, to.0, to.1, to.2),
                &kathmandu,
                UtcOffset::literal(5, 45, 0),
                &FestivalRequest::from(FestivalPack::NepalPanchanga),
            )
            .unwrap()
            .value
            .observances
            .into_iter()
            .filter(|kept| {
                ["PADMINI_EKADASHI", "ANALA_PUNHI", "PARAMA_EKADASHI"].contains(&kept.rule.as_str())
            })
            .map(|kept| (kept.rule, (kept.day.year, kept.day.month, kept.day.day)))
            .collect()
    };
    assert_eq!(adhika((2025, 4, 14), (2026, 4, 13)), []);
    assert_eq!(
        adhika((2026, 4, 14), (2027, 4, 13)),
        [
            ("PADMINI_EKADASHI".to_owned(), (2026, 5, 27)),
            ("ANALA_PUNHI".to_owned(), (2026, 5, 31)),
            ("PARAMA_EKADASHI".to_owned(), (2026, 6, 11)),
        ]
    );
}

/// A Gregorian day, as a test writes it.
type Day = (i32, u8, u8);

/// The days `NEPAL_PANCHANGA` keeps on a Bikram Sambat date at Kathmandu
/// under the committee's setup, each with its rule.
fn kept_dated(from: Day, to: Day) -> Vec<(String, Day)> {
    let sdk = Context::builder().nepal_official([]).build().unwrap();
    let kathmandu = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1400.0),
    );
    sdk.almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, from.0, from.1, from.2),
            &CalendarDate::defined(Calendar::Gregorian, to.0, to.1, to.2),
            &kathmandu,
            UtcOffset::literal(5, 45, 0),
            &FestivalRequest::from(FestivalPack::NepalPanchanga),
        )
        .unwrap()
        .value
        .dated
        .into_iter()
        .map(|kept| (kept.rule, (kept.day.year, kept.day.month, kept.day.day)))
        .collect()
}

/// The days `NEPAL_PANCHANGA` keeps on a date over the range, less the
/// civil days [`PRINTED_CIVIL_DAYS`] holds to both editions and those
/// [`KEPT_CIVIL_DAYS`], [`KEPT_INTERNATIONAL_DAYS`] and [`MORE_KEPT_DAYS`]
/// hold to a patro's verified days, those [`COVERAGE_DAYS`] holds, and the two Eids, kept on the sighted
/// Hijri calendar (`hijri_sighted.rs` holds them).
fn kept_solar(from: Day, to: Day) -> Vec<(String, Day)> {
    kept_dated(from, to)
        .into_iter()
        .filter(|(rule, _)| {
            !rule.starts_with("EID_AL_")
                && PRINTED_CIVIL_DAYS
                    .iter()
                    .chain(&KEPT_CIVIL_DAYS)
                    .chain(&KEPT_INTERNATIONAL_DAYS)
                    .chain(&MORE_KEPT_DAYS)
                    .chain(&COVERAGE_DAYS)
                    .all(|&(civil, ..)| civil != rule)
        })
        .collect()
}

fn printed(rows: &[(&str, Day)]) -> Vec<(String, Day)> {
    rows.iter()
        .map(|(rule, day)| ((*rule).to_owned(), *day))
        .collect()
}

/// The days `NEPAL_PANCHANGA` keeps on a Bikram Sambat date, over VS 2082
/// at Kathmandu: exactly the rows read off the committee's print, each
/// sankranti on its month's first day (pp. 2-24), the six national days,
/// Tamu Lhosar, Walke parva, the seventeen festivals of a solar date
/// (Bisket and the Baisakh jatras, Shrawan's, Bhadra's, Asoj's and Magh's
/// firsts), and Bhumiraj and the Bhumi puja on and three days after the
/// Sun's entry into Ardra (p. 6). VS 2082 prints no day for
/// `YOSIN_UTTHAN`, which keeps the year's last day as VS 2083 prints it
/// (`the_pole_is_raised_on_the_years_last_day`).
#[test]
fn the_dated_days_are_the_committees_printed_rows() {
    let kept = |from, to| -> Vec<(String, Day)> {
        kept_solar(from, to)
            .into_iter()
            .filter(|(rule, _)| rule != "YOSIN_UTTHAN")
            .collect()
    };
    assert_eq!(
        kept((2025, 4, 14), (2026, 4, 13)),
        printed(&[
            ("MESHA_SANKRANTI", (2025, 4, 14)),
            ("TOKHA_SAPAN_TIRTHA_SNAN", (2025, 4, 14)),
            ("YOSIN_PATAN", (2025, 4, 14)),
            ("BHAKTAPUR_MAHAKALI_MAHALAXMI_JATRA", (2025, 4, 15)),
            ("TOKHA_CHANDESHWARI_JATRA", (2025, 4, 15)),
            ("THIMI_BALKUMARI_JATRA", (2025, 4, 15)),
            ("BHAKTAPUR_BRAHMAYANI_JATRA", (2025, 4, 16)),
            ("BHAKTAPUR_CHHUMA_GANESH_JATRA", (2025, 4, 17)),
            ("BISKET_JATRA_ENDS", (2025, 4, 18)),
            ("LOKTANTRA_DIWAS", (2025, 4, 24)),
            ("VRISHABHA_SANKRANTI", (2025, 5, 15)),
            ("MITHUNA_SANKRANTI", (2025, 6, 15)),
            ("BHUMIRAJ", (2025, 6, 22)),
            ("BHUMI_PUJA", (2025, 6, 25)),
            ("KARKATA_SANKRANTI", (2025, 7, 17)),
            ("KANDAKARAK_PUJA", (2025, 7, 17)),
            ("GURIYA_PARVA", (2025, 7, 17)),
            ("KHEER_KHANE_DIN", (2025, 7, 31)),
            ("SIMHA_SANKRANTI", (2025, 8, 17)),
            ("WALKE_PARVA", (2025, 8, 17)),
            ("KIRTIPUR_BAGH_BHAIRAV_JATRA", (2025, 8, 17)),
            ("KANYA_SANKRANTI", (2025, 9, 17)),
            ("VISHWAKARMA_PUJA", (2025, 9, 17)),
            ("CONSTITUTION_DAY", (2025, 9, 19)),
            ("TULA_SANKRANTI", (2025, 10, 18)),
            ("VRISHCHIKA_SANKRANTI", (2025, 11, 17)),
            ("DHANU_SANKRANTI", (2025, 12, 16)),
            ("TAMU_LHOSAR", (2025, 12, 30)),
            ("PRITHVI_JAYANTI", (2026, 1, 11)),
            ("MAKARA_SANKRANTI", (2026, 1, 15)),
            ("MAGHI_THARU", (2026, 1, 15)),
            ("MAKAR_SNAN", (2026, 1, 15)),
            ("DEVGHAT_MAKAR_SNAN", (2026, 1, 15)),
            ("EARTHQUAKE_SAFETY_DAY", (2026, 1, 16)),
            ("MARTYRS_DAY", (2026, 1, 30)),
            ("KUMBHA_SANKRANTI", (2026, 2, 13)),
            ("DEMOCRACY_DAY", (2026, 2, 19)),
            ("MINA_SANKRANTI", (2026, 3, 15)),
            ("BISKET_JATRA_BEGINS", (2026, 4, 10)),
        ])
    );
}

/// The civil days both editions print on one date, each with the
/// Gregorian day VS 2082 prints it on and the day VS 2083 does, read off
/// the `ता.` column of the committee's pages.
const PRINTED_CIVIL_DAYS: [(&str, Day, Day); 35] = [
    ("CHHANDA_DIWAS", (2025, 4, 21), (2026, 4, 21)),
    ("INTERNATIONAL_LABOUR_DAY", (2025, 5, 1), (2026, 5, 1)),
    ("WORLD_PRESS_FREEDOM_DAY", (2025, 5, 3), (2026, 5, 3)),
    ("KIRAT_SAMAJ_SUDHAR_DIWAS", (2025, 5, 7), (2026, 5, 7)),
    ("WORLD_RED_CROSS_DAY", (2025, 5, 8), (2026, 5, 8)),
    ("LAW_DAY", (2025, 5, 9), (2026, 5, 9)),
    ("REPUBLIC_DAY", (2025, 5, 29), (2026, 5, 29)),
    ("WORLD_NO_TOBACCO_DAY", (2025, 5, 31), (2026, 5, 31)),
    (
        "CASTE_BASED_DISCRIMINATION_AND_UNTOUCHABILITY_ELIMINATION_DAY",
        (2025, 6, 4),
        (2026, 6, 4),
    ),
    ("WORLD_ENVIRONMENT_DAY", (2025, 6, 5), (2026, 6, 5)),
    ("NATIONAL_PADDY_DAY", (2025, 6, 29), (2026, 6, 29)),
    (
        "INTERNATIONAL_SPORTS_JOURNALISTS_DAY",
        (2025, 7, 2),
        (2026, 7, 2),
    ),
    ("WORLD_POPULATION_DAY", (2025, 7, 11), (2026, 7, 11)),
    ("BHANU_JAYANTI", (2025, 7, 13), (2026, 7, 13)),
    (
        "INTERNATIONAL_DAY_OF_THE_WORLD_S_INDIGENOUS_PEOPLES",
        (2025, 8, 9),
        (2026, 8, 9),
    ),
    (
        "NATIONAL_DAY_AGAINST_HUMAN_TRAFFICKING",
        (2025, 9, 5),
        (2026, 9, 5),
    ),
    ("CIVIL_SERVICE_DAY", (2025, 9, 7), (2026, 9, 7)),
    ("INTERNATIONAL_LITERACY_DAY", (2025, 9, 8), (2026, 9, 8)),
    ("NATIONAL_CHILDREN_S_DAY", (2025, 9, 14), (2026, 9, 14)),
    ("VASTU_DIWAS", (2025, 9, 17), (2026, 9, 17)),
    ("INTERNATIONAL_DAY_OF_PEACE", (2025, 9, 21), (2026, 9, 21)),
    ("WORLD_TOURISM_DAY", (2025, 9, 27), (2026, 9, 27)),
    ("UNITED_NATIONS_DAY", (2025, 10, 24), (2026, 10, 24)),
    ("FALGUNANDA_JAYANTI", (2025, 11, 11), (2026, 11, 11)),
    ("WORLD_DIABETES_DAY", (2025, 11, 14), (2026, 11, 14)),
    (
        "INTERNATIONAL_DAY_OF_PERSONS_WITH_DISABILITIES",
        (2025, 12, 3),
        (2026, 12, 3),
    ),
    ("HUMAN_RIGHTS_DAY", (2025, 12, 10), (2026, 12, 10)),
    ("CHRISTMAS", (2025, 12, 25), (2026, 12, 25)),
    ("LEKHNATH_PAUDYAL_JAYANTI", (2025, 12, 30), (2026, 12, 30)),
    ("NEW_YEAR_S_DAY_AD", (2026, 1, 1), (2027, 1, 1)),
    ("ARANIKO_MEMORIAL_DAY", (2026, 1, 7), (2027, 1, 7)),
    ("ELECTION_DAY", (2026, 2, 19), (2027, 2, 19)),
    ("INTERNATIONAL_WOMEN_S_DAY", (2026, 3, 8), (2027, 3, 8)),
    ("WORLD_WATER_DAY", (2026, 3, 22), (2027, 3, 22)),
    ("WORLD_TUBERCULOSIS_DAY", (2026, 3, 24), (2027, 3, 24)),
];

/// Each civil day falls on the Gregorian day both editions print, the
/// Bikram Sambat ones through the calendar's own conversion.
#[test]
fn the_civil_days_fall_on_the_days_both_editions_print() {
    let kept: Vec<(String, Day)> = [
        kept_dated((2025, 4, 14), (2026, 4, 13)),
        kept_dated((2026, 4, 14), (2027, 4, 13)),
    ]
    .concat();
    for (rule, first, second) in PRINTED_CIVIL_DAYS {
        let days: Vec<Day> = kept
            .iter()
            .filter(|(kept, _)| kept == rule)
            .map(|&(_, day)| day)
            .collect();
        assert_eq!(days, [first, second], "{rule}");
    }
}

/// The civil days the committee prints in neither edition, each with the
/// Gregorian day of VS 2082 and of VS 2083 its date gives: the days a patro
/// printed in Nepal verified for it over those years, through its own
/// Bikram Sambat table, and for `GEN_Z_MARTYRS_DAY`, verified in VS 2083
/// only, the Home Ministry's notice (Bhadra 23, a Tuesday) and the day of
/// 2025 the day remembers.
const KEPT_CIVIL_DAYS: [(&str, Day, Day); 28] = [
    ("EARTH_DAY", (2025, 4, 22), (2026, 4, 22)),
    ("NATIONAL_TEA_DAY", (2025, 4, 28), (2026, 4, 28)),
    (
        "INTERNATIONAL_DAY_OF_FAMILIES",
        (2025, 5, 15),
        (2026, 5, 15),
    ),
    ("MADAN_ASHRIT_SMRITI_DIWAS", (2025, 5, 17), (2026, 5, 17)),
    (
        "INTERNATIONAL_DAY_OF_UNITED_NATIONS_PEACEKEEPERS",
        (2025, 5, 29),
        (2026, 5, 29),
    ),
    ("INTERNATIONAL_DAY_OF_YOGA", (2025, 6, 21), (2026, 6, 21)),
    ("KAMAIYA_MUKTI_DIWAS", (2025, 7, 18), (2026, 7, 18)),
    ("BP_SMRITI_DIWAS", (2025, 7, 22), (2026, 7, 22)),
    ("INTERNATIONAL_YOUTH_DAY", (2025, 8, 12), (2026, 8, 12)),
    ("GEN_Z_MARTYRS_DAY", (2025, 9, 8), (2026, 9, 8)),
    ("NATIONAL_SCIENCE_DAY", (2025, 9, 17), (2026, 9, 17)),
    (
        "INTERNATIONAL_DAY_OF_OLDER_PERSONS",
        (2025, 10, 1),
        (2026, 10, 1),
    ),
    (
        "INTERNATIONAL_DAY_OF_NON_VIOLENCE",
        (2025, 10, 2),
        (2026, 10, 2),
    ),
    ("WORLD_TEACHERS_DAY", (2025, 10, 5), (2026, 10, 5)),
    ("WORLD_MENTAL_HEALTH_DAY", (2025, 10, 10), (2026, 10, 10)),
    ("WORLD_FOOD_DAY", (2025, 10, 16), (2026, 10, 16)),
    (
        "INTERNATIONAL_DAY_FOR_THE_ERADICATION_OF_POVERTY",
        (2025, 10, 17),
        (2026, 10, 17),
    ),
    ("WORLD_CHILDREN_S_DAY", (2025, 11, 20), (2026, 11, 20)),
    (
        "INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_VIOLENCE_AGAINST_WOMEN",
        (2025, 11, 25),
        (2026, 11, 25),
    ),
    ("WORLD_AIDS_DAY", (2025, 12, 1), (2026, 12, 1)),
    ("INTERNATIONAL_VOLUNTEER_DAY", (2025, 12, 5), (2026, 12, 5)),
    (
        "INTERNATIONAL_ANTI_CORRUPTION_DAY",
        (2025, 12, 9),
        (2026, 12, 9),
    ),
    ("INTERNATIONAL_MOUNTAIN_DAY", (2025, 12, 11), (2026, 12, 11)),
    ("INTERNATIONAL_MIGRANTS_DAY", (2025, 12, 18), (2026, 12, 18)),
    (
        "NATIONAL_RECONCILIATION_DAY",
        (2025, 12, 31),
        (2026, 12, 31),
    ),
    ("NEPAL_NURSING_DAY", (2026, 1, 29), (2027, 1, 29)),
    (
        "INTERNATIONAL_MOTHER_LANGUAGE_DAY",
        (2026, 2, 21),
        (2027, 2, 21),
    ),
    ("WORLD_HEALTH_DAY", (2026, 4, 7), (2027, 4, 7)),
];

/// The UN's other international days and the days other bodies keep on a
/// Gregorian date, which the committee prints in neither edition, each with
/// the day of VS 2082 and of VS 2083 its date gives: every day a patro
/// printed in Nepal verified for it over those years, but for
/// `WORLD_REMEMBRANCE_AND_RECONCILIATION_DAY`, whose patro keeps 9 May as
/// well as the UN list's 8 May (C1702).
const KEPT_INTERNATIONAL_DAYS: [(&str, Day, Day); 56] = [
    ("INTERNATIONAL_WELLNESS_DAY", (2025, 4, 15), (2026, 4, 15)),
    ("WORLD_BOOK_AND_COPYRIGHT_DAY", (2025, 4, 23), (2026, 4, 23)),
    ("WORLD_MALARIA_DAY", (2025, 4, 25), (2026, 4, 25)),
    (
        "WORLD_INTELLECTUAL_PROPERTY_DAY",
        (2025, 4, 26),
        (2026, 4, 26),
    ),
    ("INTERNATIONAL_DANCE_DAY", (2025, 4, 29), (2026, 4, 29)),
    (
        "WORLD_REMEMBRANCE_AND_RECONCILIATION_DAY",
        (2025, 5, 8),
        (2026, 5, 8),
    ),
    ("INTERNATIONAL_NURSES_DAY", (2025, 5, 12), (2026, 5, 12)),
    (
        "WORLD_TELECOMMUNICATION_AND_INFORMATION_SOCIETY_DAY",
        (2025, 5, 17),
        (2026, 5, 17),
    ),
    ("WORLD_BEE_DAY", (2025, 5, 20), (2026, 5, 20)),
    ("WORLD_CULTURE_DAY", (2025, 5, 21), (2026, 5, 21)),
    (
        "INTERNATIONAL_DAY_FOR_BIOLOGICAL_DIVERSITY",
        (2025, 5, 22),
        (2026, 5, 22),
    ),
    (
        "INTERNATIONAL_DAY_OF_ACTION_FOR_WOMEN_S_HEALTH",
        (2025, 5, 28),
        (2026, 5, 28),
    ),
    ("GLOBAL_DAY_OF_PARENTS", (2025, 6, 1), (2026, 6, 1)),
    ("WORLD_BICYCLE_DAY", (2025, 6, 3), (2026, 6, 3)),
    ("WORLD_OCEANS_DAY", (2025, 6, 8), (2026, 6, 8)),
    (
        "WORLD_DAY_AGAINST_CHILD_LABOUR",
        (2025, 6, 12),
        (2026, 6, 12),
    ),
    ("WORLD_BLOOD_DONOR_DAY", (2025, 6, 14), (2026, 6, 14)),
    (
        "WORLD_DAY_TO_COMBAT_DESERTIFICATION_AND_DROUGHT",
        (2025, 6, 17),
        (2026, 6, 17),
    ),
    ("WORLD_REFUGEE_DAY", (2025, 6, 20), (2026, 6, 20)),
    ("WORLD_MUSIC_DAY", (2025, 6, 21), (2026, 6, 21)),
    (
        "INTERNATIONAL_DAY_AGAINST_DRUG_ABUSE_AND_ILLICIT_TRAFFICKING",
        (2025, 6, 26),
        (2026, 6, 26),
    ),
    (
        "MICRO_SMALL_AND_MEDIUM_SIZED_ENTERPRISES_DAY",
        (2025, 6, 27),
        (2026, 6, 27),
    ),
    ("WORLD_PHYSIOTHERAPY_DAY", (2025, 9, 8), (2026, 9, 8)),
    ("WORLD_ALZHEIMER_S_DAY", (2025, 9, 21), (2026, 9, 21)),
    (
        "INTERNATIONAL_DAY_OF_SIGN_LANGUAGES",
        (2025, 9, 23),
        (2026, 9, 23),
    ),
    (
        "INTERNATIONAL_DAY_FOR_THE_TOTAL_ELIMINATION_OF_NUCLEAR_WEAPONS",
        (2025, 9, 26),
        (2026, 9, 26),
    ),
    ("WORLD_RABIES_DAY", (2025, 9, 28), (2026, 9, 28)),
    ("WORLD_HEART_DAY", (2025, 9, 29), (2026, 9, 29)),
    ("WORLD_ANIMAL_DAY", (2025, 10, 4), (2026, 10, 4)),
    ("WORLD_POST_DAY", (2025, 10, 9), (2026, 10, 9)),
    (
        "INTERNATIONAL_DAY_FOR_DISASTER_RISK_REDUCTION",
        (2025, 10, 13),
        (2026, 10, 13),
    ),
    ("GLOBAL_HANDWASHING_DAY", (2025, 10, 15), (2026, 10, 15)),
    (
        "INTERNATIONAL_DAY_OF_RURAL_WOMEN",
        (2025, 10, 15),
        (2026, 10, 15),
    ),
    (
        "WORLD_DEVELOPMENT_INFORMATION_DAY",
        (2025, 10, 24),
        (2026, 10, 24),
    ),
    ("WORLD_CITIES_DAY", (2025, 10, 31), (2026, 10, 31)),
    (
        "INTERNATIONAL_DAY_FOR_TOLERANCE",
        (2025, 11, 16),
        (2026, 11, 16),
    ),
    ("WORLD_TOILET_DAY", (2025, 11, 19), (2026, 11, 19)),
    ("WORLD_TELEVISION_DAY", (2025, 11, 21), (2026, 11, 21)),
    (
        "INTERNATIONAL_DAY_FOR_THE_ABOLITION_OF_SLAVERY",
        (2025, 12, 2),
        (2026, 12, 2),
    ),
    ("WORLD_SOIL_DAY", (2025, 12, 5), (2026, 12, 5)),
    (
        "INTERNATIONAL_CIVIL_AVIATION_DAY",
        (2025, 12, 7),
        (2026, 12, 7),
    ),
    (
        "INTERNATIONAL_DAY_OF_EDUCATION",
        (2026, 1, 24),
        (2027, 1, 24),
    ),
    ("INTERNATIONAL_CUSTOMS_DAY", (2026, 1, 26), (2027, 1, 26)),
    ("WORLD_WETLANDS_DAY", (2026, 2, 2), (2027, 2, 2)),
    ("WORLD_CANCER_DAY", (2026, 2, 4), (2027, 2, 4)),
    ("WORLD_RADIO_DAY", (2026, 2, 13), (2027, 2, 13)),
    (
        "INTERNATIONAL_CHILDHOOD_CANCER_DAY",
        (2026, 2, 15),
        (2027, 2, 15),
    ),
    ("WORLD_DAY_OF_SOCIAL_JUSTICE", (2026, 2, 20), (2027, 2, 20)),
    ("WORLD_CONSUMER_RIGHTS_DAY", (2026, 3, 15), (2027, 3, 15)),
    (
        "INTERNATIONAL_DAY_OF_HAPPINESS",
        (2026, 3, 20),
        (2027, 3, 20),
    ),
    ("WORLD_ORAL_HEALTH_DAY", (2026, 3, 20), (2027, 3, 20)),
    (
        "INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_RACIAL_DISCRIMINATION",
        (2026, 3, 21),
        (2027, 3, 21),
    ),
    ("WORLD_METEOROLOGICAL_DAY", (2026, 3, 23), (2027, 3, 23)),
    ("WORLD_THEATRE_DAY", (2026, 3, 27), (2027, 3, 27)),
    ("WORLD_AUTISM_AWARENESS_DAY", (2026, 4, 2), (2027, 4, 2)),
    (
        "INTERNATIONAL_DAY_OF_SPORT_FOR_DEVELOPMENT_AND_PEACE",
        (2026, 4, 6),
        (2027, 4, 6),
    ),
];

/// Nepal's own days, other bodies' and custom's that the committee prints
/// in neither edition (Sagarmatha Day in VS 2083 alone), and the two Bisket
/// jatras of Thimi on Baisakh 2, each with the Gregorian day of VS 2082 and
/// of VS 2083 its rule gives: the days a patro printed in Nepal verified for
/// it over those years, through its own Bikram Sambat table, where it
/// verified them (C1800 to C1805).
const MORE_KEPT_DAYS: [(&str, Day, Day); 31] = [
    ("BODE_JIBRO_CHHEDNE_JATRA", (2025, 4, 15), (2026, 4, 15)),
    ("SINDOOR_JATRA", (2025, 4, 15), (2026, 4, 15)),
    ("WORLD_HERITAGE_DAY", (2025, 4, 18), (2026, 4, 18)),
    ("PASANG_LHAMU_SMRITI_DIWAS", (2025, 4, 23), (2026, 4, 23)),
    ("LANGUAGE_DAY", (2025, 5, 7), (2026, 5, 7)),
    ("NATIONAL_JOURNALISM_DAY", (2025, 5, 7), (2026, 5, 7)),
    ("WORLD_HYPERTENSION_DAY", (2025, 5, 17), (2026, 5, 17)),
    ("SAGARMATHA_DAY", (2025, 5, 29), (2026, 5, 29)),
    ("INTERNATIONAL_OLYMPIC_DAY", (2025, 6, 23), (2026, 6, 23)),
    ("CHHONAM", (2025, 9, 7), (2026, 9, 7)),
    ("WORLD_FIRST_AID_DAY", (2025, 9, 13), (2026, 9, 12)),
    ("SOCIAL_SERVICE_DAY", (2025, 9, 22), (2026, 9, 22)),
    ("WORLD_PHARMACISTS_DAY", (2025, 9, 25), (2026, 9, 25)),
    ("NATIONAL_FILM_DAY", (2025, 10, 1), (2026, 10, 1)),
    ("WORLD_SMILE_DAY", (2025, 10, 3), (2026, 10, 2)),
    ("WORLD_SIGHT_DAY", (2025, 10, 9), (2026, 10, 8)),
    ("NON_RESIDENT_NEPALI_DAY", (2025, 10, 11), (2026, 10, 11)),
    ("WORLD_STANDARDS_DAY", (2025, 10, 14), (2026, 10, 14)),
    ("WORLD_RADIOGRAPHY_DAY", (2025, 11, 8), (2026, 11, 8)),
    ("WORLD_FREEDOM_DAY", (2025, 11, 9), (2026, 11, 9)),
    ("INTERNATIONAL_STUDENTS_DAY", (2025, 11, 17), (2026, 11, 17)),
    ("NATIONAL_FLAG_DAY", (2025, 12, 16), (2026, 12, 16)),
    ("DURA_MHAIPRU_NAKUMA", (2025, 12, 30), (2026, 12, 30)),
    ("NATIONAL_DRESS_DAY", (2026, 1, 1), (2027, 1, 1)),
    ("NATIONAL_TOPI_DAY", (2026, 1, 1), (2027, 1, 1)),
    ("NATIONAL_BHAKKA_DAY", (2026, 1, 13), (2027, 1, 13)),
    ("NATIONAL_YOGA_DAY", (2026, 1, 15), (2027, 1, 15)),
    ("VALENTINE_S_DAY", (2026, 2, 14), (2027, 2, 14)),
    ("NATIONAL_MAGAR_DAY", (2026, 2, 27), (2027, 2, 27)),
    ("PI_DAY", (2026, 3, 14), (2027, 3, 14)),
    ("APRIL_FOOLS_DAY", (2026, 4, 1), (2027, 4, 1)),
];

/// The international and keepers' days SR-145's coverage read added (C2345,
/// C2346), each with the Gregorian day of VS 2082 and of VS 2083 its rule
/// gives. The weekday ones are the days their keepers' pages give: the
/// cooperatives' 5 July 2025 (the UN's list) and 4 July 2026 (its page),
/// World Leprosy Day's 25 January 2026, and World Philosophy Day's
/// 19 November 2026 (UNESCO's page).
const COVERAGE_DAYS: [(&str, Day, Day); 37] = [
    (
        "INTERNATIONAL_DIGNIFIED_MENSTRUATION_DAY",
        (2025, 12, 8),
        (2026, 12, 8),
    ),
    ("PEOPLE_S_WAR_DAY", (2026, 2, 13), (2027, 2, 13)),
    (
        "WORLD_DAY_FOR_SAFETY_AND_HEALTH_AT_WORK",
        (2025, 4, 28),
        (2026, 4, 28),
    ),
    (
        "INTERNATIONAL_DAY_OF_INNOCENT_CHILDREN_VICTIMS_OF_AGGRESSION",
        (2025, 6, 4),
        (2026, 6, 4),
    ),
    (
        "WORLD_ELDER_ABUSE_AWARENESS_DAY",
        (2025, 6, 15),
        (2026, 6, 15),
    ),
    (
        "INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_SEXUAL_VIOLENCE_IN_CONFLICT",
        (2025, 6, 19),
        (2026, 6, 19),
    ),
    (
        "INTERNATIONAL_DAY_OF_COOPERATIVES",
        (2025, 7, 5),
        (2026, 7, 4),
    ),
    ("WORLD_YOUTH_SKILLS_DAY", (2025, 7, 15), (2026, 7, 15)),
    ("WORLD_HEPATITIS_DAY", (2025, 7, 28), (2026, 7, 28)),
    ("GLOBAL_TIGER_DAY", (2025, 7, 29), (2026, 7, 29)),
    (
        "WORLD_DAY_AGAINST_TRAFFICKING_IN_PERSONS",
        (2025, 7, 30),
        (2026, 7, 30),
    ),
    ("WORLD_BREASTFEEDING_WEEK", (2025, 8, 1), (2026, 8, 1)),
    ("WORLD_PHOTOGRAPHY_DAY", (2025, 8, 19), (2026, 8, 19)),
    (
        "INTERNATIONAL_DAY_AGAINST_NUCLEAR_TESTS",
        (2025, 8, 29),
        (2026, 8, 29),
    ),
    (
        "INTERNATIONAL_DAY_OF_THE_VICTIMS_OF_ENFORCED_DISAPPEARANCES",
        (2025, 8, 30),
        (2026, 8, 30),
    ),
    ("WORLD_SUICIDE_PREVENTION_DAY", (2025, 9, 10), (2026, 9, 10)),
    (
        "INTERNATIONAL_DAY_FOR_THE_PRESERVATION_OF_THE_OZONE_LAYER",
        (2025, 9, 16),
        (2026, 9, 16),
    ),
    (
        "INTERNATIONAL_DAY_FOR_UNIVERSAL_ACCESS_TO_INFORMATION",
        (2025, 9, 28),
        (2026, 9, 28),
    ),
    (
        "INTERNATIONAL_DAY_OF_NEUTRALITY",
        (2025, 12, 12),
        (2026, 12, 12),
    ),
    ("WORLD_LEPROSY_DAY", (2026, 1, 25), (2027, 1, 31)),
    ("WORLD_ART_DAY", (2025, 4, 15), (2026, 4, 15)),
    ("WORLD_IMMUNIZATION_WEEK", (2025, 4, 24), (2026, 4, 24)),
    (
        "INTERNATIONAL_DAY_OF_FAMILY_REMITTANCES",
        (2025, 6, 16),
        (2026, 6, 16),
    ),
    ("WORLD_PATIENT_SAFETY_DAY", (2025, 9, 17), (2026, 9, 17)),
    ("INTERSEX_AWARENESS_DAY", (2025, 10, 26), (2026, 10, 26)),
    (
        "WORLD_SCIENCE_DAY_FOR_PEACE_AND_DEVELOPMENT",
        (2025, 11, 10),
        (2026, 11, 10),
    ),
    ("WORLD_PNEUMONIA_DAY", (2025, 11, 12), (2026, 11, 12)),
    ("WORLD_PHILOSOPHY_DAY", (2025, 11, 20), (2026, 11, 19)),
    ("WORLD_MEDITATION_DAY", (2025, 12, 21), (2026, 12, 21)),
    ("GURU_GOBIND_SINGH_JAYANTI", (2026, 1, 5), (2027, 1, 5)),
    (
        "INTERNATIONAL_DAY_OF_WOMEN_AND_GIRLS_IN_SCIENCE",
        (2026, 2, 11),
        (2027, 2, 11),
    ),
    ("WORLD_NGO_DAY", (2026, 2, 27), (2027, 2, 27)),
    ("ZERO_DISCRIMINATION_DAY", (2026, 3, 1), (2027, 3, 1)),
    ("WORLD_WILDLIFE_DAY", (2026, 3, 3), (2027, 3, 3)),
    ("WORLD_POETRY_DAY", (2026, 3, 21), (2027, 3, 21)),
    (
        "INTERNATIONAL_TRANSGENDER_DAY_OF_VISIBILITY",
        (2026, 3, 31),
        (2027, 3, 31),
    ),
    (
        "INTERNATIONAL_DAY_OF_HUMAN_SPACE_FLIGHT",
        (2026, 4, 12),
        (2027, 4, 12),
    ),
];

/// Each civil day the committee does not print falls on the day its keeper
/// names, the Bikram Sambat ones through the calendar's own conversion.
#[test]
fn the_unprinted_civil_days_fall_on_their_keepers_dates() {
    let kept: Vec<(String, Day)> = [
        kept_dated((2025, 4, 14), (2026, 4, 13)),
        kept_dated((2026, 4, 14), (2027, 4, 13)),
    ]
    .concat();
    for &(rule, first, second) in KEPT_CIVIL_DAYS
        .iter()
        .chain(&KEPT_INTERNATIONAL_DAYS)
        .chain(&MORE_KEPT_DAYS)
        .chain(&COVERAGE_DAYS)
    {
        let days: Vec<Day> = kept
            .iter()
            .filter(|(kept, _)| kept == rule)
            .map(|&(_, day)| day)
            .collect();
        assert_eq!(days, [first, second], "{rule}");
    }
}

/// The three days kept on a weekday of a Gregorian month give the one day
/// each a patro printed in Nepal verified, all three in VS 2079: the second
/// Saturday of September, the first Friday and the second Thursday of
/// October 2022 (C1805).
#[test]
fn the_weekday_days_give_the_patros_verified_days() {
    let kept: Vec<(String, Day)> = kept_dated((2022, 9, 1), (2022, 10, 31))
        .into_iter()
        .filter(|(rule, _)| {
            ["WORLD_FIRST_AID_DAY", "WORLD_SMILE_DAY", "WORLD_SIGHT_DAY"].contains(&rule.as_str())
        })
        .collect();
    assert_eq!(
        kept,
        printed(&[
            ("WORLD_FIRST_AID_DAY", (2022, 9, 10)),
            ("WORLD_SMILE_DAY", (2022, 10, 7)),
            ("WORLD_SIGHT_DAY", (2022, 10, 13)),
        ])
    );
}

/// VS 2083's rows checked against the same pack (pp. 2-3, 9-13, 20-23, 27).
#[test]
fn the_dated_days_are_the_second_editions_printed_rows() {
    let kept = kept_solar;
    // VS 2083 pp. 2-3: Bisket and the Baisakh jatras, Thimi's and Chhuma
    // Ganesh's continuing their rows after Ⓑ and Ⓒ.
    assert_eq!(
        kept((2026, 4, 14), (2026, 4, 18)),
        printed(&[
            ("MESHA_SANKRANTI", (2026, 4, 14)),
            ("TOKHA_SAPAN_TIRTHA_SNAN", (2026, 4, 14)),
            ("YOSIN_PATAN", (2026, 4, 14)),
            ("BHAKTAPUR_MAHAKALI_MAHALAXMI_JATRA", (2026, 4, 15)),
            ("TOKHA_CHANDESHWARI_JATRA", (2026, 4, 15)),
            ("THIMI_BALKUMARI_JATRA", (2026, 4, 15)),
            ("BHAKTAPUR_BRAHMAYANI_JATRA", (2026, 4, 16)),
            ("BHAKTAPUR_CHHUMA_GANESH_JATRA", (2026, 4, 17)),
            ("BISKET_JATRA_ENDS", (2026, 4, 18)),
        ])
    );
    // VS 2083 p. 7: भूमिरज on Asar 8, the day the Sun enters Ardra at
    // 21:11, and भूमिपूजा on Asar 11; a range opening after the entry
    // still finds the puja counted from it.
    assert_eq!(
        kept((2026, 6, 20), (2026, 6, 26)),
        printed(&[("BHUMIRAJ", (2026, 6, 22)), ("BHUMI_PUJA", (2026, 6, 25))])
    );
    assert_eq!(
        kept((2026, 6, 25), (2026, 6, 25)),
        printed(&[("BHUMI_PUJA", (2026, 6, 25))])
    );
    // VS 2083 pp. 9-13: Shrawan 1 (थारुगुरिया पर्व after Ⓐ) and 15, Bhadra 1 (वल्केपर्व on
    // भाद्रसङ्क्रान्ति) and Asoj 1.
    assert_eq!(
        kept((2026, 7, 17), (2026, 9, 17))
            .into_iter()
            .filter(|(rule, _)| !rule.ends_with("SANKRANTI"))
            .collect::<Vec<_>>(),
        printed(&[
            ("KANDAKARAK_PUJA", (2026, 7, 17)),
            ("GURIYA_PARVA", (2026, 7, 17)),
            ("KHEER_KHANE_DIN", (2026, 7, 31)),
            ("WALKE_PARVA", (2026, 8, 17)),
            ("KIRTIPUR_BAGH_BHAIRAV_JATRA", (2026, 8, 17)),
            ("VISHWAKARMA_PUJA", (2026, 9, 17)),
        ])
    );
    assert_eq!(
        kept((2026, 12, 30), (2027, 2, 19)),
        printed(&[
            ("TAMU_LHOSAR", (2026, 12, 30)),
            ("PRITHVI_JAYANTI", (2027, 1, 11)),
            ("MAKARA_SANKRANTI", (2027, 1, 15)),
            ("MAGHI_THARU", (2027, 1, 15)),
            ("MAKAR_SNAN", (2027, 1, 15)),
            ("DEVGHAT_MAKAR_SNAN", (2027, 1, 15)),
            ("EARTHQUAKE_SAFETY_DAY", (2027, 1, 16)),
            ("MARTYRS_DAY", (2027, 1, 30)),
            ("KUMBHA_SANKRANTI", (2027, 2, 13)),
            ("DEMOCRACY_DAY", (2027, 2, 19)),
        ])
    );
    // VS 2083 p. 27: Bisket begins on Chaitra's fourth-last day, and the
    // pole is raised on its last, Chaitra 30 (भ.पु.विश्वध्वजोत्थान).
    assert_eq!(
        kept((2027, 4, 10), (2027, 4, 13)),
        printed(&[
            ("BISKET_JATRA_BEGINS", (2027, 4, 10)),
            ("YOSIN_UTTHAN", (2027, 4, 13)),
        ])
    );
}

/// Bhaktapur's pole is raised on the Bikram Sambat year's last day and
/// felled on Baisakh 1: Chaitra 30 of VS 2082, the evening Kantipur of
/// 14 April 2026 reports it raised, and Chaitra 30 of VS 2083, the day
/// that edition prints, each the eve of `YOSIN_PATAN`'s day (C1650).
#[test]
fn the_pole_is_raised_on_the_years_last_day() {
    let kept: Vec<(String, Day)> = [
        kept_dated((2026, 4, 1), (2026, 4, 30)),
        kept_dated((2027, 4, 1), (2027, 4, 30)),
    ]
    .concat()
    .into_iter()
    .filter(|(rule, _)| rule.starts_with("YOSIN_"))
    .collect();
    assert_eq!(
        kept,
        printed(&[
            ("YOSIN_UTTHAN", (2026, 4, 13)),
            ("YOSIN_PATAN", (2026, 4, 14)),
            ("YOSIN_UTTHAN", (2027, 4, 13)),
            ("YOSIN_PATAN", (2027, 4, 14)),
        ])
    );
}

/// A rule's key, the day it was kept, and that day's Tibetan month and day.
type Kept = (String, (i32, u8, u8), (u8, u8));

/// Rules kept on a Tibetan date, read as a binding writes them, fall on
/// the days Dharamsala printed: Saga Dawa Duchen 2016 in leap month 4,
/// Chokhor Duchen 2024 on the first of leap month 6's two 4ths, and
/// Chotrul Duchen 2018, its 15th skipped, on the 14th (FPMT) or the 16th
/// (Tushita) as the rule asks (`calendars/tibetan.md`).
#[test]
fn a_rule_on_a_tibetan_date_keeps_the_printed_day() {
    let sdk = context();
    let request = FestivalRequest::from_json(
        r#"{"rules": [
            {"key": "SAGA_DAWA_DUCHEN", "source": "a test", "civilDate": {"calendar": "TIBETAN_PHUGPA", "month": 4, "day": 15}},
            {"key": "CHOKHOR_DUCHEN", "source": "a test", "civilDate": {"calendar": "calendar.TIBETAN_PHUGPA", "month": 6, "day": 4}},
            {"key": "CHOTRUL_DUCHEN", "source": "a test", "civilDate": {"calendar": "TIBETAN_PHUGPA", "month": 1, "day": 15}},
            {"key": "CHOTRUL_DUCHEN_AFTER", "source": "a test", "civilDate": {"calendar": "TIBETAN_PHUGPA", "month": 1, "day": 15, "skipped": "AFTER"}}
        ]}"#,
    )
    .unwrap();
    let kept = |from: (i32, u8, u8), to: (i32, u8, u8)| -> Vec<Kept> {
        sdk.almanac()
            .festivals(
                &CalendarDate::defined(Calendar::Gregorian, from.0, from.1, from.2),
                &CalendarDate::defined(Calendar::Gregorian, to.0, to.1, to.2),
                &delhi(),
                UtcOffset::literal(5, 30, 0),
                &request,
            )
            .unwrap()
            .value
            .dated
            .into_iter()
            .map(|kept| {
                (
                    kept.rule,
                    (kept.day.year, kept.day.month, kept.day.day),
                    (kept.on.month, kept.on.day),
                )
            })
            .collect()
    };
    assert_eq!(
        kept((2016, 5, 18), (2016, 6, 22)),
        [("SAGA_DAWA_DUCHEN".to_owned(), (2016, 5, 21), (4, 15))]
    );
    assert_eq!(
        kept((2024, 7, 5), (2024, 8, 10)),
        [("CHOKHOR_DUCHEN".to_owned(), (2024, 7, 9), (6, 4))]
    );
    assert_eq!(
        kept((2018, 2, 27), (2018, 3, 4)),
        [
            ("CHOTRUL_DUCHEN".to_owned(), (2018, 3, 1), (1, 14)),
            ("CHOTRUL_DUCHEN_AFTER".to_owned(), (2018, 3, 2), (1, 16)),
        ]
    );
    let refused = FestivalRequest::from_json(
        r#"{"rules": [{"key": "X", "source": "a test", "civilDate": {"calendar": "BIKRAM_SAMBAT", "month": 1, "day": 1, "skipped": "BEFORE"}}]}"#,
    )
    .unwrap_err();
    assert_eq!(
        refused.field(),
        Some("festivals.rules[0].civilDate.skipped")
    );
}

/// Good Friday by both churches' reckonings, written as a binding writes
/// it: 3 April 2026 in the West and 10 April in the East, whose Easter
/// Sunday is 30 March in the Julian calendar (12 April).
#[test]
fn a_rule_counted_from_easter_reads_as_a_binding_writes_it() {
    let request = FestivalRequest::from_json(
        r#"{"rules": [
            {"key": "GOOD_FRIDAY", "source": "a test", "easter": {"computus": "GREGORIAN", "days": -2}},
            {"key": "ORTHODOX_GOOD_FRIDAY", "source": "a test", "easter": {"computus": "JULIAN", "days": -2}}
        ]}"#,
    )
    .unwrap();
    let kept: Vec<(String, u8, Calendar, u8, u8)> = context()
        .almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, 2026, 3, 28),
            &CalendarDate::defined(Calendar::Gregorian, 2026, 4, 15),
            &delhi(),
            UtcOffset::literal(5, 30, 0),
            &request,
        )
        .unwrap()
        .value
        .dated
        .into_iter()
        .map(|kept| {
            (
                kept.rule,
                kept.day.day,
                kept.on.calendar,
                kept.on.month,
                kept.on.day,
            )
        })
        .collect();
    assert_eq!(
        kept,
        [
            ("GOOD_FRIDAY".to_owned(), 3, Calendar::Gregorian, 4, 5),
            (
                "ORTHODOX_GOOD_FRIDAY".to_owned(),
                10,
                Calendar::Julian,
                3,
                30
            ),
        ]
    );
    let refused = FestivalRequest::from_json(
        r#"{"rules": [{"key": "X", "source": "a test", "easter": {"computus": "GREGORIAN", "days": 71}}]}"#,
    )
    .unwrap_err();
    assert_eq!(refused.field(), Some("festivals.rules[0].easter.days"));
}

/// A rule on the Sun's entry into a nakshatra, written as a binding writes
/// it: Nautapa begins the day the Sun enters Rohini, which the panchangas
/// printed in India give as 25 May 2025 (about 03:27 IST).
#[test]
fn a_rule_on_the_suns_entry_reads_as_a_binding_writes_it() {
    let request = FestivalRequest::from_json(
        r#"{"rules": [{"key": "NAUTAPA", "source": "a test", "sunEnters": {"nakshatra": "nakshatra.ROHINI"}}]}"#,
    )
    .unwrap();
    let kept: Vec<(String, u8)> = context()
        .almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, 2025, 5, 20),
            &CalendarDate::defined(Calendar::Gregorian, 2025, 5, 30),
            &delhi(),
            UtcOffset::literal(5, 30, 0),
            &request,
        )
        .unwrap()
        .value
        .dated
        .into_iter()
        .map(|kept| (kept.rule, kept.day.day))
        .collect();
    assert_eq!(kept, [("NAUTAPA".to_owned(), 25)]);
    let refused = FestivalRequest::from_json(
        r#"{"rules": [{"key": "X", "source": "a test", "sunEnters": {"nakshatra": "ROHINI", "days": 16}}]}"#,
    )
    .unwrap_err();
    assert_eq!(refused.field(), Some("festivals.rules[0].sunEnters.days"));
}

/// The days a request with this `hijriOffset` keeps over the turn of
/// Shawwal 1446 at Delhi, each with its rule and the Hijri date it was
/// kept on, and the conventions its answer names.
fn kept_by_hijri(offset: Option<i8>, published: &str) -> (Vec<(String, Day, Day)>, Vec<String>) {
    let offset = offset.map_or_else(String::new, |days| format!(r#","hijriOffset":{days}"#));
    let text = format!(
        r#"{{"rules":[
            {{"key":"EID_AL_FITR","source":"1 Shawwal","civilDate":{{"calendar":"HIJRI_TABULAR","month":10,"day":1}}}},
            {{"key":"FIRST_MONDAY","source":"Shawwal's first Monday","civilWeekday":{{"calendar":"HIJRI_TABULAR","month":10,"weekday":"SOMAVARA","nth":1}}}},
            {{"key":"APRIL_FIRST","source":"1 April","civilDate":{{"calendar":"GREGORIAN","month":4,"day":1}}}}
        ]{offset}{published}}}"#
    );
    let asked = FestivalRequest::from_json(&text).unwrap();
    let answer = context()
        .almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, 2025, 3, 27),
            &CalendarDate::defined(Calendar::Gregorian, 2025, 4, 8),
            &delhi(),
            UtcOffset::literal(5, 30, 0),
            &asked,
        )
        .unwrap();
    let kept = answer
        .value
        .dated
        .into_iter()
        .map(|kept| {
            (
                kept.rule,
                (kept.day.year, kept.day.month, kept.day.day),
                (kept.on.year, kept.on.month, kept.on.day),
            )
        })
        .collect();
    let named = answer
        .provenance
        .applied_conventions
        .into_iter()
        .filter(|applied| applied.knob == "festivals.hijriOffset")
        .map(|applied| applied.value)
        .collect();
    (kept, named)
}

#[test]
fn a_hijri_offset_moves_the_tabular_days_and_says_so() {
    let day = |rule: &str, on: Day, month: u8, date: u8| (rule.to_owned(), on, (1446, month, date));
    // The table: 1 Shawwal 1446 is Monday 31 March 2025.
    let (table, named) = kept_by_hijri(None, "");
    let april_first = || ("APRIL_FIRST".to_owned(), (2025, 4, 1), (2025, 4, 1));
    assert_eq!(
        table,
        [
            day("EID_AL_FITR", (2025, 3, 31), 10, 1),
            day("FIRST_MONDAY", (2025, 3, 31), 10, 1),
            april_first(),
        ]
    );
    assert!(named.is_empty(), "no offset, none named: {named:?}");
    // Seen a day early: Shawwal begins on Sunday the 30th, and its first
    // Monday is its second day; the Gregorian rule stays.
    let (early, named) = kept_by_hijri(Some(1), "");
    assert_eq!(
        early,
        [
            day("EID_AL_FITR", (2025, 3, 30), 10, 1),
            day("FIRST_MONDAY", (2025, 3, 31), 10, 2),
            april_first(),
        ]
    );
    assert_eq!(named, ["+1 day"]);
    // A day late: Tuesday 1 April, and the first Monday a week on.
    let (late, named) = kept_by_hijri(Some(-1), "");
    assert_eq!(
        late,
        [
            day("EID_AL_FITR", (2025, 4, 1), 10, 1),
            april_first(),
            day("FIRST_MONDAY", (2025, 4, 7), 10, 7),
        ]
    );
    assert_eq!(named, ["-1 day"]);
    // An offset of 0 is the table, named as none.
    assert_eq!(kept_by_hijri(Some(0), "").1, Vec::<String>::new());
    // A published day still lays over the moved one.
    let set = r#","published":[{"format":"teistro.published/1","publisher":"a mosque committee","id":"eid-1446","version":1,
        "entries":[{"action":"SET","rule":"EID_AL_FITR","day":{"calendar":"GREGORIAN","year":2025,"month":4,"day":2},"source":"notice 1"}]}]"#;
    let (published, _) = kept_by_hijri(Some(1), set);
    assert_eq!(
        published
            .iter()
            .find(|kept| kept.0 == "EID_AL_FITR")
            .map(|kept| kept.1),
        Some((2025, 4, 2))
    );
}

#[test]
fn a_hijri_offset_past_two_days_is_refused_by_name() {
    for days in ["3", "-3", "127"] {
        let refused =
            FestivalRequest::from_json(&format!(r#"{{"rules":[],"hijriOffset":{days}}}"#))
                .unwrap_err();
        assert_eq!(
            refused.field(),
            Some("festivals.hijriOffset"),
            "{days}: {refused:?}"
        );
        assert_eq!(refused.status, teistro::Status::OutOfRange, "{days}");
    }
    for wrong in ["1.5", "\"1\"", "200"] {
        let refused =
            FestivalRequest::from_json(&format!(r#"{{"rules":[],"hijriOffset":{wrong}}}"#))
                .unwrap_err();
        assert!(
            refused
                .field()
                .is_some_and(|field| field.starts_with("festivals")),
            "{wrong}: {refused:?}"
        );
    }
    assert!(teistro::HijriOffset::new(3).is_err());
}

/// Every day `NEPAL_PANCHANGA` keeps over VS 2083 (14 April 2026 to 13
/// April 2027) at Kathmandu is named in Devanagari in every Devanagari
/// locale, read through the façade as a reader is (SR-128): a Hindi
/// reader once saw 171 of them in English, the base locale Hindi falls
/// back to. `check-intl` holds the sources to the same rule for every
/// shipped pack (`03-design/entity-names.md` §4h).
#[test]
fn every_day_of_a_nepali_year_is_named_in_devanagari() {
    let sdk = Context::builder().nepal_official([]).build().unwrap();
    let kathmandu = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1400.0),
    );
    let kept = sdk
        .almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, 2026, 4, 14),
            &CalendarDate::defined(Calendar::Gregorian, 2027, 4, 13),
            &kathmandu,
            UtcOffset::literal(5, 45, 0),
            &FestivalRequest::from(FestivalPack::NepalPanchanga),
        )
        .unwrap()
        .value;
    let rules: std::collections::BTreeSet<String> = kept
        .observances
        .iter()
        .map(|kept| kept.rule.clone())
        .chain(kept.ekadashis.iter().map(|kept| kept.rule.clone()))
        .chain(kept.dated.iter().map(|kept| kept.rule.clone()))
        .chain(
            kept.anniversaries
                .iter()
                .map(|kept| kept.observance.rule.clone()),
        )
        .collect();
    assert!(rules.len() > 300, "{} rules kept", rules.len());
    let devanagari = |name: &str| name.chars().any(|c| ('\u{0900}'..='\u{097F}').contains(&c));
    for locale in ["hi-Deva-IN", "ne-Deva-NP", "sa-Deva"] {
        let reader = Context::builder()
            .locale(locale)
            .ephemeris([Ephemeris::Builtin])
            .build()
            .unwrap();
        let latin: Vec<String> = rules
            .iter()
            .filter_map(|rule| {
                let entity = reader.intl().entity(&format!("festival.{rule}")).unwrap();
                let name = entity.form("name").unwrap().to_owned();
                (!devanagari(&name)).then(|| format!("{rule}: {name}"))
            })
            .collect();
        assert!(latin.is_empty(), "{locale} names in Latin: {latin:?}");
    }
}

/// An observance as the SR-93 tests read it: its rule, its Gregorian day,
/// and the month clause that placed it.
type Placed = (String, (i32, u8, u8), Option<MalamasaClause>);

/// The Nepal pack's observances over a Gregorian range at Kathmandu,
/// each with the month clause that placed it (SR-93).
fn nepal_observances(sdk: &Context, from: (i32, u8, u8), to: (i32, u8, u8)) -> Vec<Placed> {
    let kathmandu = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1400.0),
    );
    let answer = sdk
        .almanac()
        .festivals(
            &CalendarDate::defined(Calendar::Gregorian, from.0, from.1, from.2),
            &CalendarDate::defined(Calendar::Gregorian, to.0, to.1, to.2),
            &kathmandu,
            UtcOffset::literal(5, 45, 0),
            &FestivalRequest::from(FestivalPack::NepalPanchanga),
        )
        .unwrap()
        .value;
    assert!(answer.unjudged.is_empty(), "{:?}", answer.unjudged);
    answer
        .observances
        .into_iter()
        .map(|kept| {
            if let Some(placed) = &kept.malamasa {
                assert_eq!(placed.source, placed.clause.source());
            }
            (
                kept.rule,
                (kept.day.year, kept.day.month, kept.day.day),
                kept.malamasa.map(|placed| placed.clause),
            )
        })
        .collect()
}

/// Every rule a lunar year without a doubled or a joined month keeps, the
/// year with one keeps too: none silently dropped (SR-93).
fn keeps_every_rule_of(ordinary: &[Placed], other: &[Placed]) {
    let kept = other
        .iter()
        .map(|row| row.0.as_str())
        .collect::<BTreeSet<_>>();
    let dropped = ordinary
        .iter()
        .map(|row| row.0.as_str())
        .filter(|rule| !kept.contains(rule))
        .collect::<BTreeSet<_>>();
    assert!(dropped.is_empty(), "{dropped:?}");
}

fn clause_of(rows: &[Placed], rule: &str) -> Vec<((i32, u8, u8), Option<MalamasaClause>)> {
    rows.iter()
        .filter(|row| row.0 == rule)
        .map(|row| (row.1, row.2))
        .collect()
}

#[test]
fn bs_2085_keeps_its_festivals_through_a_doubled_kartika_and_a_kshaya_pausha() {
    let sdk = Context::builder().nepal_official([]).build().unwrap();
    let year = nepal_observances(&sdk, (2028, 5, 15), (2029, 4, 20));
    keeps_every_rule_of(&nepal_observances(&sdk, (2027, 6, 1), (2028, 3, 1)), &year);
    // Tihar after Lakshmi puja waits for the nija month, as every festival
    // with another time does (pp. 3-4), and the Nepal Sambat year begins
    // with the nija Kachhala there, the adhika month being Anala (C2418).
    assert_eq!(
        clause_of(&year, "NEPAL_SAMBAT_NEW_YEAR"),
        [((2028, 11, 17), Some(MalamasaClause::Nija))]
    );
    assert_eq!(
        clause_of(&year, "YAMA_DWITIYA"),
        [((2028, 11, 18), Some(MalamasaClause::Nija))]
    );
    // The kshaya lunation is Margashirsha and Pausha both: Pausha's
    // festivals are kept in it on their tithis, and the Magha bathing begins
    // on its full moon (p. 4).
    for (rule, day) in [
        ("MAGH_SNAN_BEGINS", (2028, 12, 31)),
        ("SWASTHANI_VRAT_BEGINS", (2028, 12, 31)),
        ("PAUSHA_PUTRADA_EKADASHI", (2028, 12, 27)),
        ("ARYAGHAT_MADHAV_NARAYAN_MELA", (2029, 1, 14)),
    ] {
        assert_eq!(
            clause_of(&year, rule),
            [(day, Some(MalamasaClause::KshayaSecond))],
            "{rule}"
        );
    }
    // A short range answers as the year does: the SDK reads the lunation
    // beside it to learn whether a month is doubled.
    let short = nepal_observances(&sdk, (2028, 11, 20), (2028, 12, 5));
    assert_ne!(short, []);
    for row in &short {
        assert!(year.contains(row), "{row:?}");
    }
}

/// Days from the civil epoch to a Gregorian date, for the gaps between
/// festivals.
fn day_number((year, month, day): (i32, u8, u8)) -> i64 {
    let (y, m) = if month <= 2 {
        (i64::from(year) - 1, i64::from(month) + 12)
    } else {
        (i64::from(year), i64::from(month))
    };
    365 * y + y.div_euclid(4) - y.div_euclid(100)
        + y.div_euclid(400)
        + (153 * (m - 3) + 2) / 5
        + i64::from(day)
}

/// Tihar's days in every year of the built-in sky's six centuries at
/// Kathmandu (SR-158): the Govardhan puja and the Nepal Sambat new year
/// are one day, Kartika's bright first at sunrise; the Mha puja, the first
/// at midday, is that day or the one before, when the first begins after
/// a sunrise and holds the next, as in VS 2076 and 2077, whose gazette
/// notices print the new year with Govardhan puja on the day after the
/// Mha puja; Bhai tika is up to two days after the Mha puja; and Lakshmi
/// puja, Ashwina's new moon at dusk, one or two days before it, except
/// when Kartika is doubled. Then the
/// adhika lunation stands between Ashwina's new moon and the nija
/// Kartika, and the rest of Tihar is kept a month on (*Dharmasindhu*
/// pp. 3-4), as the committee's former executive director computed BS
/// 2085's (Onlinekhabar, Kartik 2083: the malmas from Kartik 3 to
/// Mangsir 1, Govardhan puja Mangsir 2, Bhai tika Mangsir 3). The years
/// that split are named.
#[test]
fn tihar_holds_together_but_across_a_doubled_kartika() {
    const KEYS: [&str; 5] = [
        "LAKSHMI_PUJA",
        "MHA_PUJA",
        "GOVARDHAN_PUJA",
        "NEPAL_SAMBAT_NEW_YEAR",
        "YAMA_DWITIYA",
    ];
    let years: Vec<i32> = (1800..2400).collect();
    let tihars: Vec<(i32, Vec<Placed>)> = std::thread::scope(|scope| {
        let workers: Vec<_> = years
            .chunks(150)
            .map(|chunk| {
                scope.spawn(move || {
                    let sdk = Context::builder().nepal_official([]).build().unwrap();
                    chunk
                        .iter()
                        .map(|&year| {
                            let mut rows = nepal_observances(&sdk, (year, 10, 1), (year, 12, 20));
                            rows.retain(|row| KEYS.contains(&row.0.as_str()));
                            (year, rows)
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        workers
            .into_iter()
            .flat_map(|worker| worker.join().unwrap())
            .collect()
    });
    let mut split = Vec::new();
    let mut apart = Vec::new();
    let mut with_mha = Vec::new();
    for (year, rows) in &tihars {
        let day = |key: &str| {
            let days: Vec<_> = rows.iter().filter(|row| row.0 == key).collect();
            assert_eq!(days.len(), 1, "{year} {key}: {days:?}");
            (day_number(days[0].1), days[0].2)
        };
        let (mha, clause) = day("MHA_PUJA");
        let first = day("GOVARDHAN_PUJA").0;
        assert_eq!(day("NEPAL_SAMBAT_NEW_YEAR").0, first, "{year}: {rows:?}");
        assert!((0..=1).contains(&(first - mha)), "{year}: {rows:?}");
        if first > mha {
            apart.push(*year);
        }
        // Bhai tika is the bright second at the afternoon: a short first
        // tithi, gone before the afternoon of its own sunrise day, puts
        // it on the Mha puja's day.
        let tika = day("YAMA_DWITIYA").0 - mha;
        assert!((0..=2).contains(&tika), "{year}: {rows:?}");
        if tika == 0 {
            with_mha.push(*year);
        }
        let before = mha - day("LAKSHMI_PUJA").0;
        if (1..=2).contains(&before) {
            continue;
        }
        // Only the adhika lunation between them parts the two.
        assert!((29..=31).contains(&before), "{year}: {rows:?}");
        assert_eq!(clause, Some(MalamasaClause::Nija), "{year}: {rows:?}");
        split.push(*year);
    }
    // The gazette's two years with the new year after the Mha puja.
    assert!(apart.contains(&2019) && apart.contains(&2020), "{apart:?}");
    // The years a doubled Kartika splits, named; how many Bhai tika is
    // the Mha puja's day, and how many the Mha puja is the day before the
    // new year, counted (51 and 114 of the 600).
    assert_eq!(
        (split.as_slice(), with_mha.len(), apart.len()),
        (
            [2028, 2085, 2169, 2188, 2207, 2226, 2348, 2367].as_slice(),
            51,
            114
        ),
        "{with_mha:?} {apart:?}"
    );
}

#[test]
fn a_kshaya_margashirsha_begins_the_magha_bathing_on_its_full_moon() {
    // 1963-64: the lunation from 16 December holds both the Sun's entry into
    // Dhanu and into Makara, so it is Margashirsha and Pausha (p. 3).
    let sdk = Context::builder().nepal_official([]).build().unwrap();
    let year = nepal_observances(&sdk, (1963, 5, 15), (1964, 4, 20));
    keeps_every_rule_of(&nepal_observances(&sdk, (1962, 6, 1), (1963, 3, 1)), &year);
    assert_eq!(
        clause_of(&year, "GITA_JAYANTI"),
        [((1963, 12, 26), Some(MalamasaClause::KshayaFirst))]
    );
    assert_eq!(
        clause_of(&year, "MAGH_SNAN_BEGINS"),
        [((1963, 12, 30), Some(MalamasaClause::KshayaSecond))]
    );
}

#[test]
fn a_kshaya_pausha_keeps_shivaratri_on_its_own_tithi() {
    // 1983: the lunation from 14 January is Pausha and Magha; Magha's
    // festivals keep their tithis in it, and the Magha bathing begins and
    // ends on its one full moon, the month it spans being one lunation.
    let sdk = Context::builder().nepal_official([]).build().unwrap();
    let year = nepal_observances(&sdk, (1982, 5, 15), (1983, 4, 20));
    keeps_every_rule_of(&nepal_observances(&sdk, (1981, 6, 1), (1982, 3, 1)), &year);
    for (rule, day, clause) in [
        (
            "BASANTA_PANCHAMI",
            (1983, 1, 19),
            MalamasaClause::KshayaSecond,
        ),
        ("SHIVARATRI", (1983, 2, 11), MalamasaClause::KshayaSecond),
        (
            "MAGH_SNAN_BEGINS",
            (1983, 1, 28),
            MalamasaClause::KshayaFirst,
        ),
        (
            "MAGH_SNAN_ENDS",
            (1983, 1, 28),
            MalamasaClause::KshayaSecond,
        ),
        ("HOLIKA", (1983, 3, 28), MalamasaClause::Nija),
    ] {
        assert_eq!(clause_of(&year, rule), [(day, Some(clause))], "{rule}");
    }
}
