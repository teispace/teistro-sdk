//! Consumer profiles (SR-109, `03-design/settings-and-profiles.md` §3.2):
//! a consumer's own profile as a document, laid over a shipped profile or
//! another consumer profile, with a citation per knob and the knobs it
//! locks against every later patch.
//!
//! A document is canonical JSON, validated and hashed as [`Settings`]
//! is. Its id never enters the settings hash, which holds the resolved
//! values alone; an answer under it carries the document's id, version
//! and hash beside the settings hash ([`ProfileDocument`]).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::explain::{Cites, KnobSource, knobs_named};
use super::{
    Layer, PROFILE_ALIASES, Profile, ProfileId, Resolved, SHIPPED_PROFILES, Settings, SettingsPatch,
};
use crate::catalogue::Mark;
use crate::envelope::Hash;
use crate::error::Error;

/// The document's schema version, its `schema`.
pub const CONSUMER_PROFILE_SCHEMA: u16 = 1;

/// How many consumer profiles one may stand on, itself included: a
/// consumer's own, a school's under it and a house style under that.
pub const MOST_CONSUMER_LEVELS: usize = 3;

/// The convention every answer under a consumer profile carries in its
/// provenance: `<id>@<version> sha256:<hash>`, the document it was
/// resolved from.
pub const PROFILE_DOCUMENT_CONVENTION: &str = "profile.document";

/// The longest id a consumer profile may have.
const MOST_ID_BYTES: usize = 64;

/// A consumer's profile, as its document writes it.
///
/// ```
/// use teistro_core::settings::ConsumerProfile;
///
/// let mine = ConsumerProfile::from_json(r#"{
///     "schema": 1, "id": "my-almanac", "version": 3, "extends": "nepali-drik", "mark": "TRADITIONAL",
///     "patch": {"frame": {"node": "TRUE"}},
///     "citations": {"frame.node": {"text": "our editors", "reference": "style guide §2"}},
///     "locks": ["frame"]
/// }"#)?;
/// // Canonical: one text for one document, which reads back to itself.
/// assert_eq!(ConsumerProfile::from_json(&mine.canonical_json())?, mine);
/// assert_eq!(mine.hash(), ConsumerProfile::from_json(&mine.canonical_json())?.hash());
/// # Ok::<(), teistro_core::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConsumerProfile {
    /// The document's schema, [`CONSUMER_PROFILE_SCHEMA`].
    pub schema: u16,
    /// Its id: lower-case letters, digits, `.` and `-`, a letter or digit
    /// first, at most 64 bytes, and no shipped profile's id or alias.
    pub id: ProfileId,
    /// Its version, which the consumer bumps when a value changes.
    pub version: u32,
    /// The profile it is laid over: a shipped one, by id or alias, or
    /// another consumer profile.
    pub extends: ProfileId,
    /// What it sets over what it extends.
    #[serde(default)]
    pub patch: SettingsPatch,
    /// Why each value, by knob (`frame.ayanamsha`); a knob it sets and
    /// does not cite is its own choice, as a patch's is.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub citations: BTreeMap<String, KnobSource>,
    /// Its confidence.
    pub mark: Mark,
    /// The groups (`frame`) or knobs (`day.sunrise`) no later layer may
    /// change: a profile extending it, the context's patch or a
    /// request's.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub locks: Vec<String>,
}

impl ConsumerProfile {
    /// The document read from its JSON.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` at the field (`profile.patch.frame.nod`) for text
    /// that is not a consumer profile.
    pub fn from_json(json: &str) -> Result<ConsumerProfile, Error> {
        crate::strict::deserialize_str(json, "profile")
    }

    /// The canonical document: keys in code-point order, no whitespace
    /// ([`crate::envelope::canonical_json`]).
    #[must_use]
    pub fn canonical_json(&self) -> String {
        crate::envelope::canonical_json(self)
    }

    /// The SHA-256 of [`ConsumerProfile::canonical_json`].
    #[must_use]
    pub fn hash(&self) -> Hash {
        Hash::of(self.canonical_json().as_bytes())
    }

    /// What an answer under it carries.
    #[must_use]
    pub fn document(&self) -> ProfileDocument {
        ProfileDocument {
            id: self.id.clone(),
            version: self.version,
            hash: self.hash(),
        }
    }

    /// The document's own refusals, field by field under `at`
    /// (`profiles[2]`): its schema, its id, its citations' and its
    /// locks' knobs. What it extends is checked against the others.
    fn checked(&self, at: &str) -> Result<(), Error> {
        if self.schema != CONSUMER_PROFILE_SCHEMA {
            return Err(Error::invalid_arg(format!(
                "a consumer profile of schema {} is not read; this library reads schema {CONSUMER_PROFILE_SCHEMA}",
                self.schema
            ))
            .with_field(format!("{at}.schema")));
        }
        checked_id(self.id.as_str()).map_err(|e| e.with_field(format!("{at}.id")))?;
        for knob in self.citations.keys() {
            let named = knobs_named("citations", core::slice::from_ref(knob)).ok();
            if !named
                .is_some_and(|knobs| matches!(knobs.as_slice(), [only] if only.path() == *knob))
            {
                return Err(Error::invalid_arg(format!(
                    "`{knob}` is not a knob: a citation is for one knob, `frame.ayanamsha`"
                ))
                .with_field(format!("{at}.citations.{knob}")));
            }
        }
        knobs_named("locks", &self.locks).map_err(|e| e.under(at))?;
        Ok(())
    }
}

impl Cites for ConsumerProfile {
    fn profile_id(&self) -> &ProfileId {
        &self.id
    }

    fn citation(&self, group: &str, knob: &str) -> Option<KnobSource> {
        self.citations
            .iter()
            .find(|(path, _)| {
                path.split_once('.')
                    .is_some_and(|(g, k)| g == group && k == knob)
            })
            .map(|(_, source)| source.clone())
    }
}

/// A consumer profile's id, version and hash: what every answer
/// computed under it carries, so a stored answer says which document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ProfileDocument {
    /// The document's id.
    pub id: ProfileId,
    /// Its version.
    pub version: u32,
    /// The SHA-256 of its canonical JSON.
    pub hash: Hash,
}

/// What checking one consumer profile answers: the document as it will
/// be stamped, its canonical text, and the settings it resolves to.
///
/// ```
/// use teistro_core::settings::ConsumerProfiles;
///
/// let checked = ConsumerProfiles::default().check(
///     r#"{"schema": 1, "id": "house", "version": 2, "extends": "nepali-drik", "mark": "VERIFIED"}"#,
/// )?;
/// assert_eq!((checked.id.as_str(), checked.version), ("house", 2));
/// assert!(checked.canonical.starts_with('{'));
/// # Ok::<(), teistro_core::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct ProfileChecked {
    /// The document's id.
    pub id: ProfileId,
    /// Its version.
    pub version: u32,
    /// The SHA-256 of its canonical JSON, what an answer under it is
    /// stamped with.
    pub hash: Hash,
    /// Its canonical JSON.
    pub canonical: String,
    /// The hash of the settings it resolves to, with no patch.
    pub settings_hash: Hash,
    /// The coherence rules' warnings on those settings.
    pub warnings: Vec<String>,
}

/// The knobs a resolved value's consumer profiles lock, each with the
/// profile that locked it first.
///
/// ```
/// use teistro_core::settings::{ConsumerProfiles, SettingsPatch};
///
/// let ours = ConsumerProfiles::from_json(r#"[{"schema": 1, "id": "ours", "version": 1,
///     "extends": "nepali-drik", "mark": "VERIFIED", "locks": ["frame.ayanamsha"]}]"#)?;
/// let resolved = ours.resolve("ours", &SettingsPatch::default())?;
/// assert_eq!(resolved.locks.locked_by("frame", "ayanamsha").map(|id| id.as_str()), Some("ours"));
/// // A patch that moves it is refused, naming the knob.
/// let moved = SettingsPatch::from_json(r#"{"frame": {"ayanamsha": {"kind": "CATALOGUED", "id": "RAMAN"}}}"#)?;
/// assert_eq!(resolved.derived(&moved).unwrap_err().field(), Some("settings.frame.ayanamsha"));
/// # Ok::<(), teistro_core::Error>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Locks {
    by: BTreeMap<(&'static str, &'static str), ProfileId>,
}

impl Locks {
    /// Whether nothing is locked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by.is_empty()
    }

    /// The profile that locked `group.knob`, if one did.
    #[must_use]
    pub fn locked_by(&self, group: &str, knob: &str) -> Option<&ProfileId> {
        self.by
            .iter()
            .find(|((g, k), _)| *g == group && *k == knob)
            .map(|(_, by)| by)
    }

    /// Every locked knob, `group.knob`, in document order.
    #[must_use]
    pub fn paths(&self) -> Vec<String> {
        Settings::knobs()
            .into_iter()
            .filter(|knob| self.by.contains_key(&(knob.group, knob.name)))
            .map(|knob| knob.path())
            .collect()
    }

    /// `profile`'s locks added; a knob already locked keeps its first
    /// locker.
    fn add(&mut self, profile: &ConsumerProfile) -> Result<(), Error> {
        for knob in knobs_named("locks", &profile.locks)? {
            self.by
                .entry((knob.group, knob.name))
                .or_insert_with(|| profile.id.clone());
        }
        Ok(())
    }

    /// `patch` laid over `before`, refused at the first locked knob it
    /// moves (`frame.ayanamsha`, the caller puts it under its root). A
    /// patch that writes a locked knob's own value moves nothing and is
    /// laid: a client that writes every knob is not refused.
    pub(crate) fn hold(&self, before: &Settings, patch: &SettingsPatch) -> Result<(), Error> {
        if self.by.is_empty() {
            return Ok(());
        }
        self.kept(
            before,
            &before.clone().patched_noting(patch, &mut |_, _| {}),
        )
    }

    /// Whether `after` keeps every locked knob's value in `before`,
    /// refused at the first it moves (`frame.ayanamsha`): what a whole
    /// settings document handed back to a context is held to, as a
    /// patch is.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` at the first locked knob whose value differs.
    pub fn kept(&self, before: &Settings, after: &Settings) -> Result<(), Error> {
        if self.by.is_empty() {
            return Ok(());
        }
        let (was, is) = (
            serde_json::to_value(before).map_err(|why| written(&why))?,
            serde_json::to_value(after).map_err(|why| written(&why))?,
        );
        for ((group, knob), by) in &self.by {
            let at = |document: &serde_json::Value| {
                document.get(*group).and_then(|g| g.get(*knob)).cloned()
            };
            if at(&was) != at(&is) {
                return Err(moved_lock(group, knob, by));
            }
        }
        Ok(())
    }
}

#[cold]
#[inline(never)]
fn written(why: &serde_json::Error) -> Error {
    Error::internal(format!("serde cannot write the settings: {why}"))
}

#[cold]
#[inline(never)]
fn moved_lock(group: &str, knob: &str, by: &ProfileId) -> Error {
    Error::invalid_arg(format!(
        "`{group}.{knob}` is locked by the consumer profile `{by}`, so no later layer may change it"
    ))
    .with_field(format!("{group}.{knob}"))
    .with_hint(format!(
        "leave `{group}.{knob}` out of the patch, or extend a profile that does not lock it"
    ))
}

/// A consumer profile's id refused: the syntax, or a shipped id or alias.
fn checked_id(id: &str) -> Result<(), Error> {
    let mut chars = id.chars();
    let lead = chars
        .next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit());
    let rest = chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-');
    if !(lead && rest) || id.len() > MOST_ID_BYTES {
        return Err(Error::invalid_arg(format!(
            "`{id}` is not a consumer profile id: lower-case letters, digits, `.` and `-`, a letter or digit first, at most {MOST_ID_BYTES} bytes"
        )));
    }
    if SHIPPED_PROFILES.contains(&id) || PROFILE_ALIASES.iter().any(|(alias, _)| *alias == id) {
        return Err(Error::invalid_arg(format!(
            "`{id}` is a shipped profile's id or alias; a consumer profile extends it under its own id"
        )));
    }
    Ok(())
}

/// The consumer profiles a context knows, checked together: every id
/// its own, every chain ending on a shipped profile within
/// [`MOST_CONSUMER_LEVELS`], every value coherent and no lock broken.
///
/// ```
/// use teistro_core::settings::{ConsumerProfiles, Layer, SettingsPatch};
///
/// let ours = ConsumerProfiles::from_json(r#"[
///     {"schema": 1, "id": "house", "version": 1, "extends": "nepali-drik", "mark": "VERIFIED",
///      "patch": {"frame": {"node": "TRUE"}}},
///     {"schema": 1, "id": "house.daily", "version": 2, "extends": "house", "mark": "VERIFIED"}
/// ]"#)?;
/// let resolved = ours.resolve("house.daily", &SettingsPatch::default())?;
/// let node = resolved.origins.of("frame", "node");
/// assert_eq!((node.layer, node.profile.unwrap().as_str()), (Layer::Consumer, "house"));
/// assert_eq!(resolved.document.unwrap().version, 2);
/// // A shipped profile resolves as it always does.
/// assert!(ours.resolve("nepali-drik", &SettingsPatch::default())?.document.is_none());
/// # Ok::<(), teistro_core::Error>(())
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConsumerProfiles {
    by_id: BTreeMap<ProfileId, ConsumerProfile>,
}

impl ConsumerProfiles {
    /// The profiles, checked.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` under `profiles[i]`: a document's own refusal
    /// ([`ConsumerProfile`]), an id given twice, an unknown base, a cycle,
    /// a chain deeper than [`MOST_CONSUMER_LEVELS`], a value the coherence
    /// rules refuse, or a patch moving a knob a profile under it locks.
    pub fn new(profiles: Vec<ConsumerProfile>) -> Result<ConsumerProfiles, Error> {
        let mut by_id = BTreeMap::new();
        let mut order = Vec::with_capacity(profiles.len());
        for (i, profile) in profiles.into_iter().enumerate() {
            let at = format!("profiles[{i}]");
            profile.checked(&at)?;
            if by_id.contains_key(&profile.id) {
                return Err(Error::invalid_arg(format!(
                    "the consumer profile `{}` is given twice",
                    profile.id
                ))
                .with_field(format!("{at}.id")));
            }
            order.push(profile.id.clone());
            by_id.insert(profile.id.clone(), profile);
        }
        let profiles = ConsumerProfiles { by_id };
        for (i, id) in order.iter().enumerate() {
            profiles
                .laid(id.as_str(), &SettingsPatch::default())
                .map_err(|e| e.under(&format!("profiles[{i}]")))?;
        }
        Ok(profiles)
    }

    /// **One document checked** over these profiles, which it may
    /// extend: read and held to the rules a context's profiles are. A
    /// document with the id of one of these replaces it, so a new version
    /// is checked against the rest.
    ///
    /// ```
    /// use teistro_core::settings::ConsumerProfiles;
    ///
    /// let ours = ConsumerProfiles::from_json(
    ///     r#"[{"schema": 1, "id": "house", "version": 1, "extends": "nepali-drik", "mark": "VERIFIED", "locks": ["frame"]}]"#,
    /// )?;
    /// let daily = r#"{"schema": 1, "id": "house.daily", "version": 2, "extends": "house", "mark": "VERIFIED"}"#;
    /// assert_eq!(ours.check(daily)?.version, 2);
    /// // One that moves a lock under it is refused by its own field.
    /// let moved = r#"{"schema": 1, "id": "house.daily", "version": 3, "extends": "house", "mark": "VERIFIED",
    ///     "patch": {"frame": {"node": "TRUE"}}}"#;
    /// assert_eq!(ours.check(moved).unwrap_err().field(), Some("profile.patch.frame.node"));
    /// # Ok::<(), teistro_core::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` under `profile`: the document's own refusals, a
    /// base none of these is, a cycle, a chain too deep, a value the
    /// coherence rules refuse or a lock moved.
    pub fn check(&self, json: &str) -> Result<ProfileChecked, Error> {
        let profile = ConsumerProfile::from_json(json)?;
        let mut all: Vec<ConsumerProfile> = self
            .iter()
            .filter(|other| other.id != profile.id)
            .cloned()
            .collect();
        // The document last, and named as itself.
        let at = format!("profiles[{}]", all.len());
        all.push(profile.clone());
        let profiles = ConsumerProfiles::new(all).map_err(|e| {
            let renamed = e
                .field()
                .and_then(|field| field.strip_prefix(at.as_str()))
                .map(|rest| format!("profile{rest}"));
            match renamed {
                Some(field) => e.with_field(field),
                None => e,
            }
        })?;
        let resolved = profiles
            .laid(profile.id.as_str(), &SettingsPatch::default())
            .map_err(|e| e.under("profile"))?;
        Ok(ProfileChecked {
            id: profile.id.clone(),
            version: profile.version,
            hash: profile.hash(),
            canonical: profile.canonical_json(),
            settings_hash: resolved.settings.hash(),
            warnings: resolved
                .warnings
                .iter()
                .map(|w| w.message.clone())
                .collect(),
        })
    }

    /// The profiles read from a JSON array of documents.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` at the field (`profiles[0].patch.frame.nod`), and
    /// as [`ConsumerProfiles::new`].
    pub fn from_json(json: &str) -> Result<ConsumerProfiles, Error> {
        ConsumerProfiles::new(crate::strict::deserialize_str(json, "profiles")?)
    }

    /// The consumer profile with this id.
    #[must_use]
    pub fn get(&self, id: &str) -> Option<&ConsumerProfile> {
        self.by_id.get(&ProfileId::new(id))
    }

    /// Every profile, by id.
    pub fn iter(&self) -> impl Iterator<Item = &ConsumerProfile> {
        self.by_id.values()
    }

    /// Whether there are none.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_id.is_empty()
    }

    /// Resolves `id`, a consumer profile or a shipped one, with the
    /// context's patch: root, the shipped base, each consumer profile
    /// from the outermost in, then the patch; validated once.
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` naming `profile` for an id no profile has; under
    /// `settings` for a patch moving a locked knob or a value the
    /// coherence rules refuse.
    pub fn resolve(&self, id: &str, patch: &SettingsPatch) -> Result<Resolved, Error> {
        if self.get(id).is_none() {
            return Profile::named(id)?
                .resolve(patch)
                .map_err(|diagnostics| Error::from(diagnostics).under("settings"));
        }
        self.laid(id, patch)
    }

    /// The chain under `id`, outermost first: each consumer profile from
    /// the one on the shipped base to `id`, and that base.
    fn chain(&self, id: &str) -> Result<(Profile, Vec<&ConsumerProfile>), Error> {
        let mut chain: Vec<&ConsumerProfile> = Vec::new();
        let mut next = id;
        while let Some(profile) = self.get(next) {
            if chain.iter().any(|seen| seen.id == profile.id) {
                return Err(Error::invalid_arg(format!(
                    "the consumer profile `{id}` extends itself through `{}`",
                    profile.id
                ))
                .with_field("extends"));
            }
            chain.push(profile);
            if chain.len() > MOST_CONSUMER_LEVELS {
                return Err(Error::invalid_arg(format!(
                    "`{id}` stands on more than {MOST_CONSUMER_LEVELS} consumer profiles"
                ))
                .with_field("extends"));
            }
            next = profile.extends.as_str();
        }
        let base = Profile::shipped(next).ok_or_else(|| {
            Error::invalid_arg(format!(
                "`{next}` is neither a shipped profile nor a consumer profile given with it"
            ))
            .with_field("extends")
        })?;
        chain.reverse();
        Ok((base, chain))
    }

    /// [`ConsumerProfiles::resolve`] for a consumer profile's id.
    fn laid(&self, id: &str, patch: &SettingsPatch) -> Result<Resolved, Error> {
        let (base, chain) = self.chain(id)?;
        let (mut settings, mut origins) = base.settings_noted();
        let mut locks = Locks::default();
        for profile in &chain {
            locks
                .hold(&settings, &profile.patch)
                .map_err(|e| e.under("patch"))?;
            settings = settings.laid(
                &profile.patch,
                &mut origins,
                Layer::Consumer,
                Some(*profile as &dyn Cites),
            );
            locks.add(profile)?;
        }
        locks
            .hold(&settings, patch)
            .map_err(|e| e.under("settings"))?;
        let named = chain
            .last()
            .map_or_else(|| ProfileId::new(id), |p| p.id.clone());
        let mut resolved = settings
            .laid(patch, &mut origins, Layer::Context, None)
            .validated_with(named, origins)
            .map_err(|diagnostics| Error::from(diagnostics).under("settings"))?;
        resolved.locks = locks;
        resolved.document = chain.last().map(|profile| profile.document());
        Ok(resolved)
    }
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(
        clippy::panic,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::indexing_slicing,
        reason = "tests fail by panicking"
    )]

    use super::*;

    /// A document over `extends` with `rest` (`"patch": {...}`) added.
    fn doc(id: &str, extends: &str, rest: &str) -> String {
        let rest = if rest.is_empty() {
            String::new()
        } else {
            format!(", {rest}")
        };
        format!(
            r#"{{"schema": 1, "id": "{id}", "version": 1, "extends": "{extends}", "mark": "VERIFIED"{rest}}}"#
        )
    }

    fn profiles(docs: &[String]) -> Result<ConsumerProfiles, Error> {
        ConsumerProfiles::from_json(&format!("[{}]", docs.join(",")))
    }

    fn refused(docs: &[String]) -> Error {
        profiles(docs).expect_err("refused")
    }

    fn patch(json: &str) -> SettingsPatch {
        SettingsPatch::from_json(json).unwrap()
    }

    const TRUE_NODE: &str = r#""patch": {"frame": {"node": "TRUE"}}"#;

    #[test]
    fn a_document_reads_back_from_its_canonical_text() {
        let one = ConsumerProfile::from_json(&doc(
            "mine",
            "nepali-drik",
            r#""patch": {"frame": {"node": "TRUE"}}, "locks": ["frame"],
               "citations": {"frame.node": {"text": "our editors", "reference": "style guide §2"}}"#,
        ))
        .unwrap();
        let again = ConsumerProfile::from_json(&one.canonical_json()).unwrap();
        assert_eq!(again, one);
        assert_eq!(again.hash(), one.hash());
        assert_eq!(one.document().hash, one.hash());
        // A changed value is a different document.
        let mut other = one.clone();
        other.version = 2;
        assert_ne!(other.hash(), one.hash());
    }

    #[test]
    fn an_unknown_field_is_refused_where_it_is() {
        let error =
            ConsumerProfile::from_json(&doc("mine", "nepali-drik", r#""lock": []"#)).unwrap_err();
        assert_eq!(error.field(), Some("profile.lock"));
    }

    #[test]
    fn three_levels_stand_and_a_fourth_is_refused() {
        let three = [
            doc("a", "nepali-drik", TRUE_NODE),
            doc("b", "a", ""),
            doc("c", "b", ""),
        ];
        let ours = profiles(&three).unwrap();
        let resolved = ours.resolve("c", &SettingsPatch::default()).unwrap();
        let node = resolved.origins.of("frame", "node");
        assert_eq!(node.layer, Layer::Consumer);
        assert_eq!(node.profile.unwrap().as_str(), "a");
        assert_eq!(resolved.document.unwrap().id.as_str(), "c");

        let mut four = three.to_vec();
        four.push(doc("d", "c", ""));
        let error = refused(&four);
        assert_eq!(error.field(), Some("profiles[3].extends"));
        assert!(error.to_string().contains("more than 3"), "{error}");
    }

    #[test]
    fn a_cycle_an_unknown_base_and_a_twice_given_id_are_refused() {
        let cycle = refused(&[doc("a", "b", ""), doc("b", "a", "")]);
        assert_eq!(cycle.field(), Some("profiles[0].extends"));
        assert!(cycle.to_string().contains("extends itself"), "{cycle}");

        let unknown = refused(&[doc("a", "nowhere", "")]);
        assert_eq!(unknown.field(), Some("profiles[0].extends"));

        let twice = refused(&[doc("a", "nepali-drik", ""), doc("a", "nepali-drik", "")]);
        assert_eq!(twice.field(), Some("profiles[1].id"));
    }

    #[test]
    fn an_id_is_its_own_and_well_formed() {
        for bad in [
            "nepali-drik",
            "Mine",
            "-mine",
            "",
            &"a".repeat(MOST_ID_BYTES + 1),
        ] {
            let error = refused(&[doc(bad, "nepali-drik", "")]);
            assert_eq!(error.field(), Some("profiles[0].id"), "{bad}");
        }
        assert!(profiles(&[doc(&"a".repeat(MOST_ID_BYTES), "nepali-drik", "")]).is_ok());
    }

    #[test]
    fn a_schema_a_citation_and_a_lock_name_what_is_there() {
        let schema = ConsumerProfiles::from_json(&format!(
            "[{}]",
            doc("a", "nepali-drik", "").replace(r#""schema": 1"#, r#""schema": 2"#)
        ))
        .unwrap_err();
        assert_eq!(schema.field(), Some("profiles[0].schema"));

        let citation = refused(&[doc(
            "a",
            "nepali-drik",
            r#""citations": {"frame": {"text": "x", "reference": "y"}}"#,
        )]);
        assert_eq!(citation.field(), Some("profiles[0].citations.frame"));

        let lock = refused(&[doc("a", "nepali-drik", r#""locks": ["frame.nod"]"#)]);
        assert!(
            lock.field()
                .is_some_and(|f| f.starts_with("profiles[0].locks")),
            "{lock:?}"
        );
    }

    #[test]
    fn a_lock_binds_every_later_layer() {
        let ours = profiles(&[
            doc(
                "a",
                "nepali-drik",
                r#""patch": {"frame": {"node": "TRUE"}}, "locks": ["frame"]"#,
            ),
            doc("b", "a", ""),
        ])
        .unwrap();
        let moved = patch(r#"{"frame": {"node": "MEAN"}}"#);

        // A profile over it.
        let child = refused(&[
            doc(
                "a",
                "nepali-drik",
                r#""patch": {"frame": {"node": "TRUE"}}, "locks": ["frame"]"#,
            ),
            doc("b", "a", r#""patch": {"frame": {"node": "MEAN"}}"#),
        ]);
        assert_eq!(child.field(), Some("profiles[1].patch.frame.node"));

        // The context's patch.
        let context = ours.resolve("b", &moved).unwrap_err();
        assert_eq!(context.field(), Some("settings.frame.node"));

        // A request's.
        let resolved = ours.resolve("b", &SettingsPatch::default()).unwrap();
        assert_eq!(
            resolved.locks.locked_by("frame", "node").unwrap().as_str(),
            "a"
        );
        assert!(resolved.locks.paths().contains(&"frame.node".to_owned()));
        let request = resolved.derived(&moved).unwrap_err();
        assert_eq!(request.field(), Some("settings.frame.node"));

        // An unlocked group moves.
        assert!(
            resolved
                .derived(&patch(r#"{"time": {"delta_t": "ESPENAK_MEEUS_2006"}}"#))
                .is_ok()
        );
    }

    #[test]
    fn a_patch_writing_a_locked_knobs_own_value_is_laid() {
        let ours = profiles(&[
            doc(
                "a",
                "nepali-drik",
                r#""patch": {"frame": {"node": "TRUE"}}, "locks": ["frame.node"]"#,
            ),
            doc("b", "a", TRUE_NODE),
        ])
        .unwrap();
        let same = patch(r#"{"frame": {"node": "TRUE"}}"#);
        let resolved = ours.resolve("b", &same).unwrap();
        assert!(resolved.derived(&same).is_ok());
    }

    #[test]
    fn an_answer_names_the_document_and_its_hash_names_the_values() {
        use crate::envelope::{Hash, Version};

        let ours = profiles(&[doc("a", "nepali-drik", TRUE_NODE)]).unwrap();
        let resolved = ours.resolve("a", &SettingsPatch::default()).unwrap();
        let document = ours.get("a").unwrap().document();
        let stamp = resolved.provenance(Version::new(1, 0, 0), Hash::of(b"input"));
        let named: Vec<_> = stamp
            .applied_conventions
            .iter()
            .filter(|c| c.knob == PROFILE_DOCUMENT_CONVENTION)
            .collect();
        assert_eq!(named.len(), 1);
        assert_eq!(named[0].value, format!("a@1 sha256:{}", document.hash));
        // The same values through a patch hash the same: the id and the
        // version are not values.
        let patched = Profile::named("nepali-drik")
            .unwrap()
            .resolve(&patch(r#"{"frame": {"node": "TRUE"}}"#))
            .unwrap();
        assert_eq!(stamp.settings_hash, patched.settings.hash());
        assert!(
            patched
                .provenance(Version::new(1, 0, 0), Hash::of(b"input"))
                .applied_conventions
                .iter()
                .all(|c| c.knob != PROFILE_DOCUMENT_CONVENTION)
        );
    }

    #[test]
    fn a_whole_document_is_held_to_the_locks() {
        let ours = profiles(&[doc(
            "a",
            "nepali-drik",
            r#""patch": {"frame": {"node": "TRUE"}}, "locks": ["frame.node"]"#,
        )])
        .unwrap();
        let resolved = ours.resolve("a", &SettingsPatch::default()).unwrap();
        let mut moved = resolved.settings.clone();
        moved.frame.node = super::super::Node::Mean;
        let refused = resolved.locks.kept(&resolved.settings, &moved).unwrap_err();
        assert_eq!(refused.field(), Some("frame.node"));
        assert!(
            resolved
                .locks
                .kept(&resolved.settings, &resolved.settings)
                .is_ok()
        );
    }

    #[test]
    fn a_document_is_checked_against_the_profiles_it_would_join() {
        let ours = profiles(&[doc("a", "nepali-drik", TRUE_NODE)]).unwrap();
        // A new document over one of ours: its id, version, hashes and
        // the warnings its settings raise.
        let checked = ours.check(&doc("b", "a", "")).unwrap();
        let laid = profiles(&[doc("a", "nepali-drik", TRUE_NODE), doc("b", "a", "")])
            .unwrap()
            .resolve("b", &SettingsPatch::default())
            .unwrap();
        assert_eq!((checked.id.as_str(), checked.version), ("b", 1));
        assert_eq!(checked.settings_hash, laid.settings.hash());
        assert_eq!(
            checked.hash,
            ConsumerProfile::from_json(&doc("b", "a", ""))
                .unwrap()
                .hash()
        );
        assert_eq!(
            checked.warnings,
            laid.warnings
                .iter()
                .map(|w| w.message.clone())
                .collect::<Vec<_>>()
        );
        // A document with an id already held replaces it, not joins it.
        let again = ours.check(&doc("a", "nepali-drik", "")).unwrap();
        assert_ne!(again.hash, ours.get("a").unwrap().hash());
        // A refusal is named under the document, not its place in a list.
        let unknown = ours.check(&doc("b", "nowhere", "")).unwrap_err();
        assert!(
            unknown.field().is_some_and(|f| f.starts_with("profile")),
            "{unknown:?}"
        );
        assert!(
            !unknown.field().is_some_and(|f| f.starts_with("profiles[")),
            "{unknown:?}"
        );
    }

    #[test]
    fn a_citation_is_found_by_its_group_and_knob() {
        let ours = profiles(&[doc(
            "a",
            "nepali-drik",
            r#""citations": {"frame.ayanamsha": {"text": "the committee's", "reference": "p. 1"}}"#,
        )])
        .unwrap();
        let profile = ours.get("a").unwrap();
        let cited = profile.citation("frame", "ayanamsha").unwrap();
        assert_eq!(
            (&*cited.text, &*cited.reference),
            ("the committee's", "p. 1")
        );
        assert!(profile.citation("frame", "node").is_none());
        assert!(profile.citation("time", "ayanamsha").is_none());
        assert_eq!(profile.profile_id().as_str(), "a");
    }

    #[test]
    fn no_lock_keeps_anything() {
        let ours = profiles(&[doc("a", "nepali-drik", TRUE_NODE)]).unwrap();
        let resolved = ours.resolve("a", &SettingsPatch::default()).unwrap();
        let mut moved = resolved.settings.clone();
        moved.frame.node = super::super::Node::Mean;
        assert!(resolved.locks.kept(&resolved.settings, &moved).is_ok());
    }

    #[test]
    fn a_shipped_id_resolves_as_it_always_has() {
        let ours = profiles(&[doc("a", "nepali-drik", TRUE_NODE)]).unwrap();
        let here = ours
            .resolve("nepali-drik", &SettingsPatch::default())
            .unwrap();
        let alone = Profile::named("nepali-drik")
            .unwrap()
            .resolve(&SettingsPatch::default())
            .unwrap();
        assert_eq!(here.settings, alone.settings);
        assert!(here.document.is_none() && here.locks.is_empty());
        assert!(ours.resolve("nowhere", &SettingsPatch::default()).is_err());
    }
}
