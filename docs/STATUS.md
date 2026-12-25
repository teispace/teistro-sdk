# Status

The living tracker. Read this first in any session; update it before ending one. It says what is
done, what comes next, and how to resume from a fresh clone.

**Last updated:** 2026-12-25.

The tracker's history (the handovers, the "Done" list and the session log up to the last candidate)
is in [its version at v1.0.0-rc.19](https://github.com/teispace/teistro-sdk/blob/v1.0.0-rc.19/docs/STATUS.md).
A page that names a numbered session means that version.

## Where it stands

**v1.0.0-rc.19 is the last release candidate** (2026-12-24, `aa3c7e8db`). The next tag is
**1.0.0**. A finding is fixed on `main` and goes into 1.0.0; a larger request goes to milestone v1.1.
`main` holds rc.19 plus what `CHANGELOG.md` lists under "Unreleased", which moves no number.

The checklist is [#545](https://github.com/teispace/teistro-sdk/issues/545). Done on it:
- **The baseline check** (2026-12-25): 889 files and 1,723,161 values exported again from the engine's
  current version, and no calculated value moved. The application's own switch follows 1.0.0
  ([`baseline-migration.md`](09-guidelines/baseline-migration.md)).
- **The Teimeris gate against rc.19** (2026-12-25): every step passed. It runs once more on the
  release commit.
- **The open requests**: what is not in rc.19 is in milestone v1.1, except [#589](https://github.com/teispace/teistro-sdk/issues/589), which waits for
  the consumer to measure the size the `documents` switch saves.

## What is left before 1.0.0

1. **The outside reviews** (the maintainer, astrologers, the consuming application) are running. A
   wrong answer comes first: reproduce it, find the source, fix it with a test. Nothing is tagged
   until the maintainer says they are finished.
2. **The weekly runs green**: dispatch `mutants.yml` and `fuzz.yml` on `main` and read them. The nine
   mutants that survived on 2026-12-20 have tests since, and the `mcp` target has a time limit that
   fits its longest request.
3. **The release**, by [`03-release-process.md`](06-cicd/03-release-process.md):
   - branch from `main`; rename the changelog's "Unreleased" to 1.0.0 and give it a summary;
   - change the stage text in `README.md`, `site/content/docs/index.mdx` and this page;
   - `gh workflow run regen.yml --ref <branch> -f version=1.0.0`, and commit its patch;
   - `gh workflow run verify.yml --ref <branch>`. When it has finished, rehearse with
     `gh workflow run release.yml --ref <branch>`, which publishes nothing. Not both at once: the
     rehearsal runs verify itself, and GitHub cancels the first of the two;
   - merge, run `.github/actions/verified/verified.sh HEAD`, then push the signed `v1.0.0` tag.
4. **Teimeris re-pinned** on the release commit and its gate run on a developer's machine
   ([`adapter-gate.md`](06-cicd/adapter-gate.md)). Its adapter can then take `teistro-core` with
   `default-features = false`: the kit fix that needs is on `main`.
5. **Registries only on the maintainer's approval.** The GitHub release carries every package
   meanwhile.

## After 1.0.0: v1.1

Begun as soon as 1.0.0 is pushed: [#537](https://github.com/teispace/teistro-sdk/issues/537) and [#538](https://github.com/teispace/teistro-sdk/issues/538) (the rest of Nepal's festivals),
[#543](https://github.com/teispace/teistro-sdk/issues/543) (Ketaki), [#544](https://github.com/teispace/teistro-sdk/issues/544) (Rajasthan's holidays, on the branch `parked/india-rajasthan`),
[#588](https://github.com/teispace/teistro-sdk/issues/588) (a low-end Android recording), [#539](https://github.com/teispace/teistro-sdk/issues/539) and [#541](https://github.com/teispace/teistro-sdk/issues/541) (the speed targets not yet met).
The baseline application's switch to the SDK runs beside them.

## How to resume

**Open with the maintainer:** Q43 (whether a hosted API may serve Teimeris's output); see
[`QUESTIONS.md`](QUESTIONS.md).

1. Clone with the corpus: `git clone --recurse-submodules git@github.com:teispace/teistro-sdk.git`.
   `rustup` reads the toolchain from `rust-toolchain.toml`.
2. Read [`09-working-rules.md`](09-guidelines/09-working-rules.md) (the standing decisions and the
   lessons behind the gates), then the open issues, then the roadmap's
   [v1.0 section](07-roadmap/00-roadmap.md).
3. Work on a branch and open a pull request. Commits need `git commit -s`. `fast-check` and `dco` must
   pass. Merge with `gh pr merge N --rebase --match-head-commit SHA`.
4. Generated files come from `gh workflow run regen.yml --ref <branch>`, not by hand. A change that
   reaches the bindings, the C boundary or the sizes gets `verify.yml` on its branch. If only `sizes`
   is red, commit that run's `sizes-record` and do not dispatch again.
5. A new crux takes the next number in `01-research/feature-universe/19-verification-cruxes.md`: **C2456**.

**The gates are not listed here**, since a list goes stale. The authority is
[`fast-check.yml`](../.github/workflows/fast-check.yml), on every push, and
[`verify.yml`](../.github/workflows/verify.yml), nightly on `main` and on demand. To run the first locally:

```sh
grep -o 'cargo xtask check-[a-z-]*' .github/workflows/fast-check.yml |
  sed 's/cargo xtask //' | while read g; do cargo xtask "$g" || echo "FAIL $g"; done
```

A local build is heavy: `target/` can pass 50 GB. Run one at a time and clear it afterwards.

**Outside this repository.** The private repository `teispace/teistro-private` holds what must not be
public or is not code: research notes and sources, the committee's private corpus, the maintainer's
local scripts and working notes. Its README is the map, with the commands and checksums to fetch the
large public data (JPL's DE440, DE406 and DE441, the Swiss Ephemeris files) when a task needs it. Nothing here depends on it. The committee's print and the calendars measured against it are
never published or named; their agreement is published in aggregate only.

## What is built

`ls crates/` is the authority; a lint holds this table to it.

| crate | what it is |
|---|---|
| `core` | settings and profiles, the catalogue, the exact angle, the envelope |
| `port-ephemeris` | the provider port, the test provider, the vtable |
| `astro` | the ERFA ports, precession, the ayanamsha catalogue, 22 house systems, rise and set, crossings, the phenomena, the star table |
| `siddhanta` | the Surya Siddhanta as a provider |
| `time`, `port-timezone` | the scales, Delta T, the zones, the ghati and the hora, the local day |
| `port-geo` | the geo port: a place's IANA zone, ground height and ISO 3166 admin codes from a provider, and the table provider (`03-design/geo-port.md`, SR-87) |
| `panchanga` | the almanac of one day at one place: the limbs as spans, the periods as divisions of the arcs, the month, the omens and the Moon's and Sun's day |
| `vargas` | the divisional charts: one evaluator, twenty-one rows, arbitrary D-N, the mixed axis, vargottama and the change search |
| `state` | what a graha is: the dignity ladder, the three friendships, combustion under two cited orb tables, the ages, the war, the avasthas it can decide and the six it will not |
| `aspect` | which bodies reach which: the graha drishti, the Jaimini rashi drishti, the conjunction, and the orb engine `tajika` will take |
| `points` | points that behave like bodies: the five the Sun casts, Gulika and Mandi off the day's eighths, the special lagnas and the Yogi points |
| `houses` | which house under which reading: the system a module uses, the twelve bhavas with their lords and kinds, and the degeneracy outcome |
| `serial` | the canonical form: the seal that computes its own hash, a number grammar with no exponent, and the chart document |
| `calendar` | Gregorian, Julian, mixed, ISO week, Bikram Sambat, the drik and classical solar models |
| `chart` | **the chart foundation** (`day`, `bhava`, `zodiac`, `foundation`), 37 tests |
| `intl` | the locale engine, the CLI, the packs |
| `idl`, `ffi` | the API description and the one C ABI |
| `ephemeris-builtin` | the built-in analytic ephemeris at three tiers: the published planetary and lunar series, so a chart computes with no data files and no network |
| `geometry` | layouts as cited data rows, and a chart placed in one |
| `render-svg` | the optional first-party renderer: a placed chart, its labels and a theme to a byte-stable SVG |
| `strength` | the Ashtakavarga, the Vimshopaka and the Shadbala |
| `dasha` | systems as rows over a kernel, the balance at birth, and the period tree read without materialising it |
| `rules` | the rules kernel: a condition language over a chart, evaluated to presences with their participants, with cancellation, severity and the longevity readings |
| `interpret` | **the composers**: a chart's answers as a narrative plan of message keys and slots, ten of them |
| `tajika` | the annual chart: the Sun's return to where it stood at birth, in the chart's own zodiac, with the tropical and mean readings named as the rivals they are; the **Muntha**, the birth lagna progressed one sign per completed year, with its lord; the five **office-bearers** of a year; the **Panchavargiya bala**, exact in sub-sub units; the **lord of the year** chosen among them; and the **Tajika aspects** with their deeptamsha orbs, Ithasala and Ishrafa |
| `hellenistic` | the terms of the signs (the Egyptian and the two printings of Ptolemy's own as tables, the Chaldean as *Tetrabiblos* I.XXIII's rule by sect, and a consumer's own table refused by sign) and a planet's **essential dignities** as flags — house, exaltation, triplicity by a named scheme, term, face, detriment, fall — with Lilly's scores a separate value; no ephemeris, no chart, no instant |
| `western` | the measures of progressions and directions: a `Progression` is a `Rate` (a day for a year, for a synodic month, a month for a year, or any spans) and a `YearMeasure` (tropical, Julian, or Leo's rule by sidereal time at noon in closed form), answered both ways by `sky_at` and `life_at`; `ArcMeasure` turns Ptolemy's and Naibod's arcs into years and back. Held to Leo's *The Progressed Horoscope* (`western-progressions.md`, C236–C238) |
| `matching` | two births compared through the Moon of each: a `Native` is her nakshatra, pada, sign and navamsha, and `ashta_koota` reads *Muhurta Chintamani*'s eight kootas worth 36 with *Daivajna-manohara*'s points, each koota reporting what it read and Bhakoot's five exceptions as clauses; no ephemeris, no chart, no instant (`matching.md`, C259–C266) |
| `numerology` | a name and a civil date read under Balliett's letter cycle and Cheiro's Chaldean table, every reduction kept step by step, with the baseline engine's readings as `BASELINE` values of the same rules |
| `lalkitab` | Lal Kitab's computable parts from the 1952 edition, cited by page: a teva as whole-sign houses from the lagna, each planet's dignities, owners, sleep and kayam, aspects forward only and the yog drishti rule, masnui pairs, the nine debts, the teva's flags, the 35-year cycle from the general or a reader's start, and the annual teva from a list the reader supplies, checked as permutations and Latin squares; no ephemeris, no chart, no instant (`lalkitab.md`, LK-C1–LK-C12) |
| `pakshi` | Pancha Pakshi from Agastya's verses and Ayyar's tables: the five birds' activities by yama as one rule held to every printed cell, the sub-periods by Agastya's lengths or Pulippani's per half, the death birds, the directed relations and the native's bird from the birth star; a `Day` is its sunrise, sunset and next sunrise, weekday and paksha, so no ephemeris (`pakshi.md`, P1–P11) |
| `research` | the statistics under a study of chart batches, with no sky: permutation tests of a chart-by-predicate matrix under a seeded, versioned shuffle (SplitMix64 per permutation, Fisher–Yates with Lemire), within strata, at any thread count to the same bits; p-values with Clopper–Pearson intervals, max-T, Holm, Bonferroni, BH and BY, effect sizes with their intervals |
| `remedies` | a lagna's functional natures after *Laghu Parashari* and BPHS ch. 13, every clause with its verse, and each graha's graha-śānti from BPHS ch. 84 and *Yājñavalkya*, the baseline engine's reading as a `BASELINE` scheme |
| `rashifal` | one period read for each of the twelve signs: Phaladeepika ch. 26's gochar from each, Saturn's standing through the Sade Sati kernel, and the period's ingresses and stations counted from each; the baseline engine's 0–100 score as a `BASELINE` reading |
| `prashna` | a query chart read as *Shatpanchashika* prints it: the verdict as clauses for or against with I.4's three outcomes, change by the lagna's modality, timing from the strongest graha's house (II.14–15) or V.5 or II.17, and the person an unspoken question is about (VII.7–8); the baseline engine's timing as an unsourced `BASELINE` rule |
| `gochar` | the transits read from the natal Moon (Phaladeepika ch. 26): each graha's good houses, its vedha house and **which grahas obstruct it** after the verses' mutual exemptions, the verdict, and the decanate where a transit bears fruit; the nodes' vedha and whether they obstruct are settings; the transit hit list's events; and **Sade Sati** with Saturn's smaller spells, each period whole and a retrograde re-entry kept in it by the circuit it belongs to |
| `kp` | Krishnamurti Paddhati: the sign, star, sub and deeper lords of any longitude found **exactly** in integers, each level with the arc it spans, and the 249 horary numbers generated by the Reader's rule and held to its printed rows |
| `muhurta` | an elected time judged clause by clause (Raman's *Muhurtha*): a day's rejected limbs, vara and special yogas as intervals, **Tarabala** and **Chandrabala** against a native, an instant's Mahadoshas and neutralisations from the lagna and the grahas' houses, the **windows** a day is cut into wherever a clause can change (the lagna's navamsa found by search, the lagna tyajya), the **season**'s blackouts (adhika, Chaturmas, Pitru paksha, Kharmas, sankranti, Guru and Shukra asta), and an activity's **rules** as data — graded limbs with a rite's chapter over the general shuddhi, months, lagnas, padas, bars — with Raman's marriage with Raman's one value and the Chandrabala table the caller's (crux C160), and the **search** over them — the season closing whole days by name, the best days cut and every window judged and ranked (`Ranking::Texts`, or the baseline engine's weights as `Ranking::Baseline`, C162) |
| `rectification` | the parts of a birth window the verses that test a birth time leave standing: runs cut at every clause edge, the purifier of BPHS ch. 2 vv. 67–78 first, each crux a knob |
| `sdk` | **the Rust consumer surface**: one context over the areas, with a reason attached to every number |
| `mcp` | `teistro-mcp`, the SDK as Model Context Protocol tools over stdio: dual-era (2026-07-28 stateless, 2025-11-25 after `initialize`), each tool a record the façade reads, every answer the envelope (`mcp-server.md`) |
| `ephemeris-kit` | the provider conformance kit |
| `scenario` | the fixed scenario the hash matrix and the benchmarks share |
| `test-allocator` | the counting allocator |
| `test-adapter` | the analytic test provider as a loadable adapter, so every push opens a real shared library |

The adapters under `adapters/` are outside the workspace and need their engines locally
([`adapters/README.md`](../adapters/README.md)).

## Next

Small items beside the issues, each with what it waits on.

1. **The horizon.** The dip of a raised horizon waits for a consumer who asks
   ([`horizon-atmosphere.md`](03-design/horizon-atmosphere.md)).
2. **Eight dasha systems** are blocked on a source text
   ([`dasha-coverage-measured.md`](03-design/dasha-coverage-measured.md)), and the cruxes C6 and C2 on
   the years and tables BPHS does not give.
3. **The corpus's next release, 0.13.0**, with the second baseline export (aspects, Jaimini, KP and
   milan): it waits on the maintainer's yes to publish. The branches are bundled in
   `teispace/teistro-private`, and `tests/baseline.rs` in `aspect`, `kp` and `matching` skips until
   the pin carries them.
4. **Edge runtimes no check runs**: Deno Deploy, Netlify's and Vercel's deployed edge functions are not
   claimed ([`wasm-binding.md`](03-design/wasm-binding.md)).
5. **Waiting on people**: native sign-off of the Nepali and Hindi texts; readers of Tamil and Urdu for
   pakshi's and Lal Kitab's last steps; JPL's permission for the Horizons recording; and, for the
   maintainer, the Maven Central namespace, the release PGP key and each registry's credential.

## Decided (all on 2026-09-04 unless dated)

Rust core with a C ABI. Generated bindings with a parity gate, generator
chosen by spike. v1.0 is the whole feature universe: Western and Hellenistic
moved out of v1.x into Phase 7 on 2026-09-10 (ADR-0025, revising Q4),
the maintainer accepting the longer road; chart geometry moved out of
Phase 9 into Phase 4 with an optional first-party SVG renderer above the
core (ADR-0026). Apache-2.0 open core. Teispace owns all baseline engine content and
the baseline engine will migrate onto the SDK. A built-in analytic ephemeris in three
tiers (`standard` default) ships in v1 as its own phase. The SDK owns the
entire astronomy layer above raw positions; provider overrides
`prefer-native` by default. Calendars at least at the baseline engine's level in v1.
Teistro Intl as the single localisation standard (base locale `en-Latn`,
JSON, `i18n/<locale>/<namespace>.json`), offered to consumers too.
Fumadocs. British spelling. Precision-first `f64`. Two-person team,
public repository. Teimeris updated as needed. Names as recommended.
Binding order Node native, wasm, Dart/Flutter, Python, Rust, Java. DCO and
Conventional Commits. Eclipses and the full star catalogue in v1.x.
Everything we author is Rust, tooling included (`cargo xtask`). The
quality bar (tests, benchmarks, memory and leak checks, size and coverage
gates) is part of "done" for every module (ADR-0015). Second session:
`f64` astronomy with canonical nanoarcsecond angles, exact integer
classification and exact rational dasha spans (ADR-0016); one kernel per
family with systems as cited rows, falsified before code, and a lazy dasha
cursor (ADR-0017); evidence ranks with V/T/S marks and refusal of
unsourced variants (ADR-0018); a clean-room policy, a licence allow list
and adapter containment (ADR-0019); a calculation version and the
extended envelope (ADR-0020); the IAU routines as an ERFA port, a DE file
reader and a DE-refit `reference` tier (ADR-0021); byte identity across
architectures by hash and a separate CC0 conformance repository
(ADR-0022); type safety with generated, documented surfaces in every
binding (ADR-0023).
