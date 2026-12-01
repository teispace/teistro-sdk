//! `docs/05-testing/wasm-speed-measured.md`: what an app pays on wasm,
//! rendered from the records `cargo xtask measure-wasm-speed` writes, one
//! file per machine in `docs/05-testing/wasm-speed/`, and the gate on them
//! (consumer brief SR-120).
//!
//! `bindings/wasm/speed.mjs` times the app-speed page's requests over the
//! built-in ephemeris twice in one Node: through the Node addon, which is
//! the SDK compiled for the machine, and through the wasm module. Both
//! sides are the same Rust behind the same JavaScript layer, so their ratio
//! is what compiling to wasm costs, free of the machine and the commit. The
//! gate holds the module's median to [`CEILING`]× the addon's where their
//! ranges are apart, every figure to the results schema (`measured.rs`),
//! and every record to carry each request on both sides.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::binding::build;
use crate::generated::{Output, check, write};
use crate::measured::{Figure, ratio, version};

const PAGE: &str = "docs/05-testing/wasm-speed-measured.md";
const RECORDED: &str = "docs/05-testing/wasm-speed";
const HARNESS: &str = "bindings/wasm/speed.mjs";

/// The two sides, in the order the page prints them, each with what it is.
const SIDES: [(&str, &str); 2] = [
    ("node", "the Node addon, the SDK compiled for the machine"),
    ("wasm", "the wasm module, in the same Node"),
];

/// The requests every side times, and what each asks: the app-speed page's
/// (`05-testing/app-speed-measured.md`) that the JavaScript layer asks the
/// same way, at the same place, dates and instant.
const REQUESTS: [(&str, &str); 8] = [
    ("open", "a context opened"),
    ("day", "one almanac day"),
    ("month", "a month grid, 42 days in one call"),
    ("year", "a year of almanac days"),
    ("festivals", "a year of the Nepal pack's festivals"),
    ("changes", "a year of change points"),
    ("muhurta", "a 90-day marriage muhurta search, with its days"),
    ("chart", "a birth chart with its Vimshottari"),
];

/// How far past the addon's median the module's may run. The module is
/// the same code with no native SIMD, 32-bit pointers and a libm compiled
/// in, so it is slower by a constant factor; three times is the bound a
/// regression in the module alone (a lost optimisation, an allocator
/// change, a JavaScript copy per call) crosses, and wall-time noise on the
/// one side does not.
const CEILING: f64 = 3.0;

#[derive(Clone, Debug, Deserialize, Serialize)]
struct Timed {
    side: String,
    request: String,
    runs: usize,
    median_ms: f64,
    min_ms: f64,
    max_ms: f64,
}

impl Timed {
    fn figure(&self) -> Figure {
        Figure {
            runs: self.runs,
            median: self.median_ms,
            min: self.min_ms,
            max: self.max_ms,
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
struct Record {
    os: String,
    arch: String,
    commit: String,
    /// The Node both sides ran in.
    node: String,
    figures: Vec<Timed>,
}

impl Record {
    fn figure(&self, side: &str, request: &str) -> Option<&Timed> {
        self.figures
            .iter()
            .find(|t| t.side == side && t.request == request)
    }

    /// The module's figure over the addon's for `request`, where both are.
    fn over_native(&self, request: &str) -> Option<crate::measured::Comparison> {
        Some(ratio(
            &self.figure("wasm", request)?.figure(),
            &self.figure("node", request)?.figure(),
        ))
    }
}

fn recorded(root: &Path) -> Result<Vec<(String, Record)>, String> {
    crate::measured::records(root, RECORDED, "cargo xtask measure-wasm-speed")
}

/// Every figure that is no claim, every one a record lacks and every
/// module median past its ceiling, as sentences.
fn faults(records: &[(String, Record)]) -> Vec<String> {
    let mut found = Vec::new();
    for (name, record) in records {
        found.extend(crate::measured::dirty(name, &record.commit));
        for t in &record.figures {
            if let Some(fault) = t.figure().fault() {
                found.push(format!(
                    "{name}: `{}` on {}, in ms, is {fault}",
                    t.request, t.side
                ));
            }
        }
        for (request, _) in REQUESTS {
            for (side, _) in SIDES {
                if record.figure(side, request).is_none() {
                    found.push(format!(
                        "{name}: no `{request}` figure on {side}; re-record with \
                         `cargo xtask measure-wasm-speed`"
                    ));
                }
            }
            if let Some(crate::measured::Comparison::Measured(over)) = record.over_native(request)
                && over > CEILING
            {
                found.push(format!(
                    "{name}: `{request}` on wasm took {over:.2}× the Node addon's, past {CEILING}×"
                ));
            }
        }
    }
    found
}

/// Milliseconds as the app-speed page prints them.
fn ms(value: f64) -> String {
    if value >= 100.0 {
        format!("{value:.0}")
    } else if value >= 10.0 {
        format!("{value:.1}")
    } else if value >= 1.0 {
        format!("{value:.2}")
    } else {
        format!("{value:.3}")
    }
}

fn section(name: &str, record: &Record) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "## `{name}`\n\n{} {}, commit `{}`, Node {}.\n",
        record.os, record.arch, record.commit, record.node
    );
    let _ = writeln!(out, "| request | Node addon | wasm | wasm ÷ addon |");
    let _ = writeln!(out, "|---|---:|---:|---:|");
    for (request, asks) in REQUESTS {
        let cell = |side: &str| {
            record
                .figure(side, request)
                .map_or_else(|| String::from("not recorded"), |t| ms(t.median_ms))
        };
        let over = record.over_native(request).map_or_else(
            || String::from("—"),
            |comparison| {
                comparison.render(|r| {
                    let mark = if r > CEILING { " **over**" } else { "" };
                    format!("{r:.2}×{mark}")
                })
            },
        );
        let _ = writeln!(
            out,
            "| {request} ({asks}) | {} | {} | {over} |",
            cell("node"),
            cell("wasm")
        );
    }
    let _ = writeln!(
        out,
        "\nMedians in milliseconds. The spread of every figure:\n"
    );
    let _ = writeln!(out, "| side | request | runs | fastest | slowest |");
    let _ = writeln!(out, "|---|---|---:|---:|---:|");
    for t in &record.figures {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} |",
            t.side,
            t.request,
            t.runs,
            ms(t.min_ms),
            ms(t.max_ms)
        );
    }
    out
}

fn page(records: &[(String, Record)]) -> String {
    let mut out = String::from("# What an app pays on wasm\n\n");
    let _ = writeln!(
        out,
        "Status: `generated` by `cargo xtask wasm-speed` from `{RECORDED}/*.json`, gated by \
         `check-wasm-speed`. Do not edit. Each record is written by `cargo xtask \
         measure-wasm-speed`, which builds the Node addon in release, stages the wasm package \
         as the wasm binding's check does, and runs `{HARNESS}` (consumer brief SR-120).\n"
    );
    let _ = writeln!(
        out,
        "The harness asks the app-speed page's requests (`05-testing/app-speed-measured.md`) \
         over the built-in ephemeris, the only one a module carries, under the \
         `parashari-classical` profile in `ne-Deva-NP`, at Kathmandu on UTC+05:45. Every run \
         opens a fresh context, so the call memo starts empty, after one untimed run that pays the first call's compile and decode, and each request is timed on \
         both sides before the next, so the two share the machine's state. Both sides are the \
         same Rust behind the same JavaScript layer, so **wasm ÷ addon** is what compiling to \
         wasm costs, whatever the machine. The gate fails a module median past {CEILING}× the \
         addon's, where the two figures' fastest-to-slowest ranges are apart (`within spread` \
         where they meet), a figure from fewer than three runs or whose median lies outside its \
         own range, and a record missing a request on a side or measured from a tree with \
         changes.\n"
    );
    for (side, what) in SIDES {
        let _ = writeln!(out, "- **{side}**: {what}");
    }
    out.push('\n');
    let found = faults(records);
    if !found.is_empty() {
        let _ = writeln!(out, "**Not a claim:**\n");
        for line in &found {
            let _ = writeln!(out, "- {line}");
        }
        out.push('\n');
    }
    for (name, record) in records {
        out.push_str(&section(name, record));
        out.push('\n');
    }
    out.truncate(out.trim_end().len());
    out.push('\n');
    out
}

fn outputs(root: &Path) -> Result<(Vec<Output>, Vec<String>), i32> {
    match recorded(root) {
        Ok(records) => Ok((vec![Output::new(PAGE, page(&records))], faults(&records))),
        Err(message) => {
            eprintln!("{message}");
            Err(1)
        }
    }
}

/// Writes the page.
pub(crate) fn generate(root: &Path) -> i32 {
    match outputs(root) {
        Ok((outputs, _)) => write(root, &outputs),
        Err(code) => code,
    }
}

/// Regenerates the page in memory, fails on any difference, and fails a
/// figure that is no claim, a record that lacks one, or a module median
/// past its ceiling.
pub(crate) fn check_generated(root: &Path) -> i32 {
    match outputs(root) {
        Ok((outputs, found)) => {
            for line in &found {
                println!("FAIL  {line}");
            }
            let page = check(root, &outputs, "cargo xtask wasm-speed");
            if found.is_empty() { page } else { 1 }
        }
        Err(code) => code,
    }
}

/// Builds both sides, runs the harness, and writes this machine's record
/// and the page.
pub(crate) fn measure(root: &Path) -> i32 {
    match harness(root).and_then(|record| crate::measured::write_record(root, RECORDED, &record)) {
        Ok(()) => generate(root),
        Err(message) => {
            println!("FAIL  {message}");
            1
        }
    }
}

fn harness(root: &Path) -> Result<Record, String> {
    let unbuilt = |what: &str| format!("{what} did not build");
    build(root, "teistro-node", "the Node addon").map_err(|()| unbuilt("the Node addon"))?;
    crate::node_binding::install_addon(root).map_err(|()| unbuilt("the Node addon"))?;
    let staged = root.join(crate::wasm_binding::STAGED);
    crate::wasm_binding::stage(root, &staged).map_err(|()| unbuilt("the wasm package"))?;
    let output = Command::new("node")
        .arg(root.join(HARNESS))
        .arg(&staged)
        .arg(root.join("bindings/node"))
        .current_dir(root)
        .output()
        .map_err(|e| format!("the harness did not start: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "the harness failed:\n{}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    let figures = String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| serde_json::from_str::<Timed>(line).map_err(|e| format!("{line}: {e}")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Record {
        os: String::from(std::env::consts::OS),
        arch: String::from(std::env::consts::ARCH),
        commit: crate::measured::commit(root),
        node: version("node", "--version"),
        figures,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn timed(side: &str, request: &str, median: f64, min: f64, max: f64) -> Timed {
        Timed {
            side: String::from(side),
            request: String::from(request),
            runs: 5,
            median_ms: median,
            min_ms: min,
            max_ms: max,
        }
    }

    /// Every request on both sides, the module at twice the addon.
    fn whole() -> Record {
        let figures = REQUESTS
            .iter()
            .flat_map(|(request, _)| {
                [
                    timed("node", request, 10.0, 9.0, 11.0),
                    timed("wasm", request, 20.0, 19.0, 21.0),
                ]
            })
            .collect();
        Record {
            os: String::from("macos"),
            arch: String::from("aarch64"),
            commit: String::from("abc"),
            node: String::from("v24"),
            figures,
        }
    }

    #[test]
    fn a_whole_record_inside_its_ceiling_is_a_claim() {
        let records = vec![(String::from("m"), whole())];
        assert_eq!(faults(&records), Vec::<String>::new());
        assert!(page(&records).contains("| day (one almanac day) | 10.0 | 20.0 | 2.00× |"));
    }

    #[test]
    fn a_module_past_its_ceiling_or_a_missing_figure_is_named() {
        let mut record = whole();
        record
            .figures
            .retain(|t| !(t.side == "node" && t.request == "chart"));
        for t in &mut record.figures {
            if t.side == "wasm" && t.request == "month" {
                *t = timed("wasm", "month", 40.0, 39.0, 41.0);
            }
        }
        let found = faults(&[(String::from("m"), record)]);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].contains("`month` on wasm took 4.00×"), "{found:?}");
        assert!(found[1].contains("no `chart` figure on node"), "{found:?}");
    }

    #[test]
    fn a_module_within_the_addons_spread_is_no_ratio() {
        let mut record = whole();
        for t in &mut record.figures {
            if t.side == "wasm" && t.request == "open" {
                *t = timed("wasm", "open", 50.0, 10.5, 60.0);
            }
        }
        let records = vec![(String::from("m"), record)];
        assert_eq!(faults(&records), Vec::<String>::new());
        assert!(page(&records).contains("| within spread |"));
    }
}
