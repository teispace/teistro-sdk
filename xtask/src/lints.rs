//! The determinism lints: the rules a computation crate must keep that no
//! compiler checks (`05-testing/01-quality-bar.md`, "determinism lints").
//!
//! Each is a property of the source rather than of a run, so each is read
//! off the source: an unordered collection whose iteration could reach an
//! output, a read of the clock or the environment inside a computation,
//! an `unsafe` allowance outside the two places that may have one, the
//! classification functions that must stay integer arithmetic, a
//! transcendental function taken from the platform's C library rather
//! than `teistro_core::math`, and a settings knob that ships and resolves
//! and is read by nobody.
//!
//! Two of them are properties of the repository rather than of a crate,
//! and are here for the same reason: a workflow file that GitHub cannot
//! parse, and a gate that is declared and that no workflow runs. Neither
//! is compiled by anything, and both silence other gates when they
//! break.
//!
//! A line that must break a rule says so with a `lint:` marker naming the
//! rule and the reason; the gate prints those, so an allowance is an
//! inventory rather than a silence.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The switch over the strict reader and the stamped hashes
/// (`docs/03-design/documents-switch.md`), which no crate stands behind.
const DOCUMENTS: &str = "documents";

/// The crates whose code computes an answer: what they iterate, read and
/// round is what a chart is made of. The tooling crates (`idl`, `xtask`)
/// and the two surfaces (`ffi`, the C boundary, and `sdk`, the Rust
/// façade) are held to the compiler's lints alone — a surface composes
/// what these compute and rounds nothing itself.
const COMPUTATION: [&str; 10] = [
    "core",
    "calendar",
    "time",
    "astro",
    "siddhanta",
    "port-ephemeris",
    "port-timezone",
    "port-geo",
    "intl",
    "research",
];

/// The crates that may hold `unsafe` code, and so may downgrade the
/// workspace's `forbid` on it: the port's C vtable, the boundary crate,
/// the Node addon and the wasm module (each binding's glue calls the C
/// ABI), and the counting allocator the tests install, which is never
/// published. Everything else inherits `forbid`, which the compiler
/// then enforces; what this rule watches is a manifest quietly changing
/// its mind.
const UNSAFE_CRATES: [&str; 8] = [
    "crates/port-ephemeris",
    "crates/ffi",
    "crates/mcp",
    "crates/test-allocator",
    "crates/test-adapter",
    "bindings/node/native",
    "bindings/wasm/native",
    // The adapter calls a C engine directly. It is outside the
    // workspace, which is why it was outside this inventory until
    // 2026-09-12 — and being outside the workspace is no reason to be
    // outside the inventory, because an adapter is a shared library a
    // consumer loads into their own process (ADR-0029).
    "adapters/ephemeris-sweph/rust",
];

/// The classification functions of `core::angle`: exact integer
/// arithmetic on nanoarcseconds, which `const fn` guarantees, because
/// stable Rust has no floating-point arithmetic in a `const fn`
/// (ADR-0016).
const CLASSIFIERS: [&str; 7] = [
    "division_index",
    "sign_index",
    "nakshatra_index",
    "pada",
    "pada_global",
    "in_sign",
    "in_division",
];

/// One thing the gate found: where, and what to say about it.
struct Finding {
    file: String,
    line: usize,
    text: String,
    rule: &'static str,
}

/// A rule, its matches and the allowances it was given.
#[derive(Default)]
struct Outcome {
    failures: Vec<Finding>,
    allowed: Vec<Finding>,
}

/// Every `.rs` file under a directory, sorted.
pub(crate) fn sources(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// The lines of a file that are not inside a `#[cfg(test)]` item: a test
/// may read the clock and iterate a hash map, because what it computes
/// reaches nobody.
fn outside_tests(text: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let mut depth = 0isize;
    let mut skipping = false;
    let mut skip_depth = 0isize;
    let mut pending = false;
    for (number, line) in text.lines().enumerate() {
        let opens = isize::try_from(line.matches('{').count()).unwrap_or(0);
        let closes = isize::try_from(line.matches('}').count()).unwrap_or(0);
        if line.trim_start().starts_with("#[cfg(test)]") {
            pending = true;
        }
        if !skipping && pending && opens > 0 {
            skipping = true;
            skip_depth = depth;
            pending = false;
        }
        if !skipping {
            out.push((number + 1, line));
        }
        depth += opens - closes;
        if skipping && depth <= skip_depth {
            skipping = false;
        }
    }
    out
}

/// A file's lines with those inside a `#[cfg(test)]` item blanked, so
/// that every other line keeps its number.
fn blank_tests(text: &str) -> Vec<&str> {
    let mut lines = vec![""; text.lines().count()];
    for (number, line) in outside_tests(text) {
        if let Some(slot) = lines.get_mut(number - 1) {
            *slot = line;
        }
    }
    lines
}

/// Whether a line asks to be excused, and from which rule.
fn excused(line: &str, rule: &str) -> bool {
    line.contains(&format!("lint: {rule}"))
}

/// The float functions that reach the platform's C library, whose last
/// place differs between macOS, Linux, Windows and wasm32;
/// `teistro_core::math` has the ones the SDK uses from one `libm`
/// (ADR-0022). The rest are listed so that a first use is caught too.
///
/// What is exact everywhere is not here: `sqrt`, `mul_add`, `abs`, the
/// roundings, `rem_euclid` and `%`.
const PLATFORM_MATHS: [&str; 27] = [
    "sin", "cos", "sin_cos", "tan", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh",
    "asinh", "acosh", "atanh", "exp", "exp2", "exp_m1", "ln", "ln_1p", "log", "log2", "log10",
    "powf", "powi", "cbrt", "hypot", "gamma",
];

/// Each of [`PLATFORM_MATHS`] in every form a call takes: the method
/// (`x.cos()`) and the path (`f64::cos(x)`, or `f64::cos` handed to a
/// `map`). The path form is how a platform cosine hid in the built-in
/// ephemeris's series after every method call had moved.
fn platform_maths() -> Vec<String> {
    PLATFORM_MATHS
        .iter()
        .flat_map(|name| {
            [
                format!(".{name}("),
                format!("f64::{name}("),
                format!("f64::{name})"),
                format!("f32::{name}("),
                format!("f32::{name})"),
            ]
        })
        .collect()
}

/// Every crate under `crates/`, read from the tree rather than listed, so
/// a crate added tomorrow is held by a rule over all of them without
/// anyone remembering to add it.
fn every_crate(root: &Path) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(root.join("crates"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().join("src").is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    out.sort();
    out
}

/// A rule over the named crates' lines, outside their tests.
///
/// An excuse that no longer excuses anything is itself a finding: a line
/// saying `lint: <rule>` with none of the rule's needles on it is left
/// over from code that moved, and an inventory that keeps it is one that
/// cannot be believed.
fn scan(
    root: &Path,
    crates: &[impl AsRef<str>],
    rule: &'static str,
    needles: &[&str],
    outcome: &mut Outcome,
) {
    let mut seen_files: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for crate_name in crates {
        let dir = root.join("crates").join(crate_name.as_ref()).join("src");
        for path in sources(&dir) {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let shown = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string();
            // A file may excuse itself once, in its header, when every
            // use in it has the same reason.
            let file_excused = text
                .lines()
                .take_while(|line| line.starts_with("//!") || line.trim().is_empty())
                .any(|line| line.contains(&format!("lint: {rule}")));
            for (number, line) in outside_tests(&text) {
                if line.trim_start().starts_with("//") {
                    continue;
                }
                let Some(needle) = needles.iter().find(|needle| line.contains(**needle)) else {
                    if excused(line, rule) {
                        outcome.failures.push(Finding {
                            file: shown.clone(),
                            line: number,
                            text: format!(
                                "says `lint: {rule}` and nothing on it needs excusing; the excuse is stale"
                            ),
                            rule,
                        });
                    }
                    continue;
                };
                let finding = Finding {
                    file: shown.clone(),
                    line: number,
                    text: format!("`{needle}` in {}", line.trim()),
                    rule,
                };
                if file_excused && !seen_files.insert(shown.clone()) {
                    // One line of inventory per file, not one per use.
                    continue;
                }
                if file_excused || excused(line, rule) {
                    outcome.allowed.push(finding);
                } else {
                    outcome.failures.push(finding);
                }
            }
        }
    }
}

/// The `unsafe` inventory: exactly the crates that may hold unsafe code
/// downgrade the workspace's `forbid`, and each says why in its manifest.
fn unsafe_inventory(root: &Path, outcome: &mut Outcome) {
    let mut manifests: Vec<PathBuf> = Vec::new();
    for dir in [
        root.join("crates"),
        root.join("bindings"),
        root.join("adapters"),
    ] {
        let mut stack = vec![dir];
        while let Some(here) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&here) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() && path.file_name().is_some_and(|n| n != "target") {
                    stack.push(path);
                } else if path.file_name().is_some_and(|n| n == "Cargo.toml") {
                    manifests.push(path);
                }
            }
        }
    }
    manifests.sort();
    for manifest in manifests {
        let Ok(text) = std::fs::read_to_string(&manifest) else {
            continue;
        };
        let downgraded = text
            .lines()
            .any(|line| line.trim_start().starts_with("unsafe_code =") && !line.contains("forbid"));
        let crate_dir = manifest
            .parent()
            .and_then(|dir| dir.strip_prefix(root).ok())
            .map(|dir| dir.display().to_string())
            .unwrap_or_default();
        let expected = UNSAFE_CRATES.contains(&crate_dir.as_str());
        match (downgraded, expected) {
            (true, true) => outcome.allowed.push(Finding {
                file: format!("{crate_dir}/Cargo.toml"),
                line: 1,
                text: String::from("holds unsafe code, and says so in its manifest"),
                rule: "unsafe-inventory",
            }),
            (true, false) => outcome.failures.push(Finding {
                file: format!("{crate_dir}/Cargo.toml"),
                line: 1,
                text: String::from(
                    "downgrades the workspace's `forbid` on unsafe code; only the port, the boundary and the addon may",
                ),
                rule: "unsafe-inventory",
            }),
            (false, true) => outcome.failures.push(Finding {
                file: format!("{crate_dir}/Cargo.toml"),
                line: 1,
                text: String::from(
                    "is on the list of crates that may hold unsafe code but forbids it; take it off the list",
                ),
                rule: "unsafe-inventory",
            }),
            (false, false) => {}
        }
    }
}

/// The classification functions are `const fn`, which in stable Rust
/// cannot compute in floating point.
fn exact_classification(root: &Path, outcome: &mut Outcome) {
    let path = root.join("crates/core/src/angle.rs");
    let Ok(text) = std::fs::read_to_string(&path) else {
        outcome.failures.push(Finding {
            file: String::from("crates/core/src/angle.rs"),
            line: 1,
            text: String::from("cannot be read"),
            rule: "exact-classification",
        });
        return;
    };
    for name in CLASSIFIERS {
        let signature = format!(" fn {name}(");
        let Some((number, line)) = text
            .lines()
            .enumerate()
            .map(|(index, line)| (index + 1, line))
            .find(|(_, line)| line.contains(&signature))
        else {
            continue;
        };
        let finding = Finding {
            file: String::from("crates/core/src/angle.rs"),
            line: number,
            text: format!("`{name}` classifies"),
            rule: "exact-classification",
        };
        if line.contains("const fn") {
            outcome.allowed.push(finding);
        } else {
            outcome.failures.push(Finding {
                text: format!(
                    "`{name}` is not a `const fn`, so nothing stops it computing in floating point"
                ),
                ..finding
            });
        }
    }
}

/// Where the knobs are declared and where a patch is applied: a mention
/// here is not a reader, because this is the layer whose job is to carry
/// them.
const SETTINGS_LAYER: [&str; 3] = [
    "settings/mod.rs",
    "settings/profiles.rs",
    "settings/knobs.rs",
];

/// The prefix of a knob's effect note's message key
/// (`sdk.settings.effect.calendars.eras`), which names every knob in the
/// generated message surfaces without reading one.
const EFFECT_KEYS: &str = "sdk.settings.effect.";

/// The prefix of a knob's label's message key
/// (`sdk.settings.label.calendars.eras`, SR-117), which names every knob
/// as the effect notes do.
const LABEL_KEYS: &str = "sdk.settings.label.";

/// The prefix of a closed value's label's message key
/// (`sdk.settings.value.node.MEAN`, SR-117).
const VALUE_KEYS: &str = "sdk.settings.value.";

/// `text` with every effect note's and label's key taken out, so a key
/// does not count as a reader of the knob it names.
fn without_effect_keys(text: &str) -> String {
    [EFFECT_KEYS, LABEL_KEYS, VALUE_KEYS]
        .into_iter()
        .fold(text.to_owned(), |text, prefix| without_keys(&text, prefix))
}

/// `text` with every message key under `prefix` taken out.
fn without_keys(text: &str, prefix: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once(prefix) {
        out.push_str(before);
        let end = after
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_'))
            .unwrap_or(after.len());
        rest = after.get(end..).unwrap_or_default();
    }
    out.push_str(rest);
    out
}

/// Every settings knob has a reader outside the settings layer.
///
/// A knob that ships, resolves and is read by nobody is a bug whether or
/// not anything crashes, and three had been found by hand in as many
/// modules before this rule existed: `state.combustion_orbs`, which made
/// a chart founded on the SDK's own default profile fail
/// (`05-testing/01-golden-vectors.md`, entry 23);
/// `houses.module_overrides`, which quietly gave a KP reading whole-sign
/// houses; and `output.precision`, which did nothing at all.
///
/// The knob list comes from `core` itself
/// ([`teistro_core::settings::Settings::knob_paths`]), so a group added
/// to the document is watched without a second list to remember.
///
/// A knob whose module is not written yet says so where it is declared,
/// with a `lint: knob-has-a-reader` marker naming what will read it. The
/// gate prints those, so a deferral is an inventory rather than a
/// silence — **and an allowance that is no longer needed is itself a
/// finding**, so the inventory cannot rot.
fn knob_readers(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "knob-has-a-reader";
    // A chain broken across lines by the formatter still reads as one
    // access, so the search is over the text with its whitespace gone.
    let mut haystacks: Vec<String> = Vec::new();
    for directory in ["crates", "bindings", "xtask"] {
        for path in sources(&root.join(directory)) {
            let shown = path.display().to_string();
            if SETTINGS_LAYER.iter().any(|layer| shown.ends_with(layer)) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(&path) {
                haystacks.push(without_effect_keys(
                    &text.split_whitespace().collect::<String>(),
                ));
            }
        }
    }

    let declarations = root.join("crates/core/src/settings/mod.rs");
    let source = std::fs::read_to_string(&declarations).unwrap_or_default();
    let shown = declarations
        .strip_prefix(root)
        .unwrap_or(&declarations)
        .display()
        .to_string();

    for (group, knob) in teistro_core::settings::Settings::knob_paths() {
        let access = format!(".{group}.{knob}");
        let read = haystacks.iter().any(|text| text.contains(&access));
        let (line, marker) = declaration_of(&source, knob);
        match (read, marker) {
            (false, None) => outcome.failures.push(Finding {
                file: shown.clone(),
                line,
                text: format!(
                    "`{group}.{knob}` has no reader; give it one, or say `lint: {RULE}` \
                     where it is declared with what will read it"
                ),
                rule: RULE,
            }),
            (false, Some(reason)) => outcome.allowed.push(Finding {
                file: shown.clone(),
                line,
                text: format!("{group}.{knob}: {reason}"),
                rule: RULE,
            }),
            (true, Some(_)) => outcome.failures.push(Finding {
                file: shown.clone(),
                line,
                text: format!(
                    "`{group}.{knob}` is read now, so its `lint: {RULE}` allowance is stale \
                     and should go"
                ),
                rule: RULE,
            }),
            (true, None) => {}
        }
    }
}

/// Where a knob is declared, and the reason its allowance gives if it
/// has one.
///
/// The marker goes in the knob's own doc comment, so it is read by
/// whoever reads the knob rather than living in a list elsewhere.
fn declaration_of(source: &str, knob: &str) -> (usize, Option<String>) {
    let wanted = format!("{knob}: ");
    let mut reason: Option<String> = None;
    for (index, line) in source.lines().enumerate() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("/// lint: knob-has-a-reader") {
            reason = Some(rest.trim_start_matches([' ', '—', '-']).trim().to_string());
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("///") {
            // A reason may run over several lines; it reads as one.
            if let Some(started) = reason.as_mut() {
                let rest = rest.trim();
                if !rest.is_empty() {
                    started.push(' ');
                    started.push_str(rest);
                }
            }
            continue;
        }
        if trimmed.starts_with(&wanted) {
            return (index + 1, reason);
        }
        reason = None;
    }
    (0, None)
}

/// The workflow files, sorted: the only source in the repository that
/// GitHub parses and rustc does not, and the only place a gate is
/// actually run.
fn workflows(root: &Path) -> Vec<PathBuf> {
    let dir = root.join(".github").join("workflows");
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|extension| extension == "yml" || extension == "yaml")
            {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// The gate a workflow line runs, if it runs one. The name is taken as a
/// whole word rather than as a substring, because `check-doc` is a
/// prefix of `check-docs`: a substring test would let a renamed gate
/// pass while nothing ran it, which is the failure the rule exists for.
///
/// A toolchain named before `xtask` (`cargo +nightly-2026-10-21 xtask`,
/// as the coverage job runs its gates) is the same runner.
fn gate_run_by(line: &str) -> Option<&str> {
    line.match_indices("cargo ").find_map(|(at, _)| {
        let after = line.get(at + "cargo ".len()..)?;
        let rest = match after.strip_prefix('+') {
            Some(pinned) => pinned.split_once(' ')?.1,
            None => after,
        };
        rest.strip_prefix("xtask ")?
            .split([' ', '"', '\''])
            .next()
            .filter(|name| name.starts_with("check-"))
    })
}

/// The gate an arm of `xtask`'s entry point declares.
fn gate_declared_by(line: &str) -> Option<&str> {
    let rest = line.trim_start().strip_prefix("Some(\"")?;
    let name = rest.split_once('"')?.0;
    name.starts_with("check-").then_some(name)
}

/// Which line of the entry point holds a pass's row, so a finding points
/// at something a reader can open. Zero when it cannot be found, which
/// is a worse message and not a wrong one.
fn pass_row(root: &Path, name: &str) -> usize {
    let entry = root.join("xtask").join("src").join("main.rs");
    let Ok(text) = std::fs::read_to_string(&entry) else {
        return 0;
    };
    let needle = format!("(\"{name}\", ");
    text.lines()
        .position(|line| line.trim_start().starts_with(&needle))
        .map_or(0, |index| index + 1)
}

/// Every workflow file parses.
///
/// A step name with an unquoted colon, a slipped indent, a duplicated
/// key: GitHub answers a file it cannot read by failing the run in zero
/// seconds, without starting a single step and without naming what is
/// wrong. A suite of thirty gates then stops running, and the only sign
/// of it is a red tick that says nothing. Nothing but a parse catches
/// that before the push, and rustc never reads these files.
fn workflows_parse(root: &Path, outcome: &mut Outcome) {
    for path in workflows(root) {
        let shown = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if let Err(error) = serde_saphyr::from_str::<serde_json::Value>(&text) {
            outcome.failures.push(Finding {
                file: shown,
                line: error
                    .location()
                    .and_then(|place| usize::try_from(place.line()).ok())
                    .unwrap_or(0),
                text: error.to_string(),
                rule: "workflow-parses",
            });
        }
    }
}

/// Every gate is run by a workflow.
///
/// This is `knob-has-a-reader` one level up. A pass that regenerates a
/// page in memory and fails on any difference holds that page only for
/// as long as something runs it; declared and unwired, it is a gate the
/// documentation claims and the repository does not have. A gate meant
/// to be run by hand says so on its arm, so the exception is an
/// inventory rather than a silence.
///
/// Two sources, because `xtask` declares its gates two ways. The
/// hand-written arms spell `Some("check-...")` and are found by reading
/// the file; the generated pages are rows of [`crate::PASSES`] whose
/// gate name is `check-` and the row's own, and were **not covered at
/// all** until this asked the table — nineteen pages whose gates the
/// rule could not see, four of which no workflow ran.
fn gate_runners(root: &Path, outcome: &mut Outcome) {
    let mut wired: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for path in workflows(root) {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for line in text.lines() {
            if let Some(name) = gate_run_by(line) {
                wired.insert(name.to_owned());
            }
        }
    }
    for (name, _, _) in crate::PASSES {
        let gate = format!("check-{name}");
        if wired.contains(&gate) {
            continue;
        }
        outcome.failures.push(Finding {
            file: "xtask/src/main.rs".to_owned(),
            line: pass_row(root, name),
            text: format!("`cargo xtask {gate}` is declared and no workflow runs it"),
            rule: "gate-has-a-runner",
        });
    }
    let entry = root.join("xtask").join("src").join("main.rs");
    let Ok(text) = std::fs::read_to_string(&entry) else {
        return;
    };
    for (number, line) in text.lines().enumerate() {
        let Some(name) = gate_declared_by(line) else {
            continue;
        };
        if wired.contains(name) {
            continue;
        }
        let finding = Finding {
            file: "xtask/src/main.rs".to_owned(),
            line: number + 1,
            text: format!("`cargo xtask {name}` is declared and no workflow runs it"),
            rule: "gate-has-a-runner",
        };
        if excused(line, "gate-has-a-runner") {
            outcome.allowed.push(finding);
        } else {
            outcome.failures.push(finding);
        }
    }
}

/// The hand-written surface of each binding that names the composers.
///
/// A `PlanRequest` crosses the boundary as **JSON**, not as a struct, so
/// where a binding's request records are not generated from the façade's
/// schemas each language spells the record itself. That is copies of one
/// list, which is the shape this repository keeps finding, and nothing
/// held them together until a composer was added twice and each binding
/// had to be remembered. Node's and Python's `PlanRequest` are generated
/// (`03-design/generated-requests.md`), so only their answers are held
/// here.
const PLAN_SURFACES: [(&str, &[&str]); 3] = [
    ("bindings/node/lib/index.d.ts", &["interface Plans {"]),
    (
        "bindings/dart/lib/src/requests.dart",
        &["final class PlanRequest extends _Request {"],
    ),
    (
        "bindings/python/teistro/__init__.py",
        &["class Plans(TypedDict"],
    ),
];

/// The line an anchor is on, one-based, for a finding to point at.
///
/// The newlines before it, and not the lines: an anchor that starts in the
/// first column leaves a trailing newline that `lines` does not count and
/// an indented one does not, so counting lines is right for the boundary
/// declarations and one too many for a row inside a list.
fn line_of(text: &str, anchor: &str) -> usize {
    text.find(anchor).map_or(1, |at| {
        text.get(..at).unwrap_or_default().matches('\n').count() + 1
    })
}

/// The declaration an anchor opens: from the anchor to the first line
/// after it that starts in the first column, which ends a block in each of
/// the three languages — a `}` for TypeScript and Dart, the next `class`
/// or `def` for Python.
///
/// Dart names its request and its record of plans in one class, so both
/// anchors are the same line there and the block is read twice.
fn block_from<'t>(text: &'t str, anchor: &str) -> Option<&'t str> {
    let start = text.find(anchor)?;
    let body = text.get(start..)?;
    let mut end = body.len();
    for (at, _) in body.match_indices('\n') {
        let rest = body.get(at + 1..).unwrap_or_default();
        if rest
            .chars()
            .next()
            .is_some_and(|first| !first.is_whitespace())
        {
            end = at + 1 + rest.find('\n').unwrap_or(rest.len());
            break;
        }
    }
    body.get(..end)
}

/// That every composer a request can name reaches every binding.
///
/// It checks that the member is **named twice**, which is the floor every
/// binding meets: once on the request a caller fills in and once on the
/// record of plans it gets back. One of the two alone is a composer that
/// can be asked for and never read, or read and never asked for. How each
/// spells them is its own business and its own test asserts it.
///
/// What this catches is the failure that actually happens — a composer
/// added to `PlanRequest` and to one or two of the three surfaces — which
/// no other gate sees: `check-parity` compares the values a scenario
/// answers, and a composer nobody can ask for answers nothing.
fn composers_reach_every_binding(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "composer-reaches-every-binding";
    for (surface, anchors) in PLAN_SURFACES {
        let path = root.join(surface);
        let Ok(text) = std::fs::read_to_string(&path) else {
            outcome.failures.push(Finding {
                file: surface.to_owned(),
                line: 1,
                text: String::from("names the composers and could not be read"),
                rule: RULE,
            });
            continue;
        };
        for anchor in anchors {
            let Some(block) = block_from(&text, anchor) else {
                outcome.failures.push(Finding {
                    file: surface.to_owned(),
                    line: 1,
                    text: format!("`{anchor}` is not in this binding any more"),
                    rule: RULE,
                });
                continue;
            };
            for member in teistro::PlanRequest::MEMBERS {
                if block.contains(member) {
                    continue;
                }
                outcome.failures.push(Finding {
                    file: surface.to_owned(),
                    line: line_of(&text, anchor),
                    text: format!(
                        "`PlanRequest::MEMBERS` has `{member}` and `{anchor}` does not name it"
                    ),
                    rule: RULE,
                });
            }
        }
    }
}

/// Where a binding names the activities a muhurta request may name: the
/// file, where the list starts and the text that ends it.
///
/// A muhurta request crosses as JSON, so like a `PlanRequest` each
/// surface spells the names itself, and the FFI's own description of the
/// field, which every generated binding's documentation copies, is a
/// fourth list.
const ACTIVITY_SURFACES: [(&str, &str, &str); 4] = [
    (
        "bindings/node/lib/index.d.ts",
        "export type MuhurtaActivity =",
        ";",
    ),
    (
        "bindings/dart/lib/teistro.dart",
        "enum MuhurtaActivity {",
        "const MuhurtaActivity(",
    ),
    (
        "bindings/python/teistro/__init__.py",
        "MuhurtaActivity = Literal[",
        "\n]",
    ),
    (
        "crates/ffi/src/panchanga.rs",
        "or a shipped set named",
        "); and",
    ),
];

/// That every binding names exactly the activities the SDK ships, both
/// ways: one it lacks cannot be asked for in that language's types, and
/// one it keeps after the SDK drops it type-checks and is refused.
fn activities_reach_every_binding(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "activity-reaches-every-binding";
    let Ok(screaming) = regex::Regex::new(r"\b[A-Z]+(?:_[A-Z]+)+\b") else {
        return;
    };
    let shipped: std::collections::BTreeSet<&str> =
        teistro::Activity::ALL.iter().map(|a| a.key()).collect();
    for (surface, start, end) in ACTIVITY_SURFACES {
        let text = std::fs::read_to_string(root.join(surface)).unwrap_or_default();
        let listed = text.find(start).and_then(|at| {
            let rest = text.get(at..)?;
            rest.get(..rest.find(end)?)
        });
        let Some(listed) = listed else {
            outcome.failures.push(Finding {
                file: surface.to_owned(),
                line: 1,
                text: format!("`{start}` … `{end}` is not in this file any more"),
                rule: RULE,
            });
            continue;
        };
        let named: std::collections::BTreeSet<&str> =
            screaming.find_iter(listed).map(|m| m.as_str()).collect();
        for missing in shipped.difference(&named) {
            outcome.failures.push(Finding {
                file: surface.to_owned(),
                line: line_of(&text, start),
                text: format!("`Activity::ALL` has `{missing}` and this list does not name it"),
                rule: RULE,
            });
        }
        for extra in named.difference(&shipped) {
            outcome.failures.push(Finding {
                file: surface.to_owned(),
                line: line_of(&text, start),
                text: format!("names `{extra}`, which `Activity::ALL` does not ship"),
                rule: RULE,
            });
        }
    }
}

/// The API description every binding's catalogue is generated from.
const DESCRIPTION: &str = "idl/api.json";

/// The kinds a binding's own layer spells as something else, each with
/// the reason. Every binding must shadow exactly these: one that does not
/// exports the kind where the others export a record, and one that
/// shadows another name hides a kind the others export.
const SHADOWED: [(&str, &str); 1] = [(
    "MoonEvent",
    "the record a panchanga day's `moon_events` decode to, reading the kind's column as `rise`",
)];

/// Each binding's hand-written layer, and the pattern a top-level
/// declaration in it takes, the name in its first group.
const LAYERS: [(&str, &str); 3] = [
    (
        "bindings/node/lib/index.d.ts",
        r"^export (?:declare )?(?:interface|type|class|const|function|enum) (\w+)",
    ),
    (
        "bindings/dart/lib/teistro.dart",
        r"^(?:(?:final|sealed|abstract|base|interface) )*(?:class|enum|typedef|mixin|extension type) (\w+)",
    ),
    (
        "bindings/python/teistro/__init__.py",
        r"^(?:class (\w+)|(\w+)(?:: TypeAlias)? = )",
    ),
];

/// That no binding's hand-written layer hides a generated kind behind a
/// declaration of its own, except the ones [`SHADOWED`] lists.
///
/// The defect this holds is silent in two languages at once: Node's
/// `export *` gives way to an explicit export of the same name, and Dart's
/// re-export to a declaration of the library's own, so a hand-kept union
/// that shadows the catalogue's compiles, type-checks and lags. Node's
/// `VarsheshaChosen` did for a day, three of its ten steps short, and two
/// more Tajika unions were copies waiting to do the same.
fn layers_do_not_shadow_a_kind(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "layer-does-not-shadow-a-kind";
    let kinds: Vec<String> = std::fs::read_to_string(root.join(DESCRIPTION))
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|api| {
            // The description spells a kind as C does, `TsGraha` for the
            // prefix `ts_`; every binding spells it without the prefix.
            let prefix: String = api
                .get("prefix")?
                .as_str()?
                .split('_')
                .map(|part| {
                    let mut letters = part.chars();
                    letters.next().map_or_else(String::new, |first| {
                        first.to_uppercase().chain(letters).collect()
                    })
                })
                .collect();
            api.get("enums")?
                .as_array()?
                .iter()
                .map(|e| {
                    let name = e.get("name")?.as_str()?;
                    Some(name.strip_prefix(&prefix).unwrap_or(name).to_owned())
                })
                .collect()
        })
        .unwrap_or_default();
    if kinds.is_empty() {
        outcome.failures.push(Finding {
            file: DESCRIPTION.to_owned(),
            line: 1,
            text: String::from("names no enums, so no layer could be checked against it"),
            rule: RULE,
        });
        return;
    }
    let expected: Vec<&str> = SHADOWED.iter().map(|(name, _)| *name).collect();
    for (layer, pattern) in LAYERS {
        let Ok(text) = std::fs::read_to_string(root.join(layer)) else {
            outcome.failures.push(Finding {
                file: layer.to_owned(),
                line: 1,
                text: String::from("is a binding's layer and could not be read"),
                rule: RULE,
            });
            continue;
        };
        let Ok(declaration) = regex::Regex::new(pattern) else {
            continue;
        };
        let mut shadowed: Vec<&str> = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let Some(name) = declaration
                .captures(line)
                .and_then(|found| found.iter().skip(1).flatten().next())
                .map(|name| name.as_str())
            else {
                continue;
            };
            if !kinds.iter().any(|kind| kind == name) || shadowed.contains(&name) {
                continue;
            }
            shadowed.push(name);
            let finding = Finding {
                file: layer.to_owned(),
                line: index + 1,
                text: format!("declares `{name}`, which is a generated kind"),
                rule: RULE,
            };
            if expected.contains(&name) {
                outcome.allowed.push(finding);
            } else {
                outcome.failures.push(finding);
            }
        }
        for name in expected.iter().filter(|name| !shadowed.contains(name)) {
            outcome.failures.push(Finding {
                file: layer.to_owned(),
                line: 1,
                text: format!(
                    "does not declare `{name}`, which the other bindings spell as their own; \
                     export the kind under it or drop it from SHADOWED"
                ),
                rule: RULE,
            });
        }
    }
}

/// The request records Node's layer still declares, each with the reason:
/// the layer takes the request in a shape of its own and writes the wire's,
/// so the generated record (the wire's) is not what a caller hands it.
/// Every other request record is the generated one
/// (`03-design/generated-requests.md`).
const NODE_FACADES: &[(&str, &str)] = &[
    (
        "AnnualPlace",
        "the layer takes `{ latitude, longitude, altitude, utcOffsetSeconds }` and writes the residence's `latitudeDeg` and `longitudeDeg`",
    ),
    (
        "AshauchQuery",
        "the layer takes a `place` and writes the wire's `latitudeDeg` and `longitudeDeg`",
    ),
    (
        "FestivalCalendarRequest",
        "the layer takes a `place` and calendar dates and writes the wire's coordinates and day numbers",
    ),
    (
        "DatedRule",
        "a union of its four dates, each excluding the others, where the generated record has each optional and says so only in its documentation",
    ),
    (
        "DisagreementRequest",
        "the layer takes `from`, `to` and a `place` and writes the wire's `first`, `last`, `latitudeDeg`, `longitudeDeg` and `altitudeM`",
    ),
    (
        "FestivalRequest",
        "its rules list takes the layer's `FestivalRule` and `DatedRule`, which say which fields go together",
    ),
    (
        "FestivalRule",
        "a union of what the rite is kept on (a tithi, a nakshatra with its paksha, or a day of either paksha), where the generated record has each optional and says so only in its documentation",
    ),
    (
        "NextRequest",
        "the layer takes a `place` and writes the wire's `latitudeDeg` and `longitudeDeg`",
    ),
    (
        "FirstYearQuery",
        "the layer takes a `place` and writes the wire's `latitudeDeg` and `longitudeDeg`",
    ),
    (
        "GocharRequest",
        "the layer takes any array-like of instants, a typed array among them, and writes a plain one",
    ),
    (
        "MasaPraveshaRequest",
        "its place is the layer's `AnnualPlace`",
    ),
    (
        "NakshatraBar",
        "its tithi is one of the two eleventh tithis, the fast a bar follows, where the generated record takes any tithi",
    ),
    (
        "PakshiRequest",
        "the layer takes a `place` and calendar dates and writes the wire's coordinates and day numbers",
    ),
    (
        "ResearchSubject",
        "a birth as the layer's `ResearchBirth`, a `place` of `{ latitude, longitude, altitude }`, which it writes as the wire's `BirthAsked` (`latitudeDeg`, `longitudeDeg`, `altitudeM`)",
    ),
    (
        "SankalpaRequest",
        "the layer takes a `place` and writes the wire's `latitudeDeg` and `longitudeDeg`",
    ),
    ("VarshaRequest", "its place is the layer's `AnnualPlace`"),
];

/// Python's, by the same rule. The annual chart's rule records are written
/// in Python's own snake case and the layer camel-cases them all the way
/// down (`_camel_keys`), as it does the request that holds them.
const PYTHON_FACADES: &[(&str, &str)] = &[
    (
        "AnnualDashaRules",
        "written in snake case; the layer camel-cases it (`_camel_keys`)",
    ),
    (
        "DrishtiRules",
        "written in snake case; the layer camel-cases it (`_camel_keys`)",
    ),
    (
        "MasaPhalaRules",
        "written in snake case; the layer camel-cases it (`_camel_keys`)",
    ),
    (
        "MasaPraveshaRequest",
        "the layer takes a `place` in the parts `found` takes and writes the residence",
    ),
    (
        "MatchingRequest",
        "its partner is the layer's `SynastryPartner`, an `Observer` and a snake-case offset, which it writes as the wire's `Partner`",
    ),
    (
        "SahamRules",
        "written in snake case; the layer camel-cases it (`_camel_keys`)",
    ),
    (
        "SahamStrengthReadings",
        "written in snake case; the layer camel-cases it (`_camel_keys`)",
    ),
    (
        "VarshaRequest",
        "written in snake case with a `place` in the parts `found` takes; the layer writes the wire's",
    ),
    (
        "VarsheshaRules",
        "written in snake case; the layer camel-cases it (`_camel_keys`)",
    ),
    (
        "YogaRules",
        "written in snake case; the layer camel-cases it (`_camel_keys`)",
    ),
];

/// A binding whose request records are generated.
struct RequestLayer {
    /// Its hand-written layer.
    layer: &'static str,
    /// The generated file.
    generated: &'static str,
    /// The pattern a request's declaration takes in either, the name in
    /// its first matching group.
    pattern: &'static str,
    /// The façades the layer keeps, each with its reason.
    facades: &'static [(&'static str, &'static str)],
}

/// Each binding whose request records are generated. Python's pattern is a
/// typed dictionary or a type alias, because its layer's answer classes
/// share some request names.
const REQUEST_LAYERS: [RequestLayer; 2] = [
    RequestLayer {
        layer: "bindings/node/lib/index.d.ts",
        generated: "bindings/node/lib/requests.d.ts",
        pattern: r"^export (?:declare )?(?:interface|type|class|const|function|enum) (\w+)",
        facades: NODE_FACADES,
    },
    RequestLayer {
        layer: "bindings/python/teistro/__init__.py",
        generated: "bindings/python/teistro/_requests.py",
        pattern: r"^(?:class (\w+)\([^)]*(?:TypedDict|Required)\b|(\w+) = TypedDict\(|(\w+)(?:: TypeAlias)? = (?:Literal|Union|Optional|\x22))",
        facades: PYTHON_FACADES,
    },
];

/// That no hand-written layer keeps a copy of a generated request record,
/// except the façades [`REQUEST_LAYERS`] lists, and that every listed
/// façade is still one.
///
/// A twin type-checks and lags. Generating Node's found drift both ways:
/// hand copies that refused a member's bare key or required fields serde
/// defaults, and a schema (`PointAsked`) stating less than its reader
/// takes, which the hand copy had right.
fn layers_do_not_twin_a_request(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "layer-does-not-twin-a-request";
    for RequestLayer {
        layer,
        generated,
        pattern,
        facades,
    } in REQUEST_LAYERS
    {
        let expected: Vec<&str> = facades.iter().map(|(name, _)| *name).collect();
        let Ok(declaration) = regex::Regex::new(pattern) else {
            continue;
        };
        let read = |file: &str| {
            std::fs::read_to_string(root.join(file)).map_err(|_| Finding {
                file: file.to_owned(),
                line: 1,
                text: String::from("could not be read"),
                rule: RULE,
            })
        };
        let (text, requests) = match (read(layer), read(generated)) {
            (Ok(text), Ok(requests)) => (text, requests),
            (Err(finding), _) | (_, Err(finding)) => {
                outcome.failures.push(finding);
                continue;
            }
        };
        let names: std::collections::BTreeSet<&str> = requests
            .lines()
            .filter_map(|line| {
                let found = declaration.captures(line)?;
                Some(found.iter().skip(1).flatten().next()?.as_str())
            })
            .collect();
        let mut twinned: Vec<&str> = Vec::new();
        for (index, line) in text.lines().enumerate() {
            let Some(name) = declaration
                .captures(line)
                .and_then(|found| found.iter().skip(1).flatten().next())
                .map(|name| name.as_str())
            else {
                continue;
            };
            if !names.contains(name) || twinned.contains(&name) {
                continue;
            }
            twinned.push(name);
            let finding = Finding {
                file: layer.to_owned(),
                line: index + 1,
                text: format!("declares `{name}`, which is a generated request record"),
                rule: RULE,
            };
            if expected.contains(&name) {
                outcome.allowed.push(finding);
            } else {
                outcome.failures.push(finding);
            }
        }
        for name in expected.iter().filter(|name| !twinned.contains(name)) {
            outcome.failures.push(Finding {
                file: layer.to_owned(),
                line: 1,
                text: format!(
                    "does not declare `{name}`, which the layer's façades list; \
                     drop it from the list"
                ),
                rule: RULE,
            });
        }
    }
}

/// Dart's request records are generated into a part of its layer
/// (`teistro_idl::emit::requests::DART_FACADES`), so a hand copy beside a
/// generated one is a duplicate the analyser refuses. What is left to hold
/// is the list: every façade it names, with its reason, is still declared
/// by hand, so a façade the layer dropped is not left out of the file too.
fn dart_facades_are_declared(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "layer-does-not-twin-a-request";
    const LAYER: &str = "bindings/dart/lib/teistro.dart";
    let Ok(text) = std::fs::read_to_string(root.join(LAYER)) else {
        outcome.failures.push(Finding {
            file: LAYER.to_owned(),
            line: 1,
            text: String::from("could not be read"),
            rule: RULE,
        });
        return;
    };
    let Ok(declaration) =
        regex::Regex::new(r"^(?:(?:abstract|final|sealed|base) )*(?:class|enum) (\w+)\b")
    else {
        return;
    };
    let declared: std::collections::BTreeSet<&str> = text
        .lines()
        .filter_map(|line| Some(declaration.captures(line)?.get(1)?.as_str()))
        .collect();
    for (name, reason) in teistro_idl::emit::requests::DART_FACADES {
        if !declared.contains(name) || reason.is_empty() {
            outcome.failures.push(Finding {
                file: LAYER.to_owned(),
                line: 1,
                text: format!(
                    "does not declare `{name}`, which the Dart façades list; \
                     drop it from the list so the record is generated"
                ),
                rule: RULE,
            });
        }
    }
}

/// A shape the layers keep by hand with the members of a generated one,
/// each with why it stays.
const KEPT_TWINS: &[(&str, &str)] = &[
    (
        "MarkPlace",
        "where a theme writes the retrograde mark beside a name; the generated `SkippedDay` is a calendar's skipped day, before or after, and shares its two keys by coincidence",
    ),
    (
        "ChartDisagreementRequest",
        "types the two births as `ComparedBirth` (a place, an offset, the dashas and rules compared), which the generated `ChartDisagreementsRequest` leaves as raw JSON",
    ),
    (
        "SensitivityPada",
        "an answer's nakshatra pada, its nakshatra a full key (`nakshatra.ROHINI`) as every answer in the Node layer writes one, where the request's `Birth` asks a native's: the same fields, an answer's values",
    ),
    (
        "Graded",
        "generic over the member it grades; the generated `GradedRashi`, `GradedTithi` and the rest are its instances, which TypeScript writes `Graded<Rashi>`",
    ),
    (
        "NativeSex",
        "the generated request spells the baseline's sex inline (`BaselineAsked.sex`), so there is no name to share; its two keys are the ashauch's by coincidence",
    ),
    (
        "DashaYearLength",
        "the settings knob `YearLength` names it, read by the context's settings as well as by requests; it is named with the settings",
    ),
    (
        "Plans",
        "the answer's plans, each a list of plan items, where `PlanRequest` asks for each with a flag: the same keys, other values",
    ),
    (
        "ThemeRecord",
        "types a theme's `style` and `content`, which the generated `ThemePatch` leaves as raw JSON",
    ),
    (
        "SadeSatiVisit",
        "an answer's span of instants, documented as Sade Sati's; it shares `from` and `to` with the request's `Interval` and nothing else",
    ),
    (
        "EclipseSeen",
        "an answer's span of instants, documented as an eclipse's; it shares `from` and `to` with the request's `Interval` and nothing else",
    ),
    (
        "PakshiSpan",
        "an answer's span of instants, documented as a pakshi activity's; it shares `from` and `to` with the request's `Interval` and nothing else",
    ),
    (
        "Blackout",
        "an answer's blackout, a `blackout_kind` and its span; it shares the keys `kind` and `at` with the request's `VrataParanaAfterWindow` (a literal kind and a window) and nothing else",
    ),
];

/// How a binding declares one kind of shape a request also has.
struct Shape {
    /// The hand-written layer.
    layer: &'static str,
    /// The generated requests.
    generated: &'static str,
    /// A declaration: its `name` group is the name and its `keys` group
    /// holds the members.
    pattern: &'static str,
    /// A member, matched on each line of the body; its first group is the
    /// member.
    member: &'static str,
    /// What the members are, for a finding.
    members: &'static str,
    /// Whether two shapes are twins only with their members in the same
    /// order (a key set), rather than as sets (a record's fields).
    ordered: bool,
    /// The fewest members a shape is compared with: one field shared is a
    /// coincidence, one key is a key set.
    least: usize,
}

/// A key set's member: a quoted key.
const KEY: &str = r#"['"]([A-Z0-9_]+)['"]"#;

/// Where each binding declares a closed key set or a request-like record.
const SHAPES: [Shape; 5] = [
    Shape {
        layer: "bindings/dart/lib/teistro.dart",
        generated: "bindings/dart/lib/src/requests.dart",
        pattern: r"(?ms)^enum (?<name>\w+)(?: implements _Keyed)? \{(?<keys>.*?)^\}",
        member: KEY,
        members: "keys",
        ordered: true,
        least: 1,
    },
    Shape {
        layer: "bindings/node/lib/index.d.ts",
        generated: "bindings/node/lib/requests.d.ts",
        pattern: r"(?ms)^export type (?<name>\w+) =(?<keys>(?:\s*\|?\s*'[A-Z0-9_]+')+);",
        member: KEY,
        members: "keys",
        ordered: true,
        least: 1,
    },
    Shape {
        layer: "bindings/python/teistro/__init__.py",
        generated: "bindings/python/teistro/_requests.py",
        pattern: r"(?ms)^(?<name>\w+)(?:: TypeAlias)? = Literal\[(?<keys>[^\]]*)\]",
        member: KEY,
        members: "keys",
        ordered: true,
        least: 1,
    },
    Shape {
        layer: "bindings/node/lib/index.d.ts",
        generated: "bindings/node/lib/requests.d.ts",
        pattern: r"(?ms)^export interface (?<name>\w+)(?:<[^>]*>)? \{(?<keys>.*?)^\}",
        member: r#"^  (?:readonly )?['"]?(\w+)['"]?\??:"#,
        members: "fields",
        ordered: false,
        least: 2,
    },
    Shape {
        layer: "bindings/python/teistro/__init__.py",
        generated: "bindings/python/teistro/_requests.py",
        pattern: r"(?m)^class (?<name>\w+)\(TypedDict[^)]*\):\n(?<keys>(?:[ \t].*\n|\n)*)",
        member: r"^    (\w+):",
        members: "fields",
        ordered: false,
        least: 2,
    },
];

/// Each shape `pattern` finds in `text`: its name, the line it starts on
/// and its members, in order where `ordered` and sorted otherwise. A
/// comment line holds no member.
fn shapes<'a>(
    text: &'a str,
    pattern: &regex::Regex,
    member: &regex::Regex,
    ordered: bool,
    least: usize,
) -> Vec<(&'a str, usize, Vec<&'a str>)> {
    pattern
        .captures_iter(text)
        .filter_map(|found| {
            let name = found.name("name")?;
            let mut members: Vec<&str> = found
                .name("keys")?
                .as_str()
                .lines()
                .filter(|line| !line.trim_start().starts_with(['/', '*', '#']))
                .flat_map(|line| member.captures_iter(line))
                .filter_map(|m| Some(m.get(1)?.as_str()))
                .collect();
            if !ordered {
                members.sort_unstable();
                members.dedup();
            }
            let line = text.get(..name.start())?.matches('\n').count() + 1;
            // An enum whose members carry no key is not a key set.
            (members.len() >= least).then_some((name.as_str(), line, members))
        })
        .collect()
}

/// That no hand-written layer keeps a generated request's key set or
/// record under a name of its own.
///
/// A twin named like the record it copies is caught above, or by Dart's
/// analyser. One named otherwise is not: the schema called eleven key sets
/// by a bare word (`Clock`, `Bird`, `Sight`) and the layers had each
/// written the same keys again as `PakshiClock`, `PakshiBird`,
/// `VedhaSight`, twenty copies in all, which matching the keys found
/// (2026-10-27); the records' fields, matched as sets, found eleven more in
/// Node and Python (`ChartPlace` for `GeoPlace`, `PublishedSetAsked` for
/// `PublishedSet`).
/// The schema now carries the clearer name; this keeps it one.
fn layers_do_not_rekey_a_request(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "layer-does-not-twin-a-request";
    let mut allowed_seen = Vec::new();
    for shape in &SHAPES {
        let (Ok(pattern), Ok(member)) = (
            regex::Regex::new(shape.pattern),
            regex::Regex::new(shape.member),
        ) else {
            continue;
        };
        let (Ok(text), Ok(requests)) = (
            std::fs::read_to_string(root.join(shape.layer)),
            std::fs::read_to_string(root.join(shape.generated)),
        ) else {
            outcome.failures.push(Finding {
                file: shape.layer.to_owned(),
                line: 1,
                text: String::from("could not be read, nor its generated requests"),
                rule: RULE,
            });
            continue;
        };
        let read = |text| shapes(text, &pattern, &member, shape.ordered, shape.least);
        let (made, kept) = (read(&requests), read(&text));
        if made.is_empty() || kept.is_empty() {
            outcome.failures.push(Finding {
                file: shape.layer.to_owned(),
                line: 1,
                text: format!(
                    "no shape with {} was read here or in its generated requests; the pattern no longer matches",
                    shape.members
                ),
                rule: RULE,
            });
            continue;
        }
        for (name, line, members) in kept {
            let Some((twin, ..)) = made
                .iter()
                .find(|(other, _, its)| *its == members && *other != name)
            else {
                continue;
            };
            let finding = Finding {
                file: shape.layer.to_owned(),
                line,
                text: format!(
                    "declares `{name}` with the {} of the generated `{twin}`; name the schema's type \
                     `{name}` (`schemars(rename)`) and use the generated one",
                    shape.members
                ),
                rule: RULE,
            };
            if let Some((listed, _)) = KEPT_TWINS.iter().find(|(listed, _)| *listed == name) {
                allowed_seen.push(*listed);
                outcome.allowed.push(finding);
            } else {
                outcome.failures.push(finding);
            }
        }
    }
    for (name, _) in KEPT_TWINS {
        if !allowed_seen.contains(name) {
            outcome.failures.push(Finding {
                file: String::from("xtask/src/lints.rs"),
                line: 1,
                text: format!(
                    "`{name}` is listed as a kept twin and no layer keeps it; drop it from the list"
                ),
                rule: RULE,
            });
        }
    }
}

/// Where the measured pages live, and the suffix that marks one.
const MEASURED: (&str, &str) = ("docs/03-design", "-measured.md");

/// The tree every other generated page lives in, and what its status line
/// says: a page anywhere under `docs` that calls itself generated is one,
/// whatever its name (`ACCURACY.md` was outside the suffix's reach).
const GENERATED: (&str, &str) = ("docs", "Status: `generated`");

/// Every Markdown file under `dir`, as paths relative to `root`.
fn markdown_under(root: &Path, dir: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut pending = vec![root.join(dir)];
    while let Some(here) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&here) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|ext| ext == "md")
                && let Ok(relative) = path.strip_prefix(root)
            {
                found.push(relative.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    found
}

/// That every generated page **names the gate that holds it**, or says it
/// has none.
///
/// The repository's whole discipline is that a measured number is
/// regenerated and compared, so it cannot rot. That holds for as long as
/// something regenerates it, and nothing checked that anything did. An
/// audit corrupted all 36 pages at once and ran the whole fast check to
/// see which nobody noticed: **two**. One,
/// `builtin-ephemeris-measured.md`, says on its own first line that there
/// is no `check-vsop` yet and why — an inventory rather than a silence.
/// The other said only "Do not edit", which is a request and not a check,
/// and was 0.07 seconds to regenerate.
///
/// So a page's own header is the declaration: it names `check-<gate>`,
/// which must exist in `xtask`, or it says in as many words that it has
/// none. Both ways fail — a page naming a gate that does not exist, and a
/// page claiming neither.
///
/// A generated page is a `-measured.md` page of `03-design`, or any page
/// under `docs` whose status line says `generated`: `ACCURACY.md` was
/// generated and gated and this lint could not see it.
fn generated_pages_are_gated(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "generated-page-is-gated";
    let (measured, suffix) = MEASURED;
    let (tree, status) = GENERATED;
    let Ok(xtask) = std::fs::read_to_string(root.join("xtask/src/main.rs")) else {
        return;
    };
    let mut pages: Vec<(String, String)> = Vec::new();
    for file in markdown_under(root, tree) {
        let Ok(text) = std::fs::read_to_string(root.join(&file)) else {
            continue;
        };
        let header = text.split("\n\n").take(2).collect::<String>();
        let is_measured = file.starts_with(&format!("{measured}/")) && file.ends_with(suffix);
        if is_measured || header.contains(status) {
            pages.push((file, text));
        }
    }
    pages.sort();
    for (name, text) in pages {
        // The header is the first paragraph: a page says what holds it
        // where it says what wrote it.
        let header = text.split("\n\n").take(2).collect::<String>();
        // A header may name a gate in order to say it has **none**, as
        // the built-in ephemeris page does: "There is no `check-vsop`
        // yet, and the reason is recorded below". Reading that as a claim
        // is how this lint first reported the one page that was already
        // being honest.
        let declares_none = header.contains("no `check-");
        let named: Vec<&str> = if declares_none {
            Vec::new()
        } else {
            header
                .split('`')
                // Named bare or as the command that runs it.
                .map(|piece| piece.strip_prefix("cargo xtask ").unwrap_or(piece))
                .filter(|piece| piece.starts_with("check-"))
                .collect()
        };
        if named.is_empty() {
            // No gate named: the page must say so, as the ephemeris one
            // does, rather than leaving a reader to assume there is one.
            if !declares_none {
                outcome.failures.push(Finding {
                    file: name.clone(),
                    line: 3,
                    text: String::from(
                        "names no `check-` gate and does not say it has none; a generated page \
                         that nothing regenerates is a measurement that can rot",
                    ),
                    rule: RULE,
                });
            }
            continue;
        }
        for gate in named {
            if !dispatches(&xtask, gate) && !gate_in_passes(&xtask, gate) {
                outcome.failures.push(Finding {
                    file: name.clone(),
                    line: 3,
                    text: format!("names `{gate}`, which `xtask` does not declare"),
                    rule: RULE,
                });
            }
        }
    }
}

/// Whether a `check-<name>` gate comes from a row of the passes table,
/// which declares its gate by the row's own name rather than by an arm.
/// Whether `main` dispatches `gate`: an arm of its own, `Some("check-x")`,
/// or the last of an arm shared with the command that writes the page,
/// `Some(command @ ("x" | "check-x"))`.
fn dispatches(xtask: &str, gate: &str) -> bool {
    xtask.contains(&format!("Some(\"{gate}\")")) || xtask.contains(&format!("| \"{gate}\")) =>"))
}

fn gate_in_passes(xtask: &str, gate: &str) -> bool {
    let Some(pass) = gate.strip_prefix("check-") else {
        return false;
    };
    // `rustfmt` wraps a long row, so the name is either the head of a
    // one-line tuple or a line of its own.
    let quoted = format!("\"{pass}\"");
    xtask.contains(&format!("({quoted}, "))
        || xtask
            .lines()
            .any(|line| line.trim() == format!("{quoted},"))
}

/// The register of questions, and the tracker that must name the open ones.
const REGISTER: (&str, &str) = ("docs/QUESTIONS.md", "docs/STATUS.md");

/// The phrases that count the open questions in prose, which is the one
/// thing about them that has gone stale twice.
///
/// A count beside a register that grows is the rot this repository keeps
/// finding, and this instance is worse than most: the sentence sits in the
/// **first numbered step of "How to resume"**, which is the first thing a
/// reader is told to trust. It said "none is open" with one open, then
/// "one question is open" with two.
/// Three and not more: the last two subsume every counted phrasing, and
/// a longer list would report one occurrence twice.
const COUNTED_IN_PROSE: [&str; 3] = ["none is open", "question is open", "questions are open"];

/// The heading of the step a reader is told to start from.
const RESUME: &str = "## How to resume";

/// The other list a settled question must not be left in: what remains.
///
/// `Q24`'s mailboxes were chosen and the item stayed here, so anyone
/// resuming had a decided question on their list of work. It is a
/// different heading from [`RESUME`] and the same rot.
const NEXT: &str = "## Next";

/// That the tracker names every question the register still has open, and
/// counts none of them.
///
/// Both halves matter. A question opened and not mentioned leaves a reader
/// resuming from a document that does not know about it; a **count** is
/// right on the day it is written and wrong on the next.
///
/// The name has to be in **"How to resume"** and not merely somewhere in
/// the file, which the first draft of this lint allowed: the session log
/// records every question as it opens, so a row there would have
/// satisfied the check while the step a reader actually starts from had
/// gone quiet again.
fn open_questions_are_named(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "open-question-is-named";
    let (register, tracker) = REGISTER;
    let (Ok(questions), Ok(status)) = (
        std::fs::read_to_string(root.join(register)),
        std::fs::read_to_string(root.join(tracker)),
    ) else {
        return;
    };
    // The step itself, to the next heading: a log row naming a question
    // is a record of the past and not an orientation for a reader.
    let resume = section_of(&status, RESUME);
    if resume.is_empty() {
        outcome.failures.push(Finding {
            file: tracker.to_owned(),
            line: 1,
            text: format!("`{RESUME}` is not in the tracker any more"),
            rule: RULE,
        });
        return;
    }
    // Both lists of what is left to do: a decided question belongs in
    // neither, and an open one must be named in the first.
    let next = section_of(&status, NEXT);
    for (at, line) in questions.lines().enumerate() {
        let Some(rest) = line.strip_prefix("## ") else {
            continue;
        };
        let Some(number) = rest.split('.').next() else {
            continue;
        };
        // Open: the step a reader starts from must name it. Decided: it
        // must **not**, because a settled question left in a list of what
        // remains is work someone will go looking for. `Q24` sat there
        // after its mailboxes were chosen, and `Q39` after this session
        // decided it — the second put there by the very step that
        // requires an open one to be named, which is why both directions
        // belong in one rule.
        if line.ends_with(": `open`") && !names_question(resume, number) {
            outcome.failures.push(Finding {
                file: register.to_owned(),
                line: at + 1,
                text: format!(
                    "`{number}` is open and {tracker}'s \"How to resume\" does not name it"
                ),
                rule: RULE,
            });
        }
        for (list, heading) in [(resume, RESUME), (next, NEXT)] {
            if line.ends_with(": `decided`") && names_question(list, number) {
                outcome.failures.push(Finding {
                    file: register.to_owned(),
                    line: at + 1,
                    text: format!(
                        "`{number}` is decided and {tracker}'s `{heading}` still names it"
                    ),
                    rule: RULE,
                });
            }
        }
    }
    for phrase in COUNTED_IN_PROSE {
        if status.contains(phrase) {
            outcome.failures.push(Finding {
                file: tracker.to_owned(),
                line: line_of(&status, phrase),
                text: format!(
                    "`{phrase}` counts the open questions in prose, and a count is right for one \
                     day; name them instead and let {register} be the authority"
                ),
                rule: RULE,
            });
        }
    }
}

/// The text under a heading: from the line after it to the next line that
/// opens a `## ` heading, or the empty string when no line is the heading.
///
/// The heading is matched as a **line** and never as a substring. The
/// resume step itself says a decided question "may not be named in this
/// step or in `## Next`", so the first `## Next` in the tracker is a
/// mention, and reading from there checked the tail of the step in place
/// of the list it names. A heading may carry more words after a space.
fn section_of<'a>(text: &'a str, heading: &str) -> &'a str {
    let mut lines = text.split_inclusive('\n');
    let mut start = 0;
    let mut found = false;
    for line in lines.by_ref() {
        start += line.len();
        found = line
            .trim_end_matches(['\n', '\r'])
            .strip_prefix(heading)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(' '));
        if found {
            break;
        }
    }
    if !found {
        return "";
    }
    let mut end = start;
    for line in lines {
        if line.starts_with("## ") {
            break;
        }
        end += line.len();
    }
    text.get(start..end).unwrap_or_default()
}

/// Whether a text names a question (`Q24`) as a whole token: not preceded
/// by a letter or digit, and not followed by another digit.
///
/// A substring test reads `Q4` in `Q40`, so a decided `Q4` would be held
/// against a list that names only `Q40`, and an open `Q4` would count as
/// named by it.
fn names_question(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(at, _)| {
        let before = text.get(..at).and_then(|head| head.chars().next_back());
        let after = text
            .get(at + id.len()..)
            .and_then(|tail| tail.chars().next());
        !before.is_some_and(char::is_alphanumeric) && !after.is_some_and(|c| c.is_ascii_digit())
    })
}

/// The tracker's table of what is built, and where its rows come from.
const CRATE_TABLE: (&str, &str) = ("docs/STATUS.md", "| crate | what it is |");

/// That every crate in the workspace is named in the tracker's table, and
/// that the table names no crate that is not there.
///
/// A hand-kept list beside a directory that grows is the rot this
/// repository keeps finding in its own prose: the table was missing
/// **eight** crates on 2026-09-22 — `rules`, `interpret`, `dasha`,
/// `strength`, `sdk`, `geometry`, `render-svg` and `ephemeris-builtin`,
/// which is most of what Phases 4 to 6 produced — and nothing noticed
/// because nothing compared it to `crates/`. The gate list two items above
/// it went stale the same way and became a pointer; this one is a table
/// with a sentence a crate, so it is held instead.
///
/// A row may name more than one crate (`` `time`, `port-timezone` ``), so
/// every backticked name in a row's **first** cell counts. Only the first:
/// the `chart` row's description names `day`, `bhava`, `zodiac` and
/// `foundation`, which are modules and not crates, and a looser read
/// reports four crates that do not exist.
fn crates_are_listed(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "crate-is-listed";
    let (tracker, heading) = CRATE_TABLE;
    let Ok(text) = std::fs::read_to_string(root.join(tracker)) else {
        return;
    };
    if !text.contains(heading) {
        outcome.failures.push(Finding {
            file: tracker.to_owned(),
            line: 1,
            text: format!("`{heading}` is not in the tracker any more"),
            rule: RULE,
        });
        return;
    }
    let listed: std::collections::BTreeSet<&str> = text
        .lines()
        .skip_while(|line| !line.contains(heading))
        .map(str::trim_start)
        .take_while(|line| line.starts_with('|'))
        .filter_map(|row| row.split('|').nth(1))
        .flat_map(|cell| cell.split('`').skip(1).step_by(2))
        .collect();
    let line = line_of(&text, heading);
    let Ok(entries) = std::fs::read_dir(root.join("crates")) else {
        return;
    };
    let mut present: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for entry in entries.flatten() {
        if entry.path().join("Cargo.toml").is_file()
            && let Some(name) = entry.file_name().to_str()
        {
            present.insert(name.to_owned());
        }
    }
    for name in &present {
        if !listed.contains(name.as_str()) {
            outcome.failures.push(Finding {
                file: tracker.to_owned(),
                line,
                text: format!("`crates/{name}` is built and the tracker's table never names it"),
                rule: RULE,
            });
        }
    }
    for name in &listed {
        if !present.contains(*name) {
            outcome.failures.push(Finding {
                file: tracker.to_owned(),
                line,
                text: format!("the tracker's table names `{name}` and `crates/` has no such crate"),
                rule: RULE,
            });
        }
    }
}

/// Every boundary module the description is read from.
///
/// The API description is extracted from a hand-written list of sources
/// ([`teistro_idl::sdk::SOURCES`]), and the C header and all three
/// bindings are generated from that description. A module of the `ffi`
/// crate that holds entry points and is **not** on that list is
/// therefore invisible: it compiles, it exports its symbols, and no
/// binding has ever heard of it. Nothing compared the list against the
/// crate, which is `gate-has-a-runner` a third time — an artefact that
/// exists and nothing reads — so this does.
///
/// A module with no `#[unsafe(no_mangle)]` entry point has nothing to
/// describe and is not expected on the list.
fn boundary_sources(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "boundary-is-described";
    let listed: std::collections::BTreeSet<&str> =
        teistro_idl::sdk::SOURCES.iter().copied().collect();
    for path in sources(&root.join("crates/ffi/src")) {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        if !text.contains("#[unsafe(no_mangle)]") {
            continue;
        }
        let shown = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string()
            .replace('\\', "/");
        if listed.contains(shown.as_str()) {
            continue;
        }
        let excused = text
            .lines()
            .take_while(|line| line.starts_with("//!") || line.trim().is_empty())
            .any(|line| line.contains(&format!("lint: {RULE}")));
        let finding = Finding {
            file: shown,
            line: 1,
            text: String::from(
                "holds entry points and is not in `teistro_idl::sdk::SOURCES`, \
                 so no binding has heard of them",
            ),
            rule: RULE,
        };
        if excused {
            outcome.allowed.push(finding);
        } else {
            outcome.failures.push(finding);
        }
    }
}

/// Every entry point of the boundary is reached by some emitter.
///
/// `boundary-is-described` holds that a *file* of entry points is on the
/// description's source list. This holds the next thing along: that each
/// **function** on that list is placed by one of the rules the emitters
/// group by — a free function, an opaque's constructor, one of its
/// factories, a method of one, its destructor or its last-error reader.
/// A function none of them matches is described, generated into every
/// `extern` declaration, and reachable from no binding.
///
/// It was written because one had been in exactly that state:
/// `ts_context_new_with_provider` takes a `handle` of `TsProvider` that
/// is not its first parameter, so it is nobody's method; and `TsContext`
/// already had a constructor, so it is not that either. The plugin route
/// the whole of ADR-0029 is about therefore stopped at the boundary in
/// every binding but Rust, and nothing said so.
fn entry_points_reachable(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "entry-point-is-reachable";
    let Ok(text) = std::fs::read_to_string(root.join("idl").join("api.json")) else {
        return;
    };
    let Ok(api) = serde_json::from_str::<teistro_idl::model::Api>(&text) else {
        return;
    };
    let mut placed: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for function in &api.functions {
        if teistro_idl::rules::is_free_function(function) {
            placed.insert(&function.name);
        }
    }
    for opaque in &api.opaques {
        for found in [
            teistro_idl::rules::constructor(&api, opaque),
            teistro_idl::rules::destructor(&api, opaque),
            teistro_idl::rules::last_error(&api, opaque),
        ]
        .into_iter()
        .flatten()
        {
            placed.insert(&found.name);
        }
        for method in teistro_idl::rules::methods(&api, opaque) {
            placed.insert(&method.name);
        }
        // A second way in, beside the constructor: the rule this lint's
        // own first run called for.
        for factory in teistro_idl::rules::factories(&api, opaque) {
            placed.insert(&factory.name);
        }
        // A handle derived from one of its own: an instance method
        // answering a new instance (`ts_context_derive`).
        for deriver in teistro_idl::rules::derivers(&api, opaque) {
            placed.insert(&deriver.name);
        }
    }
    for function in &api.functions {
        if placed.contains(function.name.as_str()) {
            continue;
        }
        let deferred = AWAITING_AN_EMITTER
            .iter()
            .find(|(name, _)| *name == function.name);
        let finding = Finding {
            file: function.source.clone(),
            line: 1,
            text: match deferred {
                Some((name, awaiting)) => format!("`{name}` is unplaced: {awaiting}"),
                None => format!(
                    "`{}` matches no emitter rule — not a free function, and no opaque's \
                     constructor, factory, deriver, method, destructor or last-error reader — so it \
                     is described and reachable from no binding",
                    function.name
                ),
            },
            rule: RULE,
        };
        if deferred.is_some() {
            outcome.allowed.push(finding);
        } else {
            outcome.failures.push(finding);
        }
    }
}

/// Entry points no emitter rule places yet, each with what will place
/// it.
///
/// **An inventory rather than a silence**, which is what
/// `knob-has-a-reader` keeps for the same reason: the gate prints every
/// row on every run, so a deferral is read rather than forgotten, and a
/// row that has been placed since becomes a stale allowance — itself a
/// failure of that rule's own kind.
///
/// Empty, and it was not: `ts_context_new_with_provider` sat here for
/// exactly as long as it took to write `rules::factories` and teach the
/// three emitters a second way in. Leaving the list in place is the
/// point — the next one has somewhere to be declared.
const AWAITING_AN_EMITTER: [(&str, &str); 0] = [];

/// Python is spawned in one place, and that place puts it in UTF-8 mode.
///
/// Two halves of one property, both read off `xtask`'s own source: the
/// interpreter is named once, and no module builds a Python `Command`
/// of its own. `binding::python_command` is that place, and the reason
/// it has to be one place is in its doc comment -- `PYTHONUTF8`, which
/// every program that prints what this SDK returns needs on Windows.
///
/// Born of a fix that went into one gate when four needed it: the
/// binding's examples were fixed and `check-parity`'s runner failed on
/// the next run with the same `UnicodeEncodeError`. A rule over the
/// source catches the third and fourth without another matrix run.
fn python_in_utf8(root: &Path, outcome: &mut Outcome) {
    spawned_in_one_place(root, outcome, "python-runs-in-utf8-mode", |line| {
        (line.contains("Command::new(") && line.to_lowercase().contains("python"))
            || line.contains(r#"env::var("PYTHON")"#)
    });
}

/// Java is spawned in one place, and that place sets UTF-8 output:
/// `binding::java_command`, for the reason its doc comment gives. Born of
/// the same fix as [`python_in_utf8`] landing in one of Java's gates.
fn java_in_utf8(root: &Path, outcome: &mut Outcome) {
    spawned_in_one_place(root, outcome, "java-runs-in-utf8", |line| {
        line.contains(r#"Command::new("java")"#)
    });
}

/// The Java loader's host table names every platform a release builds.
///
/// `Host.platform` maps what a JVM reports to a release's platform name,
/// and the binding's test holds one row per platform. A platform added to
/// `PLATFORMS` and not to that test would ship a jar whose loader names
/// the host some other way, which no machine of ours would notice (list,
/// don't infer).
fn java_host_names_every_platform(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "java-host-names-every-platform";
    const TEST: &str = "bindings/java/test/com/teispace/teistro/BindingTest.java";
    let Ok(text) = std::fs::read_to_string(root.join(TEST)) else {
        outcome.failures.push(Finding {
            file: TEST.to_owned(),
            line: 0,
            text: "the Java binding's test is not there to read".to_owned(),
            rule: RULE,
        });
        return;
    };
    for platform in crate::platform::PLATFORMS {
        let name = platform.name();
        if !text.contains(&format!("\"{name}\"}}")) {
            outcome.failures.push(Finding {
                file: TEST.to_owned(),
                line: 0,
                text: format!("no host row names `{name}`"),
                rule: RULE,
            });
        }
    }
}

/// Every line of `xtask`'s source outside its tests that `spawns` matches
/// is a finding under `rule`, unless the line excuses itself.
fn spawned_in_one_place(
    root: &Path,
    outcome: &mut Outcome,
    rule: &'static str,
    spawns: impl Fn(&str) -> bool,
) {
    for path in sources(&root.join("xtask/src")) {
        // Not this file: a rule cannot be written without naming what it
        // looks for, and its own needles are not Python being spawned.
        if path.file_name().is_some_and(|name| name == "lints.rs") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let shown = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        for (number, line) in outside_tests(&text) {
            if line.trim_start().starts_with("//") || !spawns(line) {
                continue;
            }
            let finding = Finding {
                file: shown.clone(),
                line: number,
                text: format!("`{}`", line.trim()),
                rule,
            };
            if excused(line, rule) {
                outcome.allowed.push(finding);
            } else {
                outcome.failures.push(finding);
            }
        }
    }
}

/// Every target of the façade crate that names a feature-gated
/// ephemeris declares the feature it needs.
///
/// That a tier feature turns on the base feature it refines.
///
/// A crate whose sources read `#[cfg(feature = "builtin-ephemeris")]` and
/// whose manifest offers `builtin-compact`, `builtin-standard` and
/// `builtin-full` has four features and one guard: a tier that forwards to
/// a dependency without also naming the crate's own base feature builds a
/// library with a built-in ephemeris underneath and no way to ask for it.
///
/// That is not hypothetical either. `teistro-ffi`'s tiers forwarded only —
/// `builtin-standard = ["teistro/builtin-standard"]` — so every tier build
/// refused `TsEphemeris::Builtin` as `UNSUPPORTED`, and the verify matrix's
/// three tier jobs failed on it. The façade next door had the same four
/// features written the right way, which is the shape this project keeps
/// meeting: one rule, two places, right in one of them.
///
/// The rule reads both the sources and the manifest, so a crate that stops
/// gating on the feature stops being held to it, and one that starts cannot
/// be added without the line.
fn tiers_turn_on_their_base(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "a-tier-turns-on-its-base";
    const BASE: &str = "builtin-ephemeris";
    for crate_dir in ["crates/ffi", "crates/sdk"] {
        let manifest = root.join(crate_dir).join("Cargo.toml");
        let Ok(text) = std::fs::read_to_string(&manifest) else {
            continue;
        };
        // Only a crate that actually gates on the base feature can be
        // broken by a tier that leaves it off.
        if !gates_on(&root.join(crate_dir).join("src"), BASE) {
            continue;
        }
        for (at, line) in text.lines().enumerate() {
            let Some((name, rest)) = line.split_once('=') else {
                continue;
            };
            let name = name.trim();
            if !name.starts_with("builtin-") || name == BASE || !rest.contains('[') {
                continue;
            }
            if !rest.contains(BASE) {
                outcome.failures.push(Finding {
                    file: format!("{crate_dir}/Cargo.toml"),
                    line: at + 1,
                    text: format!(
                        "`{name}` forwards a tier without turning on `{BASE}`, so this \
                         crate's own `cfg` stays off and the built-in cannot be asked for"
                    ),
                    rule: RULE,
                });
            }
        }
    }
}

/// That every module family is in `full`, and forwarded whole.
///
/// A family is a façade feature that turns on optional crates and the
/// families it requires, and nothing else (`03-design/wasm-profiles.md`):
/// `kp = ["chart", "dep:teistro-kp"]`. Three manifests have to agree on
/// the set: the façade's `full` names each family; the boundary's `full`
/// is `teistro/full` plus each family, and each of its families forwards
/// the façade's and turns on the boundary's own copy of each family it
/// requires (an optional crate of the boundary's own beside them is its
/// business); the wasm crate's `full` is the boundary's. A family the façade gains and the boundary does not
/// forward builds into every default library while each entry point into
/// it answers `CAPABILITY`, and nothing compiled without the family would
/// notice, since that build is right.
///
/// The rule reads the set from the façade's optional crates, so a ninth
/// family cannot be added without the lines that carry it. The switches
/// are held the same way, the locales (`locales` and each `locale-…`,
/// SR-150) and the texts (`texts` and each feature it names, core#241):
/// `full` names each group, and each switch is forwarded down the line.
fn families_are_forwarded(root: &Path, outcome: &mut Outcome) {
    // The façade's switches, its locales (SR-150) and its texts (core#241),
    // cross the same three manifests as a family does, though no crate
    // stands behind them: `full` names each group, and the boundary and
    // the wasm crate forward each switch they name to the crate beneath
    // them.
    const GROUPS: [&str; 2] = ["locales", "texts"];
    const RULE: &str = "families-are-forwarded";
    const CRATES: [&str; 3] = ["crates/sdk", "crates/ffi", "bindings/wasm/native"];
    let manifests = CRATES.map(|dir| Manifest::read(root, dir));
    let [Some(sdk), Some(ffi), Some(wasm)] = &manifests else {
        outcome.failures.push(Finding {
            file: String::from("crates/sdk/Cargo.toml"),
            line: 0,
            text: String::from(
                "a `[features]` table of the façade, the boundary or the wasm crate could not be read",
            ),
            rule: RULE,
        });
        return;
    };
    let families = sdk.families();
    let texts = sdk.list("texts");
    let switches: Vec<String> = sdk
        .features
        .keys()
        .filter(|name| {
            GROUPS.contains(&name.as_str()) || name.starts_with("locale-") || texts.contains(name)
        })
        .cloned()
        .collect();
    // The boundary has the documents whatever it is built with, so its
    // `full` has nothing to forward for them.
    let sdk_full: Vec<String> = std::iter::once(String::from(DOCUMENTS))
        .chain(families.iter().cloned())
        .chain(GROUPS.map(String::from))
        .collect();
    let in_full: Vec<String> = families
        .iter()
        .cloned()
        .chain(
            switches
                .iter()
                .filter(|name| GROUPS.contains(&name.as_str()))
                .cloned(),
        )
        .collect();
    let mut wanted: Vec<(&Manifest, &str, Vec<String>)> = vec![
        (sdk, "full", sdk_full),
        (ffi, "full", {
            let mut full = in_full;
            full.push(String::from("teistro/full"));
            full
        }),
        (wasm, "full", vec![String::from("teistro-ffi/full")]),
    ];
    for switch in &switches {
        wanted.push((ffi, switch, vec![format!("teistro/{switch}")]));
        if wasm.features.contains_key(switch.as_str()) {
            wanted.push((wasm, switch, vec![format!("teistro-ffi/{switch}")]));
        }
    }
    for family in &families {
        let mut forwarded = vec![format!("teistro/{family}")];
        forwarded.extend(
            sdk.list(family)
                .into_iter()
                .filter(|required| families.contains(required)),
        );
        wanted.push((ffi, family, forwarded));
        // A profile's crate names only the families it keeps.
        if wasm.features.contains_key(family.as_str()) {
            wanted.push((wasm, family, vec![format!("teistro-ffi/{family}")]));
        }
    }
    for (manifest, name, mut expected) in wanted {
        expected.sort();
        let mut found = manifest.list(name);
        // The boundary's own optional crates, which the façade knows
        // nothing of.
        found.retain(|entry| !entry.starts_with("dep:"));
        found.sort();
        if found != expected {
            outcome.failures.push(manifest.finding(
                name,
                format!("`{name}` names {found:?} where the families make it {expected:?}"),
                RULE,
            ));
        }
    }
    for manifest in manifests.iter().flatten() {
        if !manifest.list("default").iter().any(|f| f == "full") {
            outcome.failures.push(manifest.finding(
                "default",
                String::from("`default` leaves out `full`, so a plain build drops every family"),
                RULE,
            ));
        }
    }
    dependents_name_their_families(root, &families, outcome);
}

/// That a crate taking the façade or the boundary without its default
/// features names the families it uses.
///
/// Inside the workspace, cargo unifies features, so such a crate builds
/// with whatever another member turned on and its own line is never
/// tested; a job that builds it alone (the ephemeris tiers build the
/// provider kit so) gets no family at all. The kit failed every tier job
/// exactly so. The boundary and the wasm crate are exempt: their own
/// `full` forwards the families, which the rule above holds.
fn dependents_name_their_families(root: &Path, families: &[String], outcome: &mut Outcome) {
    const RULE: &str = "families-are-forwarded";
    const HELD: [&str; 2] = ["teistro", "teistro-ffi"];
    let mut manifests: Vec<PathBuf> = ["crates", "bindings"]
        .iter()
        .flat_map(|top| {
            std::fs::read_dir(root.join(top))
                .into_iter()
                .flatten()
                .flatten()
        })
        .flat_map(|entry| {
            [
                entry.path().join("Cargo.toml"),
                entry.path().join("native/Cargo.toml"),
            ]
        })
        .chain([root.join("xtask/Cargo.toml")])
        .filter(|path| path.is_file())
        .collect();
    manifests.sort();
    for path in manifests {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(parsed) = text.parse::<toml::Table>() else {
            continue;
        };
        let forwards = parsed
            .get("features")
            .and_then(toml::Value::as_table)
            .is_some_and(|features| features.contains_key("full"));
        if forwards {
            continue;
        }
        for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let Some(dependencies) = parsed.get(table).and_then(toml::Value::as_table) else {
                continue;
            };
            for held in HELD {
                let Some(entry) = dependencies.get(held).and_then(toml::Value::as_table) else {
                    continue;
                };
                let defaults_off =
                    entry.get("default-features").and_then(toml::Value::as_bool) == Some(false);
                let named = entry
                    .get("features")
                    .and_then(toml::Value::as_array)
                    .is_some_and(|features| {
                        features
                            .iter()
                            .filter_map(toml::Value::as_str)
                            .any(|feature| {
                                feature == "full" || families.iter().any(|family| family == feature)
                            })
                    });
                if defaults_off && !named {
                    let shown = path
                        .strip_prefix(root)
                        .unwrap_or(&path)
                        .display()
                        .to_string()
                        .replace('\\', "/");
                    outcome.failures.push(Finding {
                        line: line_of(&text, &format!("{held} = ")),
                        file: shown,
                        text: format!(
                            "takes `{held}` without its default features and names no family, so built alone it has none; add `features = [\"full\"]` or the families it uses"
                        ),
                        rule: RULE,
                    });
                }
            }
        }
    }
}

/// That the provider kit and each adapter leave the façade's switches to
/// their consumer (SR-167).
///
/// Cargo unifies features, so a switch a provider's library turns on is on
/// in every build that links the provider. The kit once took `full`, and
/// with it every family and every text: a consumer that named its families
/// shipped all of them in each native library, and a text it forgot
/// (`festival-about`) was missing only in the browser build, which has no
/// native provider. So the kit's and each adapter's own lines take the
/// façade without its defaults and without `full`, a group (`texts`,
/// `locales`) or any switch either names. A test may take more, in
/// `[dev-dependencies]`, since that line never reaches a consumer.
fn providers_leave_switches(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "providers-leave-switches";
    const KIT: &str = "crates/ephemeris-kit/Cargo.toml";
    let Some(sdk) = Manifest::read(root, "crates/sdk") else {
        outcome.failures.push(Finding {
            file: String::from("crates/sdk/Cargo.toml"),
            line: 0,
            text: String::from("the façade's `[features]` table could not be read"),
            rule: RULE,
        });
        return;
    };
    let refused: Vec<String> = ["full", "texts", "locales", DOCUMENTS]
        .into_iter()
        .map(String::from)
        .chain(sdk.list("texts"))
        .chain(sdk.list("locales"))
        .collect();
    let mut manifests: Vec<PathBuf> = std::fs::read_dir(root.join("adapters"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path().join("rust/Cargo.toml"))
        .filter(|path| path.is_file())
        .collect();
    manifests.sort();
    manifests.insert(0, root.join(KIT));
    for path in manifests {
        let shown = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string()
            .replace('\\', "/");
        let Some((text, parsed)) = std::fs::read_to_string(&path).ok().and_then(|text| {
            let parsed = text.parse::<toml::Table>().ok()?;
            Some((text, parsed))
        }) else {
            outcome.failures.push(Finding {
                file: shown,
                line: 0,
                text: String::from("the manifest could not be read"),
                rule: RULE,
            });
            continue;
        };
        for table in ["dependencies", "build-dependencies"] {
            let Some(line) = parsed
                .get(table)
                .and_then(toml::Value::as_table)
                .and_then(|dependencies| dependencies.get("teistro"))
            else {
                continue;
            };
            for problem in switches_taken(line, &refused) {
                outcome.failures.push(Finding {
                    file: shown.clone(),
                    line: line_of(&text, "teistro = "),
                    text: format!(
                        "`[{table}]` {problem}, which every consumer of this crate then gets; name only the families its own code uses and leave the switches to the consumer"
                    ),
                    rule: RULE,
                });
            }
        }
    }
}

/// A provenance's hash is made by `envelope::stamp`, which a build without
/// `documents` leaves unmade: a `content_hash` in its place links the
/// request's or the answer's whole writer again. One that decides something
/// is excused by name.
fn stamps_are_stamped(root: &Path, outcome: &mut Outcome) {
    scan(
        root,
        &["chart", "panchanga", "sdk"],
        "a-stamp-is-stamped",
        &["content_hash(&", "hash_of(&"],
        outcome,
    );
}

/// That no crate decides for its consumer whether documents are read and
/// answers hashed (`docs/03-design/documents-switch.md`).
///
/// `teistro-core`'s `documents` is on by default, for whoever depends on
/// that crate alone, and cargo unifies features: one library of the SDK's
/// taking the core with its defaults links every type's reader and writer
/// into a build that asked for neither, and nothing but its size would say
/// so. So each library's own line takes the core without them. The boundary
/// and the server always have the documents, and are not held to it; a
/// test's line, in `[dev-dependencies]`, never reaches a consumer.
fn documents_are_the_consumers(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "documents-are-the-consumer-s";
    const ALWAYS: [&str; 2] = ["ffi", "mcp"];
    let adapters = std::fs::read_dir(root.join("adapters"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path().join("rust/Cargo.toml"));
    let mut manifests: Vec<PathBuf> = every_crate(root)
        .iter()
        .filter(|name| !ALWAYS.contains(&name.as_str()))
        .map(|name| root.join("crates").join(name).join("Cargo.toml"))
        .chain(adapters)
        .filter(|path| path.is_file())
        .collect();
    manifests.sort();
    for path in manifests {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(parsed) = text.parse::<toml::Table>() else {
            continue;
        };
        let Some(line) = parsed
            .get("dependencies")
            .and_then(toml::Value::as_table)
            .and_then(|dependencies| dependencies.get("teistro-core"))
        else {
            continue;
        };
        let bare = line.get("default-features").and_then(toml::Value::as_bool) == Some(false);
        let named = line
            .get("features")
            .and_then(toml::Value::as_array)
            .is_some_and(|features| features.iter().any(|one| one.as_str() == Some(DOCUMENTS)));
        if !bare || named {
            outcome.failures.push(Finding {
                file: crate::rel(root, &path),
                line: line_of(&text, "teistro-core = "),
                text: String::from(
                    "turns on `teistro-core/documents` for every consumer of this crate; take the core with `default-features = false`",
                ),
                rule: RULE,
            });
        }
    }
}

/// What a dependency line on the façade turns on that a provider must
/// leave to its consumer: its defaults, or a refused feature it names.
fn switches_taken(line: &toml::Value, refused: &[String]) -> Vec<String> {
    const DEFAULTS: &str = "takes `teistro` with its default features (`full`)";
    let Some(entry) = line.as_table() else {
        return vec![String::from(DEFAULTS)];
    };
    let mut taken = Vec::new();
    if entry.get("default-features").and_then(toml::Value::as_bool) != Some(false) {
        taken.push(String::from(DEFAULTS));
    }
    taken.extend(
        entry
            .get("features")
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(toml::Value::as_str)
            .filter(|feature| refused.iter().any(|name| name == feature))
            .map(|feature| format!("turns on `teistro/{feature}`")),
    );
    taken
}

/// A crate's manifest, kept as text for line numbers and parsed for its
/// `[features]` table.
struct Manifest {
    dir: &'static str,
    text: String,
    features: toml::Table,
}

impl Manifest {
    fn read(root: &Path, dir: &'static str) -> Option<Manifest> {
        let text = std::fs::read_to_string(root.join(dir).join("Cargo.toml")).ok()?;
        let parsed: toml::Table = text.parse().ok()?;
        let features = parsed.get("features")?.as_table()?.clone();
        Some(Manifest {
            dir,
            text,
            features,
        })
    }

    /// The feature's entries, or none when it is absent or not a list of
    /// strings.
    fn list(&self, name: &str) -> Vec<String> {
        self.features
            .get(name)
            .and_then(toml::Value::as_array)
            .map(|values| {
                values
                    .iter()
                    .filter_map(toml::Value::as_str)
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The module families: each feature that turns on at least one
    /// optional Teistro crate other than an ephemeris, and otherwise only
    /// other features of this table that do the same.
    fn families(&self) -> Vec<String> {
        let crate_of =
            |entry: &str| entry.starts_with("dep:teistro-") && !entry.contains("ephemeris");
        let mut families: Vec<String> = self
            .features
            .keys()
            .filter(|name| self.list(name).iter().any(|entry| crate_of(entry)))
            .cloned()
            .collect();
        // A family may also turn on a feature of a crate it reaches: the
        // `rashifal` family turns on `teistro-interpret/rashifal`, the
        // composer that reads its readings.
        let feature_of = |entry: &str| {
            entry.starts_with("teistro-") && entry.contains('/') && !entry.contains("ephemeris")
        };
        // A study is registered by its request's hash, so its family turns
        // the documents on.
        // Narrowed until every entry of every family is a crate, a crate's
        // feature, the documents or a family, so a feature that also turns on a tier is
        // not one.
        loop {
            let before = families.len();
            let kept: Vec<String> = families
                .iter()
                .filter(|name| {
                    self.list(name).iter().all(|entry| {
                        crate_of(entry)
                            || feature_of(entry)
                            || entry == DOCUMENTS
                            || families.contains(entry)
                    })
                })
                .cloned()
                .collect();
            families = kept;
            if families.len() == before {
                break;
            }
        }
        families.sort();
        families
    }

    fn finding(&self, name: &str, text: String, rule: &'static str) -> Finding {
        Finding {
            file: format!("{}/Cargo.toml", self.dir),
            line: line_of(&self.text, &format!("{name} = ")),
            text,
            rule,
        }
    }
}

/// Whether any source under `dir` gates on `feature`.
fn gates_on(dir: &Path, feature: &str) -> bool {
    let needle = format!("feature = \"{feature}\"");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let path = entry.path();
        if path.is_dir() {
            return gates_on(&path, feature);
        }
        path.extension().is_some_and(|ext| ext == "rs")
            && std::fs::read_to_string(&path).is_ok_and(|text| text.contains(&needle))
    })
}

/// `Ephemeris::Builtin` exists only under `builtin-ephemeris`, so an
/// example or a test that names it and does **not** carry
/// `required-features` breaks a `--no-default-features` build of the
/// crate instead of being skipped by it. That is not hypothetical: the
/// eight examples and `tests/surface.rs` all had the hole, and nobody
/// saw it because nothing had ever built this crate without its
/// default — the ephemeris tier matrix builds
/// `teistro-ephemeris-builtin` and `teistro-ffi`, not this.
///
/// The C boundary's `TsEphemeris::Builtin` always compiles but is refused
/// as `UNSUPPORTED` without the feature, so a test there fails at run time
/// instead (`tests/terrain.rs` did, on the families job). Both crates are
/// read, and a target may instead gate itself whole with
/// `#![cfg(feature = "builtin-ephemeris")]`.
///
/// The rule reads the source rather than a list, so an example that
/// stops naming the built-in stops needing the line, and a ninth that
/// names it cannot be added without one.
fn targets_declare_their_features(root: &Path, outcome: &mut Outcome) {
    for krate in ["crates/sdk", "crates/ffi"] {
        crate_targets_declare_their_features(root, krate, outcome);
    }
}

/// [`targets_declare_their_features`] for one crate's examples and tests.
fn crate_targets_declare_their_features(root: &Path, krate: &str, outcome: &mut Outcome) {
    const RULE: &str = "target-declares-the-feature-it-needs";
    /// The feature the variant lives behind, and the variant (which
    /// `TsEphemeris::Builtin` contains).
    const GATED: (&str, &str) = ("builtin-ephemeris", "Ephemeris::Builtin");
    let self_gated = format!("#![cfg(feature = \"{}\")]", GATED.0);
    let manifest = root.join(krate).join("Cargo.toml");
    let Ok(manifest_text) = std::fs::read_to_string(&manifest) else {
        outcome.failures.push(Finding {
            file: format!("{krate}/Cargo.toml"),
            line: 0,
            text: String::from("the crate's manifest could not be read"),
            rule: RULE,
        });
        return;
    };
    for (kind, directory) in [
        ("example", format!("{krate}/examples")),
        ("test", format!("{krate}/tests")),
    ] {
        for path in sources(&root.join(&directory)) {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            if !text.contains(GATED.1) || text.contains(&self_gated) {
                continue;
            }
            // A file a top-level file declares as a module (`mod common;`,
            // or every module of `tests/suite.rs`) is no target of its own:
            // each declarer must gate the declaration on the feature or
            // require the feature itself. A shared `mod.rs` no file declares
            // is built by nothing.
            let module = if path.file_name().is_some_and(|f| f == "mod.rs") {
                path.parent().and_then(Path::file_name)
            } else {
                path.file_stem()
            };
            let Some(module) = module.map(|m| m.to_string_lossy().to_string()) else {
                continue;
            };
            let top = root.join(&directory);
            let declarers: Vec<(String, bool)> = sources(&top)
                .into_iter()
                .filter(|target| target.parent() == Some(top.as_path()) && *target != path)
                .filter_map(|target| {
                    let gated = std::fs::read_to_string(&target)
                        .ok()
                        .and_then(|body| declaration_gated(&body, &module, GATED.0))?;
                    let stem = target.file_stem()?.to_string_lossy().to_string();
                    Some((stem, gated))
                })
                .collect();
            let targets: Vec<String> = if declarers.is_empty() {
                if path.file_name().is_some_and(|f| f == "mod.rs") {
                    continue;
                }
                vec![module]
            } else {
                declarers
                    .into_iter()
                    .filter(|(_, gated)| !gated)
                    .map(|(name, _)| name)
                    .collect()
            };
            for name in targets {
                // The manifest section for this target, and whether it
                // requires the feature. Read as text because the question is
                // whether two lines sit together, which is what a reader
                // checking the manifest by eye would look for.
                let header = format!("[[{kind}]]\nname = \"{name}\"");
                let requires = manifest_text.split_once(&header).is_some_and(|(_, after)| {
                    after
                        .split("\n[")
                        .next()
                        .is_some_and(|section| section.contains(GATED.0))
                });
                if requires {
                    continue;
                }
                let shown = path
                    .strip_prefix(root)
                    .unwrap_or(&path)
                    .display()
                    .to_string();
                outcome.failures.push(Finding {
                    file: shown,
                    line: 0,
                    text: format!(
                        "names `{}` but no `[[{kind}]] name = \"{name}\"` requires `{}`",
                        GATED.1, GATED.0
                    ),
                    rule: RULE,
                });
            }
        }
    }
}

/// Whether `body` declares `mod {module};`, and if so whether the
/// attributes directly above the declaration gate it on `feature`
/// (`#[cfg(feature = "…")]`, or a `cfg(all(…))` naming it, over as many
/// lines as rustfmt wraps it to).
fn declaration_gated(body: &str, module: &str, feature: &str) -> Option<bool> {
    let lines: Vec<&str> = body.lines().collect();
    let declared = format!("mod {module};");
    let at = lines.iter().position(|line| {
        let line = line.trim();
        line == declared
            || line
                .strip_suffix(&declared)
                .is_some_and(|vis| vis.starts_with("pub"))
    })?;
    let gate = format!("feature = \"{feature}\"");
    let mut attributes = lines[..at]
        .iter()
        .rev()
        .map(|line| line.trim())
        .take_while(|line| {
            !line.is_empty()
                && (line.starts_with("//") || !(line.ends_with(';') || line.ends_with('}')))
        });
    Some(attributes.any(|line| !line.starts_with("//") && line.contains(&gate)))
}

/// The name an item line declares (`pub enum Quantity {`), if it declares
/// a struct or an enum.
/// Whether the item `name` in `text` carries the schema derive among the
/// attributes and docs directly above it.
fn derives_schema(text: &str, name: &str) -> bool {
    let lines: Vec<&str> = text.lines().map(str::trim_start).collect();
    lines.iter().enumerate().any(|(index, line)| {
        item_name(line) == Some(name)
            && lines
                .iter()
                .take(index)
                .rev()
                .take_while(|above| above.starts_with("#[") || above.starts_with("//"))
                .any(|above| above.contains("derive(schemars::JsonSchema)"))
    })
}

fn item_name(line: &str) -> Option<&str> {
    let rest = line
        .trim_start_matches("pub(crate) ")
        .trim_start_matches("pub ");
    let rest = rest
        .strip_prefix("enum ")
        .or_else(|| rest.strip_prefix("struct "))?;
    rest.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .next()
        .filter(|name| !name.is_empty())
}

/// A crate README's Rust examples run: a README holding a Rust block (or
/// a bare fence, which rustdoc reads as Rust) is included in its crate as
/// doctests (`#[cfg(doctest)] #[doc = include_str!("../README.md")]`).
///
/// A README is the first page a reader meets, on the forge and on
/// crates.io, and its examples were the only Rust in the repository
/// nothing compiled: the façade's called `?` outside a function that
/// returns a `Result`, and the composers' named a chart it never built.
fn readme_examples_run(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "readme-example-runs";
    const INCLUDED: &str = "include_str!(\"../README.md\")";
    let Ok(entries) = std::fs::read_dir(root.join("crates")) else {
        return;
    };
    let mut crates: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
    crates.sort();
    for krate in crates {
        let Ok(readme) = std::fs::read_to_string(krate.join("README.md")) else {
            continue;
        };
        let mut open = false;
        let mut first = None;
        for (index, line) in readme.lines().enumerate() {
            let Some(info) = line.trim_start().strip_prefix("```") else {
                continue;
            };
            if !open {
                let language = info.split([' ', ',']).next().unwrap_or("");
                if first.is_none() && (language.is_empty() || language == "rust") {
                    first = Some(index + 1);
                }
            }
            open = !open;
        }
        let Some(line) = first else {
            continue;
        };
        let included = std::fs::read_to_string(krate.join("src/lib.rs"))
            .is_ok_and(|lib| lib.contains(INCLUDED));
        if !included {
            outcome.failures.push(Finding {
                file: krate
                    .join("README.md")
                    .strip_prefix(root)
                    .unwrap_or(&krate)
                    .display()
                    .to_string(),
                line,
                text: format!(
                    "holds a Rust example its crate never runs: add `#[cfg(doctest)] #[doc = {INCLUDED}]` to `src/lib.rs`"
                ),
                rule: RULE,
            });
        }
    }
}

/// Every type a document-carrying crate serialises can describe itself.
///
/// The document schema is generated from `schemars::JsonSchema`, and a
/// type that serialises without one either breaks the generator (when the
/// document reaches it) or waits to (when a field is added that does).
/// So the rule is not "the types the document reaches" but **every type
/// that derives `Serialize` in a crate with the `schema` feature**, which
/// a reader can check without knowing the document
/// (`docs/03-design/document-schema.md` §7).
///
/// Two forms, because a type serialises in two ways: a derive, which must
/// carry the `cfg_attr` derive beside it, and a hand-written
/// `impl Serialize for T`, which must have a schema for the same `T` in
/// the same crate — `impl schemars::JsonSchema for T`, the core crate's
/// `hand_schema!(T, …)`, or the derive on `T` itself, where serde's own
/// derive cannot write what the schema derives (a cancellation lays its
/// condition flat by hand, and schemars describes it flattened).
fn serialised_types_describe_themselves(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "serialised-type-describes-itself";
    const DERIVE: &str = "derive(schemars::JsonSchema)";
    let Ok(crates) = std::fs::read_dir(root.join("crates")) else {
        return;
    };
    let mut crates: Vec<PathBuf> = crates.flatten().map(|entry| entry.path()).collect();
    crates.sort();
    let hand_impl = regex::Regex::new(
        r"impl(?:<[^>]*>)?\s+(?:serde::)?Serialize\s+for\s+([A-Za-z_][A-Za-z0-9_]*)",
    )
    .unwrap_or_else(|error| panic!("the pattern compiles: {error}"));
    for krate in crates {
        let has_feature = std::fs::read_to_string(krate.join("Cargo.toml"))
            .is_ok_and(|manifest| manifest.lines().any(|line| line.starts_with("schema = ")));
        if !has_feature {
            continue;
        }
        let files: Vec<(PathBuf, String)> = sources(&krate.join("src"))
            .into_iter()
            .filter_map(|path| std::fs::read_to_string(&path).ok().map(|text| (path, text)))
            .collect();
        let described = |name: &str| {
            files.iter().any(|(_, text)| {
                text.contains(&format!("impl schemars::JsonSchema for {name} "))
                    || text.contains(&format!("schemars::JsonSchema for {name}<"))
                    || text.contains(&format!("hand_schema!({name},"))
                    || derives_schema(text, name)
            })
        };
        for (path, text) in &files {
            let shown = path
                .strip_prefix(root)
                .unwrap_or(path)
                .display()
                .to_string();
            // A test's own types reach no document.
            let lines = blank_tests(text);
            let production = lines.join("\n");
            let mut index = 0;
            while index < lines.len() {
                let line = lines[index].trim_start();
                if !line.starts_with("#[derive(") {
                    index += 1;
                    continue;
                }
                // The derive, which may run over several lines.
                let start = index;
                let mut derive = String::from(line);
                while !derive.contains(")]") && index + 1 < lines.len() {
                    index += 1;
                    derive.push_str(lines[index].trim());
                }
                index += 1;
                if !derive.contains("Serialize") {
                    continue;
                }
                // The attributes between the derive and the item.
                let mut carries = false;
                while index < lines.len() {
                    let next = lines[index].trim_start();
                    if !(next.starts_with("#[") || next.starts_with("//")) {
                        break;
                    }
                    carries |= next.contains(DERIVE);
                    index += 1;
                }
                // A derive that writes through another type
                // (`#[serde(into = "…")]`) is described by that type's
                // schema, which the crate hands this one: the third form,
                // held to the same "a schema for the same T" as the second.
                let item = lines.get(index).map_or("", |next| next.trim_start());
                let described_by_hand = item_name(item).is_some_and(described);
                if !carries && !described_by_hand {
                    outcome.failures.push(Finding {
                        file: shown.clone(),
                        line: start + 1,
                        text: format!(
                            "derives `Serialize` without `#[cfg_attr(feature = \"schema\", {DERIVE})]`"
                        ),
                        rule: RULE,
                    });
                }
                if carries {
                    written_through_states_its_schema(&lines, index, &shown, outcome);
                }
            }
            for found in hand_impl.captures_iter(&production) {
                let name = &found[1];
                let line = production[..found.get(0).map_or(0, |m| m.start())]
                    .matches('\n')
                    .count()
                    + 1;
                // A serialiser's own helper, which writes no document,
                // says so on the line above it.
                let above = lines.get(line.saturating_sub(2)).copied().unwrap_or("");
                if described(name) || excused(above, RULE) {
                    continue;
                }
                outcome.failures.push(Finding {
                    file: shown.clone(),
                    line,
                    text: format!(
                        "serialises `{name}` by hand with no `JsonSchema` for it in this crate"
                    ),
                    rule: RULE,
                });
            }
        }
    }
}

/// A field of a schema-deriving item that serde writes or reads through
/// a function (`with`, `serialize_with`, `deserialize_with`) states what
/// that function writes (`schemars(with = …)` or `schemars(schema_with =
/// …)`) within the attributes beside it: schemars sees only the field's
/// own type, so `charts` was described as an envelope where it is written
/// as the list alone, and every rule reference as a rule where it is
/// written as its key.
fn written_through_states_its_schema(
    lines: &[&str],
    item: usize,
    shown: &str,
    outcome: &mut Outcome,
) {
    let Some(head) = lines.get(item) else {
        return;
    };
    let indent = head.len() - head.trim_start().len();
    let close = format!("{}}}", " ".repeat(indent));
    let mut at = item + 1;
    while let Some(line) = lines.get(at) {
        if *line == close || line.trim_end() == format!("{close};") {
            break;
        }
        let trimmed = line.trim_start();
        let through = trimmed.starts_with("#[serde(")
            && ["with = \"", "serialize_with = \"", "deserialize_with = \""]
                .iter()
                .any(|form| trimmed.contains(form));
        if through {
            let stated = (at.saturating_sub(3)..at + 4)
                .filter_map(|near| lines.get(near))
                .any(|near| {
                    near.contains("schemars(with") || near.contains("schemars(schema_with")
                });
            if !stated {
                outcome.failures.push(Finding {
                    file: shown.to_owned(),
                    line: at + 1,
                    text: String::from(
                        "writes a field through a function with no `schemars(with = …)` saying what it writes",
                    ),
                    rule: "serialised-type-describes-itself",
                });
            }
        }
        at += 1;
    }
}

/// Every platform row of a workflow matrix runs on the runner the
/// platform table names, inside the container it names (a musl row's
/// Alpine) or none.
///
/// `xtask/src/platform.rs` says it is "the only place any of that is
/// written", and it was not: the workflows kept their own copy of which
/// runner builds which platform, and when GitHub retired the
/// `macos-13` image the table and two workflows had to be corrected in
/// three places. One of them was missed for an afternoon, and the
/// symptom was not a failure -- `bindings (darwin-x64)` sat in `queued`
/// for as long as anyone let it, so eleven dispatches of the verify
/// matrix never reached a conclusion at all.
///
/// The same shape as `knob-has-a-reader` and the parity runners' list:
/// a description that claims to be the only one, read by generators
/// that each keep a copy.
///
/// A matrix row that names no `platform` is not covered, and that is
/// deliberate rather than an oversight: `hash-matrix.yml` chooses
/// runners to compare two architectures and two operating systems, in
/// Rust's own arch vocabulary (`linux-x86_64`), and which runners those
/// are is that workflow's decision and not the shipping table's.
/// Each hand-written Java source's public parameters, as `Class.member(name)`
/// with the parameter's type and the line it is on, comments ignored.
fn java_public_parameters(text: &str) -> Vec<(String, String, usize)> {
    let code = regex::Regex::new(r"(?s)/\*.*?\*/|//[^\n]*")
        .expect("valid regex")
        .replace_all(text, |c: &regex::Captures<'_>| {
            // Comments become blanks of the same lines, so line numbers hold.
            c[0].chars()
                .map(|ch| if ch == '\n' { '\n' } else { ' ' })
                .collect::<String>()
        });
    let signature = regex::Regex::new(
        r"public\s+(?:static\s+)?(?:final\s+)?(?:<[^>]+>\s+)?(?:record\s+(\w+)|[\w.<>?,\[\] ]+?\s+(\w+))\s*\(([^)]*)\)",
    )
    .expect("valid regex");
    let mut found = Vec::new();
    for captures in signature.captures_iter(&code) {
        let name = captures
            .get(1)
            .or_else(|| captures.get(2))
            .map_or("", |m| m.as_str());
        let parameters = &captures[3];
        let line = code[..captures.get(0).map_or(0, |m| m.start())]
            .matches('\n')
            .count()
            + 1;
        let mut depth = 0_i32;
        let mut start = 0;
        let mut parts = Vec::new();
        for (at, ch) in parameters.char_indices() {
            match ch {
                '<' => depth += 1,
                '>' => depth -= 1,
                ',' if depth == 0 => {
                    parts.push(&parameters[start..at]);
                    start = at + 1;
                }
                _ => {}
            }
        }
        parts.push(&parameters[start..]);
        for part in parts {
            let part = part
                .split_whitespace()
                .filter(|word| !word.starts_with('@'))
                .collect::<Vec<_>>()
                .join(" ");
            if let Some((ty, parameter)) = part.rsplit_once(' ') {
                found.push((format!("{name}({parameter})"), ty.to_owned(), line));
            }
        }
    }
    found
}

/// No public Java parameter is a map or an `Object` but those
/// [`JAVA_UNTYPED`] lists, each with why.
fn java_requests_are_typed(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "java-request-is-typed";
    const DIR: &str = "bindings/java/src/com/teispace/teistro";
    let Ok(entries) = std::fs::read_dir(root.join(DIR)) else {
        return;
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "java"))
        .collect();
    files.sort();
    let mut seen = std::collections::BTreeSet::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let class = path
            .file_stem()
            .map_or(String::new(), |s| s.to_string_lossy().into_owned());
        let file = format!("{DIR}/{class}.java");
        for (member, ty, line) in java_public_parameters(&text) {
            let untyped = ty.starts_with("Map<")
                || ty == "Object"
                || ty == "Object..."
                || ty.starts_with("List<?");
            if !untyped {
                continue;
            }
            let at = format!("{class}.{member}");
            let reason = JAVA_UNTYPED
                .iter()
                .find(|(listed, _)| *listed == at)
                .map(|(_, why)| *why);
            seen.insert(at.clone());
            let finding = Finding {
                file: file.clone(),
                line,
                text: match reason {
                    Some(why) => format!("{at}: {ty}, {why}"),
                    None => format!(
                        "{at} takes {ty}; take the request type the SDK reads (`com.teispace.teistro.request`), \
                         or list it in JAVA_UNTYPED with why"
                    ),
                },
                rule: RULE,
            };
            if reason.is_some() {
                outcome.allowed.push(finding);
            } else {
                outcome.failures.push(finding);
            }
        }
    }
    for (listed, _) in JAVA_UNTYPED {
        if !seen.contains(listed) {
            outcome.failures.push(Finding {
                file: "xtask/src/lints.rs".to_owned(),
                line: 0,
                text: format!(
                    "JAVA_UNTYPED lists {listed}, which takes no map or Object any more; remove it"
                ),
                rule: RULE,
            });
        }
    }
}

fn platform_runners(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "runner-matches-the-platform-table";
    for path in workflows(root) {
        let shown = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .display()
            .to_string();
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        // A workflow that does not parse is `workflow-parses`'s to
        // report; this rule says nothing about it.
        let Ok(doc) = serde_saphyr::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        for entry in matrix_rows(&doc) {
            let (Some(platform), Some(os)) = (
                entry.get("platform").and_then(serde_json::Value::as_str),
                entry.get("os").and_then(serde_json::Value::as_str),
            ) else {
                continue;
            };
            let container = entry.get("container").and_then(serde_json::Value::as_str);
            // A mobile slice is a row of its own table (`xtask/src/mobile.rs`),
            // cross-built on a host runner and never in a container.
            let row = crate::platform::Platform::by_name(platform)
                .map(|row| (row.runner, row.container))
                .or_else(|| {
                    crate::mobile::MOBILE
                        .iter()
                        .find(|row| row.name == platform)
                        .map(|row| (row.runner, None))
                });
            let complaint = match row {
                Some((runner, wanted)) if runner == os && wanted == container => continue,
                Some((runner, _)) if runner != os => {
                    format!("`{platform}` runs on `{os}`; the platform table says `{runner}`")
                }
                Some((_, wanted)) => format!(
                    "`{platform}` runs in `{}`; the platform table says `{}`",
                    container.unwrap_or("no container"),
                    wanted.unwrap_or("no container")
                ),
                None => format!("`{platform}` is not a row of the platform table"),
            };
            let line = text
                .lines()
                .position(|line| line.contains(&format!("platform: {platform}")))
                .map_or(0, |at| at + 1);
            outcome.failures.push(Finding {
                file: shown.clone(),
                line,
                text: complaint,
                rule: RULE,
            });
        }
    }
}

/// The manifest whose `engines.node` is the oldest Node the packages
/// support, and so the one Node every package gate runs on.
const NODE_FLOOR: &str = "bindings/node/package.json";

/// Workflows whose Node is not the floor, each with why: none of them
/// tests a package, so no promise to a consumer rides on its version.
/// An entry that no longer differs from the floor is refused, so the
/// list cannot outlive its reason.
const NODE_OFF_FLOOR: [(&str, &str); 1] = [(
    "hash-matrix.yml",
    "runs the scenario binary under WASI to compare architectures; no package is installed",
)];

/// Directories never searched for a manifest: installed, built or
/// borrowed, and none of it the project's to declare.
const NOT_OURS: [&str; 4] = ["node_modules", "target", ".git", "fixtures"];

/// The package gates run on the oldest Node the packages support, and
/// every package states the same floor.
///
/// The floor was written in two manifests and six workflow steps, and
/// nothing held them together: `engines` said Node 20 and the adapter
/// said 20.11, and Node 20 went out of support with CI still testing
/// there. A floor nobody tests is a guess, and a test on a Node the
/// floor does not name proves nothing a consumer is promised.
fn node_is_tested_at_its_floor(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "node-is-tested-at-its-floor";
    let mut fail = |file: String, line: usize, text: String| {
        outcome.failures.push(Finding {
            file,
            line,
            text,
            rule: RULE,
        });
    };
    let engines_of = |path: &Path| -> Option<String> {
        let text = std::fs::read_to_string(path).ok()?;
        let manifest: serde_json::Value = serde_json::from_str(&text).ok()?;
        manifest["engines"]["node"].as_str().map(str::to_owned)
    };
    let Some(stated) = engines_of(&root.join(NODE_FLOOR)) else {
        fail(
            NODE_FLOOR.into(),
            1,
            "states no `engines.node`, so the packages have no floor".into(),
        );
        return;
    };
    let Some(floor) = node_floor(&stated) else {
        fail(
            NODE_FLOOR.into(),
            1,
            format!("`engines.node` is `{stated}`; state the floor as `>=N`, a major version"),
        );
        return;
    };
    for manifest in manifests(root) {
        let shown = manifest
            .strip_prefix(root)
            .unwrap_or(&manifest)
            .display()
            .to_string()
            .replace('\\', "/");
        match engines_of(&manifest) {
            Some(engines) if engines != stated => fail(
                shown,
                1,
                format!(
                    "`engines.node` is `{engines}`; every package states `{stated}` ({NODE_FLOOR})"
                ),
            ),
            _ => {}
        }
    }
    for path in workflows(root) {
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(doc) = serde_saphyr::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let excused = NODE_OFF_FLOOR.iter().any(|(file, _)| *file == name);
        let versions = node_versions(&doc);
        let shown = format!(".github/workflows/{name}");
        if excused {
            if versions.iter().all(|version| *version == floor) {
                fail(
                    shown,
                    1,
                    format!(
                        "is excused from Node {floor} but runs it; drop it from `NODE_OFF_FLOOR`"
                    ),
                );
            }
            continue;
        }
        for version in versions.iter().filter(|version| **version != floor) {
            let line = text
                .lines()
                .position(|line| line.contains("node-version") && line.contains(version.as_str()))
                .map_or(0, |at| at + 1);
            fail(
                shown.clone(),
                line,
                format!(
                    "sets up Node {version}; the package gates run on the floor, Node {floor} ({NODE_FLOOR})"
                ),
            );
        }
    }
}

/// The major version an `engines.node` of the form `>=N` names.
fn node_floor(engines: &str) -> Option<String> {
    let major = engines.strip_prefix(">=")?.trim();
    (!major.is_empty() && major.bytes().all(|byte| byte.is_ascii_digit())).then(|| major.to_owned())
}

/// The Node version each `actions/setup-node` step of a workflow asks
/// for, as written (`22`, `"22"` and `22.x` are three spellings; only the
/// first two are the floor).
fn node_versions(doc: &serde_json::Value) -> Vec<String> {
    let mut out = Vec::new();
    let Some(jobs) = doc.get("jobs").and_then(serde_json::Value::as_object) else {
        return out;
    };
    for (_, job) in jobs {
        let steps = job.get("steps").and_then(serde_json::Value::as_array);
        for step in steps.into_iter().flatten() {
            let sets_up_node = step
                .get("uses")
                .and_then(serde_json::Value::as_str)
                .is_some_and(|uses| uses.starts_with("actions/setup-node@"));
            if !sets_up_node {
                continue;
            }
            let version = step.get("with").and_then(|with| with.get("node-version"));
            out.push(match version {
                Some(serde_json::Value::String(text)) => text.clone(),
                Some(serde_json::Value::Number(number)) => number.to_string(),
                // No version is whatever the runner has, which is no floor.
                _ => String::from("(unset)"),
            });
        }
    }
    out
}

/// Every `package.json` in the repository that is the project's own.
fn manifests(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            if path.is_dir() {
                if !NOT_OURS.iter().any(|skip| name == *skip) {
                    stack.push(path);
                }
            } else if name == "package.json" {
                out.push(path);
            }
        }
    }
    out.sort();
    out
}

/// Every `strategy.matrix.include` entry of every job of a workflow.
fn matrix_rows(doc: &serde_json::Value) -> Vec<&serde_json::Value> {
    let mut out = Vec::new();
    let Some(jobs) = doc.get("jobs").and_then(serde_json::Value::as_object) else {
        return out;
    };
    for (_, job) in jobs {
        let include = job
            .get("strategy")
            .and_then(|strategy| strategy.get("matrix"))
            .and_then(|matrix| matrix.get("include"))
            .and_then(serde_json::Value::as_array);
        if let Some(entries) = include {
            out.extend(entries.iter());
        }
    }
    out
}

/// The condition language's kinds are listed once, and the list is complete.
///
/// `Condition::kind` names each predicate and `language::KINDS` lists them
/// for whoever walks the language — the prose pass reports one rendering for
/// each kind, and a kind missing from the list would simply not be reported.
/// A private copy of a list is how a generator's description goes stale, so
/// this holds the two against each other both ways.
fn predicates_are_listed(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "every-predicate-is-listed";
    const FILE: &str = "crates/rules/src/language.rs";
    let Ok(text) = std::fs::read_to_string(root.join(FILE)) else {
        outcome.failures.push(Finding {
            file: String::from(FILE),
            line: 1,
            text: String::from("cannot be read"),
            rule: RULE,
        });
        return;
    };
    let quoted = regex::Regex::new(r#""([a-z-]+)""#)
        .unwrap_or_else(|error| panic!("the pattern compiles: {error}"));
    let between = |start: &str, end: &str| -> Vec<String> {
        text.split_once(start)
            .and_then(|(_, rest)| rest.split_once(end))
            .map(|(block, _)| {
                quoted
                    .captures_iter(block)
                    .filter_map(|found| found.get(1).map(|name| String::from(name.as_str())))
                    .collect()
            })
            .unwrap_or_default()
    };
    let listed = between("pub const KINDS: [&str; ", "];");
    let named = between("pub const fn kind(&self)", "\n    }");
    let line = text
        .lines()
        .position(|line| line.contains("pub const KINDS"))
        .map_or(1, |at| at + 1);
    for (left, right, what) in [
        (&listed, &named, "listed but no predicate answers it"),
        (&named, &listed, "answered by a predicate but not listed"),
    ] {
        for kind in left {
            if !right.contains(kind) {
                outcome.failures.push(Finding {
                    file: String::from(FILE),
                    line,
                    text: format!("`{kind}` is {what}"),
                    rule: RULE,
                });
            }
        }
    }
    outcome.allowed.push(Finding {
        file: String::from(FILE),
        line,
        text: format!("{} predicates listed", listed.len()),
        rule: RULE,
    });
}

/// The sources whose serde enums spell their members in a convention of
/// their own, each with why. A path is a file or a crate's `src`; it
/// excuses what is under it and must still excuse something, so an entry
/// outlives nothing it was written for.
const SPELT_OTHERWISE: [(&str, &str); 6] = [
    (
        "crates/ephemeris-kit/src/corpus.rs",
        "the conformance corpus's report format, whose outcomes the corpus \
         spells (`schema/report.schema.json`)",
    ),
    (
        "crates/rules/src",
        "the rule format, a language of its own that pack authors write, \
         spelt in kebab case throughout (`03-design/rules-engine.md`)",
    ),
    (
        "crates/idl/src",
        "the API description's own format, which the generators read and \
         no consumer writes",
    ),
    (
        "crates/intl/src",
        "a pack's own format: CLDR's `ltr` and `rtl`, and the validator's \
         report on a pack",
    ),
    (
        "crates/panchanga/src/festival/dated.rs",
        "a dated rule's form, written as the field that holds it \
         (`civilDate`, `civilWeekday`, `sunEnters`, `nakshatraInMonth`, `tithiInMonth`, `easter`) as a following rule's `after` is: \
         the enum is externally tagged, so its tags are field names",
    ),
    (
        "crates/port-ephemeris/src/native.rs",
        "an engine manifest's own words, which the engine writes and the \
         SDK reads as given",
    ),
];

/// Every word a consumer writes or reads back is spelt as a key.
///
/// A closed enum's member crosses as its key, `SCREAMING_SNAKE_CASE`, in
/// every binding, stored document and request (`03-design/
/// ffi-abi-and-api-description.md` §3.7). 2f found the Tajika crate
/// lowercase and 2i four request records beside it — a rashi dasha's
/// `start`, a layout's `direction`, a theme's `body_form`, a rule
/// request's `shipped` — each found by a reader and none by a gate, since
/// serde reads its own spelling back and every round trip agrees. So the
/// rule is read off the source: an enum with a `rename_all` other than
/// `SCREAMING_SNAKE_CASE` is refused unless [`SPELT_OTHERWISE`] names
/// where it stands and why.
fn words_are_spelt_as_keys(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "a-word-is-spelt-as-a-key";
    const KEYS: &str = "SCREAMING_SNAKE_CASE";
    let convention = regex::Regex::new(r#"\brename_all\s*=\s*"([^"]+)""#)
        .unwrap_or_else(|error| panic!("the pattern compiles: {error}"));
    let mut used = vec![false; SPELT_OTHERWISE.len()];
    let Ok(crates) = std::fs::read_dir(root.join("crates")) else {
        return;
    };
    let mut crates: Vec<PathBuf> = crates.flatten().map(|entry| entry.path()).collect();
    crates.sort();
    for krate in crates {
        for path in sources(&krate.join("src")) {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let shown = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string();
            let lines = outside_tests(&text);
            for (at, (number, line)) in lines.iter().enumerate() {
                let Some(found) = convention.captures(line) else {
                    continue;
                };
                let spelt = &found[1];
                // The item the attribute stands on: the first declaration
                // after it, past the rest of a multi-line attribute.
                let item = lines[at + 1..]
                    .iter()
                    .map(|(_, next)| {
                        next.trim_start()
                            .trim_start_matches("pub(crate) ")
                            .trim_start_matches("pub(super) ")
                            .trim_start_matches("pub ")
                    })
                    .find(|next| next.starts_with("enum ") || next.starts_with("struct "));
                let Some(name) = item.and_then(|item| item.strip_prefix("enum ")) else {
                    continue;
                };
                if spelt == KEYS {
                    continue;
                }
                let name = name
                    .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap_or(name);
                let finding = Finding {
                    file: shown.clone(),
                    line: *number,
                    text: format!("`{name}` spells its members `{spelt}`, not as keys"),
                    rule: RULE,
                };
                match SPELT_OTHERWISE
                    .iter()
                    .position(|(under, _)| shown.starts_with(under))
                {
                    Some(entry) => {
                        used[entry] = true;
                        outcome.allowed.push(finding);
                    }
                    None => outcome.failures.push(finding),
                }
            }
        }
    }
    for ((under, why), used) in SPELT_OTHERWISE.iter().zip(used) {
        if !used {
            outcome.failures.push(Finding {
                file: String::from("xtask/src/lints.rs"),
                line: line_of(
                    &std::fs::read_to_string(root.join("xtask/src/lints.rs")).unwrap_or_default(),
                    under,
                ),
                text: format!("`{under}` is excused ({why}) and spells nothing otherwise"),
                rule: RULE,
            });
        }
    }
}

/// The files an agent-server tool reads its request through: a tool's
/// own record (`teistro::records`), the records a chart request or a
/// range of days carries, and the server's own arguments.
const READ_THROUGH: [&str; 6] = [
    "crates/sdk/src/records.rs",
    "crates/sdk/src/compose.rs",
    "crates/sdk/src/found_request.rs",
    "crates/sdk/src/days_request.rs",
    "crates/mcp/src/lib.rs",
    "crates/mcp/src/tools.rs",
];

/// The JSON readers no tool reads, each with why: what the third gate
/// allows, so that a reader nobody reaches is a decision written down
/// and not an omission.
const NOT_A_TOOL: [(&str, &str); 6] = [
    (
        "ConsumerProfile",
        "one consumer profile document, which `settings.checkProfile` reads whole by `ConsumerProfiles::check` and the server's `--profiles` files load; an agent never sends one alone (`settings-and-profiles.md` §3.2)",
    ),
    (
        "Dataset",
        "a research dataset, read once to make a study's `research.study` request (`receipts-and-datasets.md` §2); an agent sends that request to the `research.study` tool",
    ),
    (
        "NamingLoadRequest",
        "loads a book into a context for later calls, and the agent server's contexts are a cache, not state (`mcp-server.md` D5); `naming.suggest` carries a book whole",
    ),
    (
        "Settings",
        "a resolved settings record; a call names its settings as a patch over a profile (`mcp-server.md` D5)",
    ),
    (
        "Snapshot",
        "the baseline engine's stored settings, which a migrating application translates once into a profile and a patch; an agent names its settings as a patch over a profile (`mcp-server.md` D5) and has no stored snapshot to read",
    ),
    (
        "Tolerances",
        "the ephemeris kit's corpus tolerances, a development tool's file and no request",
    ),
];

/// The JSON readers a tool reaches inside another record rather than by
/// their own call, each with the record that carries it; the carrier must
/// itself be reached.
const CARRIED: [(&str, &str); 5] = [
    ("GunaBands", "BandRequest"),
    ("PerfectionRules", "PerfectionRequest"),
    ("PublishedSet", "FestivalRequest"),
    ("SankalpaFor", "SankalpaWordsRequest"),
    ("SynastryRequest", "PartnerSynastry"),
];

/// Every JSON record reader in the SDK's crates — an `impl T` holding
/// `pub fn from_json` — is reached by an agent-server tool, called from
/// one of [`READ_THROUGH`], carried inside a record that is
/// ([`CARRIED`]), or is listed in [`NOT_A_TOOL`] with why; and a listed
/// type is neither reached by its own call nor gone (`03-design/mcp-server.md`
/// §5, the third gate). So a request record added to the SDK cannot
/// silently be one the agent server does not take.
fn every_reader_reaches_a_tool(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "every-reader-reaches-a-tool";
    let through: Vec<String> = READ_THROUGH
        .iter()
        .filter_map(|file| std::fs::read_to_string(root.join(file)).ok())
        .collect();
    // The reader itself, called or passed as a function, and never a
    // longer name it begins (`from_json_in`), which would pass for it.
    let reached = |name: &str| {
        let call = format!("{name}::from_json");
        // A whole name on both sides: `ChartDisagreementRequest::from_json`
        // is not a read of `DisagreementRequest`.
        let part = |c: char| c.is_ascii_alphanumeric() || c == '_';
        through.iter().any(|text| {
            text.match_indices(&call).any(|(at, _)| {
                !text
                    .get(at + call.len()..)
                    .is_some_and(|rest| rest.starts_with(part))
                    && !text.get(..at).is_some_and(|before| before.ends_with(part))
            })
        })
    };
    let Ok(crates) = std::fs::read_dir(root.join("crates")) else {
        return;
    };
    let mut crates: Vec<PathBuf> = crates.flatten().map(|entry| entry.path()).collect();
    crates.sort();
    let mut readers: Vec<String> = Vec::new();
    for krate in crates {
        // The boundary and the server read through the façade's readers
        // and declare none of their own.
        if krate.ends_with("ffi") || krate.ends_with("mcp") {
            continue;
        }
        for path in sources(&krate.join("src")) {
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let shown = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string();
            let mut owner: Option<&str> = None;
            for (index, line) in text.lines().enumerate() {
                if let Some(rest) = line.strip_prefix("impl ") {
                    owner = rest.split([' ', '<', '{']).next();
                }
                if !line.trim_start().starts_with("pub fn from_json(") {
                    continue;
                }
                let Some(name) = owner else {
                    continue;
                };
                readers.push(name.to_owned());
                let carried = CARRIED
                    .iter()
                    .find(|(listed, _)| *listed == name)
                    .map(|(_, carrier)| *carrier);
                let listed =
                    carried.is_some() || NOT_A_TOOL.iter().any(|(listed, _)| *listed == name);
                if let Some(carrier) = carried.filter(|carrier| !reached(carrier)) {
                    outcome.failures.push(Finding {
                        file: shown.clone(),
                        line: index + 1,
                        text: format!("`{name}` is carried by `{carrier}`, which no tool reads"),
                        rule: RULE,
                    });
                }
                if !listed && !reached(name) {
                    outcome.failures.push(Finding {
                        file: shown.clone(),
                        line: index + 1,
                        text: format!(
                            "`{name}::from_json` is a record no agent-server tool reads; reach it from a tool or list it in `NOT_A_TOOL` with why"
                        ),
                        rule: RULE,
                    });
                }
                if listed && reached(name) {
                    outcome.failures.push(Finding {
                        file: shown.clone(),
                        line: index + 1,
                        text: format!(
                            "`{name}` is listed as reached no other way and a tool reads it"
                        ),
                        rule: RULE,
                    });
                }
            }
        }
    }
    for listed in CARRIED.iter().chain(&NOT_A_TOOL).map(|(listed, _)| *listed) {
        if !readers.iter().any(|name| name == listed) {
            outcome.failures.push(Finding {
                file: String::from("xtask/src/lints.rs"),
                line: 1,
                text: format!("`{listed}` is listed and has no `from_json` any more"),
                rule: RULE,
            });
        }
    }
}

/// The hand-written Java layer's public parameters that are a `Map`, a
/// `List<?>` or an `Object`, each with why it is not a request type.
///
/// Everything else a public method or record takes is typed:
/// `typecheck/Wrong.java` proves a map passed where a request type is
/// taken does not compile, and this list keeps a new area method from
/// taking a map in the first place. An entry that no longer matches is
/// refused too, so the list cannot outlive the parameter it excuses.
const JAVA_UNTYPED: [(&str, &str); 31] = [
    ("ChartArea.layout(layout)", MEMBER_OR_KEY),
    ("ChartOptions.ChartOptions(readings)", WRITTEN),
    ("ChartOptions.Drawing(layout)", MEMBER_OR_KEY),
    ("ChartOptions.dashas(systems)", MEMBER_OR_KEY),
    ("ChartOptions.drawing(layout)", MEMBER_OR_KEY),
    ("ChartOptions.reading(request)", OPEN),
    (
        "Context.recordedSettings(snapshot)",
        "the baseline engine's own stored fields, which no SDK request type describes (`compat-shim.md` §4.1)",
    ),
    (
        "Context.withSettings(patch)",
        "a settings patch, an open set of knobs as `ContextOptions.settingsJson` reads it, refused down to the knob \
         by the SDK (`settings-and-profiles.md` §5, \"Per call\")",
    ),
    ("Dasha.Dasha(system)", MEMBER_OR_KEY),
    (
        "DaySentences.Sentence(params)",
        "an answer's slots, handed back to `intl.render` as they came",
    ),
    ("Drawing.Drawing(layout)", MEMBER_OR_KEY),
    ("Engine.call(arguments)", OPEN),
    (
        "FinderAnswer.FinderAnswer(value)",
        "a finder's record as the wire spells it, read from JSON the SDK wrote (`observance-finder.md`)",
    ),
    ("IntlArea.render(params)", OPEN),
    (
        "ReadingPlan.Item(params)",
        "an answer's slots, handed back to `intl.render` as they came",
    ),
    (
        "MuhurtaReasons.Line(params)",
        "an answer's slots, handed back to `intl.render` as they came",
    ),
    (
        "MuhurtaReasons.Reason(params)",
        "an answer's slots, handed back to `intl.render` as they came",
    ),
    ("IshtaDevata.IshtaDevata(rules)", ANSWERED),
    (
        "Issued.Issued(answer)",
        "any record's answer, as `verify.issue` answered it and its receipt digested it (`receipts-and-datasets.md` §1)",
    ),
    (
        "Json.write(value)",
        "the writer itself, which takes any value a request holds",
    ),
    ("MoonWeakness.MoonWeakness(rules)", ANSWERED),
    ("Plugin.Plugin(config)", OPEN),
    ("Prashna.Prashna(rules)", ANSWERED),
    (
        "Published.Added(names)",
        "an answer's added day, its names by locale as the published set wrote them",
    ),
    ("RashifalRequest.RashifalRequest(events)", MEMBER_OR_KEY),
    ("RashifalRequest.withEvents(grahas)", MEMBER_OR_KEY),
    ("Remedies.Remedies(rules)", ANSWERED),
    (
        "SankalpaWords.SankalpaWords(params)",
        "an answer's slots, handed back to `intl.render` as they came",
    ),
    ("SettingsDiff.Knob(otherValue)", KNOB_VALUE),
    ("SettingsDiff.Knob(value)", KNOB_VALUE),
    ("SettingsExplained.Knob(value)", KNOB_VALUE),
];

/// A settings knob's value in an explanation or a comparison: any of the
/// 115 knobs' types, as the canonical settings document writes it
/// (`settings-and-profiles.md` §3.5).
const KNOB_VALUE: &str =
    "any knob's value, as the canonical settings document writes it and the SDK answered it";

/// A catalogue member or a key registered at run time, as the caller has it.
const MEMBER_OR_KEY: &str =
    "a catalogue member or a key registered at run time, as the caller has it";
/// An open door: the engine's own call, a plugin's own configuration, an
/// MF2 message's arguments, a reading by its field's name.
const OPEN: &str = "an open door by design, whose shape is the callee's (SDK openness mandate)";
/// What an answer echoes back, read from JSON the SDK wrote.
const ANSWERED: &str = "an answer's echo of the rules it was read under, as the SDK wrote them";
/// The readings already written.
const WRITTEN: &str = "the readings as written, one JSON text a field";

/// Every rule [`check`] reports, in the order it reports them.
/// What names the Teimeris adapter's code: its paths and package names in
/// every ecosystem, its environment variable, its Java module and its Rust
/// and JavaScript API. Spelt in pieces so this file does not match itself.
/// The engine's name alone is not here: prose may name Teimeris as one
/// engine an adapter plugs in, and the reference engine of a recorded table.
const PRIVATE_ENGINE: [&str; 7] = [
    concat!("ephemeris", "-teimeris"),
    concat!("ephemeris", "_teimeris"),
    concat!("TEISTRO_", "TEIMERIS_"),
    concat!("com.teispace.teistro", ".teimeris"),
    concat!("teimeris", "::"),
    concat!("Teimeris", "Engine"),
    concat!("teimeris", "Web"),
];

/// The tracked files that may name it: history, which says what was true
/// then. Everything else is held. A prefix ending in `/` is a directory.
const PRIVATE_ENGINE_HISTORY: [&str; 8] = [
    "CHANGELOG.md",
    "docs/STATUS.md",
    // Decision records, dated research, the dated plan and the consumer's
    // correspondence: each a record of its date.
    "docs/08-decisions/",
    "docs/01-research/",
    "docs/07-roadmap/",
    "docs/consumers/",
    // The record of the move itself, and the spikes that preceded the SDK.
    "docs/06-cicd/adapter-gate.md",
    "spikes/",
];

/// The lines of `text` that name the private engine's code, with the
/// needle each names.
fn names_private_engine(text: &str) -> Vec<(usize, &'static str)> {
    text.lines()
        .enumerate()
        .filter_map(|(at, line)| {
            PRIVATE_ENGINE
                .iter()
                .find(|needle| line.contains(*needle))
                .map(|needle| (at + 1, *needle))
        })
        .collect()
}

/// No Teimeris path or API in the public tree.
///
/// Teimeris may ship only in Teispace's own products, so its adapters
/// live in the engine's private repository and the SDK is engine-agnostic
/// (`docs/06-cicd/adapter-gate.md`). When they moved out, the in-tree
/// adapter was named in 70 of its own files and in 27 xtask modules,
/// pages, guides and examples besides; a ban held by memory alone lets a
/// copied example or a recorder's path bring it back one line at a time.
/// Every tracked text file is read, code and documentation alike, but
/// the history listed in [`PRIVATE_ENGINE_HISTORY`].
fn no_private_engine(root: &Path, outcome: &mut Outcome) {
    const RULE: &str = "no-private-engine";
    for path in crate::tracked_text_files(root) {
        let file = crate::rel(root, &path);
        if PRIVATE_ENGINE_HISTORY.iter().any(|history| {
            file == *history || (history.ends_with('/') && file.starts_with(history))
        }) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (line, needle) in names_private_engine(&text) {
            outcome.failures.push(Finding {
                file: file.clone(),
                line,
                text: format!(
                    "names the private Teimeris adapter (`{needle}`); the SDK is engine-agnostic \
                     and its adapters live in the engine's repository"
                ),
                rule: RULE,
            });
        }
    }
}

const RULES: [&str; 33] = [
    "deterministic-iteration",
    "ambient-input",
    "unsafe-inventory",
    "exact-classification",
    "knob-has-a-reader",
    "boundary-is-described",
    "workflow-parses",
    "gate-has-a-runner",
    "entry-point-is-reachable",
    "python-runs-in-utf8-mode",
    "java-runs-in-utf8",
    "java-host-names-every-platform",
    "java-request-is-typed",
    "runner-matches-the-platform-table",
    "node-is-tested-at-its-floor",
    "target-declares-the-feature-it-needs",
    "a-tier-turns-on-its-base",
    "families-are-forwarded",
    "serialised-type-describes-itself",
    "every-reader-reaches-a-tool",
    "a-word-is-spelt-as-a-key",
    "every-predicate-is-listed",
    "composer-reaches-every-binding",
    "activity-reaches-every-binding",
    "layer-does-not-shadow-a-kind",
    "layer-does-not-twin-a-request",
    "crate-is-listed",
    "open-question-is-named",
    "generated-page-is-gated",
    "readme-example-runs",
    "no-private-engine",
    "documents-are-the-consumer-s",
    "a-stamp-is-stamped",
];

pub(crate) fn check(root: &Path) -> i32 {
    let mut outcome = Outcome::default();
    scan(
        root,
        &COMPUTATION,
        "deterministic-iteration",
        &["HashMap", "HashSet", "hash_map", "hash_set"],
        &mut outcome,
    );
    scan(
        root,
        &COMPUTATION,
        "ambient-input",
        &[
            "SystemTime::now",
            "Instant::now",
            "std::env::",
            "env::var",
            "env::args",
            "std::process::id",
            // A study's p-value is part of its answer, so its randomness
            // is the seeded generator `teistro-research` writes, never the
            // process's (`03-design/research.md` §2.2).
            "thread_rng",
            "OsRng",
            "getrandom",
            "rand::random",
            "RandomState",
        ],
        &mut outcome,
    );
    // Every crate, not the computation list: the geometry, the renderer
    // and the strengths call them too, and none of those is on it.
    scan(
        root,
        &every_crate(root),
        "uses-one-libm",
        &platform_maths()
            .iter()
            .map(String::as_str)
            .collect::<Vec<_>>(),
        &mut outcome,
    );
    unsafe_inventory(root, &mut outcome);
    exact_classification(root, &mut outcome);
    knob_readers(root, &mut outcome);
    boundary_sources(root, &mut outcome);
    workflows_parse(root, &mut outcome);
    tiers_turn_on_their_base(root, &mut outcome);
    families_are_forwarded(root, &mut outcome);
    providers_leave_switches(root, &mut outcome);
    documents_are_the_consumers(root, &mut outcome);
    stamps_are_stamped(root, &mut outcome);
    entry_points_reachable(root, &mut outcome);
    gate_runners(root, &mut outcome);
    python_in_utf8(root, &mut outcome);
    java_in_utf8(root, &mut outcome);
    java_host_names_every_platform(root, &mut outcome);
    java_requests_are_typed(root, &mut outcome);
    platform_runners(root, &mut outcome);
    node_is_tested_at_its_floor(root, &mut outcome);
    targets_declare_their_features(root, &mut outcome);
    serialised_types_describe_themselves(root, &mut outcome);
    every_reader_reaches_a_tool(root, &mut outcome);
    words_are_spelt_as_keys(root, &mut outcome);
    predicates_are_listed(root, &mut outcome);
    composers_reach_every_binding(root, &mut outcome);
    activities_reach_every_binding(root, &mut outcome);
    layers_do_not_shadow_a_kind(root, &mut outcome);
    layers_do_not_twin_a_request(root, &mut outcome);
    dart_facades_are_declared(root, &mut outcome);
    layers_do_not_rekey_a_request(root, &mut outcome);
    crates_are_listed(root, &mut outcome);
    open_questions_are_named(root, &mut outcome);
    generated_pages_are_gated(root, &mut outcome);
    readme_examples_run(root, &mut outcome);
    no_private_engine(root, &mut outcome);

    let mut report = String::new();
    for rule in RULES {
        let failures = outcome.failures.iter().filter(|f| f.rule == rule).count();
        let allowed: Vec<&Finding> = outcome.allowed.iter().filter(|f| f.rule == rule).collect();
        if failures == 0 {
            println!("ok    {rule}: {} allowed", allowed.len());
        } else {
            println!("FAIL  {rule}: {failures} unallowed");
        }
        for finding in allowed {
            let _ = writeln!(
                report,
                "      {}:{} {}",
                finding.file, finding.line, finding.text
            );
        }
    }
    print!("{report}");
    for finding in &outcome.failures {
        println!(
            "FAIL  {}:{} {} ({})",
            finding.file, finding.line, finding.text, finding.rule
        );
    }
    i32::from(!outcome.failures.is_empty())
}

#[cfg(test)]
mod tests {
    use super::{
        NEXT, Outcome, REGISTER, RESUME, SHAPES, declaration_of, dispatches, gate_declared_by,
        gate_run_by, names_private_engine, names_question, open_questions_are_named, section_of,
        shapes, switches_taken,
    };

    #[test]
    fn a_provider_line_taking_defaults_full_or_a_switch_is_refused() {
        let refused: Vec<String> = ["full", "texts", "festival-about"]
            .into_iter()
            .map(String::from)
            .collect();
        let taken = |line: &str| {
            let table: toml::Table = format!("teistro = {line}").parse().unwrap_or_default();
            table
                .get("teistro")
                .map(|value| switches_taken(value, &refused).len())
        };
        assert_eq!(taken("\"1\""), Some(1));
        assert_eq!(taken("{ path = \"x\" }"), Some(1));
        assert_eq!(
            taken("{ path = \"x\", default-features = false, features = [\"full\"] }"),
            Some(1)
        );
        assert_eq!(
            taken(
                "{ default-features = false, features = [\"chart\", \"texts\", \"festival-about\"] }"
            ),
            Some(2)
        );
        assert_eq!(
            taken("{ path = \"x\", default-features = false, features = [\"chart\"] }"),
            Some(0)
        );
        assert_eq!(taken("{ path = \"x\", default-features = false }"), Some(0));
    }

    #[test]
    fn a_module_is_gated_by_the_attributes_above_its_declaration() {
        let suite = "//! The suite.\n\n// Shared.\n#[cfg(feature = \"builtin-ephemeris\")]\nmod common;\n\nmod plain;\n#[cfg(all(\n    feature = \"builtin-ephemeris\",\n    feature = \"kp\"\n))]\nmod wrapped;\n#[cfg(feature = \"kp\")]\npub mod other;\n";
        let gated = |module| super::declaration_gated(suite, module, "builtin-ephemeris");
        assert_eq!(gated("common"), Some(true));
        assert_eq!(gated("plain"), Some(false));
        assert_eq!(gated("wrapped"), Some(true));
        assert_eq!(gated("other"), Some(false));
        assert_eq!(gated("absent"), None);
    }

    #[test]
    fn a_private_adapter_path_or_api_is_found_and_the_engine_name_is_not() {
        let text = concat!(
            "Teimeris is one engine an adapter plugs in.\n",
            "cd adapters/ephemeris",
            "-teimeris/rust\n",
            "use teimeris",
            "::sys;\n",
            "the drik-teimeris setup, recorded\n",
        );
        let found: Vec<usize> = names_private_engine(text)
            .iter()
            .map(|(line, _)| *line)
            .collect();
        assert_eq!(found, [2, 3]);
    }

    #[test]
    fn a_gate_is_dispatched_by_its_own_arm_or_last_in_a_shared_one() {
        let main = "        Some(\"check-docs\") => docs::check(),\n        \
                    Some(command @ (\"costs\" | \"check-costs\")) => costs::command(command),\n";
        assert!(dispatches(main, "check-docs"));
        assert!(dispatches(main, "check-costs"));
        assert!(!dispatches(main, "check-sizes"));
        assert!(!dispatches(main, "costs"));
    }

    #[test]
    #[allow(clippy::unwrap_used, reason = "a test fails by panicking")]
    fn each_bindings_shape_is_read_with_its_members_and_a_comment_holds_none() {
        let samples = [
            "/// How it holds, as 'NOT_A_KEY' says.\nenum PakshiClock implements _Keyed {\n  /// A 'DOC'.\n  stretched('STRETCHED'),\n  nazhigai('NAZHIGAI');\n\n  const PakshiClock(this.key);\n}\n",
            "/** A clock. */\nexport type PakshiClock =\n  | 'STRETCHED'\n  | 'NAZHIGAI';\n",
            "PakshiClock = Literal[\n    \"STRETCHED\",\n    \"NAZHIGAI\",\n]\n\"\"\"A clock.\"\"\"\n",
            "/** A place. */\nexport interface GeoPlace {\n  /** Its height: altitude: in metres. */\n  readonly longitude: number;\n  readonly latitude: number;\n  readonly where?: {\n    readonly nested: number;\n  };\n}\n",
            "class GeoPlace(TypedDict, total=False):\n    \"\"\"A place.\"\"\"\n\n    longitude: Required[float]\n    \"\"\"East.\"\"\"\n\n    latitude: Required[float]\n    where: Mapping[str, float]\n\n\nclass Next(TypedDict):\n    only: int\n",
        ];
        let expected = [
            vec!["STRETCHED", "NAZHIGAI"],
            vec!["STRETCHED", "NAZHIGAI"],
            vec!["STRETCHED", "NAZHIGAI"],
            // As a set, and a nested record's field is not the record's.
            vec!["latitude", "longitude", "where"],
            vec!["latitude", "longitude", "where"],
        ];
        for ((shape, sample), (members, line)) in SHAPES
            .iter()
            .zip(samples)
            .zip(expected.into_iter().zip([2, 2, 1, 2, 1]))
        {
            let pattern = regex::Regex::new(shape.pattern).unwrap();
            let member = regex::Regex::new(shape.member).unwrap();
            let name = if shape.ordered {
                "PakshiClock"
            } else {
                "GeoPlace"
            };
            assert_eq!(
                shapes(sample, &pattern, &member, shape.ordered, shape.least),
                vec![(name, line, members)],
                "{}",
                shape.layer
            );
        }
        // An enum whose members carry no key is not a key set.
        let dart = regex::Regex::new(SHAPES[0].pattern).unwrap();
        let key = regex::Regex::new(SHAPES[0].member).unwrap();
        assert_eq!(
            shapes("enum Divisor {\n  one,\n  two;\n}\n", &dart, &key, true, 1),
            vec![]
        );
    }

    /// The shape of a `group!` body, which is what the rule reads.
    const SOURCE: &str = "group!(
    Vargas, VargasPatch {
        /// The convention for an unattested chart.
        unattested_dn: UnattestedDn,
        /// The bala scheme.
        /// lint: knob-has-a-reader — `strength`, Phase 5.
        bala_scheme: BalaScheme,
        /// The eras.
        /// lint: knob-has-a-reader — the first line,
        /// and the second, which reads on.
        eras: BTreeSet<Era>,
    }
);
";

    #[test]
    fn a_knob_without_a_marker_has_no_reason() {
        let (line, reason) = declaration_of(SOURCE, "unattested_dn");
        assert_eq!(line, 4, "the line the knob is declared on");
        assert_eq!(reason, None);
    }

    #[test]
    fn a_marker_gives_its_reason_and_belongs_to_the_knob_below_it() {
        let (line, reason) = declaration_of(SOURCE, "bala_scheme");
        assert_eq!(line, 7);
        assert_eq!(reason.as_deref(), Some("`strength`, Phase 5."));
        // And it does not leak upwards to the knob before it.
        assert_eq!(declaration_of(SOURCE, "unattested_dn").1, None);
    }

    #[test]
    fn a_reason_may_run_over_several_lines_and_reads_as_one() {
        let (_, reason) = declaration_of(SOURCE, "eras");
        assert_eq!(
            reason.as_deref(),
            Some("the first line, and the second, which reads on.")
        );
    }

    #[test]
    fn a_knob_that_is_not_there_is_not_found() {
        assert_eq!(declaration_of(SOURCE, "no_such_knob"), (0, None));
    }

    #[test]
    fn a_run_line_names_the_gate_it_runs() {
        assert_eq!(
            gate_run_by("        run: cargo xtask check-batching"),
            Some("check-batching")
        );
        // With its arguments, and quoted, as the DCO and tag gates are run.
        assert_eq!(
            gate_run_by(r#"        run: cargo xtask check-tag "${GITHUB_REF_NAME}""#),
            Some("check-tag")
        );
        // After another command on the same line.
        assert_eq!(
            gate_run_by("        run: cargo build -p xtask && cargo xtask check-docs"),
            Some("check-docs")
        );
        // With the toolchain pinned, as the coverage job runs its gates.
        assert_eq!(
            gate_run_by("        run: cargo +nightly-2026-10-21 xtask check-doc-examples"),
            Some("check-doc-examples")
        );
    }

    #[test]
    fn a_gate_is_matched_as_a_whole_word() {
        // `check-doc` is a prefix of `check-docs`: a substring test would
        // call it wired, which is the whole failure the rule exists for.
        assert_eq!(
            gate_run_by("        run: cargo xtask check-docs"),
            Some("check-docs")
        );
        assert_ne!(
            gate_run_by("        run: cargo xtask check-docs"),
            Some("check-doc")
        );
    }

    #[test]
    fn a_line_that_runs_no_gate_names_none() {
        assert_eq!(gate_run_by("        run: cargo xtask gen ffi"), None);
        assert_eq!(gate_run_by("        run: cargo test --workspace"), None);
        assert_eq!(
            gate_run_by("        run: cargo +nightly test -p teistro"),
            None
        );
    }

    #[test]
    fn an_arm_names_the_gate_it_declares() {
        assert_eq!(
            gate_declared_by(
                "        Some(\"check-surface\") => surface::check_generated(&repo_root()),"
            ),
            Some("check-surface")
        );
    }

    #[test]
    fn an_arm_that_is_not_a_gate_declares_none() {
        assert_eq!(
            gate_declared_by("        Some(\"surface\") => surface::generate(&repo_root()),"),
            None
        );
        assert_eq!(gate_declared_by("    let name = Some(\"check-x\");"), None);
    }

    /// A tracker whose resume step mentions the other heading in prose
    /// before the heading itself, as the real one does.
    const TRACKER: &str = "# Status\n\n## How to resume\n\n\
        1. A decided question may not be named here or in `## Next`.\n\n\
        ## Next\n\n1. The item.\n\n## Session log\n\n| Q4 |\n";

    #[test]
    fn a_section_starts_at_its_heading_line_and_not_at_a_mention() {
        // A substring search reads from the mention and returns the tail
        // of the resume step, which names no item at all.
        assert_eq!(section_of(TRACKER, NEXT), "\n1. The item.\n\n");
        assert_eq!(
            section_of(TRACKER, RESUME),
            "\n1. A decided question may not be named here or in `## Next`.\n\n"
        );
        // A heading may carry words after a space, and nothing else.
        assert_eq!(section_of("## Next (dated)\nx\n", NEXT), "x\n");
        assert_eq!(section_of("## Nextly\nx\n", NEXT), "");
        assert_eq!(section_of("no heading\n", NEXT), "");
    }

    #[test]
    fn a_question_is_named_as_a_whole_token() {
        for named in ["Q4", "Q4.", "(Q4)", "`Q4`", "see Q4, then"] {
            assert!(names_question(named, "Q4"), "{named}");
        }
        // `Q4` is a prefix of `Q40`: a substring test would call it named.
        for not_named in ["Q40", "Q41 and Q400", "SQ4", "aQ4", ""] {
            assert!(!names_question(not_named, "Q4"), "{not_named}");
        }
    }

    /// A register and a tracker, written under a fresh directory, and the
    /// rule run over them.
    #[allow(clippy::unwrap_used, reason = "a test fails by panicking")]
    fn question_findings(tag: &str, questions: &str, status: &str) -> Vec<String> {
        let root =
            std::env::temp_dir().join(format!("teistro-questions-{}-{tag}", std::process::id()));
        let (register, tracker) = REGISTER;
        std::fs::create_dir_all(root.join("docs")).unwrap();
        std::fs::write(root.join(register), questions).unwrap();
        std::fs::write(root.join(tracker), status).unwrap();
        let mut outcome = Outcome::default();
        open_questions_are_named(&root, &mut outcome);
        std::fs::remove_dir_all(&root).unwrap();
        outcome.failures.into_iter().map(|f| f.text).collect()
    }

    #[test]
    fn a_decided_question_is_not_read_inside_a_longer_id() {
        // `Q4` is decided and `Q41` open; the lists name `Q41` and `Q40`
        // and never `Q4`, which a substring test read in both.
        let found = question_findings(
            "token",
            "## Q4. Settled: `decided`\n\n## Q41. Live: `open`\n",
            "## How to resume\n\n1. Q41 is open, and Q40 is another matter.\n\n\
             ## Next\n\n1. Q40.\n\n## Session log\n",
        );
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_decided_question_under_the_next_heading_is_found_past_a_mention() {
        // The first `## Next` is in the resume step's prose; a reader that
        // starts there checks the step's tail and misses the list.
        let found = question_findings(
            "next",
            "## Q4. Settled: `decided`\n\n## Q7. Live: `open`\n",
            "## How to resume\n\n1. Q7 is open; a decided one may not be in `## Next`.\n\n\
             ## Next\n\n1. Still on (Q4).\n\n## Session log\n",
        );
        assert_eq!(
            found,
            ["`Q4` is decided and docs/STATUS.md's `## Next` still names it"],
            "{found:?}"
        );
    }
}

#[cfg(test)]
mod serialised_type_describes_itself {
    #![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

    use super::*;

    /// A crate with the `schema` feature, written under a fresh
    /// directory, and the rule run over it.
    fn findings(source: &str) -> Vec<String> {
        let root = std::env::temp_dir().join(format!(
            "teistro-lint-{}-{}",
            std::process::id(),
            source.len()
        ));
        let krate = root.join("crates/sample");
        std::fs::create_dir_all(krate.join("src")).unwrap();
        std::fs::write(
            krate.join("Cargo.toml"),
            "[features]\nschema = [\"dep:schemars\"]\n",
        )
        .unwrap();
        std::fs::write(krate.join("src/lib.rs"), source).unwrap();
        let mut outcome = Outcome::default();
        serialised_types_describe_themselves(&root, &mut outcome);
        std::fs::remove_dir_all(&root).unwrap();
        outcome
            .failures
            .iter()
            .map(|f| format!("{}:{}", f.line, f.text))
            .collect()
    }

    #[test]
    fn a_tests_own_types_and_an_excused_helper_are_not_found() {
        let found = findings(
            "pub fn f() {\n    struct Helper;\n    // lint: serialised-type-describes-itself (a key)\n    \
             impl serde::Serialize for Helper {}\n    struct Loud;\n    impl serde::Serialize for Loud {}\n}\n\n\
             #[cfg(test)]\nmod tests {\n    #[derive(serde::Serialize)]\n    struct Shape;\n    \
             struct Hand;\n    impl serde::Serialize for Hand {}\n}\n",
        );
        assert_eq!(
            found,
            ["6:serialises `Loud` by hand with no `JsonSchema` for it in this crate"],
            "the indented impl is numbered on its own line"
        );
    }

    #[test]
    fn a_serialised_type_without_a_schema_is_found_in_both_forms() {
        let found = findings(
            "#[derive(Debug,\n    serde::Serialize)]\n#[serde(rename_all = \"lowercase\")]\npub enum Bare { One }\n\n\
             pub struct Hand;\nimpl serde::Serialize for Hand {}\n",
        );
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].starts_with("1:derives `Serialize`"), "{found:?}");
        assert!(found[1].contains("serialises `Hand` by hand"), "{found:?}");
    }

    #[test]
    fn a_hand_serialiser_beside_a_derived_schema_describes_itself() {
        let found = findings(
            "/// Laid flat.\n#[derive(Clone)]\n#[cfg_attr(feature = \"schema\", derive(schemars::JsonSchema))]\n\
             #[cfg_attr(feature = \"schema\", schemars(deny_unknown_fields))]\npub struct Laid { a: u8 }\n\
             impl serde::Serialize for Laid {}\n\n\
             #[cfg_attr(feature = \"schema\", derive(schemars::JsonSchema))]\npub struct Other;\n\n\
             pub struct Apart;\nimpl serde::Serialize for Apart {}\n",
        );
        // The derive above another item, or past a blank line, is not this
        // one's.
        assert_eq!(
            found,
            ["12:serialises `Apart` by hand with no `JsonSchema` for it in this crate"],
            "{found:?}"
        );
    }

    #[test]
    fn a_type_that_describes_itself_passes_whatever_sits_between() {
        let found = findings(
            "#[derive(serde::Serialize)]\n/// A comment.\n#[serde(tag = \"kind\")]\n\
             #[cfg_attr(feature = \"schema\", derive(schemars::JsonSchema))]\npub enum Tagged { One }\n\n\
             pub struct Hand;\nimpl serde::Serialize for Hand {}\nhand_schema!(Hand, \"Hand\", {});\n\
             #[derive(Debug, Clone)]\npub struct NotSerialised;\n",
        );
        assert!(found.is_empty(), "{found:?}");
    }

    /// A repository of manifests and workflows, written under a fresh
    /// directory, and the Node floor rule run over it.
    fn floor_findings(tag: &str, files: &[(&str, &str)]) -> Vec<String> {
        let root = std::env::temp_dir().join(format!("teistro-floor-{}-{tag}", std::process::id()));
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let mut outcome = Outcome::default();
        node_is_tested_at_its_floor(&root, &mut outcome);
        std::fs::remove_dir_all(&root).unwrap();
        outcome
            .failures
            .iter()
            .map(|f| format!("{}:{} {}", f.file, f.line, f.text))
            .collect()
    }

    const FLOOR: (&str, &str) = (
        "bindings/node/package.json",
        r#"{"engines":{"node":">=22"}}"#,
    );

    fn setup(version: &str) -> String {
        format!(
            "jobs:\n  a:\n    steps:\n      - uses: actions/setup-node@v4\n        with:\n          node-version: {version}\n"
        )
    }

    #[test]
    fn a_floor_is_a_bare_major() {
        assert_eq!(node_floor(">=22").as_deref(), Some("22"));
        for loose in [">=20.11", "^22", "22", ">=", ">= 22.x"] {
            assert_eq!(node_floor(loose), None, "{loose}");
        }
    }

    #[test]
    fn every_setup_node_is_read_in_every_spelling() {
        let doc: serde_json::Value = serde_saphyr::from_str(
            "jobs:\n  a:\n    steps:\n      - uses: actions/setup-node@v4\n        with:\n          node-version: 22\n\
             \x20     - uses: actions/checkout@v4\n  b:\n    steps:\n      - uses: actions/setup-node@v4\n        with:\n          node-version: \"24\"\n\
             \x20     - uses: actions/setup-node@v4\n",
        )
        .unwrap();
        assert_eq!(node_versions(&doc), ["22", "24", "(unset)"]);
    }

    #[test]
    fn the_gates_on_the_floor_and_one_floor_everywhere_pass() {
        let workflow = setup("\"22\"");
        let found = floor_findings(
            "pass",
            &[
                FLOOR,
                ("adapters/x/package.json", r#"{"engines":{"node":">=22"}}"#),
                ("site/package.json", r#"{"private":true}"#),
                (
                    "node_modules/dep/package.json",
                    r#"{"engines":{"node":">=8"}}"#,
                ),
                (".github/workflows/verify.yml", &workflow),
                (".github/workflows/hash-matrix.yml", &setup("24")),
            ],
        );
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_gate_off_the_floor_a_second_floor_and_a_stale_excuse_are_each_refused() {
        let found = floor_findings(
            "fail",
            &[
                FLOOR,
                (
                    "adapters/x/package.json",
                    r#"{"engines":{"node":">=20.11"}}"#,
                ),
                (".github/workflows/verify.yml", &setup("20")),
                (".github/workflows/hash-matrix.yml", &setup("22")),
            ],
        );
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(
            found
                .iter()
                .any(|f| f.starts_with("adapters/x/package.json:1 `engines.node` is `>=20.11`")),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|f| f.starts_with(".github/workflows/verify.yml:6 sets up Node 20")),
            "{found:?}"
        );
        assert!(
            found
                .iter()
                .any(|f| f.contains("hash-matrix.yml:1 is excused from Node 22 but runs it")),
            "{found:?}"
        );
    }

    #[test]
    fn a_floor_that_is_not_a_major_is_refused_at_the_source() {
        let found = floor_findings(
            "loose",
            &[(
                "bindings/node/package.json",
                r#"{"engines":{"node":">=20.11"}}"#,
            )],
        );
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("state the floor as `>=N`"), "{found:?}");
    }
}

#[cfg(test)]
mod readme_example_runs {
    #![allow(clippy::unwrap_used, reason = "a test fails by panicking")]

    use super::*;

    /// The rule over one crate with this README and `lib.rs`.
    fn findings(readme: &str, lib: &str) -> Vec<usize> {
        let root = std::env::temp_dir().join(format!(
            "teistro-readme-{}-{}-{}",
            std::process::id(),
            readme.len(),
            lib.len()
        ));
        let krate = root.join("crates/sample");
        std::fs::create_dir_all(krate.join("src")).unwrap();
        std::fs::write(krate.join("README.md"), readme).unwrap();
        std::fs::write(krate.join("src/lib.rs"), lib).unwrap();
        let mut outcome = Outcome::default();
        readme_examples_run(&root, &mut outcome);
        std::fs::remove_dir_all(&root).unwrap();
        outcome.failures.iter().map(|f| f.line).collect()
    }

    #[test]
    fn a_rust_block_or_a_bare_fence_needs_its_readme_included() {
        let included =
            "#[cfg(doctest)]\n#[doc = include_str!(\"../README.md\")]\nstruct ReadmeDoctests;\n";
        assert_eq!(
            findings("# x\n\n```sh\nls\n```\n\n```rust\nlet a = 1;\n```\n", ""),
            [7]
        );
        assert_eq!(findings("```\nlet a = 1;\n```\n", ""), [1]);
        assert_eq!(
            findings("```rust\nlet a = 1;\n```\n", included),
            Vec::<usize>::new()
        );
        assert_eq!(
            findings("```sh\nls\n```\n```text\nout\n```\n", ""),
            Vec::<usize>::new(),
            "a README with no Rust in it needs nothing"
        );
    }
}
