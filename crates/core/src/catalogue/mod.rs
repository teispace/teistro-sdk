//! The catalogue: one enum per kind with stable ids, cited attributes and
//! confidence marks, generated from `catalogue/*.yaml` by
//! `cargo xtask gen catalogue` and held to its sources by
//! `cargo xtask check-catalogue`. The hand-written part is the vocabulary
//! the generated code shares: the trait every kind implements, marks,
//! sources, and the error for a key nobody has.
//!
//! ```
//! use teistro_core::catalogue::{Catalogued, Nakshatra};
//!
//! let rohini: Nakshatra = "ROHINI".parse().expect("catalogued");
//! assert_eq!(rohini.id(), 3);
//! assert_eq!(rohini.full_key(), "nakshatra.ROHINI");
//! assert_eq!(rohini.attributes().vimshottari_lord.key(), "MOON");
//! assert_eq!(Nakshatra::ALL.len(), 27);
//! ```

use core::fmt;

use crate::key::KeyId;

#[rustfmt::skip]
mod generated;

pub use generated::*;

mod spelling;
mod zodiac;
pub use spelling::write_in_full;

/// The catalogue's schema version (`teistro-catalogue/1` in
/// `catalogue/catalogue.json`), stamped as `catalogue_version` in every
/// result's provenance; a kind's own version lives in its source file.
///
/// ```
/// use teistro_core::catalogue::SCHEMA_VERSION;
///
/// assert_eq!(format!("teistro-catalogue/{SCHEMA_VERSION}"), "teistro-catalogue/1");
/// ```
pub const SCHEMA_VERSION: u32 = 1;

/// How well a catalogue row is sourced (ADR-0018).
///
/// ```
/// use teistro_core::catalogue::{Mark, Rashi};
///
/// assert_eq!(Rashi::Leo.mark(), Mark::Verified);
/// assert_eq!(Mark::Traditional.to_string(), "traditional");
/// // Ordered best first.
/// assert!(Mark::Verified < Mark::Shape);
/// // A consumer profile's document writes it in capitals (SR-109).
/// assert_eq!(serde_json::to_value(Mark::Traditional).unwrap(), "TRADITIONAL");
/// ```
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Mark {
    /// Verified against a text or the baseline engine's validated data.
    Verified,
    /// Traditional: in use, awaiting a citation.
    Traditional,
    /// Shape only: the identifier exists, the content does not.
    Shape,
}

impl Mark {
    /// The one-letter form used in the sources: V, T or S.
    ///
    /// ```
    /// use teistro_core::catalogue::Mark;
    ///
    /// assert_eq!([Mark::Verified, Mark::Traditional, Mark::Shape].map(Mark::letter), ['V', 'T', 'S']);
    /// ```
    #[must_use]
    pub const fn letter(self) -> char {
        match self {
            Mark::Verified => 'V',
            Mark::Traditional => 'T',
            Mark::Shape => 'S',
        }
    }
}

impl fmt::Display for Mark {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Mark::Verified => "verified",
            Mark::Traditional => "traditional",
            Mark::Shape => "shape",
        })
    }
}

/// A citation: a text and the place in it.
///
/// ```
/// use teistro_core::catalogue::Rashi;
///
/// let cited = Rashi::Leo.sources();
/// assert!(!cited.is_empty());
/// // Displayed as the text, then where in it.
/// assert_eq!(cited[0].to_string(), format!("{} {}", cited[0].text, cited[0].reference));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Source {
    /// The text: `BPHS`, `baseline-engine`, `Muhurta Chintamani`.
    pub text: &'static str,
    /// Where in it: a chapter and verse, a file, a page.
    pub reference: &'static str,
}

impl Source {
    /// A citation.
    ///
    /// ```
    /// use teistro_core::catalogue::Source;
    ///
    /// const VERSE: Source = Source::new("BPHS", "ch. 44 v. 2");
    /// assert_eq!(VERSE.to_string(), "BPHS ch. 44 v. 2");
    /// ```
    #[must_use]
    pub const fn new(text: &'static str, reference: &'static str) -> Source {
        Source { text, reference }
    }
}

impl fmt::Display for Source {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.text, self.reference)
    }
}

/// What every catalogued kind offers, for generic code; the generated
/// enums add typed attributes on top.
///
/// ```
/// use teistro_core::catalogue::{Catalogued, Graha, Kind};
///
/// /// What any catalogued kind can answer, written once.
/// fn describe<T: Catalogued>(member: T) -> String {
///     format!("{} #{} ({})", member.full_key(), member.id(), member.mark())
/// }
///
/// assert_eq!(describe(Graha::Mars), "graha.MARS #2 (verified)");
/// assert_eq!(<Graha as Catalogued>::KIND, Kind::Graha);
/// ```
pub trait Catalogued:
    Copy + Eq + Ord + core::hash::Hash + fmt::Debug + fmt::Display + core::str::FromStr + 'static
{
    /// The kind.
    const KIND: Kind;

    /// Every member, in id order.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(<Graha as Catalogued>::all().first(), Some(&Graha::Sun));
    /// ```
    fn all() -> &'static [Self];

    /// The key inside the kind (`SUN`).
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(<Graha as Catalogued>::key(Graha::Moon), "MOON");
    /// ```
    fn key(self) -> &'static str;

    /// The catalogue id.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(<Graha as Catalogued>::id(Graha::Sun), 0);
    /// ```
    fn id(self) -> u16;

    /// The confidence mark.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha, Mark};
    ///
    /// assert_eq!(<Graha as Catalogued>::mark(Graha::Sun), Mark::Verified);
    /// ```
    fn mark(self) -> Mark;

    /// The member with a key or a former key.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(<Graha as Catalogued>::from_key("JUPITER"), Some(Graha::Jupiter));
    /// ```
    fn from_key(key: &str) -> Option<Self>;

    /// The member with an id.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(<Graha as Catalogued>::from_id(1), Some(Graha::Moon));
    /// ```
    fn from_id(id: u16) -> Option<Self>;

    /// The member's place in the catalogue's order, counted from 1: a
    /// tithi's number (Shukla Pratipada 1, Purnima 15, Amavasya 30), a
    /// nakshatra's (Ashwini 1, Revati 27), a vara's from Sunday (#548).
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Nakshatra, Tithi};
    ///
    /// assert_eq!(Tithi::Purnima.ordinal(), 15);
    /// assert_eq!(Tithi::Amavasya.ordinal(), 30);
    /// assert_eq!(Nakshatra::Revati.ordinal(), 27);
    /// ```
    #[must_use]
    fn ordinal(self) -> u16 {
        Self::all()
            .iter()
            .position(|member| *member == self)
            .and_then(|at| u16::try_from(at + 1).ok())
            .unwrap_or(0)
    }

    /// The member at a place in the catalogue's order, counted from 1:
    /// [`Catalogued::ordinal`]'s inverse, `None` at 0 or past the last.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Tithi};
    ///
    /// assert_eq!(Tithi::from_ordinal(30), Some(Tithi::Amavasya));
    /// assert_eq!(Tithi::from_ordinal(0), None);
    /// assert_eq!(Tithi::from_ordinal(31), None);
    /// ```
    #[must_use]
    fn from_ordinal(ordinal: u16) -> Option<Self> {
        let at = usize::from(ordinal).checked_sub(1)?;
        Self::all().get(at).copied()
    }

    /// The member a request names: by its key or a former key (`SUN`), or
    /// by its own **full** key (`graha.SUN`), which is how every binding
    /// reads a member back — so a caller can hand back what it was given.
    ///
    /// The prefix must be this kind's: `yoga.SIDDHI` is not a
    /// `muhurta_yoga`, whatever the key after it.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(Graha::from_either_key("SUN"), Ok(Graha::Sun));
    /// assert_eq!(Graha::from_either_key("graha.SUN"), Ok(Graha::Sun));
    /// // Another kind's prefix is not stripped.
    /// assert!(Graha::from_either_key("rashi.SUN").is_err());
    /// assert_eq!(Graha::from_either_key("SUNN").unwrap_err().suggestion, Some("SUN"));
    /// ```
    ///
    /// # Errors
    ///
    /// The key, bare, and the nearest member's key, when there is none.
    fn from_either_key(key: &str) -> Result<Self, UnknownKey> {
        let bare = key
            .strip_prefix(Self::KIND.name())
            .and_then(|rest| rest.strip_prefix('.'))
            .unwrap_or(key);
        Self::from_key(bare).ok_or_else(|| UnknownKey::in_kind::<Self>(bare))
    }

    /// The full key (`graha.SUN`).
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(<Graha as Catalogued>::full_key(Graha::Venus), "graha.VENUS");
    /// ```
    fn full_key(self) -> String {
        format!("{}.{}", Self::KIND.name(), self.key())
    }

    /// The packed id for the C boundary.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(<Graha as Catalogued>::key_id(Graha::Venus), Graha::Venus.key_id());
    /// ```
    fn key_id(self) -> KeyId {
        KeyId::new(Self::KIND, self.id())
    }

    /// The nearest key to `key` among the members, within two edits, for
    /// the message a wrong key gets.
    ///
    /// ```
    /// use teistro_core::catalogue::{Catalogued, Graha};
    ///
    /// assert_eq!(Graha::suggest("satrun"), Some("SATURN"));
    /// assert_eq!(Graha::suggest("PLUTONIUM"), None);
    /// ```
    #[must_use]
    fn suggest(key: &str) -> Option<&'static str> {
        let upper = key.to_ascii_uppercase();
        Self::all()
            .iter()
            .map(|m| (distance(&upper, m.key()), m.key()))
            .filter(|(d, _)| *d <= 2)
            .min_by_key(|(d, _)| *d)
            .map(|(_, k)| k)
    }
}

/// A key or id nobody has.
///
/// ```
/// use teistro_core::catalogue::{Graha, Kind};
///
/// let unknown = "MARZ".parse::<Graha>().unwrap_err();
/// assert_eq!((unknown.kind, unknown.key.as_str(), unknown.suggestion), (Some(Kind::Graha), "MARZ", Some("MARS")));
/// assert_eq!(unknown.to_string(), "unknown graha key `MARZ`; did you mean `MARS`?");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownKey {
    /// The kind searched, when known.
    pub kind: Option<Kind>,
    /// What was asked for.
    pub key: String,
    /// The nearest known key, when one is within two edits.
    pub suggestion: Option<&'static str>,
}

impl UnknownKey {
    /// A key that is not a member of `T`.
    ///
    /// ```
    /// use teistro_core::catalogue::{Rashi, UnknownKey};
    ///
    /// assert_eq!(UnknownKey::in_kind::<Rashi>("LIBRAA").suggestion, Some("LIBRA"));
    /// ```
    #[must_use]
    pub fn in_kind<T: Catalogued>(key: &str) -> UnknownKey {
        UnknownKey {
            kind: Some(T::KIND),
            key: key.to_string(),
            suggestion: T::suggest(key),
        }
    }

    /// An id that resolves to nothing.
    ///
    /// ```
    /// use teistro_core::catalogue::{Graha, Kind, UnknownKey};
    /// use teistro_core::key::KeyId;
    ///
    /// let missing = UnknownKey::id(KeyId::new(Kind::Graha, 999));
    /// assert_eq!(missing.to_string(), format!("unknown graha key `{}#999`", Kind::Graha.number()));
    /// assert!(Graha::try_from(KeyId::new(Kind::Graha, 999)).is_err());
    /// ```
    #[must_use]
    pub fn id(id: KeyId) -> UnknownKey {
        UnknownKey {
            kind: id.kind(),
            key: format!("{}#{}", id.kind_number(), id.id()),
            suggestion: None,
        }
    }

    /// A kind name nobody has.
    ///
    /// ```
    /// use teistro_core::catalogue::UnknownKey;
    ///
    /// let unknown = UnknownKey::kind_name("GRAHAS");
    /// assert_eq!(unknown.to_string(), "unknown key `GRAHAS`; did you mean `graha`?");
    /// ```
    #[must_use]
    pub fn kind_name(name: &str) -> UnknownKey {
        let lower = name.to_ascii_lowercase();
        UnknownKey {
            kind: None,
            key: name.to_string(),
            suggestion: Kind::ALL
                .iter()
                .map(|k| (distance(&lower, k.name()), k.name()))
                .filter(|(d, _)| *d <= 2)
                .min_by_key(|(d, _)| *d)
                .map(|(_, k)| k),
        }
    }
}

impl fmt::Display for UnknownKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            Some(kind) => write!(f, "unknown {kind} key `{}`", self.key)?,
            None => write!(f, "unknown key `{}`", self.key)?,
        }
        if let Some(suggestion) = self.suggestion {
            write!(f, "; did you mean `{suggestion}`?")?;
        }
        Ok(())
    }
}

impl std::error::Error for UnknownKey {}

/// A catalogue kind's JSON Schema: a string drawn from exactly the keys
/// its reader accepts — every member's key in id order, then every former
/// key — so a schema and `from_key` are one list
/// (`docs/03-design/document-schema.md` §3).
#[cfg(feature = "schema")]
///
/// Two branches, because the reader takes more than a document writes:
/// the bare keys, which a document writes, and each of them in full
/// (`graha.SUN`), which `from_either_key` also reads and which is marked
/// `writeOnly` — sent to the SDK, never returned by it — so a validator
/// accepts what the reader does while a tool measuring what documents
/// say can skip the branch no document holds.
///
/// The schema also names its kind as `x-teistro-kind`, so a tool reading a
/// document can map a string back to the catalogue it is drawn from — and
/// the SDK's own gates read the kinds a document carries from it rather
/// than keeping a second list.
pub(crate) fn key_schema<T: Catalogued>(aliases: &[(&str, T)]) -> schemars::Schema {
    let kind = T::KIND.name();
    let bare: Vec<&str> = T::all()
        .iter()
        .map(|member| member.key())
        .chain(aliases.iter().map(|(former, _)| *former))
        .collect();
    let full: Vec<String> = bare.iter().map(|key| format!("{kind}.{key}")).collect();
    let written = names_schema(
        &format!("A key of the `{kind}` catalogue, as a document writes it."),
        bare.into_iter(),
    );
    let mut read = names_schema(
        &format!("A `{kind}` member's full key, which a request may send and no document writes."),
        full.iter().map(String::as_str),
    );
    read.insert("writeOnly".to_owned(), true.into());
    let mut schema = schemars::json_schema!({
        "description": format!("A key of the `{kind}` catalogue, bare or full."),
        "anyOf": [written, read],
    });
    schema.insert(KIND_KEYWORD.to_owned(), kind.into());
    schema
}

/// The schema keyword that names a catalogue key's kind.
pub const KIND_KEYWORD: &str = "x-teistro-kind";

/// A string schema whose values are exactly `names`, in the order given.
#[cfg(feature = "schema")]
pub(crate) fn names_schema<'a>(
    description: &str,
    names: impl Iterator<Item = &'a str>,
) -> schemars::Schema {
    let names: Vec<&str> = names.collect();
    schemars::json_schema!({
        "type": "string",
        "description": description,
        "enum": names,
    })
}

/// Binary search over a table sorted by key.
pub(crate) fn lookup<T: Copy>(table: &[(&str, T)], key: &str) -> Option<T> {
    table
        .binary_search_by(|(k, _)| (*k).cmp(key))
        .ok()
        .and_then(|i| table.get(i))
        .map(|(_, v)| *v)
}

/// The Levenshtein distance, for suggestions; both inputs are short, and
/// a length difference beyond the suggestion threshold of two is
/// answered at once with that difference, a lower bound on the distance
/// that is still above the threshold.
///
/// ```
/// use teistro_core::catalogue::distance;
///
/// assert_eq!(distance("ROHINI", "ROHNI"), 1);
/// assert_eq!(distance("KRITTIKA", "KRTTKA"), 2);
/// // Past the threshold, the length difference is the answer.
/// assert_eq!(distance("A", "ASHVINI"), 6);
/// ```
#[must_use]
pub fn distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    if a.len().abs_diff(b.len()) > 2 {
        return a.len().abs_diff(b.len());
    }
    let mut previous: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let substitute = previous.get(j).copied().unwrap_or(0) + usize::from(ca != cb);
            let insert = current.get(j).copied().unwrap_or(0) + 1;
            let delete = previous.get(j + 1).copied().unwrap_or(0) + 1;
            current.push(substitute.min(insert).min(delete));
        }
        previous = current;
    }
    previous.last().copied().unwrap_or(0)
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

    /// Each nakshatra is drawn as Burgess's notes to the Surya-Siddhanta
    /// give its figure (#557); a figure two share is one member.
    #[test]
    fn every_nakshatra_has_its_figure() {
        assert_eq!(
            Nakshatra::Ashwini.attributes().symbol,
            NakshatraSymbol::HorseHead
        );
        assert_eq!(
            Nakshatra::Krittika.attributes().symbol,
            NakshatraSymbol::Razor
        );
        assert_eq!(
            Nakshatra::Shravana.attributes().symbol,
            NakshatraSymbol::ThreeFootprints
        );
        // Punarvasu and Magha are both houses; Dhanishtha and Revati both drums.
        assert_eq!(
            Nakshatra::Punarvasu.attributes().symbol,
            Nakshatra::Magha.attributes().symbol
        );
        assert_eq!(
            Nakshatra::Dhanishtha.attributes().symbol,
            Nakshatra::Revati.attributes().symbol
        );
        // Every figure is some nakshatra's.
        for symbol in NakshatraSymbol::ALL {
            assert!(
                Nakshatra::ALL
                    .iter()
                    .any(|star| star.attributes().symbol == symbol),
                "{symbol:?}"
            );
        }
    }

    #[test]
    fn a_choghadiya_and_a_kaala_read_three_natures() {
        // C2447 (#534): Char and Gulika are printed neutral, not good or bad.
        let good = [Choghadiya::Amrit, Choghadiya::Shubha, Choghadiya::Laabh];
        let bad = [Choghadiya::Udveg, Choghadiya::Kaal, Choghadiya::Rog];
        for (members, nature) in [
            (&good[..], PeriodNature::Good),
            (&bad[..], PeriodNature::Bad),
        ] {
            for member in members {
                assert_eq!(member.attributes().nature, nature, "{member:?}");
            }
        }
        assert_eq!(Choghadiya::Char.attributes().nature, PeriodNature::Neutral);
        assert!(
            Choghadiya::Char.attributes().auspicious,
            "kept for compatibility"
        );
        assert_eq!(
            Kaala::GulikaKaala.attributes().nature,
            PeriodNature::Neutral
        );
        assert_eq!(Kaala::RahuKaala.attributes().nature, PeriodNature::Bad);
        assert_eq!(Kaala::Yamaghanda.attributes().nature, PeriodNature::Bad);
    }

    #[test]
    fn a_rite_names_the_activities_that_elect_it() {
        // #549: the issue's rites are members, each with or without rules.
        assert_eq!(MuhurtaRite::ALL.len(), 21);
        assert_eq!(
            MuhurtaRite::Vivaha.attributes().activities,
            ["RAMAN_MARRIAGE", "BASELINE_MARRIAGE", "CHINTAMANI_VIVAHA"]
        );
        assert_eq!(
            MuhurtaRite::Upanayana.attributes().activities,
            ["RAMAN_UPANAYANA", "CHINTAMANI_UPANAYANA"]
        );
        assert_eq!(
            MuhurtaRite::Griharambha.attributes().activities,
            ["CHINTAMANI_GRIHARAMBHA"]
        );
        assert_eq!(
            MuhurtaRite::Vipani.attributes().activities,
            ["CHINTAMANI_VIPANI"]
        );
        for named_only in [
            MuhurtaRite::Navanna,
            MuhurtaRite::DhanyaChhedana,
            MuhurtaRite::Rudri,
            MuhurtaRite::AgniKarya,
        ] {
            assert!(
                named_only.attributes().activities.is_empty(),
                "{named_only:?}"
            );
        }
        assert_eq!(
            "muhurta_rite.GRIHA_PRAVESHA".parse(),
            Ok(MuhurtaRite::GrihaPravesha)
        );
        assert_eq!(MuhurtaRite::from_id(18), Some(MuhurtaRite::DhanyaChhedana));
    }

    #[test]
    fn every_kind_has_dense_ids_and_unique_keys() {
        fn check<T: Catalogued>() {
            for (index, member) in T::all().iter().enumerate() {
                assert_eq!(usize::from(member.id()), index, "{}", member.full_key());
                assert_eq!(T::from_id(member.id()), Some(*member));
                assert_eq!(T::from_key(member.key()), Some(*member));
                assert_eq!(member.key_id().kind(), Some(T::KIND));
                assert_eq!(key_of(member.key_id()), Some(member.key()));
                assert!(crate::key::is_key_name(member.key()), "{}", member.key());
            }
            assert_eq!(T::KIND.count(), T::all().len());
        }
        check::<Graha>();
        check::<Rashi>();
        check::<Nakshatra>();
        check::<Tithi>();
        check::<Karana>();
        check::<Yoga>();
        check::<Vara>();
        check::<Masa>();
        check::<Ayanamsha>();
        check::<HouseSystem>();
        check::<Varga>();
        check::<DashaSystem>();
        check::<Point>();
        check::<Deity>();
    }

    #[test]
    fn kinds_are_numbered_once_and_named() {
        let mut numbers: Vec<u8> = Kind::ALL.iter().map(|k| k.number()).collect();
        numbers.sort_unstable();
        numbers.dedup();
        assert_eq!(numbers.len(), Kind::ALL.len());
        for kind in Kind::ALL {
            assert_eq!(Kind::from_number(kind.number()), Some(kind));
            assert_eq!(Kind::from_name(kind.name()), Some(kind));
        }
        assert!(Kind::Rule.is_open());
        assert!(!Kind::Graha.is_open());
    }

    #[test]
    fn the_classical_facts_hold_together() {
        for graha in Graha::ALL {
            let a = graha.attributes();
            if let (Some(ex), Some(de)) = (a.exaltation, a.debilitation) {
                assert_eq!((ex.sign.id() + 6) % 12, de.sign.id(), "{graha}");
            }
            for own in a.own {
                assert!(
                    own.attributes().lord == graha || own.attributes().co_lord == Some(graha),
                    "{graha} owns {own} whose lord is {}",
                    own.attributes().lord
                );
            }
            if graha.attributes().body != BodyClass::Outer {
                assert!(a.descriptors.is_some(), "{graha} has descriptors");
            }
        }
        for rashi in Rashi::ALL {
            assert!(
                rashi.attributes().lord.attributes().own.contains(&rashi),
                "{rashi}"
            );
        }
        for nakshatra in Nakshatra::ALL {
            assert_eq!(nakshatra.attributes().padas.len(), 4);
        }
        assert_eq!(
            Vara::ALL
                .iter()
                .filter(|v| v.attributes().lord == Graha::Sun)
                .count(),
            1
        );
        for tithi in Tithi::ALL {
            let a = tithi.attributes();
            assert_eq!(
                a.paksha,
                if tithi.id() < 15 {
                    Paksha::Shukla
                } else {
                    Paksha::Krishna
                }
            );
            assert_eq!(u16::from(a.number), tithi.id() % 15 + 1);
            assert_eq!(u16::from(a.month_number), tithi.id() + 1);
        }
    }

    #[test]
    fn unknown_keys_report_kind_and_suggestion() {
        let error = Graha::from_str_error("SUNN");
        assert_eq!(error.kind, Some(Kind::Graha));
        assert_eq!(error.suggestion, Some("SUN"));
        assert_eq!(
            error.to_string(),
            "unknown graha key `SUNN`; did you mean `SUN`?"
        );
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(UnknownKey::kind_name("grahas").suggestion, Some("graha"));
    }

    impl Graha {
        fn from_str_error(key: &str) -> UnknownKey {
            match key.parse::<Graha>() {
                Ok(_) => panic!("{key} parsed"),
                Err(e) => e,
            }
        }
    }

    #[test]
    fn a_member_is_read_bare_former_or_by_its_own_full_key() {
        use serde::Deserialize as _;
        use serde::de::IntoDeserializer as _;
        let read = |key: &str| -> Result<Nakshatra, serde::de::value::Error> {
            Nakshatra::deserialize(key.into_deserializer())
        };
        assert_eq!(read("JYESHTHA"), Ok(Nakshatra::Jyeshtha));
        assert_eq!(read("nakshatra.JYESHTHA"), Ok(Nakshatra::Jyeshtha));
        assert_eq!("nakshatra.ROHINI".parse(), Ok(Nakshatra::Rohini));
        assert_eq!(
            Yoga::from_either_key("yoga.VISHKAMBA"),
            Ok(Yoga::Vishkambha)
        );
        // `JYESHTHA` is a masa as well: the prefix must be the field's own
        // kind, or a masa would be read as the star of the same name.
        assert!(read("masa.JYESHTHA").is_err());
        assert!(read("nakshatra.").is_err());
        assert!(read("nakshatraJYESHTHA").is_err());
        let wrong = Nakshatra::from_either_key("nakshatra.ROHNI").unwrap_err();
        assert_eq!(wrong.suggestion, Some("ROHINI"));
    }

    #[cfg(feature = "schema")]
    #[test]
    fn the_key_schema_lists_every_key_the_reader_takes() {
        let schema = key_schema::<Yoga>(&[("VISHKAMBA", Yoga::Vishkambha)]);
        assert_eq!(schema.get(KIND_KEYWORD), Some(&"yoga".into()));
        let branches = schema.get("anyOf").and_then(|b| b.as_array()).unwrap();
        let names = |branch: &serde_json::Value| -> Vec<String> {
            let names = branch.get("enum").and_then(|e| e.as_array()).unwrap();
            names
                .iter()
                .map(|n| n.as_str().unwrap().to_owned())
                .collect()
        };
        let (written, read) = (names(&branches[0]), names(&branches[1]));
        // What a document writes, and only that, is outside `writeOnly`.
        assert_eq!(branches[0].get("writeOnly"), None);
        assert_eq!(branches[1].get("writeOnly"), Some(&true.into()));
        assert!(written.iter().all(|w| !w.contains('.')));
        assert_eq!(
            (written.len(), read.len()),
            (Yoga::ALL.len() + 1, Yoga::ALL.len() + 1)
        );
        for key in ["SIDDHI", "VISHKAMBA"] {
            assert!(written.iter().any(|n| n == key), "{key} missing");
            assert!(read.contains(&format!("yoga.{key}")), "yoga.{key} missing");
        }
        for key in written.iter().chain(&read) {
            assert!(Yoga::from_either_key(key).is_ok(), "{key} refused");
        }
    }

    #[test]
    fn aliases_resolve_and_marks_are_read() {
        assert_eq!(Yoga::from_key("VISHKAMBA"), Some(Yoga::Vishkambha));
        assert_eq!(Graha::Sun.mark(), Mark::Verified);
        assert_eq!(Graha::Rahu.mark(), Mark::Traditional);
        assert!(Graha::Sun.sources().iter().any(|s| s.text == "BPHS"));
        assert_eq!(resolve(Kind::Rashi, "LEO"), Some(Rashi::Leo.key_id()));
        assert_eq!(Rashi::try_from(Rashi::Leo.key_id()), Ok(Rashi::Leo));
        assert!(Rashi::try_from(Graha::Sun.key_id()).is_err());
    }
}
