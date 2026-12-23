# wasm profiles: one module per profile

Status: `built`, 2026-10-08 (every step of the order of work built). Track A item 5 of the completion plan
(`07-roadmap/00-roadmap.md`), and ADR-0005's "wasm ships per-profile
binaries". Measured before designed, because the profiles' worth rests on
how much of the module each crate takes, and nothing had measured it.

## What the module is made of

The `compact` module of 2026-10-08, built with the workspace's `wasm`
profile and read before its name section is removed, is 12.9 MB:
5.64 MB of code, 2.05 MB of data, and the name section. The code is
attributed to crates by each function's mangled name (Rust's v0 scheme
names each crate in the path). A generic function instantiated for a
type of the SDK's is counted to the first SDK crate its name carries,
since it is there because that crate is. The script is
`cargo xtask wasm-crates`.

| crate | code (bytes) | share |
|---|---:|---:|
| `teistro_core` | 1 089 357 | 19.3% |
| `teistro_rules` | 771 702 | 13.7% |
| `teistro_muhurta` | 376 563 | 6.7% |
| `teistro` (the façade) | 350 355 | 6.2% |
| `teistro_ffi` | 293 454 | 5.2% |
| `teistro_intl` | 274 295 | 4.9% |
| `teistro_panchanga` | 220 459 | 3.9% |
| `teistro_tajika` | 190 734 | 3.4% |
| `teistro_astro` | 189 953 | 3.4% |
| `teistro_western` | 164 189 | 2.9% |
| `teistro_hellenistic` | 157 411 | 2.8% |
| every other crate | 1 564 447 | 27.7% |

`teistro_core`'s code is many small functions over the catalogue's
generated enums and the settings' patch deserialisers, each a few
kilobytes; no one function stands out.

The data is mostly what crates embed: the shipped rule corpus and its
tables as JSON (956 kB), the document's JSON Schema (224 kB) and the
locale bundles (270 kB). Minifying the JSON would save 488 kB raw and
16 kB gzipped, under 1% of what a browser downloads, so it is not done
for its own sake.

## What a profile could save

The profiles leave out whole crates. Their code, from the table:

| profile | leaves out | code kept |
|---|---|---:|
| `full` | nothing | 100% |
| `baseline-parity` | the Western and Hellenistic crates | 94% |
| `kundali` | those, and muhurta, Tajika, prashna, KP, numerology, the SVG renderer | 81% |
| `panchanga` | those, and the rules, the interpretation, the dashas, the strengths, gochar and the chart's derived parts | 62% |

Only `panchanga` saves enough to be worth a second module: a third of
the code, and the 956 kB rule corpus with it. `kundali` and
`baseline-parity` would ship nearly the whole module under another name.
Each costs a build, a budget and an install check on every release,
so they wait until a measurement says otherwise.

The floor is the shared base: `teistro_core`, the façade, the FFI and
intl are a third of the module in every profile. Making that base
smaller is a separate lever from the profiles, and probably the larger
one.

## The design

1. **Features on the façade, forwarded.** A module family is a feature
   of `teistro` (`rules`, `muhurta`, `western`, …), each forwarded by
   `teistro-ffi` and the wasm crate. A profile is a feature that names
   families: `panchanga` names none of the optional ones and `full`
   names them all. The default is `full`, so every existing build stays
   as it is.
2. **The boundary keeps its shape.** Every entry point exists in every
   profile. A call into a family the build left out answers
   `TS_ERR_CAPABILITY`, naming the family and the profile ("this build
   is the `panchanga` profile, which leaves out `chart`"). A chart
   request asking for a left-out section is refused naming that field,
   never answered with the section missing. The generated glue is
   therefore one file for every profile, and only the `.wasm` differs.

   How the boundary stays whole without a `cfg` on every line:
   - The façade moves each family's methods into its own `impl` block
     in a file of its own, and gates the file. A Rust consumer who
     leaves a family out loses its methods and its re-exports, and the
     compiler names what is gone.
   - The FFI wraps each family's entry point or block in one macro,
     which compiles the body under the family's feature and a Capability
     refusal naming the family otherwise.
   - The chart blob keeps one schema. A left-out family writes its
     sections with no rows (`Writer::empty`), exactly what a request
     that did not ask for them writes, so a reader built for the full
     schema reads every profile's blob.
3. **One package, a subpath per profile.** `@teistro/sdk-wasm` stays the
   full module. `@teistro/sdk-wasm/panchanga` is the same layer with a
   loader that fetches `wasm/panchanga/teistro_wasm_bg.wasm`. A bundler
   that imports only the subpath ships only that module, which the
   bundler check in `check-wasm` already knows how to measure.
4. **The gates.**
   - fast-check builds each profile for `wasm32-unknown-unknown`,
     because a configuration no gate builds is already broken.
   - `docs/05-testing/sizes.json` (the wasm budget's home since
     2026-10-09) gains a budget per profile, held both ways like the
     full one.
   - `check-wasm` runs a profile probe through the staged package. Each
     profile's calendar and almanac answers must equal the full
     module's to the bit, and one call into each left-out family must
     be refused as Capability.

## Locales (SR-150)

The base's data has one lever after all: the locale bundles. Each is
51 to 57 kB gzipped (`en-Latn` 52, `hi-Deva-IN` 56, `ne-Deva-NP` 57,
`sa-Deva` 54, `sa-Latn` 51, measured 2026-11-23), every one falls back
on `en-Latn` alone, and a consumer that writes in two languages ships
three it never reads. So each locale beside `en-Latn` is a feature of
`teistro` (`locale-` and its tag in lower case), forwarded by
`teistro-ffi` and the wasm crate:

- `locales` names them all and `full` names `locales`, so a build that
  asks for everything is unchanged, and one that names its families gets
  `en-Latn` and the locales it names, as it gets the families it names.
- `en-Latn` is always embedded: it is every locale's fallback, and a
  library that answers in no language has nothing to fall back on.
- `crates/sdk/build.rs` embeds a bundle only when its feature is on, and
  stops the build on a locale under `i18n/` with no feature, so a new
  locale cannot be embedded unswitchably.
- A locale left out is not lost: the release ships every locale's bundle
  (`teistro-intl-<version>-<tag>.tbundle`, in `checksums.txt`), and
  `load_pack` adds it at run time. A website serving four languages can
  build with `en-Latn` and fetch only the visitor's.

A refusal names the remedy: asked for a locale it left out, a build
says which feature embeds it and which bundle loads it
(`tests/left_out_locale.rs`, run by fast-check without any locale).

## Text switches (core#241)

Three texts are words a page may never show, and they are a sixth of
`en-Latn`'s sources: a festival's description (SR-153: `sdk.voice.festival`,
the observances and each festival's `about` form, 20.7 kB of `en-Latn`'s
319 kB), why a muhurta window is good (SR-154: `sdk.voice.muhurta`, 8.4 kB)
and the rashifal's reading voice (SR-152: `sdk.voice.rashifal`, 19.4 kB);
`ne-Deva-NP` carries 86 kB of them. Each is a switch of `teistro`, forwarded
by `teistro-ffi` and the wasm crate as a locale is:

- `festival-about`, `muhurta-reasons` and `rashifal-reading`; `texts`
  names them all and `full` names `texts`, so a build that asks for
  everything is unchanged.
- `crates/sdk/build.rs` leaves a text's words out of every bundle when its
  switch is off, or when the family that says it is
  (`teistro_intl::pack::TEXT_SWITCHES` lists each switch's keys and forms,
  `pack::without` takes them out). The code stays: the answer types name
  the composers, and the words are the bytes.
- A request for a text the build leaves out is refused as `UNSUPPORTED`
  naming the feature (`pack.about`, `muhurta.reasons`,
  `rashifal.readings`), not answered with keys no bundle words
  (`tests/left_out_text.rs`, run by fast-check without any text).
- A text's words come back with a bundle that carries them: the release's
  `.tbundle` for a locale is built whole.
- Communities, regions and traditions stay with every build, since the
  holiday notices name them as well.

The `panchanga` module keeps `festival-about` and `muhurta-reasons`, so it
answers as before.

## Order of work

1. `cargo xtask wasm-crates`, which reads a module's name section and
   prints the table above, so the numbers can be read again.
2. The `panchanga` family split in the façade and the FFI, behind
   features, with every refusal named. `full` stays the default.
   - **Done, first slice:** `kp`, `muhurta`, `numerology`, `prashna`,
     `remedies`, `svg`, `tajika` and `western`, each an optional crate
     of the façade and a forwarded feature of the boundary and the wasm
     crate. fast-check's `families` job builds the boundary and the wasm
     module with none of them, and `tests/families.rs` sends every
     record of a left-out family and reads its `CAPABILITY` back, naming
     the record. `families-are-forwarded` holds the three manifests to
     one set, read from the façade's optional crates.
   - **Second slice:** `rashifal`, whose entry point is its own. The
     ABI and key suites require `full`, and the `families` job lints
     every test target without it.
   - **Done: one `chart` family, not seven.** The crates the
     `panchanga` profile drops are not leaves: the chara kārakas, the
     Jaimini chart and the rashi dashas read the chart through
     `teistro_rules::RuleChart`, interpret depends on rules, and rules
     on the dashas and strengths. Gating each would make seven families
     that require each other, with refusals inside the chart path. So
     the chart area is one family, `chart`: the façade's `ChartArea`,
     the interpretation area and the crates only they reach (rules,
     interpret, dasha, strength, gochar, Hellenistic, matching). Every
     chart family above requires it (`kp = ["chart", "dep:teistro-kp"]`).
     At the boundary that is three entry points: `ts_chart_found`,
     `ts_chart_layout_row` and `ts_naam_milan`. The `panchanga` profile
     is then the calendars, the almanac, positions and intl, with or
     without `muhurta`.

     Building it moved what the almanac shares with the chart out of
     the chart module: the day's enums and values (`day.rs`), and the
     request struct (`chart_request.rs`), which the generated glue
     builds in every profile. The chart and naam blob schemas live in
     `schemas/charts.rs`. A context's own dasha systems are the chart
     area's, so `options.dashas_json` is refused by its field in a
     build without it. The façade's own tests and examples are written
     against the full surface and build only with `full`.
3. The `panchanga` module staged beside the full one, its subpath, its
   budget and its probe.
   - **Done.** The profile keeps `muhurta`: an auspicious-day search is
     what a patro shows beside the days, and it costs a tenth of the
     profile gzipped. The wasm crate's `panchanga` feature builds it.
     `check-wasm` builds it after the full module and binds it into
     `wasm/panchanga/`. The staging writes `lib/panchanga.js` and its
     three loaders from the package's own by rewriting the one import and
     the module's path, and refuses a source that stops saying what the
     rewrite expects. The manifest gains `exports["./panchanga"]`, typed
     by the entry's own declarations, and the `#native-panchanga`
     conditions in the resolver's order. `bindings/wasm/profile.mjs`
     runs both entries under Node: the settings hash, a Bikram Sambat
     conversion, each almanac day's content hash and the muhurta windows
     must be equal, and a chart must be refused as `CAPABILITY` naming
     `chart`. Each bundler must ship, for each entry, the module of its
     own weight.
4. Measure the shared base by module, and decide whether to shrink it.
   - **Measured, one lever taken.** In the `panchanga` module, read by
     function from its name section, deserialisation was two fifths of
     the code: every request type was instantiated once over JSON text
     and again over a parsed `Value`, each wrapped by
     `serde_path_to_error`. `strict` now parses text once into a value,
     refusing a key given twice by its path (a value keeps the last
     silently, which `read` had accepted until then), and reads every
     type from that. The text reader's copies went, and both modules
     lost the same amount of code. What stays is the value reader's one
     copy per type and the buffering serde does for internally tagged
     enums, which the request shapes need.
   - **The second lever (SR-159).** That one copy per type was still two:
     `serde_path_to_error` wraps the value reader and every visitor, so
     each type's reader was built over the wrapper and its visitors'
     over both (1.98 MB of the 19.7 MB rc.11 module before `wasm-opt`,
     10%). `strict` now reads through its own reader of a `&Value`: it
     walks arrays, objects and enum bodies with the path as a chain of
     borrowed steps, written out only when a read fails, and hands every
     scalar to `serde_json`'s own reader, so a scalar is read and refused
     exactly as before. The paths a refusal names are the same.
   - **The data is not a lever.** A third of the raw module is data, and
     two items are most of it: the locale bundles (one copy each,
     checked against the bundles the build wrote) and the time-zone
     database. Both are needed by every profile, and gzip already takes
     them to a fraction.
   - **The third lever (SR-190).** A Rust program compiled to wasm that
     calls the typed API can leave out the JSON readers and the stamped
     hashes ([`documents-switch.md`](documents-switch.md)). The modules
     built here keep both: their boundary is JSON.

## Open questions

- Whether a native library should ship per profile too, as ADR-0005
  names them as native build targets. A native library is loaded, not
  downloaded, so its size matters far less; the wasm module comes first.
