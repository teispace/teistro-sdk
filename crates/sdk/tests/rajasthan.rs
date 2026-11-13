//! `INDIA_RAJASTHAN` against each year's notification of the General
//! Administration (Group-6) Department, 2019 to 2026, at Jaipur under the
//! modern sky (`03-design/rajasthan-holidays.md`): the days the pack
//! reckons for each key of each year's public and optional lists meet the
//! print but the named partings, the fixed days stand on their date, and
//! the printed days stand as printed, marked subject to the sighting of the
//! moon. A test for each year.

#![cfg(feature = "builtin-ephemeris")]
#![allow(
    clippy::unwrap_used,
    missing_docs,
    reason = "a test fails by panicking"
)]

use teistro::catalogue::Calendar;
use teistro::festival::{Observances, SubjectTo};
use teistro::quantity::{Altitude, Latitude, Longitude, Place};
use teistro::{CalendarDate, Context, Ephemeris, FestivalPack, FestivalRequest, UtcOffset};

/// Each year's reckoned days, of both lists, as the notification prints
/// them, less the days every notification lists on one date. A Pausha
/// that opens and closes one civil year gives 2022 and 2025 two Guru Gobind
/// Singh Jayantis, and a Margashirsha 2021 and 2024 two Parshvanath
/// Jayantis.
const LISTED: [(i32, &str, (u8, u8)); 306] = [
    (2019, "GURU_GOBIND_SINGH_JAYANTI", (1, 13)),
    (2019, "DEVNARAYAN_JAYANTI", (2, 12)),
    (2019, "SHIVARATRI", (3, 4)),
    (2019, "HOLIKA", (3, 20)),
    (2019, "HOLI", (3, 21)),
    (2019, "CHETI_CHAND", (4, 6)),
    (2019, "RAMA_NAVAMI", (4, 13)),
    (2019, "MAHAVIR_JAYANTI", (4, 17)),
    (2019, "PARASHURAMA_JAYANTI", (5, 7)),
    (2019, "MAHARANA_PRATAP_JAYANTI", (6, 6)),
    (2019, "RAKSHABANDHAN", (8, 15)),
    (2019, "JANMASHTAMI", (8, 24)),
    (2019, "RAMDEV_JAYANTI", (9, 8)),
    (2019, "NAVARATRA_ARAMBHA", (9, 29)),
    (2019, "MAHA_ASHTAMI", (10, 6)),
    (2019, "VIJAYA_DASHAMI", (10, 8)),
    (2019, "LAKSHMI_PUJA", (10, 27)),
    (2019, "GOVARDHAN_PUJA", (10, 28)),
    (2019, "YAMA_DWITIYA", (10, 29)),
    (2019, "GURU_NANAK_JAYANTI", (11, 12)),
    (2019, "VISHWAKARMA_JAYANTI", (2, 17)),
    (2019, "RAMCHARAN_JAYANTI", (2, 18)),
    (2019, "RAVIDAS_JAYANTI", (2, 19)),
    (2019, "DAYANAND_SARASWATI_JAYANTI", (3, 1)),
    (2019, "VAISAKHI", (4, 14)),
    (2019, "SAIN_JAYANTI", (5, 1)),
    (2019, "BUDDHA_JAYANTI", (5, 18)),
    (2019, "GURU_PURNIMA", (7, 16)),
    (2019, "THADRI", (8, 23)),
    (2019, "GANESHA_CHATURTHI", (9, 2)),
    (2019, "ANANTA_CHATURDASHI", (9, 12)),
    (2019, "MAHA_NAVAMI", (10, 7)),
    (2019, "PARSHVANATH_JAYANTI", (12, 21)),
    (2019, "GOOD_FRIDAY", (4, 19)),
    (2019, "GADGE_MAHARAJ_JAYANTI", (2, 22)),
    (2019, "SAMVATSARI_PANCHAMI", (9, 3)),
    (2019, "KARAKA_CHATURTHI", (10, 17)),
    (2020, "GURU_GOBIND_SINGH_JAYANTI", (1, 2)),
    (2020, "DEVNARAYAN_JAYANTI", (2, 1)),
    (2020, "SHIVARATRI", (2, 21)),
    (2020, "HOLIKA", (3, 9)),
    (2020, "HOLI", (3, 10)),
    (2020, "CHETI_CHAND", (3, 25)),
    (2020, "RAMA_NAVAMI", (4, 2)),
    (2020, "MAHAVIR_JAYANTI", (4, 6)),
    (2020, "PARASHURAMA_JAYANTI", (4, 25)),
    (2020, "MAHARANA_PRATAP_JAYANTI", (5, 25)),
    (2020, "RAKSHABANDHAN", (8, 3)),
    (2020, "JANMASHTAMI", (8, 12)),
    (2020, "RAMDEV_JAYANTI", (8, 28)),
    (2020, "NAVARATRA_ARAMBHA", (10, 17)),
    (2020, "MAHA_ASHTAMI", (10, 24)),
    (2020, "VIJAYA_DASHAMI", (10, 25)),
    (2020, "LAKSHMI_PUJA", (11, 14)),
    (2020, "GOVARDHAN_PUJA", (11, 15)),
    (2020, "YAMA_DWITIYA", (11, 16)),
    (2020, "GURU_NANAK_JAYANTI", (11, 30)),
    (2020, "VISHWAKARMA_JAYANTI", (2, 7)),
    (2020, "RAMCHARAN_JAYANTI", (2, 8)),
    (2020, "RAVIDAS_JAYANTI", (2, 9)),
    (2020, "DAYANAND_SARASWATI_JAYANTI", (2, 18)),
    (2020, "VAISAKHI", (4, 13)),
    (2020, "SAIN_JAYANTI", (4, 19)),
    (2020, "BUDDHA_JAYANTI", (5, 7)),
    (2020, "GURU_PURNIMA", (7, 5)),
    (2020, "THADRI", (8, 10)),
    (2020, "GANESHA_CHATURTHI", (8, 22)),
    (2020, "ANANTA_CHATURDASHI", (9, 1)),
    (2020, "MAHA_NAVAMI", (10, 24)),
    (2020, "GOOD_FRIDAY", (4, 10)),
    (2020, "GADGE_MAHARAJ_JAYANTI", (2, 23)),
    (2020, "VISHWA_ADIVASI_DIWAS", (8, 9)),
    (2020, "SAMVATSARI_PANCHAMI", (8, 23)),
    (2020, "KARAKA_CHATURTHI", (11, 4)),
    (2021, "GURU_GOBIND_SINGH_JAYANTI", (1, 20)),
    (2021, "DEVNARAYAN_JAYANTI", (2, 19)),
    (2021, "SHIVARATRI", (3, 11)),
    (2021, "HOLIKA", (3, 28)),
    (2021, "HOLI", (3, 29)),
    (2021, "CHETI_CHAND", (4, 13)),
    (2021, "RAMA_NAVAMI", (4, 21)),
    (2021, "MAHAVIR_JAYANTI", (4, 25)),
    (2021, "PARASHURAMA_JAYANTI", (5, 14)),
    (2021, "MAHARANA_PRATAP_JAYANTI", (6, 13)),
    (2021, "RAKSHABANDHAN", (8, 22)),
    (2021, "JANMASHTAMI", (8, 30)),
    (2021, "RAMDEV_JAYANTI", (9, 16)),
    (2021, "NAVARATRA_ARAMBHA", (10, 7)),
    (2021, "MAHA_ASHTAMI", (10, 13)),
    (2021, "VIJAYA_DASHAMI", (10, 15)),
    (2021, "LAKSHMI_PUJA", (11, 4)),
    (2021, "GOVARDHAN_PUJA", (11, 5)),
    (2021, "YAMA_DWITIYA", (11, 6)),
    (2021, "GURU_NANAK_JAYANTI", (11, 19)),
    (2021, "VISHWAKARMA_JAYANTI", (2, 25)),
    (2021, "RAMCHARAN_JAYANTI", (2, 26)),
    (2021, "RAVIDAS_JAYANTI", (2, 27)),
    (2021, "DAYANAND_SARASWATI_JAYANTI", (3, 8)),
    (2021, "VAISAKHI", (4, 14)),
    (2021, "SAIN_JAYANTI", (5, 8)),
    (2021, "BUDDHA_JAYANTI", (5, 26)),
    (2021, "GURU_PURNIMA", (7, 23)),
    (2021, "THADRI", (8, 29)),
    (2021, "GANESHA_CHATURTHI", (9, 10)),
    (2021, "ANANTA_CHATURDASHI", (9, 19)),
    (2021, "MAHA_NAVAMI", (10, 14)),
    (2021, "PARSHVANATH_JAYANTI", (1, 8)),
    (2021, "PARSHVANATH_JAYANTI", (12, 29)),
    (2021, "GOOD_FRIDAY", (4, 2)),
    (2021, "GADGE_MAHARAJ_JAYANTI", (2, 23)),
    (2021, "VISHWA_ADIVASI_DIWAS", (8, 9)),
    (2021, "SAMVATSARI_PANCHAMI", (9, 11)),
    (2021, "KARAKA_CHATURTHI", (10, 24)),
    (2022, "GURU_GOBIND_SINGH_JAYANTI", (1, 9)),
    (2022, "GURU_GOBIND_SINGH_JAYANTI", (12, 29)),
    (2022, "DEVNARAYAN_JAYANTI", (2, 7)),
    (2022, "SHIVARATRI", (3, 1)),
    (2022, "HOLIKA", (3, 17)),
    (2022, "HOLI", (3, 18)),
    (2022, "CHETI_CHAND", (4, 2)),
    (2022, "RAMA_NAVAMI", (4, 10)),
    (2022, "MAHAVIR_JAYANTI", (4, 14)),
    (2022, "PARASHURAMA_JAYANTI", (5, 3)),
    (2022, "MAHARANA_PRATAP_JAYANTI", (6, 2)),
    (2022, "RAKSHABANDHAN", (8, 11)),
    (2022, "JANMASHTAMI", (8, 19)),
    (2022, "RAMDEV_JAYANTI", (9, 5)),
    (2022, "NAVARATRA_ARAMBHA", (9, 26)),
    (2022, "MAHA_ASHTAMI", (10, 3)),
    (2022, "VIJAYA_DASHAMI", (10, 5)),
    (2022, "LAKSHMI_PUJA", (10, 24)),
    (2022, "GOVARDHAN_PUJA", (10, 25)),
    (2022, "YAMA_DWITIYA", (10, 26)),
    (2022, "GURU_NANAK_JAYANTI", (11, 8)),
    (2022, "VISHWAKARMA_JAYANTI", (2, 14)),
    (2022, "RAMCHARAN_JAYANTI", (2, 15)),
    (2022, "RAVIDAS_JAYANTI", (2, 16)),
    (2022, "DAYANAND_SARASWATI_JAYANTI", (2, 26)),
    (2022, "VAISAKHI", (4, 14)),
    (2022, "SAIN_JAYANTI", (4, 27)),
    (2022, "BUDDHA_JAYANTI", (5, 16)),
    (2022, "GURU_PURNIMA", (7, 13)),
    (2022, "THADRI", (8, 18)),
    (2022, "GANESHA_CHATURTHI", (8, 31)),
    (2022, "ANANTA_CHATURDASHI", (9, 9)),
    (2022, "MAHA_NAVAMI", (10, 4)),
    (2022, "PARSHVANATH_JAYANTI", (12, 18)),
    (2022, "GOOD_FRIDAY", (4, 15)),
    (2022, "GADGE_MAHARAJ_JAYANTI", (2, 23)),
    (2022, "VISHWA_ADIVASI_DIWAS", (8, 9)),
    (2022, "SAMVATSARI_PANCHAMI", (9, 1)),
    (2022, "KARAKA_CHATURTHI", (10, 13)),
    (2023, "DEVNARAYAN_JAYANTI", (1, 28)),
    (2023, "SHIVARATRI", (2, 18)),
    (2023, "HOLIKA", (3, 6)),
    (2023, "HOLI", (3, 7)),
    (2023, "CHETI_CHAND", (3, 23)),
    (2023, "RAMA_NAVAMI", (3, 30)),
    (2023, "MAHAVIR_JAYANTI", (4, 4)),
    (2023, "PARASHURAMA_JAYANTI", (4, 22)),
    (2023, "MAHARANA_PRATAP_JAYANTI", (5, 22)),
    (2023, "RAKSHABANDHAN", (8, 30)),
    (2023, "JANMASHTAMI", (9, 7)),
    (2023, "RAMDEV_JAYANTI", (9, 25)),
    (2023, "NAVARATRA_ARAMBHA", (10, 15)),
    (2023, "MAHA_ASHTAMI", (10, 22)),
    (2023, "VIJAYA_DASHAMI", (10, 24)),
    (2023, "LAKSHMI_PUJA", (11, 12)),
    (2023, "GOVARDHAN_PUJA", (11, 13)),
    (2023, "YAMA_DWITIYA", (11, 15)),
    (2023, "GURU_NANAK_JAYANTI", (11, 27)),
    (2023, "VISHWAKARMA_JAYANTI", (2, 3)),
    (2023, "RAMCHARAN_JAYANTI", (2, 4)),
    (2023, "RAVIDAS_JAYANTI", (2, 5)),
    (2023, "DAYANAND_SARASWATI_JAYANTI", (2, 15)),
    (2023, "VAISAKHI", (4, 14)),
    (2023, "SAIN_JAYANTI", (4, 17)),
    (2023, "BUDDHA_JAYANTI", (5, 5)),
    (2023, "GURU_PURNIMA", (7, 3)),
    (2023, "THADRI", (9, 6)),
    (2023, "GANESHA_CHATURTHI", (9, 19)),
    (2023, "ANANTA_CHATURDASHI", (9, 28)),
    (2023, "MAHA_NAVAMI", (10, 23)),
    (2023, "GOOD_FRIDAY", (4, 7)),
    (2023, "GADGE_MAHARAJ_JAYANTI", (2, 23)),
    (2023, "LOHRI", (1, 13)),
    (2023, "VISHWA_ADIVASI_DIWAS", (8, 9)),
    (2023, "SAMVATSARI_PANCHAMI", (9, 20)),
    (2023, "KARAKA_CHATURTHI", (11, 1)),
    (2024, "GURU_GOBIND_SINGH_JAYANTI", (1, 17)),
    (2024, "DEVNARAYAN_JAYANTI", (2, 16)),
    (2024, "SHIVARATRI", (3, 8)),
    (2024, "HOLIKA", (3, 24)),
    (2024, "HOLI", (3, 25)),
    (2024, "CHETI_CHAND", (4, 10)),
    (2024, "RAMA_NAVAMI", (4, 17)),
    (2024, "MAHAVIR_JAYANTI", (4, 21)),
    (2024, "PARASHURAMA_JAYANTI", (5, 10)),
    (2024, "MAHARANA_PRATAP_JAYANTI", (6, 9)),
    (2024, "RAKSHABANDHAN", (8, 19)),
    (2024, "JANMASHTAMI", (8, 26)),
    (2024, "RAMDEV_JAYANTI", (9, 13)),
    (2024, "NAVARATRA_ARAMBHA", (10, 3)),
    (2024, "MAHA_ASHTAMI", (10, 11)),
    (2024, "VIJAYA_DASHAMI", (10, 12)),
    (2024, "LAKSHMI_PUJA", (10, 31)),
    (2024, "GOVARDHAN_PUJA", (11, 2)),
    (2024, "YAMA_DWITIYA", (11, 3)),
    (2024, "GURU_NANAK_JAYANTI", (11, 15)),
    (2024, "VISHWAKARMA_JAYANTI", (2, 22)),
    (2024, "RAMCHARAN_JAYANTI", (2, 23)),
    (2024, "RAVIDAS_JAYANTI", (2, 24)),
    (2024, "DAYANAND_SARASWATI_JAYANTI", (3, 5)),
    (2024, "VAISAKHI", (4, 13)),
    (2024, "SAIN_JAYANTI", (5, 5)),
    (2024, "BUDDHA_JAYANTI", (5, 23)),
    (2024, "GURU_PURNIMA", (7, 21)),
    (2024, "THADRI", (8, 25)),
    (2024, "GANESHA_CHATURTHI", (9, 7)),
    (2024, "ANANTA_CHATURDASHI", (9, 17)),
    (2024, "MAHA_NAVAMI", (10, 11)),
    (2024, "PARSHVANATH_JAYANTI", (1, 6)),
    (2024, "PARSHVANATH_JAYANTI", (12, 25)),
    (2024, "GOOD_FRIDAY", (3, 29)),
    (2024, "GADGE_MAHARAJ_JAYANTI", (2, 23)),
    (2024, "LOHRI", (1, 13)),
    (2024, "VISHWA_ADIVASI_DIWAS", (8, 9)),
    (2024, "SAMVATSARI_PANCHAMI", (9, 8)),
    (2024, "KARAKA_CHATURTHI", (10, 20)),
    (2025, "GURU_GOBIND_SINGH_JAYANTI", (1, 6)),
    (2025, "GURU_GOBIND_SINGH_JAYANTI", (12, 27)),
    (2025, "DEVNARAYAN_JAYANTI", (2, 4)),
    (2025, "SHIVARATRI", (2, 26)),
    (2025, "HOLIKA", (3, 13)),
    (2025, "HOLI", (3, 14)),
    (2025, "CHETI_CHAND", (3, 30)),
    (2025, "RAMA_NAVAMI", (4, 6)),
    (2025, "MAHAVIR_JAYANTI", (4, 10)),
    (2025, "PARASHURAMA_JAYANTI", (4, 29)),
    (2025, "MAHARANA_PRATAP_JAYANTI", (5, 29)),
    (2025, "RAKSHABANDHAN", (8, 9)),
    (2025, "JANMASHTAMI", (8, 16)),
    (2025, "RAMDEV_JAYANTI", (9, 2)),
    (2025, "NAVARATRA_ARAMBHA", (9, 22)),
    (2025, "MAHA_ASHTAMI", (9, 30)),
    (2025, "VIJAYA_DASHAMI", (10, 2)),
    (2025, "LAKSHMI_PUJA", (10, 20)),
    (2025, "GOVARDHAN_PUJA", (10, 22)),
    (2025, "YAMA_DWITIYA", (10, 23)),
    (2025, "GURU_NANAK_JAYANTI", (11, 5)),
    (2025, "VISHWAKARMA_JAYANTI", (2, 10)),
    (2025, "RAMCHARAN_JAYANTI", (2, 11)),
    (2025, "RAVIDAS_JAYANTI", (2, 12)),
    (2025, "DAYANAND_SARASWATI_JAYANTI", (2, 23)),
    (2025, "VAISAKHI", (4, 13)),
    (2025, "SAIN_JAYANTI", (4, 25)),
    (2025, "BUDDHA_JAYANTI", (5, 12)),
    (2025, "GURU_PURNIMA", (7, 10)),
    (2025, "THADRI", (8, 15)),
    (2025, "GANESHA_CHATURTHI", (8, 27)),
    (2025, "ANANTA_CHATURDASHI", (9, 6)),
    (2025, "MAHA_NAVAMI", (10, 1)),
    (2025, "PARSHVANATH_JAYANTI", (12, 14)),
    (2025, "GOOD_FRIDAY", (4, 18)),
    (2025, "GADGE_MAHARAJ_JAYANTI", (2, 23)),
    (2025, "LOHRI", (1, 13)),
    (2025, "VISHWA_ADIVASI_DIWAS", (8, 9)),
    (2025, "SAMVATSARI_PANCHAMI", (8, 28)),
    (2025, "KARAKA_CHATURTHI", (10, 10)),
    (2026, "DEVNARAYAN_JAYANTI", (1, 25)),
    (2026, "SHIVARATRI", (2, 15)),
    (2026, "HOLIKA", (3, 2)),
    (2026, "HOLI", (3, 3)),
    (2026, "CHETI_CHAND", (3, 20)),
    (2026, "RAMA_NAVAMI", (3, 26)),
    (2026, "MAHAVIR_JAYANTI", (3, 31)),
    (2026, "PARASHURAMA_JAYANTI", (4, 19)),
    (2026, "MAHARANA_PRATAP_JAYANTI", (6, 17)),
    (2026, "RAKSHABANDHAN", (8, 28)),
    (2026, "JANMASHTAMI", (9, 4)),
    (2026, "RAMDEV_JAYANTI", (9, 21)),
    (2026, "NAVARATRA_ARAMBHA", (10, 11)),
    (2026, "MAHA_ASHTAMI", (10, 19)),
    (2026, "VIJAYA_DASHAMI", (10, 20)),
    (2026, "LAKSHMI_PUJA", (11, 8)),
    (2026, "GOVARDHAN_PUJA", (11, 9)),
    (2026, "YAMA_DWITIYA", (11, 11)),
    (2026, "GURU_NANAK_JAYANTI", (11, 24)),
    (2026, "VISHWAKARMA_JAYANTI", (1, 31)),
    (2026, "RAMCHARAN_JAYANTI", (1, 31)),
    (2026, "RAVIDAS_JAYANTI", (2, 1)),
    (2026, "DAYANAND_SARASWATI_JAYANTI", (2, 12)),
    (2026, "VAISAKHI", (4, 14)),
    (2026, "SAIN_JAYANTI", (4, 14)),
    (2026, "BUDDHA_JAYANTI", (5, 1)),
    (2026, "GURU_PURNIMA", (7, 29)),
    (2026, "THADRI", (9, 3)),
    (2026, "GANESHA_CHATURTHI", (9, 14)),
    (2026, "ANANTA_CHATURDASHI", (9, 25)),
    (2026, "MAHA_NAVAMI", (10, 20)),
    (2026, "GOOD_FRIDAY", (4, 3)),
    (2026, "GADGE_MAHARAJ_JAYANTI", (2, 23)),
    (2026, "LOHRI", (1, 13)),
    (2026, "VISHWA_ADIVASI_DIWAS", (8, 9)),
    (2026, "SAMVATSARI_PANCHAMI", (9, 16)),
    (2026, "KARAKA_CHATURTHI", (10, 29)),
];

/// The days every notification lists on one date, in either list.
const CIVIL: [(&str, (u8, u8)); 7] = [
    ("NEW_YEAR_S_DAY_AD", (1, 1)),
    ("INDIA_REPUBLIC_DAY", (1, 26)),
    ("PHULE_JAYANTI", (4, 11)),
    ("AMBEDKAR_JAYANTI", (4, 14)),
    ("INDIA_INDEPENDENCE_DAY", (8, 15)),
    ("GANDHI_JAYANTI", (10, 2)),
    ("CHRISTMAS", (12, 25)),
];

/// A key that parts: the year, the key and the days the rule gives.
type Part = (i32, &'static str, &'static [(u8, u8)]);

/// The keys that part from the print, with the days the rule gives
/// (`festival-measured.md` §23).
const PARTS: [Part; 0] = [];

/// The days each notification prints rather than reckons, as (marked,
/// unmarked): the four public and two optional Islamic days note 6 leaves
/// to the moon.
const PRINTED_DAYS: [(i32, usize, usize); 8] = [
    (2019, 6, 0),
    (2020, 6, 0),
    (2021, 6, 0),
    (2022, 6, 0),
    (2023, 6, 0),
    (2024, 6, 0),
    (2025, 6, 0),
    (2026, 6, 0),
];

/// Jaipur: the Government Secretariat.
fn jaipur() -> Place {
    Place::new(
        Latitude::literal(26.9124),
        Longitude::literal(75.7873),
        Altitude::literal(0.0),
    )
}

fn date(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::defined(Calendar::Gregorian, year, month, day)
}

/// The days the answer gives `key`, of whichever kind.
fn days_of(answer: &Observances, key: &str) -> Vec<(u8, u8)> {
    let lunar = answer
        .observances
        .iter()
        .filter(|found| found.rule == key)
        .map(|found| (found.day.month, found.day.day));
    let dated = answer
        .dated
        .iter()
        .filter(|found| found.rule == key)
        .map(|found| (found.day.month, found.day.day));
    lunar.chain(dated).collect()
}

/// Holds `year`'s notification to the pack: the days of each listed key
/// meet the print or are a named parting giving the days named, the fixed
/// days stand on their date, and the printed days stand, the Islamic ones
/// marked.
fn meets(year: i32) {
    let answer = Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .build()
        .unwrap()
        .almanac()
        .festivals(
            &date(year, 1, 1),
            &date(year, 12, 31),
            &jaipur(),
            UtcOffset::literal(5, 30, 0),
            &FestivalRequest::from(FestivalPack::IndiaRajasthan),
        )
        .unwrap()
        .value;
    let mut keys: Vec<&str> = LISTED
        .iter()
        .filter(|row| row.0 == year)
        .map(|row| row.1)
        .collect();
    keys.sort_unstable();
    keys.dedup();
    let mut parted: Vec<(&str, Vec<(u8, u8)>)> = keys
        .into_iter()
        .filter_map(|key| {
            let listed: Vec<(u8, u8)> = LISTED
                .iter()
                .filter(|row| row.0 == year && row.1 == key)
                .map(|row| row.2)
                .collect();
            let found = days_of(&answer, key);
            (found != listed).then_some((key, found))
        })
        .collect();
    let mut named: Vec<(&str, Vec<(u8, u8)>)> = PARTS
        .iter()
        .filter(|part| part.0 == year)
        .map(|&(_, key, days)| (key, days.to_vec()))
        .collect();
    parted.sort();
    named.sort();
    assert_eq!(parted, named, "{year}");
    for (key, day) in CIVIL {
        assert_eq!(days_of(&answer, key), [day], "{year} {key}");
    }
    let &(_, marked, unmarked) = PRINTED_DAYS.iter().find(|row| row.0 == year).unwrap();
    let moon = answer
        .added
        .iter()
        .filter(|added| added.published.subject_to == Some(SubjectTo::MoonSighting))
        .count();
    assert_eq!(moon, marked, "{year}");
    assert_eq!(answer.added.len(), marked + unmarked, "{year}");
}

#[test]
fn the_notification_for_2019_meets_the_pack() {
    meets(2019);
}

#[test]
fn the_notification_for_2020_meets_the_pack() {
    meets(2020);
}

#[test]
fn the_notification_for_2021_meets_the_pack() {
    meets(2021);
}

#[test]
fn the_notification_for_2022_meets_the_pack() {
    meets(2022);
}

#[test]
fn the_notification_for_2023_meets_the_pack() {
    meets(2023);
}

#[test]
fn the_notification_for_2024_meets_the_pack() {
    meets(2024);
}

#[test]
fn the_notification_for_2025_meets_the_pack() {
    meets(2025);
}

#[test]
fn the_notification_for_2026_meets_the_pack() {
    meets(2026);
}
