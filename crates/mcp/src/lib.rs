//! The Teistro SDK as tools an agent calls: a Model Context Protocol
//! server answering every record entry point of the Rust façade
//! (`03-design/mcp-server.md`).
//!
//! The server is **dual-era** (D1). A request carrying the modern
//! revision's `_meta` (`io.modelcontextprotocol/protocolVersion` naming
//! [`MODERN`]) is served statelessly; `initialize` selects the handshake
//! revision, [`LEGACY`], for the rest of the process. Either way a tool is
//! a record the façade already reads (D3), answered as the envelope the
//! bindings read (D4) under the profile, settings and locale the call
//! names (D5), and a refusal is a tool error naming its field (D7).
//!
//! [`Server::handle`] takes one JSON-RPC message and gives the reply, so
//! the transport is the caller's: the binary speaks stdio, and the same
//! server answers any transport that delivers a message at a time.
//!
//! ```
//! use teistro_mcp::{Engine, Server};
//!
//! let mut server = Server::new(Engine::None);
//! let reply = server
//!     .handle(r#"{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":{
//!         "io.modelcontextprotocol/protocolVersion":"2026-07-28",
//!         "io.modelcontextprotocol/clientCapabilities":{}}}}"#)
//!     .expect("a request is answered");
//! assert!(reply.contains(r#""supportedVersions":["2026-07-28","2025-11-25"]"#));
//! ```

#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{Map, Value, json};
use teistro::records::Record;
use teistro::{Context, Ephemeris, Error, Loaded};
use teistro_core::envelope::{Hash, canonical_json};
use teistro_core::settings::DEFAULT_PROFILE;
use teistro_core::strict;
use teistro_port_ephemeris::EphemerisProvider;
#[cfg(not(target_family = "wasm"))]
pub use teistro_port_ephemeris::load::Adapter;
use teistro_port_ephemeris::native::NativeFunction;

mod completion;
mod elicit;
#[cfg(not(target_family = "wasm"))]
pub mod http;
mod limits;
mod prompts;
mod resources;
mod schemas;
mod tasks;
mod tool;
mod tools;
mod watch;

pub use limits::Limits;
pub use schemas::Detail;
/// How much of its answer a record tool answers: the SDK's
/// [`teistro::records::Detail`].
pub use teistro::records::Detail as AnswerDetail;
pub use tool::{Call, Handler, Tool};
pub use watch::{Interrupt, Notify};

/// The stateless revision the server speaks.
///
/// ```
/// # use serde_json::{Value, json};
/// # use teistro_mcp::{Engine, Server};
/// #
/// # // One request under the stateless revision, its reply read back.
/// # fn ask(server: &mut Server, method: &str, mut params: Value) -> Value {
/// #     params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
/// #                               "io.modelcontextprotocol/clientCapabilities": {} });
/// #     let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
/// #     server.handle(&message.to_string()).and_then(|reply| serde_json::from_str(&reply).ok()).unwrap_or(Value::Null)
/// # }
/// # // The tool called `name` as `tools/list` states it.
/// # fn listed(server: &mut Server, name: &str) -> Value {
/// #     let tools = ask(server, "tools/list", json!({}))["result"]["tools"].clone();
/// #     tools.as_array().and_then(|tools| tools.iter().find(|tool| tool["name"] == name).cloned()).unwrap_or(Value::Null)
/// # }
///
/// use teistro_mcp::MODERN;
///
/// // A request naming the revision in its `_meta` is answered statelessly.
/// let mut server = Server::new(Engine::None);
/// assert_eq!(ask(&mut server, "ping", json!({}))["result"], json!({}));
/// assert_eq!(MODERN, "2026-07-28");
/// ```
pub const MODERN: &str = "2026-07-28";
/// The handshake revision the server speaks after `initialize`.
///
/// ```
/// use serde_json::{Value, json};
/// use teistro_mcp::{Engine, LEGACY, Server};
///
/// // `initialize` chooses the handshake revision for the process.
/// let mut server = Server::new(Engine::None);
/// let hello = json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
///     "protocolVersion": LEGACY, "capabilities": {}, "clientInfo": { "name": "acme", "version": "1" } } });
/// let reply: Value = serde_json::from_str(&server.handle(&hello.to_string()).ok_or("answered")?)?;
/// assert_eq!(reply["result"]["protocolVersion"], LEGACY);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub const LEGACY: &str = "2025-11-25";
/// How long a call is waited on before it is handed back as a task, unless
/// the operator says otherwise ([`Server::with_task_patience`]).
///
/// ```
/// use std::time::Duration;
/// use teistro_mcp::TASK_PATIENCE;
///
/// assert_eq!(TASK_PATIENCE, Duration::from_secs(2));
/// ```
pub const TASK_PATIENCE: Duration = tasks::PATIENCE;
/// Every revision the server speaks, newest first.
///
/// ```
/// use teistro_mcp::{LEGACY, MODERN, SUPPORTED};
///
/// // Newest first.
/// assert_eq!(SUPPORTED, [MODERN, LEGACY]);
/// ```
pub const SUPPORTED: [&str; 2] = [MODERN, LEGACY];

const VERSION_META: &str = "io.modelcontextprotocol/protocolVersion";
const SERVER_INFO_META: &str = "io.modelcontextprotocol/serverInfo";
const CAPABILITIES_META: &str = "io.modelcontextprotocol/clientCapabilities";
/// Where a request carries the token its progress is reported under.
const PROGRESS_META: &str = "progressToken";
const SUBSCRIPTION_META: &str = "io.modelcontextprotocol/subscriptionId";

/// How long a client may keep a list or a resource: each changes only with the
/// binary, so a day.
const TTL_MS: u64 = 86_400_000;

/// The derived contexts kept, the least recently used let go first. A
/// derived context is a scope's settings resolved over the server's one
/// opened base and its locale state copied, which is what a call would
/// otherwise pay each time; an agent asks under a handful of settings, so
/// a small bound keeps every one it uses.
const CONTEXTS: usize = 16;

const PARSE_ERROR: i64 = -32_700;
const INVALID_REQUEST: i64 = -32_600;
const METHOD_NOT_FOUND: i64 = -32_601;
const INVALID_PARAMS: i64 = -32_602;
const UNSUPPORTED_VERSION: i64 = -32_022;
/// What the handshake revision answered for a resource it does not
/// have; the stateless revision answers [`INVALID_PARAMS`].
const RESOURCE_NOT_FOUND: i64 = -32_002;

const INSTRUCTIONS: &str = "Every tool computes; nothing is recalled. An answer is \
`{value, provenance}`: the provenance names the settings hash, the input hash and every \
convention applied, so a number quoted from it can be reproduced. Each call names its own \
`profile`, `settings` (a patch over the profile) and `locale`; `settings.describe` answers \
the profiles and every setting with its documentation. A refusal is a tool error naming the \
field, the accepted range and a hint: fix that field and call again.";

/// The ephemeris every context computes with, chosen on the server's
/// command line and never by a tool argument (D6).
///
/// ```
/// # use serde_json::{Value, json};
/// # use teistro_mcp::{Engine, Server};
/// #
/// # // One request under the stateless revision, its reply read back.
/// # fn ask(server: &mut Server, method: &str, mut params: Value) -> Value {
/// #     params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
/// #                               "io.modelcontextprotocol/clientCapabilities": {} });
/// #     let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
/// #     server.handle(&message.to_string()).and_then(|reply| serde_json::from_str(&reply).ok()).unwrap_or(Value::Null)
/// # }
/// # // The tool called `name` as `tools/list` states it.
/// # fn listed(server: &mut Server, name: &str) -> Value {
/// #     let tools = ask(server, "tools/list", json!({}))["result"]["tools"].clone();
/// #     tools.as_array().and_then(|tools| tools.iter().find(|tool| tool["name"] == name).cloned()).unwrap_or(Value::Null)
/// # }
///
/// // With no ephemeris, numerology still answers.
/// let mut server = Server::new(Engine::None);
/// let reply = ask(&mut server, "tools/call", json!({ "name": "numerology.profile", "arguments": { "request":
///     { "name": "Henry Elder", "date": { "year": 1872, "month": 1, "day": 17 } } } }));
/// assert_eq!(reply["result"]["isError"], false, "{reply}");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Engine {
    /// The analytic ephemeris the SDK carries.
    Builtin,
    /// The Surya Siddhanta's own astronomy.
    SuryaSiddhanta,
    /// None: calendars and numerology answer, a position refuses.
    None,
}

impl Engine {
    /// The names [`Engine::from_name`] reads, as every binding names them.
    ///
    /// ```
    /// use teistro_mcp::Engine;
    ///
    /// assert!(Engine::NAMES.iter().all(|name| Engine::from_name(name).is_some()));
    /// ```
    pub const NAMES: [&'static str; 3] = ["BUILTIN", "SURYA_SIDDHANTA", "NONE"];

    /// The engine called `name`.
    ///
    /// ```
    /// use teistro_mcp::Engine;
    ///
    /// assert_eq!(Engine::from_name("SURYA_SIDDHANTA"), Some(Engine::SuryaSiddhanta));
    /// // As the bindings spell it, and no other way.
    /// assert_eq!(Engine::from_name("builtin"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Engine> {
        match name {
            "BUILTIN" => Some(Engine::Builtin),
            "SURYA_SIDDHANTA" => Some(Engine::SuryaSiddhanta),
            "NONE" => Some(Engine::None),
            _ => None,
        }
    }

    fn entry(self) -> Ephemeris {
        match self {
            Engine::Builtin => Ephemeris::Builtin,
            Engine::SuryaSiddhanta => Ephemeris::SuryaSiddhanta,
            Engine::None => Ephemeris::None,
        }
    }
}

/// Which revision a request is answered under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Era {
    Modern,
    Legacy,
}

/// A failure of the protocol itself, answered as a JSON-RPC error.
#[derive(Debug)]
struct Fault {
    code: i64,
    message: String,
    data: Option<Value>,
}

/// The reply to a message the strict reader refused: not JSON, answered
/// with a null id; or a key given twice, answered under the id a lenient
/// reading finds (none for a notification) and naming the key's path.
fn unreadable(message: &[u8], twice: Option<&Error>) -> Option<(String, Option<i64>)> {
    let lenient = match serde_json::from_slice::<Value>(message) {
        Ok(lenient) => lenient,
        Err(why) => {
            return Some(coded(
                &Value::Null,
                &Fault::new(PARSE_ERROR, format!("the message is not JSON: {why}")),
            ));
        }
    };
    let field = twice.and_then(Error::field).unwrap_or_default();
    let code = if field.starts_with("params") {
        INVALID_PARAMS
    } else {
        INVALID_REQUEST
    };
    let fault = Fault {
        code,
        message: format!("`{field}` is given twice; give each key once"),
        data: Some(json!({ "field": field })),
    };
    match lenient.get("id") {
        Some(id) => Some(coded(id, &fault)),
        None if lenient.get("method").is_some() => None,
        None => Some(coded(&Value::Null, &fault)),
    }
}

impl Fault {
    fn new(code: i64, message: impl Into<String>) -> Fault {
        Fault {
            code,
            message: message.into(),
            data: None,
        }
    }
}

/// What a context is derived from: the profile, the SHA-256 of the
/// canonical settings patch (none where the call named none) and the
/// locale tag, empty where the call named none.
type ContextKey = (String, Option<Hash>, String);

/// The key the contexts a call's scope names are kept under.
fn context_key(asked: &tools::Arguments) -> ContextKey {
    (
        asked
            .profile
            .clone()
            .unwrap_or_else(|| DEFAULT_PROFILE.to_owned()),
        asked
            .settings
            .as_deref()
            .map(|patch| Hash::of(patch.as_bytes())),
        asked.locale.clone().unwrap_or_default(),
    )
}

/// The derived contexts a server keeps, by the scope each was derived
/// for: a **least recently used** cache, so a full one lets go of the
/// scope asked longest ago rather than of every scope at once.
#[derive(Default)]
struct Contexts {
    kept: HashMap<ContextKey, (Context, u64)>,
    /// A count of every use, which orders the scopes by recency.
    clock: u64,
}

impl Contexts {
    /// The context kept for `key`, marked as used now.
    fn touch(&mut self, key: &ContextKey) -> Option<&Context> {
        self.clock += 1;
        let now = self.clock;
        self.kept.get_mut(key).map(|(context, used)| {
            *used = now;
            &*context
        })
    }

    /// The context kept for `key`, unmarked.
    fn get(&self, key: &ContextKey) -> Option<&Context> {
        self.kept.get(key).map(|(context, _)| context)
    }

    /// Keeps `context` for `key`, letting go of the least recently used
    /// scope when the cache is full.
    fn keep(&mut self, key: ContextKey, context: Context) -> &Context {
        if !self.kept.contains_key(&key) && self.kept.len() >= CONTEXTS {
            let oldest = self
                .kept
                .iter()
                .min_by_key(|(_, (_, used))| *used)
                .map(|(key, _)| key.clone());
            if let Some(oldest) = oldest {
                self.kept.remove(&oldest);
            }
        }
        self.clock += 1;
        let now = self.clock;
        match self.kept.entry(key) {
            Entry::Occupied(kept) => {
                let kept = kept.into_mut();
                *kept = (context, now);
                &kept.0
            }
            Entry::Vacant(slot) => &slot.insert((context, now)).0,
        }
    }

    fn len(&self) -> usize {
        self.kept.len()
    }

    fn clear(&mut self) {
        self.kept.clear();
    }
}

/// Opens the engine a context computes with first: one provider per
/// context, all over the one engine.
///
/// ```
/// use teistro_mcp::{Engine, OpenEngine, Server};
/// use teistro_port_ephemeris::{EphemerisProvider, TestProvider};
///
/// // One provider for each context the server builds.
/// let open: OpenEngine = Box::new(|| {
///     let provider: Box<dyn EphemerisProvider> = Box::new(TestProvider::new());
///     Ok(provider)
/// });
/// let server = Server::with_engine(Engine::Builtin, open)?;
/// # let _ = server;
/// # Ok::<(), teistro::Error>(())
/// ```
pub type OpenEngine = Box<dyn Fn() -> Result<Box<dyn EphemerisProvider>, Error> + Send + Sync>;

/// The engine ahead of the server's own, and the operations of its own
/// its manifest named when the server started: each is a tool,
/// `engine.<name>` (ADR-0030).
#[derive(Clone)]
struct Plugin {
    name: String,
    open: Arc<OpenEngine>,
    operations: Vec<NativeFunction>,
}

/// A pack loaded into every context the server builds: its bytes, and
/// what its first load reported.
#[derive(Clone)]
struct Pack {
    bytes: Arc<[u8]>,
    loaded: Loaded,
}

/// What the operator adds to every context the server builds: its own
/// layouts and dasha systems, registered, and its packs, loaded after.
#[derive(Clone, Default)]
struct Own {
    layouts: Vec<teistro::Layout>,
    dashas: Vec<teistro::DashaDefinition>,
    profiles: teistro::settings::ConsumerProfiles,
    packs: Vec<Pack>,
    zones: Option<Arc<teistro::ZonePack>>,
    geo: Option<Arc<dyn teistro::GeoProvider>>,
}

impl Own {
    /// A context built by `builder` with everything added in order: the
    /// one place the order lives.
    fn building(&self, builder: teistro::ContextBuilder) -> Result<Context, Error> {
        let builder = self
            .layouts
            .iter()
            .fold(builder, |builder, layout| builder.layout(layout.clone()));
        let builder = self.dashas.iter().fold(builder, |builder, definition| {
            builder.dasha_system(definition.clone())
        });
        let builder = if self.profiles.is_empty() {
            builder
        } else {
            builder.profiles(self.profiles.clone())
        };
        let builder = match &self.zones {
            Some(zones) => builder.zones(Arc::clone(zones)),
            None => builder,
        };
        let builder = match &self.geo {
            Some(geo) => builder.geo(Arc::clone(geo)),
            None => builder,
        };
        let context = builder.build()?;
        for pack in &self.packs {
            context.intl().load_pack(&pack.bytes)?;
        }
        Ok(context)
    }

    /// What `settings.describe` says the operator added.
    fn described(&self) -> tools::Added<'_> {
        tools::Added {
            packs: self.packs.iter().map(|pack| &pack.loaded).collect(),
            layouts: self
                .layouts
                .iter()
                .map(|layout| layout.key.as_str())
                .collect(),
            dashas: self
                .dashas
                .iter()
                .map(teistro::DashaDefinition::key)
                .collect(),
            profiles: &self.profiles,
        }
    }
}

/// The server: the engine it was started with, the adapter loaded ahead
/// of it, whether `initialize` chose the handshake revision, and the
/// contexts it has built.
///
/// The contexts are a cache and not state: no answer depends on what was
/// asked before (D5).
///
/// ```
/// # use serde_json::{Value, json};
/// # use teistro_mcp::{Engine, Server};
/// #
/// # // One request under the stateless revision, its reply read back.
/// # fn ask(server: &mut Server, method: &str, mut params: Value) -> Value {
/// #     params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
/// #                               "io.modelcontextprotocol/clientCapabilities": {} });
/// #     let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
/// #     server.handle(&message.to_string()).and_then(|reply| serde_json::from_str(&reply).ok()).unwrap_or(Value::Null)
/// # }
/// # // The tool called `name` as `tools/list` states it.
/// # fn listed(server: &mut Server, name: &str) -> Value {
/// #     let tools = ask(server, "tools/list", json!({}))["result"]["tools"].clone();
/// #     tools.as_array().and_then(|tools| tools.iter().find(|tool| tool["name"] == name).cloned()).unwrap_or(Value::Null)
/// # }
///
/// // No answer depends on what was asked before.
/// let mut server = Server::new(Engine::None);
/// let first = ask(&mut server, "tools/call", json!({ "name": "numerology.profile", "arguments": { "request":
///     { "name": "Henry Elder", "date": { "year": 1872, "month": 1, "day": 17 } } } }));
/// let again = ask(&mut server, "tools/call", json!({ "name": "numerology.profile", "arguments": { "request":
///     { "name": "Henry Elder", "date": { "year": 1872, "month": 1, "day": 17 } } } }));
/// assert_eq!(first, again);
/// ```
pub struct Server {
    engine: Engine,
    plugin: Option<Plugin>,
    legacy: bool,
    detail: Detail,
    /// The detail a record tool answers at when its call names none.
    answers: AnswerDetail,
    limits: Limits,
    /// What a transport cancels a running call through, and what the
    /// engine's watch reads.
    watch: Arc<watch::Shared>,
    /// The tasks a call becomes once it outlasts `patience` (P7): the
    /// process's, shared by every server a transport builds.
    tasks: Arc<tasks::Store>,
    /// How long a call whose client declares the tasks extension is
    /// waited on before it is handed back as a task; `None` never makes
    /// one.
    patience: Option<Duration>,
    /// The tool list, built on the first `tools/list`: it changes only
    /// with the binary and the engine, both fixed for the process.
    listed: Option<Map<String, Value>>,
    /// The layouts, dasha systems and packs every context adds.
    own: Own,
    /// The tools of the embedding program's own.
    tools: Vec<Tool>,
    /// The context every scope is derived from: the default profile over
    /// the provider, opened once, on the first call that needs one.
    base: Option<Context>,
    contexts: Contexts,
}

impl core::fmt::Debug for Server {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("Server")
            .field("engine", &self.engine)
            .field("plugin", &self.plugin.as_ref().map(|p| p.name.as_str()))
            .field("legacy", &self.legacy)
            .field("detail", &self.detail)
            .field("answers", &self.answers)
            .field("limits", &self.limits)
            .field("watch", &self.watch)
            .field("patience", &self.patience)
            .field("tasks", &self.tasks)
            .field("listed", &self.listed.is_some())
            .field("layouts", &self.own.layouts.len())
            .field("dashas", &self.own.dashas.len())
            .field("packs", &self.own.packs.len())
            .field("tools", &self.tools)
            .field("base", &self.base.is_some())
            .field("contexts", &self.contexts.len())
            .finish()
    }
}

impl Server {
    /// A server computing with `engine`.
    ///
    /// ```
    /// # use serde_json::{Value, json};
    /// # use teistro_mcp::{Engine, Server};
    /// #
    /// # // One request under the stateless revision, its reply read back.
    /// # fn ask(server: &mut Server, method: &str, mut params: Value) -> Value {
    /// #     params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
    /// #                               "io.modelcontextprotocol/clientCapabilities": {} });
    /// #     let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    /// #     server.handle(&message.to_string()).and_then(|reply| serde_json::from_str(&reply).ok()).unwrap_or(Value::Null)
    /// # }
    /// # // The tool called `name` as `tools/list` states it.
    /// # fn listed(server: &mut Server, name: &str) -> Value {
    /// #     let tools = ask(server, "tools/list", json!({}))["result"]["tools"].clone();
    /// #     tools.as_array().and_then(|tools| tools.iter().find(|tool| tool["name"] == name).cloned()).unwrap_or(Value::Null)
    /// # }
    ///
    /// let mut server = Server::new(Engine::Builtin);
    /// assert_eq!(listed(&mut server, "settings.describe")["annotations"]["readOnlyHint"], true);
    /// ```
    #[must_use]
    pub fn new(engine: Engine) -> Server {
        Server {
            engine,
            plugin: None,
            legacy: false,
            detail: Detail::Lean,
            answers: AnswerDetail::Brief,
            limits: Limits::default(),
            watch: watch::Shared::new(),
            tasks: tasks::Store::shared(),
            patience: NATIVE.then_some(TASK_PATIENCE),
            listed: None,
            own: Own::default(),
            tools: Vec::new(),
            base: None,
            contexts: Contexts::default(),
        }
    }

    /// The same server, `tool` listed and answered beside the SDK's
    /// records, in name order, under both revisions and both transports.
    /// A refusal is the tool's result with `isError`, as a record's is;
    /// the request bounds ([`Limits`]) hold for its arguments too.
    ///
    /// Call it after [`Server::with_engine`] or [`Server::with_plugin`],
    /// which build a server afresh.
    ///
    /// ```
    /// # use serde_json::{Value, json};
    /// # use teistro_mcp::{Engine, Server};
    /// #
    /// # // One request under the stateless revision, its reply read back.
    /// # fn ask(server: &mut Server, method: &str, mut params: Value) -> Value {
    /// #     params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
    /// #                               "io.modelcontextprotocol/clientCapabilities": {} });
    /// #     let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    /// #     server.handle(&message.to_string()).and_then(|reply| serde_json::from_str(&reply).ok()).unwrap_or(Value::Null)
    /// # }
    /// # // The tool called `name` as `tools/list` states it.
    /// # fn listed(server: &mut Server, name: &str) -> Value {
    /// #     let tools = ask(server, "tools/list", json!({}))["result"]["tools"].clone();
    /// #     tools.as_array().and_then(|tools| tools.iter().find(|tool| tool["name"] == name).cloned()).unwrap_or(Value::Null)
    /// # }
    /// # use teistro_mcp::Tool;
    /// #
    /// # let greet = Tool::new(
    /// #     "acme.greet",
    /// #     "Greets a querent by name.",
    /// #     json!({ "type": "object", "properties": { "name": { "type": "string" } }, "required": ["name"] }),
    /// #     |call| {
    /// #         let name: String = call.argument("name")?.unwrap_or_default();
    /// #         Ok(json!({ "greeting": format!("Namaste, {name}") }))
    /// #     },
    /// # );
    ///
    /// let mut server = Server::new(Engine::None).with_tool(greet.clone())?;
    /// let reply = ask(&mut server, "tools/call", json!({ "name": "acme.greet", "arguments": { "name": "Sita" } }));
    /// assert_eq!(reply["result"]["structuredContent"]["greeting"], "Namaste, Sita");
    /// // A name already listed is refused at registration.
    /// let twice = server.with_tool(greet).unwrap_err();
    /// assert_eq!(twice.field(), Some("tool.name"));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `INVALID_ARG` naming `tool.name` for a name outside the protocol's
    /// rules, one already listed, or one under a namespace the SDK lists
    /// tools in (`chart.`, `engine.`, …), so an SDK upgrade can never
    /// quietly shadow a program's tool; naming the schema for one that is
    /// not an object schema, or that declares a context argument of a
    /// tool in context.
    pub fn with_tool(mut self, tool: Tool) -> Result<Server, Error> {
        let detail = self.detail;
        let operations = self.plugin.as_ref().map_or(&[][..], |p| &p.operations);
        let sdk: Vec<String> = tools::list(operations, &[], detail)
            .get("tools")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|listed| listed.get("name").and_then(Value::as_str))
            .map(str::to_owned)
            .collect();
        tool.check(&sdk, &self.tools)?;
        self.tools.push(tool);
        self.listed = None;
        Ok(self)
    }

    /// The same server, `bytes` loaded into every context it builds after
    /// the packs given before it, as `sdk.intl().load_pack` loads one: its
    /// entries laid over what stands, a later pack over an earlier one,
    /// and a locale it brings one a call may name. Every answer's
    /// provenance names the packs that shaped its words.
    ///
    /// The bytes are verified now, by loading them after the packs before
    /// them, so a file that is not a pack fails the server's start rather
    /// than a call.
    ///
    /// ```
    /// # use teistro_mcp::{Engine, Server};
    /// #
    /// # // The repository's English entity names, built into a pack.
    /// # let states = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/states");
    /// # let tree = teistro::Tree::load(&states)?;
    /// # let english = tree.locales.get("en-Latn").ok_or("an English corpus")?;
    /// # let bytes = teistro::pack::build(english, "sdk.entity")?;
    ///
    /// let server = Server::new(Engine::None).with_pack(bytes)?;
    /// assert_eq!(server.packs()[0].namespaces, ["sdk.entity"]);
    /// // Bytes that are not a pack fail the start, not a call.
    /// assert!(Server::new(Engine::None).with_pack(&b"TPK1 not a pack"[..]).is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `PACK` naming `bytes`: bytes that are not a pack, a pack built for
    /// another catalogue, or one without metadata for a locale nothing
    /// loaded yet.
    pub fn with_pack(mut self, bytes: impl Into<Arc<[u8]>>) -> Result<Server, Error> {
        let bytes = bytes.into();
        let probe = self.own.building(Context::builder())?;
        let loaded = probe.intl().load_pack(&bytes)?;
        self.own.packs.push(Pack { bytes, loaded });
        // A context built before the pack would answer without it.
        self.forget();
        Ok(self)
    }

    /// A zone database every answer reads in place of the embedded one
    /// (`03-design/zone-packs.md`): the operator verifies the pack, as
    /// `ZonePack::from_signed` does, and every context shares it.
    ///
    /// ```
    /// use std::sync::Arc;
    /// use teistro::ZonePack;
    /// use teistro_mcp::{Engine, Server};
    ///
    /// let utc = jiff_tzdb::get("UTC").ok_or("a zone")?.1;
    /// let pack = ZonePack::from_bytes(&ZonePack::write("2026f", [("UTC", utc)]))?;
    /// let _server = Server::new(Engine::None).with_zones(Arc::new(pack));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn with_zones(mut self, pack: Arc<teistro::ZonePack>) -> Server {
        self.own.zones = Some(pack);
        // A context built before the pack would answer without it.
        self.forget();
        self
    }

    /// A geo provider every context resolves places through
    /// (`03-design/geo-port.md`): `geo.resolve` answers from it, and nothing
    /// else consults it.
    ///
    /// ```
    /// use std::sync::Arc;
    /// use teistro::GeoTable;
    /// use teistro_mcp::{Engine, Server};
    ///
    /// let table = GeoTable::from_json(r#"{"source": {"name": "places", "version": "1", "dataVersion": "1", "tzdb": null}, "areas": []}"#)?;
    /// let _server = Server::new(Engine::None).with_geo(Arc::new(table));
    /// # Ok::<(), teistro::Error>(())
    /// ```
    #[must_use]
    pub fn with_geo(mut self, provider: Arc<dyn teistro::GeoProvider>) -> Server {
        self.own.geo = Some(provider);
        // A context built before the provider would answer without it.
        self.forget();
        self
    }

    /// What each pack reported when it was loaded, in the order given.
    ///
    /// ```
    /// # use teistro_mcp::{Engine, Server};
    /// #
    /// # // The repository's English entity names, built into a pack.
    /// # let states = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packs/states");
    /// # let tree = teistro::Tree::load(&states)?;
    /// # let english = tree.locales.get("en-Latn").ok_or("an English corpus")?;
    /// # let bytes = teistro::pack::build(english, "sdk.entity")?;
    ///
    /// let server = Server::new(Engine::None).with_pack(bytes)?;
    /// let loaded = server.packs();
    /// assert_eq!((loaded.len(), loaded[0].locale.as_str()), (1, "en-Latn"));
    /// assert!(Server::new(Engine::None).packs().is_empty());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn packs(&self) -> Vec<&Loaded> {
        self.own.packs.iter().map(|pack| &pack.loaded).collect()
    }

    /// The same server, every context it builds drawing in `layout` too
    /// ([`teistro::ContextBuilder::layout`]): a regional chart the SDK does
    /// not ship, which `chart.found` draws when a request names its key
    /// (`chart_layout.ACME_ODIA`, or bare).
    ///
    /// Checked now, by building a context with it and every registration
    /// before it, so a layout the registry refuses fails the server's
    /// start rather than a call.
    ///
    /// ```
    /// use teistro_mcp::{Engine, Server};
    ///
    /// let mut layout = teistro::Layouts::new().get("EAST_INDIAN").cloned().expect("shipped");
    /// layout.key = String::from("ACME_ODIA");
    /// let server = Server::new(Engine::None).with_layout(layout)?;
    /// # let _ = server;
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// What the context's builder refuses, naming the layout by its place
    /// among the server's (`layouts[1].shape`): a row the shipped rules
    /// refuse, or a key the SDK ships or was given before.
    pub fn with_layout(mut self, layout: teistro::Layout) -> Result<Server, Error> {
        self.own.layouts.push(layout);
        self.registered()
    }

    /// The same server, every context it builds knowing the operator's
    /// own consumer profiles ([`teistro::ContextBuilder::profiles`]): a
    /// call's `profile` may name one by its id, `settings.describe` lists
    /// them with their hashes, and `settings.checkProfile` checks a
    /// document over them. Operator-trusted, as `--packs` is.
    ///
    /// ```
    /// use teistro::settings::ConsumerProfiles;
    /// use teistro_mcp::{Engine, Server};
    ///
    /// let ours = ConsumerProfiles::from_json(
    ///     r#"[{"schema": 1, "id": "house", "version": 1, "extends": "nepali-drik", "mark": "VERIFIED"}]"#,
    /// )?;
    /// let server = Server::new(Engine::None).with_profiles(ours)?;
    /// # let _ = server;
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// What the context's builder refuses of them.
    pub fn with_profiles(
        mut self,
        profiles: teistro::settings::ConsumerProfiles,
    ) -> Result<Server, Error> {
        self.own.profiles = profiles;
        self.registered()
    }

    /// The same server, every context it builds reading `definition` too
    /// ([`teistro::ContextBuilder::dasha_system`]): a dasha system of the
    /// operator's own, which `chart.found` computes when a request names
    /// its key (`dasha_system.ACME_SAPTAKA`, or bare).
    ///
    /// Checked now, as [`Server::with_layout`] checks a layout.
    ///
    /// ```
    /// use teistro::catalogue::Nakshatra;
    /// use teistro::dasha::{UduDefinition, VIMSHOTTARI};
    /// use teistro_mcp::{Engine, Server};
    ///
    /// // Vimshottari's table under the operator's own key.
    /// let twin = UduDefinition {
    ///     lords: VIMSHOTTARI.lords.to_vec(),
    ///     ..UduDefinition::of("ACME_VIMSHOTTARI", Nakshatra::Ashwini)
    /// };
    /// let server = Server::new(Engine::Builtin).with_dasha_system(twin.clone())?;
    /// // The same key twice is refused, naming where.
    /// assert!(server.with_dasha_system(twin).unwrap_err().field().is_some());
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// What the context's builder refuses, naming the system by its place
    /// among the server's (`dashas[0].span`): a definition the shipped
    /// rules refuse, or a key the catalogue has or was given before.
    pub fn with_dasha_system(
        mut self,
        definition: impl Into<teistro::DashaDefinition>,
    ) -> Result<Server, Error> {
        self.own.dashas.push(definition.into());
        self.registered()
    }

    /// The server once a context builds with what it registers, every
    /// cached context dropped since none was built with the latest.
    fn registered(mut self) -> Result<Server, Error> {
        self.own.building(Context::builder())?;
        self.forget();
        Ok(self)
    }

    /// The same server, its tool list stating each record's schema in
    /// `detail`: [`Detail::Lean`] unless a client validating structured
    /// content asks for [`Detail::Full`].
    ///
    /// ```
    /// # use serde_json::{Value, json};
    /// # use teistro_mcp::{Engine, Server};
    /// #
    /// # // One request under the stateless revision, its reply read back.
    /// # fn ask(server: &mut Server, method: &str, mut params: Value) -> Value {
    /// #     params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
    /// #                               "io.modelcontextprotocol/clientCapabilities": {} });
    /// #     let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    /// #     server.handle(&message.to_string()).and_then(|reply| serde_json::from_str(&reply).ok()).unwrap_or(Value::Null)
    /// # }
    /// # // The tool called `name` as `tools/list` states it.
    /// # fn listed(server: &mut Server, name: &str) -> Value {
    /// #     let tools = ask(server, "tools/list", json!({}))["result"]["tools"].clone();
    /// #     tools.as_array().and_then(|tools| tools.iter().find(|tool| tool["name"] == name).cloned()).unwrap_or(Value::Null)
    /// # }
    ///
    /// use teistro_mcp::Detail;
    ///
    /// // Full detail states each record's answer schema; lean leaves it out.
    /// let mut full = Server::new(Engine::None).with_detail(Detail::Full);
    /// let mut lean = Server::new(Engine::None);
    /// assert!(listed(&mut full, "numerology.profile").get("outputSchema").is_some());
    /// assert!(listed(&mut lean, "numerology.profile").get("outputSchema").is_none());
    /// ```
    #[must_use]
    pub fn with_detail(self, detail: Detail) -> Server {
        Server {
            detail,
            listed: None,
            ..self
        }
    }

    /// The same server, each record tool answering at `answers` when a
    /// call names no `detail`: [`AnswerDetail::Brief`] unless set, the
    /// fields a reader needs (`03-design/result-detail.md`).
    ///
    /// ```
    /// use teistro_mcp::{AnswerDetail, Engine, Server};
    ///
    /// let server = Server::new(Engine::None).with_answers(AnswerDetail::Full);
    /// assert!(format!("{server:?}").contains("answers: Full"));
    /// ```
    #[must_use]
    pub fn with_answers(self, answers: AnswerDetail) -> Server {
        Server {
            answers,
            listed: None,
            ..self
        }
    }

    /// The same server, each request held to `limits` rather than the
    /// shipped [`Limits::default`].
    ///
    /// ```
    /// # use serde_json::{Value, json};
    /// # use teistro_mcp::{Engine, Server};
    /// #
    /// # // One request under the stateless revision, its reply read back.
    /// # fn ask(server: &mut Server, method: &str, mut params: Value) -> Value {
    /// #     params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
    /// #                               "io.modelcontextprotocol/clientCapabilities": {} });
    /// #     let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    /// #     server.handle(&message.to_string()).and_then(|reply| serde_json::from_str(&reply).ok()).unwrap_or(Value::Null)
    /// # }
    /// # // The tool called `name` as `tools/list` states it.
    /// # fn listed(server: &mut Server, name: &str) -> Value {
    /// #     let tools = ask(server, "tools/list", json!({}))["result"]["tools"].clone();
    /// #     tools.as_array().and_then(|tools| tools.iter().find(|tool| tool["name"] == name).cloned()).unwrap_or(Value::Null)
    /// # }
    ///
    /// use teistro_mcp::Limits;
    ///
    /// // A message past the bound is refused unread, naming the bound.
    /// let limits = Limits { message_bytes: Some(64), ..Limits::default() };
    /// let mut server = Server::new(Engine::None).with_limits(limits);
    /// let refused = ask(&mut server, "tools/call", json!({ "name": "numerology.profile", "arguments": { "request":
    ///     { "name": "Henry Elder", "date": { "year": 1872, "month": 1, "day": 17 } } } }));
    /// assert_eq!((refused["error"]["code"].as_i64(), refused["error"]["data"]["limit"].as_u64()), (Some(-32_600), Some(64)));
    /// ```
    #[must_use]
    pub fn with_limits(self, limits: Limits) -> Server {
        Server { limits, ..self }
    }

    /// The same server, sending each progress notification to `notify`
    /// as a line of JSON while a call carrying a `progressToken` runs.
    /// Without one, a token is accepted and nothing is sent.
    ///
    /// ```
    /// use std::sync::{Arc, Mutex};
    /// use serde_json::{Value, json};
    /// use teistro_mcp::{Engine, Server};
    ///
    /// // Every line the sink hears is a progress notification for the token.
    /// let heard = Arc::new(Mutex::new(Vec::new()));
    /// let sink = Arc::clone(&heard);
    /// let mut server = Server::new(Engine::None).with_notify(move |line| sink.lock().map(|mut lines| lines.push(line)).unwrap_or(()));
    /// let call = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
    ///     "_meta": { "io.modelcontextprotocol/protocolVersion": "2026-07-28",
    ///                "io.modelcontextprotocol/clientCapabilities": {}, "progressToken": "p1" },
    ///     "name": "numerology.profile", "arguments": { "request":
    ///         { "name": "Henry Elder", "date": { "year": 1872, "month": 1, "day": 17 } } } } });
    /// assert!(server.handle(&call.to_string()).is_some());
    /// for line in heard.lock().map(|lines| lines.clone()).unwrap_or_default() {
    ///     let note: Value = serde_json::from_str(&line)?;
    ///     assert_eq!((note["method"].as_str(), note["params"]["progressToken"].as_str()), (Some("notifications/progress"), Some("p1")));
    /// }
    /// # Ok::<(), serde_json::Error>(())
    /// ```
    #[must_use]
    pub fn with_notify(self, notify: impl Fn(String) + Send + Sync + 'static) -> Server {
        self.watch.set_notify(Arc::new(notify));
        self
    }

    /// The same server, waiting `patience` on a call whose client declares
    /// the `io.modelcontextprotocol/tasks` extension before handing it back
    /// as a task its client polls (P7), or never making one for `None`.
    /// A zero patience makes every such call a task, however quick.
    /// The shipped patience is [`TASK_PATIENCE`], two seconds. A wasm32
    /// server makes no tasks, having no thread to run one on.
    ///
    /// ```
    /// use std::time::Duration;
    /// use serde_json::{Value, json};
    /// use teistro_mcp::{Engine, Server};
    ///
    /// // No patience at all: a call from a client declaring tasks is one.
    /// let mut server = Server::new(Engine::None).with_task_patience(Some(Duration::ZERO));
    /// let call = |tasks: bool| {
    ///     let capabilities = if tasks { json!({ "extensions": { "io.modelcontextprotocol/tasks": {} } }) } else { json!({}) };
    ///     json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {
    ///         "_meta": { "io.modelcontextprotocol/protocolVersion": "2026-07-28",
    ///                    "io.modelcontextprotocol/clientCapabilities": capabilities },
    ///         "name": "numerology.profile", "arguments": { "request":
    ///             { "name": "Henry Elder", "date": { "year": 1872, "month": 1, "day": 17 } } } } })
    ///     .to_string()
    /// };
    /// let result = |reply: Option<String>| -> Value {
    ///     reply.and_then(|reply| serde_json::from_str::<Value>(&reply).ok()).map(|reply| reply["result"].clone()).unwrap_or_default()
    /// };
    /// assert_eq!(result(server.handle(&call(true)))["resultType"], "task");
    /// // One that does not declare them is answered inline.
    /// assert_eq!(result(server.handle(&call(false)))["resultType"], "complete");
    /// ```
    #[must_use]
    pub fn with_task_patience(self, patience: Option<Duration>) -> Server {
        Server {
            patience: patience.filter(|_| NATIVE),
            ..self
        }
    }

    /// The same server, its tasks kept in `store`, so a transport's
    /// workers all reach every task.
    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn with_tasks(self, store: Arc<tasks::Store>) -> Server {
        Server {
            tasks: store,
            ..self
        }
    }

    /// A handle that cancels a request while the server computes it, for
    /// the thread a transport reads its input on. A
    /// `notifications/cancelled` the server itself reads does the same.
    ///
    /// ```
    /// use serde_json::json;
    /// use teistro_mcp::{Engine, Server};
    ///
    /// // Cancelled before it begins, a request is never answered.
    /// let mut server = Server::new(Engine::None);
    /// server.interrupt().cancel(&json!("five"));
    /// let ping = json!({ "jsonrpc": "2.0", "id": "five", "method": "ping", "params": { "_meta": {
    ///     "io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {} } } });
    /// assert_eq!(server.handle(&ping.to_string()), None);
    /// // The cancellation is spent once.
    /// assert!(server.handle(&ping.to_string()).is_some());
    /// ```
    #[must_use]
    pub fn interrupt(&self) -> Interrupt {
        self.watch.interrupt()
    }

    /// A server computing with the engine `open` gives first and
    /// `fallback` where it does not answer, the chain every binding
    /// builds (ADR-0029): a loaded adapter ([`Server::with_plugin`]) or
    /// a provider a program embedding the server brings. Each operation
    /// of the engine's own is listed as a tool, `engine.<name>`, with its
    /// parameters as the input schema; one whose name an SDK tool already
    /// holds is reached through `engine.call` instead.
    ///
    /// ```
    /// # use serde_json::{Value, json};
    /// # use teistro_mcp::{Engine, Server};
    /// #
    /// # // One request under the stateless revision, its reply read back.
    /// # fn ask(server: &mut Server, method: &str, mut params: Value) -> Value {
    /// #     params["_meta"] = json!({ "io.modelcontextprotocol/protocolVersion": "2026-07-28",
    /// #                               "io.modelcontextprotocol/clientCapabilities": {} });
    /// #     let message = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
    /// #     server.handle(&message.to_string()).and_then(|reply| serde_json::from_str(&reply).ok()).unwrap_or(Value::Null)
    /// # }
    /// # // The tool called `name` as `tools/list` states it.
    /// # fn listed(server: &mut Server, name: &str) -> Value {
    /// #     let tools = ask(server, "tools/list", json!({}))["result"]["tools"].clone();
    /// #     tools.as_array().and_then(|tools| tools.iter().find(|tool| tool["name"] == name).cloned()).unwrap_or(Value::Null)
    /// # }
    ///
    /// use teistro_port_ephemeris::{EphemerisProvider, TestProvider};
    ///
    /// // The test provider first, the built-in where it does not answer.
    /// let mut server = Server::with_engine(Engine::Builtin, Box::new(|| {
    ///     let provider: Box<dyn EphemerisProvider> = Box::new(TestProvider::new());
    ///     Ok(provider)
    /// }))?;
    /// assert_eq!(listed(&mut server, "chart.found")["name"], "chart.found");
    /// # Ok::<(), teistro::Error>(())
    /// ```
    ///
    /// # Errors
    ///
    /// `open`'s own refusal, or a manifest the engine wrote that does not
    /// parse.
    pub fn with_engine(fallback: Engine, open: OpenEngine) -> Result<Server, Error> {
        let provider = open()?;
        let name = provider.capabilities().identity.name;
        let operations = match provider.native() {
            Some(native) => native.manifest()?.functions,
            None => Vec::new(),
        };
        Ok(Server {
            plugin: Some(Plugin {
                name,
                open: Arc::new(open),
                operations: tools::reachable(operations),
            }),
            ..Server::new(fallback)
        })
    }

    /// A server computing with the engine in `adapter` first and
    /// `fallback` behind it: [`Server::with_engine`] over the adapter's
    /// providers.
    ///
    /// ```no_run
    /// use teistro_mcp::{Adapter, Engine, Server};
    ///
    /// // An adapter the operator installed, the built-in behind it; each
    /// // operation of the engine's own is a tool, `engine.<name>`.
    /// // SAFETY: the adapter is a file this program installed and trusts.
    /// let adapter = unsafe { Adapter::load("/opt/adapters/libyour_engine.so", None) }?;
    /// let server = Server::with_plugin(Engine::Builtin, adapter)?;
    /// # let _ = server;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// A vtable the adapter wrote that does not bind, or a manifest the
    /// engine wrote that does not parse.
    #[cfg(not(target_family = "wasm"))]
    pub fn with_plugin(fallback: Engine, adapter: Adapter) -> Result<Server, Error> {
        Server::with_engine(
            fallback,
            Box::new(move || {
                let provider: Box<dyn EphemerisProvider> = Box::new(adapter.provider()?);
                Ok(provider)
            }),
        )
    }

    /// The reply to one JSON-RPC message, or `None` for a notification.
    ///
    /// ```
    /// use teistro_mcp::{Engine, Server};
    ///
    /// // A notification has no reply.
    /// let mut server = Server::new(Engine::None);
    /// assert_eq!(server.handle(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#), None);
    /// ```
    pub fn handle(&mut self, message: &str) -> Option<String> {
        self.handle_bytes(message.as_bytes())
    }

    /// The reply to one JSON-RPC message as the bytes a transport read,
    /// or `None` for a notification. A message longer than the limit is
    /// refused unread, so a transport may stop reading one a byte past
    /// it.
    ///
    /// ```
    /// use serde_json::Value;
    /// use teistro_mcp::{Engine, Server};
    ///
    /// // Bytes that are not JSON are a parse error under a null id.
    /// let mut server = Server::new(Engine::None);
    /// let reply: Value = serde_json::from_str(&server.handle_bytes(b"{not json").ok_or("answered")?)?;
    /// assert_eq!((reply["id"].is_null(), reply["error"]["code"].as_i64()), (true, Some(-32_700)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn handle_bytes(&mut self, message: &[u8]) -> Option<String> {
        self.handle_coded(message).map(|(reply, _)| reply)
    }

    /// [`Server::handle_bytes`], with the code of the error the reply
    /// carries, which an HTTP transport answers under its own status.
    pub(crate) fn handle_coded(&mut self, message: &[u8]) -> Option<(String, Option<i64>)> {
        if let Some(most) = self
            .limits
            .message_bytes
            .filter(|most| message.len() > *most)
        {
            return Some(coded(
                &Value::Null,
                &Fault {
                    code: INVALID_REQUEST,
                    message: limits::too_long(most),
                    data: Some(json!({ "limit": most })),
                },
            ));
        }
        // Read strictly: a key given twice is one a lenient reader would
        // silently take the last of, so the server and its caller would
        // read two different requests.
        let read = std::str::from_utf8(message)
            .map_err(|_| None)
            .and_then(|text| strict::parse(text, "").map_err(Some));
        let message = match read {
            Ok(message) => message,
            Err(twice) => return unreadable(message, twice.as_ref()),
        };
        let Some(object) = message.as_object() else {
            return Some(coded(
                &Value::Null,
                &Fault::new(
                    INVALID_REQUEST,
                    "a message is one JSON object; batches are not part of the protocol",
                ),
            ));
        };
        let id = object.get("id");
        let Some(method) = object.get("method").and_then(Value::as_str) else {
            // A response to a request the server never sends, or nothing.
            return id.map(|id| {
                coded(
                    id,
                    &Fault::new(INVALID_REQUEST, "a request names its `method`"),
                )
            });
        };
        let empty = Value::Object(Map::new());
        let params = object.get("params").unwrap_or(&empty);
        // A notification asks for nothing back; a cancellation read here
        // is of a request not yet begun, or of one a transport's own
        // thread has already stopped.
        let Some(id) = id else {
            if method == "notifications/cancelled" {
                if let Some(request) = params.get("requestId") {
                    self.watch.interrupt().cancel(request);
                }
            }
            return None;
        };
        // An id is a string or an integer, never null (JSON-RPC 2.0 as
        // the revision restricts it).
        if !(id.is_string() || id.is_i64() || id.is_u64()) {
            return Some(coded(
                &Value::Null,
                &Fault::new(
                    INVALID_REQUEST,
                    "a request's `id` is a string or an integer",
                ),
            ));
        }
        let token = params.get("_meta").and_then(|meta| meta.get(PROGRESS_META));
        if let watch::Begun::Cancelled = self.watch.begin(id, token) {
            return None;
        }
        let answered = if method == "subscriptions/listen" {
            self.listen(id, params)
        } else {
            self.request(method, params)
        };
        let reply = match answered {
            Ok(result) => (success(id, &result), None),
            Err(fault) => coded(id, &fault),
        };
        // A cancelled call's answer is not sent: its caller has stopped
        // listening for it.
        (!self.watch.end()).then_some(reply)
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, Fault> {
        match method {
            "initialize" => Ok(self.initialize()),
            "ping" => Ok(json!({})),
            "server/discover" => {
                let era = self.era(params)?;
                Ok(complete(era, self.discover()))
            }
            "tools/list" => {
                let era = self.era(params)?;
                first_page(params)?;
                let detail = self.detail;
                let operations = self.plugin.as_ref().map_or(&[][..], |p| &p.operations);
                let list = self
                    .listed
                    .get_or_insert_with(|| tools::list(operations, &self.tools, detail))
                    .clone();
                Ok(complete(era, self.cacheable(era, list)))
            }
            "tools/call" => self.tools_call(params),
            "tasks/get" | "tasks/update" | "tasks/cancel" => {
                let era = self.era(params)?;
                self.task(era, method, params)
            }
            "resources/list" => {
                let era = self.era(params)?;
                first_page(params)?;
                Ok(complete(era, self.cacheable(era, resources::list())))
            }
            "resources/templates/list" => {
                let era = self.era(params)?;
                first_page(params)?;
                Ok(complete(era, self.cacheable(era, resources::templates())))
            }
            "prompts/list" => {
                let era = self.era(params)?;
                first_page(params)?;
                Ok(complete(era, self.cacheable(era, prompts::list())))
            }
            "prompts/get" => {
                let era = self.era(params)?;
                let limits = self.limits;
                let mut ask = |tool: &str, request: &Value| -> Result<Value, Error> {
                    let record = teistro::records::record(tool).ok_or_else(|| {
                        Error::internal(format!("this build carries no `{tool}`"))
                    })?;
                    let mut arguments = Map::new();
                    arguments.insert(String::from("request"), request.clone());
                    let mut answer = self.answer(record, &arguments)?;
                    Ok(answer.get_mut("value").map(Value::take).unwrap_or_default())
                };
                let written = prompts::get(params, &mut ask, &limits).map_err(|refused| Fault {
                    code: INVALID_PARAMS,
                    message: refused.message,
                    data: refused
                        .argument
                        .map(|argument| json!({ "argument": argument })),
                })?;
                Ok(complete(era, written))
            }
            "completion/complete" => {
                let era = self.era(params)?;
                let completed = completion::complete(params).map_err(|refused| Fault {
                    code: INVALID_PARAMS,
                    message: refused.message,
                    data: Some(json!({ "field": refused.field })),
                })?;
                Ok(complete(era, completed))
            }
            "resources/read" => {
                let era = self.era(params)?;
                let uri = params.get("uri").and_then(Value::as_str).ok_or_else(|| {
                    Fault::new(
                        INVALID_PARAMS,
                        "`resources/read` names its resource in `uri`",
                    )
                })?;
                let contents = resources::read(uri).ok_or_else(|| Fault {
                    code: match era {
                        Era::Modern => INVALID_PARAMS,
                        Era::Legacy => RESOURCE_NOT_FOUND,
                    },
                    message: format!(
                        "no resource `{uri}`: `resources/list` and \
                         `resources/templates/list` name every one"
                    ),
                    data: Some(json!({ "uri": uri })),
                })?;
                Ok(complete(era, self.cacheable(era, contents)))
            }
            _ => Err(Fault::new(
                METHOD_NOT_FOUND,
                format!(
                    "no method `{method}`: the server answers `server/discover`, `tools/list`, \
                     `tools/call`, `resources/list`, `resources/templates/list` and \
                     `resources/read`, `prompts/list`, `prompts/get` and \
                     `completion/complete`, `tasks/get`, `tasks/update` and `tasks/cancel` \
                     under {MODERN}, and `initialize` and `ping` under {LEGACY}"
                ),
            )),
        }
    }

    /// The handshake: the legacy revision, for the rest of the process.
    fn initialize(&mut self) -> Value {
        self.legacy = true;
        json!({
            "protocolVersion": LEGACY,
            "capabilities": capabilities(),
            "serverInfo": server_info(),
            "instructions": INSTRUCTIONS,
        })
    }

    /// The revision a request is answered under: the one its `_meta`
    /// names, or the handshake's once `initialize` chose it.
    fn era(&self, params: &Value) -> Result<Era, Fault> {
        let requested = params
            .get("_meta")
            .and_then(|meta| meta.get(VERSION_META))
            .and_then(Value::as_str);
        match requested {
            Some(MODERN) => {
                // The revision requires every request to declare what its
                // client can do, and the server relies on nothing it does
                // not declare.
                let declared = params
                    .get("_meta")
                    .and_then(|meta| meta.get(CAPABILITIES_META))
                    .is_some_and(Value::is_object);
                if declared {
                    Ok(Era::Modern)
                } else {
                    Err(Fault {
                        code: INVALID_PARAMS,
                        message: format!(
                            "a {MODERN} request declares its client's capabilities in \
                             `_meta.{CAPABILITIES_META}`, `{{}}` for none"
                        ),
                        data: Some(json!({ "field": format!("_meta.{CAPABILITIES_META}") })),
                    })
                }
            }
            Some(LEGACY) => Ok(Era::Legacy),
            None if self.legacy => Ok(Era::Legacy),
            None => Err(Fault {
                code: INVALID_PARAMS,
                message: format!(
                    "the request names no revision: send `_meta.{VERSION_META}`, or \
                     `initialize` first"
                ),
                data: Some(json!({
                    "field": format!("_meta.{VERSION_META}"),
                    "supported": SUPPORTED,
                })),
            }),
            Some(version) => Err(Fault {
                code: UNSUPPORTED_VERSION,
                message: format!("the server does not speak revision {version}"),
                data: Some(json!({ "supported": SUPPORTED, "requested": version })),
            }),
        }
    }

    fn call(&mut self, params: &Value) -> Result<Map<String, Value>, Fault> {
        let name = params
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| Fault::new(INVALID_PARAMS, "`tools/call` names its tool in `name`"))?;
        let empty = Map::new();
        let arguments = match params.get("arguments") {
            None | Some(Value::Null) => &empty,
            Some(Value::Object(arguments)) => arguments,
            Some(_) => return Err(Fault::new(INVALID_PARAMS, "`arguments` is an object")),
        };
        let outcome = if name == tools::DESCRIBE {
            tools::describe(arguments, &self.own.described())
        } else if name == tools::CHECK_PROFILE {
            tools::check_profile(arguments, &self.own.profiles)
        } else if name == schemas::DESCRIBE {
            schemas::describe(arguments)
        } else if name == tools::COVERAGE {
            tools::Arguments::scope(arguments)
                .and_then(|(scope, rest)| tools::coverage(self.context(&scope)?, &rest))
        } else if let Some(at) = self.tools.iter().position(|tool| tool.name == name) {
            if let Err(refusal) = self.limits.check_fields(arguments) {
                return Ok(tool_result(refused(&refusal), true));
            }
            self.own(at, arguments)
        } else if let Some(operation) = self.operation(name) {
            if let Err(refusal) = self.limits.check_fields(arguments) {
                return Ok(tool_result(refused(&refusal), true));
            }
            let request = json!({ "name": operation, "arguments": arguments }).to_string();
            self.engine_answer(request)
        } else {
            let record = teistro::records::record(name).ok_or_else(|| {
                Fault::new(
                    INVALID_PARAMS,
                    format!("no tool `{name}`: `tools/list` names every one"),
                )
            })?;
            self.answer(record, arguments)
        };
        Ok(match outcome {
            Ok(structured) => tool_result(structured, false),
            Err(refusal) => tool_result(refused(&refusal), true),
        })
    }

    /// A tool of the program's own answered: in the context its scope
    /// names when it reads one. A panic inside its handler is the tool's
    /// failure, and the contexts it unwound through are not reused.
    fn own(&mut self, at: usize, arguments: &Map<String, Value>) -> Result<Value, Error> {
        let Some(tool) = self.tools.get(at).cloned() else {
            return Err(Error::internal("a tool the server lists is gone"));
        };
        let watch = Arc::clone(&self.watch);
        let (context, rest) = if tool.context {
            let (scope, rest) = tools::Arguments::scope(arguments)?;
            (Some(self.context(&scope)?), rest)
        } else {
            (None, arguments.clone())
        };
        let call = Call {
            name: &tool.name,
            arguments: &rest,
            context,
            watch: &watch,
        };
        let answered =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (tool.handler)(&call)));
        answered.unwrap_or_else(|_| {
            self.forget();
            Err(Error::internal(format!(
                "the tool `{}` failed inside",
                tool.name
            )))
        })
    }

    /// A record tool's answer: the arguments read, the context they name,
    /// and the record answered under it as the envelope.
    fn answer(&mut self, record: Record, arguments: &Map<String, Value>) -> Result<Value, Error> {
        if let Some(request) = arguments.get("request") {
            self.limits.check(request)?;
        }
        let (arguments, other) = tools::Arguments::other(record, arguments)?;
        let asked = tools::Arguments::read(&arguments)?;
        let full = match other {
            None => {
                let context = self.context(&asked)?;
                record.answer(context, &asked.request)?
            }
            Some(other) => {
                // Both derived before either is borrowed; a full cache lets
                // go of the scope used longest ago, so the two just used
                // are both kept.
                self.context(&asked)?;
                self.context(&other).map_err(tools::of_other)?;
                let (Some(context), Some(compared)) = (
                    self.contexts.get(&context_key(&asked)),
                    self.contexts.get(&context_key(&other)),
                ) else {
                    return Err(Error::internal("a context the server built is gone"));
                };
                record.answer_against(context, compared, &asked.request)?
            }
        };
        self.selected(record, full, &asked)?.envelope()
    }

    /// A full answer as the call asks for it: selected by its mask, or at
    /// its detail, the server's when it names none. A mask selects from
    /// the full answer, so a call naming one at `brief` is refused (C1260).
    fn selected(
        &self,
        record: Record,
        full: teistro::records::Answered,
        asked: &tools::Arguments,
    ) -> Result<teistro::records::Answered, Error> {
        let Some(paths) = &asked.fields else {
            return Ok(match asked.detail.unwrap_or(self.answers) {
                AnswerDetail::Full => full,
                AnswerDetail::Brief => record.brief_of(full),
            });
        };
        if asked.detail == Some(AnswerDetail::Brief) {
            return Err(Error::invalid_arg(
                "a field mask selects from the full answer, so it is not asked at `brief`",
            )
            .with_field(format!("arguments.{}", tools::FIELDS))
            .with_hint("leave `detail` out, or name `full`, beside `fields`"));
        }
        let mask = record.fields(paths.iter().cloned()).map_err(|why| {
            let field = why.field().unwrap_or(tools::FIELDS).to_owned();
            why.with_field(format!("arguments.{field}"))
        })?;
        record.fields_of(full, &mask)
    }

    /// The engine's own operations listed as tools; none without a
    /// plugin.
    fn operations(&self) -> &[NativeFunction] {
        self.plugin
            .as_ref()
            .map_or(&[], |plugin| plugin.operations.as_slice())
    }

    /// The engine operation the tool `name` calls, if it is one.
    fn operation(&self, name: &str) -> Option<String> {
        let wanted = name.strip_prefix(tools::ENGINE_PREFIX)?;
        self.operations()
            .iter()
            .find(|operation| operation.name == wanted)
            .map(|operation| operation.name.clone())
    }

    /// An `engine.<name>` tool's answer: `engine.call` under the default
    /// context, the tool's arguments being the operation's own.
    fn engine_answer(&mut self, request: String) -> Result<Value, Error> {
        let record = teistro::records::record("engine.call")
            .ok_or_else(|| Error::internal("this build carries no `engine.call`"))?;
        let asked = tools::Arguments {
            request,
            profile: None,
            settings: None,
            locale: None,
            detail: None,
            fields: None,
        };
        let detail = self.answers;
        let context = self.context(&asked)?;
        record
            .answer_at(context, &asked.request, detail)?
            .envelope()
    }

    /// The context a call's scope names: kept from an earlier call, or
    /// **derived** from the server's base, which shares the base's
    /// provider and its cache rather than opening the engine again (and,
    /// for Teimeris, hashing its data again). The scope's settings are
    /// resolved as a build resolves them — the profile, then the patch —
    /// so a derived context and a built one are the same settings.
    ///
    /// A classical ephemeris is opened for its settings' astronomy, so a
    /// scope naming another one is built afresh, as only a build can
    /// open it for that (`Context::derives`).
    fn context(&mut self, asked: &tools::Arguments) -> Result<&Context, Error> {
        let key = context_key(asked);
        if self.contexts.touch(&key).is_some() {
            return self
                .contexts
                .get(&key)
                .ok_or_else(|| Error::internal("a context the server kept is gone"));
        }
        let patch = match asked.settings.as_deref() {
            Some(json) => teistro::settings::SettingsPatch::from_json(json)?,
            None => teistro::settings::SettingsPatch::default(),
        };
        // The call's patch is the context's layer, as a build's patch is,
        // so `settings.explain` under a scope names the same layers as
        // under a context built with that profile and patch; a consumer
        // profile's locks hold it.
        let resolved = self.own.profiles.resolve(&key.0, &patch)?;
        let locale = asked.locale.as_deref();
        let base = self.base()?;
        let context = if base.derives(&resolved.settings) {
            base.with_resolved(resolved, locale)?
        } else {
            let built = self.opened(&key.0, asked.settings.as_deref())?;
            // The locale after the packs, since a pack may bring it.
            if let Some(tag) = locale {
                let _chosen = built.intl().set_locale(tag)?;
            }
            built
        };
        Ok(self.contexts.keep(key, context))
    }

    /// The server's base context, opened on first use.
    fn base(&mut self) -> Result<&Context, Error> {
        if self.base.is_none() {
            self.base = Some(self.opened(DEFAULT_PROFILE, None)?);
        }
        self.base
            .as_ref()
            .ok_or_else(|| Error::internal("the server's base context is gone"))
    }

    /// A context built over the provider, which opens it: the plugin's
    /// engine first, then the server's own, each wrapped so a cancel is
    /// seen between its parts, and everything the operator added.
    fn opened(&self, profile: &str, settings: Option<&str>) -> Result<Context, Error> {
        let mut chain = Vec::with_capacity(2);
        if let Some(plugin) = &self.plugin {
            chain.push(Ephemeris::Provider((*plugin.open)()?));
        }
        if self.engine != Engine::None || chain.is_empty() {
            chain.push(self.engine.entry());
        }
        let watch = Arc::clone(&self.watch);
        let mut builder = Context::builder()
            .profile(profile)
            .ephemeris(chain)
            .wrapping(move |opened| -> Box<dyn EphemerisProvider> {
                Box::new(watch::Watched::new(opened, watch))
            });
        if let Some(json) = settings {
            builder = builder.settings_json(json);
        }
        self.own.building(builder)
    }

    /// Drops every kept context and the base, so the next call builds
    /// with what the server now adds to every context.
    fn forget(&mut self) {
        self.contexts.clear();
        self.base = None;
    }
}

impl Server {
    /// The modern revision's discovery answer.
    fn discover(&self) -> Map<String, Value> {
        let answer = json!({
            "resultType": "complete",
            "supportedVersions": SUPPORTED,
            "capabilities": self.modern_capabilities(),
            "instructions": INSTRUCTIONS,
            "ttlMs": self.ttl_ms(),
            "cacheScope": "public",
        });
        answer.as_object().cloned().unwrap_or_default()
    }

    /// What the modern revision's discovery says the server offers: the
    /// handshake's, and the tasks extension when the server makes tasks.
    fn modern_capabilities(&self) -> Value {
        let mut offered = capabilities();
        if let (Some(_), Some(offered)) = (self.patience, offered.as_object_mut()) {
            offered.insert(String::from("extensions"), json!({ tasks::EXTENSION: {} }));
        }
        offered
    }

    /// How long a caller may keep what the server lists: a day for the
    /// shipped server, whose lists change only with the binary, and an
    /// hour once a plugin is loaded, since a host in front may outlive a
    /// restart under another one.
    fn ttl_ms(&self) -> u64 {
        if self.plugin.is_some() {
            TTL_MS / 24
        } else {
            TTL_MS
        }
    }

    /// A subscription (`subscriptions/listen`): nothing the server lists
    /// changes while it runs, so it honours no notification type, says so
    /// in the acknowledgment sent first, and ends the subscription at once
    /// with its graceful closure, rather than holding open a stream that
    /// would never carry anything. Both carry the request's id as the
    /// subscription's.
    fn listen(&self, id: &Value, params: &Value) -> Result<Value, Fault> {
        let era = self.era(params)?;
        if era == Era::Legacy {
            return Err(Fault::new(
                METHOD_NOT_FOUND,
                format!("`subscriptions/listen` is a {MODERN} method"),
            ));
        }
        self.watch.say(
            json!({
                "jsonrpc": "2.0",
                "method": "notifications/subscriptions/acknowledged",
                "params": {
                    "_meta": { SUBSCRIPTION_META: id },
                    "notifications": {},
                },
            })
            .to_string(),
        );
        let mut closed = Map::new();
        closed.insert(String::from("_meta"), json!({ SUBSCRIPTION_META: id }));
        Ok(complete(era, closed))
    }

    /// A result every caller may keep for [`Server::ttl_ms`]. The
    /// handshake revision has no caching fields.
    fn cacheable(&self, era: Era, mut result: Map<String, Value>) -> Map<String, Value> {
        if era == Era::Modern {
            result.insert(String::from("ttlMs"), json!(self.ttl_ms()));
            result.insert(String::from("cacheScope"), json!("public"));
        }
        result
    }
}

/// What the server offers: tools, resources and prompts, none of which
/// changes while it runs, so none sends a change, and completions of a
/// template's or a prompt's argument.
fn capabilities() -> Value {
    json!({
        "tools": { "listChanged": false },
        "resources": {},
        "prompts": {},
        "completions": {},
    })
}

fn server_info() -> Value {
    json!({
        "name": env!("CARGO_PKG_NAME"),
        "title": "Teistro",
        "version": env!("CARGO_PKG_VERSION"),
        // The registry's entry says the same (`server.json`), at most 100
        // characters, and `tests/registry.rs` holds the two together.
        "description": "Astrology as tools: charts, almanacs, dashas and matching, \
                        each answer with its settings and inputs",
        "websiteUrl": "https://github.com/teispace/teistro-sdk",
    })
}

/// Every list fits one page, so a cursor is one the server never gave.
fn first_page(params: &Value) -> Result<(), Fault> {
    match params.get("cursor") {
        None | Some(Value::Null) => Ok(()),
        Some(cursor) => Err(Fault {
            code: INVALID_PARAMS,
            message: String::from("no page follows the first: every list is one page"),
            data: Some(json!({ "cursor": cursor })),
        }),
    }
}

/// A result as its revision writes it: the modern one marks it complete.
fn complete(era: Era, mut result: Map<String, Value>) -> Value {
    if era == Era::Modern {
        result.insert(String::from("resultType"), json!("complete"));
        // Every modern result says which server answered it, since no
        // handshake said so first.
        if let Value::Object(meta) = result
            .entry(String::from("_meta"))
            .or_insert_with(|| Value::Object(Map::new()))
        {
            meta.entry(SERVER_INFO_META).or_insert_with(server_info);
        }
    }
    Value::Object(result)
}

/// A refusal as structured content: the SDK's own error record, its
/// status, field, message and hint (D7).
fn refused(refusal: &Error) -> Value {
    serde_json::to_value(refusal).unwrap_or_else(|_| json!({ "message": refusal.to_string() }))
}

/// A tool's result: the structured content, and the same JSON as text for
/// a client that reads only text.
fn tool_result(structured: Value, is_error: bool) -> Map<String, Value> {
    let mut result = Map::new();
    result.insert(
        String::from("content"),
        json!([{ "type": "text", "text": canonical_json(&structured) }]),
    );
    result.insert(String::from("structuredContent"), structured);
    result.insert(String::from("isError"), json!(is_error));
    result
}

fn success(id: &Value, result: &Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string()
}

/// A refusal and its code.
fn coded(id: &Value, fault: &Fault) -> (String, Option<i64>) {
    (failure(id, fault), Some(fault.code))
}

fn failure(id: &Value, fault: &Fault) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "error": error_object(fault) }).to_string()
}

/// Long work as a task (P7).
impl Server {
    /// What a server like this one is built from on a task's thread: the
    /// same engine, adapter, tools, packs and bounds, its own watch, and
    /// the same task store. A context is not sent between threads, so
    /// the fork builds its own.
    fn fork(&self) -> Fork {
        Fork {
            engine: self.engine,
            plugin: self.plugin.clone(),
            detail: self.detail,
            answers: self.answers,
            limits: self.limits,
            watch: watch::Shared::new(),
            tasks: Arc::clone(&self.tasks),
            own: self.own.clone(),
            tools: self.tools.clone(),
        }
    }

    /// `tools/call`: as a task for a modern client declaring the
    /// extension while the server makes tasks, and answered inline
    /// otherwise.
    fn tools_call(&mut self, params: &Value) -> Result<Value, Fault> {
        let era = self.era(params)?;
        if era == Era::Legacy {
            return Ok(complete(era, self.call(params)?));
        }
        // A retry's answers are read into the call before it is, and a
        // refusal for what it still lacks is asked for again unless the
        // form was turned down (`elicit`).
        let (params, answer) = elicit::answered(params);
        let answered = match self.patience {
            Some(patience) if declares_tasks(&params) => self.call_as_task(&params, patience)?,
            _ => complete(era, self.call(&params)?),
        };
        let asking = answer != elicit::Answer::TurnedDown && elicit::takes_forms(&params);
        Ok(asking
            .then(|| elicit::ask(&params, &answered))
            .flatten()
            .unwrap_or(answered))
    }

    /// `tools/call` from a client declaring the tasks extension: computed
    /// on a thread of its own, answered as usual within `patience`, and
    /// as a `CreateTaskResult` once it outlasts it. A call past
    /// [`tasks::MOST_WORKING`] working tasks is answered inline, as the
    /// extension allows of any call; so is a describing tool, which
    /// computes nothing.
    fn call_as_task(&mut self, params: &Value, patience: Duration) -> Result<Value, Fault> {
        let name = params.get("name").and_then(Value::as_str);
        if matches!(name, Some(tools::DESCRIBE | schemas::DESCRIBE)) {
            return Ok(complete(Era::Modern, self.call(params)?));
        }
        let fork = self.fork();
        let Some(id) = self.tasks.begin(fork.watch.interrupt()) else {
            return Ok(complete(Era::Modern, self.call(params)?));
        };
        let store = Arc::clone(&self.tasks);
        let reported = id.clone();
        fork.watch.set_notify(Arc::new(move |line: String| {
            let said = serde_json::from_str::<Value>(&line).ok().and_then(|line| {
                line.get("params")?
                    .get("message")?
                    .as_str()
                    .map(str::to_owned)
            });
            if let Some(said) = said {
                store.report(&reported, said);
            }
        }));
        let store = Arc::clone(&self.tasks);
        let (done, ended) = std::sync::mpsc::channel::<()>();
        let (task, params) = (id.clone(), params.clone());
        std::thread::spawn(move || {
            let mut fork = fork.server();
            let key = Value::String(task.clone());
            fork.watch.begin(&key, Some(&key));
            let answered =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fork.call(&params)));
            let cancelled = fork.watch.end();
            let status = match answered {
                _ if cancelled => tasks::Status::Cancelled,
                Ok(Ok(result)) => tasks::Status::Completed(complete(Era::Modern, result)),
                Ok(Err(fault)) => tasks::Status::Failed(error_object(&fault)),
                Err(_) => tasks::Status::Failed(error_object(&Fault::new(
                    INTERNAL_ERROR,
                    "the call panicked while it computed",
                ))),
            };
            store.end(&task, status);
            let _ = done.send(());
        });
        // Wait out the patience, handing a cancellation of the request on
        // to the task while it is still the request's. None at all is not
        // waited on, so a call that ends at once is a task too.
        let deadline = Instant::now() + patience;
        loop {
            let left = deadline.saturating_duration_since(Instant::now());
            let waited = if patience.is_zero() {
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            } else {
                ended.recv_timeout(left.min(WAIT_STEP))
            };
            match waited {
                Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if self.watch.stopping() {
                        let _ = self.tasks.cancel(&id);
                    }
                    if left.is_zero() {
                        let mut created = self.tasks.view(&id).map_err(task_fault)?;
                        created.insert(String::from("resultType"), json!("task"));
                        return Ok(stamped(created));
                    }
                }
            }
        }
        match self.tasks.take_ended(&id) {
            Some(tasks::Status::Completed(result)) => Ok(result),
            Some(tasks::Status::Failed(error)) => Err(Fault {
                code: error
                    .get("code")
                    .and_then(Value::as_i64)
                    .unwrap_or(INTERNAL_ERROR),
                message: error
                    .get("message")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned(),
                data: error.get("data").cloned(),
            }),
            // Cancelled while it was still the request's: the request's
            // own watch keeps the answer from being sent.
            Some(tasks::Status::Cancelled | tasks::Status::Working) | None => {
                Ok(complete(Era::Modern, Map::new()))
            }
        }
    }

    /// `tasks/get`, `tasks/update` and `tasks/cancel`: the extension's,
    /// so a modern request declaring it, for a task the server holds.
    fn task(&self, era: Era, method: &str, params: &Value) -> Result<Value, Fault> {
        if era == Era::Legacy || self.patience.is_none() {
            return Err(Fault::new(
                METHOD_NOT_FOUND,
                format!(
                    "`{method}` belongs to the {} extension, which this server offers \
                     under {MODERN} only and when it makes tasks",
                    tasks::EXTENSION
                ),
            ));
        }
        if !declares_tasks(params) {
            return Err(Fault {
                code: MISSING_CAPABILITY,
                message: format!(
                    "`{method}` is the {} extension's: declare it in \
                     `_meta.{CAPABILITIES_META}.extensions`",
                    tasks::EXTENSION
                ),
                data: Some(json!({ "requiredCapabilities": {
                    "extensions": { tasks::EXTENSION: {} } } })),
            });
        }
        let id = params
            .get("taskId")
            .and_then(Value::as_str)
            .ok_or_else(|| Fault {
                code: INVALID_PARAMS,
                message: format!("`{method}` names its task in `taskId`, a string"),
                data: Some(json!({ "field": "taskId" })),
            })?;
        let answered = match method {
            "tasks/get" => self.tasks.view(id),
            "tasks/cancel" => self.tasks.cancel(id).map(|()| Map::new()),
            _ => self.tasks.known(id).map(|()| Map::new()),
        };
        Ok(complete(era, answered.map_err(task_fault)?))
    }
}

/// A server's makings, without its contexts, sent to a task's thread.
struct Fork {
    engine: Engine,
    plugin: Option<Plugin>,
    detail: Detail,
    answers: AnswerDetail,
    limits: Limits,
    watch: Arc<watch::Shared>,
    tasks: Arc<tasks::Store>,
    own: Own,
    tools: Vec<Tool>,
}

impl Fork {
    fn server(self) -> Server {
        Server {
            engine: self.engine,
            plugin: self.plugin,
            legacy: false,
            detail: self.detail,
            answers: self.answers,
            limits: self.limits,
            watch: self.watch,
            tasks: self.tasks,
            patience: None,
            listed: None,
            own: self.own,
            tools: self.tools,
            base: None,
            contexts: Contexts::default(),
        }
    }
}

/// Whether the server can run a task: a native build has threads.
const NATIVE: bool = cfg!(not(target_family = "wasm"));

/// How often a call waited on checks whether its request was cancelled.
const WAIT_STEP: Duration = Duration::from_millis(50);

/// The code a request missing a capability the server needs is refused
/// with.
const MISSING_CAPABILITY: i64 = -32_021;
const INTERNAL_ERROR: i64 = -32_603;

/// Whether a request's client declares the tasks extension.
fn declares_tasks(params: &Value) -> bool {
    params
        .get("_meta")
        .and_then(|meta| meta.get(CAPABILITIES_META))
        .and_then(|declared| declared.get("extensions"))
        .and_then(|extensions| extensions.get(tasks::EXTENSION))
        .is_some_and(Value::is_object)
}

/// A `CreateTaskResult`, which carries the server's identity as every
/// modern result does, with its own `resultType`.
fn stamped(mut created: Map<String, Value>) -> Value {
    created.insert(
        String::from("_meta"),
        json!({ SERVER_INFO_META: server_info() }),
    );
    Value::Object(created)
}

fn task_fault(refused: tasks::Refused) -> Fault {
    match refused {
        tasks::Refused::Unknown(message) => Fault {
            code: INVALID_PARAMS,
            message,
            data: Some(json!({ "field": "taskId" })),
        },
    }
}

/// A JSON-RPC error object, as a failed task carries it.
fn error_object(fault: &Fault) -> Value {
    let mut error = Map::new();
    error.insert(String::from("code"), json!(fault.code));
    error.insert(String::from("message"), json!(fault.message));
    if let Some(data) = &fault.data {
        error.insert(String::from("data"), data.clone());
    }
    Value::Object(error)
}

/// The README's examples, run as doctests so that the first page a
/// reader meets cannot drift from the crate.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
