//! What a festival is and how it is kept, as facts
//! (`03-design/festival-about.md`, SR-153): for each festival or group
//! described, the acts it is kept with, in a page's order, and the sources
//! they come from. The words are the locales': a festival's `about` form
//! and each act's `observance` record.

use std::sync::LazyLock;

use serde::{Deserialize, Serialize};

/// One festival or group described: the acts it is kept with and the
/// works they come from.
///
/// ```
/// use teistro_panchanga::festival::FestivalFacts;
///
/// let tihar = FestivalFacts::of("TIHAR").ok_or("described")?;
/// assert!(tihar.observance.iter().any(|act| act == "LAMPS"));
/// assert!(!tihar.sources.is_empty());
/// # Ok::<(), &str>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FestivalFacts {
    /// The festival's rule key or its group's key, as `INDRA_JATRA` or
    /// `TIHAR`.
    pub key: String,
    /// The acts it is kept with, in the order a page lists them, each an
    /// `observance` key.
    pub observance: Vec<String>,
    /// The works its facts come from, each cited to its page, verse or
    /// section.
    pub sources: Vec<String>,
}

/// The shipped descriptions, read once.
static FACTS: LazyLock<Vec<FestivalFacts>> = LazyLock::new(|| {
    #[allow(
        clippy::expect_used,
        reason = "embedded data, read by a test on every build"
    )]
    serde_json::from_str(include_str!("../../data/festival-about.json"))
        .expect("the shipped festival descriptions read")
});

impl FestivalFacts {
    /// Every festival and group described, in the data's order.
    ///
    /// ```
    /// use teistro_panchanga::festival::FestivalFacts;
    ///
    /// assert!(FestivalFacts::all().len() >= 40);
    /// ```
    #[must_use]
    pub fn all() -> &'static [FestivalFacts] {
        &FACTS
    }

    /// The description of one festival or group, by key.
    ///
    /// ```
    /// use teistro_panchanga::festival::FestivalFacts;
    ///
    /// assert!(FestivalFacts::of("INDRA_JATRA").is_some());
    /// assert!(FestivalFacts::of("NO_SUCH_DAY").is_none());
    /// ```
    #[must_use]
    pub fn of(key: &str) -> Option<&'static FestivalFacts> {
        FACTS.iter().find(|facts| facts.key == key)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    use std::collections::BTreeSet;

    use super::FestivalFacts;

    /// A key as the catalogue spells a member: capitals, digits and single
    /// underscores.
    fn well_formed(key: &str) -> bool {
        key.bytes().next().is_some_and(|b| b.is_ascii_uppercase())
            && key
                .bytes()
                .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
            && !key.ends_with('_')
            && !key.contains("__")
    }

    #[test]
    fn every_description_is_keyed_once_lists_its_acts_once_and_cites_a_source() {
        let mut keys = BTreeSet::new();
        for facts in FestivalFacts::all() {
            assert!(well_formed(&facts.key), "{}", facts.key);
            assert!(keys.insert(&facts.key), "{} is described twice", facts.key);
            assert!(!facts.observance.is_empty(), "{} lists no act", facts.key);
            let acts: BTreeSet<&String> = facts.observance.iter().collect();
            assert_eq!(
                acts.len(),
                facts.observance.len(),
                "{} repeats an act",
                facts.key
            );
            assert!(
                facts.observance.iter().all(|act| well_formed(act)),
                "{}",
                facts.key
            );
            assert!(
                !facts.sources.is_empty() && facts.sources.iter().all(|s| !s.trim().is_empty()),
                "{} cites no source",
                facts.key
            );
            // A source is shown to readers: the work itself, never a
            // repository path or a code span (#530).
            for source in &facts.sources {
                assert!(
                    !source.contains('`') && !source.contains("crates/") && !source.contains(".md"),
                    "{}: {source}",
                    facts.key
                );
            }
        }
    }

    /// Every described festival is said in Nepali, Hindi and Sanskrit, its
    /// `about` and its acts holding no Latin letter: none of them keeps a
    /// name in Latin (#530).
    #[test]
    fn every_description_is_said_in_devanagari() -> Result<(), Box<dyn std::error::Error>> {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../intl/i18n");
        let english: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(
            root.join("en-Latn/sdk.entity.json"),
        )?)?;
        let described: Vec<&FestivalFacts> = FestivalFacts::all()
            .iter()
            .filter(|facts| {
                english
                    .get("festival")
                    .and_then(|festivals| festivals.get(&facts.key))
                    .and_then(|entry| entry.get("about"))
                    .is_some()
            })
            .collect();
        assert!(
            described.len() >= 42,
            "{} described in English",
            described.len()
        );
        for locale in ["ne-Deva-NP", "hi-Deva-IN", "sa-Deva"] {
            let text = std::fs::read_to_string(root.join(locale).join("sdk.entity.json"))?;
            let entities: serde_json::Value = serde_json::from_str(&text)?;
            let said = |kind: &str, key: &str, form: &str| {
                entities
                    .get(kind)
                    .and_then(|kind| kind.get(key))
                    .and_then(|entry| entry.get(form))
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned)
            };
            for facts in described.iter().copied() {
                let about = said("festival", &facts.key, "about");
                assert!(
                    about
                        .as_ref()
                        .is_some_and(|about| !about.chars().any(|c| c.is_ascii_alphabetic())),
                    "{locale} {}: {about:?}",
                    facts.key
                );
                for act in &facts.observance {
                    let name = said("observance", act, "name");
                    assert!(
                        name.as_ref()
                            .is_some_and(|name| !name.chars().any(|c| c.is_ascii_alphabetic())),
                        "{locale} {act}: {name:?}"
                    );
                }
            }
        }
        Ok(())
    }
}
