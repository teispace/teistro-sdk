//! A consumer's own profiles through the context (SR-109, design §3.5):
//! named by id like a shipped one, explained by their layer, stamped in
//! every answer and their locks held by every later layer.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "tests fail by panicking"
)]

use teistro::Context;
use teistro::settings::{Layer, SettingsQuery, SettingsSnapshot};

const HOUSE: &str = r#"[
    {"schema": 1, "id": "house", "version": 3, "extends": "nepali-drik", "mark": "VERIFIED",
     "patch": {"frame": {"node": "TRUE"}},
     "citations": {"frame.node": {"text": "our editors", "reference": "style guide §2"}},
     "locks": ["frame.node"]},
    {"schema": 1, "id": "house.daily", "version": 1, "extends": "house", "mark": "TRADITIONAL"}
]"#;

fn house(id: &str) -> Context {
    Context::builder()
        .profiles_json(HOUSE)
        .profile(id)
        .build()
        .unwrap()
}

#[test]
fn a_consumer_profile_is_named_like_a_shipped_one() {
    let daily = house("house.daily");
    assert_eq!(daily.profile(), "house.daily");
    assert!(daily.settings_json().contains(r#""node":"TRUE""#));
    let document = daily.profile_document().unwrap();
    assert_eq!((document.id.as_str(), document.version), ("house.daily", 1));
    assert_eq!(daily.consumer_profiles().iter().count(), 2);
    // A shipped id beside them resolves as it always has.
    let shipped = Context::builder()
        .profiles_json(HOUSE)
        .profile("nepali-drik")
        .build()
        .unwrap();
    assert!(shipped.profile_document().is_none());
    assert_eq!(
        shipped.settings_hash(),
        Context::builder()
            .profile("nepali-drik")
            .build()
            .unwrap()
            .settings_hash()
    );
}

#[test]
fn explain_names_the_consumer_layer_and_its_citation() {
    let explained = house("house.daily")
        .explain_settings(&SettingsQuery::from_json(r#"{"knobs": ["frame.node"]}"#).unwrap())
        .unwrap();
    let node = explained
        .knobs
        .iter()
        .find(|knob| knob.knob == "frame.node")
        .expect("frame.node");
    assert_eq!(node.layer, Layer::Consumer);
    assert_eq!(node.profile.as_ref().unwrap().as_str(), "house");
    assert_eq!(node.citation.as_ref().unwrap().text, "our editors");
}

#[test]
fn a_lock_holds_the_context_patch_a_request_and_a_snapshot() {
    let moved = r#"{"frame": {"node": "MEAN"}}"#;
    let context = Context::builder()
        .profiles_json(HOUSE)
        .profile("house")
        .settings_json(moved)
        .build()
        .unwrap_err();
    assert_eq!(context.field(), Some("settings.frame.node"));

    let ours = house("house");
    let request = ours.with_patch_json(moved, None).unwrap_err();
    assert_eq!(request.field(), Some("settings.frame.node"));
    // The same value is laid; another knob moves.
    assert!(
        ours.with_patch_json(r#"{"frame": {"node": "TRUE"}}"#, None)
            .is_ok()
    );
    let derived = ours
        .with_patch_json(r#"{"time": {"delta_t": "ESPENAK_MEEUS_2006"}}"#, None)
        .unwrap();
    assert_eq!(derived.profile_document(), ours.profile_document());
    // And the derived context keeps the locks.
    assert!(derived.with_patch_json(moved, None).is_err());

    let mean = ours
        .with_patch_json(r#"{"time": {"delta_t": "ESPENAK_MEEUS_2006"}}"#, None)
        .unwrap();
    let mut settings = mean.settings().clone();
    settings.frame.node = teistro::settings::Node::Mean;
    let snapshot = SettingsSnapshot::new("house", &settings);
    let refused = ours.with_settings(&snapshot, None).unwrap_err();
    assert_eq!(refused.field(), Some("settings.frame.node"));
}

#[test]
fn the_profiles_are_given_once_and_refused_by_their_field() {
    let twice = Context::builder()
        .profiles(teistro::settings::ConsumerProfiles::default())
        .profiles_json("[]")
        .build()
        .unwrap_err();
    assert_eq!(twice.field(), Some("profiles"));
    let base = Context::builder()
        .profiles_json(
            r#"[{"schema": 1, "id": "x", "version": 1, "extends": "nowhere", "mark": "VERIFIED"}]"#,
        )
        .build()
        .unwrap_err();
    assert_eq!(base.field(), Some("profiles[0].extends"));
}
