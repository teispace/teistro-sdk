# Pipelines

Status: `built`, 2026-09-06.

Six workflows, and one rule that decides which of them a change waits
for: **the fast check runs on every push and needs the Rust toolchain and
nothing else** (ADR-0014). Everything that needs a C compiler, a Node, a
Dart, or a machine for each platform runs on a schedule or before a release, because a
contributor should see red within minutes and a nightly that is always
red teaches people to ignore it.

| workflow | when | what it proves |
|---|---|---|
| [`fast-check`](../../.github/workflows/fast-check.yml) | every push to `main`, every pull request | format, lint, the dependency policy, the workspace's tests, and every gate one toolchain can run; on a pull request, that every commit is signed off |
| [`verify`](../../.github/workflows/verify.yml) | nightly, on demand, and inside every release | the bindings on every platform: the C header against a C compiler, the Node and Dart bindings against the real library, the two against each other, and the packages installed into throwaway projects and run |
| [`hash-matrix`](../../.github/workflows/hash-matrix.yml) | nightly, on demand | the same source computes the same numbers on another architecture, value by value |
| [`release`](../../.github/workflows/release.yml) | a `v*` tag, or a dispatch that publishes nothing | every platform built, merged, staged and published |
| [`docs`](../../.github/workflows/docs.yml) | every push to `main`, a pull request touching the site, a tag | the site builds and renders every generated reference page; a tag publishes it |
| [`benchmarks`](../../.github/workflows/benchmarks.yml) | every pull request, on demand | the instruction count of every section of the fixed scenario, against the base commit measured in the same job; with `packs=true`, only the time a day and a month take from the packs, against a tag |
| [`regen`](../../.github/workflows/regen.yml) | on demand | nothing: it regenerates a branch's generated files and measured pages and hands them back as one patch |

## The fast check

Format, `clippy -D warnings`, `cargo deny check`, `cargo vet --locked`,
`cargo test --workspace`, and then every gate in `xtask`:

`check-docs`, `check-fixtures`, `check-catalogue`, `check-calendars`,
`check-time`, `check-accuracy`, `check-intl`, `check-ffi`, `check-lints`,
`check-versions`.

It runs as parallel jobs. `lint` runs the format and the lints,
`checks` the dependency policy and the documentation beside it, and
`tests` the workspace's tests in four shards: `sdk` (the façade's suite,
280 s of one binary), `boundary` (the MCP server, the C boundary and the
façade's doctests), `kernel` (the workspace less those packages, so a new
package is tested without an edit, under nextest, which runs the test
binaries at once) and `kernel doctests` (the same packages' doctests,
which were a third of `kernel` on 2026-12-19). One job ran all 275 test
binaries one after another, 14 minutes after a 3-minute build
(2026-11-24). `families` builds
the façade, the boundary, its tests and the wasm module with no module
family, which is the wasm `panchanga` profile. It runs the family test
there, and again with the chart area alone, where each family read off a
chart is refused and writes its sections empty
(`03-design/wasm-profiles.md`). The measured pages are split across
five `pages` shards. Each shard holds a fifth
of the pages by their median time on CI (4.5 to 7.2 minutes each on main's run of
2026-12-20, after #552 cut the pages' xtask cost), so the run takes about as
long as its slowest job rather than the sum of all of them, which was
27 minutes in one job on 2026-10-08. The job branch protection requires
is still called `fast-check`: it runs once every other job has finished
and passes only if all of them passed. A new page goes into the
shortest shard.

A step that fails does not stop the steps after it: each job builds what
its steps share once, and every step after runs unless the run was
cancelled or that build failed, so one run names every failing gate
rather than the first (a fix used to take a round per gate). That build
is [`.github/actions/xtask`](../../.github/actions/xtask/action.yml): it
builds `xtask` once and puts a `cargo` first on the path that runs
`cargo xtask ...` as the built binary. `cargo xtask` is `cargo run`,
which checks the whole graph before each call, and on run 50537692573 a
page step cost 25 to 30 s of that whatever the page: about 49 of the five
shards' 78 minutes. The steps still spell `cargo xtask check-...`, which
is what the `gate-has-a-runner` lint reads. A push to
a pull request cancels the run of its previous head, whose answer no
longer counts; main's runs are each kept, since they seed the caches.

Each one exists because of a failure that is easy to make and invisible to
a reader; the comment on the task names that failure. The newest,
`check-versions`, holds the workspace, both package manifests, the
platform packages and the API description to one version, because a
release where they disagree ships a library that refuses its own generated
types at load time.

## Verify

The gates that need another toolchain, on every platform the SDK ships
for: `check-c`, `check-node`, `check-dart`, `check-parity` and
`check-package`. The matrix is the one in
[`02-build-matrix.md`](02-build-matrix.md), which is generated from the
same table the packager builds from — a platform is added by adding a row
in `xtask/src/platform.rs`, and the workflow's matrix is that table
written out.

A missing toolchain skips its own gate and says so, so a contributor
without Dart can still run the Node gate. **In verify and in a release a
skip fails.** Both set `TEISTRO_STRICT`, and every gate counts the parts
it skipped and fails at the end when any were (`xtask/src/skip.rs`). A
runner that lost its Python goes red; it no longer reports green having
checked nothing of Python. Three skips are excused by design, each
saying why at the point where it is made:

- the wasm runner, which one row of the matrix builds and compares;
- the Teimeris adapter's package, which is built in its own repository;
- the Windows static library under MinGW, the gap
  [`02-build-matrix.md`](02-build-matrix.md) admits.

The release calls verify (`workflow_call`), and its `publish` job waits
for it. Before this, verify ran on the tag as a workflow of its own, so a
release could publish while verify was still red.

## The hash matrix

Described in the [README](README.md) and measured in
[`05-testing/01-quality-bar.md`](../05-testing/01-quality-bar.md). It is
the determinism criterion, not a build gate: the two Linux architectures
must agree value for value, and macOS is reported against them because
its maths library rounds differently in the last place.

## Benchmarks

`cargo xtask bench` runs `teistro-scenario` — the same fixed scenario the
hash matrix hashes — under callgrind, once per section and once doing
nothing at all, and reports the difference as what that section costs.
`compare-bench` compares two such runs: above 3% is a failure, above 1% a
line worth reading.

Nothing is timed. Wall-clock time on a shared runner moves further with a
neighbouring job than with most changes, so a wall-clock gate either
passes everything or fails at random; an instruction count barely moves —
the first run against a base commit put every section within 0.00%, a few
parts in a million — which is what makes a 1% threshold mean anything. The
comparison is against the pull request's own base commit, measured in the
same job on the same machine, because an instruction count belongs to a
compiler and a target as much as to the source — a number checked into
the repository would go stale the next time the toolchain moved.

The scenario lives in `crates/scenario` rather than in either gate, so
the benchmarks cannot measure a path the determinism matrix never checked
and the matrix cannot check a path nobody benchmarks.

## Docs

The site and its generated reference, described in
[`05-docs-deploy.md`](05-docs-deploy.md). It is published on a tag alone,
so the site a reader lands on is the site of the version they are reading
about.

## Regen

A dispatch on a branch (`gh workflow run regen.yml --ref <branch>`)
runs every generator once, then fast-check's own `check-*` list in four
shards over the generators' tree: a check that fails naming the
generator it compares against ("differs from what `cargo xtask X`
produces") is regenerated with it and checked again. The shards' patches
and the generators' merge into one artifact, `regen`, which the author
reads and applies (`git apply --3way regen.patch`); nothing is pushed.
It is a full regeneration in about the time of fast-check's longest
pages shard, on runners rather than the author's machine. The checks
that measure CI itself (coverage, mutants, sizes, costs, the sign-off)
are not swept: their records come from a CI run's artifacts.

## Release

Five jobs and the verify matrix it calls, described in
[`03-release-process.md`](03-release-process.md).
Every step is `cargo xtask ...`, so the release that runs on a runner is
the release that runs on a laptop; the workflow is the schedule and the
credentials, and nothing else.

## Cost

CI on a public repository costs nothing in money and something in
patience, which is the budget being spent. The fast check is minutes; the
nightly matrix is a machine a platform and runs while nobody is waiting; the
release matrix runs when a tag is pushed. Nothing runs the full matrix on
a pull request, and nothing publishes without a tag.
