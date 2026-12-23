//! The gates a source tree passes before it is built: every message
//! parses, the base locale defines keys and parameters and every other
//! locale agrees with it, selectors use categories and context values
//! the locale has, references resolve, entities are well formed, and
//! coverage is known. One report, machine-readable and as Markdown.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

use serde::Serialize;
use teistro_core::catalogue::Kind;

use crate::analysis::{ParamType, Signature, signature};
use crate::mf2::parse;
use crate::render::{Intl, digits};
use crate::source::{
    BASE_LOCALE, Completeness, DayPeriod, ENTITY_NAMESPACE, Entry, LocaleSource, Meta, Tree,
};

/// How bad a finding is.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::validate::validate;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// use teistro_intl::source::Entry;
///
/// // A Nepali message that does not parse.
/// let mut tree = tree;
/// let reason = tree.locales.get_mut("ne-Deva-NP").and_then(|locale| locale.namespaces.get_mut("sdk.reason")).ok_or("shipped")?;
/// reason.insert(String::from("appName"), Entry::Message(String::from("{$unclosed")));
/// let report = validate(&tree);
/// use teistro_intl::validate::Severity;
///
/// assert_eq!(report.diagnostics[0].severity, Severity::Error);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    /// The tree must not be built.
    Error,
    /// Worth a look; the tree builds.
    Warning,
}

/// One finding.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::validate::validate;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// use teistro_intl::source::Entry;
///
/// // A Nepali message that does not parse.
/// let mut tree = tree;
/// let reason = tree.locales.get_mut("ne-Deva-NP").and_then(|locale| locale.namespaces.get_mut("sdk.reason")).ok_or("shipped")?;
/// reason.insert(String::from("appName"), Entry::Message(String::from("{$unclosed")));
/// let report = validate(&tree);
/// // Errors first: the broken message, by locale and key.
/// let first = &report.diagnostics[0];
/// assert_eq!((first.locale.as_str(), first.key.as_str()), ("ne-Deva-NP", "sdk.reason.appName"));
/// assert!(!first.message.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    /// Error or warning.
    pub severity: Severity,
    /// The locale.
    pub locale: String,
    /// The full key, empty for a locale-level finding.
    pub key: String,
    /// What is wrong.
    pub message: String,
}

/// Coverage of the base keys by one locale.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::validate::validate;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let report = validate(&tree);
/// // A strict locale has every base key; a base one, part of them.
/// let nepali = &report.coverage["ne-Deva-NP"];
/// assert_eq!(nepali.present, nepali.total);
/// assert!(nepali.missing.is_empty());
/// let hindi = &report.coverage["hi-Deva-IN"];
/// assert!(hindi.present < hindi.total);
/// assert_eq!(hindi.missing.len(), hindi.total - hindi.present);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Coverage {
    /// Base keys present.
    pub present: usize,
    /// Base keys.
    pub total: usize,
    /// Base keys absent, sorted.
    pub missing: Vec<String>,
}

/// How many of a catalogue kind's members the base locale's entity
/// namespace describes.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::validate::validate;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// // Every rashi has an English record.
/// let rashi = &validate(&tree).catalogue["rashi"];
/// assert_eq!((rashi.present, rashi.total), (12, 12));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct KindCoverage {
    /// Members with a record.
    pub present: usize,
    /// Members in the catalogue.
    pub total: usize,
}

/// The validation report.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::validate::validate;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// let report = validate(&tree);
/// assert!(report.messages > 0 && report.entities > 0);
/// assert_eq!(report.coverage.len(), tree.locales.len());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Report {
    /// Findings, errors first, then by locale and key.
    pub diagnostics: Vec<Diagnostic>,
    /// Coverage per locale.
    pub coverage: BTreeMap<String, Coverage>,
    /// The catalogue's closed kinds and how many of their members the base
    /// locale describes, by kind name; reported, not gated, until the
    /// migration of the name tables fills them.
    pub catalogue: BTreeMap<String, KindCoverage>,
    /// Messages in the base locale.
    pub messages: usize,
    /// Entities in the base locale.
    pub entities: usize,
}

impl Report {
    /// Whether the tree may be built: no errors.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::validate::validate;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// use teistro_intl::source::Entry;
    ///
    /// // A Nepali message that does not parse.
    /// let mut tree = tree;
    /// let reason = tree.locales.get_mut("ne-Deva-NP").and_then(|locale| locale.namespaces.get_mut("sdk.reason")).ok_or("shipped")?;
    /// reason.insert(String::from("appName"), Entry::Message(String::from("{$unclosed")));
    /// let report = validate(&tree);
    /// assert!(!report.passed());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn passed(&self) -> bool {
        self.errors() == 0
    }

    /// The number of errors.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::validate::validate;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// use teistro_intl::source::Entry;
    ///
    /// // A Nepali message that does not parse.
    /// let mut tree = tree;
    /// let reason = tree.locales.get_mut("ne-Deva-NP").and_then(|locale| locale.namespaces.get_mut("sdk.reason")).ok_or("shipped")?;
    /// reason.insert(String::from("appName"), Entry::Message(String::from("{$unclosed")));
    /// let report = validate(&tree);
    /// assert!(report.errors() >= 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn errors(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .count()
    }

    /// The report as Markdown.
    ///
    /// ```
    /// # use teistro_intl::sdk_root;
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::validate::validate;
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    ///
    /// use teistro_intl::source::Entry;
    ///
    /// // A Nepali message that does not parse.
    /// let mut tree = tree;
    /// let reason = tree.locales.get_mut("ne-Deva-NP").and_then(|locale| locale.namespaces.get_mut("sdk.reason")).ok_or("shipped")?;
    /// reason.insert(String::from("appName"), Entry::Message(String::from("{$unclosed")));
    /// let report = validate(&tree);
    /// assert!(report.markdown().contains("sdk.reason.appName"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn markdown(&self) -> String {
        let mut out = String::new();
        let warnings = self.diagnostics.len() - self.errors();
        let _ = writeln!(
            out,
            "validated {} locales, {} messages, {} entities: {} errors, {} warnings\n",
            self.coverage.len(),
            self.messages,
            self.entities,
            self.errors(),
            warnings
        );
        out.push_str("| locale | coverage | missing |\n|---|---:|---|\n");
        for (locale, coverage) in &self.coverage {
            let _ = writeln!(
                out,
                "| {locale} | {}/{} | {} |",
                coverage.present,
                coverage.total,
                if coverage.missing.is_empty() {
                    String::from("none")
                } else {
                    coverage.missing.join(", ")
                }
            );
        }
        if !self.catalogue.is_empty() {
            out.push_str("\n| catalogue kind | described |\n|---|---:|\n");
            for (kind, coverage) in &self.catalogue {
                let _ = writeln!(out, "| {kind} | {}/{} |", coverage.present, coverage.total);
            }
        }
        if !self.diagnostics.is_empty() {
            out.push_str("\n| severity | locale | key | finding |\n|---|---|---|---|\n");
            for d in &self.diagnostics {
                let _ = writeln!(
                    out,
                    "| {} | {} | {} | {} |",
                    match d.severity {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                    },
                    d.locale,
                    d.key,
                    d.message
                );
            }
        }
        out
    }
}

struct Findings(Vec<Diagnostic>);

impl Findings {
    fn error(&mut self, locale: &str, key: &str, message: impl Into<String>) {
        self.0.push(Diagnostic {
            severity: Severity::Error,
            locale: locale.to_string(),
            key: key.to_string(),
            message: message.into(),
        });
    }

    fn warning(&mut self, locale: &str, key: &str, message: impl Into<String>) {
        self.0.push(Diagnostic {
            severity: Severity::Warning,
            locale: locale.to_string(),
            key: key.to_string(),
            message: message.into(),
        });
    }
}

/// A parsed message with its signature.
struct Analysed {
    signature: Signature,
}

/// What every locale is checked against.
struct Context<'a> {
    tree: &'a Tree,
    base: &'a LocaleSource,
    intl: Option<Intl>,
    analysed: BTreeMap<(String, String), Analysed>,
    base_keys: BTreeSet<String>,
    entity_keys: BTreeSet<&'a str>,
    kinds: BTreeSet<&'a str>,
}

/// Validates a tree against its base locale.
///
/// ```
/// # use teistro_intl::sdk_root;
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::validate::validate;
/// #
/// # let tree = Tree::load(&sdk_root())?;
///
/// // The SDK's own sources build.
/// let report = validate(&tree);
/// assert!(report.passed(), "{}", report.markdown());
/// assert_eq!(report.errors(), 0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn validate(tree: &Tree) -> Report {
    let mut findings = Findings(Vec::new());
    let mut report = Report::default();
    let Some(base) = tree.base() else {
        findings.error(BASE_LOCALE, "", "the base locale is missing");
        report.diagnostics = findings.0;
        return report;
    };
    let intl = match Intl::from_tree(tree) {
        Ok(intl) => Some(intl),
        Err(error) => {
            findings.error("", "", format!("plural rules: {error}"));
            None
        }
    };
    let mut analysed: BTreeMap<(String, String), Analysed> = BTreeMap::new();
    for locale in tree.locales.values() {
        for (namespace, ns) in &locale.namespaces {
            for (key, entry) in &ns.entries {
                let full = format!("{namespace}.{key}");
                let Entry::Message(source) = entry else {
                    continue;
                };
                match parse(source) {
                    Ok(message) => {
                        let signature = signature(&message, &locale.meta);
                        analysed.insert((locale.tag.clone(), full), Analysed { signature });
                    }
                    Err(error) => findings.error(&locale.tag, &full, error.to_string()),
                }
            }
        }
    }
    let entity_keys: BTreeSet<&str> = base
        .namespaces
        .get(ENTITY_NAMESPACE)
        .map(|ns| ns.entries.keys().map(String::as_str).collect())
        .unwrap_or_default();
    let context = Context {
        tree,
        base,
        intl,
        analysed,
        base_keys: base.keys().collect(),
        kinds: entity_keys
            .iter()
            .filter_map(|k| k.split('.').next())
            .collect(),
        entity_keys,
    };
    report.entities = context.entity_keys.len();
    report.messages = context.base_keys.len() - context.entity_keys.len();
    report.catalogue = catalogue_coverage(&context.entity_keys);
    for locale in tree.locales.values() {
        let coverage = check_locale(&mut findings, &context, locale);
        report.coverage.insert(locale.tag.clone(), coverage);
    }
    findings.0.sort_by(|a, b| {
        (a.severity, &a.locale, &a.key, &a.message)
            .cmp(&(b.severity, &b.locale, &b.key, &b.message))
    });
    report.diagnostics = findings.0;
    report
}

/// The closed catalogue kinds with members, and how many the base locale's
/// entity namespace describes.
fn catalogue_coverage(entity_keys: &BTreeSet<&str>) -> BTreeMap<String, KindCoverage> {
    Kind::ALL
        .iter()
        .filter(|kind| !kind.is_open() && kind.count() > 0)
        .map(|kind| {
            let prefix = format!("{}.", kind.name());
            let present = entity_keys
                .iter()
                .filter(|key| key.starts_with(&prefix))
                .count();
            (
                kind.name().to_string(),
                KindCoverage {
                    present,
                    total: kind.count(),
                },
            )
        })
        .collect()
}

fn check_locale(findings: &mut Findings, context: &Context<'_>, locale: &LocaleSource) -> Coverage {
    check_meta(findings, context.tree, locale);
    let keys: BTreeSet<String> = locale.keys().collect();
    for key in keys.difference(&context.base_keys) {
        findings.error(&locale.tag, key, "not a key of the base locale");
    }
    let missing: Vec<String> = context.base_keys.difference(&keys).cloned().collect();
    check_draft(findings, locale, &missing);
    if locale.meta.completeness == Completeness::Strict {
        for key in &missing {
            findings.error(
                &locale.tag,
                key,
                "missing; the locale declares strict completeness",
            );
        }
    }
    for key in &keys {
        match locale.entry(key) {
            Some(Entry::Entity(entity)) => {
                check_entity(findings, context.base, locale, key, entity);
            }
            Some(Entry::Message(_)) => {
                let Some(this) = context.analysed.get(&(locale.tag.clone(), key.clone())) else {
                    continue;
                };
                check_references(findings, &locale.tag, key, &this.signature, context);
                check_selectors(
                    findings,
                    context.intl.as_ref(),
                    locale,
                    key,
                    &this.signature,
                    &context.entity_keys,
                );
                if locale.tag != context.base.tag {
                    if let Some(reference) = context
                        .analysed
                        .get(&(context.base.tag.clone(), key.clone()))
                    {
                        check_parity(
                            findings,
                            &locale.tag,
                            key,
                            &this.signature,
                            &reference.signature,
                        );
                    }
                }
            }
            None => {}
        }
    }
    Coverage {
        present: context.base_keys.len() - missing.len(),
        total: context.base_keys.len(),
        missing,
    }
}

fn check_meta(findings: &mut Findings, tree: &Tree, locale: &LocaleSource) {
    let tag = &locale.tag;
    let meta = &locale.meta;
    if digits(&meta.numbering_system).is_none() {
        findings.error(
            tag,
            "",
            format!("unknown numbering system `{}`", meta.numbering_system),
        );
    }
    if meta.grouping.contains(&0) {
        findings.error(tag, "", "a digit group size of 0");
    }
    for (context, values) in &meta.contexts {
        let distinct: BTreeSet<&String> = values.iter().collect();
        if values.is_empty() || distinct.len() != values.len() {
            findings.error(
                tag,
                "",
                format!("context `{context}` must list distinct values"),
            );
        }
        // Each binding names a value as an identifier (Rust's `Gender::M`,
        // Dart's `m`, Python's `M`): `1st` or `a-b` would generate code
        // that does not compile.
        for value in values {
            let identifier = value.starts_with(|c: char| c.is_ascii_alphabetic())
                && value.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
            if !identifier {
                findings.error(
                    tag,
                    "",
                    format!(
                        "context `{context}` value `{value}` must be a letter, then letters, digits or `_`, as every binding names it"
                    ),
                );
            }
        }
    }
    for fallback in &meta.fallback {
        if !tree.locales.contains_key(fallback) {
            findings.error(
                tag,
                "",
                format!("fallback `{fallback}` is not a loaded locale"),
            );
        }
        if fallback == tag {
            findings.error(tag, "", "a locale cannot fall back to itself");
        }
    }
    if tag == BASE_LOCALE && !meta.fallback.is_empty() {
        findings.warning(tag, "", "the base locale needs no fallback chain");
    }
    if tag != BASE_LOCALE && !meta.fallback.iter().any(|f| f == BASE_LOCALE) {
        findings.warning(
            tag,
            "",
            "the fallback chain does not end in the base locale",
        );
    }
    check_day_periods(findings, tag, meta);
    for (kind, pattern) in &meta.list_patterns {
        for (name, template) in [
            ("pair", &pattern.pair),
            ("middle", &pattern.middle),
            ("end", &pattern.end),
        ] {
            if !template.contains("{0}") || !template.contains("{1}") {
                findings.error(
                    tag,
                    "",
                    format!("list pattern `{kind}.{name}` needs `{{0}}` and `{{1}}`"),
                );
            }
        }
    }
}

/// The parts of the day: in order, inside a day, and each named by a key
/// the locale can render.
///
/// A division that is out of order silently swallows a part — the walk
/// takes the last entry an hour reaches — and a key with no message
/// renders as the key itself, in the middle of a sentence, in the wrong
/// language. Neither announces itself at runtime.
fn check_day_periods(findings: &mut Findings, tag: &str, meta: &Meta) {
    if meta.day_periods.is_empty() {
        findings.error(
            tag,
            "",
            "`dayPeriods` is empty; leave it out to take the default division",
        );
        return;
    }
    let mut previous: Option<&DayPeriod> = None;
    for period in &meta.day_periods {
        if period.from > 23 {
            findings.error(
                tag,
                "",
                format!(
                    "day period `{}` starts at hour {}, which is not an hour of the day",
                    period.key, period.from
                ),
            );
        }
        if let Some(before) = previous
            && before.from >= period.from
        {
            findings.error(
                tag,
                "",
                format!(
                    "day period `{}` starts at {} and `{}` at {}: they are stated in order, earliest first, and the last wraps past midnight",
                    before.key, before.from, period.key, period.from
                ),
            );
        }
        previous = Some(period);
    }
    let mut seen: Vec<&str> = meta.day_periods.iter().map(|p| p.key.as_str()).collect();
    seen.sort_unstable();
    let count = seen.len();
    seen.dedup();
    if seen.len() != count {
        findings.error(tag, "", "two day periods share a key");
    }
}

/// Text no reviewer has read (Q42): in a namespace the locale holds, and
/// whole, so that a reviewer reads one text and a reader never meets a
/// draft patched from the base. A strict locale may draft too (C987):
/// strict promises every key is present, the mark says no one has read
/// them, and each render carries the mark for a consumer to act on.
fn check_draft(findings: &mut Findings, locale: &LocaleSource, missing: &[String]) {
    for namespace in &locale.meta.draft {
        if !locale.namespaces.contains_key(namespace) {
            findings.error(
                &locale.tag,
                namespace,
                "drafted, and the locale has no such namespace",
            );
        }
        for key in missing.iter().filter(|key| locale.meta.is_draft(key)) {
            findings.error(&locale.tag, key, "missing from a drafted namespace");
        }
    }
}

fn check_entity(
    findings: &mut Findings,
    base: &LocaleSource,
    locale: &LocaleSource,
    key: &str,
    entity: &crate::source::Entity,
) {
    let complete = locale.meta.completeness == Completeness::Strict;
    let tag = &locale.tag;
    if let Some(gender) = &entity.gender {
        let allowed = locale.meta.contexts.get("gender");
        if !allowed.is_some_and(|values| values.contains(gender)) {
            findings.error(
                tag,
                key,
                format!("gender `{gender}` is not a value of the `gender` context"),
            );
        }
    }
    // A locale that declares itself complete owes every record a name to
    // be printed by. An **overlay** root does not: its records add a form
    // to one another root names, and requiring a name there would make
    // every overlay carry a second copy of the name it means to leave
    // alone (`03-design/state-readings.md` §3).
    if complete && entity.name().is_empty() {
        findings.error(tag, key, "an entity needs a non-empty `name`");
    } else if entity.forms.is_empty() && entity.glyph.is_none() {
        findings.error(tag, key, "a record with no form says nothing");
    }
    for name in &entity.also {
        if entity.forms.get("name") == Some(name) {
            findings.error(tag, key, format!("`{name}` is the name, not another one"));
        }
    }
    // An everyday word is said of a name the record has, so a word that
    // is none of them marks nothing.
    for word in &entity.everyday {
        if !entity.also.contains(word) && !entity.forms.values().any(|form| form == word) {
            findings.error(
                tag,
                key,
                format!("`{word}` is marked everyday and is none of the record's names"),
            );
        }
    }
    // The full key is the namespace and the catalogue key; the catalogue
    // knows the latter.
    let catalogue_key = key
        .strip_prefix(ENTITY_NAMESPACE)
        .and_then(|rest| rest.strip_prefix('.'))
        .unwrap_or(key);
    if !crate::source::is_open_kind_key(catalogue_key)
        && let Err(unknown) = teistro_core::key::resolve(catalogue_key)
    {
        findings.error(tag, key, format!("not a catalogue key: {unknown}"));
    }
    if *tag != base.tag {
        if let Some(Entry::Entity(reference)) = base.entry(key) {
            for form in reference.forms.keys() {
                if !entity.forms.contains_key(form) {
                    findings.warning(tag, key, format!("no `{form}` form; `name` will stand in"));
                }
            }
            if reference.gender != entity.gender {
                findings.warning(tag, key, "gender differs from the base locale");
            }
        }
    }
}

fn check_references(
    findings: &mut Findings,
    tag: &str,
    key: &str,
    sig: &Signature,
    context: &Context<'_>,
) {
    let (base_keys, entity_keys, kinds) =
        (&context.base_keys, &context.entity_keys, &context.kinds);
    for link in &sig.links {
        if !base_keys.contains(link) {
            findings.error(
                tag,
                key,
                format!("`:msg` names `{link}`, which the base locale does not have"),
            );
        }
    }
    for entity in &sig.entities {
        if let Err(unknown) = teistro_core::key::resolve(entity) {
            findings.error(
                tag,
                key,
                format!("`:entity` names `{entity}`, which is not a catalogue key: {unknown}"),
            );
        } else if !entity_keys.contains(entity.as_str()) {
            findings.warning(
                tag,
                key,
                format!(
                    "`:entity` names `{entity}`, which the entity namespace does not describe yet"
                ),
            );
        }
    }
    for kind in sig.params.values().filter_map(|p| match p {
        ParamType::Entity(Some(kind)) => Some(kind),
        _ => None,
    }) {
        if Kind::from_name(kind).is_none() {
            findings.error(tag, key, format!("`kind={kind}` is not a catalogue kind"));
        } else if !kinds.contains(kind.as_str()) {
            findings.warning(
                tag,
                key,
                format!("`kind={kind}`: the entity namespace describes no `{kind}` yet"),
            );
        }
    }
}

fn check_selectors(
    findings: &mut Findings,
    intl: Option<&Intl>,
    locale: &LocaleSource,
    key: &str,
    sig: &Signature,
    entity_keys: &BTreeSet<&str>,
) {
    let tag = &locale.tag;
    for selector in &sig.selectors {
        match &selector.kind {
            ParamType::Integer | ParamType::Number => {
                let Some(intl) = intl else {
                    continue;
                };
                let categories = intl.categories(tag, selector.ordinal);
                for k in &selector.keys {
                    if k.parse::<f64>().is_ok() {
                        continue;
                    }
                    if !categories.contains(&k.as_str()) {
                        findings.error(
                            tag,
                            key,
                            format!(
                                "`{k}` is never a {} category in {tag} (it has {})",
                                if selector.ordinal {
                                    "ordinal"
                                } else {
                                    "cardinal"
                                },
                                categories.join(", ")
                            ),
                        );
                    }
                }
            }
            ParamType::Context(context) => {
                let values = locale
                    .meta
                    .contexts
                    .get(context)
                    .cloned()
                    .unwrap_or_default();
                for k in &selector.keys {
                    if !values.contains(k) {
                        findings.error(
                            tag,
                            key,
                            format!("`{k}` is not a value of the `{context}` context"),
                        );
                    }
                }
            }
            ParamType::Entity(kind) => {
                let genders = locale
                    .meta
                    .contexts
                    .get("gender")
                    .cloned()
                    .unwrap_or_default();
                for k in &selector.keys {
                    let is_entity = entity_keys.contains(k.as_str())
                        || entity_keys.iter().any(|e| {
                            kind.as_ref()
                                .is_none_or(|kind| e.starts_with(&format!("{kind}.")))
                                && e.split_once('.').is_some_and(|(_, bare)| bare == k)
                        });
                    if !is_entity && !genders.contains(k) {
                        findings.error(
                            tag,
                            key,
                            format!("`{k}` is neither an entity key nor a gender"),
                        );
                    }
                }
            }
            ParamType::Date
            | ParamType::Time
            | ParamType::DateTime
            | ParamType::Ghati
            | ParamType::Instant => {
                findings.error(
                    tag,
                    key,
                    format!(
                        "`${}` is a date, time, instant or ghati value, which offers no selection keys",
                        selector.variable
                    ),
                );
            }
            ParamType::String | ParamType::List => {}
        }
    }
}

fn check_parity(findings: &mut Findings, tag: &str, key: &str, this: &Signature, base: &Signature) {
    // The engine's own patterns are rendered with a parameter set it
    // supplies, so a locale may use one the base locale's pattern does
    // not: a Nepali clock reads by the part of the day and an English one
    // by am and pm.
    let supplied = crate::render::engine_params(key);
    for (name, kind) in &this.params {
        match base.params.get(name) {
            None if supplied.contains(&name.as_str()) => {}
            None => findings.error(
                tag,
                key,
                format!("uses `${name}`, which the base message does not declare"),
            ),
            Some(reference) if !kind.agrees_with(reference) => findings.error(
                tag,
                key,
                format!("uses `${name}` as {kind:?} where the base message has {reference:?}"),
            ),
            Some(_) => {}
        }
    }
    // A message that links another with `:msg` forwards every parameter,
    // so it uses the base's without naming them.
    if this.links.is_empty() {
        for name in base.params.keys() {
            if !this.params.contains_key(name) && !supplied.contains(&name.as_str()) {
                findings.warning(tag, key, format!("does not use `${name}`"));
            }
        }
        // Markup is a pair of rules for the same reason a parameter is,
        // and only one half of it was written. A translation that
        // **drops** the base's markup reads perfectly as text and tells a
        // rich renderer nothing, so the loss is invisible in exactly the
        // place a reviewer looks. The link guard is the params rule's:
        // what `:msg` forwards, it forwards whole.
        for markup in &base.markup {
            if !this.markup.contains(markup) {
                findings.warning(
                    tag,
                    key,
                    format!("does not use markup `{markup}` the base message has"),
                );
            }
        }
    }
    for markup in &this.markup {
        if !base.markup.contains(markup) {
            findings.warning(
                tag,
                key,
                format!("uses markup `{markup}` the base message does not"),
            );
        }
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::panic, reason = "tests fail by panicking")]

    use super::*;
    use crate::source::{Entity, ListPattern, Namespace, sdk_root};

    fn tree() -> Tree {
        Tree::load(&sdk_root()).unwrap_or_else(|e| panic!("{e}"))
    }

    fn namespace<'t>(tree: &'t mut Tree, locale: &str, namespace: &str) -> &'t mut Namespace {
        tree.locales
            .get_mut(locale)
            .and_then(|l| l.namespaces.get_mut(namespace))
            .unwrap_or_else(|| panic!("{locale} {namespace}"))
    }

    fn set(tree: &mut Tree, locale: &str, namespace: &str, key: &str, source: &str) {
        self::namespace(tree, locale, namespace)
            .insert(key.to_string(), Entry::Message(source.to_string()));
    }

    fn errors(report: &Report) -> Vec<String> {
        report
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Error)
            .map(|d| format!("{} {}: {}", d.locale, d.key, d.message))
            .collect()
    }

    /// The day periods of one locale, replaced, and what the validator
    /// says about them.
    fn day_periods(periods: Vec<DayPeriod>) -> Vec<String> {
        let mut tree = tree();
        tree.locales
            .get_mut("en-Latn")
            .unwrap_or_else(|| panic!("the base locale"))
            .meta
            .day_periods = periods;
        errors(&validate(&tree))
    }

    fn period(from: u8, key: &str) -> DayPeriod {
        DayPeriod {
            from,
            key: String::from(key),
        }
    }

    /// Every rule on a locale's metadata refuses its own fault, each by
    /// its own words, and the two fallback-chain shapes warn.
    #[test]
    fn a_locales_metadata_is_refused_rule_by_rule() {
        let mut tree = tree();
        let tags: Vec<String> = tree.locales.keys().cloned().collect();
        let other = tags
            .iter()
            .find(|tag| *tag != BASE_LOCALE)
            .cloned()
            .unwrap_or_else(|| panic!("a second locale"));
        let base = &mut tree
            .locales
            .get_mut(BASE_LOCALE)
            .unwrap_or_else(|| panic!("the base locale"))
            .meta;
        base.numbering_system = String::from("roman");
        base.grouping = vec![3, 0];
        base.contexts.insert(
            String::from("case"),
            vec![String::from("a"), String::from("a")],
        );
        base.contexts.insert(String::from("empty"), Vec::new());
        base.fallback = vec![String::from("xx-Latn"), String::from(BASE_LOCALE)];
        base.list_patterns.insert(
            String::from("broken"),
            ListPattern {
                pair: String::from("{0} and"),
                middle: String::from("{0}, {1}"),
                end: String::from("{1}"),
            },
        );
        tree.locales
            .get_mut(&other)
            .unwrap_or_else(|| panic!("{other}"))
            .meta
            .fallback
            .clear();
        let report = validate(&tree);
        let errors = errors(&report);
        for expected in [
            "unknown numbering system `roman`",
            "a digit group size of 0",
            "context `case` must list distinct values",
            "context `empty` must list distinct values",
            "fallback `xx-Latn` is not a loaded locale",
            "a locale cannot fall back to itself",
            "list pattern `broken.pair` needs `{0}` and `{1}`",
            "list pattern `broken.end` needs `{0}` and `{1}`",
        ] {
            assert!(
                errors.iter().any(|e| e.ends_with(expected)),
                "{expected}: {errors:?}"
            );
        }
        let warnings: Vec<String> = report
            .diagnostics
            .iter()
            .filter(|d| d.severity == Severity::Warning)
            .map(|d| format!("{}: {}", d.locale, d.message))
            .collect();
        for expected in [
            format!("{BASE_LOCALE}: the base locale needs no fallback chain"),
            format!("{other}: the fallback chain does not end in the base locale"),
        ] {
            assert!(warnings.contains(&expected), "{expected}: {warnings:?}");
        }
    }

    #[test]
    fn a_days_parts_are_in_order_and_named_once() {
        assert!(
            day_periods(vec![period(6, "day"), period(18, "night")]).is_empty(),
            "a division of the locale's own is accepted"
        );

        // Out of order, which would silently swallow a part: the walk
        // takes the last entry an hour reaches.
        let out_of_order = day_periods(vec![period(18, "night"), period(6, "day")]);
        assert!(
            out_of_order.iter().any(|e| e.contains("earliest first")),
            "{out_of_order:?}"
        );

        // Two parts at the same hour, which is the same swallowing.
        let same_hour = day_periods(vec![period(6, "day"), period(6, "night")]);
        assert!(!same_hour.is_empty(), "two parts may not start together");

        let not_an_hour = day_periods(vec![period(24, "day")]);
        assert!(
            not_an_hour
                .iter()
                .any(|e| e.contains("not an hour of the day")),
            "{not_an_hour:?}"
        );

        let twice = day_periods(vec![period(6, "day"), period(18, "day")]);
        assert!(twice.iter().any(|e| e.contains("share a key")), "{twice:?}");

        let none = day_periods(Vec::new());
        assert!(
            none.iter().any(|e| e.contains("leave it out")),
            "an empty division names the way back: {none:?}"
        );
    }

    #[test]
    fn the_sdk_sources_pass() {
        let report = validate(&tree());
        assert!(report.passed(), "{}", report.markdown());
        // The strict locales carry every key; the two at `base` completeness
        // (Hindi and Sanskrit, from the migration) carry the entities only.
        for tag in ["en-Latn", "ne-Deva-NP"] {
            let coverage = report.coverage.get(tag).unwrap_or_else(|| panic!("{tag}"));
            assert!(coverage.missing.is_empty(), "{tag}: {:?}", coverage.missing);
        }
        // 58 records shaped by hand, 225 more from the baseline engine's
        // name tables (`migrate baseline`).
        assert!(report.messages > 40 && report.entities >= 280, "{report:?}");
        // The catalogue's coverage is reported per closed kind: the signs
        // and the nakshatras complete, nine grahas so far (the outer
        // planets' records come with the migration of the name tables),
        // most kinds untouched.
        let kind = |name: &str| {
            report
                .catalogue
                .get(name)
                .unwrap_or_else(|| panic!("no coverage row for {name}"))
        };
        assert_eq!((kind("graha").present, kind("graha").total), (12, 12));
        assert_eq!(kind("rashi").present, 12);
        assert_eq!(kind("nakshatra").present, 27);
        // Every point: the lagna, the seven upagrahas the baseline engine
        // names, the eleven BPHS names and the thirty named since
        // (`docs/03-design/entity-names.md` §4c, §4e).
        assert_eq!(kind("point").present, 49);
        assert_eq!(kind("era").present, 13);
        for (name, total) in [
            ("tithi", 30),
            ("karana", 11),
            ("yoga", 27),
            ("vara", 7),
            ("samvatsara", 60),
            ("dignity", 11),
            ("relationship", 5),
            ("chara_karaka", 8),
            ("avastha_baladi", 5),
            ("tatwa", 5),
            ("varna", 5),
            ("gana", 3),
            ("nadi", 3),
            ("yoni", 14),
            ("paksha", 2),
            ("ayana", 2),
            // Imported whole from the baseline engine's vetted name tables,
            // and Ketaki's (K1), named from its almanac.
            ("ayanamsha", 48),
            ("house_system", 22),
            ("masa", 12),
            ("direction", 8),
            ("avastha_deeptadi", 9),
            ("avastha_lajjitadi", 6),
            ("avastha_jagradadi", 3),
        ] {
            assert_eq!(
                (kind(name).present, kind(name).total),
                (total, total),
                "{name}"
            );
        }
        // The engine names 27 of the catalogue's 37 deities, and the
        // tithi lords name the other ten (`entity-names.md` §4e).
        assert!(kind("deity").present == 37 && kind("deity").total == 37);
        assert_eq!(
            report.coverage.len(),
            6,
            "four written, `sa-Latn` derived, `en-Latn-NP` its metadata and the signs' names"
        );
        assert!(
            !report.catalogue.contains_key("rule"),
            "an open kind has no coverage row"
        );
    }

    /// A Nepali Sun with a gender outside the context, and an English
    /// entity the catalogue does not know.
    fn sabotage_entities(t: &mut Tree) {
        if let Some(ne) = t.locales.get_mut("ne-Deva-NP") {
            ne.meta.numbering_system = String::from("mars");
            ne.namespaces
                .entry(ENTITY_NAMESPACE.into())
                .or_insert_with(Namespace::default)
                .entries
                .insert(
                    "graha.SUN".into(),
                    Entry::Entity(Entity {
                        forms: [("name".to_string(), "सूर्य".to_string())]
                            .into_iter()
                            .collect(),
                        gender: Some("x".into()),
                        ..Entity::default()
                    }),
                );
        }
        if let Some(en) = t.locales.get_mut("en-Latn") {
            en.namespaces
                .entry(ENTITY_NAMESPACE.into())
                .or_insert_with(Namespace::default)
                .entries
                .insert(
                    "graha.VULCAN".into(),
                    Entry::Entity(Entity {
                        forms: [("name".to_string(), "Vulcan".to_string())]
                            .into_iter()
                            .collect(),
                        gender: None,
                        ..Entity::default()
                    }),
                );
        }
    }

    /// The whole of a translation's markup is a pair of rules, because
    /// each half is invisible in the other's direction.
    #[test]
    fn a_translation_may_neither_add_nor_drop_the_bases_markup() {
        fn said(locale: &str, namespace: &str, key: &str, source: &str) -> Vec<String> {
            let mut tree = tree();
            set(&mut tree, locale, namespace, key, source);
            let whole = format!("{namespace}.{key}");
            validate(&tree)
                .diagnostics
                .iter()
                .filter(|d| d.severity == Severity::Warning && d.key == whole)
                .map(|d| d.message.clone())
                .collect()
        }
        // Dropped. `sdk.reason.lordship` is the base's `{#b}` message and
        // the corpus's most-said reason; a translation without the tag
        // reads correctly and tells a rich renderer nothing.
        let dropped = said(
            "ne-Deva-NP",
            "sdk.reason",
            "lordship",
            "{$graha :entity kind=graha} {$bhava :integer} भावको स्वामी हो",
        );
        assert!(
            dropped
                .iter()
                .any(|w| w == "does not use markup `b` the base message has"),
            "{dropped:?}"
        );
        // Added. The base does not use the tag, so no renderer has been
        // told what it means and only this locale would carry it.
        let added = said(
            "ne-Deva-NP",
            "sdk.reason",
            "grahaAt",
            "{#i}{$graha :entity kind=graha}{/i} {$rashi :entity kind=rashi} {$degree :dms}",
        );
        assert!(
            added
                .iter()
                .any(|w| w == "uses markup `i` the base message does not"),
            "{added:?}"
        );
        // And the shipped sources say neither, which is the state the
        // pair exists to keep: both locales carry `{#b}` on both keys.
        let shipped = validate(&tree());
        assert!(
            !shipped
                .diagnostics
                .iter()
                .any(|d| d.message.contains("markup")),
            "the shipped sources should say nothing about markup"
        );
    }

    #[test]
    fn each_gate_fires() {
        let mut t = tree();
        set(&mut t, "ne-Deva-NP", "sdk.reason", "extra", "x");
        set(&mut t, "ne-Deva-NP", "sdk.reason", "appName", "{$who}");
        set(
            &mut t,
            "ne-Deva-NP",
            "sdk.reason",
            "welcome",
            ".input {$n :integer} .match $n two {{a}} * {{b}}",
        );
        set(
            &mut t,
            "ne-Deva-NP",
            "sdk.reason",
            "greeting",
            ".input {$gender :string} .match $gender x {{a}} * {{b}}",
        );
        set(&mut t, "en-Latn", "sdk.reason", "broken", "a } b");
        set(
            &mut t,
            "en-Latn",
            "sdk.reason",
            "dangling",
            "{sdk.reason.nowhere :msg} {graha.VULCAN :entity} {graha.PLUTO :entity} {$x :entity kind=asteroid}",
        );
        set(
            &mut t,
            "en-Latn",
            "sdk.reason",
            "rashiNature",
            ".input {$rashi :entity kind=rashi} .match $rashi SUN {{a}} * {{b}}",
        );
        namespace(&mut t, "ne-Deva-NP", "sdk.reason")
            .entries
            .remove("lordship");
        sabotage_entities(&mut t);
        // Every catalogue key is named now, so the base forgets one for a
        // message to name before it is described.
        namespace(&mut t, "en-Latn", ENTITY_NAMESPACE)
            .entries
            .remove("graha.PLUTO");
        let report = validate(&t);
        let found = errors(&report).join("\n");
        for expected in [
            "extra: not a key of the base locale",
            "appName: uses `$who`, which the base message does not declare",
            "welcome: `two` is never a cardinal category in ne-Deva-NP",
            "greeting: `x` is not a value of the `gender` context",
            "broken: `}` in text must be escaped",
            "dangling: `:msg` names `sdk.reason.nowhere`",
            "dangling: `:entity` names `graha.VULCAN`, which is not a catalogue key",
            "dangling: `kind=asteroid` is not a catalogue kind",
            "graha.VULCAN: not a catalogue key: unknown graha key `VULCAN`",
            "rashiNature: `SUN` is neither an entity key nor a gender",
            "lordship: missing; the locale declares strict completeness",
            "unknown numbering system `mars`",
            "graha.SUN: gender `x` is not a value",
        ] {
            assert!(
                found.contains(expected),
                "expected {expected:?} in:\n{found}"
            );
        }
        assert!(
            report
                .diagnostics
                .iter()
                .any(|d| d.severity == Severity::Warning && d.message.contains("no `prose` form"))
        );
        // A catalogue key the entity namespace does not describe yet is a
        // warning, not an error: the record can come later.
        assert!(report.diagnostics.iter().any(|d| {
            d.severity == Severity::Warning
                && d.message
                    .contains("`graha.PLUTO`, which the entity namespace does not describe yet")
        }));
        assert!(!report.passed());
    }
}
