//! What a festival is, beside when it falls (`03-design/festival-metadata.md`,
//! SR-02): its kind, tradition, communities and regions, as fields of its
//! rule, so a consumer filters a pack without a mapping of its own.
//!
//! No value here is invented. Each comes from a source the page names (a
//! government's holiday notice, the classification's community column, the
//! text the rule cites), and a field no source gives stays unset, which
//! [`FestivalMeta::unsourced`] says by name (C850).
//!
//! A vrata's fast is one of these fields (SR-62, §6 of the page): how it is
//! kept, when it begins and when it is broken, as each text in hand says
//! it, one reading a clause.

use serde::{Deserialize, Serialize};
use teistro_core::catalogue::{FastKind, FestivalKind, HolidayScope, Tradition};
use teistro_core::error::Error;
use teistro_core::settings::knobs::FestivalObserver;

/// What a rule's festival is, as far as a source says.
///
/// ```
/// use teistro_panchanga::festival::FestivalMeta;
/// use teistro_core::catalogue::{FestivalKind, Tradition};
///
/// let gai_jatra = FestivalMeta::nepal("GAI_JATRA");
/// assert_eq!(gai_jatra.kind, Some(FestivalKind::Gazetted));
/// assert_eq!(gai_jatra.communities, ["NEWAR"]);
/// assert_eq!(gai_jatra.regions, ["NP", "KATHMANDU_VALLEY"]);
/// assert_eq!(gai_jatra.unsourced(), ["tradition", "fast"]);
///
/// // A rule of the consumer's own, with nothing sourced, says so of every field.
/// assert_eq!(FestivalMeta::default().unsourced().len(), 5);
/// assert_eq!(FestivalMeta::nepal("BUDDHA_JAYANTI").tradition, Some(Tradition::Buddhist));
/// // Nepal keeps Dharmasindhu's Janmashtami: the Smarta's reading.
/// assert_eq!(FestivalMeta::nepal("JANMASHTAMI").variant.map(|v| v.festival), Some("JANMASHTAMI".to_owned()));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FestivalMeta {
    /// Its kind; unset when no source classes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<FestivalKind>,
    /// Its religion; unset when no source places it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tradition: Option<Tradition>,
    /// The communities that keep it, as open keys (`NEWAR`); empty when no
    /// source names one, which does not say it is kept by all.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub communities: Vec<String>,
    /// Where it is kept, as open keys: an ISO 3166-1 country first (`NP`,
    /// `IN`), then its ISO 3166-2 state (`IN-TN`) or a part of it no ISO
    /// code names (`KATHMANDU_VALLEY`), as [`super::region::REGIONS`] lists
    /// them; empty when no source says.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<String>,
    /// Whether the notice leaves it to each office's list: one of the
    /// occasions three of which are chosen a year (the Government of
    /// India's para 3.1), so a year's list may not hold it.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub optional: bool,
    /// The fast kept on its day, one reading for each way a text keeps
    /// it, in the text's order (SR-62); empty when no source in hand
    /// says, which does not say there is none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fast: Vec<VrataFast>,
    /// The tier a source marks it with, or a caller sets; unset when the
    /// fields above derive it ([`FestivalMeta::tier`], §7 of the page).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub significance: Option<SignificanceMark>,
    /// The festival it is one tradition's reading of, and whose, where
    /// the texts give the festival another reading too
    /// (`03-design/festival-traditions.md` §3, SR-116); unset for a rule
    /// that is no tradition's reading, such as a government's day. What
    /// `festivals.observer` chooses by. It is a statement of the rule's,
    /// not a blank a source left, so [`FestivalMeta::unsourced`] does not
    /// name it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variant: Option<Variant>,
    /// What a region calls it, one entry a region: its primary name there,
    /// its other names and where it stands among a day's observances
    /// (`03-design/nepal-festival-names.md`, SR-145); empty when no
    /// source in hand names it beyond its key. Like `variant`, a statement
    /// of the rule's, which [`FestivalMeta::unsourced`] does not name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub names: Vec<FestivalNames>,
}

/// What one region calls a festival (`03-design/nepal-festival-names.md`
/// §3): the name it leads with, the others it gives the day, and the
/// day's order. Each name is a key of the locales' `festival` names, as a
/// rule's own key is, so every locale writes it.
///
/// ```
/// use teistro_panchanga::festival::FestivalMeta;
///
/// // Nepal leads with Bhai Tika and keeps the text's name beside it.
/// let names = FestivalMeta::nepal("YAMA_DWITIYA").names;
/// assert_eq!(names[0].region, "NP");
/// assert_eq!(names[0].lead.as_deref(), Some("BHAI_TIKA"));
/// assert_eq!(names[0].aliases, ["YAMA_DWITIYA"]);
/// // On Kartik's new moon Lakshmi puja leads Kukur Tihar.
/// let lakshmi = FestivalMeta::nepal("LAKSHMI_PUJA").rank();
/// assert!(lakshmi < FestivalMeta::nepal("KUKUR_TIHAR").rank());
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FestivalNames {
    /// The region, a key of [`FestivalMeta::regions`]' kind (`NP`).
    pub region: String,
    /// The name it leads with there, as a name key (`BHAI_TIKA`); unset
    /// when it is the rule's own key.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lead: Option<String>,
    /// Its other names there, as name keys, in the order a source gives
    /// them; the rule's own key among them when another leads.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// Where it stands among the observances of its tier on its day,
    /// lower first; unset for one that keeps its rule's place.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rank: Option<u16>,
    /// Where the names and the rank are said.
    pub source: String,
}

impl FestivalNames {
    /// Whether the entry can be read: a region, a source, and every name
    /// a key, none twice.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` naming the field.
    ///
    /// ```
    /// use teistro_panchanga::festival::FestivalNames;
    ///
    /// let names = FestivalNames {
    ///     region: "NP".to_owned(),
    ///     lead: Some("BHAI_TIKA".to_owned()),
    ///     aliases: vec!["BHAI_TIKA".to_owned()],
    ///     rank: None,
    ///     source: "a print".to_owned(),
    /// };
    /// assert!(names.check().is_err());
    /// ```
    pub fn check(&self) -> Result<(), Error> {
        if self.region.is_empty() {
            return Err(Error::invalid_arg("a region's names name the region")
                .with_field("names.region")
                .with_hint("NP"));
        }
        if self.source.is_empty() {
            return Err(Error::invalid_arg(
                "a region's names say where they are given, as a rule's source does",
            )
            .with_field("names.source"));
        }
        let mut seen = std::collections::BTreeSet::new();
        for name in self.lead.iter().chain(&self.aliases) {
            let key = !name.is_empty()
                && name
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_');
            if !key {
                return Err(Error::invalid_arg(format!(
                    "`{name}` is no name key; a name is a key of the locales' festival names, as a rule's is"
                ))
                .with_field("names.aliases")
                .with_hint("BHAI_TIKA"));
            }
            if !seen.insert(name) {
                return Err(Error::invalid_arg(format!(
                    "`{name}` is named twice in one region's names"
                ))
                .with_field("names.aliases"));
            }
        }
        Ok(())
    }

    /// The names `key` ships with: Nepal's ([`NAMES`]), one entry, or
    /// none.
    fn shipped(key: &str) -> Vec<FestivalNames> {
        NAMES
            .binary_search_by_key(&key, |row| row.0)
            .ok()
            .and_then(|at| NAMES.get(at))
            .map(|&(_, lead, aliases, rank, source)| FestivalNames {
                region: "NP".to_owned(),
                lead: lead.map(str::to_owned),
                aliases: aliases.iter().map(|&alias| alias.to_owned()).collect(),
                rank,
                source: source.to_owned(),
            })
            .into_iter()
            .collect()
    }
}

/// One tradition's reading of a festival the texts read in more than one
/// way (`03-design/festival-traditions.md` §3, C2141).
///
/// ```
/// use teistro_core::settings::knobs::FestivalObserver;
/// use teistro_panchanga::festival::{FestivalMeta, Variant};
///
/// let smarta = FestivalMeta::of_text("EKADASHI_SMARTA").variant;
/// assert_eq!(smarta, Some(Variant { festival: "EKADASHI".to_owned(), observer: FestivalObserver::Smarta }));
/// // A government's list is one day a festival, whoever's reading it is.
/// assert_eq!(FestivalMeta::nepal("GAI_JATRA").variant, None);
/// let written = serde_json::to_string(&smarta)?;
/// assert_eq!(written, r#"{"festival":"EKADASHI","observer":"SMARTA"}"#);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Variant {
    /// The festival, as an open key every reading of it shares
    /// (`EKADASHI`, `JANMASHTAMI`).
    pub festival: String,
    /// Whose reading it is; never `EVERY`, which is no tradition.
    pub observer: FestivalObserver,
}

impl Variant {
    /// The shipped readings: the rule's key in its pack, the festival and
    /// whose reading (`festival-traditions.md` §1), sorted by key for the
    /// binary search.
    const SHIPPED: [(&'static str, &'static str, FestivalObserver); 10] = [
        // Hari Bhakti Vilasa 12-13: the Vaishnava's vedha and table, and the
        // eight mahadvadashis (festival-rules.md §8.9).
        ("EKADASHI_GAUDIYA", "EKADASHI", FestivalObserver::Gaudiya),
        // Dharmasindhu pp. 11-12: the three observers' columns (§8.3).
        ("EKADASHI_SMARTA", "EKADASHI", FestivalObserver::Smarta),
        (
            "EKADASHI_SMARTA_RENUNCIANT",
            "EKADASHI",
            FestivalObserver::SmartaRenunciant,
        ),
        (
            "EKADASHI_VAISHNAVA",
            "EKADASHI",
            FestivalObserver::Vaishnava,
        ),
        // Dharmasindhu pp. 49-50 against Hari Bhakti Vilasa 15.358-374 (C175).
        ("JANMASHTAMI", "JANMASHTAMI", FestivalObserver::Smarta),
        (
            "JANMASHTAMI_VAISHNAVA",
            "JANMASHTAMI",
            FestivalObserver::Vaishnava,
        ),
        // Dharmasindhu p. 37 against Hari Bhakti Vilasa 14.455-461.
        (
            "NARASIMHA_JAYANTI",
            "NRISIMHA_CHATURDASHI",
            FestivalObserver::Smarta,
        ),
        (
            "NRISIMHA_CHATURDASHI",
            "NRISIMHA_CHATURDASHI",
            FestivalObserver::Vaishnava,
        ),
        // Dharmasindhu p. 33 against Hari Bhakti Vilasa 14.249-253.
        ("RAMA_NAVAMI", "RAMA_NAVAMI", FestivalObserver::Smarta),
        (
            "RAMA_NAVAMI_VAISHNAVA",
            "RAMA_NAVAMI",
            FestivalObserver::Vaishnava,
        ),
    ];

    /// The reading a text's rule of this key is, as the shipped packs
    /// read it; `None` for a key that is no tradition's reading.
    ///
    /// ```
    /// use teistro_core::settings::knobs::FestivalObserver;
    /// use teistro_panchanga::festival::Variant;
    ///
    /// let vaishnava = Variant::of("JANMASHTAMI_VAISHNAVA").ok_or("shipped")?;
    /// assert_eq!((vaishnava.festival.as_str(), vaishnava.observer), ("JANMASHTAMI", FestivalObserver::Vaishnava));
    /// assert_eq!(Variant::of("NARASIMHA_JAYANTI").ok_or("shipped")?.festival, "NRISIMHA_CHATURDASHI");
    /// assert!(Variant::of("HOLIKA").is_none());
    /// # Ok::<(), &str>(())
    /// ```
    #[must_use]
    pub fn of(key: &str) -> Option<Variant> {
        Variant::SHIPPED
            .binary_search_by_key(&key, |&(held, _, _)| held)
            .ok()
            .and_then(|at| Variant::SHIPPED.get(at))
            .map(|&(_, festival, observer)| Variant {
                festival: festival.to_owned(),
                observer,
            })
    }

    /// Refuses a reading no observer could choose: a festival with no key,
    /// or `EVERY`, which is no tradition's, named under `variant`.
    ///
    /// ```
    /// use teistro_core::settings::knobs::FestivalObserver;
    /// use teistro_panchanga::festival::Variant;
    ///
    /// let every = Variant { festival: "EKADASHI".to_owned(), observer: FestivalObserver::Every };
    /// assert_eq!(every.check().unwrap_err().field(), Some("variant.observer"));
    /// let unnamed = Variant { festival: String::new(), observer: FestivalObserver::Smarta };
    /// assert_eq!(unnamed.check().unwrap_err().field(), Some("variant.festival"));
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` on `variant.festival` or `variant.observer`.
    pub fn check(&self) -> Result<(), Error> {
        if self.festival.is_empty() {
            return Err(Error::invalid_arg(
                "a reading names the festival it is a reading of, as every reading of it does",
            )
            .with_field("variant.festival"));
        }
        if self.observer == FestivalObserver::Every {
            return Err(Error::invalid_arg(
                "`EVERY` is no tradition, so no rule is its reading; name the tradition whose it is",
            )
            .with_field("variant.observer")
            .with_hint("SMARTA, SMARTA_RENUNCIANT, VAISHNAVA or GAUDIYA"));
        }
        Ok(())
    }
}

/// How much a festival weighs beside the others kept on its day
/// (`03-design/festival-metadata.md` §7), first to last: a day's
/// observances are listed in this order.
///
/// ```
/// use teistro_panchanga::festival::{FestivalMeta, Significance};
///
/// assert!(Significance::National < Significance::Minor);
/// assert_eq!(FestivalMeta::nepal("LAKSHMI_PUJA").tier(), Significance::National);
/// assert_eq!(FestivalMeta::nepal("GAI_JATRA").tier(), Significance::Regional);
/// assert_eq!(FestivalMeta::nepal("PAPANKUSHA_EKADASHI").tier(), Significance::Major);
/// assert_eq!(FestivalMeta::default().tier(), Significance::Minor);
/// ```
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Significance {
    /// A public holiday of the whole country: a government's notice lists
    /// it, for everyone, as no office's choice.
    National,
    /// A festival a source sets above the day's others: the committee's
    /// print sets it in bold, or a text gives it a fast.
    Major,
    /// A day that opens or closes a span the print names (a month of
    /// bathing, the Chaturmas, a panchaka), marked by its source.
    Period,
    /// A holiday of a part of the country or of a community, an office's
    /// choice, or a community's or a region's own festival.
    Regional,
    /// Everything else.
    #[default]
    Minor,
}

/// The fields of a [`FestivalMeta`] a caller lays over a rule's own
/// (`03-design/festival-metadata.md` §7): each one given replaces the
/// rule's, and each left out keeps it. A tier given is marked as the
/// caller's own.
///
/// ```
/// use teistro_panchanga::festival::{FestivalMeta, MetaPatch, Significance};
///
/// let patch: MetaPatch = serde_json::from_str(r#"{"significance": "MINOR"}"#)?;
/// let mine = FestivalMeta::nepal("LAKSHMI_PUJA").patched(&patch);
/// assert_eq!(mine.tier(), Significance::Minor);
/// assert_eq!(mine.kind, FestivalMeta::nepal("LAKSHMI_PUJA").kind);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MetaPatch {
    /// In place of its kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<FestivalKind>,
    /// In place of its tradition.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tradition: Option<Tradition>,
    /// In place of its communities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub communities: Option<Vec<String>>,
    /// In place of its regions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regions: Option<Vec<String>>,
    /// In place of whether it is an office's choice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub optional: Option<bool>,
    /// In place of its fast's readings.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fast: Option<Vec<VrataFast>>,
    /// In place of its tier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub significance: Option<Significance>,
    /// In place of what its regions call it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub names: Option<Vec<FestivalNames>>,
}

/// A tier a row is marked with, and where it is said.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SignificanceMark {
    /// The tier.
    pub tier: Significance,
    /// Where it is said; empty for a caller's own.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
}

/// One way a text keeps a vrata's fast (`03-design/festival-metadata.md`
/// §6): what is eaten, from when, and when the fast is broken, each left
/// unset when the clause does not say.
///
/// ```
/// use teistro_core::catalogue::FastKind;
/// use teistro_panchanga::festival::{FastEnd, FastStart, FestivalMeta};
///
/// // Dharmasindhu pp. 17-18: the 10th's one meal, no food on the 11th, the
/// // meal the next day; water, milk, fruit or a night meal for one unable.
/// let fast = FestivalMeta::nepal("KAMADA_EKADASHI").fast;
/// assert_eq!(fast[0].kind, Some(FastKind::Upavasa));
/// assert_eq!((fast[0].start, fast[0].end), (Some(FastStart::AfterEkabhakta), Some(FastEnd::Parana)));
/// assert!(fast[1..].iter().all(|reading| reading.if_unable));
/// assert_eq!(fast[4].end, Some(FastEnd::Night));
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VrataFast {
    /// How it is kept; unset when the clause names no kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<FastKind>,
    /// Whether the text allows it only to one unable to keep the reading
    /// before it.
    #[serde(default, skip_serializing_if = "core::ops::Not::not")]
    pub if_unable: bool,
    /// When it begins; unset when the clause does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<FastStart>,
    /// When it is broken; unset when the clause does not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<FastEnd>,
    /// Where it is stated.
    pub source: String,
}

/// When a vrata's fast begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FastStart {
    /// After the one meal at midday of the day before, an ekabhakta
    /// (*Dharmasindhu* p. 6): the Ekadashi's 10th (pp. 17–18), Rama
    /// Navami's 8th (p. 33), Shivaratri's 13th (p. 90).
    AfterEkabhakta,
    /// On the fast day's morning, the vow taken after its morning rites
    /// (प्रातः कृतनित्यक्रियः, Janmashtami, p. 52).
    Morning,
}

/// When a vrata's fast is broken: the parana window as a catalogue says
/// it, whose instants an answer gives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FastEnd {
    /// On a later day, at the parana (*Dharmasindhu* p. 7: the next day,
    /// at the tithi's end): an answer's `parana`, under the readings the
    /// rule carries; a rule that carries none leaves it unreckoned.
    Parana,
    /// The same night, at the one meal a nakta allows: in the pradosha,
    /// after the three ghatis of dusk (*Dharmasindhu* pp. 6–7).
    Night,
    /// The same night, at moonrise, after the arghya to the Moon
    /// (*Dharmasindhu* p. 44): an answer's `moonrise`.
    Moonrise,
}

/// One reading of [`FASTS`], as the table writes it.
struct Reading {
    kind: Option<FastKind>,
    if_unable: bool,
    start: Option<FastStart>,
    end: Option<FastEnd>,
    source: &'static str,
}

impl Reading {
    fn fast(&self) -> VrataFast {
        VrataFast {
            kind: self.kind,
            if_unable: self.if_unable,
            start: self.start,
            end: self.end,
            source: self.source.to_owned(),
        }
    }
}

impl VrataFast {
    /// The readings the texts in hand give a shipped key, in each text's
    /// order; empty for a key they do not.
    ///
    /// ```
    /// use teistro_core::catalogue::FastKind;
    /// use teistro_panchanga::festival::{FastEnd, VrataFast};
    ///
    /// let ashunya = VrataFast::of("ASHUNYA_SHAYANA");
    /// assert_eq!((ashunya[0].kind, ashunya[0].end), (Some(FastKind::Nakta), Some(FastEnd::Moonrise)));
    /// assert!(VrataFast::of("GAI_JATRA").is_empty());
    /// ```
    #[must_use]
    pub fn of(key: &str) -> Vec<VrataFast> {
        FASTS
            .binary_search_by_key(&key, |&(held, _)| held)
            .ok()
            .and_then(|at| FASTS.get(at))
            .map_or_else(Vec::new, |&(_, readings)| {
                readings.iter().map(Reading::fast).collect()
            })
    }
}

/// One set of values [`NEPAL_KEYS`] rows share.
struct Group {
    kind: Option<FestivalKind>,
    tradition: Option<Tradition>,
    communities: &'static [&'static str],
    regions: &'static [&'static str],
}

impl Group {
    fn meta(&self) -> FestivalMeta {
        let owned = |keys: &[&str]| keys.iter().map(|&key| key.to_owned()).collect();
        FestivalMeta {
            kind: self.kind,
            tradition: self.tradition,
            communities: owned(self.communities),
            regions: owned(self.regions),
            optional: false,
            fast: Vec::new(),
            significance: None,
            variant: None,
            names: Vec::new(),
        }
    }
}

impl FestivalMeta {
    /// Whether nothing is sourced.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self == &FestivalMeta::default()
    }

    /// The fields no source gives, by their wire names: what a rule says
    /// of itself rather than a blank a reader might take for an answer.
    /// A fast's part is named under `fast` when no reading gives it.
    ///
    /// ```
    /// use teistro_panchanga::festival::FestivalMeta;
    ///
    /// // Nirnayasindhu p. 22 says only that the Sankashta's meal is at night.
    /// let sankashta = FestivalMeta::of_text("SANKASHTA_CHATURTHI");
    /// assert_eq!(sankashta.unsourced(), ["communities", "regions", "fast.kind", "fast.start"]);
    /// ```
    #[must_use]
    pub fn unsourced(&self) -> Vec<&'static str> {
        let none_gives =
            |given: fn(&VrataFast) -> bool| !self.fast.is_empty() && !self.fast.iter().any(given);
        let blank = [
            ("kind", self.kind.is_none()),
            ("tradition", self.tradition.is_none()),
            ("communities", self.communities.is_empty()),
            ("regions", self.regions.is_empty()),
            ("fast", self.fast.is_empty()),
            ("fast.kind", none_gives(|fast| fast.kind.is_some())),
            ("fast.start", none_gives(|fast| fast.start.is_some())),
            ("fast.end", none_gives(|fast| fast.end.is_some())),
        ];
        blank
            .into_iter()
            .filter_map(|(field, unset)| unset.then_some(field))
            .collect()
    }

    /// The values of a key `NEPAL` or `NEPAL_PANCHANGA` ships; empty for
    /// one they do not.
    #[must_use]
    pub fn nepal(key: &str) -> FestivalMeta {
        NEPAL_KEYS
            .binary_search_by_key(&key, |&(held, _)| held)
            .ok()
            .and_then(|at| NEPAL_KEYS.get(at))
            .and_then(|&(_, group)| NEPAL_GROUPS.get(usize::from(group)))
            .map_or_else(FestivalMeta::default, Group::meta)
            .with_fast(key)
            .with_gazette(key)
            .with_mark(key)
            .with_variant(key)
            .with_names(key)
    }

    /// These values with what Nepal calls `key`, from the table of Nepal's
    /// names: its primary name, its others and its place on its day.
    #[must_use]
    pub fn with_names(self, key: &str) -> FestivalMeta {
        FestivalMeta {
            names: FestivalNames::shipped(key),
            ..self
        }
    }

    /// Its place among a day's observances of its tier, lower first: the
    /// rank of the names given for its first region, or `u16::MAX` for one
    /// that keeps its rule's place (§7 of the page, SR-145).
    ///
    /// ```
    /// use teistro_panchanga::festival::FestivalMeta;
    ///
    /// assert_eq!(FestivalMeta::default().rank(), u16::MAX);
    /// assert_eq!(FestivalMeta::nepal("LAKSHMI_PUJA").rank(), 1);
    /// ```
    #[must_use]
    pub fn rank(&self) -> u16 {
        let region = self.regions.first();
        self.names
            .iter()
            .find(|names| Some(&names.region) == region)
            .and_then(|names| names.rank)
            .unwrap_or(u16::MAX)
    }

    /// [`FestivalMeta::nepal`] before [`MARKS`]: its group's values, its
    /// fast and the gazette's tier.
    #[cfg(test)]
    fn nepal_unmarked(key: &str) -> FestivalMeta {
        FestivalMeta {
            significance: None,
            ..FestivalMeta::nepal(key)
        }
        .with_gazette(key)
    }

    /// The values of a rule from a Hindu text and from no country's list:
    /// *Dharmasindhu*'s packs and the Gaudiya pack.
    #[must_use]
    pub fn hindu_text() -> FestivalMeta {
        FestivalMeta {
            kind: Some(FestivalKind::ReligiousCultural),
            tradition: Some(Tradition::Hindu),
            ..FestivalMeta::default()
        }
    }

    /// [`FestivalMeta::hindu_text`] with the fast the texts give `key`
    /// and the tradition whose reading it is ([`Variant::of`]).
    #[must_use]
    pub fn of_text(key: &str) -> FestivalMeta {
        FestivalMeta::hindu_text().with_fast(key).with_variant(key)
    }

    /// These values with the tradition whose reading the texts' rule of
    /// `key` is ([`Variant::of`]).
    #[must_use]
    pub fn with_variant(self, key: &str) -> FestivalMeta {
        FestivalMeta {
            variant: Variant::of(key),
            ..self
        }
    }

    /// These values with the fast the texts give `key` ([`VrataFast::of`]).
    #[must_use]
    pub fn with_fast(self, key: &str) -> FestivalMeta {
        FestivalMeta {
            fast: VrataFast::of(key),
            ..self
        }
    }

    /// These values with the tier Nepal's gazetted notice gives `key`
    /// (`nepal-gazette-holidays.md` §4), read from the latest notice the
    /// SDK ships, VS 2083's: `NATIONAL` for a holiday the whole country keeps,
    /// `REGIONAL` for one only some keep (a community, a region, women,
    /// schools), or `MAJOR` when a text also gives it a fast. A holiday of
    /// several days granted as one festival's grants that festival's days
    /// inside it ([`super::nepal_gazette_scope`]). A key the
    /// notice gives the whole country no holiday is not `NATIONAL`, whatever
    /// its group says: it takes the tier its fields give below it. A later
    /// year's notice, when shipped, is read the same way and replaces
    /// this one's tiers; the earlier years' notices give none.
    ///
    /// ```
    /// use teistro_panchanga::festival::{FestivalMeta, Significance};
    ///
    /// assert_eq!(FestivalMeta::nepal("TAMU_LHOSAR").tier(), Significance::National);
    /// assert_eq!(FestivalMeta::nepal("GAURA_PARVA").tier(), Significance::Regional);
    /// assert_eq!(FestivalMeta::nepal("HARITALIKA").tier(), Significance::Major);
    /// // Gazetted in its group, and no holiday in VS 2083's notice.
    /// assert_eq!(FestivalMeta::nepal("RAMA_NAVAMI").tier(), Significance::Major);
    /// // A day of Tihar inside the notice's Tihar holiday, and one before it.
    /// assert_eq!(FestivalMeta::nepal("KUKUR_TIHAR").tier(), Significance::National);
    /// assert_eq!(FestivalMeta::nepal("KAG_TIHAR").tier(), Significance::Major);
    /// ```
    #[must_use]
    pub fn with_gazette(self, key: &str) -> FestivalMeta {
        let (tier, source) = match super::nepal_gazette_scope(key, None) {
            Some((HolidayScope::National, source)) => (Significance::National, source),
            Some((scope, source)) if scope != HolidayScope::OfficesOpen => {
                let tier = if self.fast.is_empty() {
                    Significance::Regional
                } else {
                    Significance::Major
                };
                (tier, source)
            }
            _ if self.fields_tier(true) == Significance::National => {
                (self.fields_tier(false), NO_NATIONWIDE_HOLIDAY.to_owned())
            }
            _ => return self,
        };
        FestivalMeta {
            significance: Some(SignificanceMark { tier, source }),
            ..self
        }
    }

    /// These values with the tier a source marks `key` with (§7 of the
    /// page: the national panchanga's bold, a stretch's ends, a jatra
    /// named by its place), when one does.
    #[must_use]
    pub fn with_mark(self, key: &str) -> FestivalMeta {
        let marked = MARKS
            .binary_search_by_key(&key, |&(held, _, _)| held)
            .ok()
            .and_then(|at| MARKS.get(at))
            .map(|&(_, tier, source)| SignificanceMark {
                tier,
                source: source.to_owned(),
            });
        FestivalMeta {
            significance: marked.or(self.significance),
            ..self
        }
    }

    /// These values with `patch` laid over them: each field it gives
    /// replaces this one's.
    #[must_use]
    pub fn patched(self, patch: &MetaPatch) -> FestivalMeta {
        FestivalMeta {
            kind: patch.kind.or(self.kind),
            tradition: patch.tradition.or(self.tradition),
            communities: patch.communities.clone().unwrap_or(self.communities),
            regions: patch.regions.clone().unwrap_or(self.regions),
            optional: patch.optional.unwrap_or(self.optional),
            fast: patch.fast.clone().unwrap_or(self.fast),
            significance: patch
                .significance
                .map(|tier| SignificanceMark {
                    tier,
                    source: String::new(),
                })
                .or(self.significance),
            // Whose reading a rule is belongs to the rule, not to a
            // caller's view of it (`03-design/festival-traditions.md` §3).
            variant: self.variant,
            // A region's names are a caller's to give (SR-145).
            names: patch.names.clone().unwrap_or(self.names),
        }
    }

    /// Its tier (§7 of the page): the one it is marked with, else what
    /// its fields say. A government's holiday for the whole country,
    /// no office's choice, is `NATIONAL`; a day a text gives a fast is
    /// `MAJOR`; a holiday or festival of a part of the country or of a
    /// community, or an office's choice, `REGIONAL`; the rest `MINOR`.
    /// `PERIOD`, and `MAJOR` beyond the fasts, are marked, since no field
    /// says them.
    ///
    /// ```
    /// use teistro_core::catalogue::FestivalKind;
    /// use teistro_panchanga::festival::{FestivalMeta, Significance, SignificanceMark};
    ///
    /// let state = FestivalMeta {
    ///     kind: Some(FestivalKind::Gazetted),
    ///     regions: vec!["IN".to_owned(), "IN-BR".to_owned()],
    ///     ..FestivalMeta::default()
    /// };
    /// assert_eq!(state.tier(), Significance::Regional);
    /// let mine = FestivalMeta {
    ///     significance: Some(SignificanceMark { tier: Significance::Major, source: String::new() }),
    ///     ..state
    /// };
    /// assert_eq!(mine.tier(), Significance::Major);
    /// ```
    #[must_use]
    pub fn tier(&self) -> Significance {
        self.significance
            .as_ref()
            .map_or_else(|| self.fields_tier(true), |mark| mark.tier)
    }

    /// The tier its fields give, `NATIONAL` among them only when
    /// `national` allows it.
    fn fields_tier(&self, national: bool) -> Significance {
        // A part of a country: a state's ISO code, or a key no ISO code is.
        let limited = !self.communities.is_empty()
            || self
                .regions
                .iter()
                .any(|region| super::region::country(region) != Some(region.as_str()));
        let gazetted = self.kind == Some(FestivalKind::Gazetted);
        if national && gazetted && !self.optional && !limited {
            Significance::National
        } else if !self.fast.is_empty() {
            Significance::Major
        } else if gazetted || self.kind == Some(FestivalKind::RegionalEthnic) || limited {
            Significance::Regional
        } else {
            Significance::Minor
        }
    }
}

/// What a request keeps of its answer: a rule stands when its key is one
/// of `keys`, if given, and, of each other list given, its meta holds a
/// member. An empty list asks nothing of its field, and a rule with that
/// field unset fails a list that is not.
///
/// ```
/// use teistro_panchanga::festival::{FestivalMeta, MetaFilter};
/// use teistro_core::catalogue::FestivalKind;
///
/// let holidays = MetaFilter { kinds: vec![FestivalKind::Gazetted], ..MetaFilter::default() };
/// assert!(holidays.admits(&FestivalMeta::nepal("GAI_JATRA")));
/// assert!(!holidays.admits(&FestivalMeta::default()));
/// let newar = MetaFilter { communities: vec!["NEWAR".to_owned()], ..holidays };
/// assert!(newar.admits(&FestivalMeta::nepal("GAI_JATRA")));
/// assert!(!newar.admits(&FestivalMeta::nepal("SHIVARATRI")));
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MetaFilter {
    /// The rules kept, by key: a request narrowed to a festival reckons the
    /// rules its day is read from (the rite a parana follows, the rule it
    /// is barred with) and answers only these.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keys: Vec<String>,
    /// The kinds kept.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub kinds: Vec<FestivalKind>,
    /// The traditions kept.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub traditions: Vec<Tradition>,
    /// The communities kept.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub communities: Vec<String>,
    /// The regions kept.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<String>,
    /// The least tier kept: `REGIONAL` keeps every tier but `MINOR`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_significance: Option<Significance>,
}

impl MetaFilter {
    /// Whether a rule of this key stands by `keys`: every key when none
    /// is given.
    ///
    /// ```
    /// use teistro_panchanga::festival::MetaFilter;
    ///
    /// let gaura = MetaFilter { keys: vec!["GAURA_SAPTAMI".to_owned()], ..MetaFilter::default() };
    /// assert!(gaura.admits_key("GAURA_SAPTAMI"));
    /// assert!(!gaura.admits_key("DURVA_ASHTAMI"));
    /// assert!(MetaFilter::default().admits_key("DURVA_ASHTAMI"));
    /// ```
    #[must_use]
    pub fn admits_key(&self, key: &str) -> bool {
        self.keys.is_empty() || self.keys.iter().any(|kept| kept == key)
    }

    /// Whether the filter asks anything of a rule's meta, beyond its key:
    /// a family's anniversary, which carries no meta, stands only under a
    /// filter that does not.
    ///
    /// ```
    /// use teistro_panchanga::festival::MetaFilter;
    /// use teistro_core::catalogue::FestivalKind;
    ///
    /// let by_key = MetaFilter { keys: vec!["BIRTHDAY".to_owned()], ..MetaFilter::default() };
    /// assert!(!by_key.asks_meta());
    /// assert!(MetaFilter { kinds: vec![FestivalKind::Gazetted], ..by_key }.asks_meta());
    /// ```
    #[must_use]
    pub fn asks_meta(&self) -> bool {
        let MetaFilter {
            keys: _,
            kinds,
            traditions,
            communities,
            regions,
            min_significance,
        } = self;
        !(kinds.is_empty()
            && traditions.is_empty()
            && communities.is_empty()
            && regions.is_empty()
            && min_significance.is_none())
    }

    /// Whether a rule with this meta stands by every list but `keys`.
    #[must_use]
    pub fn admits(&self, meta: &FestivalMeta) -> bool {
        let one_of = |wanted: &[String], held: &[String]| {
            wanted.is_empty() || wanted.iter().any(|want| held.contains(want))
        };
        // A region is read by its key, so an alias asked (`TAMIL_NADU`) or
        // held by a caller's own rule matches the ISO code (`IN-TN`).
        let in_region = |wanted: &[String], held: &[String]| {
            wanted.is_empty()
                || wanted.iter().any(|want| {
                    let want = super::region::canonical(want);
                    held.iter().any(|one| super::region::canonical(one) == want)
                })
        };
        (self.kinds.is_empty() || meta.kind.is_some_and(|kind| self.kinds.contains(&kind)))
            && (self.traditions.is_empty()
                || meta
                    .tradition
                    .is_some_and(|tradition| self.traditions.contains(&tradition)))
            && one_of(&self.communities, &meta.communities)
            && in_region(&self.regions, &meta.regions)
            && self
                .min_significance
                .is_none_or(|least| meta.tier() <= least)
    }
}

/// A reading of the table below.
const fn reading(
    kind: Option<FastKind>,
    if_unable: bool,
    (start, end): (Option<FastStart>, Option<FastEnd>),
    source: &'static str,
) -> Reading {
    Reading {
        kind,
        if_unable,
        start,
        end,
        source,
    }
}

/// Every Ekadashi's fast (*Dharmasindhu* pp. 17–18): the vow of the 11th,
/// then what one unable to keep it may keep instead, in the text's order.
const EKADASHI: [Reading; 5] = [
    reading(
        Some(FastKind::Upavasa),
        false,
        (Some(FastStart::AfterEkabhakta), Some(FastEnd::Parana)),
        "Dharmasindhu pp. 17-18: one meal at midday the day before (मध्याह्ने एकभक्तं कुर्यात्), then the vow of the 11th, no food that day and the meal the next (एकादश्यां निराहारो भूत्वाहमपरेऽहनि भोक्ष्ये)",
    ),
    reading(
        Some(FastKind::Jalahara),
        true,
        (Some(FastStart::AfterEkabhakta), Some(FastEnd::Parana)),
        "Dharmasindhu p. 18: for one unable (अशक्तस्य तु), water only on the 11th (जलाहार)",
    ),
    reading(
        Some(FastKind::Kshirahara),
        true,
        (Some(FastStart::AfterEkabhakta), Some(FastEnd::Parana)),
        "Dharmasindhu p. 18: for one unable, milk only on the 11th (क्षीरभक्ष)",
    ),
    reading(
        Some(FastKind::Phalahara),
        true,
        (Some(FastStart::AfterEkabhakta), Some(FastEnd::Parana)),
        "Dharmasindhu p. 18: for one unable, fruit only on the 11th (फलाहार)",
    ),
    reading(
        Some(FastKind::Nakta),
        true,
        (Some(FastStart::AfterEkabhakta), Some(FastEnd::Night)),
        "Dharmasindhu p. 18: for one unable, a meal at night on the 11th (नक्तभोजी), a nakta's meal being in the pradosha (p. 6)",
    ),
];

/// Janmashtami (*Dharmasindhu* p. 52).
const JANMASHTAMI: [Reading; 2] = [
    reading(
        Some(FastKind::Upavasa),
        false,
        (Some(FastStart::Morning), Some(FastEnd::Parana)),
        "Dharmasindhu p. 52: in the morning, after its rites, the vow of a fast on the 8th (उपवासं करिष्यामि कृष्णाष्टम्याम्); the parana on the same page",
    ),
    reading(
        Some(FastKind::Phalahara),
        true,
        (Some(FastStart::Morning), Some(FastEnd::Parana)),
        "Dharmasindhu p. 52: for one unable, fruit (अशक्तौ फलानि भक्षयिष्यामि)",
    ),
];

/// Shivaratri (*Dharmasindhu* p. 90).
const SHIVARATRI: [Reading; 1] = [reading(
    Some(FastKind::Upavasa),
    false,
    (Some(FastStart::AfterEkabhakta), Some(FastEnd::Parana)),
    "Dharmasindhu p. 90: one meal on the 13th (त्रयोदश्यां कृतैकभक्तः), the vow of the 14th, no food that day and the meal the next (चतुर्दश्यां निराहारो भूत्वा शम्भो परेऽहनि भोक्ष्येऽहम्)",
)];

/// Rama Navami (*Dharmasindhu* pp. 33–34).
const RAMA_NAVAMI: [Reading; 1] = [reading(
    Some(FastKind::Upavasa),
    false,
    (Some(FastStart::AfterEkabhakta), Some(FastEnd::Parana)),
    "Dharmasindhu p. 33: one meal on the 8th as part of the 9th's vow (नवम्या अङ्गभूतेन एकभक्तेन), the fast vowed on the 9th's morning (उपोषणं संकल्प्य); the parana at the 9th's end (p. 34)",
)];

/// The Navaratri's Mahanavami (*Dharmasindhu* p. 69).
const MAHA_NAVAMI: [Reading; 1] = [reading(
    Some(FastKind::Upavasa),
    false,
    (None, Some(FastEnd::Parana)),
    "Dharmasindhu p. 69: the 9th of the puja and the fast (पूजोपोषणादौ); the vow given up after the visarjana (pp. 70-71)",
)];

/// Haritalika (*Dharmasindhu* p. 55).
const HARITALIKA: [Reading; 1] = [reading(
    Some(FastKind::Upavasa),
    false,
    (None, None),
    "Dharmasindhu p. 55: Bhavani and Shiva worshipped, and a fast enjoined on women (उपवासश्च स्त्रीणां नियतः)",
)];

/// The pradosha vrata (*Dharmasindhu* p. 20).
const PRADOSHA_VRATA: [Reading; 1] = [reading(
    Some(FastKind::Nakta),
    false,
    (None, Some(FastEnd::Night)),
    "Dharmasindhu p. 20: Shiva's puja at pradosha and a meal at night (प्रदोषसमये शिवपूजा नक्तभोजनात्मकं प्रदोषव्रतम्)",
)];

/// The Sankashta chaturthi (*Nirnayasindhu* p. 22), whose kind no text in
/// hand names (C1081).
const SANKASHTA_CHATURTHI: [Reading; 1] = [reading(
    None,
    false,
    (None, Some(FastEnd::Night)),
    "Nirnayasindhu p. 22: on the Sankashta chaturthi the meal is at night (संकष्टचतुर्थ्यां च रात्रौ भोजनम्)",
)];

/// The Ashunya-shayana vrata (*Dharmasindhu* p. 44; Hemadri's
/// *Vratakhanda* ch. 9, pp. 172–173): the author's nakta broken at
/// moonrise, then Hemadri's two other ways, which say no end.
const ASHUNYA_SHAYANA: [Reading; 3] = [
    reading(
        Some(FastKind::Nakta),
        false,
        (None, Some(FastEnd::Moonrise)),
        "Dharmasindhu p. 44: after the puja, an arghya to the Moon and the night meal (चन्द्रायार्घ्यं दत्त्वा नक्तभोजनं कार्यम्); Hemadri, Vratakhanda ch. 9 p. 173: the meal at moonrise (चन्द्रोदये)",
    ),
    reading(
        Some(FastKind::Upavasa),
        false,
        (None, None),
        "Hemadri, Vratakhanda ch. 9 p. 172: kept by a fast, a night meal or food unasked (उपवासेन नक्तेन तथैवायाचितेन च)",
    ),
    reading(
        Some(FastKind::Ayachita),
        false,
        (None, None),
        "Hemadri, Vratakhanda ch. 9 p. 172: kept by a fast, a night meal or food unasked (उपवासेन नक्तेन तथैवायाचितेन च)",
    ),
];

/// The Gaudiya Ekadashi's fast (*Hari Bhakti Vilasa* 12.94–98): the
/// fast, then what the Bhavishya allows one unable by illness, in its
/// order, then the Vayu's foods for such a one.
const EKADASHI_GAUDIYA: [Reading; 7] = [
    reading(
        Some(FastKind::Upavasa),
        false,
        (None, Some(FastEnd::Parana)),
        "Hari Bhakti Vilasa 12.94–96: the 11th is not passed over (द्वादशीं न लङ्घयेत्), its fast broken on the 12th",
    ),
    reading(
        Some(FastKind::Nakta),
        true,
        (None, Some(FastEnd::Night)),
        "Hari Bhakti Vilasa 12.94–96: for the child, the old and the sick, a night meal (नक्त), the first of the Bhavishya's three",
    ),
    reading(
        Some(FastKind::Ayachita),
        true,
        (None, None),
        "Hari Bhakti Vilasa 12.95–96, 12.98: for one unable, food unasked (अयाचित)",
    ),
    reading(
        Some(FastKind::Ekabhakta),
        true,
        (None, None),
        "Hari Bhakti Vilasa 12.95–96: for one unable, one meal (एकभक्त)",
    ),
    reading(
        Some(FastKind::Phalahara),
        true,
        (None, Some(FastEnd::Parana)),
        "Hari Bhakti Vilasa 12.97 (Vayu Purana): fruit (फलम्), each food of the list better than the one before it",
    ),
    reading(
        Some(FastKind::Kshirahara),
        true,
        (None, Some(FastEnd::Parana)),
        "Hari Bhakti Vilasa 12.97 (Vayu Purana): milk (क्षीरम्)",
    ),
    reading(
        Some(FastKind::Jalahara),
        true,
        (None, Some(FastEnd::Parana)),
        "Hari Bhakti Vilasa 12.97 (Vayu Purana): water (अम्बु)",
    ),
];

/// The Vaishnava's Janmashtami (*Hari Bhakti Vilasa* 15.377, 15.385).
const JANMASHTAMI_VAISHNAVA: [Reading; 1] = [reading(
    Some(FastKind::Upavasa),
    false,
    (None, Some(FastEnd::Parana)),
    "Hari Bhakti Vilasa 15.377: a fast is to be kept, never a meal (उपवासः प्रकर्तव्यो न भोक्तव्यं कदाचन); the parana the next day at the end of the tithi or the nakshatra (15.385)",
)];

/// The Vaishnava's Rama Navami (*Hari Bhakti Vilasa* 14.252, 14.259).
const RAMA_NAVAMI_VAISHNAVA: [Reading; 1] = [reading(
    Some(FastKind::Upavasa),
    false,
    (Some(FastStart::AfterEkabhakta), Some(FastEnd::Parana)),
    "Hari Bhakti Vilasa 14.252: the fast on the 9th and the parana on the 10th (उपोषणं नवम्यां वै दशम्यामेव पारणम्); the vow taken on the 8th, which ends in the observer's own meal (14.255–259)",
)];

/// Nrisimha Chaturdashi (*Hari Bhakti Vilasa* 14.457, 14.462).
const NRISIMHA_CHATURDASHI: [Reading; 1] = [reading(
    Some(FastKind::Upavasa),
    false,
    (Some(FastStart::AfterEkabhakta), None),
    "Hari Bhakti Vilasa 14.457: the 14th fasted with care (यत्नतः समुपोषयेत्), the Lord worshipped at evening; the day before, an ekabhakta, as for every vrata (14.462's commentary); the text says no end, and the published calendar's \"till dusk\" is not a text's (C1123)",
)];

/// Radhashtami, whose fast no text in hand states (C1123).
const RADHASHTAMI_VAISHNAVA: [Reading; 1] = [reading(
    Some(FastKind::Ekabhakta),
    false,
    (None, None),
    "a published Gaudiya calendar (VaisnavaCalendar.Info, from GCal 11): \"fast till noon\", read as the day's one meal at midday that ekabhakta names (C1123)",
)];

/// Gaura Purnima, whose fast no text in hand states (C1123).
const GAURA_PURNIMA: [Reading; 1] = [reading(
    None,
    false,
    (None, Some(FastEnd::Moonrise)),
    "a published Gaudiya calendar (VaisnavaCalendar.Info, from GCal 11): \"fast till moonrise\" (C1123)",
)];

/// The committee's order of a day's observances, read off its rows.
const PRINTED: &str = "Nepal's national panchanga (the committee's VS 2083 print) prints it at this place among the day's observances of its tier";

/// A sankranti's names in Nepal and its place on its day (C2312).
const SANKRANTI: &str = "Nepal's national panchanga (the committee's VS 2083 print) prints it first among the day's observances of its tier; Nepal's patros from 2013 to 2027, read for SR-145, name the Makara and Karkata sankrantis by the month they open, माघे and साउने सङ्क्रान्ति, and the others by their sign or by that month (C2312)";

/// [`FestivalNames::shipped`]'s table, sorted by key for the binary
/// search: the key, the name Nepal leads with when it is not the key's
/// own, its other names, its place among a day's observances of one tier
/// (`03-design/nepal-festival-names.md` §3, §4), and where they are said.
/// A sankranti leads its day; on Baisakh 18 Chandi Purnima, Buddha
/// Jayanti, Labour Day, then Ubhauli; the pradosha vrata before the day's
/// shraddhas and Dhanteras; on Kartik 22 Lakshmi puja, then Kukur Tihar,
/// the maintainer's order over the print's (C2303); on Kartik 24 the
/// moonrise, Goru puja, Govardhan puja, Mha puja, then Nepal Sambat's new
/// year; Kartik snan's end before the chaturmas vrata's, and the
/// Swasthani vrata's start before Magh snan's. A place orders only keys of
/// one day; a key with none follows those that have one.
type Names = (
    &'static str,
    Option<&'static str>,
    &'static [&'static str],
    Option<u16>,
    &'static str,
);
const NAMES: [Names; 53] = [
    (
        "AMAVASYA_SHRADDHA",
        None,
        &["PITRI_VISARJAN"],
        None,
        "Nepal's national panchanga, VS 2082 p. 12 and VS 2083 p. 14: औंसीश्राद्ध, पितृविसर्जन, one row",
    ),
    (
        "BALA_CHATURDASHI",
        None,
        &["BALA_CHATURDASHI_BALA", "SHATABIJ_ROPAN"],
        None,
        "two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print शतबीज रोपण on this day, 8 printings over the 8 years: the hundred seeds scattered for the dead are Bala Chaturdashi's rite",
    ),
    (
        "BASANTA_PANCHAMI",
        None,
        &["SARASWATI_PUJA", "SHREE_PANCHAMI"],
        None,
        "Nepal's national panchanga, VS 2082 p. 21 and VS 2083 p. 23: वसन्तपञ्चमी; two of three calendars published in Nepal over VS 2076 to 2084, read for SR-145, add सरस्वती पूजा and श्रीपञ्चमी (C2314)",
    ),
    ("BUDDHA_JAYANTI", None, &[], Some(2), PRINTED),
    ("CHANDI_PURNIMA", None, &[], Some(1), PRINTED),
    ("CHANDRODAYA", None, &[], Some(1), PRINTED),
    (
        "CHHATH",
        None,
        &["SANDHYA_ARGHYA", "DALA_PUJA"],
        None,
        "Nepal's national panchanga, VS 2082 p. 15 and VS 2083 p. 17: छठपर्व, डालापूजा, one row; Bihar's notification, Schedule-2: the day of the evening arghya (C2106)",
    ),
    (
        "CHHATH_SECOND_DAY",
        Some("USHA_ARGHYA"),
        &["CHHATH_SAMAPAN", "CHHATH_SECOND_DAY"],
        None,
        "Bihar's notification, Schedule-2: the morning arghya, the day after the evening's, with which Chhath ends; the national panchanga prints no day after छठपर्व in VS 2082 or 2083 (C2306)",
    ),
    (
        "DHANU_SANKRANTI",
        None,
        &["POUSH_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    (
        "GAI_PUJA",
        None,
        &["GAI_TIHAR"],
        None,
        "the Ministry of Home Affairs' notice of VS 2079 (Nepal Gazette, part 5) names the cows' day गाई तिहार, between Lakshmi puja's and Mha puja's (C2427); all three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print गाई तिहार, one of them also as गाइ तिहार, among them on the new moon's day of VS 2079 and 2080, a day before this rule's (C2427); the committee's print says गाईपूजा (C2440)",
    ),
    (
        "GAYA_MAUNI_AUNSI",
        None,
        &["PAUSHE_AUNSI"],
        None,
        "two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print पौषे औँसी on this day, 4 printings over VS 2077 to 2083",
    ),
    ("GORU_PUJA", None, &[], Some(1), PRINTED),
    ("GOVARDHAN_PUJA", None, &[], Some(2), PRINTED),
    (
        "HARITALIKA",
        None,
        &["TEEJ"],
        None,
        "Nepal's national panchanga, VS 2082 p. 11 and VS 2083 p. 13: हरितालिकाव्रत (तीज)",
    ),
    ("INTERNATIONAL_LABOUR_DAY", None, &[], Some(3), PRINTED),
    (
        "JANMASHTAMI",
        None,
        &["MOHARATRI"],
        None,
        "one of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, prints मोहरात्रि on this day in 7 of the 8 years",
    ),
    (
        "KAG_TIHAR",
        None,
        &["KAKABALI"],
        None,
        "Nepal's national panchanga, VS 2082 p. 14 and VS 2083 p. 16: काकबली, कागतिहार, one row",
    ),
    (
        "KANYA_SANKRANTI",
        None,
        &["ASHWIN_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    (
        "KARKATA_SANKRANTI",
        Some("SAUNE_SANKRANTI"),
        &[
            "KARKATA_SANKRANTI",
            "SHRAWAN_SANKRANTI",
            "DAKSHINAYANA_ARAMBHA",
            "LUTO_FALNE_DIN",
        ],
        Some(0),
        "Nepal's national panchanga (the committee's VS 2082 print): श्रावणसङ्क्रान्ति, दक्षिणायनारम्भ, one row; Surya Siddhanta 14.9: the six months from the Sun's entry into Cancer are his southern course; Nepal's calendars over VS 2076 to 2083 print दक्षिणायन आरम्भ on this day in 16 of the 17 years they print it; all three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print लुतो फाल्ने दिन on this day, 20 printings over the 8 years; Nepal's patros from 2013 to 2027, read for SR-145, name it साउने सङ्क्रान्ति (C2312)",
    ),
    ("KARTIK_SNAN_ENDS", None, &[], Some(1), PRINTED),
    (
        "KUKUR_TIHAR",
        None,
        &[],
        Some(2),
        "the maintainer's order for SR-145: Lakshmi puja leads Kartik's new moon in Nepal, and Kukur Tihar follows it, where the committee's VS 2083 print p. 16 sets Kukur Tihar first (C2303)",
    ),
    (
        "KUMBHA_SANKRANTI",
        None,
        &["FALGUN_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    (
        "KUSHE_AUNSI",
        None,
        &["BUBAKO_MUKH_HERNE_DIN"],
        None,
        "two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print बुबाको मुख हेर्ने दिन on this day, 12 printings over the 8 years",
    ),
    (
        "KWATI_PUNHI",
        None,
        &["KWATI_KHANE_DIN"],
        None,
        "two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print क्वाति खाने दिन on this day, 8 printings over the 8 years",
    ),
    (
        "LAKSHMI_PUJA",
        None,
        &["DEEPAMALIKA"],
        Some(1),
        "Nepal's national panchanga, VS 2082 p. 14 and VS 2083 p. 16: लक्ष्मीपूजा, दीपमालिका, one row; the maintainer's order for SR-145: it leads Kartik's new moon, where the print sets Kukur Tihar first (C2303)",
    ),
    (
        "MAKARA_SANKRANTI",
        Some("MAGHE_SANKRANTI"),
        &[
            "MAKARA_SANKRANTI",
            "GHYU_CHAKU_KHANE_DIN",
            "UTTARAYANA_ARAMBHA",
            "GHYA_CHAKU_SALHU",
        ],
        Some(0),
        "Nepal's national panchanga (the committee's VS 2083 print) prints it first among the day's observances of its tier, and its VS 2082 print माघसङ्क्रान्ति, उत्तरायण सुरु in one row; Surya Siddhanta 14.9: the six months from the Sun's entry into Capricorn are his northern course; Nepal's calendars over VS 2076 to 2083 print उत्तरायण आरम्भ on this day in all 17 years they print it; Nepal's patros from 2013 to 2027, read for SR-145, name it माघे सङ्क्रान्ति (C2312); Kantipur, VS 2082 Magh 1: Magh 1 is माघे सङ्क्रान्ति, also called घ्यू-चाकु खाने दिन (C2315); two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print its Nepal Bhasa name घ्यःचाकु सल्हू beside it, 10 printings over the 8 years",
    ),
    (
        "MATA_TIRTHA_AUNSI",
        None,
        &["AAMAKO_MUKH_HERNE_DIN"],
        None,
        "two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print आमाको मुख हेर्ने दिन, 5 printings, on this day in VS 2083 (Baisakh 4); the mothers' twin of Kushe Aunsi's बुबाको मुख हेर्ने दिन (C2441)",
    ),
    (
        "MESHA_SANKRANTI",
        Some("NAYA_BARSHA"),
        &["MESHA_SANKRANTI", "BAISAKH_SANKRANTI"],
        Some(0),
        "the Ministry of Home Affairs' holiday notices for VS 2076 to 2083 (Nepal Gazette, part 5) name Baisakh 1's holiday नव वर्ष, first of the year's holidays; Nepal's national panchanga (the committee's VS 2082 print): वैशाखसंक्रान्ति, नववर्षारम्भ, one row, first among the day's observances of its tier; two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print नयाँ वर्ष on this day, 10 printings over the 8 years; Nepal's patros from 2013 to 2027, read for SR-145, name the sankrantis other than Makara and Karkata by their sign or by the month they open (C2312, C2341)",
    ),
    ("MHA_PUJA", None, &[], Some(3), PRINTED),
    (
        "MINA_SANKRANTI",
        None,
        &["CHAITRA_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    (
        "MITHUNA_SANKRANTI",
        None,
        &["ASAR_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    (
        "NATIONAL_PADDY_DAY",
        None,
        &["DAHI_CHIURA_KHANE_DIN"],
        None,
        "Kantipur, VS 2082 Asar 15 (29 June 2025): Asar 15 is राष्ट्रिय धान दिवस, kept since VS 2062, and दही-चिउरा is eaten that day; three calendars published in Nepal over VS 2076 to 2084, read for SR-145, print दहीचिउरा खाने दिन on Asar 15 (C2315)",
    ),
    (
        "NAVAMI_SHRADDHA",
        None,
        &["AVIDHAVA_NAVAMI"],
        None,
        "Nepal's national panchanga, VS 2082 p. 12 and VS 2083 p. 14: नवमीश्राद्ध, मातृनवमीश्राद्ध, one row; Dharmasindhu p. 62: on the 9th, the shraddha of every woman of the family who died before her husband (अविधवानवमी), at the aparahna as the fortnight's other shraddhas; one calendar published in Nepal prints मातृ नवमी on the day whose sunrise holds the 9th, a day later in 2 of VS 2076 to 2083's 8 years",
    ),
    (
        "NAVARATRA_ARAMBHA",
        Some("GHATASTHAPANA"),
        &["NAVARATRA_ARAMBHA"],
        None,
        "Nepal's national panchanga, VS 2082 p. 13 and VS 2083 p. 15: घटस्थापना first, then नवरात्रारम्भ; the Ministry of Home Affairs' VS 2083 notice, 2.1 (ङ): घटस्थापना",
    ),
    (
        "NEPAL_SAMBAT_NEW_YEAR",
        None,
        &["NEPAL_SAMBAT_ARAMBHA"],
        Some(4),
        "Nepal's national panchanga (the committee's VS 2083 print) prints it at this place among the day's observances of its tier; the Ministry of Home Affairs' holiday notices for VS 2076 to 2082 (Nepal Gazette, part 5) name it नेपाल संवत् प्रारम्भ in the row of Govardhan puja and Mha puja (C2341)",
    ),
    (
        "PAHAN_CHARHE",
        None,
        &["PISHACHA_CHATURDASHI"],
        None,
        "one of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, prints पिशाच चतुर्दशी beside it on this day in all 8 years",
    ),
    ("PRADOSHA_VRATA", None, &[], Some(1), PRINTED),
    (
        "PRITHVI_JAYANTI",
        None,
        &["RASHTRIYA_EKATA_DIWAS"],
        None,
        "the Ministry of Home Affairs' holiday notices (Nepal Gazette, part 5) name Poush 27 राष्ट्रिय एकता दिवस, kept with offices open, for VS 2076 to 2079, and पृथ्वी जयन्ती (राष्ट्रिय एकता दिवस), a holiday, for VS 2080 to 2083; all three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print राष्ट्रिय एकता दिवस on this day, 16 printings over the 8 years (C2340)",
    ),
    (
        "RISHI_PANCHAMI",
        None,
        &["SAPTARSHI_PUJA"],
        None,
        "two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print सप्तर्षि पूजा on this day, 7 printings over VS 2077 to 2083",
    ),
    (
        "SAMVATSARA_ARAMBHA",
        None,
        &["NIMKO_PAAT_KHANE_DIN", "JYOTISH_DIWAS"],
        None,
        "all three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print नीमको पात खाने दिन on this day, 15 of 16 printings over VS 2077 to 2083, and ज्योतिष दिवस, 4 of 5 printings over VS 2081 to 2083",
    ),
    (
        "SETO_MACHHINDRANATH_SNAN",
        None,
        &["JANA_BAHA_DYAH_NHAVAN"],
        None,
        "one of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, prints जनबहाःद्यः न्हवं beside it on this day in all 8 years",
    ),
    (
        "SIMHA_SANKRANTI",
        None,
        &["BHADRA_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    ("SWASTHANI_VRAT_BEGINS", None, &[], Some(1), PRINTED),
    (
        "TULA_SANKRANTI",
        None,
        &["KARTIK_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    ("UBHAULI", None, &[], Some(4), PRINTED),
    (
        "UDHAULI",
        None,
        &["UDHAULI_PARVA"],
        None,
        "the Ministry of Home Affairs' VS 2083 notice, 2.1: Kirat communities' उधौली पर्व on Dhanya Purnima; two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print उधौली पर्व on this day, 10 printings over the 8 years",
    ),
    (
        "UPAKARMA_MADHYANDINA",
        Some("JANAI_PURNIMA"),
        &["UPAKARMA_MADHYANDINA", "RISHI_TARPANI"],
        None,
        "Nepal's national panchanga, VS 2082 p. 9 and VS 2083 p. 11: जनैपूर्णिमा, beside रक्षाबन्धन; three calendars published in Nepal over VS 2076 to 2084, read for SR-145, print जनै पूर्णिमा nearly every year and ऋषितर्पणी (C2314)",
    ),
    (
        "VIJAYA_DASHAMI",
        None,
        &["DASHAIN_TIKA"],
        None,
        "Nepal's national panchanga, VS 2083 p. 15: विजयादशमी, दशैंको टीका, one row",
    ),
    (
        "VRISHABHA_SANKRANTI",
        None,
        &["JESTHA_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    (
        "VRISHCHIKA_SANKRANTI",
        None,
        &["MANGSIR_SANKRANTI"],
        Some(0),
        SANKRANTI,
    ),
    (
        "YAMA_DWITIYA",
        Some("BHAI_TIKA"),
        &["YAMA_DWITIYA"],
        None,
        "Nepal's national panchanga, VS 2082 p. 15: यमद्वितीया, भाइटीका; VS 2083 p. 17: भाइटीका first, then यमद्वितीया; the Ministry of Home Affairs' VS 2083 notice, 2.1 (छ): भाइटिका",
    ),
    (
        "YOSIN_PATAN",
        None,
        &["BISKA_JATRA"],
        None,
        "one of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, prints बिस्का जात्रा on this day, Bisket jatra's Baisakh 1, in all 8 years",
    ),
    (
        "YOSIN_UTTHAN",
        None,
        &["YOSIN_THANEGU"],
        None,
        "two of three calendars published in Nepal over VS 2076 to 2083, read for SR-145, print Bhaktapur's raising of the pole, योसिं थनेगु, 6 printings: all 3 since VS 2081 on this day, Chaitra's last, and those of VS 2076 to 2079 on Baisakh 1, the older practice (C1650)",
    ),
];

/// Why a key gazetted in its group is not `NATIONAL` in Nepal's packs.
const NO_NATIONWIDE_HOLIDAY: &str = "the Ministry of Home Affairs' notice of VS 2083's holidays (Nepal Gazette vol. 75 no. 67) gives the whole country no holiday for it";

/// What Nepal's national panchanga sets in bold: the day's main
/// observances, a vrata's day most of all (§7 of the page).
const BOLD: &str = "Nepal's national panchanga (the committee's VS 2083 print) sets it in bold among the day's observances on the days it prints it";

/// A day that opens or closes a stretch.
const SPAN: &str = "its name in Nepal's national panchanga opens or closes a stretch of days (आरम्भ, सुरु, समाप्ति, समापन): the day marks the stretch, not itself";

/// A jatra printed by its place.
const PLACE: &str = "Nepal's national panchanga (the committee's VS 2083 print) names it by its place, in Arghakhanchi (खाँचीमा, अर्घामा सरायपर्व): kept there, not across the country";

/// The tiers a source marks a shipped key with, sorted for the binary
/// search (§7 of the page): what no field of its meta says. A key a
/// gazetted clause gives a holiday takes the clause's tier instead
/// ([`FestivalMeta::with_gazette`]), and is not here.
const MARKS: [(&str, Significance, &str); 87] = [
    ("ADUKHA_NAVAMI", Significance::Major, BOLD),
    ("AKASHDEEPADAN_ARAMBHA", Significance::Period, SPAN),
    ("AKSHAYA_TRITIYA", Significance::Major, BOLD),
    ("AMAVASYA_SHRADDHA", Significance::Major, BOLD),
    ("ANANTA_CHATURDASHI", Significance::Major, BOLD),
    ("ARGHA_SARAI_PARVA", Significance::Regional, PLACE),
    ("ASHTAMI_SHRADDHA", Significance::Major, BOLD),
    ("BAISAKH_SNAN_ENDS", Significance::Period, SPAN),
    ("BALA_CHATURDASHI", Significance::Major, BOLD),
    ("BHAUMASHTAMI", Significance::Major, BOLD),
    ("BHISHMA_PANCHAKA_ARAMBHA", Significance::Period, SPAN),
    ("BILVA_NIMANTRAN", Significance::Major, BOLD),
    ("BISKET_JATRA_BEGINS", Significance::Period, SPAN),
    ("BISKET_JATRA_ENDS", Significance::Period, SPAN),
    ("BUDHASHTAMI", Significance::Major, BOLD),
    ("CHANDRODAYA", Significance::Major, BOLD),
    ("CHATURDASHI_SHRADDHA", Significance::Major, BOLD),
    ("CHATURMAS_BEGINS", Significance::Period, SPAN),
    ("CHATURMAS_ENDS", Significance::Period, SPAN),
    ("CHATURTHI_SHRADDHA", Significance::Major, BOLD),
    ("CIVIL_SERVICE_DAY", Significance::Major, BOLD),
    ("DASHAHARA_SNANA_ARAMBHA", Significance::Period, SPAN),
    ("DASHAMI_SHRADDHA", Significance::Major, BOLD),
    ("DEVI_VISARJAN", Significance::Major, BOLD),
    ("DHANTERAS", Significance::Major, BOLD),
    ("DHANU_SANKRANTI", Significance::Major, BOLD),
    ("DURVA_ASHTAMI", Significance::Major, BOLD),
    ("DWADASHI_SHRADDHA", Significance::Major, BOLD),
    ("DWITIYA_SHRADDHA", Significance::Major, BOLD),
    ("EKADASHI_SHRADDHA", Significance::Major, BOLD),
    ("ELECTION_DAY", Significance::Major, BOLD),
    ("GANESHA_CHATURTHI", Significance::Major, BOLD),
    ("GAURI_VRAT", Significance::Major, BOLD),
    ("GOSAIKUNDA_SNANA_ARAMBHA", Significance::Period, SPAN),
    ("GOSAIKUNDA_SNANA_SAMAPTI", Significance::Period, SPAN),
    ("GUNLA_BEGINS", Significance::Period, SPAN),
    ("GUNLA_ENDS", Significance::Period, SPAN),
    ("GURU_PURNIMA", Significance::Major, BOLD),
    ("KAG_TIHAR", Significance::Major, BOLD),
    ("KANYA_SANKRANTI", Significance::Major, BOLD),
    ("KARKATA_SANKRANTI", Significance::Major, BOLD),
    ("KARTIK_SNAN_BEGINS", Significance::Period, SPAN),
    ("KARTIK_SNAN_ENDS", Significance::Period, SPAN),
    ("KHANCHI_SARAI_PARVA", Significance::Regional, PLACE),
    ("KOJAGRAT_PURNIMA", Significance::Major, BOLD),
    ("KUMBHA_SANKRANTI", Significance::Major, BOLD),
    ("KUSHE_AUNSI", Significance::Major, BOLD),
    ("MAGHA_SHRADDHA", Significance::Major, BOLD),
    ("MAGH_SNAN_BEGINS", Significance::Period, SPAN),
    ("MAGH_SNAN_ENDS", Significance::Period, SPAN),
    ("MAHALAXMI_VRAT_BEGINS", Significance::Period, SPAN),
    ("MAHALAXMI_VRAT_ENDS", Significance::Period, SPAN),
    ("MANGALA_CHATURTHI", Significance::Major, BOLD),
    ("MHA_PUJA", Significance::Major, BOLD),
    ("MINA_SANKRANTI", Significance::Major, BOLD),
    ("MITHUNA_SANKRANTI", Significance::Major, BOLD),
    ("NAG_PANCHAMI", Significance::Major, BOLD),
    ("NATIONAL_RECONCILIATION_DAY", Significance::Major, BOLD),
    ("NAVAMI_SHRADDHA", Significance::Major, BOLD),
    ("NEPAL_SAMBAT_NEW_YEAR", Significance::Major, BOLD),
    ("NEW_YEAR_S_DAY_AD", Significance::Major, BOLD),
    ("PANCHAMI_SHRADDHA", Significance::Major, BOLD),
    ("PARASHURAMA_JAYANTI", Significance::Major, BOLD),
    ("PRATIPADA_SHRADDHA", Significance::Major, BOLD),
    ("PURNIMA_VRATA", Significance::Major, BOLD),
    (
        "RATO_MACHHINDRANATH_RATH_JATRA_BEGINS",
        Significance::Period,
        SPAN,
    ),
    ("RAVI_SAPTAMI", Significance::Major, BOLD),
    ("RISHI_PANCHAMI", Significance::Major, BOLD),
    ("SAPTAMI_SHRADDHA", Significance::Major, BOLD),
    ("SHASHTHI_SHRADDHA", Significance::Major, BOLD),
    ("SIMHA_SANKRANTI", Significance::Major, BOLD),
    ("SITA_NAVAMI", Significance::Major, BOLD),
    ("SORHA_SHRADDHA_ARAMBHA", Significance::Period, SPAN),
    ("SORHA_SHRADDHA_SAMAPTI", Significance::Period, SPAN),
    ("SWASTHANI_VRAT_BEGINS", Significance::Period, SPAN),
    ("SWASTHANI_VRAT_ENDS", Significance::Period, SPAN),
    ("TRAYODASHI_SHRADDHA", Significance::Major, BOLD),
    ("TRITIYA_SHRADDHA", Significance::Major, BOLD),
    ("TULASI_VIVAHA", Significance::Major, BOLD),
    ("TULA_SANKRANTI", Significance::Major, BOLD),
    ("UPANGA_LALITA_VRATA", Significance::Major, BOLD),
    ("VAISHAKHA_SNANA_ARAMBHA", Significance::Period, SPAN),
    ("VAT_SAVITRI_VRAT", Significance::Major, BOLD),
    ("VIVAH_PANCHAMI", Significance::Major, BOLD),
    ("VRISHABHA_SANKRANTI", Significance::Major, BOLD),
    ("VRISHCHIKA_SANKRANTI", Significance::Major, BOLD),
    ("YAMAPANCHAKA_ARAMBHA", Significance::Period, SPAN),
];

/// Every key the texts in hand give a fast, sorted for the binary search,
/// with its readings. Nirjala ekadashi waits on a text (C1080), and a key
/// of a text's pack that names no fast is not here.
const FASTS: [(&str, &[Reading]); 42] = [
    ("AJA_EKADASHI", &EKADASHI),
    ("AMALAKI_EKADASHI", &EKADASHI),
    ("APARA_EKADASHI", &EKADASHI),
    ("ASHUNYA_SHAYANA", &ASHUNYA_SHAYANA),
    ("BHIMA_EKADASHI", &EKADASHI),
    ("EKADASHI_GAUDIYA", &EKADASHI_GAUDIYA),
    ("EKADASHI_SMARTA", &EKADASHI),
    ("EKADASHI_SMARTA_RENUNCIANT", &EKADASHI),
    ("EKADASHI_VAISHNAVA", &EKADASHI),
    ("GAURA_PURNIMA", &GAURA_PURNIMA),
    ("HARIBODHINI_EKADASHI", &EKADASHI),
    ("HARIPARIVARTINI_EKADASHI", &EKADASHI),
    ("HARISHAYANI_EKADASHI", &EKADASHI),
    ("HARITALIKA", &HARITALIKA),
    ("INDIRA_EKADASHI", &EKADASHI),
    ("JANMASHTAMI", &JANMASHTAMI),
    ("JANMASHTAMI_VAISHNAVA", &JANMASHTAMI_VAISHNAVA),
    ("KAMADA_EKADASHI", &EKADASHI),
    ("KAMIKA_EKADASHI", &EKADASHI),
    ("MAHA_NAVAMI", &MAHA_NAVAMI),
    ("MOHINI_EKADASHI", &EKADASHI),
    ("MOKSHADA_EKADASHI", &EKADASHI),
    ("NRISIMHA_CHATURDASHI", &NRISIMHA_CHATURDASHI),
    ("PADMINI_EKADASHI", &EKADASHI),
    ("PAPANKUSHA_EKADASHI", &EKADASHI),
    ("PAPMOCHANI_EKADASHI", &EKADASHI),
    ("PARAMA_EKADASHI", &EKADASHI),
    ("PAUSHA_PUTRADA_EKADASHI", &EKADASHI),
    ("PRADOSHA_VRATA", &PRADOSHA_VRATA),
    ("RADHASHTAMI_VAISHNAVA", &RADHASHTAMI_VAISHNAVA),
    ("RAMA_EKADASHI", &EKADASHI),
    ("RAMA_NAVAMI", &RAMA_NAVAMI),
    ("RAMA_NAVAMI_VAISHNAVA", &RAMA_NAVAMI_VAISHNAVA),
    ("SAFALA_EKADASHI", &EKADASHI),
    ("SANKASHTA_CHATURTHI", &SANKASHTA_CHATURTHI),
    ("SHATTILA_EKADASHI", &EKADASHI),
    ("SHIVARATRI", &SHIVARATRI),
    ("SHRAWAN_PUTRADA_EKADASHI", &EKADASHI),
    ("UTPATTIKA_EKADASHI", &EKADASHI),
    ("VARUTHINI_EKADASHI", &EKADASHI),
    ("VIJAYA_EKADASHI", &EKADASHI),
    ("YOGINI_EKADASHI", &EKADASHI),
];

/// The groups of [`NEPAL_KEYS`], whose rows name them by index: each one set
/// of sourced values, in the order the table reads.
const NEPAL_GROUPS: [Group; 27] = [
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: Some(Tradition::Buddhist),
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: Some(Tradition::Hindu),
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &[],
        regions: &["NP", "HILLS"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &[],
        regions: &["NP", "TERAI"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["GURUNG"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["KIRAT"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["MAITHIL", "BHOJPURI"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["NEWAR"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["NEWAR"],
        regions: &["NP", "KATHMANDU_VALLEY"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["SHERPA"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["TAMANG"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["THARU"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &["THARU", "MAITHIL"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: Some(Tradition::Sikh),
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: None,
        tradition: None,
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Observance),
        tradition: None,
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::RegionalEthnic),
        tradition: None,
        communities: &["NEWAR"],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::ReligiousCultural),
        tradition: Some(Tradition::Buddhist),
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::ReligiousCultural),
        tradition: Some(Tradition::Hindu),
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::ReligiousCultural),
        tradition: Some(Tradition::Jain),
        communities: &[],
        regions: &["NP"],
    },
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: None,
        communities: &[],
        regions: &["NP", "NP-P3"],
    },
    // 22: Chhath's days beside the gazetted one, kept by the communities
    // the gazetted day is granted to (C2306).
    Group {
        kind: Some(FestivalKind::ReligiousCultural),
        tradition: Some(Tradition::Hindu),
        communities: &["MAITHIL", "BHOJPURI"],
        regions: &["NP"],
    },
    // 23: the gazette's two Eids, of the Islamic tradition.
    Group {
        kind: Some(FestivalKind::Gazetted),
        tradition: Some(Tradition::Islamic),
        communities: &[],
        regions: &["NP"],
    },
    // 24: the Tharu's own days no gazette sets, Guriya and Gurhi (C2349).
    Group {
        kind: Some(FestivalKind::RegionalEthnic),
        tradition: None,
        communities: &["THARU"],
        regions: &["NP"],
    },
    // 25: the Chepang's Chonam, on the committee's full moon and on the
    // Chepang Sangh's Bhadra 22 (C2428).
    Group {
        kind: Some(FestivalKind::RegionalEthnic),
        tradition: None,
        communities: &["CHEPANG"],
        regions: &["NP"],
    },
    // 26: a Sikh day no gazette sets, Guru Gobind Singh's birthday (C2444).
    Group {
        kind: Some(FestivalKind::ReligiousCultural),
        tradition: Some(Tradition::Sikh),
        communities: &[],
        regions: &["NP"],
    },
];

/// Every key `NEPAL` and `NEPAL_PANCHANGA` ship, sorted for the binary
/// search, with its group in [`NEPAL_GROUPS`].
const NEPAL_KEYS: [(&str, u8); 583] = [
    ("AANPKO_MUJURA_KHANE_DIN", 15),
    ("ACHALA_SAPTAMI", 15),
    ("ADHIKA_MASA_ARAMBHA", 15),
    ("ADUKHA_NAVAMI", 17),
    ("AJA_EKADASHI", 15),
    ("AKASHDEEPADAN_ARAMBHA", 15),
    ("AKHILBALI_PURTI", 15),
    ("AKSHAYA_TRITIYA", 15),
    ("AMALAKI_EKADASHI", 15),
    ("AMAVASYA_SHRADDHA", 19),
    ("AMUKTABHARANA_SAPTAMI", 15),
    ("ANALA_PUNHI", 15),
    ("ANANTA_CHATURDASHI", 15),
    ("ANNAPURNA_JATRA", 15),
    ("APARA_EKADASHI", 15),
    ("APRIL_FOOLS_DAY", 16),
    ("ARANIKO_MEMORIAL_DAY", 16),
    ("ARGHA_SARAI_PARVA", 15),
    ("ARJUNDHARA_MELA", 15),
    ("ARYAGHAT_MADHAV_NARAYAN_MELA", 15),
    ("ASHTAMI_SHRADDHA", 19),
    ("AVIDHAVA_NAVAMI", 19),
    ("BAHIDYO_BOYEGU", 17),
    ("BAISAKH_SNAN_ENDS", 15),
    ("BAKHUMADA", 15),
    ("BALAJU_BAISDHARA_MELA", 15),
    ("BALAMBU_MAHALAXMI_JATRA", 17),
    ("BALA_CHATURDASHI", 15),
    ("BALI_PRATIPADA", 19),
    ("BANEPA_CHANDESHWARI_JATRA", 17),
    ("BASANTA_PANCHAMI", 2),
    ("BHAKTAPUR_BRAHMAYANI_JATRA", 17),
    ("BHAKTAPUR_CHANDI_BHAGAWATI_JATRA", 17),
    ("BHAKTAPUR_CHASUKHEL_CHANDESHWARI_JATRA", 17),
    ("BHAKTAPUR_CHHUMA_GANESH_JATRA", 17),
    ("BHAKTAPUR_MAHAKALI_MAHALAXMI_JATRA", 17),
    ("BHAKTAPUR_SIDDHA_POKHARI_MELA", 15),
    ("BHAL_BHAL_ASHTAMI", 17),
    ("BHANU_JAYANTI", 16),
    ("BHARANI_SHRADDHA", 19),
    ("BHAUMASHTAMI", 15),
    ("BHIMA_EKADASHI", 15),
    ("BHISHMASHTAMI", 15),
    ("BHISHMA_DWADASHI", 15),
    ("BHISHMA_PANCHAKA_ARAMBHA", 15),
    ("BHUMIRAJ", 15),
    ("BHUMI_PUJA", 15),
    ("BILVA_NIMANTRAN", 15),
    ("BIRUDA_PANCHAMI", 15),
    ("BISHALNAGAR_VAISHNAVI_DEVI_JATRA", 17),
    ("BISKET_JATRA_BEGINS", 17),
    ("BISKET_JATRA_ENDS", 17),
    ("BODE_JIBRO_CHHEDNE_JATRA", 17),
    ("BP_SMRITI_DIWAS", 16),
    ("BUDDHAVATAR", 15),
    ("BUDDHA_JAYANTI", 0),
    ("BUDHASHTAMI", 15),
    (
        "CASTE_BASED_DISCRIMINATION_AND_UNTOUCHABILITY_ELIMINATION_DAY",
        16,
    ),
    ("CHAALA", 15),
    ("CHAITE_DASHAIN", 15),
    ("CHAMPA_SHASHTHI", 15),
    ("CHANDI_PURNIMA", 2),
    ("CHANDRA_SHASHTHI", 15),
    ("CHANDRODAYA", 15),
    ("CHANGUNARAYAN_AKHANDA_DEEP_DARSHAN", 15),
    ("CHANGUNARAYAN_CHHINNAMASTA_KILESHWOR_MULRATH_JATRA", 17),
    ("CHANGUNARAYAN_KALASH_JATRA", 17),
    ("CHANGU_MADHAV_NARAYAN_MELA", 15),
    ("CHATHA", 17),
    ("CHATURDASHI_SHRADDHA", 19),
    ("CHATURMAS_BEGINS", 15),
    ("CHATURMAS_ENDS", 15),
    ("CHATURTHI_SHRADDHA", 19),
    ("CHHANDA_DIWAS", 16),
    ("CHHATH", 7),
    ("CHHATH_KHARNA", 22),
    ("CHHATH_NAHAY_KHAY", 22),
    ("CHHATH_SECOND_DAY", 22),
    ("CHHONAM", 25),
    ("CHIR_SWAYEGU", 17),
    ("CHITTADHAR_HRIDAYA_JAYANTI", 17),
    ("CHONAM_PARVA", 25),
    ("CHRISTMAS", 2),
    ("CIVIL_SERVICE_DAY", 16),
    ("CONSTITUTION_DAY", 2),
    ("DAKSHINAMURTI_PUJA", 15),
    ("DARSHA_SHRADDHA", 19),
    ("DAR_KHANE_DIN", 15),
    ("DASHAHARA_SNANA_ARAMBHA", 19),
    ("DASHAMI_SHRADDHA", 19),
    ("DATTATREYA_JAYANTI", 15),
    ("DEMOCRACY_DAY", 2),
    ("DEOPATAN_DESHODDHAR_PUJA", 17),
    ("DEOPATAN_GANGAMAI_RATH_JATRA", 17),
    ("DEOPATAN_TRISHUL_JATRA", 17),
    ("DEVGHAT_MAKAR_SNAN", 15),
    ("DEVI_VISARJAN", 19),
    ("DHANTERAS", 15),
    ("DHANU_SANKRANTI", 15),
    ("DHANVANTARI_JAYANTI", 15),
    ("DHANYA_PURNIMA", 2),
    ("DHAPAKHEL_NAGDAHA", 15),
    ("DILA_CHARHE", 17),
    ("DILLA_PUNHI", 17),
    ("DISHI_CHARHE", 17),
    ("DRONA_NAVAMI", 15),
    ("DURA_MHAIPRU_NAKUMA", 5),
    ("DURVA_ASHTAMI", 19),
    ("DVAPARA_YUGADI", 15),
    ("DWADASHI_SHRADDHA", 19),
    ("DWITIYA_SHRADDHA", 19),
    ("EARTHQUAKE_SAFETY_DAY", 16),
    ("EARTH_DAY", 16),
    ("EID_AL_ADHA", 23),
    ("EID_AL_FITR", 23),
    ("EKADASHI_GAUDIYA", 19),
    ("EKADASHI_SHRADDHA", 19),
    ("EKADASHI_SMARTA", 19),
    ("EKADASHI_SMARTA_RENUNCIANT", 19),
    ("EKADASHI_VAISHNAVA", 19),
    ("ELECTION_DAY", 16),
    ("FAGU_PURNIMA", 3),
    ("FALGUNANDA_JAYANTI", 16),
    ("FULKHARKA_GANGAJAMUNA_MELA", 15),
    ("GAIDU_PUJA", 15),
    ("GAI_JATRA", 9),
    ("GAI_PUJA", 2),
    ("GANESHA_CHATURTHI", 15),
    ("GANGAUR_PUJA_ARAMBHA", 15),
    ("GANGA_DASHAHARA", 19),
    ("GANGA_PUJA", 15),
    ("GANGA_SAPTAMI", 15),
    ("GATHAMUGA_CHARHE", 17),
    ("GATILA", 15),
    ("GAURA_PARVA", 2),
    ("GAURA_SAPTAMI", 15),
    ("GAURI_VRAT", 15),
    ("GAYA_MAUNI_AUNSI", 15),
    ("GEN_Z_MARTYRS_DAY", 16),
    ("GHANTAKARNA_CHATURDASHI", 15),
    ("GHODE_JATRA", 9),
    ("GITA_JAYANTI", 15),
    ("GLOBAL_DAY_OF_PARENTS", 16),
    ("GLOBAL_HANDWASHING_DAY", 16),
    ("GLOBAL_TIGER_DAY", 16),
    ("GOPASHTAMI", 15),
    ("GORAKHNATH_JAYANTI", 15),
    ("GORU_PUJA", 2),
    ("GOSAIKUNDA_SNANA_ARAMBHA", 15),
    ("GOSAIKUNDA_SNANA_SAMAPTI", 15),
    ("GOVARDHAN_PUJA", 2),
    ("GOVATSA_DWADASHI", 19),
    ("GOVINDA_DWADASHI", 15),
    ("GUGA_NAVAMI", 15),
    ("GUHYESHWARI_JATRA", 17),
    ("GUNLA_BEGINS", 17),
    ("GUNLA_ENDS", 17),
    ("GURHI_PARVA", 24),
    ("GURIYA_PARVA", 24),
    ("GURU_GOBIND_SINGH_JAYANTI", 26),
    ("GURU_NANAK_JAYANTI", 14),
    ("GURU_PADMASAMBHAVA_JAYANTI", 18),
    ("GURU_PURNIMA", 15),
    ("GYALPO_LHOSAR", 10),
    ("HALI_TIHAR", 15),
    ("HANUMAN_JAYANTI", 15),
    ("HARIBODHINI_EKADASHI", 15),
    ("HARIPARIVARTINI_EKADASHI", 15),
    ("HARISHAYANI_EKADASHI", 15),
    ("HARITALIKA", 1),
    ("HATYAMOCHANA_SNANA", 15),
    ("HAYAGRIVA_JAYANTI", 15),
    ("HETAUDA_KUSHMANDA_SAROBAR_MELA", 15),
    ("HILE_JATRA", 15),
    ("HOLIKA", 19),
    ("HOLI_HILLS", 3),
    ("HOLI_TERAI", 4),
    ("HUMAN_RIGHTS_DAY", 16),
    ("INDIRA_EKADASHI", 15),
    ("INDRADAHA_SNAN", 17),
    ("INDRADHWAJA_PATAN", 17),
    ("INDRADHWAJA_UTTHAN", 17),
    ("INDRA_JATRA", 9),
    ("INTERNATIONAL_ANTI_CORRUPTION_DAY", 16),
    ("INTERNATIONAL_CHILDHOOD_CANCER_DAY", 16),
    ("INTERNATIONAL_CIVIL_AVIATION_DAY", 16),
    ("INTERNATIONAL_CUSTOMS_DAY", 16),
    ("INTERNATIONAL_DANCE_DAY", 16),
    (
        "INTERNATIONAL_DAY_AGAINST_DRUG_ABUSE_AND_ILLICIT_TRAFFICKING",
        16,
    ),
    ("INTERNATIONAL_DAY_AGAINST_NUCLEAR_TESTS", 16),
    ("INTERNATIONAL_DAY_FOR_BIOLOGICAL_DIVERSITY", 16),
    ("INTERNATIONAL_DAY_FOR_DISASTER_RISK_REDUCTION", 16),
    ("INTERNATIONAL_DAY_FOR_THE_ABOLITION_OF_SLAVERY", 16),
    (
        "INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_RACIAL_DISCRIMINATION",
        16,
    ),
    (
        "INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_SEXUAL_VIOLENCE_IN_CONFLICT",
        16,
    ),
    (
        "INTERNATIONAL_DAY_FOR_THE_ELIMINATION_OF_VIOLENCE_AGAINST_WOMEN",
        16,
    ),
    ("INTERNATIONAL_DAY_FOR_THE_ERADICATION_OF_POVERTY", 16),
    (
        "INTERNATIONAL_DAY_FOR_THE_PRESERVATION_OF_THE_OZONE_LAYER",
        16,
    ),
    (
        "INTERNATIONAL_DAY_FOR_THE_TOTAL_ELIMINATION_OF_NUCLEAR_WEAPONS",
        16,
    ),
    ("INTERNATIONAL_DAY_FOR_TOLERANCE", 16),
    ("INTERNATIONAL_DAY_FOR_UNIVERSAL_ACCESS_TO_INFORMATION", 16),
    ("INTERNATIONAL_DAY_OF_ACTION_FOR_WOMEN_S_HEALTH", 16),
    ("INTERNATIONAL_DAY_OF_COOPERATIVES", 16),
    ("INTERNATIONAL_DAY_OF_EDUCATION", 16),
    ("INTERNATIONAL_DAY_OF_FAMILIES", 16),
    ("INTERNATIONAL_DAY_OF_FAMILY_REMITTANCES", 16),
    ("INTERNATIONAL_DAY_OF_HAPPINESS", 16),
    ("INTERNATIONAL_DAY_OF_HUMAN_SPACE_FLIGHT", 16),
    (
        "INTERNATIONAL_DAY_OF_INNOCENT_CHILDREN_VICTIMS_OF_AGGRESSION",
        16,
    ),
    ("INTERNATIONAL_DAY_OF_NEUTRALITY", 16),
    ("INTERNATIONAL_DAY_OF_NON_VIOLENCE", 16),
    ("INTERNATIONAL_DAY_OF_OLDER_PERSONS", 16),
    ("INTERNATIONAL_DAY_OF_PEACE", 16),
    ("INTERNATIONAL_DAY_OF_PERSONS_WITH_DISABILITIES", 2),
    ("INTERNATIONAL_DAY_OF_RURAL_WOMEN", 16),
    ("INTERNATIONAL_DAY_OF_SIGN_LANGUAGES", 16),
    ("INTERNATIONAL_DAY_OF_SPORT_FOR_DEVELOPMENT_AND_PEACE", 16),
    (
        "INTERNATIONAL_DAY_OF_THE_VICTIMS_OF_ENFORCED_DISAPPEARANCES",
        16,
    ),
    ("INTERNATIONAL_DAY_OF_THE_WORLD_S_INDIGENOUS_PEOPLES", 16),
    ("INTERNATIONAL_DAY_OF_UNITED_NATIONS_PEACEKEEPERS", 16),
    ("INTERNATIONAL_DAY_OF_WOMEN_AND_GIRLS_IN_SCIENCE", 16),
    ("INTERNATIONAL_DAY_OF_YOGA", 16),
    ("INTERNATIONAL_DIGNIFIED_MENSTRUATION_DAY", 16),
    ("INTERNATIONAL_LABOUR_DAY", 2),
    ("INTERNATIONAL_LITERACY_DAY", 16),
    ("INTERNATIONAL_MIGRANTS_DAY", 16),
    ("INTERNATIONAL_MOTHER_LANGUAGE_DAY", 16),
    ("INTERNATIONAL_MOUNTAIN_DAY", 16),
    ("INTERNATIONAL_NURSES_DAY", 16),
    ("INTERNATIONAL_OLYMPIC_DAY", 16),
    ("INTERNATIONAL_SPORTS_JOURNALISTS_DAY", 16),
    ("INTERNATIONAL_STUDENTS_DAY", 16),
    ("INTERNATIONAL_TRANSGENDER_DAY_OF_VISIBILITY", 16),
    ("INTERNATIONAL_VOLUNTEER_DAY", 16),
    ("INTERNATIONAL_WELLNESS_DAY", 16),
    ("INTERNATIONAL_WOMEN_S_DAY", 2),
    ("INTERNATIONAL_YOUTH_DAY", 16),
    ("INTERSEX_AWARENESS_DAY", 16),
    ("JAGANNATH_RATH_JATRA", 15),
    ("JANMASHTAMI", 1),
    ("JITIYA", 13),
    ("JUGA_CHARHE", 17),
    ("JYAPU_DIWAS", 17),
    ("JYA_PUNHI", 17),
    ("KABIR_JAYANTI", 15),
    ("KAG_TIHAR", 2),
    ("KALARATRI", 15),
    ("KALI_YUGADI", 15),
    ("KALKI_JAYANTI", 15),
    ("KAMADA_EKADASHI", 15),
    ("KAMAIYA_MUKTI_DIWAS", 16),
    ("KAMIKA_EKADASHI", 15),
    ("KANDAKARAK_PUJA", 15),
    ("KANYA_SANKRANTI", 15),
    ("KARAKA_CHATURTHI", 19),
    ("KARKATA_SANKRANTI", 15),
    ("KARTIK_SNAN_BEGINS", 15),
    ("KARTIK_SNAN_ENDS", 15),
    ("KASHI_BADA_GANESH_UTSAV", 19),
    ("KATIN_PUNHI", 17),
    ("KAYA_ASHTAMI", 17),
    ("KHADGA_JATRA", 17),
    ("KHANCHI_SARAI_PARVA", 15),
    ("KHEER_KHANE_DIN", 15),
    ("KIJA_PUJA", 17),
    ("KIRAT_SAMAJ_SUDHAR_DIWAS", 16),
    ("KIRTIPUR_BAGH_BHAIRAV_JATRA", 17),
    ("KIRTIPUR_INDRAYANI_JATRA", 17),
    ("KOJAGRAT_PURNIMA", 19),
    ("KOKA_KAUSHIKI_SANGAM_MELA", 15),
    ("KOKHAJA_BIYE", 15),
    ("KRISHNA_ASHTAMI_VRATA", 19),
    ("KRISHNA_GORAKHKALI_PUJA", 19),
    ("KUCHHI_BHOYE", 17),
    ("KUKUR_TIHAR", 2),
    ("KUMARA_JATRA", 17),
    ("KUMAR_SHASHTHI", 15),
    ("KUMBHA_SANKRANTI", 15),
    ("KURMA_JAYANTI", 15),
    ("KUSHE_AUNSI", 15),
    ("KUSHMANDA_NAVAMI", 15),
    ("KWATI_PUNHI", 17),
    ("LAI_CHARHE", 17),
    ("LAKSHMI_PUJA", 1),
    ("LALITPUR_NARSINGH_JATRA", 17),
    ("LANGUAGE_DAY", 21),
    ("LAW_DAY", 16),
    ("LAXMI_PRASAD_DEVKOTA_JAYANTI", 15),
    ("LEKHNATH_PAUDYAL_JAYANTI", 16),
    ("LOKTANTRA_DIWAS", 16),
    ("MADAN_ASHRIT_SMRITI_DIWAS", 16),
    ("MAGHA_SHRADDHA", 19),
    ("MAGHI_THARU", 12),
    ("MAGH_SNAN_BEGINS", 15),
    ("MAGH_SNAN_ENDS", 15),
    ("MAHALAXMI_VRAT_BEGINS", 19),
    ("MAHALAXMI_VRAT_ENDS", 19),
    ("MAHAVIR_JAYANTI", 20),
    ("MAHA_ASHTAMI", 2),
    ("MAHA_NAVAMI", 1),
    ("MAKARA_SANKRANTI", 2),
    ("MAKAR_SNAN", 15),
    ("MANGALA_CHATURTHI", 19),
    ("MANVADI_ASHADHA_PURNIMA", 15),
    ("MANVADI_ASHADHA_SHUKLA_DASHAMI", 15),
    ("MANVADI_ASHWINA_SHUKLA_NAVAMI", 15),
    ("MANVADI_BHADRAPADA_SHUKLA_TRITIYA", 15),
    ("MANVADI_CHAITRA_PURNIMA", 15),
    ("MANVADI_CHAITRA_SHUKLA_TRITIYA", 15),
    ("MANVADI_JYESHTHA_PURNIMA", 15),
    ("MANVADI_KARTIKA_PURNIMA", 15),
    ("MANVADI_KARTIKA_SHUKLA_DWADASHI", 15),
    ("MANVADI_MAGHA_SHUKLA_SAPTAMI", 15),
    ("MANVADI_PAUSHA_SHUKLA_EKADASHI", 15),
    ("MANVADI_PHALGUNA_AMAVASYA", 15),
    ("MANVADI_PHALGUNA_PURNIMA", 15),
    ("MANVADI_SHRAVANA_KRISHNA_ASHTAMI", 15),
    ("MARTYRS_DAY", 2),
    ("MASTA_PURNIMA", 15),
    ("MATATI_CHARHE", 17),
    ("MATA_TIRTHA_AUNSI", 15),
    ("MATINA_PARU", 17),
    ("MATSYANARAYANA_MELA", 15),
    ("MATSYA_JAYANTI", 15),
    ("MESHA_SANKRANTI", 2),
    ("MHA_PUJA", 8),
    ("MICRO_SMALL_AND_MEDIUM_SIZED_ENTERPRISES_DAY", 16),
    ("MINA_SANKRANTI", 15),
    ("MITHUNA_SANKRANTI", 15),
    ("MOHINI_EKADASHI", 15),
    ("MOKSHADA_EKADASHI", 15),
    ("MOTIRAM_JAYANTI", 15),
    ("MUKHA_ASHTAMI", 17),
    ("MUSYADULI", 15),
    ("NAG_PANCHAMI", 15),
    ("NAKWA_DISHI", 17),
    ("NALASWANE_CHARHE", 17),
    ("NALA_MACHHINDRANATH_RATH_JATRA", 17),
    ("NALA_MACHHINDRANATH_SNAN", 17),
    ("NANICHAYA", 15),
    ("NARAK_CHATURDASHI", 15),
    ("NARASIMHA_JAYANTI", 19),
    ("NATIONAL_BHAKKA_DAY", 16),
    ("NATIONAL_CHILDREN_S_DAY", 16),
    ("NATIONAL_DAY_AGAINST_HUMAN_TRAFFICKING", 16),
    ("NATIONAL_DRESS_DAY", 16),
    ("NATIONAL_FILM_DAY", 16),
    ("NATIONAL_FLAG_DAY", 16),
    ("NATIONAL_JOURNALISM_DAY", 16),
    ("NATIONAL_MAGAR_DAY", 16),
    ("NATIONAL_PADDY_DAY", 16),
    ("NATIONAL_RECONCILIATION_DAY", 16),
    ("NATIONAL_SCIENCE_DAY", 16),
    ("NATIONAL_TEA_DAY", 16),
    ("NATIONAL_TOPI_DAY", 16),
    ("NATIONAL_YOGA_DAY", 16),
    ("NAVAMI_SHRADDHA", 19),
    ("NAVARATRA_ARAMBHA", 1),
    ("NEPALI_ARMY_DAY", 15),
    ("NEPAL_NURSING_DAY", 16),
    ("NEPAL_SAMBAT_NEW_YEAR", 8),
    ("NEW_YEAR_S_DAY_AD", 16),
    ("NIMBARKACHARYA_JAYANTI", 15),
    ("NIRJALA_EKADASHI", 15),
    ("NON_RESIDENT_NEPALI_DAY", 16),
    ("NUWAKOT_DUPCHESHWAR_MELA", 15),
    ("PACHALI_BHAIRAV_JATRA", 17),
    ("PADMINI_EKADASHI", 15),
    ("PAHAN_CHARHE", 17),
    ("PANAUTI_JATRA", 17),
    ("PANAUTI_SNAN_MELA", 15),
    ("PANCHAMI_SHRADDHA", 19),
    ("PANGA_VAISHNAVI_DEVI_JATRA", 17),
    ("PAPANKUSHA_EKADASHI", 15),
    ("PAPMOCHANI_EKADASHI", 15),
    ("PARAMA_EKADASHI", 15),
    ("PARASHURAMA_JAYANTI", 15),
    ("PASANG_LHAMU_SMRITI_DIWAS", 16),
    ("PASHUPATINATH_CHHAYA_DARSHAN", 15),
    ("PASHUPATINATH_DAMAN_PUSHPARPAN", 15),
    ("PASHUPATI_HALESI_MELA", 15),
    ("PAUSHA_PUTRADA_EKADASHI", 15),
    ("PEOPLE_S_WAR_DAY", 16),
    ("PHARPING_HARISHANKAR_JATRA", 17),
    ("PHULPATI", 2),
    ("PISHACHAMOCHANA_SHRADDHA", 19),
    ("PI_DAY", 16),
    ("PRADOSHA_VRATA", 15),
    ("PRATIPADA_SHRADDHA", 19),
    ("PRAUSHTHAPADI_SHRADDHA", 19),
    ("PRITHVI_JAYANTI", 2),
    ("PUNCHALI_BHUJA", 15),
    ("PURNIMA_VRATA", 19),
    ("RADHASHTAMI", 15),
    ("RADHA_JANMOTSAV", 15),
    ("RAKSHABANDHAN", 1),
    ("RAMANUJACHARYA_JAYANTI", 15),
    ("RAMA_EKADASHI", 15),
    ("RAMA_NAVAMI", 1),
    ("RAMESHWAR_PUJA", 15),
    ("RATO_MACHHINDRANATH_RATHAROHAN", 17),
    ("RATO_MACHHINDRANATH_RATH_JATRA_BEGINS", 17),
    ("RATO_MACHHINDRANATH_SNAN", 17),
    ("RAVI_SAPTAMI", 19),
    ("REPUBLIC_DAY", 2),
    ("RISHI_PANCHAMI", 15),
    ("ROPAI_JATRA", 15),
    ("SAFALA_EKADASHI", 15),
    ("SAGARMATHA_DAY", 16),
    ("SAKWO_CHANGU_WONE", 17),
    ("SAMVATSARA_ARAMBHA", 15),
    ("SANKASHTA_CHATURTHI", 19),
    ("SANSKRIT_DAY", 15),
    ("SANYASI_MAHALAYA", 19),
    ("SAPTAMI_SHRADDHA", 19),
    ("SARASWATI_AVAHAN", 15),
    ("SATYAYUGADI", 15),
    ("SAUBHAGYA_SHURPADAN", 15),
    ("SETO_MACHHINDRANATH_JATRA", 17),
    ("SETO_MACHHINDRANATH_SNAN", 17),
    ("SHADANANDA_JAYANTI", 15),
    ("SHALYA_DASHAMI", 15),
    ("SHANI_JAYANTI", 15),
    ("SHANKARACHARYA_JAYANTI", 15),
    ("SHASHTHI_SHRADDHA", 19),
    ("SHATTILA_EKADASHI", 15),
    ("SHILA_CHARHE", 17),
    ("SHITALASHTAMI", 15),
    ("SHIVARATRI", 1),
    ("SHIVA_BAIKUNTHA_CHATURDASHI", 15),
    ("SHIVA_PAVITRAROPAN", 15),
    ("SHRAWAN_PUTRADA_EKADASHI", 15),
    ("SHREEGHA_JATRA", 17),
    ("SHREE_BALLABH_JAYANTI", 15),
    ("SHUKLA_ASHTAMI_VRATA", 19),
    ("SHUKLA_GORAKHKALI_PUJA", 19),
    ("SILANGA_MAHARUDRA_KOTIHOM_MELA", 15),
    ("SIMHA_SANKRANTI", 15),
    ("SINDOOR_JATRA", 17),
    ("SITA_NAVAMI", 15),
    ("SITHI_CHARHE", 17),
    ("SITHI_NAKHA", 17),
    ("SI_PUNHI", 17),
    ("SKANDA_SHASHTHI", 15),
    ("SOCIAL_SERVICE_DAY", 16),
    ("SOMAVATI_AMAVASYA", 19),
    ("SONAM_LHOSAR", 11),
    ("SORHA_SHRADDHA_ARAMBHA", 15),
    ("SORHA_SHRADDHA_SAMAPTI", 15),
    ("SUKHRATRI", 15),
    ("SURYA_PUJA", 15),
    ("SURYA_SHASHTHI", 15),
    ("SWASTHANI_VRAT_BEGINS", 15),
    ("SWASTHANI_VRAT_ENDS", 15),
    ("SWONTI_CHARHE", 17),
    ("SYAKWA_TYAKWA", 17),
    ("TAMU_LHOSAR", 5),
    ("THANKOT_MAHALAXMI_JATRA", 17),
    ("THIMI_BALKUMARI_JATRA", 17),
    ("TILAKUNDA_CHATURTHI", 15),
    ("TOKHA_CHANDESHWARI_JATRA", 17),
    ("TOKHA_SAPAN_TIRTHA_SNAN", 15),
    ("TOL_LHOSAR", 15),
    ("TRAYODASHI_SHRADDHA", 19),
    ("TRETAYUGADI", 15),
    ("TRITIYA_SHRADDHA", 19),
    ("TULASI_DAL_RAKHNE", 15),
    ("TULASI_PIYE", 15),
    ("TULASI_ROPANA", 15),
    ("TULASI_VIVAHA", 15),
    ("TULA_SANKRANTI", 15),
    ("TULSIDAS_JAYANTI", 15),
    ("UBHAULI", 6),
    ("UDHAULI", 6),
    ("UNITED_NATIONS_DAY", 16),
    ("UPAKARMA_MADHYANDINA", 19),
    ("UPAKARMA_SAMAVEDI", 19),
    ("UPAKARMA_TAITTIRIYA", 19),
    ("UPANGA_LALITA_VRATA", 15),
    ("UTPATTIKA_EKADASHI", 15),
    ("VAISHAKHA_SNANA_ARAMBHA", 15),
    ("VALENTINE_S_DAY", 16),
    ("VAMANA_DWADASHI", 15),
    ("VARAHA_JAYANTI", 15),
    ("VARUTHINI_EKADASHI", 15),
    ("VASTU_DIWAS", 16),
    ("VAT_SAVITRI_VRAT", 19),
    ("VAYU_ASHTAMI", 15),
    ("VIJAYA_DASHAMI", 1),
    ("VIJAYA_EKADASHI", 15),
    ("VISHWAKARMA_PUJA", 15),
    ("VIVAH_PANCHAMI", 15),
    ("VRISHABHA_SANKRANTI", 15),
    ("VRISHCHIKA_SANKRANTI", 15),
    ("VYASA_JAYANTI", 15),
    ("WALKE_PARVA", 15),
    ("WATU_MAGH_JATRA", 17),
    ("WORLD_AIDS_DAY", 16),
    ("WORLD_ALZHEIMER_S_DAY", 16),
    ("WORLD_ANIMAL_DAY", 16),
    ("WORLD_ART_DAY", 16),
    ("WORLD_AUTISM_AWARENESS_DAY", 16),
    ("WORLD_BEE_DAY", 16),
    ("WORLD_BICYCLE_DAY", 16),
    ("WORLD_BLOOD_DONOR_DAY", 16),
    ("WORLD_BOOK_AND_COPYRIGHT_DAY", 16),
    ("WORLD_BREASTFEEDING_WEEK", 16),
    ("WORLD_CANCER_DAY", 16),
    ("WORLD_CHILDREN_S_DAY", 16),
    ("WORLD_CITIES_DAY", 16),
    ("WORLD_CONSUMER_RIGHTS_DAY", 16),
    ("WORLD_CULTURE_DAY", 16),
    ("WORLD_DAY_AGAINST_CHILD_LABOUR", 16),
    ("WORLD_DAY_AGAINST_TRAFFICKING_IN_PERSONS", 16),
    ("WORLD_DAY_FOR_SAFETY_AND_HEALTH_AT_WORK", 16),
    ("WORLD_DAY_OF_SOCIAL_JUSTICE", 16),
    ("WORLD_DAY_TO_COMBAT_DESERTIFICATION_AND_DROUGHT", 16),
    ("WORLD_DEVELOPMENT_INFORMATION_DAY", 16),
    ("WORLD_DIABETES_DAY", 16),
    ("WORLD_ELDER_ABUSE_AWARENESS_DAY", 16),
    ("WORLD_ENVIRONMENT_DAY", 16),
    ("WORLD_FIRST_AID_DAY", 16),
    ("WORLD_FOOD_DAY", 16),
    ("WORLD_FREEDOM_DAY", 16),
    ("WORLD_HEALTH_DAY", 16),
    ("WORLD_HEART_DAY", 16),
    ("WORLD_HEPATITIS_DAY", 16),
    ("WORLD_HERITAGE_DAY", 16),
    ("WORLD_HYPERTENSION_DAY", 16),
    ("WORLD_IMMUNIZATION_WEEK", 16),
    ("WORLD_INTELLECTUAL_PROPERTY_DAY", 16),
    ("WORLD_LEPROSY_DAY", 16),
    ("WORLD_MALARIA_DAY", 16),
    ("WORLD_MEDITATION_DAY", 16),
    ("WORLD_MENTAL_HEALTH_DAY", 16),
    ("WORLD_METEOROLOGICAL_DAY", 16),
    ("WORLD_MUSIC_DAY", 16),
    ("WORLD_NGO_DAY", 16),
    ("WORLD_NO_TOBACCO_DAY", 16),
    ("WORLD_OCEANS_DAY", 16),
    ("WORLD_ORAL_HEALTH_DAY", 16),
    ("WORLD_PATIENT_SAFETY_DAY", 16),
    ("WORLD_PHARMACISTS_DAY", 16),
    ("WORLD_PHILOSOPHY_DAY", 16),
    ("WORLD_PHOTOGRAPHY_DAY", 16),
    ("WORLD_PHYSIOTHERAPY_DAY", 16),
    ("WORLD_PNEUMONIA_DAY", 16),
    ("WORLD_POETRY_DAY", 16),
    ("WORLD_POPULATION_DAY", 16),
    ("WORLD_POST_DAY", 16),
    ("WORLD_PRESS_FREEDOM_DAY", 16),
    ("WORLD_RABIES_DAY", 16),
    ("WORLD_RADIOGRAPHY_DAY", 16),
    ("WORLD_RADIO_DAY", 16),
    ("WORLD_RED_CROSS_DAY", 16),
    ("WORLD_REFUGEE_DAY", 16),
    ("WORLD_REMEMBRANCE_AND_RECONCILIATION_DAY", 16),
    ("WORLD_SCIENCE_DAY_FOR_PEACE_AND_DEVELOPMENT", 16),
    ("WORLD_SIGHT_DAY", 16),
    ("WORLD_SMILE_DAY", 16),
    ("WORLD_SOIL_DAY", 16),
    ("WORLD_STANDARDS_DAY", 16),
    ("WORLD_SUICIDE_PREVENTION_DAY", 16),
    ("WORLD_TEACHERS_DAY", 16),
    ("WORLD_TELECOMMUNICATION_AND_INFORMATION_SOCIETY_DAY", 16),
    ("WORLD_TELEVISION_DAY", 16),
    ("WORLD_THEATRE_DAY", 16),
    ("WORLD_TOILET_DAY", 16),
    ("WORLD_TOURISM_DAY", 16),
    ("WORLD_TUBERCULOSIS_DAY", 16),
    ("WORLD_WATER_DAY", 16),
    ("WORLD_WETLANDS_DAY", 16),
    ("WORLD_WILDLIFE_DAY", 16),
    ("WORLD_YOUTH_SKILLS_DAY", 16),
    ("YALA_PANCHADAN", 17),
    ("YAMADEEPADAN", 15),
    ("YAMAPANCHAKA_ARAMBHA", 15),
    ("YAMA_DWITIYA", 1),
    ("YOGINI_EKADASHI", 15),
    ("YOMARI_PUNHI", 8),
    ("YOSIN_PATAN", 17),
    ("YOSIN_UTTHAN", 17),
    ("ZERO_DISCRIMINATION_DAY", 16),
];

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_sorted_for_its_search_and_names_real_groups() {
        assert!(
            NEPAL_KEYS
                .windows(2)
                .all(|pair| matches!(pair, [a, b] if a.0 < b.0))
        );
        assert!(
            NEPAL_KEYS
                .iter()
                .all(|row| usize::from(row.1) < NEPAL_GROUPS.len())
        );
    }

    /// Every shipped reading is sorted for its search, names a shipped
    /// rule, and shares its festival with another tradition's reading:
    /// a festival read one way only is no variant (C2141).
    #[test]
    fn every_reading_is_one_of_two_of_a_shipped_festival() {
        use crate::festival::{EkadashiRule, FestivalRule};

        assert!(
            Variant::SHIPPED
                .windows(2)
                .all(|pair| matches!(pair, [a, b] if a.0 < b.0))
        );
        let mut keys: Vec<String> = FestivalRule::dharmasindhu()
            .into_iter()
            .chain(FestivalRule::nepal_panchanga())
            .chain(FestivalRule::hari_bhakti_vilasa())
            .map(|rule| rule.key)
            .collect();
        keys.extend(EkadashiRule::dharmasindhu().into_iter().map(|r| r.key));
        keys.push(EkadashiRule::hari_bhakti_vilasa().key);
        for &(key, festival, observer) in &Variant::SHIPPED {
            assert!(
                keys.iter().any(|held| held == key),
                "{key} is no shipped rule"
            );
            assert_ne!(observer, FestivalObserver::Every, "{key}");
            let others = Variant::SHIPPED
                .iter()
                .filter(|row| row.1 == festival && row.2 != observer)
                .count();
            assert!(others > 0, "{key}: {festival} has no other reading");
        }
    }

    #[test]
    fn a_mark_is_sorted_shipped_raises_its_key_and_leaves_a_gazetted_holiday_alone() {
        assert!(
            MARKS
                .windows(2)
                .all(|pair| matches!(pair, [a, b] if a.0 < b.0))
        );
        assert!(
            NAMES
                .windows(2)
                .all(|pair| matches!(pair, [a, b] if a.0 < b.0))
        );
        for &(key, tier, _) in &MARKS {
            assert!(
                NEPAL_KEYS.binary_search_by_key(&key, |row| row.0).is_ok(),
                "{key} is not a Nepal key"
            );
            let unmarked = FestivalMeta::nepal_unmarked(key);
            assert!(tier < unmarked.tier(), "{key}'s mark does not raise it");
            assert!(
                super::super::nepal_gazette_scope(key, None)
                    .is_none_or(|(scope, _)| scope == HolidayScope::OfficesOpen),
                "{key}: a gazetted holiday takes the clause's tier"
            );
        }
        for &(key, ..) in &NAMES {
            assert!(
                NEPAL_KEYS.binary_search_by_key(&key, |row| row.0).is_ok(),
                "{key} is not a Nepal key"
            );
            for names in FestivalMeta::nepal(key).names {
                let checked = names.check();
                assert!(checked.is_ok(), "{key}: {checked:?}");
            }
        }
    }

    #[test]
    fn every_national_key_has_a_nationwide_holiday_in_the_notice() {
        for &(key, _) in &NEPAL_KEYS {
            if FestivalMeta::nepal(key).tier() == Significance::National {
                assert!(
                    super::super::nepal_gazette_scope(key, None)
                        .is_some_and(|(scope, _)| scope == HolidayScope::National),
                    "{key} is NATIONAL and VS 2083's notice gives the country no holiday for it"
                );
            }
        }
    }

    #[test]
    fn the_fasts_are_sorted_for_their_search_and_every_reading_says_something() {
        assert!(
            FASTS
                .windows(2)
                .all(|pair| matches!(pair, [a, b] if a.0 < b.0))
        );
        assert!(FASTS.iter().flat_map(|row| row.1).all(|reading| {
            !reading.source.is_empty()
                && (reading.kind.is_some() || reading.start.is_some() || reading.end.is_some())
        }));
        // A concession follows the reading it stands in for.
        assert!(
            FASTS
                .iter()
                .all(|row| row.1.first().is_some_and(|first| !first.if_unable))
        );
    }

    #[test]
    fn every_fast_names_a_shipped_rule_and_the_ekadashis_fall_on_an_eleventh() {
        use crate::festival::{EkadashiRule, FestivalRule};
        use teistro_core::catalogue::Tithi;

        let mut rules = FestivalRule::dharmasindhu();
        rules.extend(FestivalRule::nepal());
        rules.extend(FestivalRule::nepal_panchanga());
        rules.extend(FestivalRule::hari_bhakti_vilasa());
        let mut ekadashis = EkadashiRule::dharmasindhu();
        ekadashis.push(EkadashiRule::hari_bhakti_vilasa());
        for &(key, readings) in &FASTS {
            let rule = rules.iter().find(|rule| rule.key == key);
            let fast = ekadashis.iter().any(|rule| rule.key == key);
            assert!(rule.is_some() || fast, "{key} is no shipped rule");
            let of_ekadashi = readings.first().map(|first| first.source)
                == EKADASHI.first().map(|first| first.source);
            if of_ekadashi && !fast {
                let tithi = rule.and_then(|rule| rule.occurs.tithi());
                assert!(
                    matches!(tithi, Some(Tithi::ShuklaEkadashi | Tithi::KrishnaEkadashi)),
                    "{key} is not kept on an 11th"
                );
            }
        }
    }

    #[test]
    fn a_key_the_table_lacks_is_unsourced_in_every_field() {
        assert!(FestivalMeta::nepal("NO_SUCH_RULE").is_empty());
    }

    #[test]
    fn a_filter_reads_each_field_and_an_unset_field_fails_it() {
        let meta = FestivalMeta::nepal("BUDDHA_JAYANTI");
        let by_tradition = |tradition| MetaFilter {
            traditions: vec![tradition],
            ..MetaFilter::default()
        };
        assert!(by_tradition(Tradition::Buddhist).admits(&meta));
        assert!(!by_tradition(Tradition::Jain).admits(&meta));
        assert!(!by_tradition(Tradition::Jain).admits(&FestivalMeta::default()));
        let in_india = MetaFilter {
            regions: vec!["IN".to_owned()],
            ..MetaFilter::default()
        };
        assert!(!in_india.admits(&meta));
        assert!(MetaFilter::default().admits(&FestivalMeta::default()));
        assert!(
            !MetaFilter {
                kinds: vec![FestivalKind::Observance],
                ..MetaFilter::default()
            }
            .admits(&meta)
        );
    }

    /// Every name a region leads with or lists is a festival name in each
    /// locale: a key no locale names reaches a reader as the key (C2312).
    #[test]
    fn every_shipped_name_is_named_in_every_locale() -> Result<(), Box<dyn std::error::Error>> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../intl/i18n");
        let mut locales = 0;
        for dir in std::fs::read_dir(&root)? {
            let file = dir?.path().join("sdk.entity.json");
            let Ok(text) = std::fs::read_to_string(&file) else {
                continue;
            };
            let entities: serde_json::Value = serde_json::from_str(&text)?;
            // A regional locale (en-Latn-NP) holds only what it says otherwise
            // and falls back to its base for the festivals.
            let Some(festivals) = entities.get("festival") else {
                continue;
            };
            for &(key, lead, aliases, _, _) in &NAMES {
                for name in lead.iter().chain(aliases) {
                    assert!(
                        festivals.get(name).is_some(),
                        "{key}'s name {name} is not named in {}",
                        file.display()
                    );
                }
            }
            locales += 1;
        }
        assert!(
            locales >= 5,
            "{locales} locales read under {}",
            root.display()
        );
        Ok(())
    }

    /// Nepal leads the Makara and Karkata sankrantis with the month they
    /// open and keeps the sign's name beside it; Mesha's leads with the new
    /// year it opens (C2341); the others lead with the sign and keep the
    /// month's (C2312).
    #[test]
    fn nepal_names_a_sankranti_by_its_month() {
        let lead_and_aliases = |key: &str| {
            FestivalNames::shipped(key)
                .into_iter()
                .map(|names| (names.lead, names.aliases))
                .collect::<Vec<_>>()
        };
        let named = |names: &[&str]| {
            names
                .iter()
                .map(|&name| name.to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            lead_and_aliases("MAKARA_SANKRANTI"),
            [(
                Some("MAGHE_SANKRANTI".to_owned()),
                named(&[
                    "MAKARA_SANKRANTI",
                    "GHYU_CHAKU_KHANE_DIN",
                    "UTTARAYANA_ARAMBHA",
                    "GHYA_CHAKU_SALHU"
                ])
            )]
        );
        assert_eq!(
            lead_and_aliases("KARKATA_SANKRANTI"),
            [(
                Some("SAUNE_SANKRANTI".to_owned()),
                named(&[
                    "KARKATA_SANKRANTI",
                    "SHRAWAN_SANKRANTI",
                    "DAKSHINAYANA_ARAMBHA",
                    "LUTO_FALNE_DIN"
                ])
            )]
        );
        assert_eq!(
            lead_and_aliases("MESHA_SANKRANTI"),
            [(
                Some("NAYA_BARSHA".to_owned()),
                named(&["MESHA_SANKRANTI", "BAISAKH_SANKRANTI"])
            )]
        );
        // The ministry's yearly notices call Baisakh 1 the new year, and
        // Prithvi Jayanti by its own name with National Unity Day beside it
        // (C2340, C2341).
        assert_eq!(
            lead_and_aliases("PRITHVI_JAYANTI"),
            [(None, named(&["RASHTRIYA_EKATA_DIWAS"]))]
        );
    }

    #[test]
    fn nepal_names_the_upakarma_janai_purnima_and_basanta_panchami_saraswati_puja() {
        let first = |key: &str| {
            FestivalMeta::nepal(key)
                .names
                .first()
                .map(|names| (names.lead.clone(), names.aliases.clone()))
        };
        let owned = |keys: &[&str]| keys.iter().map(|&key| key.to_owned()).collect::<Vec<_>>();
        assert_eq!(
            first("UPAKARMA_MADHYANDINA"),
            Some((
                Some("JANAI_PURNIMA".to_owned()),
                owned(&["UPAKARMA_MADHYANDINA", "RISHI_TARPANI"])
            ))
        );
        assert_eq!(
            first("BASANTA_PANCHAMI"),
            Some((None, owned(&["SARASWATI_PUJA", "SHREE_PANCHAMI"])))
        );
    }
}
