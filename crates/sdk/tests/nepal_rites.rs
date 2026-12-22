//! Which of the year's periods each rite heeds by Nepal's practice (#529):
//! `MuhurtaRite`'s `nepal_barred` and `nepal_kept`, held to every published
//! list of the rites' days. It needs no `muhurta` feature: the periods are
//! `almanac.blackouts`'s.

#![allow(
    clippy::unwrap_used,
    clippy::cast_precision_loss,
    reason = "a test fails by panicking and counts days"
)]

use teistro::catalogue::{BlackoutKind, Calendar, MuhurtaRite};
use teistro::{CalendarDate, Context, Ephemeris, UtcOffset};
use teistro_calendar::CalendarSystem as _;

/// One list: its Bikram Sambat year, its rite, and by month its days.
type List = (i32, MuhurtaRite, &'static [(u8, &'static [u8])]);

/// The committee's VS 2083 muhurta sheet and the Surya Panchanga's VS 2082
/// lists, which its preface says the committee decided. A row whose
/// printed weekday is not its date's contradicts itself and is left out
/// (six, listed in `saait-measured.md`).
const LISTS: &[List] = &[
    (
        2083,
        MuhurtaRite::Upanayana,
        &[
            (1, &[20, 21, 23]),
            (3, &[10]),
            (10, &[25]),
            (11, &[10, 13, 26]),
            (12, &[3, 10, 25, 28]),
        ],
    ),
    (
        2083,
        MuhurtaRite::Vivaha,
        &[
            (1, &[7, 8, 22, 23, 24, 25, 30, 31]),
            (3, &[9, 13, 17, 18, 23]),
            (8, &[9, 10, 16, 17, 19, 24, 25, 26]),
            (10, &[4, 12, 15, 19, 20, 27]),
            (11, &[3, 4, 11, 12, 15, 16, 17, 18, 20, 25, 26, 30]),
        ],
    ),
    (
        2083,
        MuhurtaRite::Annaprashana,
        &[
            (1, &[7, 10, 21]),
            (2, &[4, 7, 22]),
            (3, &[3, 10, 17, 18]),
            (4, &[4, 8, 15, 18, 20]),
            (5, &[1, 3, 10, 29]),
            (6, &[5, 26]),
            (7, &[13, 30]),
            (8, &[10, 17]),
            (9, &[1, 15]),
            (10, &[15]),
            (11, &[7, 13, 26]),
            (12, &[3, 10, 18, 25]),
        ],
    ),
    (2083, MuhurtaRite::Navanna, &[(8, &[6, 10, 20])]),
    (2083, MuhurtaRite::GrihaPravesha, &[(1, &[31]), (11, &[20])]),
    (
        2083,
        MuhurtaRite::Griharambha,
        &[
            (1, &[21]),
            (8, &[5, 9, 10]),
            (9, &[1, 4, 11]),
            (11, &[7, 13]),
        ],
    ),
    (
        2083,
        MuhurtaRite::DhanyaChhedana,
        &[(5, &[28]), (6, &[2, 5]), (7, &[26, 29]), (8, &[3, 10])],
    ),
    (
        2083,
        MuhurtaRite::Vipani,
        &[
            (1, &[7, 21, 25, 31]),
            (3, &[10, 13, 18]),
            (5, &[1, 4, 14, 16, 19, 28, 29]),
            (6, &[1, 5]),
            (7, &[15, 16, 19, 29]),
            (8, &[5, 6, 9, 10, 13, 17, 19, 26]),
            (9, &[4, 11, 15, 25]),
            (10, &[9, 14, 29]),
            (11, &[7, 13, 20, 26]),
            (12, &[4, 10, 18, 25, 28, 29]),
        ],
    ),
    (
        2083,
        MuhurtaRite::Rudri,
        &[
            (
                1,
                &[
                    1, 2, 6, 9, 10, 12, 15, 16, 17, 19, 22, 23, 24, 25, 27, 30, 31,
                ],
            ),
            (2, &[1]),
            (
                3,
                &[5, 6, 7, 9, 12, 13, 14, 16, 17, 20, 21, 22, 24, 26, 27, 28],
            ),
            (4, &[29]),
            (
                5,
                &[1, 2, 3, 5, 8, 9, 10, 11, 13, 16, 17, 19, 22, 23, 24, 28, 31],
            ),
            (6, &[1, 2, 4, 7, 8, 9]),
            (7, &[16, 19, 28, 29, 30]),
            (8, &[2, 5, 6, 7, 9, 12, 13, 14, 15, 18, 19, 20, 25, 28, 29]),
            (9, &[1, 3, 6, 7, 8, 12, 13, 14, 16, 19, 20, 21, 25, 29, 30]),
            (
                10,
                &[1, 3, 5, 6, 7, 9, 12, 13, 14, 16, 19, 20, 21, 25, 28, 29],
            ),
            (
                11,
                &[1, 3, 6, 7, 8, 9, 12, 13, 14, 16, 19, 20, 21, 22, 26, 29, 30],
            ),
            (
                12,
                &[1, 5, 6, 7, 9, 12, 13, 14, 16, 19, 20, 21, 25, 28, 29, 30],
            ),
        ],
    ),
    (
        2083,
        MuhurtaRite::AgniKarya,
        &[
            (1, &[1, 3, 6, 8, 11, 13, 15, 17, 19, 20, 22, 23, 25, 28, 30]),
            (2, &[1]),
            (3, &[3, 5, 8, 10, 12, 14, 16, 18, 20, 22, 24, 27]),
            (4, &[28, 30]),
            (
                5,
                &[1, 3, 5, 8, 9, 11, 13, 14, 16, 18, 20, 21, 23, 25, 28, 30],
            ),
            (6, &[1, 3, 4, 6, 8, 10, 25]),
            (7, &[15, 17, 19, 27, 29]),
            (8, &[1, 3, 5, 6, 8, 10, 12, 14, 15, 17, 19, 21, 24, 26, 28]),
            (9, &[1, 3, 6, 8, 10, 13, 15, 17, 19, 21, 24, 28, 30]),
            (10, &[2, 3, 5, 7, 9, 10, 12, 14, 16, 18, 20, 22, 24, 26, 28]),
            (
                11,
                &[1, 3, 5, 7, 10, 12, 14, 17, 19, 20, 22, 23, 26, 28, 30],
            ),
            (
                12,
                &[2, 3, 5, 7, 9, 11, 13, 14, 16, 18, 20, 22, 25, 27, 28, 30],
            ),
        ],
    ),
    (
        2082,
        MuhurtaRite::Griharambha,
        &[(4, &[26]), (7, &[21]), (8, &[11, 19, 20]), (11, &[14])],
    ),
    (
        2082,
        MuhurtaRite::GrihaPravesha,
        &[(10, &[28]), (11, &[14, 30])],
    ),
    (
        2082,
        MuhurtaRite::Vipani,
        &[
            (1, &[7, 8, 17]),
            (2, &[4, 14, 17]),
            (3, &[27, 28]),
            (4, &[5, 29]),
            (5, &[9, 15]),
            (6, &[11, 25, 26]),
            (7, &[7, 17, 21, 29, 30]),
            (8, &[14, 19, 20]),
            (10, &[24, 28]),
            (11, &[14, 30]),
            (12, &[6, 11, 14, 27, 28]),
        ],
    ),
];

/// The periods the lists are read against.
const PERIODS: [BlackoutKind; 4] = [
    BlackoutKind::Chaturmas,
    BlackoutKind::AdhikaMasa,
    BlackoutKind::Kharmas,
    BlackoutKind::PitruPaksha,
];

/// How likely days set without heeding a period may be to all miss it, for
/// their missing it to be read as the practice.
const BY_CHANCE: f64 = 0.05;

/// How near a period's end a day settles nothing, in days: whether a list
/// counts the day a period opens on as in it is not known.
const EDGE: f64 = 1.0;

/// A day's 06:00 in Nepal, about its sunrise, as a Julian day.
fn morning(year: i32, month: u8, day: u8) -> f64 {
    let date = CalendarDate::defined(Calendar::BikramSambat, year, month, day);
    let fixed = teistro_calendar::BikramSambat::shipped()
        .fixed_of(&date)
        .unwrap();
    fixed.get() as f64 + 1_721_424.5 + 0.25 / 24.0
}

/// The spans of `kind` over a Bikram Sambat year, and the year's length.
fn spans(sdk: &Context, year: i32, kind: BlackoutKind) -> (Vec<(f64, f64)>, f64) {
    let bs = |month, day| CalendarDate::defined(Calendar::BikramSambat, year, month, day);
    // Every Chaitra has a 30th in the years the lists are of.
    let found = sdk
        .almanac()
        .blackouts(
            &bs(1, 1),
            &bs(12, 30),
            UtcOffset::literal(5, 45, 0),
            &[kind],
        )
        .unwrap()
        .value;
    let length = morning(year, 12, 30) - morning(year, 1, 1) + 1.0;
    let spans = found
        .iter()
        .map(|b| (b.at.from.get(), b.at.to.get()))
        .collect();
    (spans, length)
}

#[test]
fn each_rite_heeds_the_periods_the_published_lists_leave_empty() {
    let sdk = Context::builder()
        .profile("nepali-committee")
        .ephemeris([Ephemeris::SuryaSiddhanta])
        .build()
        .unwrap();
    let mut wrong = Vec::new();
    for rite in MuhurtaRite::ALL {
        let (mut barred, mut kept) = (Vec::new(), Vec::new());
        for kind in PERIODS {
            let (mut inside, mut well_inside, mut chance) = (0, 0, 1.0_f64);
            for (year, _, months) in LISTS.iter().filter(|(_, of, _)| *of == rite) {
                let (spans, length) = spans(&sdk, *year, kind);
                let share = spans.iter().map(|(from, to)| to - from).sum::<f64>() / length;
                for (month, days) in *months {
                    for day in *days {
                        let at = morning(*year, *month, *day);
                        if let Some((from, to)) =
                            spans.iter().find(|(from, to)| *from <= at && at < *to)
                        {
                            inside += 1;
                            well_inside += i32::from(at - from >= EDGE && to - at >= EDGE);
                        }
                        chance *= 1.0 - share;
                    }
                }
            }
            if well_inside > 0 {
                kept.push(kind);
            } else if inside == 0 && chance < BY_CHANCE {
                barred.push(kind);
            }
        }
        let row = rite.attributes();
        if row.nepal_barred != barred || row.nepal_kept != kept {
            wrong.push(format!("{rite}: barred {barred:?}, kept {kept:?}"));
        }
    }
    assert!(wrong.is_empty(), "the lists say:\n{}", wrong.join("\n"));
}
