//! The panchanga's own words and Saturn's spells (#550): the catalogue
//! members a consumer reads a heading or a window's name from, named in
//! every locale, with the short form where it differs from the long.

#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::panic,
    reason = "a test fails by panicking"
)]

use teistro_core::catalogue::{PanchangaTerm, SaturnSpell};
use teistro_intl::source::Tree;
use teistro_intl::{Intl, sdk_root};

fn intl() -> Intl {
    Intl::from_tree(&Tree::load(&sdk_root()).unwrap()).unwrap()
}

/// A form of a member in a locale, or a panic naming what is missing.
fn form<'a>(intl: &'a Intl, tag: &str, key: &str, form: &str) -> &'a str {
    intl.entity_from(tag, key)
        .and_then(|entity| entity.form(form))
        .unwrap_or_else(|| panic!("{key} has no {form} in {tag}"))
}

#[test]
fn the_limbs_and_windows_are_named_in_every_locale() {
    let intl = intl();
    let tithi = PanchangaTerm::Tithi.full_key();
    assert_eq!(tithi, "panchanga_term.TITHI");
    assert_eq!(form(&intl, "en-Latn", tithi, "name"), "Tithi");
    assert_eq!(form(&intl, "ne-Deva-NP", tithi, "name"), "तिथि");
    assert_eq!(form(&intl, "hi-Deva-IN", tithi, "name"), "तिथि");
    assert_eq!(form(&intl, "sa-Deva", tithi, "name"), "तिथि");
    assert_eq!(form(&intl, "sa-Latn", tithi, "name"), "Tithi");

    let brahma = PanchangaTerm::BrahmaMuhurta.full_key();
    assert_eq!(form(&intl, "en-Latn", brahma, "name"), "Brahma muhurta");
    assert_eq!(form(&intl, "en-Latn", brahma, "short"), "Brahma");
    assert_eq!(form(&intl, "ne-Deva-NP", brahma, "name"), "ब्रह्ममुहूर्त");
    assert_eq!(form(&intl, "ne-Deva-NP", brahma, "short"), "ब्रह्म");
    assert_eq!(
        form(
            &intl,
            "ne-Deva-NP",
            PanchangaTerm::AbhijitMuhurta.full_key(),
            "name"
        ),
        "अभिजित् मुहूर्त"
    );
    assert_eq!(
        form(
            &intl,
            "ne-Deva-NP",
            PanchangaTerm::Choghadiya.full_key(),
            "name"
        ),
        "चौघडिया"
    );
    assert_eq!(
        form(
            &intl,
            "ne-Deva-NP",
            PanchangaTerm::PunyaKaala.full_key(),
            "name"
        ),
        "पुण्यकाल"
    );
}

#[test]
fn saturns_spells_are_named_with_their_phases() {
    let intl = intl();
    let sade_sati = SaturnSpell::SadeSati.full_key();
    assert_eq!(sade_sati, "saturn_spell.SADE_SATI");
    assert_eq!(form(&intl, "en-Latn", sade_sati, "name"), "Sade Sati");
    assert_eq!(form(&intl, "ne-Deva-NP", sade_sati, "name"), "साढेसाती");
    assert_eq!(form(&intl, "hi-Deva-IN", sade_sati, "name"), "साढ़ेसाती");

    let peak = SaturnSpell::SadeSatiPeak.full_key();
    assert_eq!(form(&intl, "en-Latn", peak, "short"), "Peak");
    assert_eq!(form(&intl, "ne-Deva-NP", peak, "name"), "साढेसातीको मध्य चरण");

    assert_eq!(
        form(&intl, "ne-Deva-NP", SaturnSpell::Dhaiya.full_key(), "name"),
        "ढैया"
    );
    assert_eq!(
        form(
            &intl,
            "en-Latn",
            SaturnSpell::KantakaShani.full_key(),
            "name"
        ),
        "Kantaka Shani"
    );
    assert_eq!(
        form(
            &intl,
            "ne-Deva-NP",
            SaturnSpell::AshtamaShani.full_key(),
            "name"
        ),
        "अष्टम शनि"
    );
}

#[test]
fn every_member_has_a_name_and_iast_in_every_locale() {
    let intl = intl();
    let keys = PanchangaTerm::ALL
        .iter()
        .map(|t| t.full_key())
        .chain(SaturnSpell::ALL.iter().map(|s| s.full_key()));
    for key in keys {
        for tag in ["en-Latn", "ne-Deva-NP", "hi-Deva-IN", "sa-Deva", "sa-Latn"] {
            assert!(!form(&intl, tag, key, "name").is_empty(), "{key} in {tag}");
            assert!(!form(&intl, tag, key, "iast").is_empty(), "{key} in {tag}");
        }
    }
}
