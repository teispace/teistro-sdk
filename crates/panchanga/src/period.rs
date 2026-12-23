//! The periods of a day: three inauspicious eighths, sixteen choghadiya,
//! twenty-four horas and thirty muhurtas.
//!
//! Not one of them divides a clock hour. Each is an equal division of the
//! daylight or of the night, so a period's length changes with the season
//! and the latitude, and the corpus reproduces every one of them exactly
//! (`03-design/panchanga-day-conventions.md` §3). So there is one divider
//! — [`teistro_core::interval::Interval::divided`] — and this module is
//! the tables that say which part is which.
//!
//! The choghadiya is the surprise. It is normally printed as a grid of
//! fifty-six names; it is not a grid. The lord of the *k*th eighth of the
//! daylight is the lord of the *k*th hora — the vara's lord walked five
//! weekdays on per part, which `time::hora::lord_of` already computes —
//! and the night's walk starts four weekdays on from the vara and steps
//! four. Measured over 1320 horas and 880 choghadiya with no exceptions
//! (§4). So the whole of it is one seven-row table over a function the
//! SDK already has.

use serde::{Deserialize, Serialize};
use teistro_core::catalogue::{
    Choghadiya, Gowri, Graha, Kaala, MuhurtaName, PeriodNature, Vara, Vela,
};
use teistro_core::error::Error;
use teistro_core::interval::Interval;
use teistro_core::quantity::{JulianDay, Utc};
use teistro_core::settings::{DurmuhurtaTable, GodhuliSpan};
use teistro_time::ghati::Reckoning;

/// The eighths an inauspicious period may take.
const EIGHTHS: u16 = 8;
/// The muhurtas each half of a day holds.
const MUHURTAS_PER_HALF: u16 = 15;
/// Which muhurta of the daylight Abhijit is, counted from zero.
const ABHIJIT_MUHURTA: u16 = 7;
/// Which muhurta of the night before sunrise Brahma muhurta is, counted
/// from zero: the fourteenth of fifteen.
const BRAHMA_MUHURTA: u16 = 13;
/// How many weekdays a hora, and so a day choghadiya, steps.
const DAY_STEP: u8 = 5;
/// How many weekdays a night choghadiya steps.
const NIGHT_STEP: u8 = 4;
/// How far on from the vara a night choghadiya's walk starts.
const NIGHT_START: u8 = 4;

/// One inauspicious eighth of the daylight.
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_panchanga::period::kaalas;
///
/// // Sunday's rahu kaala is the daylight's last eighth, 4:30 to 6 p.m.
/// let found = kaalas(daylight, Vara::Ravivara);
/// let rahu = found.iter().find(|k| k.kaala == Kaala::RahuKaala).ok_or("rahu kaala")?;
/// assert!((rahu.at.from.get() - (100.25 + 0.5 * 7.0 / 8.0)).abs() < 1e-9);
/// # Ok::<(), &str>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Kaalas {
    /// Which one.
    pub kaala: Kaala,
    /// When it runs.
    pub at: Interval,
}

/// One choghadiya, of the daylight or of the night.
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_core::catalogue::{Choghadiya, Graha};
/// use teistro_panchanga::period::choghadiya;
///
/// // A Sunday's daylight opens with the Sun's Udveg.
/// let parts = choghadiya(daylight, night, Vara::Ravivara);
/// assert_eq!((parts[0].choghadiya, parts[0].lord), (Choghadiya::Udveg, Graha::Sun));
/// assert!(parts[0].is_daytime && !parts[8].is_daytime);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Part {
    /// Which choghadiya, which carries its lord and whether it is
    /// auspicious.
    pub choghadiya: Choghadiya,
    /// The graha that rules it.
    pub lord: Graha,
    /// When it runs.
    pub at: Interval,
    /// Whether it is one of the eight of the daylight.
    pub is_daytime: bool,
}

/// The thirty muhurtas of a day, with the two that have names.
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_panchanga::period::muhurtas;
///
/// // Abhijit is the eighth of the fifteen, straddling noon.
/// let day = muhurtas(daylight, night, None, Vara::Ravivara);
/// assert_eq!(day.abhijit, Some(day.daylight[7]));
/// assert!(day.abhijit_effective && day.brahma.is_none());
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Muhurtas {
    /// The fifteen of the daylight, in order.
    pub daylight: Vec<Interval>,
    /// The fifteen of the night that follows it, in order.
    pub night: Vec<Interval>,
    /// Abhijit: the eighth muhurta of the daylight, straddling noon.
    /// Absent on a day with no daylight.
    pub abhijit: Option<Interval>,
    /// Whether Abhijit is effective, which it is on every day but a
    /// Wednesday — measured on all 55 recorded days
    /// (`03-design/panchanga-day-conventions.md` §5).
    pub abhijit_effective: bool,
    /// Brahma muhurta: the fourteenth of the fifteen muhurtas of the
    /// night that **ends** at this day's sunrise. Absent when that night
    /// is not known, which is the polar case.
    pub brahma: Option<Interval>,
}

/// One censured muhurta of a day, a durmuhurta.
///
/// `number` counts what an almanac counts: the muhurta's place in its
/// own half, **from one**, the daylight's from sunrise and the night's
/// from sunset. It is not an index into [`Muhurtas::daylight`] (which
/// counts from zero) and not a place among all thirty.
///
/// ```
/// use teistro_core::catalogue::Vara;
/// use teistro_core::interval::Interval;
/// use teistro_core::settings::DurmuhurtaTable;
/// use teistro_panchanga::period::{durmuhurtas, muhurtas};
///
/// let daylight = Interval::literal(100.0, 100.5);
/// let night = Interval::literal(100.5, 101.0);
/// let day = muhurtas(daylight, night, None, Vara::Ravivara);
/// let found = durmuhurtas(&day, Vara::Ravivara, DurmuhurtaTable::MuhurtaChintamani)?;
/// // A Sunday's one durmuhurta is the fourteenth of its daylight.
/// assert_eq!(found.len(), 1);
/// assert_eq!(found[0].number, 14);
/// assert!(found[0].is_daytime);
/// assert_eq!(found[0].at, day.daylight[13]);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Durmuhurta {
    /// The muhurta's number in its half, 1 to 15, as the texts count it.
    pub number: u8,
    /// Whether it is a muhurta of the daylight; false for one of the
    /// night that follows it.
    pub is_daytime: bool,
    /// When it runs.
    pub at: Interval,
}

/// A muhurta a durmuhurta table names: its half, and its number in that
/// half from one.
#[derive(Clone, Copy)]
struct Censured {
    /// Whether the muhurta is the daylight's.
    is_daytime: bool,
    /// Its number in its half, 1 to 15.
    number: u8,
}

/// The daylight's muhurta of a number.
const fn day(number: u8) -> Censured {
    Censured {
        is_daytime: true,
        number,
    }
}

/// The night's muhurta of a number.
const fn night(number: u8) -> Censured {
    Censured {
        is_daytime: false,
        number,
    }
}

/// Muhurta Chintamani's durmuhurtas, Sunday first (*Vivaha Prakarana*
/// v. 52, read over the deity lists of vv. 50 and 51; the 1906
/// Venkateshwar Press edition, p. 89).
///
/// The verse names deities, not numbers: रवावर्यमा, Aryaman on a Sunday;
/// ब्राह्म and रक्षः on a Monday; वह्नि and पित्र्य on a Tuesday; अभिजित् on a
/// Wednesday; तोय and रक्षः on a Thursday; ब्राह्म and पित्र्य on a Friday;
/// ईश and सार्प on a Saturday. Agni alone presides over no muhurta of the
/// daylight (its eleventh is Indra's and Agni's together, where Raman's
/// reading puts it), so Tuesday's second is the night's seventh. Brahma, water
/// and Shiva preside over one muhurta of each list or two of one, and
/// the edition's Hindi reads each as the daylight's: Vidhata the ninth,
/// Jala (Ambu) the sixth, Girisha the first (crux C398).
const CHINTAMANI: [&[Censured]; 7] = [
    &[day(14)],
    &[day(9), day(12)],
    &[day(4), night(7)],
    &[day(8)],
    &[day(6), day(12)],
    &[day(4), day(9)],
    &[day(1), day(2)],
];

/// Raman's durmuhurtas as printed, Sunday first (*Muhurtha*, 1948,
/// ch. V, p. 32), every one of the daylight.
///
/// His daylight list has no Abhijit — Vidhi is its eighth — so his
/// Monday and Friday name the eighth where Muhurta Chintamani's
/// Vidhata is the ninth; his Wednesday names Abhijit without a number,
/// which is the eighth as every almanac counts it.
const RAMAN: [&[Censured]; 7] = [
    &[day(14)],
    &[day(8), day(12)],
    &[day(4), day(11)],
    &[day(8)],
    &[day(12), day(13)],
    &[day(4), day(8)],
    &[day(1), day(2)],
];

/// The durmuhurtas of a day of a vara, under a table, in the order they
/// run.
///
/// A durmuhurta whose half has no arc — the daylight of a polar night,
/// the night of a polar day — is absent rather than a muhurta of no
/// length, as every period of the module is.
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_core::settings::DurmuhurtaTable;
/// use teistro_panchanga::period::{durmuhurtas, muhurtas};
///
/// // A Monday's two, Brahma's and Rakshasa's muhurtas.
/// let day = muhurtas(daylight, night, None, Vara::Somavara);
/// let found = durmuhurtas(&day, Vara::Somavara, DurmuhurtaTable::MuhurtaChintamani)?;
/// assert_eq!(found.len(), 2);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
///
/// # Errors
///
/// `UNSUPPORTED` for a table this build does not know, naming the
/// setting `panchanga.durmuhurta`.
pub fn durmuhurtas(
    muhurtas: &Muhurtas,
    vara: Vara,
    table: DurmuhurtaTable,
) -> Result<Vec<Durmuhurta>, Error> {
    let rows = match table {
        DurmuhurtaTable::MuhurtaChintamani => &CHINTAMANI,
        DurmuhurtaTable::Raman => &RAMAN,
        other => {
            return Err(Error::unsupported(format!(
                "the panchanga does not know the durmuhurta table {other}; it knows {}",
                DurmuhurtaTable::ALL
                    .iter()
                    .map(|known| known.key())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
            .with_field("panchanga.durmuhurta"));
        }
    };
    let row = rows
        .get(usize::from(vara.attributes().weekday))
        .copied()
        .unwrap_or_default();
    Ok(row
        .iter()
        .filter_map(|censured| {
            let half = if censured.is_daytime {
                &muhurtas.daylight
            } else {
                &muhurtas.night
            };
            let at = half
                .get(usize::from(censured.number.checked_sub(1)?))
                .copied()?;
            Some(Durmuhurta {
                number: censured.number,
                is_daytime: censured.is_daytime,
                at,
            })
        })
        .collect())
}

/// The lord of the weekday `steps` on from a vara.
///
/// This is `time::hora`'s own walk, reached through its public
/// `lord_of`: the *n*th hora's lord is the lord of the weekday `5(n-1)`
/// on, so `steps` of five is one hora and `steps` of four is one night
/// choghadiya.
#[must_use]
fn walk(vara: Vara, steps: u8) -> Graha {
    let weekday = (u16::from(vara.attributes().weekday) + u16::from(steps)) % 7;
    Vara::from_id(weekday).map_or_else(|| vara.attributes().lord, |v| v.attributes().lord)
}

/// The vara `steps` weekdays on from another.
#[must_use]
fn walk_vara(vara: Vara, steps: u8) -> Vara {
    let weekday = (u16::from(vara.attributes().weekday) + u16::from(steps)) % 7;
    Vara::from_id(weekday).unwrap_or(vara)
}

/// The choghadiya a graha gives its name to.
///
/// ```
/// use teistro_core::catalogue::{Choghadiya, Graha};
/// use teistro_panchanga::period::choghadiya_of;
///
/// assert_eq!(choghadiya_of(Graha::Jupiter), Some(Choghadiya::Shubha));
/// assert_eq!(choghadiya_of(Graha::Rahu), None);
/// ```
#[must_use]
pub fn choghadiya_of(lord: Graha) -> Option<Choghadiya> {
    Choghadiya::ALL
        .iter()
        .copied()
        .find(|choghadiya| choghadiya.attributes().lord == lord)
}

/// The three inauspicious eighths of a daylight arc, on a day of a vara.
///
/// An arc with no daylight — a polar night — has none of them, and the
/// list is empty rather than holding three intervals of no length. An
/// empty interval is not the absence of a period; it is a period claiming
/// to begin and end at one instant, and code that asks whether rahu kaal
/// is running gets an answer out of it
/// (`03-design/panchanga-day-conventions.md` §11).
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_panchanga::period::kaalas;
///
/// assert_eq!(kaalas(daylight, Vara::Ravivara).len(), 3);
/// // A polar night has no daylight, and none of them.
/// assert!(kaalas(Interval::literal(100.25, 100.25), Vara::Ravivara).is_empty());
/// ```
#[must_use]
pub fn kaalas(daylight: Interval, vara: Vara) -> Vec<Kaalas> {
    if daylight.is_empty() {
        return Vec::new();
    }
    Kaala::ALL
        .iter()
        .filter_map(|kaala| {
            let eighth = kaala
                .attributes()
                .eighth_by_vara
                .get(usize::from(vara.attributes().weekday))
                .copied()?;
            // The table counts from one, as an almanac prints it.
            let at = daylight
                .part(u16::from(eighth).checked_sub(1)?, EIGHTHS)
                .ok()?;
            Some(Kaalas { kaala: *kaala, at })
        })
        .collect()
}

/// The sixteen choghadiya of a day: eight of the daylight from the vara's
/// own lord, then eight of the night from the lord four weekdays on.
///
/// A half with no arc contributes none, which is what a polar day and a
/// polar night mean.
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_panchanga::period::choghadiya;
///
/// let parts = choghadiya(daylight, night, Vara::Ravivara);
/// assert_eq!(parts.len(), 16);
/// assert_eq!(parts[0].at, Interval::literal(100.25, 100.25 + 0.5 / 8.0));
/// ```
#[must_use]
pub fn choghadiya(daylight: Interval, night: Interval, vara: Vara) -> Vec<Part> {
    let mut parts = Vec::with_capacity(16);
    parts.extend(half(daylight, vara, DAY_STEP, true));
    parts.extend(half(night, walk_vara(vara, NIGHT_START), NIGHT_STEP, false));
    parts
}

/// One half's eight choghadiya, walking `step` weekdays per part.
fn half(arc: Interval, from: Vara, step: u8, is_daytime: bool) -> Vec<Part> {
    if arc.is_empty() {
        return Vec::new();
    }
    arc.divided(EIGHTHS)
        .enumerate()
        .filter_map(|(index, at)| {
            let steps = u8::try_from(index).ok()?.checked_mul(step)?;
            let lord = walk(from, steps);
            Some(Part {
                choghadiya: choghadiya_of(lord)?,
                lord,
                at,
                is_daytime,
            })
        })
        .collect()
}

/// The thirty muhurtas of a day, with Abhijit and Brahma muhurta named.
///
/// `previous_night` is the night that **ends** at this day's sunrise,
/// which is the night Brahma muhurta belongs to. The recording engine
/// sizes it from the night that follows the day instead — a median ten
/// seconds out, and entry 17 of the deliberate-difference registry.
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_panchanga::period::muhurtas;
///
/// // Brahma muhurta is the fourteenth of the night that ends at sunrise.
/// let before = Interval::literal(99.75, 100.25);
/// let day = muhurtas(daylight, night, Some(before), Vara::Ravivara);
/// assert_eq!((day.daylight.len(), day.night.len()), (15, 15));
/// let brahma = day.brahma.ok_or("the night before is known")?;
/// assert!((brahma.from.get() - (99.75 + 0.5 * 13.0 / 15.0)).abs() < 1e-9);
/// # Ok::<(), &str>(())
/// ```
#[must_use]
pub fn muhurtas(
    daylight: Interval,
    night: Interval,
    previous_night: Option<Interval>,
    vara: Vara,
) -> Muhurtas {
    let daylight_parts: Vec<Interval> = if daylight.is_empty() {
        Vec::new()
    } else {
        daylight.divided(MUHURTAS_PER_HALF).collect()
    };
    let night_parts: Vec<Interval> = if night.is_empty() {
        Vec::new()
    } else {
        night.divided(MUHURTAS_PER_HALF).collect()
    };
    Muhurtas {
        abhijit: daylight_parts.get(usize::from(ABHIJIT_MUHURTA)).copied(),
        // Void on a Wednesday, effective on every other day.
        abhijit_effective: vara != Vara::Budhavara,
        brahma: previous_night
            .filter(|arc| !arc.is_empty())
            .and_then(|arc| arc.part(BRAHMA_MUHURTA, MUHURTAS_PER_HALF).ok()),
        daylight: daylight_parts,
        night: night_parts,
    }
}

/// The muhurta a half's number names, one to fifteen: the daylight's from
/// sunrise or the night's from sunset (*Muhurta Chintamani*, *Vivaha
/// Prakarana* vv. 50 and 51; `03-design/panchanga-day.md` §21.7).
///
/// ```
/// use teistro_core::catalogue::MuhurtaName;
/// use teistro_panchanga::period::muhurta_of;
///
/// assert_eq!(muhurta_of(true, 8), Some(MuhurtaName::Abhijit));
/// assert_eq!(muhurta_of(false, 1), Some(MuhurtaName::Shiva));
/// assert_eq!(muhurta_of(true, 16), None);
/// ```
#[must_use]
pub fn muhurta_of(is_daytime: bool, number: u8) -> Option<MuhurtaName> {
    MuhurtaName::ALL.iter().copied().find(|muhurta| {
        let is = muhurta.attributes();
        is.is_daytime == is_daytime && is.number == number
    })
}

/// A hora's nature, by its lord: good under the Moon, Mercury, Jupiter and
/// Venus, bad under the Sun, Mars and Saturn (*Kalaprakasika*, Iyer 1917,
/// p. 178, "The Influence of the Hora Lords"; crux C2455). None for a
/// graha that rules no hora.
///
/// ```
/// use teistro_core::catalogue::{Graha, PeriodNature};
/// use teistro_panchanga::period::hora_nature;
///
/// assert_eq!(hora_nature(Graha::Jupiter), Some(PeriodNature::Good));
/// assert_eq!(hora_nature(Graha::Saturn), Some(PeriodNature::Bad));
/// assert_eq!(hora_nature(Graha::Rahu), None);
/// ```
#[must_use]
pub const fn hora_nature(lord: Graha) -> Option<PeriodNature> {
    match lord {
        // Well-being, child-birth, gain and marriage.
        Graha::Moon | Graha::Mercury | Graha::Jupiter | Graha::Venus => Some(PeriodNature::Good),
        // Danger to life, battle and fetters.
        Graha::Sun | Graha::Mars | Graha::Saturn => Some(PeriodNature::Bad),
        _ => None,
    }
}

/// Godhuli, the dusk when the cattle come home, about the sunset between a
/// daylight and its night: *Muhurta Ganapati* (*Vivaha*, v. 253) gives half
/// a ghati each side of the Sun's half setting, and says some hold two
/// ghatis after it (`03-design/panchanga-day.md` §21.7, crux C401).
///
/// The ghatis are twenty-four minutes, or under a proportional reckoning a
/// thirtieth of the half they lie in. None under [`GodhuliSpan::None`], and
/// where a half it reads has no arc.
///
/// ```
/// use teistro_core::interval::Interval;
/// use teistro_core::settings::GodhuliSpan;
/// use teistro_panchanga::period::godhuli;
/// use teistro_time::ghati::Reckoning;
///
/// // Sunset at 6 p.m. on day 100: 5:48 to 6:12 p.m.
/// let (daylight, night) = (Interval::literal(100.25, 100.75), Interval::literal(100.75, 101.25));
/// let at = godhuli(daylight, night, GodhuliSpan::HalfGhati, Reckoning::Civil)?.ok_or("a sunset")?;
/// assert!((at.from.get() - (100.75 - 12.0 / 1440.0)).abs() < 1e-9);
/// assert!((at.to.get() - (100.75 + 12.0 / 1440.0)).abs() < 1e-9);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// [`Error`] `UNSUPPORTED` for a span this version does not know, naming
/// the setting `panchanga.godhuli`.
pub fn godhuli(
    daylight: Interval,
    night: Interval,
    span: GodhuliSpan,
    reckoning: Reckoning,
) -> Result<Option<Interval>, Error> {
    let (before, after) = match span {
        GodhuliSpan::HalfGhati => (0.5, 0.5),
        GodhuliSpan::TwoGhatis => (0.0, 2.0),
        GodhuliSpan::None => return Ok(None),
        other => {
            return Err(Error::unsupported(format!(
                "the panchanga does not know the godhuli span {other}; it knows {}",
                GodhuliSpan::ALL
                    .iter()
                    .map(|known| known.key())
                    .collect::<Vec<_>>()
                    .join(", ")
            ))
            .with_field("panchanga.godhuli"));
        }
    };
    let ghati = |half: Interval| match reckoning {
        Reckoning::Civil => Some(1.0 / 60.0),
        Reckoning::Proportional => (!half.is_empty()).then(|| half.days() / 30.0),
    };
    let sunset = daylight.to.get();
    let (Some(day_ghati), Some(night_ghati)) = (ghati(daylight), ghati(night)) else {
        return Ok(None);
    };
    Ok(Some(Interval {
        from: JulianDay::try_new(sunset - before * day_ghati)?,
        to: JulianDay::try_new(sunset + after * night_ghati)?,
    }))
}

/// The choghadiya running at an instant, if one is.
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_core::quantity::JulianDay;
/// use teistro_panchanga::period::{choghadiya, choghadiya_at};
///
/// let parts = choghadiya(daylight, night, Vara::Ravivara);
/// assert_eq!(choghadiya_at(&parts, JulianDay::literal(100.26)), parts.first());
/// ```
#[must_use]
pub fn choghadiya_at(parts: &[Part], instant: JulianDay<Utc>) -> Option<&Part> {
    parts
        .iter()
        .find(|part| part.at.contains(instant))
        .or_else(|| {
            parts
                .last()
                .filter(|part| part.at.contains_inclusive(instant))
        })
}

/// Whether an instant falls inside one of the day's inauspicious eighths.
///
/// ```
/// # use teistro_core::catalogue::{Kaala, Vara};
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
///
/// use teistro_core::quantity::JulianDay;
/// use teistro_panchanga::period::{is_inauspicious, kaalas};
///
/// // 5 p.m. on a Sunday is rahu kaala; 9 a.m. is none of the three.
/// let found = kaalas(daylight, Vara::Ravivara);
/// assert!(is_inauspicious(&found, JulianDay::literal(100.25 + 11.0 / 24.0)));
/// assert!(!is_inauspicious(&found, JulianDay::literal(100.25 + 3.0 / 24.0)));
/// ```
#[must_use]
pub fn is_inauspicious(kaalas: &[Kaalas], instant: JulianDay<Utc>) -> bool {
    kaalas.iter().any(|kaala| kaala.at.contains(instant))
}

/// One of a day's sixteen Gowri (`03-design/gowri-panchangam.md`): an
/// eighth of the daylight or of the night and the Gowri that names it.
///
/// ```
/// # use teistro_core::catalogue::Vara;
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
/// use teistro_core::catalogue::{Gowri, Graha};
/// use teistro_panchanga::period::gowri;
///
/// // A Sunday's daylight opens with the Sun's Uthi.
/// let parts = gowri(daylight, night, Vara::Ravivara);
/// assert_eq!(parts[0].gowri, Gowri::Uthi);
/// assert_eq!(parts[0].gowri.attributes().lord, Graha::Sun);
/// assert!(parts[0].is_daytime && !parts[8].is_daytime);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct GowriPart {
    /// Which Gowri, which carries its lord and whether it is auspicious.
    pub gowri: Gowri,
    /// When it runs.
    pub at: Interval,
    /// Whether it is one of the eight of the daylight.
    pub is_daytime: bool,
}

/// The eighth of the daylight the vara vela takes, counted from one as an
/// almanac prints it, by the vara from Sunday (#533, crux C2448).
const VARA_VELA_EIGHTH: [u8; 7] = [4, 7, 2, 5, 8, 3, 6];

/// One of a day's censured stretches beside the choghadiya: the vara vela
/// or a kaala vela of the daylight, or a kaala ratri of the night
/// ([`velas`], #533).
///
/// ```
/// use teistro_core::catalogue::{Vara, Vela};
/// use teistro_core::interval::Interval;
/// use teistro_panchanga::period::velas;
///
/// let (daylight, night) = (Interval::literal(100.25, 100.75), Interval::literal(100.75, 101.25));
/// let ratri = velas(daylight, night, Vara::Somavara).into_iter().find(|part| part.vela == Vela::KaalaRatri);
/// assert_eq!(ratri.map(|part| part.is_daytime), Some(false));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct VelaPart {
    /// Which stretch.
    pub vela: Vela,
    /// When it runs: an eighth of the daylight or of the night.
    pub at: Interval,
    /// Whether it is an eighth of the daylight.
    pub is_daytime: bool,
}

/// A day's vara vela, kaala vela and kaala ratri, in the order they run
/// (#533, crux C2448). The vara vela is the daylight's eighth the vara
/// fixes (the fourth on Sunday, the seventh on Monday, the second on
/// Tuesday, the fifth on Wednesday, the eighth on Thursday, the third on
/// Friday, the sixth on Saturday); the kaala vela every eighth of the
/// daylight Saturn rules, the Kaal choghadiya; the kaala ratri every
/// eighth of the night Mercury rules, the night's Laabh choghadiya. On a
/// Saturday both rule the first and the last eighth of their half, so
/// each comes twice. A half with no arc has none.
///
/// ```
/// use teistro_core::catalogue::{Vara, Vela};
/// use teistro_core::interval::Interval;
/// use teistro_panchanga::period::velas;
///
/// // A Monday's daylight of twelve hours, 6 a.m. to 6 p.m., and its night.
/// let (daylight, night) = (Interval::literal(100.25, 100.75), Interval::literal(100.75, 101.25));
/// let eighth = |arc: Interval, n: u16| arc.part(n - 1, 8);
/// let monday = velas(daylight, night, Vara::Somavara);
/// let at = |vela| monday.iter().filter(move |part| part.vela == vela).map(|part| part.at);
/// assert_eq!(at(Vela::VaraVela).collect::<Vec<_>>(), vec![eighth(daylight, 7)?]);
/// assert_eq!(at(Vela::KaalaVela).collect::<Vec<_>>(), vec![eighth(daylight, 2)?]);
/// assert_eq!(at(Vela::KaalaRatri).collect::<Vec<_>>(), vec![eighth(night, 4)?]);
/// // A Saturday's kaala vela and kaala ratri each come twice.
/// assert_eq!(velas(daylight, night, Vara::Shanivara).len(), 5);
/// # Ok::<(), teistro_core::error::Error>(())
/// ```
#[must_use]
pub fn velas(daylight: Interval, night: Interval, vara: Vara) -> Vec<VelaPart> {
    let vara_vela = VARA_VELA_EIGHTH
        .get(usize::from(vara.attributes().weekday))
        .and_then(|eighth| {
            daylight
                .part(u16::from(*eighth).checked_sub(1)?, EIGHTHS)
                .ok()
        })
        .filter(|_| !daylight.is_empty())
        .map(|at| VelaPart {
            vela: Vela::VaraVela,
            at,
            is_daytime: true,
        });
    let mut parts: Vec<VelaPart> = choghadiya(daylight, night, vara)
        .into_iter()
        .filter_map(|part| {
            let vela = match (part.is_daytime, part.choghadiya) {
                (true, Choghadiya::Kaal) => Vela::KaalaVela,
                (false, Choghadiya::Laabh) => Vela::KaalaRatri,
                _ => return None,
            };
            Some(VelaPart {
                vela,
                at: part.at,
                is_daytime: part.is_daytime,
            })
        })
        .chain(vara_vela)
        .collect();
    parts.sort_by(|a, b| a.at.from.get().total_cmp(&b.at.from.get()));
    parts
}

/// The Gowri a graha gives its name to.
///
/// ```
/// use teistro_core::catalogue::{Gowri, Graha};
/// use teistro_panchanga::period::gowri_of;
///
/// assert_eq!(gowri_of(Graha::Rahu), Some(Gowri::Visham));
/// assert_eq!(gowri_of(Graha::Ketu), None);
/// ```
#[must_use]
pub fn gowri_of(lord: Graha) -> Option<Gowri> {
    Gowri::ALL
        .iter()
        .copied()
        .find(|gowri| gowri.attributes().lord == lord)
}

/// The sixteen Gowri of a day (`03-design/gowri-panchangam.md` §2): eight
/// of the daylight walking the weekday lords from the vara's own, Rahu in
/// the rahu kaala eighth, then eight of the night from the lord four
/// weekdays on, Rahu after the graha he followed by day. **A printed
/// reading** with no text read behind it (crux C1052).
///
/// A half with no arc contributes none.
///
/// ```
/// # use teistro_core::catalogue::Vara;
/// # use teistro_core::interval::Interval;
/// #
/// # // A Sunday's daylight of twelve hours, 6 a.m. to 6 p.m. on day 100.
/// # let daylight = Interval::literal(100.25, 100.75);
/// # let night = Interval::literal(100.75, 101.25);
/// use teistro_core::catalogue::Gowri;
/// use teistro_panchanga::period::gowri;
///
/// let parts = gowri(daylight, night, Vara::Ravivara);
/// assert_eq!(parts.len(), 16);
/// // Sunday's rahu kaala is the daylight's last eighth.
/// assert_eq!(parts[7].gowri, Gowri::Visham);
/// assert_eq!(parts[7].at, Interval::literal(100.75 - 0.5 / 8.0, 100.75));
/// ```
#[must_use]
pub fn gowri(daylight: Interval, night: Interval, vara: Vara) -> Vec<GowriPart> {
    // Rahu's eighth by day, counted from one: never the first, so the
    // graha before it is the vara's lord walked that many less two.
    let eighth = Kaala::RahuKaala
        .attributes()
        .eighth_by_vara
        .get(usize::from(vara.attributes().weekday))
        .copied()
        .unwrap_or(8);
    let follows = walk(vara, eighth.saturating_sub(2));
    let mut parts = Vec::with_capacity(16);
    parts.extend(gowri_half(daylight, vara, follows, true));
    parts.extend(gowri_half(
        night,
        walk_vara(vara, NIGHT_START),
        follows,
        false,
    ));
    parts
}

/// One half's eight Gowri: the seven weekday lords from `from`'s, and
/// Rahu after `follows`.
fn gowri_half(arc: Interval, from: Vara, follows: Graha, is_daytime: bool) -> Vec<GowriPart> {
    if arc.is_empty() {
        return Vec::new();
    }
    let mut lords = Vec::with_capacity(8);
    for step in 0..7 {
        let lord = walk(from, step);
        lords.push(lord);
        if lord == follows {
            lords.push(Graha::Rahu);
        }
    }
    arc.divided(EIGHTHS)
        .zip(lords)
        .filter_map(|(at, lord)| {
            Some(GowriPart {
                gowri: gowri_of(lord)?,
                at,
                is_daytime,
            })
        })
        .collect()
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        reason = "tests fail by panicking and index their own fixtures"
    )]

    use super::{
        DAY_STEP, NIGHT_START, NIGHT_STEP, choghadiya, choghadiya_at, choghadiya_of, durmuhurtas,
        godhuli, is_inauspicious, kaalas, muhurta_of, muhurtas, walk, walk_vara,
    };
    use teistro_core::catalogue::{Choghadiya, Deity, Graha, Kaala, MuhurtaName, Nakshatra, Vara};
    use teistro_core::interval::Interval;
    use teistro_core::quantity::{JulianDay, Utc};
    use teistro_core::settings::{DurmuhurtaTable, GodhuliSpan};
    use teistro_time::ghati::Reckoning;

    fn daylight() -> Interval {
        Interval::literal(100.0, 100.5)
    }

    fn night() -> Interval {
        Interval::literal(100.5, 101.0)
    }

    #[test]
    fn the_walk_is_the_horas_own() {
        // Saturday's first hora is Saturn's and its second Jupiter's.
        assert_eq!(walk(Vara::Shanivara, 0), Graha::Saturn);
        assert_eq!(walk(Vara::Shanivara, DAY_STEP), Graha::Jupiter);
        assert_eq!(walk(Vara::Shanivara, 2 * DAY_STEP), Graha::Mars);
        // Monday's night begins with Venus, four weekdays on.
        assert_eq!(walk_vara(Vara::Somavara, NIGHT_START), Vara::Shukravara);
        assert_eq!(walk(Vara::Shukravara, 0), Graha::Venus);
        assert_eq!(walk(Vara::Shukravara, NIGHT_STEP), Graha::Mars);
    }

    #[test]
    fn every_graha_names_one_choghadiya() {
        for graha in [
            Graha::Sun,
            Graha::Moon,
            Graha::Mars,
            Graha::Mercury,
            Graha::Jupiter,
            Graha::Venus,
            Graha::Saturn,
        ] {
            assert!(choghadiya_of(graha).is_some(), "{graha:?}");
        }
        // The nodes and the outer planets rule no choghadiya.
        assert!(choghadiya_of(Graha::Rahu).is_none());
        assert_eq!(choghadiya_of(Graha::Moon), Some(Choghadiya::Amrit));
        assert_eq!(choghadiya_of(Graha::Saturn), Some(Choghadiya::Kaal));
    }

    #[test]
    fn a_monday_walks_the_measured_sequence() {
        let parts = choghadiya(daylight(), night(), Vara::Somavara);
        assert_eq!(parts.len(), 16);
        let day: Vec<Choghadiya> = parts
            .iter()
            .filter(|part| part.is_daytime)
            .map(|part| part.choghadiya)
            .collect();
        // The sequence the corpus records for a Monday's daylight.
        assert_eq!(
            day,
            vec![
                Choghadiya::Amrit,
                Choghadiya::Kaal,
                Choghadiya::Shubha,
                Choghadiya::Rog,
                Choghadiya::Udveg,
                Choghadiya::Char,
                Choghadiya::Laabh,
                Choghadiya::Amrit,
            ]
        );
        let dark: Vec<Choghadiya> = parts
            .iter()
            .filter(|part| !part.is_daytime)
            .map(|part| part.choghadiya)
            .collect();
        assert_eq!(
            dark,
            vec![
                Choghadiya::Char,
                Choghadiya::Rog,
                Choghadiya::Kaal,
                Choghadiya::Laabh,
                Choghadiya::Udveg,
                Choghadiya::Shubha,
                Choghadiya::Amrit,
                Choghadiya::Char,
            ]
        );
    }

    #[test]
    fn the_eighths_partition_each_half() {
        let parts = choghadiya(daylight(), night(), Vara::Ravivara);
        for pair in parts.windows(2) {
            assert_eq!(pair[0].at.to, pair[1].at.from, "no gap between eighths");
        }
        assert_eq!(parts[0].at.from, daylight().from);
        assert_eq!(parts[15].at.to, night().to);
    }

    #[test]
    fn a_half_with_no_arc_contributes_no_periods() {
        let none = Interval::literal(100.5, 100.5);
        let polar_day = choghadiya(Interval::literal(100.0, 101.0), none, Vara::Ravivara);
        assert_eq!(polar_day.len(), 8, "the night has none, not eight empties");
        assert!(polar_day.iter().all(|part| part.is_daytime));
        assert!(kaalas(none, Vara::Ravivara).is_empty(), "and no rahu kaal");
    }

    #[test]
    fn the_inauspicious_eighths_are_the_measured_table() {
        // Saturday: gulika the first eighth, rahu kaal the third,
        // yamaghanda the sixth.
        let found = kaalas(daylight(), Vara::Shanivara);
        assert_eq!(found.len(), 3);
        let eighth = |kaala: Kaala| {
            found
                .iter()
                .find(|found| found.kaala == kaala)
                .map(|found| daylight().part_at(found.at.from, 8))
        };
        assert_eq!(eighth(Kaala::GulikaKaala), Some(Some(0)));
        assert_eq!(eighth(Kaala::RahuKaala), Some(Some(2)));
        assert_eq!(eighth(Kaala::Yamaghanda), Some(Some(5)));
        // And on a Sunday rahu kaal is the last eighth of the day.
        let sunday = kaalas(daylight(), Vara::Ravivara);
        let rahu = sunday
            .iter()
            .find(|found| found.kaala == Kaala::RahuKaala)
            .expect("a Sunday has one");
        assert_eq!(daylight().part_at(rahu.at.from, 8), Some(7));
    }

    #[test]
    fn abhijit_is_the_eighth_muhurta_and_void_on_a_wednesday() {
        let found = muhurtas(daylight(), night(), Some(night()), Vara::Somavara);
        assert_eq!(found.daylight.len(), 15);
        assert_eq!(found.night.len(), 15);
        let abhijit = found.abhijit.expect("a day with daylight has one");
        assert_eq!(abhijit, found.daylight[7]);
        assert!(found.abhijit_effective);
        let wednesday = muhurtas(daylight(), night(), Some(night()), Vara::Budhavara);
        assert!(!wednesday.abhijit_effective, "void on a Wednesday");
        assert!(wednesday.abhijit.is_some(), "but still a muhurta");
    }

    #[test]
    fn brahma_muhurta_is_of_the_night_that_ends_at_sunrise() {
        let before = Interval::literal(99.5, 100.0);
        let found = muhurtas(daylight(), night(), Some(before), Vara::Somavara);
        let brahma = found.brahma.expect("the previous night is known");
        // The fourteenth of fifteen: it ends one muhurta before sunrise.
        let muhurta = before.days() / 15.0;
        assert!((brahma.to.get() - (before.to.get() - muhurta)).abs() < 1e-12);
        assert!((brahma.from.get() - (before.to.get() - 2.0 * muhurta)).abs() < 1e-12);
        // Without that night there is no Brahma muhurta rather than a wrong one.
        assert!(
            muhurtas(daylight(), night(), None, Vara::Somavara)
                .brahma
                .is_none()
        );
    }

    #[test]
    fn a_period_can_be_asked_what_is_running() {
        let parts = choghadiya(daylight(), night(), Vara::Ravivara);
        let at = JulianDay::<Utc>::literal(100.01);
        assert_eq!(
            choghadiya_at(&parts, at).map(|part| part.choghadiya),
            Some(Choghadiya::Udveg),
            "a Sunday's daylight opens with Udveg"
        );
        assert!(choghadiya_at(&parts, JulianDay::literal(50.0)).is_none());
        let found = kaalas(daylight(), Vara::Ravivara);
        assert!(!is_inauspicious(&found, at), "the first eighth is clear");
        assert!(is_inauspicious(&found, JulianDay::literal(100.44)));
    }

    /// Each vara's durmuhurtas as (daytime, number) pairs.
    fn censured(vara: Vara, table: DurmuhurtaTable) -> Vec<(bool, u8)> {
        let day = muhurtas(daylight(), night(), None, vara);
        durmuhurtas(&day, vara, table)
            .unwrap()
            .iter()
            .map(|found| (found.is_daytime, found.number))
            .collect()
    }

    #[test]
    fn muhurta_chintamanis_durmuhurtas_are_the_verses() {
        let table = DurmuhurtaTable::MuhurtaChintamani;
        let expected: [(Vara, &[(bool, u8)]); 7] = [
            (Vara::Ravivara, &[(true, 14)]),
            (Vara::Somavara, &[(true, 9), (true, 12)]),
            (Vara::Mangalavara, &[(true, 4), (false, 7)]),
            (Vara::Budhavara, &[(true, 8)]),
            (Vara::Guruvara, &[(true, 6), (true, 12)]),
            (Vara::Shukravara, &[(true, 4), (true, 9)]),
            (Vara::Shanivara, &[(true, 1), (true, 2)]),
        ];
        for (vara, pairs) in expected {
            assert_eq!(censured(vara, table), pairs.to_vec(), "{vara:?}");
        }
    }

    #[test]
    fn ramans_durmuhurtas_differ_on_four_varas() {
        let (chintamani, raman) = (DurmuhurtaTable::MuhurtaChintamani, DurmuhurtaTable::Raman);
        let differing: Vec<Vara> = Vara::ALL
            .iter()
            .copied()
            .filter(|vara| censured(*vara, chintamani) != censured(*vara, raman))
            .collect();
        assert_eq!(
            differing,
            vec![
                Vara::Somavara,
                Vara::Mangalavara,
                Vara::Guruvara,
                Vara::Shukravara
            ]
        );
        // Raman's are all of the daylight.
        for vara in Vara::ALL {
            assert!(censured(vara, raman).iter().all(|(daytime, _)| *daytime));
        }
        assert_eq!(
            censured(Vara::Mangalavara, raman),
            vec![(true, 4), (true, 11)]
        );
    }

    #[test]
    fn a_durmuhurta_is_the_muhurta_it_names() {
        // Twelve hours of daylight from 100.0: a muhurta is 0.5/15 of a
        // day, 48 minutes. Sunday's fourteenth runs 13 × 48 = 624
        // minutes after sunrise to 672: from 100.4333 to 100.4667, which
        // from a 06:00 sunrise is 16:24 to 17:12.
        let day = muhurtas(daylight(), night(), None, Vara::Ravivara);
        let found = durmuhurtas(&day, Vara::Ravivara, DurmuhurtaTable::MuhurtaChintamani).unwrap();
        assert_eq!(found.len(), 1);
        assert!((found[0].at.from.get() - (100.0 + 624.0 / 1440.0)).abs() < 1e-12);
        assert!((found[0].at.to.get() - (100.0 + 672.0 / 1440.0)).abs() < 1e-12);
        // Tuesday's second is the night's seventh, from sunset 100.5:
        // 6 × 48 = 288 minutes on, 100.7 to 100.7333 (22:48 to 23:36).
        let day = muhurtas(daylight(), night(), None, Vara::Mangalavara);
        let table = DurmuhurtaTable::MuhurtaChintamani;
        let found = durmuhurtas(&day, Vara::Mangalavara, table).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].at, day.daylight[3]);
        assert_eq!(found[1].at, day.night[6]);
        assert!(!found[1].is_daytime);
        assert!((found[1].at.from.get() - 100.7).abs() < 1e-12);
    }

    /// *Muhurta Ganapati*'s two spans, by hand: from a 6 p.m. sunset,
    /// 5:48 to 6:12 and 6:00 to 6:48; a proportional ghati is a thirtieth
    /// of its half, so a ten-hour day's half ghati is ten minutes.
    #[test]
    fn godhuli_is_the_verses_span_about_sunset() {
        let minutes = |at: Interval, sunset: f64| {
            [at.from, at.to].map(|end| ((end.get() - sunset) * 1440.0 * 1e4).round() / 1e4)
        };
        let (daylight, night) = (
            Interval::literal(100.25, 100.75),
            Interval::literal(100.75, 101.25),
        );
        let civil = |span| godhuli(daylight, night, span, Reckoning::Civil).unwrap();
        assert_eq!(
            minutes(civil(GodhuliSpan::HalfGhati).unwrap(), 100.75),
            [-12.0, 12.0]
        );
        assert_eq!(
            minutes(civil(GodhuliSpan::TwoGhatis).unwrap(), 100.75),
            [0.0, 48.0]
        );
        assert_eq!(civil(GodhuliSpan::None), None);
        // Ten hours of day and fourteen of night.
        let sunset = 100.25 + 10.0 / 24.0;
        let short = Interval::literal(100.25, sunset);
        let long = Interval::literal(sunset, 101.25);
        let share = |night| {
            godhuli(
                short,
                night,
                GodhuliSpan::HalfGhati,
                Reckoning::Proportional,
            )
        };
        assert_eq!(
            minutes(share(long).unwrap().unwrap(), sunset),
            [-10.0, 14.0]
        );
        // A night past the coverage divides into no ghatis.
        assert_eq!(share(Interval::literal(sunset, sunset)).unwrap(), None);
    }

    /// The names against the verses that use them: v. 52 censures each
    /// vara's muhurtas by name, and v. 51 gives the night's second to
    /// ninth as the lords of the eight stars from Purva Bhadrapada.
    #[test]
    fn the_thirty_names_are_the_verses() {
        assert_eq!(MuhurtaName::ALL.len(), 30);
        for (is_daytime, half) in [
            (true, &MuhurtaName::ALL[..15]),
            (false, &MuhurtaName::ALL[15..]),
        ] {
            for (number, muhurta) in (1_u8..).zip(half) {
                assert_eq!(muhurta_of(is_daytime, number), Some(*muhurta));
            }
        }
        let censured = |vara| {
            let day = muhurtas(
                Interval::literal(100.25, 100.75),
                Interval::literal(100.75, 101.25),
                None,
                vara,
            );
            durmuhurtas(&day, vara, DurmuhurtaTable::MuhurtaChintamani)
                .unwrap()
                .iter()
                .filter_map(|found| muhurta_of(found.is_daytime, found.number))
                .collect::<Vec<_>>()
        };
        for (vara, names) in [
            (Vara::Ravivara, &[MuhurtaName::Aryaman][..]),
            (
                Vara::Somavara,
                &[MuhurtaName::Vidhata, MuhurtaName::Nirriti],
            ),
            (Vara::Mangalavara, &[MuhurtaName::Pitru, MuhurtaName::Agni]),
            (Vara::Budhavara, &[MuhurtaName::Abhijit]),
            (Vara::Guruvara, &[MuhurtaName::Ambu, MuhurtaName::Nirriti]),
            (
                Vara::Shukravara,
                &[MuhurtaName::Pitru, MuhurtaName::Vidhata],
            ),
            (Vara::Shanivara, &[MuhurtaName::Girisha, MuhurtaName::Sarpa]),
        ] {
            assert_eq!(censured(vara), names, "{vara:?}");
        }
        // Each lord by what it is, for the catalogue spells a few apart.
        let lords = (0..8).map(|step| {
            let star = Nakshatra::ALL[(24 + step) % 27];
            star.attributes().deity
        });
        let named = [
            (MuhurtaName::Ajapada, Deity::AjaEkapada),
            (MuhurtaName::Ahirbudhnya, Deity::Ahirbudhnya),
            (MuhurtaName::Pushan, Deity::Pushan),
            (MuhurtaName::Ashvin, Deity::AshwiniKumara),
            (MuhurtaName::Yama, Deity::Yama),
            (MuhurtaName::Agni, Deity::Agni),
            (MuhurtaName::Brahma, Deity::Brahma),
            (MuhurtaName::Chandra, Deity::Soma),
        ];
        for ((number, lord), (muhurta, deity)) in (2_u8..).zip(lords).zip(named) {
            assert_eq!(muhurta_of(false, number), Some(muhurta));
            assert_eq!(deity, lord, "the night's {number}");
        }
    }

    #[test]
    fn a_half_with_no_arc_has_no_durmuhurta() {
        // A polar night: no daylight, so Tuesday keeps only the night's.
        let none = Interval::literal(100.0, 100.0);
        let day = muhurtas(
            none,
            Interval::literal(100.0, 101.0),
            None,
            Vara::Mangalavara,
        );
        let table = DurmuhurtaTable::MuhurtaChintamani;
        let found = durmuhurtas(&day, Vara::Mangalavara, table).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].number, 7);
        assert!(!found[0].is_daytime);
    }

    /// The printed rows the rule was checked on (`gowri-panchangam.md`
    /// §2), day then night, for every vara.
    #[test]
    fn gowri_gives_the_printed_rows_and_visham_in_rahu_kaala() {
        use super::gowri;
        use teistro_core::catalogue::Gowri::{
            Amirtham as A, Dhanam as D, Laabam as L, Rogam as R, Soram as So, Sugam as Su,
            Uthi as U, Visham as V,
        };
        let rows = [
            (
                Vara::Ravivara,
                [U, A, R, L, D, Su, So, V],
                [D, Su, So, V, U, A, R, L],
            ),
            (
                Vara::Somavara,
                [A, V, R, L, D, Su, So, U],
                [Su, So, U, A, V, R, L, D],
            ),
            (
                Vara::Mangalavara,
                [R, L, D, Su, So, U, V, A],
                [So, U, V, A, R, L, D, Su],
            ),
            (
                Vara::Budhavara,
                [L, D, Su, So, V, U, A, R],
                [U, A, R, L, D, Su, So, V],
            ),
            (
                Vara::Guruvara,
                [D, Su, So, U, A, V, R, L],
                [A, V, R, L, D, Su, So, U],
            ),
            (
                Vara::Shukravara,
                [Su, So, U, V, A, R, L, D],
                [R, L, D, Su, So, U, V, A],
            ),
            (
                Vara::Shanivara,
                [So, U, V, A, R, L, D, Su],
                [L, D, Su, So, U, V, A, R],
            ),
        ];
        for (vara, by_day, by_night) in rows {
            let parts = gowri(daylight(), night(), vara);
            let names: Vec<_> = parts.iter().map(|part| part.gowri).collect();
            assert_eq!(names[..8], by_day, "{vara:?} by day");
            assert_eq!(names[8..], by_night, "{vara:?} by night");
            // Visham by day is rahu kaala, to the instant.
            let rahu = kaalas(daylight(), vara)
                .into_iter()
                .find(|k| k.kaala == Kaala::RahuKaala)
                .unwrap();
            let visham = parts.iter().find(|p| p.is_daytime && p.gowri == V).unwrap();
            assert_eq!(visham.at, rahu.at, "{vara:?}");
            assert!(parts[..8].iter().all(|p| p.is_daytime));
            assert!(parts[8..].iter().all(|p| !p.is_daytime));
        }
        // A polar half gives none.
        let none = Interval::literal(100.25, 100.25);
        assert_eq!(gowri(none, night(), Vara::Ravivara).len(), 8);
        assert_eq!(gowri(none, none, Vara::Ravivara).len(), 0);
        // Every graha but Ketu names one.
        assert_eq!(super::gowri_of(Graha::Ketu), None);
        assert_eq!(super::gowri_of(Graha::Moon), Some(A));
    }
}
