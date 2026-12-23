//! Repository tasks, in Rust, so contributors and CI need one toolchain.
//!
//! Invoked as `cargo xtask <task>` through the alias in `.cargo/config.toml`:
//!
//! - `check-docs`: the documentation gates.
//! - `check-guides`: every program a hand-written guide shows is an
//!   excerpt of a file a gate runs or type-checks, named in its `title`.
//! - `check-adapter [--adapter DIR]`: an ephemeris adapter's tests, the
//!   provider kit over it, and every binding loading it as a plugin; the
//!   adapter named by its directory (`docs/06-cicd/adapter-gate.md`).
//! - `relock-adapter [--adapter DIR]`: the adapter's committed
//!   `Cargo.lock` resolved again after an SDK crate's dependencies change.
//! - `change-pack` and `sunrise-pack`: a sky's change points, or some
//!   places' sunrises, over some years, as a file its publisher signs.
//! - `check-dco BASE HEAD`: every commit in `BASE..HEAD` carries a sign-off.
//! - `check-fixtures`: the golden-vector corpus is well formed and listed.
//! - `check-catalogue` and `gen catalogue`: the entity catalogue's generated
//!   code equals its sources.
//! - `check-calendars`, `gen calendars` and `calendars bs-fit`: the Bikram
//!   Sambat table equals what the official rows and the engine produce, and
//!   the measurement that chose the engine's rule.
//! - `check-time` and `gen time`: the Delta T tables of `astro` and the
//!   leap-second table of `time` equal their data files (the IERS series,
//!   the historical table, the IANA list).
//! - `check-ffi` and `gen ffi`: the API description (`idl/api.json`) and
//!   the C header equal what the boundary crates' source describes.
//! - `check-c`: the C binding's smoke test compiles against the generated
//!   header with warnings as errors and passes (needs a C compiler; run by
//!   hand and in the nightly matrix).
//! - `check-dart`: the Dart binding's layer and decoders against the real
//!   library, the package analysed and formatted.
//! - `check-flutter [android|ios|ios-simulator|android-emulator]`: a
//!   Flutter app built on the mobile slices in `target/dist`, and what it
//!   bundled held to them: the APK, and on macOS the iOS device app; or
//!   the app's integration test (the four facts) on a simulator it boots
//!   or the emulator running (needs Flutter, and Android's SDK or Xcode;
//!   run by hand and in the nightly matrix).
//! - `check-pub [--dist DIR]`: the staged pub packages through pub's own
//!   validation from a copy outside the repository, nothing uploaded; every
//!   error and every unlisted warning fails (the release's `stage` job).
//! - `check-published VERSION`: every package of a published release
//!   installed from npm, `PyPI`, pub.dev and Maven Central into throwaway
//!   projects, and each binding's consumer run against it (the release's
//!   last job, after a publish).
//! - `check-java`: the Java binding compiled at its floor's release with
//!   every lint an error, and its tests against the real library (needs a
//!   JDK).
//! - `check-parity`: one scenario through both bindings, and the two
//!   reports compared value by value.
//! - `check-site`: the documentation site builds and renders every
//!   generated reference page (needs Node).
//! - `check-tag TAG`: the tag a release is cut from is the version the
//!   repository carries.
//! - `check-package`: the artefacts installed into throwaway projects and
//!   a consumer run against each, which is the only thing that tests the
//!   packages rather than the code in them.
//! - `package [TARGET]` and `package stage`: what a platform ships, built
//!   and staged, and the merge that turns the matrix's manifests into the
//!   packages a release publishes (`--partial` stages what one machine
//!   built, for trying it out).
//! - `check-versions`, `version` and `version X`: one version across the
//!   workspace, both package manifests and the API description; the
//!   command prints it, and with an argument moves it.
//! - `changelog-entry X`: the changelog's entry for a version and the wasm
//!   modules' gzipped sizes against the previous tag's record, which are a
//!   release's notes.
//! - `chalit` and `check-chalit`: the falsification pass over the bhava
//!   chalit methods, and the page it writes.
//! - `panchanga` and `check-panchanga`: the falsification pass over the
//!   recorded daily panchanga's conventions, and the page it writes.
//! - `vargas` and `check-vargas`: the falsification pass over the recorded
//!   divisional charts, which derives each chart's table from the corpus
//!   and holds the kernel's proposed rule to it.
//! - `state` and `check-state`: the falsification pass over the recorded
//!   planetary state — the dignities, the friendships, combustion, the
//!   avasthas and the war — and what of it the corpus cannot settle.
//! - `aspect` and `check-aspect`: the falsification pass over the
//!   drishti, which the corpus records nothing of, so it measures the
//!   systems' own invariants, the systems against each other over the
//!   recorded placements, and the avasthas the state pass refused.
//! - `points` and `check-points`: the falsification pass over the
//!   recorded upagrahas and special lagnas — the formulas the research
//!   page marks "verify", verified or refused.
//! - `houses` and `check-houses`: the falsification pass over the parts
//!   of the recorded houses nothing else reads — the degeneracy flag,
//!   the cusp signs, the midheaven and the shift counted both ways.
//! - `serial` and `check-serial`: the falsification pass over the
//!   canonical form — what a stamped value carries, whether the form is
//!   canonical, and how a double is written.
//! - `lunisolar` and `check-lunisolar`: the falsification pass over the
//!   Indian lunisolar month, which the calendar that decides adhika and
//!   kshaya is designed from.
//! - `batching` and `check-batching`: the falsification pass over what a
//!   batch asks the ephemeris for — whether a batch is a batch, how much
//!   of its work it asks for twice, how wide its calls are, and how much
//!   of an engine the port reaches at all.
//! - `topocentric` and `check-topocentric`: the falsification pass over
//!   the topocentric centre, which the completion's `centre` step is
//!   designed from — the observer's displacement, the aberration its own
//!   motion adds, the ellipsoid it stands on and the points that take
//!   neither.
//! - `almanac` and `check-almanac`: the falsification pass over the
//!   shape of a batch of almanacs, which the panchanga blob's layout is
//!   designed from.
//! - `document-schema` and `check-document-schema`: the chart document's
//!   JSON Schema, generated from the types and embedded by `teistro-serial`.
//! - `dashas` and `check-dashas`: the falsification pass over the
//!   Vimshottari dasha, which the dasha module is designed from — the
//!   seed, the balance, the tree and its arithmetic, and the cycle's end.
//! - `varshaphala` and `check-varshaphala`: the annual chart's one
//!   instant — the Sun's return to where it stood at birth — measured over
//!   every recorded birth against its two rivals, the tropical return and
//!   the mean one, with what each costs the lagna —
//!   `annual-chart-measured.md`.
//! - `rectification` and `check-rectification`: how much of a day the
//!   purifier keeps under each reading, and the verse's pranapada against
//!   the SDK's point — `rectification-measured.md`.
//! - `muntha` and `check-muntha`: the birth lagna progressed one sign for
//!   each completed year, held over every recorded birth against the
//!   **recording's** lagna — its only input — with the margin each lagna
//!   has to a sign boundary, the rival that counts the year of life it
//!   opens, and the two readings of its degree — `muntha-measured.md`.
//! - `dasha-coverage` and `check-dasha-coverage`: the catalogue's forty
//!   dasha systems against the eighteen this build computes, with each of
//!   the twenty-two left listed with the blocker that keeps it out and its
//!   refusal measured at the call — `dasha-coverage-measured.md`.
//! - `dasha-systems` and `check-dasha-systems`: the same over the eight
//!   other nakshatra-seeded systems — each one's seat derived from its
//!   recorded first lords, a temporal balance over a window, and Tribhagi's
//!   scale.
//! - `rashi-dashas` and `check-rashi-dashas`: the sign-based (Jaimini)
//!   dashas — each system's start, order, years and antardashas, measured
//!   beside the readings other schools give.
//! - `arudhas` and `check-arudhas`: the twelve arudha padas, their lords and
//!   their exception.
//! - `terms` and `check-terms`: the terms of the signs — the Egyptian,
//!   Chaldean and Ptolemaic systems of the *Tetrabiblos* and Lilly's table,
//!   each held to its own printing, its stated totals and its rule.
//! - `research` and `check-research`: whether a study's numbers mean what
//!   they say — each correction's error rate on null labellings, what each
//!   finds of a planted effect, the Gauquelin artefact a uniform expectation
//!   makes of early-morning births, and null event studies under each
//!   shuffle.
//! - `sect` and `check-sect`: when a chart is diurnal — Valens's horizon
//!   against the chart's apparent sunrise and sunset and the recorded day
//!   birth, the minutes they part bisected at every birth's place.
//! - `gochar` and `check-gochar`: the transits read from the natal Moon, how
//!   the verdicts fall over the recorded births and who obstructs whom over
//!   sixty years of sky.
//! - `compat` and `check-compat`: the baseline engine mapped to the SDK,
//!   the shim's call surface and the stored settings' rows, every refusal's
//!   anchor alive and no entry point the A/B counted left unmapped.
//! - `hits` and `check-hits`: the transit hit list over the recorded births
//!   and a year, each ingress and exact aspect read back through a founded
//!   chart, the stations tied to the crossings and the orbs' windows.
//! - `sade-sati` and `check-sade-sati`: Saturn's Sade Sati and smaller
//!   spells over the recorded births and a century, every bound read back
//!   through the gochar, the two reckonings against each other, and the
//!   baseline engine's merge rule against the circuit.
//! - `rashifal` and `check-rashifal`: what each of the baseline engine's
//!   choices moves in a rashifal over a year at Kathmandu — its vedha
//!   tables, its 06:00 clock, the events its scan cannot report and the
//!   day its panchanga is taken from.
//! - `kp` and `check-kp`: how far a KP reading holds over the recorded
//!   births — each sub lord's margin in minutes of birth time, read back
//!   through the founder, the lords Krishnamurti's and VP291's ayanamshas
//!   part on, and the horary numbers each place can raise.
//! - `locale-coverage` and `check-locale-coverage`: what each locale
//!   says — the share of the catalogue members a document carries that it
//!   names, kind by kind, and of the base messages it translates — each
//!   held to a floor raised by hand.
//! - `muhurta` and `check-muhurta`: the muhurta search over the built-in
//!   ephemeris at Kathmandu — the baseline engine's regression through its
//!   own rules and ranking, Guru and Shukra asta against the published BS
//!   2083 windows per criterion, every window held constant, and where the
//!   engine's sunrise sampling parts from the SDK's windows.
//! - `festival` and `check-festival`: the shipped festival rules at Delhi
//!   against the days the Government of India published for its offices
//!   there, and what a decade of each rule reaches, guard by guard.
//! - `nepal-month` and `check-nepal-month`: Nepal's lunar month at
//!   Kathmandu, the adhika days against the malmas the panchanga
//!   committee announced and the month named against Nepali designations.
//! - `nepal-sambat` and `check-nepal-sambat`: the committee's 51 page
//!   headers against each page's first day said in Nepali, and the year's
//!   count against the almanac's own lunar years over six centuries.
//! - `saait` and `check-saait`: the rites beyond marriage, and Raman's
//!   marriage, against the days the panchanga committee's VS 2083 muhurta
//!   sheet printed for them, over its sky and the modern one.
//! - `samvatsara` and `check-samvatsara`: the sixty-year cycle, the text's
//!   worked example, the years Nepal's committee named against the shipped
//!   count and its rivals, and six centuries of years at Kathmandu.
//! - `ritu` and `check-ritu`: the season, the shipped reading and every
//!   rival against the seasons Nepal's daily panchanga printed, and the
//!   ayana against the same days.
//! - `nepal-day` and `check-nepal-day`: the tithi, nakshatra and yoga
//!   ends, the days one holds both sunrises or neither, and the sunrise,
//!   against Nepal's daily panchanga under the committee's Surya
//!   Siddhanta, the text without its bija and the modern sky.
//! - `eclipses` and `check-eclipses`: every solar and lunar eclipse of
//!   1900 to 2100 against NASA's Five Millennium Canon, both ways, with
//!   the placings and the shadow rule the design chose between.
//! - `stations` and `check-stations`: every body's stations over the
//!   built-in ephemeris's coverage, the shortest runs that bound a slow
//!   body's scan, and every crossing the strided scan finds held to the
//!   fine scan's, to the bit.
//! - `kalachakra` and `check-kalachakra`: the Kalachakra dasha, measured
//!   beside the readings the sources give at each of its forks.
//! - `ashtakavarga` and `check-ashtakavarga`: the Ashtakavarga, the engine's
//!   reductions and pindas measured beside BPHS's.
//! - `yogas` and `check-yogas`: the yogas, every rule of the recording engine
//!   evaluated over every recorded chart under each reading of its condition
//!   language, before the rules kernel.
//! - `doshas` and `check-doshas`: the doshas, the engine's own rules measured
//!   under each reading its dosha evaluator leaves open, and the seventeen it
//!   computes in code written as rules and held to what that code recorded.
//! - `rule-doc` and `check-rule-doc`: the prose every rule renders to, with
//!   the collisions that would hide a change from a reviewer; with an
//!   argument — a pack, a category or a key — it prints the passages instead.
//! - `interpret` and `check-interpret`: the narrative plans the composers
//!   write over every recorded chart, and whether every item of them renders
//!   in each strict locale without a fallback or a warning.
//! - `vimshopaka` and `check-vimshopaka`: the Vimshopaka, the engine's scale
//!   measured beside BPHS's points.
//! - `shadbala` and `check-shadbala`: the Shadbala, every one of the engine's
//!   components reproduced and measured beside BPHS ch. 27's readings.
//! - `bhava-bala` and `check-bhava-bala`: the built Bhava bala against the
//!   engine's recorded houses, and each other reading one fork at a time.
//! - `render` and `check-render`: the golden drawings, a real chart drawn in
//!   every shipped layout in two locales and both themes, byte for byte.
//! - `schema` and `check-schema`: the falsification pass over the chart
//!   document's shape, which a JSON Schema for it is designed from —
//!   which keys are required, what type each value has, which strings
//!   come from the catalogue, and whether anything reads back.
//! - `check-lints`: the determinism rules no compiler checks — unordered
//!   iteration, ambient input, the `unsafe` inventory, exact
//!   classification.
//! - `bench` and `compare-bench`: how many instructions the same
//!   scenario costs, counted under callgrind, and two such runs compared
//!   (fail above 3%, warn above 1%), with the costs a change's commits
//!   accepted in `Instruction-cost` trailers.
//! - `costs` and `check-costs`: what each record entry point costs
//!   relative to a plain chart, counted under callgrind, the record and
//!   the page rendered from it (`docs/05-testing/costs-measured.md`).
//! - `hashes`: what this build computes for a fixed scenario, hashed per
//!   section, so two architectures can be compared; with a path, every
//!   value's bits are written there too.
//! - `compare-hashes`: two such value files, with how many values differ
//!   and by how many units in the last place.
//! - `check-node`: the Node binding's decoders read blobs the library
//!   produced and its types pass a consumer's strict type-check (needs
//!   Node, and TypeScript for the second half).
//! - `check-asan`: the Node and Python suites against the addon and the
//!   C library built with the address sanitizer, its runtime loaded ahead
//!   of the interpreter (needs nightly, and clang on Linux).
//! - `check-wasm`: the wasm module, bound by the `wasm-bindgen` CLI the
//!   lockfile pins, passes the Node binding's own suite unchanged (needs
//!   Node and the `wasm32-unknown-unknown` target).
//!
//! Each gate exists because the failure it catches is easy to make and
//! invisible to a reader; the comment on each one names that failure.

// A tooling binary, not a library: it reports through stdout and stderr and
// stops on an unreadable file, so the library lints against printing,
// panicking and indexing (workspace `Cargo.toml`) are allowed here and in
// no library crate.
#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    clippy::indexing_slicing
)]

mod ab;
mod abi_stability;
mod absence;
mod accuracy;
mod adapter;
mod agreement;
mod almanac;
mod answers;
mod antiscia;
mod app_speed;
mod app_speed_device;
mod areas;
mod arudhas;
mod asan;
mod ashtakavarga;
mod aspect;
mod batching;
mod bench;
mod bhava_bala;
mod binding;
mod binding_coverage;
mod births;
mod c_binding;
mod calendars;
mod catalogue;
mod chalit;
mod chebyshev;
mod classical;
mod classical_chart;
mod cofiring;
mod compat;
mod composites;
mod conformance;
mod consumer;
mod costs;
mod coverage;
mod crate_packages;
mod dart_binding;
mod dasha_coverage;
mod dasha_systems;
mod dashas;
mod declinations;
mod detail_tokens;
mod doc_examples;
mod document_schema;
mod doshas;
mod dossier_measured;
mod dossier_tokens;
mod eclipses;
mod ephemgen;
mod examples;
mod exercised;
mod festival;
mod ffi;
mod ffi_cost;
mod floor;
mod flutter_package;
mod fortitudes;
mod generated;
mod gochar;
mod guides;
mod hashes;
mod hits;
mod houses;
mod interpret;
mod interpretations;
mod intl;
mod jaimini;
mod java_binding;
mod java_consumer;
mod java_package;
mod kalachakra;
mod kp;
mod lints;
mod locale_coverage;
mod lots;
mod lunisolar;
mod matching;
mod maven_publish;
mod measure;
mod measured;
mod micro;
mod midpoints;
mod mobile;
mod mobile_sizes;
mod moon;
mod muhurta;
mod muntha;
mod mutants;
mod nepal_day;
mod nepal_month;
mod nepal_sambat;
mod node_binding;
mod outer_planets;
mod package;
mod packs;
mod panchanga;
mod parity;
mod platform;
mod pluto;
mod points;
mod progressed_angles;
mod properties;
mod pub_check;
mod published;
mod python_binding;
mod rashi_dashas;
mod rashifal;
mod reception;
mod rectification;
mod release;
mod render;
mod research;
mod review;
mod ritu;
mod rule_doc;
mod rules_corpus;
mod rust_binding;
mod rust_surface;
mod saait;
mod sade_sati;
mod samvatsara;
mod sbom;
mod schema;
mod sect;
mod serial;
mod shadbala;
mod site;
mod sizes;
mod skip;
mod state;
mod state_readings;
mod stations;
mod surface;
mod synastry;
mod terms;
mod time;
mod time_lords;
mod tokens;
mod topocentric;
mod vargas;
mod varshaphala;
mod vimshopaka;
mod vsop;
mod wasm_binding;
mod wasm_crates;
mod wasm_speed;
mod western_aspects;
mod western_houses;
mod wheel;
mod yogas;
mod zip;
mod zone_pack;

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use regex::Regex;
use serde_json::Value;

/// One pass: the name, and its two front doors.
type Pass = (&'static str, fn(&Path) -> i32, fn(&Path) -> i32);

/// The passes that write a generated page and gate it.
///
/// Every one has the same two front doors: `cargo xtask <name>` writes
/// the page, and `check-<name>` regenerates it in memory and fails on any
/// difference, so a checked-in page can never drift from its sources.
/// One shape, so one table rather than thirty arms — and a new pass is a
/// row here instead of two arms in the dispatch that can disagree.
///
/// `usage()` prints this table rather than a copy of it: the copy had
/// gone stale on three passes, which is the whole argument. A slice and
/// not an array, so that adding a row is one line and not two.
const PASSES: &[Pass] = &[
    ("answers", answers::generate, answers::check_generated),
    (
        "conformance",
        conformance::generate,
        conformance::check_generated,
    ),
    ("chalit", chalit::generate, chalit::check_generated),
    (
        "classical-chart",
        classical_chart::generate,
        classical_chart::check_generated,
    ),
    ("jaimini", jaimini::generate, jaimini::check_generated),
    ("gochar", gochar::generate, gochar::check_generated),
    ("hits", hits::generate, hits::check_generated),
    ("sade-sati", sade_sati::generate, sade_sati::check_generated),
    ("rashifal", rashifal::generate, rashifal::check_generated),
    ("research", research::generate, research::check_generated),
    ("kp", kp::generate, kp::check_generated),
    (
        "locale-coverage",
        locale_coverage::generate,
        locale_coverage::check_generated,
    ),
    ("muhurta", muhurta::generate, muhurta::check_generated),
    ("festival", festival::generate, festival::check_generated),
    (
        "nepal-month",
        nepal_month::generate,
        nepal_month::check_generated,
    ),
    (
        "nepal-sambat",
        nepal_sambat::generate,
        nepal_sambat::check_generated,
    ),
    ("saait", saait::generate, saait::check_generated),
    (
        "samvatsara",
        samvatsara::generate,
        samvatsara::check_generated,
    ),
    ("ritu", ritu::generate, ritu::check_generated),
    ("nepal-day", nepal_day::generate, nepal_day::check_generated),
    ("eclipses", eclipses::generate, eclipses::check_generated),
    ("stations", stations::generate, stations::check_generated),
    ("panchanga", panchanga::generate, panchanga::check_generated),
    ("vargas", vargas::generate, vargas::check_generated),
    ("state", state::generate, state::check_generated),
    ("aspect", aspect::generate, aspect::check_generated),
    ("points", points::generate, points::check_generated),
    ("houses", houses::generate, houses::check_generated),
    ("absence", absence::generate, absence::check_generated),
    ("serial", serial::generate, serial::check_generated),
    ("schema", schema::generate, schema::check_generated),
    (
        "document-schema",
        document_schema::generate,
        document_schema::check_generated,
    ),
    ("almanac", almanac::generate, almanac::check_generated),
    ("lunisolar", lunisolar::generate, lunisolar::check_generated),
    (
        "topocentric",
        topocentric::generate,
        topocentric::check_generated,
    ),
    ("batching", batching::generate, batching::check_generated),
    ("surface", surface::generate, surface::check_generated),
    ("agreement", agreement::generate, agreement::check_generated),
    ("app-speed", app_speed::generate, app_speed::check_generated),
    ("ffi-cost", ffi_cost::generate, ffi_cost::check_generated),
    ("micro", micro::generate, micro::check_generated),
    (
        "wasm-speed",
        wasm_speed::generate,
        wasm_speed::check_generated,
    ),
    ("ab", ab::generate, ab::check_generated),
    ("compat", compat::generate, compat::check_generated),
    (
        "mobile-sizes",
        mobile_sizes::generate,
        mobile_sizes::check_generated,
    ),
    ("pluto", pluto::generate, pluto::check_generated),
    ("areas", areas::generate, areas::check_generated),
    (
        "rust-surface",
        rust_surface::generate,
        rust_surface::check_generated,
    ),
    ("render", render::generate, render::check_generated),
    ("dashas", dashas::generate, dashas::check_generated),
    (
        "dasha-coverage",
        dasha_coverage::generate,
        dasha_coverage::check_generated,
    ),
    (
        "varshaphala",
        varshaphala::generate,
        varshaphala::check_generated,
    ),
    ("muntha", muntha::generate, muntha::check_generated),
    (
        "rectification",
        rectification::generate,
        rectification::check_generated,
    ),
    (
        "dasha-systems",
        dasha_systems::generate,
        dasha_systems::check_generated,
    ),
    (
        "rashi-dashas",
        rashi_dashas::generate,
        rashi_dashas::check_generated,
    ),
    ("arudhas", arudhas::generate, arudhas::check_generated),
    ("terms", terms::generate, terms::check_generated),
    ("review-sheets", review::generate, review::check_generated),
    ("cofiring", cofiring::generate, cofiring::check_generated),
    ("sect", sect::generate, sect::check_generated),
    ("reception", reception::generate, reception::check_generated),
    (
        "dossier",
        dossier_measured::generate,
        dossier_measured::check_generated,
    ),
    (
        "dossier-tokens",
        dossier_tokens::generate,
        dossier_tokens::check_generated,
    ),
    (
        "detail-tokens",
        detail_tokens::generate,
        detail_tokens::check_generated,
    ),
    (
        "fortitudes",
        fortitudes::generate,
        fortitudes::check_generated,
    ),
    ("lots", lots::generate, lots::check_generated),
    (
        "outer-planets",
        outer_planets::generate,
        outer_planets::check_generated,
    ),
    (
        "progressed-angles",
        progressed_angles::generate,
        progressed_angles::check_generated,
    ),
    (
        "western-aspects",
        western_aspects::generate,
        western_aspects::check_generated,
    ),
    ("synastry", synastry::generate, synastry::check_generated),
    (
        "declinations",
        declinations::generate,
        declinations::check_generated,
    ),
    ("antiscia", antiscia::generate, antiscia::check_generated),
    ("midpoints", midpoints::generate, midpoints::check_generated),
    (
        "composites",
        composites::generate,
        composites::check_generated,
    ),
    (
        "western-houses",
        western_houses::generate,
        western_houses::check_generated,
    ),
    ("matching", matching::generate, matching::check_generated),
    (
        "time-lords",
        time_lords::generate,
        time_lords::check_generated,
    ),
    (
        "kalachakra",
        kalachakra::generate,
        kalachakra::check_generated,
    ),
    (
        "ashtakavarga",
        ashtakavarga::generate,
        ashtakavarga::check_generated,
    ),
    (
        "vimshopaka",
        vimshopaka::generate,
        vimshopaka::check_generated,
    ),
    ("shadbala", shadbala::generate, shadbala::check_generated),
    (
        "bhava-bala",
        bhava_bala::generate,
        bhava_bala::check_generated,
    ),
    ("yogas", yogas::generate, yogas::check_generated),
    ("doshas", doshas::generate, doshas::check_generated),
    ("rule-doc", rule_doc::generate, rule_doc::check_generated),
    ("interpret", interpret::generate, interpret::check_generated),
    (
        "interpretations",
        interpretations::generate,
        interpretations::check_generated,
    ),
    ("exercised", exercised::generate, exercised::check_generated),
    (
        "state-readings",
        state_readings::generate,
        state_readings::check_generated,
    ),
];

/// Runs a pass, or says it is not one.
fn generated_page(command: &str) -> Option<i32> {
    let checking = command.starts_with("check-");
    let name = command.strip_prefix("check-").unwrap_or(command);
    let &(_, generate, check) = PASSES.iter().find(|(pass, _, _)| *pass == name)?;
    let root = repo_root();
    Some(if checking {
        check(&root)
    } else {
        generate(&root)
    })
}

/// A pass that does something else when given arguments: `rule-doc` then
/// prints the passages rather than writing the page, and `conformance
/// --from DIR` records verify's tier runs while `check-conformance --from
/// DIR` holds a run to the record.
fn pass_with_arguments(command: &str, args: &[String]) -> Option<i32> {
    if args.len() < 2 {
        return None;
    }
    match command {
        "rule-doc" => Some(rule_doc::print(
            &repo_root(),
            args.get(1).map(String::as_str),
        )),
        "cofiring-probe" => Some(cofiring::probe(args)),
        "zone-pack" => Some(zone_pack::run(args)),
        "change-pack" | "sunrise-pack" => Some(packs::run(args)),
        "conformance" | "check-conformance" => {
            Some(conformance::recorded(&repo_root(), command, args))
        }
        _ => None,
    }
}

/// The commands that build for a phone and measure there: `None` for any
/// other command.
fn mobile_command(command: &str, args: &[String]) -> Option<i32> {
    match command {
        "measure-mobile" => Some(mobile_sizes::measure(
            &repo_root(),
            args.get(1..).unwrap_or_default(),
        )),
        "measure-ffi-cost" => Some(ffi_cost::measure(&repo_root())),
        "measure-micro" => Some(micro::measure(&repo_root())),
        "measure-wasm-speed" => Some(wasm_speed::measure(&repo_root())),
        "measure-ab" => Some(ab::measure(&repo_root())),
        "app-speed-device" => Some(app_speed_device::run(
            &repo_root(),
            args.get(1).map(String::as_str),
        )),
        _ => None,
    }
}

/// The gates that hold a binding, a package or the site to what the
/// build produced: `None` for any other command.
fn binding_gate(command: &str, args: &[String]) -> Option<i32> {
    let root = repo_root();
    Some(match command {
        "check-c" => c_binding::check(&root),
        "check-node" => node_binding::check(&root),
        "check-asan" => asan::check(&root, &args[1..]),
        "check-wasm" => wasm_binding::check(&root),
        "check-dart" => dart_binding::check(&root),
        "check-flutter" => flutter_package::check(&root, &args[1..]),
        "check-pub" => pub_check::check(&root, &args[1..]),
        "check-published" => published::check(&root, &args[1..]),
        "check-python" => python_binding::check(&root),
        "check-java" => java_binding::check(&root),
        "check-rust" => rust_binding::check(&root),
        "check-parity" => parity::check(&root),
        "check-package" => consumer::check(&root),
        "check-packages" => crate_packages::check(&root),
        "check-site" => site::check(&root),
        "check-guides" => guides::check(&root),
        "check-adapter" => adapter::check(&root, &args[1..]),
        "relock-adapter" => adapter::relock(&root, &args[1..]),
        "check-properties" => properties::check(&root),
        _ => return None,
    })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(command) = args.first().map(String::as_str) else {
        std::process::exit(usage());
    };
    if let Some(code) = pass_with_arguments(command, &args) {
        std::process::exit(code);
    }
    if let Some(code) = generated_page(command) {
        std::process::exit(skip::verdict(code));
    }
    if let Some(code) = mobile_command(command, &args) {
        process::exit(code);
    }
    if let Some(code) = binding_gate(command, &args) {
        process::exit(skip::verdict(code));
    }
    let code = match Some(command) {
        Some("check-docs") => check_docs(),
        Some("check-dco") => match args.as_slice() {
            [_, base, head] => check_dco(base, head),
            _ => usage(),
        },
        Some("check-fixtures") => check_fixtures(),
        Some("check-catalogue") => catalogue::check(&repo_root()),
        Some("check-calendars") => calendars::check(&repo_root()),
        Some("check-time") => time::check_generated(&repo_root()),
        Some("check-accuracy") => accuracy::check_generated(&repo_root()),
        Some("check-intl") => intl::check_generated(&repo_root()),
        Some("check-ffi") => ffi::check_generated(&repo_root()),
        Some("check-lints") => lints::check(&repo_root()),
        Some("ephemgen") => ephemgen::generate(
            &repo_root(),
            args.get(1).map(String::as_str),
            args.get(2).map(String::as_str),
        ),
        Some("chebyshev") => chebyshev::generate(&repo_root(), args.get(1).map(String::as_str)),
        Some("moon") => moon::generate(&repo_root()),
        Some("wasm-crates") => wasm_crates::report(&repo_root(), args.get(1).map(String::as_str)),
        Some("check-moon") => moon::check_generated(&repo_root()),
        Some("vsop") => vsop::generate(&repo_root(), args.get(1).map(String::as_str)),
        Some("check-versions") => release::check(&repo_root()),
        Some(command @ ("sizes" | "check-sizes")) => sizes::command(&repo_root(), command, &args),
        Some("check-abi") => abi_stability::check(&repo_root(), &args),
        Some(command @ ("costs" | "check-costs")) => costs::command(&repo_root(), command, &args),
        Some("coverage") => coverage::command(&repo_root(), "coverage", &args),
        Some("check-coverage") => coverage::command(&repo_root(), "check-coverage", &args),
        Some("check-doc-examples") => doc_examples::check(&repo_root()),
        Some("mutants") => mutants::command(&repo_root(), "mutants", &args),
        Some("check-mutants") => mutants::command(&repo_root(), "check-mutants", &args),
        Some("check-tag") => match args.as_slice() {
            [_, tag] => release::check_tag(&repo_root(), tag),
            _ => usage(),
        },
        Some("publish") => publish(&args),
        Some("package") => match args.get(1).map(String::as_str) {
            Some("stage") => package::stage(&repo_root(), args.iter().any(|a| a == "--partial")),
            Some("wasm") => package::wasm(&repo_root()),
            target => package::build(&repo_root(), target),
        },
        Some("version") => match args.as_slice() {
            [_] => {
                println!("{}", release::version(&repo_root()));
                0
            }
            [_, wanted] => release::set(&repo_root(), wanted),
            _ => usage(),
        },
        Some("changelog-entry") => match args.as_slice() {
            [_, wanted] => release::changelog_entry(&repo_root(), wanted),
            _ => usage(),
        },
        Some("bench") => bench::report(&repo_root(), args.get(1).map(Path::new)),
        Some("compare-bench") => match args.as_slice() {
            [_, base, head] => bench::compare(Path::new(base), Path::new(head), None),
            [_, base, head, accepted] => {
                bench::compare(Path::new(base), Path::new(head), Some(Path::new(accepted)))
            }
            _ => usage(),
        },
        Some("hashes") => hashes::report(args.get(1).map(Path::new)),
        Some("compare-hashes") => match args.as_slice() {
            [_, left, right] => hashes::compare(Path::new(left), Path::new(right)),
            _ => usage(),
        },
        Some("accuracy") => accuracy::generate(&repo_root()),
        Some("calendars") => match args.get(1).map(String::as_str) {
            Some("bs-fit") => calendars::bs_fit(&repo_root(), args.iter().any(|a| a == "--detail")),
            _ => usage(),
        },
        Some("gen") => match args.get(1).map(String::as_str) {
            Some("catalogue") => catalogue::generate(&repo_root()),
            Some("calendars") => calendars::generate(&repo_root()),
            Some("time") => time::generate(&repo_root()),
            Some("intl") => intl::generate(&repo_root()),
            Some("ffi") => ffi::generate(&repo_root()),
            _ => usage(),
        },
        _ => usage(),
    };
    process::exit(skip::verdict(code));
}

/// `publish <REGISTRY>`: the registries a release uploads to from this
/// command rather than from its own tool.
fn publish(args: &[String]) -> i32 {
    match args.get(1).map(String::as_str) {
        Some("maven") => maven_publish::run(&repo_root(), args.get(2..).unwrap_or_default()),
        _ => usage(),
    }
}

fn usage() -> i32 {
    let passes: Vec<String> = PASSES
        .iter()
        .map(|(name, _, _)| format!("{name} | check-{name}"))
        .collect();
    eprintln!(
        "usage: cargo xtask <COMMAND>\n\n\
         the generated pages, each written by its name and gated by `check-`:\n  \
         {}\n\n\
         everything else:\n  \
         rule-doc PACK|CATEGORY|KEY | cofiring-probe FILE KEYS [LAT LON] | \
         vsop [DIR] | moon | wasm-crates [MODULE] | chebyshev [DIR] | ephemgen VSOP ELP | check-docs | \
         check-dco BASE HEAD | check-fixtures | check-catalogue | check-calendars | \
         check-time | check-accuracy | check-intl | check-ffi | check-c | check-node | check-asan [node|python] | check-wasm | \
         check-dart | check-flutter [android|ios|ios-simulator|android-emulator] | check-pub [--dist DIR] | check-published VERSION | check-python | check-java | check-rust | check-parity | check-lints | \
         check-versions | check-packages | zone-pack --from DIR --version V --out FILE | change-pack --profile P [--settings FILE] --years FROM..TO --out FILE | sunrise-pack --profile P [--settings FILE] --places FILE --years FROM..TO --out FILE | measure-mobile [ROW...] | measure-ffi-cost | measure-micro | measure-wasm-speed | measure-ab | app-speed-device ROW | \
         conformance --from DIR | check-conformance --from DIR | \
         check-package | sizes --from DIR [--why SENTENCE] | sizes --measure | sizes --render | check-sizes [--from DIR] | coverage --from FILE | coverage --bindings DIR | check-coverage [--from FILE] [--bindings DIR] | check-doc-examples | mutants --from DIR | mutants --matrix | check-mutants [--from DIR] | check-abi [--against REF] | check-site | check-guides | check-adapter [--adapter DIR] | relock-adapter [--adapter DIR] | check-properties | check-tag TAG | version [X] | changelog-entry X | \
         package [TARGET] | package wasm | package stage [--partial] | \
         publish maven [--automatic] [--dry-run] [--dist DIR] | bench [FILE] | \
         costs --measure FILE | costs --from FILE | costs --render | check-costs [--from FILE] | \
         compare-bench BASE HEAD [ACCEPTED] | hashes [VALUES] | compare-hashes A B | accuracy | \
         calendars bs-fit | gen catalogue | gen calendars | gen time | gen intl | gen ffi",
        passes.join("\n  ")
    );
    2
}

/// The repository root: the parent of this crate's manifest directory.
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives one level below the repository root")
        .to_path_buf()
}

fn read(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|err| panic!("cannot read {}: {err}", path.display()))
}

fn rel(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

// ── check-docs ─────────────────────────────────────────────────────────────

/// Runs the four documentation gates and reports every failure at once.
fn check_docs() -> i32 {
    let root = repo_root();
    let files = markdown_files(&root);
    let published = published_files(&root);
    let mut failures = Vec::new();
    failures.extend(check_links(&root, &files));
    failures.extend(check_status_lines(&root, &files));
    let mut scanned = tracked_text_files(&root);
    if scanned.is_empty() {
        scanned = files.iter().chain(&published).cloned().collect();
    }
    failures.extend(check_forbidden(&root, &scanned));
    failures.extend(check_status_tracker(&root));
    for failure in &failures {
        println!("FAIL  {failure}");
    }
    println!(
        "checked {} files: {} failure(s)",
        files.len() + published.len(),
        failures.len()
    );
    i32::from(!failures.is_empty())
}

/// Every Markdown file the gates look at, plus the two root text files that
/// must obey the naming rule.
fn markdown_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    // `packs` holds two reading corpora and their README, which is the
    // only place a consumer is told how to build one; a README the gates
    // cannot see is a README that rots.
    for dir in [
        "docs", "rfcs", ".github", "fixtures", "spikes", "adapters", "crates", "packs",
    ] {
        collect_markdown(&root.join(dir), &mut files);
    }
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.extension().is_some_and(|ext| ext == "md") {
                files.push(path);
            }
        }
    }
    for name in ["NOTICE", "CODEOWNERS"] {
        let path = root.join(name);
        if path.is_file() {
            files.push(path);
        }
    }
    files.sort();
    files.dedup();
    files
}

/// The documentation site's own text, which is published as a web page
/// rather than read in the repository.
///
/// Its links are routes rather than paths and its pages carry no status
/// line, so only the forbidden-terms rule applies; that rule applies
/// because this is the most public text the project has.
fn published_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect_extensions(&root.join("site"), &["mdx", "tsx", "ts", "css"], &mut files);
    files.sort();
    files
}

/// Recursively collects files with any of the given extensions, skipping
/// build and dependency trees.
fn collect_extensions(dir: &Path, extensions: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if matches!(name.as_ref(), "node_modules" | "out" | ".next" | ".source") {
                continue;
            }
            collect_extensions(&path, extensions, out);
        } else if path
            .extension()
            .is_some_and(|ext| extensions.iter().any(|wanted| ext == *wanted))
        {
            out.push(path);
        }
    }
}

/// Recursively collects Markdown files, skipping build and dependency trees.
fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if matches!(name.as_ref(), ".git" | "target" | "node_modules") {
                continue;
            }
            collect_markdown(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "md") {
            out.push(path);
        }
    }
}

/// Every relative link resolves to a file that exists. A renamed page
/// silently breaks the map otherwise.
fn check_links(root: &Path, files: &[PathBuf]) -> Vec<String> {
    let link = Regex::new(r"\]\(([^)#\s]+)(?:#[^)]*)?\)").expect("valid regex");
    let mut failures = Vec::new();
    for md in files {
        let text = read(md);
        let dir = md.parent().unwrap_or(root);
        for captures in link.captures_iter(&text) {
            let target = &captures[1];
            if target.starts_with("http://")
                || target.starts_with("https://")
                || target.starts_with("mailto:")
            {
                continue;
            }
            if !dir.join(target).exists() {
                failures.push(format!("broken link in {}: {target}", rel(root, md)));
            }
        }
    }
    failures
}

/// Every page inside a numbered docs directory states its status near the
/// top, so a reader knows whether they hold research, a draft, a decision
/// or a plan.
fn check_status_lines(root: &Path, files: &[PathBuf]) -> Vec<String> {
    let numbered = Regex::new(r"^\d{2}-").expect("valid regex");
    let docs = root.join("docs");
    let mut failures = Vec::new();
    for md in files {
        let Ok(inside) = md.strip_prefix(&docs) else {
            continue;
        };
        let Some(first) = inside.components().next() else {
            continue;
        };
        if !numbered.is_match(&first.as_os_str().to_string_lossy()) {
            continue;
        }
        let has_status = read(md)
            .lines()
            .take(20)
            .any(|line| line.starts_with("Status:"));
        if !has_status {
            failures.push(format!("no Status line near the top of {}", rel(root, md)));
        }
    }
    failures
}

/// Internal product and company names, the name of the retired planning
/// corpus that preceded this repository, and a consumer's festival source
/// stay out of this public repository: the predecessor engine is "the
/// baseline engine", the corpus is not referred to at all, and the source
/// is "a patro printed in Nepal". Every tracked text file is read, not only
/// the Markdown, since a doc comment reaches every binding's generated code.
const FORBIDDEN: &[&str] = &[
    r"(?i)joishi",
    r"(?i)softup",
    r"@jyotisha",
    r"(?i)pramana",
    r"(?i)nepali[ _-]?patro",
];

/// The one file allowed to spell the forbidden terms: this one, which lists them.
const FORBIDDEN_LIST: &str = "xtask/src/main.rs";

/// The forbidden terms as one expression, for a single file's check.
fn forbidden_regex() -> Regex {
    Regex::new(
        &FORBIDDEN
            .iter()
            .map(|p| format!("(?:{p})"))
            .collect::<Vec<_>>()
            .join("|"),
    )
    .expect("valid regex")
}

/// Every text file git tracks, but the forbidden list's own file; the
/// corpus submodule is its own repository and is checked by its own gate.
/// Empty where git cannot list them.
fn tracked_text_files(root: &Path) -> Vec<PathBuf> {
    let Ok(out) = Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(root)
        .output()
    else {
        return Vec::new();
    };
    String::from_utf8_lossy(&out.stdout)
        .split('\0')
        .filter(|path| !path.is_empty() && *path != FORBIDDEN_LIST)
        .map(|path| root.join(path))
        .filter(|path| path.is_file() && fs::read_to_string(path).is_ok())
        .collect()
}

fn check_forbidden(root: &Path, files: &[PathBuf]) -> Vec<String> {
    let compiled: Vec<Regex> = FORBIDDEN
        .iter()
        .map(|pattern| Regex::new(pattern).expect("valid regex"))
        .collect();
    let mut failures = Vec::new();
    for file in files {
        let text = read(file);
        for (pattern, regex) in FORBIDDEN.iter().zip(&compiled) {
            if regex.is_match(&text) {
                failures.push(format!("forbidden term {pattern} in {}", rel(root, file)));
            }
        }
    }
    failures
}

/// The tracker is only useful if it says when it was last true.
fn check_status_tracker(root: &Path) -> Vec<String> {
    let tracker = root.join("docs/STATUS.md");
    if !tracker.is_file() {
        return vec!["docs/STATUS.md is missing".to_string()];
    }
    if !read(&tracker).contains("Last updated:") {
        return vec!["docs/STATUS.md has no 'Last updated:' line".to_string()];
    }
    Vec::new()
}

// ── check-fixtures ─────────────────────────────────────────────────────────

const FIXTURE_SCHEMA: &str = "teistro-conformance/baseline-chart/1";
const MANIFEST_SCHEMA: &str = "teistro-conformance/baseline-manifest/1";
const TOLERANCES_SCHEMA: &str = "teistro-conformance/tolerances/1";
const BODY_ORDER: [&str; 10] = [
    "SUN", "MOON", "MARS", "MERCURY", "JUPITER", "VENUS", "SATURN", "RAHU", "KETU", "LAGNA",
];

/// The golden-vector corpus is only usable if every fixture parses, declares
/// the schema it follows, carries the settings hash of the profile it claims,
/// holds every section it lists, and is listed in the manifest with nothing
/// unlisted beside it. A fixture is also text that reaches the public
/// repository, so it passes the same forbidden-terms rule as the docs.
fn check_fixtures() -> i32 {
    let root = repo_root();
    let base = root.join("fixtures/baseline");
    // The corpus is a submodule (ADR-0022). A checkout without it has an
    // empty `fixtures/`, and every check below would pass over nothing:
    // an absent corpus must not read as a corpus that agrees.
    if !base.is_dir() {
        println!(
            "FAIL  the conformance corpus is not checked out. It is a submodule of\n\
             teispace/teistro-conformance, pinned to a tag; bring it with\n\
             `git submodule update --init`, or clone with `--recurse-submodules`."
        );
        return 1;
    }
    let mut failures = Vec::new();
    let manifest = match parse_json(&base.join("manifest.json")) {
        Ok(value) => value,
        Err(err) => {
            println!("FAIL  {err}");
            return 1;
        }
    };
    if manifest["schema"].as_str() != Some(MANIFEST_SCHEMA) {
        failures.push("manifest schema is not the expected one".to_string());
    }
    let engine_version = manifest["provenance"]["engine_version"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    if engine_version.is_empty() {
        failures.push("manifest has no provenance.engine_version".to_string());
    }
    let listed: Vec<&Value> = manifest["fixtures"]
        .as_array()
        .map_or_else(Vec::new, |a| a.iter().collect());
    if listed.is_empty() {
        failures.push("manifest lists no fixtures".to_string());
    }
    let mut listed_files = Vec::new();
    for entry in &listed {
        let file = entry["file"].as_str().unwrap_or_default();
        let profile = entry["profile"].as_str().unwrap_or_default();
        listed_files.push(file.to_string());
        let profile_hash = manifest["profiles"][profile]["settings_hash"]["value"]
            .as_str()
            .unwrap_or_default();
        let path = base.join(file);
        if !path.is_file() {
            failures.push(format!("manifest lists a missing file: {file}"));
            continue;
        }
        failures.extend(check_fixture_file(
            &path,
            file,
            entry,
            profile_hash,
            &engine_version,
        ));
    }
    for dir in ["charts", "variants"] {
        let Ok(entries) = fs::read_dir(base.join(dir)) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = format!("{dir}/{}", entry.file_name().to_string_lossy());
            if entry.path().extension().is_some_and(|ext| ext == "json")
                && !listed_files.contains(&name)
            {
                failures.push(format!("fixture not listed in the manifest: {name}"));
            }
        }
    }
    let forbidden = forbidden_regex();
    if forbidden.is_match(&read(&base.join("manifest.json"))) {
        failures.push("forbidden term in fixtures/baseline/manifest.json".to_string());
    }
    match parse_json(&root.join("fixtures/tolerances.json")) {
        Ok(value) if value["schema"].as_str() == Some(TOLERANCES_SCHEMA) => {}
        Ok(_) => failures.push("fixtures/tolerances.json has the wrong schema".to_string()),
        Err(err) => failures.push(err),
    }
    for failure in &failures {
        println!("FAIL  {failure}");
    }
    println!(
        "checked {} fixtures: {} failure(s)",
        listed.len(),
        failures.len()
    );
    i32::from(!failures.is_empty())
}

/// The checks on one fixture file; every failure names the file.
fn check_fixture_file(
    path: &Path,
    file: &str,
    entry: &Value,
    profile_hash: &str,
    engine_version: &str,
) -> Vec<String> {
    let mut failures = Vec::new();
    let text = read(path);
    let forbidden = forbidden_regex();
    if forbidden.is_match(&text) {
        failures.push(format!("forbidden term in {file}"));
    }
    let fixture: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(err) => {
            failures.push(format!("{file} is not valid JSON: {err}"));
            return failures;
        }
    };
    if fixture["schema"].as_str() != Some(FIXTURE_SCHEMA) {
        failures.push(format!("{file}: schema is not {FIXTURE_SCHEMA}"));
    }
    if fixture["id"] != entry["id"] {
        failures.push(format!("{file}: id differs from the manifest"));
    }
    let hash = fixture["settings_hash"]["value"]
        .as_str()
        .unwrap_or_default();
    let hex16 = hash.len() == 16 && hash.chars().all(|c| c.is_ascii_hexdigit());
    if !hex16 {
        failures.push(format!(
            "{file}: settings_hash.value is not 16 hex characters"
        ));
    }
    if hash != profile_hash || entry["settings_hash"].as_str() != Some(hash) {
        failures.push(format!(
            "{file}: settings hash disagrees with the manifest profile"
        ));
    }
    if fixture["provenance"]["engine_version"].as_str() != Some(engine_version) {
        failures.push(format!(
            "{file}: provenance.engine_version differs from the manifest"
        ));
    }
    let jd = fixture["input"]["resolved"]["jd_ut"]
        .as_f64()
        .unwrap_or(f64::NAN);
    if !(jd.is_finite() && jd > 0.0) {
        failures.push(format!(
            "{file}: input.resolved.jd_ut is not a positive number"
        ));
    }
    match fixture["sections"].as_array() {
        Some(sections) if !sections.is_empty() => {
            for section in sections {
                let name = section.as_str().unwrap_or_default();
                if !fixture[name].is_object() {
                    failures.push(format!("{file}: listed section `{name}` is missing"));
                }
            }
        }
        _ => failures.push(format!("{file}: no sections listed")),
    }
    // The JSON map sorts its keys, so the check is on the set of bodies; the
    // exporter writes them in canonical order and the harness reads by key.
    if let Some(bodies) = fixture["positions"]["bodies"].as_object() {
        let mut keys: Vec<&str> = bodies.keys().map(String::as_str).collect();
        keys.sort_unstable();
        let mut expected = BODY_ORDER.to_vec();
        expected.sort_unstable();
        if keys != expected {
            failures.push(format!(
                "{file}: positions.bodies are not exactly the ten bodies"
            ));
        }
    }
    failures
}

fn parse_json(path: &Path) -> Result<Value, String> {
    let text =
        fs::read_to_string(path).map_err(|err| format!("cannot read {}: {err}", path.display()))?;
    serde_json::from_str(&text)
        .map_err(|err| format!("{} is not valid JSON: {err}", path.display()))
}

// ── check-dco ──────────────────────────────────────────────────────────────

/// Every commit in `base..head` carries a `Signed-off-by` line, which is
/// what certifies the Developer Certificate of Origin.
fn check_dco(base: &str, head: &str) -> i32 {
    let signoff = Regex::new(r"(?m)^Signed-off-by: .+ <.+@.+>$").expect("valid regex");
    let range = format!("{base}..{head}");
    let Some(listing) = git(&["rev-list", &range]) else {
        return 2;
    };
    let mut missing = 0;
    for sha in listing.lines().map(str::trim).filter(|sha| !sha.is_empty()) {
        let Some(body) = git(&["show", "-s", "--format=%B", sha]) else {
            return 2;
        };
        if !signoff.is_match(&body) {
            let subject = body.lines().next().unwrap_or("");
            println!("missing sign-off: {sha} {subject}");
            missing += 1;
        }
    }
    println!("checked commits in {range}: {missing} missing sign-off");
    i32::from(missing != 0)
}

/// Runs `git` with the given arguments and returns its standard output, or
/// `None` after printing why it could not.
fn git(args: &[&str]) -> Option<String> {
    match Command::new("git").args(args).output() {
        Ok(output) if output.status.success() => {
            Some(String::from_utf8_lossy(&output.stdout).into_owned())
        }
        Ok(output) => {
            eprintln!(
                "git {} failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            );
            None
        }
        Err(err) => {
            eprintln!("cannot run git: {err}");
            None
        }
    }
}
