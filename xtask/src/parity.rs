//! The parity gate: one scenario through every binding, and the reports
//! compared. It is the gate the architecture asks for, that the bindings
//! are one SDK and not three
//! (`02-architecture/07-binding-architecture.md`).
//!
//! Each runner (`bindings/node/parity.mjs`,
//! `bindings/dart/bin/parity.dart`, `bindings/python/parity.py`, and the
//! Node runner again from inside the staged wasm package) walks the
//! same scenario through its own ergonomic layer and prints
//! `key<TAB>value` lines sorted by key. Nothing here says what a value
//! should be: the point is that the bindings agree with **each other**, so
//! a fact written into this file could only weaken it.
//!
//! # Values, and shape
//!
//! Most of what a runner prints is what its binding **answered**. The
//! `surface.*` lines are what it is **shaped** like: each key is a
//! canonical `area.operation` path and the member the runner references
//! beside it is that binding's own spelling of it. A binding that moved
//! an operation to another area, or renamed one, prints a key the others
//! do not, and the comparison below reports it as missing on one side and
//! extra on the other.
//!
//! That is the gap `03-design/surface-areas.md` named: three bindings held
//! to the same values and to no shape at all, so a namespaced surface
//! could drift into three groupings and this gate could not tell a
//! deliberate difference from a mistake.
//!
//! Every report is compared against the first that ran, which is what
//! makes the gate work on a machine with only some of the toolchains: two
//! present are still compared, and a third joins without the others
//! changing.
//!
//! Values are compared as text, except that two numbers are compared as
//! numbers within a relative tolerance, because nine decimals is where
//! two languages' formatting may disagree in the last digit and that is
//! not a difference between the bindings.
//!
//! # The shared examples
//!
//! After the values, the examples every binding carries are run and
//! compared the same way, line for line rather than value for value
//! (`examples.rs`): the same names in each binding, and the same output
//! from each. The scenario says the bindings answer alike; the examples
//! say a reader who copies one gets what the page beside it promised.
//!
//! Run by hand (`cargo xtask check-parity`) and in the nightly matrix; a
//! toolchain that is missing is reported and its runner skipped, and a
//! run with fewer than two reports is nothing to compare.

use std::path::Path;
use std::process::Command;

use crate::binding::{build, library, library_artefact, present};
use crate::examples::{Binding, EXCUSED, Runtime, differences};
use crate::measure::plural;

const NODE: &str = "bindings/node/parity.mjs";
const DART: &str = "bindings/dart/bin/parity.dart";
const PYTHON: &str = "bindings/python/parity.py";
const JAVA: &str = "bindings/java/parity/ParityRunner.java";
/// The Rust surface's runner, which is an example of its own crate
/// rather than a script beside a binding: a Rust consumer runs an
/// example, and `cargo` already knows how.
const RUST: &str = "crates/sdk/examples/parity.rs";
/// Where a number's last digit is allowed to differ. Both reports print
/// nine decimals, so two languages rounding the same double can differ by
/// one in that place and no more; the tolerance is absolute rather than
/// relative, because a relative one on a Julian day would swallow a tenth
/// of a second.
const TOLERANCE: f64 = 2e-9;

/// One binding's report: its lines, in the order it printed them.
struct Report {
    binding: &'static str,
    lines: Vec<(String, String)>,
    /// The keys this report is allowed not to print, or empty when it
    /// must print them all.
    ///
    /// **The Rust surface cannot print the same key set, by design**: a
    /// Rust consumer has no ABI, no build handshake and no result blob,
    /// because Cargo resolved the versions, `Drop` freed the memory and
    /// the crates handed back their own types
    /// (`03-design/rust-consumer-surface.md` §6).
    ///
    /// This was a **count** for four passes, and deliberately weaker
    /// than a list: at 549 absences a list would have had to name detail
    /// the runner simply did not print yet, a graha at a time. At nine
    /// it is a list, which is the stronger gate §7 was waiting for — an
    /// absence that stops being deliberate is now a failure rather than
    /// a number that stopped shrinking.
    absences: &'static [&'static str],
    /// The keys whose value is this build's own and not the SDK's, each
    /// with what it must say instead of agreeing: the wasm runner's
    /// `build-target` names wasm32 where every other names the host.
    own: &'static [(&'static str, &'static str)],
    /// The key prefixes whose lines are computed over the built-in sky's
    /// tier, which this build carries a different one of: held to the
    /// same shape rather than the same numbers (see [`WASM_TIER`]).
    tier: &'static [&'static str],
}

/// The wasm runner's lines computed over the built-in sky.
///
/// The wasm module carries the built-in ephemeris's **compact** tier, to
/// keep within its size budget, where every native build carries the
/// standard one (ADR-0027); the two differ by seconds of a moment and
/// thousandths of a magnitude, each within the bounds its tier is held to
/// in `crates/ephemeris-builtin/tests/eclipses.rs`, and the osculating
/// lunar apogee, read off the Moon's velocity, by a few hundredths of a
/// degree (`03-design/lilith.md`), and the day's lagna table, whose
/// sunrises and cuts move by tens of milliseconds with the Sun's and the
/// nutation's truncation, and its homa ahuti, whose shares begin and end
/// where the Moon's and the Sun's stars change, a second or so apart on
/// the compact tier, and the sky view and the sky pose, whose Moon stands
/// a few ten-thousandths of a degree from the standard tier's, and the
/// moonrise conventions' days and moonrises, a tenth of a second from the
/// standard tier's with the Sun's and the Moon's truncation, and the
/// limbs' angles, a few ten-thousandths of a degree apart, and the
/// season's blackouts, whose bounds are the ingresses and new moons tens of
/// seconds apart on the compact tier. So these lines are
/// held to the same **shape** — every kind, rule and count, and which
/// contacts and stretches exist — and their numbers and hashes are the
/// tier's own. The list fails both ways: a line with a different shape
/// fails, and so does a prefix none of whose lines differ any more,
/// because then the build carries the standard tier and the exception is
/// stale.
const WASM_TIER: [&str; 9] = [
    "eclipses-",
    "lilith-",
    "lagnas-",
    "homa-ahuti-",
    "sky-view-",
    "sky-pose-",
    "moonrise-",
    "limb-angles-",
    "blackouts-",
];

/// The wasm runner's own values: its build's target, which must be a
/// wasm32 one, and the two packs signed over the standard tier's sky,
/// which its compact tier must refuse as another sky's.
const WASM_OWN: [(&str, &str); 3] = [
    ("build-target", "wasm32-"),
    ("packs-change", "refused sky"),
    ("packs-sunrise", "refused sky"),
];

/// Every key the Rust runner does not print, and why each one is not a
/// gap.
///
/// Eight, and they are of two kinds. `abi` and the `build-*` keys are
/// the **boundary's own handshake**: there is no ABI between a Rust
/// consumer and the SDK, and nothing to hand-shake, because Cargo
/// resolved the graph — `sdk`, `catalogue-version` and `default-profile`
/// the runner *does* print, from constants. And `surface.(root).dispose`
/// is the one operation this surface cannot have: a `Context` is dropped,
/// so listing it would be a disagreement where §6 intends an absence.
///
/// `provenance-fnv` was a ninth until the façade's `positions` answered
/// in an envelope: the boundary and the façade now stamp it with one
/// function, so the hash of its canonical JSON is compared like any other
/// value.
const RUST_ABSENCES: [&str; 8] = [
    "abi",
    "build-abi",
    "build-catalogue",
    "build-commit",
    "build-dirty",
    "build-sdk",
    "build-target",
    "surface.(root).dispose",
];

impl Report {
    fn read(
        binding: &'static str,
        output: &str,
        absences: &'static [&'static str],
        own: &'static [(&'static str, &'static str)],
    ) -> Report {
        let lines = output
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        Report {
            binding,
            lines,
            absences,
            own,
            tier: &[],
        }
    }

    /// The report with the key prefixes it computes over its own tier of
    /// the built-in sky.
    fn tiered(self, tier: &'static [&'static str]) -> Report {
        Report { tier, ..self }
    }
}

/// Whether two lines computed over different tiers of one sky have one
/// shape: the same tokens, but for measured numbers (a fraction, a moment
/// and its altitude `at@alt`, a stretch `from..to`) and hashes, which are
/// each tier's own. A whole number is a count and must agree.
fn same_shape(left: &str, right: &str) -> bool {
    fn free(token: &str) -> bool {
        let hash = token.len() == 64 && token.bytes().all(|b| b.is_ascii_hexdigit());
        let measured = token.contains('.')
            && token
                .split(['@', '.'])
                .filter(|piece| !piece.is_empty())
                .all(|piece| {
                    let digits = piece.strip_prefix('-').unwrap_or(piece);
                    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
                });
        hash || measured
    }
    let (a, b): (Vec<&str>, Vec<&str>) = (
        left.split_whitespace().collect(),
        right.split_whitespace().collect(),
    );
    a.len() == b.len()
        && a.iter()
            .zip(&b)
            .all(|(x, y)| x == y || (free(x) && free(y)))
}

/// Whether two values say the same thing, as text or as numbers.
fn agree(left: &str, right: &str) -> bool {
    if left == right {
        return true;
    }
    match (left.parse::<f64>(), right.parse::<f64>()) {
        (Ok(a), Ok(b)) => (a - b).abs() <= TOLERANCE,
        _ => false,
    }
}

/// Compares two reports and prints every difference; the count is the
/// number of keys that disagree, are missing, or are extra.
fn compare(left: &Report, right: &Report) -> usize {
    let mut differences = 0;
    let mut left_keys: Vec<&str> = left.lines.iter().map(|(k, _)| k.as_str()).collect();
    let mut right_keys: Vec<&str> = right.lines.iter().map(|(k, _)| k.as_str()).collect();
    left_keys.sort_unstable();
    right_keys.sort_unstable();
    let mut absent: Vec<&str> = Vec::new();
    for key in &left_keys {
        if !right_keys.contains(key) {
            if right.absences.contains(key) {
                absent.push(key);
                continue;
            }
            println!(
                "      {key}: {} has it, {} does not",
                left.binding, right.binding
            );
            differences += 1;
        }
    }
    // Named, not counted, and **the list is exhaustive both ways**: an
    // absence not on it failed above, and one on it that the runner has
    // started printing fails here. A declared absence that stops being
    // deliberate is a failed gate rather than a number nobody watched.
    for declared in right.absences {
        if right_keys.contains(declared) {
            println!(
                "      {declared}: declared absent from {} and printed anyway; take it off the list",
                right.binding
            );
            differences += 1;
        } else if !left_keys.contains(declared) {
            println!(
                "      {declared}: declared absent from {} and {} does not print it either; the entry is stale",
                right.binding, left.binding
            );
            differences += 1;
        }
    }
    if !absent.is_empty() {
        println!(
            "      {} does not print {}, which §6 of `03-design/rust-consumer-surface.md` accounts for",
            right.binding,
            absent.join(", ")
        );
    }
    for key in &right_keys {
        if !left_keys.contains(key) {
            println!(
                "      {key}: {} has it, {} does not",
                right.binding, left.binding
            );
            differences += 1;
        }
    }
    for (key, value) in &left.lines {
        let Some((_, other)) = right.lines.iter().find(|(k, _)| k == key) else {
            continue;
        };
        // A build's own value is held to what it must say, not to the
        // other report: it is the one line that is meant to differ.
        if let Some((_, prefix)) = right.own.iter().find(|(own, _)| own == key) {
            if !other.starts_with(prefix) {
                println!(
                    "      {key}: {} says `{other}`, which is not its own build's (`{prefix}…`)",
                    right.binding
                );
                differences += 1;
            }
            continue;
        }
        // A line over the built-in sky's other tier is held to its shape.
        if right.tier.iter().any(|prefix| key.starts_with(prefix)) {
            if !same_shape(value, other) {
                println!(
                    "      {key}: {} says `{value}`, {} says `{other}`, which is not the same shape",
                    left.binding, right.binding
                );
                differences += 1;
            }
            continue;
        }
        if !agree(value, other) {
            println!(
                "      {key}: {} says `{value}`, {} says `{other}`",
                left.binding, right.binding
            );
            differences += 1;
        }
    }
    // Both ways: a tier exception none of whose lines differ is stale.
    for prefix in right.tier {
        let differs = left.lines.iter().any(|(key, value)| {
            key.starts_with(prefix)
                && right
                    .lines
                    .iter()
                    .find(|(k, _)| k == key)
                    .is_some_and(|(_, other)| !agree(value, other))
        });
        if !differs {
            println!(
                "      {prefix}…: declared another tier's in {} and every line agrees; take it off the list",
                right.binding
            );
            differences += 1;
        }
    }
    differences
}

/// Runs one binding's report, or `None` when the runner failed, which is
/// printed either way. Each caller sets the directory its runner expects.
fn run(
    packs: &Path,
    binding: &'static str,
    command: &mut Command,
    absences: &'static [&'static str],
    own: &'static [(&'static str, &'static str)],
) -> Option<Report> {
    match command.env(PACKS, packs).output() {
        Ok(output) if output.status.success() => {
            let text = String::from_utf8_lossy(&output.stdout).to_string();
            let report = Report::read(binding, &text, absences, own);
            if report.lines.is_empty() {
                println!("FAIL  the {binding} runner printed no report");
                return None;
            }
            println!(
                "ok    the {binding} runner printed {} values",
                report.lines.len()
            );
            Some(report)
        }
        Ok(output) => {
            println!(
                "FAIL  the {binding} runner failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            );
            None
        }
        Err(error) => {
            println!("FAIL  the {binding} runner did not start: {error}");
            None
        }
    }
}

/// Every runner this machine can try, run, with how many were tried.
///
/// The count is the point: a runner there is no toolchain for is skipped
/// and never counted, and a runner that was tried and **failed** is
/// counted and missing, which is what the verdict turns on.
fn collect(
    root: &Path,
    has_node: bool,
    has_dart: bool,
    python: &str,
    has_python: bool,
) -> Option<(Vec<Report>, usize)> {
    let packs = signed_packs(root)?;
    let mut reports = Vec::new();
    let mut attempted = 0usize;
    if has_node {
        if build(root, "teistro-node", "the Node addon").is_err() {
            return None;
        }
        let built = root
            .join("target/release")
            .join(super::node_binding::addon_artefact());
        if std::fs::copy(&built, root.join(super::node_binding::ADDON)).is_err() {
            println!("FAIL  the Node addon could not be copied into the package");
            return None;
        }
        attempted += 1;
        reports.extend(run(
            &packs,
            "Node",
            Command::new("node").arg(NODE).current_dir(root),
            &[],
            &[],
        ));
    } else {
        crate::skip::skip(format_args!("{NODE}: no `node` on this machine"));
    }
    if has_dart {
        let library = root.join("target/release").join(library_artefact());
        attempted += 1;
        reports.extend(run(
            &packs,
            "Dart",
            Command::new("dart")
                .args(["run", "bin/parity.dart"])
                .env("TEISTRO_LIBRARY", &library)
                .current_dir(root.join("bindings/dart")),
            &[],
            &[],
        ));
    } else {
        crate::skip::skip(format_args!("{DART}: no `dart` on this machine"));
    }
    if has_python {
        let library = root.join("target/release").join(library_artefact());
        attempted += 1;
        reports.extend(run(
            &packs,
            "Python",
            crate::binding::python_command(python)
                .arg("parity.py")
                .env("TEISTRO_LIBRARY", &library)
                .env("PYTHONPATH", root.join("bindings/python"))
                .current_dir(root.join("bindings/python")),
            &[],
            &[],
        ));
    } else {
        crate::skip::skip(format_args!("{PYTHON}: no `{python}` on this machine"));
    }
    reports.extend(java(root, &packs, &mut attempted));
    // The Rust surface's own runner. No `present` check: it is an
    // example of a workspace crate, so a machine that can run this gate
    // can run it.
    println!("run   {RUST}");
    attempted += 1;
    reports.extend(run(
        &packs,
        "Rust",
        Command::new(crate::binding::cargo())
            .args(["run", "--quiet", "-p", "teistro", "--example", "parity"])
            .current_dir(root),
        &RUST_ABSENCES,
        &[],
    ));
    // The wasm package, when this machine can build one: the Node runner
    // again, from inside the staged package, so its `./lib/index.js` is
    // the package's and its native half the wasm module. Tried and failed
    // counts as the others do.
    if has_node && crate::wasm_binding::target_installed() {
        let staged = root.join(crate::wasm_binding::STAGED);
        attempted += 1;
        let ran = crate::wasm_binding::stage(root, &staged).and_then(|()| {
            std::fs::copy(root.join(NODE), staged.join("parity.mjs"))
                .map(|_| ())
                .map_err(|e| println!("FAIL  the parity runner did not copy: {e}"))
        });
        if ran.is_ok() {
            reports.extend(
                run(
                    &packs,
                    "wasm",
                    Command::new("node").arg("parity.mjs").current_dir(&staged),
                    &[],
                    &WASM_OWN,
                )
                .map(|report| report.tiered(&WASM_TIER)),
            );
        }
    } else {
        crate::skip::excused(
            "the wasm runner: needs `node` and the `wasm32-unknown-unknown` target",
            "one row of the matrix builds the target and compares it",
        );
    }

    Some((reports, attempted))
}

/// The variable naming the directory of the two signed packs.
const PACKS: &str = "TEISTRO_PARITY_PACKS";

/// Has the Rust runner write and sign a change pack and a sunrise pack of
/// this build's sky, for every runner to load: a pack is of one library's
/// sky, so none can be pinned in the runners as the zone pack is.
fn signed_packs(root: &Path) -> Option<std::path::PathBuf> {
    let packs = root.join("target/parity-packs");
    if let Err(error) = std::fs::create_dir_all(&packs) {
        println!("FAIL  {}: {error}", packs.display());
        return None;
    }
    let written = Command::new(crate::binding::cargo())
        .args(["run", "--quiet", "-p", "teistro", "--example", "parity"])
        .args(["--", "--write-packs"])
        .env(PACKS, &packs)
        .current_dir(root)
        .status();
    if written.is_ok_and(|status| status.success()) {
        return Some(packs);
    }
    println!("FAIL  the Rust runner wrote no signed packs");
    None
}

/// Whether this machine has a JDK to compile and run the Java runner.
fn has_java() -> bool {
    present("javac", "--version") && present("java", "--version")
}

/// The Java runner's report, counted as attempted when this machine has a
/// JDK to try it with; `None` when it was skipped or failed.
fn java(root: &Path, packs: &Path, attempted: &mut usize) -> Option<Report> {
    if !has_java() {
        crate::skip::skip(format_args!(
            "{JAVA}: no `javac` and `java` on this machine"
        ));
        return None;
    }
    *attempted += 1;
    let library = root.join("target/release").join(library_artefact());
    let Some(mut command) = crate::java_binding::parity(root, &library) else {
        println!("FAIL  the Java runner did not compile");
        return None;
    };
    run(packs, "Java", &mut command, &[], &[])
}

pub(crate) fn check(root: &Path) -> i32 {
    let has_node = present("node", "--version");
    let has_dart = present("dart", "--version");
    let python = crate::binding::python();
    let has_python = present(&python, "--version");
    let ran = has_node || has_dart || has_python || has_java();
    if !ran {
        crate::skip::skip(format_args!(
            "no `node`, `dart`, `{python}` or `java` on this machine; the parity gate needs two of them"
        ));
        return 0;
    }
    if library(root).is_err() {
        return 1;
    }
    let Some((reports, attempted)) = collect(root, has_node, has_dart, &python, has_python) else {
        return 1;
    };
    // **A runner that was tried and failed is a failure, not a skip.**
    // `run` printed the reason and returned nothing, and for a while the
    // verdict below counted only the reports that arrived: a crashed
    // runner left "3 bindings agree" and an exit code of zero, which is a
    // gate reporting success about a third of its subjects that never
    // ran. A runner this machine has no toolchain for is skipped above
    // and never counted here, which is the difference that matters.
    let lost = attempted.saturating_sub(reports.len());
    if lost > 0 {
        println!(
            "FAIL  {lost} of the {} this machine can run produced no report",
            plural(attempted, "runner")
        );
        return 1;
    }
    let values = values_agree(&reports, ran);
    let present = |binding: Binding| match binding {
        Binding::Node => has_node,
        Binding::Python => has_python,
        Binding::Dart => has_dart,
        // Cargo is what runs this gate, so the Rust set is always here.
        Binding::Rust => true,
        Binding::Java => has_java(),
    };
    let examples = examples_agree(root, present);
    values.max(examples)
}

/// The reports compared, value for value: 0 when they agree.
fn values_agree(reports: &[Report], ran: bool) -> i32 {
    if reports.len() < 2 {
        crate::skip::skip(format_args!(
            "nothing to compare: {} report(s)",
            reports.len()
        ));
        return i32::from(reports.is_empty() && ran);
    }
    // Every report against the first, so a machine with two toolchains
    // still gates the pair it has and a third joins without the others
    // changing.
    let first = &reports[0];
    let mut differences = 0;
    for other in &reports[1..] {
        let found = compare(first, other);
        if found == 0 {
            // The count compared, not the first report's: a report
            // agreeing on 665 of 674 must not read as 674.
            println!(
                "ok    the {} and {} bindings agree on every one of {} values",
                first.binding,
                other.binding,
                other.lines.len().min(first.lines.len())
            );
        }
        differences += found;
    }
    if differences == 0 {
        println!("ok    {} bindings agree, value for value", reports.len());
        0
    } else {
        println!("FAIL  the bindings disagree on {differences} value(s)");
        1
    }
}

/// The shared examples, run in every binding this machine can run and
/// compared line for line (`examples.rs`): 0 when they print alike.
///
/// Counted as the runners are: a binding whose examples were tried and
/// failed is a failure, never a skip, or a crashed example would leave
/// the others agreeing about a set that was never whole.
fn examples_agree(root: &Path, present: impl Fn(Binding) -> bool) -> i32 {
    let runtime = Runtime::of(root);
    let mut sets = Vec::new();
    let mut attempted = 0usize;
    for binding in Binding::ALL {
        if !present(binding) {
            continue;
        }
        attempted += 1;
        if let Ok(ran) = binding.run(root, &runtime) {
            sets.push((binding, ran));
        }
    }
    if sets.len() < attempted {
        println!(
            "FAIL  {} of the {} this machine can run did not run their examples",
            attempted - sets.len(),
            plural(attempted, "binding")
        );
        return 1;
    }
    if sets.len() < 2 {
        crate::skip::skip(format_args!(
            "no examples to compare: {}",
            plural(sets.len(), "binding")
        ));
        return 0;
    }
    let names: Vec<&str> = sets.iter().map(|(binding, _)| binding.name()).collect();
    // What the guides show an example printing, held to what it printed:
    // one binding's output stands for all, since they are compared next.
    if let Some((_, ran)) = sets.first()
        && crate::guides::printed(root, ran) != 0
    {
        return 1;
    }
    match differences(&sets, &EXCUSED) {
        0 => {
            let count = sets.first().map_or(0, |(_, ran)| ran.len());
            println!(
                "ok    the {} print alike in {}, but for {} each naming the item that removes it",
                plural(count, "shared example"),
                names.join(", "),
                plural(EXCUSED.len(), "excused difference"),
            );
            for excused in &EXCUSED {
                println!("        excused  {}", excused.describe());
            }
            0
        }
        found => {
            println!(
                "FAIL  the shared examples differ in {}",
                plural(found, "way")
            );
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Report, WASM_OWN, compare, same_shape};

    /// A line over another tier keeps its kinds, counts and absences and
    /// only its measured numbers and hashes move.
    #[test]
    fn a_tiers_line_is_held_to_its_shape() {
        let native = "TOTAL DANJON 2460926.258207158 -0.275171339 1.361823104";
        let compact = "TOTAL DANJON 2460926.258117373 -0.275814153 1.360000000";
        assert!(same_shape(native, compact));
        assert!(same_shape(
            "2460926.144738019@36.824470770 - 2460926.1..2460926.3",
            "2460926.144659119@36.803051217 - 2460926.2..2460926.4"
        ));
        assert!(same_shape(&"a".repeat(64), &"b".repeat(64)));
        assert!(!same_shape(native, &compact.replace("TOTAL", "PARTIAL")));
        assert!(!same_shape(
            "2460926.1@36.8 -",
            "2460926.1@36.8 2460926.2@40.1"
        ));
        assert!(!same_shape("1 1", "2 1"), "a count is not a measurement");
        assert!(!same_shape(native, "TOTAL DANJON 2460926.258117373"));
    }

    /// The tier exception fails both ways: a different shape, and a
    /// prefix every line of which agrees.
    #[test]
    fn a_tier_exception_fails_both_ways() {
        let read = |kind: &str, at: &str| {
            Report::read(
                "x",
                &format!("eclipses-count\t1 1\neclipses-lunar-0\t{kind} {at}\n"),
                &[],
                &[],
            )
        };
        let node = read("TOTAL", "2460926.258207158");
        let tiered = |kind: &str, at: &str| read(kind, at).tiered(&["eclipses-"]);
        assert_eq!(compare(&node, &tiered("TOTAL", "2460926.258117373")), 0);
        assert_eq!(compare(&node, &tiered("PARTIAL", "2460926.258117373")), 1);
        assert_eq!(
            compare(&node, &tiered("TOTAL", "2460926.258207158")),
            1,
            "a prefix no line of which differs is stale"
        );
        assert_eq!(compare(&node, &read("TOTAL", "2460926.258117373")), 1);
    }

    fn report(binding: &'static str, target: &str, own: bool) -> Report {
        Report::read(
            binding,
            &format!("build-target\t{target}\nsun\t280.368919\n"),
            &[],
            if own { &WASM_OWN } else { &[] },
        )
    }

    /// A build's own line is held to what it must name, and to nothing
    /// else: a wasm target is no difference, a host target is one, and
    /// the value lines beside it are compared as ever.
    #[test]
    fn a_builds_own_line_is_held_to_its_own_build() {
        let node = report("Node", "aarch64-apple-darwin", false);
        assert_eq!(
            compare(&node, &report("wasm", "wasm32-unknown-unknown", true)),
            0
        );
        assert_eq!(
            compare(&node, &report("wasm", "aarch64-apple-darwin", true)),
            1
        );
        assert_eq!(
            compare(&node, &report("Dart", "wasm32-unknown-unknown", false)),
            1,
            "only a report that declares the line its own may differ on it"
        );
    }
}
