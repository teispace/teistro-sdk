//! The baseline engine's rashifal score, `BASELINE` and unsourced (C361).
//!
//! No text scores a rashifal: Phaladeepika ch. 26 says which transits are
//! good, obstructed or not good, and stops. The baseline turns a reading
//! into a number from 0 to 100, eight life areas, five key influences and
//! a sign's lucky elements. This module reproduces that formula for
//! formula, its double-counted overall area and its key influences that
//! always pass over Mars included, because a consumer of its numbers sees
//! them. It reads them over the SDK's own reading — Phaladeepika's tables,
//! the events found exactly, the reference day's panchanga — so where the
//! baseline's own tables or its event scan differ, the numbers differ, and
//! `rashifal-measured.md` counts by how much. One formula is the SDK's own:
//! an area's scale, which the baseline let fall to nothing on two grahas
//! (`area_score`, #531).

use serde::{Deserialize, Serialize};
use teistro_core::catalogue::{Direction, Graha, Rashi, Tithi, TithiClass, Vara, Yoga};
// The eight areas a score is split into, in the baseline's order
// (`LifeArea::ALL`), the colours it names lucky and the band a score falls
// in are catalogue kinds, so a reader names each in any locale
// (`life_area.CAREER`, `colour.RED`, `score_band.GOOD`).
pub use teistro_core::catalogue::{Colour, LifeArea, ScoreBand};
pub use teistro_core::settings::ScoreBands;
use teistro_gochar::hits::HitEvent;
use teistro_gochar::sade_sati::Phase;
use teistro_gochar::{GRAHAS, GocharReading, Verdict};

use crate::{EventFrom, PeriodEvent, RashiReading};

/// The period a score is weighed for, which sets the Moon's weight.
///
/// ```
/// use teistro_rashifal::Period;
///
/// assert_eq!(serde_json::to_value(Period::Weekly).unwrap(), "WEEKLY");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "BaselinePeriod"))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Period {
    /// A day: the Moon weighs 5.
    Daily,
    /// A week: the Moon weighs 2.
    Weekly,
    /// A month: the Moon weighs 1.
    Monthly,
    /// A year: the Moon weighs nothing and is left out.
    Yearly,
}

impl Period {
    /// The form of a `score_band` record that names a band for this
    /// period: `day`, `week`, `month` or `year` ("A week for care"), so a
    /// heading names the period its score was weighed for (SR-162).
    ///
    /// ```
    /// use teistro_rashifal::Period;
    ///
    /// assert_eq!(Period::Daily.band_form(), "day");
    /// assert_eq!(Period::Yearly.band_form(), "year");
    /// ```
    #[must_use]
    pub const fn band_form(self) -> &'static str {
        match self {
            Period::Daily => "day",
            Period::Weekly => "week",
            Period::Monthly => "month",
            Period::Yearly => "year",
        }
    }
}

/// What the baseline reads of the reference day's panchanga: the tithi
/// running at sunrise, the yoga running then, and how many of the five
/// muhurta yogas (Amrita Siddhi, Sarvartha Siddhi, Siddha, Dvipushkara,
/// Tripushkara) hold.
///
/// ```
/// # use teistro_core::catalogue::{Tithi, Yoga};
/// # use teistro_rashifal::baseline::Panchanga;
/// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
/// assert_eq!(panchanga.muhurta_yogas, 1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[cfg_attr(feature = "schema", schemars(rename = "RashifalPanchanga"))]
#[serde(rename_all = "camelCase")]
pub struct Panchanga {
    /// The tithi at sunrise.
    pub tithi: Tithi,
    /// The yoga at sunrise.
    pub yoga: Yoga,
    /// The muhurta yogas that hold, 0 to 5.
    pub muhurta_yogas: u8,
}

/// A sign's lucky elements, looked up by its lord: the same every day,
/// and the same for the two signs one graha rules.
///
/// ```
/// # use teistro_core::catalogue::{Graha, Rashi};
/// # use teistro_gochar::Transit;
/// # // Saturn in Pisces, the nodes opposite, the rest in Aries.
/// # let mut transits = [Transit::new(Rashi::Aries, 5.0); 9];
/// # transits[Graha::Saturn as usize] = Transit::new(Rashi::Pisces, 12.0);
/// # transits[Graha::Rahu as usize] = Transit::new(Rashi::Virgo, 3.0);
/// # transits[Graha::Ketu as usize] = Transit::new(Rashi::Pisces, 3.0);
/// # use teistro_rashifal::{RashifalRules, rashifal};
/// # let read = rashifal(&transits, &[], &RashifalRules::default());
/// # use teistro_core::catalogue::{Tithi, Yoga};
/// # use teistro_rashifal::baseline::Panchanga;
/// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
/// use teistro_core::catalogue::{Direction, Vara};
/// use teistro_rashifal::Period;
/// use teistro_rashifal::baseline::{Colour, ScoreBands, baseline_score};
///
/// // Aries's lord is Mars: red, 9, the south, Tuesday.
/// let lucky = baseline_score(&read[0], &[], &[false; 9], panchanga, Period::Daily, ScoreBands::DEFAULT).lucky;
/// assert_eq!((lucky.colour, lucky.number), (Colour::Red, 9));
/// assert_eq!((lucky.direction, lucky.day), (Direction::South, Vara::Mangalavara));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct LuckyElements {
    /// The colour.
    pub colour: Colour,
    /// The number, 1 to 9.
    pub number: u8,
    /// The direction.
    pub direction: Direction,
    /// The weekday.
    pub day: Vara,
}

/// One of the transits a score names as weighing most.
///
/// ```
/// # use teistro_core::catalogue::{Graha, Rashi};
/// # use teistro_gochar::Transit;
/// # // Saturn in Pisces, the nodes opposite, the rest in Aries.
/// # let mut transits = [Transit::new(Rashi::Aries, 5.0); 9];
/// # transits[Graha::Saturn as usize] = Transit::new(Rashi::Pisces, 12.0);
/// # transits[Graha::Rahu as usize] = Transit::new(Rashi::Virgo, 3.0);
/// # transits[Graha::Ketu as usize] = Transit::new(Rashi::Pisces, 3.0);
/// # use teistro_rashifal::{RashifalRules, rashifal};
/// # let read = rashifal(&transits, &[], &RashifalRules::default());
/// # use teistro_core::catalogue::{Tithi, Yoga};
/// # use teistro_rashifal::baseline::Panchanga;
/// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
/// use teistro_rashifal::Period;
/// use teistro_rashifal::baseline::{ScoreBands, baseline_score};
///
/// let score = baseline_score(&read[0], &[], &[false; 9], panchanga, Period::Daily, ScoreBands::DEFAULT);
/// assert!(score.key_influences.len() <= 5);
/// assert!(score.key_influences.iter().all(|influence| (1..=12).contains(&influence.house)));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct KeyInfluence {
    /// The graha.
    pub graha: Graha,
    /// Its house from the sign.
    pub house: u8,
    /// What its transit came to.
    pub verdict: Verdict,
}

/// The baseline's score of one sign's reading.
///
/// ```
/// # use teistro_core::catalogue::{Graha, Rashi};
/// # use teistro_gochar::Transit;
/// # // Saturn in Pisces, the nodes opposite, the rest in Aries.
/// # let mut transits = [Transit::new(Rashi::Aries, 5.0); 9];
/// # transits[Graha::Saturn as usize] = Transit::new(Rashi::Pisces, 12.0);
/// # transits[Graha::Rahu as usize] = Transit::new(Rashi::Virgo, 3.0);
/// # transits[Graha::Ketu as usize] = Transit::new(Rashi::Pisces, 3.0);
/// # use teistro_rashifal::{RashifalRules, rashifal};
/// # let read = rashifal(&transits, &[], &RashifalRules::default());
/// # use teistro_core::catalogue::{Tithi, Yoga};
/// # use teistro_rashifal::baseline::Panchanga;
/// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
/// use teistro_rashifal::Period;
/// use teistro_rashifal::baseline::{LifeArea, ScoreBands, baseline_score};
///
/// let score = baseline_score(&read[0], &[], &[false; 9], panchanga, Period::Weekly, ScoreBands::DEFAULT);
/// assert!(score.overall <= 100);
/// assert_eq!(score.areas.map(|(area, _)| area), LifeArea::ALL);
/// // Its band is the overall's under the thresholds it was scored with.
/// assert_eq!(score.band(), ScoreBands::DEFAULT.band(score.overall));
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct BaselineScore {
    /// The whole, 0 to 100.
    pub overall: u8,
    /// Each area, 0 to 100, in [`LifeArea::ALL`]'s order.
    pub areas: [(LifeArea, u8); 8],
    /// At most five transits, by weight.
    pub key_influences: Vec<KeyInfluence>,
    /// The sign's lucky elements.
    pub lucky: LuckyElements,
    /// The band `overall` falls in under the thresholds it was scored
    /// with, [`BaselineScore::band`]. Not a field a caller sets: it is
    /// read from `overall`, so it cannot disagree with it.
    band: ScoreBand,
    /// The period it was weighed for, [`BaselineScore::period`].
    period: Period,
}

impl BaselineScore {
    /// The band the overall score falls in, under the thresholds
    /// [`baseline_score`] was given: `rashifal.score_bands` through the
    /// façade (`03-design/rashifal.md`, "The score band").
    ///
    /// ```
    /// # use teistro_core::catalogue::{Graha, Rashi, Tithi, Yoga};
    /// # use teistro_gochar::Transit;
    /// # let transits = [Transit::new(Rashi::Aries, 5.0); 9];
    /// # use teistro_rashifal::{RashifalRules, rashifal};
    /// # let read = rashifal(&transits, &[], &RashifalRules::default());
    /// # use teistro_rashifal::baseline::Panchanga;
    /// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
    /// use teistro_rashifal::Period;
    /// use teistro_rashifal::baseline::{ScoreBands, baseline_score};
    ///
    /// let score = baseline_score(&read[0], &[], &[false; 9], panchanga, Period::Daily, ScoreBands::DEFAULT);
    /// assert_eq!(score.band(), ScoreBands::DEFAULT.band(score.overall));
    /// // It crosses with the score, beside `overall`.
    /// let json = serde_json::to_value(&score).unwrap();
    /// assert_eq!(json["band"], score.band().key());
    /// ```
    #[must_use]
    pub const fn band(&self) -> ScoreBand {
        self.band
    }

    /// The period it was weighed for.
    ///
    /// ```
    /// # use teistro_core::catalogue::{Rashi, Tithi, Yoga};
    /// # use teistro_gochar::Transit;
    /// # let transits = [Transit::new(Rashi::Aries, 5.0); 9];
    /// # use teistro_rashifal::{RashifalRules, rashifal};
    /// # let read = rashifal(&transits, &[], &RashifalRules::default());
    /// # use teistro_rashifal::baseline::Panchanga;
    /// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
    /// use teistro_rashifal::Period;
    /// use teistro_rashifal::baseline::{ScoreBands, baseline_score};
    ///
    /// let score = baseline_score(&read[0], &[], &[false; 9], panchanga, Period::Weekly, ScoreBands::DEFAULT);
    /// assert_eq!(score.period(), Period::Weekly);
    /// ```
    #[must_use]
    pub const fn period(&self) -> Period {
        self.period
    }

    /// The form of the band's `score_band` record that names it for this
    /// score's period ([`Period::band_form`]): read the band's entity and
    /// take this form for a heading ("A month for care").
    ///
    /// ```
    /// # use teistro_core::catalogue::{Rashi, Tithi, Yoga};
    /// # use teistro_gochar::Transit;
    /// # let transits = [Transit::new(Rashi::Aries, 5.0); 9];
    /// # use teistro_rashifal::{RashifalRules, rashifal};
    /// # let read = rashifal(&transits, &[], &RashifalRules::default());
    /// # use teistro_rashifal::baseline::Panchanga;
    /// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
    /// use teistro_rashifal::Period;
    /// use teistro_rashifal::baseline::{ScoreBands, baseline_score};
    ///
    /// let score = baseline_score(&read[0], &[], &[false; 9], panchanga, Period::Monthly, ScoreBands::DEFAULT);
    /// assert_eq!(score.band_form(), "month");
    /// assert_eq!(serde_json::to_value(&score).unwrap()["period"], "MONTHLY");
    /// ```
    #[must_use]
    pub const fn band_form(&self) -> &'static str {
        self.period.band_form()
    }
}

/// The order the baseline lists the grahas in, which breaks ties among the
/// key influences: the seven by their ephemeris numbers, then the nodes.
const ORDER: [Graha; 9] = [
    Graha::Sun,
    Graha::Moon,
    Graha::Mercury,
    Graha::Venus,
    Graha::Mars,
    Graha::Jupiter,
    Graha::Saturn,
    Graha::Rahu,
    Graha::Ketu,
];

/// A graha's weight for a period of the baseline's.
const fn weight(graha: Graha, period: Period) -> f64 {
    match graha {
        Graha::Jupiter | Graha::Saturn => 20.0,
        Graha::Rahu => 12.0,
        Graha::Ketu => 10.0,
        Graha::Sun | Graha::Mars => 8.0,
        Graha::Venus => 7.0,
        Graha::Mercury => 6.0,
        Graha::Moon => match period {
            Period::Daily => 5.0,
            Period::Weekly => 2.0,
            Period::Monthly => 1.0,
            Period::Yearly => 0.0,
        },
        _ => 0.0,
    }
}

/// What one transit adds to the score.
fn contribution(verdict: Verdict, retrograde: bool, weight: f64) -> f64 {
    match verdict {
        Verdict::Good => weight * if retrograde { 0.75 } else { 1.0 },
        Verdict::Obstructed => weight * 0.15,
        // Not good, v. 2's third verdict.
        _ => -weight * 0.6 * if retrograde { 1.25 } else { 1.0 },
    }
}

/// Saturn's standing's penalty: Sade Sati's three phases, and the 4th or
/// the 8th.
fn saturn_penalty(reading: &RashiReading) -> f64 {
    let phase = match reading.saturn.sade_sati {
        Some(Phase::Rising) => -8.0,
        Some(Phase::Peak) => -15.0,
        Some(Phase::Setting) => -5.0,
        None => 0.0,
    };
    let spell = if matches!(reading.saturn.house, 4 | 8) {
        -6.0
    } else {
        0.0
    };
    phase + spell
}

/// The panchanga's bonus: the tithi's class, the yoga's nature and two a
/// muhurta yoga.
fn panchanga_bonus(panchanga: Panchanga) -> f64 {
    let tithi = match panchanga.tithi.attributes().class {
        TithiClass::Nanda => 3.0,
        TithiClass::Bhadra => -2.0,
        TithiClass::Jaya => 2.0,
        TithiClass::Rikta => -3.0,
        _ => 4.0,
    };
    let yoga = match panchanga.yoga {
        Yoga::Vishkambha
        | Yoga::Atiganda
        | Yoga::Shoola
        | Yoga::Ganda
        | Yoga::Vyaghata
        | Yoga::Parigha => -2.0,
        Yoga::Vajra => 0.0,
        Yoga::Vyatipata | Yoga::Vaidhriti => -4.0,
        _ => 3.0,
    };
    tithi + yoga + 2.0 * f64::from(panchanga.muhurta_yogas)
}

/// The houses that feed each area besides the overall.
const fn areas_of(house: u8) -> &'static [LifeArea] {
    match house {
        1 => &[LifeArea::Health, LifeArea::Overall],
        2 => &[LifeArea::Finance, LifeArea::Family],
        3 => &[LifeArea::Education, LifeArea::Career],
        4 => &[LifeArea::Family, LifeArea::Overall],
        5 => &[LifeArea::Education, LifeArea::Relationships],
        6 => &[LifeArea::Health, LifeArea::Career],
        7 => &[LifeArea::Relationships],
        8 => &[LifeArea::Health, LifeArea::Spirituality],
        9 => &[LifeArea::Spirituality, LifeArea::Education],
        10 => &[LifeArea::Career],
        11 => &[LifeArea::Finance, LifeArea::Career],
        _ => &[LifeArea::Spirituality, LifeArea::Health],
    }
}

/// A sign's lucky elements, by its lord.
const fn lucky(lord: Graha) -> LuckyElements {
    let (colour, number, direction, day) = match lord {
        Graha::Mars => (Colour::Red, 9, Direction::South, Vara::Mangalavara),
        Graha::Venus => (Colour::White, 6, Direction::Southeast, Vara::Shukravara),
        Graha::Mercury => (Colour::Green, 5, Direction::North, Vara::Budhavara),
        Graha::Moon => (Colour::White, 2, Direction::Northwest, Vara::Somavara),
        Graha::Jupiter => (Colour::Yellow, 3, Direction::Northeast, Vara::Guruvara),
        Graha::Saturn => (Colour::Blue, 8, Direction::West, Vara::Shanivara),
        _ => (Colour::Orange, 1, Direction::East, Vara::Ravivara),
    };
    LuckyElements {
        colour,
        number,
        direction,
        day,
    }
}

/// A value mapped linearly from `[lo, hi]` onto 0 to 100 and clamped.
fn scaled(value: f64, lo: f64, hi: f64) -> f64 {
    if hi <= lo {
        return 50.0;
    }
    ((value - lo) / (hi - lo) * 100.0).clamp(0.0, 100.0)
}

/// An area's score: `value`, what the `of` of weight feeding it came to,
/// on a scale whose floor is that weight's own worst case (every graha not
/// good and retrograde, and Saturn's standing), so no reachable area is
/// clamped; then drawn towards the `overall` score as if a third of the
/// sky's weight `most` stood there beside it (#531).
///
/// The baseline's own floor left the retrograde factor out and let one or
/// two grahas carry an area to either end. An area is fed by at most the
/// whole sky, so it keeps at least a quarter of the overall's score: it
/// reads below 5 only under an overall below 20.
fn area_score(value: f64, of: f64, overall: f64, most: f64) -> f64 {
    let own = scaled(value, -0.6 * 1.25 * of - 6.3, of);
    let prior = most / 3.0;
    (own * of + overall * prior) / (of + prior)
}

/// A score rounded as the baseline rounds it, half up.
fn rounded(score: f64) -> u8 {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a score clamped to 0..=100"
    )]
    let whole = (score + 0.5).floor().clamp(0.0, 100.0) as u8;
    whole
}

/// The baseline's score of `reading` for `period`, with the period's
/// `scored` events counted from the reading's sign, each graha's motion
/// at the snapshot (`retrograde`, the Sun to Ketu: the mean nodes always
/// are) and the reference day's `panchanga`, its overall banded by
/// `bands`.
///
/// The events scored are the caller's, not `reading.events`: a period
/// scores C360's set, every graha but the Moon, whatever it reports, so
/// that asking to hear of an event never moves a score (C2331).
///
/// ```
/// # use teistro_core::catalogue::{Graha, Rashi};
/// # use teistro_gochar::Transit;
/// # // Saturn in Pisces, the nodes opposite, the rest in Aries.
/// # let mut transits = [Transit::new(Rashi::Aries, 5.0); 9];
/// # transits[Graha::Saturn as usize] = Transit::new(Rashi::Pisces, 12.0);
/// # transits[Graha::Rahu as usize] = Transit::new(Rashi::Virgo, 3.0);
/// # transits[Graha::Ketu as usize] = Transit::new(Rashi::Pisces, 3.0);
/// # use teistro_rashifal::{RashifalRules, rashifal};
/// # let read = rashifal(&transits, &[], &RashifalRules::default());
/// # use teistro_core::catalogue::{Tithi, Yoga};
/// # use teistro_rashifal::baseline::Panchanga;
/// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
/// use teistro_rashifal::Period;
/// use teistro_rashifal::baseline::{ScoreBand, ScoreBands, baseline_score};
///
/// // The same reading weighed for a day and for a year: the Moon counts
/// // for the one and not the other.
/// let day = baseline_score(&read[3], &[], &[false; 9], panchanga, Period::Daily, ScoreBands::DEFAULT);
/// let year = baseline_score(&read[3], &[], &[false; 9], panchanga, Period::Yearly, ScoreBands::DEFAULT);
/// assert!(day.overall <= 100 && year.overall <= 100);
/// assert_eq!(day.lucky, year.lucky);
/// // Thresholds of nought band every score excellent.
/// let lenient = baseline_score(&read[3], &[], &[false; 9], panchanga, Period::Daily, ScoreBands([2, 1, 0]));
/// assert_eq!(lenient.overall, day.overall);
/// assert!(day.overall < 2 || lenient.band() == ScoreBand::Excellent);
/// ```
#[must_use]
pub fn baseline_score(
    reading: &RashiReading,
    scored: &[PeriodEvent],
    retrograde: &[bool; 9],
    panchanga: Panchanga,
    period: Period,
    bands: ScoreBands,
) -> BaselineScore {
    let mut raw = 0.0;
    let mut most = 0.0;
    let mut area_raw = [0.0_f64; 8];
    let mut area_weight = [0.0_f64; 8];
    let mut weighed = Vec::new();
    for graha in ORDER {
        let Some(transit) = reading.gochar.grahas.get(graha as usize) else {
            continue;
        };
        let w = weight(graha, period);
        if w <= 0.0 {
            continue;
        }
        let moving_back = retrograde.get(graha as usize).copied().unwrap_or(false);
        let added = contribution(transit.verdict, moving_back, w);
        raw += added;
        most += w;
        for area in areas_of(transit.house).iter().chain(&[LifeArea::Overall]) {
            let at = *area as usize;
            if let (Some(sum), Some(of)) = (area_raw.get_mut(at), area_weight.get_mut(at)) {
                *sum += added;
                *of += w;
            }
        }
        if w >= 8.0 {
            weighed.push(KeyInfluence {
                graha,
                house: transit.house,
                verdict: transit.verdict,
            });
        }
    }
    let saturn = saturn_penalty(reading);
    let events: f64 = scored
        .iter()
        .map(|&event| EventFrom::counted(reading.rashi, event))
        .map(|from| {
            let w = weight(from.event.hit.graha, Period::Daily);
            match from.event.hit.event {
                HitEvent::SignIngress { .. } if from.good_house => 0.5 * w,
                HitEvent::SignIngress { .. } => -0.3 * w,
                HitEvent::Station { .. } => -0.15 * w,
                _ => 0.0,
            }
        })
        .sum();
    let adjusted = raw + saturn + panchanga_bonus(panchanga) + events;
    let overall = scaled(adjusted, -0.6 * most - 25.0, most + 10.0);
    let areas = LifeArea::ALL.map(|area| {
        let at = area as usize;
        let of = area_weight.get(at).copied().unwrap_or(0.0);
        let score = if of == 0.0 {
            overall
        } else {
            let sum = area_raw.get(at).copied().unwrap_or(0.0);
            area_score(sum + 0.3 * saturn, of, overall, most)
        };
        (area, rounded(score))
    });
    // A stable sort by the weights alone, the Moon's at a day's: ties keep
    // the baseline's order, which puts the Sun before Mars.
    weighed
        .sort_by(|a, b| weight(b.graha, Period::Daily).total_cmp(&weight(a.graha, Period::Daily)));
    weighed.truncate(5);
    let overall = rounded(overall);
    BaselineScore {
        overall,
        areas,
        key_influences: weighed,
        lucky: lucky(lord_of(reading.rashi)),
        band: bands.band(overall),
        period,
    }
}

impl BaselineScore {
    /// A year scored from its months (C2422): the overall and each area
    /// the mean of the months' scores, rounded half up as the baseline
    /// rounds, the band read from that overall under `bands`, so the
    /// year's word and its number are one; the key influences and the
    /// lucky elements are the year's own. No months leaves the year as it
    /// was scored.
    ///
    /// ```
    /// # use teistro_core::catalogue::Rashi;
    /// # use teistro_gochar::Transit;
    /// # use teistro_core::catalogue::{Tithi, Yoga};
    /// # use teistro_rashifal::baseline::Panchanga;
    /// # use teistro_rashifal::{RashifalRules, rashifal};
    /// # let read = rashifal(&[Transit::new(Rashi::Aries, 5.0); 9], &[], &RashifalRules::default());
    /// # let panchanga = Panchanga { tithi: Tithi::ShuklaPratipada, yoga: Yoga::Priti, muhurta_yogas: 1 };
    /// use teistro_rashifal::Period;
    /// use teistro_rashifal::baseline::{BaselineScore, ScoreBands, baseline_score};
    ///
    /// let score = |period| baseline_score(&read[0], &[], &[false; 9], panchanga, period, ScoreBands::DEFAULT);
    /// let month = score(Period::Monthly);
    /// let year = BaselineScore::of_months(score(Period::Yearly), &[month.clone(), month.clone()], ScoreBands::DEFAULT);
    /// // Two equal months make the year's number and word theirs.
    /// assert_eq!((year.overall, year.band(), year.areas), (month.overall, month.band(), month.areas));
    /// ```
    #[must_use]
    pub fn of_months(
        year: BaselineScore,
        months: &[BaselineScore],
        bands: ScoreBands,
    ) -> BaselineScore {
        let Some(count) = u32::try_from(months.len()).ok().filter(|n| *n > 0) else {
            return year;
        };
        // The mean of whole scores, rounded half up.
        let mean = |total: u32| u8::try_from((total * 2 + count) / (count * 2)).unwrap_or(100);
        let overall = mean(months.iter().map(|month| u32::from(month.overall)).sum());
        let areas = year.areas.map(|(area, _)| {
            let total = months
                .iter()
                .filter_map(|month| month.areas.iter().find(|(one, _)| *one == area))
                .map(|(_, score)| u32::from(*score))
                .sum();
            (area, mean(total))
        });
        BaselineScore {
            overall,
            areas,
            band: bands.band(overall),
            ..year
        }
    }
}

/// A sign's lord.
fn lord_of(rashi: Rashi) -> Graha {
    rashi.attributes().lord
}

/// The baseline engine's vedha table, the Sun to Ketu: Phaladeepika ch.
/// 26's but for Venus's 11th and 12th exchanged (D1) and the nodes' vedha,
/// which is Saturn's in the 3rd and 6th and the Sun's in the 10th and 11th
/// (D2).
const BASELINE_VEDHA: [&[(u8, u8)]; 9] = [
    &[(3, 9), (6, 12), (10, 4), (11, 5)],
    &[(1, 5), (3, 9), (6, 12), (7, 2), (10, 4), (11, 8)],
    &[(3, 12), (6, 9), (11, 5)],
    &[(2, 5), (4, 3), (6, 9), (8, 1), (10, 8), (11, 12)],
    &[(2, 12), (5, 4), (7, 3), (9, 10), (11, 8)],
    &[
        (1, 8),
        (2, 7),
        (3, 1),
        (4, 10),
        (5, 9),
        (8, 5),
        (9, 11),
        (11, 6),
        (12, 3),
    ],
    &[(3, 12), (6, 9), (11, 5)],
    &[(3, 12), (6, 9), (10, 4), (11, 5)],
    &[(3, 12), (6, 9), (10, 4), (11, 5)],
];

/// Whether `other` obstructs `graha` as the baseline engine reads it:
/// every graha but itself, the nodes and the Moon included, save the Sun
/// and the Moon each other, its one exemption (D3).
const fn baseline_obstructs(other: Graha, graha: Graha) -> bool {
    !matches!(
        (graha, other),
        (Graha::Sun, Graha::Moon) | (Graha::Moon, Graha::Sun)
    ) && other as usize != graha as usize
}

/// A reading re-judged by the baseline engine's own tables (D1 to D3),
/// `BASELINE`: the same houses, each good transit's vedha house and its
/// obstructors from `BASELINE_VEDHA` and `baseline_obstructs`. The
/// good houses are the text's, which the baseline's agree with. The
/// reading's `rules` are kept as they came and no longer describe its
/// verdicts.
///
/// ```
/// # use teistro_core::catalogue::{Graha, Rashi};
/// # use teistro_gochar::Transit;
/// # // Saturn in Pisces, the nodes opposite, the rest in Aries.
/// # let mut transits = [Transit::new(Rashi::Aries, 5.0); 9];
/// # transits[Graha::Saturn as usize] = Transit::new(Rashi::Pisces, 12.0);
/// # transits[Graha::Rahu as usize] = Transit::new(Rashi::Virgo, 3.0);
/// # transits[Graha::Ketu as usize] = Transit::new(Rashi::Pisces, 3.0);
/// # use teistro_rashifal::{RashifalRules, rashifal};
/// # let read = rashifal(&transits, &[], &RashifalRules::default());
/// use teistro_rashifal::baseline::baseline_gochar;
///
/// let judged = baseline_gochar(&read[0].gochar);
/// // The houses stand; only the vedha and the verdicts are read again.
/// for (text, baseline) in read[0].gochar.grahas.iter().zip(&judged.grahas) {
///     assert_eq!((text.house, text.good_house), (baseline.house, baseline.good_house));
/// }
/// ```
#[must_use]
pub fn baseline_gochar(reading: &GocharReading) -> GocharReading {
    let houses = reading.grahas.each_ref().map(|one| one.house);
    let mut judged = reading.clone();
    for one in &mut judged.grahas {
        let vedha = BASELINE_VEDHA
            .get(one.graha as usize)
            .and_then(|table| table.iter().find(|(good, _)| *good == one.house))
            .map(|(_, vedha)| *vedha);
        one.vedha_house = vedha;
        one.obstructed_by = vedha.map_or_else(Vec::new, |vedha| {
            GRAHAS
                .into_iter()
                .filter(|other| {
                    baseline_obstructs(*other, one.graha)
                        && houses.get(*other as usize) == Some(&vedha)
                })
                .collect()
        });
        one.verdict = match (one.good_house, one.obstructed_by.is_empty()) {
            (false, _) => Verdict::NotGood,
            (true, true) => Verdict::Good,
            (true, false) => Verdict::Obstructed,
        };
    }
    judged
}
