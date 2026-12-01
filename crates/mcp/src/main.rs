//! `teistro-mcp`: the server over stdio, one JSON-RPC message a line in
//! and one reply a line out, or over Streamable HTTP with `--http`;
//! anything it logs goes to stderr (`03-design/mcp-server.md`).

#![cfg_attr(coverage_nightly, feature(coverage_attribute))]

use std::io::{BufRead, Write as _};
use std::net::TcpListener;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Duration;

use teistro_mcp::http::{self, Http, MakeServer};
use teistro_mcp::{
    Adapter, AnswerDetail, Detail, Engine, Interrupt, LEGACY, Limits, MODERN, Server, TASK_PATIENCE,
};

const USAGE: &str = "teistro-mcp: the Teistro SDK as Model Context Protocol tools, over stdio
or Streamable HTTP

usage: teistro-mcp [--ephemeris NAME] [--plugin PATH [--plugin-config JSON]]
                   [--schemas DETAIL] [--max-message-bytes N] [--max-items N]
                   [--max-days N] [--max-years N] [--task-after MS]
                   [--pack PATH]... [--zones PATH] [--geo PATH]
                   [--layouts PATH]...
                   [--dashas PATH]... [--profiles PATH]...
                   [--http ADDRESS [--http-workers N] [--http-rate N]
                                   [--allow-origin ORIGIN]...]

  --ephemeris NAME       the ephemeris every tool computes with: BUILTIN (the
                         default), SURYA_SIDDHANTA or NONE; with a plugin, the
                         fallback where the plugin does not answer
  --plugin PATH          an engine's adapter, the shared library its package
                         ships, computed with first; its own operations become
                         tools named `engine.<name>`
  --plugin-config JSON   the adapter's own options
  --pack PATH            an interpretation or locale pack (`.tpack` or
                         `.tbundle`, as `teistro-intl build` writes it) loaded
                         into every context, in the order given; a locale it
                         brings is one a call may name. Read and verified at
                         start; repeatable
  --zones PATH           a zone pack (`teistro.zones/1`) every context reads in
                         place of the embedded database, verified by the
                         operator; read at start
  --geo PATH             a geo table (`{source, areas}`, as `geo.load` takes
                         it) every context resolves places through with
                         `geo.resolve`; checked at start
  --layouts PATH         a JSON array of chart layouts of the operator's own,
                         each drawn when a request names its key; checked at
                         start by the rules a shipped layout passes; repeatable
  --dashas PATH          a JSON array of dasha system definitions of the
                         operator's own, each computed when a request names
                         its key; checked at start; repeatable
  --profiles PATH        a JSON array of consumer profiles of the operator's own,
                         each a call's `profile` may name; all the files'
                         profiles are checked together at start, so one may
                         extend another's; repeatable
  --schemas DETAIL       how much schema the tool list states: lean (the
                         default; the records a request carries by name are
                         answered by `schema.describe`, and no answer schema
                         is listed) or full (everything, for a client that
                         validates structured content)
  --answers DETAIL       how much of its answer a record tool answers when a
                         call names no `detail`: brief (the default; the
                         fields a reader needs, and the answer key) or full
  --max-message-bytes N  the longest message read, 16777216 unless told; a
                         longer one is refused unread
  --max-items N          the most members of any array in a record, 1000
                         unless told: a batch's instants, a corpus's charts
  --max-days N           the most days a record's ranges span, 366 unless
                         told
  --max-years N          the most years a record's windows of Saturn's
                         spells span, 150 unless told
                         (each takes `none` to bound nothing; a request past
                         a bound is refused naming its field and the bound)
  --task-after MS        how long a call is waited on before it is handed
                         back as a task its client polls, for a client
                         declaring the io.modelcontextprotocol/tasks
                         extension: 2000 unless told, 0 for always,
                         `none` for never
  --http ADDRESS         serve Streamable HTTP at http://ADDRESS/mcp rather
                         than stdio (`127.0.0.1:8080`, or port 0 for any): the
                         2026-07-28 revision, stateless; authorization is left
                         to whatever stands in front
  --http-workers N       the calls answered at once over HTTP, 4 unless told
  --http-rate N          the messages a second one peer address may send, 50
                         unless told, with a burst of twice that; past it a
                         message is 429 (`none` leaves it to a proxy in front)
  --allow-origin ORIGIN  a browser origin that may call beside the loopback
                         ones, as the browser sends it; repeatable
  --help                 this text
  --version              the server's version and the revisions it speaks
";

/// What the command line asked for.
struct Options {
    engine: Engine,
    plugin: Option<String>,
    plugin_config: Option<String>,
    detail: Detail,
    /// The detail a record tool answers at when a call names none.
    answers: AnswerDetail,
    limits: Limits,
    /// How long a call is waited on before it becomes a task (P7).
    patience: Option<Duration>,
    /// The address `--http` serves at, and how.
    http: Option<(String, Http)>,
    /// The files the operator adds to every context.
    added: Added,
}

/// The files the operator adds to every context, each by its path, read
/// once at start: every worker's server is built from the same contents
/// and none reads the disk again.
#[derive(Default)]
struct Added {
    packs: Vec<(String, Arc<[u8]>)>,
    zones: Option<Arc<teistro::ZonePack>>,
    geo: Option<Arc<teistro::GeoTable>>,
    layouts: Vec<(String, Vec<teistro::Layout>)>,
    dashas: Vec<(String, Vec<teistro::DashaDefinition>)>,
    /// Every file's documents, read as JSON and checked together once all
    /// are read.
    profiles: Vec<(String, Vec<serde_json::Value>)>,
}

impl Added {
    /// Reads the file `option` names at `path`, or says why not.
    fn read(&mut self, option: &str, path: Option<String>) -> Result<(), String> {
        let path = path.ok_or_else(|| format!("`{option}` takes a path"))?;
        let why = |why: &dyn std::fmt::Display| format!("{option} {path}: {why}");
        if option == "--pack" {
            let bytes = std::fs::read(&path).map_err(|e| why(&e))?;
            self.packs.push((path, Arc::from(bytes)));
            return Ok(());
        }
        if option == "--zones" {
            let bytes = std::fs::read(&path).map_err(|e| why(&e))?;
            let pack = teistro::ZonePack::from_bytes(&bytes).map_err(|e| why(&e))?;
            self.zones = Some(Arc::new(pack));
            return Ok(());
        }
        let text = std::fs::read_to_string(&path).map_err(|e| why(&e))?;
        if option == "--geo" {
            let table = teistro::GeoTable::from_json(&text).map_err(|e| why(&e))?;
            self.geo = Some(Arc::new(table));
            return Ok(());
        }
        if option == "--profiles" {
            let read: Vec<serde_json::Value> = serde_json::from_str(&text).map_err(|e| why(&e))?;
            self.profiles.push((path, read));
            return Ok(());
        }
        if option == "--layouts" {
            let read =
                teistro::registrations::layouts_from_json(&text, option).map_err(|e| why(&e))?;
            self.layouts.push((path, read));
        } else {
            let read =
                teistro::registrations::dashas_from_json(&text, option).map_err(|e| why(&e))?;
            self.dashas.push((path, read));
        }
        Ok(())
    }
}

fn main() -> ExitCode {
    let mut stderr = std::io::stderr();
    let options = match options(std::env::args().skip(1)) {
        Ok(Some(options)) => options,
        Ok(None) => return ExitCode::SUCCESS,
        Err(why) => {
            let _ = writeln!(stderr, "teistro-mcp: {why}\n\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    if let Some((address, http)) = options.http.clone() {
        return serve_http(options, &address, &http);
    }
    let server = match server(&options) {
        Ok(server) => server,
        Err(why) => {
            let _ = writeln!(stderr, "teistro-mcp: {why}");
            return ExitCode::FAILURE;
        }
    };
    let mut server = server.with_notify(|notification| {
        // A progress line beside the replies; a closed stdout ends the
        // server at its next reply.
        let mut stdout = std::io::stdout().lock();
        let _ = writeln!(stdout, "{notification}").and_then(|()| stdout.flush());
    });
    let lines = reading(server.interrupt(), options.limits.message_bytes);
    for line in lines {
        let line = match line {
            Ok(line) => line,
            Err(why) => {
                let _ = writeln!(stderr, "teistro-mcp: stdin: {why}");
                return ExitCode::FAILURE;
            }
        };
        if let Some(reply) = server.handle_bytes(&line) {
            let mut stdout = std::io::stdout().lock();
            if writeln!(stdout, "{reply}")
                .and_then(|()| stdout.flush())
                .is_err()
            {
                // The host closed its end: nothing is left to answer.
                return ExitCode::SUCCESS;
            }
        }
    }
    ExitCode::SUCCESS
}

/// Every line of stdin, read on a thread of its own so a cancellation is
/// heard while a call computes: a `notifications/cancelled` is handed to
/// `interrupt` as it arrives, and every other line is queued for the
/// server in order.
fn reading(
    interrupt: Interrupt,
    most: Option<usize>,
) -> std::sync::mpsc::Receiver<std::io::Result<Vec<u8>>> {
    let (send, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut stdin = std::io::stdin().lock();
        loop {
            let mut line = Vec::new();
            match read_line(&mut stdin, most, &mut line) {
                Ok(false) => return,
                Ok(true) => {}
                Err(why) => {
                    let _ = send.send(Err(why));
                    return;
                }
            }
            if line.trim_ascii().is_empty() {
                continue;
            }
            if let Some(id) = cancelled(&line) {
                interrupt.cancel(&id);
                continue;
            }
            if send.send(Ok(line)).is_err() {
                return;
            }
        }
    });
    lines
}

/// The request a `notifications/cancelled` line cancels, or None for any
/// other line; only a line naming the method is parsed here.
fn cancelled(line: &[u8]) -> Option<serde_json::Value> {
    const METHOD: &[u8] = b"notifications/cancelled";
    if !line.windows(METHOD.len()).any(|window| window == METHOD) {
        return None;
    }
    let message: serde_json::Value = serde_json::from_slice(line).ok()?;
    if message.get("method")?.as_str()? != "notifications/cancelled" || message.get("id").is_some()
    {
        return None;
    }
    message.get("params")?.get("requestId").cloned()
}

/// The next line of `input` into `line`, without its newline; false at
/// the end of input. A line longer than `most` keeps its first `most + 1`
/// bytes and the rest is read past, so the server refuses it without
/// holding it.
fn read_line(
    input: &mut impl BufRead,
    most: Option<usize>,
    line: &mut Vec<u8>,
) -> std::io::Result<bool> {
    line.clear();
    let room = most.map_or(usize::MAX, |most| most.saturating_add(1));
    let mut read_any = false;
    loop {
        let buffer = match input.fill_buf() {
            Ok(buffer) => buffer,
            Err(why) if why.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(why) => return Err(why),
        };
        if buffer.is_empty() {
            return Ok(read_any);
        }
        read_any = true;
        let (taken, ended) = match buffer.iter().position(|byte| *byte == b'\n') {
            Some(at) => (at, true),
            None => (buffer.len(), false),
        };
        let kept = taken.min(room.saturating_sub(line.len()));
        line.extend_from_slice(buffer.get(..kept).unwrap_or_default());
        input.consume(if ended { taken + 1 } else { taken });
        if ended {
            return Ok(true);
        }
    }
}

/// Serves HTTP at `address` until the listener fails; the first line on
/// stderr names the endpoint, port and all.
fn serve_http(options: Options, address: &str, http: &Http) -> ExitCode {
    let mut stderr = std::io::stderr();
    let listener = match TcpListener::bind(address) {
        Ok(listener) => listener,
        Err(why) => {
            let _ = writeln!(stderr, "teistro-mcp: --http {address}: {why}");
            return ExitCode::FAILURE;
        }
    };
    let bound = listener.local_addr();
    let shown = bound
        .as_ref()
        .map_or_else(|_| address.to_owned(), ToString::to_string);
    let _ = writeln!(stderr, "teistro-mcp: serving http://{shown}{}", http.path);
    if !bound.is_ok_and(|bound| bound.ip().is_loopback()) {
        let _ = writeln!(
            stderr,
            "teistro-mcp: listening beyond loopback; the server checks no credentials"
        );
    }
    let make: Arc<MakeServer> = Arc::new(move || server(&options));
    match http::serve(&listener, http, &make) {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            let _ = writeln!(stderr, "teistro-mcp: {why}");
            ExitCode::FAILURE
        }
    }
}

/// The server the options name: the plugin loaded ahead of the engine
/// when there is one.
fn server(options: &Options) -> Result<Server, teistro::Error> {
    let mut server = engine(options)?
        .with_detail(options.detail)
        .with_answers(options.answers)
        .with_limits(options.limits)
        .with_task_patience(options.patience);
    for (path, bytes) in &options.added.packs {
        server = server.with_pack(Arc::clone(bytes)).map_err(|refusal| {
            teistro::Error::new(teistro::Status::Pack, format!("--pack {path}: {refusal}"))
                .with_field("bytes")
        })?;
    }
    if let Some(zones) = &options.added.zones {
        server = server.with_zones(Arc::clone(zones));
    }
    if let Some(geo) = &options.added.geo {
        server = server.with_geo(Arc::clone(geo) as Arc<dyn teistro::GeoProvider>);
    }
    // The file's path before the registry's refusal, which names the row
    // by its place among the server's (`dashas[0].span`).
    let from = |option: &str, path: &str| {
        let prefix = format!("{option} {path}: ");
        move |mut refusal: teistro::Error| {
            refusal.message.insert_str(0, &prefix);
            refusal
        }
    };
    for (path, layouts) in &options.added.layouts {
        for layout in layouts {
            server = server
                .with_layout(layout.clone())
                .map_err(from("--layouts", path))?;
        }
    }
    if !options.added.profiles.is_empty() {
        let paths: Vec<&str> = options
            .added
            .profiles
            .iter()
            .map(|(path, _)| path.as_str())
            .collect();
        let every: Vec<&serde_json::Value> = options
            .added
            .profiles
            .iter()
            .flat_map(|(_, read)| read)
            .collect();
        let profiles = teistro::settings::ConsumerProfiles::from_json(
            &serde_json::to_string(&every).unwrap_or_default(),
        )
        .map_err(from("--profiles", &paths.join(", ")))?;
        server = server
            .with_profiles(profiles)
            .map_err(from("--profiles", &paths.join(", ")))?;
    }
    for (path, dashas) in &options.added.dashas {
        for definition in dashas {
            server = server
                .with_dasha_system(definition.clone())
                .map_err(from("--dashas", path))?;
        }
    }
    Ok(server)
}

/// The server computing with the engine the options name: the plugin
/// loaded ahead of it when there is one.
fn engine(options: &Options) -> Result<Server, teistro::Error> {
    let Some(path) = &options.plugin else {
        return Ok(Server::new(options.engine));
    };
    #[allow(
        unsafe_code,
        reason = "loading the adapter the operator named, the one unsafe call in this crate"
    )]
    // SAFETY: the operator named this library on the server's own command
    // line, which is the trust the binary itself runs with.
    let adapter = unsafe { Adapter::load(path, options.plugin_config.as_deref()) }?;
    Server::with_plugin(options.engine, adapter)
}

/// The options the command line names, `None` when it asked only for
/// help or the version, which are written here.
fn options(mut args: impl Iterator<Item = String>) -> Result<Option<Options>, String> {
    let mut engine = Engine::Builtin;
    let (mut plugin, mut plugin_config) = (None, None);
    let mut detail = Detail::default();
    let mut answers = AnswerDetail::Brief;
    let mut limits = Limits::default();
    let mut patience = Some(TASK_PATIENCE);
    let (mut address, mut workers, mut origins) = (None, None, Vec::new());
    let mut rate = None;
    let mut added = Added::default();
    let mut stdout = std::io::stdout();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                let _ = write!(stdout, "{USAGE}");
                return Ok(None);
            }
            "--version" | "-V" => {
                let _ = writeln!(
                    stdout,
                    "teistro-mcp {} (revisions {MODERN} and {LEGACY})",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(None);
            }
            "--ephemeris" => engine = named(&arg, args.next())?,
            "--plugin" => plugin = Some(args.next().ok_or("`--plugin` takes a path")?),
            "--plugin-config" => {
                plugin_config = Some(args.next().ok_or("`--plugin-config` takes JSON")?);
            }
            "--schemas" => detail = named(&arg, args.next())?,
            "--answers" => answers = named(&arg, args.next())?,
            "--max-message-bytes" => limits.message_bytes = bound(&arg, args.next())?,
            "--max-items" => limits.items = bound(&arg, args.next())?,
            "--max-days" => limits.days = bound(&arg, args.next())?,
            "--max-years" => limits.years = bound(&arg, args.next())?,
            "--task-after" => {
                patience = bound::<u64>(&arg, args.next())?.map(Duration::from_millis);
            }
            "--http" => address = Some(args.next().ok_or("`--http` takes an address")?),
            "--http-workers" => {
                let count = args.next().ok_or("`--http-workers` takes a count")?;
                workers = Some(
                    count
                        .parse::<usize>()
                        .ok()
                        .filter(|count| *count > 0)
                        .ok_or_else(|| format!("`--http-workers` takes a count, not `{count}`"))?,
                );
            }
            "--pack" | "--zones" | "--geo" | "--layouts" | "--dashas" | "--profiles" => {
                added.read(&arg, args.next())?;
            }
            "--http-rate" => rate = Some(bound::<u32>(&arg, args.next())?),
            "--allow-origin" => {
                origins.push(args.next().ok_or("`--allow-origin` takes an origin")?);
            }
            _ => return Err(format!("no option `{arg}`")),
        }
    }
    if plugin_config.is_some() && plugin.is_none() {
        return Err(String::from("`--plugin-config` configures a `--plugin`"));
    }
    if address.is_none() && (workers.is_some() || rate.is_some() || !origins.is_empty()) {
        return Err(String::from(
            "`--http-workers`, `--http-rate` and `--allow-origin` configure `--http`",
        ));
    }
    let http = address.map(|address| {
        let shipped = Http::default();
        let http = Http {
            workers: workers.unwrap_or(shipped.workers),
            origins,
            message_bytes: limits.message_bytes,
            rate: rate.unwrap_or(shipped.rate),
            ..shipped
        };
        (address, http)
    });
    Ok(Some(Options {
        engine,
        plugin,
        plugin_config,
        detail,
        answers,
        limits,
        patience,
        http,
        added,
    }))
}

/// A set an option names one member of.
trait Named: Sized {
    /// The set, as the refusal names it.
    const WHAT: &'static str;
    /// The word for one name.
    const TAKES: &'static str;
    /// Every name the set answers to.
    const NAMES: &'static [&'static str];
    /// The member `name` names.
    fn from_name(name: &str) -> Option<Self>;
}

impl Named for Engine {
    const WHAT: &'static str = "ephemeris";
    const TAKES: &'static str = "name";
    const NAMES: &'static [&'static str] = &Engine::NAMES;
    fn from_name(name: &str) -> Option<Self> {
        Engine::from_name(name)
    }
}

impl Named for Detail {
    const WHAT: &'static str = "schema detail";
    const TAKES: &'static str = "detail";
    const NAMES: &'static [&'static str] = &Detail::NAMES;
    fn from_name(name: &str) -> Option<Self> {
        Detail::from_name(name)
    }
}

impl Named for AnswerDetail {
    const WHAT: &'static str = "answer detail";
    const TAKES: &'static str = "detail";
    const NAMES: &'static [&'static str] = &AnswerDetail::NAMES;
    fn from_name(name: &str) -> Option<Self> {
        AnswerDetail::from_name(name)
    }
}

/// The member of a set `option` names, refused with the names there are.
fn named<T: Named>(option: &str, value: Option<String>) -> Result<T, String> {
    let name = value.ok_or_else(|| format!("`{option}` takes a {}", T::TAKES))?;
    T::from_name(&name).ok_or_else(|| {
        format!(
            "no {} `{name}`; the {}s are {}",
            T::WHAT,
            T::TAKES,
            T::NAMES.join(", ")
        )
    })
}

/// A bound as the command line writes it: a count, or `none`.
fn bound<T: std::str::FromStr>(option: &str, value: Option<String>) -> Result<Option<T>, String> {
    let value = value.ok_or_else(|| format!("`{option}` takes a count or `none`"))?;
    if value == "none" {
        return Ok(None);
    }
    value
        .parse()
        .map(Some)
        .map_err(|_| format!("`{option}` takes a count or `none`, not `{value}`"))
}

#[cfg(test)]
#[cfg_attr(coverage_nightly, coverage(off))]
mod tests {
    #![allow(clippy::unwrap_used, reason = "tests fail by panicking")]

    use std::io::BufReader;

    use super::*;

    /// A line the reader's buffer holds only in pieces is read whole, and
    /// one past the bound keeps its first `most + 1` bytes. A pipe hands a
    /// long message over in chunks or all at once as the system pleases,
    /// so the arm reading a piece with no newline in it is held here and
    /// not left to the stdio tests' timing (verify's mcp branch floor read
    /// 81.2% on one run and 80.8% on the next, 2026-11-24).
    #[test]
    fn a_line_read_in_pieces_is_read_whole() {
        let mut input = BufReader::with_capacity(4, &b"{\"a\":12345}\nlonger than six\nlast"[..]);
        let mut line = Vec::new();
        assert!(read_line(&mut input, None, &mut line).unwrap());
        assert_eq!(line, b"{\"a\":12345}");
        assert!(read_line(&mut input, Some(6), &mut line).unwrap());
        assert_eq!(line, b"longer ");
        assert!(read_line(&mut input, None, &mut line).unwrap());
        assert_eq!(line, b"last");
        assert!(!read_line(&mut input, None, &mut line).unwrap());
    }
}
