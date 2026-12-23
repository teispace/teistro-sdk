//! A context reading its days from a change pack (`03-design/change-packs.md`
//! §4): the same answers as computed, a pack of another sky refused or
//! dropped, and the signature checked first. The key is made here from a
//! fixed seed; the SDK embeds none.

#![cfg(all(
    feature = "change-packs",
    feature = "signed-packs",
    feature = "builtin-ephemeris"
))]
#![allow(
    clippy::unwrap_used,
    missing_docs,
    reason = "a test fails by panicking"
)]

use std::sync::Arc;

use ed25519_dalek::{Signer as _, SigningKey};
use teistro::catalogue::Calendar;
use teistro::quantity::{Altitude, Latitude, Longitude, Place};
use teistro::settings::{Centre, SettingsPatch, Sunrise};
use teistro::{
    CalendarDate, ChangePack, Context, ContextBuilder, Ephemeris, Interval, Panchanga, UtcOffset,
};

const NEPAL: UtcOffset = UtcOffset::literal(5, 45, 0);

/// January and February 2024.
const RUN: Interval = Interval::literal(2_460_310.5, 2_460_370.5);

fn builder() -> ContextBuilder {
    Context::builder().ephemeris([Ephemeris::Builtin])
}

fn pack() -> ChangePack {
    builder()
        .build()
        .unwrap()
        .almanac()
        .write_change_pack(RUN)
        .unwrap()
}

fn date(year: i32, month: u8, day: u8) -> CalendarDate {
    CalendarDate::defined(Calendar::Gregorian, year, month, day)
}

/// Days from before the run to past its end.
fn days(sdk: &Context) -> Vec<Panchanga> {
    let kathmandu = Place::new(
        Latitude::literal(27.7172),
        Longitude::literal(85.324),
        Altitude::literal(1_300.0),
    );
    sdk.almanac()
        .of(&date(2023, 12, 28), &date(2024, 3, 5), &kathmandu, NEPAL)
        .unwrap()
        .value
}

#[test]
fn a_context_with_a_pack_answers_as_one_without() {
    let computed = builder().build().unwrap();
    let pack = Arc::new(pack());
    let reader = builder().change_pack(Arc::clone(&pack)).build().unwrap();
    assert_eq!(days(&reader), days(&computed));

    let held = reader.almanac().change_pack().unwrap();
    assert_eq!((held.run, held.hash), (RUN, pack.hash()));
    // A fork and a shared context read it too.
    assert_eq!(reader.fork().almanac().change_pack(), Some(held));
    assert_eq!(reader.share().context().almanac().change_pack(), Some(held));
}

#[test]
fn a_signed_pack_is_loaded_and_a_refused_one_changes_nothing() {
    let sdk = builder().build().unwrap();
    let key = SigningKey::from_bytes(&[7; 32]);
    let public = key.verifying_key().to_bytes();
    let bytes = pack().to_bytes();
    let signature = key.sign(&bytes).to_bytes();

    let mut altered = bytes.clone();
    *altered.last_mut().unwrap() ^= 1;
    let refused = sdk
        .almanac()
        .load_change_pack(&altered, &signature, &public)
        .unwrap_err();
    assert_eq!(refused.field(), Some("signature"));
    assert_eq!(sdk.almanac().change_pack(), None);

    let held = sdk
        .almanac()
        .load_change_pack(&bytes, &signature, &public)
        .unwrap();
    assert_eq!(sdk.almanac().change_pack(), Some(held));
}

#[test]
fn a_pack_of_another_sky_is_refused_by_name() {
    let raman = r#"{"frame": {"ayanamsha": {"kind": "CATALOGUED", "id": "RAMAN"}}}"#;
    let refused = builder()
        .settings_json(raman)
        .change_pack(Arc::new(pack()))
        .build()
        .unwrap_err();
    assert_eq!(refused.field(), Some("change_pack.sky"));
}

/// A context derived under other settings keeps the pack while its sky is
/// the same and drops it when it is not, so it never reads another's.
#[test]
fn a_derived_context_keeps_the_pack_only_of_its_own_sky() {
    let sdk = builder().change_pack(Arc::new(pack())).build().unwrap();
    let held = sdk.almanac().change_pack();
    assert!(held.is_some());

    let mut patch = SettingsPatch::default();
    patch.day.sunrise = Some(Sunrise::CentreNoRefraction.into());
    let sunrise = sdk.with_patch(&patch, None).unwrap();
    assert_ne!(sunrise.settings_hash(), sdk.settings_hash());
    assert_eq!(sunrise.almanac().change_pack(), held);

    let raman = r#"{"frame": {"ayanamsha": {"kind": "CATALOGUED", "id": "RAMAN"}}}"#;
    let other = sdk.with_patch_json(raman, None).unwrap();
    assert_eq!(other.almanac().change_pack(), None);
    let computed = builder().settings_json(raman).build().unwrap();
    assert_eq!(days(&other), days(&computed));

    let mut patch = SettingsPatch::default();
    patch.panchanga.centre = Some(Centre::Topocentric);
    let topocentric = sdk.with_patch(&patch, None).unwrap();
    assert_eq!(topocentric.almanac().change_pack(), None);
}
