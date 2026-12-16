# Working rules: the maintainer's decisions and the lessons behind the gates

Status: `accepted`, 2026-12-16. These are the standing decisions and the lessons the
project's first maintainer and assistant earned between September and December 2026.
Until now they lived in the assistant's notes, outside the repository. They are written
here so the team inherits them. Each lesson is one line. The incident it came from is in
the commit history and in `STATUS.md`'s session log.

## 1. Standing decisions

| decision | what it means in practice |
|---|---|
| **Nepal first** (2026-11-14) | Finish Nepal (SR-145, the patro's particulars, Nepali text) before any more India state packs. Rajasthan is parked for this reason (#544). |
| **Nepal's particulars** (2026-09-30) | Malamasa, kshaya months and the patro's "minor" rules are first-class. Research them; do not approximate them. |
| **Three reckonings** (2026-11-17) | Drik (the built-in series or Teimeris), Surya Siddhanta and Ketaki (`03-design/ketaki.md`, `03-design/reckonings.md`). |
| **No dead ends** (2026-09-08, restated 2026-11-14) | A sensible default, with every knob reachable by astrologers and researchers. A consumer can reach and configure everything, including an engine's own calls. |
| **The ephemeris is plugged in** (2026-09-11) | A real engine (Teimeris) serves about 98% of uses, like a mail transport; the built-in series is the fallback. |
| **Quality and developer experience** (2026-09-05) | Type safe, DRY, no repetition, clean, idiomatic in every binding. The SDK must be the best to use, not only correct. |
| **Complete, then harden** (2026-10-13) | Features first; system tests, benchmarks and leak checks per binding come in the hardening pass (#545). |
| **No publishing** (2026-10-11, revised 2026-11-11) | No package goes to any registry (npm, pub.dev, PyPI, Maven, crates.io, MCP registries) without the maintainer's approval. Signed `v*` tags and GitHub releases are allowed. |
| **Owner, not drafter** (2026-11-10) | Text in hi, sa and ne is finalised by us, not shipped as drafts. A blocked row is researched, not left for someone else. |
| **Keep `main` current** (2026-10-31) | Merge promptly. Delete merged branches locally and on GitHub. Keep sibling pins in step: teigeodata, Teimeris, the conformance tag and the consumer's pins (2026-11-13). |
| **Tithipatra builds the wasm from source** | The consumer compiles the vendored SDK with its own cargo features, so every size lever must be a cargo feature. A façade feature is a family (an optional crate) or a locale or text switch, never a sub-feature hidden inside `full`. |
| **Confidential material** | The committee's printed panchanga stays private, and so do the published calendars measured against it. Publish their agreement in aggregate only, and never name the calendars in the repository. Translations still in copyright are cited and paraphrased (`CLEAN_ROOM.md`). Teimeris is a private repository; ask the maintainer before moving any of its code or data into a public one. |
| **Contact** | support@teispace.com for security, conduct and everything else. |

## 2. How work lands

- **Design page before code.** Falsify first (measure what the options all assume), then
  write the design page, then build. Check whether a request is already built before
  designing it: grep the crates for its subject.
- **Batch, don't chain.** Fold ready changes into one branch, regenerate once
  (`regen.yml`), and let one CI run cover the batch. GitHub CI is free on this public
  repository, so let it run there.
- **Verify is nightly on `main` only.** Dispatch `verify.yml` on any branch that touches the
  bindings, the C boundary, sizes or generated pages. A red job hides the next one: jobs
  stop at their first failure, so expect a second round.
- **Sizes come from CI.** `sizes.json` and the wasm budgets move only through
  `cargo xtask sizes --from <verify run's artefacts> --why`. A verify that is red on `sizes`
  alone carries its own fix: commit that run's `sizes-record` unchanged and do not dispatch
  again. Check that the run's `head_sha` is your commit, and that no platform's artefact
  is missing, before recording.
- **Read the CI step's duration before merging.** A new measured pass can be correct and
  still turn a 43-second step into 33 minutes.
- **Rebase merges rewrite SHAs.** After merging the bottom of a stack, restack the next
  pull request. Retarget a stacked pull request to `main` *before* deleting its base, since
  `--delete-branch` closes it for good.
- **Run the workflow, not a list.** Local checks follow `fast-check.yml`'s own steps in its
  order (fmt first). Never pipe clippy or a check through `head`: count the findings.
- **After changing a shared method,** grep its callers and run their test targets. After
  changing the C boundary, the IDL, the façade or `i18n/`, run every generated-page check.
- **An ABI bump has hand pins**: the Node, Python, Dart and Java tests and the packaging
  constants all carry the number.
- **A rename reaches doc links.** Javadoc `{@link}`s and feature-gated tests broke ten verify
  jobs once.
- **A release-only gate fails after the tag.** Anything `release.yml` checks must also run
  on pull requests.
- **A new worktree has an empty `fixtures/`.** Run `git submodule update --init` in it.
- **Builds are heavy.** `target/` passes 50 GB. Run one heavy job at a time, and give each
  worktree its own target directory: a shared one reuses another tree's crates.

## 3. Measuring and gating

- **A prose claim is the part that rots.** Every count, coverage or size claim comes from a
  generated page, never from a sentence.
- **A zero is a question.** A measured zero must say what it counted.
- **An ordinal must say what it counts**: an age or an index, pinned by a test.
- **Break it to find the gate.** To learn what is gated, break every candidate and run the
  whole sweep.
- **Count attempts, not reports**, in a gate that aggregates sub-runs.
- **A relative gate needs an absolute floor** (callgrind noise on tiny entry points).
- **A bench section is its own baseline**: each scenario is compared with itself on the
  base commit.
- **A split moves untouched code.** A callgrind change with no code change in that crate is
  usually codegen-unit placement; an `#[inline]` fixes it.
- **Coverage quirks**: `llvm-cov` runs no doctests, counts a generic once per type, misses a
  `const fn` used only by const tables, and keeps one record per exported symbol. A branch
  only a proptest reaches does not hold a floor.
- **Measure what ships**: compressed bytes for downloads, stripped libraries for mobile
  slices.
- **Count the cost the resource pays**: instants evaluated, not requests. Time the setup a
  call repeats. A sweep is not always dense, so size caches to the real access pattern.
- **RSS cannot show a leak** on macOS. Read allocator counters. A leak gate must first prove
  that its counter sees a known allocation, and its planted control leak must fail.
- **Settle until quiet**: leak tests read until two reads agree; they never sleep a fixed
  time.
- **A bit contract is a libm contract.** Exact-hex replays hold only on the recorder's libm
  (Android's Bionic differs by one ulp).

## 4. Rules from texts and prints

- **Encode the clause, not its summary.** Keep the qualifiers ("only", "more than a ghati").
  A must bars; a should weighs.
- **Take the acceptance value from the source's worked example.** Recast a vague
  definition against the author's dated figures.
- **A table may be a rule.** Look for the generator before transcribing; a table whose cells
  must be symmetric checks itself.
- **One text does not settle a dispute.** Read the other nibandha before dropping a rule.
  A rule relayed "unchecked against published calendars" is a hypothesis.
- **A printed day follows the printer's sky.** Measure Nepal's print over the committee's
  own sky (Surya Siddhanta plus bija), not drik. One page can mix skies: the lagna table and
  the side column differ from the Sun and Moon. A civil label (ritu, month) changes on the
  civil day the calendar places it.
- **Match the reference's sunrise** (refracted upper limb) before calling an offset an
  error.
- **A blanket reading hides an exception.** Score a transform only where it changes the
  answer, over every year.
- **A verse the sky forbids is a misreading.** Nodes are opposite, and Mercury and Venus
  stay near the Sun. Test rule tables on skies that can happen.
- **Catalogued is not computed, and not named.** A catalogue member is a key, not a
  promise that it is computed or translated.
- **A borrowed rule moves its borrowers.** India's state packs take Nepal's rules, so a
  Nepal change moves them too.

## 5. Code traps met

- **A swallowed error is a value.** Never map an error to a default.
- **A fall-through is an answer.** A guard that skips a rule answers with what is left.
- **A third state breaks a negation.** Audit every `!is_x` when a verdict gains a middle
  state.
- **A spread copy inherits new fields.** Avoid `..x.clone()` for records that grow.
- **serde**: a struct reads from a JSON array, so `[]` became an all-default record;
  `flatten` loses the field's path in errors; a generated key's spelling is tested against
  serde, never inferred.
- **A list merges silently.** Two branches growing one `[T; N]`, or two enums' last values,
  merge cleanly and fail to compile or to parse.
- **An error carries its record.** A binding never classifies an exception from shared
  last-error state.
- **Cold refusal, one branch.** A check on an inlined path stays one branch, with its
  refusal in a cold helper.
- **Platform type checks**: mypy reads its own platform's typeshed, and `#[expect]` on a
  pointer-width lint is per target.
- **A file list goes in an argfile**, because of Windows's 32,767-character command line.
- **Shell**: quote heredoc delimiters (`<<'EOF'`), brace variables before a colon in zsh,
  and run sweep scripts under bash.

## 6. Sources (public domain or free)

Rank 1 is the text itself, rank 2 a worked modern exposition, and rank 3 software, used
only as a black box under `CLEAN_ROOM.md`.

| subject | source |
|---|---|
| Nepal's vrata and festival rules | *Dharmasindhu* (1888) and *Nirnayasindhu*; both are free online. The OCR keeps page numbers in garbled running headers, so cite from them. |
| Jataka Parijata | V. Subrahmanya Sastri's 1932 translation (Internet Archive). |
| South Indian matching | *Kalaprakasika* (Iyer, 1917), ch. XIII. |
| Kuja dosha | *Manasagari*, jāyābhāva v. 4 (1904 pothi, archive.org). |
| Shadbala and Bhava bala | B. V. Raman, *Graha and Bhava Balas* (rank 2): every component worked on one horoscope. |
| Tajika and Varshaphala | K. S. Charak, *A Textbook of Varshaphala* (rank 2). |
| Firdaria | al-Biruni, *Book of Instruction* (Wright, 1934). |
| Hellenistic | Vettius Valens, Riley's free translation. |
| Western aspects and orbs | Leo, *How to Judge a Nativity* (1928). |
| Rank-3 values | PyJHora, run as a black box (`CLEAN_ROOM.md`). |

## 7. What is not in the repository

These are in the private repository `teispace/teistro-private`, never in a public one:

- the committee's printed panchanga as a measured corpus (private, used for aggregate
  agreement only);
- where to download the JPL DE440 file used for the limb-time oracle, with its checksum (the
  file itself is public and too large to store);
- the unpublished conformance-corpus exports, as a git bundle;
- the gate scripts and their working log, the research notes and downloads, and the
  assistant's memory notes.

The maintainer's purchased in-copyright translations are printed books; ask the maintainer
when a citation needs one.
