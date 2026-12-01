//! `settings.explain` and `settings.diff` as tools
//! (`03-design/settings-and-profiles.md` §3.5): a call's scope explains
//! as a context built with the same profile and patch does, its patch
//! named as the context's layer, and a diff names the context it is
//! compared with as `other`.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "tests fail by panicking and index the replies they expect"
)]

use serde_json::{Value, json};
use teistro::Context;
use teistro::settings::SettingsQuery;
use teistro_mcp::{Engine, Server};

fn call(server: &mut Server, name: &str, arguments: &Value) -> Value {
    let reply = server
        .handle(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
                "_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}},
                "name": name, "arguments": arguments}})
            .to_string(),
        )
        .unwrap();
    let reply: Value = serde_json::from_str(&reply).unwrap();
    reply["result"].clone()
}

#[test]
fn a_scope_explains_as_the_context_built_with_it() {
    let mut server = Server::new(Engine::Builtin);
    let patch = r#"{"frame": {"node": "MEAN"}}"#;
    let answered = call(
        &mut server,
        "settings.explain",
        &json!({"request": {}, "profile": "nepali-drik",
                "settings": serde_json::from_str::<Value>(patch).unwrap(), "locale": "ne-Deva-NP"}),
    );
    assert_eq!(answered["isError"], false, "{answered}");
    let value = &answered["structuredContent"]["value"];

    let built = Context::builder()
        .profile("nepali-drik")
        .settings_json(patch)
        .locale("ne-Deva-NP")
        .build()
        .unwrap();
    let expected = built.explain_settings(&SettingsQuery::default()).unwrap();
    assert_eq!(value, &serde_json::to_value(&expected).unwrap());

    let node = value["knobs"]
        .as_array()
        .unwrap()
        .iter()
        .find(|knob| knob["knob"] == "frame.node")
        .unwrap();
    // The call's patch is the context's layer, and its note Nepali.
    assert_eq!(node["layer"], "CONTEXT");
    assert_eq!(node["citation"], Value::Null);
    assert!(node["effect"].as_str().unwrap().contains("राहु"));
}

#[test]
fn a_diff_names_the_scope_it_is_compared_with() {
    // No ephemeris, which every profile opens under: the committee's
    // Surya Siddhanta is refused over a modern one.
    let mut server = Server::new(Engine::None);
    let diff = call(
        &mut server,
        "settings.diff",
        &json!({"request": {"knobs": ["frame"]}, "profile": "nepali-committee",
                "other": {"profile": "nepali-drik"}}),
    );
    assert_eq!(diff["isError"], false, "{diff}");
    let value = &diff["structuredContent"]["value"];
    assert_eq!(value["otherProfile"], "nepali-drik");
    let knobs: Vec<&str> = value["knobs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|knob| knob["knob"].as_str().unwrap())
        .collect();
    assert_eq!(
        knobs,
        ["frame.ayanamsha", "frame.centre", "frame.siddhanta"]
    );

    let alone = call(&mut server, "settings.diff", &json!({"request": {}}));
    assert_eq!(alone["structuredContent"]["value"]["knobs"], json!([]));

    let refused = call(
        &mut server,
        "settings.explain",
        &json!({"request": {"knobs": ["frame.nod"]}}),
    );
    assert_eq!(refused["isError"], true);
    assert!(
        refused["structuredContent"]["field"]
            .as_str()
            .is_some_and(|field| field.ends_with("knobs[0]")),
        "{refused}"
    );
}

/// The operator's consumer profiles (SR-109): a call names one by id,
/// explains it under the `CONSUMER` layer, its locks hold a call's
/// patch, `settings.describe` lists them with their hashes and
/// `settings.checkProfile` checks a document over them.
#[test]
fn a_consumer_profile_is_named_explained_locked_and_checked() {
    let ours = teistro::settings::ConsumerProfiles::from_json(
        r#"[{"schema": 1, "id": "house", "version": 2, "extends": "nepali-drik", "mark": "VERIFIED",
             "patch": {"frame": {"node": "TRUE"}}, "locks": ["frame.node"]}]"#,
    )
    .unwrap();
    let hash = ours.get("house").unwrap().hash().to_string();
    let mut server = Server::new(Engine::Builtin).with_profiles(ours).unwrap();

    let described = call(&mut server, "settings.describe", &json!({}));
    let listed = &described["structuredContent"]["consumerProfiles"][0];
    assert_eq!(
        (&listed["id"], &listed["version"]),
        (&json!("house"), &json!(2))
    );
    assert_eq!(listed["hash"], hash);

    let explained = call(
        &mut server,
        "settings.explain",
        &json!({"request": {"knobs": ["frame.node"]}, "profile": "house"}),
    );
    assert_eq!(explained["isError"], false, "{explained}");
    let knob = &explained["structuredContent"]["value"]["knobs"][0];
    assert_eq!(
        (&knob["layer"], &knob["profile"]),
        (&json!("CONSUMER"), &json!("house"))
    );
    // An answer sealed under the profile names the document it was read
    // under; the explanation itself is not sealed.
    let sealed = call(
        &mut server,
        "almanac.limbAngles",
        &json!({"request": {"instants": [2_461_345.25], "latitudeDeg": 27.7, "longitudeDeg": 85.3}, "detail": "full", "profile": "house"}),
    );
    assert_eq!(sealed["isError"], false, "{sealed}");
    let stamped = sealed["structuredContent"]["provenance"]["applied_conventions"]
        .as_array()
        .map(|all| all.iter().any(|c| c["knob"] == "profile.document"));
    assert_eq!(stamped, Some(true), "{sealed}");

    let moved = call(
        &mut server,
        "settings.explain",
        &json!({"request": {}, "profile": "house", "settings": {"frame": {"node": "MEAN"}}}),
    );
    assert_eq!(moved["isError"], true);
    assert_eq!(moved["structuredContent"]["field"], "settings.frame.node");

    let checked = call(
        &mut server,
        "settings.checkProfile",
        &json!({"profile": {"schema": 1, "id": "house.daily", "version": 1, "extends": "house",
                            "mark": "VERIFIED"}}),
    );
    assert_eq!(checked["isError"], false, "{checked}");
    assert_eq!(checked["structuredContent"]["id"], "house.daily");
    let breaks = call(
        &mut server,
        "settings.checkProfile",
        &json!({"profile": {"schema": 1, "id": "house.daily", "version": 1, "extends": "house",
                            "mark": "VERIFIED", "patch": {"frame": {"node": "MEAN"}}}}),
    );
    assert_eq!(breaks["isError"], true);
    assert_eq!(
        breaks["structuredContent"]["field"],
        "profile.patch.frame.node"
    );
}
