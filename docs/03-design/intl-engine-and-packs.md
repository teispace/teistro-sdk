# Teistro Intl: the engine, the sources and the packs

Status: `draft`, revised 2026-11-23 when `en-Latn-NP` named the twelve
signs as Nepal's English press does and `sa-Latn` gained the rashifal's
lines by derivation (SR-151, C2332, C2333); revised 2026-11-17 when `:duration` learnt years,
months and weeks and to name a span given as counts (§5), the crate
embedded its own sources (`Tree::sdk`, §3), and English as Nepal writes
it shipped as `en-Latn-NP` with a locale lookup that reads a range's
likely script first (§3, §6); revised 2026-09-25 when an instant became a value read
in the zone `timeZone` names (§5) and the precedence of what an engine
holds was decided (§8); revised 2026-09-06 when the parts of the day became a
locale's own (`_meta.json`'s `dayPeriods`) and `:duration` learnt to
break a count into several units (§5); revised the same day when XLIFF export and import were
added (§3); revised the same day when transliteration and the derived
`sa-Latn` locale were added (§3); revised the same day when the
twelve-hour clock and the day periods were added (§5); revised the same day when the typed
accessors reached the bindings (§9); written 2026-09-05 from spike 4
(`spikes/04-teistro-intl/README.md`); revised 2026-09-06 when the `intl`
crate (`crates/intl`, `teistro-intl`) and its command line were built
from the spike: the SDK's catalogue became the authority for every entity
key, the locale bundle and the Rust accessors were added, the sources
moved to `i18n/` at the repository root and are gated by `cargo xtask
check-intl`; revised 2026-11-10 when they moved again, into
`crates/intl/i18n/`, so `teistro-intl`'s package carries them and
`teistro` builds from the published crates alone
(`06-cicd/03-release-process.md`, "Every crate builds from its own
package"). Derives from `02-architecture/03-localization-architecture.md`,
ADR-0010, ADR-0020 and ADR-0023.

## 1. Purpose and scope

One localisation standard for every string the SDK renders and for
consumer applications that adopt it: text in JSON sources under `i18n/`,
`MessageFormat 2` syntax with a fixed function set bound to the SDK's
types, the base locale as the source of truth for keys and parameters,
validation before build, compiled packs a runtime loads with nothing
else, and typed accessors generated for every binding. This page settles
the source conventions, the grammar subset and the functions, the
selection rules, the validation gates, the pack container and the
accessor shapes.

## 2. Inputs, settings and ports

Inputs are the source tree, the locale selected explicitly by the
application (the engine never reads the environment), a key and its
parameters. The engine reads no settings knob; it reads the locale's
metadata. CLDR plural rules and locale parsing come from ICU4X
(`icu_plurals`, `icu_locale_core`, `fixed_decimal`); nothing of CLDR is
reimplemented.

## 3. The sources

```text
i18n/<locale>/_meta.json           the locale's metadata
i18n/<locale>/<namespace>.json     one file per namespace, nested objects
```

- **Locale tags** carry a script: `en-Latn`, `ne-Deva-NP`; the directory
  name is the tag and `_meta.json` repeats it.
- **The base locale** is `en-Latn`: complete by definition, the source of
  every key and every parameter. A key present elsewhere and absent
  here is an error.
- **Namespaces** are lowercase dotted words; the SDK's are prefixed
  `sdk.`; the entity namespace `sdk.entity` holds records, every other
  namespace holds messages. The SDK ships six locales: `en-Latn` (the
  base) and `ne-Deva-NP` at `strict` completeness, `hi-Deva-IN`,
  `sa-Deva` and `sa-Latn` at `base` completeness until their messages are
  translated, and `en-Latn-NP`, English as Nepal writes it, which is its
  metadata and the twelve signs' names (below) — **what that costs a reader is measured** rather than left
  as a flag, on `interpret-measured.md`: of one founded chart's plan the
  two strict locales answer every item from their own messages and the
  other three answer none — but **374 of 433 come out different from
  English anyway**, because the entity slots inside them are named in all
  five locales, so a Hindi reader gets the grahas, rashis, nakshatras and
  the rules' own readings in Devanagari inside an English sentence. That
  is the design's intent and it was **not** what happened until the
  measurement asked: a message falling back took its entity slots with
  it, and the three locales at `base` rendered identical English, 0 of
  433. **An entity is named in the locale that was asked for and a
  sentence belongs to the locale that answered it** — a name is a value,
  and a value is the reader's. **The numbers are not, and that is a
  choice rather than an oversight**: `hi-Deva-IN` and `sa-Deva` declare
  `numberingSystem: deva`, and a message that falls back formats its
  numbers, separators and lists in the **answering** locale's style, so a
  reader at `base` sees Latin digits. The line drawn is that *grammar*
  follows the sentence — plurals, ordinals, list joiners, which are
  English when the sentence is — and only a **named value** follows the
  reader. Whether a declared numbering system should cross that line
  anyway is the maintainer's, and it is written here rather than left for
  someone to discover in a rendering. What it looks like, one item in
  each shipped locale:

  ```text
  en-Latn      the Sun has Exalted dignity
  ne-Deva-NP   सूर्य उच्चमा छ
  hi-Deva-IN   सूर्य has उच्च dignity
  sa-Deva      सूर्य has उच्च dignity
  sa-Latn      Sūrya has Ucca dignity
  ```

  The three at `base` are **code-switched**, and that is the honest shape
  of a locale with every name and no sentence: the words carrying the
  domain are the reader's and the frame is not. It is strictly more than
  the pure English they gave before, `is_fallback` still says the frame
  fell back so a consumer can render it another way, and the 69 messages
  that would close it are counted by namespace on
  `interpret-measured.md`. `hi-Deva-IN` and `sa-Deva` came whole from the baseline
  engine's name tables (`teistro-intl migrate baseline`, below),
  `en-Latn` and `ne-Deva-NP` gained the same tables under their
  hand-shaped records, and `sa-Latn` is derived from `sa-Deva` by
  transliteration (below), so it is generated rather than written.
- **A file whose name opens with `_`** belongs to the tooling rather than
  to the locale: `_meta.json`, and the `_overrides.json` a derived locale
  keeps its hand corrections in.
- **`export xliff` and `import xliff`** take the sources to a
  translator's tools and bring them back (XLIFF 2.1, one file per
  locale): the base locale is the source and the locale being translated
  the target, one `<file>` per namespace, one `<unit>` per message and
  per translated entity form (`sdk.entity.graha.SUN#name`), and a note
  naming a message's parameters so a translator keeps every one of them.
  A message crosses as its `MessageFormat 2` source, because XLIFF has no
  notion of one. The glyph and the gender do not cross: a symbol is the
  same in every language and a gender is a fact the locale states.
  Importing replaces what the file names and nothing else, so a unit with
  an empty target is one nobody has translated yet, a unit whose id the
  base locale does not have is reported, and a form the file leaves out
  is kept. `sa-Deva` exports as 1056 units with 99 untranslated, and what
  is exported imports back unchanged.
- **`derive`** writes a locale in another script from one already
  written: `teistro-intl derive --from sa-Deva --to sa-Latn` transliterates
  every entity's forms and the messages of `sdk.calendar`
  (`DERIVED_MESSAGES`), keeps the `iast` form because it is already in
  the target's script, gives each word the capital a Latin-script name
  carries, and applies the target's `_overrides.json` last, so
  regenerating never loses a correction; an override that matches nothing
  is reported rather than left to rot, and `cargo xtask gen intl` writes
  the locale while `check-intl` holds it to its source. The
  transliteration is a table, not code (`teistro_intl::translit`): the
  vowels, the vowel signs, the consonants with the inherent `a` a sign or
  a virama replaces, the marks, the nukta letters and the digits, with an
  anusvara taking the nasal of whatever follows it (`maṅgala`, not
  `maṃgala`). Its measure is the sources themselves: 241 of the 274
  entities' Devanagari names transliterate letter for letter into the
  hand-written `iast` form beside them, and the 33 that differ are the
  sources' own variants (an `iast` form that adds the category word,
  `Deva Gaṇa` for देव; a differently spelled Devanagari name), not the
  table's mistakes. `ts_intl_transliterate` puts the same function at the
  boundary, so a binding transliterates a term without loading a locale.
- **Keys** are dotted paths; a segment is a `camelCase` identifier, a
  catalogue key (`UPPER_SNAKE`) or a catalogue kind's name
  (`avastha_baladi`); a full key is the namespace plus the path
  (`sdk.reason.strength.rank`, `sdk.entity.graha.SUN`). Inside
  `sdk.entity` the path is a catalogue key (`graha.SUN`, `point.LAGNA`,
  `chara_karaka.ATMAKARAKA`), resolved against `teistro_core`'s
  catalogue; any other is refused.
- **`migrate baseline`** imports the baseline engine's entity name tables
  once: the engine's exporter (in its own repository, beside its
  golden-vector exporter) writes every entity type with its entities in
  index order and their names in `sa`, `ne`, `en` and `hi` (primary,
  abbreviation, transliteration, synonyms) to one document
  (`fixtures/baseline/names.json`); the command maps twenty of its forty
  types onto catalogue kinds (with the spelling aliases the two do not
  share: `VISHKAMBA`, the deities' display names, the chara karakas'
  initials, the Lagna as a point) and writes records whose `name` and
  `prose` are the primary name, `short` the abbreviation where the engine
  has one, `iast` the language's transliteration or else the Sanskrit
  one, the glyph the engine's symbol or the catalogue skeleton's and the
  gender the skeleton's; a record a locale already has is kept unless
  `--overwrite`. Every written key resolves in the catalogue; a key that
  does not is reported and skipped; the twenty types the catalogue has no
  kind for (the jagradadi, deeptadi and lajjitadi avasthas, the yoni
  genders, the anga labels, the natural and temporary friendships, the
  combust statuses, the ayurdaya methods and tiers, the maraka triggers,
  the dasha levels, the two named muhurtas, vashya, paya and disha, the
  nakshatra vargas, the transit events, the muhurta activities and the
  Nepali rite names) are reported for the catalogue's growth.
- **Messages** are `MessageFormat 2` source strings.
- **`sdk.calendar`** holds what the date functions read: per calendar
  key (`GREGORIAN`, `BIKRAM_SAMBAT`, ...) a `monthName` and `monthShort`
  message selecting on `$month`, and `date.numeric`, `date.long` and
  `date.full` patterns over `$year`, `$month`, `$day`, `$monthName`,
  `$weekday`, `$weekdayName` and `$era`; `weekdayName` and
  `weekdayShort` selecting on `$weekday` (0 Sunday to 6 Saturday);
  `time.numeric` and `time.long` over `$hour`, `$minute`, `$second`;
  `datetime.join` over `$date` and `$time`; `ghati.numeric` and
  `ghati.long` over `$ghati`, `$pala`, `$vipala`; `duration.day`,
  `hour`, `minute` and `second` selecting on `$n`. A calendar that
  shares another's names links them (`{sdk.calendar.GREGORIAN.monthName
  :msg}`). Era names are `sdk.entity.era` records.
- **Entity records** are objects with named forms (`short`, `name`,
  `prose`, `iast`, and any a locale adds; `name` is required), an
  optional `gender` from the `gender` context, an optional `glyph`, and
  two optional lists of text: `also`, the other names the member goes by,
  and `everyday`, which of its names are everyday words too
  ([`lexicon.md`](lexicon.md) §1.5). Rendering reads neither. A pack holds
  them after the glyph only where a record has them, so the format's
  version stands.
  An object is a record when it has a string `name`; otherwise it is a
  group.
- **Source order** is kept and followed by the generators (the Sun
  precedes the Moon in an enum); packs are sorted by key.
- **Metadata** (`_meta.json`): `locale`, `direction`, `numberingSystem`
  (CLDR: `latn`, `deva`, `beng`, `gujr`, `orya`, `taml`, `tibt`,
  `arab`), `grouping` (sizes from the right, the last repeating; `[3, 2]`
  is the Indian grouping), `decimal`, `group`, `fallback` (nearest
  first, ending in the base locale for a non-base locale),
  `completeness` (`strict` for SDK-shipped locales, gated; `base` for
  consumer packs), `contexts` (each a closed value set, `gender: [m, f,
  n]`), `termStyle`, and `listPatterns` by type (`and`, `or`) with `pair`,
  `middle` and `end` templates.
- **No parameter sidecar.** Types follow from the function applied to a
  variable or from a context; see section 5.

**English as Nepal writes it (SR-140, C2266; SR-151, C2332).** `en-Latn-NP`
is a locale of two files. `_meta.json` gives Latin digits, the grouping `[3, 2]`, so a
number reads in lakhs and crores (`2,71,700`, `1,00,00,000`) as Nepal's
English press and its rupee amounts write it, and `fallback: ["en-Latn"]`
at `base` completeness, so every sentence is the base locale's and none
is copied. `sdk.entity.json` names the twelve signs as Nepal's English
press spells them in its rashifal columns (rank 4 practice, the consumer,
2026-11-23): Mesh, Brish, Mithun, Karkat, Singha, Kanya, Tula,
Brishchik, Dhanu, Makar, Kumbha, Meen, as `name`, `prose` and `indic`, so
a reading says "the natal Moon, Dhanu" where `en-Latn` says
"Sagittarius". An entity is looked up whole along the chain, so each of
the twelve records carries `en-Latn`'s `short`, `iast`, glyph and gender
beside them; the shared romanisation (`entity-names.md` §4f) stays every
other locale's `indic` and the catalogue's keys stay `rashi.ARIES` …
`rashi.PISCES`. CLDR 48 has no `en_NP`; its `en_IN` writes the same pattern,
`#,##,##0.###`, which is where the grouping comes from. The tag carries
its script, as every tag here does, and `en-NP` chooses it (§6). Amounts
in words follow the grouping: a request in `en-Latn-NP` that leaves the
grouping out is counted in lakhs by CLDR's `en_IN` rules (`two lakh
seventy-one thousand seven hundred`), with the rupee's units from
`en-Latn`. A regional locale of the base language is held to its
budget and coverage floor like any other (`pack-budgets.json`,
`locale-coverage-floor.json`), and the generated pages name it as having
no message of its own to translate rather than as a gap. A locale of
metadata alone has no namespace to pack: its `.tbundle` carries it, and a
`.tpack` never could.

**The SDK's own sources, embedded (SR-135, C2268, C2269).** `sdk_root()`
is the directory `i18n/` inside this crate, by `env!("CARGO_MANIFEST_DIR")`,
which fixes the path **when the crate is compiled**. Cargo hashes a path
dependency by its place in the workspace, so two checkouts of the same
tree that share a target directory share one build of `teistro-intl`, and
one whose files are older than the other's build reuses it, path and
all: `teistro`'s build script then read the sources of a checkout that had
since been deleted and failed ("the i18n/ sources load"). The sources are
now **also** embedded: `Tree::sdk()` reads them from the crate itself,
through a listing `cargo xtask gen intl` writes (`src/embedded.rs`, one
`include_str!` per file with a path relative to the listing, held by
`check-intl`), and `teistro`'s build script and every reader that only
reads the sources take them there. The choices it rests on:

- **Embedded rather than found at run time.** A search at run time has
  nothing to search from that a reused build does not also get wrong
  (the executable's directory is the target's, the working directory is
  the caller's), and an environment variable is a setting every consumer
  would have to know about to get what the crate already holds.
- **A generated listing rather than a build script.** A build script that
  walked `i18n/` would write the directory it ran in into its output,
  and its output is reused as the crate's build is, which is the same
  failure one step later. The listing names no directory, and
  `check-intl` fails when a source file is added and the listing is not
  regenerated; a test holds `Tree::sdk()` equal to `Tree::load(&sdk_root())`
  locale by locale.
- **What it costs, measured** (2026-11-17, release, aarch64-apple-darwin).
  The sources are 1,462,591 bytes of JSON (258,023 gzipped), and they
  reach only a binary that calls `Tree::sdk()`: the linker keeps a static
  only when something reads it. `teistro`'s build script, a host tool that
  is never shipped, carries them; the `teistro-intl` command line
  (3,076,848 bytes) carries none of their text. A shipped library is
  unchanged, since it embeds the compiled bundles (§8) and not the
  sources.

`sdk_root()` stays, documented as the directory: the command line edits
and validates the sources there, and a tool that writes them must read
what it writes.

## 4. The grammar

The engine implements the stable `MessageFormat 2` grammar (Unicode LDML
47, `message.abnf`) in full: simple messages; complex messages with
`.input` and `.local` declarations, a quoted pattern or a `.match` with
one or more selector variables and variants keyed by literals or `*`;
expressions with a literal or variable operand, a function with options
(literal or variable values) and attributes; markup open, close and
standalone with options; quoted and unquoted literals; the escapes
`\\`, `\{`, `\|`, `\}`; and the data-model checks (duplicate
declaration, missing selector annotation, variant key mismatch,
duplicate variant, missing fallback variant, duplicate option and
attribute names). Selectors are declared variables:

```text
.input {$count :integer}
.match $count
0   {{No planet conjoins {$graha}}}
one {{One planet conjoins {$graha}}}
*   {{{$count} planets conjoin {$graha}}}
```

Errors carry a byte offset. Serialisation back to source round-trips
(a property test over generated trees), and arbitrary input never
panics (two property tests).

## 5. The functions and the types they imply

| function | operand | options | selection keys | parameter type |
|---|---|---|---|---|
| `:string` | any | | the text | `string`, or the context whose name or values it selects with |
| `:integer` | number | `select=ordinal`, `useGrouping=false`, `minimumIntegerDigits`, `cycle=N` | exact numeric match, then the plural category; under `cycle=N`, the value modulo N alone (a pack's N wordings of one message, C2360) | integer |
| `:number` | number | `minimumFractionDigits`, `maximumFractionDigits`, `useGrouping=false`, `minimumIntegerDigits`, `select=ordinal` | as `:integer`, on the visible digits | number |
| `:dms` | degrees | `precision=deg\|min\|sec`, `signed=true` | | number |
| `:zodiac` | ecliptic longitude | `form=degree-in-sign\|sign-degree`, `precision`, `signNames=name\|short\|glyph\|iast` | the sign's key | number |
| `:entity` | catalogue key | `form=short\|name\|prose\|iast\|glyph`, `kind=<catalogue kind>` | the bare key, the full key, the gender | a member of the kind (the catalogue's enum in Rust), or any catalogue key |
| `:list` | list | `type=and\|or` | | list |
| `:msg` | a key literal | | | none |
| `:date` | a calendar date | `calendar=<calendar key>`, `style=numeric\|long\|full`, `pattern=<message key>` | | date |
| `:time` | a time of day | `style=numeric\|long`, `hour12=true`, `pattern` | | time |
| `:datetime` | a date with a time | `calendar`, `style`, `hour12=true`, `pattern` | | date and time |
| `:ghati` | a ghati-pala count | `style=numeric\|long`, `pattern` | | ghati |
| `:duration` | number, or none | `unit=year\|month\|week\|day\|hour\|minute\|second`, `into=\|hour,minute,second\|`, `round=<unit>`, `list=and\|unit`; with no operand, a count per unit (`year=$years`) | | number; each count a number |

Numbers render in the locale's numbering system, grouping and
separators; angles in the same digits. `:zodiac` looks the sign name up
in `sdk.entity.rashi` along the fallback chain. `:msg` renders another
key with the same parameters, eight levels deep at most. An unknown
function, a missing parameter or a missing entity yields a warning in
the result and the standard fallback text (`{$name}`, the key); the
worst case renders the key itself, never a blank. `:entity` checks its
key against the catalogue at render (`teistro_core::key::resolve`) and
warns on one the catalogue lacks; `:zodiac` takes the sign keys from the
catalogue's `rashi` kind. Selection follows the specification: for each
selector the function's keys in preference order, variants filtered and
sorted by rank, `*` last. `:date` renders a `CalendarDate` in its own
calendar or the one `calendar=` names (converted through the shipped
calendars' fixed day; an unknown or unshipped target warns and leaves
the date), through the locale's `sdk.calendar` pattern for the style or
the message `pattern=` names, with the era's year and short form when
the date carries an era; `:time` a `ClockTime`; `:datetime` both, joined
by `datetime.join`; `:ghati` a `Ghati` (the time crate's ghati-pala
count); `:duration` a count of a unit through the unit's plural message.
A time pattern is given six parameters whatever the clock: `hour` (0 to
23), `minute`, `second`, `hour12` (1 to 12, so midnight and noon are
twelve), `dayPeriod` (the locale's word for the part of the day) and
`meridiem` (its am or pm). `hour12=true` chooses the locale's
`sdk.calendar.time.<style>12` pattern instead of `<style>`, and each
locale writes the one its readers expect: English by am and pm (`6:15
am`), Nepali by the part of the day (`बिहान ६:१५`). The parts of the day are the
locale's own, stated in `_meta.json` as `dayPeriods`: a list of the hour
each part begins at and the key that names it, in order, the last
wrapping past midnight, so `[4 morning, 12 afternoon, 16 evening, 20
night]` puts the small hours in `night` without a second entry for them.
A locale that states none takes that division, which suits English and
Nepali; a language whose day divides elsewhere states its own, and the
validator holds it to being in order, inside a day and named once. These
are the engine's own parameters, so validation lets a locale use one the
base locale's pattern does not (`engine_params`).

`:duration` renders one unit by default and several when `into=` names
them: `{$v :duration unit=second into=|hour,minute,second|}` over 3725
reads "1 hour, 2 minutes and 5 seconds", each part through the unit's own
plural message and joined by the locale's `and` list pattern. The units
may be named in any order and the decomposition walks them longest
first; a part that is zero is dropped unless every part is, when the
shortest unit named keeps it ("0 seconds"); the shortest unit keeps the
remainder rather than rounding it away; and a negative duration is
negative once, on its first part, rather than on each. The bars are the
grammar's: a comma cannot sit in an option value unless the value is
quoted.

`round=` names a unit the whole length is rounded to first, half away
from zero, so the last part is whole and a remainder carries: a day of
11 h 2 min 37 s read `into=|hour,minute| round=minute` is 11 hours and 3
minutes, and 59.6 minutes is an hour. `list=unit` joins the parts with
the locale's `unit` list pattern, CLDR's pattern for a measure in several
units (`listPattern-type-unit`, which `Intl.DurationFormat` joins with),
rather than the prose `and`: ", " in English and Nepali, "और" in Hindi,
"तथा" in Sanskrit. Every locale ships three messages built on them, each
over `$seconds` (SR-78): `sdk.calendar.duration.hoursMinutes` ("11 hours,
3 minutes", a day's length or a muhurta's), `hoursMinutesSeconds` ("1
hour, 2 minutes, 5 seconds", an "ends in" line) and `daysHours` ("1 day,
4 hours"). A part that is zero is dropped as before, so 48 minutes reads
"48 minutes", not "0 hours, 48 minutes".

**Years, months and weeks (SR-134, C2262–C2264).** Every locale names
`duration.year`, `duration.month` and `duration.week` over `$n` beside
the day, hour, minute and second, with the same plural forms: CLDR 48's
long unit patterns in English, Hindi and Nepali (`2 years`, `३ महीने`,
`३ महिना`), and in Sanskrit the three numbers by exact match, as the day
does (`१ वर्षम्`, `२ वर्षे`, `५ वर्षाणि`; `मासः`; `सप्ताहः`). A week is
seven days, so `into=` and `round=` take it like any fixed unit. A year
and a month are **calendar units**: their length depends on where they
fall, so no length in seconds is ever broken into them or rounded to
them, and naming one in `into=` or `round=` warns and leaves it out. An
age or the span between two dates is reckoned by a calendar, which knows
how long each month it crossed was, and `:duration` names what it
reckoned, given **as counts**: with no operand, an option per unit,
written in any order and read longest first, each a number or a variable
holding one, dropping a part that is zero as `into=` does and joined by
the same `list=` pattern:

```text
{:duration year=$years month=$months day=$days list=unit}
  25, 3, 2  ->  25 years, 3 months, 2 days      २५ वर्ष, ३ महीने और २ दिन
  0, 11, 0  ->  11 months
```

Every locale ships two messages built on it: `duration.yearsMonthsDays`
over `$years`, `$months` and `$days` (an age, a date span), and
`duration.weeksDays` over `$days` (`2 weeks, 3 days`). Analysis types a
unit's count as a number, so each binding's accessor takes three numbers
(`YearsMonthsDays { years, months, days }`), and a count given beside an
operand, or an operand option (`unit=`, `into=`, `round=`) beside counts,
warns rather than being read silently.

**An instant in a zone.** A value may be an instant, the SDK's own (a
Julian day in UTC, `{"$instant": 2460000.25}` on the wire), and `:date`,
`:time` and `:datetime` read it in the zone their `timeZone` option names:
- `UTC`;
- an offset, `+05:45`, `-0300` or `+09`;
- a zone's IANA name;
- a variable the caller supplies at render time, `timeZone=$zone`.

The instant is moved to the zone and read as the Gregorian date and time
it was there. From then on it is a civil value like any other, so
`calendar=`, the patterns and the parts of the day apply to it unchanged.
A zone's name is answered by the zone database the engine is given
(`Intl::set_time_zones`). The SDK's context gives it the embedded database
its own birth-time resolutions use, so a message reads an instant as the
SDK resolved it. The engine alone carries no zone data, and a name with no
database to answer it warns by name rather than guessing. Two other cases
also warn, and say why:
- an instant with no `timeZone` is read in UTC;
- a `timeZone` on a value already civil is left as it is, because there
  is no instant to move.

The name is MF2's own (`timeZone`), because it is what a translator
reading the specification writes. A date or time function that names a
zone types its value as an instant in every binding's accessors, and
`sdk.calendar.datetime.inZone` (`{$at :datetime timeZone=$zone}`) is the
shipped message for it.

A locale that declares no pattern gets the built-in default (the ISO
order for a date, `HH:MM` for a time or `H:MM am` on a twelve-hour
clock, `GG-PP` for a ghati, the number and the unit's name for a
duration) with a warning that names the missing key. A value of the wrong kind warns and renders the fallback
text; a date, time or ghati offers no selection keys.

## 6. The engine's API

`Intl::new(locales)` over sources rebuilt from packs, `Intl::from_tree(&tree)`
over a loaded `i18n/` root (`Tree::load`, `sdk_root()` for the SDK's
own), `set_locale(tag)`, `has(key)`, `render(key, &params) -> Rendered {
text, parts, resolved_from, is_fallback, warnings }`,
`render_typed(&message)` for a `TypedMessage` (a generated accessor: its
key and parameters checked by the compiler), `render_source(source,
&params)` for tools. Parameters (`Value`) are `Str`, `Int`, `Num`,
`Entity(key)` or `List`; `Value::catalogued(Graha::Sun)` is the typed
entity, `Value::entity("graha.SUN")` the textual one. Resolution walks
the current locale then its declared fallbacks; every result says which
locale answered. Messages are parsed once per key and cached. The
measurements are in §10.

**Choosing a locale** (SR-64, C1011). `set_locale`, a context's `locale`
option and `lookup_locale`, which changes nothing, take any BCP 47 tag and
choose a loaded locale by RFC 4647 §3.4 lookup: the range is truncated from
the end, compared without regard to case, until it meets a tag. RFC 4647
assumes short tags and the SDK's are long, so `ne` would never equal
`ne-Deva-NP`. At each length a tag the range is a prefix of therefore counts,
as §3.3.1's basic filtering reads it.

| asked | chosen |
|---|---|
| `ne`, `ne-NP`, `ne-Deva` | `ne-Deva-NP` |
| `en`, `en-US`, `en-IN`, `en-Latn-GB` | `en-Latn` |
| `en-NP`, `en-Latn-NP` | `en-Latn-NP` |
| `hi`, `hi-IN` | `hi-Deva-IN` |
| `sa`, `sa-IN` | `sa-Deva` |
| `sa-Latn-IN` | `sa-Latn` |
| `hi-Latn`, `en-Deva` | refused: a stated script is not truncated away |
| `de`, `*`, `ne_NP` | refused |

Three rules hold it to the rest of the engine. **There is no default**, the
lookup's last step: a tag that means nothing loaded is refused as before and
never answers in another language. **The answer names the locale chosen**:
`intl.locale` reads it back, and `set_locale` returns it in Rust and Java.
**It selects a locale and no more.** A short tag gives the same locale as the
long one, with the same completeness: `hi` is `hi-Deva-IN` at `base`, its
missing keys following its declared fallback and saying so in `is_fallback`,
and a call that refuses `hi-Deva-IN` refuses `hi`. Review status (Q42) and
strict completeness are the locale's, untouched here.

Where several tags answer, CLDR's `likelySubtags` for the shipped languages
settle it: `sa` is Devanagari. A language with no such row, or two tags in the
likely script, is refused with both named, and never settled by sort order.

**A range with no script is read with its likely one first** (SR-140,
C2267). Once English shipped for a region, `en` met two tags in the likely
script, `en-Latn` and `en-Latn-NP`, and was refused; and `en-NP` met no tag
at all, since it is not a prefix of `en-Latn-NP`. So a range that states no
script is first looked up with its language's likely script inserted after
the language (`en-NP` as `en-Latn-NP`, `en` as `en-Latn`, `hi-IN` as
`hi-Deva-IN`), which is how CLDR's own lookup adds likely subtags, and only
when that finds nothing is it matched by prefix as before. `en-IN` truncates
to `en-Latn`, not to Nepal's English, and a language with no likely script
row is read exactly as it was.

The runtime API (`runtime`): `load_pack(&bytes)` takes a `.tpack` or a
`.tbundle` after construction, adding a locale (its metadata from the
file, its plural rules from ICU4X) or a namespace, or replacing entries
already loaded under the same key, and returns the record the provenance
envelope keeps (locale, namespaces, entries, replaced, SHA-256);
`set_override(locale, key, source)` patches one message in memory,
checked as it is set, standing before the locale's own entry and before
any fallback until `clear_override` or `clear_overrides`; `report()`
lists every locale with its coverage of the base keys, the files loaded
and the overrides in force. A render says when an override answered
(`Rendered::is_override`) as it says which locale did. The parse cache
forgets what the runtime API replaces, so a replaced or overridden
message renders anew at once.

### Parts at the boundary

`Rendered` has carried `parts` since the spike and nothing but Rust
could see them: `ts_intl_render` sent the text, where it resolved from
and the warnings, so a message's markup died at the C boundary and MF2's
whole point — that a message says *this part is emphasised* without
saying what that looks like — reached no consumer of the three bindings.
Two shipped messages already used `{#b}`, one of them the corpus's
most-said reason.

The parts now cross as JSON beside the warnings, tagged by `type`:
`{"type": "text", "value": ...}` and `{"type": "markup", "kind":
"open"|"close"|"standalone", "name": ..., "options": {...}}`. Three rules
make them cheap and safe to walk:

- **Adjacent text is one part.** The evaluator pushes a part per element
  of the pattern, so a literal and the value beside it arrive separately;
  nothing downstream can tell them apart, because an expression's result
  is already text by the time it is a part. Coalescing them means a part
  boundary is always a markup boundary, and the shape does not depend on
  how the message happened to be written.
- **The text parts joined are the plain text.** A renderer that knows
  none of the tags drops every markup part and loses no words. This is
  measured over every item of a founded chart's plan in every strict
  locale (`interpret-measured.md`).
- **A message with no markup sends none.** The parts would be the text
  written a second time, which would double the blob of every plain
  message for the sake of the two that are not; each binding makes the
  one text part for itself, and the ABI test holds all of them to it.

`Rendered` is built in one place so its `text` is always its `parts`,
and the two cannot drift. Every binding exposes the parts typed —
`MessagePart` in Node, Dart and Python — and all four parity runners
print the same shape, Rust reading them from the value and the other
three from the blob, which is what says the two paths agree.

A translation's markup is a **pair** of rules and only one half was
written: `check_parity` refused a translation that used markup the base
does not, and said nothing about one that drops the base's. A dropped
tag reads perfectly as text and tells a renderer nothing, so the loss is
invisible in exactly the place a reviewer looks. Both halves are there
now, and the measured page checks the same rule a second way, off a
rendered plan rather than off the sources.

### A date or a time as text and parts (SR-76)

`:time` and `:date` render inside a message, and until now nothing else
reached them, so an application showing one sunrise wrote a message for
it. `sdk.intl().time` and `sdk.intl().date` are those functions as calls:
the records `intl.time` and `intl.date`, the boundary's `ts_intl_time`
and `ts_intl_date`, and each binding's `intl.time` and `intl.date` with
their generated request types.

```
intl.time  {at: {hour, minute, second?}, style?, hour12?, locale?, digits?}
intl.date  {at: <CalendarDay>, style?, until?, locale?, digits?}
answer     {text, parts: [{kind, text}], locale, resolvedFrom,
            isFallback, isDraft, warnings}
```

**They read the patterns a message reads.** `style` is `NUMERIC`, or
`LONG` (time, date) or `FULL` (date), and chooses
`sdk.calendar.time.<style>` or `sdk.calendar.<CALENDAR>.date.<style>`;
`hour12` chooses `<style>12`, off by default as it is for `:time`, since
CLDR's preferred clock differs by region (`h` for India, `H` for Nepal)
and a default read from the locale would change what `:time` says. So a
locale override or a loaded pack reaches both paths. `digits` (`LATN`,
`DEVA`) overrides the locale's numbering system, as it does for
`inWords`, and `locale` is a loaded tag, the engine's when left out.

**The parts come from the pattern, not from the text.** An application
laying the day-part beside the figures must not have to split a string
whose order is the locale's (`6:05 am`, `सुबह ६:०५`). The render is run
with the variable behind each placeholder marked, so `{$dayPeriod}` is
`DAY_PERIOD` wherever a locale writes it, following a `:msg` link
(`JULIAN` to `GREGORIAN`); what the pattern spells itself is `LITERAL`.
The kinds are `YEAR`, `MONTH`, `DAY`, `WEEKDAY`, `ERA`, `HOUR`, `MINUTE`,
`SECOND`, `DAY_PERIOD` and `LITERAL`, and the parts joined are `text`,
always. This is `Intl.DateTimeFormat.prototype.formatToParts`'s shape,
which an application's developers already know. An ISO week's `MONTH` is
the week, as `CalendarDate.month` is.

**Refusals.** Named under `time` or `date`: an hour, minute or second out
of range or a date its calendar does not hold is `INVALID_ARG`; a locale
not loaded, a calendar that is not shipped, or a calendar with no pattern
(the four regional solar ones today) is `UNSUPPORTED`. A call has no
stand-in to give: the built-in default of `:date` exists so that a
sentence survives, and an answer with typed parts has nothing to warn in.

### Draft text (SR-75, Q42)

**No shipped namespace is a draft (2026-11-10).** The maintainer took the
review on: every pack ships final, Hindi, Sanskrit and Nepali alike, and
the maintainer corrects it after shipping (QUESTIONS.md Q42, reopened and
decided again). The mark below stays built, so a third party's unreviewed
pack can still say what it is; `crates/intl/tests/draft.rs` pins every
shipped list empty and tests the mark on a tree it marks itself. The
Sanskrit number words are the SDK's own rules (`teistro/sa/...`), final
like the rest.

### A month and its year (SR-86)

A month view's title ("October 2026", "२०८३ कात्तिक") had no message, so
a consumer joined `monthName` and the year with a space, which is wrong
for a language that writes the year first or adds the era. Every
calendar that names its months now carries two patterns in every shipped
locale:

```
sdk.calendar.<CALENDAR>.monthYear       {$monthName} {$year}
sdk.calendar.<CALENDAR>.monthYearRange  .match $greatest YEAR … * …
```

`intl.date` reaches them with `style: MONTH_YEAR`, and a run of months
with `until`, a day in the run's last month:

```
intl.date  {at: <CalendarDay>, style: MONTH_YEAR, until?: <CalendarDay>, locale?, digits?}
```

**The engine chooses the form.** `monthYearRange` is given the first
month's date parameters, the last month's as `untilYear`, `untilMonth`
and `untilMonthName`, and `greatest`, CLDR's greatest difference: `YEAR`
when the years differ, `MONTH` when only the months do. A run inside one
month is that month's `monthYear`. MF2 cannot compare two variables, so
the engine compares and the message selects. The parts are typed as a
date's: both years are `YEAR`, both months `MONTH`.

**Sources.** The patterns are CLDR 48's `yMMMM` and its interval
formats, the version the `hi` and `sa` drafts already cite, with each
locale's own digits (`{$year :integer useGrouping=false}`, as `date.long`
writes the year) and each pack's own era, placed where its `date.long`
places it:

| Locale | `monthYear` | Same year | Across years |
|---|---|---|---|
| `en` | `MMMM y` (`MMMM y G`) | `MMMM – MMMM y` | `MMMM y – MMMM y` |
| `ne` | `y MMMM` (`G y MMMM`) | `y MMMM–MMMM` | `y MMMM – y MMMM` |
| `hi` | `MMMM y` | `MMMM – MMMM y` | `MMMM y – MMMM y` |
| `sa` | `MMMM y` | `MMMM–MMMM y` | `MMMM y – MMMM y` |

English and Nepali (and Sanskrit's across-year form) write CLDR's thin
spaces (U+2009) about the en dash; Hindi writes plain spaces, as CLDR
`hi` does. An era is written once, with the last year, as CLDR's
`MMMM y – MMMM y G` writes it: "Chaitra 2083 – Baishakh 2084 BS",
"चैत्र २०८३ – वैशाख वि.सं. २०८४". Two departures, each a choice:

- **Nepali writes the year first**, CLDR `ne`'s `y MMMM`, which is also
  the order of the pack's own `date.long` (`२०८३ कात्तिक १५ गते`). The
  title is "२०८३ कात्तिक", not the "कात्तिक २०८३" a consumer's join
  gave. An application that wants the other order overrides one message.
- **Sanskrit keeps its own order.** CLDR `sa`'s interval formats are
  root's (`y MMMM–MMMM`), which contradict its own `yMMMM` (`MMMM y`);
  the draft follows `yMMMM` in all three.

They ship final in every locale, as the maintainer's policy of
2026-11-10 asks (the maintainer reviews and corrects later); `sa-Latn`
derives them from `sa-Deva`. `ISO_WEEK` names no months and has no
title: `MONTH_YEAR` there is `UNSUPPORTED`. `until` with another style,
in another calendar, or before `at` is `INVALID_ARG` on `until`.

### Text not yet reviewed (SR-75, Q42)

Q42 decided that drafts stay behind a `draft` status a strict locale
refuses, and nothing had built it: `ne-Deva-NP`'s text carries no status
of any kind, only `completeness: strict`, which says every key is present
and not that a person has read it. The consumer's answer of 2026-10-31
lets Hindi and Sanskrit `sdk.calendar` ship ahead of Q42's reviewer, so
the status is built here.

`_meta.json` names the namespaces: `"draft": ["sdk.calendar"]`. It is per
namespace and not per string (C985): a reviewer signs a file, a string's
mark would have no owner, and xliff's unit state is an exchange format
the engine does not read at run time.

**A reader sees it.** The metadata travels in a pack or bundle, so the
mark does too; `Rendered.is_draft` and the answers' `isDraft` are true
when any text of a render came from a draft namespace, however deep
(`time_params` reads the day-part words through a key of their own, a
`:msg` link another). An override is the consumer's own text and is not a
draft. A pack laid over a namespace carries its own mark across when it
brings metadata, so a reviewer's pack clears a draft without an SDK
release. `report()` lists each locale's drafts. `is_draft` crosses the
render blob as a section of its own, so a reader of the older blob is
unaffected.

**`check-intl` holds it** (`validate::check_draft`): an entry must name a
namespace the locale has, and a drafted namespace must carry
every key of the base's, so a draft is a whole text to review and not a
patchwork of three sources. The mark comes off only with the reviewer
named in `QUESTIONS.md` Q42: `crates/intl/tests/draft.rs` pins it, and
the two files appear on `locale-coverage-measured.md`.

**A strict locale may draft (C987).** Q42's words are a status "that a
strict locale refuses". Built literally, the Nepali day sentences (SR-13)
would ship with no mark at all, since `ne-Deva-NP` is strict, which says
less than the truth. Strict and draft answer different questions: strict
that every key is present, so no reader meets a fallback; draft that no
one has read them. A strict locale therefore drafts a namespace it holds
whole (`ne-Deva-NP` drafts `sdk.day` and `sdk.rashifal`), and every
render says so, for the consumer to show, hide or refuse. Hindi drafts its
`sdk.reason` and `sdk.rashifal` beside `sdk.calendar` (SR-37,
`rashifal.md`, "Said in words"). The consumer's answer to SR-75, to ship
marked rather than wait, reads the same way; the addendum asks them to
confirm it for Nepali.

**`sa-Latn` carries `sdk.calendar`, transliterated.** It used to carry
none and fell back to English, so a Latin-script Sanskrit app read
"Sunday" inside a Sanskrit date. A consumer asked that every shipped
locale name its weekdays and months and write its dates in its own words
(SR-79, SR-80), and a Latin reader of Sanskrit reads them in IAST
(`Ravivāsaraḥ, 16 Kārtika vi.saṃ. 2083`), which is what `derive` writes
from `sa-Deva`: each run of Devanagari in a message transliterated and the
syntax kept, a name's message (`weekdayName`, `monthName`,
`nepalSambatMonth` and their short forms, listed in `NAMED_MESSAGES`,
since the source script has no case) capitalised where a run opens it or
a variant, and the source's `draft` mark carried with the namespace,
because transliterating a draft does not review it. A namespace the
derivation does not carry is not marked.

`sdk.amount` is derived the same way (`DERIVED_MESSAGES` lists both):
`sa-Latn` carries Sanskrit's currency words (SR-49,
`amounts-in-words.md` §5) transliterated and still marked.

**Sources.** `hi` and `sa` follow CLDR 48 (rank 1) for the Gregorian
months, the weekdays, the date order (`d MMMM y`, `EEEE, d MMMM y`) and
Hindi's parts of the day (`सुबह`, `दोपहर`, `शाम`, `रात`, whose hours are the
default division, `dayPeriods.xml`). Where CLDR is wrong or silent the
draft departs from it and says so:

- CLDR's `sa` writes ASCII colons for the visarga (`गुरुवासर:`, `जनवरी:`);
  the draft writes `ः`, and its short months are the bare stems.
- CLDR gives `hi` no Hindi word for am and pm (`am`, `pm`). The draft
  writes `पूर्वाह्न` and `अपराह्न`, as `hi` dictionaries spell them. Sanskrit
  writes `पूर्वाह्णे` and `अपराह्णे` (C986): *Aṣṭādhyāyī* 8.4.7 *ahno
  'dantāt* gives ṇ after a final-*a* first member with r, against CLDR
  `sa`'s `पूर्वाह्न`.
- CLDR's `hi` Hijri months are garbled (`शावन`, `जुम्डा प्रथम`) and its
  Indian national month is `अश्विन`. The draft writes the usual forms and
  `आश्विन`, and the national month `भाद्र` as the calendar's own name.
- Sanskrit has no plural rule in CLDR and three numbers, so a duration
  matches 1 and 2 exactly (`१ दिनम्`, `२ दिने`, `३ दिनानि`).

Every string is a draft for the consumer's reviewer; the ones least
certain are listed in the hand-back and in `consumers/addendum-3.md`.

**The composed text, drafted (SR-38).** `hi-Deva-IN` and `sa-Deva` carry
the eight composed namespaces `ne-Deva-NP` carries (`sdk.reason`,
`sdk.condition`, `sdk.phala`, `sdk.reading`, `sdk.karaka`, `sdk.aspect`,
`sdk.naming`, `sdk.day`; 107 messages each), written by hand from the
English and the Nepali, every placeholder, `.input` and selector kept,
and each namespace drafted in `_meta.json` until Q42's reviewers sign it.
`sa-Latn` derives all eight beside `sdk.calendar` (`DERIVED_MESSAGES`)
and keeps the marks; its day sentences open with a capital, as the
English ones do (`SENTENCE_NAMESPACES`), and the rest are phrases a
reader sets inside their own text. The rashifal's four lines
(`sdk.rashifal`: Saturn's standing, a transit that may pass, an ingress,
a station) are written in `sa-Deva` and derived the same way (SR-151,
C2333); they are phrases like `sdk.reason`'s gochar lines, which they
follow. `sdk.phala` is entity forms with no
words of its own, the same in every locale. What a reviewer should read
first:

- Hindi numbers a house or a pada as Hindi panchangas print it, with
  the Sanskrit ordinal (`पंचम भाव में`), which takes a postposition
  unchanged. A rank is abbreviated by Hindi's CLDR ordinal categories
  (`१ला`, `३रा`, `४था`, `६ठा`, `५वाँ`).
- Sanskrit's entity names are stems, so a sentence gives each its case
  through the slot: a compound (`मेषराशौ`, `गुरुदशा`, `सूर्यग्रहेण`), the
  visarga every graha stem takes in the nominative (`गुरुः`, `शनिः`), or
  `इति` after a term cited as itself (`बाल इत्यवस्थायाम्`). A list of
  names stands uninflected in apposition (`भागिनो ग्रहाः: …`). No sandhi
  is made across a slot (`सूर्यः अस्तङ्गतः`), and a point takes the
  masculine visarga (`लग्नः`) where the neuter is as usual.
- Sanskrit has neither CLDR rule, so the twelve houses and four padas
  match exactly (`प्रथमे भावे` … `द्वादशे भावे`), and a count matches 1
  and 2 for its dual (`२ अक्षरे`), as a duration does.
- The naming clauses follow the gṛhyasūtras' own words where they have
  them (`घोषवदादि`, `द्व्यक्षरं चतुरक्षरं वा`, `पुंसो युग्माक्षरम्`).

Each composed sentence now answers in the locale asked, so a day in
sentences (`day-in-sentences.md`) answers Hindi and Sanskrit as drafts.

## 7. Validation

The gates, in one report with a coverage table and diagnostics sorted
errors first: every message parses (offset reported); metadata is sound
(numbering system known, contexts distinct, fallbacks loaded, the chain
ending in the base, list patterns holding `{0}` and `{1}`); no key
outside the base; strict locales complete; a translation uses only the
base message's parameters with agreeing types (a warning when it drops
one, or adds markup the base lacks); every selector key is valid for
its type (a plural category the locale produces, a value of the
context, an entity key or a gender); `:msg` targets and the
`pattern=` a date, time or ghati function names exist in the base; a
translation that links another message with `:msg` forwards every
parameter and is not asked to name them; a matcher cannot select on a
date, time or ghati; the catalogue is the authority for entities: an entity record's key and an
`:entity` literal must be catalogue keys (an error naming the nearest
key), `kind=` must name a catalogue kind (an error), and a catalogue key
the entity namespace does not describe yet is a warning, since its
record can come later; entity genders are context values and forms match
the base (a warning for a missing form). The report also counts, per
closed catalogue kind, how many members the base locale describes: the
signs and the nakshatras are complete, nine grahas and the Lagna are
described, the rest await the migration of the name tables; reported,
not gated. Fourteen mistakes are proven caught by the tests.

## 8. Packs

`.tpack`, one locale and one namespace per file: magic `TPK1`, format
version 3, flags (none yet, so any set is refused), locale, namespace,
entry count, arena length, a CRC32 of every other byte of the file, a
SHA-256 of the body for the provenance envelope (ADR-0020), the
locale's metadata as JSON (or none, when the pack's bundle carries it),
a key table (16 bytes an entry: key offset and length, kind, value
offset and length) sorted by key, and a byte arena. Messages are source
text; entities are length-prefixed forms, gender and glyph. Reads are
zero-copy and bounds-checked; parsing verifies the checksum and the key
order and decodes values on access. Version 2's CRC covered the body
alone, so a pack whose locale tag, namespace or metadata had one bit
changed loaded under the changed name (found 2026-10-27 by flipping
every bit of a pack at the C ABI, `crates/ffi/tests/pack_refusals.rs`);
version 3 covers the header, and a version-2 file is refused by its
version.

`.tbundle`, one locale with every namespace: magic `TPB1`, format
version, flags, locale, namespace count, a CRC32 of every other byte and
a SHA-256 of the payload;
the payload is the metadata once, an index (namespace name and length),
and the namespaces' packs without metadata, each verified on its own
terms. The bundle is smaller than the separate packs by the metadata it
pays once (§10). `locales_from_packs` rebuilds locales from any mix of
packs and bundles, a pack without metadata being refused unless its
locale is already known; an engine over packs renders the same bits as
one over sources (tested). Per-namespace slicing stays a build option
(`build` against `build --bundle`). Interpretation packs use the same
container with citation fields and a licence.

**Embedded locales are decoded when first read** (2026-11-11). The SDK
embeds every locale as a bundle (about 944 KB for the five) and once
decoded all of them, every message and entity copied into owned text,
before a process's first context could render: about 59,000
allocations and 6.3 MB, though an application reads one locale and its
fallbacks. An engine is now built over `Locales`
(`crates/intl/src/locales.rs`): each locale is either decoded already
(sources, packs, a locale a runtime pack added) or a bundle verified up
front (magic, version, checksums, key order, metadata, so a bad bundle
is refused when the locales are made, as before) and decoded behind a
`OnceLock` the first time an engine reads it. Every reader goes through
one accessor, so listing the locales (`Intl::locale_tags`), looking one
up and choosing it read tags and decode nothing; a render decodes its
locale's chain; `Intl::locales`, the runtime report, the lexicon over
every locale and reading month names in every locale decode what they
read. A locale's plural rules are built the same way, the first time a
plural is selected in it. Engines over clones of one `Locales` (every
context of a process, and each context's forks) share each decoded
locale and its rules; a runtime pack copies only the locale it changes,
for its engine alone, as `Arc::make_mut` did before. Decoding is per
locale rather than per namespace because `LocaleSource`, which
`chain_from` and every resolution hand out, is a public record of
decoded namespaces. Measured on macOS (instructions retired by
`teistro-scenario entry chart.found 0`, the cost record's floor): 71.0
million before, 25.6 million after; the first context's allocations
59,010 (6.3 MB) before, 434 (52 KB) after, and its first Nepali render
then decodes Nepali and English (25,936 allocations, 2.8 MB). Held by
`crates/sdk/tests/lazy_locales.rs` and the unit tests in `locales.rs`,
which also hold every bundle to the same decoding as
`locales_from_packs`.

**What stands, wherever it came from** (decided 2026-09-25). An engine
holds, from the bottom:
- the locales it was built over (the SDK's embedded bundles);
- every pack or bundle loaded at runtime, **in the order it was loaded**,
  each laid over what stands. A message replaces, because it is one
  string. An entity record merges its forms, because a record's forms are
  an open set;
- the overrides, which stand before all of that and keep standing when a
  pack loaded after them replaces the entry beneath.

A binding reads a pack from a blob, a file or a bundle of its own and
hands the engine bytes either way, so where a pack came from is not a
rule. The order the consumer loaded it in is, and `Intl::report` lists it
with each file's hash. Held by
`what_stands_is_the_build_then_each_pack_in_load_order_then_the_overrides`.

## 9. Typed accessors

One model from the base locale (namespaces as groups, messages with
typed parameters in name order, entity kinds with their keys in source
order, contexts, the forms every entity has), one emitter per target.

**An engine pattern takes what any locale's form of it reads.** A typed
accessor renders a message with what its caller passes, and the engine
supplies its own patterns' parameters only when it formats a value
itself. The accessors of `sdk.calendar.time.long12` and `numeric12` were
typed from the English pattern, which reads `$meridiem`, so the Nepali
one, which reads `$dayPeriod`, rendered with a missing parameter. The
model (`Model::of_tree`) now adds to each engine pattern every parameter
the engine supplies (`engine_params`) that another locale's form reads:
the clock's accessors take both `dayPeriod` and `meridiem`, and each
locale reads the one its readers expect.

**A kind's key union comes from the catalogue, not from the locale.** The
model reads its kinds from `sdk.entity`, which is the right source for a
member's **name** and the wrong one for its **key**: a closed catalogue
kind's members are a fact of the catalogue, and a locale that names none
of them does not make the kind smaller. `sdk.phala.state` renders the
`phala` form of `state.COMBUST` — a kind no locale names, because the
vetted tables have no word for being burnt — and every emitter wrote
`state: StateKey` against a type nothing declared. So the model now seeds
a closed kind's members from the catalogue whenever a message names the
kind and the locale names no member of it, and **`check-intl` reads the
key types back out of what it just generated** and fails on a reference
to an undeclared one. That is the second instance of one shape: a
generated file being *up to date* says nothing about its being *right*,
and the gate that would have caught it — the Node and Dart type-checks —
runs in the verify matrix, forty minutes later, on five platforms at
once.

The emitters:

- TypeScript: string unions for contexts and entity kinds
  (`GrahaKey = 'graha.SUN' | …`), `MessageKey`, an `EntityForms`
  interface, a `Renderer` interface, and `messages(renderer)` returning
  nested accessors: `t.sdk.reason.grahaInBhava({ graha: 'graha.JUPITER',
  bhava: 7 })`; `t.sdk.entity.graha.SUN()`.
- Dart: enums with a `key` field, `EntityForms`, a `Renderer` interface,
  and one class per group: `Messages(renderer).sdk.reason.grahaInBhava(
  graha: GrahaKey.jupiter, bhava: 7)`.

- Rust: an enum per context with its `key()`, and a struct per message
  with typed fields (`i64`, `f64`, `String`, the context's enum, the
  catalogue's own enum for `kind=graha`, `Vec<Value>` for a list)
  implementing `TypedMessage { KEY, params() }`, in modules that follow
  the key's segments: `sdk::reason::GrahaInBhava { bhava: 7, graha:
  Graha::Jupiter }`, rendered by `Intl::render_typed`. Entities need no
  accessor: the catalogue's enums are the typed keys. The SDK's own
  namespaces are generated into `teistro_intl::messages` by `cargo xtask
  gen intl` and held by `check-intl`; a consumer runs `teistro-intl gen
  --target rs` on its own `i18n/`.

The generated code holds keys and parameter shapes only, never text
(tested), so a message changes or is overridden at runtime without
regenerating. The TypeScript and Dart surfaces compile clean and reject
wrong usages (six in TypeScript, five in Dart) as compile errors (spike
4's harnesses); the Rust surface compiles as part of the crate. Python
and Java follow the same model with their bindings.

**In the bindings.** `cargo xtask gen intl` writes the accessors into
both packages beside the Rust ones, and `check-intl` holds all three to
the sources: `bindings/node/lib/messages.js` with its declarations
`messages.d.ts` (a `.js` and a `.d.ts` rather than a `.ts`, because the
package ships no compiler), and `bindings/dart/lib/src/messages.dart`.
Each accessor wraps its parameters as the engine's JSON takes them
(`{"$entity": "graha.JUPITER"}`, `{"$date": {...}}`), so a caller passes
a key or a value and never a tagged object. A context reaches them
through the layer:

```js
ctx.messages.sdk.reason.grahaInBhava({ graha: 'graha.JUPITER', bhava: 7 });
ctx.entity('graha.SUN').name;
```

```dart
ctx.messages.sdk.reason.grahaInBhava(graha: GrahaKey.jupiter, bhava: 7);
ctx.entity('graha.SUN').name;
```

An entity's forms come from a boundary entry point of their own,
`ts_intl_entity`, which hands back every form the locale gives (`name`,
`prose`, `iast`, `short` and any it adds), the glyph and the gender as a
JSON object lent until the next call; a key the locale chain does not
carry is `UNSUPPORTED` naming the locale that was asked. In Dart the
accessors are their own entry point (`package:teistro/messages.dart`),
because the locale's names are its own and one of them (`Gender`) is a
word the catalogue uses too.

## 10. Performance budget and benchmark

Budget: a render under 5 µs, a pack lookup under 1 µs, a pack of ten
thousand entries verified under 5 ms, a locale loaded under 1 ms per
thousand entries. The benchmark is `crates/intl/benches/intl.rs`
(criterion, over the SDK's own sources), measured in one session on
2026-09-06 (release, Apple Silicon; rows compare within the table):

| operation | measured |
|---|---:|
| render: a literal | 0.34 µs |
| render: an ordinal select with an entity | 2.28 µs |
| render: an entity and a zodiac angle | 2.01 µs |
| parse: a matcher with two declarations and three variants | 2.21 µs |
| pack: build the Nepali entity namespace | 7.50 µs (49 entities) |
| pack: parse and verify it | 1.42 µs (6.2 KB) |
| pack: look up `graha.SUN` | 0.50 µs |
| bundle: parse and verify the Nepali locale | 2.92 µs (8.4 KB, two namespaces) |
| engine: build from every pack, plural rules included | 68 µs (four packs) |

Sizes (`teistro-intl report`): the English entity namespace 49 entries, 7 097 source bytes, 4 989 pack bytes; its reason namespace 13 entries, 1 464 against 1 965 (the metadata is the overhead of a small pack); the Nepali entity namespace 8 298 against 6 215, its reason namespace 1 944 against 2 470; the English bundle 6 692 bytes against 6 954 for its two packs, the Nepali 8 404 against 8 685. The generated surfaces: TypeScript 109 lines (6.3 KB), Dart 257 (8.5 KB), Rust 286 (9.3 KB), no message text in any (tested).

## 11. Tests

Parser unit tests per construct with error offsets; the round-trip
property test; robustness property tests; evaluation tests in both
languages for every function and selector kind, including fallback,
missing keys and missing parameters; the catalogued value and the
catalogue's sign keys; the generated typed messages rendering the same
bits as their keys; validation tests for every gate, the catalogue's
among them; pack round trip, corruption and truncation; the bundle's
round trip, its size against the separate packs, a lone metadata-less
pack refused, corruption and truncation; generator tests for key
coverage and the absence of text; the date functions (`tests/dates.rs`:
the architecture page's Bikram Sambat example `२०८१/०५/१९ गते`, Gregorian
dates in three styles and both locales, a Julian date through the linked
patterns, an era's year and short form, `pattern=`, the conversion
`calendar=BIKRAM_SAMBAT` against the calendar crate's own answer, an
unknown calendar warned, times, a datetime, ghatis, durations
pluralised, the defaults with their warning when a locale declares no
patterns, the number options, the analysis's types and links); the
command line's value parsing and `extract`; the runtime API: an override standing before the entry and the
fallback, refused when it does not parse, cleared back, a pack adding a
namespace, a replacement rendering anew, a bundle adding a selectable
locale that falls back to the base, the report; the language harnesses
under `spikes/04-teistro-intl/harness/` (44 tests and a doctest in the
crate). To come: fuzzing under
`cargo-fuzz` and cross-binding rendering parity on a snapshot set.

## 12. Localisation

This page is the localisation layer; the SDK's namespaces are
`sdk.entity`, `sdk.state`, `sdk.rule`, `sdk.reason`, `sdk.ui`,
`sdk.calendar` and `sdk.glyph`, with `sdk.entity` and `sdk.reason` shaped
here.

## 13. Open questions

- Bidi isolation around interpolated values in right-to-left locales
  (the grammar's bidi marks are accepted; rendering policy is open).
- Whether `:entity` form names are a closed set per catalogue kind or
  open per locale (open in the spike).
- The twenty baseline entity types without a catalogue kind, and the
  synonyms the engine's names carry (not a form yet).
- The date functions' next step: abbreviated month names for Nepali (the
  locale links the full names). Day-period ranges per locale, `:duration`
  over several units and an instant read in a zone (`timeZone`) are done
  (§5), and the precedence of packs loaded from several places is decided
  (§8).
- The reverse transliteration
  (IAST to Devanagari) and the other scripts of §"Axes that are not the
  language" (Tamil, Bengali).
