# Festival rules: deciding the day of an observance

Status: `building`, 2026-10-01: §6 steps 1 to 5 built, Ekadashi's (§8) held to the text's twelve examples and to four years of a published almanac, and Nepal's rules (§9) held to the committee's printed days, with the `NEPAL` pack's reading agreeing on all 29 (§9.5, §9.7), and the monthly full-moon fast on all 24 (§9.6); 2026-10-20: the `NEPAL_PANCHANGA` pack's 58 fitted rules and 13 counted days written, their 132 printed days awaiting the pass (§10). Written from the source
before any code; §4 is as built, and says where the building corrected
it.

Derives from `01-research/feature-universe/08-panchanga-calendar-muhurta.md`
(festivals and vratas "as calendar rules", P1 as a rule pack; its closing
checklist asks for "the festival rule-pack format" so a published
calendar can be both data and computed rules, with a diff), from
`02-architecture/04-calendar-time-architecture.md` ("festivals are
region-scoped rule packs … each rule cited; the engine never privileges
one region's determination"), and from the roadmap, which puts
"festival rule-pack **hooks**" in Phase 7 and the festival rule
**packs** in v1.x. This page is the hook: the format, the evaluator and
a first set of rules small enough to hold each one to its source.

## 1. What the source says

*Dharmasindhu* (Kashinatha Upadhyaya, 1790; rank 1), in the 1888
Nirnaya-sagara edition on the Internet Archive
(`in.ernet.dli.2015.513461`). The edition is out of copyright, and its OCR can be
searched though it garbles digits. Every number below was read off the
page image (the PDF's page is the printed page plus 23). The
condensed English on the Kanchi Kamakoti site is too thin to settle a
rule and is not cited.

**The governing principle** (pp. 5–6). An observance takes the tithi that
*pervades the time of its rite*, its **karmakala**: "कर्मणो यस्य यः
कालस्तत्कालव्यापिनी तिथिर्ग्राह्या". Vinayaka's vow is worshipped at
midday, so its tithi is the one present at midday. When the tithi
pervades that time on both days or on neither, or on part of it, the
day is settled by the **yugma** verse and the like.

**The yugma verse** (p. 6) pairs the tithis that are "of great fruit"
joined: 2 with 3, 4 with 5, 6 with 7, 8 with 9, 11 with 12, 14 with the
full moon, and the new moon with the 1st. The text spells the reading
out: the 2nd is taken joined to the 3rd, and the 3rd joined to the 2nd.
So the first of a pair is taken on the day it runs into its partner (the
**later** day), and the second on the day its partner runs into it (the
**earlier** day). The 10th and the 13th are in no pair. A festival's
own verse can overrule it: Ganesha's 4th is praised joined to the 3rd,
the pair's reverse.

**The parts of the day** (p. 6). The day is divided into five: *pratah*,
*sangava*, *madhyahna*, *aparahna* and *sayahna*. *Pradosha* is three
muhurtas after sunset. Janmashtami's section (p. 49) takes *nishitha*
as the middle of the night, and adds that "coarsely" it is the eighth
muhurta of the night. Ekadashi's (p. 11) puts *arunodaya* at four
ghatis before sunrise.

**Six cases, and two tables** (pp. 6–7). For the *ekabhakta*, the meal
taken once at midday, the text lists the cases between an earlier and a
later day:

| case | the tithi at the rite's time | *ekabhakta* (madhyahna) | *nakta* (pradosha) |
|---|---|---|---|
| 1 | on the earlier day only | earlier | earlier |
| 2 | on the later day only | later | later |
| 3 | wholly, on both | by yugma | later |
| 4 | on neither | earlier ("the secondary time is pervaded") | later |
| 5 | in part on both, equally | earlier | later |
| 6 | in part on both, unequally | by yugma if the tithi suffices for the rite on both, else earlier | the one with more, if the excess suffices for the rite, else later |

The two columns differ on four of the six cases. **What a rite decides is
a table, not a principle**, and the table is the rule's to carry.

**Worked examples, Janmashtami** (p. 49). The niśītha of the eighth
tithi, with its examples in ghatis after sunrise at which the 7th ends
and then the 8th ends on the following day:

| 7th ends | 8th ends | case | the text takes |
|---:|---:|---|---|
| 40 | 42 | earlier only | earlier |
| 47 | 46 | later only | later |
| 42 | 46 | both | later |
| 47 | 42 | neither | later |

On an equinoctial day of 30 ghatis, the night's middle is ghati 45 and
its eighth muhurta ghatis 44 to 46, and every row agrees with both. The
text also says the 8th counts as present at niśītha if "even a kala" of it stands at the end of
the night's first half. So niśītha is an **instant** there, not an interval.
A second table (p. 49–50) adds the Rohini nakshatra joined at
niśītha, which outranks the tithi alone.

**Worked examples, Ekadashi** (pp. 11–12). The 11th is *viddha*, pierced,
if the 10th touches its sunrise. It is touched at **arunodaya** for
Vaishnavas, the 10th lasting past 56 ghatis, and at **sunrise** for
Smartas. A pierced 11th is left and the 12th fasted. An unpierced one is
of four kinds, by which of the 11th and the 12th stand past the next
sunrise (*adhikya*). Each kind has an example and the schools
differ: with the 11th alone in excess Vaishnavas fast the later day and
Smarta householders the earlier. With both in excess, all fast the
later. With neither, all fast the earlier.

**The other festivals the first set carries**:

- **Rama Navami** (p. 33): madhyahna. Earlier only: earlier; on both or
  neither: later, because the 9th pierced by the 8th is forbidden, "even
  one pervading only part of madhyahna". Some would take the pierced one
  when the later day's 9th lasts less than three muhurtas.
- **Vijaya Dashami** (p. 71): aparahna. Later only: later. Both, or
  neither: earlier, when Shravana joins the 10th on both days or on
  neither. When it joins on one day only, that day. The earlier day with
  aparahna alone yields to a later day on which the 10th lasts three
  muhurtas and Shravana joins it *there only*. The Nirnaya-sindhu adds
  that Shravana must stand in that day's aparahna, and the text endorses
  it. In the author's own view, the later day with aparahna alone yields
  to the earlier when Shravana joins the 10th only on the earlier
  evening.
- **Lakshmi puja** (p. 77): the new moon at pradosha. Later only or both:
  later. Earlier only: earlier. Neither: the text records two opinions.
  And when the new moon holds the later day's sunrise and lasts more than
  a ghati past its sunset, the text says there is no doubt: the later
  day.

## 2. What the baseline engine does

It computes no festival. Its backend scrapes two published Nepali
calendars and reconciles each scraped event name with a curated
catalogue by exact alias, sending the rest to a triage queue rather
than guessing. The vratas, Ekadashis and sankrantis are deliberately
not catalogued. There is therefore nothing to migrate and nothing to
hold the SDK to. The closing checklist's "diff" between the published
calendar and the computed rules is what §5 measures.

## 3. Forks

| # | fork | default | the other reading |
|---|---|---|---|
| C168 | what a muhurta is inside a window | **a fifteenth** of the day or the night, the arc the almanac already cuts | two ghatis, 48 minutes, whatever the season |
| C169 | niśītha | **the night's middle**, an instant (p. 49's "even a kala") | the eighth muhurta of the night, an interval |
| C170 | "equally", in case 5 | **the extents equal to the second**, the comparison stated, never a tolerance invented | a tolerance the rule names |
| C171 | the month of an observance | **the nija month**: an adhika month holds no festival unless the rule says so | the rule names an adhika month as well |
| C172 | the two days | **the sunrise day the tithi begins in and the next**; when the tithi holds two sunrises, the two days it holds them on | — ; stated so that case 4, where neither window meets the tithi, still has an earlier and a later day, and checked against p. 49, whose "later only" example begins after the earlier day's niśītha |
| C173 | Lakshmi puja when neither day holds pradosha | **the earlier**, as when the earlier alone holds it (p. 77's "evam … abhave 'pi") | the *Purusharthachintamani*'s reading the same page records, which moves it to the later day when the new moon there lasts past three yamas |
| C175 | Janmashtami for the Vaishnava schools | **built (SR-17)**: *Dharmasindhu* gives the Smarta rule, which `DHARMASINDHU` keeps; *Hari Bhakti Vilasa* 15.358–374 gives the Vaishnava, the `GAUDIYA` pack's `JANMASHTAMI_VAISHNAVA` (§8.10), the later day in each year the two part (`festival-measured.md` §1) | — |
| C176 | a ghati inside a window | **a thirtieth** of the daylight after sunrise or of the night after sunset, as C168 takes a muhurta | 24 minutes whatever the season; the difference moves Lakshmi puja only when the new moon ends within minutes of a ghati past sunset |
| C174 | the yugma verse and the dark fortnight's 14th and 1st | **unpaired**: the verse joins the 14th to the full moon and the new moon to the 1st, which are the bright 14th and the bright 1st | pairing the dark 14th with the new moon and the dark 1st with the full moon, which the verse does not say |

The five-part day (p. 6) is the default of every day window. Aparahna in a
three-part day, the other common reckoning, is a window the rule may
name instead. It is not a fork of the evaluator.

## 4. The design

### 4.1 A rule

```rust
pub struct FestivalRule {
    pub key: String,          // "JANMASHTAMI", the pack's own key
    pub source: String,       // "Dharmasindhu pp. 49-50: …"
    pub month: Masa,          // under `convention`, amanta by default
    pub convention: Convention,
    pub tithi: Tithi,         // the paksha is the tithi's
    pub in_adhika: bool,      // C171
    pub at: Window,           // Sunrise | Part { part } | Pradosha | Nishitha
    pub decide: Vec<Guard>,   // the first whose predicates all hold decides
    pub otherwise: Choice,    // Earlier | Later | ByYugma
}

pub enum Predicate {
    Case { case: Case },                                       // the six of §1
    Joined { day: Which, nakshatra: Nakshatra, at: Option<Window> },
    Stands { day: Which, nakshatra: Nakshatra, at: Window },   // whatever the tithi
    Lasts { day: Which, from: Edge, ghatis: u8 },              // past its sunrise or sunset
}
```

**No predicate is free text and none is open-ended.** The four rules
shipped are each a table of the six cases, plus a nakshatra joined and
a minimum length. `FestivalRule::check` refuses what could not be
judged, naming the field: the yugma verse asked of a tithi it pairs
with nothing (C174), a ghati count outside a daylight's or a night's
thirty, or an empty key.

**What the building corrected.** The draft carried two more
predicates, *pierced* and *outlasts*, so that Ekadashi could be a guard
list too. Worked through its examples, it cannot be one. Its two days
are the eleventh's own sunrise day and the twelfth's, not the two days
the eleventh touches, and in two of its eight kinds the fast moves to a
day that pair does not contain. Its decisions also differ by school
*and* by stage of life. Ekadashi is §6 step 5, built and tested against
its own twelve examples. The draft's *greater extent* choice asked
whether the tithi is "enough for the rite", and that asks for a rite's
duration, which the text does not give. No shipped rule needs it, so it
is not offered.

The measured pass corrected two rules and one predicate. Lakshmi puja
shipped as "later unless the earlier alone, or neither, holds
pradosha", so a new moon that touched the later day's pradosha for
minutes took the later day. p. 77's "a ghati past sunset" is the
condition that decides it. `Lasts`, which counted muhurtas from sunrise,
now counts ghatis from sunrise or sunset (C176). Vijaya Dashami's
exception read Shravana joined on the later day where the text says
joined *there only*, and it lacked the Nirnaya-sindhu's condition,
which needs the nakshatra in a window after the tithi has ended. That
condition is `Stands`. Both were found against the published days, and
both are held by synthetic-day tests.

### 4.2 What is answered

```rust
pub struct Observance {
    pub rule: String,
    pub day: CalendarDate,
    pub tithi: Interval,        // the occurrence judged
    pub case: Case,
    pub extents: [Extent; 2],   // each day's window, and the fraction of it the tithi held
    pub decided_by: Decided,    // Guard { index } or Otherwise
    pub choice: Choice,
    pub margin_seconds: f64,    // how far the day's instants may move before it changes (§7.5)
}
```

As in the muhurta search, the answer reports the clauses and names the
guard that decided, so a reader who follows another authority sees
exactly where it would part. An occurrence no day can be given to, at
the edge of the days or on a polar day, is listed in `unjudged` with
its reason, beside the observances.

### 4.3 The pack and the reach

A pack is a list of keyed rules. The SDK ships
`FestivalRule::dharmasindhu()`, the rules of §1, each citing its
page. A consumer spells out another as a JSON record the façade reads, the
way `MuhurtaRequest` reads activity rules, and may take the shipped one
and replace a rule by key. The façade answers
`sdk.almanac().festivals(from, to, place, clock, &pack)` over days it
founds once, beside the almanac (`festivals_with_days`), as the muhurta
search does.

The evaluator is pure over `FestivalDay` values, which a `Panchanga`
gives and a test writes by hand. The windows divide the day's own
daylight and night, the tithis and nakshatras are the `Limbs` spans
with their whole bounds, and the month is `LunarMonth`. An occurrence
beginning just before the range can fall inside it, and one at the end
needs the day after (two, when the tithi holds two sunrises). So the
façade widens the days it founds by one before and two after, and
reports that it did.

## 5. What is measured

1. **The page's own examples.** Janmashtami's four rows (and, with
   step 5, Ekadashi's twelve) are unit tests on a synthetic day of
   sixty ghatis (`crates/panchanga/tests/festival.rs`). The expected
   answer is the book's, not a reading of its prose.
2. **Every rule, every year, over a real sky.** A pass evaluates the
   shipped pack at Delhi, the place of the list it is held to, for a
   decade. It counts
   each case that occurred and each guard that decided. A guard no year
   reaches is listed with its reason, as the muhurta ABI test does for
   clause kinds.
3. **Against the published calendars.** The observed dates the
   Government of India publishes as holidays are facts. Nepal's committee's
   printed days are read too (`festival-measured.md` §4). The
   pass compares each shipped rule's day with them. Every disagreement
   is named with its cause: another school, another window, a published
   day decided by administration. It is never absorbed as a tolerance.

## 6. Order of work

1. **Built**: the types, the evaluator (`teistro_panchanga::festival`)
   and the synthetic-day tests (§5.1), proved red by breaking a rule
   and the verse.
2. **Built**: `sdk.almanac().festivals(from, to, place, clock, &request)`
   over days founded once, widened by two days before and two after, so
   that a whole year can be asked for. A rule is refused by its place in
   the request (`rules[2].decide.when.ghatis`). Over 2026 at Delhi each
   shipped rule falls once, in its season, with nothing unjudged. The
   widening is founded as runs of its own (§7.1, step 4).
3. **Built**: the measured pass (`cargo xtask festival`, gated in
   fast-check) and `festival-measured.md`. It corrected two rules
   (§4.1). What remains apart from the published days is the 2024
   Lakshmi puja, for which the text gives the later day beyond doubt and
   the list takes the earlier. The Vaishnava Janmashtami (C175) parted
   until SR-17 held it to the `GAUDIYA` pack's rule (§8.10).
   The two guards no year of the decade reached each cite the crate test
   that reaches them, and the pass checks that the test exists.
4. **Built**: the boundary and the bindings (§7). `FestivalRequest`
   amends a pack rule by rule, `festivals_json` on the panchanga request
   carries it, and the `festivals` section answers it in every binding.
   `sdk.almanac().asked` founds the days once when muhurta and festivals
   are asked together. The parity runners ask the shipped pack and the
   pack amended by a rule of the runner's own, and all five agree.
5. **Built**: Ekadashi (§8), both schools, held to pp. 11–12's twelve
   examples and to a published almanac's Smarta, Gauna and Vaishnava
   dates (`festival-measured.md` §3). The `DHARMASINDHU` pack carries
   the three Ekadashi rules beside the karmakala ones, an item with a
   `vedha` is read as one, and every binding reads `ekadashis` back; the
   parity runners print each fast, and all five agree.

## 7. At the boundary

Derived from how the muhurta search crossed
(`muhurta-at-the-boundary.md`) and from reading the façade as built.

### 7.1 What reading the façade found

- **The days would be sealed twice over, differently.** A C request's
  `days` section is the caller's range, sealed as `of_each` seals it.
  The rules need a day before it and two after (§4.3). Slicing the
  widened run would carry its provenance, whose input hash names the
  wider range, so a binding would get days whose hash differs from
  `of_each`'s for the same range. **The widening is founded as three
  runs instead**: the day before, the caller's range, and the two days
  after. The middle run is exactly `of_each`'s, and nothing is founded
  twice. This also removes the chunking loop, because the caller's range
  is already held to the almanac's limit.
- **A pack could not be amended, though §4.3 promised it; it can now**
  (`crates/sdk/src/festival_request.rs`). In Rust a
  consumer edits the `Vec`. A binding sends a record, and spelling out
  four rules to change one is a dead end. The record takes a list whose
  items are either a pack's name or a rule. A later rule replaces an
  earlier one with the same key, in its place.
- **Two rules with one key are accepted today.** The answer names an
  observance by its rule's key, so two such rules would give two
  answers a reader cannot tell apart. The request refuses the second,
  naming `rules[i].key`.

### 7.2 The request

```rust
let asked = FestivalRequest::from(FestivalPack::Dharmasindhu).with_rule(my_lakshmi_puja);
let found = sdk.almanac().festivals(&from, &to, &place, clock, &asked)?;
let FestivalDays { days, day_hashes, answer } =
    sdk.almanac().festivals_with_days(&from, &to, &place, clock, &asked)?;
```

The record a binding writes as `festivals` (`festivals_json` in C) is
read by `FestivalRequest::from_json`:

| Key | Type | Default |
| --- | --- | --- |
| `rules` | `"DHARMASINDHU"`, or a list whose items are `"DHARMASINDHU"` or a `FestivalRule` in its serde spelling; a later rule replaces an earlier one with its key | required |

A catalogue member may be written bare or in full, as for every
request. A refusal names its path: `festivals.rules[2].decide`.

### 7.3 The answer

The `festivals` section holds canonical JSON, the envelope
`{value, provenance}` of `Observances`. Its catalogue members are
written in full: the day's calendar and era, the only ones the answer
names. The envelope is sealed over exactly those bytes, as muhurta's
is. The provenance carries `festival.days`, the widened range.

- **Node and wasm** hand it through deep-frozen as `almanac.festivals`,
  typed in `index.d.ts`. A typecheck fixture reads an observance's rule
  key and `decidedBy` back.
- **Python** builds frozen dataclasses, and **Dart** sealed final
  classes, as for muhurta.
- **The parity runners** print every observance (rule, day, case,
  guard, choice, the tithi's start and both extents) and the content
  hash, for the shipped pack and for the pack with one rule replaced,
  and all five must agree.

### 7.4 Errors

| Case | Error |
| --- | --- |
| Malformed `festivals_json`, an unknown pack or field | `INVALID_ARG` naming the key under `festivals` |
| A rule `check` refuses, or a key given twice | `INVALID_ARG` on `festivals.rules[i].<field>` |
| The range | the almanac's own refusal, which comes first |

### 7.5 A year, cheap and kept (P1-2)

**Only what the rules read.** `festivals` founds its days as
`FestivalDay`s (`Almanac::festival_days`): the sunrise, the sunset and
the next sunrise, the lunar month and the tithi and nakshatra spans.
The kaalas, choghadiya, horas, muhurtas, omens, the Sun's signs, the
ritu and the Moon's rises and sets are not computed; the last are most
of a day's engine requests. Each part is taken by the same steps over
the same carried memo as `Almanac::between` takes it, so each is that
day's panchanga value to the bit. `festivals_with_days`, which hands the
days out too, still founds them in full and views them.

The claim is gated rather than argued:
the Teimeris adapter's `festival-agreement` binary asks both paths for
every year from 2000 to 2100 at Kathmandu, Delhi and Sydney, under both
setups over Teimeris, with every shipped pack's rules at once, and
fails on the first year whose answers differ, value or stamp
(`docs/05-testing/app-speed-measured.md` has the time).

**Kept.** The answer is sealed, and an app keeps a year under the
provenance's answer key (`serial-and-the-envelope.md` §3, *The answer
key*): the request (the range, the place, the offset and the rules),
the settings, the SDK, the engine and its data. It is reused until that
key changes and recomputed when it does.

**Another place.** Every comparison a rule makes is between an edge of
what it read, a tithi's or a nakshatra's, which is where the sky put it
and does not move with the place, and an instant drawn from the day,
which does: a sunrise, a fifth of the daylight, pradosha, nishitha, a
ghati count from an edge. So each observance carries
**`margin_seconds`**, the least time between any such edge and any such
instant on its two days (the sunrises and the next sunrise too, which
choose the pair). The day stands at any place whose instants each lie
within that of these. An app grouping places compares it with how far
its other place's sunrise and sunset move, which it has already: a
degree of longitude in one time zone is four minutes. A decision between
two equal parts (C170) has no room at all and reports 0. An Ekadashi
fast is decided by its own clauses (§8) and carries its own: the least
time between an edge of the 10th, the 11th or the 12th and the instants
those clauses read, the sunsets that give the 11th its own day, that
day's sunrise (and its arunodaya under a Vaishnava vedha) and the two
sunrises after.

## 8. Ekadashi

Derived from pp. 11–12, read off the page images (PDF pp. 34–35), before
any code; §6 step 5.

### 8.1 What the text says

**Two vedhas** (p. 11). *Arunodaya* is four ghatis before sunrise. The
10th entering "even a pala" past 56 ghatis pierces at arunodaya, which is
the Vaishnavas' concern. The 10th standing a pala past "the sixty-ghati
sunrise" pierces at sunrise, which is the Smartas'. Both counts run
from the 10th's own sunrise. A pierced (*viddha*) 11th is left, and for
Vaishnavas the 12th is fasted.

**Excess** (*adhikya*) is "standing past sunrise". The 11th is in excess
when it holds the next day's sunrise, and the 12th when it holds the
sunrise after that. That makes four kinds: the 11th alone, the 12th
alone, both, or neither. With the two vedhas there are eight.

**The notation.** Each example lists almanac lines, the ghati at which
a tithi ends past a sunrise. `60 । 1` is two lines: a tithi that fills
a day and ends a ghati past the next sunrise. *kshaya* marks one that
holds no sunrise at all.

| | 10th | 11th | 12th | vedha | excess | text |
|---|---:|---:|---:|---|---|---|
| V1 | 55 | 60 । 1 | kshaya 58 | none | 11th | Vaishnava later; Smarta householder earlier |
| V2 | 55 | 58 | 60 । 1 | none | 12th | Vaishnava the 12th's day; Smarta earlier |
| V3 | 55 | 60 । 1 | 5 | none | both | all later |
| V4 | 55 | 57 | 58 | none | neither | all earlier |
| S1 | 58 | 60 । 1 | kshaya 58 | arunodaya | 11th | householder earlier; renunciant, Vaishnava later |
| S2 | 4 | 2 | kshaya 58 | sunrise | 11th | as S1 |
| S3 | 58 | 60 । 1 | 4 | arunodaya | both | all later |
| S4 | 2 | 3 | 4 | sunrise | both | all later |
| S5 | 58 | 59 | 60 । 1 | arunodaya | 12th | Madhava: Smarta earlier; Hemadri: all later |
| S6 | 1 | kshaya 58 | 60 । 1 | sunrise | 12th | Smarta later "because pierced"; Vaishnava later |
| S7 | 57 | 58 | 59 | arunodaya | neither | Smarta earlier; Vaishnava later (57 > 56) |
| S8 | 2 | kshaya 56 | 59 | sunrise | neither | Smarta earlier; renunciant, Vaishnava later |

The text sums it up in its own words. With both in excess, or the 12th
alone, a Smarta leaves a pierced 11th, "and not otherwise". A Vaishnava
leaves every pierced kind that has an excess, and S7 and S8 show a
pierced one with neither is left too. The renunciant list covers yatis,
the desireless householder, the forest-dweller, widows and those
seeking release. They take the later day in S1, S2 and S8. Those
"desiring Vishnu's favour" fast both days, "some say".

**The closing** (p. 12). "Today" the learned set aside Hemadri's view
and the distinction of desire, and give every Smarta decision by
Madhava. "न तु क्वचिदुपवासद्वयं ... एकं परोपवासं वा": they give
*neither* two fasts *nor* one later fast for all in S5. The first
draft of this page dropped the "वा" and read it the other way. That
contradicted V2 and was refused by the published almanac (§8.4), which
is what sent the clause back to the page image (C182).

### 8.2 Which day is the 11th's (C181)

**D1 is the day in whose daylight the 11th begins; one beginning at
night belongs to the next day.** Equivalently, it is the first day
whose sunset follows the 11th's start. D2 is the day after. A kshaya
11th is at least 47 ghatis long and ends before a sunrise, so it
always begins in daylight. That means it needs no case of its own:
D1 is the day it runs in (S6, S8).

The first draft chose another rule that fits all twelve rows: "the day
after the 10th's own sunrise day", which makes S2's and S4's pierced D1
a vriddhi 10th's second sunrise. It rejected the rule above as moving
the fast off the sunrise-tithi day, "which no almanac does". Measured,
the almanac does. In 2024 (Papankusha) and 2025 (Devutthana) the 10th
ended about three hours after sunrise and the 11th held the next
sunrise for minutes. The almanac gives the Smarta the day the 11th
began in, and the renunciant and the Vaishnava the next, S2's pattern,
with no vriddhi 10th. The draft's rule parted on both.

### 8.3 The design

An Ekadashi rule is not a `FestivalRule`. Its two days are D1 and D2,
not the pair a karmakala rule uses. Its facts are a vedha and a kind,
not one of the six cases. What decides is a table:

```rust
pub struct EkadashiRule {
    pub key: String,          // "EKADASHI_SMARTA"
    pub source: String,
    pub vedha: Vedha,         // Arunodaya | Sunrise
    pub table: EkadashiTable, // pure: [Fast; 4], pierced: [Fast; 4]
}
pub enum Fast { Ekadashi, Dvadashi } // D1, D2
```

The kinds are ordered 11th alone, 12th alone, both, neither. The pack
ships the text's columns, each citing its rows:

| key | vedha | pure | pierced |
|---|---|---|---|
| `EKADASHI_VAISHNAVA` | arunodaya | D2 D2 D2 D1 | D2 D2 D2 D2 |
| `EKADASHI_SMARTA` | sunrise | D1 D1 D2 D1 | D1 D2 D2 D1 |
| `EKADASHI_SMARTA_RENUNCIANT` | sunrise | D2 D1 D2 D1 | D2 D2 D2 D2 |

In S5, `EKADASHI_SMARTA` takes Madhava's D1, which the closing says
present practice follows (C182). Hemadri's D2 for all is one cell a
consumer changes. The renunciant's D2 in S5 is only what "some say"
(केचित्), so the shipped column takes the householder's day. The
renunciants are not named in S7 either, so they keep the Smarta D1
there. The two-fast view is not shipped: the closing refuses it, and
a rule answers one day.

The answer is an `Ekadashi` observance beside the others: the rule, the
tithi (bright or dark 11th) and the lunar month, D1 and D2, the vedha
found (the 10th's end against D1's arunodaya and sunrise), the kind, the
cell that decided, and the day.

**As built** (`teistro_panchanga::festival::ekadashi`), three things moved:

- A cell is the shared `Which`, `EARLIER` for D1 and `LATER` for D2, not
  a `Fast` of its own, because a consumer who writes a karmakala rule
  already spells a day that way. The four kinds are named fields of an
  `EkadashiKinds` (`eleventh`, `twelfth`, `both`, `neither`), not an
  array, so a rule in JSON names each cell it changes.
- The answer is an `EkadashiFast` in its own list, `Observances.ekadashis`,
  beside the karmakala observances: its facts are a vedha and an excess,
  not a case and two extents. `piercedAt` is where the 10th reached,
  whatever the rule's vedha, and `pierced` whether that counts under it,
  so a fast read under one school says what another would see.
- The façade founds two days before a range, not one, since a fast whose
  day is the range's first may have its 10th two sunrises back (§8.4).

Which of the observers' fasts an answer keeps is the setting
`festivals.observer` (`festival-traditions.md`, SR-116): every one by
default, or one tradition's by the setting alone.

### 8.4 What is measured

- **The twelve rows** as synthetic sixty-ghati days, each under each
  shipped rule, asserting the text's day.
- **Drik Panchang's New Delhi lists** for 2023 to 2026: its Ekadashi
  list (the Smarta day, and a Gauna day where the renunciant's
  differs), and its ISKCON list for the Vaishnava. These are held
  against `EKADASHI_SMARTA`, `_RENUNCIANT` and `_VAISHNAVA` in
  `festival-measured.md` §3. The Smarta and renunciant rules fall on
  every published day. The Vaishnava rule parts on three, each a
  fortnight whose new moon holds two sunrises (ISKCON's *Paksha
  Vardhini Mahadvadashi*, a rule *Dharmasindhu* does not state), and
  the pass founds each fortnight to check that it is so. The same list
  is held against `EKADASHI_GAUDIYA` (§8.9), which keeps every one.

**What the measuring corrected.** The first draft parted from the
record on 13 days and was wrong twice. It had read the closing as
"one later fast for all", against its "वा" (C182). And it had chosen
the D1 rule that the almanac refutes (C181). Both were corrected
from the page image and the record together; neither was absorbed.
The façade now founds two days before a range, not one: an 11th
beginning the day before is judged at an arunodaya in the night
before that.

### 8.5 Parana: when the fast is broken (P1-7)

Derived from *Dharmasindhu* p. 19 (1888 Nirnaya-sagara edition) and
*Hari Bhakti Vilasa* 13.238–259 and 13.264–287 (Haridas Shastri's
edition, vol. 2, pp. 855–857), read off the texts, then held to a
published reference (§8.6).

**What the texts say.** Both put the meal on the day after the fast and
inside the 12th: passing the 12th over is "a great fault" (DS; HBV
vv. 238–244 collect six Puranas to the same end). Where the fast itself
was kept on the 12th, the vaishnava's moved fast, the meal is on the 13th
(HBV vv. 264–287, "उपोष्या द्वादशी शुद्धा त्रयोदश्यां तु पारणम्"), and
DS gives the 13th too when "not even a kala" of the 12th is left. The
12th's first quarter is the **hari vasara**, which is passed over before
eating (HBV vv. 257–258, after the *Vishnudharmottara*: "द्वादश्याः
प्रथमः पादो हरिवासरसंज्ञकः । तमतिक्रम्य कुर्वीत पारणम्"; DS: "द्वादशीभूयस्त्वे
द्वादशीप्रथमपादं हरिवासरसंज्ञकमुल्लङ्घ्य पारणं कार्यम्"). Sanatana's
commentary gives it as arithmetic: when the 12th lasts 45 + x ghatis
past sunrise, x ghatis are passed over, which on a tithi of sixty is its
first quarter. A short 12th moves the morning rites earlier, to
arunodaya or past midnight, so that the meal still falls inside it (HBV
vv. 245–250; DS "स्वल्पद्वादशीसत्त्वे रात्रिशेषे आमाध्याह्नान्ताः क्रियाः
सर्वा अपकृष्य कार्याः"), and in extremity the fast is broken with water,
which counts as neither eating nor not (HBV vv. 251–256; DS).

**The window.** DS and the *Nirnayasindhu* name one. DS: with the 12th lasting past midday,
"the meal within the first three muhurtas of the morning, not at midday,
say many; in the afternoon only, say some, since otherwise many rites'
times are obstructed" (प्रातर्मुहूर्तत्रयमध्ये एव पारणं न मध्याह्ने इति
बहवः । बहूनां कर्मकालानां बाधापत्तेरपराह्ण एवेति केचित्). Three muhurtas of
fifteen are the daylight's first fifth, pratah. The many's reading has
no answer when the hari vasara outlasts pratah; the some's answers it.
The *Nirnayasindhu* (Kamalakara; Narayan Ram Acharya's fourth edition,
p. 25) records the same two and takes the second as its own. "Some"
keep the morning even with a long 12th ("सर्वेषामुपवासानां प्रातरेव
हि पारणम्"). Its teachers rule the meal "in the aparahna only"
(अपराह्ण एव कार्यम्), since otherwise many rites' times are obstructed
without cause and the texts move the meal earlier only for a short
12th. The word *pratah* there, they say, may mean the aparahna too.

**The rule.** A `ParanaRule` on an `EkadashiRule` carries:

- `at`: the daylight windows the meal is kept in, in order of
  preference, each a span of the daylight (`Part` or `DayMuhurta`); the
  first that leaves time past the hari vasara and before the tithi
  ends is kept.
- `hariVasara`: whether the 12th's first quarter is passed over.

The answer, `EkadashiFast.parana`, is the parana day (the day after the
fast), the tithi the meal is kept in (the 12th when it stands past that
day's sunrise, else the tithi at sunrise), the hari vasara's end when it
falls after that sunrise, and the window kept, `{span, at, fromBy, toBy}`: the span, the
rule's window it lies in, and each edge's clause (`WINDOW`,
`HARI_VASARA`, `TITHI_START`, `TITHI_END`). `kept` is null when no window leaves time, which the
many's reading gives when the hari vasara outlasts the morning.

**The default** (`EkadashiRule::dharmasindhu()`, each observer):
`[Part(PRATAH), Part(APARAHNA)]` with `hariVasara`: the many's morning,
and the some's afternoon when the morning is lost to the hari vasara.
This is the reading the published reference prints (§8.6). A consumer
keeping the many alone gives `[Part(PRATAH)]`; one following the Gaudiya
calendar's third of the daylight gives `DayMuhurta {1, 5}`, which no
rank-1 text in hand states. The default is decided (QUESTIONS.md Q41,
2026-10-26): it answers every day, keeps *Dharmasindhu*'s two readings in
its order and agrees with every printed reference row.

**The nakshatra bar (C700).** A *Bhavishya* verse bars the meal on
the bright 12ths of Ashadha, Bhadrapada and Kartika while Anuradha,
Shravana or Revati holds (DS p. 81, note: आभाकासितपक्षेषु
मैत्रश्रवणरेवती). The two texts part on it:

- The *Nirnayasindhu* (pp. 79–80) calls the verse and its gloss
  "baseless" (निर्मूलमेव).
- *Dharmasindhu* (pp. 80–81, second pariccheda) answers it by name.
  "Baseless" there means only "not found in Madhava and the root
  works". The Kaustubha and every recent work decide by the verse, and
  "all the learned keep their parana by it".

*Dharmasindhu* narrows it to a share of each nakshatra, after the
*Vishnudharma*: Anuradha's first quarter, where Vishnu sleeps (pp. 41–42,
अनुराधाप्रथमपादयोग एव वर्ज्यः); Shravana's middle third, where he turns
(pp. 56–57, the Shravana "divided in three", its middle "from the 20th
ghati"); Revati's last quarter, where he wakes. When the 12th is so short
that the barred share outlasts it, the bar is set aside and the meal kept
inside the 12th (p. 42, after the Kaustubha). The rites it guards are not
kept in an adhika month (p. 41, नेदं मलमासे कार्यम्).

**The bar, built as a parameter.** `ParanaRule.bars` lists
`NakshatraBar { tithi, month, nakshatra, portion }`, the 11th whose
fast it follows, its amanta month, and the `which`th of `parts` equal
shares of the nakshatra's arc (`{1, 1}` the whole).
`NakshatraBar::dharmasindhu()` gives the three shares above, and
`NakshatraBar::verse()` the verse's whole nakshatras. A bar holds in the
nija month only.

- The barred share is searched at its own bounds
  (`Almanac::moon_arcs`, the Moon's stay between two sidereal
  longitudes), only on a day the nakshatra meets and only for a rule
  that lists bars. Placing a share in proportion through the
  nakshatra's time misses by up to 5.8 minutes, measured over 2,000
  nakshatras, so it is searched rather than placed.
- A share holding a window's start opens the meal at its end
  (`fromBy: NAKSHATRA`); one later in the window closes the meal at its
  start (`toBy: NAKSHATRA`).
- When keeping the bar leaves no window and the share outlasts the tithi
  the meal is kept in, the bar is set aside and the windows read as
  though it were not there (`setAside`). A share ending inside the
  tithi stands though it leaves no window: the rule's windows say where
  the meal may be.
- `Parana.barred` names the bar, the Moon's stay and whether it was set
  aside, when one met the parana day's daylight.

**The default keeps none**, as the published reference keeps none (at
Kathmandu on 7 July 2025 its window opens at 05:14, with the Moon in
Anuradha's first quarter). No default keeps a bar (decided, Q41): one
text calls the verse baseless and the other keeps it, and the reference
keeps none; a consumer keeping *Dharmasindhu*'s
gives `bars: NakshatraBar::dharmasindhu()`.

**What is measured** (`crates/sdk/tests/parana_bar.rs`). Over 2000 to
2035, *Dharmasindhu*'s shares meet 91 parana days at each of Delhi and
Kathmandu (three observers' fasts), 6 of them set aside. The shares'
edges stand where pyswisseph (Moshier, Lahiri) puts the Moon's
crossings, within 40 seconds: the time the Moon takes over the 20″ to
30″ the built-in's theories stand from a modern ephemeris, not the
search's, which meets a whole nakshatra's own search to the millisecond.
At Kathmandu on 7 July 2025 the meal waits for Anuradha's first quarter
to end, at 05:36. One parana keeps no window: on 16 September 2032 the
hari vasara outlasts the morning, Shravana's middle third holds the
afternoon, and the 12th outlasts the share.

**Not built.** The short-12th rites before sunrise are the rites', not
the meal's: the window still opens at sunrise. The Gaudiya
mahadvadashis are §8.9. Other vratas' parana is §8.7.

### 8.6 What is measured of the parana

- **The rule's cases** as synthetic sixty-ghati days
  (`crates/panchanga/tests/ekadashi.rs`): the morning kept past the
  hari vasara, the afternoon when the hari vasara outlasts the morning,
  the 12th's start barring the meal when the 11th stands past the
  parana day's sunrise, no window when the morning alone is asked and
  lost, and a parana rule refused by its field.
- **Drik Panchang's printed parana times** (`crates/sdk/tests/parana.rs`):
  55 rows at New Delhi (2025 and 2026) and 38 at Kathmandu (2025, and
  2026 January to April), every Ekadashi of each list, against
  `FestivalPack::Dharmasindhu`. All 93 fall on the printed day with the
  printed window. Proved red: with the hari vasara not passed over, 19
  rows miss.

**Two conventions the measuring found.** The reference's sunrise is
the refracted upper limb, about four minutes before the SDK's default
root sunrise (the centre, unrefracted); the test asks for the
reference's (`{"day": {"sunrise": {"kind": "NAMED", "which":
"UPPER_LIMB_REFRACTION"}}}`), and a window edge is held to a minute.
The reference's tithi ends stand 1.0 to 1.5 minutes before Swiss
Ephemeris's, to which the SDK agrees within 0.1 minute (C698); an edge
set by a tithi is held to between 0.5 and 2 minutes late. Neither
moves a day, and the parana default is decided (QUESTIONS.md Q41).

### 8.7 Other vratas' parana

Derived from *Dharmasindhu* (1888 Nirnaya-sagara edition) pp. 7, 34,
52 and 90–91, and the *Nirnayasindhu* (Narayan Ram Acharya's fourth
edition) pp. 169–170. Read off the texts, then held to the published
reference's Delhi rows (§8.8).

**What the texts say.**

- **The general rule** (DS p. 7, after Madhava): a fast kept on a
  tithi is broken on the next day at that tithi's end. When the tithi
  runs past three yamas, three quarters of the daylight, the meal is
  taken in the morning, and "this holds everywhere"
  (यामत्रयोर्ध्वगामिन्यां तिथौ प्रातः पारणमिति सर्वत्र ज्ञेयम्).
  Rama Navami's parana (p. 34) is at the 9th's end (नवम्यन्ते पारणां कुर्यात्).
- **Janmashtami** (DS p. 52; NS pp. 169–170): a fast on the tithi
  alone ends at the tithi's end. A fast on a tithi joined with a
  nakshatra ends at the end of both.
  - When the end of one falls by day and the end of both at night, the
    meal is by day at the one's end.
  - When neither ends by day, it is before nishitha at the end of
    either, and at nishitha when one ends just before it.
  - DS refuses the view that the meal then waits for the third day.
  - One who cannot wait breaks the fast at the end of either, or at the
    festival's end in the morning, after the puja and the visarjana
    (अशक्तस्तु एकतरान्तमात्रेऽपि उत्सवान्ते प्रातरेव …).
- **Shivaratri** (DS pp. 90–91):
  - Madhava: at the 14th's end when it ends within three yamas, and in
    the morning inside the 14th when it runs past them.
  - The *Nirnayasindhu*: always inside the 14th, never at its end.
  - DS's own ruling keeps the meal inside the 14th, and at its end only
    when too little of the 14th is left for the day's rites, or for one
    with a new-moon shraddha.

**The rule.** A `FestivalRule` gains `parana`, a list of readings.
Each is answered in order, so a fast with two stated readings gives
both, as the reference prints them. A reading is one of:

- `TITHI_END { nakshatra?, yamas? }`: the end of the tithi, and of
  `nakshatra` too when it joins the tithi within the fast day (sunrise
  to sunrise). This is the Janmashtami rule, and for the tithi alone
  the general one. On the parana day:
  - when every end falls by day (before sunset, or already before
    sunrise), the meal follows the last of them, never before sunrise;
  - when some fall by day, it follows the last of those;
  - when none does, it follows the first end.
  - With `yamas`, when the end falls past that many yamas of the
    daylight, the meal is instead from sunrise to their end (the
    general rule's morning).
- `WITHIN { yamas }`: inside the tithi, from sunrise to the tithi's end
  or to `yamas` yamas of the daylight, whichever is first: the
  *Nirnayasindhu*'s Shivaratri, capped by Madhava's three yamas. A
  tithi already ended by sunrise leaves the meal open from sunrise.
- `SUNRISE`: from the parana day's sunrise, DS's way for one who
  cannot wait.
- `AFTER_WINDOW { at }`: from the end of a window on the fast day,
  as after nishitha. No rank-1 text in hand states it, so no shipped
  rule carries it; a consumer may.
- `NEXT_TITHI`: in the tithi after the fast's, from its first
  daylight: the fast tithi's end when it falls by day, on the fast day
  or after, else the next sunrise (NS p. 139, the Navaratri's parana
  "on the 10th").
- `AFTER_RITE { rite, remnant? }`: after the closing rite another rule
  of the request keeps, on that rule's next day from the fast's, from
  the rite's first instant (its day's sunrise, its tithi's start, and the
  start of the share of a nakshatra its deciding guard joined, the
  last). With `remnant`, when the rite falls later than the day after
  the fast and the fast's tithi stands at that day's sunrise for at
  least so many ghatis, the meal is kept inside the tithi that day,
  sunrise to its end (DS p. 71). A rite no rule of the request keeps is
  refused as `parana[i].rite`. Such a rule is judged after every other,
  so the rite's day is known.

Each answer says its reading, the day the meal falls on (the day after
the fast for most, the fast day itself for a reading that ends on it,
the rite's day after a rite), the instant the meal may begin with what
set it (`SUNRISE`, `TITHI_END`, `NAKSHATRA_END`, `WINDOW_END`, `RITE`),
and, for a window, its end with what set that (`TITHI_END` or `YAMAS`).
`Observance.parana` lists them; it is left out when the rule has none.

**The Navaratri** (DS pp. 69–71, NS pp. 136, 139–140). DS p. 69 takes
the 9th of the puja and the fast joined with the 8th when it stands the
evening's last three muhurtas. P. 70 puts the visarjana on the 10th: of
two, on the earlier when Shravana's last quarter joins it
("श्रवणान्त्यपादयोगे"), by the aparahna, since a visarjana kept for the
nakshatra may fall then; else on the later. P. 71 gives up the vow on
the visarjana's day, after it, and reconciles "the others'" 9th-verse:
when the visarjana falls a day later and the 9th is left at the next
sunrise, the meal is kept inside that 9th. NS p. 139 keeps the parana on
the 10th and calls the 9th-verses baseless. A share of a nakshatra is
`Predicate::Joined`'s `portion`, the Moon's stay in the arc searched at
its own bounds (the bar's search, C700).

**The shipped readings** (`DHARMASINDHU`):

- `JANMASHTAMI`: `TITHI_END { ROHINI }`, then `SUNRISE`.
- `SHIVARATRI`: `WITHIN { 3 }`, then `TITHI_END` (DS's exception).
- `MAHA_NAVAMI`: `AFTER_RITE { DEVI_VISARJAN, remnant: 0 }` (DS), then
  `NEXT_TITHI` (NS), with `DEVI_VISARJAN` the 10th's rule above. Both
  keys are the ones `NEPAL_PANCHANGA` prints these days under; the
  Nepal packs keep their own udaya days and no parana, as the committee
  prints none (C706).
- `RAMA_NAVAMI`: `TITHI_END`. The general rule's morning clause cannot
  arise for it. A 9th that held the chosen day's madhyahna ends before
  the next day's madhyahna, or within a few ghatis of its sunrise when
  the later day was chosen, well inside three yamas. `yamas` is left out
  rather than carried untested.

The reference's "modern" Janmashtami parana, after nishitha, is an
`AFTER_WINDOW` reading at the nishitha window, which no shipped rule
carries.

### 8.8 What is measured of the vratas' parana

`crates/sdk/tests/vrata_parana.rs` holds 20 rows the reference (rank 3)
prints for Delhi: Janmashtami 2023–2026 under both its readings (2026
the main one only), Shivaratri 2023–2028, and the Navaratri 2021–2027
under NS's reading, which the reference keeps (2023's 9th ends a minute
after its sunset, so the meal is the next morning's). A `TITHI_END` edge stands
0.5 to 2 minutes after the reference's, as its tithi ends stand early
(C698); every other edge, the nakshatra's end among them (Rohini on
2024-08-27 is 0.1 minute off), is within a minute. 2027's Janmashtami
is left out: the reference prints the Vaishnava day there (C175), not
the smarta day the rule keeps. The test was proved red by dropping
Rohini from the main reading and by counting one yama more.

`crates/panchanga/tests/vrata.rs` holds the cases the rows do not reach:
a nakshatra that does not join the tithi, a yamas cap on a rule of the
consumer's own, an `AFTER_WINDOW` reading, and the refusals.

DS's own Navaratri reading is printed by no almanac in hand, so five
Delhi rows recomputed with pyswisseph hold it (the same file): 2022
waits for the visarjana on the later 10th, 2024 and 2027 keep the meal
inside the 9th left (the visarjana a day later), and 2026's visarjana is
on the earlier 10th, Shravana's last quarter joining it. It was proved
red twice: without the remnant 2024 and 2027 move to the visarjana's
day, and joining the whole of Shravana moves their visarjana a day
early. `crates/panchanga/tests/vrata.rs` adds the remaining 9th, the
visarjana on the next day, `NEXT_TITHI` on the fast day itself, and the
refusals.

**Not built.** The southern custom (DS p. 71: both rites on the 9th when
the 8th, the 9th and the 10th each stand whole), and Chaitra's
navaratri, which DS pp. 31 and 34 decide as the Sharada's: the same
rules in Chaitra, waiting on a vetted name for their keys.

### 8.9 The Gaudiya Ekadashi and the eight mahadvadashis

As built (`EkadashiRule::hari_bhakti_vilasa`, `MahadvadashiRule`, the
`GAUDIYA` pack). *Hari Bhakti Vilasa* (Gopala Bhatta, with Sanatana's
commentary; Haridas Shastri's edition, vol. 2, Vrindavan 1986) is the
Gaudiya rank-1 text. Its vilasa 12 leaves a pure 11th "for growth
ahead" (12.359's commentary), and vilasa 13 names eight great twelfths
that set the fast (13.265–266): four by the tithis' joining, four by a
bright 12th's nakshatra. `EKADASHI_GAUDIYA` keeps the Vaishnava's
vedha at arunodaya and table (§8.3; 12.359's commentary gives the same
cells), *Dharmasindhu*'s parana windows (the third-of-daylight window
the lists print has no rank-1 citation, Q41), and
`mahadvadashi: MahadvadashiRule::hari_bhakti_vilasa()`.

| kind | clause | the fast |
|---|---|---|
| `UNMILANI` | 13.267: a *sampūrṇā* 11th holds two sunrises and the 12th does not | the second (the table's day; named) |
| `VYANJULI` | 13.268: the 12th alone holds two sunrises, after a *sampūrṇā* 11th | the 12th's first sunrise day (the table's; named) |
| `TRISPRISHA` | 13.269: the 11th at the day's arunodaya and sunrise, the 12th within it, the 13th at its end | that day |
| `PAKSHAVARDHINI` | 13.270: the fortnight's new or full moon holds two sunrises; "leave the 11th, fast the 12th" | the 12th's day: may be the day after both of the 11th's |
| `JAYA`, `VIJAYA`, `JAYANTI`, `PAPANASHINI` | 13.485, 489, 506, 534: a bright 12th with Punarvasu, Shravana, Rohini or Pushya, joined at its sunrise and the next (13.286–287), the 12th lasting to sunset except with Shravana (13.288–289) | the 12th's day |

The first of `kinds` that holds sets the day; `held` lists every kind
that did, so `UNMILANI` with `TRISPRISHA` is GCal's "Unmilani Trisprsa".
`choice` stays the table's cell, so a reader sees what the table alone
gave. The parana of a nakshatra kind is 13.290–291: with the 12th
standing on the parana day, after the nakshatra when the 12th outlasts
it, inside the 12th otherwise; with the 12th gone, inside Rohini or
Shravana and after Punarvasu or Pushya (`ParanaEdge::JOINED_NAKSHATRA`).
When no window leaves time the answer keeps none, as elsewhere; the
joined nakshatra's stay is in the answer for a reader who prints GCal's
"break fast after".

Each measure the text leaves open is a field, with the default every
published list follows (C707 to C711):

| field | default | the other readings |
|---|---|---|
| `trisprisha` | `SUNRISE`: the 11th at arunodaya and sunrise (the Hindi gloss; all 9 published Trisprisha rows) | `ARUNODAYA`, 13.269's letter |
| `joining` | `TWO_SUNRISES` (GCal; Delhi 2024-09-15, Shravana outlasting the bright 12th, is in neither published list) | `OUTLASTS_TWELFTH` (the gloss), `BEGUN_IN_DAYLIGHT` (13.286's "from sunrise") |
| `vyanjuli` | `ANY` (12.374, "a kala or even a vikala"; Delhi 2023-12-10 stands 10 minutes past and is printed) | `HALF_MUHURTA`, 13.356 |
| `sampurna` | `true` (13.356, 12.372's commentary, GCal) | `false`: 13.267–268 do not repeat it |
| `kinds` | `VIJAYA, JAYA, JAYANTI, PAPANASHINI, VYANJULI, PAKSHAVARDHINI, UNMILANI, TRISPRISHA`: the 12th's day before Unmilani's (13.270), the one-day order GCal's | any order; a kind left out is not kept |

The nakshatra kinds are bright only: every defining verse says सिते or
शुक्ल. The façade founds six days past an 11th's own for a rule keeping
mahadvadashis (`EkadashiRule::reach`), so the fortnight's end and its
second sunrise are always read.

**What is measured.** `crates/panchanga/tests/mahadvadashi.rs` holds one
synthetic row per kind, each fork's other reading, the precedence, and
the four parana clauses, and was proved red twice (the sunset clause
dropped; Rohini's "inside" read as "after").
`crates/sdk/tests/mahadvadashi.rs` holds the published lists (rank 3,
GCal output), read 2026-10-22 under the refracted upper limb's sunrise:
Drik Panchang's ISKCON list for New Delhi, 2021 to 2027, all 18
labelled rows, day and kind; ISKCON Bangalore's calendars 2024–25 to
2026–27, 6 rows; and ISKCON Melbourne's 2026 planner, 2 rows. At Delhi
the one kind found on a day the list leaves unlabelled is 26 June 2026,
a Pakshavardhini whose full moon ends 18 seconds after a sunrise; at
Bangalore, 27 November 2024's Vyanjuli is here the 26th, its 12th ending
18 seconds before the sunrise. Both are asserted by their margin, not
their day (C712). `festival-measured.md` §3 holds `EKADASHI_GAUDIYA` to
the ISKCON list with no parting where `EKADASHI_VAISHNAVA` parts on
three.

**Not built.** No clean published row of a nakshatra kind was found
(Mayapur's Vamana Dvadashi of September 2027 is the case to find), so
those four rest on the synthetic rows. The Sanskrit quoted is
normalised from the OCR of the Internet Archive's `hbv_vol2` and is to
be checked against the page images. No source says whether a
mahadvadashi holds in an adhika month; they are kept there (*nitya*,
13.282–285), unmeasured.

### 8.10 The Gaudiya festivals (SR-17)

As built (`FestivalRule::hari_bhakti_vilasa`, the `GAUDIYA` pack beside
its Ekadashi). Read off the OCR of *Hari Bhakti Vilasa* vol. 2 (Haridas
Shastri's edition, the Internet Archive's `hbv_vol2`), vilasas 12, 14 and
15, with Sanatana's commentary; the verse numbers are the edition's.

**What the text says.** The Vaishnava leaves a pierced (*viddha*) tithi as
he leaves a pierced Ekadashi: "त्याज्या विद्धा च सप्तम्या सा विद्धैकादशी यथा"
(15.358), and 12.352's commentary names Rama Navami and Nrisimha
Chaturdashi with Janmashtami as kept the same way. Rohini joined does not
save a pierced 8th (15.359–369: "सर्क्षापि न कर्तव्या सप्तमीसंयुताष्टमी"),
nor Svati or a Tuesday a pierced 14th (14.461). What pierces is the tithi
before at **sunrise**: the commentary on 15.361 names those who carry the
Ekadashi's arunodaya over to Janmashtami and refutes them, since every
tithi but the 11th is complete only from sunrise (C1120). So:

| festival | key | the text | the day |
|---|---|---|---|
| Janmashtami | `JANMASHTAMI_VAISHNAVA` | 15.358–374 | the day whose sunrise the 8th holds; of two such days the earlier (15.374), unless Rohini, absent at its midnight, stands with the 9th at the later's (15.374's commentary, C1121); no sunrise holding it, the 9th's day (15.365) |
| Rama Navami | `RAMA_NAVAMI_VAISHNAVA` | 14.249–253 | the day whose sunrise the 9th holds, the earlier of two; no sunrise holding it, the pierced day, since the parana must fall on the 10th (14.253, C1122) |
| Nrisimha Chaturdashi | `NRISIMHA_CHATURDASHI` | 14.455–461 | the day whose sunrise the 14th holds, the earlier of two, else the later |
| Radhashtami | `RADHASHTAMI_VAISHNAVA` | none: a convention (C1123) | as Nrisimha Chaturdashi, the 8th of Bhadrapada's bright half |
| Gaura Purnima | `GAURA_PURNIMA` | none for the day: a convention (C1123); the month and tithi are *Chaitanya Charitamrita* Adi 13.89's | as Nrisimha Chaturdashi, Phalguna's full moon |

Every rule is read at `SUNRISE`. The day pure at sunrise is a guard
`WHOLLY { EARLIER }` (the earlier of two days holding the instant); a
rule's `otherwise` is the later day, or for Rama Navami the earlier.
Janmashtami's two Rohini guards come first and read only `BOTH`. The keys
carry `_VAISHNAVA` where another pack ships the festival under its own
name: the Smarta rules stay `DHARMASINDHU`'s, and a request may hold both.

**The fast.** Janmashtami's parana is `TITHI_END { ROHINI }`, the end of
the 8th and of Rohini, by day when one spans the night (15.385–386,
15.397–402); Rama Navami's is `NEXT_TITHI`, "the fast on the 9th, the
parana on the 10th" (14.252). The `fast` readings are
`festival-metadata.md` §6's.

**What is measured.** `crates/panchanga/tests/festival.rs` holds each
guard on synthetic days. `crates/sdk/tests/gaudiya.rs` holds the five
against Drik Panchang's ISKCON lists (rank 3, GCal's output) for New Delhi
and New York, 2023 to 2026, and Janmashtami for 2020 to 2030, under the
refracted upper limb's sunrise: 27 rows at each place, and all 54 agree.
The places part on nine: Janmashtami 2020 and 2023 (in 2023 the 8th begins
before New York's sunrise of 6 September and after Delhi's), Gaura Purnima
2023 to 2025, Rama Navami 2024 and 2026 and Radhashtami 2023 and 2026; the
rule parts with them each time.
`festival-measured.md` §1 now holds the central list's Vaishnava
Janmashtami to `JANMASHTAMI_VAISHNAVA`, and `INDIA_CENTRAL` keeps it in
place of the fitted sunrise rule (C851).

**Not built.** Vamana Dvadashi (15.5xx–611): its day turns on Shravana
joined to the bright 12th and on the Ekadashi's fast before it, which this
language cannot say yet. The many appearance and disappearance days of the
acharyas a published calendar prints are not in the text and are not
rules here.

## 9. Nepal

Roadmap Phase 7, step 4: the observances Nepal's national panchanga
prints, measured against the days the Nepal Panchanga Decision
Committee printed. Derived from the page images before any code; §9.2
is as built.

### 9.1 What the sources say

*Dharmasindhu* gives the rule for each observance below, and the
committee's national panchanga for VS 2082 and 2083 (npns.gov.np, the
only two years it hosts, with no text layer) prints the day each fell
on. Every clause was read off the page image (the PDF's page is the
printed page plus 23).

| rule | tithi | the text | window |
|---|---|---|---|
| `HARITALIKA` | Bhadrapada bright 3rd | p. 55: the later day whenever its sunrise holds the 3rd, "even less" than a muhurta of it, and even when the earlier day held all sixty ghatis, for the 4th joined to it (Ganesha's yoga); the earlier, joined to the 2nd, only when kshaya leaves the later day without it | sunrise |
| `NAVARATRA_ARAMBHA` | Ashwina bright 1st | p. 65: the 1st at sunrise and after it, three muhurtas ideally, two failing that, one "in some" texts; never on the day the new moon joins it, unless the later day holds it less than a muhurta or not at sunrise; the earlier when the 1st holds all sixty ghatis of it and grows two muhurtas into the next | sunrise |
| `YAMA_DWITIYA` | Kartika bright 2nd | p. 79: aparahna; the earlier day when it alone holds it, "in every other case" the later | aparahna |
| `SHIVARATRI` | Magha dark 14th (amanta) | p. 90: niśītha, which the page defines as "the night's eighth muhurta"; the later day when it alone holds it, the earlier when it alone does; neither, the later; both, wholly or in part, the earlier by the *Kaustubha* and the later by Madhava, the *Nirnayasindhu* and the *Purusharthachintamani*, "many"; the earlier holding it whole and the later in part, the earlier; the reverse, the later | the night's 8th muhurta |

Shivaratri is the first rule whose window is a stretch of the night
rather than an instant, and the first to weigh a whole holding against
a part. Janmashtami's niśītha stays the night's middle (C169), because
p. 49 counts "even a kala" there; p. 90 reasons in wholes and parts,
which an instant cannot.

### 9.2 The design

Two members, each closed:

- `Window::NightMuhurta { muhurta }`: the muhurta-th fifteenth of the
  night counted from sunset, 1 to 15, as C168 takes a muhurta.
  `FestivalRule::check` refuses one outside the fifteen wherever it
  stands (`at.muhurta`, `decide.when.at.muhurta`).
- `Predicate::Wholly { day }`: the tithi holds that day's window whole,
  or its instant. It is read off the extents the answer already
  reports, so nothing is computed twice.

The four rules join `FestivalRule::dharmasindhu()`, so the
`DHARMASINDHU` pack carried eight karmakala rules (eleven since §9.4). Each is held to its
page's clauses on synthetic sixty-ghati days
(`crates/panchanga/tests/festival.rs`, proved red by breaking the
predicate and the window). The forks:

| # | fork | default | the other reading |
|---|---|---|---|
| C195 | Shivaratri when both nights hold niśītha | **the later**, with Madhava, the *Nirnayasindhu* and the *Purusharthachintamani*, whom p. 90 calls "many" | the *Kaustubha*'s earlier: one guard a consumer adds |
| C196 | how long the later day's 1st must last for Navaratra | **a muhurta** (two ghatis of the daylight), the least p. 65 allows before it gives the new moon's day | three muhurtas, the text's ideal: a ghati count a consumer changes |
| C197 | Nepal's Vijaya Dashami | **the aparahna rule of p. 71**, shipped since §6 step 3 | the day whose sunrise holds the 10th, which the committee printed in VS 2083 (§9.3); one year is not a rule |

### 9.3 What is measured

`festival-measured.md` §4 holds every shipped rule at Kathmandu, on
Nepal's clock, against the fifteen days the committee printed for VS
2082 and 2083. Each is found over the committee's own sky
(`nepali-committee`, the Surya Siddhanta with its bija, C187), which
the pass holds to the print, and over the modern sky
(`nepali-drik`), which it counts beside it. A parting under the
committee's sky must carry its cause, and the cause is checked against
the case and guard found.

**What the measuring found.** The sky decides the day: the modern sky
parts from the print on four rows, and the committee's on one. Lakshmi
puja in VS 2082 is printed on the day of the 14th, 2025-10-20, because
the text's new moon ends before the next sunset. The modern one lasts
past it by more than a ghati, which p. 77 makes the later day.
Janmashtami (2025) and Rama Navami (2026) part the same way. The one
parting under the committee's sky is Vijaya Dashami in VS 2083. The
committee keeps the day whose sunrise the 10th holds (until 10:51 by its
print), where p. 71
gives the earlier day, which alone holds aparahna, with Shravana
joining the 10th that day only. It is named with its cause (C197) and
not absorbed: one year in two is not a rule, and a consumer who
follows the committee replaces the rule by its key.

The Delhi pass founds February too now, so that the decade's reach
counts Shivaratri.

### 9.4 Holika, Rakshabandhan, Bali pratipada and the counted days

Step 4's second batch: three more rules of the text, and the days the
committee prints counted from another's. Read off the page images
before any code.

| rule | tithi | the text | window |
|---|---|---|---|
| `RAKSHABANDHAN` | Shravana full moon | p. 49: the full moon free of bhadra and holding sunrise for "more than three muhurtas" | sunrise |
| `BALI_PRATIPADA` | Kartika bright 1st | p. 78: "all rites" on the later day when the 1st lasts ten muhurtas past sunrise; Bali's puja, the cows' play and Govardhan's puja on the earlier day, which the new moon pierces, when it does not last nine | sunrise |
| `HOLIKA` | Phalguna full moon | p. 94: pradosha, free of bhadra; the later day whenever its pradosha holds any of the full moon, the earlier when the later's holds none | pradosha |

Bhadra (the vishti karana) decides the hour of each rite, not its day:
p. 94 lights the fire in pradosha free of bhadra, or, when bhadra runs
past niśītha, within it but outside its mouth (mukha), and the
committee prints the fire "at bhadra's end" (राति भद्रान्तमा चिरदाह). The hour is a later step; the
almanac's karana spans already give vishti.

**A day counted from another's.** The committee prints Holi in the hills
on the Holika day and in the Terai on the day after (VS 2082 p. 23, VS
2083 p. 25). The Terai's is not a tithi rule: the full moon still holds
that day's sunrise, so a rule of the 1st would give the day after it.
p. 95 says why the day after: the fire is lit at night and the ash
honoured "the morning after", on the 1st. So:

- `FollowingRule { key, source, after, days }`: an observance `days`
  civil days (0 to 15) after the day of the karmakala rule `after`
  names, whatever tithi runs then. A request reads one by its `after`,
  as it reads an Ekadashi rule by its `vedha`.
- It counts from a karmakala rule of the same request only: not from an
  Ekadashi fast, nor from another counted day, so nothing chains and
  nothing cycles. One counted from anything else is refused by its path
  (`following[i].after`).
- Its observance carries the tithi, case and extents of the one it
  counts from, and `decidedBy` names that rule and the count
  (`{by: AFTER, rule, days}`).
- A request widens the days it founds beside the range by the most any
  of its rules counts: before, so a day counted into the range finds
  the observance it counts from; after, so an observance in the range
  reaches its count.
- The `NEPAL` pack is `DHARMASINDHU` with `HOLI_HILLS` (after `HOLIKA`,
  0) and `HOLI_TERAI` (after `HOLIKA`, 1).

| # | fork | default | the other reading |
|---|---|---|---|
| C197 | Nepal keeping the tithi at sunrise where the text gives the earlier day | **the text's rules** (decided for the `NEPAL` pack in §9.5) | the udaya day, which the committee printed for Vijaya Dashami and Bali pratipada in VS 2083: a sunrise rule a consumer puts in place by its key |
| C198 | how long Bali pratipada's 1st must last | **nine muhurtas** (18 ghatis), the clause naming the puja | ten (20 ghatis): a ghati count a consumer changes |
| C199 | Holika when the full moon lasts three and a half yamas into the later day and the 1st grows | **not encoded**: no predicate measures the 1st's growth | a guard a consumer adds once one does |

Rakshabandhan's "more than" three muhurtas is held as `Lasts`, which is
"at least": the two part only on a full moon lasting exactly six ghatis
past sunrise.

**What the measuring found.** `festival-measured.md` §4 asks the `NEPAL`
pack, and holds 25 printed days. Over the committee's sky 23 agree, and
over the modern sky 21. Both Holis fall where the committee prints them
in both years. The new parting under the committee's sky is Bali
pratipada in VS 2083. The committee prints Govardhan puja on
2026-11-10, though by its own print the 1st lasts only 15 ghatis 49
palas past that sunrise, where p. 78 gives the earlier day. It is the
second parting in VS 2083, and like Vijaya Dashami's it keeps the tithi
at sunrise (C197). The modern sky gives the printed day there.

The Delhi decade reached every new guard but one: Holika's second
(the full moon touching neither pradosha), which a Phalguna meets only
when the full moon is shorter than the day between them. The crate test
reaches it.

### 9.5 The upakarma, and how Nepal keeps a rite of the daylight

**The upakarma.** Nepal's panchanga prints Janai purnima, the renewing
of the thread, on the same row as Rakshabandhan. *Dharmasindhu* p. 47
gives the Yajurvedis' upakarma on Shravana's full moon, read off the page
image clause by clause:

- for every Yajurvedi, the earlier day when the full moon holds both
  sunrises ("शुद्धाधिकतया दिनद्वयेपि सूर्योदयव्यापिनी");
- for the Kanva, the Madhyandina and the other Katyayanas, a full moon
  split over two days goes to the later when it holds more than six
  muhurtas past the later sunrise, and to the earlier when it holds less;
- for the Taittiriya, the later from two muhurtas, where the others take
  the earlier.

So `UPAKARMA_MADHYANDINA` (twelve ghatis) and `UPAKARMA_TAITTIRIYA`
(four) join the `DHARMASINDHU` pack, with one guard for the two sunrises
and one for the count. The committee prints one Janai purnima without
naming a school, and the Madhyandina's rule is the row held to it. The Rigvedis' (Shravana nakshatra)
and the Samavedis' (Hasta in Bhadrapada) are keyed by a nakshatra, not a
tithi; §9.7 gives the rule that kind needs and the Samavedis' with it.

**What the measuring found.** Janai purnima in VS 2083 parts from the text
the way the tika and Govardhan puja did: by the committee's print the full
moon holds the later sunrise until 9:16, about nine ghatis, and the
committee keeps that day. That is three partings in one year, every one
toward the tithi at sunrise. So the rival was measured rather than
argued: every rule read as the day whose sunrise holds its tithi
(`FestivalRule::udaya`). It parts from the print on 10 of 29 rows, and
every one of those is a rite of the night or the evening: Lakshmi puja,
Shivaratri, Holika and the Holis counted from it. It agrees on every rite
of the daylight, the three partings among them. The pass checks that
sentence row by row.

**The decision (C197).** The `NEPAL` pack keeps the text for a rite of the
night or the evening, and the tithi at sunrise for a rite of the daylight
(`FestivalRule::nepal`, `Window::in_daylight`). It agrees with all 29
printed days. The pass holds it to every one with no list of excuses, and
its refusal names this section to reopen. `DHARMASINDHU` keeps the text,
and its three partings stay named with their causes. Two years are what
the committee hosts, so the reading is a measured one, and each year it
prints tests it again.

| # | fork | default | the other reading |
|---|---|---|---|
| C197 | how Nepal keeps a rite of the daylight | **the tithi at sunrise** in the `NEPAL` pack, which holds 29 of 29 printed days; the text in `DHARMASINDHU` | the text's window for every rite, which parts on three daylight rites in VS 2083 |

### 9.6 The monthly full-moon fast (C200)

The committee prints पूर्णिमाव्रत every month, the adhika month too, and
no text in hand states its rule. *Dharmasindhu* p. 20 (§21 of its first
part, read off the page image) gives the full and the new moon the later
day, but for the Savitri vrata, and records that "some" take the earlier
for family rites. It then allows the earlier only where the 14th piercing
it lasts under eighteen nadis. The committee's rows part from both.

**The rows.** All 24 bright-half pages of VS 2082 and 2083 were read off
the page images: the tithi-end column of the 14th's row and the full
moon's, and the day the vrata is printed on, from the row's own Gregorian
column. One reading fits every row: **the day whose sunset the full moon
holds; the later when both sunsets do; the later when neither does.**
Three rows decide what the rivals cannot:

- VS 2082 Shravana: the 14th lasts 20 ghatis 31 palas past the earlier
  sunrise, past p. 20's eighteen nadis, and the vrata is still printed on
  that day, whose sunset the full moon holds.
- VS 2083 Ashadha: the full moon holds both sunsets (from 17:56 before an
  18:54 sunset, until 19:29 after the next), and the vrata is printed on
  the later day.
- VS 2082 Pausha: the full moon begins 64 minutes after the earlier
  sunset, inside its pradosha, and ends before the later sunset; the
  vrata is printed on the later day, so the evening is the instant of
  sunset rather than any part of pradosha.

**The design.** Two small additions to §4.1, each closed:

- `Window::Sunset`, the instant of sunset. It is not in the daylight, so
  the `NEPAL` pack keeps a rule at sunset as it stands (§9.5).
- `FestivalRule.month` is optional: `None` keeps the rule every month,
  for a rite kept on the same tithi of each. A rule spelt out without a
  month reads, and one written back out leaves it out.

Every observance now carries its amanta `month` and whether it is
`adhika`, as an Ekadashi fast does, since a rule kept every month is no
use without the month it decided. `PURNIMA_VRATA` joins the `NEPAL` pack
only: at sunset, the earlier day when only its sunset holds the full
moon, otherwise the later; every month, `in_adhika` set. `DHARMASINDHU`
does not carry it, because the text gives another day.

**What is measured** (`festival-measured.md` §5). Over the committee's
sky the rule holds all 24 printed days; the pass holds it to every one,
and its refusal names this section to reopen. The modern sky parts on
the two Phalgunas, where the full moon begins minutes before sunset. Five
rivals are counted on the same rows, each falsified: the full moon's
sunrise day, p. 20's "the later" (10 of 24 part); p. 20's eighteen nadis
(3); moonrise, the later first (2, the Phalgunas again, where the full
moon begins after the 14th's moonrise and before sunset); the earlier
evening first (1, Ashadha 2083); and any part of pradosha (1, Pausha
2082).

| # | fork | default | the other reading |
|---|---|---|---|
| C200 | the day of the monthly full-moon fast | **the evening the full moon holds, the later first** in the `NEPAL` pack, holding 24 of 24 printed days, with the committee as its only source | *Dharmasindhu* p. 20's later day, which parts on 10; a consumer replaces the rule by its key |


### 9.7 A rule kept on a nakshatra: the Samavedis' upakarma (C207)

Two schools keep the upakarma on a nakshatra rather than a tithi, which
§9.5 left waiting for a rule of that kind. *Dharmasindhu* p. 47 (read off
the page image) gives the Samavedis Hasta in Bhadrapada's bright half,
at aparahna, clause by clause:

- Hasta pervading both days' aparahna, or touching the later's in part:
  the later day ("दिनद्वयेपराह्णपूर्णव्याप्तौ अपराह्णैकदेशस्पर्शे वा
  परदिने एवोपाकर्म");
- pervading the earlier day's alone, wholly: the earlier;
- touching only the earlier day's, in part, or neither day's: the later.

So the earlier day needs the earlier aparahna held wholly and the
later's not at all, and every other shape takes the later.

**The rows.** The committee prints सामवेदीहरूको उपाकर्म in both years it
hosts, read off the page images with the nakshatra column beside it:

- VS 2082 p. 11, 26 August 2025, Teej's own row: Hasta from 04:04 that
  morning, all day and night ("अहोरात्र"), until 05:59 the next, past
  its 05:40 sunrise. The earlier aparahna is held wholly and the later's
  not at all: the earlier day.
- VS 2083 p. 13, 13 September 2026, the day before Teej: Hasta from 14:08
  on the 12th until 14:30 on the 13th. Both aparahnas are touched in part:
  the later day.

**The design.** `FestivalRule.occurs` is what a rule is kept on:
`Occurs::Tithi`, every rule before this, or `Occurs::Nakshatra` with the
paksha it must fall in. The JSON stays flat (`"tithi"`, or `"nakshatra"`
with `"paksha"`), so every rule written before reads as it did, and a
rule naming both, neither, or a nakshatra without its paksha is refused
by name. A nakshatra's occurrence is judged between its two days exactly
as a tithi's is (C172), by the share of the rite's window it holds. It
falls in the month and paksha of the tithi running at its middle. Two
things only a tithi has are refused for a nakshatra rule: the yugma verse,
and `JOINED`, which asks the tithi and a nakshatra to stand together
(`STANDS` asks the same of a nakshatra alone).

`UPAKARMA_SAMAVEDI` joins `DHARMASINDHU`. `NEPAL` reads it as it reads
every rite of the daylight, by the sunrise the nakshatra holds (§9.5,
C197). Both readings give both printed days, so these two rows cannot
separate them. The pass holds the `NEPAL` pack's to both rows
(`festival-measured.md`).

**What is not encoded.** The text has three further clauses, recorded
here as forks:

- Shravana's Hasta where a sankranti or the like bars Bhadrapada's, which
  it cites from the Nirnaya-sindhu.
- A sangava time for those Samavedis whose sutra puts the rite in the
  morning.
- The Sun-in-Leo reading, which it confines to another's practice.

The Rigvedis' rule (p. 46 to 47) is Shravana in Shravana's bright half,
or failing it the 5th and then Hasta. It falls back from one occurrence to
another and counts muhurtas against the Dhanishtha and Uttarashadha
vedhas. The committee prints no Rigvedi upakarma in either year, so there
is no record to hold that rule to, and it waits (C207).

| # | fork | default | the other reading |
|---|---|---|---|
| C207 | the Samavedis' and the Rigvedis' upakarma | **Hasta in Bhadrapada's bright half at aparahna**, the earlier day only when it alone is held wholly (`UPAKARMA_SAMAVEDI`); 2 of 2 printed days | Shravana's Hasta under a sankranti, a sangava time, the Sun-in-Leo reading; the Rigvedis' fall-back rule, not encoded for want of a printed record |

## 10. The national panchanga's further days: a fitted pack (C600)

Nepal's national panchanga prints far more than the twenty rules above.
A consumer that projects Nepal's festivals past the years it has
verified needs those days too. This section turns its reviewed table of
festival rules into SDK rules. That table held 149 rows: 92 it computes
and 57 it gives up on. The pack is the `NEPAL_PANCHANGA` pack. How the
festivals are classified is on its own page
(`festival-classification.md`), and so is what the language lacks for the
57 (`festival-rule-language.md`).

### 10.1 What the rows are

No text in hand gives these rules a table. Each row names a tithi, a time
of day and a tie, and was **fitted**: the window that gave the days the
consumer had verified, nine to fourteen years of them. So the rules are
evidence of practice, not of a text. Each one says so in its `source` and
names the page of the committee's VS 2082 and 2083 editions where its day
is printed.

Where a text does speak, it mostly agrees with the fit:

- *Dharmasindhu* p. 37 gives Ganga saptami to madhyahna, as the fit does.
- The same page gives Parashurama jayanti to the night's first watch,
  where the fit uses pradosha.
- p. 38 gives Dashahara to purvahna and, when Jyeshtha is doubled, to the
  adhika month (C606).
- pp. 55–56 bar the Durva vrata once Agastya has risen, and the note keeps
  it then on the dark 8th before. In VS 2083 Bhadrapada's bright 8th falls
  after Bhadra 20, the 21st day from the Sun's entry into Simha (p. 58,
counted from the ingress's day, C2420),
  and the committee prints the vrata on that dark 8th, as the pack keeps
  it (`barred`, C608).
- p. 57 gives Vamana dwadashi to madhyahna with Shravana, where the fit
  uses purvahna (C602).

The fitted window is kept, and the text's is recorded as the other reading.

### 10.2 The pack

`NEPAL_PANCHANGA` adds three things to `NEPAL`'s rules and counted days:

- 67 karmakala rules (`FestivalRule::nepal_panchanga`): the 58 fitted, Sonam and Gyalpo Lhosar, read off the print, three printed on the full-moon fast's day and taking its rule (Si punhi, Hayagriva jayanti, Shiva pavitraropan, C200), and four the print places at sunrise (Varaha and Kalki jayanti, Bahidyo boyegu, Lalitpur Narsingh jatra, C693);
- 2 rules a text gives (`BY_TEXT`): *Dharmasindhu*'s Narasimha jayanti at sunset (p. 37) and Kojagara at nishitha (p. 74, C617), each on the earlier day only when that day alone holds the tithi, as both editions print them;
- 162 udaya rules (`AT_SUNRISE` in the same function): the festivals of
  the consumer's list that its own sunrise rule reproduces, each kept only
  where the committee prints its day in VS 2082 or 2083, every printed
  day agreeing under the committee's sky. Ganga puja, Rameshwar puja and
  Guru Padmasambhava jayanti follow Dashahara into the adhika Jyeshtha
  (C606), as VS 2083 prints them. Varuthini and Yogini ekadashi are the
  Smartas' day, as the print names them (C688), and so is Kamada ekadashi. The nine the print does not confirm
  are listed, each with its reason, in `festival-classification.md`;
- 2 udaya rules for the adhika month alone (`IN_ADHIKA`): Padmini and
  Parama ekadashi, the bright and the dark 11th of whichever month is
  doubled (C694);
- 15 counted days (`FollowingRule::nepal_panchanga`): 14 on the day of
  the rule they follow, Arjundhara mela on Halesi mela's among them
  (C693), and the Koka Kaushiki sangam mela on the day after Dhanya
  purnima;
- the same Ekadashi observers as `DHARMASINDHU`.

Its keys do not repeat `NEPAL`'s, so a request may name either. Five of
the consumer's rows are days `NEPAL` already gives: Rama Navami, Lakshmi
puja, Yama dwitiya, Shivaratri and Holi in the Terai.

The pack is a **sibling** of `NEPAL` and not a growth of it, for three
reasons:

- The two are different kinds of evidence. `NEPAL` is the text's own
  tables read as the committee keeps a rite of the daylight (C197); this
  pack is fitted.
- A request that wants only the text's rules keeps asking for `NEPAL`, and
  `NEPAL`'s answers, tests and measured page do not move.
- Packs compose. A following rule may name a `NEPAL` key (Shila charhe
  counts from `SHIVARATRI`, the poet's birthday from `LAKSHMI_PUJA`), and
  `check()` requires every `after` to name a rule in the request. That is
  why the pack includes `NEPAL` rather than standing beside it.

### 10.3 Three fits

Each rule takes one of three fits:

- **udaya**: the day whose sunrise holds the tithi, the earlier when both
  sunrises do. This is `FestivalRule::udaya` (C197).
- **udaya, the later**: the later of two sunrises, and the earlier day only
  when no sunrise holds the tithi (C610).
- **the share of a window**: the guards `LATER_ONLY → later`,
  `NEITHER → later`, `BOTH → earlier` and `WHOLLY(later) → later`, and
  otherwise the earlier day.

Over the consumer's verified days the share table equals the consumer's
own rule with one exception. When the tithi begins inside the earlier
day's window and ends inside the later day's, both days hold part of it,
and the consumer takes the day holding more. No predicate today compares
two parts, so the share table takes the earlier day (C601).

Purvahna, the first two fifths of the daylight, is read as its first
fifth, pratah, until a window can name day muhurtas (C602).

**Since built** (`festival-rule-language.md` §3.2, §3.3): the share fit
is now the maintainer's rule, `LATER_ONLY → later`, `BOTH → earlier`,
`GREATER(later) → later` and otherwise the earlier day, so neither day
holding the window gives the earlier (C603). Purvahna is
`DAY_MUHURTA` 1–6. Pishachamochana moved to aparahna and Bala
chaturdashi to udaya, where six muhurtas did not give the print. The
tables below are the fits as they were measured before that.

Fitted by an emulation of the committee's sky, the forms give the
following share of the consumer's verified days over VS 2070–2083:

| form | verified days given |
|---|---|
| the consumer's own rule | 985 of 1,054 |
| the share table | 970 |
| the share table with `GREATER` | 985, the same as the consumer's |

The emulation is the Surya Siddhanta Sun and Moon with the committee's
bija, and a modern sunrise at Kathmandu. It reproduces all 730 printed
sunrise tithis of VS 2082 and 2083.

### 10.4 What is measured

`festival-measured.md` §6 finds the pack at Kathmandu over the committee's
sky and the modern sky. It holds the committee's sky to every day
printed for the pack's rules in VS 2082 and 2083, and the page counts
them. Every parting carries its cause and the day the pack gives, and the
pass checks both. The 162 udaya rules part from the print on no day under
the committee's sky.

Before the pass ran, an emulation of the first fitted rules predicted 114
agreements and 18 partings under the committee's sky:

| cause | partings | crux |
|---|---|---|
| a predicate that weighs two parts | 3 | C601 |
| purvahna read as pratah | 3 | C602 |
| Jyeshtha's rites kept in the adhika month in VS 2083 | 6, all given since `inAdhika: FIRST` and `ONLY` | C606, C607 |
| the solar Bhadra in VS 2083 | 3, all given since `barred` | C608 |
| the print's Hile jatra being Ramechhap's | 2 | C609 |
| Dupcheshwar's mela on the full moon | 1 | C611 |

Seven rows are not printed in either year (C613).

In the emulation the modern sky parted from the committee's on 18 rows,
and the print took the committee's day on every one of them but Mha puja
and the Nepal Sambat new year of VS 2083, which follow the modern sky. The
measured page's figures replace the emulation's.

### 10.5 Forks

| # | fork | default | the other reading |
|---|---|---|---|
| C600 | the fitted days as a pack | **a sibling pack, `NEPAL_PANCHANGA`, holding `NEPAL` and the fitted rules**, each citing its printed page | grow `NEPAL`, which mixes text and fit and moves its answers |
| C601 | two partial holdings | **the share table: the earlier day unless the later holds the window wholly** (970 of 1,054) | a `GREATER` predicate, the day holding more (985 of 1,054, the consumer's own) |
| C602 | purvahna | **pratah, the first fifth**, until a day-muhurta window exists | day muhurtas 1–6, the first two fifths (the consumer's); the first half of the day (*Dharmasindhu* p. 21) |
| C603 | neither day holds the window | **the later**, the consumer's sunrise fallback, which always gives the later | the earlier (the maintainer's decision); no verified year has the case |
| C606 | Jyeshtha's rites in a year with an adhika Jyeshtha | **the adhika month**, as the committee printed in VS 2083 and *Dharmasindhu* p. 38 directs for Dashahara (`inAdhika: FIRST`) | the nija month, as the consumer projects |
| C610 | Vijaya ekadashi | **the later of two sunrises**, as VS 2083 prints | the earlier, the consumer's |

### 10.6 The rc.8 audit: text rules for the fitted rows (C2320)

The fitted rows were back-tested against the texts and three calendars
published in Nepal over VS 2076 to 2083 (read locally, rows not kept),
71 rules in three families. 39 have a text rule, 9 are a community's own
(the charhe, Indra jatra's dark 4th) and 23 are published-only. 22 rows
move to their text's rule, each `source` naming the book, the page (read
from the 1888 edition's running headers) and the clause; two fits join the
language:

- `Fit::EarlierAny(window)`: the earlier day whenever the tithi touches
  the window there, the later otherwise (Gathamuga's pradosha).
- `Fit::LaterWhollyOrAlone(window)`: the later day when it holds the
  window wholly and the earlier only in part, or when it alone holds it;
  the earlier otherwise, both holding it wholly being the earlier
  (*Dharmasindhu* p. 55: Ganesha chaturthi, Rishi panchami, Ganga saptami).

Chaturdashi shraddha is an ekoddishta and so is decided at madhyahna
(*Dharmasindhu* p. 63, *Nirnayasindhu* p. 310; C2321), in this pack and in
`pitri_paksha()`.

### 10.7 The named ekadashis by the Ekadashi table

The 26 named ekadashis are rows of this pack decided by a window, though
an Ekadashi is decided by its vedha and excess (§8). Over VS 2076 to 2083
the calendars print 198 Smarta ekadashis, 6 of them disputed between the
calendars. Of the 192 others, *Dharmasindhu*'s householder table (§8.3)
gives the printed day in 184. A table that differs in one cell, pierced at
sunrise with the 11th alone in excess (S2) taking the later day, gives 191:
the print keeps the later day in all 7 such years, against both digests
(C2322). The one day it misses, 2021-02-07, is pierced with neither in
excess, where both tables give the earlier.

The design:

- A `FestivalRule` may carry `ekadashi: { vedha, table }`. Then its
  window, guards and fallback are not read, and `check` refuses a rule
  whose tithi is not an 11th.
- The judgement reuses §8's facts, the 10th, the 11th and the 12th read
  from the run of days, so the pierced and excess cases are the same
  instants an Ekadashi rule reads. The observance keeps its shape, which
  groups, names and the bindings read: its two days are the 11th's own
  and the day after, its extents are read at the rule's window (shown,
  deciding nothing), its margin is the Ekadashi's, and its `decidedBy`
  is `{by: EKADASHI, pierced, excess}`.
- `EkadashiDecision::NEPAL_SMARTA` is the householder's table with that
  one cell changed, cited as published-only (C2322). The pack's 26 named
  ekadashis take it through `Fit::Ekadashi`, 24 yearly in one table and
  the adhika month's two. Against the fits they held (udaya, and the later
  sunrise for six) it moves two days over 2019 to 2027: Papmochani on
  2019-04-01 and Mokshada on 2019-12-08, both pure with both tithis in
  excess (S5), and every calendar prints Mokshada's.

### 10.8 What each rule rests on (#537)

Every rule of the Nepal packs, and of *Dharmasindhu*'s, says what its day
rests on in a typed field, `basis`, a member of kind 177, `rule_basis`:

- **`TEXT`**: a source states the rule the day is decided by. That is a
  nibandha's kala rule (*Dharmasindhu*, *Nirnayasindhu*), or a
  community's own rule as its ethnography gives it, and the rule's
  `source` cites it.
- **`FITTED`**: the window and the choice between two days give the
  printed days in every year measured, and no text in hand states them.
- **`PUBLISHED_ONLY`**: no text rules the day, and the printed days
  disagree or are too few to fit. The rule keeps the day the calendars
  print most, and is never guessed past them.

How the field is set:

- **`nepal()`:** a rule kept as *Dharmasindhu* decides it is `TEXT`, and
  a rite of the daylight read at sunrise (`udaya()`, C197) is `FITTED`.
  The Holika fire by Narada's reading is `TEXT` (C199), and the
  full-moon fast (C200) is `FITTED`.
- **`nepal_panchanga()`, by table:**
  - The by-text tables are `TEXT`.
  - The fitted tables and the Ekadashi table are `FITTED`. The Ekadashi
    table departs from *Dharmasindhu* pp. 11–12 in S2 to follow the
    print (C2322).
  - A row whose own printed source says published-only is
    `PUBLISHED_ONLY`.
  - 17 rows of the fitted table are `TEXT`: the fits the rc.8 audit
    (§10.6) took from a cited kala rule.
  - The rows that cite a text only for their month or occasion stay
    `FITTED`. These are the two Dashaharas (C606), Champa shashthi
    (C2425), Dvapara yugadi (the texts give another day), the three
    weekday conjunctions of every month, and Sarasvati's invocation on
    Mula (C2350).
- **Following rules:** a counted day is `FITTED` where the print counts
  it, `TEXT` where a text does (Terai Holi, *Dharmasindhu* p. 95's
  morning after), and `PUBLISHED_ONLY` where its source says so.

Counted: 35 `TEXT`, 266 `FITTED` and 3 `PUBLISHED_ONLY` karmakala rules,
and 1, 39 and 2 counted days.

Two kinds of rule carry no basis:
- A `DatedRule`'s day is its date, with nothing to decide.
- The pack's Ekadashis are *Dharmasindhu*'s own table (§8).

A pack that borrows a rule (the India packs' `kept_from`) keeps its
basis, and its `source` names the pack it was borrowed from. Another
pack's own rules leave the field out until they are audited. A rule
without one serialises as before, so only the packs that carry it hash
anew: Nepal's, *Dharmasindhu*'s and the India packs that borrow from
them.
