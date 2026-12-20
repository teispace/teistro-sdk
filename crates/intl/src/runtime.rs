//! The engine's runtime API (`02-architecture/03-localization-architecture.md`,
//! "Runtime API"): a pack or bundle loaded after construction adds a
//! locale or a namespace or replaces entries, an in-memory override
//! patches one message without a rebuild, and the report says what is
//! loaded, overridden and covered. Every render still says which locale
//! answered and whether an override did ([`crate::Rendered`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Serialize;

use crate::mf2::parse;
use crate::pack::{BUNDLE_MAGIC, Bundle, Pack, PackError};
use crate::render::{Intl, IntlError, plurals_for};
use crate::source::{BASE_LOCALE, Entry, Landed, LocaleSource, Meta, Namespace};

/// A pack or bundle loaded at runtime: what the provenance envelope
/// records (ADR-0020).
///
/// ```
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::{Intl, sdk_root};
/// #
/// # let tree = Tree::load(&sdk_root())?;
/// # let mut intl = Intl::from_tree(&tree)?;
///
/// use teistro_intl::pack;
///
/// // A consumer's Nepali pack of one namespace, loaded over the shipped one.
/// let bytes = pack::build(&tree.locales["ne-Deva-NP"], "sdk.reason")?;
/// let loaded = intl.load_pack(&bytes)?;
/// // Every entry stood already, and a message keeps nothing of what it replaces.
/// assert_eq!((loaded.locale.as_str(), loaded.namespaces.as_slice()), ("ne-Deva-NP", &[String::from("sdk.reason")][..]));
/// assert_eq!(loaded.replaced, loaded.entries);
/// assert_eq!(loaded.merged, 0);
/// assert_eq!(loaded.sha256.len(), 64);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Loaded {
    /// The locale.
    pub locale: String,
    /// The namespaces the file carried.
    pub namespaces: Vec<String>,
    /// The entries it carried.
    pub entries: usize,
    /// The entries that stood where one already stood and kept nothing
    /// of it.
    pub replaced: usize,
    /// The entity records that stood where one already stood and kept a
    /// form, a gender or a glyph the file did not carry
    /// ([`Entity::overlaid`](crate::source::Entity::overlaid)).
    pub merged: usize,
    /// The file's SHA-256, lower-case hex.
    pub sha256: String,
}

/// One locale in the runtime report.
///
/// ```
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::{Intl, sdk_root};
/// #
/// # let tree = Tree::load(&sdk_root())?;
/// # let mut intl = Intl::from_tree(&tree)?;
///
/// let report = intl.report();
/// let nepali = report.locales.iter().find(|locale| locale.tag == "ne-Deva-NP").ok_or("loaded")?;
/// // Strict: every base key present.
/// assert!(nepali.coverage.is_some_and(|(present, total)| present == total));
/// assert_eq!(nepali.overrides, 0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LocaleReport {
    /// The tag.
    pub tag: String,
    /// The namespaces loaded.
    pub namespaces: Vec<String>,
    /// The entries loaded.
    pub entries: usize,
    /// The overrides in force.
    pub overrides: usize,
    /// Base keys present (through an entry or an override) against base
    /// keys, when the base locale is loaded.
    pub coverage: Option<(usize, usize)>,
    /// The namespaces no reviewer has signed off.
    pub draft: Vec<String>,
}

/// What the engine holds: the current locale, every locale with its
/// coverage, the files loaded at runtime and the overrides in force.
///
/// ```
/// # use teistro_intl::source::Tree;
/// # use teistro_intl::{Intl, sdk_root};
/// #
/// # let tree = Tree::load(&sdk_root())?;
/// # let mut intl = Intl::from_tree(&tree)?;
///
/// intl.set_override("en-Latn", "sdk.reason.appName", "Teistro Almanac")?;
/// let report = intl.report();
/// assert_eq!((report.current.as_str(), report.overrides), ("en-Latn", 1));
/// assert_eq!(report.locales.len(), 6);
/// assert!(report.loaded.is_empty());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RuntimeReport {
    /// The current locale.
    pub current: String,
    /// Every locale, sorted.
    pub locales: Vec<LocaleReport>,
    /// The files loaded at runtime, in order.
    pub loaded: Vec<Loaded>,
    /// The overrides in force, every locale's.
    pub overrides: usize,
}

impl RuntimeReport {
    /// The report as Markdown.
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// let markdown = intl.report().markdown();
    /// assert!(markdown.contains("ne-Deva-NP"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn markdown(&self) -> String {
        let mut out = format!(
            "current locale {}; {} loaded at runtime; {} overrides\n\n| locale | namespaces | entries | overrides | coverage |\n|---|---|---:|---:|---:|\n",
            self.current,
            self.loaded.len(),
            self.overrides
        );
        for locale in &self.locales {
            let _ = writeln!(
                out,
                "| {} | {} | {} | {} | {} |",
                locale.tag,
                locale.namespaces.join(", "),
                locale.entries,
                locale.overrides,
                locale
                    .coverage
                    .map_or_else(|| String::from("—"), |(p, t)| format!("{p}/{t}"))
            );
        }
        if !self.loaded.is_empty() {
            out.push_str("\n| loaded | namespaces | entries | replaced | merged | sha256 |\n|---|---|---:|---:|---:|---|\n");
            for file in &self.loaded {
                let _ = writeln!(
                    out,
                    "| {} | {} | {} | {} | {} | {} |",
                    file.locale,
                    file.namespaces.join(", "),
                    file.entries,
                    file.replaced,
                    file.merged,
                    file.sha256
                );
            }
        }
        out
    }
}

/// The content of one file: its locale, its metadata when it carries any,
/// its namespaces and its hash.
struct FileContent {
    tag: String,
    meta: Option<Meta>,
    namespaces: Vec<(String, Namespace)>,
    sha256: String,
}

fn pack_error(error: PackError) -> IntlError {
    IntlError(error.0)
}

fn read_file(bytes: &[u8]) -> Result<FileContent, IntlError> {
    if bytes.starts_with(&BUNDLE_MAGIC) {
        let bundle = Bundle::parse(bytes).map_err(pack_error)?;
        return Ok(FileContent {
            tag: bundle.locale().to_string(),
            meta: Some(bundle.meta().map_err(pack_error)?),
            namespaces: bundle.namespaces().collect(),
            sha256: bundle.content_sha256(),
        });
    }
    let pack = Pack::parse(bytes).map_err(pack_error)?;
    let meta = if pack.has_meta() {
        Some(pack.meta().map_err(pack_error)?)
    } else {
        None
    };
    Ok(FileContent {
        tag: pack.locale().to_string(),
        meta,
        namespaces: vec![(pack.namespace().to_string(), pack.to_namespace())],
        sha256: pack.content_sha256(),
    })
}

impl Intl {
    /// Loads a `.tpack` or a `.tbundle` after construction: a new locale
    /// is added (its metadata from the file, its plural rules from ICU4X),
    /// and a known locale gains the namespaces and every entry the file
    /// carries.
    ///
    /// An entry is **laid over** whatever stands under its key rather than
    /// replacing it blind ([`Namespace::overlay`]): a message replaces,
    /// because it is one string, and two entity records merge their forms,
    /// because a record's forms are an open set and a file carrying one
    /// form means to add that form. So a pack that gives every nakshatra a
    /// `phala` leaves its `name` and its `iast` standing, and the record
    /// returned counts both what was kept (`merged`) and what was not
    /// (`replaced`).
    ///
    /// The file is verified as on any read; its hash goes to the record
    /// returned and to [`Intl::report`].
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// use teistro_intl::pack;
    ///
    /// // A consumer's Nepali pack of one namespace, loaded over the shipped one.
    /// let bytes = pack::build(&tree.locales["ne-Deva-NP"], "sdk.reason")?;
    /// let loaded = intl.load_pack(&bytes)?;
    /// assert_eq!(intl.loaded(), [loaded]);
    /// // Bytes that are not a pack are refused.
    /// assert!(intl.load_pack(b"not a pack").is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A file that does not parse or verify; a pack without metadata for a
    /// locale not yet loaded; a locale ICU4X has no plural rules for.
    pub fn load_pack(&mut self, bytes: &[u8]) -> Result<Loaded, IntlError> {
        let file = read_file(bytes)?;
        // What the file says of its own review: a reviewer's pack lifts a
        // draft, and a pack with no metadata says nothing.
        let drafts = file.meta.as_ref().map(|meta| meta.draft.clone());
        if !self.locales.contains(&file.tag) {
            let meta = file.meta.ok_or_else(|| {
                IntlError(format!(
                    "{}: the pack carries no metadata and the locale is not loaded",
                    file.tag
                ))
            })?;
            let plurals = plurals_for(&file.tag)?;
            self.locales.add(
                LocaleSource {
                    tag: file.tag.clone(),
                    meta,
                    namespaces: BTreeMap::new(),
                },
                plurals,
            );
        }
        let locale = self
            .locales
            .source_mut(&file.tag)
            .ok_or_else(|| IntlError(format!("no locale {}", file.tag)))?;
        let mut entries = 0;
        let mut replaced = 0;
        let mut merged = 0;
        let mut names = Vec::with_capacity(file.namespaces.len());
        for (name, namespace) in file.namespaces {
            let target = locale.namespaces.entry(name.clone()).or_default();
            for (key, entry) in namespace.entries {
                entries += 1;
                match target.overlay(key, entry) {
                    Landed::Added => {}
                    Landed::Replaced => replaced += 1,
                    Landed::Merged => merged += 1,
                }
            }
            names.push(name);
        }
        if let Some(drafts) = drafts {
            locale.meta.draft.retain(|name| !names.contains(name));
            let carried = drafts.into_iter().filter(|name| names.contains(name));
            locale.meta.draft.extend(carried);
        }
        self.forget_parsed(&file.tag, None);
        let loaded = Loaded {
            locale: file.tag,
            namespaces: names,
            entries,
            replaced,
            merged,
            sha256: file.sha256,
        };
        self.loaded.push(loaded.clone());
        Ok(loaded)
    }

    /// Overrides one message of a locale in memory: the source is checked
    /// now and stands before the locale's own entry, and before any
    /// fallback, until cleared. A key the locale lacks becomes available.
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// intl.set_override("en-Latn", "sdk.reason.appName", "Teistro Almanac")?;
    /// let name = intl.render("sdk.reason.appName", &teistro_intl::Params::new());
    /// assert_eq!(name.text, "Teistro Almanac");
    /// assert!(name.is_override);
    /// // A source that does not parse is refused now, not at render.
    /// assert!(intl.set_override("en-Latn", "sdk.reason.appName", "{$unclosed").is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// An unknown locale, or a source that does not parse (with its
    /// offset).
    pub fn set_override(&mut self, tag: &str, key: &str, source: &str) -> Result<(), IntlError> {
        if !self.locales.contains(tag) {
            return Err(IntlError(format!("unknown locale {tag}")));
        }
        parse(source)
            .map_err(|e| IntlError(format!("override `{key}` in {tag} does not parse: {e}")))?;
        self.overrides
            .entry(tag.to_string())
            .or_default()
            .insert(key.to_string(), Entry::Message(source.to_string()));
        self.forget_parsed(tag, Some(key));
        Ok(())
    }

    /// Several overrides of one locale at once.
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// intl.set_overrides("en-Latn", [("sdk.reason.appName", "Almanac"), ("app.tagline", "Days, read well")])?;
    /// assert_eq!(intl.override_count(), 2);
    /// // A key the locale lacked is now there.
    /// assert!(intl.has("app.tagline"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Intl::set_override`]; the overrides before the failing one
    /// stand.
    pub fn set_overrides<'k>(
        &mut self,
        tag: &str,
        overrides: impl IntoIterator<Item = (&'k str, &'k str)>,
    ) -> Result<(), IntlError> {
        for (key, source) in overrides {
            self.set_override(tag, key, source)?;
        }
        Ok(())
    }

    /// Clears one override; whether there was one.
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// intl.set_override("en-Latn", "sdk.reason.appName", "Almanac")?;
    /// assert!(intl.clear_override("en-Latn", "sdk.reason.appName"));
    /// assert!(!intl.clear_override("en-Latn", "sdk.reason.appName"));
    /// assert_eq!(intl.render("sdk.reason.appName", &teistro_intl::Params::new()).text, "Teistro");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn clear_override(&mut self, tag: &str, key: &str) -> bool {
        let cleared = self
            .overrides
            .get_mut(tag)
            .is_some_and(|overrides| overrides.remove(key).is_some());
        if cleared {
            self.forget_parsed(tag, Some(key));
        }
        cleared
    }

    /// Clears every override of a locale, or of every locale.
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// intl.set_override("en-Latn", "sdk.reason.appName", "Almanac")?;
    /// intl.set_override("ne-Deva-NP", "sdk.reason.appName", "पात्रो")?;
    /// intl.clear_overrides(Some("ne-Deva-NP"));
    /// assert_eq!(intl.override_count(), 1);
    /// intl.clear_overrides(None);
    /// assert_eq!(intl.override_count(), 0);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn clear_overrides(&mut self, tag: Option<&str>) {
        if let Some(tag) = tag {
            self.overrides.remove(tag);
            self.forget_parsed(tag, None);
        } else {
            let tags: Vec<String> = self.overrides.keys().cloned().collect();
            self.overrides.clear();
            for tag in tags {
                self.forget_parsed(&tag, None);
            }
        }
    }

    /// The overrides in force, every locale's.
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// assert_eq!(intl.override_count(), 0);
    /// intl.set_override("hi-Deva-IN", "sdk.reason.appName", "टेइस्ट्रो")?;
    /// assert_eq!(intl.override_count(), 1);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn override_count(&self) -> usize {
        self.overrides.values().map(BTreeMap::len).sum()
    }

    /// The files loaded at runtime, in order.
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// // Nothing loaded after construction yet.
    /// assert!(intl.loaded().is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn loaded(&self) -> &[Loaded] {
        &self.loaded
    }

    /// What the engine holds: every locale with its coverage of the base
    /// locale's keys, the files loaded at runtime, the overrides in force.
    ///
    /// ```
    /// # use teistro_intl::source::Tree;
    /// # use teistro_intl::{Intl, sdk_root};
    /// #
    /// # let tree = Tree::load(&sdk_root())?;
    /// # let mut intl = Intl::from_tree(&tree)?;
    ///
    /// use teistro_intl::pack;
    ///
    /// // A consumer's Nepali pack of one namespace, loaded over the shipped one.
    /// let bytes = pack::build(&tree.locales["ne-Deva-NP"], "sdk.reason")?;
    /// let loaded = intl.load_pack(&bytes)?;
    /// let report = intl.report();
    /// assert_eq!(report.loaded.len(), 1);
    /// assert_eq!(report.loaded[0].sha256, loaded.sha256);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn report(&self) -> RuntimeReport {
        let base_keys: Option<BTreeSet<String>> = self
            .locales
            .source(BASE_LOCALE)
            .map(|base| base.keys().collect());
        let locales = self
            .locales
            .sources()
            .map(|locale| {
                let overrides = self.overrides.get(&locale.tag);
                let coverage = base_keys.as_ref().map(|keys| {
                    let present = keys
                        .iter()
                        .filter(|key| {
                            locale.entry(key).is_some()
                                || overrides.is_some_and(|o| o.contains_key(key.as_str()))
                        })
                        .count();
                    (present, keys.len())
                });
                LocaleReport {
                    tag: locale.tag.clone(),
                    namespaces: locale.namespaces.keys().cloned().collect(),
                    entries: locale.namespaces.values().map(|ns| ns.entries.len()).sum(),
                    overrides: overrides.map_or(0, BTreeMap::len),
                    coverage,
                    draft: locale.meta.draft.clone(),
                }
            })
            .collect();
        RuntimeReport {
            current: self.current.clone(),
            locales,
            loaded: self.loaded.clone(),
            overrides: self.override_count(),
        }
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::panic,
        clippy::unwrap_used,
        clippy::indexing_slicing,
        reason = "tests fail by panicking"
    )]

    use super::*;
    use std::sync::Arc;

    use crate::pack;
    use crate::render::{Value, params};
    use crate::source::{ENTITY_NAMESPACE, Entity, Tree, sdk_root};

    fn engine(locale: &str) -> Intl {
        let tree = Tree::load(&sdk_root()).unwrap_or_else(|e| panic!("{e}"));
        let mut intl = Intl::from_tree(&tree).unwrap_or_else(|e| panic!("{e}"));
        intl.set_locale(locale).unwrap_or_else(|e| panic!("{e}"));
        intl
    }

    fn namespace(pairs: &[(&str, &str)]) -> Namespace {
        let mut namespace = Namespace::default();
        for (key, source) in pairs {
            namespace.insert(key.to_string(), Entry::Message(source.to_string()));
        }
        namespace
    }

    /// A locale that carries every **name** and no message renders its
    /// names, inside whatever sentence answered.
    ///
    /// A message and a value are different things: the sentence belongs to
    /// the locale that answered it, and the Sun belongs to the reader.
    /// Before this, a fallback dragged the entity slots to the answering
    /// locale too, so `hi-Deva-IN` — which names every graha, rashi and
    /// nakshatra — rendered **identical English**, measured at 0 of 433
    /// items differing on `interpret-measured.md`. It is 374 now.
    ///
    /// Hindi has carried the composed text since SR-38, so the test takes
    /// `sdk.condition` away to keep the case it is about.
    #[test]
    fn a_locale_with_names_and_no_messages_still_says_its_names() {
        let mut tree = Tree::load(&sdk_root()).unwrap_or_else(|e| panic!("{e}"));
        if let Some(hindi) = tree.locales.get_mut("hi-Deva-IN") {
            hindi.namespaces.remove("sdk.condition");
        }
        let mut intl = Intl::from_tree(&tree).unwrap_or_else(|e| panic!("{e}"));
        intl.set_locale("hi-Deva-IN")
            .unwrap_or_else(|e| panic!("{e}"));
        let said = intl.render(
            "sdk.condition.retrograde",
            &params([("graha", Value::entity("graha.SUN"))]),
        );
        // The frame is English, and says so.
        assert!(said.is_fallback, "this hi-Deva-IN carries no sdk.condition");
        assert_eq!(said.resolved_from.as_deref(), Some("en-Latn"));
        // The name is not.
        let Some(named) = intl.entity_from("hi-Deva-IN", "graha.SUN") else {
            panic!("hi-Deva-IN names the Sun")
        };
        let hindi = named.name().to_string();
        assert!(!hindi.is_ascii(), "the Hindi name is Devanagari: {hindi}");
        assert!(
            said.text.contains(&hindi),
            "{} should carry {hindi}",
            said.text
        );

        // And the base locale still reads as itself, with nothing borrowed.
        intl.set_locale("en-Latn").unwrap_or_else(|e| panic!("{e}"));
        let english = intl.render(
            "sdk.condition.retrograde",
            &params([("graha", Value::entity("graha.SUN"))]),
        );
        assert!(!english.is_fallback);
        assert!(english.text.is_ascii(), "{}", english.text);
    }

    #[test]
    fn an_override_stands_before_the_locales_own_entry_and_is_reported() {
        let mut intl = engine("ne-Deva-NP");
        let before = intl.render("sdk.reason.appName", &params([]));
        assert!(!before.is_override);
        intl.set_override("ne-Deva-NP", "sdk.reason.appName", "टेइस्ट्रो प्रो")
            .unwrap();
        let after = intl.render("sdk.reason.appName", &params([]));
        assert_eq!(after.text, "टेइस्ट्रो प्रो");
        assert!(after.is_override && !after.is_fallback);
        assert_eq!(after.resolved_from.as_deref(), Some("ne-Deva-NP"));
        // A key the locale never had becomes available, with parameters.
        assert!(!intl.has("sdk.ui.title"));
        intl.set_override("ne-Deva-NP", "sdk.ui.title", "{$name} को कुण्डली")
            .unwrap();
        assert!(intl.has("sdk.ui.title"));
        let title = intl.render("sdk.ui.title", &params([("name", Value::from("सीता"))]));
        assert_eq!(title.text, "सीता को कुण्डली");
        // An override in the fallback locale answers a key the current one
        // lacks, and says it fell back.
        intl.set_override("en-Latn", "sdk.ui.footer", "Computed by Teistro")
            .unwrap();
        let footer = intl.render("sdk.ui.footer", &params([]));
        assert!(footer.is_override && footer.is_fallback);
        // A broken source and an unknown locale are refused at the call.
        assert!(
            intl.set_override("ne-Deva-NP", "sdk.ui.x", "a } b")
                .is_err_and(|e| e.0.contains("does not parse"))
        );
        assert!(intl.set_override("xx-Latn", "sdk.ui.x", "a").is_err());
        assert_eq!(intl.override_count(), 3);
        // Clearing restores the locale's own entry.
        assert!(intl.clear_override("ne-Deva-NP", "sdk.reason.appName"));
        assert!(!intl.clear_override("ne-Deva-NP", "sdk.reason.appName"));
        assert_eq!(intl.render("sdk.reason.appName", &params([])), before);
        intl.clear_overrides(None);
        assert_eq!(intl.override_count(), 0);
        assert!(!intl.has("sdk.ui.title"));
        // Several at once stand until the failing one, and one locale's
        // clear leaves another's.
        assert!(
            intl.set_overrides(
                "ne-Deva-NP",
                [("sdk.ui.a", "क"), ("sdk.ui.b", "ख"), ("sdk.ui.c", "a } b")]
            )
            .is_err()
        );
        assert_eq!(intl.override_count(), 2);
        intl.set_overrides("en-Latn", [("sdk.ui.a", "A")]).unwrap();
        intl.clear_overrides(Some("ne-Deva-NP"));
        assert_eq!(intl.override_count(), 1);
        assert_eq!(intl.render("sdk.ui.a", &params([])).text, "A");
    }

    /// Every rite a muhurta is sought for is named in every locale, in the
    /// locale's own script (#549); Nepali says its everyday names.
    #[test]
    fn every_rite_is_named_in_every_locale_in_its_own_script() {
        use teistro_core::catalogue::MuhurtaRite;

        let intl = engine("en-Latn");
        for (tag, devanagari) in [
            ("en-Latn", false),
            ("ne-Deva-NP", true),
            ("hi-Deva-IN", true),
            ("sa-Deva", true),
            ("sa-Latn", false),
        ] {
            let locale = intl.locales.source(tag).unwrap();
            for rite in MuhurtaRite::ALL {
                let key = format!("muhurta_rite.{}", rite.key());
                let entity = locale.entity(&key).unwrap_or_else(|| panic!("{tag} {key}"));
                for form in ["name", "prose", "iast"] {
                    assert!(entity.form(form).is_some(), "{tag} {key} {form}");
                }
                let in_devanagari = entity
                    .name()
                    .chars()
                    .any(|c| ('\u{0900}'..='\u{097F}').contains(&c));
                assert_eq!(in_devanagari, devanagari, "{tag} {key}");
            }
        }
        let name = |tag: &str, key: &str| {
            intl.entity_from(tag, &format!("muhurta_rite.{key}"))
                .unwrap()
                .name()
                .to_owned()
        };
        assert_eq!(name("en-Latn", "UPANAYANA"), "Thread Ceremony");
        assert_eq!(name("ne-Deva-NP", "UPANAYANA"), "व्रतबन्ध");
        assert_eq!(name("hi-Deva-IN", "UPANAYANA"), "उपनयन");
        assert_eq!(name("sa-Deva", "VIVAHA"), "विवाह");
        assert_eq!(name("sa-Latn", "GRIHA_PRAVESHA"), "Gṛhapraveśa");
        let pasni = intl
            .entity_from("ne-Deva-NP", "muhurta_rite.ANNAPRASHANA")
            .unwrap();
        assert_eq!(
            (pasni.name(), pasni.form("short")),
            ("अन्नप्राशन", Some("पास्नी"))
        );
    }

    /// A record's forms are an open set, so a pack carrying one form adds
    /// that form: the alternative loses every form the file did not carry,
    /// and two corpora could then never describe the same subject
    /// (`03-design/state-readings.md` §3).
    #[test]
    fn a_pack_lays_an_entity_record_over_the_one_standing() {
        let mut intl = engine("ne-Deva-NP");
        let nepali = intl.locales.source("ne-Deva-NP").unwrap().clone();
        let standing = intl
            .entity_from("ne-Deva-NP", "nakshatra.ASHWINI")
            .unwrap()
            .clone();
        assert_eq!(standing.form("iast"), Some("Aśvinī"));
        assert_eq!(standing.form("phala"), None);

        let mut phala = Entity::default();
        phala
            .forms
            .insert(String::from("phala"), String::from("शीघ्र, आरोग्य"));
        let mut overlay = nepali.clone();
        let mut namespace = Namespace::default();
        namespace.insert(String::from("nakshatra.ASHWINI"), Entry::Entity(phala));
        overlay.namespaces = [(String::from(ENTITY_NAMESPACE), namespace)]
            .into_iter()
            .collect();

        let loaded = intl
            .load_pack(&pack::build(&overlay, ENTITY_NAMESPACE).unwrap())
            .unwrap();
        assert_eq!(
            (loaded.entries, loaded.replaced, loaded.merged),
            (1, 0, 1),
            "the record kept forms the file did not carry"
        );
        let after = intl.entity_from("ne-Deva-NP", "nakshatra.ASHWINI").unwrap();
        assert_eq!(after.form("phala"), Some("शीघ्र, आरोग्य"));
        assert_eq!(after.form("iast"), Some("Aśvinī"), "the rest still stands");
        assert_eq!(after.name(), standing.name());

        // A file carrying every form the record has keeps nothing of it,
        // and says so.
        let mut whole = nepali.clone();
        let mut namespace = Namespace::default();
        namespace.insert(
            String::from("nakshatra.ASHWINI"),
            Entry::Entity(
                intl.entity_from("ne-Deva-NP", "nakshatra.ASHWINI")
                    .unwrap()
                    .clone(),
            ),
        );
        whole.namespaces = [(String::from(ENTITY_NAMESPACE), namespace)]
            .into_iter()
            .collect();
        let loaded = intl
            .load_pack(&pack::build(&whole, ENTITY_NAMESPACE).unwrap())
            .unwrap();
        assert_eq!((loaded.replaced, loaded.merged), (1, 0));
    }

    /// The precedence of what an engine holds, wherever each part came
    /// from (`03-design/intl-engine-and-packs.md` §8): the locales it was
    /// built over, then every pack or bundle loaded at runtime **in the
    /// order it was loaded**, each laid over what stands, then the
    /// overrides, which stand before all of them and keep standing when a
    /// pack loaded later replaces the entry beneath. A binding that reads a
    /// pack from a blob, a file or its own bundle hands the engine bytes
    /// either way, so the place a pack came from is not a rule; the order
    /// the consumer loaded it in is, and the report lists it.
    /// Engines built from one shared decoding never see each other's
    /// packs: the locale a pack changes is copied for that engine, and
    /// the shared one and every other engine keep the build's entry.
    #[test]
    fn a_pack_loaded_into_one_shared_engine_stays_there() {
        let tree = Tree::load(&sdk_root()).unwrap_or_else(|e| panic!("{e}"));
        let shared: BTreeMap<String, Arc<LocaleSource>> = tree
            .locales
            .into_iter()
            .map(|(tag, locale)| (tag, Arc::new(locale)))
            .collect();
        let nepali = Arc::clone(&shared["ne-Deva-NP"]);
        let open = || {
            let mut intl = Intl::shared(shared.clone()).unwrap();
            intl.set_locale("ne-Deva-NP").unwrap();
            intl
        };
        let (mut changed, other) = (open(), open());
        let said = |intl: &Intl| intl.render("sdk.reason.appName", &params([])).text;
        let built = said(&other);
        let mut patched = (*nepali).clone();
        patched.namespaces = [(String::from("sdk.reason"), namespace(&[("appName", "मेरो")]))]
            .into_iter()
            .collect();
        changed
            .load_pack(&pack::build(&patched, "sdk.reason").unwrap())
            .unwrap();
        assert_eq!(said(&changed), "मेरो");
        assert_eq!(
            said(&other),
            built,
            "another engine keeps the build's entry"
        );
        assert_eq!(said(&open()), built, "and so does one opened after");
        assert!(
            Arc::ptr_eq(other.locales.shared("ne-Deva-NP").unwrap(), &nepali),
            "the engines that changed nothing still share the decoding"
        );
    }

    #[test]
    fn what_stands_is_the_build_then_each_pack_in_load_order_then_the_overrides() {
        let mut intl = engine("ne-Deva-NP");
        let nepali = intl.locales.source("ne-Deva-NP").unwrap().clone();
        let pack_saying = |text: &str| {
            let mut patched = nepali.clone();
            patched.namespaces = [(String::from("sdk.reason"), namespace(&[("appName", text)]))]
                .into_iter()
                .collect();
            pack::build(&patched, "sdk.reason").unwrap()
        };
        let said = |intl: &Intl| intl.render("sdk.reason.appName", &params([])).text;
        let built = said(&intl);

        let first = intl.load_pack(&pack_saying("पहिलो")).unwrap();
        assert_eq!(said(&intl), "पहिलो", "a pack stands over the build");
        let second = intl.load_pack(&pack_saying("दोस्रो")).unwrap();
        assert_eq!(
            said(&intl),
            "दोस्रो",
            "the later pack stands over the earlier"
        );

        intl.set_override("ne-Deva-NP", "sdk.reason.appName", "मेरो")
            .unwrap();
        intl.load_pack(&pack_saying("तेस्रो")).unwrap();
        assert_eq!(
            said(&intl),
            "मेरो",
            "an override stands over a pack loaded after it"
        );
        intl.clear_override("ne-Deva-NP", "sdk.reason.appName");
        assert_eq!(said(&intl), "तेस्रो", "and the last pack beneath it returns");
        assert_ne!(built, said(&intl));

        // The report lists what was loaded in the order it was loaded.
        let hashes: Vec<&str> = intl.loaded().iter().map(|l| l.sha256.as_str()).collect();
        assert_eq!(hashes.len(), 3);
        assert_eq!(
            &hashes[..2],
            [first.sha256.as_str(), second.sha256.as_str()]
        );
    }

    #[test]
    fn a_pack_loaded_at_runtime_adds_a_namespace_and_replaces_entries() {
        let mut intl = engine("ne-Deva-NP");
        let nepali = intl.locales.source("ne-Deva-NP").unwrap().clone();
        // A new namespace for a known locale, in a pack with metadata.
        let mut ui = nepali.clone();
        ui.namespaces = [(
            String::from("sdk.ui"),
            namespace(&[("title", "शीर्षक"), ("save", "बचत")]),
        )]
        .into_iter()
        .collect();
        let bytes = pack::build(&ui, "sdk.ui").unwrap();
        let loaded = intl.load_pack(&bytes).unwrap();
        assert_eq!(loaded.locale, "ne-Deva-NP");
        assert_eq!(loaded.namespaces, vec![String::from("sdk.ui")]);
        assert_eq!((loaded.entries, loaded.replaced), (2, 0));
        assert_eq!(loaded.sha256.len(), 64);
        assert_eq!(intl.render("sdk.ui.title", &params([])).text, "शीर्षक");
        // A replacement changes what renders: the parse cache forgot it.
        let first = intl.render("sdk.reason.appName", &params([])).text;
        let mut patched = nepali.clone();
        patched.namespaces = [(
            String::from("sdk.reason"),
            namespace(&[("appName", "नयाँ नाम")]),
        )]
        .into_iter()
        .collect();
        let replaced = intl
            .load_pack(&pack::build(&patched, "sdk.reason").unwrap())
            .unwrap();
        assert_eq!((replaced.entries, replaced.replaced), (1, 1));
        let second = intl.render("sdk.reason.appName", &params([])).text;
        assert_ne!(first, second);
        assert_eq!(second, "नयाँ नाम");
        assert_eq!(intl.loaded().len(), 2);
        // A bundle brings a new locale, selectable, falling back to the base.
        let mut marathi = nepali.clone();
        marathi.tag = String::from("mr-Deva-IN");
        marathi.meta.locale = marathi.tag.clone();
        marathi.meta.fallback = vec![BASE_LOCALE.to_string()];
        marathi.namespaces = [(
            String::from("sdk.reason"),
            namespace(&[("appName", "टेइस्ट्रो")]),
        )]
        .into_iter()
        .collect();
        let bundle = pack::build_bundle(&marathi).unwrap();
        let loaded = intl.load_pack(&bundle).unwrap();
        assert_eq!(loaded.locale, "mr-Deva-IN");
        intl.set_locale("mr-Deva-IN").unwrap();
        assert_eq!(
            intl.render("sdk.reason.appName", &params([])).text,
            "टेइस्ट्रो"
        );
        let fallen = intl.render("sdk.reason.welcome", &params([]));
        assert!(fallen.is_fallback);
        assert_eq!(fallen.resolved_from.as_deref(), Some("en-Latn"));
        // A file that is not a pack is refused before anything changes.
        assert!(intl.load_pack(b"TPK1junk").is_err());
        assert_eq!(intl.loaded().len(), 3);
        let report = intl.report();
        assert_eq!(report.current, "mr-Deva-IN");
        assert_eq!(report.loaded.len(), 3);
        let marathi_row = report
            .locales
            .iter()
            .find(|l| l.tag == "mr-Deva-IN")
            .unwrap();
        assert_eq!(marathi_row.entries, 1);
        let base_keys = intl.locales.source(BASE_LOCALE).unwrap().keys().count();
        assert_eq!(
            marathi_row.coverage.map(|(_, total)| total),
            Some(base_keys)
        );
        assert!(report.markdown().contains("| mr-Deva-IN |"));
    }
}
