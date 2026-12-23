//! The `i18n/` conventions: a root holding one directory per locale, each
//! with `_meta.json` and one JSON file per namespace; nested objects whose
//! leaves are messages, or entity records in the entity namespace; keys as
//! dotted paths. Loading validates the shape (names, kinds, types) and
//! nothing about the content; the content gates are [`crate::validate`].

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The base locale: complete by definition, the source of keys and
/// parameters for every other locale.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// use teistro_intl::source::BASE_LOCALE;
///
/// // Complete by definition: no fallback behind it.
/// assert!(tree.locales[BASE_LOCALE].meta.fallback.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub const BASE_LOCALE: &str = "en-Latn";
/// The locale metadata file inside every locale directory.
///
/// ```
/// use teistro_intl::sdk_root;
/// use teistro_intl::source::META_FILE;
///
/// assert!(sdk_root().join("ne-Deva-NP").join(META_FILE).is_file());
/// ```
pub const META_FILE: &str = "_meta.json";
/// The namespace whose leaves are entity records rather than messages.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let english = tree.base().ok_or("the base locale")?;
/// use teistro_intl::source::{ENTITY_NAMESPACE, Entry};
///
/// // Its leaves are records; every other namespace's are messages.
/// let entities = &english.namespaces[ENTITY_NAMESPACE];
/// assert!(matches!(entities.entries["graha.SUN"], Entry::Entity(_)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub const ENTITY_NAMESPACE: &str = "sdk.entity";
/// The entity form every record must carry.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let english = tree.base().ok_or("the base locale")?;
/// use teistro_intl::source::NAME_FORM;
///
/// let sun = english.entity("graha.SUN").ok_or("the Sun")?;
/// assert_eq!(sun.form(NAME_FORM), Some("Sun"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub const NAME_FORM: &str = "name";

/// Text direction.
///
/// ```
/// use teistro_intl::source::Direction;
///
/// assert_eq!(Direction::default(), Direction::Ltr);
/// assert_eq!(serde_json::from_str::<Direction>(r#""rtl""#)?, Direction::Rtl);
/// # Ok::<(), serde_json::Error>(())
/// ```
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    /// Left to right.
    #[default]
    Ltr,
    /// Right to left.
    Rtl,
}

/// What a locale promises about coverage.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// use teistro_intl::source::Completeness;
///
/// // English and Nepali are gated complete; Hindi and Sanskrit fall back.
/// assert_eq!(tree.locales["ne-Deva-NP"].meta.completeness, Completeness::Strict);
/// assert_eq!(tree.locales["hi-Deva-IN"].meta.completeness, Completeness::Base);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Completeness {
    /// Every base key is present; gated. SDK-shipped locales.
    #[default]
    Strict,
    /// Missing keys fall back along the chain. Consumer packs.
    Base,
}

/// The patterns of one list type, CLDR style: `{0}` and `{1}`.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let nepali = &tree.locales["ne-Deva-NP"];
/// let and = &nepali.meta.list_patterns["and"];
/// assert_eq!(and.pair, "{0} र {1}");
/// assert_eq!(and.middle, "{0}, {1}");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ListPattern {
    /// Two items.
    pub pair: String,
    /// Joining the accumulated start to a middle item.
    pub middle: String,
    /// Joining the accumulated start to the last item.
    pub end: String,
}

/// One part of the day: the hour it starts at, and the key the locale
/// names it by (`sdk.calendar.dayPeriod.morning`).
///
/// The parts are stated in order and the last wraps around midnight, so
/// `[4 morning, 12 afternoon, 16 evening, 20 night]` puts hours 0 to 3 in
/// `night` without anyone writing two entries for it.
///
/// ```
/// use teistro_intl::source::default_day_periods;
///
/// let first = &default_day_periods()[0];
/// assert_eq!((first.from, first.key.as_str()), (4, "morning"));
/// ```
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DayPeriod {
    /// The first hour of the part, 0 to 23.
    pub from: u8,
    /// The key under `sdk.calendar.dayPeriod.` that names it.
    pub key: String,
}

/// The parts of the day a locale falls back to when it states none: the
/// division English and Nepali share. A language whose day divides
/// elsewhere states its own, which is what the field is for.
///
/// ```
/// use teistro_intl::source::default_day_periods;
///
/// let keys: Vec<String> = default_day_periods().into_iter().map(|period| period.key).collect();
/// assert_eq!(keys, ["morning", "afternoon", "evening", "night"]);
/// ```
#[must_use]
pub fn default_day_periods() -> Vec<DayPeriod> {
    [
        (4, "morning"),
        (12, "afternoon"),
        (16, "evening"),
        (20, "night"),
    ]
    .into_iter()
    .map(|(from, key)| DayPeriod {
        from,
        key: String::from(key),
    })
    .collect()
}

/// Whether a division is the one every locale takes when it states none.
fn is_default_day_periods(periods: &[DayPeriod]) -> bool {
    periods == default_day_periods()
}

/// `_meta.json`.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let nepali = &tree.locales["ne-Deva-NP"];
/// // Devanagari digits in the Indian grouping, falling back to English.
/// let meta = &nepali.meta;
/// assert_eq!((meta.numbering_system.as_str(), meta.grouping.as_slice()), ("deva", &[3, 2][..]));
/// assert_eq!(meta.fallback, ["en-Latn"]);
/// assert_eq!(meta.contexts["gender"], ["m", "f", "n"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Meta {
    /// The locale tag; must equal the directory name.
    pub locale: String,
    /// Text direction.
    #[serde(default)]
    pub direction: Direction,
    /// The CLDR numbering system every number renders in.
    #[serde(default = "latn")]
    pub numbering_system: String,
    /// Digit group sizes from the right; the last repeats (`[3, 2]` for
    /// the Indian grouping).
    #[serde(default = "three")]
    pub grouping: Vec<u8>,
    /// The decimal separator.
    #[serde(default = "full_stop")]
    pub decimal: char,
    /// The group separator.
    #[serde(default = "comma")]
    pub group: char,
    /// The fallback chain, nearest first, ending in the base locale for a
    /// non-base locale.
    #[serde(default)]
    pub fallback: Vec<String>,
    /// What the locale promises.
    #[serde(default)]
    pub completeness: Completeness,
    /// The contexts messages may select on, each with its closed value set.
    #[serde(default)]
    pub contexts: BTreeMap<String, Vec<String>>,
    /// The default term style.
    #[serde(default)]
    pub term_style: Option<String>,
    /// List patterns by type (`and`, `or`).
    #[serde(default)]
    pub list_patterns: BTreeMap<String, ListPattern>,
    /// The parts of the day, in order, the last wrapping past midnight.
    /// A locale that states none takes the division English and Nepali
    /// share ([`default_day_periods`]).
    ///
    /// Written back only when it is not that division, so a locale that
    /// made no choice keeps saying nothing and a derived locale does not
    /// gain a field its source never had.
    #[serde(
        default = "default_day_periods",
        skip_serializing_if = "is_default_day_periods"
    )]
    pub day_periods: Vec<DayPeriod>,
    /// The namespaces no reviewer has signed off, each shipped so that a
    /// reader can see it: a render from one says `is_draft`
    /// (`03-design/intl-engine-and-packs.md`, QUESTIONS.md Q42). A strict
    /// locale may name none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub draft: Vec<String>,
}

impl Meta {
    /// Whether a key lies in a namespace this locale marks unreviewed.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// // No shipped namespace is marked; a third party's pack may be.
    /// let mut hindi = tree.locales["hi-Deva-IN"].meta.clone();
    /// assert!(!hindi.is_draft("sdk.calendar.time.numeric"));
    /// hindi.draft = vec![String::from("sdk.calendar")];
    /// assert!(hindi.is_draft("sdk.calendar.time.numeric"));
    /// assert!(!hindi.is_draft("sdk.entity.graha.SUN"));
    /// assert!(!hindi.is_draft("sdk.calendarish"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn is_draft(&self, key: &str) -> bool {
        self.draft.iter().any(|namespace| {
            key.strip_prefix(namespace.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        })
    }

    /// The key of the part of the day an hour falls in.
    ///
    /// The parts are in order and the last wraps, so an hour before the
    /// first belongs to the last: under the default division, two o'clock
    /// is `night`.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// let english = tree.base().ok_or("the base locale")?;
    /// // The last part wraps past midnight.
    /// assert_eq!(english.meta.day_period(2), "night");
    /// assert_eq!(english.meta.day_period(4), "morning");
    /// assert_eq!(english.meta.day_period(13), "afternoon");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn day_period(&self, hour: u8) -> &str {
        self.day_periods
            .iter()
            .rev()
            .find(|period| hour >= period.from)
            .or_else(|| self.day_periods.last())
            .map_or("night", |period| period.key.as_str())
    }
}

fn latn() -> String {
    String::from("latn")
}

fn three() -> Vec<u8> {
    vec![3]
}

const fn full_stop() -> char {
    '.'
}

const fn comma() -> char {
    ','
}

/// An entity record: named forms, a gender from the `gender` context,
/// and an optional glyph.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let nepali = &tree.locales["ne-Deva-NP"];
/// let sun = nepali.entity("graha.SUN").ok_or("the Sun")?;
/// assert_eq!(sun.name(), "सूर्य");
/// assert_eq!((sun.glyph.as_deref(), sun.gender.as_deref()), (Some("☉"), Some("m")));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entity {
    /// The forms by name: `short`, `name`, `prose`, `iast`, and any the
    /// locale adds.
    pub forms: BTreeMap<String, String>,
    /// The grammatical gender, a value of the `gender` context.
    pub gender: Option<String>,
    /// The glyph.
    pub glyph: Option<String>,
    /// The other names the member goes by in the locale (`बृहस्पति` for
    /// `गुरु`): read by a lookup, never rendered.
    pub also: Vec<String>,
    /// The names, of the record's own, that are everyday words too
    /// (`गुरु`, a teacher).
    pub everyday: Vec<String>,
}

/// The field of a record listing the other names it goes by.
pub(crate) const ALSO: &str = "also";

/// The field of a record listing its names that are everyday words.
const EVERYDAY: &str = "everyday";

impl Entity {
    /// A form by name; `glyph` is a form too.
    ///
    /// ```
    /// # use teistro_intl::source::Entity;
    /// #
    /// # let mut sun = Entity::default();
    /// # sun.forms.insert(String::from("name"), String::from("Sun"));
    /// # sun.forms.insert(String::from("prose"), String::from("the Sun"));
    /// # sun.glyph = Some(String::from("☉"));
    ///
    /// assert_eq!(sun.form("prose"), Some("the Sun"));
    /// // The glyph is a form too.
    /// assert_eq!(sun.form("glyph"), Some("☉"));
    /// assert_eq!(sun.form("iast"), None);
    /// ```
    #[must_use]
    pub fn form(&self, form: &str) -> Option<&str> {
        if form == "glyph" {
            return self.glyph.as_deref();
        }
        self.forms.get(form).map(String::as_str)
    }

    /// The record as a source file writes it: the forms a reader expects
    /// first (`short`, `name`, `prose`, `iast`), any other the locale
    /// adds after them, then the glyph and the gender. Every writer of
    /// `sdk.entity.json` writes through this, so a file a command
    /// rewrites keeps the order it was written in.
    ///
    /// ```
    /// # use teistro_intl::source::Entity;
    /// #
    /// # let mut sun = Entity::default();
    /// # sun.forms.insert(String::from("name"), String::from("Sun"));
    /// # sun.forms.insert(String::from("prose"), String::from("the Sun"));
    /// # sun.glyph = Some(String::from("☉"));
    ///
    /// // The forms a reader expects first, then the glyph.
    /// let written = serde_json::to_string(&sun.source_json())?;
    /// assert_eq!(written, r#"{"name":"Sun","prose":"the Sun","glyph":"☉"}"#);
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    #[must_use]
    pub fn source_json(&self) -> serde_json::Value {
        use serde_json::Value as Json;
        let mut object = serde_json::Map::new();
        for form in ["short", "abbrev", NAME_FORM, "prose", "iast"] {
            if let Some(value) = self.forms.get(form) {
                object.insert(form.to_owned(), Json::String(value.clone()));
            }
        }
        for (form, value) in &self.forms {
            object
                .entry(form.clone())
                .or_insert_with(|| Json::String(value.clone()));
        }
        if let Some(glyph) = &self.glyph {
            object.insert(String::from("glyph"), Json::String(glyph.clone()));
        }
        if let Some(gender) = &self.gender {
            object.insert(String::from("gender"), Json::String(gender.clone()));
        }
        for (field, names) in [(ALSO, &self.also), (EVERYDAY, &self.everyday)] {
            if !names.is_empty() {
                object.insert(field.to_owned(), Json::from(names.clone()));
            }
        }
        Json::Object(object)
    }

    /// The `name` form, which loading guarantees.
    ///
    /// ```
    /// # use teistro_intl::source::Entity;
    /// #
    /// # let mut sun = Entity::default();
    /// # sun.forms.insert(String::from("name"), String::from("Sun"));
    /// # sun.forms.insert(String::from("prose"), String::from("the Sun"));
    /// # sun.glyph = Some(String::from("☉"));
    ///
    /// assert_eq!(sun.name(), "Sun");
    /// // A record without one, which loading refuses, reads empty.
    /// assert_eq!(Entity::default().name(), "");
    /// ```
    #[must_use]
    pub fn name(&self) -> &str {
        self.forms.get(NAME_FORM).map_or("", String::as_str)
    }

    /// This record with `overlay` laid over it: every form the overlay
    /// carries is the overlay's, every form only this record carries is
    /// kept, and the gender and the glyph are the overlay's where it has
    /// one.
    ///
    /// A record's forms are an **open** set — `name`, `prose`, `iast` and
    /// whatever a corpus adds — so a file carrying one form means to add
    /// that form and not to be the whole record. Two corpora may therefore
    /// describe the same subject without either erasing the other: the
    /// baseline engine's `dosha-timing` gives `rule.MANGAL_DOSHA` a
    /// `timing` beside the reading it already has
    /// (`03-design/state-readings.md` §3).
    ///
    /// A consumer that does mean to be the whole record ships every form
    /// it wants, which is what building a pack from a source tree of its
    /// own already does.
    ///
    /// ```
    /// use teistro_intl::source::Entity;
    ///
    /// let mut shipped = Entity::default();
    /// shipped.forms.insert(String::from("name"), String::from("Ashwini"));
    /// shipped.forms.insert(String::from("iast"), String::from("aśvinī"));
    ///
    /// let mut overlay = Entity::default();
    /// overlay.forms.insert(String::from("phala"), String::from("swift, healing"));
    ///
    /// let both = shipped.overlaid(&overlay);
    /// assert_eq!(both.form("iast"), Some("aśvinī"));
    /// assert_eq!(both.form("phala"), Some("swift, healing"));
    /// ```
    #[must_use]
    pub fn overlaid(&self, overlay: &Entity) -> Entity {
        let mut forms = self.forms.clone();
        forms.extend(
            overlay
                .forms
                .iter()
                .map(|(name, text)| (name.clone(), text.clone())),
        );
        Entity {
            forms,
            gender: overlay.gender.clone().or_else(|| self.gender.clone()),
            glyph: overlay.glyph.clone().or_else(|| self.glyph.clone()),
            also: united(&self.also, &overlay.also),
            everyday: united(&self.everyday, &overlay.everyday),
        }
    }

    /// Whether `overlay` laid over this record would keep anything of it:
    /// a form, a gender or a glyph the overlay does not carry.
    ///
    /// ```
    /// # use teistro_intl::source::Entity;
    /// #
    /// # let mut sun = Entity::default();
    /// # sun.forms.insert(String::from("name"), String::from("Sun"));
    /// # sun.forms.insert(String::from("prose"), String::from("the Sun"));
    /// # sun.glyph = Some(String::from("☉"));
    ///
    /// // An overlay of the name alone keeps the prose and the glyph.
    /// let mut renamed = Entity::default();
    /// renamed.forms.insert(String::from("name"), String::from("Surya"));
    /// assert!(sun.kept_under(&renamed));
    /// // The whole record over itself keeps nothing.
    /// assert!(!sun.kept_under(&sun));
    /// ```
    #[must_use]
    pub fn kept_under(&self, overlay: &Entity) -> bool {
        self.forms
            .keys()
            .any(|form| !overlay.forms.contains_key(form))
            || (self.gender.is_some() && overlay.gender.is_none())
            || (self.glyph.is_some() && overlay.glyph.is_none())
            || self.also.iter().any(|name| !overlay.also.contains(name))
            || self
                .everyday
                .iter()
                .any(|name| !overlay.everyday.contains(name))
    }
}

/// The names of both lists, each once, the first's first.
fn united(first: &[String], second: &[String]) -> Vec<String> {
    let mut names = first.to_vec();
    for name in second {
        if !names.contains(name) {
            names.push(name.clone());
        }
    }
    names
}

/// A leaf of a namespace.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let english = tree.base().ok_or("the base locale")?;
/// use teistro_intl::source::Entry;
///
/// let Some(Entry::Message(source)) = english.entry("sdk.reason.appName") else {
///     panic!("a message");
/// };
/// assert_eq!(source, "Teistro");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Entry {
    /// A `MessageFormat 2` source.
    Message(String),
    /// An entity record.
    Entity(Entity),
}

/// One namespace of one locale: keys are dotted paths inside the
/// namespace (`graha.SUN`, `strength.score`).
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let english = tree.base().ok_or("the base locale")?;
/// // Source order: the Sun before the Moon.
/// let order = &english.namespaces["sdk.entity"].order;
/// let sun = order.iter().position(|key| key == "graha.SUN");
/// let moon = order.iter().position(|key| key == "graha.MOON");
/// assert!(sun < moon);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Namespace {
    /// The entries by key.
    pub entries: BTreeMap<String, Entry>,
    /// The keys in source order, which the generators follow so an enum
    /// lists the Sun before the Moon; a pack does not carry it.
    pub order: Vec<String>,
}

/// How an entry laid over a namespace landed ([`Namespace::overlay`]).
///
/// ```
/// # use teistro_intl::source::Entity;
/// #
/// # let mut sun = Entity::default();
/// # sun.forms.insert(String::from("name"), String::from("Sun"));
/// # sun.forms.insert(String::from("prose"), String::from("the Sun"));
/// # sun.glyph = Some(String::from("☉"));
///
/// use teistro_intl::source::{Entry, Landed, Namespace};
///
/// let mut namespace = Namespace::default();
/// let key = String::from("graha.SUN");
/// assert_eq!(namespace.overlay(key.clone(), Entry::Entity(sun.clone())), Landed::Added);
/// assert_eq!(namespace.overlay(key.clone(), Entry::Entity(sun)), Landed::Replaced);
/// assert_eq!(namespace.overlay(key, Entry::Message(String::from("Sun"))), Landed::Replaced);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Landed {
    /// No entry stood under the key.
    Added,
    /// One stood, and nothing of it was kept.
    Replaced,
    /// An entity record stood, and the two records' forms are now one
    /// ([`Entity::overlaid`]).
    Merged,
}

impl Namespace {
    /// Adds an entry, keeping source order. An entry under the same key is
    /// replaced whole; [`Namespace::overlay`] is what lays one record over
    /// another.
    ///
    /// ```
    /// use teistro_intl::source::{Entry, Namespace};
    ///
    /// let mut namespace = Namespace::default();
    /// namespace.insert(String::from("welcome"), Entry::Message(String::from("Hello")));
    /// namespace.insert(String::from("appName"), Entry::Message(String::from("Teistro")));
    /// namespace.insert(String::from("welcome"), Entry::Message(String::from("Welcome")));
    /// // Replaced whole, kept in the order first written.
    /// assert_eq!(namespace.order, ["welcome", "appName"]);
    /// assert_eq!(namespace.entries["welcome"], Entry::Message(String::from("Welcome")));
    /// ```
    pub fn insert(&mut self, key: String, entry: Entry) {
        if !self.entries.contains_key(&key) {
            self.order.push(key.clone());
        }
        self.entries.insert(key, entry);
    }

    /// Lays an entry over whatever stands under the key: two **entity**
    /// records merge their forms ([`Entity::overlaid`]), and anything else
    /// replaces, because a message is one string and has nothing to merge.
    ///
    /// This is what loading a pack at runtime does, so a consumer's pack
    /// adding one form to a record does not erase the rest of it
    /// (`03-design/state-readings.md` §3).
    ///
    /// ```
    /// # use teistro_intl::source::Entity;
    /// #
    /// # let mut sun = Entity::default();
    /// # sun.forms.insert(String::from("name"), String::from("Sun"));
    /// # sun.forms.insert(String::from("prose"), String::from("the Sun"));
    /// # sun.glyph = Some(String::from("☉"));
    ///
    /// use teistro_intl::source::{Entry, Landed, Namespace};
    ///
    /// let mut namespace = Namespace::default();
    /// namespace.insert(String::from("graha.SUN"), Entry::Entity(sun));
    /// // A pack adding one form merges it into the record.
    /// let mut iast = Entity::default();
    /// iast.forms.insert(String::from("iast"), String::from("Sūrya"));
    /// assert_eq!(namespace.overlay(String::from("graha.SUN"), Entry::Entity(iast)), Landed::Merged);
    /// let Entry::Entity(merged) = &namespace.entries["graha.SUN"] else { unreachable!() };
    /// assert_eq!((merged.name(), merged.form("iast")), ("Sun", Some("Sūrya")));
    /// ```
    pub fn overlay(&mut self, key: String, entry: Entry) -> Landed {
        let (landed, entry) = match (self.entries.get(&key), entry) {
            (None, entry) => (Landed::Added, entry),
            (Some(Entry::Entity(standing)), Entry::Entity(overlay)) => {
                let landed = if standing.kept_under(&overlay) {
                    Landed::Merged
                } else {
                    Landed::Replaced
                };
                (landed, Entry::Entity(standing.overlaid(&overlay)))
            }
            (Some(_), entry) => (Landed::Replaced, entry),
        };
        self.insert(key, entry);
        landed
    }

    /// The entries in source order, then any without a recorded order.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// let english = tree.base().ok_or("the base locale")?;
    /// let first = english.namespaces["sdk.reason"].in_source_order().next().map(|(key, _)| key.as_str());
    /// assert_eq!(first, Some("appName"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn in_source_order(&self) -> impl Iterator<Item = (&String, &Entry)> {
        let ordered = self
            .order
            .iter()
            .filter_map(|key| self.entries.get_key_value(key));
        let rest = self
            .entries
            .iter()
            .filter(|(key, _)| !self.order.contains(key));
        ordered.chain(rest)
    }
}

/// One locale directory.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let nepali = &tree.locales["ne-Deva-NP"];
/// assert_eq!(nepali.tag, nepali.meta.locale);
/// assert!(nepali.namespaces.contains_key("sdk.reason"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct LocaleSource {
    /// The tag, the directory name.
    pub tag: String,
    /// `_meta.json`.
    pub meta: Meta,
    /// The namespaces by name.
    pub namespaces: BTreeMap<String, Namespace>,
}

impl LocaleSource {
    /// Splits a full key into its namespace and the key inside it, taking
    /// the longest namespace the locale has.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// let english = tree.base().ok_or("the base locale")?;
    /// // The longest namespace the locale has.
    /// assert_eq!(english.split("sdk.entity.graha.SUN"), Some(("sdk.entity", "graha.SUN")));
    /// assert_eq!(english.split("elsewhere.key"), None);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn split<'k>(&self, full_key: &'k str) -> Option<(&str, &'k str)> {
        self.namespaces
            .keys()
            .filter_map(|ns| {
                full_key
                    .strip_prefix(ns.as_str())
                    .and_then(|rest| rest.strip_prefix('.'))
                    .map(|rest| (ns.as_str(), rest))
            })
            .max_by_key(|(ns, _)| ns.len())
    }

    /// The entry at a full key.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// let english = tree.base().ok_or("the base locale")?;
    /// assert!(english.entry("sdk.reason.grahaInBhava").is_some());
    /// assert!(english.entry("sdk.reason.noSuchKey").is_none());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn entry(&self, full_key: &str) -> Option<&Entry> {
        let (ns, key) = self.split(full_key)?;
        self.namespaces.get(ns)?.entries.get(key)
    }

    /// The entity at a catalogue key (`graha.SUN`).
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// let english = tree.base().ok_or("the base locale")?;
    /// assert_eq!(english.entity("graha.MOON").map(|moon| moon.name()), Some("Moon"));
    /// // A message is not an entity.
    /// assert!(english.entity("appName").is_none());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn entity(&self, catalogue_key: &str) -> Option<&Entity> {
        match self
            .namespaces
            .get(ENTITY_NAMESPACE)?
            .entries
            .get(catalogue_key)?
        {
            Entry::Entity(entity) => Some(entity),
            Entry::Message(_) => None,
        }
    }

    /// Every full key, sorted.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// let english = tree.base().ok_or("the base locale")?;
    /// assert!(english.keys().any(|key| key == "sdk.entity.graha.SUN"));
    /// assert!(english.keys().any(|key| key == "sdk.reason.appName"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn keys(&self) -> impl Iterator<Item = String> + '_ {
        self.namespaces
            .iter()
            .flat_map(|(ns, namespace)| namespace.entries.keys().map(move |k| format!("{ns}.{k}")))
    }
}

/// A loaded `i18n/` root.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// // The SDK's own six locales.
/// let tags: Vec<&str> = tree.locales.keys().map(String::as_str).collect();
/// assert_eq!(tags, ["en-Latn", "en-Latn-NP", "hi-Deva-IN", "ne-Deva-NP", "sa-Deva", "sa-Latn"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    /// Where it was read from.
    pub root: PathBuf,
    /// The locales by tag.
    pub locales: BTreeMap<String, LocaleSource>,
}

impl Tree {
    /// The base locale, when present.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// assert_eq!(tree.base().map(|base| base.tag.as_str()), Some("en-Latn"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn base(&self) -> Option<&LocaleSource> {
        self.locales.get(BASE_LOCALE)
    }

    /// Loads every locale directory under `root`.
    ///
    /// ```
    /// use teistro_intl::sdk_root;
    /// use teistro_intl::source::Tree;
    ///
    /// // A directory without locales is refused, naming it.
    /// let empty = Tree::load(&sdk_root().join("en-Latn")).unwrap_err();
    /// assert!(empty.path.ends_with("en-Latn"));
    /// ```
    ///
    /// # Errors
    ///
    /// The first file that cannot be read, parsed, or that breaks the
    /// shape rules, with its path.
    pub fn load(root: &Path) -> Result<Tree, SourceError> {
        let mut locales = BTreeMap::new();
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(root)
            .map_err(|e| SourceError::new(root, e.to_string()))?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .filter(|path| path.is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            let locale = load_locale(&dir)?;
            locales.insert(locale.tag.clone(), locale);
        }
        if locales.is_empty() {
            return Err(SourceError::new(root, "no locale directories"));
        }
        Ok(Tree {
            root: root.to_path_buf(),
            locales,
        })
    }

    /// The SDK's own sources, as this crate embedded them when it was
    /// compiled: the files [`sdk_root`] holds, read from no directory.
    ///
    /// A program that only reads the SDK's sources (a build script that
    /// compiles them into bundles, a test, a tool) takes them here, so it
    /// keeps working wherever the crate was compiled from and whatever has
    /// happened to that directory since: a build reused across checkouts
    /// that share a target directory once kept the path of a checkout that
    /// had been deleted (SR-135). The tree's `root` is
    /// [`EMBEDDED_ROOT`], a label for messages rather than a directory. A
    /// tool that edits the sources reads them from [`sdk_root`] instead.
    ///
    /// ```
    /// use teistro_intl::source::{EMBEDDED_ROOT, Tree};
    ///
    /// let tree = Tree::sdk()?;
    /// assert!(tree.locales.contains_key("ne-Deva-NP"));
    /// assert_eq!(tree.root, std::path::Path::new(EMBEDDED_ROOT));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// None for the files as shipped, which `cargo xtask check-intl`
    /// validates; the error is the one [`Tree::load`] would give for a file
    /// that breaks the shape rules.
    pub fn sdk() -> Result<Tree, SourceError> {
        let root = Path::new(EMBEDDED_ROOT);
        let mut locales = BTreeMap::new();
        for (tag, files) in crate::embedded::SOURCES {
            let dir = root.join(tag);
            let meta = files
                .iter()
                .find(|(name, _)| *name == META_FILE)
                .map(|(_, text)| *text)
                .ok_or_else(|| SourceError::new(&dir.join(META_FILE), "not embedded"))?;
            let namespaces = files.iter().filter(|(name, _)| *name != META_FILE).copied();
            let locale = parse_locale(&dir, meta, namespaces)?;
            locales.insert(locale.tag.clone(), locale);
        }
        Ok(Tree {
            root: root.to_path_buf(),
            locales,
        })
    }
}

/// The `root` of the tree [`Tree::sdk`] gives: where the files were
/// embedded from, inside `teistro-intl`'s package, as a label that error
/// messages and reports name. No file is read from it.
pub const EMBEDDED_ROOT: &str = "teistro-intl/i18n";

/// A file that could not be loaded.
///
/// ```
/// use teistro_intl::source::Tree;
///
/// let missing = Tree::load(std::path::Path::new("no/such/root")).unwrap_err();
/// assert!(missing.to_string().starts_with("no/such/root: "));
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceError {
    /// The file or directory.
    pub path: PathBuf,
    /// What is wrong.
    pub detail: String,
}

impl SourceError {
    fn new(path: &Path, detail: impl Into<String>) -> SourceError {
        SourceError {
            path: path.to_path_buf(),
            detail: detail.into(),
        }
    }
}

impl fmt::Display for SourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.detail)
    }
}

impl std::error::Error for SourceError {}

/// Whether `s` is a locale tag with a script: `language-Script[-REGION]`.
///
/// ```
/// use teistro_intl::source::is_locale_tag;
///
/// assert!(is_locale_tag("ne-Deva-NP") && is_locale_tag("sa-Latn"));
/// // The script is required.
/// assert!(!is_locale_tag("ne-NP"));
/// assert!(!is_locale_tag("en-latn"));
/// ```
#[must_use]
pub fn is_locale_tag(s: &str) -> bool {
    let mut parts = s.split('-');
    let language = parts.next().unwrap_or_default();
    let script = parts.next().unwrap_or_default();
    let region = parts.next();
    let language_ok =
        (2..=3).contains(&language.len()) && language.bytes().all(|b| b.is_ascii_lowercase());
    let script_ok = script.len() == 4
        && script
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_uppercase())
        && script.bytes().skip(1).all(|b| b.is_ascii_lowercase());
    let region_ok = region.is_none_or(|r| {
        (r.len() == 2 && r.bytes().all(|b| b.is_ascii_uppercase()))
            || (r.len() == 3 && r.bytes().all(|b| b.is_ascii_digit()))
    });
    language_ok && script_ok && region_ok && parts.next().is_none()
}

/// Whether `s` is a namespace name: lowercase words joined by dots.
///
/// ```
/// use teistro_intl::source::is_namespace_name;
///
/// assert!(is_namespace_name("sdk.reason"));
/// assert!(!is_namespace_name("sdk.Reason") && !is_namespace_name("sdk..reason"));
/// ```
#[must_use]
pub fn is_namespace_name(s: &str) -> bool {
    !s.is_empty()
        && s.split('.').all(|word| {
            word.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
                && word
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

/// Whether `s` is a key segment: a `camelCase` identifier, or a member key
/// ([`is_member_key`]) for entities and rule readings.
///
/// ```
/// use teistro_intl::source::is_key_segment;
///
/// // camelCase, a member's key, or a catalogue kind of two words.
/// assert!(is_key_segment("grahaInBhava") && is_key_segment("SUN") && is_key_segment("avastha_baladi"));
/// assert!(!is_key_segment("graha_in_bhava"));
/// ```
#[must_use]
pub fn is_key_segment(s: &str) -> bool {
    let Some(first) = s.bytes().next() else {
        return false;
    };
    // The catalogue's kind names are the groups of the entity namespace,
    // and a kind of two words is written with an underscore
    // (`avastha_baladi`).
    if teistro_core::catalogue::Kind::from_name(s).is_some() {
        return true;
    }
    if first.is_ascii_lowercase() {
        s.bytes().all(|b| b.is_ascii_alphanumeric())
    } else {
        is_member_key(s)
    }
}

/// Whether a full key names a member of an **open** catalogue kind, whose
/// members are a consumer's packs rather than a table.
///
/// `rule` is the only one, and the catalogue cannot know a consumer's rule
/// keys — that is what open means. So a reading's key is held to being well
/// formed here, and to naming a shipped rule by the gate that reads the
/// rule packs, which is a stronger check than `resolve` could give
/// (`03-design/interpretation-records.md` §4).
///
/// ```
/// use teistro_intl::source::is_open_kind_key;
///
/// assert!(is_open_kind_key("rule.GAJA_KESARI"));
/// // The graha is a closed kind: its keys resolve against the catalogue.
/// assert!(!is_open_kind_key("graha.SUN"));
/// ```
#[must_use]
pub fn is_open_kind_key(full: &str) -> bool {
    full.split_once('.').is_some_and(|(kind, member)| {
        teistro_core::catalogue::Kind::from_name(kind)
            .is_some_and(teistro_core::catalogue::Kind::is_open)
            && is_member_key(member)
    })
}

/// The catalogue's second **open** kind: a graha and a bhava together.
///
/// Open because its members are the product of two closed kinds, and 108
/// rows of generated table would buy a `resolve` the key's own grammar
/// already performs (`03-design/state-readings.md` §4).
///
/// ```
/// use teistro_intl::source::{GRAHA_BHAVA_KIND, graha_bhava_key};
///
/// assert!(graha_bhava_key("SUN", 10).starts_with(GRAHA_BHAVA_KIND));
/// ```
pub const GRAHA_BHAVA_KIND: &str = "graha_bhava";

/// What separates the graha from the house in a `graha_bhava` key.
///
/// ```
/// use teistro_intl::source::{IN_BHAVA, graha_bhava_key};
///
/// assert_eq!(graha_bhava_key("MARS", 7), format!("graha_bhava.MARS{IN_BHAVA}7"));
/// ```
pub const IN_BHAVA: &str = "_IN_";

/// The `graha_bhava` key for a graha's own key and a house from 1 to 12.
///
/// The spelling is here rather than in each of its callers: the migration
/// that writes these records and the composer that reads them must agree,
/// and a key written twice is a key that disagrees once.
///
/// ```
/// use teistro_core::catalogue::Graha;
/// use teistro_intl::source::graha_bhava_key;
///
/// assert_eq!(graha_bhava_key(Graha::Jupiter.key(), 1), "graha_bhava.JUPITER_IN_1");
/// ```
#[must_use]
pub fn graha_bhava_key(graha: &str, bhava: u8) -> String {
    graha_in_house(GRAHA_BHAVA_KIND, graha, bhava)
}

/// The catalogue's third **open** kind: a graha in transit through a house
/// counted from the natal Moon.
///
/// Open for `graha_bhava`'s reason, and a kind of its own rather than
/// `graha_bhava` because a house counted from the Moon while a graha
/// transits it is not the natal bhava it stood in, and a reading of the one
/// is no reading of the other. Sade Sati's phases and smaller spells are
/// Saturn's members of it (`03-design/sade-sati.md`).
///
/// ```
/// use teistro_intl::source::{GOCHAR_BHAVA_KIND, gochar_bhava_key};
///
/// assert!(gochar_bhava_key("SATURN", 1).starts_with(GOCHAR_BHAVA_KIND));
/// ```
pub const GOCHAR_BHAVA_KIND: &str = "gochar_bhava";

/// The `gochar_bhava` key for a graha's own key and a house from 1 to 12,
/// counted from the natal Moon.
///
/// ```
/// use teistro_core::catalogue::Graha;
/// use teistro_intl::source::gochar_bhava_key;
///
/// assert_eq!(gochar_bhava_key(Graha::Saturn.key(), 12), "gochar_bhava.SATURN_IN_12");
/// ```
#[must_use]
pub fn gochar_bhava_key(graha: &str, house: u8) -> String {
    graha_in_house(GOCHAR_BHAVA_KIND, graha, house)
}

/// The kinds whose members are a graha and a house, spelled
/// `<GRAHA>_IN_<house>`.
///
/// ```
/// use teistro_intl::source::{GRAHA_IN_HOUSE_KINDS, graha_in_house_member};
/// use teistro_core::catalogue::Graha;
///
/// // Both spell a member alike, so one grammar reads both.
/// assert_eq!(GRAHA_IN_HOUSE_KINDS, ["graha_bhava", "gochar_bhava"]);
/// assert_eq!(graha_in_house_member("MOON_IN_4"), Some((Graha::Moon, 4)));
/// ```
pub const GRAHA_IN_HOUSE_KINDS: [&str; 2] = [GRAHA_BHAVA_KIND, GOCHAR_BHAVA_KIND];

/// One spelling for every graha-and-house key, so the kinds cannot drift
/// apart.
fn graha_in_house(kind: &str, graha: &str, house: u8) -> String {
    format!("{kind}.{graha}{IN_BHAVA}{house}")
}

/// The graha and the house a graha-and-house member names, if it names
/// one: a graha of the catalogue's and a house from 1 to 12. An open kind
/// has no table to resolve against, so this grammar is its check.
///
/// ```
/// use teistro_core::catalogue::Graha;
/// use teistro_intl::source::graha_in_house_member;
///
/// assert_eq!(graha_in_house_member("SATURN_IN_12"), Some((Graha::Saturn, 12)));
/// assert_eq!(graha_in_house_member("SATURN_IN_13"), None);
/// assert_eq!(graha_in_house_member("SAT_IN_12"), None);
/// ```
#[must_use]
pub fn graha_in_house_member(member: &str) -> Option<(teistro_core::catalogue::Graha, u8)> {
    let (graha, house) = member.split_once(IN_BHAVA)?;
    let graha = teistro_core::catalogue::Graha::from_key(graha)?;
    let house: u8 = house.parse().ok()?;
    (1..=12).contains(&house).then_some((graha, house))
}

/// The one word a form may not be called.
///
/// Every binding's entity carries a `forms` map of **every** form beside
/// its named fields, because a record's forms are an open set and a
/// corpus adds to it. A form called `forms` would shadow that map in all
/// three languages, so it is refused here rather than discovered there.
///
/// ```
/// use teistro_intl::source::{RESERVED_FORM, is_form_name};
///
/// assert!(!is_form_name(RESERVED_FORM));
/// ```
pub const RESERVED_FORM: &str = "forms";

/// Whether `s` names a form of an entity record: a `camelCase` word, and
/// not [`RESERVED_FORM`].
///
/// ```
/// use teistro_intl::source::is_form_name;
///
/// assert!(is_form_name("prose") && is_form_name("phala"));
/// assert!(!is_form_name("Prose") && !is_form_name("forms"));
/// ```
#[must_use]
pub fn is_form_name(s: &str) -> bool {
    s != RESERVED_FORM
        && s.bytes().next().is_some_and(|b| b.is_ascii_lowercase())
        && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// Whether `s` is a key a catalogue member or a rule pack could carry.
///
/// **Not "screaming snake case"**, and the corpus said so rather than this
/// being a preference: five of the 657 shipped rules carry a karaka's own
/// abbreviation mid-key — `JAIMINI_AK_AmK_KENDRA_TOGETHER`, `JAIMINI_AmK_10`
/// and three more — so a rule admitting only upper case refuses five real
/// rules' readings. `rule` is the catalogue's only **open** kind, whose
/// members are a consumer's packs rather than a table, so this says what no
/// pack could name and the packs themselves decide the rest
/// (`03-design/interpretation-records.md` §4).
///
/// ```
/// use teistro_intl::source::is_member_key;
///
/// // A karaka's own abbreviation mid-key is a real rule's.
/// assert!(is_member_key("JAIMINI_AmK_10"));
/// assert!(!is_member_key("sun") && !is_member_key("SUN_") && !is_member_key("SUN__MOON"));
/// ```
#[must_use]
pub fn is_member_key(s: &str) -> bool {
    s.bytes().next().is_some_and(|b| b.is_ascii_uppercase())
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
        && !s.ends_with('_')
        && !s.contains("__")
}

fn load_locale(dir: &Path) -> Result<LocaleSource, SourceError> {
    let meta_path = dir.join(META_FILE);
    let meta = std::fs::read_to_string(&meta_path)
        .map_err(|e| SourceError::new(&meta_path, e.to_string()))?;
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| SourceError::new(dir, e.to_string()))?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|e| e == "json"))
        .filter(|path| {
            path.file_name()
                .is_some_and(|name| is_locale_file(&name.to_string_lossy()))
        })
        .collect();
    paths.sort();
    let mut files = Vec::with_capacity(paths.len());
    for path in paths {
        let text =
            std::fs::read_to_string(&path).map_err(|e| SourceError::new(&path, e.to_string()))?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        files.push((name, text));
    }
    parse_locale(
        dir,
        &meta,
        files
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str())),
    )
}

/// Whether a file inside a locale directory is one the locale is read from:
/// a JSON file whose name does not open with `_`. Such a file belongs to
/// the tooling rather than to the locale: `_meta.json`, read on its own,
/// and the overrides a derived locale keeps beside its sources. What
/// [`Tree::sdk`] embeds is `_meta.json` and these.
///
/// ```
/// use teistro_intl::source::is_locale_file;
///
/// assert!(is_locale_file("sdk.entity.json"));
/// assert!(!is_locale_file("_meta.json"));
/// assert!(!is_locale_file("_overrides.json"));
/// assert!(!is_locale_file("notes.md"));
/// ```
#[must_use]
pub fn is_locale_file(name: &str) -> bool {
    name.strip_suffix(".json")
        .is_some_and(|stem| !stem.is_empty() && !stem.starts_with('_'))
}

/// One locale from its directory's `_meta.json` and its namespace files,
/// each given by file name and text, in order: what [`Tree::load`] reads
/// from a directory and [`Tree::sdk`] from what this crate embedded.
fn parse_locale<'t>(
    dir: &Path,
    meta_text: &str,
    files: impl IntoIterator<Item = (&'t str, &'t str)>,
) -> Result<LocaleSource, SourceError> {
    let tag = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !is_locale_tag(&tag) {
        return Err(SourceError::new(
            dir,
            "a locale directory is named by a tag with a script, like `ne-Deva-NP`",
        ));
    }
    let meta_path = dir.join(META_FILE);
    let meta: Meta =
        serde_json::from_str(meta_text).map_err(|e| SourceError::new(&meta_path, e.to_string()))?;
    if meta.locale != tag {
        return Err(SourceError::new(
            &meta_path,
            format!("`locale` is {} but the directory is {tag}", meta.locale),
        ));
    }
    let mut namespaces = BTreeMap::new();
    for (file_name, text) in files {
        let file = dir.join(file_name);
        let name = file_name
            .strip_suffix(".json")
            .unwrap_or(file_name)
            .to_string();
        if !is_namespace_name(&name) {
            return Err(SourceError::new(
                &file,
                "a namespace file is named `<namespace>.json` with lowercase dotted words",
            ));
        }
        let value: serde_json::Value =
            serde_json::from_str(text).map_err(|e| SourceError::new(&file, e.to_string()))?;
        let mut namespace = Namespace::default();
        flatten(&file, &name, "", &value, &mut namespace)?;
        namespaces.insert(name, namespace);
    }
    Ok(LocaleSource {
        tag,
        meta,
        namespaces,
    })
}

fn flatten(
    file: &Path,
    namespace: &str,
    prefix: &str,
    value: &serde_json::Value,
    out: &mut Namespace,
) -> Result<(), SourceError> {
    let serde_json::Value::Object(object) = value else {
        return Err(SourceError::new(
            file,
            format!("`{prefix}` must be an object of keys"),
        ));
    };
    // A record's fields are text, or lists of it, and a group's children
    // are objects, so the shape decides which this is. It is not the `name` field that
    // decides, because an **overlay** root carries records that add a form
    // to one another root already names — a nakshatra's `phala` beside its
    // name — and those have no name of their own
    // (`03-design/state-readings.md` §3).
    if namespace == ENTITY_NAMESPACE
        && !object.is_empty()
        && !object.values().any(serde_json::Value::is_object)
    {
        out.insert(
            prefix.to_string(),
            Entry::Entity(entity(file, prefix, object)?),
        );
        return Ok(());
    }
    for (segment, child) in object {
        if !is_key_segment(segment) {
            return Err(SourceError::new(
                file,
                format!(
                    "key segment `{segment}` under `{prefix}` is neither camelCase nor a catalogue key"
                ),
            ));
        }
        let key = if prefix.is_empty() {
            segment.clone()
        } else {
            format!("{prefix}.{segment}")
        };
        match child {
            serde_json::Value::String(text) => {
                if namespace == ENTITY_NAMESPACE {
                    return Err(SourceError::new(
                        file,
                        format!("`{key}`: the entity namespace holds records, not messages"),
                    ));
                }
                out.insert(key, Entry::Message(text.clone()));
            }
            serde_json::Value::Object(_) => flatten(file, namespace, &key, child, out)?,
            _ => {
                return Err(SourceError::new(
                    file,
                    format!("`{key}` must be a string message or an object"),
                ));
            }
        }
    }
    Ok(())
}

/// A list of names, each once and none empty.
fn names(value: &serde_json::Value) -> Option<Vec<String>> {
    let mut names: Vec<String> = Vec::new();
    for name in value.as_array()? {
        let name = name.as_str()?;
        if name.trim().is_empty() || names.iter().any(|known| known == name) {
            return None;
        }
        names.push(name.to_owned());
    }
    (!names.is_empty()).then_some(names)
}

fn entity(
    file: &Path,
    key: &str,
    object: &serde_json::Map<String, serde_json::Value>,
) -> Result<Entity, SourceError> {
    let mut entity = Entity::default();
    for (field, value) in object {
        if field == ALSO || field == EVERYDAY {
            let names = names(value).ok_or_else(|| {
                SourceError::new(
                    file,
                    format!("`{key}.{field}` must be a list of names, each once and none empty"),
                )
            })?;
            if field == ALSO {
                entity.also = names;
            } else {
                entity.everyday = names;
            }
            continue;
        }
        let serde_json::Value::String(text) = value else {
            return Err(SourceError::new(
                file,
                format!("`{key}.{field}` must be a string"),
            ));
        };
        match field.as_str() {
            "gender" => entity.gender = Some(text.clone()),
            "glyph" => entity.glyph = Some(text.clone()),
            _ => {
                // A `camelCase` identifier, as a message key's segments
                // are: a form whose name carries the category it came from
                // needs two words (`phalaProse`, `ishtaDevata`), and a
                // separator that is not a letter would collide with the
                // dots that already separate a key
                // (`03-design/state-readings.md` §3).
                if !is_form_name(field) {
                    return Err(SourceError::new(
                        file,
                        format!(
                            "`{key}.{field}`: a form name is a camelCase word and not \
                             `{RESERVED_FORM}`, which every binding's entity uses for the \
                             map of them all"
                        ),
                    ));
                }
                entity.forms.insert(field.clone(), text.clone());
            }
        }
    }
    Ok(entity)
}

/// The directory of the SDK's own sources, `i18n/` inside this crate:
/// what the command line edits and validates by default, and what a tool
/// that writes the sources reads.
///
/// They are this crate's files, so its package carries them and a
/// build from the published crates alone finds them where a checkout
/// does; a path out of the crate would name a directory no package has.
///
/// The path is where the crate was **compiled** from, fixed at that
/// moment: a build reused across checkouts that share a target directory
/// can hand back a checkout that has since been deleted. A program that
/// only reads the sources takes them from [`Tree::sdk`], which this crate
/// embedded and which no directory can take away (SR-135).
///
/// ```
/// use teistro_intl::sdk_root;
///
/// // The SDK's own `i18n/`, shipped inside `teistro-intl`.
/// assert!(sdk_root().join("en-Latn").join("sdk.entity.json").is_file());
/// ```
#[must_use]
pub fn sdk_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("i18n")
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::panic, reason = "tests fail by panicking")]

    use super::*;

    #[test]
    fn the_day_divides_where_the_locale_says() {
        let mut meta = Meta {
            locale: String::from("x"),
            direction: Direction::default(),
            numbering_system: latn(),
            grouping: three(),
            decimal: full_stop(),
            group: comma(),
            fallback: Vec::new(),
            completeness: Completeness::default(),
            contexts: BTreeMap::new(),
            term_style: None,
            list_patterns: BTreeMap::new(),
            day_periods: default_day_periods(),
            draft: Vec::new(),
        };
        // The default division, over the whole day, with the last part
        // wrapping past midnight.
        let expected = |hour: u8| match hour {
            4..=11 => "morning",
            12..=15 => "afternoon",
            16..=19 => "evening",
            _ => "night",
        };
        for hour in 0..24 {
            assert_eq!(meta.day_period(hour), expected(hour), "hour {hour}");
        }

        // A language whose day divides elsewhere: two parts, one of them
        // wrapping over midnight and through the small hours.
        meta.day_periods = vec![
            DayPeriod {
                from: 6,
                key: String::from("day"),
            },
            DayPeriod {
                from: 18,
                key: String::from("night"),
            },
        ];
        assert_eq!(meta.day_period(0), "night");
        assert_eq!(meta.day_period(5), "night");
        assert_eq!(meta.day_period(6), "day");
        assert_eq!(meta.day_period(17), "day");
        assert_eq!(meta.day_period(18), "night");
        assert_eq!(meta.day_period(23), "night");

        // One part is the whole day, whatever hour it starts at.
        meta.day_periods = vec![DayPeriod {
            from: 9,
            key: String::from("whenever"),
        }];
        for hour in 0..24 {
            assert_eq!(meta.day_period(hour), "whenever", "hour {hour}");
        }
    }

    #[test]
    fn the_sdk_sources_load() {
        let tree = Tree::load(&sdk_root()).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            tree.locales.len(),
            6,
            "four written, `sa-Latn` derived, `en-Latn-NP` its metadata and the signs' names"
        );
        let base = tree.base().unwrap_or_else(|| panic!("base"));
        assert_eq!(base.meta.numbering_system, "latn");
        let sun = base.entity("graha.SUN").unwrap_or_else(|| panic!("sun"));
        assert_eq!(sun.form("prose"), Some("the Sun"));
        assert_eq!(sun.gender.as_deref(), Some("m"));
        assert!(matches!(
            base.entry("sdk.reason.strength.score"),
            Some(Entry::Message(_))
        ));
        assert_eq!(
            base.split("sdk.reason.strength.score"),
            Some(("sdk.reason", "strength.score"))
        );
        let ne = tree
            .locales
            .get("ne-Deva-NP")
            .unwrap_or_else(|| panic!("ne"));
        assert_eq!(ne.meta.fallback, ["en-Latn"]);
        assert_eq!(ne.meta.grouping, [3, 2]);
    }

    #[test]
    fn the_grammars_hold() {
        assert!(is_locale_tag("en-Latn"));
        assert!(is_locale_tag("ne-Deva-NP"));
        assert!(is_locale_tag("es-Latn-419"));
        assert!(!is_locale_tag("en"));
        assert!(!is_locale_tag("en-latn"));
        assert!(is_namespace_name("sdk.entity"));
        assert!(!is_namespace_name("Sdk.entity"));
        assert!(is_key_segment("grahaInBhava"));
        assert!(is_key_segment("PURVA_PHALGUNI"));
        assert!(!is_key_segment("graha_in"));
        assert!(!is_key_segment("1st"));
    }
}
