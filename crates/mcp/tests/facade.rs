//! A tool answers as the façade does (`03-design/mcp-server.md` §5, the
//! second gate): every record tool is called with an example of its
//! record, and its structured content is the façade's own answer, value
//! and provenance, input hash included.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    reason = "tests fail by panicking and index the replies they expect"
)]

use serde_json::{Value, json};
use teistro::{Context, Ephemeris};
use teistro_idl::emit::without_rust_examples;
use teistro_mcp::{Adapter, AnswerDetail, Detail, Engine, Server};

/// The geo test table every binding's tests load, for `geo.resolve`.
fn geo() -> std::sync::Arc<teistro::GeoTable> {
    std::sync::Arc::new(
        teistro::GeoTable::from_json(include_str!("../../sdk/tests/geo-table.json")).unwrap(),
    )
}

/// The engine passthrough's tools ask an engine with operations of its
/// own, which the built-in is not: they run over the test adapter.
fn asks_an_engine(name: &str) -> bool {
    name.starts_with("engine.")
}

/// The in-repo test adapter, loaded.
fn test_adapter() -> Adapter {
    let path = teistro_test_adapter::library().unwrap();
    // SAFETY: the library is this workspace's own test adapter.
    #[allow(unsafe_code, reason = "loading the workspace's own test adapter")]
    unsafe { Adapter::load(&path.to_string_lossy(), None) }.unwrap()
}

/// A server over the test adapter with the built-in behind it, and a
/// context built the same way for the façade's side.
fn over_the_test_adapter() -> (Server, Context) {
    let adapter = test_adapter();
    let context = Context::builder()
        .ephemeris([
            Ephemeris::Provider(Box::new(adapter.provider().unwrap())),
            Ephemeris::Builtin,
        ])
        .build()
        .unwrap();
    (
        Server::with_plugin(Engine::Builtin, adapter).unwrap(),
        context,
    )
}

/// That the tool `name` answers `request` as the façade answers it under
/// `context` at `detail`: the envelope whole, the value and the provenance
/// where it seals one, and on a brief answer its `detail`.
fn answers_as_the_facade(
    name: &str,
    result: &Value,
    context: &Context,
    request: &Value,
    detail: AnswerDetail,
) {
    assert_eq!(result["isError"], false, "{name}: {result}");
    let answered = teistro::records::record(name)
        .unwrap()
        .answer_at(context, &request.to_string(), detail)
        .unwrap();
    assert_eq!(
        result["structuredContent"],
        answered.envelope().unwrap(),
        "{name} at {detail:?}"
    );
}

/// One request of each record's, from the fixture every binding's own
/// tests also read (`crates/sdk/tests/requests.json`), so the requests an
/// agent is shown and the ones a binding types are the same.
fn examples() -> Vec<(&'static str, Value)> {
    let fixture: Vec<Value> =
        serde_json::from_str(include_str!("../../sdk/tests/requests.json")).unwrap();
    fixture
        .into_iter()
        .map(|example| {
            let name = example["record"].as_str().unwrap();
            let record = teistro::records::record(name)
                .unwrap_or_else(|| panic!("the fixture names {name}, which is no record"));
            (record.name, example["request"].clone())
        })
        .collect()
}

/// The server's own tools, which answer about the server or check a
/// document rather than answer a record: every `*.describe`, and
/// `settings.checkProfile`.
fn not_a_record(name: &str) -> bool {
    name.ends_with(".describe") || name == "settings.checkProfile"
}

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
fn every_record_tool_has_an_example_and_every_example_a_tool() {
    let mut tools: Vec<&str> = teistro::records::records().iter().map(|r| r.name).collect();
    let mut examples: Vec<&str> = examples().iter().map(|(name, _)| *name).collect();
    tools.sort_unstable();
    examples.sort_unstable();
    assert_eq!(tools, examples);
}

/// The finders show an agent one to three requests each, in their input
/// schema, and every one is answered as the façade answers it.
#[test]
fn a_finder_tool_carries_examples_that_answer() {
    let mut server = Server::new(Engine::Builtin);
    let reply = server
        .handle(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {
                "_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}}}})
            .to_string(),
        )
        .unwrap();
    let reply: Value = serde_json::from_str(&reply).unwrap();
    let tools = reply["result"]["tools"].as_array().unwrap();
    let context = Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .build()
        .unwrap();
    for name in ["almanac.elect", "almanac.observance", "almanac.people"] {
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        let examples = tool["inputSchema"]["examples"].as_array().unwrap();
        assert!((1..=3).contains(&examples.len()), "{name}");
        for example in examples {
            let request = example["request"].clone();
            let result = call(&mut server, name, &json!({"request": request}));
            answers_as_the_facade(name, &result, &context, &request, AnswerDetail::Brief);
        }
    }
    // A record without examples shows none.
    let plain = tools
        .iter()
        .find(|tool| tool["name"] == "verify.claims")
        .unwrap();
    assert!(plain["inputSchema"].get("examples").is_none());
}

/// **The observance finder compares** (`03-design/observance-finder.md`
/// §6): a tradition reckoned `OTHER` is reckoned under the context the
/// `other` argument names, and refused by its field without one.
#[test]
fn an_observance_reckons_another_tradition_under_other() {
    let mut server = Server::new(Engine::Builtin);
    let request = json!({"year": 2026, "latitudeDeg": 27.7172, "longitudeDeg": 85.324,
        "utcOffsetSeconds": 20_700, "traditions": [
            {"name": "here", "festivals": {"rules": "DHARMASINDHU"}, "rule": "EKADASHI_SMARTA"},
            {"name": "there", "festivals": {"rules": "DHARMASINDHU"}, "rule": "EKADASHI_SMARTA",
             "reckoning": "OTHER"}]});
    let found = call(
        &mut server,
        "almanac.observance",
        &json!({"request": request, "other": {"profile": "kp-default"}}),
    );
    assert_eq!(found["isError"], false, "{found}");
    let traditions = &found["structuredContent"]["value"]["traditions"];
    assert_eq!(traditions[1]["reckoning"], "OTHER");
    assert_eq!(traditions[1]["profile"], "kp-default");
    assert_eq!(traditions[0]["profile"], teistro::settings::DEFAULT_PROFILE);
    let alone = call(
        &mut server,
        "almanac.observance",
        &json!({"request": request}),
    );
    assert_eq!(alone["isError"], true, "{alone}");
    assert!(
        alone["structuredContent"]["field"]
            .as_str()
            .is_some_and(|field| field.ends_with("traditions[1].reckoning")),
        "{alone}"
    );
}

#[test]
fn a_tool_answers_as_the_facade_does() {
    let mut server = Server::new(Engine::Builtin).with_geo(geo());
    for profile in [None, Some("conformance-baseline")] {
        let mut builder = Context::builder()
            .ephemeris([Ephemeris::Builtin])
            .geo(geo());
        if let Some(profile) = profile {
            builder = builder.profile(profile);
        }
        let context = builder.build().unwrap();
        for (name, request) in examples() {
            if asks_an_engine(name) {
                continue;
            }
            let mut arguments = json!({"request": request});
            if let Some(profile) = profile {
                arguments["profile"] = json!(profile);
            }
            // The server's own detail, brief, and each named.
            let result = call(&mut server, name, &arguments);
            answers_as_the_facade(name, &result, &context, &request, AnswerDetail::Brief);
            for detail in AnswerDetail::NAMES {
                arguments["detail"] = json!(detail);
                let result = call(&mut server, name, &arguments);
                let detail = AnswerDetail::from_name(detail).unwrap();
                answers_as_the_facade(name, &result, &context, &request, detail);
            }
        }
    }
}

/// **A festival group's next span** (`03-design/festival-groups.md` §5):
/// `almanac.next` asked for a group answers its span as the façade does,
/// brief and in full, and a key no group of the request has is refused by
/// its field.
#[test]
fn the_next_span_of_a_group_answers_as_the_facade_does() {
    let mut server = Server::new(Engine::Builtin).with_geo(geo());
    let context = Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .geo(geo())
        .build()
        .unwrap();
    let request = json!({"after": 2_461_041.76, "latitudeDeg": 27.7172, "longitudeDeg": 85.324,
        "altitudeM": 1400, "utcOffsetSeconds": 20700, "group": "TIHAR",
        "festivals": {"rules": "NEPAL_PANCHANGA"}});
    for detail in ["brief", "full"] {
        let result = call(
            &mut server,
            "almanac.next",
            &json!({"request": request, "detail": detail}),
        );
        let detail = AnswerDetail::from_name(detail).unwrap();
        answers_as_the_facade("almanac.next", &result, &context, &request, detail);
    }
    let full = call(
        &mut server,
        "almanac.next",
        &json!({"request": request, "detail": "full"}),
    );
    assert_eq!(
        full["structuredContent"]["value"]["group"]["group"], "TIHAR",
        "{full}"
    );
    let mut unknown = request.clone();
    unknown["group"] = json!("HOLI");
    let refused = call(&mut server, "almanac.next", &json!({"request": unknown}));
    assert_eq!(refused["isError"], true, "{refused}");
    assert!(refused.to_string().contains("group"), "{refused}");
}

/// A detail no record answers is refused, named under `arguments.detail`;
/// a server set to answer in full answers so when a call names none.
#[test]
fn a_tool_refuses_an_unknown_detail_and_answers_at_the_servers_own() {
    let mut server = Server::new(Engine::Builtin);
    let (name, request) = examples()
        .into_iter()
        .find(|(name, _)| *name == "calendar.convert")
        .unwrap();
    let refused = call(
        &mut server,
        name,
        &json!({"request": request, "detail": "short"}),
    );
    assert_eq!(refused["isError"], true, "{refused}");
    assert_eq!(refused["structuredContent"]["field"], "arguments.detail");
    let context = Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .build()
        .unwrap();
    let mut full = Server::new(Engine::Builtin).with_answers(AnswerDetail::Full);
    let result = call(&mut full, name, &json!({"request": request}));
    answers_as_the_facade(name, &result, &context, &request, AnswerDetail::Full);
}

#[test]
fn an_engine_tool_answers_as_the_facade_does_over_a_loaded_adapter() {
    let (mut server, context) = over_the_test_adapter();
    for (name, request) in examples() {
        if asks_an_engine(name) {
            let result = call(&mut server, name, &json!({"request": request}));
            answers_as_the_facade(name, &result, &context, &request, AnswerDetail::Brief);
        }
    }
    // An operation's own tool is `engine.call` with its arguments.
    let arguments = json!({"values": [1, 2.5]});
    let result = call(&mut server, "engine.tp_sum", &arguments);
    let request = json!({"name": "tp_sum", "arguments": arguments});
    answers_as_the_facade(
        "engine.call",
        &result,
        &context,
        &request,
        AnswerDetail::Brief,
    );
    assert_eq!(result["structuredContent"]["value"]["total"], 3.5);
    // And the SDK's own tools compute on the adapter's sky.
    let found = call(
        &mut server,
        "chart.found",
        &json!({"request": examples()[0].1}),
    );
    assert_eq!(found["isError"], false, "{found}");
}

#[test]
fn each_operation_of_a_loaded_engine_is_a_tool_with_its_parameters() {
    let (mut server, _) = over_the_test_adapter();
    let reply = server
        .handle(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {
                "_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}}}})
            .to_string(),
        )
        .unwrap();
    let reply: Value = serde_json::from_str(&reply).unwrap();
    let tools = reply["result"]["tools"].as_array().unwrap();
    let sum = tools
        .iter()
        .find(|tool| tool["name"] == "engine.tp_sum")
        .unwrap();
    let properties = sum["inputSchema"]["properties"].as_object().unwrap();
    let mut names: Vec<&str> = properties.keys().map(String::as_str).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["count", "values"],
        "the out parameter is the engine's to fill"
    );
    assert_eq!(properties["values"]["type"], "array");
    // The length the provider derives is optional; the array is not.
    assert_eq!(sum["inputSchema"]["required"], json!(["values"]));
    // The engine says the call leaves its state alone.
    assert_eq!(sum["annotations"]["readOnlyHint"], true);
    assert!(tools.iter().any(|tool| tool["name"] == "engine.tp_echo"));

    // Without a plugin, no engine operation is a tool.
    let reply = Server::new(Engine::Builtin)
        .handle(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {
                "_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}}}})
            .to_string(),
        )
        .unwrap();
    assert!(!reply.contains("engine.tp_"));
}

#[test]
fn a_tool_reads_the_settings_and_the_locale_it_names() {
    let mut server = Server::new(Engine::Builtin);
    let (name, request) = examples()
        .into_iter()
        .find(|(name, _)| *name == "almanac.pakshi")
        .unwrap();
    let centred = |server: &mut Server, centre: &str| {
        let result = call(
            server,
            name,
            &json!({"request": request, "detail": "full", "settings": {"frame": {"centre": centre}}}),
        );
        assert_eq!(result["isError"], false, "{result}");
        result["structuredContent"]["provenance"]["settings_hash"].clone()
    };
    let geocentric = centred(&mut server, "GEOCENTRIC");
    assert_ne!(
        geocentric,
        centred(&mut server, "TOPOCENTRIC"),
        "the patch is applied"
    );
    assert_eq!(
        geocentric,
        centred(&mut server, "GEOCENTRIC"),
        "and the context kept"
    );
    let unknown = call(
        &mut server,
        name,
        &json!({"request": request, "locale": "xx-Zzzz"}),
    );
    assert_eq!(unknown["isError"], true);
    assert_eq!(unknown["structuredContent"]["field"], "locale");
}

#[test]
fn every_record_tool_is_described_by_its_boundary_function() {
    let mut server = Server::new(Engine::None);
    let reply = server
        .handle(r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}}}}"#)
        .unwrap();
    let reply: Value = serde_json::from_str(&reply).unwrap();
    for tool in reply["result"]["tools"].as_array().unwrap() {
        let description = tool["description"].as_str().unwrap();
        assert_eq!(tool["annotations"]["readOnlyHint"], true);
        assert_eq!(tool["inputSchema"]["type"], "object");
        if !not_a_record(tool["name"].as_str().unwrap()) {
            assert!(
                description.contains("`request` is"),
                "{}: {description}",
                tool["name"]
            );
            assert!(!description.contains("request_json"), "{}", tool["name"]);
        }
    }
}

#[test]
fn settings_describe_answers_the_profiles_and_the_patch_schema() {
    let mut server = Server::new(Engine::None);
    let result = call(&mut server, "settings.describe", &json!({}));
    assert_eq!(result["isError"], false);
    let described = &result["structuredContent"];
    assert_eq!(
        described["defaultProfile"],
        teistro::settings::DEFAULT_PROFILE
    );
    let ids: Vec<&str> = described["profiles"]
        .as_array()
        .unwrap()
        .iter()
        .map(|profile| profile["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, teistro::settings::SHIPPED_PROFILES);
    let drik = &described["profiles"][0];
    assert_eq!(
        (&drik["id"], &drik["aliases"]),
        (&json!("nepali-drik"), &json!(["nepali-default"]))
    );
    let schema = &described["settings"];
    assert!(schema["$schema"].as_str().unwrap().contains("2020-12"));
    assert!(schema["properties"]["frame"].is_object(), "{schema}");
    let refused = call(
        &mut server,
        "settings.describe",
        &json!({"profile": "kp-default"}),
    );
    assert_eq!(refused["isError"], true);
    assert_eq!(refused["structuredContent"]["field"], "arguments.profile");
}

/// **`coverage.describe` answers the range as data** (SR-136, C2250):
/// the days the context's ephemeris covers, the Bikram Sambat table's
/// years and each holiday set's, and refuses an argument past its scope.
#[test]
fn coverage_describe_answers_the_range_as_data() {
    let mut server = Server::new(Engine::Builtin);
    let result = call(
        &mut server,
        "coverage.describe",
        &json!({"profile": "nepali-drik"}),
    );
    assert_eq!(result["isError"], false, "{result}");
    let coverage = &result["structuredContent"];
    let first = &coverage["ephemeris"]["first"];
    assert_eq!(
        (&first["year"], &first["month"], &first["day"]),
        (&json!(1800), &json!(1), &json!(1))
    );
    assert_eq!(coverage["ephemeris"]["last"]["year"], 2399);
    assert!(
        coverage["bikramSambat"]["officialFirstYear"]
            .as_i64()
            .unwrap()
            <= 2083
    );
    assert_eq!(
        coverage["holidays"][0]["years"],
        json!([2076, 2077, 2078, 2079, 2080, 2081, 2082, 2083])
    );
    let refused = call(&mut server, "coverage.describe", &json!({"at": 1}));
    assert_eq!(refused["isError"], true);
    assert_eq!(refused["structuredContent"]["field"], "arguments.at");
}

#[test]
fn a_chart_request_answers_its_charts_and_a_row_a_chart_of_each_table_asked() {
    let mut server = Server::new(Engine::Builtin);
    let (name, request) = examples()
        .into_iter()
        .find(|(name, _)| *name == "chart.found")
        .unwrap();
    let result = call(
        &mut server,
        name,
        &json!({"request": request, "detail": "full"}),
    );
    let value = &result["structuredContent"]["value"];
    assert_eq!(value["charts"].as_array().unwrap().len(), 2);
    for asked in ["fortitudes", "lots", "kp", "varsha"] {
        assert_eq!(value[asked].as_array().unwrap().len(), 2, "{asked}");
    }
    assert_eq!(value["western"]["antiscia"].as_array().unwrap().len(), 2);
    assert_eq!(value["gochar"], json!([]));
    let input_hash = &result["structuredContent"]["provenance"]["input_hash"];
    assert!(input_hash.is_string(), "{input_hash}");
}

#[test]
fn a_days_request_answers_its_days_and_each_section_sealed_as_the_boundary_seals_it() {
    let mut server = Server::new(Engine::Builtin);
    let (name, request) = examples()
        .into_iter()
        .find(|(name, _)| *name == "almanac.days")
        .unwrap();
    let result = call(
        &mut server,
        name,
        &json!({"request": request, "detail": "full"}),
    );
    let value = &result["structuredContent"]["value"];
    assert_eq!(value["days"].as_array().unwrap().len(), 3);
    assert_eq!(value["dayHashes"].as_array().unwrap().len(), 3);
    for section in [
        "muhurta",
        "festivals",
        "years",
        "eclipses",
        "nepalSambat",
        "sky",
    ] {
        let hash = &value[section]["provenance"]["content_hash"];
        assert!(hash.is_string(), "{section}: {hash}");
    }
    // A section not asked is left out rather than answered empty.
    let mut plain = request.clone();
    for asked in [
        "muhurta",
        "festivals",
        "years",
        "eclipses",
        "nepalSambat",
        "sky",
    ] {
        plain.as_object_mut().unwrap().remove(asked);
    }
    let result = call(
        &mut server,
        name,
        &json!({"request": plain, "detail": "full"}),
    );
    let keys: Vec<&String> = result["structuredContent"]["value"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(keys, ["days", "dayHashes"]);
}

/// SR-106 through the tool: an eclipse greatest below the horizon answers
/// the largest phase the place sees beside the geometric one, and why.
#[test]
fn a_days_request_answers_the_largest_phase_of_an_eclipse_seen() {
    let mut server = Server::new(Engine::Builtin);
    let request = json!({"first": {"year": 2022, "month": 10, "day": 25},
        "last": {"year": 2022, "month": 10, "day": 25},
        "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
        "utcOffsetSeconds": 20700, "eclipses": true});
    let result = call(
        &mut server,
        "almanac.days",
        &json!({"request": request, "detail": "full"}),
    );
    let here = &result["structuredContent"]["value"]["eclipses"]["value"]["solar"][0]["here"];
    assert!(
        here["maximum"]["altitudeDeg"].as_f64().unwrap() < -5.0,
        "{here}"
    );
    let largest = &here["seenMaximum"];
    assert_eq!(largest["why"], json!("SETTING"));
    assert_eq!(largest["moment"]["at"], here["seen"]["to"]);
    let magnitude = largest["magnitude"].as_f64().unwrap();
    assert!((magnitude - 0.376).abs() < 0.002, "{magnitude}");
}

#[test]
fn a_days_request_states_delta_t_and_each_days_band_from_it() {
    // SR-104: the provenance states the Delta T used and its uncertainty,
    // and a day asked for its band carries it, a limb's end taking on the
    // whole of Delta T's uncertainty.
    let mut server = Server::new(Engine::Builtin);
    let result = call(
        &mut server,
        "almanac.days",
        &json!({"request": {"first": {"year": 2100, "month": 6, "day": 1},
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "utcOffsetSeconds": 20700,
            "uncertainty": true}, "detail": "full"}),
    );
    let content = &result["structuredContent"];
    let time = &content["provenance"]["time"];
    assert!(time["delta_t_seconds"].as_f64().unwrap() > 70.0, "{time}");
    assert_eq!(time["delta_t_band"], "HUBER_2000", "{time}");
    let band = &content["value"]["days"][0]["uncertainty"];
    assert_eq!(band["band"], "HUBER_2000", "{band}");
    // The first day's noon and its window's middle are hours apart, so
    // the two agree to far under a millisecond.
    let (limbs, stamped) = (
        band["limbs_seconds"].as_f64().unwrap(),
        time["uncertainty_seconds"].as_f64().unwrap(),
    );
    assert!(
        limbs > 20.0 && (limbs - stamped).abs() < 1e-3,
        "{limbs} {stamped}"
    );
}

#[test]
fn a_civil_time_resolves_and_reads_back_on_the_same_clock() {
    let mut server = Server::new(Engine::None);
    let resolved = call(
        &mut server,
        "time.resolve",
        &json!({"request": {"date": {"year": 1990, "month": 4, "day": 5},
            "time": {"hour": 4, "minute": 30, "second": 0},
            "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}}),
    );
    let resolved = &resolved["structuredContent"]["value"];
    assert_eq!(resolved["zone"]["offset"], json!(20700));
    let back = call(
        &mut server,
        "time.civil",
        &json!({"request": {"instant": resolved["instant"],
            "zone": {"kind": "IANA", "zone": "Asia/Kathmandu"}}}),
    );
    // The date and the time read back; the era is a view the reading
    // adds, which a date as given does not carry.
    let civil = &back["structuredContent"]["value"]["civil"];
    for part in ["calendar", "year", "month", "day"] {
        assert_eq!(
            civil["date"][part], resolved["civil"]["date"][part],
            "{part}"
        );
    }
    assert_eq!(civil["time"], resolved["civil"]["time"]);
    let converted = call(
        &mut server,
        "calendar.convert",
        &json!({"request": {"date": {"year": 2026, "month": 10, "day": 10},
            "into": "BIKRAM_SAMBAT"}}),
    );
    assert_eq!(
        converted["structuredContent"]["value"]["weekday"],
        json!("SATURDAY")
    );
}

/// Every tool the server lists, by name.
fn listed(server: &mut Server) -> Vec<Value> {
    let reply = server
        .handle(
            &json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {
                "_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}}}})
            .to_string(),
        )
        .unwrap();
    let reply: Value = serde_json::from_str(&reply).unwrap();
    reply["result"]["tools"].as_array().unwrap().clone()
}

/// That `instance` holds to `schema`, a whole JSON Schema 2020-12.
fn holds(schema: &Value, instance: &Value) -> Result<(), String> {
    let mut schemas = boon::Schemas::new();
    let mut compiler = boon::Compiler::new();
    compiler
        .add_resource("urn:teistro:tool", schema.clone())
        .map_err(|error| format!("{error:#}"))?;
    let index = compiler
        .compile("urn:teistro:tool", &mut schemas)
        .map_err(|error| format!("the schema does not compile: {error:#}"))?;
    schemas
        .validate(instance, index)
        .map_err(|error| format!("{error:#}"))
}

/// The deep examples (`crates/sdk/tests/deep-requests.json`, generated by
/// `cargo xtask gen ffi`), which the bindings read and write back, are
/// requests the schema describes: every field written and a catalogue
/// member wherever one stands. Their values need not make sense together,
/// so they are held to the schema rather than answered.
#[test]
fn every_deep_example_holds_to_its_tools_schema() {
    let mut server = Server::new(Engine::Builtin).with_detail(Detail::Full);
    let tools = listed(&mut server);
    let deep: Vec<Value> =
        serde_json::from_str(include_str!("../../sdk/tests/deep-requests.json")).unwrap();
    let typed = examples()
        .iter()
        .filter(|(name, _)| !asks_an_engine(name))
        .count();
    assert_eq!(deep.len(), typed, "a deep example for every typed request");
    for example in deep {
        let name = example["record"].as_str().unwrap();
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        holds(
            &tool["inputSchema"],
            &json!({"request": example["request"]}),
        )
        .unwrap_or_else(|why| panic!("{name}'s deep example: {why}"));
    }
}

/// The first field of an answer's value, the first item's where it is a
/// list: a path every answer of the record's could carry. None for an
/// answer with no fields (a text, an empty list).
fn first_field(value: &Value) -> Option<String> {
    match value {
        Value::Object(fields) => fields.keys().next().cloned(),
        Value::Array(items) => items.first().and_then(first_field),
        _ => None,
    }
}

/// **A caller's mask** (C1260): every tool answers the field a call names
/// as the façade's mask over its full answer selects it, and the masked
/// envelope holds to the tool's own `outputSchema`.
#[test]
fn every_tool_answers_a_mask_as_the_facade_does() {
    let mut server = Server::new(Engine::Builtin)
        .with_detail(Detail::Full)
        .with_geo(geo());
    let tools = listed(&mut server);
    let context = Context::builder()
        .ephemeris([Ephemeris::Builtin])
        .geo(geo())
        .build()
        .unwrap();
    for (name, request) in examples() {
        if asks_an_engine(name) {
            continue;
        }
        let record = teistro::records::record(name).unwrap();
        let full = record.answer(&context, &request.to_string()).unwrap();
        let Some(path) = first_field(&full.value) else {
            continue;
        };
        let mask = record.fields([path.as_str()]).unwrap();
        let expected = record.fields_of(full, &mask).unwrap().envelope().unwrap();
        let result = call(
            &mut server,
            name,
            &json!({"request": request, "fields": [path]}),
        );
        assert_eq!(result["isError"], false, "{name}: {result}");
        assert_eq!(result["structuredContent"], expected, "{name}");
        let tool = tools.iter().find(|tool| tool["name"] == name).unwrap();
        if let Some(output) = tool.get("outputSchema") {
            holds(output, &result["structuredContent"])
                .unwrap_or_else(|why| panic!("{name}'s masked answer: {why}"));
        }
    }
}

/// A mask is refused by the path it gets wrong, as a whole when it is no
/// list, and beside `detail: brief`, which it does not compose with.
#[test]
fn a_tool_refuses_a_mask_by_its_path() {
    let mut server = Server::new(Engine::Builtin);
    let (name, request) = examples()
        .into_iter()
        .find(|(name, _)| *name == "calendar.convert")
        .unwrap();
    for (fields, detail, field) in [
        (json!(["weekday", "date.yaer"]), None, "arguments.fields[1]"),
        (json!("weekday"), None, "arguments.fields"),
        (json!([]), None, "arguments.fields"),
        (json!(["weekday"]), Some("brief"), "arguments.fields"),
    ] {
        let mut arguments = json!({"request": request, "fields": fields});
        if let Some(detail) = detail {
            arguments["detail"] = json!(detail);
        }
        let refused = call(&mut server, name, &arguments);
        assert_eq!(refused["isError"], true, "{arguments}: {refused}");
        assert_eq!(
            refused["structuredContent"]["status"], "INVALID_ARG",
            "{refused}"
        );
        assert_eq!(refused["structuredContent"]["field"], field, "{arguments}");
    }
    // Beside `full` it is the mask over the full answer.
    let answered = call(
        &mut server,
        name,
        &json!({"request": request, "fields": ["weekday"], "detail": "full"}),
    );
    assert_eq!(
        answered["structuredContent"]["value"],
        json!({"weekday": "SATURDAY"})
    );
}

/// **What a schema says, the tool takes and answers** (P1): every
/// example's arguments hold to its tool's `inputSchema`, and its answer
/// to the `outputSchema`, over the built-in and over a loaded adapter,
/// in full and in the lean list a model reads.
#[test]
fn every_example_and_its_answer_hold_to_the_tools_schemas() {
    let (plugged, _) = over_the_test_adapter();
    let mut plugged = plugged.with_detail(Detail::Full);
    let mut builtin = Server::new(Engine::Builtin)
        .with_detail(Detail::Full)
        .with_geo(geo());
    let lean = listed(&mut Server::new(Engine::Builtin));
    for (name, request) in examples() {
        let server = if asks_an_engine(name) {
            &mut plugged
        } else {
            &mut builtin
        };
        let tool = listed(server)
            .into_iter()
            .find(|tool| tool["name"] == name)
            .unwrap();
        let arguments = json!({"request": request});
        holds(&tool["inputSchema"], &arguments)
            .unwrap_or_else(|why| panic!("{name}'s arguments: {why}"));
        let leaner = lean.iter().find(|tool| tool["name"] == name).unwrap();
        holds(&leaner["inputSchema"], &arguments)
            .unwrap_or_else(|why| panic!("{name}'s arguments, lean: {why}"));
        // Brief and full, each held to the one schema.
        for detail in AnswerDetail::NAMES {
            let mut arguments = arguments.clone();
            arguments["detail"] = json!(detail);
            holds(&tool["inputSchema"], &arguments)
                .unwrap_or_else(|why| panic!("{name}'s arguments at {detail}: {why}"));
            let result = call(server, name, &arguments);
            assert_eq!(result["isError"], false, "{name}: {result}");
            if let Some(output) = tool.get("outputSchema") {
                holds(output, &result["structuredContent"])
                    .unwrap_or_else(|why| panic!("{name}'s answer at {detail}: {why}"));
            }
        }
    }
}

/// Every tool states its answer and its record, every part of the record
/// included: a part whose reader reads no single type says so in its
/// schema, and none is left.
#[test]
fn every_tool_states_its_schemas_and_the_unstated_parts_are_exactly_these() {
    let tools = listed(&mut Server::new(Engine::Builtin).with_detail(Detail::Full));
    let mut unstated: Vec<String> = Vec::new();
    for tool in &tools {
        let name = tool["name"].as_str().unwrap();
        if not_a_record(name) {
            continue;
        }
        assert!(
            tool.get("outputSchema").is_some(),
            "{name} states no answer"
        );
        let request = &tool["inputSchema"]["properties"]["request"];
        assert!(
            request.get("$ref").is_some() || request.get("properties").is_some(),
            "{name} states no record: {request}"
        );
        let text = tool["inputSchema"].to_string();
        for (at, _) in text.match_indices(": its schema is not stated yet") {
            let named = &text[..at];
            let start = named.rfind("The `").unwrap() + "The `".len();
            let end = named[start..].find('`').unwrap() + start;
            unstated.push(format!("{name}:{}", &named[start..end]));
        }
    }
    assert_eq!(unstated, Vec::<String>::new());
}

/// A description is the doc comment without its Rust examples: every one
/// in the full list is already what dropping them would leave, though
/// the types' doc comments carry doctests.
#[test]
fn no_schema_carries_a_doctest() {
    fn walk(value: &Value, tool: &str) {
        match value {
            Value::Object(fields) => {
                for (key, inner) in fields {
                    if let ("description", Value::String(text)) = (key.as_str(), inner) {
                        assert_eq!(*text, without_rust_examples(text), "{tool}");
                    }
                    walk(inner, tool);
                }
            }
            Value::Array(items) => items.iter().for_each(|item| walk(item, tool)),
            _ => {}
        }
    }
    let tools = listed(&mut Server::new(Engine::Builtin).with_detail(Detail::Full));
    for tool in &tools {
        walk(tool, tool["name"].as_str().unwrap());
    }
}

/// **What a chart record's reader takes, `chart.found`'s schema takes**
/// (P1, "never stricter than the reader"): each record by its name, at
/// the least its reader needs and, where the record has more to say, in
/// full, read by the record's own reader and held to the tool's schema.
#[test]
fn every_chart_record_the_reader_takes_the_schema_takes() {
    use teistro::quantity::{Altitude, JulianDay, Latitude, Longitude, Place, Utc};
    use teistro::{ChartRecords, Partner, UtcOffset};

    let partner = serde_json::to_value(Partner {
        instant: JulianDay::<Utc>::try_new(2_447_892.5).unwrap(),
        place: Place::new(
            Latitude::literal(27.7172),
            Longitude::literal(85.324),
            Altitude::literal(1400.0),
        ),
        utc_offset: Some(UtcOffset::try_from_seconds(20_700).unwrap()),
        zone: None,
    })
    .unwrap();
    let least = |name: &str| match name {
        "hits" | "sadeSati" => json!({"from": 2_460_676.5, "to": 2_460_680.5}),
        "perfection" => json!({"querent": "VENUS", "quesited": "MARS"}),
        "synastry" => json!({"partner": partner}),
        "matching" => json!({"partner": partner, "partnerRole": "BRIDE"}),
        "varsha" | "tithiPravesha" => json!({"through": 1}),
        "masaPravesha" => json!({"year": 1}),
        "progressions" => json!({"at": 2_460_676.5}),
        "harmonic" => json!({"number": 5}),
        "gochar" | "sarvatobhadra" => json!({"instants": [2_460_676.5]}),
        _ => json!({}),
    };
    let full = [
        (
            "synastry",
            json!({"partner": partner, "davison": true, "lagna": false}),
        ),
        (
            "matching",
            json!({"partner": partner, "partnerRole": "GROOM"}),
        ),
        (
            "varsha",
            json!({"through": 2, "place": "birth", "matters": [1, 7], "sahams": "all"}),
        ),
        ("theme", json!({"extends": "DARK", "style": {}})),
        ("interpret", json!({"placements": true})),
        ("kp", json!({"clock": 20_700})),
        (
            "sarvatobhadra",
            json!({
                "instants": [2_460_676.5],
                "name": {"letter": "र", "vowel": "A"},
                "motion": {"GIVEN": ["MEAN", "FAST", "MEAN", "MEAN", "RETROGRADE"]},
                "rules": {"front": "EVERY_CELL", "sight": "ALL_THREE", "corner": "OUTER_VOWEL"},
            }),
        ),
        (
            "tithiPravesha",
            json!({"through": 2, "rule": "NEAREST_RETURN"}),
        ),
        (
            "dossier",
            json!({"sections": ["GRAHAS", "SHADBALA"], "dashaDepth": 2, "at": 2_460_676.5}),
        ),
        (
            "masaPravesha",
            json!({"year": 2, "month": 3, "reading": "TROPICAL"}),
        ),
        (
            "masaPravesha",
            json!({"year": 2, "place": "birth", "masesha": {"reading": "LAGNA_LORD", "muntha": "NATAL_DEGREE"}}),
        ),
        (
            "westernConfigurations",
            json!({"aspects": ["TRINE", "SQUARE"], "orbs": {"model": "LEO"}, "stelliumLeast": 4}),
        ),
    ];
    let mut server = Server::new(Engine::Builtin).with_detail(Detail::Full);
    let tool = listed(&mut server)
        .into_iter()
        .find(|tool| tool["name"] == "chart.found")
        .unwrap();
    let records = ChartRecords::NAMES
        .iter()
        .map(|name| (*name, least(name)))
        .chain(full);
    for (name, record) in records {
        ChartRecords::default()
            .read(name, &record.to_string())
            .unwrap_or_else(|why| panic!("{name}'s reader refuses {record}: {why}"));
        let mut request = examples()[0].1.clone();
        request[name] = record.clone();
        holds(&tool["inputSchema"], &json!({"request": request}))
            .unwrap_or_else(|why| panic!("{name}: the reader takes {record}, the schema: {why}"));
        let part = call(
            &mut server,
            "schema.describe",
            &json!({"tool": "chart.found", "part": name}),
        );
        holds(&part["structuredContent"]["schema"], &record)
            .unwrap_or_else(|why| panic!("{name}: the reader takes {record}, its part: {why}"));
    }
}

/// **A lean list is one a model can read** (P1): no answer schema, each
/// record a request carries by name one line naming `schema.describe`,
/// every definition kept reached, and the whole a small fraction of the
/// full list.
/// Names schemars falls back to or that say nothing of what they name:
/// a model reads them in the tool list, and a generated binding would
/// make each a public type.
const GENERIC: [&str; 11] = [
    "Asked", "Group", "Map", "Native", "Options", "Place", "Rate", "Rule", "Rules", "Source",
    "Term",
];

/// **Every schema definition names its own type**, one type a name across
/// every tool. schemars numbers a second type of one name in the order it
/// visits them (`Outcome2`), so a record added anywhere could rename
/// another, and a generator over every tool at once would number two
/// tools' types of one name; each such type is named at its source
/// (`schemars(rename = …)`), as is each generic one.
#[test]
fn every_schema_definition_names_its_own_type() {
    let tools = listed(&mut Server::new(Engine::Builtin).with_detail(Detail::Full));
    let mut wrong = std::collections::BTreeSet::new();
    for side in ["inputSchema", "outputSchema"] {
        // One name, one type across every tool, as one generator over all
        // of them would need: a second definition under a name is a type
        // the generator would number.
        let mut first: std::collections::BTreeMap<&str, (&Value, &Value)> =
            std::collections::BTreeMap::new();
        for tool in &tools {
            let Some(defs) = tool[side]["$defs"].as_object() else {
                continue;
            };
            for (name, def) in defs {
                if name.ends_with(|c: char| c.is_ascii_digit()) || GENERIC.contains(&name.as_str())
                {
                    wrong.insert(format!("{} {side}: {name}", tool["name"]));
                }
                let (seen, by) = *first.entry(name).or_insert((def, &tool["name"]));
                if seen != def {
                    wrong.insert(format!("{side}: {name} in {by} and {}", tool["name"]));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "name each at its type with `#[cfg_attr(feature = \"schema\", schemars(rename = \"…\"))]`: {wrong:#?}"
    );
}

#[test]
fn the_lean_list_names_each_part_and_keeps_only_what_it_reaches() {
    let lean = listed(&mut Server::new(Engine::Builtin));
    let full = listed(&mut Server::new(Engine::Builtin).with_detail(Detail::Full));
    for tool in &lean {
        let name = tool["name"].as_str().unwrap();
        assert!(
            tool.get("outputSchema").is_none(),
            "{name} lists its answer"
        );
        let schema = &tool["inputSchema"];
        let text = schema.to_string();
        for (defined, _) in schema["$defs"].as_object().into_iter().flatten() {
            assert!(
                text.contains(&format!("\"#/$defs/{defined}\"")),
                "{name} keeps `{defined}`, which nothing reaches"
            );
        }
    }
    let found = lean
        .iter()
        .find(|tool| tool["name"] == "chart.found")
        .unwrap();
    for part in ["kp", "place"] {
        let named = &found["inputSchema"]["properties"]["request"]["properties"][part];
        assert!(
            named["description"]
                .as_str()
                .unwrap()
                .contains("schema.describe"),
            "{named}"
        );
    }
    assert!(
        !found["inputSchema"].to_string().contains("ResolvedPlace"),
        "the lean chart.found states the place it names"
    );
    // The festival rule language is a part wherever a request carries it,
    // and no lean tool states it: it was about 400 KB of an 834 KB list.
    for tool in &lean {
        assert!(
            !tool["inputSchema"].to_string().contains("\"DatedRule\""),
            "{} states the festival rule language",
            tool["name"]
        );
    }
    let size = |tools: &[Value]| Value::Array(tools.to_vec()).to_string().len();
    let (lean, full) = (size(&lean), size(&full));
    assert!(lean * 4 < full, "lean {lean} bytes, full {full}");
}

/// **`schema.describe` answers what the full list states** (P1), and
/// refuses a tool or a part by the field that names it.
#[test]
fn schema_describe_answers_the_full_schemas_and_refuses_by_field() {
    let mut server = Server::new(Engine::Builtin);
    let full = listed(&mut Server::new(Engine::Builtin).with_detail(Detail::Full));
    for tool in full
        .iter()
        .filter(|tool| !not_a_record(tool["name"].as_str().unwrap()))
    {
        let name = &tool["name"];
        let described = call(&mut server, "schema.describe", &json!({"tool": name}));
        assert_eq!(described["isError"], false, "{name}: {described}");
        let described = &described["structuredContent"];
        assert_eq!(described["input"], tool["inputSchema"], "{name}");
        assert_eq!(described["output"], tool["outputSchema"], "{name}");
    }
    for (arguments, field) in [
        (json!({}), "arguments.tool"),
        (json!({"tool": "chart.nothing"}), "arguments.tool"),
        (
            json!({"tool": "chart.found", "part": "nothing"}),
            "arguments.part",
        ),
        (
            json!({"tool": "matching.naam", "part": "kp"}),
            "arguments.part",
        ),
        (json!({"tool": "chart.found", "part": 1}), "arguments.part"),
        (json!({"tool": "chart.found", "also": 1}), "arguments.also"),
    ] {
        let refused = call(&mut server, "schema.describe", &arguments);
        assert_eq!(refused["isError"], true, "{arguments}: {refused}");
        assert_eq!(
            refused["structuredContent"]["field"], field,
            "{arguments}: {refused}"
        );
    }
}

#[test]
fn two_reckonings_compare_with_a_reason_on_every_row() {
    // `almanac.disagreements` under the server's context and the one
    // `other` names (`03-design/setup-disagreements.md` §7): each month,
    // day and festival row says why and the minutes it turned on. The
    // other takes its sunrise twelve degrees down under one profile whose
    // day begins at sunrise, so a day that differs differs by its sunrise.
    let mut server = Server::new(Engine::Builtin);
    let range = json!({"first": {"year": 2025, "month": 11, "day": 1},
                       "last": {"year": 2025, "month": 12, "day": 31},
                       "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400,
                       "utcOffsetSeconds": 20_700, "festivals": {"rules": "NEPAL"}});
    let found = call(
        &mut server,
        "almanac.disagreements",
        &json!({"request": range, "profile": "nepali-drik",
                "other": {"profile": "nepali-drik",
                          "settings": {"day": {"sunrise": {"kind": "CUSTOM", "altitude_deg": -12.0}}}}}),
    );
    assert_eq!(found["isError"], false, "{found}");
    let value = &found["structuredContent"]["value"];
    let days = &value["days"]["value"];
    assert!(days["months"].is_array());
    let reasons = [
        "MONTH_DECISION",
        "LIMB_AT_SUNRISE",
        "SUNRISE",
        "MODEL",
        "RULE",
    ];
    let rows = days["days"].as_array().unwrap();
    assert!(!rows.is_empty(), "the two sunrises part somewhere: {days}");
    for row in rows {
        for limb in ["tithi", "nakshatra", "yoga", "karana"] {
            if row[limb].is_object() {
                assert_eq!(row[limb]["reason"], "SUNRISE", "{row}");
                assert!(row[limb]["marginMinutes"].is_number());
            }
        }
    }
    for row in value["festivals"]["value"]["observances"]
        .as_array()
        .unwrap()
    {
        assert!(reasons.contains(&row["reason"].as_str().unwrap()));
    }
    let alone = call(
        &mut server,
        "almanac.disagreements",
        &json!({"request": range}),
    );
    let value = &alone["structuredContent"]["value"];
    assert_eq!(
        value["days"]["value"]["days"],
        json!([]),
        "one context agrees with itself"
    );
    assert_eq!(value["days"]["value"]["months"], json!([]));
}

#[test]
fn a_comparison_names_the_context_it_is_compared_with() {
    // `chart.disagreements` reads one more argument than other records:
    // the context the second chart is founded under, by the same three
    // arguments (`03-design/chart-disagreements.md` §3).
    let mut server = Server::new(Engine::Builtin);
    let birth = json!({"first": {"instant": 2_447_000.25, "latitudeDeg": 27.7172,
                                 "longitudeDeg": 85.324, "utcOffsetSeconds": 20_700}});
    let tools = server
        .handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {
            "_meta": {"io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {}}}})
            .to_string())
        .unwrap();
    let tools: Value = serde_json::from_str(&tools).unwrap();
    let input = |name: &str| {
        tools["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == name)
            .map(|tool| tool["inputSchema"]["properties"].clone())
            .unwrap()
    };
    assert!(input("chart.disagreements")["other"].is_object());
    assert!(
        input("chart.found").get("other").is_none(),
        "only a comparison names another"
    );

    let kp = call(
        &mut server,
        "chart.disagreements",
        &json!({"request": birth, "other": {"profile": "kp-default"}}),
    );
    assert_eq!(kp["isError"], false, "{kp}");
    assert_eq!(
        kp["structuredContent"]["value"]["otherProfile"],
        "kp-default"
    );
    let alone = call(
        &mut server,
        "chart.disagreements",
        &json!({"request": birth}),
    );
    let value = &alone["structuredContent"]["value"];
    assert_eq!(value["otherProfile"], teistro::settings::DEFAULT_PROFILE);
    assert_eq!(
        value["lagna"],
        Value::Null,
        "one context agrees with itself"
    );

    for (other, field) in [
        (json!({"profile": 7}), "arguments.other.profile"),
        (json!({"request": {}}), "arguments.other.request"),
        (json!("kp-default"), "arguments.other"),
        (
            json!({"profile": "no-such-profile"}),
            "arguments.other.profile",
        ),
    ] {
        let refused = call(
            &mut server,
            "chart.disagreements",
            &json!({"request": birth, "other": other}),
        );
        assert_eq!(refused["isError"], true, "{other}");
        assert_eq!(refused["structuredContent"]["field"], field, "{other}");
    }
    let refused = call(
        &mut server,
        "chart.found",
        &json!({"request": {}, "other": {"profile": "kp-default"}}),
    );
    assert_eq!(
        refused["isError"], true,
        "a record that compares nothing has no `other`"
    );
}
