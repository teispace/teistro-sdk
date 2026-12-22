# Rashifal: a period read for each sign (the `rashifal` module)

Status: `built`, 2026-10-08; every step of the order of work built, the
fifth (said in words) on 2026-11-10; a score made independent of the
events reported, and the words in `sa-Deva`, on 2026-11-23 (SR-151).
Written from the text and from the baseline engine's code before any of
this module's code; the building is expected to correct it.

A rashifal reads one period of the sky for each of the twelve signs,
each taken as a reader's janma rāśi: the gochar from that sign, Saturn's
standing from it, and what changes during the period. It needs no natal
chart, so one snapshot serves all twelve.

Phase 8 lists it fourth (`07-roadmap/00-roadmap.md`, Track B): the
feature universe marks it P0 for consumer apps
(`01-research/feature-universe/11-transits-gochar.md`), and the baseline
engine serves it daily, weekly, monthly and yearly.

## What the text decides

Phaladeepika ch. 26, already read for `gochar.md` §1 and built in
`teistro-gochar`, is the whole of the doctrine:

- **v. 1:** count from the Moon's sign. A rashifal's sign *is* that
  sign, so `Reference::moon(rashi)` for each of the twelve.
- **v. 2:** the good houses for each graha.
- **vv. 3–8:** each good house's vedha house, and the two mutual
  exemptions (the Sun and Saturn, the Moon and Mercury).
- **v. 25:** which decanate bears a transit's fruit.

The gochar settings group's knobs (C136, C137, C140) apply unchanged.
The text gives **no score**: it says which transits are good, which are
obstructed and which are not good. A number from 0 to 100 is the
baseline's and nothing else's.

Saturn's 12th, 1st and 2nd from the Moon are Sade Sati's three phases,
and the 4th and the 8th are its smaller spells (Kantaka and Ashtama
Shani, C149). `teistro_gochar::sade_sati` already holds both, with its
`Phase` and `DEFAULT_SPELLS`, so a rashifal reads Saturn's house through
them rather than through a table of its own.

## What the baseline does

The baseline engine's rashifal package was read in full on 2026-10-08,
its constants, its scoring and the orchestration that calls it. It
does this:

- **The instant.** It is 06:00 local clock time on the reference day,
  though every comment says sunrise.
- **The reference day.** It is the period's middle day, first day plus
  ⌊(n − 1)/2⌋. For a week (Sunday to Saturday) that is the Wednesday;
  for a 31-day month the 16th; for a common year July 2.
- **The place.** It is pinned to Kathmandu for every reader worldwide.
  The positions are geocentric with the mean node, and the zodiac is the
  reader's.
- **The tables.** All nine good-house tables match v. 2, and so do the
  Sun's, the Moon's, Mars's, Saturn's, Mercury's and Jupiter's vedha.
  Three tables do not:
  - **Venus** reads 11→6 and 12→3, two houses exchanged against v. 8's
    11→3 and 12→6.
  - **The nodes** take Saturn's 3→12 and 6→9 with the Sun's 10→4 and
    11→5, where "like the Sun" gives 3→9 and 6→12.
  - **The exemptions** cover only the Sun and the Moon, which the text
    never exempts, and omit both pairs it does.
- **The events.** It scans for ingresses and stations in fixed steps,
  and that scan misses some:
  - It never finds a node's ingress.
  - A weekly reading never finds Saturn's, because the 7-day step is
    longer than the 6-day window.
  - Every scan skips its last partial step.
  - Its dates are UTC days.
- **The score.** Each graha is weighted Jupiter 20, Saturn 20, Rahu 12,
  Ketu 10, the Sun 8, Mars 8, Venus 7, Mercury 6 and the Moon 5. The
  Moon's weight is 2 for a week, 1 for a month and 0 for a year. A
  transit then counts:
  - when good, its weight, times 0.75 when retrograde;
  - when obstructed, 0.15 of its weight;
  - when not good, −0.6 of its weight, times 1.25 when retrograde.

  Saturn's standing adds −8, −15 or −5 for Sade Sati and −6 for the 4th
  or the 8th. The reference day's panchanga adds a tithi group's score,
  a yoga nature's score and 2 for each active muhurta yoga, though the
  baseline reads that panchanga on the wrong day. Each event adds +0.5
  of the graha's weight for an ingress into a good house, −0.3 for any
  other house, and −0.15 for a station. The sum is mapped linearly from
  [−0.6·Σw − 25, Σw + 10] onto 0–100 and clamped. The SDK counts the
  events of C360's set here, every graha but the Moon, whatever a
  request asks to be reported (C2331): a period carries them as
  `scored`, beside each sign's reported `events`.
- **A year from its months.** The SDK scores a `YEARLY` baseline as the
  rounded mean of the window's months in its calendar, each clipped to
  the window and scored as `MONTHLY`, the overall and each area alike,
  and bands that mean (C2422, `rashifal-reading.md`). The year's own
  reading keeps its key influences and lucky elements.
- **Life areas.** Eight are scored, each from a fixed house map, and the
  overall area counts the 1st and 4th houses twice. The scale is the
  SDK's (#531). The baseline maps an area's sum from [−0.6·Σw − 6.3, Σw],
  which leaves out the retrograde factor, and two grahas could carry an
  area to 2 while the day read mixed. The SDK does two things:
  - the floor is the area's worst case, −0.75·Σw − 6.3, so no reachable
    sum is clamped;
  - the area is then averaged with the overall score, the area by the
    weight Σw feeding it and the overall by a third of the sky's weight.
    The fewer grahas feed an area, the nearer it stays to the day.

  An area therefore keeps at least a quarter of the overall's score, and
  reads below 5 only when the overall is below 20. No text supports
  either scale; both are unsourced, as the whole score is (C361).
- **Key influences.** Five grahas with weight 8 or more are named, and
  the stable sort always drops Mars.
- **Lucky elements.** A colour, number, direction and day are looked up
  by the sign's lord.

No baseline test pins a table or a score.

## The score band

A consumer's home page shows a score as a word, not a number: an
excellent day, a good one, a mixed one, a day for care. Tithipatra's
design (SR-124) draws the lines at 75, 50 and 30. **No text fixes these
numbers.** The baseline score is itself unsourced (C361), so a band read
from it is a presentation of that score and nothing more; the default is
the consumer's design, kept so that every surface answers the same word.

- **`BaselineScore::band() -> ScoreBand`** is `EXCELLENT` at or above the
  first threshold, `GOOD` at or above the second, `MIXED` at or above the
  third and `CARE` below it. It is read from the rounded overall, so the
  band and the number a reader sees always agree (74.6 shows 75 and is
  excellent).
- **The setting `rashifal.score_bands`** holds the three thresholds,
  `[75, 50, 30]` in the root profile, so every profile inherits it. A
  profile, a context's patch or one call's `withSettings` changes it as
  any knob is changed. The thresholds must descend strictly and lie in 0
  to 100; a refusal names the threshold at fault
  (`settings.rashifal.score_bands[1]`).
- **It crosses as data.** The band is computed in Rust when the score is,
  under the context's settings, and is a field of the score's JSON
  (`"band": "GOOD"`), so the C ABI, Node, wasm, Python, Dart, Java and MCP
  answer it with no rule of their own.
- **It is named for its period (SR-162).** A score is weighed for a day,
  a week, a month or a year, and its JSON says which (`"period":
  "MONTHLY"`). Each `score_band` record carries `day`, `week`, `month` and
  `year` forms ("A month for care", "सावधानीको महिना", "सावधानी का
  महीना", "सावधानमास") beside `short` and the day's `name`, and
  `BaselineScore::band_form()` (or `Period::band_form()`) names the form to
  read, so a heading never calls a year a day. Forms rather than a
  pattern: Sanskrit compounds the band and the period ("सावधानमास"),
  Nepali and Hindi put the care band in the genitive and the others
  before the noun, which one "{band} {span}" cannot say.

### One type per concept

The score's areas, its lucky colour, a graha's gochar verdict and the band
are catalogue kinds (`life_area`, `colour`, `gochar_verdict`,
`score_band`), so that each has a name in every locale and each binding
one type. The crates keep no enum of their own beside them:

- `teistro-rashifal` re-exports `LifeArea` and `Colour` from the
  catalogue in place of the enums it held, with the same members in the
  same order.
- `teistro-gochar`'s `Verdict` is the catalogue's `GocharVerdict` under
  its old name, a re-export, and the C ABI's `TsGocharVerdict` is gone:
  the gochar blob's verdict column names the catalogue kind and carries
  its id in the same byte. `NOT_GOOD` keeps id 2.
- The JSON a consumer reads does not change: serde writes a member's bare
  key (`"OBSTRUCTED"`, `"CAREER"`, `"RED"`) as it did. In the bindings
  the types are the catalogue's: Node reads these values as full keys
  (`'gochar_verdict.OBSTRUCTED'`), as it reads every other catalogue
  member, and Python, Dart and Java gain the `UNKNOWN` member a catalogue
  type carries for a member a newer engine adds.

The alternative, keeping the hand enums and mapping each to a catalogue
member for its name, would leave two types per concept in Rust and two
`GocharVerdict` types in the bindings (the C ABI's and the catalogue's),
two types the bindings could not both name.

## The design

A new crate, `teistro-rashifal`, depending on `teistro-core` and
`teistro-gochar`. It is pure: it reads no clock and no ephemeris.

- **`RashiReading`** is one sign's reading of one snapshot:
  - the sign;
  - its `GocharReading` (v. 2's houses, vv. 3–8's obstructions and
    v. 25's fruition, all from `gochar`);
  - Saturn's house from the sign, with the Sade Sati phase when it is
    the 12th, 1st or 2nd, and whether it is one of the smaller spells
    the rules count (C149's 4th and 8th by default);
  - each event of the period, with its house from the sign and whether
    v. 2 calls that house good. An event is a fact about the period, so
    it is not obstructed.
- **`rashifal(snapshot, events, rules) -> [RashiReading; 12]`** builds
  all twelve from one set of nine transits and one event list.
- **`baseline_score(reading, retrograde, panchanga, period, bands) -> BaselineScore`**
  reproduces the formula above number for number. It returns the
  overall score, the eight areas, the key influences and the lucky
  elements, banded under the context's `rashifal.score_bands`, and is
  reached only when asked. It is `BASELINE` and
  unsourced (C361).

The façade, `sdk.chart().rashifal(&RashifalRequest)`, takes:

- **`place` and `offset`.** These are required. A reader's own place is
  the default a consumer gives, and Kathmandu is one value of it, not
  the SDK's.
- **`first` and `last`.** The period's first and last civil days,
  inclusive. The SDK does not decide what a week or a month is: a
  consumer passes Sunday to Saturday, or a Bikram Sambat month through
  `sdk.calendar`.
- **`snapshot`.** Sunrise at the place on the reference day by default
  (C358). `Snapshot::Clock(h, m)` is the baseline's 06:00.
- **`events`.** The grahas whose ingresses and stations are found. All
  but the Moon by default (C360).
- **`spells`.** Saturn's smaller spells, C149's 4th and 8th by default.
  The gochar group's knobs come from the context's settings, as
  `sdk.chart().gochar` reads them.

It founds the nine longitudes once at the snapshot, through
`Founder::longitudes`, seen from where `gochar.transit_centre` puts a
transit (C778), as `sdk.chart().gochar` sees them. It finds each ingress and station exactly with
the hits machinery `sdk.chart().hits` already uses, and finds them from local
midnight of the first day to local midnight after the last, so an
ingress on the last evening is the period's. A batch form,
`sdk.chart().rashifal_many`, takes many periods under one founder.

## The forks (cruxes)

| crux | question | default | why |
|---|---|---|---|
| C358 | the instant a period is read at | sunrise at the place on the reference day | the roadmap's "the snapshot at sunrise, not 06:00", and the baseline's own comments; its 06:00 clock is `Snapshot::Clock(6, 0)` |
| C359 | a long period's reference day | the middle day, first + ⌊(n − 1)/2⌋ | it is what the baseline's midpoint by date comes to for every length, and no text reads a period at another day; a caller wanting the whole span reads its days, the batch form being the cheap way |
| C360 | which grahas' events a period reports | every graha but the Moon, the nodes included | the Moon changes sign about every 2.5 days, so a week would be a list of its ingresses; it is one knob away. The nodes' ingresses are the slowest events after Saturn's and Jupiter's, and the baseline's omission is a defect |
| C2331 | which events a score counts | C360's set, every graha but the Moon, whatever `events` asks to be reported | asking to hear of the Moon's ingresses moved a score (Mithuna 32 → 33, the consumer's hub §7 q. 1), so what is reported changed what is judged. No text scores a rashifal (C361), so this is a design fix: the score reads the sky and the period. Rejected: no events in the score (it breaks C361's formula-for-formula copy), and the union of the two sets (it still moves) |
| C361 | the baseline's score | `baseline_score`, `BASELINE`, over the SDK's own reading | no text scores a rashifal. The score is reproduced formula for formula (its double count and its five key influences included, since a consumer of its numbers sees them), but over the text's tables, exact events and the reference day's panchanga. The measured page counts each difference that moves a verdict or a score: the three tables, the missed events, 06:00 against sunrise and the panchanga's day |

## Tests

- Each of the twelve readings agrees with `gochar(Reference::moon(r), …)`
  called alone, and Saturn's house with the Sade Sati kernel's.
- An event's house from each sign is counted from the event's sign. The
  twelve houses of one event are its sign counted from each.
- The reference day for a day, a 7-day week, months of 28 to 31 days and
  years of 365 and 366: the values in "What the baseline does".
- `baseline_score` held to hand-computed cases: an all-good sky, an
  all-bad one with Sade Sati at its peak, and a node retrograde (the
  mean node always is). Also the double-counted overall area, and the
  key influences that drop Mars.
- Through the façade:
  - the snapshot is the day's sunrise to the second;
  - a node's ingress inside a week is found;
  - a Saturn ingress on a period's last day is found, where the baseline
    misses both;
  - the batch form agrees with one call per period.

## Order of work

1. The kernel: the crate, `rashifal` and `baseline_score`, with the
   tests above: **done**. `teistro_gochar::good_house` is new, for an
   event's house. `RashifalRules::default()` is the text read whole
   (`GocharRules::TEXT`) with C149's spells; a façade reads the gochar
   group from its settings.
2. The façade: the request, sunrise, the events, the batch form:
   **done**. A station is counted in the sign the graha stands in; the
   panchanga the baseline score reads is the reference day's at
   sunrise, whatever the snapshot.
3. The measured page, `rashifal-measured.md`, under `check-rashifal`.
   It reads a year of days at Kathmandu and counts each of C361's
   differences: **done**. `baseline::baseline_gochar` re-judges a reading
   by the baseline engine's own vedha tables (D1 to D3), so its score can
   be read over its own verdicts as well as the text's. A year from July
   2026 holds the nodes' ingress and Saturn's; two years cost twice the
   almanac's days for no row the year lacks.
4. Every binding: a call of its own, with the parity runners: **done**.
   A rashifal is read for periods, not for a chart, so it crosses as its
   own boundary call, `ts_rashifal`, rather than as a chart section: a
   batch of periods in, each period's answer out as canonical JSON, the
   baseline's scores beside the reading when a baseline period is asked.
   A refusal names the period, `rashifal.periods[i]`, and the field in
   it.
5. Said in words (SR-37): **done**, 2026-11-10. See below.

## Said in words

A consumer asked for a composed reading of each sign and period in
English, Nepali and Hindi (SR-37, `consumers/addendum-3.md`). A reading
crossed every binding as houses and flags, and nothing turned it into a
sentence. `teistro_interpret::rashifal(&RashiReading) -> Plan` does, and
`sdk.interpret().rashifal(&reading)` reaches it.

- **What it says**, in the order a reader takes it in:
  - the transits, said by `gochar`'s own composer (`gochar.md` §7): the
    sign counted from, each graha's house and verdict, who obstructs it
    and where in its sign it bears fruit;
  - Saturn's standing from the sign (`sdk.rashifal.saturn`): its house,
    and the Sade Sati phase when it is the 12th, 1st or 2nd, or the
    smaller spell when the rules count that house. The 4th is named
    Kantaka Shani and the 8th Ashtama Shani; another house the request
    counts is "one of its smaller spells";
  - each event of the period, in the events' order: an ingress
    (`sdk.rashifal.ingress`) or a station (`sdk.rashifal.station`), the
    sign, the house it is from this one and whether v. 2 makes that house
    good.
- **It judges nothing.** The verdicts, the phase, the spell and the good
  house are the reading's, so a sentence neither softens nor sharpens
  them, and it needs no corpus.
- **One plan a sign.** A period is read for twelve signs and a reader
  reads one. The façade composes the twelve, Aries to Pisces.
- **A verdict says how long it holds (C2313).** The transits are read at
  one instant, and a week's, a month's or a year's reading would
  otherwise give the Moon's house of that instant as the period's. Each
  reading carries `holds`, the Sun to Ketu: whether the graha keeps the
  sign it stands in from the period's first instant to its last. A graha
  whose ingresses the period searched holds when it has none; one it did
  not search (the Moon, by default) is placed at both ends, and a body
  that never turns (the Sun, the Moon) holds when both ends share its
  sign and it could not have gone round, any other only when its greatest
  rate cannot reach an edge of its sign (the nodes bounded as the true
  node's). A transit that does not hold is said by `sdk.rashifal.passing`
  ("…at the reading, a sign it may leave within the period"), its vedha
  kept and where it bears fruit left out; the period's events say where
  it goes. Two more places a period, no new search.
- **Left unsaid**, on purpose:
  - an event's date: the instant is UTC, and the plan has no clock to
    date it by. The n-th event item is the reading's n-th event, so a
    consumer dates it from `events[n].event.hit.instant` on its own
    clock;
  - an ingress's direction: the nodes always move backwards, and "Rahu
    enters Aquarius retrograde" tells a reader nothing;
  - the baseline's score, which is a number of the baseline's (C361) and
    not a reading.

**The words.** `sdk.rashifal` is a namespace of its own, written in
`en-Latn`, `ne-Deva-NP`, `hi-Deva-IN` and `sa-Deva`, with `sa-Latn`
derived from the last (`DERIVED_MESSAGES`). Sade Sati has no classical
name (C89), so Sanskrit writes it as the loan साढेसाती, as Nepali and
Hindi do, rather than coin a calque a reader would take for a text's
word; Saturn's smaller spell is the loan ढैया for the same reason, and
Kantaka and Ashtama Shani are practice (C149) (C2333). Every pack ships final, the maintainer
reviewing after shipping (Q42), so none of the rashifal's text is marked
draft; `crates/intl/tests/draft.rs` holds that no shipped namespace is.
Hindi's `sdk.reason` carries every reason, so it reads the gochar's
sentences in Hindi rather than English.

**At the boundary.** The batch `ts_rashifal` reads takes `"plans": true`,
false when left out, and each period's answer then carries `plans`:
twelve plans, Aries to Pisces, beside `baseline`. Node, Python, Dart and
Java take it as a third argument (`plans` in Python, a named `plans` in
Dart), and the generated `chart.rashifal` record carries it in every
binding. A brief answer keeps the plans.

**Measured.** `interpret-measured.md`'s founded chart says a year's
rashifal (2026, Kathmandu) for the twelve signs, which emits every phase
and both spells, ingresses and stations, and renders each item in every
strict locale with no fallback and no warning. A façade test
(`crates/sdk/tests/rashifal.rs`) holds the batch's plans to the composer
and renders each in English, Nepali, Hindi and both Sanskrit scripts,
none of it draft.
