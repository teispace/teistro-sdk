//! `intl.lexicon` and `intl.lookup`: every member's names in a locale, and
//! the members a text may name (`docs/03-design/lexicon.md` §1, A2-3).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    reason = "tests fail by panicking"
)]

use std::time::Instant;

use teistro_core::Status;
use teistro_intl::lexicon::{Lexicon, LexiconRequest, Lookup, LookupRequest, fold};
use teistro_intl::pack::{self, Pack};
use teistro_intl::source::Tree;
use teistro_intl::{Intl, sdk_root};

fn intl() -> Intl {
    Intl::from_tree(&Tree::load(&sdk_root()).expect("the sources")).expect("the engine")
}

fn lexicon(intl: &Intl, json: &str) -> Lexicon {
    intl.lexicon(&LexiconRequest::from_json(json).unwrap())
        .unwrap()
}

fn lookup(intl: &Intl, json: &str) -> Lookup {
    intl.lookup(&LookupRequest::from_json(json).unwrap())
        .unwrap()
}

/// Every span's text and its candidates' keys.
fn found(answer: &Lookup) -> Vec<(String, Vec<String>)> {
    answer
        .matches
        .iter()
        .map(|m| {
            (
                m.text.clone(),
                m.candidates.iter().map(|c| c.key.clone()).collect(),
            )
        })
        .collect()
}

fn keys(answer: &Lookup) -> Vec<Vec<String>> {
    found(answer).into_iter().map(|(_, keys)| keys).collect()
}

#[test]
fn every_named_member_is_listed_in_every_locale() {
    let intl = intl();
    let english = lexicon(&intl, r#"{"locale": "en-Latn"}"#);
    for tag in ["ne-Deva-NP", "hi-Deva-IN", "sa-Deva", "sa-Latn"] {
        let other = lexicon(&intl, &format!(r#"{{"locale": "{tag}"}}"#));
        assert_eq!(other.locale, tag);
        // A fallback to English names what the locale does not: the
        // lexicon is the chain's, so every member English names is there.
        assert_eq!(other.entries.len(), english.entries.len(), "{tag}");
    }
    assert!(english.entries.len() > 900, "{}", english.entries.len());
    // The catalogue's order: the Sun first.
    assert_eq!(english.entries[0].key, "graha.SUN");
}

#[test]
fn a_devanagari_name_carries_its_romanised_forms() {
    let intl = intl();
    let nepali = lexicon(&intl, r#"{"locale": "ne", "kinds": ["vara"]}"#);
    let monday = nepali
        .entries
        .iter()
        .find(|e| e.key == "vara.SOMAVARA")
        .unwrap();
    let forms: Vec<(&str, &str)> = monday
        .forms
        .iter()
        .map(|f| (f.form.as_str(), f.text.as_str()))
        .collect();
    assert_eq!(
        forms,
        [
            ("name", "सोमबार"),
            ("short", "सोम"),
            ("iast", "Somavāra"),
            ("romanised", "Somavara"),
            ("romanised", "Somavar"),
        ]
    );
    assert!(monday.forms.iter().all(|f| f.locale == "ne-Deva-NP"));
}

#[test]
fn a_fallback_says_which_locale_gave_the_form() {
    let intl = intl();
    // Hindi's packs name no festival kind, so English answers.
    let hindi = lexicon(
        &intl,
        r#"{"locale": "hi-Deva-IN", "kinds": ["festival_kind"]}"#,
    );
    assert_ne!(hindi.entries.len(), 0);
    for entry in &hindi.entries {
        assert!(
            entry.forms.iter().all(|f| f.locale == "en-Latn"),
            "{entry:?}"
        );
    }
}

#[test]
fn a_locale_not_loaded_resolves_nothing() {
    let intl = intl();
    // Not English by default: a tag the engine does not hold has no
    // chain, so neither a message nor a name is answered from it.
    assert_eq!(intl.chain_from("xx-Latn").len(), 0);
    assert!(
        intl.resolution_from("xx-Latn", "sdk.reason.grahaInBhava")
            .is_none()
    );
    assert!(intl.entity_from("xx-Latn", "graha.SUN").is_none());
    let chain: Vec<&str> = intl
        .chain_from("hi-Deva-IN")
        .iter()
        .map(|locale| locale.tag.as_str())
        .collect();
    assert_eq!(chain.first(), Some(&"hi-Deva-IN"));
    assert_eq!(chain.last(), Some(&"en-Latn"));
}

#[test]
fn a_name_is_found_in_any_script_and_any_spelling() {
    let intl = intl();
    for text in [
        "today is Ekadashi",
        "aaja ekadasi ho",
        "आज एकादशी हो",
        "आज एकादशी है",
        "ekādaśī",
        "EKAADASHI",
    ] {
        let answer = lookup(
            &intl,
            &format!(r#"{{"text": "{text}", "kinds": ["tithi"]}}"#),
        );
        assert_eq!(
            keys(&answer),
            [["tithi.KRISHNA_EKADASHI", "tithi.SHUKLA_EKADASHI"]],
            "{text}"
        );
    }
}

#[test]
fn a_fused_postposition_is_read_off() {
    let intl = intl();
    let answer = lookup(
        &intl,
        r#"{"text": "चन्द्रमा रोहिणीमा छ, सोमबारदेखि", "kinds": ["nakshatra", "vara"]}"#,
    );
    assert_eq!(
        found(&answer),
        [
            (
                String::from("रोहिणी"),
                vec![String::from("nakshatra.ROHINI")]
            ),
            (String::from("सोमबार"), vec![String::from("vara.SOMAVARA")]),
        ]
    );
    // Scalar values: रोहिणी begins after चन्द्रमा and a space.
    assert_eq!(answer.matches[0].start, "चन्द्रमा ".chars().count());
    assert_eq!(
        answer.matches[0].end - answer.matches[0].start,
        "रोहिणी".chars().count()
    );
}

#[test]
fn the_longest_name_wins_and_spans_words() {
    let intl = intl();
    let answer = lookup(
        &intl,
        r#"{"text": "Moon in Purva Phalguni", "kinds": ["nakshatra", "graha"]}"#,
    );
    assert_eq!(
        found(&answer),
        [
            (String::from("Moon"), vec![String::from("graha.MOON")]),
            (
                String::from("Purva Phalguni"),
                vec![String::from("nakshatra.PURVA_PHALGUNI")]
            ),
        ]
    );
}

#[test]
fn an_ambiguous_span_answers_every_member() {
    let intl = intl();
    let answer = lookup(
        &intl,
        r#"{"text": "श्रावण", "kinds": ["masa", "nakshatra"]}"#,
    );
    assert_eq!(keys(&answer), [["masa.SHRAVANA", "nakshatra.SHRAVANA"]]);
    // Each candidate says which forms it met: with no locale asked, any
    // locale's form whose fold is the span's.
    let via = &answer.matches[0].candidates[0].via;
    assert_ne!(via.len(), 0);
    assert!(
        via.iter().all(|f| fold(&f.text) == fold("श्रावण")),
        "{via:?}"
    );
}

#[test]
fn a_locale_narrows_the_names_searched() {
    let intl = intl();
    // `सोमवार` is Hindi's spelling; Nepali writes `सोमबार`. The fold makes
    // them one (व and ब), so either locale finds both.
    for tag in ["ne-Deva-NP", "hi-Deva-IN"] {
        let answer = lookup(
            &intl,
            &format!(r#"{{"text": "सोमवार", "locale": "{tag}", "kinds": ["vara"]}}"#),
        );
        assert_eq!(keys(&answer), [["vara.SOMAVARA"]], "{tag}");
    }
    // A locale's chain gives each member the first name it has: Nepali
    // names Monday, so under `ne` the English name is not searched, and
    // with no locale it is.
    let under_nepali = lookup(
        &intl,
        r#"{"text": "Monday", "locale": "ne", "kinds": ["vara"]}"#,
    );
    assert!(under_nepali.matches.is_empty(), "{under_nepali:?}");
    let anywhere = lookup(&intl, r#"{"text": "Monday", "kinds": ["vara"]}"#);
    assert_eq!(keys(&anywhere), [["vara.SOMAVARA"]]);
}

#[test]
fn a_refusal_names_its_field() {
    let intl = intl();
    let kind = intl
        .lookup(&LookupRequest::from_json(r#"{"text": "x", "kinds": ["planet"]}"#).unwrap())
        .unwrap_err();
    assert_eq!(kind.status, Status::InvalidArg);
    assert_eq!(kind.field(), Some("lookup.kinds"));
    let locale = intl
        .lexicon(&LexiconRequest::from_json(r#"{"locale": "de"}"#).unwrap())
        .unwrap_err();
    assert_eq!(locale.status, Status::Unsupported);
    assert_eq!(locale.field(), Some("lexicon.locale"));
}

#[test]
fn text_naming_nothing_answers_nothing() {
    let intl = intl();
    for text in ["", "   ", "१२३ 456 !?", "the quick brown fox"] {
        let answer = lookup(
            &intl,
            &format!(r#"{{"text": "{text}", "kinds": ["tithi", "nakshatra"]}}"#),
        );
        assert!(answer.matches.is_empty(), "{text}: {answer:?}");
    }
}

/// The collisions the fold makes among one kind's members in the shipped
/// locales, listed so that a new one is a decision, not an accident
/// (`docs/03-design/lexicon.md` §1.3).
#[test]
fn the_folds_collisions_are_the_ones_listed() {
    let intl = intl();
    let english = lexicon(
        &intl,
        r#"{"locale": "en-Latn", "kinds": ["graha", "rashi", "nakshatra", "masa", "vara", "paksha"]}"#,
    );
    let mut by_fold: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    for entry in &english.entries {
        // Codes and printed abbreviations are listed, not looked up.
        for form in entry
            .forms
            .iter()
            .filter(|f| f.form != "short" && f.form != "abbrev")
        {
            by_fold
                .entry(fold(&form.text))
                .or_default()
                .insert(entry.key.clone());
        }
    }
    let collisions: Vec<(String, Vec<String>)> = by_fold
        .into_iter()
        .filter(|(_, keys)| keys.len() > 1)
        .map(|(folded, keys)| (folded, keys.into_iter().collect()))
        .collect();
    let listed: Vec<(&str, Vec<&str>)> = collisions
        .iter()
        .map(|(f, k)| (f.as_str(), k.iter().map(String::as_str).collect()))
        .collect();
    assert_eq!(
        listed,
        [
            ("jest", vec!["masa.JYESHTHA", "nakshatra.JYESHTHA"]),
            ("mag", vec!["masa.MAGHA", "nakshatra.MAGHA"]),
            ("sraban", vec!["masa.SHRAVANA", "nakshatra.SHRAVANA"]),
        ],
        "a collision the design does not list"
    );
}

/// The lexicon is built once per engine and locale: the first lookup
/// builds it, the next ones read it (`docs/03-design/lexicon.md` §5).
#[test]
fn the_lexicon_is_built_once() {
    let intl = intl();
    let asked = LookupRequest::from_json(r#"{"text": "आज एकादशी, चन्द्रमा रोहिणीमा"}"#).unwrap();
    let cold = Instant::now();
    let first = intl.lookup(&asked).unwrap();
    let built = cold.elapsed();
    let warm = Instant::now();
    for _ in 0..100 {
        assert_eq!(intl.lookup(&asked).unwrap(), first);
    }
    let each = warm.elapsed() / 100;
    // Not a budget, which the bench keeps: a lookup that rebuilt the index
    // would cost about what the first did.
    assert!(
        each * 10 < built,
        "built in {built:?}, then {each:?} a lookup"
    );
}

#[test]
fn a_copy_answers_as_its_source_did() {
    let ask = r#"{"text": "आज एकादशी हो", "kinds": ["tithi"]}"#;
    let fresh = intl();
    let before = fresh.clone();
    let source = intl();
    let answered = keys(&lookup(&source, ask));
    // A copy made after the source built its lexicon carries it; one made
    // before builds its own; both answer as the source does.
    let after = source.clone();
    assert_eq!(keys(&lookup(&after, ask)), answered);
    assert_eq!(keys(&lookup(&before, ask)), answered);
    assert_eq!(keys(&lookup(&fresh, ask)), answered);
}

/// The keys a text names, one span's a list.
fn named(intl: &Intl, text: &str, locale: &str, kind: &str) -> Vec<Vec<String>> {
    keys(&lookup(
        intl,
        &format!(r#"{{"text": "{text}", "locale": "{locale}", "kinds": ["{kind}"]}}"#),
    ))
}

/// The names prose uses beside the one a locale prints, each found under
/// its own locale (#587).
#[test]
fn the_other_names_a_member_goes_by_are_found() {
    let intl = intl();
    for (locale, kind, names) in [
        (
            "ne-Deva-NP",
            "graha",
            &[
                ("बृहस्पति", "JUPITER"),
                ("शनिश्चर", "SATURN"),
                ("रवि", "SUN"),
                ("चन्द्रमा", "MOON"),
            ][..],
        ),
        ("ne-Deva-NP", "rashi", &[("वृष", "TAURUS")]),
        (
            "ne-Deva-NP",
            "tithi",
            &[("औंसी", "AMAVASYA"), ("औँसी", "AMAVASYA")],
        ),
        (
            "ne-Deva-NP",
            "masa",
            &[
                ("जेठ", "JYESHTHA"),
                ("असार", "ASHADHA"),
                ("साउन", "SHRAVANA"),
                ("भदौ", "BHADRAPADA"),
                ("असोज", "ASHWINA"),
                ("कात्तिक", "KARTIKA"),
                ("मंसिर", "MARGASHIRSHA"),
                ("पुस", "PAUSHA"),
                ("माघे", "MAGHA"),
                ("फागुन", "PHALGUNA"),
                ("चैत", "CHAITRA"),
            ],
        ),
        ("hi-Deva-IN", "graha", &[("बृहस्पति", "JUPITER")]),
        ("hi-Deva-IN", "rashi", &[("वृष", "TAURUS")]),
        (
            "hi-Deva-IN",
            "vara",
            &[
                ("बृहस्पतिवार", "GURUVARA"),
                ("वीरवार", "GURUVARA"),
                ("इतवार", "RAVIVARA"),
            ],
        ),
        (
            "hi-Deva-IN",
            "masa",
            &[("सावन", "SHRAVANA"), ("अगहन", "MARGASHIRSHA")],
        ),
        (
            "sa-Deva",
            "graha",
            &[("बृहस्पतिः", "JUPITER"), ("चन्द्रमाः", "MOON")],
        ),
        (
            "sa-Deva",
            "vara",
            &[("सोमवासरः", "SOMAVARA"), ("गुरुवासरः", "GURUVARA")],
        ),
        ("sa-Latn", "graha", &[("Bṛhaspati", "JUPITER")]),
        ("en-Latn", "graha", &[("Brihaspati", "JUPITER")]),
        ("en-Latn", "tithi", &[("Aunsi", "AMAVASYA")]),
    ] {
        for (text, member) in names {
            assert_eq!(
                named(&intl, text, locale, kind),
                [[format!("{kind}.{member}")]],
                "{locale} {text}"
            );
        }
    }
}

#[test]
fn another_name_is_listed_under_its_own_form_and_never_rendered() {
    let intl = intl();
    let listed = lexicon(&intl, r#"{"locale": "ne", "kinds": ["graha"]}"#);
    let jupiter = listed
        .entries
        .iter()
        .find(|entry| entry.key == "graha.JUPITER")
        .unwrap();
    let of = |form: &str| -> Vec<&str> {
        jupiter
            .forms
            .iter()
            .filter(|f| f.form == form)
            .map(|f| f.text.as_str())
            .collect()
    };
    assert_eq!(of("name"), ["गुरु"]);
    assert_eq!(of("also"), ["बृहस्पति"]);
    // `Guru` is the `iast` form, letter for letter.
    assert_eq!(of("romanised"), ["Brihaspati"]);
    // Rendering reads the record's forms, and this is none of them.
    let record = intl.entity_from("ne-Deva-NP", "graha.JUPITER").unwrap();
    assert_eq!((record.name(), record.form("also")), ("गुरु", None));
}

/// A Sanskrit word in the locative or the genitive names its stem's
/// member (Whitney, §§ 330, 339, 341, 364, 414).
#[test]
fn a_sanskrit_case_ending_is_read_off() {
    let intl = intl();
    for (text, kind, member) in [
        ("मेषे", "rashi", "ARIES"),
        ("वृषभे", "rashi", "TAURUS"),
        ("सिंहे", "rashi", "LEO"),
        ("सिंहस्य", "rashi", "LEO"),
        ("कर्कटे", "rashi", "CANCER"),
        ("कन्यायाम्", "rashi", "VIRGO"),
        ("कन्यायां", "rashi", "VIRGO"),
        ("तुलायाः", "rashi", "LIBRA"),
        ("धनुषि", "rashi", "SAGITTARIUS"),
        ("रोहिण्याम्", "nakshatra", "ROHINI"),
        ("रोहिण्याः", "nakshatra", "ROHINI"),
        ("शनौ", "graha", "SATURN"),
        ("गुरौ", "graha", "JUPITER"),
        ("गुरोः", "graha", "JUPITER"),
        ("बृहस्पतेः", "graha", "JUPITER"),
        ("चन्द्रमसि", "graha", "MOON"),
        ("चन्द्रमसः", "graha", "MOON"),
        ("सोमवासरे", "vara", "SOMAVARA"),
        ("siṃhe", "rashi", "LEO"),
    ] {
        let answer = lookup(
            &intl,
            &format!(r#"{{"text": "{text}", "locale": "sa-Deva", "kinds": ["{kind}"]}}"#),
        );
        // The ending changes the stem's last letter, so the span is the
        // whole word.
        assert_eq!(
            found(&answer),
            [(text.to_owned(), vec![format!("{kind}.{member}")])],
            "{text}"
        );
    }
}

#[test]
fn a_sanskrit_ending_is_read_off_sanskrit_names_alone() {
    let intl = intl();
    let none: [Vec<&str>; 0] = [];
    assert_eq!(named(&intl, "सिंहस्य", "ne-Deva-NP", "rashi"), none);
    // Without its diacritics a Latin word's ending is English's as well.
    assert_eq!(named(&intl, "simhe", "sa-Deva", "rashi"), none);
    // With no locale asked, every locale's names are read, Sanskrit's too.
    let anywhere = lookup(&intl, r#"{"text": "सूर्यः सिंहे", "kinds": ["rashi"]}"#);
    assert_eq!(keys(&anywhere), [["rashi.LEO"]]);
    let via = &anywhere.matches[0].candidates[0].via;
    assert!(
        via.iter().all(|form| form.locale.starts_with("sa-")),
        "{via:?}"
    );
}

/// The twenty-odd names that are words of the language too say so, by the
/// name and by its romanised spelling, and only there.
#[test]
fn a_name_that_is_an_everyday_word_says_so() {
    let intl = intl();
    let everyday = |text: &str, locale: &str, kind: &str| -> Vec<bool> {
        lookup(
            &intl,
            &format!(r#"{{"text": "{text}", "locale": "{locale}", "kinds": ["{kind}"]}}"#),
        )
        .matches
        .iter()
        .flat_map(|m| &m.candidates)
        .flat_map(|c| &c.via)
        .map(|form| form.everyday)
        .collect()
    };
    for (text, locale, kind) in [
        ("गुरु", "ne-Deva-NP", "graha"),
        ("guru", "ne-Deva-NP", "graha"),
        ("कन्या", "ne-Deva-NP", "rashi"),
        ("मूल", "ne-Deva-NP", "nakshatra"),
        ("हस्त", "ne-Deva-NP", "nakshatra"),
        ("Sun", "en-Latn", "graha"),
        ("Cancer", "en-Latn", "rashi"),
        ("सावन", "hi-Deva-IN", "masa"),
    ] {
        assert_eq!(everyday(text, locale, kind), [true], "{locale} {text}");
    }
    for (text, locale, kind) in [
        ("बृहस्पति", "ne-Deva-NP", "graha"),
        ("राहु", "ne-Deva-NP", "graha"),
        ("Saturn", "en-Latn", "graha"),
        ("श्रावण", "hi-Deva-IN", "masa"),
    ] {
        assert_eq!(everyday(text, locale, kind), [false], "{locale} {text}");
    }
}

/// A pack carries the other names, and answers as its source does.
#[test]
fn a_pack_keeps_the_other_names() {
    let tree = Tree::load(&sdk_root()).unwrap();
    for tag in ["ne-Deva-NP", "hi-Deva-IN", "sa-Deva", "en-Latn"] {
        let namespace = &tree.locales[tag].namespaces["sdk.entity"];
        let bytes = pack::build(&tree.locales[tag], "sdk.entity").unwrap();
        let read = Pack::parse(&bytes).unwrap().to_namespace();
        assert_eq!(read.entries, namespace.entries, "{tag}");
    }
}
