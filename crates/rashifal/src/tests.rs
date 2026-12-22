//! The rashifal against the gochar it is built from and the baseline's
//! formula, held to hand-computed cases.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::float_cmp,
    reason = "tests fail by panicking, index the twelve and compare exact sums"
)]

use teistro_core::catalogue::{Graha, Rashi, Tithi, Yoga};
use teistro_core::quantity::JulianDay;
use teistro_gochar::hits::{Hit, HitEvent, Motion};
use teistro_gochar::sade_sati::Phase;
use teistro_gochar::{Reference, Transit, Verdict, gochar};

use crate::baseline::{Colour, LifeArea, Panchanga, Period, ScoreBand, ScoreBands, baseline_score};
use crate::{PeriodEvent, RashiReading, RashifalRules, rashifal, reference_day};

fn rules() -> RashifalRules {
    RashifalRules::default()
}

/// A sky that can happen: the nodes opposite, Rahu in Libra, the rest
/// placed by `at`, Aries otherwise.
fn sky(at: &[(Graha, Rashi)]) -> [Transit; 9] {
    let mut transits = [Transit::new(Rashi::Aries, 15.0); 9];
    transits[Graha::Rahu as usize] = Transit::new(Rashi::Libra, 15.0);
    transits[Graha::Ketu as usize] = Transit::new(Rashi::Aries, 15.0);
    for &(graha, sign) in at {
        transits[graha as usize] = Transit::new(sign, 15.0);
    }
    transits
}

fn ingress(graha: Graha, into: Rashi) -> PeriodEvent {
    PeriodEvent {
        hit: Hit {
            instant: JulianDay::literal(2_460_676.5),
            graha,
            event: HitEvent::SignIngress {
                into,
                motion: Motion::Direct,
            },
        },
        sign: into,
    }
}

const QUIET: Panchanga = Panchanga {
    tithi: Tithi::KrishnaDvitiya,
    yoga: Yoga::Vajra,
    muhurta_yogas: 0,
};

#[test]
fn each_sign_reads_the_gochar_from_itself() {
    let transits = sky(&[
        (Graha::Saturn, Rashi::Pisces),
        (Graha::Jupiter, Rashi::Gemini),
    ]);
    let rules = rules();
    for read in rashifal(&transits, &[], &rules) {
        assert_eq!(
            read.gochar,
            gochar(Reference::moon(read.rashi), &transits, rules.gochar)
        );
    }
}

#[test]
fn saturn_reads_its_phase_and_its_spells() {
    let read = rashifal(&sky(&[(Graha::Saturn, Rashi::Pisces)]), &[], &rules());
    let by = |rashi: Rashi| read[rashi as usize].saturn;
    assert_eq!(by(Rashi::Aries).sade_sati, Some(Phase::Rising));
    assert_eq!(by(Rashi::Pisces).sade_sati, Some(Phase::Peak));
    assert_eq!(by(Rashi::Aquarius).sade_sati, Some(Phase::Setting));
    // Pisces is the 4th from Sagittarius and the 8th from Leo.
    assert!(by(Rashi::Sagittarius).spell && by(Rashi::Leo).spell);
    assert!(!by(Rashi::Libra).spell && by(Rashi::Libra).sade_sati.is_none());
    // A spell is the rules' to name (C149).
    let seventh = RashifalRules {
        spells: vec![7],
        ..rules()
    };
    let read = rashifal(&sky(&[(Graha::Saturn, Rashi::Pisces)]), &[], &seventh);
    assert!(read[Rashi::Virgo as usize].saturn.spell);
    assert!(!read[Rashi::Leo as usize].saturn.spell);
}

#[test]
fn an_event_is_counted_from_every_sign() {
    let events = [ingress(Graha::Jupiter, Rashi::Cancer)];
    let read = rashifal(&sky(&[]), &events, &rules());
    let houses: Vec<u8> = read.iter().map(|one| one.events[0].house).collect();
    assert_eq!(houses, [4, 3, 2, 1, 12, 11, 10, 9, 8, 7, 6, 5]);
    // Jupiter is good in the 2nd, 5th, 7th, 9th and 11th (v. 2).
    let good: Vec<u8> = read
        .iter()
        .filter(|one| one.events[0].good_house)
        .map(|one| one.events[0].house)
        .collect();
    assert_eq!(good, [2, 11, 9, 7, 5]);
}

/// C2331: a score counts the events it is given, from the reading's own
/// sign, and not the events the reading reports.
#[test]
fn a_score_counts_the_events_it_is_given_not_those_reported() {
    let jupiter = ingress(Graha::Jupiter, Rashi::Cancer);
    let moon = ingress(Graha::Moon, Rashi::Taurus);
    let quiet = &rashifal(&sky(&[]), &[], &rules())[0];
    let reporting = &rashifal(&sky(&[]), &[jupiter, moon], &rules())[0];
    let score = |read: &RashiReading, scored: &[PeriodEvent]| {
        baseline_score(
            read,
            scored,
            &[false; 9],
            QUIET,
            Period::Daily,
            ScoreBands::DEFAULT,
        )
    };
    // The same events scored give the same score whatever is reported.
    assert_eq!(score(quiet, &[jupiter]), score(reporting, &[jupiter]));
    assert_eq!(score(quiet, &[]), score(reporting, &[]));
    // Jupiter entering Cancer, the 4th from Aries, which v. 2 does not
    // make good: −0.3 of a day's weight of 20, six on a span of 188.6.
    assert!(score(quiet, &[jupiter]).overall < score(quiet, &[]).overall);
}

#[test]
fn the_reference_day_is_the_middle_one() {
    for (days, offset) in [
        (1, 0),
        (7, 3),
        (28, 13),
        (29, 14),
        (30, 14),
        (31, 15),
        (365, 182),
        (366, 182),
    ] {
        assert_eq!(reference_day(days), offset, "{days} days");
    }
}

#[test]
fn the_baseline_scores_an_all_good_day_by_hand() {
    // From Aries: the Sun, Mars and Saturn in the 3rd, the Moon in the
    // 1st, Mercury in the 2nd, Jupiter in the 2nd, Venus in the 1st, Rahu
    // in the 3rd with Ketu opposite in the 9th.
    let transits = sky(&[
        (Graha::Sun, Rashi::Gemini),
        (Graha::Mars, Rashi::Gemini),
        (Graha::Saturn, Rashi::Gemini),
        (Graha::Moon, Rashi::Aries),
        (Graha::Mercury, Rashi::Taurus),
        (Graha::Jupiter, Rashi::Taurus),
        (Graha::Venus, Rashi::Aries),
        (Graha::Rahu, Rashi::Gemini),
        (Graha::Ketu, Rashi::Sagittarius),
    ]);
    let read = &rashifal(&transits, &[], &rules())[0];
    let verdicts: Vec<Verdict> = read.gochar.grahas.iter().map(|one| one.verdict).collect();
    // Ketu in the 9th is not good; every other transit is good and
    // nothing stands in its vedha house but where the verses exempt it.
    assert_eq!(verdicts[8], Verdict::NotGood);
    let mut retrograde = [false; 9];
    retrograde[7] = true;
    retrograde[8] = true;
    let score = baseline_score(
        read,
        &[],
        &retrograde,
        QUIET,
        Period::Daily,
        ScoreBands::DEFAULT,
    );
    // Re-derived from the formula: each verdict's contribution, a quiet
    // panchanga's -2 (bhadra) + 0 (Vajra), no events, no Saturn penalty.
    let raw: f64 = read
        .gochar
        .grahas
        .iter()
        .zip(retrograde)
        .map(|(one, back)| {
            let w = [8.0, 5.0, 8.0, 6.0, 20.0, 7.0, 20.0, 12.0, 10.0][one.graha as usize];
            match one.verdict {
                Verdict::Good => w * if back { 0.75 } else { 1.0 },
                Verdict::Obstructed => w * 0.15,
                _ => -w * 0.6 * if back { 1.25 } else { 1.0 },
            }
        })
        .sum();
    let expected = ((raw - 2.0 + 82.6) / 188.6 * 100.0 + 0.5).floor();
    assert_eq!(f64::from(score.overall), expected);
    // Every graha of weight 8 or more is named, and Mars, tied with the
    // Sun, is the one the cut drops.
    let named: Vec<Graha> = score.key_influences.iter().map(|one| one.graha).collect();
    assert_eq!(
        named,
        [
            Graha::Jupiter,
            Graha::Saturn,
            Graha::Rahu,
            Graha::Ketu,
            Graha::Sun
        ]
    );
}

#[test]
fn the_baseline_counts_the_first_and_fourth_twice_in_the_whole() {
    // Everything in Aries, the 1st from Aries, but the nodes.
    let read = &rashifal(&sky(&[]), &[], &rules())[0];
    let score = baseline_score(
        read,
        &[],
        &[false; 9],
        QUIET,
        Period::Yearly,
        ScoreBands::DEFAULT,
    );
    let area = |which: LifeArea| score.areas.iter().find(|(one, _)| *one == which).unwrap().1;
    // Finance (the 2nd and the 11th) holds no transit and takes the whole.
    assert_eq!(area(LifeArea::Finance), score.overall);
    // The overall area is fed by the 1st twice and differs from the score.
    assert_ne!(area(LifeArea::Overall), score.overall);
}

#[test]
fn sade_sati_at_its_peak_lowers_the_score() {
    let calm = &rashifal(&sky(&[(Graha::Saturn, Rashi::Leo)]), &[], &rules())[0];
    let peak = &rashifal(&sky(&[(Graha::Saturn, Rashi::Aries)]), &[], &rules())[0];
    let score = |read| {
        baseline_score(
            read,
            &[],
            &[false; 9],
            QUIET,
            Period::Daily,
            ScoreBands::DEFAULT,
        )
        .overall
    };
    assert!(score(peak) < score(calm));
}

#[test]
fn the_baselines_tables_depart_where_its_report_says() {
    use crate::baseline::baseline_gochar;
    let rules = RashifalRules::default();
    let from_aries = |at: &[(Graha, Rashi)]| {
        let text = rashifal(&sky(at), &[], &rules)[0].gochar.clone();
        let baseline = baseline_gochar(&text);
        (text, baseline)
    };
    let verdict = |reading: &teistro_gochar::GocharReading, graha: Graha| {
        reading.grahas[graha as usize].verdict
    };
    // D1: Venus in the 11th; Mars in the 3rd obstructs it by the text,
    // in the 6th by the baseline.
    let (text, baseline) = from_aries(&[
        (Graha::Venus, Rashi::Aquarius),
        (Graha::Mars, Rashi::Gemini),
    ]);
    assert_eq!(verdict(&text, Graha::Venus), Verdict::Obstructed);
    assert_eq!(verdict(&baseline, Graha::Venus), Verdict::Good);
    // D3: the Sun in the 11th and Saturn in its vedha 5th; the text spares
    // father and son, the baseline does not.
    let (text, baseline) = from_aries(&[
        (Graha::Sun, Rashi::Aquarius),
        (Graha::Saturn, Rashi::Leo),
        (Graha::Moon, Rashi::Taurus),
        (Graha::Mercury, Rashi::Taurus),
        (Graha::Venus, Rashi::Taurus),
        (Graha::Mars, Rashi::Taurus),
        (Graha::Jupiter, Rashi::Taurus),
    ]);
    assert_eq!(verdict(&text, Graha::Sun), Verdict::Good);
    assert_eq!(verdict(&baseline, Graha::Sun), Verdict::Obstructed);
    // D2: Rahu in the 3rd; by the Sun's vedha the 9th obstructs it, by the
    // baseline's the 12th.
    let (text, baseline) = from_aries(&[
        (Graha::Rahu, Rashi::Gemini),
        (Graha::Ketu, Rashi::Sagittarius),
        (Graha::Mars, Rashi::Pisces),
    ]);
    assert_eq!(text.grahas[Graha::Rahu as usize].vedha_house, Some(9));
    assert_eq!(baseline.grahas[Graha::Rahu as usize].vedha_house, Some(12));
    assert_eq!(verdict(&baseline, Graha::Rahu), Verdict::Obstructed);
    // The houses, and so the good houses, are the text's.
    for (ours, theirs) in text.grahas.iter().zip(&baseline.grahas) {
        assert_eq!(
            (ours.house, ours.good_house),
            (theirs.house, theirs.good_house)
        );
    }
}

/// Every band edge under a set of thresholds: each threshold is its band's
/// lowest score, one less is the band below, and 0 and 100 the ends.
fn holds_edges(bands: ScoreBands) {
    let [excellent, good, mixed] = bands.0;
    for (score, band) in [
        (100, ScoreBand::Excellent),
        (excellent, ScoreBand::Excellent),
        (excellent - 1, ScoreBand::Good),
        (good, ScoreBand::Good),
        (good - 1, ScoreBand::Mixed),
        (mixed, ScoreBand::Mixed),
        (
            0,
            if mixed == 0 {
                ScoreBand::Mixed
            } else {
                ScoreBand::Care
            },
        ),
    ] {
        assert_eq!(bands.band(score), band, "{score} under {bands:?}");
    }
    if mixed > 0 {
        assert_eq!(bands.band(mixed - 1), ScoreBand::Care, "{bands:?}");
    }
}

#[test]
fn a_score_is_banded_at_each_threshold() {
    // Tithipatra's 75, 50 and 30: 75 and 74, 50 and 49, 30 and 29.
    holds_edges(ScoreBands::DEFAULT);
    let bands = ScoreBands::DEFAULT;
    assert_eq!(
        [75, 74, 50, 49, 30, 29, 0, 100].map(|score| bands.band(score)),
        [
            ScoreBand::Excellent,
            ScoreBand::Good,
            ScoreBand::Good,
            ScoreBand::Mixed,
            ScoreBand::Mixed,
            ScoreBand::Care,
            ScoreBand::Care,
            ScoreBand::Excellent,
        ]
    );
    // Thresholds of a caller's own, the extremes among them.
    for custom in [[90, 60, 40], [100, 99, 1], [3, 2, 0], [51, 50, 49]] {
        holds_edges(ScoreBands(custom));
    }
}

#[test]
fn a_score_carries_the_band_of_its_overall_under_the_thresholds_given() {
    let read = &rashifal(&sky(&[]), &[], &rules())[0];
    let score = |bands| baseline_score(read, &[], &[false; 9], QUIET, Period::Daily, bands);
    let default = score(ScoreBands::DEFAULT);
    assert_eq!(default.band(), ScoreBands::DEFAULT.band(default.overall));
    // Thresholds at and just above the score move the band, not the score.
    let at = default.overall.min(98);
    let raised = score(ScoreBands([at + 2, at + 1, at]));
    assert_eq!(raised.overall, default.overall);
    assert_eq!(
        raised.band(),
        ScoreBands([at + 2, at + 1, at]).band(raised.overall)
    );
    let json = serde_json::to_value(&default).unwrap();
    assert_eq!(json["band"], default.band().key());
}

/// The catalogue kinds hold every value the baseline computes, in its
/// order, and spell each as the score's JSON did before they were kinds:
/// a table checking itself against the code that fills it.
#[test]
fn the_catalogue_kinds_are_the_values_the_baseline_computes() {
    // Every area a score names, in `LifeArea::ALL`'s order, as the
    // baseline lists them.
    let read = &rashifal(&sky(&[]), &[], &rules())[0];
    let score = baseline_score(
        read,
        &[],
        &[false; 9],
        QUIET,
        Period::Weekly,
        ScoreBands::DEFAULT,
    );
    assert_eq!(score.areas.map(|(area, _)| area), LifeArea::ALL);
    assert_eq!(
        LifeArea::ALL.map(|area| serde_json::to_value(area).unwrap()),
        [
            "OVERALL",
            "CAREER",
            "FINANCE",
            "HEALTH",
            "RELATIONSHIPS",
            "FAMILY",
            "EDUCATION",
            "SPIRITUALITY"
        ]
        .map(serde_json::Value::from)
    );
    // Every colour some sign's lord is lucky with, and no colour unused.
    let colours: std::collections::BTreeSet<Colour> = rashifal(&sky(&[]), &[], &rules())
        .iter()
        .map(|read| {
            baseline_score(
                read,
                &[],
                &[false; 9],
                QUIET,
                Period::Daily,
                ScoreBands::DEFAULT,
            )
            .lucky
            .colour
        })
        .collect();
    assert_eq!(colours.into_iter().collect::<Vec<_>>(), Colour::ALL);
    assert_eq!(
        Colour::ALL.map(|colour| serde_json::to_value(colour).unwrap()),
        ["RED", "WHITE", "GREEN", "ORANGE", "YELLOW", "BLUE"].map(serde_json::Value::from)
    );
    // Every verdict the gochar reaches, and its spelling: NOT_GOOD keeps 2.
    let mut seen = std::collections::BTreeSet::new();
    for sign in Rashi::ALL {
        for read in rashifal(&sky(&[(Graha::Saturn, sign)]), &[], &rules()) {
            seen.extend(read.gochar.grahas.iter().map(|one| one.verdict));
        }
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), Verdict::ALL);
    assert_eq!(
        Verdict::ALL.map(|verdict| (verdict.id(), serde_json::to_value(verdict).unwrap())),
        [(0, "GOOD"), (1, "OBSTRUCTED"), (2, "NOT_GOOD")]
            .map(|(id, key)| (id, serde_json::Value::from(key)))
    );
    // Every band some score reaches under the default thresholds.
    let bands: std::collections::BTreeSet<ScoreBand> = (0..=100)
        .map(|score| ScoreBands::DEFAULT.band(score))
        .collect();
    assert_eq!(bands.into_iter().collect::<Vec<_>>(), ScoreBand::ALL);
}

#[test]
fn an_area_two_unfavourable_grahas_feed_is_not_pinned_to_its_floor() {
    // #531's sky, from Aries: the Sun in the 8th and Saturn, retrograde,
    // in the 12th feed health alone, and both are not good.
    let sky = sky(&[
        (Graha::Sun, Rashi::Scorpio),
        (Graha::Saturn, Rashi::Pisces),
        (Graha::Moon, Rashi::Taurus),
        (Graha::Mars, Rashi::Gemini),
        (Graha::Mercury, Rashi::Libra),
        (Graha::Venus, Rashi::Libra),
        (Graha::Jupiter, Rashi::Leo),
        (Graha::Rahu, Rashi::Aquarius),
        (Graha::Ketu, Rashi::Leo),
    ]);
    let read = &rashifal(&sky, &[], &rules())[0];
    let mut back = [false; 9];
    back[Graha::Saturn as usize] = true;
    let score = baseline_score(read, &[], &back, QUIET, Period::Weekly, ScoreBands::DEFAULT);
    let health = score.areas[LifeArea::Health as usize];
    assert_eq!(health.0, LifeArea::Health);
    assert!(
        health.1 < score.overall,
        "two bad transits lower it: {health:?}"
    );
    assert!(health.1 >= 15, "but not to nothing: {health:?}");
}

#[test]
fn no_area_falls_below_a_quarter_of_the_whole() {
    // Every place of the slow grahas and the Sun, the rest beside the Sun,
    // everything retrograde that can be: the reachable worst cases.
    let mut back = [true; 9];
    back[Graha::Sun as usize] = false;
    back[Graha::Moon as usize] = false;
    for sun in Rashi::ALL {
        for saturn in Rashi::ALL {
            for rahu in Rashi::ALL {
                let sky = sky(&[
                    (Graha::Sun, sun),
                    (Graha::Moon, sun),
                    (Graha::Mars, saturn),
                    (Graha::Mercury, sun),
                    (Graha::Venus, sun),
                    (Graha::Jupiter, saturn),
                    (Graha::Saturn, saturn),
                    (Graha::Rahu, rahu),
                    (Graha::Ketu, Rashi::ALL[(rahu as usize + 6) % 12]),
                ]);
                for read in &rashifal(&sky, &[], &rules()) {
                    for period in [Period::Daily, Period::Weekly, Period::Yearly] {
                        let score =
                            baseline_score(read, &[], &back, QUIET, period, ScoreBands::DEFAULT);
                        for (area, value) in score.areas {
                            assert!(
                                value + 1 >= score.overall / 4,
                                "{area:?} {value} under {}",
                                score.overall
                            );
                            assert!(value >= 5 || score.overall < 20, "{area:?} {value}");
                        }
                    }
                }
            }
        }
    }
}
