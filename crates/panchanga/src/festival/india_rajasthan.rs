//! Rajasthan's public holidays (`03-design/rajasthan-holidays.md`, SR-03,
//! the thirteenth state set): the days the General Administration (Group-6)
//! Department's yearly notification (विज्ञप्ति) lists as public holidays
//! (सार्वजनिक अवकाश), and its optional holidays (ऐच्छिक अवकाश), of which
//! an employee takes two, marked [`FestivalMeta::optional`].
//!
//! The notification is rank 1 for the list. It prints each day's national
//! (Saka) date and its Gregorian date, and no tithi. A day both this list
//! and the central list hold reuses `INDIA_CENTRAL`'s rule, a day
//! *Dharmasindhu*, Nepal's printed panchanga, the Jain pack or another
//! state's list reckons reuses that rule, and every lunar key was measured
//! at Jaipur against the eight notifications and the rule meeting most was
//! kept (C1612). The state's own days, Devnarayan, Ramdev and Sain
//! Jayanti, Maharana Pratap's birthday and the rest, take the tithi the
//! Madhya Pradesh gazette prints beside the same days, or, where it prints
//! none, the tithi the notifications keep (C1613). The months are amanta:
//! Thadri is Shravana's dark 7th, which the Sindhi reckoning names in
//! Bhadrapada.
//!
//! Maharana Pratap's birthday is the lunar day here, Jyeshtha's bright
//! 3rd, where Uttar Pradesh's list keeps 9 May: a pack's rule for a key is
//! its own, and the key names the same day in both (C1614).
//!
//! The days note 6 leaves to the sighting of the moon, the Islamic days,
//! are not reckoned: they ship as printed, marked
//! [`SubjectTo::MoonSighting`] (C1615). A district's local holidays, Kota's
//! day after Janmashtami, and the orders that added or moved a day after
//! the notification are not here (C1616, C1617).

use teistro_core::catalogue::{Masa, Nakshatra, Tithi, Tradition};

use super::india_central::{Civil, Own, Printed, PrintedDays, StateList, sighted};
use super::nepal_panchanga::Fit;
use super::published::{PUBLISHED_FORMAT, SubjectTo};
use super::{
    Dated, DatedRule, DayReckoning, FestivalMeta, FestivalRule, FollowingRule, PublishedSet,
};

/// Where the list is kept: India, then the state the notification names.
const REGIONS: [&str; 2] = ["IN", "IN-RJ"];

/// The state's list.
const STATE: StateList = StateList { regions: &REGIONS };

/// The notification the list and its fixed days are read from, the latest.
const NOTICE: &str = "Government of Rajasthan, General Administration (Group-6) Department, \
     notification No. P.6(1)सा.प्र.वि./6/2024-4471 of 16 October 2025: its public and \
     optional holidays for 2026";

/// Each year's notification, and the copy read.
const NOTIFICATIONS: [(i32, &str); 8] = [
    (
        2019,
        "No. P.6(1)सा.प्र./6/2018 of 2 November 2018, rank 1 (the signed scan, from the department's site as the Internet Archive keeps it)",
    ),
    (
        2020,
        "No. P.6(1)सा.प्र./6/2019 of 22 November 2019, rank 1 (the signed scan, from the department's site as the Internet Archive keeps it)",
    ),
    (
        2021,
        "No. P.6(1)सा.प्र.वि./6/2020 of 26 October 2020, rank 1 (the signed scan, from the department's site as the Internet Archive keeps it)",
    ),
    (
        2022,
        "No. P.6(1)सा.प्र.वि./6/2021 of 21 October 2021, rank 1 (the signed scan, from the department's site as the Internet Archive keeps it)",
    ),
    (
        2023,
        "No. P.6(1)सा.प्र.वि./6/2022 of 16 November 2022, rank 1 (the signed scan, from the department's site as the Internet Archive keeps it)",
    ),
    (
        2024,
        "No. P.6(1)सा.प्र.वि./6/2022-2480 of 9 October 2023, rank 1 (the signed scan, from the department's site as the Internet Archive keeps it)",
    ),
    (
        2025,
        "No. P.6(1)सा.प्र.वि./6/2024-3592 of 8 October 2024, rank 1 (the e-signed notification, from the department's site as the Internet Archive keeps it)",
    ),
    (
        2026,
        "No. P.6(1)सा.प्र.वि./6/2024-4471 of 16 October 2025, rank 1 (the e-signed notification, from the department's site as the Internet Archive keeps it)",
    ),
];

/// The print that names the tithi of the state's own days, as their rules
/// cite it.
const GAZETTE: &str = "the Madhya Pradesh Rajpatra (Asadharan) No. 364 of 29 December 2025, \
     whose general and optional lists print each day's Vikram Samvat tithi by the purnimanta \
     month beside the same days (C1613)";

/// The state's convention where no print names the tithi, as its rules
/// cite it.
const ALMANAC: &str = "the almanacs the department sends its notification to (Shri Shiv Shakti \
     Panchang, Hindaun; Pt. Bansidhar Jyotish Digdarshan Kendra and the Akhil Bharatiya Prachya \
     Jyotish Shodh Sansthan, Jaipur); no almanac's page is read, so the rule is held to the \
     notifications and the citation is open (C1613)";

/// The rules another pack reckons that this list keeps: the key kept
/// under, the other pack's key, whether it is optional, and the day as the
/// notification names it.
type Kept = (&'static str, &'static str, bool, &'static str);

/// The rules of the central list this list keeps as the central list
/// does: every lunar one but the Holika fire, which the list holds as a
/// public holiday of its own, and Buddha Purnima, an optional holiday
/// here.
const CENTRAL_LEFT: [&str; 2] = ["HOLIKA", "BUDDHA_JAYANTI"];

/// *Dharmasindhu*'s rules this list keeps, each with whether the list
/// holds it optional.
const BY_TEXT: [(&str, bool); 2] = [("HOLIKA", false), ("NAVARATRA_ARAMBHA", false)];

/// *Dharmasindhu*'s rules this list keeps under a key of its own.
const TEXT_KEPT: [Kept; 2] = [
    (
        "GOVARDHAN_PUJA",
        "BALI_PRATIPADA",
        false,
        "Govardhan Puja, Kartika's bright 1st, which Dharmasindhu p. 78's Bali pratipada names with the Govardhan puja",
    ),
    (
        "KARAKA_CHATURTHI",
        "KARAKA_CHATURTHI",
        true,
        "the optional list's Karva Chauth, Ashvina's dark 4th in the amanta naming (कार्तिक कृष्ण 4 in the purnimanta), at moonrise",
    ),
];

/// Nepal's printed panchanga's rules this list keeps.
const PRINT_KEPT: [Kept; 7] = [
    (
        "CHETI_CHAND",
        "SAMVATSARA_ARAMBHA",
        false,
        "Chetichand, the Sindhi new year, Chaitra's bright 1st at sunrise, as Uttar Pradesh's and Gujarat's lists keep it (C1618)",
    ),
    (
        "PARASHURAMA_JAYANTI",
        "PARASHURAMA_JAYANTI",
        false,
        "Parshuram Jayanti, Vaishakha's bright 3rd",
    ),
    (
        "MAHA_ASHTAMI",
        "MAHA_ASHTAMI",
        false,
        "Durgashtami, Ashvina's bright 8th",
    ),
    (
        "MAHA_NAVAMI",
        "MAHA_NAVAMI",
        true,
        "the optional list's Mahanavami, Ashvina's bright 9th",
    ),
    (
        "GURU_PURNIMA",
        "GURU_PURNIMA",
        true,
        "the optional list's Guru Purnima, Ashadha's full moon",
    ),
    (
        "GANESHA_CHATURTHI",
        "GANESHA_CHATURTHI",
        true,
        "the optional list's Ganesh Chaturthi, Bhadrapada's bright 4th",
    ),
    (
        "ANANTA_CHATURDASHI",
        "ANANTA_CHATURDASHI",
        true,
        "the optional list's Anant Chaturdashi, Bhadrapada's bright 14th",
    ),
];

/// Nepal's rules this list keeps.
const NEPAL_KEPT: [Kept; 2] = [
    (
        "RAKSHABANDHAN",
        "RAKSHABANDHAN",
        false,
        "Raksha Bandhan, Shravana's full moon",
    ),
    (
        "YAMA_DWITIYA",
        "YAMA_DWITIYA",
        false,
        "Bhai Dooj, Kartika's bright 2nd",
    ),
];

/// Rajasthan's own rules by the tithi of an amanta month, the tithi
/// printed beside the same day by the Madhya Pradesh gazette.
const BY_GAZETTE: [Own; 6] = [
    (
        "DEVNARAYAN_JAYANTI",
        Masa::Magha,
        Tithi::ShuklaShashthi,
        Fit::Udaya,
        false,
        "Devnarayan Jayanti, Magha's bright 6th (माघ शु. 06), kept at sunrise",
    ),
    (
        "RAMCHARAN_JAYANTI",
        Masa::Magha,
        Tithi::ShuklaChaturdashi,
        Fit::Udaya,
        true,
        "the optional list's Swami Ramcharan Jayanti, Magha's bright 14th (the gazette prints माघ शु. 13/14), kept at sunrise",
    ),
    (
        "DAYANAND_SARASWATI_JAYANTI",
        Masa::Magha,
        Tithi::KrishnaDashami,
        Fit::Udaya,
        true,
        "the optional list's Maharshi Dayanand Saraswati Jayanti, Magha's dark 10th in the amanta naming (फाल्गुन कृ. 10 in the purnimanta), kept at sunrise",
    ),
    (
        "SAIN_JAYANTI",
        Masa::Chaitra,
        Tithi::KrishnaDwadashi,
        Fit::Udaya,
        true,
        "the optional list's Sain Jayanti, Chaitra's dark 12th in the amanta naming (वैशाख कृ. 12 in the purnimanta), kept at sunrise",
    ),
    (
        "MAHARANA_PRATAP_JAYANTI",
        Masa::Jyeshtha,
        Tithi::ShuklaTritiya,
        Fit::Udaya,
        false,
        "Maharana Pratap Jayanti, Jyeshtha's bright 3rd (ज्येष्ठ शु. 03), kept at sunrise (C1614)",
    ),
    (
        "RAMDEV_JAYANTI",
        Masa::Bhadrapada,
        Tithi::ShuklaDashami,
        Fit::Udaya,
        false,
        "Ramdev Jayanti, Teja Dashami and, from 2021, Khejarli Shaheed Diwas, Bhadrapada's bright 10th (भाद्रपद शु. 10, the gazette's Tejaji Nirvan Divas), kept at sunrise",
    ),
];

/// Rajasthan's own rules whose tithi no print in hand names.
const BY_LIST: [Own; 3] = [
    (
        "VISHWAKARMA_JAYANTI",
        Masa::Magha,
        Tithi::ShuklaTrayodashi,
        Fit::Udaya,
        true,
        "the optional list's Vishwakarma Jayanti, Magha's bright 13th, kept at sunrise",
    ),
    (
        "THADRI",
        Masa::Shravana,
        Tithi::KrishnaSaptami,
        Fit::Udaya,
        true,
        "the optional list's Thadri, the Sindhi cold-food day, Shravana's dark 7th in the amanta naming (भाद्रपद कृष्ण 7 in the purnimanta), kept at sunrise",
    ),
    (
        "PARSHVANATH_JAYANTI",
        Masa::Margashirsha,
        Tithi::KrishnaDashami,
        Fit::Udaya,
        true,
        "the optional list's Shri Parshvanath Jayanti, Margashirsha's dark 10th in the amanta naming (पौष कृष्ण 10 in the purnimanta), kept at sunrise",
    ),
];

/// The state's days on a Gregorian date: Mahatma Jyotiba Phule's and Dr
/// Ambedkar's birthdays and World Indigenous Peoples' Day public holidays,
/// and the optional list's New Year's Day, Lohri and Gadge Maharaj's
/// birthday.
const CIVIL: [Civil; 6] = [
    ("PHULE_JAYANTI", (4, 11), None, &[], false),
    ("AMBEDKAR_JAYANTI", (4, 14), None, &[], false),
    ("VISHWA_ADIVASI_DIWAS", (8, 9), None, &[], false),
    ("NEW_YEAR_S_DAY_AD", (1, 1), None, &[], true),
    ("LOHRI", (1, 13), Some(Tradition::Hindu), &[], true),
    ("GADGE_MAHARAJ_JAYANTI", (2, 23), None, &[], true),
];

/// The public days set by the moon the central list names, as (month,
/// day) in the order of [`NOTIFICATIONS`].
const SIGHTED_HERE: [(&str, &[(u8, u8)]); 4] = [
    (
        "EID_AL_FITR",
        &[
            (6, 5),
            (5, 25),
            (5, 14),
            (5, 3),
            (4, 22),
            (4, 11),
            (3, 31),
            (3, 21),
        ],
    ),
    (
        "EID_AL_ADHA",
        &[
            (8, 12),
            (8, 1),
            (7, 21),
            (7, 10),
            (6, 29),
            (6, 17),
            (6, 7),
            (5, 28),
        ],
    ),
    (
        "MUHARRAM",
        &[
            (9, 10),
            (8, 30),
            (8, 19),
            (8, 9),
            (7, 29),
            (7, 17),
            (7, 6),
            (6, 26),
        ],
    ),
    (
        "MAWLID",
        &[
            (11, 10),
            (10, 30),
            (10, 19),
            (10, 9),
            (9, 28),
            (9, 16),
            (9, 5),
            (8, 26),
        ],
    ),
];

/// The optional days the moon sets: Shab-e-Barat and Jumatulvida.
const SIGHTED_OPTIONAL: [Printed<'static>; 2] = [
    (
        "SHAB_E_BARAT",
        "Shab-e-Barat",
        "शब-ए-बरात",
        &[
            (4, 20),
            (4, 9),
            (3, 29),
            (3, 18),
            (3, 7),
            (2, 25),
            (2, 13),
            (2, 3),
        ],
    ),
    (
        "JUMAT_UL_VIDA",
        "Jumatulvida, the last Friday of Ramzan",
        "जुमात-उल-विदा",
        &[
            (5, 31),
            (5, 22),
            (5, 7),
            (4, 29),
            (4, 21),
            (4, 5),
            (3, 28),
            (3, 20),
        ],
    ),
];

/// The values of a day of the list, optional or not.
fn listed(tradition: Option<Tradition>, optional: bool) -> FestivalMeta {
    STATE.listed(tradition, optional)
}

/// The rules of `rules` each of `kept` names, kept on the list as days of
/// `tradition` and citing the notification, the day it names, and the
/// other list's source.
fn kept_from(
    rules: &[FestivalRule],
    tradition: Tradition,
    kept: &[Kept],
    whose: &str,
) -> Vec<FestivalRule> {
    let keys: Vec<(&str, &str, bool)> = kept
        .iter()
        .map(|&(key, from, optional, _)| (key, from, optional))
        .collect();
    STATE.taken(rules, tradition, &keys, |key, rule| {
        let what = kept.iter().find(|row| row.0 == key).map_or("", |row| row.3);
        format!("{NOTICE}: {what}; as {whose} reckons it: {}", rule.source)
    })
}

impl FestivalRule {
    /// The lunar days of Rajasthan's public and optional holidays: the
    /// central list's rules for Maha Shivaratri, Rama Navami, Mahavir
    /// Jayanti, Janmashtami, Vijaya Dashami, Deepawali and Guru Nanak
    /// Jayanti, and Buddha Purnima as an optional day; *Dharmasindhu*'s
    /// for the Holika fire, the Navaratra's first day, Govardhan Puja (its
    /// Bali pratipada) and Karva Chauth; Nepal's printed panchanga's for
    /// Chetichand, Parshuram Jayanti, Durgashtami, Mahanavami, Guru
    /// Purnima, Ganesh Chaturthi and Anant Chaturdashi; Nepal's Raksha
    /// Bandhan and Bhai Dooj; Uttar Pradesh's Ravidas Jayanti, Odisha's
    /// Guru Gobind Singh Jayanti and the Jain pack's Samvatsari on the
    /// bright 5th; and the state's own nine.
    ///
    /// ```
    /// use teistro_core::catalogue::Tradition;
    /// use teistro_panchanga::festival::FestivalRule;
    ///
    /// let rules = FestivalRule::india_rajasthan();
    /// let of = |key: &str| rules.iter().find(|rule| rule.key == key);
    /// let devnarayan = of("DEVNARAYAN_JAYANTI").ok_or("shipped")?;
    /// assert_eq!(devnarayan.meta.regions, ["IN", "IN-RJ"]);
    /// assert!(!devnarayan.meta.optional);
    /// assert!(devnarayan.source.contains("Madhya Pradesh Rajpatra"));
    /// // Maharana Pratap's birthday is the lunar day here (C1614).
    /// assert!(of("MAHARANA_PRATAP_JAYANTI").ok_or("shipped")?.source.contains("Jyeshtha's bright 3rd"));
    /// let gurpurab = of("GURU_GOBIND_SINGH_JAYANTI").ok_or("shipped")?;
    /// assert_eq!(gurpurab.meta.tradition, Some(Tradition::Sikh));
    /// assert!(of("THADRI").ok_or("shipped")?.meta.optional);
    /// # Ok::<(), &str>(())
    /// ```
    #[must_use]
    pub fn india_rajasthan() -> Vec<FestivalRule> {
        let mut rules = STATE.central(&CENTRAL_LEFT);
        rules.extend(STATE.central_kept(&[("BUDDHA_JAYANTI", true)]));
        rules.extend(STATE.by_text(&BY_TEXT));
        rules.extend(kept_from(
            &FestivalRule::dharmasindhu(),
            Tradition::Hindu,
            &TEXT_KEPT,
            "Dharmasindhu",
        ));
        rules.extend(kept_from(
            &FestivalRule::nepal_panchanga(),
            Tradition::Hindu,
            &PRINT_KEPT,
            "Nepal's printed panchanga",
        ));
        rules.extend(kept_from(
            &FestivalRule::nepal(),
            Tradition::Hindu,
            &NEPAL_KEPT,
            "Nepal's rule",
        ));
        let measured = |key, optional, what| -> [Kept; 1] { [(key, key, optional, what)] };
        rules.extend(kept_from(
            &FestivalRule::india_uttar_pradesh(),
            Tradition::Hindu,
            &measured(
                "RAVIDAS_JAYANTI",
                true,
                "the optional list's Guru Ravidas Jayanti, Magha's full moon",
            ),
            "Uttar Pradesh's list",
        ));
        rules.extend(kept_from(
            &FestivalRule::india_odisha(),
            Tradition::Sikh,
            &measured(
                "GURU_GOBIND_SINGH_JAYANTI",
                false,
                "Guru Gobind Singh Jayanti, Pausha's bright 7th, none, one or two in a civil year (C1619)",
            ),
            "Odisha's list",
        ));
        rules.extend(kept_from(
            &FestivalRule::jain(),
            Tradition::Jain,
            &measured(
                "SAMVATSARI_PANCHAMI",
                true,
                "the optional list's Samvatsari, Bhadrapada's bright 5th, the day after Ganesh Chaturthi in every year listed",
            ),
            "the Jain pack",
        ));
        rules.extend(STATE.own(&BY_GAZETTE, |_, what| {
            format!("{NOTICE}: {what}; the tithi as {GAZETTE}")
        }));
        rules.extend(STATE.own(&BY_LIST, |_, what| {
            format!("{NOTICE}: {what}; {ALMANAC}")
        }));
        rules
    }
}

impl FollowingRule {
    /// Dhulandi, the day after the Holika fire, as the central list keeps
    /// Holi.
    ///
    /// ```
    /// use teistro_panchanga::festival::FollowingRule;
    ///
    /// let rules = FollowingRule::india_rajasthan();
    /// let counted: Vec<(&str, &str, i8, bool)> = rules
    ///     .iter()
    ///     .map(|rule| (rule.key.as_str(), rule.after.as_str(), rule.days, rule.meta.optional))
    ///     .collect();
    /// assert_eq!(counted, [("HOLI", "HOLIKA", 1, false)]);
    /// assert!(rules.iter().all(|rule| rule.meta.regions == ["IN", "IN-RJ"]));
    /// ```
    #[must_use]
    pub fn india_rajasthan() -> Vec<FollowingRule> {
        FollowingRule::india_central()
            .into_iter()
            .map(|rule| FollowingRule {
                meta: STATE.kept(rule.meta),
                ..rule
            })
            .collect()
    }
}

impl DatedRule {
    /// The holidays on a date: the central list's five, the state's days
    /// on a Gregorian date, and the optional list's Vaisakhi on the civil
    /// day of the Sun's entry into Mesha, as Odisha's list keeps Maha
    /// Vishuva Sankranti (C1620).
    ///
    /// ```
    /// use teistro_core::catalogue::Nakshatra;
    /// use teistro_panchanga::festival::{Dated, DatedRule, DayReckoning};
    ///
    /// let rules = DatedRule::india_rajasthan();
    /// assert_eq!(rules.len(), 5 + 6 + 1);
    /// let of = |key: &str| rules.iter().find(|rule| rule.key == key);
    /// let vaisakhi = of("VAISAKHI").ok_or("shipped")?;
    /// assert_eq!(
    ///     vaisakhi.on,
    ///     Dated::SunEnters { nakshatra: Nakshatra::Ashwini, days: 0, reckoning: DayReckoning::Civil }
    /// );
    /// assert!(vaisakhi.meta.optional);
    /// assert!(!of("PHULE_JAYANTI").ok_or("shipped")?.meta.optional);
    /// assert!(rules.iter().all(|rule| rule.meta.regions == ["IN", "IN-RJ"]));
    /// # Ok::<(), &str>(())
    /// ```
    #[must_use]
    pub fn india_rajasthan() -> Vec<DatedRule> {
        let mut rules = STATE.central_dated(NOTICE);
        rules.extend(STATE.civil(&CIVIL, NOTICE));
        rules.push(DatedRule {
            key: "VAISAKHI".to_owned(),
            source: format!(
                "{NOTICE}: the optional list's Vaisakhi; the civil day of the Sun's entry into Mesha, the first of Ashwini, as Odisha's list keeps Maha Vishuva Sankranti (C1481, C1620)"
            ),
            on: Dated::SunEnters {
                nakshatra: Nakshatra::Ashwini,
                days: 0,
                reckoning: DayReckoning::Civil,
            },
            meta: listed(Some(Tradition::Sikh), true),
        });
        rules
    }
}

impl PublishedSet {
    /// The days the notifications print rather than reckon: the four
    /// public and two optional Islamic days note 6 leaves to the sighting
    /// of the moon, each marked subject to it.
    ///
    /// ```
    /// use teistro_panchanga::festival::{PublishedEntry, PublishedSet, SubjectTo};
    ///
    /// let set = PublishedSet::india_rajasthan();
    /// assert_eq!(set.entries.len(), 6 * 8);
    /// assert!(set.check().is_ok());
    /// let PublishedEntry::Add { day, subject_to, .. } = &set.entries[0] else { panic!("an ADD") };
    /// assert_eq!((day.year, day.month, day.day), (2019, 6, 5));
    /// assert_eq!(*subject_to, Some(SubjectTo::MoonSighting));
    /// ```
    #[must_use]
    pub fn india_rajasthan() -> PublishedSet {
        let moon = |optional: bool| PrintedDays {
            notices: &NOTIFICATIONS,
            declared: &[],
            subject_to: Some(SubjectTo::MoonSighting),
            meta: listed(Some(Tradition::Islamic), optional),
            cite: |notice| {
                format!(
                    "Government of Rajasthan, General Administration (Group-6) Department, notification {notice}, as printed; its note 6 leaves the Muslim holidays to the sighting of the moon"
                )
            },
        };
        let mut entries = moon(false).entries(&sighted(&SIGHTED_HERE));
        entries.extend(moon(true).entries(&SIGHTED_OPTIONAL));
        PublishedSet {
            format: PUBLISHED_FORMAT.to_owned(),
            publisher: "Government of Rajasthan, General Administration (Group-6) Department"
                .to_owned(),
            id: "in-rj-gad-printed".to_owned(),
            version: 1,
            entries,
        }
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests fail by panicking")]

    use std::collections::HashSet;

    use teistro_core::catalogue::FestivalKind;

    use super::*;
    use crate::festival::PublishedEntry;

    #[test]
    fn every_rule_checks_and_keys_are_unique() {
        let mut keys = HashSet::new();
        for rule in FestivalRule::india_rajasthan() {
            rule.check().unwrap();
            assert!(keys.insert(rule.key.clone()), "{} twice", rule.key);
        }
        for rule in DatedRule::india_rajasthan() {
            rule.check().unwrap();
            assert!(keys.insert(rule.key.clone()), "{} twice", rule.key);
        }
        for rule in FollowingRule::india_rajasthan() {
            assert!(
                keys.contains(&rule.after),
                "{} counts from nothing",
                rule.key
            );
            assert!(keys.insert(rule.key.clone()), "{} twice", rule.key);
        }
        for entry in PublishedSet::india_rajasthan().entries {
            if let PublishedEntry::Add { key, .. } = entry {
                assert!(!keys.contains(&key), "{key} is reckoned and printed");
            }
        }
    }

    #[test]
    fn every_day_of_the_list_is_gazetted_in_the_state() {
        let lunar = FestivalRule::india_rajasthan()
            .into_iter()
            .map(|rule| (rule.key, rule.meta));
        let dated = DatedRule::india_rajasthan()
            .into_iter()
            .map(|rule| (rule.key, rule.meta));
        let following = FollowingRule::india_rajasthan()
            .into_iter()
            .map(|rule| (rule.key, rule.meta));
        let metas: Vec<(String, FestivalMeta)> = lunar.chain(dated).chain(following).collect();
        assert_eq!(metas.len(), 33 + 12 + 1);
        let optional = metas.iter().filter(|(_, meta)| meta.optional).count();
        assert_eq!(optional, 14 + 4);
        for (key, meta) in &metas {
            assert_eq!(meta.regions, REGIONS, "{key}");
            assert_eq!(meta.kind, Some(FestivalKind::Gazetted), "{key}");
        }
    }

    #[test]
    fn a_day_both_lists_hold_is_the_central_rule() {
        let central = FestivalRule::india_central();
        for rule in FestivalRule::india_rajasthan() {
            if let Some(shared) = central
                .iter()
                .find(|other| other.key == rule.key && !CENTRAL_LEFT.contains(&rule.key.as_str()))
            {
                assert_eq!((&rule.at, &rule.source), (&shared.at, &shared.source));
            }
        }
    }

    #[test]
    fn every_printed_day_is_in_a_noticed_year_and_marked() {
        let set = PublishedSet::india_rajasthan();
        let rows = SIGHTED_HERE.len() + SIGHTED_OPTIONAL.len();
        assert_eq!(set.entries.len(), rows * NOTIFICATIONS.len());
        let optional = set
            .entries
            .iter()
            .filter(|entry| {
                matches!(
                    entry,
                    PublishedEntry::Add {
                        subject_to: Some(SubjectTo::MoonSighting),
                        meta,
                        ..
                    } if meta.optional
                )
            })
            .count();
        assert_eq!(optional, SIGHTED_OPTIONAL.len() * NOTIFICATIONS.len());
    }
}
