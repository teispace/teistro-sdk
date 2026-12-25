# Changelog

Every release answers one question first, because it is the only one an
astrology engine's consumer actually needs:

> **Does this move any number, and by how much?**

A chart computed with the previous version and stored somewhere is a fact
someone may still be looking at. So each entry begins with **Numbers**, and
"none" is an answer that has to be earned by the conformance run against
the previous release, not by nobody having looked.

## 1.0.0

The first stable release. It is the last candidate, 1.0.0-rc.19, with the
changes below; what the SDK holds is in the entries of its candidates and on
the [status page](docs/STATUS.md).

**Numbers: none** against 1.0.0-rc.19.

- **The shim's `zoneAt` says where a zone comes from.** `@teistro/compat`
  refused it saying the SDK had no geo port, which it has had since
  `ctx.geo`. It still refuses, since a birth record stores its zone, and now
  names the call that answers one: `ctx.geo.resolve`.
- **The baseline migration guide is checked against rc.19.** The shim, the geo
  port, the Stree-deergha count and two settings of `conformance-baseline`
  were missing or said to be unbuilt.
- **A GitHub release carries the Node packages.** `@teistro/sdk`, a package
  per platform, `@teistro/sdk-wasm` and `@teistro/compat` are attached as npm
  tarballs, listed in `checksums.txt` and attested, so a Node project can
  install the SDK before any registry has it.
- **A provider's kit runs in an adapter that leaves `documents` out.** The
  `sdk-only` check gave its policy as JSON, which an adapter taking
  `teistro-core` without its defaults, as the SDK's own do, cannot read, so
  the kit failed whatever the provider answered. It gives a value now.

## 1.0.0-rc.19

The nineteenth release candidate of 1.0.0, and the last one: 1.0.0 follows
it.

**Numbers: a followed holiday clause can keep more days (#583), and
`day_series` holds more (#586).** In a year
without a notice that follows VS 2076's or 2077's, Bhai Tika and Nepal
Sambat's new year are holidays on their own days when they part from
Govardhan Puja, and Tamu Lhosar when it parts from the full moon. A year with
a notice, or one following VS 2078's or later, is unchanged.

- **Every festival of a joint clause keeps its day (#583).** A notice's clause
  naming festivals that fell together gave a later year the first one's day
  alone, so VS 2057, following 2076's, had no holiday on Bhai Tika.
- **Bala Chaturdashi leads with its own name again (#584).** The merge of
  #528 left `BALA_CHATURDASHI` the Newar entry's name and group. It is "Bala
  Chaturdashi" / बाला चतुर्दशी and no community's; "Bala Charhe" / बाला चह्रे
  is its Newar name beside it, under `BALA_CHATURDASHI_BALA`.
- **Every shipped festival group has a name (#538)**: Sorha Shraddha, Durga
  Puja, Navaratri and Deepawali, in every locale.
- **A lookup reads the other names prose uses (#587).** बृहस्पति, औंसी, साउन,
  वीरवार, *Aunsi* and more are data beside a member's name (`also`): `lookup`
  finds them, `lexicon` lists them, and rendering keeps `name`.
- **And Sanskrit's locative and genitive (#587)**: सिंहे, सिंहस्य, कन्यायाम्,
  चन्द्रमसि, against Sanskrit names alone.
- **A name says when it is an everyday word too (#587).** Every form of a
  `lexicon` or `lookup` answer has `everyday`: गुरु a teacher, कन्या a girl,
  *Sun*. With no locale asked, a match's `via` now gives one form for each
  locale it may be read in, where a spelling two share was given once.
- **A day has its godhuli (#586)**: half a ghati each side of sunset, or two
  ghatis after it, under `panchanga.godhuli`, both from *Muhurta Ganapati*.
  It is `godhuli` on the day and a `GODHULI` window of `day_series`.
  Every settings hash moves, the settings gaining `panchanga.godhuli`.
- **The thirty muhurtas have names (#586)**, a `muhurta_name` kind in every
  locale, from *Muhurta Chintamani*. A `MUHURTA` and a `DURMUHURTA` window
  carry theirs as `member`.
- **Each hora has a nature (#586)**, by its lord: good under the Moon,
  Mercury, Jupiter and Venus, bad under the Sun, Mars and Saturn
  (*Kalaprakasika*).
- **A typed Rust build can leave out the JSON readers and the stamped hashes
  (#589)** with the feature `documents`, which is on by default and in `full`.
  Without it a `from_json` answers `UNSUPPORTED` naming it, an answer's
  `input_hash` and `content_hash` are `Hash::NOT_MADE`, and no figure changes.
  **A build that sets `default-features = false` and names its families must
  add `documents`** to go on reading JSON or keeping answers under
  `cache_key` and `answer_key`. An engine's adapter takes `teistro-core`
  with `default-features = false`, or it turns the feature on for its
  consumer.
- **Nirriti is spelt निर्ऋति** in Hindi, Nepali and Sanskrit, not निऋति.

## 1.0.0-rc.18

**Numbers: none.** A pack changes how soon a day is answered, never what it
says.

- **An almanac can read its boundaries from a signed file (#539).** A change
  pack holds every end of a tithi, karana, nakshatra, yoga and sign, and every
  new moon, over a run of years. `almanac().write_change_pack` and
  `cargo xtask change-pack` make one, and `load_change_pack` verifies and
  loads it in Rust, C, Node, Python, Dart and Java. A pack of another sky is
  refused by name, and a day outside the run is computed as before.
- **And its places' sunrises (#540).** A sunrise pack holds the sunrise and
  sunset of each listed place, day by day, loaded by `load_sunrise_pack`
  beside the other. Its key leaves the ayanamsha out, so profiles that differ
  in it alone share one.

## 1.0.0-rc.17

The seventeenth release candidate of 1.0.0, and a small one: rc.16 with the
geo adapter's version requirement put right, for a consumer whose own
teigeodata is later than the adapter's. Nothing else changes, and the
calculation version stays 3. It is released on GitHub only; no package goes to
a registry.

- **The teigeodata adapter shares one engine with a consumer on a later 1.x
  (SR-185, #581).** It moves to teigeodata v1.5.0 and asks for `1.5`, where
  rc.16 asked for `=1.3.0`: a consumer's patch to another version was left
  unused without an error, and the store then filled a different engine from
  the one the adapter read. `GeoSource`'s `version` reads `1.5.0`.
  **Numbers:** none.

## 1.0.0-rc.16

The sixteenth release candidate of 1.0.0. It holds the consumer's W0 and W1,
and the festival, holiday, rite and rashifal work planned for the two after it:
- a day's every window in one answer, with each one's nature;
- the velas;
- the Sun's crossings of any altitude, and the sky state at a place now;
- each limb explained, and a range's spans by kind;
- the rites a muhurta is sought for, named;
- what the geo port can ask;
- a provider kit that leaves teistro's features to its consumer;
- what each Nepal festival rule rests on, and its description in Hindi and
  Sanskrit;
- Nepal's holidays for a year no notice read covers, marked as expected;
- the periods that bar a rite;
- rashifal areas that keep to a believable range.

A year of almanac days runs on 10% fewer instructions, since Vondrák's
precession and the equinoxes' complementary terms are read on grids.
Because computed numbers move, the calculation version is now 3. It is
released on GitHub only; no package goes to a registry.

- **A rashifal area keeps to a believable range (#531).** An area's
  scale now ends at its own worst case, retrograde included, and is
  averaged with the overall score as if a third of the sky's weight stood
  beside the grahas feeding it. An area keeps at least a quarter of the
  overall's score, so it reads below 5 only when the overall is below 20;
  Mesha's health on 2026-11-25 no longer reads 2 on a mixed day.
  **Numbers:** every baseline score's `areas` move; `overall`, `band` and
  the key influences do not.
- **Sade Sati over a span for the twelve signs (#542).**
  `ChartArea::sade_sati_of_signs` answers each sign's Sade Satis and
  smaller spells (the dhaiya) reaching into a window, whole, with each
  phase's dates and no birth chart, from one scan of Saturn. A binding
  asks `sadeSati: true` on a rashifal batch, whose period may run for
  years, and reads `sadeSati` beside each period. The yearly score is
  C2422's, shipped in rc.12. **Numbers:** none.
- **A year's holidays, with or without its notice (#580, #535).** A
  festivals request naming `"holidays": "NEPAL_GAZETTE"` answers the
  range's holidays: the year's own notice, or the nearest notice's clauses
  on that year's days, marked `EXPECTED` and naming the notice followed.
  Dashain's and Tihar's breaks are placed at both ends by festivals, which
  gives all fourteen breaks the notices print; one a leap month parts is
  two runs (Tihar, VS 2085). A `Holiday` names the break's `group`. Before
  the first notice, a holiday not yet begun is left out where a source says
  so (`holidaysSince` in a pack's listing) and is `UNATTESTED` where none
  does. Every binding asks for the set and reads the holidays typed; a
  holiday's `scope` is written in full (`holiday_scope.NATIONAL`), as the
  answer's other members are. **Numbers:** none.
- **Which periods each rite heeds, by Nepal's lists (#529).** Each of
  the rites' catalogue rows now carries `nepal_barred` and `nepal_kept`:
  the periods of `almanac.blackouts` whose days Nepal's published lists of
  the rite leave empty, and those they give days in. A period in neither
  is one the lists do not settle. Marriage and the sacred thread heed
  Chaturmas and marriage alone Kharmas; the first feeding is given days in
  all three periods. Read from the committee's VS 2083 muhurta sheet and
  the Surya Panchanga's VS 2082 lists, and held to them by a test. It
  needs no `muhurta` feature. **Numbers:** none.
- **Two more kept days (#538).** `PEOPLE_S_WAR_DAY` on Falgun 1, whose
  public holiday the Supreme Court annulled in 2023, and
  `INTERNATIONAL_DIGNIFIED_MENSTRUATION_DAY` on 8 December. Neither is a
  holiday. **Numbers:** none; each year's festival list gains two days.
- **A low-end Android phone has a gate of its own (#541).**
  `cargo xtask app-speed-device` reads an Android device's cores from
  `/proc/cpuinfo` and stamps its record `low-end` when every core is a
  Cortex-A53, A55 or A35, `emulator` when the kernel says it is one, and
  `phone` otherwise. A low-end record is gated at twice its budgets
  times 8, the upper end of the consumer's 5-to-8 estimate, and
  `app-speed-measured.md` prints the ratio it measured against the
  desktop record. How to take it: `05-testing/low-end-android.md`.
  **Numbers:** none until a phone is recorded.
- **Vondrák's precession on a grid (#541).** The precession matrix and
  mean obliquity of the default model are read on 16-day nodes, summed
  once a thread, and the cubic through the four nearest, in place of 32
  periodic terms of sines and cosines at every instant a search tries.
  The grid holds the series to 6.7e-16 rad from 1800 to 2400, the
  rounding of a number near one (`03-design/precession-grid.md`).
  The equation of the equinoxes' complementary terms, which the sky's
  sidereal time reads, are read the same way on daily nodes, within
  0.008 µas of `eect00`. `ltp::ltp`, `ltp::ltpeps` and `eect00` stay the
  exact ports. **Numbers:** values read through the precession and the
  sidereal time move in their last bits; the speed is the benchmarks
  workflow's.
- **The festival descriptions are said in Hindi and Sanskrit (#530).**
  The 42 described festivals' `about` is written in hi-Deva-IN and
  sa-Deva (sa-Latn derived), with `sdk.voice`'s `about`, `observance` and
  `who` in both and the seven traditions named in Sanskrit, so a Hindi
  page no longer falls back to English around Hindi names. A
  description's sources name the works, never a repository path. Tests
  hold both: no source with a path or a code span, and every description
  and act said in Nepali, Hindi and Sanskrit with no Latin letter.
- **A sankranti's punya kala names its ayana and its rule (#561).**
  `PunyaKala` gains `ayana` (the uttarayana from Makara to Mithuna, the
  dakshinayana from Karka to Dhanu) and `rule`, the step that set the
  window (`DAYTIME`, `TURNED_OVER`, `NIGHT_BEFORE_MIDNIGHT`,
  `NIGHT_AFTER_MIDNIGHT`, `AYANA_AT_NIGHT`), whose `PunyaRule::source`
  cites *Dharmasindhu* and *Nirnayasindhu*. With the entry's moment and
  sign already on it, a sankranti page reads one record; the eclipses
  already answer kind, magnitude, contacts, whether a place sees them and
  the sutak.
- **Dashain, Tihar and Chhath hold their printed days in VS 2082 too
  (#560).** The groups give each member's rule and day in the festival's
  order; a test now holds VS 2082's (2025) Ghatasthapana, Vijaya Dashami,
  Lakshmi puja with the dogs' day, Bhai Tika and Chhath's evening arghya
  beside VS 2083's.
- **A family's vow is a rite of its own (#559).** `AnniversaryKind::Vrata`
  keeps a fast a family took on a death or a birth by the tithi at
  sunrise, the earlier of two sunrises, in the ordinary month, and names
  its convention `anniversary.vrata`: no text in hand rules on a private
  vow. With the shraddha (kutapa to rauhina, or aparahna for a parvana)
  and the janma tithi (sunrise), each year's day comes with the window
  and the clause that decided it and where that clause is stated; a
  month's Ekadashi is the Ekadashi rules' (`EKADASHI_SMARTA`,
  `EKADASHI_VAISHNAVA`), with its parana.
- **One Bala Chaturdashi (#528).** `NEPAL_PANCHANGA` kept two rules
  for बालाचतुर्दशी, one line of the committee's print, so the festivals
  view gave one festival twice on one day. `BALA_CHATURDASHI` is the one
  rule now, with its sunrise fit, its Newar group and the print's bold
  mark; `BALA_CHATURDASHI_BALA` is one of its names, so a saved key
  still renders. A test fails when two rules cite the same printed lines
  for one tithi under one name in any locale (Ganga and Rameshwar puja
  share रामेश्वरगङ्गापूजा and are named apart).
- **Every Nepal rule says what its day rests on (#537).** Kind 177,
  `rule_basis`, names three members in five locales:
  - `TEXT`: a source states the rule (a nibandha's kala rule, or a
    community's own rule as its ethnography gives it);
  - `FITTED`: the window and tie were chosen to give the printed days in
    every year measured;
  - `PUBLISHED_ONLY`: the printed days alone.

  `FestivalRule.basis` and `FollowingRule.basis` carry the member.
  Every rule of `NEPAL`, `NEPAL_PANCHANGA` and `DHARMASINDHU` has one,
  and a pack that borrows a rule keeps it. The counts are 35 text, 266
  fitted and 3 published-only karmakala rules, and 1, 39 and 2 counted
  days. 17 rows of the fitted table are text-ruled: the fits the rc.8
  audit took from a cited kala rule (`03-design/festival-rules.md`
  §10.8). **Numbers:** no day moves. The packs that carry the field hash
  anew: Nepal's, *Dharmasindhu*'s and the India packs that borrow from
  them.
- **A range's spans by kind, in one call (#555).** `almanac.rangeSpans`
  (`ts_almanac_range_spans`, `sdk.almanac().range_spans`) answers, over
  up to 366 dates, the spans of each kind asked as `{kind, member, from,
  to}`, joined across the days' boundaries and clipped to the range:
  `PANCHAKA` one span a run, its member the run's name under
  `panchanga.panchaka_name` and absent under `NONE`; `BHADRA`, the vishti
  karana; `KHARMAS`, the Sun in Sagittarius or Pisces; `MALMAS`, the
  adhika month, new moon to new moon; and `RIKTA`, the fourth, ninth and
  fourteenth tithis. The spans are assembled from the days `almanac.days`
  answers, so each covers exactly the parts of those days it joins; a
  month view's bands are one call where they were a call a day. The
  wedding days the issue also asks for are not among the kinds: a day open
  for a marriage is the muhurta search's verdict under a rule set, not a
  part of the day. **Numbers:** none.
- **The provider kit leaves teistro's features to its consumer (#532).**
  `teistro-ephemeris-kit` took `teistro` with `full`, and cargo unifies
  features, so any build linking a provider adapter on the kit got every
  module family and every text switch, whatever the consumer named. The
  kit now takes `teistro` without its defaults and with `chart` alone,
  the one family its chart checks call. A consumer that links an adapter
  must now name every family, locale and text switch it uses
  (`festival-about`, `muhurta-reasons`, `rashifal-reading` or `texts`)
  on its own `teistro` line; one that relied on the adapter to bring
  them in loses them in its native builds as it already had in the
  browser build. A new lint, `providers-leave-switches`, refuses `full`,
  a group or a switch on the kit's or an adapter's own `teistro` line.
  **Numbers:** none.

- **Each day's limbs explained (#557).** `almanac.limbDetails` answers,
  for every date of a range, the Sun's and the Moon's sidereal longitudes
  at the sunrise with the elongation and the yoga's sum, and each tithi,
  nakshatra, yoga and karana the day holds with its place in its cycle
  (a karana's half-tithi of the month, 1 to 60, so the repeating karanas
  are told apart), the arc of the angle it stands for, when it ran, and
  which of the day's two sunrises it held: `BOTH` is a vriddhi, `NEITHER`
  a kshaya. Each nakshatra carries its four padas with their times and
  navamsha signs. The members and times are the day's own, read in the
  same sky; a test holds two months at Kathmandu to the days' answers
  and finds a vriddhi and a kshaya in them. The reference facts beside
  them are catalogue attributes: the new `nakshatra_symbol` kind (number
  176) gives each nakshatra its figure, from Burgess's notes to the
  Surya-Siddhanta (1860), named in all five locales; Shatabhisha's circle
  is marked unverified, since the sentence giving it is illegible in both
  scans read. A tithi's deity and class, a nakshatra's lord, deity, gana
  and pada syllables, a yoga's lord and auspiciousness and a karana's
  deity and motion were already there. Every binding reads the record
  through its generated JSON entry; no hand-written binding code.
  **Numbers:** none.
- **A day's full series from sunrise to sunrise in one answer (#556).**
  `almanac.daySeries` (`ts_almanac_day_series`,
  `sdk.almanac().day_series`) takes one date, the place and the clock
  (`utcOffsetSeconds` or a `zone`) and answers the day's sunrise, sunset
  and next sunrise with every window it holds, in the order they begin:
  the sixteen choghadiya and thirty muhurtas, Rahu kaala, Yamaghanda and
  Gulika kaala, Abhijit (left out on a Wednesday, when it is not
  effective) and Brahma muhurta, the durmuhurtas, varjyam and amrit
  kalam, the twenty-four horas, the vara vela, kaala vela and kaala
  ratri, and the agni, Shiva, chandra, Rahu and Bhadra vasas. Each window
  has its `kind`, its `member` as a catalogue full key, its `number` in
  its half, `from` and `to`, `daytime`, its `nature` where the catalogue
  gives one (a choghadiya's and a kaala's) and, for a vasa, `counted`,
  how it is counted. Every window is read off the day's own answer, so
  the two never disagree; a test holds each to the day of 14 December
  2026 at Kathmandu. Godhuli is not in it: the SDK does not reckon it
  yet. A muhurta carries no member or nature, since the catalogue has
  none for the fifteen. **Numbers:** none.
- **What the geo port can now ask (#536).** A saved place's id is looked
  up within its own id line: `PlaceLookup` and `PlaceNamesRequest` take an
  optional `line`, and the teigeodata adapter then asks only the packs
  whose licence names it, so an id the other line numbers is not found
  and a retired id is followed within the line (`LookedUpPlace.moved`).
  The SDK refuses, as `PROVIDER` on `place.line`, a place answered from
  another line. `PlaceSearch` takes `strict` for teigeodata's tier order:
  exact names first, then prefixes, then the rest. `NamedPlace` carries
  `elevationM`, the place's own height from its pack, so a city with no
  terrain under it still has one; the adapter's new `elevation` feature
  reads it, and `terrain` turns it on. `GeoSource` carries
  `attributions`, each pack's credit once, for an About screen; a place
  table's source may state them too. Every new field is left out when
  unset, so earlier answers and their hashes are unchanged; a Rust
  caller that builds these records field by field adds the new fields.
  The adapter's teigeodata dependencies name `version = "=1.3.0"` beside
  their tag, so cargo-deny reads a pin, not a wildcard. **Numbers:** none.
- **A limb's next member, a member's ordinal, and the distance between
  two places (#548).** `Catalogued::ordinal` and `from_ordinal` give
  every catalogued member's place in its kind counted from 1 (Purnima 15,
  Amavasya 30, Revati 27). `limb::Cycle::after` gives the tithi,
  nakshatra or yoga that follows one. `limb::karana_after` gives the
  karana that follows a half of a tithi by the month's rule: the movable
  seven cycle, and Krishna Chaturdashi's Vishti is followed by Shakuni,
  Chatushpada, Naga and Kimstughna. `Limbs::then` gives what each limb
  turns to after a day's last member. `great_circle` makes public the
  distance and initial bearing the place table's nearest lookup has
  always reckoned. These are Rust APIs. The day's answer carries `then`
  in every binding with the explain layer (#557). **Numbers:** none.
- **A choghadiya's and a kaala's nature: good, neutral or bad (#534).**
  The new `period_nature` kind (`GOOD`, `NEUTRAL`, `BAD`) and a `nature`
  attribute on every choghadiya and kaala, named in every locale. Char
  and Gulika kaala read `NEUTRAL`, as the printed panchangas show them;
  `auspicious` is kept and unchanged. Gulika's nature is a printed
  convention: sources disagree (crux C2447). `Kind::from_number` is now
  generated as a walk over `Kind::ALL`, so adding a kind no longer
  lengthens it. **Numbers:** none.
- **The Sun's crossings of any altitude (#547).** `almanac.sunCrossings`
  (`ts_almanac_sun_crossings`, `sdk.almanac().sun_crossings`) answers,
  for every date of a range and each of up to 16 altitudes, the instants
  the Sun's centre rises and sets through that altitude in the date's
  civil day, or whether it stays above or below (`CROSSES`,
  `ALWAYS_ABOVE`, `ALWAYS_BELOW`). The altitude is geometric, without
  refraction, as the twilights are defined: −6°, −12° and −18° for civil,
  nautical and astronomical twilight, and +6° for the golden hour's edge.
  A year's twilight table is one call, where it took a context per
  altitude. Kathmandu's crossings on 14 December 2026 agree with NOAA's
  solar equations to 1.5 minutes. **Numbers:** none; a new answer.
- **Where the choghadiya is (#554).** Nothing moved: every day
  `almanac.days` answers carries `choghadiya`, `horas` and `muhurtas`.
  Since rc.10, though, the MCP server answers brief when a call names no
  `detail`, and the brief day keeps only the day, the limbs, the kaalas,
  the durmuhurtas, the month, the Moon, the Sun and the omens. Ask with
  `"detail": "full"`, with a `fields` mask such as
  `["days.choghadiya"]`, or start the server with `--answers full`.
  **Numbers:** none.
- **The panchanga's own words and Saturn's spells are catalogue members
  (#550).** Kind 173, `panchanga_term`, names the limbs as headings
  (Tithi, Nakshatra, Yoga, Karana, Vara, Paksha) and the day's named
  windows (Brahma muhurta, Abhijit muhurta, Choghadiya, punya kaal);
  kind 174, `saturn_spell`, names Sade Sati, its rising, peak and setting
  phases, the dhaiya, Kantaka Shani and Ashtama Shani. Each is named in
  en, ne, hi and sa, with a short form where the long one differs
  ("Brahma muhurta", "Brahma"), so a consumer reads its headings from
  the SDK rather than keeping its own. **Numbers:** none.
- **The rites a muhurta is sought for, named in every language (#549).**
  The new `muhurta_rite` kind (number 172) catalogues 21 rites: the samskaras,
  the house's beginning, worship and entry, a shop's opening, a journey,
  buying, selling, new clothes and a vehicle, and four the SDK has no
  rules for yet (eating the new harvest, the harvest's first cutting, a
  Rudri recitation and a fire ritual). Each member's `activities` names
  the muhurta activities whose rules elect it, and every activity is
  one rite's. Every rite has a name, prose and IAST form in English,
  Nepali, Hindi and Sanskrit in both scripts, with a short form where
  one differs; Nepali says व्रतबन्ध for the thread ceremony and gives
  पास्नी, न्वारान, छेवर and न्वागी as the short forms. **Numbers:** none.
- **The sky state at a place now (#558).** `almanac.skyState`
  (`ts_almanac_sky_state`, `sdk.almanac().sky_state`) answers, at each of
  up to 64 instants and a place, the Sun's and the Moon's topocentric
  altitude (airless and refracted) and azimuth from north through east,
  and the Moon's phase angle, lit fraction, the position angle of its
  bright limb and its parallactic angle, with the clock's offset at each
  instant (`utcOffsetSeconds` or a `zone`). The places are the sky
  view's; the Moon's light is geocentric, as Meeus's *Astronomical
  Algorithms* ch. 48 and an almanac give it. It agrees with Meeus's
  worked examples 48.a and 48.b (k = 0.6786, χ = 285.0°) and, at Palomar
  then and at Kathmandu on 14 December 2026, with Meeus's and NOAA's
  reckonings of the altitudes and azimuths to within 0.1°.
  **Numbers:** none; a new answer.
- **A day's vara vela, kaala vela and kaala ratri (barbela, kaalbela,
  kaalratri) on asking (#533).** The new `vela` kind is named in every
  locale. `AlmanacRequest::with_velas`, the days request's `velas` and
  the FFI's `TS_PANCHANGA_VELAS` section give each day the stretches an
  almanac marks beside the choghadiya, in the order they run, with a
  `velas` option in every binding. The `panchanga` blob's per-day
  `counts` section gains a `velas` column, so `TS_ABI_VERSION` is 6 and
  a binding built for 5 must be regenerated:
  - **Vara vela:** the daylight's eighth the vara fixes: 4, 7, 2, 5, 8, 3
    and 6 from Sunday.
  - **Kaala vela:** every daylight eighth Saturn rules (the Kaal
    choghadiya).
  - **Kaala ratri:** every night eighth Mercury rules (the night's Laabh
    choghadiya).

  On Saturday the kaala vela and kaala ratri each come twice. Drik
  Panchang's choghadiya page for a week at New Delhi is the reference:
  every eighth matches, and every start is within three minutes (crux
  C2448). A day not asked hashes as before. **Numbers:** none.
- **The calculation version is 3.** The Earth's fitted segments are four
  days long, where they were two: the completion's Earth state
  (`eraEpv00`, for aberration), and the built-in series' Earth, which is
  the Sun, at every tier (`03-design/planet-fits.md` §2a). Each was
  measured at each tier as the planets' segments were, and holds within
  twice its two-day error. **Numbers:** the Sun moves by under 1e-6″ on
  the built-in series, the aberration by under 1e-8″ on any provider;
  every content hash and receipt moves with the version. The Moon stays
  at two days, where four would be sixty times its error. Vondrák's
  precession and the equinoxes' complementary terms on grids (below)
  move numbers under the same version.
- **Fitted stores grow on demand.** The Moon's, the Earth's and the
  Earth state's segment stores start at 256 segments and double, up to
  2,048 (1,024 for the Earth state), whenever a segment would evict
  another (`teistro_core::chebyshev::Segments::growing`). Fifty people's
  anniversaries over a decade on the built-in series fall from 2.44 s to
  1.82 s; a thread asking a year holds 227 KB, where it held 554 KB.
  **Numbers:** none; a grown store answers the same bits.
- **The equinox step builds an instant's precession once.** The matrix
  and mean obliquities at an instant, and a step either side for a
  speed, are built once for every body asked at it, where each body
  built its own. A built-in day falls from 1.51 ms to 1.13 ms and a
  year's festivals from 71.6 ms to 64.6 ms. **Numbers:** none.

## 1.0.0-rc.15

The fifteenth release candidate of 1.0.0. The frame knobs reach the port's
whole frame (heliocentric, J2000, equatorial, mean planets), a consumer can
bring profiles of its own, and searches run on fitted planets and a
nutation grid. Because computed numbers move, the calculation version is
now 2. It is released on GitHub only; no package goes to a registry.

- **The calculation version is 2.** Every answer's provenance names
  `calculation_version: 2`, which a consumer's cache key carries
  (ADR-0020). **Numbers:** the moves are the nutation grid's and the
  fitted planets' below, each under 0.01 mas; a chart's planets do not
  move. Every receipt moves with the version.
- **Frame knobs (SR-111a).** `frame.centre` gains `HELIOCENTRIC` and
  `BARYCENTRIC`; `frame.positions` gains `ASTROMETRIC`, `NO_DEFLECTION` and
  `NO_ABERRATION`; two new knobs, `frame.equinox` (`TRUE_OF_DATE`,
  `MEAN_OF_DATE`, `J2000`) and `frame.coordinates` (`ECLIPTIC`,
  `EQUATORIAL`), reach the port's frame from the settings. Signs,
  nakshatras and the panchanga refuse `J2000` and `EQUATORIAL` with
  `UNSUPPORTED` at the knob; a lagna or a house refuses a heliocentric or
  barycentric centre. Resolution refuses a sidereal zodiac on J2000
  (`equinox-sidereal`) or in equatorial coordinates
  (`coordinates-sidereal`), and a panchanga off the Earth
  (`panchanga-centre`); it warns of a true ayanamsha on the mean equinox of
  date (`equinox-true-basis`), and `ayanamsha-mean-basis` now warns on the
  true equinox of date only (`03-design/frame-knobs.md`, C2434 to C2436).
  **Numbers:** no value moves, each new knob's root being what the SDK
  read before. Every settings hash moves, the settings gaining
  `frame.equinox` and `frame.coordinates`; no profile version moves, since
  no profile but the root sets them.
- **Heliocentric places, J2000 both ways, and mean planets (SR-111b, c).**
  The completion answers a heliocentric place from any provider's
  geometric sky (the place less the geocentric Sun); apparent heliocentric
  places, the Sun's own and the lunar points' are refused, and the
  barycentre stays refused. A J2000 request that is corrected or seen from
  a place goes by the mean equinox of date and back, and mean-of-date
  columns are carried to J2000. `frame.planets` (`TRUE`, `MEAN`) puts a
  chart's grahas at their mean longitudes on the equinox of date: the
  IERS Conventions 2003 statement of Simon et al. 1994, the Moon `F + Ω`,
  Mercury and Venus the mean Sun (C2434, C2435); `planets-mean-node` warns
  beside the true node. Under the Surya Siddhanta they are the text's own
  madhyama: the port gains `mean_positions` (unsupported by default), the
  text's provider answers it, and `MeanSky` carries it through the same
  completion as the true places. **Numbers:** none under the root; every
  settings hash moves once more, the settings gaining `frame.planets`.
- **Positions in any frame as a record (SR-111 step 4).** `frame.positions`
  (`sdk.frame().positions`, `ts_frame_positions`, the MCP's
  `frame.positions` tool) answers a grid of instants and bodies in the
  frame a request names, part by part (`centre`, `equinox`,
  `coordinates`, `zodiac`, `corrections`), the rest the profile's
  (`sdk.frame().profile()`), completed and stamped as `ts_positions`
  answers.
- **Nutation on a grid (SR-120).** The SDK's sky reads IAU 2000B through
  `iau::nutation`: the series summed at 12-hour nodes, once a thread, and
  a cubic Hermite between them on the series' own rates, within 0.01 mas
  of the series from 1800 to 2400 (`03-design/nutation-grid.md`).
  `nut00b` stays the exact ERFA port. The panchanga scenario runs on half
  the instructions under callgrind (29.8 M to 14.7 M). **Numbers:** every
  apparent and true-basis value moves by under 0.01 mas; no settings hash moves.
- **Fitted planets for a search (SR-120).** The port's request gains
  `sweep`: the caller will ask again at nearby instants, and a provider
  may answer from a fit it reuses. The C request takes it from its
  reserved bytes, so `PositionRequestC` keeps its size and offsets. The
  built-in answers a sweep's Mercury to Neptune from Chebyshev fits of
  their VSOP87A sums, on segments whose length each tier measured for
  itself: 4 to 16 days at `full`, to 32 at `standard`, to 128 at
  `compact` (`03-design/planet-fits.md`). The length is a constant of the
  build, so an instant's value is the same bits whatever else a request
  asks. A search sets it; a chart, a single
  position and a grid do not, and still sum each planet once.
  **Numbers:** a search's planets move by under 4e-6 arcseconds (the
  instant's own resolution) and their rates by under 2e-8 degrees a day;
  a chart's do not move. No settings hash moves.
- **The Earth's fitted store holds 1,024 segments.** The almanac's days,
  festivals and eclipses ask the Earth some 4,500 times across five years,
  and 256 segments refitted 179 of them on every repeated call: twenty
  calls take 0.89 s natively rather than 2.01 s, for 440 kB a thread.
  `teistro_core::chebyshev::Segments::with_capacity` sizes a store.
  **Numbers:** none move; a refitted segment is the same fit.
- **A muhurta search asks for its sky in one call (SR-120).**
  `Longitudes::longitudes_and_speeds_at` gives many bodies at one
  instant. The provider-backed source answers it in one request, so the
  instant's ΔT, precession, nutation and sidereal offset are computed
  once rather than once per graha. Raman's 90-day search makes 22 488
  provider calls instead of 116 065 (`03-design/muhurta-measured.md`),
  which is the round trips a hosted provider pays across a binding.
  **Numbers:** none move; the values are the single-body calls' to the bit.
- **The wasm module timed against native (SR-120).** `cargo xtask
  measure-wasm-speed` times the app-speed requests through the Node addon
  and the wasm module in one Node. `check-wasm-speed` fails a module median
  past 3× the addon's (`05-testing/wasm-speed-measured.md`; first record
  1.55× to 2.38×).
- **Every value of a closed knob named, in four locales (SR-117).**
  `settings.explain` gives a closed knob's values as `choices`, each a
  `key` and its `label` in the context's locale (`MEAN`, "Mean node"),
  from `sdk.settings.value.<type>.<KEY>`: 292 values of 113 types in
  en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva, sa-Latn derived. **Breaking
  for rc.14's shape:** `values` of kind `CLOSED` had `keys`, a list of
  strings; it now has `choices`. A knob's description is its effect
  note, which a settings screen shows under the label (C2437).
- **Three more knobs measured (SR-117).** `settings.explain`'s `size`
  now covers `frame.ayanamsha` (Krishnamurti against Lahiri, a constant
  5.81′ on the panchanga's Moon), `frame.ayanamsha_basis` (mean against
  true, up to 18.96″, typically 12.10″) and `time.delta_t` (Espenak and
  Meeus 2006 against the measured table, typically 0.09 s, up to 12.96 s
  by 2100). The basis note said "up to 17.2″", the nutation's largest
  term alone; it now says 19″ in every locale. No number moves.
- **The bindings' typed answers carry rc.14's fields.** Python's
  `KnobExplained`, TypeScript's, Dart's and Java's `SettingsExplained.Knob`
  now have `label`, `tier`, `values`, `incompatible` and `size`, with
  `KnobChoice`, `KnobValues` and `EffectSize` beside them; rc.14 sent
  them in the JSON but the typed models dropped them.
- **A consumer's own profiles, as documents (SR-109).** A context takes
  profiles of the consumer's own (`ContextBuilder::profiles_json`,
  `options.profiles_json`): each a document with an id, a version, the
  profile it extends (a shipped one, or another of these, at most three
  deep), a patch, citations by knob, a mark and locks. `profile` names one
  by id as it names a shipped one; `settings.explain` reports what it sets
  under the new `CONSUMER` layer with its citations; and every answer under
  it carries the document as the provenance convention `profile.document`
  (`<id>@<version> sha256:<hash>`), while the settings hash stays the hash
  of the values. A lock holds a group or a knob against every later layer:
  a profile over it, the context's patch, a request's and a snapshot handed
  back; writing a locked knob's own value is laid. `Context::check_profile`
  (`ts_context_check_profile`) checks a document without building (C2432,
  C2433). **Breaking for the C ABI:** `ts_context_options` gains
  `profiles_json`, so `TS_ABI_VERSION` is 5 and a caller rebuilds against
  the new header.
- **A consumer with `default-features = false`** names the text switches
  it shows; see rc.12's entry below.

## 1.0.0-rc.14

The fourteenth release candidate of 1.0.0. Two almanacs compared now say
why each day, month and festival differs, `settings.explain` gives every
knob a tier, its values, its rules, a label in four locales and, for the
frame knobs, a measured size, and Nepal's pack names five more days. It is
released on GitHub only; no package goes to a registry.

- **Two reckonings compared, with the reason on every row (SR-94).**
  `almanac.disagreements` now answers the lunations two reckonings name or
  decide apart beside the days and festivals: each month row has both
  sides' amanta name, kind and decision margin (SR-92). Every month, limb
  and festival row carries a reason from a closed set, `MONTH_DECISION`,
  `LIMB_AT_SUNRISE`, `SUNRISE`, `MODEL` or `RULE`, and the minutes it
  turned on (C2430), read from instants already computed and the settings
  that differ; nothing is reckoned twice when the days and festivals are
  asked together. Each reason has a label and a note in the settings
  messages of en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva
  (`sdk.settings.reason.*`). The call keeps its name in Rust, C and every
  binding (the brief's `almanac.compare`), and is now an MCP tool that
  compares the server's context with the one `other` names. Numbers: no
  computed value or settings hash moves; the disagreements record grows a
  `months` list and a `reason` and `marginMinutes` on each row, and each
  locale's bundle grows by its ten new messages.

- **Gai Tihar and Aamako Mukh Herne Din (C2440, C2441).** Nepal's names
  gain two other names for days the pack already keeps: `GAI_TIHAR` on
  `GAI_PUJA`, the name the Ministry of Home Affairs' notice of VS 2079 and
  all three calendars published in Nepal print, which C2311 had left out
  because the committee's book prints गाईपूजा; and `AAMAKO_MUKH_HERNE_DIN`
  on `MATA_TIRTHA_AUNSI`, the mothers' twin of Kushe Aunsi's
  `BUBAKO_MUKH_HERNE_DIN`. Spellings of a name the day already has
  (सोह्रश्राद्ध प्रारम्भ, चौथी श्राद्ध, पहाडमा होली and the like) are not
  added (C2442). Numbers: no day moves and no key is added; two names are
  added, each named in four locales (sa-Latn follows by derivation).

- **World Photography Day (C2443).** Nepal's pack gains
  `WORLD_PHOTOGRAPHY_DAY` on 19 August, the date worldphotographyday.com
  gives and the day all three calendars published in Nepal print it.
  Numbers: no day moves; one key is added (19 August 2025 and 2026).

- **Guru Gobind Singh Jayanti in Nepal (C2444).** Nepal's pack gains
  `GURU_GOBIND_SINGH_JAYANTI` on 5 January, 23 Poh of the original
  Nanakshahi calendar, as the committee and all three calendars published
  in Nepal print it, in a Sikh group of its own. The India packs keep
  Pausha's bright 7th. Numbers: no day moves; one key is added to Nepal's
  pack (5 January 2026 and 2027).

- **The adhika month's first day (C2445).** Nepal's pack gains
  `ADHIKA_MASA_ARAMBHA` on the day whose sunrise holds an adhika month's
  bright 1st, whichever month is doubled. Numbers: no day moves; one key
  is added (18 September 2020, 18 July 2023, 17 May 2026). Eclipses are
  left to a design (C2446).

- **A knob's tier, values and rules in `settings.explain` (SR-117,
  C2437).** Each knob of `settings.explain` now says where a settings
  screen shows it (`tier`: `BASIC`, `ADVANCED` or `EXPERT`), what values
  it takes (`values`: a closed set's keys, a catalogue kind, a map, a
  structure, a number or a text) and the coherence rules it takes part in
  (`incompatible`, by id), its name in the context's locale (`label`, in
  en, ne, hi and sa) and, for the frame knobs measured, its effect as
  numbers (`size`: the typical and the largest difference over 1900 to
  2100: the true node 62.68′ and 117.96′ from the mean, the Moon from
  Kathmandu 33.23′ and 61.42′ from the Earth's centre, Mercury's true
  place 30.5″ and 60.7″ from its apparent one). The rules are declared
  in one table, `COHERENCE_RULES`, with each rule's severity and knobs.
  Numbers: no value or hash moves; five fields are added to each
  explained knob.

- **A month cell's date goes back in unchanged (JavaScript).** Month cells
  handed back a date whose `calendar` and `era` carried serde's spelling
  (`BIKRAM_SAMBAT`, `VIKRAMA`), so `calendar.convert` refused the date it
  had been given. Every date the layer hands back now carries the
  catalogue's members (`Calendar.BikramSambat`, `era.VIKRAMA`), whichever
  spelling the record held. Python, Dart and Java decode to typed members
  and were not affected. Numbers: none; code comparing a cell's calendar
  to `'BIKRAM_SAMBAT'` compares to `Calendar.BikramSambat`.

## 1.0.0-rc.13

The thirteenth release candidate of 1.0.0. 1.0.0-rc.12 was tagged, but its
release run stopped at the ABI gate, so nothing of it was published and its
work ships here, with the C ABI at 4. Champa shashthi keeps the month the
committee prints, Chonam gains the Chepang Sangh's own day, and
Chasukhel's Chandeshwari jatra ships beside Banepa's. It is released on
GitHub only; no package goes to a registry.

- **The C ABI is 4.** 1.0.0-rc.12's maha punya kala (SR-160) appended a
  `maha_punya_kala` column to the `panchanga` blob's per-day `counts`
  section. A binding generated for ABI 3 reads that section with one
  column fewer, so every later day's rows would come from the wrong
  place; `TS_ABI_VERSION` and every binding's generated ABI are 4, and a
  binding built for 3 refuses the library rather than misread it. The
  check that found it, `check-abi`, now runs on every pull request, not
  only in the release. Numbers: no answer moves.

- **Champa shashthi in Margashirsha (C2425).** Nepal's pack kept Champa
  shashthi on Magha's bright sixth, a day the committee prints as Skanda
  shashthi. Its VS 2083 print gives चम्पाषष्ठी on Margashirsha's bright
  sixth, the month *Dharmasindhu* keeps it in, so the key moves there, at
  sunrise. Numbers: `CHAMPA_SHASHTHI` moves from Magha's bright sixth to
  Margashirsha's, two lunar months earlier (15 December 2026 in VS 2083);
  no other key moves.

- **Chonam on the Chepang Sangh's day (C2428).** Nepal's pack gains
  `CHHONAM` on Bhadra 22, the day the Nepal Chepang Sangh has kept its
  collective Chonam since VS 2063 and Bagmati Province gives a holiday in
  Chitwan, Makwanpur and Dhading. `CHONAM_PARVA` stays on Bhadra's full
  moon, as the committee prints it; both now carry the community
  `CHEPANG` and the kind `REGIONAL_ETHNIC`. Numbers: no day moves; one key
  is added (7 September in 2025 and 2026), and `CHONAM_PARVA`'s
  description says VS 2063, not 2068.

- **Chasukhel's Chandeshwari jatra (C2429).** Nepal's pack gains
  `BHAKTAPUR_CHASUKHEL_CHANDESHWARI_JATRA` on Baishakh's full moon, the
  day of `BUDDHA_JAYANTI`, as Kantipur reports Bhaktapur keeping it before
  Chasukhel's Chandeshwari temple. Numbers: no day moves; one key is added
  (1 May 2026).

## 1.0.0-rc.12

The twelfth release candidate of 1.0.0. Every festival is described, the
rest as a corpus a consumer loads; a rashifal area has its own name and
line and a year is scored from its months; a build may leave out three
texts it does not show; a saved place is read back by its id; a sankranti
carries its maha punya kala; and the Nepal Sambat year keeps Kachhala's
first day, in a doubled Kartika too. It is released on GitHub only; no
package goes to a registry.

- **The Holika fire in Nepal (C199).** Nepal's packs keep the fire on the
  earlier day whenever its pradosha holds the full moon, as Narada's
  reading in *Nirnayasindhu* has it and as all eight of the gazette's hill
  Holi days of VS 2076 to 2083 fall, where *Dharmasindhu* takes the later
  day when the later pradosha holds part of it. India's packs are
  unchanged. Numbers: `HOLIKA`, `HOLI_HILLS`, `HOLI_TERAI` and `FAGU_PURNIMA`
  move a day earlier in Nepal's packs in the years both pradoshas hold the
  full moon (6 March 2023 among them).
- **The Dura new year (C2424).** `DURA_MHAIPRU_NAKUMA`, Poush 15 every
  year, as the Dura keep their year and as the gazette's notice of VS 2083
  gives it. Numbers: the Nepal packs gain one day a year.
- **One reader for every request (SR-159).** `strict` reads a parsed value
  through its own reader, which keeps the path as borrowed steps and writes
  it out only when a read fails, and hands every scalar to `serde_json`'s
  reader; `serde_path_to_error`, which wrapped the reader and every visitor
  in a second copy, is gone. A refusal names the same path as before.
  Numbers: none; the wasm module is smaller.
- **The Nepal Sambat year in a doubled Kartika (SR-158).** In BS 2085
  (2028) Kartika is doubled, and the new year moves from the adhika
  month's first day, 18 October 2028, to the nija Kachhala's first day,
  17 November, with the Mha puja and Govardhan puja: the adhika month is
  Anala, not Kachhala (C2418, superseding C2041). `nepal_sambat()` counts that Anala
  in the closing year 1148. Tihar itself still parts across the adhika
  month, Lakshmi puja on 17 October and the rest a month on, as the
  committee's former executive director computes it. A test holds Tihar
  together in every other year from 1800 to 2399.
  Numbers: the Nepal Sambat new year and the Nepal Sambat year of the days
  of an adhika Kartika; nothing else.
- **The Nepal Sambat new year at sunrise (C2423).** The new year is
  Kachhala's first day, the sunrise after Kartika's new moon, where the
  Nepal Sambat calendar already opened the year; the festival read
  Kartika's bright first at midday, the Mha puja's time. When the first
  begins after a sunrise and holds the next, the new year is the later
  day, with Govardhan puja, as the Nepal Gazette's notices of VS 2076 and
  2077 print it (28 and 29 October 2019, 15 and 16 November 2020).
  Numbers: `NEPAL_SAMBAT_NEW_YEAR` moves a day later in those years, and
  `festival.days` of `NEPAL_PANCHANGA` and `NEPAL` with it; nothing else.
- **A holiday notice's own record (SR-163).** Each holiday carries its
  `clause`, its `districts` (region keys such as `NP_JHAPA`, named in every
  locale) and `changes`: what a later decision did (`ADDED`, `DATED`,
  `CANCELLED`, `RESCOPED`), with the decision's document. The pack listing
  gains `holidayYears`, each notice's and decision's address, file SHA-256
  and retrieval day, and `restDays`: Saturday for everyone, and Sunday for
  government offices and educational institutions from Chaitra 23, 2082
  (`holiday_scope.OFFICES_AND_SCHOOLS`, new). VS 2083 gains the cabinet's
  decision of Bhadra 18: Gen Z Martyrs' Day a public holiday, and Bhadra 22
  a day of national mourning kept with offices open (C2419). Regions and
  communities are named in Hindi and Sanskrit.
  Numbers: `GEN_Z_MARTYRS_DAY`'s tier, now national by VS 2083's latest
  decision; nothing reckoned.
- **The gazette years' days (SR-157).** Durva ashtami, and Gaura parva
  with it, takes the earlier day the 8th touches (*Nirnayasindhu*
  "सा पूर्वा ग्राह्या"); its Agastya bar moves from Bhadra 22 to Bhadra 20
  and steps back a fortnight more when the dark 8th is barred too; Indra
  Jatra takes the later day when the 14th holds both sunrises. Every Nepal
  Gazette holiday of VS 2076 to 2083 is now held to its rule's day, or to a
  named exception (Holi 2079, Dura Mhaipru Nakuma) (C2420).
  Numbers: Durva ashtami and Gaura parva a day earlier wherever the 8th
  begins in the earlier day's daylight (of 2019 to 2027: 2020, 2022, 2024,
  2027) and a fortnight earlier in 2019 and 2023; Indra Jatra a day later
  in 2019.
- **The western sign beside the Indian one (SR-156).** Each rashi in
  `en-Latn` and `en-Latn-NP` carries `western` (Aries … Pisces), so Nepal's
  English heads a sign "Mesh (Aries)" from one record; typed as an optional
  `western` field in every binding. Numbers: none.
- **A score band named for its period (SR-162).** `score_band` records
  gain `day`, `week`, `month` and `year` forms in every locale, a baseline
  score carries its `period`, and `band_form()` names the form to read.
  Numbers: none.

- **The maha punya kala (SR-160).** A sankranti's punya kala now carries
  `maha`, the five nadis of the window nearest the entry, which the
  *Dharmasindhu*'s Pausha chapter calls the most meritorious (C2421). It
  crosses as span section 44, `maha_punya_kala`, read by every binding,
  and the day's sentences say both windows in every locale. A façade test
  reads every sankranti at Kathmandu from 1800 to 2399 and holds each
  window to the day `MonthStartRule::Punyakala` begins the month on, but
  for the twilights and the stretch between the clock's midnight and the
  night's middle, which it counts.

- **Hijri months in Nepali (SR-161).** ne-Deva-NP names the twelve Hijri
  months in Devanagari as Nepali print spells them (मुहर्रम … जिल्हिज्जा)
  and leads its dates and month titles with हिजरी, where it wrote CLDR's
  English names and "AH". A test holds every Hindi, Nepali and Sanskrit
  calendar message free of Latin letters.
- **A saved place read back, on teigeodata 1.3 (SR-164).** `geo.place`
  (`sdk.geo().place`, `ts_geo_place`, every binding and the MCP tool)
  answers `{asked, place, moved}`: a place by its id, a retired id followed
  to the place that replaced it and `moved` said, so a caller stores the
  new id. `NamedPlace` gains `zone` (its IANA zone), `class` (a landmark's
  kind) and `line` (the id line: the pack's licence, `odbl` for a main
  build and `cc-by-4.0` for a lite one). The teigeodata adapter moves to
  `v1.3.0`, which reads the live catalog's entries and says a pack's
  licence. Numbers: none.

**Every festival described, as a corpus a consumer loads (SR-153, stage b).**
**Numbers:** none. No day moves; a listing asked with `about` gains subjects.
- **Added:** 709 more festivals described in English and Nepali, beside stage (a)'s 42:
  what each day is, how it is kept and the works the facts come from. Their acts and
  sources are in the SDK, so a listing asked with `about` names them in every build; their
  `about` sentences are a corpus loaded at run time (`packs/festivals`), not embedded, so
  no artefact grows by them (`docs/03-design/festival-about.md` §7, C2417). Twenty-seven
  subjects stay `unwritten` until a source confirms them or their date rule is checked.
- **Added:** each release ships every corpus under `packs/` as
  `teistro-<corpus>-<version>-<tag>.tbundle` (the readings, the state readings and the
  festival descriptions), listed in `checksums.txt` and `manifest.json`'s `corpusBundles`.
- **Changed:** 238 more acts (`observance`) are named in English and Nepali.
- **The seven choghadiya in plain words (SR-155).** `packs/states` gives
  each `choghadiya.<KEY>` a `phala` and a `phalaProse` in English, Hindi,
  Nepali and Sanskrit (and the derived `sa-Latn`), so the day's panel
  names what every period favours in the same words as Rahu Kaal, Gulika
  and Yamaganda; the tithi, vara, nakshatra and yoga readings were there
  already. No number moves.
- **Texts a build may leave out (core#241).** Three new switches of
  `teistro`, forwarded by `teistro-ffi` and the wasm crate:
  `festival-about`, `muhurta-reasons` and `rashifal-reading`, which
  `texts` and `full` name. A build without one carries none of the
  text's words in its bundles (about 49 kB of `en-Latn`'s sources for the
  three) and refuses a request for it as `UNSUPPORTED` naming the
  feature. A build that names `full`, the default, is unchanged.
  **A consumer with `default-features = false` must name the switches it
  shows:** `rashifal_answers` asked for readings refuses without
  `rashifal-reading`, as muhurta reasons do without `muhurta-reasons` and a
  festival's about text without `festival-about`. No number moves.

- **A rashifal area's name, and its note as a line of its own.** The
  reading voice gains `sdk.voice.rashifal.areaName` (`$area`: WORK, MONEY,
  LOVE_FAMILY or HEALTH) and `areaLine.<AREA>.<BAND>`, each area note as a
  line that stands alone, read with the note's own slots so its `variant`
  picks the matching wording. English writes the lines in sentence case;
  Hindi, Nepali and Sanskrit's notes already stand alone and are reused.
  No number moves.
- **A year scored from its months (C2422).** A `YEARLY` baseline's
  overall and areas are now the rounded means of the window's months in
  its calendar, each scored as `MONTHLY`, and the band and the reading's
  headline are read from that mean, so a year never says a word its
  months do not. **Numbers:** every `YEARLY` baseline's `overall`,
  `areas` and `band` move to the months' mean; its key influences and
  lucky items, and every other period's scores, do not.

## 1.0.0-rc.11

The eleventh release candidate of 1.0.0. A muhurta window says why it is
good, the rashifal's reading voice speaks Hindi and Sanskrit, and a festival
pack can describe its days: what each is, how it is kept and who keeps it
where, for the forty-two days Nepal's national panchanga marks most. It is
released on GitHub only; no package goes to a registry.
**Numbers:** none. Measured against 1.0.0-rc.10's tree: no chart, day,
festival, window, score, band or settings hash moves. Each addition is said
only when a request asks for it (`reasons`, `readings`, `about`), and an
answer that does not ask is unchanged, hash for hash.

**What a festival is, how it is kept, and who keeps it where (SR-153, stage a).**
**Numbers:** none. No day moves; a listing asked with `about` gains descriptions.
- **Added:** `PackRequest.about`: a pack listing asked with it carries `about`, one
  `FestivalAbout` per festival or group the SDK describes (its `about`, `observance` and `who`
  items and the works its facts come from), and `unwritten`, the subjects it does not yet
  describe. Forty-two subjects of Nepal's national panchanga are described in English and
  Nepali, Dashain's and Tihar's groups among them. In every binding: Node
  `festivalPack(pack, {about: true})`, Python `festival_pack(pack, about=True)`, Dart
  `festivalPack(pack, about: true)` and Java `festivalPack(pack, true)`.
- **Added:** the open kinds `observance`, `community` and `region`, and the messages
  `sdk.voice.festival.{about,observance,who}`; every community and region a shipped pack's
  meta names has an English and a Nepali name (`docs/03-design/festival-about.md`).
- **Changed:** the groups `DASHAIN` and `TIHAR` are named in en, ne, hi and sa; the ne pack's
  size budget rises to 448,000 bytes.

**The rashifal's reading voice in Hindi and Sanskrit (SR-152, S3).**
**Numbers:** none. No plan changes; only the words a hi or sa pack says them with.
- **Added:** `hi-Deva-IN` and `sa-Deva` write every intent the reading plan names
  (`sdk.voice.rashifal.*`), final and with their own variants, so `rashifal.reading(...)`
  renders whole in four languages. Sanskrit compounds a graha's or a sign's stem
  (`सूर्यग्रहः`, `मेषराशिम्`) and says a house's theme with `-विषये`; Hindi follows the Nepali
  wording's sense. sa-Latn reads the voice from its fallback until its messages are derived.
- **Changed:** the hi and sa packs' size budgets rise to hold the voice
  (`docs/05-testing/pack-budgets.json`).

**Why a muhurta window is good (SR-154).**
**Numbers:** none. A search that does not ask for `reasons` answers and hashes as before.
- **Added:** a muhurta search asked with `reasons` answers, for every window, a "why this
  date" line and a list in three runs: what favours it (`FOR`), what holds against it
  without barring it (`DESPITE`) and the doshas it avoided (`AVOIDED`). Each item is an
  intent of the voice pack (`sdk.voice.muhurta.*`) whose slots are the clause's members in
  full keys, and a `FOR` or `DESPITE` reason points at its clause in the window's `holds`
  or `fails`. "Avoided" names only a dosha the search judges for every window, and the
  rite's own bars (`docs/03-design/muhurta-reasons.md`). The election record carries them
  too. en and ne ship final; every binding reads them as typed records (`MuhurtaReasons`).

## 1.0.0-rc.10

The tenth release candidate of 1.0.0. The rashifal gains its reading voice:
the headline, the short reading, the plain why, the four areas and the lucky
items that the dailies and calendar apps print, each sentence naming the
facts it rests on, worded in English and Nepali. It is released on GitHub
only; no package goes to a registry.
**Numbers:** none. Measured against 1.0.0-rc.9's tree: no chart, day,
festival, score, band or settings hash moves. The reading voice is a second
register over the facts and score rc.9 already answered, and it is said only
when a batch asks for it.

**The rashifal's reading voice (SR-152 S1 and S2, C2359 to C2363).**
**Numbers:** none. A batch that does not ask for `readings` answers as before.
- **Added:** `readings: true` beside a `baseline` period answers each sign's
  `ReadingPlan`: a `headline`, the reading's `parts` (a day split at the
  Moon's change of sign, a week's start, middle and end from its daily
  scores, a month's halves at its largest event, a year's slow grahas and
  quarters), a plain `why`, four `areas` (WORK, MONEY, LOVE_FAMILY and
  HEALTH, each with its band and a note), the `lucky` colour, number, day
  and direction, and the sign's nine name `syllables`
  (`03-design/rashifal-reading.md`). A batch asking for readings without a
  period is refused at `rashifal.readings`.
- **Added:** every item is an intent with its slots, so
  `intl.render(item.intent, item.params)` is the whole call. It names the
  facts it rests on (`ReadingFact`: a transit, Saturn, an event, an
  influence, a band, the lucky items or the syllables), how firmly it is
  said (`ReadingHedge`) and whether it is a caution; a period keeps its
  caution budget and no part ends on one. Every fact an item names exists in
  the same answer.
- **Added:** a seeded `variant` picks among a pack's wordings, so a day
  reads the same everywhere and the next day differs. The intl engine
  selects on `:integer cycle=N`, the value modulo N (C2360).
- **Added:** the `sdk.voice` namespace in `en-Latn` and `ne-Deva-NP`, final,
  from the consumer's voice guide; the maintainer reviews it after shipping
  (Q42). Hindi and Sanskrit follow (S3).
- **Added:** the readings in every binding (Python, Node, Dart and Java)
  as typed plans, and through `ts_rashifal` over the C ABI. The voice is
  part of the `rashifal` family, behind the `rashifal-reading` feature (in
  `full`); a build without it refuses readings as CAPABILITY rather than
  leaving them out.
- **Changed:** the `en-Latn` bundle grows to about 255 KB and `ne-Deva-NP`
  to about 362 KB; their budgets are 290,000 and 405,000 bytes.

**Tests.**
- **Fixed:** the MCP server's stdio reader is held at a line split across
  reads by a fixed test, where only a pipe's chance split reached it.

## 1.0.0-rc.9

The ninth release candidate of 1.0.0. It brings the days Nepal's calendars
print that the SDK had not named: thirty-three international and keepers'
days, thirty Newar, Tharu and vrata days with the fourteen manvadis, the
other names Nepal gives its days, and the government's gazetted holidays for
every year from VS 2076 to 2083. The rashifal scores its period as Nepal
reads it (batch 1). It is released on GitHub only; no package goes to a
registry.
**Numbers:** measured against 1.0.0-rc.8's tree entry by entry: each entry
below says what it moves.

**Seventeen international and keepers' days Nepal's calendars print (C2345).**
**Numbers:** 17 rules join `NEPAL_PANCHANGA`, 15 on a fixed Gregorian date and 2 on a
weekday of the month; no existing rule's day moves.
- **Added:** thirteen of the UN's international days on the dates its list gives (read
  2026-11-23), among them `WORLD_HEPATITIS_DAY`, `INTERNATIONAL_DAY_OF_NEUTRALITY` and
  `WORLD_BREASTFEEDING_WEEK` on its first day; `GLOBAL_TIGER_DAY` (29 July) and
  `WORLD_SUICIDE_PREVENTION_DAY` (10 September) on their keepers' dates; and
  `WORLD_LEPROSY_DAY` (January's last Sunday) and `INTERNATIONAL_DAY_OF_COOPERATIVES` (July's
  first Saturday). Each is named in every locale, in Nepali as Nepal's calendars mostly print
  it. Safer Internet Day stays out: its kept Tuesdays fit no weekday rule (C1806).

**Nepal's other names for its days (C2340 to C2342).**
**Numbers:** none. No day moves; only the names a Nepal entry leads with or lists change.
- **Changed:** `MESHA_SANKRANTI` leads with `NAYA_BARSHA` (नयाँ वर्ष) in Nepal, as the
  Ministry of Home Affairs' notices of VS 2076 to 2083 name Baisakh 1's holiday the new
  year; the sign's and the month's names follow it (C2341).
- **Added:** 18 name keys in the five locales, each an other name of a day the pack already
  keeps: `LUTO_FALNE_DIN` (Karkata sankranti), `GHYA_CHAKU_SALHU` (Makara sankranti),
  `RASHTRIYA_EKATA_DIWAS` (Prithvi Jayanti, which keeps its lead, C2340),
  `NEPAL_SAMBAT_ARAMBHA` (the notices' name for Nepal Sambat's new year),
  `BUBAKO_MUKH_HERNE_DIN` (Kushe Aunsi), `UDHAULI_PARVA`, `BISKA_JATRA` (Yosin patan),
  `YOSIN_THANEGU` (Yosin utthan, Bhaktapur's raising of the pole),
  `KWATI_KHANE_DIN`, `SHATABIJ_ROPAN` (Bala Chaturdashi), `JANA_BAHA_DYAH_NHAVAN` (Seto
  Machhindranath's bath), `PISHACHA_CHATURDASHI` (Pahan charhe), `NIMKO_PAAT_KHANE_DIN`
  and `JYOTISH_DIWAS` (Samvatsara arambha), `MOHARATRI` (Janmashtami), `SAPTARSHI_PUJA`
  (Rishi Panchami), `PAUSHE_AUNSI` (Gaya Mauni Aunsi) and `NAYA_BARSHA`. Nepal's names
  table grows from 38 entries to 51. Each name is printed on its day by one to three of
  Nepal's calendars over VS 2076 to 2083, in 4 to 20 of the 24 calendar-years.
- Tulasi's seed-sowing on Nirjala Ekadashi is not named as `TULASI_DAL_RAKHNE`: the
  calendars print two acts, and it waits for a rule of its own (C2342).

**Nepal's gazetted holidays for every year from VS 2076 (SR-123, SR-145).**
**Numbers:** none reckoned. No festival's day and no tier moves: the tiers stay VS 2083's
notice's, the latest. `NEPAL_GAZETTE` lists VS 2076 to 2083 (346 holidays) where it listed
VS 2083's 45, so `NEPAL` and `NEPAL_PANCHANGA`'s pack listings carry every year's, and
`coverage().holidays` answers `years` 2076 to 2083.
- **Added:** the Ministry of Home Affairs' yearly notices of VS 2076 to 2082 (Nepal Gazette
  vol. 68 no. 58 to vol. 74 no. 59, part 5), each clause with its words, festival keys,
  scope and days, and the later notices found: added holidays (VS 2076's Eid, state visit and
  Kija Puja, VS 2078's nationwide Gyalpo Lhosar, VS 2079's day of mourning, VS 2081's Ram
  Navami), VS 2076's Bhoto Jatra and VS 2080's Eid dated, and VS 2080's Janayuddha Day
  cancelled (`HolidaySet::cancelled`).
- **Added:** `Holiday.year`; `HolidaySet::years`, `holidays_of` and `cancelled`.
- **Changed:** each year's notice, VS 2083's too, is data
  (`crates/panchanga/data/np-holidays/<year>.json`) read by one loader and held to its shape
  by a unit test, where VS 2083's was hand-written rows. `HolidaySet::year` is gone (use
  `years`); `festival_days` and `nepal_gazette_scope` take the year (`None`: the latest).
  A holiday naming no festival the SDK keys is listed with none, its words naming it.

**The rashifal as Nepal reads it, batch 1 (SR-151, C2331 to C2333).**
**Numbers:** a request that leaves `events` at its default scores as before;
one that asks other events (none, Saturn's alone, the Moon's beside the rest)
now scores as the default does, where its score moved with what it asked (the
consumer's Mithuna, 32 with the default and 33 with the Moon). A period whose
request asked fewer grahas than C360's set may now say a graha `holds` where
the sign bound could not tell before, since every graha of the set is now
searched. Every `chart.rashifal` answer gains `period.scored`, so its JSON
and any hash of it move. `rashifal-measured.md`'s daily scores, which asked
no events and now count C360's, move: the tables move the score on 1870
sign-days of 4380 (was 1871) and 06:00 on 83 (was 81). `en-Latn-NP` names
the twelve signs Mesh to Meen where it said Aries to Pisces, so 844 of the
2389 items of `interpret-measured.md`'s founded chart now read otherwise than
in English (none did); `sa-Deva` and `sa-Latn` say the rashifal's four lines
in Sanskrit where they fell back to English, and now answer all 2389 items
from their own messages (1537 before). No other locale's text and no other
answer moves.
- **Changed:** a score counts C360's events, every graha's but the Moon's,
  whatever `events` asks to be reported; `events` chooses only what each
  reading reports and the plans say (C2331). `baseline::baseline_score` takes
  the events it scores after the reading (`scored: &[PeriodEvent]`), and
  `RashifalPeriod` carries them as `scored`, which its `baseline_score` and a
  batch's `baseline` count.
- **Changed:** `en-Latn-NP` names the signs as Nepal's English press does in
  its rashifal columns: Mesh, Brish, Mithun, Karkat, Singha, Kanya, Tula,
  Brishchik, Dhanu, Makar, Kumbha, Meen (rank 4 practice, the consumer,
  2026-11-23; C2332). They are its `name`, `prose` and `indic` forms, in an
  `sdk.entity.json` of twelve records beside its `_meta.json`; every sentence
  is still `en-Latn`'s, and every other locale keeps the shared romanisation.
  Its bundle budget rises to hold the twelve.
- **New:** `sa-Deva`'s `sdk.rashifal`: Saturn's standing, a transit that may
  pass, an ingress and a station, final. Sade Sati is the loan साढेसाती and
  the smaller spell the loan ढैया, as Nepali and Hindi write them, since no
  text names either (C89, C149, C2333). `sa-Latn` derives them
  (`DERIVED_MESSAGES` gains `sdk.rashifal`).

**Sixteen more international days, and the Nepali names Nepal's calendars print (C2346).**
**Numbers:** 16 rules join `NEPAL_PANCHANGA`, 15 on a fixed Gregorian date and 1 on a
weekday of the month; no existing rule's day moves. `ne-Deva-NP` and `sa-Deva` name 20
international days otherwise, so their `name` (not their `prose`) moves.
- **Added:** nine of the UN's international days on the dates its list gives (read
  2026-11-23), among them `INTERNATIONAL_DAY_OF_WOMEN_AND_GIRLS_IN_SCIENCE`,
  `ZERO_DISCRIMINATION_DAY`, `WORLD_MEDITATION_DAY` and `WORLD_IMMUNIZATION_WEEK` on its
  first day; six on their keepers' dates, among them `WORLD_ART_DAY` (15 April) and
  `WORLD_SCIENCE_DAY_FOR_PEACE_AND_DEVELOPMENT` (10 November) on UNESCO's, and
  `WORLD_NGO_DAY` (27 February) and `WORLD_PNEUMONIA_DAY` (12 November) on their
  organisers'; and `WORLD_PHILOSOPHY_DAY` on November's third Thursday. Each is named in
  every locale. World Photography Day and the day against illicit trafficking in cultural
  property stay out: no keeper's page dates them.
- **Changed:** an international day's Nepali `name` is the wording most of Nepal's
  calendars print, when two of the three print it, and its formal title moves to `prose`:
  `INTERNATIONAL_DAY_OF_YOGA` is विश्व योग दिवस, `WORLD_HEART_DAY` विश्व मुटु दिवस, and 18
  more. Ten keep their name, among them `WORLD_NO_TOBACCO_DAY` (the print names smoking),
  `PI_DAY` (the print's पाई डे is a loanword) and eight whose printed wording one calendar
  alone uses. `hi-Deva-IN` is unchanged.

**Thirty more days Nepal's calendars print: Newar, Tharu and vrata days, and the fourteen manvadis (C2347 to C2358).**
**Numbers:** 30 rules join `NEPAL_PANCHANGA`, 25 decided and 5 published-only; no existing
rule's day moves. Over VS 2076 to 2083 the 25 agree with 77 of the 78 days Nepal's calendars
print for them, the 5 published-only with 26 of 33.
- **Added:** `PASHUPATINATH_CHHAYA_DARSHAN`, `RADHA_JANMOTSAV`, `SAUBHAGYA_SHURPADAN`,
  `AANPKO_MUJURA_KHANE_DIN`, `GANGAUR_PUJA_ARAMBHA` and `NALA_MACHHINDRANATH_SNAN` at sunrise;
  a kshaya 14th keeps Chhaya darshan on the day it runs in, as the national panchanga prints
  31 January 2026.
- **Added:** `SARASWATI_AVAHAN` on Mula in Ashvina's bright half at sunrise (*Dharmasindhu*
  p. 68), 9 of 9 printings on the SDK's own Moon.
- **Added:** the fourteen manvadis of *Dharmasindhu* p. 32, `MANVADI_CHAITRA_SHUKLA_TRITIYA`
  to `MANVADI_PHALGUNA_AMAVASYA`, each at sunrise as the national panchanga prints them.
- **Added:** `BANEPA_CHANDESHWARI_JATRA` on Buddha jayanti's day, `NIMBARKACHARYA_JAYANTI` on
  Kartika's full moon, and the Tharu's `GURIYA_PARVA` on Shrawan 1 and `GURHI_PARVA` on Nag
  panchami, in a group of their own (`THARU`).
- **Added:** published-only, each with an open crux: `PHARPING_HARISHANKAR_JATRA`,
  `RATO_MACHHINDRANATH_SNAN`, `CHITTADHAR_HRIDAYA_JAYANTI`, `DEOPATAN_DESHODDHAR_PUJA` (by the
  share of the daylight's first four muhurtas) and `MATINA_PARU`.

## 1.0.0-rc.8

The eighth release candidate of 1.0.0. It decides Nepal's festivals by
their texts where the national panchanga had fitted them: the fortnight's
shraddhas, the named ekadashis with arunodaya by the day's sixtieths, Bhai
Tika, and the monthly darsha shraddha and ashtami vratas. A request's
locale takes a short tag, and a build chooses which locales it embeds, the
rest shipping as release bundles. It is released on GitHub only; no
package goes to a registry.
**Numbers:** measured against 1.0.0-rc.7's tree entry by entry: each entry
below says what it moves.

**NEPAL_PANCHANGA's fitted days by their texts (C2320 to C2327).**
**Numbers:** at Kathmandu under `nepali-committee`, April 2019 to April 2027, 12 rules move
26 days: `HILE_JATRA` 8, `KALKI_JAYANTI` and `MATSYANARAYANA_MELA` 3 each,
`AMUKTABHARANA_SAPTAMI`, `GAURA_SAPTAMI` and `NAVAMI_SHRADDHA` 2 each,
and `DATTATREYA_JAYANTI`, `GATHAMUGA_CHARHE`, `GHANTAKARNA_CHATURDASHI`,
`NUWAKOT_DUPCHESHWAR_MELA`, `TILAKUNDA_CHATURTHI` and `VAMANA_DWADASHI` 1 each. No other
pack's day moves. Over VS 2076 to 2083 the fortnight's shraddhas agree with every
published calendar in each year the calendars agree on.
- **Changed:** 21 rules the pack had fitted to the committee's two books now carry
  *Dharmasindhu*'s or *Nirnayasindhu*'s decision, each citing its page: the shraddhas at
  the aparahna, Kalki jayanti at sunset, Vamana dvadashi at madhyahna, Gathamuga charhe at the first pradosha the 14th touches, Matsyanarayana on
  Matsya jayanti's day, Hile jatra on Shravana's dark 9th (`03-design/festival-rules.md`
  §10.6). A rule no text decides keeps its fit and says so (published-only).
- **Changed:** five India packs that took a day from `NEPAL_PANCHANGA` keep it as a rule of
  their own, as every one of their notifications does, so the text rules above move none of
  their days (checked 2000 to 2050 at each capital): `INDIA_MAHARASHTRA`'s Ganesh Chaturthi
  and `INDIA_ODISHA`'s Nuakhai by the share of the madhyahna, `INDIA_UTTAR_PRADESH`'s and
  `INDIA_GUJARAT`'s Parashurama Jayanti by the share of the pradosha, and `INDIA_BIHAR`'s
  Samrat Ashok Ashtami at sunrise.
- **Added:** two fits, `EarlierAny` and `LaterWhollyOrAlone` (*Dharmasindhu* p. 55's
  chaturthi), each with its guards' unit tests.
- **Fixed:** the mahalaya's and Pishachamochana's citations name the pages the running
  headers give (*Dharmasindhu* pp. 59 to 63, pp. 265 to 266).

**Nepal's named ekadashis decided as the Ekadashi is, and arunodaya by the day's sixtieths (C2322, C2328).**
**Numbers:** at Kathmandu under `nepali-committee`, 2019 to 2027: `MOKSHADA_EKADASHI` moves
from 2019-12-07 to 2019-12-08 and `PAPMOCHANI_EKADASHI` from 2019-03-31 to 2019-04-01, both
pure with both tithis in excess; every calendar that prints Mokshada's keeps the new day.
`EKADASHI_VAISHNAVA` moves a day later in 4 occurrences (2019-04-16, 2022-04-27,
2024-08-30, 2026-07-11), where the 10th ends 85 to 93 minutes before sunrise;
`EKADASHI_GAUDIYA`, pierced at the same instant, moves with it where no mahadvadashi sets
its day. No other rule's day moves.
- **Added:** `FestivalRule.ekadashi` (`EkadashiDecision { vedha, table }`): a rule kept on an
  11th is decided by the 10th's vedha and which tithis stand in excess, from the facts an
  Ekadashi rule reads, and its observance's `decidedBy` is `{by: EKADASHI, pierced, excess}`
  in every binding. `check` refuses it on any other tithi.
- **Changed:** `NEPAL_PANCHANGA`'s 26 named ekadashis take `EkadashiDecision::NEPAL_SMARTA`,
  *Dharmasindhu*'s householder with the pierced 11th alone in excess kept on the later day, as
  the print keeps it in all 7 such years of VS 2076 to 2083 (published-only, C2322). Over the
  window the table gives the printed day in 191 of the 192 Smarta ekadashis the calendars
  agree on.
- **Fixed:** arunodaya is ghati 56 of the sunrise-to-sunrise day, as *Dharmasindhu*'s "a pala
  past 56 ghatis" counts, not four thirtieths of the night (C2328); Nepal's calendars mark the
  Vaishnava fast by it in all 8 years that print one.

**Bhai Tika on the day Nepal keeps it (C2329).**
**Numbers:** `YAMA_DWITIYA` in `NEPAL` and `NEPAL_PANCHANGA` moves from 2019-10-30 to
2019-10-29 and from 2020-11-17 to 2020-11-16, at Kathmandu under `nepali-committee`; no
other year or rule moves.
- **Fixed:** Nepal's packs read every daylight rite by the sunrise (C197), which put Bhai
  Tika a day late where the 2nd holds the later sunrise by minutes. It now keeps
  *Dharmasindhu* p. 79's aparahna, as Nepal's calendars print it in every year the two
  readings part (5 of 5); the other rites that part stay on the sunrise's day, as the
  calendars print them (32 of 32).
- **Changed:** `INDIA_UTTAR_PRADESH`, which took Bhaiyadooj from Nepal's pack, keeps it at
  sunrise as a rule of its own, as all eight of its notifications do; its days do not move.

**Nepal's monthly darsha shraddha and ashtami vratas by *Dharmasindhu*, Gorakhkali's pujas, and five more days its calendars print.**
**Numbers:** ten rules join `NEPAL_PANCHANGA`; no existing rule's day moves. Over VS 2076
to 2083 Nepal's calendars print them on 33 of 34, 20 of 20 and 22 of 22 of the days they
print them (the sunrise's rule would give 25, 20 and 7).
- **Added:** `DARSHA_SHRADDHA` on each new moon, the adhika month's too, on the day whose
  aparahna holds more of it, as *Dharmasindhu* p. 266 decides a parvana shraddha. Nepal's
  national panchanga keeps Monday 8 March 2027, where the earlier day holds 93% of the
  aparahna: the source names that departure.
- **Added:** `SHUKLA_ASHTAMI_VRATA` on the later bright 8th, and `KRISHNA_ASHTAMI_VRATA` on
  the dark 8th holding more of the pradosha, the fast for Kalabhairava (*Dharmasindhu* p. 10),
  named शुक्ल and कृष्ण अष्टमी व्रत in `ne-Deva-NP`, where the calendars print अष्टमी व्रत
  on both.
- **Added:** `RAMANUJACHARYA_JAYANTI` on Ardra in Vaishakha's bright half, at sunrise, where
  Nepal's calendars print it in every year VS 2076 to 2083; in 2021 that is 16 May, where the
  south's Ardra in Chittirai was 18 April (C2330).
- **Added:** Gorakhkali's puja on every 8th, as the national panchanga prints it (VS 2083
  pp. 3–10): `SHUKLA_GORAKHKALI_PUJA` on the bright 8th's later day, and
  `KRISHNA_GORAKHKALI_PUJA` on the dark 8th's later day only when the 8th reaches its
  madhyahna, by the new fit `LaterAny`; Nepal's calendars agree 59 of 60 and 61 of 61.
- **Added:** four days Nepal's calendars print on a festival's day: `TULASI_ROPANA` on
  Harishayani Ekadashi, `TULASI_PIYE` the day after, `TULASI_DAL_RAKHNE` on Nirjala Ekadashi
  and `VYASA_JAYANTI` on Guru Purnima, each in every year (or 8 of 9) that prints it.
- **Added:** `UTTARAYANA_ARAMBHA` and `DAKSHINAYANA_ARAMBHA`, names of the Makara and
  Karkata sankrantis' days (Surya Siddhanta 14.9), where Nepal's calendars print उत्तरायण
  आरम्भ in all 17 years and दक्षिणायन आरम्भ in 16 of 17 over VS 2076 to 2083.
- **Added:** `AVIDHAVA_NAVAMI` names `NAVAMI_SHRADDHA`'s day in Nepal, मातृ नवमी in
  `ne-Deva-NP`, as the national panchanga prints नवमीश्राद्ध, मातृनवमीश्राद्ध on one row
  (VS 2082 p. 12, VS 2083 p. 14).

**A request's locale takes a short tag.**
**Numbers:** none move; a request that was refused now answers.
- **Fixed:** day sentences, sankalpa words and band words resolve a request's `locale` by
  the lookup the builder uses, so `ne` answers in `ne-Deva-NP` and `en-NP` in
  `en-Latn-NP`, where they were refused as not loaded. An unknown tag is refused in the
  builder's words, on the same field.

**A build chooses its locales, and a release ships each as a bundle (SR-150).**
**Numbers:** none. A default or `full` build embeds the same five locales and answers as
before; only a build that names fewer is smaller, by 51 to 57 KB gzipped for each locale it
leaves out.
- **Added:** a `locale-` feature for each locale `teistro` embeds beside `en-Latn`
  (`locale-en-latn-np`, `locale-hi-deva-in`, `locale-ne-deva-np`, `locale-sa-deva`,
  `locale-sa-latn`), forwarded by `teistro-ffi` and the wasm crate; `locales` names them all,
  and `full` names `locales`. `en-Latn`, every locale's fallback, is always embedded. The
  build stops on a locale under `i18n/` that has no feature, so none can be embedded
  unswitchably.
- **Added:** every locale's bundle as a release asset, `teistro-intl-<version>-<tag>.tbundle`,
  with its digest in `checksums.txt` and `manifest.json`: a build that leaves a locale out
  answers in it once `load_pack` (`intl.loadPack`, `ts_intl_load_pack`) has the bundle.
- **Changed:** a locale that is not loaded is refused with one sentence wherever a request
  names it, and for one of the SDK's own that the build leaves out the hint names its feature
  and its bundle.
- **Added:** the release notes state each wasm module's gzipped size and its change since the
  previous release.

## 1.0.0-rc.7

The seventh release candidate of 1.0.0. 1.0.0-rc.6 was tagged, but its
release run failed in the verify matrix (the bindings', wasm's and the
coverage floors' jobs, which no pull request ran), so nothing was published
under it: its work ships here, with the fixes that run needed. rc.7 adds the
sighted Hijri calendar and Nepal's two Eids, a rashifal transit that says how
long it holds, the record `intl.render`, and Nepal's names for the
sankrantis. It is released on GitHub only; no package goes to a registry.
**Numbers:** measured against 1.0.0-rc.6's tree entry by entry: each entry
below says what it moves. Every settings hash moves, the settings gaining
`calendars.hijri_criterion` and `calendars.hijri_zone`.

**The sighted Hijri calendar.**
**Numbers:** `NEPAL_PANCHANGA` gains its two Eids, about two days a year; no
other pack's day moves, since only a rule that names the new calendar reads it.
Every settings hash moves, the settings gaining `calendars.hijri_criterion` and
`calendars.hijri_zone`; no profile version moves, since no profile but the root
sets them. The catalogue's `calendar` kind gains a member (16 to 17).
- **New:** `calendar.HIJRI_SIGHTED`: a month begins on the day after the evening
  its new crescent is seen at the request's place, judged at the sunset plus
  four ninths of the lag; a month whose 29th sees none completes thirty days
  (`03-design/hijri-sighted.md`). A dated rule's `civilDate` and `civilWeekday`
  name it as they name `HIJRI_TABULAR`, and the answer's provenance names the
  test.
- **New:** the settings `calendars.hijri_criterion` (`ODEH_2006`, the default,
  or `YALLOP_1997`) and `calendars.hijri_zone` (`A` by default to `D`; Odeh's
  `D` is refused). At Kathmandu the default gives all twelve of Nepal's Eids of
  AH 1440 to 1447, and 339 of the 386 moon-sighted days India's lists print
  (`03-design/hijri-sighted-measured.md`).
- **New:** `teistro_astro::crescent` (Odeh's V, Yallop's q and their zones),
  `teistro_calendar::hijri_sighted::SightedMonths`,
  `teistro_panchanga::hijri_sighted::sighted_months` and
  `Almanac::sighted_hijri`.
- **New:** `NEPAL_PANCHANGA` keeps Eid al-Fitr (1 Shawwal) and Eid al-Adha
  (10 Dhu al-Hijja) on the sighted calendar, the gazette's clauses 2.1 त and
  थ, which print no day; every printed Eid from AH 1445 falls on its day at
  Kathmandu. Before, the pack gave neither.

**A rashifal's transit says how long it holds (C2313).**
**Numbers:** no verdict, house or event moves. Each period now places the
nine grahas twice more, at its two ends. A week's, a month's or a year's
plan says the Moon's transit, and over a year the Sun's, Mercury's and
Venus's, as the reading's alone, where it said them as the period's.
- **Added:** `RashiReading.holds` (`holds` in every binding), the Sun to Ketu:
  whether the graha keeps its sign through the whole period.
  `teistro_rashifal::rashifal_holding` reads a period whose grahas move;
  `rashifal` is an instant's reading, every transit holding.
- **Added:** `sdk.rashifal.passing` in English, Nepali and Hindi: a transit
  at the reading whose graha may leave its sign within the period. Its
  vedha is said, and where it bears fruit is not.
- **Added:** the record `intl.render` (`IntlArea::say`, `RenderRequest`, `Said`):
  a plan's items said in the context's locale. An agent over the MCP server can
  now read a rashifal's or an interpretation's plans as text, where it got only
  keys and slots.

**Nepal's names for the sankrantis, Janai Purnima and the eating days (C2312, C2314, C2315).**
**Numbers:** no day moves. Names move as each bullet says; 19 festival names in all
five locales.
- **Changed:** a sankranti's names in Nepal (C2312). `MAKARA_SANKRANTI` leads with
  माघे सङ्क्रान्ति (`MAGHE_SANKRANTI`) and `KARKATA_SANKRANTI` with साउने सङ्क्रान्ति
  (`SAUNE_SANKRANTI`), each keeping its sign's name as an alias; the other ten list the
  month they open (`BAISAKH_SANKRANTI` … `CHAITRA_SANKRANTI`). The Nepali and English
  locales name `MAKARA_SANKRANTI` and `KARKATA_SANKRANTI` by the sign again
  (मकर, कर्कट), so a reader showing the key's own name, not Nepal's lead, now sees the
  sign. 13 festival names in all five locales; a test holds every listed name to them.
- **Added:** Nepal's names for two shared festivals (C2314). `UPAKARMA_MADHYANDINA` leads
  with जनै पूर्णिमा (`JANAI_PURNIMA`) and lists ऋषितर्पणी (`RISHI_TARPANI`);
  `BASANTA_PANCHAMI` lists सरस्वती पूजा (`SARASWATI_PUJA`) and श्रीपञ्चमी
  (`SHREE_PANCHAMI`). 4 festival names in all five locales.
- **Added:** the two eating days as Nepal's other names for the days they fall on (C2315):
  `MAKARA_SANKRANTI` lists घ्यू-चाकु खाने दिन (`GHYU_CHAKU_KHANE_DIN`) and
  `NATIONAL_PADDY_DAY` lists दही-चिउरा खाने दिन (`DAHI_CHIURA_KHANE_DIN`). 2 festival names
  in all five locales.
**What 1.0.0-rc.6's release run found.**
**Numbers:** none move.
- **Fixed:** Dart reads a land place's nautical field back as absent, and the
  binding pins follow the catalogue (Tihar's days, the enum counts).
- **Fixed:** a binding's tool is compared to its minor version, not its patch.
- **Fixed:** `url` 2.5.9, past the stack overflow on nested blob URLs.
- **Changed:** the release notes say the verify matrix runs on the release
  branch before the tag; `regen.yml` regenerates a branch's generated files on
  GitHub's runners (`06-cicd/01-pipelines.md`).

## 1.0.0-rc.6

The sixth release candidate of 1.0.0, and the first since 1.0.0-rc.4: no
1.0.0-rc.5 was tagged, so its work ships here. It carries the panchanga's
reach without the muhurta family, every date of the coverage answered,
festival groups, traditions and years, the Moon's own horizon, Ketaki's
zodiac, custom ayanamshas, the Hindi festival names, the settings'
sources, and three more Indian state sets. Its tag stands, but its release
run failed and nothing was published under it; its work ships in
1.0.0-rc.7.
**Numbers:** measured against 1.0.0-rc.4 entry by entry: each entry below
says what it moves. Across them, every settings hash moves, since the
settings gain knobs (among them `day.moonrise`, `festivals.observer`,
`jaimini.seven_karaka_order` and `vargas.schemes`). Under `nepali-drik` and
`nepali-committee` every moonrise moves earlier and every moonset later, by
a median of 76 to 79 s and at most 94 s at Kathmandu over 1900 to 2100. The
first and last dates answered are 1800-01-01 and 2399-12-31 over the
built-in ephemeris, where the coverage's edges were refused.

**The vedha, the blackouts and the limbs' longitudes without the muhurta family (SR-132, SR-137, SR-138).**
**Numbers:** no computed value moves under any shipped profile or in a build with the
muhurta family: the season and the vedha moved into `teistro-panchanga` unchanged, and
every muhurta test, its pinned windows among them, passes as it stood. A build without
the family now answers each seen eclipse's `vedha` (the sutak, under
`panchanga.eclipse_vedha`) where it answered `null`, so that build's eclipse answers and
their hashes move. A context whose `panchanga.centre` is `TOPOCENTRIC`, which no shipped
profile sets, now answers its days where every day was refused. At every limb end the
search found over November 2026 and March 1900, under `nepali-drik` and
`nepali-committee`, the new angles sit on the limb's grid within 4.0e-9° (the consumer's
own road stood up to about 20″ off).
- **Added:** `almanac.limbAngles` (`ts_almanac_limb_angles`, `AlmanacArea::limb_angles`):
  the Sun's and the Moon's sidereal longitudes at one to 4096 instants as the panchanga
  reads them, with the elongation and the yoga's sum, read through the limb search's own
  quantities and sky, so every knob is honoured (`03-design/panchanga-reach.md` §3).
- **Added:** `almanac.blackouts` (`ts_almanac_blackouts`, `AlmanacArea::blackouts`): the
  blackouts the Sun and the Moon make over a range of civil days (Chaturmas, an adhika
  month, a samsarpa, a kshaya month, Kharmas, Pitru paksha, the sankranti ghatis,
  Holashtaka), by the muhurta search's own rule and sky, in every build; asta, the
  eclipse's star and the vedha are refused by name (§2).
- **Changed:** `almanac.eclipses` answers each seen eclipse's vedha in every build (§1).
  `teistro-muhurta::season` re-exports what moved, so its paths are unchanged.
- **Fixed:** the Moon's signs under a topocentric panchanga centre are read geocentric,
  as the season reads them (§4).
- Every binding (Python, Node, Dart, Java, wasm) and the MCP server carry both calls,
  each with a test and a parity line.

**Every date of the coverage answered, and the range as data (SR-136).**
**Numbers:** the first date answered is now 1800-01-01 and the last 2399-12-31, at
Kathmandu and New York under the Nepal official and drik profiles over the built-in
ephemeris. Before, the almanac of 1 January 1800 at Kathmandu, any lunar year
of 1800 to 1803, and festivals from 1800 to early 1801 and from November 2399 were
refused `OUT_OF_RANGE` or `NOT_CONVERGED`. Nothing inside the coverage moves:
a search cut at an edge keeps its anchored scan grid, so every answer away from the
edges is the same to the bit. The built-in ephemeris's declared span opens and closes
at midnight (2378496.5 to 2597641.5 TT) rather than noon, and Pluto is read a day
past the start of his fit (1.573″, 0.392″ and 0.00205″ off in the compact, standard
and full tiers, each inside its tier's bound).
- **Added:** `Context::coverage()` (`ts_context_coverage`, `coverage()` on every
  binding's context, the MCP tool `coverage.describe`): the first and last instants
  and Gregorian dates the configured ephemeris answers under the profile, the Bikram
  Sambat table's years and those the government published, and each holiday set's
  years (`03-design/coverage-edges.md`, C2250).
- **Added:** `clipped` (`START`, `END`, `BOTH`) on a span, a lunar month, a lunar
  year, a day sky and a local day the coverage cuts, left out of the wire when absent.
  A month or year that began before the coverage, or outlasts it, is answered and cut
  at the edge rather than refused `OUT_OF_RANGE` (C2242 to C2249).
- **Changed:** a festival range near an edge reads only the days the almanac answers
  at the place. A sunrise before the coverage's first instant (east of about 97° E on
  1 January 1800) is the one day still refused (C2244).

**Years, months and weeks in every language, English as Nepal writes it, and the
SDK's sources embedded (SR-131, SR-134, SR-135, SR-139, SR-140).**
**Numbers:** no computed value moves. Every locale's `sdk.calendar` gains five
messages and `sa-Latn`'s derived `sdk.entity` gains the Kirat Yele Sambat it had not
been regenerated with, so every pack and bundle hash moves with its bytes; a new
locale, `en-Latn-NP`, ships.
- **Added:** `sdk.calendar.duration.year`, `.month` and `.week` in every locale, with
  plural forms (CLDR 48's unit patterns in English, Hindi and Nepali; Sanskrit's three
  numbers: `१ वर्षम्`, `२ वर्षे`, `५ वर्षाणि`), and `duration.yearsMonthsDays` over
  `$years`, `$months`, `$days` ("25 years, 3 months, 2 days") and `duration.weeksDays`
  over `$days` ("2 weeks, 3 days"); the typed accessors in every binding take them
  (C2262–C2264).
- **Added:** `:duration` counts years, months and weeks, and with no operand names a
  span given as counts, an option per unit (`{:duration year=$years month=$months
  day=$days}`), dropping a part that is zero. A week is seven days; a year and a month
  have no fixed length, so `into=` and `round=` refuse them with a warning (C2263).
  `teistro_intl::render::DURATION_UNITS` now holds seven units, longest first, and
  `is_calendar_unit` says which two have no fixed length.
- **Added:** `en-Latn-NP`, English as Nepal writes it: English's words (it falls back to
  `en-Latn`), Latin digits and the lakh-and-crore grouping (`2,71,700`); amounts in
  words count in lakhs in it. `en-NP` chooses it: a tag with no script is now looked up
  with its language's likely script first, so `en` still chooses `en-Latn` beside it
  (C2266, C2267).
- **Added:** `teistro_intl::source::Tree::sdk()` reads the SDK's sources as
  `teistro-intl` embedded them when it was compiled, through a listing `cargo xtask
  gen intl` writes and `check-intl` holds, and `teistro`'s build script reads them
  there. A build reused across checkouts that share a target directory kept the path of
  one since deleted, and the build failed ("the i18n/ sources load"). A binary that does
  not call it carries none of the text (C2268, C2269). `sdk_root()` stays, the
  directory a tool that edits the sources reads.
- **Checked:** the Sanskrit eclipse kinds `PARTIAL` and `TOTAL` and the Hindi and Sanskrit
  blackouts `CHATURMAS` and `ADHIKA_MASA`, which a tag without SR-128 reads in English,
  are named by SR-128's terms below; the names are confirmed against Monier-Williams,
  McGregor and Platts, and `LATIN_FALLBACK` lists neither kind (C2260, C2261).
- **Changed:** `pack-budgets.json` budgets `en-Latn-NP` and sets `hi-Deva-IN` about a
  tenth over its measured bundle; `locale-coverage-floor.json` holds `en-Latn-NP` at 0.

**The place catalogue in the geo port, teigeodata 1.1.0 over its store, and the sea's zone (SR-141, SR-142, SR-129, SR-143, SR-144).**
**Numbers:** no chart, day or stored resolution moves: a resolution on land
reads as before, and `nautical` is written only when true. A teigeodata
resolution now stamps `version: "1.1.0"` and the packs as
`np.places.2026.11.0 + world.baseline.2026.11.0`; a point at sea with the
world baseline installed answers `Etc/GMT±n` (`Etc/GMT+2` mid-Atlantic,
`Etc/GMT-6` in the Bay of Bengal) where it answered no zone. Over
`data-2026.11.15`'s main packs, `काठमाडौं`, `Kathmandu` and `Kathamandu` find
the same three places in the same order (the settlement, the district and the
metropolitan city, scores 143, 136, 134 for the first two spellings and 108,
101, 99 for the misspelling); `Kathmandu, Bagmati` adds 1,000 to each.
27.7172, 85.324 reverses to Kholagaal 109 m away, inside, under Nepal,
Bagmati, Kathmandu district and Kathmandu metropolitan city (the release
holds no ward outlines). What the adapter adds, as built (stripped) and
gzipped: lookup-only 115,952 / 63,842 bytes natively and 157,001 / 45,893 on
wasm32; with search 347,616 / 181,663 and 393,386 / 154,992.
- **New:** `GeoProvider::search`, `reverse`, `names` and `list`, each
  defaulted to answer nothing, with the records `geo.search`, `geo.reverse`,
  `geo.names` and `geo.list` (`ts_geo_search`, `ts_geo_reverse`,
  `ts_geo_names`, `ts_geo_list`), `sdk.geo().search(..)` and the rest, the
  same four on every binding's `geo` area and as MCP tools. A search finds a
  place in any script the data holds, ranked as the provider ranks it, with a
  `focus` and `"Name, Parent"`; a reverse answers the nearest named places and
  the units holding the point; a place's names come with language, script,
  type and origin, chosen per language with a fallback to its script; a
  listing answers a unit's places by level and kind, ranked by population,
  each `COUNTED` or `MODELLED` (`03-design/geo-port.md` §12).
- **New:** a level the data holds no outline for is fewer answers, never a
  refusal, in resolve, reverse, listings and parents, so teigeodata's TG-26
  app pack (Nepal to the ward, nothing abroad) answers abroad from the
  world's levels 0 and 1 or not at all (C2209).
- **New:** `GeoProvider::at_sea`, `false` by default, and
  `ResolvedPlace::nautical`: at sea `resolve` answers the nautical zone
  `nautical_zone` reckons from the longitude, marked so. The teigeodata
  adapter says so only with the world baseline installed; its zone rules
  answer `Etc/GMT-12` to `Etc/GMT+12` as fixed offsets (C2216, C2217).
- **New:** over teigeodata's app pack (`world-np-app-lite.tgd`,
  `data-2026.11.17`), which outlines Nepal alone, a point abroad takes the
  zone of the town it lies within (London: `Europe/London`), and is never
  called sea where the data outlines no land near it (C2216, C2218). The
  pack carries no DEM and no populations (C2219); verify runs the adapter's
  tests over it alone.
- **New:** `GeoTable` takes an optional `places` list, which the four
  methods answer from; the SDK's test table carries five.
- **Changed:** `GeoProvider::source` answers `GeoSource` owned (C2200).
- **Changed:** the teigeodata adapter moves to teigeodata v1.1.0 and the data
  release `data-2026.11.15` (pack format 1.0, which v0.3 refuses).
  `TeigeodataGeo::from_shared` takes the `Shared` engine teigeodata's store
  fills, so packs added or replaced later answer without a new context; an
  empty store answers nothing, `dataVersion: "none"`. Features `mmap`,
  `search`, `terrain` and `zone-rules`; lookup-only (`terrain,zone-rules`)
  and lookup with search build for `wasm32-unknown-unknown`, checked by
  verify's `geo-adapter` job.

**A festival asked alone carries the rules its day is read from (tithipatra-core#168).**
**Numbers:** none move. `FestivalRequest::narrowed_to` and `narrowed_to_group` carry every
rule a festival's day is read from: the karmakala rule it counts from, the rite its parana
follows, and the rule it is barred with, each in turn. They answer the festival alone. Before
this, the Gaura parva's days (Biruda panchami, Gaura and Amuktabharana saptami) failed in
VS 2083 and 2084 for want of the Durva ashtami's rule. Carried, that rule answered its own day
on their pages. A request's `only` takes `keys`, which keeps rules by key; the narrowing sets
it. An anniversary now stands under a filter that asks nothing of the meta.

**Nepal's festival names and every day of its multi-day festivals (SR-145, phase 1).**
**Numbers:** no day of an existing rule moves. `NEPAL_PANCHANGA` gains 12 rules, each
held to the committee's VS 2082 and 2083 print where it prints them (17 new rows in
`festival-measured.md` §6, every one agreeing under the committee's sky): `GAI_PUJA`
(*Dharmasindhu* p. 78's 18 ghatis past sunrise; 22 October 2025, 9 November 2026),
`GORU_PUJA`, `PRAUSHTHAPADI_SHRADDHA` (aparahna), `KALARATRI`, `AKASHDEEPADAN_ARAMBHA`,
`YAMADEEPADAN`, `SUKHRATRI`, `KIJA_PUJA`, `SORHA_SHRADDHA_SAMAPTI`, and Chhath's
`CHHATH_NAHAY_KHAY`, `CHHATH_KHARNA` and `CHHATH_SECOND_DAY` counted from `CHHATH`
(13 to 16 November 2026), which the print does not carry. Kartik 22's order moves:
Lakshmi Puja before Kukur Tihar, the maintainer's over the print's (C2303); Kartik 23,
2083 is no longer a gap of Tihar, and Gai puja, a day of the notice's Tihar holiday, is
`NATIONAL` and leads it. The request hash of `NEPAL_PANCHANGA` and `NEPAL` moves, their
rules gaining `meta.names`.
- **New:** `FestivalMeta.names` (`FestivalNames { region, lead, aliases, rank, source }`):
  what a region calls a festival, each name a key the five locales write; Nepal's lead
  with भाइटीका (`BHAI_TIKA`) for `YAMA_DWITIYA`, घटस्थापना for `NAVARATRA_ARAMBHA`, and
  nine rules carry other names. `rank` replaces `printed_order`, which is removed;
  `FestivalMeta::rank` orders a day. A `meta` patch replaces the names, and a request
  refuses a name that is no key at `…meta.names[n]`.
- **New:** groups `SORHA_SHRADDHA`, `CHHATH` and `TEEJ` in `NEPAL_PANCHANGA`; `DASHAIN`
  gains Bilva nimantran and Kalaratri, `TIHAR` Narak chaturdashi, Sukhratri, Gai, Goru,
  Hali Tihar and Kija puja. Dashain's 2nd to 4th and 11th to 14th stay unnamed: no Nepal
  source names them (C2305).
- **New:** `Observance.beginsAfterSunrise`, a day whose tithi begins after its sunrise
  (the consumer's `*`, C2308 open), carried by Node, Python, Dart and Java.
- 21 festival names in all five locales. Design in `03-design/nepal-festival-names.md`,
  cruxes C2300 to C2311; C1661, C2110 and C2111 superseded.
**A rule's days, year by year (SR-126).**
**Numbers:** none move: a new call. `almanac.occurrences` answers every day a festival
rule or a kind of day (`EKADASHI`, `PURNIMA`, `AMAVASYA`, `SANKRANTI`) falls on in each
year of a span, 1 to 50 years counted in the request's calendar, in one call. Each year
carries its first and last days, a list of days with the keys on each, and the
reckoning's entries for the keys in it. A year lists what its dates hold, so none, one
or several, never a pick: Pausha's bright Ekadashi falls on 10 January and 30 December
2025 at Kathmandu and on no day of 2026, and Padmini Ekadashi falls only in the adhika
years VS 2080 and 2083 (C2120, C2121). A withdrawn day is left out of the year's days
and kept in its festivals (C2122). The span's days are founded once and the target
reckoned once, and each year equals a festival call over that year alone (C2126); a
festival range now reckons through the same cut (`reckoned_over`), its answers
unchanged. One call costs about what eight yearly calls do: founding the days is nearly all of
the cost, and the founding is shared, not avoided (`rule-years.md` §5). `years` past 50 is `OUT_OF_RANGE` on `occurrences.years` (C2125). Rust
(`AlmanacArea::occurrences`), C (`ts_almanac_occurrences`), Node, Python, Dart, Java,
wasm and the MCP tool `almanac.occurrences` carry it, each with a test, and the parity
runners list it. Design in `03-design/rule-years.md`, cruxes C2120 to C2126.
**Festival traditions as a setting (SR-116).**
**Numbers:** no computed number or day moves under any shipped profile: every profile
keeps `festivals.observer` at `EVERY`, the answer before this setting (C2147). Every
settings hash moves, the document gaining the group `festivals`; the request and input
hash moves for the packs whose rules gained `meta.variant` (`DHARMASINDHU`, `NEPAL`,
`NEPAL_PANCHANGA`, `GAUDIYA`) and for `almanac.next`'s `EKADASHI` kind.
- **New:** the settings knob `festivals.observer` (`Observer`): `EVERY` (default),
  `SMARTA`, `SMARTA_RENUNCIANT`, `VAISHNAVA` or `GAUDIYA`. Of each festival a request
  reads two or more ways it keeps the observer's reading, the renunciant falling back
  on the householder's and the Gaudiya on the Vaishnava's; a festival read one way
  stands (`festival-traditions.md`, C2140–C2147). Under `SMARTA` *Dharmasindhu*'s S8 row
  at Delhi gives the Ekadashi of 25 September 2023, under `VAISHNAVA` the 26th; under
  `NEPAL` beside `GAUDIYA` it chooses Janmashtami, Rama Navami and Nrisimha Chaturdashi
  too. `almanac.next`'s `EKADASHI` answers the observer's fast.
- **New:** `FestivalMeta.variant` (`Variant { festival, observer }`) says which
  festival a rule is a reading of and whose; the texts' rules carry it (ten keys, four
  festivals), a government's list none, and a consumer's rule may; `EVERY` is refused at
  `variant.observer`. `FestivalRequest::left_by` names the rules an observer leaves out.
- The knob reaches C, Node, Python, Dart, Java, wasm and the MCP as any settings patch
  does, each with a test, and every parity runner (`festivals-observer`).
**Ketaki: Ketkar's Chitra-paksha zodiac and the `ketaki` and `tilak-revati` profiles (K1).**
**Numbers:** the new catalogue member `KETAKI` is its `CUSTOM` restatement (epoch JD
2407086.5 TT, 22.1425°, 0.013952138° a Julian year) to the bit at 200 instants over
1800–2400 under every precession model and basis, and in a chart's every graha and a
sankranti through the façade. Against the texts: Shaka 1815 +0.43″ from the *Ketakī
Grahagaṇitam*'s 22°21′6″; Shaka 1800 −0.04″ from *Jyotirgaṇitam*'s 22°8′33.04″, 10 April 1884
−1.84″ from its 22°13′36″ and 1 January 1892 −0.67″ from its 22°20′2.9″; Shaka 1876 gives
23°12′10.37″ inside the 1955 survey's 23°12′06″–23°12′10″ (±1″). Over 1878–2100 Ketaki
stands 53.1″ to 65.9″ below mean `LAHIRI` and 1.45″ to 5.0″ below Spica's mean geometric
longitude less 180° (the SDK's star table), so its Mesha sankranti of April 2026 falls
24.7 minutes before Lahiri's, and the Tilak panchang's (ζ Piscium at 0°) about four days
before Ketaki's. Under `tilak-revati` at Pune the adhika month of Shaka 1848 is Jyeshtha and Ganesh Chaturthi of 2015 falls on 18 August, as the Tilak panchang printed (17 September under `ketaki`). No existing settings hash moves; the two new profiles hash
`7509867f…5b77da8a` (`ketaki`) and `1c20cc24…fa204a5a` (`tilak-revati`), as `festivals.observer` (SR-116) leaves them.
- **New:** `Ayanamsha::Ketaki` (`KETAKI`, id 47, `VEDIC_STANDARD`), computed by the SDK under any
  engine: `teistro_astro::ayanamsha::Definition::Linear`, `Linear` and `KETAKI`, evaluated
  by the very expression `CUSTOM` takes (C2180, C2194). Named in every strict locale
  (केतकी, *Ketakī*, after the text's title). It reaches every binding and the MCP through
  the generated catalogue.
- **New:** the `ketaki` profile: `KETAKI` over the root, the year named by the southern
  (Chandramana) cycle, every other convention the root's (amanta months, Bhaskara's adhika
  rule, a sunrise day, the mean node, the mean value on the true basis; C2181, C2186), cited
  to the two texts; and `tilak-revati`, the same with ζ Piscium held at 0° (C2183, C2184).
  `SHIPPED_PROFILES` grows to 11.
- **Changed:** the ayanamsha catalogue's `swiss_mode` attribute is optional (version 2):
  `KETAKI` has none, so the Swiss Ephemeris adapter and `SeFiles::ayanamshas` no longer
  offer it, and a sidereal frame in it is completed by the SDK. A stored `ayanamsaId`
  number still names the member with that mode; `ketaki` is not one of the application's
  keys.

**Custom ayanamshas beyond a linear rate (SR-112).**
**Numbers:** Lahiri's value at its epoch carried by IAU 2006 precession reproduces `LAHIRI`
within 0.0012″ every 10 days from 1800 to 2200 (the bound is 0.01″), and to the bit when
carried by the root's Vondrák 2011; through the façade the chart's zodiac stands 0.000045″
and April 2026's Mesha sankranti 0.0006 s from `LAHIRI`'s. Spica held at 180° is
`TRUE_CHITRA` to the bit in the chart and the sankranti, and the 11 longitude-anchored
members restate to the bit (1e-9″ for the two-term ones). The IAE's own 23°15′00.658″,
stated true and carried by IAU 2006, stands −0.138″ from `LAHIRI`: the catalogue's IAU 1976
fitted correction (0.130″) and the two nutation series at the epoch (0.008″). No settings
hash moves: no default changed. A custom zodiac's sankrantis and solar months move: they
had been Lahiri's (913.6 s on April 2026's Mesha sankranti for a held Spica).
- **New:** `frame.ayanamsha` (and a lagna table's `SPHERE` zodiac) takes
  `{"kind": "PRECESSED", "epoch_jd_tt", "value_deg", "basis", "precession"}`: a value at an
  epoch carried by the named model (`VONDRAK_2011`, `IAU_2006`, `IAU_1976`, `NEWCOMB`) by
  the construction of the catalogue's epoch members and of the Swiss Ephemeris's
  `SE_SIDM_USER`, stated `MEAN` or `TRUE` (with the epoch's IAU 2000B nutation) and
  subtracted on `frame.ayanamsha_basis` (C2160, C2161).
- **New:** `{"kind": "ANCHORED", "star", "longitude_deg"}`: a star of the table held at a
  sidereal longitude, read by its apparent longitude of date (a galactic pole by its
  geometric one), as True Chitra holds Spica; it needs no basis, the nutation moving the
  star and the equinox alike (C2162).
- **New:** `AyanamshaChoice::is_finite` and `describe`; `teistro_astro::ayanamsha::reading_of`;
  `DrikSun::with_ayanamsha_choice` and `ayanamsha_choice`. Both forms cross every surface
  in the settings document (Rust, C, Node, Python, Dart, Java, wasm, MCP), and a chart
  under one reports a custom zodiac (`ayanamsha_kind` 2, `ayanamshaCustom`).
- **Fixed:** the solar model put Lahiri in place of any custom ayanamsha, so the sankrantis,
  solar months and the adhika test kept Lahiri's zodiac while the chart took the custom one
  (C2164). It now asks the tropical Sun and subtracts the custom value.
- **Changed:** `custom-ayanamsha-finite` checks every custom form, in the frame and in a
  lagna table's zodiac (`panchanga.lagna_table`).
- Design: `docs/03-design/astro-custom-ayanamsha.md`; Ketaki (C2165) and carrying a custom
  form through the port to Teimeris's `TM_AYANAMSHA_USER` (C2166) stay open.

**Festival groups (SR-125).**
**Numbers:** no day moves. The festival answers of `NEPAL_PANCHANGA`, `INDIA_BIHAR`,
`INDIA_UTTAR_PRADESH`, `INDIA_WEST_BENGAL`, `INDIA_ASSAM` and `INDIA_ODISHA` gain
`groups`, so their value hashes move, and so do the input hashes of requests naming
those packs, which now carry the packs' groups. Every other pack's answer and hash is
unchanged. A festival kept over several days is now data in the pack: a group's key,
its member rules in order, its main day and its source (`03-design/festival-groups.md`,
cruxes C2100 to C2111). The answer's `groups` gives each span that reaches the range,
with its first and last days, each member's day, and every day between, a day no member
falls on marked `gap`. A range that cuts a span still answers it whole: 9 November 2026
alone answers Tihar from the 7th to the 11th, the 9th a gap. Nepal carries Dashain (to
Kojagrat Purnima) and Tihar; Bihar the Durga Puja, Navaratri and Chhath (Kharna to the
morning arghya); West Bengal, Assam and Odisha the Durga Puja; Uttar Pradesh Deepawali.
A request's own group replaces a pack's of its key. `almanac.next` takes a `group` and
answers its next span, one under way counting. A rule's next day now keeps the rite its
parana follows and the rule that bars it, which the narrowed request used to drop and
refuse. Rust, C (the JSON of `ts_almanac_next` and the festival answer), Node, wasm,
Python, Dart (`group:`), Java (`nextGroup`) and MCP read it; the parity runners print a
grouped case.
**The Moon rises by her own horizon; every disc and refraction pair named (SR-102, SR-113).**
**Numbers:** every moonrise under `nepali-drik` and `nepali-committee` moves earlier, and
every moonset later, by the time the Moon's semidiameter takes to cross the horizon: a
median of 76 to 79 s and at most 94 s at Kathmandu over 1900 to 2100. The Moon rose by
`day.sunrise`, the disc's centre in Nepal's profiles, and
now rises by `day.moonrise`, the upper limb with refraction every almanac prints (USNO,
the Explanatory Supplement §9.33; C2000). Under the root's profiles, `tamil-vakya` and
`conformance-baseline` no moonrise moves (their sunrise already read the upper limb), nor
under `surya-siddhanta` (the centre on the geometric horizon, as before); a caller who set
`day.sunrise` to another convention sees the Moon keep the upper limb, and sets
`day.moonrise` to the same value to keep the old answer. No sunrise moves.
Every settings hash moves, because `day.moonrise` is a new knob of the canonical document;
profile versions `nepali-drik` 8, `nepali-committee` 8, `surya-siddhanta` 4, `tamil-vakya` 3,
`conformance-baseline` 15.
- `day.moonrise` takes every form `day.sunrise` does and is reckoned by the same horizon
  model, `day.horizon`, whose dip and horizon altitude lower both bodies' horizons alike;
  the day sky and the visible (terrain) day read the Moon's by it too. `Sunrise` names all six pairs of disc point and refraction
  (`UPPER_LIMB_NO_REFRACTION` and `LOWER_LIMB_NO_REFRACTION` are new, `TsSunrise` 4 and 5).
  The Moon's every January 2026 rise and set at Kathmandu falls in timeanddate's printed
  minute, and every one of five years' falls within 0.044 s of JPL's DE440
  (`05-testing/limb-oracle.md` §4).
- The dip and the horizon's altitude have one place, `day.horizon` (C2001;
  `03-design/moonrise-convention.md` §4): no convention carries an observer's height of its
  own. A horizon profile as a setting is left open.
- The day's sunrise, its moonrise and the eclipse horizon are held to the same rules, each
  refused at its own knob (`sunrise-altitude`, `sunrise-air`, `sunrise-air-refracts`).
- `surya-siddhanta` warns (`siddhanta-text-moonrise-convention`) when the text's sunrise is
  read with any moonrise but the text's.

**A classical sky's Moon stands at her true distance (SR-127).**
**Numbers:** under a classical sky (the Surya Siddhanta's, which `nepal_official` and
`nepali-committee` open) the Moon's lit fraction, the Sun's and Moon's apparent
distance, and anything reckoned from them move; a modern sky moves nothing. Over
November 2026 at Kathmandu the lit fraction read 75% on the 4th, 65% on the 8th and
83% on the 16th where the Moon was 27%, 2% and 36% lit; it now parts from the modern
sky's by at most 2.6%, which is the text's own Moon (no evection or variation).
The Moon's parallax comes back with her distance: over the same month the classical
first moonrise moves 4.6 minutes later and moonset 4.7 minutes earlier at the median,
to within 6.9 and 4.1 minutes of the modern sky's (from 11.5 and 0.6); the pinned
day digest, built with `nepal_official`, moves with them.
- **Fixed:** a provider that gives distances in mean distances
  (`DistanceUnit::MeanDistances`) had them read as astronomical units, putting the Moon
  as far off as the Sun. `completion::distance_in_au` converts by each body's mean
  distance (`rise_set::mean_distance_au`: Simon et al. 1994; the Moon's 384,400 km),
  for every reader of an apparent place: the day sky, the sky view and the rise and
  set disc. Light time and the phenomena already refused such a provider, and a
  sidereal classical frame never reaches the topocentric step.

**Every festival named in Hindi, and a gate on Latin names in Devanagari (SR-128).**
**Numbers:** no computed value moves. Names move in Hindi, Sanskrit and `sa-Latn` (below), and
so do the locale coverage counts. `hi-Deva-IN` names all 638
festival keys, from 400, so the 238 it lacked (171 of the 336 days `NEPAL_PANCHANGA`
keeps over VS 2083) read in Devanagari instead of falling back to English; the Hindi
pack's festival records are reordered to the base locale's order. Every hash of the
`hi-Deva-IN`, `sa-Deva` and `sa-Latn` packs and the bundles carrying them moves with
their bytes; `en-Latn`'s and `ne-Deva-NP`'s do not.
- **Changed:** `check-intl` requires every festival key of every shipped pack in every
  locale written in a script other than Latin, as it did of the strict ones, and fails a
  non-Latin locale's record whose form (but `iast`) is in Latin letters alone, or a member
  falling back to a Latin-script locale beyond the counts `LATIN_FALLBACK` holds (14 in
  Hindi, 35 in Sanskrit, none of them festivals; `03-design/entity-names.md` §4h,
  C2080–C2085).
- **Changed:** Hindi names 150 more members and Sanskrit 149 (the vargas, the
  vaiseshikamshas, the avasthas, the vasas, the points, the dasha systems, the
  blackouts, the eclipse kinds, gowri, the fasts, the paya, the doshas, the year's
  rulers; Hindi's traditions; Sanskrit's vastu yonis and vyaya kinds), which read in
  Devanagari instead of English; `sa-Latn` derives its 149 from them.
- **Tests:** `every_day_of_a_nepali_year_is_named_in_devanagari` reads every day
  `NEPAL_PANCHANGA` keeps over VS 2083 in Hindi, Nepali and Sanskrit through the façade.

**Varga schemes and karaka namings a consumer chooses (SR-114, SR-115).**
**Numbers:** every settings hash moves, the settings gaining `jaimini.seven_karaka_order`
and `vargas.schemes`, which the canonical document writes; no computed value moves under
any shipped profile, and a document whose charts use BPHS ch. 6's schemes writes the
same bytes (a scheme names its `variant` only when it is not `PARASHARA`).
- `vargas.schemes` chooses a scheme per varga: a named variant with its source (the
  parivritti D2, D3, D4 and D5; Kashinatha's and the Uma-Shambhu hora; Somanatha's
  drekkana; Krishna Mishra's navamsha), or a consumer's own rows, checked as the shipped
  ones are and refused with the field named (`vargas.schemes.D9.groups[0].map.signs`).
  Every chart read under a context reads it: varga sections, drawings, change hits, the
  navamsa lagna, the rules' navamsha and `rule_vargas` (which now takes the settings), the
  karakamsha, the ishta devata and the prashna sky (`03-design/varga-schemes.md`, cruxes
  C2060, C2063 to C2068).
- `jaimini.seven_karaka_order`: `JAIMINI` (the default) or `MATRI_IS_PUTRA`, BPHS ch. 32
  v. 16's naming, the Putrakaraka read from the Matrikaraka's graha (C2061).
  `jaimini.chara_karakas` gains `EIGHT_ON_A_TIE`, BPHS ch. 32 v. 2 (C2062).
- Rust: `Scheme::named`, `Scheme::from_rows`, `Scheme::chosen`, `Scheme::rows`,
  `Axis::chosen`, `geometry::draw_chosen`, `RuleChart::holder`, `RuleChart::seven_tie`,
  `SevenKarakas`; `RuleInputs::under` returns a `Result`.

**Why each settings knob has its value, and where two settings part (SR-110).**
**Numbers:** none; no computed value and no settings hash moves. `Resolved` gains
`origins`, which resolution records and the hash does not read.
- `settings.explain` answers, for each knob, its value, the layer that set it (`ROOT`,
  `PROFILE` with the profile's id, `CONTEXT` for the context's patch, `REQUEST` for a
  per-call patch, `DOCUMENT` for settings read whole), the source that layer cites, what
  a difference in it moves (`SKY`, `SUNRISE`, `RULE`, `TIME`, `FORM`) and a one-line
  effect note in the context's locale. `settings.diff` answers the knobs on which two
  contexts' settings differ, with the same note; SR-94 reads `SKY` as a model
  difference and `RULE` as a rule's. Both take `{knobs}`, groups or knobs.
- Rust `explain_settings` and `diff_settings` on `Context`; C `ts_context_explain_settings`
  and `ts_context_diff_settings`; `explainSettings` and `diffSettings` in Node, wasm,
  Dart and Java, `explain_settings` and `diff_settings` in Python; the MCP tools
  `settings.explain` and `settings.diff` (`other` names the second scope). An MCP call's
  `settings` is now resolved as a build resolves a patch, so its layer is `CONTEXT`.
- `Context::with_settings` handed the context's own settings keeps the context's layers,
  so a receipt of `settings.explain` holds; any other snapshot's knobs are `DOCUMENT`.
- The locale packs' budgets are set again, about a tenth over the bundles with the
  notes (`05-testing/pack-budgets.json`).
- Provenance is the merge's own accounting, not a second resolver: a test holds every
  knob of every shipped profile to an independent reading of its patch. The root cites
  every knob, and every shipped profile cites every knob it sets; `kp-default`,
  `western-tropical-default`, `nepali-drik`, `surya-siddhanta` and `tamil-vakya` gain
  the citations they lacked. Their true node is the SDK's own choice (crux C1990).
- The effect notes are `sdk.settings` messages in en-Latn, ne-Deva-NP, hi-Deva-IN and
  sa-Deva, with sa-Latn derived. The frame notes were measured with the built-in
  ephemeris over 1900 to 2100: the true node up to 1°58′ from the mean, apparent
  places 21″ from true for the Sun and 61″ for Mercury, and the Moon from Kathmandu
  up to 61′ from the geocentric Moon (`03-design/settings-and-profiles.md` §3.5).

**Delta T's band on a time, and which settings read the height (SR-104, SR-108).**
**Numbers:** no computed time, position or day moves, and no day hash, golden or
conformance fixture. What moves is what is *said* of them: Delta T's stated
uncertainty outside the IERS table follows Huber (2000), as Espenak and Meeus apply
it (C2020), where it was an unsourced formula: `TABLE_THEN_MODEL` states ±5.8 s for
2050 (was ±14.5 s) and ±32 s for 2100 (was ±119 s), and before −500 ±622 s at −1000
(was ±630 s) and ±1900 s at −1500 (was ±1230 s); `ESPENAK_MEEUS_2006` states Huber's
walk from 2005 (+2500 ±612 s, was ±0.5 s). Those instants' Delta T source reads
`EXTRAPOLATED` (was `MODEL`; `TsDeltaTSource` 5) and their band `HUBER_2000`. The
`observer.height` convention of an answer on a resolved place reads `1337 m, not read`
under settings that read no height (every shipped profile), so such an answer's
provenance, and a receipt digesting it, moves.
- **Delta T's band:** `DeltaTBand::Huber2000` (`HUBER_2000`, id 4) and
  `DeltaTSource::Extrapolated`; `huber_2000_sigma(years)`. The bands' serde spelling
  is now their key (`MORRISON_STEPHENSON_2004`, not `MORRISON_STEPHENSON2004`), and
  the boundary's new `TsDeltaTBand` carries it (an enum member's IDL key may be
  stated, `api: key=...`).
- **A day's times with a ± band:** `AlmanacRequest::with_uncertainty`,
  `"uncertainty": true` in the JSON days request, `TS_PANCHANGA_UNCERTAINTY` (512)
  and `uncertainty` in the Node, wasm, Python, Dart and Java almanac calls give each
  day `uncertainty` (`TimesUncertainty`, the `uncertainty` section, 43): Delta T at
  the day's window's middle, its band, and the one-sigma band of the limbs' ends,
  sankrantis and lunations (Delta T's whole σ: they are fixed in TT), of the sunrise
  and every period divided from it (a 365th of it) and of the moonrise (a 26th);
  `Almanac::uncertainty` in Rust (`03-design/time-and-timezone.md` §3.5).
- **The height, said as read or not:** under `CENTRE_REFRACTION` and every other
  named sunrise the height moves nothing from 0 to 8,848 m; only the dip, an
  `ATMOSPHERIC` sunrise's standard pressure and a topocentric centre read it
  (`03-design/geo-port.md` §6a). The `observer.height` convention says which, or that
  none did.

**Festivals in an adhika or a kshaya year (SR-93).**
**Numbers:** a festival answer over a year with a kshaya lunation now keeps the
second month's festivals on their tithis in it, where it dropped them: over BS 2085
(2028-08 to 2029-04) at Kathmandu under `nepal_official`, eleven Pausha observances
return (Tol Lhosar, Seto Machhindranath snan, Pausha putrada ekadashi, Musyaduli,
Changunarayan kalash jatra, Magh snan and Swasthani vrata begun on the kshaya full moon
of 31 December, Kashi bada Ganesh utsav, Shattila ekadashi, Lai charhe, Aryaghat
Madhav Narayan mela), and the year's differences from `nepali-drik` fall from 85 to 74,
none a dropped festival. `NEPAL_SAMBAT_NEW_YEAR` is a lunar rule of its own, Kartika's
bright first at midday, `inAdhika: FIRST` (*Dharmasindhu* p. 31, C2041), where it was
the Mha puja's day: in an ordinary year the same day, in BS 2085 the adhika Kartika's
first, 18 October 2028, a month before the Mha puja. An observance a month rule placed
gains `malamasa`, so an answer touching an adhika or a kshaya month changes its hash;
an answer in ordinary months keeps its bytes. A range beside an adhika month founds
that lunation too, and says so in `festival.days`.
- Every observance a month rule placed carries `malamasa: {clause, source}`: `NIJA` (a
  doubled month's festival kept in the nija month), `ADHIKA` (kept in the adhika month
  by the rule's own `inAdhika`), `KSHAYA_FIRST` or `KSHAYA_SECOND` (a kshaya lunation
  under its first or second name), with the texts it is read from: *Dharmasindhu*
  pp. 3, 4, 31, 38 and *Nirnayasindhu* p. 28 (`03-design/festival-malamasa.md`).
- Rust `teistro::festival::{Malamasa, MalamasaClause}`, the C boundary's JSON, Node,
  Python, Dart and Java `Malamasa` and `MalamasaClause`, wasm and MCP through the
  schema; the parity runners print the clause on every observance line.
- Cruxes C2040 to C2045.

**The four disputed Bikram Sambat rows, sourced (SR-107).**
**Numbers:** none. No month length, date or hash moves. The four rows are kept, and only the
data file's provenance, its new `disputed_rows` record, the docs and a test change.
- The table's rows for Kartik and Magh 1977, Chaitra 1981 and Ashwin 1998 (17 Oct 1920,
  14 Jan 1921, 13 Mar 1925, 17 Sep 1941) are traced to an online almanac published in Nepal (rank 3). No
  committee print exists for those years. Two converter tables (rank 4) and the SDK's engine
  give the day before, before, after and before. The text's sankranti lies 0.5 to 12.1
  minutes from the boundary, and Kathmandu's apparent time puts two of the four on the table's
  day. The best-ranked reading is kept, and C1850 stays open for a print
  (`calendars/bikram-sambat.md`, "The four disputed rows").
- `bikram-sambat.json`'s provenance no longer calls the pre-committee rows a government print.
  `crates/calendar/tests/disputed_rows.rs` pins the four rows, the engine's other day and each margin.

**The largest phase of a local eclipse seen (SR-106).**
**Numbers:** every eclipse section's content hash moves, since each solar and lunar view gains
`seenMaximum`; no existing field's value changes.
- A place's view of a solar eclipse carries `seenMaximum`: `{why, moment, magnitude,
  obscuration}`, the largest phase the place sees. A lunar view's is `{why, moment,
  umbralMagnitude, penumbralMagnitude}`. `magnitude` and `maximum` stay geometric.
- `why` is `MAXIMUM` when the body is up at the maximum, `RISING` or `SETTING` when the
  largest phase seen is where it rises after the maximum or sets before it,
  `RISING_PAST_LIMIT` or `SETTING_PAST_LIMIT` against a custom altitude, and `NOT_SEEN`, its
  moment and magnitudes null (crux C1980).
- The edge is `panchanga.eclipse_horizon`, the convention rise and set use. Kathmandu on
  2022-10-25 is greatest at 0.490 with the Sun 5.7° down; under the default horizon it sees
  0.376 at sunset, and on NASA's eclipse explorer's line (the upper limb on the geometric
  horizon) 0.352 against NASA's 0.356.
- A body that sets and rises again inside one eclipse is read spell by spell for this field.
- Rust (`teistro::eclipse::{SeenAt, SolarSeenMaximum, LunarSeenMaximum}`), the C boundary's
  `eclipses` section, Node and wasm, Python, Dart, Java and the MCP server's `almanac.days`,
  each with a test and parity lines.

**The rashifal's words, and a band for its score (SR-124).**
**Numbers:** no score, verdict or date moves. Every settings hash moves, the
settings gaining `rashifal.score_bands`; no profile version moves, since no
profile but the root sets it. Each baseline score gains a `band`. Node reads
the rashifal's and gochar's verdicts, areas and lucky colours as full catalogue
keys (`'gochar_verdict.OBSTRUCTED'`, `'life_area.CAREER'`, `'colour.RED'`) where
it read bare keys; the JSON everywhere else is unchanged.
- **New:** the catalogue kinds `life_area`, `colour`, `gochar_verdict` and
  `score_band` (163 to 166), each named in `en`, `ne`, `hi` and `sa`
  (`03-design/entity-names.md` §4g).
- **New:** `BaselineScore::band() -> ScoreBand`, read from the rounded overall
  under the setting `rashifal.score_bands`, three strictly descending thresholds
  in 0 to 100, `[75, 50, 30]` by default. The default is Tithipatra's design and
  no text fixes it (`03-design/rashifal.md`, "The score band"). It is reached per
  profile, per context and per call on every surface, and a refusal names its
  threshold (`settings.rashifal.score_bands[1]`).
- **Changed:** `teistro-rashifal`'s `LifeArea` and `Colour` and
  `teistro-gochar`'s `Verdict` are the catalogue's types, re-exported; the C
  ABI's `TsGocharVerdict` is gone and the gochar blob's verdict column carries
  the catalogue kind's id in the same byte. Python, Dart and Java read these as
  catalogue types, with their `UNKNOWN` member. `baseline_score` takes the bands.

**A day's festivals in order of significance (rc.7), and Nepal's gazetted holidays (SR-123).**
**Numbers:** no day moves. A cell's `festivals` now lists a day's observances by tier
(`NATIONAL`, `MAJOR`, `PERIOD`, `REGIONAL`, `MINOR`), then by where Nepal's national
panchanga prints them, then by rule order; a festival request's `order: "RULE_ORDER"`
keeps the old order. `NEPAL` and `NEPAL_PANCHANGA`'s `input_hash` moves: their rules
carry the tier the VS 2083 gazette gives them (Ubhauli, the Lhosars, Chhath and Maghi
`NATIONAL`; Gaura parva, Guru Nanak Jayanti, the disability day `REGIONAL`; Teej `MAJOR`;
Tihar's and Dashain's days inside the notice's spans `NATIONAL`; a key the notice gives
the country no holiday, such as Kag Tihar and Rama Navami, below it) or the committee's
print marks (60 `MAJOR` from its bold, 23 `PERIOD`
stretch ends, 2 `REGIONAL` sarai jatras) (`03-design/festival-metadata.md` §7).
- **Requests:** `meta` lays a patch on any key's values, its tier included; `only` takes
  `minSignificance`. A pack listing's row gains `significance`.
- **Holidays:** `NEPAL` and `NEPAL_PANCHANGA`'s listings gain `holidays`, the Ministry of
  Home Affairs' 45 for VS 2083 (*Nepal Gazette* vol. 75 no. 67), each the notice's words
  kept apart from the festival keys it names, with whom it is for (`holiday_scope`,
  catalogue kind 167) (`03-design/nepal-gazette-holidays.md`).
- **Names:** six festivals the notice names gain names in every locale (the two Eids,
  Mawlid, Dura Mhaipru Nakuma, Sirua Pavani, Bhoto Jatra); `BALA_CHATURDASHI` is *Bala
  Charhe* and `en-Latn`'s `LOKTANTRA_DIWAS` *Loktantra Diwas*, since `check-intl` now
  fails two festival keys sharing a name in one locale.

**The Kirat Yele Sambat (SR-96).**
**Numbers:** no computed number moves. Every settings hash moves, `calendars` gaining
the knob `kirat_yele`; a stored settings snapshot taken before it no longer reads
back as a complete document.
- **New:** the era `era.KIRAT_YELE` (id 12), the Kirat era: a Bikram Sambat date under a
  year that turns on Magh 1 (`calendars/bikram-sambat.md` §Kirat Yele Sambat).
  `teistro_calendar::kirat_yele` gives `year_of`, `vikrama_of` and `view`.
- **New:** the settings knob `calendars.kirat_yele` (`KiratYeleEpoch`, re-exported as
  `kirat_yele::Epoch`): `KIRATI`, the default, the count printed today, the Bikram
  Sambat year plus 3004 from Magh 1 (5086 from 15 January 2026, *Kantipur*; 5076 from
  16 January 2016, G. Rai, *Indigenous Voice*, 2021), or `YALAMBAR`, J. C. Regmi's
  count from Yalambar's accession (*Kirat Yele Samvat Abhilekh*, 2010), plus 1723.
- **New:** `CalendarArea::in_era` views a date in a named era: the calendar's own
  reading for an era it attaches, refused when the reading is in another (a Gregorian
  year 0 is `BEFORE_COMMON_ERA`, not `COMMON_ERA`), and the Kirat Yele year of a
  Bikram Sambat date under the context's epoch; any other era is `UNSUPPORTED` on
  `era`, with a hint naming the eras the calendar gives. It reaches C
  (`ts_calendar_in_era`), Node, Python, Dart, Java and wasm (`inEra`, `in_era`), the
  record `calendar.in_era` (`InEraRequest`) and so the MCP tool of that name, and
  every parity runner (`bs-kirat-yele`). The Bikram Sambat's capabilities list
  `KIRAT_YELE` after `VIKRAMA`.

**Muhurta Chintamani's thread ceremony (SR-99).**
**Numbers:** none for an existing request: a new activity, `CHINTAMANI_UPANAYANA`
(bratabandha, Samskara-prakarana V vv. 40–42, 48, 54–55), and two clauses that only it
sets. `ActivityRules.hours` gains `BEFORE_AFTERNOON`, sunrise to the end of the
daylight's second third (v. 40, "न चापराह्णे"); `ActivityRules.pradosha` (default
`false`) gives a day holding a 12th, 6th or 3rd that ends before half the night, a
prahara and a half or a prahara a `PRADOSHA { tithi }` clause (v. 55). Every binding
names the activity and reads the clause (Dart `PradoshaClause`, Python
`PradoshaClause`, Java `MuhurtaClauseKind.PradoshaClause`), and the parity runners
search it. `saait-measured.md` holds it to the committee's VS 2083 bratabandha days
beside Raman's thread ceremony and lists each printed day clause by clause (§5); the
divergences are cruxes C1960 to C1967.

**A full Nepal Sambat date (SR-97).**
**Numbers:** none move; the `nepal_sambat` section gains a field. Each day's
`NepalSambatDate` carries `day`, the number of the tithi at its sunrise within its
half, 1 to 15 (thwa 15 the full moon, *punhi*; gā 15 the new moon, *amai*), so a date
reads as Newar calendars print it: NS 1146 Kachhala thwa 1 is 22 October 2025.
`sdk.calendar.nepalSambatDate` takes `$day` and says it last in every locale
("ने.सं. ११४६ कछलाथ्व १"), a breaking change for a caller that rendered the message
without it. Rust, C (the section's JSON), Node, Python, Dart, Java and wasm read it;
the parity runners print it.

**The Surya Siddhanta's trigonometry, a setting (SR-101).**
**Numbers:** these move, under `nepali-committee` 6 to 7 alone, which is also what
`Context::builder().nepal_official(..)` resolves (`frame.siddhanta.trig` `EXACT`, C1950),
measured at Kathmandu over 2025-04-14 to 2027-04-13 against the same build with `TABLE`:
the Sun's sidereal longitude by up to 5.0 arcseconds (mean 1.9 over 730 sunrises), the
Moon's by up to 14.9 (mean 6.1); the star planets, nodes, sunrise and sunset not at all;
so the sankrantis by up to 1.37 minutes (mean 0.60), tithi and karana ends by up to 0.67,
yoga ends by up to 0.56, nakshatra and Moon-sign ends by up to 0.48; no end crosses a
sunrise, so no day names another member. Against the print the committee's limbs fit
to its rounding (mean |error| 0.23 to 0.27 minutes, from 0.29 to 0.35; the Aries
sankranti from 1.61 and 1.22 minutes early to within 0.24) and its printed Sun to 0.7
arcseconds (from 2.0). The pinned digest of `crates/sdk/tests/digest.rs` (a week of
`nepal_official` from 2025-09-20) moves from `42e9d25a…` to `8c20d6b4…`. The settings
hash of every resolved Surya reckoning moves, its document now naming `trig`;
`mithila-makaranda` and the text's own reckoning keep `TABLE` and their places. Pages
re-rendered: `nepal-day-measured.md` (the committee's sky against the public daily
records: worst tithi, nakshatra and yoga ends -1.2 to +0.9 minutes become -0.6 to
+0.4), `CONFORMANCE.md` (the committee's Sun compared on 4, from 2, the true sine's
added) and `baseline-map.md` (the Surya example names `trig`).
- **New:** `frame.siddhanta.trig`, `TABLE` (the text's twenty-four sines by
  proportion, II.15 to 33, the default) or `EXACT` (the true sine on the same radius),
  per profile, per context and per call on every surface through the settings
  document. A document that does not name it reads as `TABLE`. Both are bit-identical
  on every target: the true sine is `teistro_core::math`, never the platform's libm.
- **New:** `SiddhantaProvider::with_trig` and `SuryaSiddhanta::with_trig`; the provider
  stamp names the trigonometry (`the sine table` or `exact trigonometry`).
- **Changed:** `nepali-committee` 6 to 7, `frame.siddhanta.trig` `EXACT`, cited to
  `docs/03-design/committee-trig-measured.md`, which gives both fits per limb, year and
  sign as statistics.

**The committee fixture's sunset of 2026-04-29 read as printed (teistro-conformance 0.12.1).**
**Numbers:** none of the SDK's move. One recorded value moves by a minute: the sunset of
2026-04-29 in `fixtures/official/npns-2082-2083.json` is 18:36, where the fixture had 18:35.
Only the Node A/B bench's reference (`bindings/node/bench/ab-reference.mjs`) reads it.
- A full reading of the committee's BS 2082 and 2083 editions, glyph by glyph from the PDFs'
  outlines, agrees with the fixture's other 79 values and finds this one misread. The row's
  printed day length (32 ghatis 48 palas) fits 18:36 within 0.2 minutes.

**Every lunar month carries its decision margin, and a marginal flag on a setting (SR-92, C1902).**
**Numbers:** no instant moves. Every day's JSON gains
`month.margin`, so every answer hash over a day moves; the blob's `days` section gains seven
columns (`month_marginal`, `opening_new_moon`, `opening_margin_deg`, `opening_margin_minutes`,
`closing_new_moon`, `closing_margin_deg`, `closing_margin_minutes`); the settings gain
`calendars.marginal_month_minutes`, so every settings hash moves.
- **New:** `LunarMonth::margin`, a `MonthMargin` of the Sun against the nearest sign boundary at
  the month's opening and closing new moons (`NewMoonMargin`: the new moon, degrees from −15 to
  15 and the minutes to that sankranti, both positive when the Sun had passed it) and `marginal`,
  when either is nearer than `calendars.marginal_month_minutes`. `lunisolar::new_moon_margin`
  and `month_margin` in Rust; `month.margin` on `AlmanacDay`, the cells and the sankalpa in Node,
  wasm, Python, Dart and Java.
- **New:** `calendars.marginal_month_minutes`, default `DEFAULT_MARGINAL_MONTH_MINUTES` (420):
  the nineteen years AD 1900–2100 in which Nepal's committee and a drik almanac decide a month
  differently each turn on a new moon 0.3 to 6.3 hours from a sankranti (tithipatra's research
  note §3.11, reproduced from the field as a golden in `crates/sdk/tests/month_margin.rs`). Set
  per profile, per context or per call; nought flags no month.
- AD 2028 under `nepali-committee` (adhika Kartika, kshaya Margashirsha) turns on 0.044° and
  0.017°; 2029's adhika Chaitra under `nepali-drik` on 43.96 minutes (37.46 on the mean basis
  `nepali-drik` had before SR-100).

**Every limb span carries its decision margin (SR-95, C1901).**
**Numbers:** no instant moves. Every day's JSON gains `margin_minutes` on each tithi, nakshatra,
yoga and karana span, so every answer hash over a day moves (`almanac.day`, the MCP's day
answers, a digest's day sections); the blob's span sections gain the column `margin_minutes`.
- **New:** `Span::margin_minutes`, the signed minutes from the nearer of the day's two sunrises
  (its own and the next; its own on a tie) to the span's end, positive when it ends after that
  sunrise: how far the end could move before it names another day. `Span::margin_from`,
  `with_margin`, `Limbs::with_margins` and `Panchanga::margin_minutes` in Rust; `marginMinutes`
  on `Span` in Node, wasm, Dart and Java, `margin_minutes` in Python and the C blob. A property
  test holds it to the end less the nearer sunrise to 0.1 s over fifty years and ±60° of latitude.

**Every date of a polar season is a day of its own under `NEAREST_EVENT` (SR-103, C1900).**
**Numbers:** every day above a polar circle under `NEAREST_EVENT` moves (the profiles
`nepali-drik`, `kp-default` and the conformance profile): its sunrise, sunset and next sunrise,
and so its limbs, periods and hashes. 18 to 26 May 2025 at Tromsø answered one 68-day window
holding 72 tithis; each date is now 23 to 25 hours holding one to three. The last day with a sunrise before each season moves its next sunrise (to the
first polar date's); no other day with a real sunrise moves, and `CIVIL_MIDNIGHT` and `UNDEFINED` are unchanged.
In the conformance corpus, Tromsø's two births (c028, c029) now read their four time lagnas, so
fifteen more rules hold over the corpus (17 116 on the standard tier, from 17 101); c028's sect
now agrees with the recording and c029's does not (its synthesised daylight holds noon), and c029
gains a Sarvartha Siddhi (Wednesday, Rohini at the synthesised sunrise). The measured pages move
with them: `panchanga-at-the-boundary` (a polar day's lists are an ordinary day's, karanas 2 to
4 where they reached 122), `sect`, `muntha` (2160 annual charts, from 2155),
`progressed-angles` (0 of 432 refused, from 5) and `rectification`.
- **Changed:** a polar date's sunrise is carried in equal steps between the real sunrises that
  bound its season, and its daylight the same way; where a polar night meets a midnight sun with
  no arc between (above about 89.8°) the season ends at the seam's mean midnight or noon. Each day
  touches the next to the bit, at any latitude from 66.6° to 89.9°, polar day or night, at either
  end of the season (`03-design/time-and-timezone.md` §4).
- **Changed:** a polar day's sentences say its limbs; `withheld` stays in the answer, empty
  (C931 superseded). A polar day's sky, chart day and sankranti searches answer where they refused.

**The port states every convention (boundary audit ranks 2 to 7).**
**Numbers:** under the built-in ephemeris no answer moves: the limb oracle (every
tithi, karana, nakshatra, yoga, sankranti and sunrise of five years from 1900 to 2100
against DE440) reads the same on the true and the mean basis as before, and no
golden, conformance fixture or measured page moves. A modern engine is now asked on
TT under the context's `time.delta_t` rather than converting UT by its own Delta T,
which is the fix for `nepali-drik` ignoring that setting. Eclipses keep the canons'
solar radius (696,000 km, Auwers' 959.63″ at 1 AU, against which every one of the
454 eclipses of 2000 to 2100 is checked with NASA's catalogue) and do not move. The
test provider's Sun at J2000.0 reads 278.5776° for
278.5768°, asked on TT (below).
- **Port:** every `PositionRequest`, `HorizonRequest`, `CrossingRequest` and
  `AnglesRequest` carries `Conventions` (the Delta T model and the precession,
  nutation, frame bias and sidereal time), and `obliquity` and `ayanamsha_deg` take
  them; `delta_t(jd_ut1, model)` replaces `delta_t_seconds` and answers a
  `DeltaTEstimate` (seconds, one-sigma uncertainty, band). The vtable's
  `abi_version` is 6 and the C ABI (`ts_abi_version`, `abiVersion`) is 3
  (`03-design/ephemeris-port-and-adapters.md` §12).
- **Delta T:** one owner. The engine answers it only when it declares `DELTA_T`,
  the policy chooses it and it implements the model asked; otherwise the SDK carries
  UT to TT and asks on TT, under every policy (`delta-t:SDK`). Provenance states the
  value, model, uncertainty, band and owner (`provenance.time.delta_t_seconds`,
  `delta_t_model`, `uncertainty_seconds`, `delta_t_band`, `delta_t_by`) and the
  models (`provenance.time.models`). `TestProvider` reads no time scale, so an
  instant asked of it on UT1 now lands about 64 to 69 s later on its geometry, and
  a provider written in Node, wasm, Python, Dart or Java that answers no Delta T is asked
  on TT. Moved with it: the astro, events and kit unit tests that read the test sky,
  two host-provider tests in each of Node (and so wasm), Python and Dart, and the
  packaged consumers' J2000.0 Sun (Node, Dart, the site). No golden, conformance
  fixture or measured page moved.
- **New settings,** each defaulting to what the SDK already reckoned by:
  `frame.precession` `VONDRAK_2011` (Vondrák et al. 2011), `frame.nutation`
  `IAU_2000B` (McCarthy and Luzum 2003), `frame.frame_bias` `IAU_2006` (IERS
  Conventions 2010 §5.4.4), `time.sidereal_time` `IERS_2010` (IERS Conventions 2010
  eq. 5.32), `time.dut1` `NONE` | `IERS` | `CUSTOM{seconds}` (UT1 taken as UTC,
  within the 0.9 s a leap second keeps them; IERS EOP 14 C04 and Bulletin A through
  the `DUT1` override), and `day.horizon`: refraction formula `BENNETT` (Bennett
  1982; Meeus eq. 16.4), disc size `ACTUAL`, radii `IAU_2015` (the Sun 695,700 km,
  IAU 2015 Resolution B3; the Moon 1,737.4 km), rising latitude `BODY`, dip `NONE`,
  altitude 0. Each is in the settings hash and the provenance; the standard
  refraction stays the almanac's stated 34′, named `STANDARD`.
- **Docs:** the two solar radii name what each is held to: `eclipse::SUN_RADIUS_KM`
  (696,000 km) is the eclipse canons' and `rise_set::SUN_RADIUS_KM` (695,700 km) the
  IAU 2015 photosphere a sunrise limb is reckoned by.
- **Changed:** rise and set and crossings go through the completion's `choose`:
  under `prefer-native` a modern engine that declares `RISE_SET` or `CROSSINGS`
  answers, under any horizon model; a sidereal crossing and a terrain profile stay
  the SDK's.
- **Kit:** `override_delta_t`, `override_ayanamsha_value`,
  `override_rise_set_lower_limb`, `_atmosphere`, `_twilight`, `_moon`,
  `override_crossings_station`, `override_crossings_sidereal` and
  `override_topocentric` (the test provider runs 26 checks, from 18), and
  `kit::check_reference` for a provider against a reference provider.
- **Bindings:** the generated `PositionRequest` carries `conventions`; a consumer's
  `positions` call sends the standard ones, and the context's own settings state
  theirs over them. A provider written in Node or wasm is asked with them; one
  written in Python, Java or Dart is not shown them yet.

**A fortnight's short name and a rashi's Indian name in every pack.**
**Numbers:** none; two record forms are added and no existing form changes.
- `paksha.SHUKLA` and `paksha.KRISHNA` carry `short`, the word a tithi's name begins with:
  `Shukla` and `Krishna` in English, `शुक्ल` and `कृष्ण` in Nepali, Hindi and `sa-Deva`
  (`sa-Latn` derives `Śukla`, `Kṛṣṇa`), so a consumer no longer strips " Paksha".
- Every rashi carries `indic`, its Indian name where `name` may be the Western sign: in
  English Mesha, Vrishabha, Mithuna, Karka, Simha, Kanya, Tula, Vrishchika, Dhanu, Makara,
  Kumbha, Mina, without diacritics; in Devanagari the `name`; `sa-Latn` the IAST
  (`03-design/entity-names.md` §4f).

**The true ayanamsha basis (SR-100, SR-105, SR-118).**
**Numbers:** every sidereal longitude of a modern sky under a shipped profile but
`conformance-baseline` moves by the nutation in longitude, at most 17.2 arcseconds:
the root profile's `frame.ayanamsha_basis` is now `TRUE`, the Indian Astronomical
Ephemeris's nirayana longitude (apparent longitude less the true ayanamsha), where it
was `MEAN` with no citation (C1750). Against JPL's DE440 at Kathmandu over 1900 to 2100
under `nepali-drik`, the worst nakshatra end falls from 36.8 s to 0.90 s, a yoga's from
68.2 s to 1.00 s and a sankranti's from 7.3 minutes to 3.9 s; tithis, karanas and
sunrises do not move (`05-testing/limb-oracle.md`). Over 2000 to 2100 under
`nepali-drik` no `NEPAL_PANCHANGA` festival and no Bikram Sambat month start moves; six
sankranti days, two punya-kala days, ten nakshatra days and nineteen yoga days move by
one, each an instant within minutes of sunrise or of the middle of the night. A
classical (siddhanta) sky and a tropical one do not move. The measured pages move
with it: the KP lagna's median error 1.86 to 1.84 minutes; Muntha's Sun and Moon by
12 and 18 arcseconds; `nepali-drik`'s nakshatra and yoga medians against the print by
0.3 and 0.1 minutes; 2 of 39 420 rashifal verdicts; one more ritu change of 156 off
`BEFORE_APARAHNA`; one Sade Sati bound by a day; and the sidereal western wheel's
cusps by 0.01 px, two of them across a sign boundary.
- **Profiles:** `nepali-drik` and `nepali-committee` 6, `parashari-classical` 4,
  `surya-siddhanta` 3, `kp-default` 3, `mithila-makaranda` 2, `tamil-vakya` 2,
  `western-tropical-default` 4, each by the root's basis. `MEAN` stays selectable.
- **Port:** `EphemerisProvider::ayanamsha_deg` takes the basis
  (`ayanamsha_deg(jd, scale, ayanamsha, basis)`); a provider that cannot answer a
  basis returns `Unsupported`, and the SDK never patches a native value with its own
  nutation. The vtable's `ayanamsha_deg` callback gains `basis: u32` (0 `MEAN`,
  1 `TRUE`), its `abi_version` is 5, and the C ABI (`ts_abi_version`, `abiVersion`) is
  2. The ephemeris kit adds the check `override_ayanamsha_basis` (18 checks).
- **Positions:** a sidereal frame on a modern sky is asked of a provider as its
  tropical twin and shifted by the ayanamsha on the basis asked, so a native engine's
  own sidereal answer no longer decides the basis (C1751).
- **Fixed:** the drik solar calendar behind the adhika test (`drik_sun`) now takes the
  profile's basis; it took the mean one whatever the profile said (C1751).
- **New:** the coherence warning `ayanamsha-mean-basis`, raised when a sky of date
  (apparent or true positions) is read less the mean ayanamsha; a shipped profile
  that takes the mean basis without a citation fails a test.
- **Speed:** the nutation series (`iau::nut00b`) is summed once per instant on a
  thread and kept (1024 slots, keyed by the instant's bits, so a repeat is the same
  bits), and a sidereal reading's rate takes the nutation's own derivative from that
  sum (`iau::nut00b_and_rate`) where it summed the series a day either side: the true
  basis costs the panchanga bench 2.9%, and the muhurta, festival and year benches
  less than before it.
- **New:** the limb oracle (`crates/sdk/tests/limb_oracle.rs`), every tithi,
  karana, nakshatra, yoga, sankranti and sunrise of five years from 1900 to 2100
  against a DE440 recording, recorded per limb and century as `limb_times` in
  `ACCURACY.md` (C1752).

**A context derived under a per-call settings patch, on every surface.**
**Numbers:** none move: a derived context answers as a context built with the
same profile and merged patch, its settings hash included.
- **New:** `ts_context_derive` and, in Rust, `Context::with_patch` and
  `with_patch_json`; `withSettings(patch, locale)` in Node, wasm, Dart and
  Java, `with_settings(patch, locale)` in Python. The derived context shares
  its parent's provider (a host provider included), cache, layouts and dasha
  systems; the parent is unchanged and either may be closed first. A refused
  patch names its field under `settings` (`settings.frame.nod`)
  (`03-design/settings-and-profiles.md` §5, "Per call").
- **Changed:** the MCP server derives each call's scope from one base
  context per provider instead of opening the engine again, and keeps the
  sixteen scopes used last rather than clearing them all when full.

**A context reckons by a geo provider's own zone rules (SR-88); the teigeodata adapter moves to
teigeodata v0.3.1.**
**Numbers:** none move in a context built as before; the adapter's source now states version `0.3.1`.
- **New:** `ContextBuilder::time_zones(provider)` installs any `TimeZoneProvider` as the context's
  zone database, such as the rules `GeoProvider::time_zones()` hands over, so a place a provider
  resolves is reckoned by the tzdb release its data carries. `sdk.time.zoneDatabase` reports it as
  source `PROVIDER` (a third value beside `EMBEDDED` and `PACK`) with the provider's version.
  `zones(pack)` and `time_zones(provider)` each replace what the other set. `TimeZoneProvider`,
  `FixedZone`, `OffsetInfo`, `LocalCandidates` and `LocalSeconds` are re-exported from `teistro`.
- `adapters/geo-teigeodata` builds against teigeodata's tag `v0.3.1` (v0.3.0 plus its search ranking, D-266 and D-269), whose packs split names and
  outlines into parts (a v0.1.0 reader refuses them) and which lists its zones; it turns on
  `dem-coarse`, so a pack that carries only the coarse terrain grid answers a height.
- **New:** `TeigeodataZones`, the packs' zone rules as the time-zone port: offsets with their
  abbreviation, daylight flag and whether the instant precedes the zone's rules, a wall-clock
  time's gap or overlap, names matched without case as the SDK's own packs match them, and an
  unknown name refused with the nearest names. `TeigeodataGeo::time_zones()` hands it over.
- Verify's `geo-adapter` job now reads real packs: it downloads Nepal's lite pack and the world's
  baseline (whose rules hold every zone) from the pinned data release (`data-2026.11.14`), checks
  their SHA-256, and fails a test that finds no pack
  (`TEISTRO_TEIGEODATA_REQUIRED`), where before every pack-reading test skipped on CI.

**An adapter's other locked crates move with it.**
**Numbers:** none move.
- `[package.metadata.teistro-adapter]` gains `locked-crates`, the adapter's other standalone crates
  that reach the SDK and commit a lock (Teimeris's generator, `gen/`): `relock-adapter` writes each
  lock again with `rust/`'s, and `check-adapter`'s lock check holds each to the SDK, so a pin that
  moves the SDK cannot leave one stale (`06-cicd/adapter-gate.md`).

**Numbers:** `NEPAL_PANCHANGA` answers 111 civil days, Yosin utthan's day,
Bode's and Sindoor jatra's, and six charhe's and Ghantakarna's it did not, and its
`input_hash` moves, as do the bytes of a digest that asks for it over one
of those days; no day an earlier release answered moves. Nothing else
changes, the sky view's hash included (its input gains no field when no pose
is asked).
- **New (SR-01):** 28 civil days of the consumer's list the committee's
  print does not carry ship in `NEPAL_PANCHANGA` as dated rules
  (`DatedRule::nepal_panchanga`), each source opened before it went into the
  rule and each day agreeing with every day a patro printed in Nepal
  verified for it, VS 2070 to 2083:
  - `GEN_Z_MARTYRS_DAY` on Bhadra 23, from the Ministry of Home Affairs'
    notice for VS 2083, §8 ग (C1600);
  - seven national days on a Bikram Sambat date, on their keepers' practice
    as the press reports it (rank 3, C1601): `BP_SMRITI_DIWAS`,
    `KAMAIYA_MUKTI_DIWAS`, `MADAN_ASHRIT_SMRITI_DIWAS`,
    `NATIONAL_RECONCILIATION_DAY`, `NATIONAL_SCIENCE_DAY`, `NATIONAL_TEA_DAY`
    and `NEPAL_NURSING_DAY`;
  - twenty of the UN's international days on the dates of the UN's list,
    from `INTERNATIONAL_MOTHER_LANGUAGE_DAY` to `INTERNATIONAL_MIGRANTS_DAY`
    (C1602).

  Each is `OBSERVANCE` in Nepal and named in `en-Latn`, `ne-Deva-NP`,
  `hi-Deva-IN`, `sa-Deva` and `sa-Latn`. Madhav Narayan mahotsav and Matina
  paru are not shipped (C685); the other unprinted days wait for a source
  (C1603).
- **New (SR-01):** 56 more civil days of the consumer's list the
  committee's print does not carry ship in `NEPAL_PANCHANGA` on a Gregorian
  date, each source opened again on 2026-11-14 before it went into the rule:
  - the other forty of the UN's international days on the dates of the UN's
    list, from `INTERNATIONAL_DAY_OF_EDUCATION` to
    `INTERNATIONAL_CIVIL_AVIATION_DAY` (`MORE_UN_DAYS`, C1700);
  - sixteen days other bodies keep, each on the date its keeper's own page
    gives, from `INTERNATIONAL_CUSTOMS_DAY` (the World Customs
    Organization) to `GLOBAL_HANDWASHING_DAY` (the Global Handwashing
    Partnership) (`ORGANISERS_DAYS`, rank 2, C1701).

  Each agrees with every day a patro printed in Nepal verified for it, VS
  2070 to 2083, but `WORLD_REMEMBRANCE_AND_RECONCILIATION_DAY`: the rule
  keeps 8 May, the UN list's date, and so 2 of the patro's 4 days, which
  keep 9 May as well because resolution 59/26 names both (C1702). Each is
  `OBSERVANCE` in Nepal and named in every locale. 423 of the 502 festivals
  now ship, counting the solar and civil days.
- **New (SR-01):** `YOSIN_UTTHAN` ships in `NEPAL_PANCHANGA` on the Bikram
  Sambat year's last day, Chaitra −1, the eve of `YOSIN_PATAN`: VS 2083
  p. 27 prints भ.पु.विश्वध्वजोत्थान there, and Onlinekhabar (VS 2074) and
  Kantipur (VS 2083) report Bhaktapur's pole raised on the year's last day
  (C1650). It gives the consumer's two verified days since VS 2081; its
  eight before are Baisakh 1, the felling's day, the parting the consumer's
  own correction names. Named in `en-Latn`, `ne-Deva-NP`, `hi-Deva-IN`,
  `sa-Deva` and `sa-Latn`. The other
  fifteen rows whose form already exists stay unshipped, each with the
  source read and why it does not give every verified day (C1651 to
  C1665): Sankhu jatra, Thakali phalo parva, Guriya parva, Ramanujacharya
  jayanti, Matsya darshan, Pashupatinath chhaya darshan, Rato and Nala
  Machhindranath's baths, Pharping Harishankar jatra, Deopatan deshoddhar
  puja, Gai tihar, Krishna and Radha Krishna rath jatra, Vishnu's
  Vaikuntha chaturdashi and Majhi ladi puja.
- **New (SR-01):** 29 more days of the consumer's list the committee's print
  does not carry ship in `NEPAL_PANCHANGA`, each source opened on 2026-11-14
  and cited in its rule, and each agreeing with every day a patro printed in
  Nepal verified for it, VS 2070 to 2083:
  - eight national days on a Bikram Sambat date, on their keepers' practice
    as the press reports it (rank 3, C1800): `NATIONAL_MAGAR_DAY`,
    `PASANG_LHAMU_SMRITI_DIWAS`, `SOCIAL_SERVICE_DAY`, `NATIONAL_BHAKKA_DAY`,
    `NATIONAL_FLAG_DAY`, `NATIONAL_YOGA_DAY`, `NATIONAL_JOURNALISM_DAY` and
    `NATIONAL_FILM_DAY` (the last two answer every year, though first kept
    in VS 2073 and 2082, C1801), and `BODE_JIBRO_CHHEDNE_JATRA` and
    `SINDOOR_JATRA` on Baisakh 2 (`REGIONAL_ETHNIC`, Newar);
  - `LANGUAGE_DAY` on Baisakh 24, Bagmati Province's holiday by its own
    notice: `GAZETTED`, its `regions` `NP` and `NP-P3`, a key
    `region::REGIONS` gains (C1802);
  - fifteen days on a Gregorian date: thirteen of other bodies on the dates
    they name (C1803), from `WORLD_HERITAGE_DAY` to `WORLD_FREEDOM_DAY`,
    and `VALENTINE_S_DAY` and `APRIL_FOOLS_DAY`, customs no body keeps, on
    the press's report of them kept in Nepal (C1804);
  - `WORLD_FIRST_AID_DAY`, `WORLD_SMILE_DAY` and `WORLD_SIGHT_DAY` on their
    organisers' weekday of the month (`civilWeekday`, C1805).

  Each but Language day and the jatras is `OBSERVANCE`; each is named in
  `en-Latn`, `ne-Deva-NP`, `hi-Deva-IN`, `sa-Deva` and `sa-Latn`. 452 of
  the 502 festivals now ship. Safer Internet day (C1806), Earthquake
  memorial, Forest users', Siddhicharan's, UNESCO and World photography day
  (C1807 to C1811) stay held, each crux naming what would settle it.
- **New (SR-01):** six Newar charhe and Ghantakarna chaturdashi ship in
  `NEPAL_PANCHANGA`, the fallback C614 named: both committee editions' page
  images were read for every dark 14th (C1812). Each keeps the amanta
  month's dark 14th under the maintainer's share, on the window that gives
  both editions' printed days and the most of the consumer's verified days,
  every window scored (C614): `MATATI_CHARHE`, `JUGA_CHARHE`,
  `NALASWANE_CHARHE` and `DISHI_CHARHE` at sayahna, `SITHI_CHARHE` at
  aparahna and `GATHAMUGA_CHARHE` at pradosha, each gated on both editions
  as `LAI_CHARHE` is; `GHANTAKARNA_CHATURDASHI` keeps Gathamuga's day,
  printed in its row. **These rules fit the committee's print, not every
  year of the consumer's own list:** they give 9 to 12 of its 14 verified
  days each. The days that differ, for the consumer to check: Matati
  2015-04-18, 2016-05-06, 2020-04-23; Sithi 2013-06-06, 2015-05-17,
  2016-06-04; Gathamuga and Ghantakarna 2015-08-13, 2023-07-15; Juga
  2015-09-12, 2016-08-31; Nalaswane 2013-10-05, 2015-10-12, 2016-09-30,
  2020-09-17, 2022-09-26 (C614 gives the rule's day beside each). Each is
  `REGIONAL_ETHNIC` (Newar) but Ghantakarna, and each is named in every
  locale; 459 of the 502 festivals now ship.
- **New:** `almanac.skyPose` (`ts_almanac_sky_pose`, `skyPose` and
  `sky_pose` in every binding and MCP; SR-58's device pose,
  `03-design/sky-pose.md`). It reads `almanac.skyView`'s request with a
  `pose` beside it (the camera's azimuth from true north, altitude, roll,
  horizontal field of view and aspect ratio), answers the sky view's value
  unchanged as `sky`, and places each of its grahas, junction stars,
  ecliptic points (the rising lagna point is the `ASCENDANT`) and horizon
  points in the camera's rectilinear picture, normalised with the origin at
  the top left, `inView` when in front and inside the frame. A field of
  view at or above 180 degrees is refused by name; `almanac.skyView` still
  refuses a `pose`. Rust adds `Pose::from_axes`, the recipe that turns a
  platform's attitude into a pose, and `Pose::direction_at`, a screen
  point back to the sky.

**Uttar Pradesh's public holidays (SR-03, the tenth state set).**
**Numbers:** none for any existing pack's days: a new pack. A request naming the
region `IN-UP` now reckons `INDIA_UTTAR_PRADESH`, where it kept `INDIA_CENTRAL`.
- The pack `INDIA_UTTAR_PRADESH` (`FestivalPack::IndiaUttarPradesh`, `FestivalRule`, `FollowingRule`,
  `DatedRule` and `PublishedSet::india_uttar_pradesh`) holds the General Administration Section's notifications
  of 2019 to 2026, both the public holidays (para 2) and the restricted ones (para 3), the latter `optional`:
  - each lunar day by the shipped rule that meets the most notifications, measured at Lucknow (C1528): Nepal's
    Raksha Bandhan and Bhaiyadooj, Telangana's Dussehra and Deepawali, the print's Mahanavami and the central
    list's Janmashtami among them;
  - Narak Chaturdashi the day before Deepawali, and Sant Ravidas Jayanti on Magha's full moon at sunrise (C1521);
  - Govardhan Puja and Maharaja Agrasen Jayanti by *Dharmasindhu*'s Bali pratipada and Navaratra arambha (C1523),
    Makar Sankranti on the first of Makara (C1522), Easter Saturday and Easter Monday by the Western computus, and
    the eleven state days on their dates.

  The twelve days set by the moon ship as printed, marked `MOON_SIGHTING`. Paras 4 to 6 and later orders are left
  out (C1526, C1527) (`03-design/uttar-pradesh-holidays.md`).
- `festival-measured.md` §20 holds it at Lucknow, 315 of the 328 rows meeting the print and the thirteen that part
  named (C1525, C1528, C1529). `crates/sdk/tests/uttar_pradesh.rs` holds each year's notification.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the ten new keys.

**Odisha's public holidays (SR-03, the eleventh state set).**
**Numbers:** none for any existing pack's days: a new pack. A request naming the
region `IN-OD` now reckons `INDIA_ODISHA`, where it kept `INDIA_CENTRAL`.
- The pack `INDIA_ODISHA` (`FestivalPack::IndiaOdisha`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_odisha`) holds the Revenue and Disaster Management Department's notifications of 2019 to
  2026: Annexure-I's general holidays, Annexure-III's days on a Sunday or a second or fourth Saturday, and
  Annexure-II's optional holidays (`optional`). 2025's and 2026's are read as copied (C1480):
  - Maha Vishuva Sankranti on the civil day of the Sun's entry into Ashwini, and Makar Sankranti, Raja Sankranti
    and Pahili Raja on `BENGAL_SOLAR`'s month ends (C1481);
  - Dola Purnima and Kali Puja on West Bengal's rules (C1488), Holi the day after; Basanta Panchami, Ratha Yatra,
    Ganesh Puja, Nuakhai (Rishi Panchami's rule, C1499), Mahalaya, the Durga days (C1484), Rahas Purnima and Anla
    Navami on Nepal's printed panchanga's rules; Janmashtami and Jhulana Purnima on *Dharmasindhu*'s (C1489);
  - the state's own days: Sabitri Amabasya, Kumar Purnima at moonrise (C1487), Prathamastami, Guru Gobind Singh's
    birthday (C1491), Bahuda Yatra eight days after the Ratha Yatra (C1497) and Vijaya Dashami the day after
    Maha Navami;
  - Netaji's birthday, Utkal Divas, Ambedkar's and Raja Rammohan Roy's birthdays, the Brahmo Samaj's foundation
    day (C1492), Christmas Eve and Easter Saturday on their dates.

  Id-ul-Fitre, Id-ul-Zuha, Muharram, the Prophet's birthday and Shab-e-Qader ship as printed and unmarked, as no
  notification leaves them to the moon (C1494); Panchayati Raj Divas, Mahaveer Jayanti to 2021 and 2026's day
  following Nuakhai ship as printed (C1493) (`03-design/odisha-holidays.md`).
- `festival-measured.md` §21 holds it at Bhubaneswar, 296 of the 318 rows meeting the print and the twenty-two
  that part named (C1482 to C1492). `crates/sdk/tests/odisha.rs` holds each year's notification.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the thirteen new keys.
- `region::REGIONS` and `FestivalPack::ALL` declared one fewer entry than they held after the Andhra Pradesh and
  Gujarat sets merged; both now count their rows.

**Bihar's public holidays (SR-03, the twelfth state set).**
**Numbers:** none for any existing pack's days: a new pack. A request naming the
region `IN-BR` now reckons `INDIA_BIHAR`, where it kept `INDIA_CENTRAL`.
- The pack `INDIA_BIHAR` (`FestivalPack::IndiaBihar`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_bihar`) holds the General Administration Department's notifications of 2019 to 2026, read
  as copied (C1560): Schedule-1's general holidays, Schedule-3's public holidays and Schedule-2's restricted
  holidays, the latter `optional`:
  - each lunar day by the shipped rule that meets the most notifications, measured at Patna (C1562):
    *Dharmasindhu*'s Holika Dahan, Janmashtami, Raksha Bandhan, Bhai Dooj and Vijaya Dashami, the
    print's Basant Panchami, Samrat Ashok Ashtami, the Durga Puja's Saptami and Ashtami and Chhath, Uttar
    Pradesh's Ravidas Jayanti, Telangana's Mahanavami and Deepawali, the Jain pack's Anant Chaturdashi and Odisha's Guru Gobind
    Singh Jayanti among them;
  - Janaki Navami on Vaishakha's bright 9th at sunrise, the one new rule (C1561);
  - Holi's second day, Kharna, Chhath's morning arghya and the Durga Puja's Ekadashi counted from their festival,
    Makar Sankranti on the first of Makara (C1566), and the twelve state days on their dates.

  The ten Islamic days ship as printed, marked `MOON_SIGHTING` (C1563); the last Monday of Shravana, which no form
  reckons (C1564), and Guru Nanak Jayanti, listed in 2019 and 2020 only (C1573), ship as printed, unmarked.
  Schedule-4 and later orders are left out (C1569, C1572) (`03-design/bihar-holidays.md`).
- `festival-measured.md` §22 holds it at Patna, 341 of the 363 rows meeting the print and the twenty-two that part
  named (C1561, C1565 to C1571). `crates/sdk/tests/bihar.rs` holds each year's notification.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the nine new keys.

## 1.0.0-rc.4

The fourth release candidate of 1.0.0: Nepal's festivals as rules (SR-01)
and two more Indian state sets. Released on GitHub only; no package leaves
for a registry.
**Numbers:** measured against 1.0.0-rc.3. What moves:
- **Nepal:** `NEPAL_PANCHANGA`'s Durva ashtami, Gaura saptami and
  Amuktabharana saptami in a year whose Bhadrapada bright 8th falls on or
  after Bhadra 22 (in VS 2083, from 19 to 4 September 2026 and from 18 to 3
  September), and the pack's `input_hash`. Nine festivals that had no rule
  now answer.
- **Regions:** a request naming `IN-GJ` or `IN-AP` now reckons the state's
  own pack (`INDIA_GUJARAT`, `INDIA_ANDHRA_PRADESH`), where it kept
  `INDIA_CENTRAL`.

No other pack's day or hash moves: a rule without a bar writes no `barred`
field.

**Gujarat's public holidays (SR-03, the eighth state set).**
**Numbers:** none for any existing pack's days: a new pack. A request naming the
region `IN-GJ` now reckons `INDIA_GUJARAT`, where it kept `INDIA_CENTRAL`.
- The pack `INDIA_GUJARAT` (`FestivalPack::IndiaGujarat`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_gujarat`) holds the General Administration Department's notifications of 2019 to 2026:
  Part I's public holidays with its Note (1)'s days on a Sunday or a second or fourth Saturday:
  - the Vikram Samvat New Year (Bestu Varas) on Kartika's bright 1st at sunrise, the one new rule (C1442);
  - Chetichand and Parshuram Jayanti by Nepal's printed panchanga's rules (C1446), Raksha Bandhan and Bhai Bij by
    *Dharmasindhu*'s, Samvatsari by the Jain pack's, and the central list's for the days it shares, Dhuleti and
    Janmashtami (Shravan Vad-8) among them;
  - Makar Sankranti on 14 January (C1440), Dr Ambedkar's and Sardar Vallabhbhai Patel's birthdays on their dates.

  The four days set by the moon ship as printed, marked `MOON_SIGHTING`, and the Parsi New Year as printed. Part
  II's optional holidays and Part III's banks' list are left out (C1448) (`03-design/gujarat-holidays.md`).
- `StateList::taken` keeps a rule of any shipped pack under a state's key, tradition and citation (`as_cited`
  keeps the pack's own); `print_kept` reads through it.
- `festival-measured.md` §17 holds it at Gandhinagar, 169 of the 176 rows meeting the print and the seven that
  part named (C1443 to C1447). `crates/sdk/tests/gujarat.rs` holds each year's notification.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the three new keys
  (`CHETI_CHAND`, `VIKRAM_SAMVAT_NEW_YEAR`, `SARDAR_PATEL_JAYANTI`).

**Andhra Pradesh's public holidays (SR-03, the ninth state set).**
**Numbers:** none for any existing pack's days: a new pack. A request naming the
region `IN-AP` now reckons `INDIA_ANDHRA_PRADESH`, where it kept `INDIA_CENTRAL`.
- The pack `INDIA_ANDHRA_PRADESH` (`FestivalPack::IndiaAndhraPradesh`, `FestivalRule`, `FollowingRule`, `DatedRule`
  and `PublishedSet::india_andhra_pradesh`) holds the General Administration (Poll.B) Department's G.O.s of 2020
  to 2026: Annexure-I's general holidays with I(A)'s days on a Sunday or a second Saturday, and Annexure-II's
  optional holidays (`optional`). 2026's G.O. is read at rank 3 and 2019's was not found (C1402):
  - the Telugu days on Telangana's rules, cited to both lists: Sri Rama Navami, Vinayaka Chavithi, Mahalaya
    Amavasya (the new key `MAHALAYA_AMAVASYA`, Bhadrapada's new moon), Durgastami and Vijayadasami at midday
    (C1401), Naraka Chaturdasi (C1404), Deepavali, and Bhogi, Makara Sankranti and Kanuma, a general holiday here;
  - Sri Krishna Astami as *Dharmasindhu*'s Janmashtami (C1406), Nepal's printed panchanga's rules for Ugadi,
    Basava Jayanthi and Ratha Yatra, and the central list's for the days it shares, Holi among them;
  - Babu Jagjivan Ram's and Ambedkar's birthdays, New Year's Day, Christmas Eve and Boxing Day on their dates.

  Ramzan, Bakrid, Moharrum and Eid Miladun Nabi, and 2021's Shab-e-Barath, ship as printed, marked `MOON_SIGHTING`
  as para 5 leaves them; Annexure-II's other Islamic days, which para 5 does not name, Varalakshmi Vratham
  (general from 2025), the Parsi New Year and 2023's second Vijayadasami ship as printed (C1403). Andhra Pradesh
  Formation Day, which no G.O. lists, is left out (C1408) (`03-design/andhra-pradesh-holidays.md`).
- `festival-measured.md` §18 holds it at Amaravati, 190 of the 198 rows meeting the print and the eight that
  part named (C1401, C1404 to C1407). `crates/sdk/tests/andhra_pradesh.rs` holds each year's G.O.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the new key.

**Durva ashtami barred once Agastya rises, and nine Nepal festivals as rules
(SR-01).** **Numbers:** `NEPAL_PANCHANGA`'s Durva ashtami, Gaura saptami and
Amuktabharana saptami move in a year whose Bhadrapada bright 8th falls on or
after Bhadra 22: in VS 2083 from 19 to 4 September 2026 and from 18 to 3
September, the days the committee prints. Nine festivals that had no rule now
answer. The pack's `input_hash` moves. A rule without a bar writes no `barred`
field, so other packs' hashes and days do not move. 276 of the 502 festivals now ship as rules, up from 267. The
pack falls on the printed day in 598 of 603 rows over the committee's sky,
and each of the 5 partings has a named cause (`festival-measured.md` §6).
- `FestivalRule.barred`, the new `Barred` type (`festival-rule-language.md`
  §3.8). `FROM` bars a day falling on or after a day of a calendar's year.
  `WITH` bars a day when another rule's day in the same lunar month is barred
  `FROM` one. A barred day gives way to the last occurrence of `instead`
  before it, judged by the rule's own window and guards. The answer is marked
  `Observance.barred`, with the barred day's month. Refusals name their
  fields: a rule kept on no single tithi, an unshipped calendar, a month or day
  of 0, a rule barred with itself, and one barred with a rule the request does
  not hold.
- `LASTS` counts from `MOONRISE` (`Edge::Moonrise`), in thirtieths of the night
  or the daylight the moonrise falls in. A day the Moon does not rise on leaves
  the rule unjudged.
- `DURVA_ASHTAMI` is barred from Bhadra 22 and kept on the dark 8th before.
  The source is *Dharmasindhu* p. 56 and its note; p. 58 puts Agastya's rising
  21 days after the Sun enters Simha (C608, C620). `GAURA_SAPTAMI` and the new
  `BIRUDA_PANCHAMI` are barred with it (C686).
- New in `NEPAL_PANCHANGA`:
  - `GAURA_PARVA` on Durva's day, which is the gazette's day in both years.
  - `MAHALAXMI_VRAT_BEGINS` at nishitha (*Nirnayasindhu* p. 301).
  - `MAHALAXMI_VRAT_ENDS`: the later day when the 8th lasts six ghatis past
    its moonrise (p. 300).
  - `VAT_SAVITRI_VRAT`: the new moon holding the daylight's last three
    muhurtas (pp. 191–193; *Dharmasindhu* p. 41).
  - `INDRADHWAJA_PATAN` on Yanla's dark 4th at sunrise, and `NANICHAYA` on its
    day. VS 2083 prints these a day earlier (C1470).
  - `NEPALI_ARMY_DAY` and `JYAPU_DIWAS` on Shivaratri's and Yomari punhi's
    days, rank 3 (C685).

  Each has names in four locales.
- Not shipped: the bright-half ashtami fast. *Dharmasindhu* p. 10's later day
  parts from both printed vriddhi rows (C695).

## 1.0.0-rc.3

The third release candidate of 1.0.0: the tag a consumer moves to from
1.0.0-rc.1 (1.0.0-rc.2 is tagged but has no GitHub release: its release run
stopped on a coverage floor, which this candidate's tests hold). Released on
GitHub only; no package leaves for a registry.
**Numbers:** measured against 1.0.0-rc.2, no day, instant or hash of anything
1.0.0-rc.2 answered moves. What changes:
- **Regions:** a request naming `IN-KA` or `IN-TG` now reckons the state's own
  pack (`INDIA_KARNATAKA`, `INDIA_TELANGANA`), where it kept `INDIA_CENTRAL`.
- **Refusals:** a strict record read with no root names a top-level key
  `years`, not `.years`.
- **Removed:** the Teimeris adapters, which now live in the engine's private
  repository; an app that loaded `web.js` from here reads the note below.
New in this candidate: the sunrise behind the terrain (`horizonProfile`,
`visibleRise`, `visibleSet`, SR-91), the teigeodata geo adapter (SR-88),
and Karnataka's and Telangana's public holidays (SR-03).

**The sunrise behind the terrain (SR-91).** **Numbers:** none: a section
answered only when a profile is asked, and the days with one are the days
without, to the bit.
- `almanac.days` takes `horizonProfile`, the terrain's apparent elevation by
  azimuth as `[{azimuthDeg, elevationDeg}]`, read linearly in azimuth and
  round through north, and answers `visible`: each day's Sun and Moon
  `rise` and `set` on the level horizon beside their `visibleRise` and
  `visibleSet` behind the terrain (the instant, the azimuth and the
  skyline's elevation there), and a `visibleState` saying why a day has
  neither (`ALWAYS_BELOW` for a body that never clears the terrain).
- The event is the convention's disc point reaching the skyline at the
  body's azimuth as it moves, its refraction carried to the skyline's
  apparent altitude by Bennett's formula (Meeus, eq. 16.4); found by the
  solver's scan, so the first crossing is the one answered
  (`03-design/terrain-horizon.md`).
- At Kathmandu in November a 2° ridge at the rise's azimuth delays the
  sunrise by some eleven minutes, within 0.02 s of the delay derived from a
  low-precision Sun (655.29 s against 655.27 s on 12 November); a level skyline of zero is the level horizon's rise.
- A profile is refused strictly, by field: no sample or more than 36,000,
  an azimuth outside `[0, 360)` or not after the one before
  (`horizonProfile[1].azimuthDeg`), an elevation outside (−5°, 45°).
- Rust: `teistro::terrain` (`HorizonProfile`, `HorizonSample`,
  `visible_day`), `AlmanacRequest::with_visible`, `AlmanacAnswer::visible`,
  `Solver::with_terrain` and `Solver::azimuth_deg`,
  `rise_set::bennett_refraction_arcmin`. The request type is regenerated in
  every binding.

**A refusal of a request's own field no longer begins with a dot.**
**Numbers:** none. A strict record read with no root (`almanac.days`,
`chart.found`) named an unknown or `null` top-level key `.years`; it is now
`years`, as every other refusal names a field.

**The Teimeris adapters left this repository; the SDK is engine-agnostic.**
**Numbers:** none: no SDK crate computes differently. Teimeris may ship only
in Teispace's own products, so its adapters are now Teispace-proprietary and
live in the engine's private repository (`docs/06-cicd/adapter-gate.md`).
- Removed: `adapters/ephemeris-teimeris` (the Rust, Node, Python, Dart, Java
  and Flutter packages), verify's `teimeris` job, the `engine` and
  `teimeris-ranges` generators with their pages
  (`engine-passthrough-measured.md`, `teimeris-ranges-measured.md`) and
  fast-check steps, and `check-wasm`'s Teimeris-on-the-web step. Each moved
  with the adapter, which its own gate runs against every SDK batch before
  it merges.
- `check-adapter`, `relock-adapter` and the binding gates take an adapter
  only by `--adapter DIR` or `TEISTRO_ADAPTER_DIR`; there is no in-tree
  fallback.
- **For an app that loaded `adapters/ephemeris-teimeris/node/web.js` from
  this repository (SR-67):** the file is `teistro/node/web.js` in the
  Teimeris repository, with the same API (`teimerisWeb(engine, options)`
  over the engine's `bindings/wasm` module). Take both from one checkout of
  that repository pinned by commit; `docs/06-cicd/adapter-gate.md`, "For a
  consumer", says how.
- `check-lints` gains `no-private-engine`: a Teimeris path or API anywhere
  in the tracked tree but its history fails.
- The Swiss Ephemeris adapter's data directory defaults to `ephe/` in the
  working directory, where it was a Teimeris checkout's.

**The teigeodata adapter answers a place's zone, height and admin codes
(SR-88).** **Numbers:** none: a new crate outside the SDK workspace, and
no SDK crate changes.
- `adapters/geo-teigeodata/rust` (`teistro-geo-teigeodata`), depending on
  teigeodata `v0.1.0` by git: `TeigeodataGeo::open(paths)`, `from_bytes`
  and `from_engine` make a `GeoProvider` of teigeodata packs. The zone is
  the timezone area's tzdb name, the height `elevation_at`'s metres above
  EGM2008 with its DEM product and spacing, and the admin units
  `admin_at`'s, coarse to fine, with their ISO 3166 codes from
  `iso_code`. The source is `teigeodata` `0.1.0`, with each pack
  (`np.places.2026.11.0`) as `dataVersion` and the packs' tzdb release.
- A point no pack covers answers nothing. A failed query is `PROVIDER` on
  `zone`, `height` or `admin`. A pack that does not open is `PACK` on
  `packs[i]`.
- Its tests resolve Kathmandu from Nepal's country pack, named by
  `TEISTRO_TEIGEODATA_PACKS`. They also run the SDK's geo suite over it:
  the receipt replays `HELD` without the provider, and the sunrise names
  the height's source (`03-design/geo-port.md` §10).
- Not yet: zone rules through `time_zones()`, because v0.1.0 lists no
  zones.

**A graha past the nine no longer reads the lagna in a rule chart.**
**Numbers:** none for any rule: every body a rule names keeps its place.
`teistro_rules::Body::index` gave Uranus the lagna's place, so
`RuleChart::placement(Body::Graha(Graha::Uranus))` answered the lagna;
Uranus, Neptune and Pluto now have places past `Body::ALL`'s end, and
`placement` documents that it panics for them. `Body::graha` is the
checked constructor, `None` for a graha no rule names.

**Telangana's public holidays (SR-03, the seventh state set).**
**Numbers:** none for any existing pack's days: a new pack. A request naming the
region `IN-TG` now reckons `INDIA_TELANGANA`, where it kept `INDIA_CENTRAL`.
- The pack `INDIA_TELANGANA` (`FestivalPack::IndiaTelangana`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_telangana`) holds the General Administration (Spl.E) Department's G.O.s of 2019 to 2026:
  Annexure-I's general holidays with its Part II's days on a Sunday or a second Saturday, and Annexure-II's
  optional holidays (`optional`):
  - Bhogi, Sankranti and Kanumu on `MALAYALAM_SOLAR`'s last day of Dhanu and Makaram 1 and 2 (C1388), Tamil New
    Year as Tamil Nadu keeps it, and Sri Krishna Astami (the Srivaishnava Agamam's) on Rohini in Avani (C1394);
  - the state's lunar days: Bathukamma on Bhadrapada's new moon (C1395), the Dasara days and Saddula Bathukamma at
    midday (C1393), Vinayaka Chavithi at midday, Deepavali at pradosha and Naraka Chaturdhi at the afternoon,
    each the later day only when it alone holds the tithi, Sri Rama Navami and Rakhi Purnima at sunrise, and the
    following day of Vijaya Dasami;
  - Nepal's printed panchanga's rules for Ugadi, Basava Jayanthi, Sri Panchami and Ratha Yathra, and the central
    list's for the days it shares, Holi among them;
  - Babu Jagjivan Ram's birthday, Ambedkar Jayanti, New Year's Day, Christmas Eve and Boxing Day on their dates.

  The five general days and Annexure-II's eleven set by the moon ship as printed, marked `MOON_SIGHTING`; Bonalu,
  Varalakshmi Vratham and the Parsi New Year ship as printed (C1390, C1391). Telangana Formation Day, which no G.O.
  lists, is left out (C1392) (`03-design/telangana-holidays.md`).
- `StateList` gains the shared helpers a state pack reads its central, printed and own days through
  (`central_kept`, `print_kept`, `own`, `civil`, `on_solar_day`, `on_star`), and the measured page's state
  sections one renderer (`Notices::render`); Karnataka's pack and the five earlier sections use them, unchanged.
- `festival-measured.md` §16 holds it at Hyderabad, 254 of the 265 rows meeting the print and the eleven that
  part named (C1393 to C1398). `crates/sdk/tests/telangana.rs` holds each year's G.O.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the seven new keys.

**Karnataka's public holidays (SR-03, the sixth state set).**
**Numbers:** none for any existing pack's days: a new pack. A request naming the
region `IN-KA` now reckons `INDIA_KARNATAKA`, where it kept `INDIA_CENTRAL`.
- The pack `INDIA_KARNATAKA` (`FestivalPack::IndiaKarnataka`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_karnataka`) holds the Department of Personnel and Administrative Reforms' notifications of
  2019 to 2026: Notification-I's general holidays with the days its Note 1 names on a Sunday or a second or fourth
  Saturday, the Annexure's restricted holidays (`optional`), and the banks' closing of accounts:
  - the state's lunar days at sunrise: Devara Dasimayya Jayanti, Madhva Navami, the Navami and Vijayadashami,
    Valmiki and Kanakadasa Jayanti, and Balipadyami, Sri Ramanavami and Shankaracharya Jayanti, which other
    lists keep by another window (C1375);
  - Makara Sankranti and Tula Sankramana on `MALAYALAM_SOLAR`'s Makaram 1 and Thulam 1 (C1373), Souramana Ugadi on
    the civil day of the Sun's entry into Mesha (C1372), Onam and Narayana Guru's birthday as Kerala keeps them, and
    Ramanujacharya Jayanti on Ardra in Chittirai (C1374);
  - Nepal's printed panchanga's and *Dharmasindhu*'s rules for the days they share, and the central list's;
  - Kannada Rajyotsava, Kanya Mariyamma Jayanti, Vishwakarma Jayanti, Christmas Eve and Holy Saturday on their
    dates.

  The four general days and three restricted days set by the moon ship as printed, marked `MOON_SIGHTING`;
  Varamahalakshmi Vrata, Rig Upakarma and Huttari ship as printed (C1376 to C1378). Kodagu's district holidays
  are left out (C1379) (`03-design/karnataka-holidays.md`).
- `festival-measured.md` §15 holds it at Bengaluru, 246 of the 263 rows meeting the print and the seventeen that
  part named (C1373, C1374, C1380 to C1387). `crates/sdk/tests/karnataka.rs` holds each year's notification.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the twelve new keys.

## 1.0.0-rc.2

The second release candidate of 1.0.0: a tag a consumer pins (SR-69),
released on GitHub only; no package leaves for a registry.
**Numbers:** measured against 1.0.0-rc.1, every entry below says what it
moves, and most move nothing. What moves:
- **Festival days:** `INDIA_CENTRAL`'s and `INDIA_KERALA`'s `JANMASHTAMI`
  in the years their entries name; Dwipushkar no longer fires in Anuradha;
  ashauch ends in four overlaps; polar days under `NEAREST_EVENT`.
- **Civil readings:** `civil_of` moves a reading by at most four of the
  Julian day's last bits.
- **Hashes and digests:** every settings hash (`panchanga` gains knobs),
  every shipped pack's `input_hash` once, an anniversary's sealed digest
  and the dossier's first line (`# teistro dossier 3`).
- **Names:** 348 catalogue members named in four locales, and no draft
  namespace left in a shipped locale.
New in this candidate: the geo port (`geo.load`, `geo.resolve`, SR-87),
ground height into sunrise (SR-90), ISO 3166-2 region keys (SR-89),
Assam's and Kerala's public holidays, and a rule held to a calendar's month
(`inMonth`).

**The MCP server's lean tool list states the festival rules apart.**
**Numbers:** none. The festival rule language a request carries
(`festivals` in `almanac.cells`, `almanac.digest`,
`almanac.festival_calendar`, `almanac.next` and
`almanac.publishedReasons`; `traditions` in `almanac.observance`) is a
part of each record, as `chart.found`'s `kp` is: the lean list names
`schema.describe` in its place, which answers the part's schema alone,
and the full list (`--schemas full`) is unchanged. The six tools carried
about 400 KB of the 834 KB list, which is now 438 KB, an eighth of the
3.3 MB full one. A lean placeholder keeps the part's own type, so `traditions`
stays an array.

**A resolved place's height reaches the sunrise, and says where it came
from.** **Numbers:** none for a request written out with coordinates.
`chart.found` and `almanac.days` take a `place` as `geo.resolve` answers
it: the observer stands at the caller's `altitudeM` when one is stated,
else at the provider's ground height, else at sea level, and the
provenance carries the applied convention `observer.height` naming the
height and its source. A Kathmandu sunrise on a resolved 1337 m is the
sunrise with `altitudeM: 1337` written by hand, and its receipt replays
without the provider. The height moves a sunrise reckoned under the air
(`ATMOSPHERIC`); the shipped profiles' fixed 34′ reads none, and a
resolved place does not change the convention (`03-design/geo-port.md`
§6a, SR-90).

**A place's zone, height and admin codes through a geo port.** **Numbers:**
none. The new crate `teistro-port-geo` names a `GeoProvider`: the IANA
zone at a point, the ground height with its source, resolution and
datum, and the ISO 3166-1 and 3166-2 codes of the admin units holding
it, with the provider's name and data version, and optionally the zone
rules of its tzdb release. The SDK never consults one on its own: a
context has one when built with `ContextBuilder::geo` or given a table
with `geo.load` (`ts_geo_load`), and the MCP server with `--geo PATH`.
`geo.resolve` (`ts_geo_resolve`, an MCP tool, `geo.resolve` in every
binding) answers the place; `chart.found` takes it as `place`, so the
receipt's request keeps the zone, the height and the data version and
replays `HELD` without the provider. `GeoTable`, a list of boxes read
from JSON, is the test provider and a small place catalogue. A request
without `place` reads as before (`03-design/geo-port.md`, SR-87).

**Sreekrishna Jayanthi in Kerala is the dark 8th in Chingam (C1320).**
**Numbers:** `INDIA_KERALA`'s `JANMASHTAMI` moves in a year whose amanta
Shravana 8th falls before Chingam 1: 2025's moves from 15 August to 14
September, the notice's day; 2021 to 2024 and 2026 are unchanged. A lunar
rule (`FestivalRule`) may now leave out `month` and name `inMonth`
(`{"calendar", "month", "twice"}`, the new `InMonth`): it is judged in every
lunar month by its own window and guards, and keeps the day falling in
that calendar's month, the earlier or the later of two
(`03-design/festival-rule-language.md`). Kerala's pack now meets 101 of
its 102 reckoned rows.

**A rule's default window can be written.** **Numbers:** none.
`tithiInMonth`'s `at` is now always written, so a request giving
`"at": {"window": "SUNRISE"}` is read, not refused as a field the rule
does not read. A `null` given for an
optional field is now refused as null ("leave the key out"), not as an
unknown field.

**A region is its ISO 3166 code, and names its pack (SR-89).**
**Numbers:** none. The state holiday sets keep their days in
`["IN", "IN-TN"]` rather than `["IN", "TAMIL_NADU"]`, and likewise `IN-AS`,
`IN-KL`, `IN-MH` and `IN-WB`. A filter or a caller's rule that names a
state by its old key still matches, read as the code; an answer's
`meta.regions` now carries the code. A request may name a region wherever
it names a pack: `{"rules": ["IN-TN"]}` reckons `INDIA_TAMIL_NADU`, a
state with no pack of its own keeps its country's (`IN-UP` keeps
`INDIA_CENTRAL`, `NP-P3` `NEPAL_PANCHANGA`), and `almanac.festivalPack`
takes the same. `teistro_panchanga::festival::region` (`REGIONS`,
`canonical`, `country`) and `FestivalPack::region` and `for_region` are
new (`03-design/festival-metadata.md` §2a).

**A tag is a version, and publishes nothing by itself.** **Numbers:** none.
A `v*` tag now makes the GitHub release, with its archives, digests and
provenance, and stops there. The registries (npm, pub.dev, PyPI, Maven
Central, the MCP Registry) and the read-back from them run only when the
repository's `PUBLISH_REGISTRIES` variable is `true`, so the SDK can be
versioned and pinned by tag before any package is published
(`06-cicd/03-release-process.md`).

**The rise and set solver reads each instant once.** **Numbers:** none.
The reading at a window's start, which the iteration, the scan, the step
rule and the absence proof each took again, is taken once; the solver
reuses its last reading when an iteration lands on the same instant; and
a lockstep round hands a one-instant wait its answer without a list. The
nutation's and the fundamental arguments' remainders use an exact fused
multiply-add form (`teistro_core::math::rem`, tested to the operator's
bit), and the equation of the equinoxes' terms take one `sin_cos`. A
year of `almanac.days` at Kathmandu takes 11 % fewer instructions and
39 % fewer allocations once warm, a festival year 6 % fewer
instructions, a month of cells 6.5 %. Every answer compared byte for
byte with the previous build under both shipped profiles.
`teistro-core` gains `math::rem` and `math::rem_euclid`;
`teistro-astro`'s lockstep `Round` gains `apparent_at`.

**A context decodes only the locales it reads.** **Numbers:** none.
The first context in a process decoded all five embedded locale bundles
before it could render, about 59,000 allocations and 6.3 MB, though an
application reads one locale and its fallbacks. The bundles are now
verified when the first context is built and each is decoded the first
time any context reads it, its plural rules too, and every context
shares what is decoded. Choosing a locale decodes nothing; a Nepali
render decodes Nepali and English. The first context now takes 434
allocations and 52 KB, and on macOS the cost record's floor, a context
alone, falls from 71 to 26 million instructions; the first call that
renders pays for its own locales instead. `teistro-intl` gains
`Locales`, `Intl::over` and `Intl::locale_tags`. No answer, API or
binding changes otherwise.

**A guna total's band and a sankalpa's words are IDL calls (SR-39, SR-29).**
`matching.band` grades a total out of 36 by a shipped table
(`MUHURTA_MARTANDA`, the default, `NEPALI_ALMANAC` or `ARYAVARTA`) or a
consumer's own `GunaBands`, and answers the band with
`sdk.matching.band` and `sdk.matching.graded` said in the request's
locale. `almanac.sankalpaWords` fills a tradition's template with the
time at an instant and place and the caller's slots, sealed with its
provenance. Both are C calls (`ts_matching_band`,
`ts_almanac_sankalpa_words`), MCP tools, and typed calls in Node,
Python, Dart and Java, each with a test; every refusal is named under
`band` or `sankalpaWords`. No computed number moves.

**Every catalogue member has a name (SR-12).**
**Numbers:** 348 members named in each of `en-Latn`, `ne-Deva-NP`, `hi-Deva-IN` and `sa-Deva` (1,392 records), across 38 kinds, 128 of them stars; `sa-Latn` derives them, with 111 more overrides; the unnamed list holds 0, from 348. No computed number moves.
The SDK now owns its text: a name ships from the best-supported source
found and the maintainer corrects after shipping, so no member waits on a
reviewer. Each kind's names and sources are in
`03-design/entity-names.md` §4e: the dasha systems, points, vargas and
vaiseshikamsas from BPHS and the Jaimini and Tajika literature (the
e-text's misprints read as the other prints give them); the day page's
kinds as `amrit-kalam-and-lagnas.md` §3.2 proposed them; the kootas and
graha states in their standard terms; the outer grahas as अरुण, वरुण and
यम; the stars' yogataras and ten more by their Indian names and the rest
by their IAU names in one documented Devanagari scheme; the Tibetan years
as Nepali Lhosar reports name them. `intl.entity("graha.PLUTO")` and every
other catalogue key now resolve, so the Node and Dart tests of a refused
entity ask for a key no catalogue has.

**The Moon's chart and the bhava chalit as drawings (SR-36).**
**Numbers:** none computed; new drawings, and every existing drawing keeps its bytes and its JSON.
- A new catalogue kind, `chart_frame` (number 162): `LAGNA`, `MOON`, `SUN`, `BHAVA`. A drawing names what its
  houses count from (`ChartDrawing`, `countsFrom` in requests, `counts_from` in the document, written only when
  it is not `LAGNA`). The Moon's and the Sun's charts keep every graha in its sign; the bhava chalit keeps the
  lagna chart's houses and places each graha by the cusps. A radial layout refuses a frame under `from`.
- The C ABI packs a drawing as `layout << 16 | frame << 8 | varga`; an old packing reads as the lagna's chart.
- A founded chart's hub names its frame: ल, रा, सू, भा (As, Mo, Su, Bh in English).
- Every binding takes the frame and reads it back (`Drawing.countsFrom` / `counts_from`).

**North Indian drawn with petals, and four theme options a Nepali app's chart writes (SR-36).**
**Numbers:** none computed; a new layout's drawing, and every existing drawing keeps its bytes under a theme that names none of the new options.
- A new layout, `NORTH_INDIAN_PETALS` (`chart_layout` id 7), from a consumer's screenshot of a Nepali app's
  kundali view: North Indian's houses and anchors, each kendra bounded by ogee curves (two quadratic steps
  from a side's midpoint to a vertex at 37/128 of the diagonal), the diagonals ending at a swastika hub that
  the kendras' inner edges draw. Held to the screenshot's twelve numbers, and its curves' right half to the
  left half's mirror, bit for bit (`03-design/chart-geometry.md` §7h).
- `Style.body_colours`: a colour per body by its key, validated as `#rrggbb`; a body it does not name is
  written in the ink.
- `Content.retrograde_place` (`AFTER`, the default, or `BEFORE`, as `*श`), `Content.mark_nodes` (off by
  default), `Content.minutes` (off by default: `र २६°३२'`, in the locale's digits, the degree then in two)
  and `Content.degree_separator` (a space by default; `""` writes `र२६°३२'`). Typed in Node, Python and
  Dart (`MarkPlace`).

**The Nepali charts as printed janma patrikas draw them (SR-36).**
**Numbers:** none computed; the `NEPALI_LOTUS` drawing changes (its cells' outlines, anchors and frame), and a drawing in any other layout keeps its bytes.
- `NEPALI_LOTUS` is redrawn from two printed patrikas: twelve equal petals radiating from the centre inside
  a circle, house 1's petal at twelve o'clock, anticlockwise. It replaces the North Indian diamonds with
  curved edges, which had no source but the baseline application.
- A new layout, `NEPALI_CIRCLE` (`chart_layout` id 6), from a third: a circle cut on a square grid about a
  hub, house 1 above the hub, anticlockwise. A grid row and a placed chart gain an optional `hub`, in every
  binding, and the renderer writes the chart's name there (`Labels.hub`): ल for D1 and न for D9 in Nepali,
  Hindi and Sanskrit, `As` and `D9` in English. `varga.D9` gains a `short` form in all four locales.
- Both are held to points transcribed from the scans, and the first scan's grahas to the cells it writes
  them in (`03-design/chart-geometry.md` §7g). The default layout is unchanged.

**A guna total graded into bands (SR-39).**
**Numbers:** none.
- `teistro_matching::GunaBands` is a table of rows `{band, from, clears, bhakoot}` a consumer can replace
  (`GunaBands::from_json`). `grade(&AshtaKoota)` answers `Graded { total, dushkuta, band, bands, row }`, and
  `sdk.matching().band(&koota, &bands)` is the façade's call.
- Three tables ship. `MUHURTA_MARTANDA` is the default: *Muhurta Martanda* vivaha v. 1's floor, auspicious above 18,
  the one rank-1 rule found. `NEPALI_ALMANAC` and `ARYAVARTA` are the bands printed in Nepal's almanacs of VS 2082,
  marked as their convention (`03-design/matching.md`, C1340–C1342).
- `sdk.matching.band` and `sdk.matching.graded` say a band in `en-Latn`, `ne-Deva-NP`, `hi-Deva-IN` and `sa-Deva`;
  `sa-Latn` derives them.

**The sankalpa in words, by a tradition's template (SR-29).**
**Numbers:** none.
- `sdk.almanac().sankalpa_words(&sankalpa, &asked, tradition, locale)` fills a tradition's template with the time
  `sankalpa` reckons. `asked` is a `SankalpaFor` holding the performer, gotra, purpose, river, kshetra and
  `Pitris`. The answer is `SankalpaWords`, which names its tradition. `sankalpa_params` lists the slots a
  template is given.
- `sdk.sankalpa.himavatkhande` is the Nepal form, from *Karmakanda Bhaskara* (Mahendra Sanskrit University, VS 2054)
  pp. 500, 164 and 477 (`03-design/sankalpa.md` §5, C1343–C1347). A consumer registers another tradition by loading
  a pack with its own key.
- `sdk.entity` gains the `locative` of `ayana` and `ritu` in every locale, for the template.

**Every shipped pack is final: no namespace is a draft (Q42).**
**Numbers:** 0 draft namespaces in any shipped locale, from 10 in `hi-Deva-IN`, 10 in `sa-Deva` and `sa-Latn`, and 3 in `ne-Deva-NP`.
The maintainer took the review of the Hindi, Sanskrit and Nepali text on,
correcting it after shipping, so every `_meta.json` `draft` list is gone
and a render, a day's sentences and an amount in words say `isDraft:
false` in every shipped locale. The Sanskrit number words' `rules` read
`teistro/sa/...` (were `draft/sa/...`): the SDK's own rules, CLDR having
none. The mark itself stays built for a third party's pack, and
`crates/intl/tests/draft.rs` now pins every shipped list empty and tests
the mark on a tree it marks itself.

**Assam's public holidays (SR-03, the fifth state set), and a tithi in a solar month.**
**Numbers:** none for any existing pack: a new pack, and one new dated form that a rule written before it does not
use. `nakshatraInMonth` reads as it did.
- The pack `INDIA_ASSAM` (`FestivalPack::IndiaAssam`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_assam`) holds the General Administration Department's notifications of 2019 to 2026:
  - the Bihus on `ASSAM_SOLAR`'s month ends: Magh Bihu on Puh's last day and Magh 1, Bohag Bihu on Chot's last day
    and Bohag 1 and 2, and Kati Bihu on Ahin's last day;
  - Sati Sadhani Divas on Bohag 7, and Gwthar Bathou San on Magh's second Tuesday;
  - Bir Chilarai Divas and Karam Puja on their lunar days;
  - the Vaishnava saints' days and Janmastomi on a tithi of an Assamese month (C1361), and the Tirobhav days and
    Damodardeva's Tithi over the daylight (C1362);
  - West Bengal's Dol Jatra, Navami and Kali Puja, with Vijaya Dashami the day after the Navami;
  - Nepal's printed panchanga's Saptami, Ashtami, Lakshmi Puja and Chhath;
  - *Dharmasindhu*'s Bhatri Dwitiya;
  - the central list's shared days, the state's fixed days, and the banks' closing of accounts.

  Id-ul-Fitr, Id-ul-Zuha and Muharram ship as printed, marked `MOON_SIGHTING` (`03-design/assam-holidays.md`).
- The dated form `tithiInMonth` keeps a tithi in a calendar's month: `calendar`, `month`, `tithi`, `twice` and
  `days`, as `nakshatraInMonth`, and `at`, the window it is judged at. At `SUNRISE`, the default and left out of the
  JSON, it reads as `nakshatraInMonth` does. At another window it keeps the day holding more of that window, the
  earlier on a tie. A moonrise is refused (`festival-rule-language.md`).
- `festival-measured.md` §14 holds it at Guwahati, 211 of the 218 reckoned rows meeting the print and the seven that part named: Sankardeva's Tirobhav 2019 and 2023 (C1364), Janmastomi 2020 and 2023 (C1363), Karam Puja 2021 and 2023 (C1365) and Lakshmi Puja 2021 (C1366). `crates/sdk/tests/assam.rs` holds each year's
  notification.
- The 2024 and 2026 lists were read (C1303, closed for Assam). Their 24 Bhaskarabda month beginnings are held in
  `regional_solar`'s tests. The 2026 list begins Bhada and Ahin 1433 a day after `ASSAM_SOLAR` does, so C1302 stays
  open on IST midnight.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the eighteen new keys.

**Tamil Nadu's public holidays (SR-03, the fourth state set), held to the print under the vakya sky.**
**Numbers:** none for any existing pack: a new pack, with no new form. `xtask festival` measures a list under a
named sky; the four packs measured before keep the modern one, and their rows are unchanged.
- The pack `INDIA_TAMIL_NADU` (`FestivalPack::IndiaTamilNadu`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_tamil_nadu`) holds the Public (Miscellaneous) Department's orders of 2019 to 2026: Pongal,
  Thiruvalluvar Day and Uzhavar Thirunal on Thai 1 to 3 and Tamil New Year on Chithirai 1 of `TAMIL_VAKYA` (C1351),
  Thai Poosam on Pushya in Thai, the later of two (`nakshatraInMonth`, C1352), Ayutha Pooja the day before Vijaya
  Dasami (a `FollowingRule` of −1, C1353), Vijaya Dasami at sunrise, Krishna Jayanthi as *Dharmasindhu*'s
  Janmashtami (C1355), the Telugu New Year, Vinayakar Chathurthi and Deepavali (the Naraka Chaturdashi, C1356) as
  Nepal's printed panchanga keeps them, the central list's Mahaveer Jayanthi and fixed days, and the state's dated
  days with the banks' closing of accounts. The four days set by the moon ship as printed, marked `MOON_SIGHTING`
  (`03-design/tamil-nadu-holidays.md`).
- The state reckons its lunar days by the vakya almanac (C1350, decided as measured): at Chennai under the
  `tamil-vakya` profile 98 of the 102 reckoned rows meet the print, under the modern sky 94. The pack ships for the
  vakya profile; Vinayakar Chathurthi 2023 meets G.O.(Ms.) No. 528's 18 September, and Krishna Jayanthi meets all
  eight years with no new clause.
- `festival-measured.md` §13 holds it under both skies, every parting named: under the vakya sky Deepavali 2021
  (C1356), Thai Poosam 2024 (C1352), and Vijaya Dasami and Ayutha Pooja 2026 (C1357, C1353). `crates/sdk/tests/tamil_nadu.rs`
  holds each year's order under the vakya sky.
- Names in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva (`sa-Latn` derived) for the six new keys.

**Kerala's public holidays (SR-03, the third state set), and two dated forms.**
**Numbers:** none for any existing pack: a new pack, and two new forms that a rule written before them does not
read; a `sunEnters` rule left without `reckoning` is the civil day, with its spelling and hash unchanged.
- `sunEnters` takes `reckoning: SUNRISE` (`DayReckoning`), which keeps the Sun's entry on the day from one sunrise to
  the next; the SDK reads the Sun at each sunrise only when a rule asks (`Almanac::sunrise_entries`,
  `FestivalDay::sunrise_entry`). Vishu is the entry into Ashwini by sunrise, one day on (C1301, closed).
- A fifth dated form, `nakshatraInMonth`, keeps the day a nakshatra holds in a calendar's month: the first day whose
  sunrise it holds, or the day it runs in when it holds none; `twice` names which of two occurrences in one month
  keeps the day, and `days` counts up to 15 civil days either way from it. A range is widened by a month on each
  side to find the other occurrence. Serialised, schema'd and passed through every binding's request types.
- The pack `INDIA_KERALA` (`FestivalPack::IndiaKerala`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_kerala`) holds the General Administration (Co-ordination) Department's lists of 2021 to 2026:
  Onam's four days and Sree Narayana Guru Jayanthi on Thiruvonam and Chatayam in Chingam, the later of two (C1323),
  his Samadhi on Kanni 5, Vishu, Karkidaka Vavu, Mahanavami and Vijayadasami at sunrise (C1321), Sreekrishna
  Jayanthi as *Dharmasindhu*'s Janmashtami (C1320), Avani Avittom as its Taittiriya upakarma, the central list's
  Sivarathri, Deepavali and fixed days, and the state's dated days. The four days set by the moon ship as printed,
  marked `MOON_SIGHTING`; Ayya Vaikunda Swami's birthday ships as printed (`03-design/kerala-holidays.md`, C1304,
  closed).
- Names in en-Latn, ne-Deva-NP and hi-Deva-IN for the fourteen new keys.
- `festival-measured.md` §12 holds it at Thiruvananthapuram: 100 of the 102 rows beside the nine every-year dates
  meet the print. The two that part are named, none fitted: Karkidaka Vavu 2024 (C1322) and Sreekrishna Jayanthi
  2025 (C1320).

**A month view's title, and a printed abbreviation for the narrowest cells (SR-86, SR-85).**
**Numbers:** none. No computed value moves; text only.
- `sdk.calendar.<CALENDAR>.monthYear` and `monthYearRange` in every shipped locale for the nine
  calendars that name their months, from CLDR 48's `yMMMM` and its interval formats: "October 2026",
  "October – November 2026", "December 2026 – January 2027", "२०८३ कात्तिक", "चैत्र २०८३ – वैशाख
  वि.सं. २०८४". `intl.date` takes `style: MONTH_YEAR` and an optional `until`; the engine passes
  `greatest` (`YEAR` or `MONTH`) and the last month's `untilYear` and `untilMonthName`, and types both
  ends' parts. An `until` in another calendar, before `at`, or with another style is refused on `until`.
- `abbrev`, a record's new form, for every tithi, nakshatra and lunar month in `en`, `ne`, `hi` and
  `sa` (`sa-Latn` derived): CLDR 48 `ne`'s abbreviated months, and elsewhere the conventions Sewell and
  Dikshit, Pillai and the packs' own full stops print (`Su. 13`, `Ba. 15`, `चतुर्द.`, `पू.फा.`,
  `P.Phal.`), each no wider than its name (`docs/03-design/entity-names.md` §4e). Typed in every
  binding, translated in XLIFF, not looked up by the lexicon.
- Every locale's pack budget is raised about a tenth over its new size.
**A month grid's cells (SR-84).**
**Numbers:** none for any value: the nutation reuse below gives the same bits. A month of cells costs 5.3 ms
native (November 2026, Kathmandu, built-in ephemeris, Apple silicon); the same month's full days went from
24.8 ms to 19.0 ms.
- `almanac.cells` (`ts_almanac_cells`, `AlmanacArea::cells`, every binding's `almanac.cells` and the agent
  server's tool) answers, for each date of a range of up to 366 in any shipped calendar, its sunrise, vara,
  the tithi at sunrise and its paksha, the lunar month and its kind, every tithi ending before the next
  sunrise, and whether the date is `PLAIN`, `KSHAYA`, `VRIDDHI` or `VRIDDHI_AND_KSHAYA`; with a festival
  request, each date's festival keys and the observances beside them. A zone reads each date on its own
  offset. Each sunrise and tithi is the full day's, to the bit, tested over 2026 at Kathmandu, a Bikram
  Sambat month and Tromsø's polar winter (`03-design/month-cells.md`).
- The corrections step takes the nutation in longitude from the SDK's obliquity at the same instant, rather
  than summing the IAU 2000B series a second time. The series was 40% of a month of cells' time.

**Names for the ashauch, rite and first-year answers (SR-31).**
**Numbers:** none.
- A new namespace, `sdk.rite`, names every member those answers carry, each message a `.match` on the
  member's serde spelling: the ashauch's kind, length and clause, the relation, a rite and its verdict
  and beginning, what a kin keeps, the first-year rites and their form, the sapindana's day, and an
  anniversary's kind (94 members in 12 messages, and `ashauchDays` for a count). English ships;
  Nepali ships marked draft until a reviewer signs it off (Q42), as `sdk.day` does. A unit test lists
  each enum under a `match` with no wildcard and holds both locales to its spellings both ways.

**A rashifal said in words (SR-37).**
**Numbers:** none.
- `teistro_interpret::rashifal` and `sdk.interpret().rashifal(&reading)` compose one sign's reading into a
  plan: its transits as the gochar composer says them, Saturn's standing from the sign (its house, the
  Sade Sati phase or the smaller spell, Kantaka and Ashtama Shani named), and each ingress and station of
  the period with its house from the sign and whether v. 2 makes that house good. It judges nothing.
- `ts_rashifal`'s batch takes `"plans": true`, and each period's answer carries `plans`, twelve plans
  Aries to Pisces. Node, Python, Dart and Java take it beside `baseline`; a brief answer keeps it.
- The three messages live in a new namespace, `sdk.rashifal`, in English, Nepali and Hindi. Hindi gains
  `sdk.reason` whole, so the gochar's sentences read in Hindi instead of English. The Nepali and Hindi
  text is unreviewed (Q42) and ships marked draft: `ne-Deva-NP` drafts `sdk.rashifal`, and `hi-Deva-IN`
  drafts `sdk.rashifal` and `sdk.reason`.

**Hindi and Sanskrit composed text, as drafts (SR-38).**
**Numbers:** none.
- `hi-Deva-IN` and `sa-Deva` carry `sdk.reason`, `sdk.condition`, `sdk.phala`, `sdk.reading`,
  `sdk.karaka`, `sdk.aspect`, `sdk.naming` and `sdk.day`, 107 messages each, written by hand from the
  English and Nepali and marked draft until Q42's reviewers sign them. A Hindi reading said its sentences
  in English around Hindi names ("गुरु in the 5th house") and now says "गुरु पंचम भाव में"; Sanskrit says
  "गुरुः पञ्चमे भावे". `sa-Latn` derives all eight from `sa-Deva`, marks and all ("Guruḥ pañcame bhāve"),
  and opens a day's sentence with a capital.
- `almanac.sentences` answers `hi-Deva-IN`, `sa-Deva` and `sa-Latn` with `draft: true` where it refused
  them on `locale`. A locale loaded without `sdk.day` is still refused, and the message no longer names
  Q42.
- The bundled locales grow: `hi-Deva-IN` to 127,163 bytes, `sa-Deva` to 96,364, `sa-Latn` to 75,565.

**A clock on the minute reads that minute (SR-77).**
**Numbers:** `civil_of` and `time().civil_of` move a reading by at most four of the Julian day's last bits
(about 0.19 ms in the present era) when it lies that close to a whole second, onto the second. No
computed instant moves.
- An `f64` Julian day is exact to about 40 µs now, so an instant computed as 02:30:00 often lands
  microseconds short, and `civil_of` rounded the day's fraction to the microsecond and kept them:
  02:29:59.999 98, whose truncated seconds read 02:29. A reading within four last bits of a whole second
  is now that second; anything farther keeps its microseconds, so a civil time resolved and read back is
  unchanged. Every minute of three days near both ends of the range, at three offsets, reads as itself.
  `intl`'s own clock already rounded to the millisecond and is unchanged.

**A duration in more than one unit (SR-78).**
**Numbers:** none.
- `:duration` takes `round=<unit>`, which rounds the whole length to a unit before splitting it so the
  last part is whole and a remainder carries (59.6 minutes is an hour), and `list=unit`, which joins the
  parts with the locale's new `unit` list pattern, CLDR's for a measure in several units: ", " in English
  and Nepali, "और" in Hindi, "तथा" in Sanskrit. `list=and`, the prose pattern, stays the default.
- Every locale ships `sdk.calendar.duration.hoursMinutes`, `hoursMinutesSeconds` and `daysHours`, each
  over `$seconds`, with typed accessors in every binding: "11 hours, 3 minutes", "११ घंटे और ३ मिनट".

**`sa-Latn` writes its dates in Sanskrit (SR-79, SR-80).**
**Numbers:** none.
- `derive` transliterates `sa-Deva`'s `sdk.calendar` into `sa-Latn` beside the entities: each run of
  Devanagari in a message in IAST and the syntax kept, the names (weekdays, months) capitalised, and the
  namespace still marked draft. A Latin-script Sanskrit date read "Sunday" from the English fallback and
  now reads `Ravivāsaraḥ`. A test holds every shipped locale to its own weekday and month names, parts of
  the day, full dates in both calendars and twelve-hour clock, with no Latin letter in a Devanagari one.

**The vakya Moon, tithi and nakshatra: the `tamil-vakya` profile (C1290–C1297).**
**Numbers:** none for an existing profile. `tamil-vakya` and `Siddhanta::Vakya` are new; the vakya
calendar's Kali-day offset is now the shared `vakya::KALI_DAY_JD`, the same day.
- `teistro_siddhanta::vakya` computes the *Vakyakarana*'s true Sun (I.4–5, with its ten-day deductions)
  and true Moon (I.9–14, the 248 candravakyas of Appendix II and the khandas 12,372, 3,031 and 248) in
  whole arithmetic, the almanac makers' manyadi on the Moon (`almanac_moon`, from the edition's
  introduction), and a Kali day's tithi and nakshatra ends as nadis after sunrise (`tithi_ends`,
  `nakshatra_ends`). The edition's Examples 2 and 3 are tests; vakya 148 is the sentence's 27′, not the
  printed 17′, as the edition's own check rule needs (C1290).
- The `tamil-vakya` profile opens the `SURYA_SIDDHANTA` entry under `Siddhanta::Vakya`: the Sun and Moon
  are the vakya ones (`VakyaSky`, reckoned from the sunrise at Chennai, C1294), everything else the Surya
  Siddhanta's, so the panchanga and the festival rules read the vakya tithi and nakshatra.
- Measured against 127 printed ends of the *Manonmani Vilasam* suddha vakya panchangam (1956, 1998,
  2015): within 9.7 vinadis, rms 2.9, held at 12 (C1295); one print slip (C1291). Vinayakar Chaturthi
  2023 at Chennai is 18 September under `tamil-vakya`, as Tamil Nadu declared, and 19 September by the
  modern sky (C1296). The planets and Rahu by vakya are not built (C1297). `docs/calendars/vakya.md`.

**Sanskrit numbers and amounts in words, drafted (SR-49).**
**Numbers:** none changed. Nepali, Hindi and English spell as before; Sanskrit, refused until now, is new.
- `intl.inWords` spells Sanskrit in `sa-Deva`, and in `sa-Latn` transliterated into IAST, where it was
  refused. CLDR 48 has no Sanskrit rules, so the SDK drafts them in RBNF's own syntax in the hand-kept
  `crates/intl/drafts/rbnf/sa.txt`, from M. R. Kale's *A Higher Sanskrit Grammar* §§159–161 and
  W. D. Whitney's *Sanskrit Grammar* §§475–486; `cargo xtask gen intl` writes them to
  `crates/intl/src/words/drafted.rs` and `check-intl` holds them. A number is one compound by
  *adhika*, as Kale's 1892 (द्वानवत्यधिकाष्टशताधिकसहस्रम्), in the Indian grouping's *śata*, *sahasra*,
  *lakṣa* and *koṭi*, crores counted past 99 (Whitney §475 d), so every `i64` is spelt.
- Sanskrit's currency words (`sdk.amount` in `sa-Deva`: रूप्यकम्, पैसा, च, मात्रम्) are marked `draft`, and
  `sa-Latn` now derives `sdk.amount` from `sa-Deva`, still marked.
- The answer carries `isDraft` in Rust and every binding (Node, Python, Dart, Java): true for the drafted
  Sanskrit words and for a unit word from a namespace its locale marks draft. `rules` reads
  `draft/sa/spellout-cardinal` (with `/iast` in `sa-Latn`).
- A language whose words count only in the Indian grouping (Nepali, Hindi, Sanskrit) takes it when the
  request leaves the grouping out, whatever its locale's figures use.
- The forms chosen where the grammar allows two wait on the consumer's reviewer: C1310 to C1319
  (`docs/03-design/amounts-in-words.md` §5).

**Assam's solar calendar, and Kerala's held to its gazette (SR-15).**
**Numbers:** none for any existing calendar: `MALAYALAM_SOLAR`'s table and every other table are unchanged. `calendar.ASSAM_SOLAR` (id 15) and `era.BHASKARABDA` (id 11) are new.
- `calendar.ASSAM_SOLAR` is Assam's civil solar calendar: Bengal's rule (the civil day after the
  sankranti's) over the Surya Siddhanta's Sun, the text's, at Guwahati on IST, years from Bohag (Mesha)
  in the Bhaskarabda (CE − 593). It meets all 27 month beginnings the Government of Assam's lists of
  holidays for 2023 and 2025 print in Bhaskarabda dates; the same rule over the drik Sun meets 16
  (C1300). The gazette's three rows nearest midnight fall after IST midnight on the SDK's own text
  (C1302). `regional_solar::Sky` names the Sun a regional table is computed over; the other four stay
  drik. Month names in en-Latn (the gazette's spellings: Bohag to Chot) and, as the months' Sanskrit
  names, in ne-Deva-NP, hi-Deva-IN and sa-Deva; the era is named in en-Latn and ne-Deva-NP.
- `MALAYALAM_SOLAR` is held to the Kerala Gazette's holiday notifications for 2021 to 2026: 73 printed
  Malayalam Era dates pin 61 month beginnings and the calendar gives all 61, Medam by the Malabar rule
  in every year (C764 closed). The *Rashtriya Panchang*'s Simha 2023 (18 August) is its slip; the
  gazette prints the 17th, the SDK's day. Over the Surya Siddhanta's Sun the same rule misses 22 of the 61 months, which pins the gazette to the modern Sun.
- Vishu, the first civil day whose sunrise follows the Mesha sankranti, meets the gazette's six years
  (`crates/ephemeris-builtin/tests/vishu.rs`) but ships as no festival rule: the rule language keeps the
  Sun's entry by its civil day (C1301). No Kerala or Assam holiday pack is built (C1303, C1304).
- Cruxes C1300 to C1309 record what stays open; C765 is closed for Assam's civil calendar.

**Every published crate builds from its own package (SR-81).**
**Numbers:** none. No computation changed; the locale bundles are built from the same sources.
- The SDK's locale sources moved from `i18n/` to `crates/intl/i18n/`, inside `teistro-intl`, which ships
  them; `teistro_intl::sdk_root()` names them there. `teistro`'s build script compiled them from
  `../../i18n`, which no package carries, so a build from the published crates failed.
- `teistro-ffi`'s build script reads the commit from `.cargo_vcs_info.json` when built from its package,
  and runs git only in a checkout.
- Every internal dependency carries the workspace's version beside its path (`=1.0.0-rc.1`), which
  `cargo package` requires; `check-versions` holds them and `cargo xtask version` moves them.
- `cargo xtask check-packages` (verify) packages the crates `teistro` and `teistro-ffi` reach, unpacks
  them outside the repository and builds them from there alone.

**Mithila's star planets are the text's four steps (C1227).**
**Numbers:** none. No computation changed; `mithila-makaranda` keeps `SuryaPlanets::TEXT`.
- The Makaranda's three steps for Mars to Saturn are the text's four folded: its manda tables print the
  text's equation at the anomaly moved by half of itself (Balachandra Rao, Rupa and Venugopal, *Gaṇita
  Bhāratī* 35, 2013), which is the text's second and third steps in one. Their Mars table is the SDK's
  third-step equation to 0.001′ (`teistro-siddhanta` `equation` tests), so no separate planet mode is
  built.
- The Vishwavidyalaya Panchang's Mars, Mercury, Jupiter, Venus and Saturn on the five Thursdays of its
  2022-23 pages read (14, 21, 28 July, 27 October, 3 November 2022) are the profile's within 1.35′ at the
  print's local apparent midnight. The days between are the print's own filling, within 4.3′, but for
  Mercury on 25 to 27 July, printed a degree low (C1280, C1281; `crates/siddhanta/tests/mithila.rs`).

**Mithila's festival days: the `MITHILA` pack.**
**Numbers:** none for any existing pack. `MITHILA` is new; a `FollowingRule` may now count back.
- The `MITHILA` pack (`FestivalPack::Mithila`, `FestivalRule::mithila`, `FollowingRule::mithila`,
  `DatedRule::mithila`) keeps the days the Vishwavidyalaya Panchang (KSDSU Darbhanga) gives by its own
  rules, each citing the print's page. Jitiya falls on the dark 8th held at pradosha: the earlier day
  only when it alone holds it, the later on a tie or when neither does. Othgan is the day before.
  Mauna Panchami begins Madhushravani, which ends on Shravana's bright 3rd. Chaurchan is the evening
  4th. Sama-Chakeva runs from the day after Chhath to Kartika's full moon at pradosha. Vidyapati's
  day is Kartika's bright 13th, and Jur Sital the day after the Sun enters Mesha. Over
  `mithila-makaranda` at the print's place, all 14 dated days of its 2022-23 and 2009-10 editions agree
  (`crates/sdk/tests/mithila.rs`). Named after another pack, it replaces that pack's rules of the same
  key: the committee's udaya `JITIYA` still gives 18 September 2022, and `MITHILA` the print's 17th.
- `FollowingRule.days` and `Decided::After.days` are signed (`i8`, at most 15 either way), and
  `FollowingRule::reach` gives the count either way.
- Names in en-Latn, ne-Deva-NP and hi-Deva-IN.
- The print's clock is local apparent time, its sunrise 12 hours less half the day (C1229 a, closed).
  Its four printed ingresses are now tests of the Makaranda's Sun and the bhujantara sunrise
  (`crates/siddhanta/tests/mithila.rs`). Each falls on its printed day, the model within 15 minutes
  (+6.2, +14.0, +11.9, −10.2).
- Cruxes C1230 to C1232 record what waits: a night Mesha ingress's civil day, Madhushravani in an
  adhika Shravana, and Kojagara at pradosha or nishitha (`03-design/makaranda.md` §8).

**Maharashtra's public holidays (SR-03, the first state set).**
**Numbers:** none: a new pack, and the catalogue's `tradition` gains a member; every other pack answers as it did.
- The pack `INDIA_MAHARASHTRA` (`FestivalPack::IndiaMaharashtra`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_maharashtra`) holds the General Administration Department's yearly list under s. 25 of the
  Negotiable Instruments Act, Bhaubeej from its own notification, and the bank-only 1 April. Every reckoned day reuses
  a shipped rule, and a day the central list also holds is `INDIA_CENTRAL`'s rule, kept in `["IN", "MAHARASHTRA"]`
  (`03-design/maharashtra-holidays.md`).
- The four days set by the moon ship as each notification prints them, marked `MOON_SIGHTING`; the Parsi New Year
  (Shahenshahi) ships as printed. `tradition.ZOROASTRIAN` is new, and `CHHATRAPATI_SHIVAJI_JAYANTI`,
  `AMBEDKAR_JAYANTI`, `MAHARASHTRA_DAY` and `BANK_ACCOUNTS_CLOSING` are named in en-Latn, ne-Deva-NP and hi-Deva-IN.
- `festival-measured.md` §10 holds it at Mumbai to seven years of notifications (2020 and 2022 to 2024 at rank 1,
  2021, 2025 and 2026 from press lists): 75 of 80 reckoned rows meet the print. The five that part are named, none
  fitted: Diwali Amavasya 2024 and 2025 (C1240), Bali Pratipada 2020 (C1241), Dasara 2022 (C855) and Mahavir Jayanti
  2023 (C1242). The state's list sides with the shipped rules against the central list on Holi (C854) and on Diwali
  2024 (C856). C1243 and C1244 record the Parsi calendar and the years still to read at rank 1.

**West Bengal's public holidays (SR-03, the second state set).**
**Numbers:** none for any existing pack: a new pack, and the shared state-list helpers `INDIA_MAHARASHTRA` now reads
through give its rules as before.
- The pack `INDIA_WEST_BENGAL` (`FestivalPack::IndiaWestBengal`, `FestivalRule`, `FollowingRule`, `DatedRule` and
  `PublishedSet::india_west_bengal`) holds the Finance (Audit) Department's yearly Lists I to III and the occasions
  its note names as falling on a Sunday, from eight notifications, 2019 to 2026. A day the central list also holds is
  `INDIA_CENTRAL`'s rule, kept in `["IN", "WEST_BENGAL"]`; Rakhi Bandhan, Janmastami and Bhratridwitiya are
  *Dharmasindhu*'s, and Saraswati Puja, Rathayatra, Mahalaya, the Puja's Saptami and Ashtami, Lakshmi Puja and Chhat
  Puja are the Nepal panchanga's (`03-design/west-bengal-holidays.md`).
- Bengal's own days are new rules: Dol on Phalguna's full moon at sunrise, Kali Puja on the new moon at nishitha (the
  later day only when it alone holds it), the Puja's Navami at sunrise, and Harichand Thakur's birthday on the tithi
  the notice names. Holi is the day after Dol; the Puja's Chaturthi, Panchami and Shashthi are the three days before
  its Saptami and its Dasami the day after its Navami, as the notices count them. Bengali New Year, Tagore's
  birthday and Viswakarma Puja are days of the Bengal solar calendar.
- The five days set by the moon ship as printed, marked `MOON_SIGHTING`, Muharram 2021 on the day an order declared;
  the days added around a festival and the sectional days of a year or a few ship as printed, unmarked.
- Names in en-Latn, ne-Deva-NP and hi-Deva-IN for the fourteen new keys.
- `festival-measured.md` §11 holds it at Kolkata: 206 of the 215 rows beside the twelve every-year dates meet the
  print. The nine that part are named, none fitted: the Navami and Dasami 2024 (C1270), Lakshmi Puja 2021 (C1271),
  Saraswati Puja 2025 (C1272), Chhat Puja 2025 (C1273), Harichand Thakur 2024 (C1274), Janmastami 2022 and 2025
  (C1275) and Mahavir Jayanti 2023 (C1277). C1276, C1278 and C1279 record the panjika's school, which the built-in
  ephemeris cannot test, the panjika citation for Dol and Kali Puja, and the copies read.
- The Dart binding's `FestivalPack` enum ends its `mithila` member with a comma, not a semicolon, so the members
  after it parse.

**Brief and full answers (A2-2).**
**Numbers:** none: an answer at `full`, the default everywhere but the agent server, is the same bytes.
- Every record answers at a detail, `brief` or `full` (`teistro::records::Detail`, `Record::answer_at`,
  `Record::brief_of`, `Answered::envelope`). Each record declares what its brief keeps beside its entry,
  an explicit list of field paths (`Brief::Keeps`) or the whole value; a brief keeps each field's own
  value unchanged, its provenance keeps the profile, confidence, fallbacks, warnings and the answer key,
  and its envelope says `detail: "brief"` (`03-design/result-detail.md`).
- The agent server's record tools take `detail` and answer **brief** when a call names none; `--answers
  full` or `Server::with_answers` changes that. Each tool's `outputSchema` is narrowed so that both
  details hold to it.
- `cargo xtask detail-tokens` writes `result-detail-measured.md`, each record's example answered at both
  details and counted in tokens, held by `check-detail-tokens` with every brief's paths held to its
  answer schema.
- **Any record by name in every binding, brief, full or masked.** `ts_record_answer` answers any record
  entry point as the agent server's envelope, at `TS_DETAIL_FULL` (0, a zeroed call's) or `TS_DETAIL_BRIEF`.
  Node's `ctx.record(name, request, { detail, fields })`, Python's `ctx.record(name, request, detail=,
  fields=)`, Dart's `ctx.record(Records.calendarConvert(request), detail:, fields:)` and Java's
  `ctx.record(Requests.CALENDAR_CONVERT, request, Detail.BRIEF)` type the request by the record's name from
  generated tables (`RecordRequests`, `RecordCalls`, `Records`, `Requests`'s `RecordOf` constants), so a
  request of another record's fails to compile. The wasm module reaches it through the Node layer.
- **A caller's own field mask** (`Record::fields`, `Record::answer_fields`, `Record::fields_of`, `Fields`;
  the agent server's `fields` argument; `fields` in every binding): the paths of the full answer to keep,
  each checked against the record's answer schema and refused by its place (`fields[1]`) when the answer has
  no such field. A mask selects from the full answer, never a brief one, so naming both is refused (C1260);
  the envelope then carries `fields` and the brief provenance. A build without the answer schemas (the C
  library's `fields` feature, which the wasm module leaves out) refuses a mask as `CAPABILITY`.
- Python's generated `ctypes` layer types a nullable text parameter `Optional[str]` and passes `None` as
  its null.

**A chart asked by zone.**
**Numbers:** none for a chart asked by an offset: its document and content hash are byte for byte what they were;
its provenance gains `time.clock`, `MANUAL`.
- `chart.found` and every binding's chart call take `zone` in place of `utcOffsetSeconds`, and Rust's
  `ChartRequest::in_zone`; giving both is refused naming `zone`. Each birth is founded on the offset the zone had
  then, so a Kathmandu batch reads 1985 on +05:30 and today on +05:45 (SR-10, `03-design/time-and-timezone.md`
  §3.4, C1210, C1211).
- Every reader of the civil clock reads the chart's own: its civil day, the Shadbala's, the almanac section, the KP
  day lord, the dossier's time, rectification, Davison charts and the annual and monthly charts.
- A chart on a zone carries the reading as `foundation.clock`; at the boundary each chart's offset is the cast column
  `utc_offset_seconds`, a chart's `utcOffsetSeconds` in every binding.
- `ChartRequest::offset()` is `ChartRequest::clock()`, a `DayClock`; `varsha` and `masa_pravesha` take
  `impl Into<DayClock>` and `davisons` a `&dyn LocalClock`.

**Every request with a clock asked by zone.**
**Numbers:** none for a request asked by an offset: its answer and input hash are byte for byte what they were; a
rashifal and a rectification's provenance gains `time.clock`, `MANUAL`.
- A sankalpa, `almanac.ashauch`, `household`, `deathTime`, `firstYear`, `pakshi`, a rashifal period, a mundane chart,
  a rectification, a research study's births and a matching or synastry partner take `zone` in place of
  `utcOffsetSeconds`; giving both is refused naming `zone`. Each instant is read at the zone's offset then, so a
  Kathmandu study counts 1985's births on +05:30 and today's on +05:45 (SR-10, `03-design/time-and-timezone.md`
  §3.4, C1250, C1251).
- Rust: `SankalpaRequest`, `AshauchQuery`, `HouseholdQuery`, `DeathTimeQuery`, `FirstYearQuery` and `PakshiRequest`
  hold a `clock: DayClock` in place of `offset`; `RashifalRequest::clock()` replaces `offset()`;
  `RashifalRequest::between`, `day`, the rectification calls and `found`/`found_many` take `impl Into<DayClock>`;
  `Partner` and `Birth` gain `zone` and `in_zone`, `Partner::utc_offset` is an `Option`, and neither is `Copy`.
- A Davison of a partner by zone fixes the partner to its offset first (`Partner::fixed`); `davison` refuses a
  partner still on a zone.
- Node, Python and Dart take `zone` on each of these calls and records; Java takes a `ZoneSpec` overload of
  `sankalpa`, `ashauch`, `household`, `deathTime`, `firstYear`, `pakshi`, `mundane`, `sentences`, `next` and
  `disagreements`, `RashifalRequest.of(.., ZoneSpec)` and `withZone`, `ResearchBirth.inZone`, and a partner's
  `zone` through its request. Parity line `requests-in-zone`.

**The almanac's range requests asked by zone.**
**Numbers:** none for a request asked by an offset: its answer and input hash are byte for byte what they were.
- `sentences`, `next`, `elect`, `people` (the day and each birth), `anniversaries`, `observance`,
  `publishedReasons` (the request and each place), `festivalCalendar`, `disagreements`, and Rust's
  `festivals_with_days` and `muhurta_with_days` take `zone` in place of `utcOffsetSeconds`; giving both is refused
  naming `zone`. The days are read on the zone each; what reckons on one offset reckons on the first day's noon; a
  search across a clock change is refused (SR-10, `03-design/time-and-timezone.md` §3.4, C1252).
- Rust: the request types hold `clock: DayClock` in place of `offset` (`ReckonedPlace` and `Person` too);
  `published_reasons`, `festival_calendar`, `disagreements`, `festival_disagreements`, `festivals_with_days` and
  `muhurta_with_days` take `impl Into<DayClock>`; `DayClock::offset` gives back a stated offset.
- Node, Python and Dart take `zone` on each of these calls; Python's `ReckonedPlace` and Dart's gain `zone`, their
  offset now optional.

**What would settle each uncomputed dasha.**
**Numbers:** none: a documentation column.
- `dasha-coverage-measured.md` names, for each of the 8 catalogued dashas this build does not compute,
  the source that would settle it: Sanjay Rath's *Upadesa Sutras* translation for `SUDASA` and `VARNADA`,
  Sareen's *Pancha Swara* for `PANCHASWARA`, and, for the tithi, yoga and karana seeds and
  `VARSHA_NARAYANA`, that no classical text is known (SR-43).

**The Tamil vakya calendar.**
**Numbers:** none move; `calendar.TAMIL_VAKYA` (id 14) is new, and `TAMIL_SOLAR` keeps its drik months.
- `Calendar::TamilVakya`, the months the Tamil vakya almanacs print: the *Vakyakarana*'s Sun (its Kali year rule
  and sankranti vakyas, I.2–4), a month beginning that day when the sankranti falls within the vakya daytime
  (thirty nadis less the cara of III.7–8 for a shadow of 2¼ angulas, the precession of III.1 unreflected), the
  next day otherwise; Saka years from Chittirai over `TAMIL_SOLAR`'s span. It agrees with every one of 496
  printed months (the *Manonmani Vilasam* almanac, 1947 to 1962 and 1997 to 2021, and the Koviloor almanac of
  1978), of which the drik calendar misses 89 (A2-9, `calendars/regional-solar.md`, C1200 to C1208).
- `teistro_siddhanta::vakya`: the *Vakyakarana*'s solar arithmetic in exact quarter-vinadis (`mesha_sankranti`,
  `sankranti`, `SANKRANTI_VAKYAS`, `KaliMoment`), its precession, cara and daytime (`precession_degrees`,
  `cara_vinadis`, `day_length_vinadis`, `Palabha`).

**Mithila's almanacs: the Makaranda.**
**Numbers:** none for any existing profile. `mithila-makaranda` is new.
- The `mithila-makaranda` profile computes on the Surya Siddhanta under `SuryaBija::MAKARANDA` (`Bija::MAKARANDA`: the Moon's apsis −4, its node +4, Mercury +16, Jupiter −8, Venus −12, Saturn +12, read from the *Makarandasarini*'s own tables). Its day begins at the text's sunrise moved by the bhujantara, the new `SuryaSunrise::BHUJANTARA` (`SuryaSiddhanta::bhujantara_days`, `SiddhantaProvider::with_bhujantara`). Over 162 printed days of Darbhanga's *Vishwavidyalaya Panchang*, 1980 to 2022, its tithi ends are +0.1 ± 6.4 minutes and its nakshatra ends −0.7 ± 4.1. Every sunrise nakshatra and all but one sunrise tithi agree (SR-16, A2-8, `03-design/makaranda.md`, C1220 to C1229).

**The Gaudiya festivals, and Janmashtami's Vaishnava rule.**
**Numbers:** `INDIA_CENTRAL`'s `JANMASHTAMI` day moves only in a year the 8th holds no sunrise, or two with
Rohini at the later midnight only (none of 2021 to 2027); its parana is the text's one reading, the end of
the 8th and Rohini, where it carried *Dharmasindhu*'s two, and its `meta.fast` is HBV's. Every other pack's
days are unchanged; `GAUDIYA`'s answer gains the five festivals.
- The `GAUDIYA` pack gains `JANMASHTAMI_VAISHNAVA`, `RAMA_NAVAMI_VAISHNAVA` and `NRISIMHA_CHATURDASHI` after
  *Hari Bhakti Vilasa* (14.249–261, 15.358–402), and `RADHASHTAMI_VAISHNAVA` and `GAURA_PURNIMA` as a published
  Gaudiya calendar keeps them (a convention): each read at sunrise and left when the tithi before pierces it,
  `FestivalRule::hari_bhakti_vilasa` (SR-17, `03-design/festival-rules.md` §8.10, C1120 to C1123). The
  Smarta's `JANMASHTAMI` stays `DHARMASINDHU`'s.
- Their fasts, and `EKADASHI_GAUDIYA`'s (HBV 12.94–98), in `meta.fast`; Gaura Purnima's is broken at moonrise, and Radhashtami's "till noon" is the one meal at
  midday, `EKABHAKTA`.
- `INDIA_CENTRAL`'s Janmashtami, which the notices mark Vaishnava, is the text's Vaishnava rule in place of the
  fitted sunrise rule (C851), and `festival-measured.md` §1 holds the lists' Vaishnava day to it.

**Muhurta Chintamani's house, shop and marriage rites.**
**Numbers:** none: new activities and a new clause, and no shipped rite reads the clause.
- Five activities, named in every binding and in a muhurta request's `rules`: `CHINTAMANI_GRIHARAMBHA`
  (beginning a house, Nepal's foundation, shilanyas), `CHINTAMANI_BHUMI_PUJA`, `CHINTAMANI_VASTU_SHANTI`,
  `CHINTAMANI_VIPANI` (opening a shop) and `CHINTAMANI_VIVAHA`, each from its verse (Vastu-prakarana XII
  vv. 13–18, Grihapravesha-prakarana XIII v. 3, Nakshatra-prakarana II v. 17, Vivaha-prakarana VI vv. 13
  and 55, with ch. I vv. 46–47's blackouts). They carry no general shuddhi (C1130) and nothing bars
  (SR-33, SR-34, C1131–C1134).
- The clause `VRISHA_VASTU { count, grade }`, the bull of the house: the day's star counted from the Sun's
  over the twenty-eight with Abhijit, best on the eleven good counts, read where `ActivityRules.vrishaVastu`
  is set (`vrisha_count`, `vrisha_grade`).
- `saait-measured.md` holds the new rites to the committee's VS 2083 foundation and shop days and the Surya
  Panchanga's VS 2082 lists, and the committee's marriages to both marriage rules (C206).

**A relative cost per entry point.**
**Numbers:** none: a measured page, and nothing it reads moves.
- `cargo xtask costs` prices every record's example (but `engine.*`) under callgrind, on its first call
  and on a call again, relative to a plain chart at Kathmandu (`docs/05-testing/costs.json`, rendered to
  `costs-measured.md`, SR-54). `check-costs` holds the page to the record and the record to the examples
  in fast-check; the benchmarks workflow re-measures every pull request and fails a relative cost that moved
  more than 10%.

**A birth's sensitivity to its recorded time.**
**Numbers:** none unless asked: a rectification without `sensitivity` answers and hashes as before.
- `ChartArea::sensitivity` and the rectification record's `sensitivity` member (`SensitivityRequest`,
  read at the C boundary through the chart's `rectification` section and by every binding): for one birth,
  the minutes earlier and later to the nearest change of the lagna's sign and pada, each varga's lagna,
  the Moon's pada, the dasha running at a reference instant and each bhava middle's sign, with the instant
  of each change to a hundredth of a second and what the fact becomes (A2-5, `03-design/rectification.md`,
  C1140–C1143). `Foundation::chalit_at` founds a chalit at another instant.
- The purifier's edge search is generic over any value that compares (`edges::runs`); its answers do not
  move.

**Mundane charts.**
**Numbers:** none: a new answer, and nothing it reads moves.
- `ChartArea::mundane` and `mundane_moment`, the record `chart.mundane` (`MundaneRequest`, an agent server
  tool), `ts_chart_mundane` at the C boundary (the `chart` family) and `chart.mundane` in every binding: the
  moment a new `MundaneKind` names (the Mesha and Makara sankrantis, the four tropical ingresses, the new or
  full moon or the syzygy before an ingress, a solar or lunar eclipse, the Jupiter–Saturn great conjunction,
  or an event on record with its source) found by the existing searches, and the chart cast there as the
  new `ChartKind::Mundane` (SR-45, `03-design/mundane-charts.md`, C1150–C1154).

**Relocation and astrocartography.**
**Numbers:** none: new answers, and nothing they read moves.
- `ChartArea::relocated` and `astrocartography`, the records `chart.relocated` and `chart.astrocartography`,
  `ts_chart_relocated` and `ts_chart_astrocartography` (the `western` family) and both in every binding: a
  chart's angles and cusps recast at up to 256 places, and each body's MC, IC, ASC and DSC lines as sampled
  polylines, in mundo or zodiacal, stopped and said at the polar limit, every point on its angle to 1e-6°
  (SR-47, `03-design/astrocartography.md`, C1155–C1157). `teistro_western::lines` draws them.

**Receipts, and a verify that answers a receipt again.**
**Numbers:** none: new answers, and nothing they read moves.
- `VerifyArea::issue` and `VerifyArea::receipt`, the records `verify.issue` and `verify.receipt` (agent server
  tools), `ts_verify_issue` and `ts_verify_receipt` at the C boundary and `verify.issue` and `verify.receipt`
  in every binding: a record's answer beside a receipt (`teistro.receipt/1`, `teistro::verify::Receipt`)
  naming the record, its canonical request, the settings snapshot, locale, packs, ephemeris, zone database,
  versions and output digest under a seal; and the receipt answered again under its own settings, `HELD`,
  `DIFFERS`, `NOT_RERUN` with why, or `BROKEN`, with every version that moved (SR-51,
  `03-design/receipts-and-datasets.md` §1, C1170–C1173).
- `Context::with_settings` and `SettingsSnapshot`: a context under another snapshot's settings over the same
  ephemeris, which the core now shares behind an `Arc`. A snapshot keeps its settings document as it was
  carried and is hashed over it, so settings another build wrote are `NOT_RERUN` naming the knob, never
  `BROKEN` (C1176).
- `Version` keeps a pre-release label (`pre`, `1.0.0-rc.1`) and orders by semantic-version precedence; a
  provenance's `sdk_version` now carries it. A release writes what it wrote before (C1177).

**Research datasets.**
**Numbers:** none: a new format.
- `teistro_research::dataset` (`teistro.dataset/1`): births rated by the Rodden Rating and studies each with
  a settings snapshot and the worst rating it admits, loaded with refusals that name the field, its JSON
  Schema generated into `crates/research/schema/dataset.schema.json`; `ResearchArea::dataset` runs a study
  under its own settings (SR-57, `03-design/receipts-and-datasets.md` §2, C1174–C1175).

**The sky view.**
**Numbers:** none: a new answer; the day's sky's refraction now runs through the same function at the same air, bit for bit.
- `AlmanacArea::sky_view`, the record `almanac.skyView` (`SkyViewRequest`, an agent server tool),
  `ts_almanac_sky_view` at the C boundary and `almanac.skyView` in every binding: at a place and an instant,
  each graha and each nakshatra's junction star topocentric, apparent and of date, its altitude airless and
  refracted under the air asked and its azimuth; the ecliptic with the ascendant and the descendant, and the
  horizon, as point lists at a step asked. Held to JPL Horizons; a classical astronomy is refused
  (SR-58's sky view, `03-design/sky-view.md`, C1180–C1186).

**The finders.**
**Numbers:** none: three new answers, and nothing they read moves.
- `AlmanacArea::elect`, the record `almanac.elect` (`ElectRequest`), `ts_almanac_elect` (the `muhurta` family) and
  `almanac.elect` in every binding: the muhurta search asked on its own, each window ranked with the clauses for
  it and against it (A2-1, `03-design/election-search.md`, C1160).
- `AlmanacArea::observance`, the record `almanac.observance` (`ObservanceRequest`), `ts_almanac_observance` (a
  nullable second context) and `almanac.observance` in every binding: one observance under up to 8 traditions,
  paired by overlapping tithi, each parting `RULE`, `SKY`, `RULE_AND_SKY` or `PUBLISHED` (A2-1, P1-10,
  `03-design/observance-finder.md`, C1161, C1162). Its agent tool compares: an `OTHER` tradition is reckoned
  under the context its `other` argument names.
- `AlmanacArea::people`, the record `almanac.people` (`PeopleRequest`), `ts_almanac_people` (the `chart` and
  `muhurta` families) and `almanac.people` in every binding: a day for up to 50 births, each one's running dasha,
  gochar, hits, tara and the Moon's house (A2-1, `03-design/people-digest.md`, C1163, C1164).
- Every record tool in the agent server may carry input examples; the three finders carry two or three each.

**The dossier in names, and its tokens.**
**Numbers:** none unless asked: a dossier without `names` is written and hashed as before.
- `DossierOptions::names` (`KEYS`, the default, or `LOCALE`) and `locale`, read by a chart request's `dossier`
  record, and `IntlArea::named_dossier`: a dossier written in a locale's names, each key the lexicon names with
  one text replaced in its rows, banners and headers kept (A2-7, `03-design/dossier.md` "Names", C1166). A
  `locale` with `KEYS` is refused (`dossier.locale`).
- `docs/03-design/dossier-tokens-measured.md`, generated by `cargo xtask dossier-tokens` and held by
  `check-dossier-tokens` in fast-check: the dossier's tokens in keys and in each shipped locale's names over the
  corpus, by a documented dependency-free approximation (C1165).

**Aayadi: a building's measure read by remainders.**
**Numbers:** none: a new answer, and nothing it reads moves.
- `AlmanacArea::aayadi`, the record `almanac.aayadi` (`AayadiRequest`, an agent server tool), `ts_aayadi` at
  the C boundary (the `muhurta` family) and `almanac.aayadi` in every binding: a length and a breadth read
  under *Mayamata* IX, *Manasara* IX, *Samarangana Sutradhara* XXVI or *Muhurta Chintamani* XII, each
  quantity the text names (aaya, vyaya, yoni, nakshatra, weekday, tithi, and the Chintamani's amsha, wealth,
  debt, yoga and age) with its measure, multiplier, divisor, remainder and member, Samarangana's vyaya kind,
  the owner's tara, and every clause the text judges as holding or not, never one verdict; what a text asks
  that the reckoning is not given is listed unjudged. `teistro_muhurta::aayadi::chintamani_area` runs
  *Muhurta Chintamani* XII v. 3 backwards. Catalogue kinds 160 `vastu_yoni` and 161 `vyaya_kind` in en-Latn,
  ne-Deva-NP and hi-Deva-IN (SR-35, `03-design/aayadi.md`, C1190 to C1199).

**The navatara chakra.**
**Numbers:** none: a new answer, and nothing it reads moves.
- `AlmanacArea::navatara(birth)`, the record `almanac.navatara` (`NavataraRequest`, an agent server tool),
  `ts_navatara` at the C boundary (the `muhurta` family) and `almanac.navatara` in every binding: a birth
  star's 27 stars in the count's order, each with its tara and round of nine, and the six special stars
  *Muhurta Chintamani* names at the 1st, 10th, 16th, 18th, 23rd and 25th, the new `SpecialStar`
  (SR-44, `03-design/navatara-chakra.md`, C1053).

**The Gowri panchangam.**
**Numbers:** none unless asked: a day without `gowri` answers and hashes as before.
- `AlmanacRequest::with_gowri`, `"gowri": true` in the JSON days request and `TS_PANCHANGA_GOWRI` (256)
  give each day `gowri`: eight Gowri of the daylight and eight of the night (the new kind `Gowri`), by the
  rule the Tamil almanacs' table follows, Visham by day the rahu kaala; the section `gowri` (42), read by
  every binding (SR-22, `03-design/gowri-panchangam.md`, C1052: a printed reading with no text).

**Muhurta Chintamani's yoga tables, and a day's ganda mula, gandanta and vinchudo.**
**Numbers:** Dwipushkar no longer fires in Anuradha: a Bhadra tithi on a Sunday, Tuesday or Saturday at
sunrise in Anuradha read Dwipushkar under `CLASSICAL` and now reads nothing, since no sign boundary cuts
Anuradha (C1050). Nothing else moves unless asked.
- `panchanga.muhurta_tables = MUHURTA_CHINTAMANI`: the text's full tables over every star of the day,
  Amrit Siddhi lost while its tithi runs, Sarvartha Siddhi, Guru and Ravi Pushya (new `MuhurtaYoga`
  members `GURU_PUSHYA`, `RAVI_PUSHYA`) and the pushkara yogas wherever their tithi and star overlap
  (`03-design/day-markers.md` §2). `omen::pushkara_of` is the verse's rule, a star a sign boundary cuts.
- `AlmanacRequest::with_markers`, `"markers": true` in the JSON days request and `TS_PANCHANGA_MARKERS`
  (128) at the C boundary give each day `markers`, the new kind `DayMarker`: `GANDA_MULA`, `GANDANTA`,
  `VINCHUDO`, written to the span section `markers` (41) and read by every binding (SR-21, C1051).

**A festival request moves the tabular Hijri calendar a day or two toward a sighting.**
**Numbers:** none unless asked: a request without `hijriOffset` answers and hashes as before.
- `hijriOffset` on the festival request (`FestivalRequest::with_hijri_offset`, `HijriOffset`), −2 to 2,
  in every binding's request and over MCP: each rule kept on a `HIJRI_TABULAR` date reads a day as the
  table reads the day `hijriOffset` days on, and a published set's day still lays over it. The answer's
  provenance names it as `festivals.hijriOffset`; past two days either way is `OUT_OF_RANGE` on
  `festivals.hijriOffset` (SR-14, `03-design/published-overrides.md` §7).

**The year's rulers.**
**Numbers:** none move. Each year `almanac.years` answers gains `rulers`, so the `years`
section's digest moves; a sankalpa's year carries none.
- The raja, the mantri and the lords of the crops, grain, prices, clouds, juices, dry goods
  and the army, each naming its texts (*Jyotirnibandha*, *Narada Samhita*, the southern
  nine) and read under every rule they give: the raja by sunrise, by the new moon or by
  Garga's midday, an ingress by its daylight or its weekday (SR-46, C1070–C1072,
  `03-design/year-rulers.md`). Typed in every binding.
- The office, its texts and each reading's rule are catalogue kinds 82 to 84
  (`year_office`, `ruler_text`, `ruler_day_rule`), written in full at the boundary
  (`year_office.RAJA`) and decoded to each binding's generated enum. `sdk.entity` names
  seven offices, two texts and four rules in English and Nepali, the Nepali from a patro
  printed in Nepal or the texts' own words, and Hindi and Sanskrit where a printed source
  gives them (`03-design/entity-names.md` §4d).

**A context crosses threads.**
**Numbers:** none.
- `Context` is `Send` (SR-71). `fork()` gives a context over the same ephemeris, cache and
  books with its own locale; `share()` gives a `SharedContext`, `Send + Sync` and `Clone`, whose
  `context()` makes one per worker. Nothing locks on one thread: a render and a month cost what
  they did (`03-design/rust-consumer-surface.md`, "A context across threads"; C1030).
- Teimeris builds from a plain checkout (SR-68), so the adapter's path dependency, a clone or a
  `git` dependency needs no staging step. Publishing stays held.
- The Teimeris Flutter example's lock is the one pub writes (SR-72): a fresh submodule update is
  clean, and `pub get` no longer rewrites a pre-release SDK floor.
- `teimeris-sys` refuses `wasm32-unknown-unknown` by name (SR-67) and points to `bindings/wasm`,
  which a browser reaches from JavaScript (C1031).

**The death-time check, the relation resolver, a household and the rite; four overlap rules corrected.**
**Numbers:** ashauch ends move in four overlaps, each read again on *Dharmasindhu* p. 306
(`03-design/ashauch.md` §11). Under `DHARMASINDHU` a father dying in the mother's period now
ends with hers (it kept his own ten days, which is the *Mitākṣarā*'s and *Nirṇayasindhu*'s
reading and stays `MITAKSHARA`'s, C957); a three-day period known in another's third night
ends with it (it gained two or three days); a ten-day period known in the days a last night
added keeps its own (it ended with them); and `fireGiver` keeps the one who lights the pyre
out of any earlier period. No other period moves.
- `almanac.deathTime` (SR-26): the panchaka, the nakshatra's feet and the pushkara yogas at a
  death and its burning, and the rites the *Dharmasindhu* ties to them with their clauses
  (`03-design/death-time.md`, C950–C954).
- `almanac.ashauchKin` (SR-27): a path in a family gives the relation an ashauch asks for and
  the degree the texts count (C955, C956, C961).
- `almanac.household` and `almanac.ashauchRite` (SR-28): several events and observers in one
  request, overlaps resolved in the order the news reached each observer; and whether a rite
  may go on during a period, with its clause (C957–C960).
- Six relations join `AshauchRelation` for the rows DS pp. 301–302 name: `MATERNAL_AUNT`,
  `PATERNAL_AUNT`, `MATERNAL_UNCLES_WIFE`, `SISTERS_SON`, `DAUGHTERS_SON`, `WIFES_BROTHER`.
  A last-night overlap answers `from`, and a running period carries `extendedFrom` and
  `extendedDays`, so a chain reads the added days.
- Every binding and MCP reach the four calls.

**A vrata's fast in the catalogue; the moonrise on the answer.**
**Numbers:** no day moves. The `input_hash` of a pack holding a fasted key moves (`meta.fast`),
`DHARMASINDHU`'s answers gain the Ashunya-shayana vrata, and a pack row's `unsourced` gains
`fast` where no text gives one.
- `meta.fast` on 36 keys, one reading a clause: kind, start and end, from *Dharmasindhu*, the
  *Nirnayasindhu* and Hemadri's *Vratakhanda*, with the new catalogue kind `fast_kind` named in
  `en-Latn` and `ne-Deva-NP` (SR-62, `03-design/festival-metadata.md` §6).
- An observance kept or broken at moonrise carries `moonrise`, the instant and the place
  (SR-60); `ASHUNYA_SHAYANA` joins `DHARMASINDHU`, kept and broken at moonrise (DS p. 44).

**What a text claims of the time, checked.**
**Numbers:** none.
- `sdk.verify().claims` in every binding and MCP (`verify.claims`, `ts_verify_claims`): the claims a text
  makes of the time ("today is Ekadashi", "the Moon is in Rohini", "आज सोमबार हो"), found through the
  lexicon, each `HELD`, `CONTRADICTED` with the member computed, or `UNREAD` with why (`QUESTION`,
  `NEGATED`, `OTHER_TIME`, `NOT_COMPUTED`, `AMBIGUOUS`), judged against `almanac.sankalpa` at the
  instant and the place and sealed with its provenance (A2-4, `03-design/lexicon.md` §3). The grammar is
  narrow on purpose and the page says what it does not read.

**The dates a text names.**
**Numbers:** none.
- `intl.dates` in every binding and MCP (`ts_intl_dates`): every Bikram Sambat and Gregorian date in a
  text in Nepali, English or Hindi, Devanagari or Latin digits, any listed spelling of a month, each span
  answered with every reading of it and a Bikram Sambat reading with its Gregorian day (SR-61,
  `03-design/lexicon.md` §2). Figures with no month name or era are read in both calendars; a lunar date
  (`शुक्ल`, `sudi`) is not read.

**A locale's names, and the members a text may name.**
**Numbers:** none.
- `intl.lexicon` and `intl.lookup` in every binding and MCP (`ts_intl_lexicon`, `ts_intl_lookup`): every
  catalogue member's names in a locale's chain with romanised forms, and every span of a text that may
  name a member with every member it may name, matched on one documented fold of spelling and script
  (A2-3, `03-design/lexicon.md`). Built once per context and locale.

**The birth paya by both methods; the grahas' classical doshas and tattva.**
**Numbers:** no chart value moves. The avakahada blob section gains two columns
(`paya_by_nakshatra`, `paya_by_house`), a chart document's `avakahada` two fields, and the
dossier's `AVAKAHADA` two rows; the catalogue gains kinds 90 (`paya`) and 91 (`tridosha`) and
`graha` moves to version 2.
- The avakahada carries the birth paya by the Moon's nakshatra and by the Moon's house
  counted from the lagna's sign, in every binding and in parity: the *Vishwavidyalaya
  Panchang* (Darbhanga, 2005–06) for both, and *Sangraha Shiromani* XIII v. 92 for the
  house verse (SR-32, `03-design/matching.md`, C1105–C1107). Disha and tatwa still wait (C300).
- `graha` gains `classical_doshas`, `classical_predominant_dosha` and `classical_tattva`
  from BPHS (1899 Gyan Press, Purvakhanda 2.10 and 2.13–2.20, ch. 3 in the usual numbering):
  a classical attribution, not health advice, with no invented weights (SR-48,
  `03-design/graha-classical-attributions.md`, C1108–C1110).

**Two charts say where they differ; a dossier drops what a policy names.**
**Numbers:** no chart value moves. A dossier's first line is now `# teistro dossier 3`, so every
dossier's text and hash move by that line; a dossier written under a policy also opens with
`DROPPED`.
- `chart.disagreements` in every binding, over MCP (an `other` context) and at the C boundary
  (`ts_chart_disagreements`): for two settings or two births, the lagna, each graha's sign,
  the Moon's nakshatra, the running dasha lords and the yogas held on one side only
  (SR-41, `03-design/chart-disagreements.md`, C1100–C1102).
- A dossier policy: `drop` names sections to leave out and `dropCategories` names rule
  categories (`MARANA`, say) to leave out of `RULES`. The dossier says what it dropped in a
  `DROPPED` section, so the hash moves with the policy (SR-40). Two new sections,
  `LONGEVITY` and `MARAKAS`, give a policy something to drop (C1103, C1104).

**The Vira Nirvana Samvat and a Jain festival pack (SR-59).**
**Numbers:** none move. A lunar year gains a field; the pack and the era are new.
- `teistro_calendar::vira_nirvana`: the Jain era read off the Kartikadi lunar year, VNS 2552 from
  22 October 2025. Its epoch (470 years before the Vikrama, or Hemachandra's 410) and its new year
  (Kartika Shukla Pratipada, or the nirvana day) are a `Reading`; `Panchanga::vira_nirvana` answers
  a day's year, and the catalogue gains the era `VIRA_NIRVANA`.
- Every lunar year carries `viraNirvana`, the year its Kartika opens, in every binding and every
  parity runner.
- The `JAIN` pack: Mahavir Jayanti, the nirvana and the new year, Paryushana and Samvatsari by both
  Shvetambara reckonings, Das Lakshana, both Ayambil Olis and the monthly parva tithis, each cited
  and naming its sect and gaccha as a community; a parva tithi is reckoned by Umasvati's rule.
  21 of 21 days printed for 2025 and 2026 agree (`03-design/vira-nirvana-and-jain-festivals.md`).

**A day in sentences; a polar sankranti answers.**
**Numbers:** only polar days move: a day above the polar circle under `NEAREST_EVENT` or
`CIVIL_MIDNIGHT` that the default month start refused now answers, and a `NEAREST_EVENT`
day's season is read from its civil date (C930). No other day moves.
- `almanac.sentences`, in every binding and over MCP: one day's facts as short sentences
  from templates, every value taken from the answer, in `en-Latn` and `ne-Deva-NP`
  (`draft` until Q42's reviewer signs). A locale without the templates is `UNSUPPORTED`
  on `locale`, and a fallback does not answer for it (`03-design/day-in-sentences.md`).

**A date or a time as text and parts; Hindi and Sanskrit calendar text, marked unreviewed.**
**Numbers:** none. Text moves: `hi-Deva-IN` and `sa-Deva` now answer `sdk.calendar` keys that fell back to English.
- `intl.time` and `intl.date` in every binding and MCP (`ts_intl_time`, `ts_intl_date`): the locale's pattern and parts of the day, as text and typed parts (SR-76).
- Hindi and Sanskrit `sdk.calendar` ship as drafts (SR-75), named in `_meta.json`'s new `draft`; a render says `isDraft`, `check-intl` refuses a draft that is not a whole namespace, and the render blob gains a `review` section.
- `:datetime style=full` writes its time through `long` instead of warning and using the built-in pattern.
- A strict locale may draft a namespace it holds whole (C987): `ne-Deva-NP` drafts `sdk.day`, and
  `almanac.sentences`' `draft` now reads the pack's own mark, so a reviewer's pack clears it.
- Dart's `almanac.anniversaries` takes the generated `AnniversariesRequest`, as Node, Python and Java do,
  in place of named parameters with untyped anniversaries.

**Anniversaries over a span of years, for many people in one call.**
**Numbers:** no day moves. An anniversary's sealed answer gains `dayRule`, so its digest
moves; a festival answer holding no anniversary does not.
- `almanac.anniversaries` answers 1 to 100 years for up to 1,000 people at one place, the
  span's days founded once (`03-design/anniversary-span.md`). Fifty people over ten years take 706 ms on
  a Mac in one call and 28.4 s in fifty.
- Every anniversary day, here and in `festivals`, carries `dayRule`: whether the tithi was
  `KSHAYA` or `VRIDDHI`, the window read, the clause that chose the day and its source.
- `AnniversaryKind::Event` keeps any event by the tithi at a stated window, sunrise by
  default. It is a convention, `anniversary.event`, since no text rules on it (C911).
- A caller's rules are held to limits, each refused as `LIMIT` by its field: 4,096 rules a
  request, 128 bytes a key, 32 guards a rule and 16 predicates a guard.
- `month_of` and `pair` no longer walk the days for each occurrence.

**A day's sky, on request (SR-63).**
**Numbers:** no day moves, and a request that does not ask pays nothing.
- `AlmanacRequest::with_sky`, `TS_PANCHANGA_SKY` with `sky_step_minutes` (the request's
  reserved field, so its size is unchanged) and `sky` in every binding and in
  `almanac.days` answer the Sun's and the Moon's paths at a stated step, their rises,
  transits and sets as exact points with their altitudes, and on the Moon's path her
  fraction lit, phase angle, waxing, bright limb and parallactic angle as the place sees
  them. A polar day says `ALWAYS_ABOVE` or `ALWAYS_BELOW` (`03-design/day-sky.md`).

**A short locale tag finds the locale it means.**
**Numbers:** none.
- `set_locale` and a context's `locale` choose by RFC 4647 lookup, `ne` finding `ne-Deva-NP`, and
  `intl.locale` names the one chosen; `intl.lookupLocale`, `ts_intl_lookup_locale` at the boundary,
  answers it and changes nothing. Rust's and Java's `set_locale` return it. A tag nothing loaded
  answers is still refused: there is no default, and `hi-Latn` does not become Devanagari (SR-64,
  C1011).

**A tithi says its number in the month.**
**Numbers:** none. The `tithi` catalogue kind is version 2.
- `month_number`, 1 to 30, joins the tithi's attributes beside `number`, 1 to 15 in the
  paksha, and every binding has `tithiMonthNumber` (SR-70).

**A day says the clock it was read on.**
**Numbers:** none. The digest's format is 1.1, so its bytes and seal move.
- Every binding's day answers `utcOffsetSeconds`: a new `days` column in the panchanga blob,
  the zone's offset at the day's opening, or the offset stated.
- `almanac.digest` takes `zone` in place of `utcOffsetSeconds`. Format 1.1 adds a `clock`
  section before the seal, and `ts_digest_day.utc_offset_seconds` reads it. The C reader still
  opens format 1.0, giving each day the summary's offset. `DigestRequest::offset` is now
  `clock`, a `DayClock`. C1010.

**The Nepali drik profile is named for what it is.**
**Numbers:** none. The settings and their hash do not move; `provenance.profile` and a context's
`profile` say `nepali-drik` where they said `nepali-default`, and so do the digest's and every
sealed answer's provenance bytes.
- `nepali-default` is `nepali-drik`, a modern drik reckoning and not Nepal's official calendar,
  which is `nepali-committee`. `nepali-default` stays an accepted alias, opening the same
  profile, in every binding, in a stored opening and in the MCP server, whose
  `settings.describe` lists a profile's `aliases`. `SHIPPED_PROFILES` lists ids, and
  `PROFILE_ALIASES` the older names (`03-design/settings-and-profiles.md` §3.2).

**Festival rules say what they are; India's central holidays ship; Fagu purnima joins.**
**Numbers:** no day moves. Every shipped pack's `input_hash` moves once, since each
rule now carries its values.
- Every rule of a shipped pack carries `meta`: kind, tradition, communities and regions,
  each from a named source (`03-design/festival-metadata.md`), with the new catalogue
  kinds `festival_kind` and `tradition`. A field no source gives stays unset.
- `INDIA_CENTRAL` meets 58 of the 63 reckoned rows of the memoranda. Five part and are
  named in `festival-measured.md` §9: Holi in 2023, 2026 and 2027, Dussehra in 2022 and
  Diwali in 2024 (C854 to C856). No rule was moved to meet them.
- `almanac.festivalPack` lists a pack's rules with their values and `unsourced`, the
  fields no source gives. A festival request's `only` keeps the days a filter admits.
- Java's generated `FestivalRequest` gains a leading `only` argument, which breaks a
  positional call. A feed's events now state their kind and tradition in `CATEGORIES`.
- The pack `INDIA_CENTRAL`: the Government of India's central holidays, held to seven
  years of its memoranda (`03-design/india-central-holidays.md`). Its four days set by
  the moon are carried as printed, marked `subjectTo: MOON_SIGHTING`, and are not
  reckoned.
- A published `ADD` takes `subjectTo` and `meta`, and replaces an added day of its key
  within a week, as a `SET` replaces a day.
- `FAGU_PURNIMA` ships in `NEPAL_PANCHANGA` on the Holika day, from the Ministry of Home
  Affairs' lists of 2082 and 2083.
**The zone database loads from a signed pack.** `time.loadZones` verifies a
`teistro.zones/1` pack against the caller's key and replaces the context's
database, so a clock change needs no SDK release; `cargo xtask zone-pack`
writes one from a tree `zic` compiled, and the embedded database stays the
fallback. The agent server takes `--zones`. `signed-packs` now also reaches
`teistro-core`, where the one signature check lives.
**Numbers:** none without a pack.

**An almanac answer says its clock.** `provenance.time.clock` states the
offset, its source, its era and the database on every almanac answer, and a
range can be asked by `zone`, each day then read on its own offset and
carrying `clock`. A range asked by a bare offset keeps its documents and day
hashes; its provenance gains the stamp. `ts_panchanga_request` gains
`zone_json`.
**Numbers:** none.

**A range's change points.** `almanac.changes` answers one sorted list of
every instant the tithi, nakshatra, yoga, karana, the Moon's or Sun's sign or
the vara changes in a range, in every binding and as an agent tool.
**Numbers:** none.
**The iCalendar feed merges a caller's events, and takes alarms, colours and a filter (SR-11).**
**Numbers:** none; a request naming none of it writes the bytes it wrote, but
for a control character in a name, which is dropped now as RFC 5545 requires.
- `almanac.festivalCalendar` takes `events`, the caller's own days and spans,
  each with a stable `UID` and merged in the day's order; one whose `UID` is a
  computed event's stands in its place.
- `only` keeps the events a selector selects, by form, rule, kind or
  tradition. `kinds` and `traditions` read a rule's catalogue fields, and a
  selector on a field no event carries is `UNSUPPORTED`, not an empty feed.
- `hints`, `alarm`, `categories` and `color` write `CATEGORIES`, a `VALARM`
  and RFC 7986's `COLOR`, refused unless it is a CSS3 name.
- A `UID` two events share and an empty `UID` or category are refused.

**A compact N-day digest, and a reader in C with no dependencies (SR-08).**
**Numbers:** none.
- `almanac.digest` writes the days from a date, 60 by default, as a `digest`
  blob: every limb and window, the Moon, the observances and their names,
  versioned, sealed by SHA-256, the same bytes on every platform.
- `bindings/c/digest` reads it with no allocation and no C library, so Swift
  and Kotlin call one reader; `03-design/digest-format.md` is the format.

**A wasm module that traps refuses as `INTERNAL`, and a host hears of it.**
**Numbers:** none.
- JavaScript: a panic inside the wasm module (which aborts on that target,
  so the C ABI cannot catch it) is refused as a `TeistroError` with status
  `INTERNAL`, code -10, as a caught panic is in every binding, and every
  later call is refused with it until the module is loaded again.
- `onInternalError(hook)` and `INTERNAL_CODE`, in the Node and wasm
  packages: a host's crash reporter hears of an `INTERNAL` refusal or a
  trap with the status, code, kind and SDK version, never the message.
- The same hook in Python (`on_internal_error`), Dart (`onInternalError`) and
  Java (`Teistro.onInternalError`), with the same report and an unsubscribe;
  a panic the C ABI caught is their only kind.

**The wasm package loads its modules when they are asked for.**
**Numbers:** none.
- `@teistro/sdk-wasm/lazy`: `loadCalendar()` loads the calendar module and
  `loadJyotish()` the full one, so a page can answer a calendar question
  without fetching the jyotish module. A module that cannot be fetched
  rejects saying why, and needs the page loaded again.
- `check-wasm` times each entry's first answer under Node and in Chrome.

**The agent server asks for a missing input rather than refusing it.**
**Numbers:** none; a client that takes no form is answered as before.
- `teistro-mcp`: a record tool refused for a field its request lacks (a
  birth's `instant`, a place's `latitudeDeg`) is answered, for a 2026-07-28
  client declaring form elicitation, as an `InputRequiredResult`: one form
  (`inputRequests["teistro.missing"]`) asking for every top-level field the
  refusal and the record's schema say is missing and a form can carry. The
  retry's `inputResponses` are laid into the request; a declined or
  cancelled form gets the refusal. Nothing is kept between the two requests.
- The tool list's one order, whatever order a program's tools were
  registered in, is held by a test, and so is a request's trace context
  (`traceparent`, `tracestate`, `baggage` in `_meta`) changing nothing: the
  SDK has no spans to join.

**Amounts in words (SR-49).**
**Numbers:** none move; this adds a call.
- `sdk.intl.inWords` (`ts_intl_in_words`, the `intl.inWords` agent tool, and
  Node, Python, Dart and Java) writes a number or an amount of money in words
  and in figures, by CLDR 48's rule-based number formats: Nepali, Hindi and
  English with the Indian grouping (hazar, lakh, crore, arab, kharab, and
  Nepali shankh), English with the international grouping too, Latin or
  Devanagari digits. An amount is a count of minor units or a decimal string,
  rounded half-up unless asked (`HALF_EVEN`, `EXACT`); its unit words are the
  locale's `sdk.amount.<CODE>` messages, NPR and INR shipped, any other
  currency one pack entry away. Sanskrit is refused as not yet reviewed
  (C803). `03-design/amounts-in-words.md`.

**Dates add and subtract, and the next day of a rule is found.**
**Numbers:** none. Two calls are new, and no existing answer changes.
- `calendar.add` and `calendar.between` add years, months and days to a
  date in its own calendar, and give the span between two dates counted
  as an age is counted. A day the target month lacks, such as a Bikram
  Sambat 32nd, is resolved by `Overflow`: `CONSTRAIN` (the default),
  `CARRY` or `REJECT` (`03-design/calendar-bikram-sambat.md` §11, C806).
- `almanac.next` finds the next day of an Ekadashi, Purnima, Amavasya,
  Sankranti or a festival request's rule after an instant at a place.
  It looks 400 days ahead by default, at most 3660, and gives `LIMIT` on
  `limitDays` when nothing falls in that span (`03-design/next-occurrence.md`,
  C807). The twelve sankrantis are `DatedRule::sankrantis()`, the same
  rules `NEPAL_PANCHANGA` has always carried.

**A day says where Bhadra dwells, names its panchaka, and gives the
Shiva vasa as a printed convention; Laxmi Puja has its sait window.**
**Numbers:** every settings hash moves, `panchanga` gaining the knobs
`panchaka_name` and `shiva_vasa`; every almanac answer's provenance
gains two `applied_conventions` entries under the root defaults. No
existing value moves.
- `Panchanga::bhadra_vasa`: Bhadra's loka by the Moon's sign while
  Vishti holds (*Muhurta Chintamani*, Shubhashubha-prakarana v. 45,
  C820), the new catalogue kind `bhadra_vasa`; a sign change splits it.
- The day's `named_panchaka`: the panchaka from its first instant to the
  Moon leaving Revati, named by the vara it began on, a printed
  convention chosen by `panchanga.panchaka_name` (C821).
- The day's `shiva_vasa`: (2t + 5) mod 7 over each tithi, the Surya
  Panchanga's table, a printed convention chosen by
  `panchanga.shiva_vasa` (C750, `03-design/printed-conventions.md`), the
  new catalogue kind `shiva_vasa`.
- Span sections 37 to 39 at the C boundary; every binding reads them.
- The Nepal festival pack's `LAKSHMI_PUJA` sait: the pradosha window
  from sunset, with no lagna (C824). The Vijaya Dashami tika is not
  shipped (C823).

## 1.0.0-rc.1

The first release candidate of 1.0.0, for the maintainer's review and the
astrologers'.
**Numbers:** none, against nothing: no earlier release exists, so no chart
computed with one can move. Each entry below says what moved between the
commits it was built across, measured as it was merged, and is kept as the
record of why a value is what it is. The conformance run against the pinned
corpus (`05-testing/CONFORMANCE.md`), the accuracy page (`ACCURACY.md`) and
the A/B against the baseline engine (`05-testing/ab-measured.md`) are this
release's measure.

**A rashifal's sky is a transit's, and the shim casts a prashna and
reads a rashifal as the baseline does.**
**Numbers:** a rashifal under a profile whose `gochar.transit_centre` is
not `AS_CHART` (`conformance-baseline`, and a translated snapshot) moves:
its transits are seen from that centre, as gochar, Sade Sati and the hit
list already were (C778); under `AS_CHART`, every shipped profile's
default but the conformance one, nothing moves. `@teistro/compat`'s
`prashna` and `rashifal` rows answer otherwise; no SDK default does.
- `rashifal` and `rashifalMany` found their transits where
  `gochar.transit_centre` puts them, and stamp the context's settings hash.
- `@teistro/compat`: `prashna` is cast on the snapshot's muhurta opening,
  from the Earth's centre with the true node (C800), under every reading
  of the baseline's prashna (`rules: 'BASELINE'`), not its timing, mook
  and score alone; `rashifal` with a `period` reports the baseline's event
  grahas for it (C360), and `READINGS.rashifal` holds both the clock and
  those grahas. `facts` reads `prashna` and `rashifal` answers, and the
  whole chart's graded and rashi drishti (`drishtiGrade`, `rashiDrishti`).

**A chart's aspects carry the sphuta drishti by degree and the rashi drishti by sign.**
**Numbers:** every chart document's hash moves; no computed value does.
`Aspects` gains `sphuta`, the seven casting grahas' aspect on every other
placed body in virupas (Sripati's rule after Raman, C45; BPHS ch. 26), and
`rashi`, the three signs each body's sign reaches by the rashi drishti. Both
were computed before and are now written, so a stored document gains two
arrays and hashes differently. A document written before them reads back
without them.
- Every binding reads them: Node `chart.sphutaDrishti` and
  `chart.rashiDrishti`, Python `chart.sphuta_drishti` and
  `chart.rashi_drishti`, Dart and Java alike; the blob carries them as
  sections 140 and 141, 56 and 27 rows a chart.
- The A/B bench compares the graded graha drishti and the rashi drishti
  with the baseline's, and adds a prashna and a rashifal family.

**Python's layer, remedies, research, the ephemeris kit, intl, the IDL
and the ephemeris port tested where their refusals and edges are.**
**Numbers:** none. Tests, one Python refusal's wording, and one remedy
condition answering undecided where it answered false.
- Python: a `masa_pravesha` residence with no `Observer` is refused as
  `masa_pravesha['place']['observer']`, not `varsha`'s, an argument the
  call never had.
- Remedies: a condition joining a graha with the lords of the second or
  seventh answers undecided (`None`) for a graha outside the nine, as the
  placement conditions do, rather than `false`.
- Intl, IDL and the ephemeris port tested at their refusals: malformed
  locale trees, migrations and patterns; every shape the boundary cannot
  describe; a scripted provider through each vtable slot, status and
  malformed call.
- Intl: a context value must be a letter, then letters, digits or `_`;
  `1st` or `a-b` generated enum members no binding could compile, and
  validation now refuses them. The generators, bundle reader, the IDL's
  C-API emitter variants and the ephemeris kit's corpus runs are tested
  over synthetic inputs.
- Documented: under the geocentric default an observer moves no position;
  only a topocentric frame reads it. The place still serves the houses
  and the lagna.

**An oracle for the Western and Hellenistic modules, and an aspect that
applies however fast it closes.**
**Numbers:** a Western aspect's and a synastry contact's `applying` moves
where a pair stands within a day's relative motion of exact: the orb
engine read the separation a day later, so a pair closing on an aspect it
would pass within the day read as separating, and one leaving it as
applying. It now reads the separation's rate at the instant. Over the 958
aspects immanuel lists between the corpus's births, the flag moves on 86:
69 involve the Moon (c001's Moon square Venus, 2.0° short of exact and
closing at 10.8° a day, is the first), 17 a pair of planets within 0.6°
of exact. Nothing else moves.
- `teistro_aspect::orb::hits` reads applying from the rate the shorter
  separation changes at, signed by which way round the arc runs; exact is
  neither applying nor separating.
- Two rank-3 witnesses are scored over the corpus's births, each fed its
  own recorded places so the doctrine is measured and not the ephemeris
  (`03-design/western-hellenistic-oracle.md`, C46): flatlib's terms,
  dignities, scores, sect and 21 parts in `crates/hellenistic/tests/flatlib.rs`,
  and immanuel's aspects, composites, progressions and solar returns in
  `crates/sdk/tests/immanuel.rs`. Each asks `conformance::carried` first
  and skips, naming the pinned corpus, until the corpus carries them.
  Cruxes C790 to C792.

**The composite and Davison rules re-grounded on published sources.**
**Numbers:** none. No rule changed, only what each rests on.
- C247 and C248 and `western-composites.md` rest on Townley's own article
  and interview and on Astrodienst's published documentation; each
  convention no source read settles (the turned lagna and cusps, the
  exactly opposite pair, the mean speed, the Davison longitude across the
  antimeridian) is marked the SDK's own decision, with its reasoning. The
  composite's generated docs in every binding cite C247 instead of a
  program.

**A cancellation's condition reaches every binding.**
**Numbers:** none. No settings or document hash moves: a rule is written
as before, and only the types the bindings build it with change.
- `teistro_rules::Cancellation`'s schema is derived by schemars (the
  condition flattened beside its `label`), not written by hand naming the
  label alone, so every binding's `Cancellation` carries its condition:
  Node `Condition & { label? }`, Python a `TypedDict` per condition with
  `label`, Dart and Java a `condition` beside the `label`, read from and
  written into the one object. Java's reader dropped the condition
  silently and no binding could write one. A `label` of null reads as
  none.
- The IDL reads a record laid flat (serde's `flatten`) as the definition
  whose variants it repeats, and refuses one it cannot place.
- `sdk.calendar.time.long12` and `numeric12` take `dayPeriod` as well as
  `meridiem` in every binding and in Rust: an engine pattern's accessor
  takes each engine parameter any locale's form reads, so the Nepali
  clock renders without a missing parameter.
- Dart's hand-kept requests (36 of `DART_FACADES`) compare and hash by
  the JSON they write rather than by identity, and a value's maps compare
  and hash by their entries however deep, as its lists already did.

**The Dart and Java layers held to what their own tests read.**
**Numbers:** none. Tests, and the Dart layer's equality.
- A Dart value equal to another hashes alike, however deep its lists
  (`VarshphalRows`, a dignity table): `hashCode` hashed a nested list by
  identity while `==` compared it member by member.
- A generated Dart request holding one the layer keeps by hand (a
  festival request, a varsha request) compares that part by the JSON it
  writes: two built alike were unequal, since the hand-kept one compares
  by identity.
- Dart and Java walk every message accessor against the locale engine,
  every catalogue member against the library's keys, every shipped rule
  and deep request example through the request types, and port the
  synastry, matching, saham, muhurta, drawing, engine and zone tests the
  other bindings held.

**The recording engine's Sthree-Dheergham, asked for by name.**
**Numbers:** none. A new value; the default stays *Kalaprakasika*'s.
- `deerghaBeyond` `TENTH_OR_SAME_STAR` (crux C779): the groom's star
  beyond the 10th from the bride's, or her own, as the baseline engine
  counts: "beyond the 9th" from zero is beyond the 10th in the
  chapter's inclusive count.

**A stored baseline settings snapshot, read as the SDK's settings.**
**Numbers:** none move. No profile or knob changes; the translation is a
new reader of what the recording engine stored.
- `settings::recorded`: `recorded(snapshot)` reads the baseline engine's
  own settings fields, row by row from one table (`ROWS`), into the
  profile and patch the natal and KP contexts open with, the ephemeris
  the chain needs, the locale, and notes on what it sets aside. A field
  or value it does not know is refused, never skipped; the Surya bija
  (C777) and the legacy Ekadhipatya methods (C60) are refused as
  decisions, and the two limb sunrise modes become their altitudes
  (C776) (`03-design/compat-shim.md` §4).
- `ts_recorded_settings`, and `recordedSettings` on the context in Node,
  wasm, Dart and Java and `recorded_settings` in Python: the translation
  across the boundary, a refusal named by its stored field and crux.
- `ephemeris_kit::variants`: the corpus's 60 recorded variants founded
  under the settings the manifest stored for them, through the
  translation, on every built-in tier; the surya variant does not
  reproduce (the planets 0.04 to 3.7 degrees from the recording) and is
  registered rather than patched. The tests' hand-written variant
  patches are gone.

**`@teistro/compat` is wired into the release.**
**Numbers:** none. Nothing computes differently, and nothing is
published.
- `cargo xtask package stage` stages `@teistro/compat` (its `lib/`,
  `surface.json`, manifest, README and terms), `check-package` installs it
  beside `@teistro/sdk` in the throwaway project and runs its consumer
  (`bindings/node/compat/packaging/consumer.mjs`), and the release
  publishes it after the SDK it takes as a peer.
- `check-versions` holds its version to the workspace's, its `private`
  flag to the unreleased version and its peer to exactly this
  `@teistro/sdk`; `cargo xtask version` sets all three.
- `SIZES.md` gains a plain-package table: the package is measured from
  the checkout (110 KB shipped, 29 KB gzipped, against the design's
  40 KB estimate) and `check-sizes` fails it over its budget.

**The baseline map is generated, and `check-compat` holds it.**
**Numbers:** none. Nothing computes differently; a page and a gate are
added.
- `cargo xtask compat` writes `docs/09-guidelines/baseline-map.md` from
  the shim's `surface.json` and `teistro_core::settings::recorded::ROWS`:
  every baseline entry point with its shim function and SDK call, every
  stored settings row with the knobs it sets (a read row shown on an
  example value, as the knobs it moves off the profile), the openings an
  empty snapshot translates to, the stored ayanamsha keys and dasha
  spellings, and the counts. The migration guide's §4 concept map is
  replaced by a link to it.
- `check-compat`, in fast-check beside `check-ab`, fails on any difference
  from the sources, a refused row whose guide anchor is dead, a settings
  refusal naming a crux the register lacks, and any baseline entry point
  the A/B record counts with no row. The A/B counts them from its
  adapter's `surface` export; no record has one yet, which the page says.
- The migration guide's §8.3 says how stored entity keys move: once, with
  `teistro_intl::migrate::catalogue_key`, in the application's own
  migration. The shim's `entity` keeps taking the catalogue key.

**`recordedSettings` answers the muhurta context too.**
**Numbers:** none. No settings or document hash moves: the A/B's and the
shim's muhurta search opens the same settings as before, now read from the
translation.
- A translated snapshot carries a third opening, `muhurta`, beside `natal`
  and `kp` in every binding (`Recorded::muhurta` in Rust): the natal
  opening cast from the Earth's centre with the true node, the frame the
  baseline searches a muhurta in whatever its charts are cast in (crux
  C781). `@teistro/compat` searches its `muhurta` row on it, on the natal
  context's ephemeris chain, and the shim's `MUHURTA_FRAME` patch and the
  A/B's copy of it are gone.

**`@teistro/compat` answers its whole surface, and reads the application's ayanamsha keys.**
**Numbers:** none. No settings or document hash moves: a snapshot that
stored a number translates as before, and the A/B asks the same requests
through the package.
- `recordedSettings` reads a stored `ayanamsaId` as the application keeps
  it in its charts and preferences, a key (`'lahiri'`, `'raman'`,
  `'galcent-gil-brand'`), as well as the number the recording engine and
  the application's rectification rows keep. The 48 keys
  (`teistro_core::settings::recorded::AYANAMSHA_KEYS`) reach the 47
  catalogued ayanamshas, `suryasiddhanta` being an older spelling of
  `surya-siddhanta`; any other text is refused on
  `snapshot.ayanamsaId`. Until now every chart the application stored was
  refused at that field.
- The shim answers the 62 rows of `03-design/compat-shim.md` §3, listed in
  the package's `surface.json`: 46 forward, 11 compose and 5 refuse with
  `CompatRefused` before any computation, typed `never`.
  `surface.test.mjs` holds the exports, the refusals' guide anchors, the
  declarations and the design page to it, and `agree.test.mjs` holds
  every answering row to its documented SDK call over the corpus.
- `facts` and `FAMILIES`, the A/B's vocabulary, are exported by the
  package (`lib/facts.js`); the A/B reads its SDK side through them, and
  its `muhurta` request is the shim's, on the frame the baseline searches
  in (crux C781).

**`@teistro/compat` forwards fourteen rows, and the A/B times them.**
**Numbers:** a KP chart cast on the KP context `recordedSettings` opens
moves its ruling planets to the baseline's: seven, the sub lords too, by
the civil weekday, where `kp-default` reads five by the weekday from
sunrise. Nothing else moves; the A/B's `same` already asked for those,
and reads the same settings as before, now through `recordedSettings`.
- `chart`, `full`, `vargas`, `yogas`, `strength`, `dashas`, `day`,
  `month`, `milan`, `varsha`, `kp`, `gochar`, `sadeSati` and `batch`,
  each taking a stored birth record and snapshot and answering the SDK's
  own result; `kp` takes `{ anyAyanamsha: true }` for the chart's own
  ayanamsha. `agree.test.mjs` holds each to its documented SDK call over
  the corpus's 55 charts, content hash for content hash.
- The A/B's SDK side calls these, so every timed request but `muhurta`
  is a shim call, and its `same` convention is what the corpus's
  `default` snapshot translates to.
- `recordedSettings`' KP opening carries `kp.ruling_count` and
  `kp.day_lord_day` from the natal settings (cruxes C150, C151), as the
  baseline reads its ruling planets.
- A birth record founds at its stored date, and its Julian day is checked
  to 43.25 ms, half the step of the six decimals an application's birth
  table keeps it to (`03-design/compat-shim.md` §6.1).

**`@teistro/compat`, the shim's package, as a skeleton.**
**Numbers:** none move. A new package of plain JavaScript over the Node
binding; nothing it does computes.
- `compat(options)` opens the shim: a natal context per distinct
  translated snapshot and a KP context beside it on first use, at most
  sixteen kept and the one used longest ago disposed; `shim.dispose()`
  frees them all. `profile` and `settings` are refused as options, since
  each stored snapshot decides them.
- The stored birth record is read as the design's §3.7 maps it: the UTC
  date is the instant, and the record is refused as `CompatRefused`
  (`birth.instant`) when its Julian day stands more than 43.25 ms from
  it; the clock is read in the stored IANA zone or local mean time.
- `CompatRefused` carries the row and the guide anchor; a stored settings
  field or value the translation refuses becomes one, the SDK's
  `TeistroError` its cause. Any other SDK error passes through untouched.
- `shim.calls()` counts each row's calls per thread, so an application
  sees when it has finished porting. The README states the package's end:
  deprecated once no application reports a call, unreleased at the next
  SDK minor version or 2.0, whichever comes first; `recordedSettings`
  stays in the SDK.
- `check-node` runs the package's tests and type-checks its consumer;
  `check-guides` holds its README.

**A transit seen from a centre of its own.**
**Numbers:** every settings hash moves with the new knob. Under the root
and every shipped profile but `conformance-baseline` no answer moves:
`AS_CHART` casts a transit from the chart's own centre, as before. Under
`conformance-baseline` (version 14) the gochar readings, Sade Sati's
bounds and the hit list are cast from the Earth's centre while its charts
stay topocentric, which moves the Moon's transit by up to a degree and
any bound or ingress that crosses a sign's edge with it.
- `gochar.transit_centre` (`AS_CHART`, `GEOCENTRIC`, `TOPOCENTRIC`;
  crux C778): one context casts a birth from its place and its transits
  from the Earth's centre, as the baseline engine does, where it took two.
- A transit's provenance keeps its context's settings hash.
- `transit_centre.rs`: each transit request under the knob answers to the
  bit as a second context on that centre does, both ways round.

**The eight chara karakas named as the settings name them.**
**Numbers:** every settings hash moves with the new knob. Under the root
and every shipped profile but `conformance-baseline` no answer moves: they
keep the verses' order. Under `conformance-baseline` (version 13) the
least of eight karakas is the Pitrikaraka and the Putra, Gnati and Dara
karakas move up one rank, wherever a context names them: the
interpretation's karakas, a karaka's holder and the rules over a chart.
- `jaimini.eight_karaka_order` (`PARASHARA`, the root's, BPHS ch. 32
  vv. 13 to 17; `PITRIKARAKA_LAST`, the baseline engine's, crux C101).
  The ranking is the sky's under either; the knob names its ranks.
- `RuleInputs::under(settings)` names a document's karakas as a context's
  settings do; every context path applies it.
- `baseline_chara_karakas.rs`: every recorded birth whose ranking agrees
  carries the recorded name on every graha under `conformance-baseline`,
  and the verses' naming carries it on none. The migration guide's "no
  knob" gap is closed.

**Each binding's own layer, measured.**
**Numbers:** none.
- `TEISTRO_BINDING_COVERAGE=DIR` runs `check-node`, `check-python`,
  `check-dart` and `check-java` under Node's and Dart's own coverage,
  coverage.py 7.16.2 and JaCoCo 0.8.15 (pinned by SHA-256), each writing
  LCOV or JaCoCo XML with the tool's version beside it.
- `cargo xtask coverage --bindings DIR` records each binding's line and
  branch floors in `coverage.json` beside the crates'; `check-coverage
  --bindings DIR` holds a run to them, on verify's `linux-x64` row. The
  quality bar's 80% is the target, the measured figure the floor
  (`03-design/binding-coverage.md`).

**The A/B compares drishti, longevity, the transits' vedha and the
marriage doshas.**
**Numbers:** none; a comparison, not a computation.
- Eight families join the comparison (`ab-baseline.md` §10), each with
  its share under `same` (`ab-measured.md`): `drishti`, the grahas each
  graha aspects in full, 100%; `jaiminiPair`, the three pairs' classes
  and the class they decide, 81.7%; `ayurdaya`, Pindayu, Amsayu and
  Nisargayu year by year, 73.4%; `maraka`, the lords of the second and
  the seventh, 100%; `balarishta`, 98.1%; `gochar`, a transit's good
  house, a good one's vedha and its Ashtakavarga strength, 96.7%;
  `kuja`, 90.9%; and `marriageDosha`, the nadi, bhakoot and gana
  doshas, 100%. Every miss is a reading the SDK takes from its text:
  BPHS ch. 43's Saturn and Moon pair, v. 11's Moon a benefic in the
  visible half, vv. 20 to 22's Amsayu multipliers, Phaladeepika ch.
  26's vedha pairs and exemptions, and the baseline's own Kuja and
  Balarishta cancellations.
- Under `same` the SDK asks the readings the baseline takes where a
  request names its own: the Kuja dosha from the lagna, the Moon and
  Venus in six houses, the three spans' multiplied Amsayu, compound
  enmity, reductions in turn and listed Nisargayu, and KP's ruling
  planets with the sub lords and the civil weekday's lord. KP's ruling
  planets now agree on every chart under `same` (92.0% before).
- A pool of worker threads that hangs is killed after ten minutes and
  reported unloaded, where the runner waited on it for ever: the
  baseline's native ephemeris aborts or wedges across threads.

**The A/B compares KP's significators and ruling planets.**
**Numbers:** none; a comparison, not a computation.
- Two families join `kpLord` (`ab-baseline.md` §10): `kpSignificator`,
  each house's four levels as a set of the nine grahas, and `kpRuler`,
  the lagna's and the Moon's sign and star lords and the day's lord.
  Under `same` they agree on 95.2% and 92.0% (`ab-measured.md`). Every
  miss is a convention: the SDK's KP day turns at sunrise, as KP Reader
  VI has it, where the baseline's turns at midnight; and the baseline
  counts an intercepted sign's lord a significator of its house, which
  the SDK reports and does not count (crux C154). The KP parity row is
  met.

**The gochar sidecar.**
**Numbers:** none.
- `teistro_serial::sidecar::GocharSidecar` (`teistro::GocharSidecar`):
  a chart's foundation and, when carried, its panchanga — what every
  transit operation reads of a natal chart — cut from a sealed document
  (`GocharSidecar::cut(&read.value, &read.provenance)`) and written as
  canonical JSON (`to_text`), the same bytes for the same chart. It
  carries the chart's content hash, its settings hash and the hash of
  its own sections, and is refused when read back with another format
  (`SCHEMA_VERSION`, `sidecar.format`), an edited section
  (`sidecar.natal_hash`) or a key it does not have; `check_chart`
  refuses it beside another chart (`sidecar.chart`).
- `sdk.chart().natal(&sidecar)` opens it for `gochar`, `sade_sati`,
  `hits` and `sarvatobhadra`, refusing a context of other settings
  (`sidecar.settings`). Its JSON Schema is
  `teistro::schema::GOCHAR_SIDECAR`, generated beside the document's.
- `gochar-sidecar-measured.md` (`check-dossier`): every corpus birth's
  sidecar reads back to the byte, and its transits are the whole
  document's. No binding carries it: a binding asks for transits on the
  chart request (`03-design/gochar-sidecar.md` §8).

**Namakarana said in English and Nepali, with a guide and an example.**
**Numbers:** none; words for keys the answers already carry.
- `sdk.naming`, seven messages in `en-Latn` and `ne-Deva-NP`: `pada`
  (the syllable a pada names a child by), `clause`, `holds` and
  `source` (a clause of a name in daily use, whether it is met and whose
  text gives it), `syllables` and `counted` (the count and how it was
  counted), and `by` (how an initial reaches a cell). Each answer key
  has an arm of its own; a test reads the keys from the answers and
  fails on one that falls to the catch-all or says another's words. The
  typed accessors are generated in every binding
  (`messages.sdk.naming.clause(...)`).
- A refusal is not a message: its `message` and `hint` stay English, as
  every area's do (`03-design/namakarana.md` §10).
- The `naming` example in Rust, Node, Python, Dart and Java, run and
  compared by `check-parity`, and the guide `site/content/docs/naming.mdx`
  cut from it.
- The full wasm module, measured with the area in: 2,988,137 bytes
  gzipped, 0.7% under its budget, which does not move.

**Namakarana in every binding: the `naming` area.**
**Numbers:** none. The area answers what `teistro_matching` answered
before, through new calls only; no settings knob is added, so no
settings hash moves.
- `sdk.naming()` (Rust) and `ctx.naming` (Node, Python, Dart, Java,
  wasm): `syllables`, `read` and `check` (a batch, each name answered or
  refused on its own row, named `naming.names[i]`), `of`, `load` and
  `suggest`. A context keeps the books loaded into it by `BookId`; a
  `suggest` request names a loaded book by `bookId` or carries one whole
  as `book`, exactly one of them.
- Requests are strict, and a refusal names its path: an unknown field
  (`naming.book.names[0].gender`), a value out of range
  (`naming.birth.pada`), a book's name with no Devanagari
  (`naming.book.names[i].devanagari`). The five
  stateless operations are records, so they are MCP tools
  (`naming.syllables`, `naming.read`, `naming.check`, `naming.of`,
  `naming.suggest`) and generated request types in every binding;
  `load` is not, since an MCP context keeps nothing between calls.
- The C boundary answers JSON (`ts_naming_*`), as numerology does.
  `Birth::from(&Avakahada)` gives a chart's own birth.
- `teistro_rectification::Sex` is the catalogue's `Sex`, re-exported:
  the same keys on the wire, so no stored answer moves, but a Rust
  `match` on it needs a wildcard arm. The naming clause enum's schema is
  `NameClause` (so the generated request type is `NameClause` in every
  binding), and the ishta devata's deity's is `IshtaDeity`, so the agent
  server's tools name one type a name.

**Namakarana: a consumer's name book, loaded and searched.**
**Numbers:** none. Nothing computed before is touched: the book is a new
type read only by its own two methods, it adds no settings knob (so no
settings hash moves), and `name_check` answers as before.
- `NameBook::load(Book)` reads a book in `03-design/namakarana.md` §3's
  JSON (`{"names": [{"devanagari", "latin"?, "sex"?, "tags"?}]}`). It
  reads each name once into the śatapada cakra, indexes it by cell, and
  keeps a `BookId`, the SHA-256 of the book's canonical JSON, so the
  same book loaded twice is one book. A name with no Devanagari refuses
  the book under `book.names[i].devanagari`. A name the cakra does not
  read is listed in `refused`, never dropped.
- `NameBook::suggest(Birth, &SuggestFilter, NamingRules)` answers the
  names that reach the birth pada: by its own letter, a paired letter
  (ब for व, श for स), or the substitute a patro printed in Nepal lists for ङ, ण
  and ञ (C770). They come in cakra order, then the book's, each with its
  clauses under the request's rules. `SuggestFilter` keeps by `sex` (a
  name the book gives no sex is anyone's), by syllable count and by
  clauses that must hold, and never ranks.
- The SDK ships no names. The boundary, the bindings and the context
  that holds a loaded book are items 8 and 9 of the page.

**Namakarana, the first part: a name read in any declared scheme or
every casual way, a pada's syllables, and a name's clauses.**
**Numbers:** none. Every answer built before is unchanged: a Devanagari
or IAST name reads to the same cell, `birth_syllable` and the avakahada
give the same syllable, and naam milan matches as before. No settings
knob is added, so no settings hash moves.
- One transliteration table, `teistro_intl::translit`, with a column
  for each of IAST, ISO 15919, Harvard-Kyoto and ITRANS: `to_devanagari`
  reads any of them, composing decomposed marks, and `devanagari_to_iast`
  writes from the same rows. The name reader's own IAST table is gone;
  a Latin name is transliterated whole, then read as Devanagari (C772).
- `LatinName` gains `ISO_15919`, `HARVARD_KYOTO`, `ITRANS` and `CASUAL`
  (in every binding's naam milan request too). `CASUAL` reads an
  everyday spelling every way its listed table allows and answers each
  distinct reading, never one chosen; naam milan and `name_check` refuse
  a name read more than one way, the hint listing the spellings. The
  default stays `REFUSE`. An IAST name is now read whole, so a letter
  IAST does not spell anywhere in it is refused, naming the letter.
- `syllables(SyllablesOf, NamingRules)` gives a pada's syllable, a
  star's four or a sign's nine, Makara's with Abhijit's four marked as
  no pada (C771), each a `PadaSyllable` with every initial that reaches
  it: the print's own, ब and श paired with व and स, and the Nepali
  patro's substitute for ङ, ण and ञ (`nasal: VARGA_THIRD` by default,
  C770). `birth_syllable` is a view of it.
- `name_clauses` reports the gṛhyasūtras' clauses of a name in daily
  use, each with its source and no verdict, and its syllable count
  (`sutra`: `PARASKARA` or `ASHVALAYANA`; `final_a`: `SOUNDED` or
  `SILENT`; C774). `name_check` now takes a `Birth` and `NamingRules`
  and adds the prescribed pada's initials, `by_substitute` and the
  clauses; `names_of` gives the pada's syllable beside the star's deity
  (C773). The rest of `03-design/namakarana.md` (the month and star
  names, the boundary and the bindings) is not built.

**Festival rules are typed in every binding.**
**Numbers:** none.
- `FestivalRequest.rules` crossed every binding as raw JSON: Java took
  `Object`, Python `Any`, and a rule spelt out as a map was checked by
  nobody until the SDK refused it. It is now `FestivalRules`, a pack's
  name or a list of `FestivalRuleItem`, each a pack's name or one of the
  six rules (`SaitRule`, `EkadashiRule`, `Anniversary`, `FollowingRule`,
  `DatedRule`, `FestivalRule`), with every record they reach generated.
  Java's `FestivalRequest` takes `FestivalRules.NEPAL`,
  `FestivalRules.value(...)` or `FestivalRules.of(json)`, whose `of`
  picks each item by its keys as the SDK's reader does
  (`03-design/request-unions.md`).
- The keys that tell a rule apart are one table beside the SDK's reader
  (`SPELT`), which the schema carries as `x-teistro-when`; the IDL's
  or-named union holds several records, each with the keys that pick it.
- The SDK refuses a rule giving two dates (`civilDate` and `sunEnters`),
  which serde read as whichever it met first.
- A flattened enum (a dated rule's date, a festival rule's tithi or
  nakshatra) is described as optional fields of its record, with a
  sentence saying which go together; the IDL reader refuses any other
  union beside fields. Generic schema names are made specific:
  `DayEdge`, `FestivalCase`, `FestivalChoice`, `FestivalWhich` and
  `EkadashiVedha`, so the rules language's `Edge` keeps its name.
- Node: an anniversary's `DATE` origin was typed as the layer's
  `CalendarDate`, which the SDK refuses (`resolution` is a record on the
  wire); the generated `Anniversary` replaces it, with ten other hand
  copies. `FestivalRule`, `DatedRule` and `NakshatraBar` stay by hand,
  since they type which fields go together. Python's hand
  `FestivalRequest` and `MahadvadashiKind` are gone.
- Dart: a field named for one of ten reserved words the emitter's list
  missed (`case`, `while` ...) is renamed as the others are (`caseValue`).

**A request's date carries no resolution.**
**Numbers:** none.
- An anniversary's `DATE` origin took a `CalendarDate`, so every binding
  had to write `resolution`, which says how an *answer's* date was
  resolved and which the reader ignored. It takes `CalendarDay` now: the
  calendar, year, month, day and an optional era and leap mark, as
  `calendar.convert` and a published set already read a day.
  `PublishedDay` is that type under its general name, `CalendarDay`, in
  `teistro_calendar`; its JSON is unchanged. An answer's `CalendarDate`
  keeps `resolution` required, so no answer's type loosens.

**Muhurta rules are typed in every binding.**
**Numbers:** none.
- `MuhurtaRequest.rules` was raw JSON too. It is now `MuhurtaRequestRules`,
  an activity's name or `ActivityRules` spelt out, with every record those
  rules reach generated (`03-design/request-unions.md`).
- Schema names that only made sense inside the muhurta crate are made
  specific: `MuhurtaGrade`, `MuhurtaBaselineEvent`, `MuhurtaUnwanted`,
  `MuhurtaUnjudged` and `MuhurtaClauseKind`; `Graded<Rashi>` is
  `GradedRashi`, not schemars's `Graded_for_Rashi`.
- Node's hand `MuhurtaRequest`, `ActivityRules`, `Tara`, `MuhurtaGrade`,
  `MuhurtaBaselineEvent`, `MuhurtaUnwanted`, `MuhurtaUnjudged` and
  `MuhurtaClauseKind` are gone; the generated types fail every negative
  case the hand ones did. `Graded<T>` stays, generic over what it grades.
  Python's hand `MuhurtaRequest` is gone.
- Java: an or-named union whose values cannot be a string reads any string
  as one of its names, so a misspelt name is refused as a name rather
  than as a malformed record.
**A rule set the SDK ships whole is named in every binding, and a provenance carries its answer key.**
**Numbers:** none.
- `PrashnaRequest.rules` and `NumerologyRequest.rules` take `"BASELINE"`
  beside the record, for `PrashnaRules::baseline()` and
  `NumerologyRules::baseline()`. The reader is one generic one,
  `teistro_core::preset` (a rule set's `Presets` and the field's
  `deserialize_with`/`schema_with`), and the schema says it as an
  or-named union, so the generated requests offer it with no hand code:
  `'BASELINE' | PrashnaRules` in Node, `Union[Literal['BASELINE'],
  PrashnaRules]` in Python, `PrashnaRequestRules.BASELINE` in Java and
  `PrashnaRequestRulesBaseline()` in Dart (likewise
  `NumerologyRequestRules`). A name that is no preset is refused as
  `prashna.rules` or `numerology.rules`, naming the presets. Rust's types
  are unchanged.
- The layers' numerology call takes the name too: Node's and Python's
  `profile(name, date, 'BASELINE')`, Java's new
  `profile(String, LocalDate, NumerologyRequestRules)` overload (the
  `NumerologyRules` one stays; a bare `null` third argument now needs a
  cast), and Dart's `profile` takes a `NumerologyRequestRules`, of which
  the layer's `NumerologyRules` and `PrashnaRules` are now members, so a
  record spelt out is passed as before. A string third argument in Node
  or Python crosses to the SDK, which refuses a wrong one by field,
  rather than being refused as a type.
- Every provenance is written with `answer_key`, the
  `Provenance::answer_key()` of the rest, so every binding's decoded
  provenance has `answerKey` (`answer_key` in Python) and none hashes
  the fields itself. It is ignored where a provenance is read back. No
  hash takes a provenance in: a content hash is the value's, an input
  hash the request's.
- `FunctionalRules::baseline()` is left without a name: it is one field,
  `{"scheme": "BASELINE"}` already, and a union there would make the
  remedies answer's echoed rules a union in the generated bindings.
**`conformance-baseline` takes the baseline engine's chara karakas, KP readings and moon events.**
**Numbers:** under `conformance-baseline` only (version 12, so its settings
hash moves): the Atmakaraka and every Jaimini reading built on it (the
karakamsha, the Brahma graha's chart, the Karaka dasha) rank eight karakas,
Rahu among them, where they ranked seven; and KP's ruling planets are
seven, the lagna's and the Moon's sub lords too, with the day lord the
civil weekday's (cruxes C150, C151), where they were Reader VI's five by
the sunrise day. Under `panchanga.moon_events = CIVIL_DAY` (which only
`conformance-baseline` ships) a day's moonrise and moonset are the first
of each at or after the civil midnight even when that is the next civil
day's, where a day the Moon did not rise or set in had none: four of the
corpus's 108 recorded events are such. Every other profile is unchanged.
- The corpus's manifest records `chara_karaka: 8` under all thirteen of
  its profiles; the profile left the root's seven.
- `crates/sdk/tests/baseline_chara_karakas.rs` holds the whole chara
  karaka order of every recorded birth, under seven and under eight,
  rank by rank: 54 of 55 agree under each, and c051, searched to the
  second after the Sun's Aries ingress, parts because its Sun stands
  0.02″ either side of the edge in the two skies; set aside, the rest
  keep the recording's order. `jaimini-measured.md` §1 reports it.
- `crates/sdk/tests/baseline_panchanga_day.rs` holds the SDK's own day
  to the corpus's `panchanga_day`: every limb change, the Moon's rise and
  set, and the five muhurta yogas. The limb changes are measured on
  `ACCURACY.md` (crossings) rather than by hand.
- The A/B runner records an answer with nothing in it (a varsha with no
  pravesha) as `empty`, apart from a refusal, where it crashed on reading
  the missing year and recorded the crash as the SDK's refusal.
**Pushkara navamsha, pushkara bhaga and marana karaka sthana in every
graha's state.**
**Numbers:** no existing value changes. Every chart document whose
`state` section was asked for gains up to three keys per graha, so its
content hash moves. The resolved settings gain three knobs, so every
profile's settings hash moves too.
- `GrahaState` gains `pushkara_navamsha`, `pushkara_bhaga` and
  `marana_karaka_sthana`. Each is `Option<bool>`, and each is absent
  where the verses give the body no answer. The navamshas and the bhagas
  come from *Vidyamadhaviyam* ch. 1 v. 18, read in the Sanskrit with
  its commentary: two navamshas and one degree for each triplicity, for
  the nine grahas. The marana karaka sthana comes from *Jataka Parijata*
  ch. 17 vv. 34–35, counted by sign from the lagna's sign: Jupiter 3rd,
  Mars 7th, Saturn 1st, Rahu 9th, the Moon 8th, the Sun 12th, Mercury 7th
  and Venus 6th. The verse does not name Ketu, so Ketu has no answer.
  The corpus records none of the three, so they rest on their verses and
  on hand-counted tests.
- Three knobs carry what the texts leave open. `state.pushkara_bhaga`
  (`VIDYAMADHAVIYA`, or `JATAKA_PARIJATA`, the Moon's own row in ch. 1
  v. 58, which agrees in four signs) is crux C767.
  `state.marana_saturn` (`FIRST` or `BIRTH_STAR`) and
  `state.marana_venus` (`SIXTH` or `ENEMY_SIGN`) are crux C768: the
  translator's reading against the verse's own list of houses.
- The boundary's `states` section gains six columns, a `has_…` flag and
  an answer for each state. Node, Python, Dart and Java read them as
  `null`/`None` or a boolean, and the parity runners compare all five
  surfaces. A loaded corpus's reading of `state.PUSHKARA_NAVAMSA`,
  `state.PUSHKARA_BHAGA` or `state.MARANA_KARAKA_STHANA` is said where
  the state holds.
- Bhrigu bindu is still not computed. No text that defines it has been
  read, and the two midpoints in circulation are 180° apart for half of
  all charts (C769).
**The Tamil, Bengal, Odia and Malayalam solar calendars.**
**Numbers:** none: four new calendars (`calendar.TAMIL_SOLAR`,
`BENGAL_SOLAR`, `ODIA_SOLAR`, `MALAYALAM_SOLAR`); no existing answer moves.
- Each begins its months at the Lahiri sankranti by its region's rule
  (Sewell and Dikshit, *The Indian Calendar*, art. 28): Tamil before
  sunset at Chennai, Bengal on the civil day after, Odia on the
  sunrise-to-sunrise day at Bhubaneswar, Malayalam before three fifths of
  the daylight at Thiruvananthapuram, all on IST. Measured against the
  *Rashtriya Panchang*'s regional tables, 120 month beginnings each: 120,
  119, 117 and 109 of 110 outside Mesha (`calendars/regional-solar.md`).
- Years count the solar Saka (Tamil, Odia), the Bengali San and the Kollam
  era (from Chingam, CE − 824). Every year opening from 1800 to 2398 is
  tabulated by `cargo xtask gen calendars` over the built-in ephemeris, so
  a date needs no ephemeris and says `Computed` with the frame.
- The sankrantis are Lahiri's on the true basis (`DrikSun::with_ayanamsha_basis`,
  new): the *Rashtriya Panchang*'s 109 printed transits fall within 32
  seconds of it, where the mean basis runs 4.6 minutes early to 7.7 late.
- `MonthStartRule::SankrantiDay` was documented as Sewell's Orissa rule;
  that rule is the sunrise-to-sunrise day, and the documentation says so.
- The solar engine takes a year start (`YearStart`: the first sign and the
  era's offset), so one engine computes Bikram Sambat and the regional
  calendars.

**A custom visibility table is typed in every binding.**
**Numbers:** none.
- A tagged variant that wraps a record (serde's internally tagged
  newtype, `Thresholds::Custom(Table)`) is described by schemars as a
  reference beside its tag, and the IDL reader read only the tag: every
  binding's `ThresholdsCustom` had no fields, so a caller's own asta
  table (`{"kind": "CUSTOM", "venus": {"direct": 10, "retrograde": 8}}`)
  could not be typed anywhere but Node's hand copy. The reader now merges
  the wrapped record's fields beside the tag, and refuses a wrapped type
  with none. Each planet's pair is `MotionThresholds` (Rust's `Pair`).
- Eleven more hand copies of generated request records are gone. Node:
  `ChartPlace` (`GeoPlace`), `DavisonBirth` (`Partner`; the answer's is
  `Required<Partner>`), `ConsiderationRequest` (`ConsiderationRules`),
  `Term` (`TermEntry`) and `AstaCriterion` (`Criterion`). Python:
  `PublishedDayAsked`, `PublishedEntryAsked` and `PublishedSetAsked`
  (`PublishedDay`, the tagged `PublishedEntry`, `PublishedSet`), and the
  wire forms `ConsiderationRequest`, `PerfectionRuleRequest` and
  `KujaLiftRules`, now the generated records under those names.
- `layer-does-not-twin-a-request` matches records by their fields as
  well as key sets by their keys, so a copy under another name fails
  `check-lints`.

**`check-java` builds the javadoc.**
**Numbers:** none.
- `cargo xtask check-java` now runs `javadoc -Xdoclint:all -Werror`
  over the module right after compiling it, with the command the Maven
  package's javadoc jar is built with. A `{@link}` left naming a renamed
  record (`Design`, now `ResearchDesign`) compiled and passed every
  local check, then failed every bindings row of verify.

**Request records carry one name in every binding.**
**Numbers:** none.
- Seventeen request records are named as the layers named them:
  `BirthFacts`, `AttendantFacts`, `CircumstanceRequest`, `PurifyRequest`,
  `PurifierRules`, `BaselineRectificationRequest`, `BaselineDashaRules`,
  `DossierRequest`, `LalKitabCycle`, `MatchingRequest`,
  `WesternAspectRequest`, `ResearchDesign`, `ResearchReferents`,
  `ResearchSubject`, `DignityScores`, `ProgressionContacts` and
  `PrashnaQuestion`. Java's generated `Facts`, `Attendants`,
  `CircumstanceAsked`, `Purify`, `RectificationRules`, `BaselineAsked`,
  `DashaAsked`, `DossierOptions`, `CycleStart`, `PartnerMatching`,
  `AspectRequest`, `Design`, `Referents`, `SubjectAsked`, `Scores`,
  `ContactsAsked` and `Question` take these names, as do its layer's
  `ChartOptions` and `ResearchArea` signatures.
- Python's thirteen hand copies and Node's nine are gone, and Python's
  `ProgressionContacts` alias is the generated type itself.
- Node's `DossierRequest` takes any section key, as the SDK does: an app
  registers its own sections, which the hand copy refused.
- Python's `LifeEventRequest` is gone: it was the generated `LifeEvent`
  under another name. `ThemeRecord` stays, since it types a theme's
  `style` and `content` where the generated `ThemePatch` hands them
  through as JSON.

**Request key sets carry one name in every binding.**
**Numbers:** none.
- Eleven key sets the schema named by a bare word are named as the layers
  already named them: `PakshiBird`, `PakshiBirthRule`, `PakshiClock`,
  `PakshiRelations`, `PakshiSubLengths`, `VedhaSight`, `ChakraVowel`,
  `BirthTimeAccuracy`, `LifeEventKind`, `BirthPresentation`,
  `ConceptionPisces`. Java's generated enums `Bird`, `BirthBird`, `Clock`,
  `Relations`, `SubLengths`, `Sight`, `Vowel`, `Accuracy`, `EventKind`,
  `Presentation` and `PiscesIs` take these names, and so do Node's and
  Python's generated types. The Rust types keep theirs.
- Five more are named as the layers named them: `MuhurtaRanking`,
  `BaselinePeriod`, `VarsheshaTied`, `ResearchHolds`,
  `ResearchEventShuffle` and `EventConfidence` (Java's `Ranking`,
  `Period`, `Tied`, `Holds`, `EventShuffle` and `Confidence`).
- The hand copies of the same keys are gone: eighteen enums in Dart,
  seven literal types in Python, seven in Node and Java's
  `ResearchEventShuffle`, whose users now take the generated one. Dart's
  `SaturnEighthEnd` is `GulikaAt`, Dart's and Python's `PurifierNative` is
  `RectificationSpecies`, Dart's and Node's `VarshaReading` is
  `ReturnLongitude` and Node's `FestivalDayPart` is `DayFifth`, the names
  the schema already gave them.
- `check-lints` now refuses a hand-written key set with the keys, in
  order, of a generated one under another name, which no check saw.
  Planting one in Python fails it. Two stay, each with its reason:
  `DashaYearLength` (the settings knob's own name) and Python's
  `NativeSex` (the generated request spells it inline).
- Dart's `PakshiRules`, `NameSounds`, `SarvatobhadraRules`,
  `NishekaRules`, `ConceptionRules` and `ConceptionMoonRules` are
  generated; the last four now compare by value, and a reading left out
  is written as its default rather than omitted.

**Speed budgets for every request an app makes, and for crossing.**
**Numbers:** none.
- `check-app-speed` now gates a year of almanac days (500 ms), a year of
  the Nepal pack's festivals (160 ms), a birth chart with its dasha to
  depth 3 (2 ms), the widest chart (25 ms) and a match (1 ms), each
  failing past twice its budget, so every request it times has one. The
  budgets are derived from the ones the performance page already set; the
  slowest recorded machine (an Android emulator) is inside each.
- `check-ffi-cost` holds every binding's call and grid over the library's
  own provider within 1.5× Rust's, the performance page's round trip
  within 1.5x of the C path. Python's call is the widest, 1.45×.
- The instruction-count gate and the cross-architecture hash count a
  chart's judgements through the façade (the strengths, gochar, an Ashta
  Koota match and three Tajika annual charts), which no section counted.
  The transit-hits section read Sade Sati by its request's name, which the
  answer does not use, and so counted none of it; a test now holds every
  part a façade section reads to be answered.
- Dart's suite founds a context on each of four isolates at once, each
  answering the main isolate's week of days and chart, as Node's does on
  worker threads.

**Dart: a generated request gives its JSON as `toJson()`.**
**Numbers:** none.
- Every generated request class gives the JSON it crosses as through
  `toJson()`, so `jsonEncode(request)` writes it and a caller can store
  or log a request as the SDK reads it. The layer's hand-kept request
  classes are unchanged.
- A generated test (`bindings/dart/test/deep_requests_test.dart`) builds
  every deep request example with the generated classes, each member as
  its enum's member, and holds what each writes to the example: 158 of
  the 167 members, every one but those on a request the layer keeps by
  hand. Writing a member as its index fails 21 of its 76 cases.
- Building them found a generated class writing an optional raw part it
  was not given as `null`: a theme patch with no `style` was refused
  (`theme.style`: invalid type: null). Such a part is now left off the
  wire, so serde gives its default.

**A pack's checksum covers its whole file; a frame's bits read back as written.**
**Numbers:** none.
- `.tpack` and `.tbundle` are format version 3. Version 2's CRC covered
  a pack's body alone, so a pack with one bit changed in its locale tag,
  namespace, counts or metadata loaded under the changed name. The CRC
  now covers every other byte of the file, and a flag this reader does
  not know is refused. A version-2 file is refused by its version:
  rebuild it with `teistro-intl build`. A pack's content hash, the one a
  provenance envelope carries, is the body's as before; a bundle's
  changes, since the packs inside it carry the new checksums.
- `ts_frame_unpack` (and a provider's packed frame) refuses an
  ayanamsha id without the sidereal bit. It read such bits as tropical,
  and they packed back to other bits.
- At the C ABI, every prefix of a pack and every one-bit change to it is
  refused and leaves the context as it was; every frame bit pattern
  either packs back to itself or is refused; and the rites, comparisons,
  published verification, naam milan, chart layouts, an ephemeris's own
  calls and loaded packs give back every byte they take.

**Rust: `almanac().published_from_signed`, and the parity gate holds six more operations.**
**Numbers:** none.
- A signed published pack is read under the almanac, as Node, Python,
  Dart and Java already read it, beside the festivals it corrects; it is
  `PublishedSet::from_signed` by another door.
- The sankalpa, ashauch, first-year, published-reasons and signed-pack
  answers and the Tibetan year are printed by every parity runner, each
  answer's content hash and a line of its fields, and the six bindings
  agree on all of them. Before, no runner listed them, so the gate could
  not see a binding drift on any.

**Python: threads sharing a context no longer abort the process.**
**Numbers:** none.
- A native context serves one thread at a time, and ctypes releases the
  GIL for every call, so two threads calling one context entered it at
  once; the context's per-call state panicked and the process aborted.
  Every call on a context now holds that context's lock for as long as
  its answer is read, as Java's binding already did. Threads share a
  context safely and take turns; a context per thread still runs them
  together.

**`@teistro/sdk-wasm` runs in Deno, Bun and Next.js's edge routes.**
**Numbers:** none.
- Three loaders, each picked by its host's import condition before
  `node`: `deno` imports the module in its source phase, so Deno needs
  no `--allow-read`; `bun` imports it as a file Bun's bundler follows,
  so `bun build` and `bun build --compile` carry it; `edge-light`
  imports it as `?module`, since an edge route compiles no WebAssembly
  from bytes, with Turbopack and webpack alike.
- `cargo xtask check-wasm` runs each from the installed package, held to
  Node's answer to the bit: Deno with no permission granted; Bun as the
  program stands, bundled and compiled; Next.js built by both bundlers
  and served with WebAssembly compiled from bytes refused, as the
  deployed Edge runtime refuses it.
- Deno Deploy, Netlify's edge functions and Vercel's deployed Edge
  runtime take one of these loaders but are not run by the check, so the
  package does not claim them.

**Dart's request records are generated.**
**Numbers:** none.
- `bindings/dart/lib/src/requests.dart`, a part of `teistro.dart`, is
  rendered by `cargo xtask gen ffi`: every request record as a class with
  a `const` constructor taking the schema's defaults, every key set as an
  enum, every union as a sealed class. 137 hand-written twins are gone;
  49 stay the layer's own, each listed with its reason.
- A non-finite number anywhere in a request is refused with an
  `ArgumentError` naming its path (`remedies.at`), where only one section
  checked before and the rest failed inside `jsonEncode`.
- `SubDegree` gains `none`, which the SDK has always read. Every other
  swapped record kept its name, fields and constructor, so a caller's code
  does not change.

**Python's request types are generated, and every request crosses
through one writer.**
**Numbers:** none.
- `bindings/python/teistro/_requests.py` is rendered by `cargo xtask gen
  ffi`, and `teistro` exports every record it names; 120 hand-written
  twins are gone, the lint holding Python as it holds Node. Eleven stay
  the layer's own, each listed with its reason: the annual chart's rules,
  written in snake case, and the requests the layer reshapes.
- A catalogue member anywhere in a request is written as its key. The
  shared request writer handed its mapping to `json.dumps` as it was (54
  call sites), so an enum member a section's own writer did not look for
  crossed as its id and was refused; every request now crosses through one
  writer, which also
  writes a `NatalPoint` as an answer spells it.
- Typing: a request record names the layer's answer class where the layer
  takes one back (`AlmutenRules`, `PerfectionRules`, `NatalPoint`, …);
  a catalogue member is `Union[TheEnum, str]` throughout.

**Node's request types are generated from the SDK's own schemas.**
**Numbers:** none; declarations and one schema only.
- `bindings/node/lib/requests.d.ts` is rendered by `cargo xtask gen ffi`
  from the façade's schema of each request, and `index.d.ts` re-exports
  it; 89 hand-written twins are gone, and `check-lints` refuses one coming
  back (`layer-does-not-twin-a-request`). Eleven requests the layer takes
  in a shape of its own stay hand-written, each listed with its reason.
- Typing changes, all looser where serde was: a catalogue field takes a
  member's bare key as well as its full one; rule fields serde defaults are
  optional; `SubDegree` names `NONE`. Stricter where serde was: a short
  fixed-length list is a tuple (`AccidentalRules.meanMotionDeg`, seven
  numbers), and a rule pack's `rules` are `RuleDefinition` records rather
  than any object.
- `PointAsked`'s schema states the bare `"LAGNA"`, `"MIDHEAVEN"` and graha
  keys its reader always took, so Java's `HitRequest` and
  `ContactsAsked` take a `PointAsked` (`PointAsked.LAGNA`,
  `PointAsked.member(Graha.MOON)`, `PointAsked.value(point)`) where they
  took a `NatalPoint`.
- The schema reader keeps a Rust array's length and whether a field takes
  null (`docs/03-design/generated-requests.md`).

**A Nepal Ashta Koota preset, fitted to a printed grid (C761–C763).**
**Numbers:** none by default; `KootaRules` gains two knobs whose defaults
are the scoring already shipped.
- `gana`: `DAIVAJNA_MANOHARA` (the default) or `MUHURTA_MARTANDA`,
  *Muhurta Martanda*'s vivaha v. 11 (C761).
- `vashya`: `VERSE` (the default) or `PRINTED_IN_NEPAL`, the human,
  Scorpio and other classes a guna grid printed in Nepal scores with
  *Muhurta Martanda*'s grades (C762).
- `KootaRules::PRINTED_IN_NEPAL` takes both; every binding spells it
  `{"gana": "MUHURTA_MARTANDA", "vashya": "PRINTED_IN_NEPAL"}`. Against
  Himal Panchanga VS 2082's 1,444-cell grid it agrees exactly on 786
  cells and within two points on 1,430, where the verse's rules agree
  on 257; the print's yoni grading has no text and is not built (C261,
  C763).

**The parana's default, decided (Q41).**
**Numbers:** none; the shipped defaults were already these.
- An Ekadashi fast's parana keeps *Dharmasindhu*'s two readings in its
  order, pratah and then aparahna when the hari vasara outlasts the
  morning, and no nakshatra bar (C699, C700). Every one of the 93 printed
  reference rows at Delhi and Kathmandu agrees.

**The inauspicious weekday yogas in a muhurta search.**
**Numbers:** a muhurta answer's windows gain `ASHUBHA_YOGA` clauses
against the time, so their clauses and hash change, and under `TEXTS`
a window inside one ranks after an otherwise equal window outside it.
No shipped rite bars them, so no window closes; `BASELINE` ranks as
before.
- `ClauseKind::AshubhaYoga` (`ASHUBHA_YOGA`): each of the day's
  dagdha, visha, hutashana and yamaghanta yogas over the part of the
  day its limb held (Muhurta Chintamani, Shubhashubha-prakarana
  vv. 8–9; C760). Every binding reads it (`AshubhaYogaClause`).

**The inauspicious weekday yogas: dagdha, visha, hutashana, yamaghanta.**
**Numbers:** none for a day, whose hash does not change; a rule set
holding the two new births reports them.
- `omen::ashubha_yogas`, `omen::tithi_yogas` and `omen::yamaghanta`, and
  `Panchanga::ashubha_yogas`: the tithis and nakshatra Muhurta
  Chintamani's Shubhashubha-prakarana vv. 8–9 shun on each weekday, one
  span for each limb that makes one (C760), as the catalogue kind
  `ashubha_yoga`, named in English and Nepali.
- The C boundary writes the span section `ashubha_yogas`; every binding's
  day reads it (`ashubha_yogas`, `ashubhaYogas`).
- `BPHS_BIRTH_IN_DAGDHA_YOGA` and `BPHS_BIRTH_IN_YAMAGHANTA` (BPHS ch. 85
  v. 3) join the inauspicious births.

**The avama birth: a birth in a tithi that touches no sunrise.**
**Numbers:** a rule set holding `BPHS_BIRTH_IN_AVAMA` reports it for a
birth in a kshaya tithi; nothing else moves.
- The rule language gains `birth-in-kshaya-tithi`, and the chart's
  panchanga `tithi_kshaya`, read from the birth day's sunrises.
- `BPHS_BIRTH_IN_AVAMA` (BPHS ch. 85 v. 3, ch. 88; C759) joins the
  inauspicious births.

**The homa ahuti: whose mouth a day's oblation falls in.**
**Numbers:** none for a day not asked; a day asked for it carries
`homa_ahuti` and hashes with it.
- `omen::ahuti(sun, moon)` and `omen::HOMA_AHUTI`: the Moon's nakshatra
  counted in threes from the Sun's gives Sun, Mercury, Venus, Saturn,
  Moon, Mars, Jupiter, Rahu, Ketu (Muhurta Chintamani,
  Nakshatra-prakarana v. 35; C751).
- `AlmanacRequest::with_homa_ahuti()` gives each day `homa_ahuti`, one
  span for each stretch the Moon's star and the Sun's both held. The C
  boundary asks with `TS_PANCHANGA_HOMA_AHUTI` and writes the span
  section `homa_ahuti`; every binding takes the option (`homaAhuti`,
  `homa_ahuti`) and reads the day's shares.

**The ghata chakra: what strikes a native, by the Moon sign.**
**Numbers:** a muhurta search against a native gains `GHATA` clauses,
so its windows' clauses and hash change; no shipped rite bars them, and
nothing is ranked differently under `TEXTS` but by the clauses added.
- `teistro_matching::Ghata::of(moon_sign)`: the Moon sign, tithi class,
  weekday and nakshatra that strike a native, Muhurta Chintamani's four
  rows (*Yatra-prakarana* XI vv. 27–30; C758).
- A day read against a native reports each as a `GHATA` clause with its
  `row`, against the time, over the span its member held. A rite that
  will not have it bars `"GHATA"`; the text keeps it out of marriage.
- Every binding reads the clause (`GhataClause`).
- The avakahada carries the same four as `ghata`, so a janma patrika
  prints its ghata chakra from the chart; the `avakahada` section gains
  four columns and every binding reads `avakahada.ghata`. **Numbers:** a
  chart document carrying its avakahada changes its hash.

**The Kali year beside the Vikrama and Shaka.**
**Numbers:** a lunar year, in `years` and in a sankalpa, gains `kali`,
so the hash of an answer carrying one changes; every other value is as
before.
- `LunarYear.kali`: the years elapsed of the Kali age (*kali-gatābda*),
  the Shaka year plus 3179, as Sewell and Dikshit's tables count it
  (C757): VS 2082 is Kali 5126. Every binding reads it.

**The Moon's stay in its nakshatra, with the bhayat and bhabhoga.**
**Numbers:** a chart document that carries its `moment` gains
`moment.nakshatra`, so its hash changes; every computed value is as
before.
- `Moment.nakshatra` (`MoonStay`): when the Moon entered the nakshatra it
  holds and when it leaves it, searched in the chart's own frame and
  zodiac, with the bhayat and bhabhoga in ghatis of 24 minutes (C756);
  `None` on a tropical chart. The `moment` section gains the stay's
  edges and the two counts, and every binding reads them.

**The Kuja dosha's lifts, as clauses.**
**Numbers:** none by default; nothing is lifted unless the rules name a
lift, and the dosha itself reads as before.
- Each side of a match now reports every lift that holds (`held`) and
  whether one the rules count lifts it (`lifted`): BPHS ch. 80 v. 47's
  benefic aspect or conjunction and vv. 48–49's dosha in both charts
  (`KujaLifts::PARASHARA`, rank 1), and the five lifts the almanacs
  printed in Nepal give (`KujaLifts::PRINTED_IN_NEPAL`, rank 4).
  `KujaRules.lifts` names the lifts; the marriage dosha list's Kuja
  entries carry the side's `lifted` (C288, C755).
- A founded chart gives the Sun's, Mercury's, Jupiter's, Saturn's and
  Rahu's signs (`KujaNative::with_sky`). The `kujas` section gains each
  side's `held` bit set and `lifted`, after its earlier columns.
**Eight more of Raman's elections, and a rite held in part of the day.**
**Numbers:** none; the shipped rites answer as they did, every one's
`hours` being `ANY`.
- `RAMAN_KARNAVEDHA`, `RAMAN_CHUDAKARANA`, `RAMAN_VIDYARAMBHA`,
  `RAMAN_YATRA`, `RAMAN_TRADE_PURCHASE`, `RAMAN_SELLING`,
  `RAMAN_NEW_CLOTHES` and `RAMAN_VEHICLE` (*Muhurtha*, chs. IV, VIII, X,
  XI and XIV), each over the general shuddhi, each listing what its
  chapter asks and the SDK does not judge: a journey's direction, the
  child's age, a graha fortified.
- `ActivityRules.hours`, `ANY`, `DAYLIGHT` or `FORENOON`: the part of a
  day a rite is held in, which the search cuts alone. The ear boring is
  never at night and the tonsure always in the forenoon. Left out of a
  request's rules, it is `ANY`.
- A muhurta request names where a journey goes (`direction`,
  `MuhurtaRequest::towards`), and `ActivityRules.shool` the ghati each
  weekday's disha shool is lifted at: `RAMAN_YATRA` towards the day's
  shool opens past 22 ghatis on Thursday, 12 on Tuesday and Wednesday,
  15 on Friday and Sunday and 8 on Saturday and Monday.
- `teistro_muhurta::Request` has a `direction` field, which a struct
  written out in full now names (`direction: None`).
**The A/B re-measured: yogas faster than the baseline, a third less memory.**
**Numbers:** none; a measurement, not a computation.
- On a quiet machine the SDK takes 0.55× the baseline's time for `yogas`
  (4.8 ms against 8.7 ms), so nothing is listed as slower; peak resident
  memory is 186 MB against 298 MB.
- PyJHora's Vimshottari rung gains a `source` row: the SDK told the true
  ayanamsha PyJHora casts with agrees on every start within a day (median
  0.10 d, worst 0.32 d), so the 1.2-day gap under `timed` is the mean
  ayanamsha the root takes, not the dasha.
- The day's remaining difference is the polar births (a method); with the
  refracted upper limb at the root, `timed` agrees on 99.2% of day facts.

**Node gives a chart's bytes back when the chart is collected.**
**Numbers:** none; the bytes are the ones the library wrote.
- Every blob the Node addon hands back (`chart.found`, `positions`, the
  panchanga days, `intl.render`, `naamMilan`) is a copy the JavaScript
  heap owns. It was an external `Buffer`, freed by a finaliser Node runs
  on a later turn of the event loop, so a synchronous loop held each
  chart's bytes until it yielded: over 10,200 charts asking every varga
  and the Vimshottari, 638 MB at its peak and climbing 45 KB a chart, with
  a heap of 67 MB. It is now 190 MB at the peak and flat from the
  2,000th chart; the Rust core over the same loop is 28 MB, and Python's
  69 MB. The A/B's memory row (466 MB against the baseline's 297 MB) was
  this, and is measured again on its next run.

**A chart read by rule is three to four times as quick.**
**Numbers:** none. The month's new moons are the wide searches' to the bit
(a unit test against them on the test sky, and 9,489 days of 1800 to 2399
under five profiles hashed before and after), and the rules answer as
they did.
- A rule request's set is checked once a process: `RuleRequest::rule_set`
  over the five shipped sets cloned and walked 3,130 rules on every call,
  8.6 ms, longer than reading them; it is now 0.014 ms, the shipped
  selection kept (up to sixteen) and its rules shared.
- A rule naming another is found through `RuleIndex`, the set's keys in
  order, rather than by reading the set through: 2,473 references in the
  shipped sets. `Evaluator::with_indexed_rules` takes it, and answers as
  `with_rules` does.
- The lunar month a day belongs to searches for its new moons only where
  the Moon's age at the day allows them (`limb::lunar_month_span`), a
  third of the samples; a panchanga day over spread dates is 14% quicker.
- Measured on a found chart with every shipped set at Kathmandu: 12.0 ms
  to 3.3 ms on a repeated instant (the baseline engine's yogas request is
  5.9 ms), and 16.5 ms to 11.8 ms over dates a month apart, where fitting
  the Moon's segments is most of what is left.

**An eclipse says its sutak.**
**Numbers:** an eclipse answer gains `vedha` on each eclipse, so every
eclipse section's content hash moves; no eclipse's instants do.
- Each eclipse the almanac answers carries its `vedha`, the sutak, under
  `panchanga.eclipse_vedha` (`03-design/muhurta.md` §4.1.1): from when
  food is given up to the eclipse's end as seen, or the body's next
  rising when it set eclipsed; `None`/`null` where the place does not
  see it. The window is the muhurta search's `ECLIPSE_VEDHA` blackout,
  read by the one function both now share
  (`season::vedha_over_days`); under `nepali-default` 2025-09-07's is the
  committee's 13:11 to 01:41. `vedha` on `LunarHere`/`SolarHere`, and on
  every binding's eclipse.

**A day says when its sankranti's punya kala falls.**
**Numbers:** every settings hash moved with the new knob, and a day whose
daylight holds a punya kala, some twelve a year, gains it in its
document, so its content hash moves; no other day's does.
- *The punya kala* (`03-design/panchanga-day.md` §21.5, C752 to C754):
  the window around the Sun's entry into a sign for the bath and the
  gifts, by the *Dharmasindhu*'s ghatis (sixteen before or after, thirty
  before Karka, forty after Makara, fifteen either side of the
  equinoxes), clipped to the daylight, a side that would be night turned
  over, a night's entry giving the half day nearest it and the ayanas
  their own days. `panchanga.punya_kala` chooses the table:
  `DHARMASINDHU`, `HEMADRI` (the *Nirnayasindhu*'s) or `MADHAVA`. It is
  `Panchanga::punya_kala`, on the day the window falls, the
  `punya_kala` section, and `punya_kala`/`punyaKala` on every binding's
  day; `teistro::punya` has the rule for an entry a consumer holds.
- Not built: the maha punya kala, which no text in hand gives (C754).

**A day says where fire and Rahu stand.**
**Numbers:** none. No answer moves: the panchanga blob gains two
sections and the catalogue a kind.
- *The agni vasa* (`03-design/panchanga-day.md` §21.4, C748): where fire
  dwells for a kamya homa, from the tithi and the vara by Muhurta
  Chintamani's Nakshatra-prakarana v. 36, one span a tithi, as the new
  catalogue kind `agni_vasa` (`PRITHVI`, the favourable one, `SVARGA`,
  `PATALA`), named in English and Nepali. `Panchanga::agni_vasa`, the
  `agni_vasa` section, and `agni_vasa`/`agniVasa` on every binding's day.
- *Rahu's walk* (C749): the eight directions Rahu stands in over the
  daylight, an eighth each from the east, by Jyotirnibandha p. 337.
  `Panchanga::rahu_vasa`, the `rahu_vasa` section, and
  `rahu_vasa`/`rahuVasa` on every binding's day; none at night, the verse
  naming none.
- Not built: Shiva vasa, which no text in hand gives (C750), and the
  homa ahuti, which waits on the Sun's nakshatra spans (C751).

**A festival day says when its rite is done.**
**Numbers:** a festival answer under the `NEPAL` or `NEPAL_PANCHANGA`
pack moves, hash included: Ghatasthapana's, Bhai Tika's and (in
`NEPAL_PANCHANGA`) Phulpati's observances gain `sait`. Every day is as
before, and an answer under any other pack is byte-identical, as `sait`
is left out when no rule elects one.
- *Saits* (`03-design/festival-sait.md`). A `SaitRule`, keyed by its
  festival rule and carried in a pack or a request's `rules` (a JSON item
  with `windows`), names the text's windows in order (ghatis from
  sunrise, day or night muhurtas, a fifth of the day, pradosha), what
  each avoids (a tithi's first nadis, a nakshatra or yoga by quarters, a
  kaala, bhadra), the rising sign it prefers by modality in a lagna free
  of the grahas named, and which candidate it takes. The observance's
  `sait` lists every candidate with its lagna and navamsa, the one
  chosen and the instant an almanac prints. The rising is the lagna
  table's own (`Founder::lagna_table_ascendant`), so the committee's
  saits read the sphere's Lahiri ascendant as its printed table does.
- *Measured against the print* (`festival-measured.md` §8): the 6
  printed times shipped rules cover fall in the elected navamsa on both
  skies, the middle within 4.4 minutes; the Sun's lagna barred (C747)
  and each rule's choice (C746) are each measured against the reading
  they were chosen over.
- `lagna_cuts` moved to `teistro_panchanga::rising`, which the festivals
  read in every build; `teistro_muhurta::window` re-exports it.

**A day an authority decides is laid over the rules, and explained.**
**Numbers:** none. A festival answer asked without published sets is
byte-identical, hash included: every new field and list is left out when
empty. A feed asked without sets writes the same bytes.
- *Published sets* (`03-design/published-overrides.md`, the brief's
  P2-4). `FestivalRequest.published` takes sets of `SET`, `WITHDRAW` and
  `ADD` entries, each day in any calendar, placed on its rule's
  occurrence within seven days and refused by name when it names no
  carried rule, lands on two occurrences or reuses a key. A decided day
  carries `published` (status, publisher, set, version, source and the
  rule's own day when it differs); the answer gains `added`, `unplaced`
  and `applied`, the last with each set's SHA-256, so a stored answer
  says which data made it. In every binding, through the parity runners.
- *Signed packs* (feature `signed-packs`, on by default).
  `PublishedSet::from_signed` checks a detached Ed25519 signature over the
  pack's exact bytes with `verify_strict` (`ed25519-dalek` 3, default
  features off) against a key the app fixes at its build: the SDK embeds
  none. A version under the newest applied is refused, so a replayed pack
  cannot roll a correction back. `ts_published_verify`, and
  `publishedFromSigned` in every binding, against one vector made from a
  fixed seed.
- *Why a published day differs.* `AlmanacArea::published_reasons` asks
  again under each of the caller's places, then another sky (the
  committee's Surya Siddhanta beside a modern one), then each shipped
  pack's rule of the same key, and names the first change that gives the
  published day, else the publisher's own choice, listing every change
  tried. `ts_almanac_published_reasons`, and `publishedReasons` in every
  binding; the agent server's `almanac.publishedReasons` tries the places
  and the packs over its one engine.
- *Signed packs* are the `signed-packs` feature, on by default beside
  `full` rather than in it, as it turns on no crate of its own; the wasm
  package's full module keeps it and a profile's module leaves it out.
- *The feed* says "Published by" its publisher, set, version and source
  for a decided day, leaves a withdrawn one out with its parana, and
  writes an added day as an event.
- *Measured against the print* (`festival-measured.md` §7): the
  committee's 589 printed VS 2082–2083 rows laid as a set over the modern
  sky give every placed day as printed; 11 are unplaced, and the
  committee's sky is the reason for 48 of the 49 days the set moved.

**The defaults follow the sources they name.**
**Numbers:** every shipped profile's hash moves and its version is bumped
(nepali-default and nepali-committee 5, parashari-classical 3,
surya-siddhanta 2, kp-default 2, western-tropical-default 3,
conformance-baseline 11), because the settings gain `strength.moon_paksha`
and `strength.bhava_division`. What else moves, by profile:
- *Sunrise.* The root's modern sunrise is the upper limb with standard
  refraction (`UPPER_LIMB_REFRACTION`), the observable rise that Drik
  Panchang, Swiss Ephemeris and the almanacs print, where it was the
  centre on the geometric horizon: every sunrise is 3 to 4 minutes
  earlier at low and middle latitudes (0.83° of depression), and every sunset later, so a day part, a
  tithi at sunrise or a festival day that sat within those minutes of a
  sunrise can move. nepali-default takes the centre with refraction, the
  convention Nepal's daily print matches to a median 0.4 minutes (C39):
  2 to 3 minutes earlier than before (0.57°). nepali-committee,
  conformance-baseline and the text's sunrise under surya-siddhanta are
  unchanged; surya-siddhanta now pins the text's convention instead of
  inheriting it. Measured moves: one of 91 Vaishnava paranas over 36
  years at Kathmandu (2031-11-25) no longer meets its nakshatra bar, and
  Delhi's sunrise on 16 June 2025 now falls before Gemini rises, so 15
  June has 12 lagna cuts, not 13.
- *Shadbala.* The root is Sripati's reading as B.V. Raman works it (the
  Hindu kranti table, the Sun's Ayana and the Moon's Paksha doubled with
  no luminary Cheshta, the plain quarter Drik, Sripati's required rupas,
  male–neuter–female drekkanas, Ishta and Kashta as square roots), which
  reproduces Raman's Example 56 to a median 0.0 and a worst 0.2 virupas.
  The former root counted the Sun's Ayana three times and the Moon's
  Paksha four. `ShadbalaRules::BPHS` is rebuilt to ch. 27 as the Sanskrit
  reads it: 45/30/20/15/10/4/2 for the vargas with the moolatrikona in
  each (`saptavargaja: TEXT`), the luminaries' Ayana and Paksha once
  (`sun_ayana: ONCE`, the new `moon_paksha: ONCE`) and repeated as their
  Cheshta, and the khanda kranti 45/33/12 (`kranti: KHANDA`). A request
  that spells its strength knobs out answers as before.
- *Bhava bala.* The root reads the bhavas of the chalit, from the
  angles (Raman, Art. 29; `bhava_division: CHALIT`), with Sripati's Dig
  and the sphuta Drishti, where it read the placement division's
  madhyas (whole signs at the root). conformance-baseline keeps the
  placement division (`PLACEMENT`).

**A polar season's seams keep their days in order.** **Numbers:** none
outside a polar season's two edge days. Under `CIVIL_MIDNIGHT` a day's
sunrise is found by its own rule, not the clock's date, so the sunset
before a midnight sun can fall after the synthesised midnight that
begins it, and the sunrise after one before the midnight that ends it;
the day between then ended before it began, and every almanac call over
it was refused with `INVALID_ARG` (Rovaniemi, 3 June 2027; Tromsø, 29
July 2027 under the new sunrise). The synthesised bound now gives way to
the real event, so consecutive days touch across both seams.

**A polar birth keeps its points.**
**Numbers:** none for any chart that answered before. A birth under the
midnight sun or the polar night counted from its nearest sunrise is more
hours from it than the verses count a time lagna (36), and the whole
points section, so the whole chart, was refused. The bhava, hora, ghati
and pranapada lagnas are now `withheld`, each with its status and
reason, and the other fifteen points answer; Gulika, Mandi and their
four siblings are withheld the same way for a day with no arc to divide.
A rules reading of such a chart lists `points` as unreadable, as it did
for a chart read without them. `withheld` is absent when empty, so no
existing document or hash moves. The elapsed-time refusal now says which
polar-day policy counts the day from civil midnight.

**The A/B against the baseline engine is in depth, and judges accuracy.**
**Numbers:** on this machine, per request, the SDK takes 0.19× the
baseline's time for a chart, 0.09× for a day, 0.64× for the whole chart,
0.03× for a month of days and 0.42× for a batch of ten, and **2.13×** for
the yogas, whose shipped Nabhasa set carries about 2 500 of its 3 130
classical rules; that request is listed with a 2.5× bound. A chart on 10
worker threads answers 4 165 a second (the baseline dies of SIGSEGV on two
or more threads; 975 a second in 10 processes); the whole chart's p99 is
42.8 ms against 72.1 ms; a cold process opens in 152 ms against 911 ms;
the SDK's peak resident set is 466 MB against 298 MB, its settled heap
8.9 MB against 46.0 MB. `bench/ab.mjs` now times fourteen requests
interleaved (the muhurta search and the tithi calendar are dropped as
other work), then load, tail, cold start and memory in processes of
their own. Every answer is read into facts and the two sides compared
field by field under the timed profiles and under `conformance-baseline`:
a chart agrees on 54.5% of its facts as timed and 100.0% cast as the
baseline casts, the gap being the Moon's centre and the ayanamsha's
basis. Each side is held to a reference neither computed: both match
Swiss Ephemeris at their own conventions but for the SDK's lagnas of
2350 and 2399 (7 to 12″, its IAU 2006 sidereal time) and the baseline's
KP cusps at 64.8° N; given Sripati's readings the SDK reproduces Raman's
seven Shadbala totals within 0.7 virupas; on Charak's worked year it names
all seven offices and the baseline three; on *Kalaprakasika*'s lists the
SDK is right on all 165 and the baseline on 92.1%. `check-ab` holds every
share to the floor the record measured and each request's named cause to
the record (`xtask/src/ab/accuracy.rs`).

**A message that renders another takes its parameters.**
**Numbers:** none. `sdk.calendar.JULIAN.date.full` is
`{sdk.calendar.GREGORIAN.date.full :msg}`, and `:msg` renders its target
with the caller's own parameters, but the generators typed a message by
the parameters it names itself, so the Julian and mixed-calendar dates
and month names were unit structs (and parameterless accessors in every
binding) that could only render warnings. A message now takes the
parameters of every message it reaches through `:msg`, its own type
winning where both name one; the ten affected accessors in Rust,
TypeScript, Dart, Python and Java gain the Gregorian ones' fields.

**Every crate has a run example on every public item.**
**Numbers:** none. `teistro-ffi` (265 items), `teistro-scenario` (5),
`teistro-test-adapter` (2) and `teistro-test-allocator` (7) join the
crates `check-doc-examples` holds there, forty-six in all: every crate in
the workspace but the two spikes. The C entry points' examples call them
from Rust as a C caller would, sizing each record and freeing what the
library hands back, and the description's extractor leaves them out of
the header and the bindings as it leaves out every Rust example.
`TsChartRequest` gains `Default`, every field zero, so a Rust caller
names only the fields it means; `TsZoneSpec` already had one. Writing
them found `encode`'s documentation split in two, its opening sentences
sitting above `Composed`, whose own said it held three sections when it
holds every section composed beside the numbers; both are mended.

**`teistro-idl` writes its validator corpus in its own order.**
**Numbers:** none; every checked-in file is unchanged. `validators::corpus`
builds the corpus as a `serde_json::Value`, whose keys keep their order
only under serde_json's `preserve_order`, and the crate never asked for
it: `teistro-intl` turns it on in every build that ships, but built alone
the crate wrote the corpus with its keys sorted, a different file from
the one `cargo xtask gen ffi` checks in. The crate now asks for the
feature itself.

**`teistro-idl` has a run example on every public item.**
**Numbers:** none. Its 217 items join the crates `check-doc-examples`
holds there, forty-two in all. An emitter's example compares its output
with the file `cargo xtask gen ffi` checks in, or, for Java's and Node's,
whose files are written from more than the emitter, holds what it writes
for a named member. Writing them found the corpus order
above.

**`teistro-intl` has a run example on every public item.**
**Numbers:** none. Its 420 items join the crates `check-doc-examples`
holds there, forty-one in all. The generated `messages` module carries
one per message, written by `cargo xtask gen intl` from sample values
and rendered from the SDK's sources; a message naming no entity is held
to rendering with no warning, while one naming an entity is not, its
text in a form being a pack's to give. `RustPaths` gains `examples`, the
module the examples import from, `None` for a consumer's own generated
code. Writing them found the Julian date above, and that `Model::keys`
is in source order rather than sorted, which its documentation now says.

**`teistro-astro` has a run example on every public item.**
**Numbers:** none. Its 408 items join the crates `check-doc-examples`
holds there, forty in all. The examples run on the analytic test
provider and say so where it is not the sky: its Sun is a couple of
degrees from the real one, every body is at one au and placed only as
it is seen, so the solar eclipse examples move the Moon to its mean
distance before they search, and an astrometric placing over it is
shown refused. The horizon examples stand at Kathmandu on the June
solstice of 2024, and the lockstep ones check that a search run in a
round answers what the same search answers on the spot, to the bit.

**`rise_set::Outcome` is removed.**
**Numbers:** none. The enum said it was what a horizon search failed
with, but no function returned it and nothing outside its own
re-export named it: every search answers `Option<HorizonEvent>`, `None`
for an event absent from the window. A type a caller could import and
never receive is gone rather than given an example.

**`PrecessionModel` is written as its key.**
**Numbers:** none. serde spelt the four models `VONDRAK2011`,
`IAU2006`, `IAU1976` and `NEWCOMB`, while `key()`, which provenance
stamps, spells `VONDRAK_2011`, `IAU_2006` and `IAU_1976`. Nothing reads
or writes the serde form yet, so the two are made one now, before
something does: serde takes the key, and the type's example checks all
four.

**`teistro-rules` has a run example on every public item.**
**Numbers:** none. Its 301 items join the crates `check-doc-examples`
holds there, thirty-nine in all. The examples build their charts in
place, every body at Aries 15° and one moved at a time, so a reader sees
which placement makes a condition hold; the longevity spans are read
where the verses give the answer outright (seven eighths of the
Chakrayus years with every graha at Aries 15°), and the shipped packs
are checked to name only the rules and tables they ship.

**`teistro-tajika` has a run example on every public item.**
**Numbers:** none. Its 192 items join the crates `check-doc-examples`
holds there, thirty-eight in all. The examples read Charak's printed
charts where he gives one: the Example Chart's forty-first year for the
aspects, sahams, strengths and yogas, its Mudda and Patyayini tables
for the annual dashas, and Chart VII-1 for the lord of the year, so a
reader sees each function give the source's own answer.

**`check-mutants` holds each equivalent mutant to its line.**
**Numbers:** none. `.cargo/mutants.toml` names each mutant no test can
catch by line and column, and the doc examples added to dasha, vargas
and strength had moved fourteen of them: their mutants were made again,
and the pull request's own run found the one on a line it touched. All
fourteen follow their code now, and fast-check's `check-mutants` reads
every entry against the source, failing one whose column no longer
starts its operator or whose line has left its function.

**`teistro-ephemeris-builtin` has a run example on every public item.**
**Numbers:** none. Its 68 items join the crates `check-doc-examples`
holds there, thirty-seven in all. The tables and Pluto's fit are
generated, so their examples are written by `ephemgen` and `pluto` and
the modules regenerated: VSOP87A (CDS VI/81) and ELP2000-82B (CDS VI/79)
reproduce every committed coefficient to the byte, and the compact
tier's last checkpoint moves in its seventeenth digit. Each example
holds for every tier: a tier's truncation inside its own target, its
term counts and bytes against its arrays, the Earth 0.983 au out at
J2000 and the Moon between perigee and apogee. `ephemgen` no longer
writes the no-tier refusal into the tables' module: the crate root
makes it and leaves that module out, so the copy could never fire, and
the committed module had dropped it by hand.

**`teistro-mcp` has a run example on every public item.**
**Numbers:** none. Its 35 items join the crates `check-doc-examples`
holds there, thirty-six in all. Each server example asks under the
stateless revision and reads the reply back: a program's own tool
answered and refused, a pack and a dasha system registered, tasks,
cancellation before a request begins, a message past its bound, and
one POST through the HTTP transport on a loopback port. Loading an
adapter needs a file the operator installed, so that one example is
compiled and not run.

**`teistro-ephemeris-kit` has a run example on every public item.**
**Numbers:** none. Its 73 items join the crates `check-doc-examples`
holds there, thirty-five in all. The kit's checks run over the analytic
test provider; the corpus and JPL examples write a corpus of no charts
to a temporary directory and remove it, and the report examples build
one in memory, so none needs the fixtures submodule.

**`teistro-research` has a run example on every public item.**
**Numbers:** none. Its 44 items join the crates `check-doc-examples`
holds there, thirty-four in all. The studies are small enough to check by
hand: four cases of five against one of ten charts gives 52 of the 252
choices two-sided and 26 one-sided, four subjects each at its own
event 1 of the 24 pairings, and four self-matched subjects 1 of the 81
placements; the generator is held to SplitMix64's published sequence
from a zero seed.

**`teistro-panchanga` has a run example on every public item.**
**Numbers:** none. Its 226 items join the crates `check-doc-examples`
holds there, thirty-three in all. The almanac's examples read Wednesday
25 November 2026 in Kathmandu over the analytic test provider, and its
first year a death at that noon; the limb examples read the same sky in
Lahiri's zodiac and assert what any sky must give, spans that join and
a lunar month of 29.2 to 29.9 days. The ashauch, festival, omen and
period examples run on synthetic days whose answers the rule fixes, a
Sunday's rahu kaala in its last eighth and Hasta on a Sunday making
Amrit Siddhi.

**`teistro-dasha` has a run example on every public item.**
**Numbers:** none. Its 294 items join the crates `check-doc-examples`
holds there, thirty-two in all. The nakshatra examples run a Moon a
third into Anuradha, two thirds of Saturn's nineteen years to run; the
rashi and Jaimini ones a chart with Rahu opposite Ketu and Mercury and
Venus beside the Sun, where Saturn in Aquarius counts to Rahu under
BPHS and the recording engine takes Saturn himself.

**A muhurta search's ingresses lie inside the day they were asked of.**
**Numbers:** none. `Sources::ingresses` over a day returned, for each
slow graha that held its sign through it, the two ends of the search's
own reach, a day either side: twelve instants outside the window, none
of them an ingress. `ProviderSources` now keeps the instants inside
the window, as the method says. The search cut its windows only inside
the day, so no answer changes; a caller of the method itself sees the
sixteen instants become four.

**`teistro-muhurta` has a run example on every public item.**
**Numbers:** none. Its 127 items join the crates `check-doc-examples`
holds there, thirty-one in all. The examples search Kathmandu's late
November 2026 over the built-in ephemeris, and the doc example of
`Sources::ingresses` is what found the instants above.

**Two more crates have a run example on every public item.**
**Numbers:** none. `teistro-hellenistic` (94) and
`teistro-rectification` (176) join the crates `check-doc-examples`
holds there, thirty in all. Mars's dignity example reads his two
mutual receptions in one figure, with Venus by house and with Saturn by
exaltation (Lilly's 5 and 4). The rectification examples run the
baseline over a small orrery that keeps its nodes opposite.

**Eight more crates have a run example on every public item.**
**Numbers:** none. `teistro-kp` (24), `teistro-lalkitab` (57),
`teistro-matching` (69), `teistro-prashna` (48), `teistro-remedies`
(47), `teistro-serial` (63), `teistro-siddhanta` (102) and
`teistro-western` (87) join the crates `check-doc-examples` holds
there, twenty-eight in all. The remedies examples place Ketu opposite
Rahu, as a sky must; the western ones read Lilly's p. 181 antiscia
figure and Leo's p. 47 midpoint.

**Six more crates have a run example on every public item.**
**Numbers:** none. `teistro-aspect` (60), `teistro-gochar` (110),
`teistro-interpret` (34), `teistro-points` (54), `teistro-state` (52)
and `teistro-strength` (50) join the crates `check-doc-examples` holds
there, twenty in all. The strength examples quote Raman's printed
answers for his Standard Horoscope (Mercury's Shadbala 537.02 virupas,
Mars alone short of Sripati's requirement, the first bhava's 473.39);
the gochar ones Phaladeepika ch. 26's houses and vedhas.

**`teistro_strength::sample` holds Raman's Standard Horoscope.** 16
October 1918, 2h 6m 16s p.m. LMT at 77° 35′ E, Makara rising, as
*Graha and Bhava Balas* works every component on it:
`standard_horoscope()` for the Shadbala and `standard_bhavas()` for the
Bhava bala. The crate's own Sripati test reads it from there rather
than building its own.

**A Dart leak test waits for the finalisers.** The test of a context
dropped undisposed read the allocator once after a collection, and on a
loaded machine read 1.2 MB, 4.2 MB and 2.8 MB with nothing leaked. It
now collects until two reads agree within 4 KiB, as the Java and Node
tests do.

**Nine more crates have a run example on every public item.**
**Numbers:** none. `teistro-chart` (87), `teistro-geometry` (59),
`teistro-houses` (42), `teistro-numerology` (31), `teistro-pakshi` (34),
`teistro-port-timezone` (13), `teistro-rashifal` (18),
`teistro-render-svg` (20) and `teistro-vargas` (45) join the crates
`check-doc-examples` holds there. The numerology examples are Balliett's
and Cheiro's worked figures (Lloyd George 16, by letters 43); the pakshi
ones Agastya's and Ayyar's tables (a bright Wednesday's first eater by
day is the owl).

**`teistro_chart::sample` founds a chart to try things on.** Kathmandu at
05:45 on 21 June 2024 over the test provider, under the default
profile: `sample::foundation()` for the chart, and `Sample::founder()`
for a founder that answers transits, lagna tables and batches. Every
crate above the foundation documents itself with it rather than
founding its own in each example. It is not the sky: the test provider
computes no astronomy.

**`teistro_port_timezone::FixedZone` is a zone at one offset.**
`FixedZone::new("Asia/Kathmandu", offset)` answers every instant with that
offset, abbreviated as tzdb writes a numeric one (`+0545`): what a
caller pinning a zone, or a test, needs without a time-zone database.

**A pakshi day's yamas meet to the bit.** **Numbers:** a yama's end
could stand one ulp before the next one's start (0.7999999999999999
against 0.8), so `pakshi::now` could find an instant in no yama. Each end
is now computed as the next start is; a reading's yama ends may move by
that ulp, and its hash with them.

**A kept block in a doc comment no longer swallows what follows it.**
The IDL's example filter took a `text` block's closing fence for the
opening of a Rust example, and dropped the rest of the comment. No
generated file changed, since no boundary item had such a block; MCP's
schemas now use the same filter rather than a copy.

**Every public item of `teistro-core` has a run example, and an example
no longer reaches what a binding or a model reads.** **Numbers:** none;
rustdoc counts 887 such items, and all 887 have one. The catalogue's
generator writes the examples for every kind it emits, so a member added
to a kind is documented with the same examples as the others. Each kind's
enum, attributes and resolver shows a real member: Yoni's Horse is
hostile to the Buffalo. The settings macros give every group, its
patch and every knob an example. The hand-written ones cover the
quantities, `Nas` (280.5° is Capricorn, Shravana, pada 84 of 108),
canonical JSON (`1e-6` written `0.000001`, `-0` written `0`) and the
answer key, which moves with the provider's data and not with its
flags. All 1731 doctests run in about five seconds, merged.

Two generators used to copy a doc comment whole. The API description
did, so the Rust examples on `TimeScale`, `ProviderCode` and `Body`
were in `idl/api.json` and the C and Java reference pages. The MCP
server did too, so a tool list in full detail carried every type's
doctest. Both now leave fenced blocks out, and a test holds each to it.
`teistro-core` joins `check-doc-examples`' list.

**The settings accept `CENTRE_REFRACTION` with an air of its own.**
**Numbers:** none for a profile that ships. `Sunrise::refracts()`
counted only the two limbs. So a sunrise taken at the disc's centre
with refraction was refused an `Atmosphere`, though the horizon applies
one to it as it does to the limbs, and a consumer could not ask for
that sunrise at a local pressure and temperature. The refusal now names
the three conventions that refract, and `CENTRE_NO_REFRACTION` is still
refused one.

**One validator corpus holds every binding and the Rust newtypes alike**
(`docs/03-design/validator-corpus.md`). **Numbers:** none. `cargo xtask
gen ffi` writes `idl/validators.json` from the description's branded
quantities: latitude, longitude and altitude. It lists each one's
bounds, the doubles just inside and just outside each bound, NaN, the
infinities and ±1e308. The Rust constructors, Node, Python, Dart and
Java all read it and accept and refuse the same values. The Rust
newtypes keep their own constants, so this is the first check that
holds the description to them.

**An altitude's constructor says "an altitude".** **Numbers:** none.
The Python, Dart and Java emitters wrote "A altitude" in the generated
docs and "a altitude is [-500,12000]" in the refusal. They now pick the
article as the TypeScript emitter already did. The corpus emitter also
names a brand whose range is not two numbers instead of panicking
inside the generator.

**Each crate's branches have a floor, and the floors name the toolchain
that counted them.** **Numbers:** branch floors run from 60% to 100%;
`time` is at 70% and `houses` and `ephemeris-kit` at 60%. Verify's
coverage job now measures with `cargo +nightly-2026-10-21 llvm-cov
--branch`, which counts lines differently from stable: `intl` went from
8848 counted lines to 8504. So `coverage.json` records `counted_by`, and
`check-coverage` requires verify to measure with that toolchain. A
record another toolchain counted is re-based by the next run rather
than compared with main's. The move lowered seven line floors by 1 to 3
points, for `ephemeris-kit`, `intl`, `numerology`, `rashifal`,
`remedies`, `research` and `sdk`, and raised seven.

**The Java and Dart bindings are held to giving back their native
memory.** **Numbers:** a planted leak of one context a cycle fails both at
about 21 KB a cycle; the budget is 64 KiB over 500 cycles. They read the
C allocator's bytes in use as the Python test does, through FFM and
`dart:ffi`: `malloc_zone_statistics` on Apple silicon and `mallinfo2` on
glibc. Java covers closed and dropped contexts and a chart with
positions; Dart covers disposed contexts and the same answers. Dart's
leak file runs on its own, because `dart test` runs files side by side
in one process.

**Every time-zone policy is tested on a real transition.**
**Numbers:** the zone module's untested lines fell from 119 to 69, and
its untested branches from 12 to 6. The new cases are:
- the quarter-hour Kathmandu skipped on 1 January 1986 (+05:30 to
  +05:45), refused or shifted;
- New York's 2024 spring gap and autumn overlap under each policy;
- a date with no time, read as noon or midnight, or refused;
- the leap second at the end of 2016, folded in UTC and at Kathmandu's
  05:44:60, and refused on 30 June 2017, which had none;
- a fixed offset;
- a lunisolar date given to `resolve`, refused.

Each instant was worked by hand from the tz database's zone lines.

**The ephemeris kit is shown to fail each fault it checks for.**
**Numbers:** ten faults, ten checks failed by name. One test provider
breaks one property at a time:
- a cell that is not a number;
- an answer that drifts from call to call;
- a longitude that depends on the batch size;
- doubled speeds;
- a stepped longitude;
- an instant outside the coverage answered;
- an unoffered body answered;
- a declared DUT1 that fails;
- a declared Delta T a day off;
- capabilities with no name and an empty range.

For each, the suite asserts that the kit's check named for that fault
fails. Until now only a wrong obliquity was shown to fail.

**The kernels' mutation floors are re-recorded from a full run.**
**Numbers:** `dasha` went from 84% to 99% (220 survivors to 8), `rules`
from 87% to 99% (170 to 8), `strength` from 99% to 100%, and `vargas`
stays at 100%. The run is mutants run 40135052194, on 5c0d297e. A new
test now holds `shipped::packs` to every rule the build stages, each in
exactly one pack. Without it, `packs` could return six empty packs and
every test still passed.

**Every mutant the full run left is now killed or shown equivalent.**
**Numbers:** of the 16 survivors, 10 now fail a test and 6 are recorded
as equivalent, each with its reason.

The new tests:
- under `END`, every nakshatra, sign and Kalachakra timeline finishes
  with its birth cycle, and a row its text repeats for life (the
  Sudarshana chakra, BPHS ch. 74 v. 26) still runs a second cycle;
- a firdaria seventh has no children of its own;
- the lords from the Moon are given the maraka reason for a benefic
  lord or a malefic lord, never the other;
- Rasmi by the sign takes a twelfth in a great enemy's sign;
- the Samudaya and Bhinna spans convert from nakshatra years at 7/27.

**Every façade item that can carry an example carries one.**
**Numbers:** rustdoc counts 47 such items in `teistro`, and 47 now have an
example, up from 39. The eight new ones are the JSON record entry points
(`Record`, `Record::answer`, `Answered`, `Answered::json`,
`records::records` and `records::record`) and the two Julian-day helpers,
`jd_of_fixed` and `fixed_of_jd`. Each runs as a doctest. The record
examples convert a date to Bikram Sambat and show that an answer spells a
catalogue member as serde does, `BIKRAM_SAMBAT` rather than
`calendar.BIKRAM_SAMBAT`. `cargo xtask check-doc-examples`, in verify's
coverage job, keeps it so: it runs rustdoc's missing-examples lint as an
error over the crates it lists.

**Every public item of `teistro-time` has a run example.**
**Numbers:** rustdoc counts 91 such items, and all 91 have one, up from 2.
The examples cover the leap-second table (37 s from 2017), the time
scales, civil times, ghati-pala and hora, the local day (Kathmandu's on
1 January 2024, and a polar night at Tromsø refused or kept by the policy
asked for), the embedded tzdb (Kathmandu's +05:30 to +05:45 move, the
names suggested for a misspelt zone), and resolution through each
daylight-saving and unknown-time policy. `teistro-time` joins `teistro`
on `check-doc-examples`' list, so an item added without an example fails.

**Every public item of `teistro-calendar` has a run example.**
**Numbers:** rustdoc counts 162 such items, and all 162 have one, up from 7.
The examples are dated facts each calendar must reproduce: 1 Baisakh 2081
on 13 April 2024, with the engine's months for that year equal to the
committee's; the text's Makara sankranti on 15 January 2024; Losar 2024 on
10 February; 1 Chaitra 1946 Saka on 21 March 2024; 8 Falgun on
21 February in every Bengali year; the arithmetic Hijri year 1446 from
8 July 2024; and the adhika Shravana of August 1947. Writing them found
the samvatsara module's own prose wrong: it called a Jovian year "361
days and a little over eleven hours", when the text's mean Jupiter takes
361 days and about 38 minutes (a twelfth of 4332.32 days). The prose is
corrected and the example asserts the figure. `teistro-calendar` joins
`check-doc-examples`' list.

**Every public item of `teistro-port-ephemeris` has a run example, and
writing them found two dead ends.** **Numbers:** none; rustdoc counts 249
such items, and all 249 have one, up from 17. `export_provider!`'s
example, until now `ignore`, exports a provider and opens, binds and
closes it through its three symbols. The C structs are driven through a
real vtable over caller-owned arrays.

- **`Exported::bound()` answered `native_call` and `native_manifest`
  `Unsupported`.** It forwarded every other operation, so a provider
  driven through its own C path lost the engine's operations, though the
  vtable carries them. It now forwards both, and a unit test holds it.
- **The SDK misread the one real engine's manifest.** The Teimeris
  adapter's manifest writes the roles `in` and `out`, and spells a type
  `type`. The port's `Role` knew neither, so all 122 of Teimeris's outs
  read as unknown roles, which count as inputs. MCP's engine tools
  therefore offered `out_jd`, `major` and the rest as arguments. `Role`
  gains `In` and `Out`, and `NativeParam.kind` reads `type` too.
  `NativeParam` gains `optional` and `NativeFunction` gains
  `mutates_engine_state` (the manifest's `mutatesEngineState`), both of
  which Teimeris already writes. Node's `EngineParam` already had
  `optional`, and `EngineFunction` now has `mutatesEngineState`. MCP
  uses them: an engine tool lists its non-optional inputs as `required`,
  types `in` parameters from the plain C type (`double`, an integer,
  `string`, `T[]`), and is read-only and idempotent only where the engine
  says the call leaves its state alone.

One doctest also compared a JSON answer as text, and failed whenever
`teistro-mcp` was built alongside: its feature `preserve_order` changes
serde_json's key order. The example now compares the parsed value.

**The Node and Python suites run with the SDK under AddressSanitizer.**
**Numbers:** Node's six files and Python's 200 tests pass with every access
the SDK makes checked. A one-byte heap over-read planted in the addon,
then in the C library, failed every Node file that loads the addon and
the Python suite. `cargo xtask check-asan`, a new step in verify's
`sanitizers` job, builds both with the sanitizer and refuses a build
that is not instrumented. It runs each suite in a stock interpreter with
the sanitizer's runtime loaded first. The Node and Python loaders still
refuse a sanitizer build, unless its path is named and
`TEISTRO_SANITIZER` names the same sanitizer. That refusal now says "an
address sanitizer build" in every binding, not "a address build".
Python now counts a library named by `$TEISTRO_LIBRARY` as named, as its
own refusal of a debug build already told the reader to do.

**The Node loader opens an addon Cargo built where Cargo left it.**
**Numbers:** none. The loader's last two places to look,
`target/release` and `target/debug`, hold the addon as
`libteistro_node.dylib` (`.so`, `.dll`). The loader opened them with
`require`, which reads a file not ending `.node` as JavaScript, so a
contributor who built with `cargo build --release -p teistro-node` got
a syntax error. The loader's own message suggested that command.
`TEISTRO_ADDON` naming such a file failed the same way. The loader now
opens the file with `process.dlopen`, and a test opens the addon under
Cargo's name.

**The C ABI's leak test also runs under valgrind.** **Numbers:** none
yet; the first run is verify's. A new `valgrind` job runs
`crates/ffi/tests/leaks.rs` under memcheck. Its errors are reads of
memory never written or already freed, bad frees, and definite or
indirect leaks.

**Node is held to giving back native memory, and so is a context
dropped without being disposed in Dart.** **Numbers:** a context kept a
cycle fails both at about 21 KB a cycle, as in Java. Node's
`test/leaks.test.mjs` reads the C allocator through koffi 3.3.3. koffi
is pinned in `bindings/node/leaks/` and installed by `check-node`; the
package does not depend on it. It covers a context disposed, one
dropped and collected, and a chart with positions. Dart's leak file
starts the VM's own service and asks it for a full collection, so its
finaliser path is measured too.

**The Java and Node leak tests wait for the cleaner, not for a set
time.** **Numbers:** a verify run on macOS read 35 MB, 90 KB and 2.1 MB
held over three runs with nothing leaked, because three collections 20 ms
apart left Java's cleaner thread behind. Both tests now collect until two
reads agree within 4 KiB, up to 100 collections.

**An app-speed record taken from a changed tree is refused.**
**Numbers:** none. Both recorders now mark a commit `-dirty` when the
tree holds changes, as the FFI-cost, micro and A/B records already did:
the app-speed binary for the desktop, and `cargo xtask app-speed-device`
for a phone. Changes to the records themselves and to their page don't
count, because recording three machines one after another writes them.
`check-app-speed` fails a dirty record and a record that names no
commit.

**Branch coverage is measured and floored beside line coverage.**
**Numbers:** none. Verify's `coverage` job runs `cargo llvm-cov --branch`
on a pinned nightly, `nightly-2026-10-21`, because llvm's branch coverage
takes only a nightly compiler. `coverage.json` keeps a `branch_floors` map
beside the line floors. `check-coverage --from` fails a crate under either
floor, and also fails a run that counted no branch at all, which is what a
run without `--branch` looks like. Both floors only rise. The page shows
a crate at the 90% target only when both floors are.

**The full parity chart and the rectification step are held to their
budgets** (`docs/03-design/micro-budgets.md` §6). **Numbers:** none.
`check-app-speed` gains three requests, re-recorded on the desktop, the
Android emulator and the iOS simulator:

- `parity-chart`: every section, the baseline's parity-tier dashas to depth
  3, and every shipped rule. It takes 9.1 to 11.3 ms against 10 ms.
- `widest-chart`: unbudgeted, with every dasha a chart gives. It takes 18
  to 22 ms.
- `rectify`: a day's window. It takes 22 to 34 ms against 1 s, which puts
  a step at about 22 µs against 1 ms.

The thread floor now holds only thread counts below the machine's own.
The four-core emulator keeps 0.72 of linear throughput at four threads
and 0.92 at two, where a shared lock would keep a half. The quality bar's
micro-benchmark row is enforced.

**Sealing a document moves its largest member once, not twice.**
**Numbers:** none. The bytes are the same. An object whose keys arrive
out of order is put in order when it closes. Before, its whole text was
copied out to scratch and back. Now its largest member stays where it was
written and the rest are written around it. A dasha's periods and a
document's dashas are the large members here. The widest chart's seal
moved 3 MB at every level, and the widest reading went from 19.3 ms to
18.1 ms on this machine.

**A reading with rules works out what the rules read once per rule set.**
**Numbers:** none. A `RuleSet` now decides when it is built which sections
its rules read (points, strength, limbs, the moment, the vargas), and
`Rule::reads_points` searches a condition's compact JSON rather than
building it into a tree. Before, every reading walked all 4,818 shipped
rules again. One reading with the shipped rules took 16.6 ms on this
machine and now takes 5.2 ms; the documents are the same.

**Every golden birth's widest chart document reads back as itself**
(`crates/sdk/tests/fixed_points.rs`). **Numbers:** none. Each is written
as canonical JSON and read back to the same bytes and value. The
serial crate's own test holds three hand-built samples. With every
shipped profile's settings, which already read back, the quality bar's
serialise-deserialise fixed points are enforced.

**A request for everything no longer asks for the two Ayurdaya dashas.**
**Numbers:** a document read with `ChartRequest::with_everything` no
longer holds the Aayu and Ashtakavarga dashas, so its content hash moves.
A request that names either dasha answers as before. Both dashas begin
from the one strongest of the lagna, the Sun and the Moon (BPHS ch. 46
v. 202), and the SDK refuses one when two are equally strong. A Cancer
lagna's Bhava bala can equal the Moon's shadbala exactly, so the request
for everything refused the corpus's c030 outright.
`teistro_dasha::systems_every_chart_gives` now leaves both out, beside
the Tara dasha and the Sthira dasa.

**The SDK is timed against the baseline engine, on the same work**
(`docs/05-testing/ab-measured.md`). **Numbers:** none. `cargo xtask
measure-ab` runs both through Node on all 55 golden births, interleaved
over 15 rounds. Each request asks the SDK for what the baseline's answer
holds and reads it inside the timing. `check-ab` (fast check) fails a
request measurably slower through the SDK. On the first record a birth
chart takes 1.23 ms against 7.28 ms (0.17×) and an almanac day 0.62 ms
against 11.9 ms (0.05×). The SDK refuses the day at the corpus's two
range-edge births, where the data's years end.

**A Teimeris data set now serves its last day whole.** **Numbers:** none
moved; instants that were refused are now answered. A set's coverage
ended at 0h of its last year's 31 December, so with the default
1800–2399 data every instant on 31 December 2399 was refused as out of
range, and so was every chart or almanac day that needed that day's
sunrise. The corpus's range-end chart (c048) was one of them. Coverage now runs
to 0h of the following 1 January, the instant the next block starts
(`SeFiles::jd_range`), and the web provider's block table
(`adapters/ephemeris-teimeris/node/ranges.js`) ends each block at the
same instant.

**Each property invariant is held by a named test, at its boundaries**
(`check-properties`, fast check). **Numbers:** none.
`teistro_core::angle::edges(divisions)` is new. It returns every boundary
of a circle cut into equal parts, each with the values a microarcsecond
below and above it. The sign, nakshatra and pada, every equal-span
varga's part, and the panchanga's thirty tithis, twenty-seven yogas and
sixty half-tithis are now swept across every one of their edges.
Serialise-deserialise fixed points are listed as open: three types are
held at one value each.

**The kernels are held to the performance page's budgets**
(`docs/05-testing/micro-measured.md`). **Numbers:** none.
`cargo xtask measure-micro` runs the crates' own `criterion` benches and
`check-micro` (fast check) fails a median past twice its budget. On the
first record every kernel is far inside: `dasha_at` to depth 5 takes 0.14
to 0.36 µs against 20 µs, every varga chart 6.4 µs against 100 µs, and
the 4,818 evaluable shipped rules 234 µs against 10.7 ms, the page's 2 ms
for each 900. The rules bench used to time the recording engine's 597
corpus rules, a test fixture. `teistro_rules::shipped::packs()` is new:
every pack the crate ships, in one list.

**What a binding pays to cross the C ABI is measured and published**
(`docs/05-testing/ffi-cost-measured.md`). **Numbers:** none. Nothing an
answer holds changes. `cargo xtask measure-ffi-cost` times one scenario
from Rust and through each binding: a call, a 3,660-cell grid, each over
the test provider and over a provider written in the binding's own
language, and the decoder alone. It records the figures per machine with
the commit they were taken from. Each binding is printed against the Rust
floor, and a difference is a number only where the two ranges are apart.
`check-ffi-cost` (fast check) holds the page to the results schema, now
one module (`xtask/src/measured.rs`) that `check-app-speed` shares, with
its page unchanged.

**A corrupted blob is refused in every binding, never thrown or
misread** (the Node, Python, Dart and Java decoders). **Numbers:** none.
A blob the library wrote decodes exactly as before. Each binding's blob
test now corrupts one blob of every schema two thousand times with the
same seeded mutator. Its first run found the Node, Python and Dart
decoders throwing the runtime's own errors (a `RangeError`, a
`struct.error`, a `UnicodeDecodeError`) where a section, a column or a
text ran outside its bounds or off its alignment, and reading past a
section into the next where the blob still held the bytes. All four
decoders now refuse those blobs with the binding's blob error:

- **Node:** the refusal is `BlobFormatError`, a new export and a
  `TypeError` still, so code catching that is unchanged.
- **Java:** text that is not UTF-8 is refused rather than decoded with
  replacement characters, and a column off its alignment is refused as
  it is in the other bindings.

`blob_fixtures` writes the chart, panchanga and naam blobs beside the
two it wrote, so its "one blob of every schema" is true, and the Java
gate now reads them.

**The Teimeris adapter has a gate** (`xtask`, CI). **Numbers:** none.
`cargo xtask check-teimeris-adapter` runs the adapter's tests, the
provider kit over it under the published bounds (its report in
`target/teimeris-kit/`), and the Node, Python, Dart and Java gates again
with `TEISTRO_TEIMERIS_ADAPTER` naming the built plugin, so each binding's
plugin test loads the engine instead of skipping. Without a Teimeris
checkout beside the SDK the gate skips, which a strict run refuses.
Verify's new `teimeris` job runs it once the `TEIMERIS_READ_TOKEN` secret
exists, and says in a notice that it did not run while it does not.

**Every dasha kernel keeps one contract, and two lookups and the decennials'
cycles are fixed by it** (`teistro-dasha`). **Numbers:** none move under
the default settings. A new test, `tests/timeline.rs`, holds every kernel
to the same contract: nothing before birth, each mahadasha found from its
start to its end, every parent partitioned by its children, and the chain
at a child's start ending in that child. It found three faults:

- **The decennials' cycles under another year.** Under
  `decennial_division: "CYCLES"`, VI.5's third-level cycles were 129 days
  whatever the year. Valens counts them in days of his 360-day year, which
  is the decennials' default, so under any other year seven cycles fell
  short of Saturn's 30 months and left the end of its period with no
  period. The cycles, and the minimum years counted as days below them,
  now keep their share of the year: 129 days in 360. Only the `CYCLES`
  division under a year other than 360 days moves.
  `DashaReading::decennial_division` now reads the division back by a
  third-level period's share of its mahadasha, a thirtieth, which holds
  under any year.
- **A boundary in a year's dasha and in the Kalachakra.** `mahadasha_at`
  found the period by an inverse of the arithmetic that set its ends, a
  fraction of the year or an offset into the cycle, which could round an
  instant exactly at a boundary into the period before it. A chain at
  that instant then held the wrong mahadasha and none of its children.
  Both now compare the instant with each bound as the period's own ends
  are computed. Under `after_cycle: "REPEAT"`, the Kalachakra's first
  instant of a later cycle was still answered with the last period of the
  cycle before it, since that cycle's end and the next one's start are
  summed from different bases and can differ in the last bit. An instant
  at a cycle's start is now in that cycle.

**A rule's unbound `SELF` is reported where it is written**
(`teistro-rules`). **Numbers:** none move. `Condition::names_self` read a
combinator's children as its own references, so a rule naming `SELF` under
an `and`, `or`, `not`, `n-of` or `in-varga` with no `for-any` above it was
refused as an unbound `and` rather than by the condition that names it.
Every combinator's children now name for themselves, as `for-any`'s `then`
already did.

**The rule language's schemas spell what their readers take**
(`teistro-rules`). **Numbers:** none move. The hand-written schemas of a
body and a subject described the any-of shapes as `ANY_BENEFIC`-style and
the bound body as `self`; the readers take `any-benefic` and `SELF`, and
the descriptions now say so.

**A dasha kernel cannot be given a year of no days** (`teistro-dasha`).
**Numbers:** none move. **Changed:** `ReleasingDasha::new` and
`ProfectionDasha::new` return the dasha rather than a `Result`, and
`time_lord` returns `Option<DashaCursor>`; the firdaria, decennials, graha,
Kalachakra and sign-based constructors no longer list "a year of no days"
among their errors. Every `YearLength` is a fixed positive count of days
(a core test holds them to it), so the six checks each kernel made could
never refuse, and mutation testing found each as a branch no test could
reach.

**A window of Saturn's spells is bounded over MCP** (`mcp-server.md`,
P5). **Numbers:** none moved. **Fixed:** `Limits` bounded no `sadeSati`
window, and the search runs on to the ephemeris's edge, so the fuzzer's
670,000 years asked the built-in's whole six centuries of Saturn (six
seconds in release, past the fuzzer's timeout), and an ephemeris reaching
millennia would hold a worker for minutes. **Added:** `Limits::years`
and `--max-years`, 150 by default (a century and a half answers in about
four seconds): a window past it is a `LIMIT` naming `sadeSati.to`.

**A number's digit options are held to their range** (`intl::render`,
`:number`). **Numbers:** none move. A message asking `:number` for more
fraction digits than ECMA-402's `Intl.NumberFormat` allows (100), or
more integer digits (21), was written with that many digits: the new
`mf2` fuzz target found `maximumFractionDigits=87777777777`, which
aborted on its allocation. The option is now ignored with a warning.
No shipped message asks for more than 2 digits of either.

**Every described range is refused naming its field** (`idl/api.json`,
`crates/ffi/tests/ranges.rs`). **Numbers:** none move. A test now reads
each ranged field from the API description and sends it the nearest
value outside each end, and a float field not a number and both
infinities, through the entry point that reads it. Its first run found
three faults, now fixed. The description gave the altitude of a chart
and of a range of days as up to 9,000 m where the SDK takes 12,000, and
a zone's offset as ±86,400 s where it takes ±64,800. A zone's refusals
named no field and now name `zone.offset_seconds` or
`zone.longitude_deg`. A range of days refused an impossible end date
naming `month` or `day` where it now names `from_month` or `to_day`.

**The solvers refuse what they cannot search** (`astro::solve`).
**Numbers:** none move. A narrowing counted the halvings from its
bracket's width down to the tolerance, and a bracket whose width
overflows, such as one from `f64::MIN` to `f64::MAX`, never halves
below it: the count ran on for ever. It now stops at 2,100, more than
any finite width needs, so no finite search takes a different step. The
solvers also refuse, as `Argument`, a window end, a bracket end, a
start or a target that is not finite, and a bracket whose width is not.
Property tests drive every solver, every house system and a day's rise
and set with hostile input, and require each to end.

**The canonical form is written without a tree** (`envelope.rs`,
`canonical_json`). **Numbers:** none move, and no hash moves: the bytes
are the bytes the old writer gave, held to it by a test over every shape
serde writes and over random trees. `canonical_json` built a
`serde_json::Value` of the whole value before writing it, and every
sealed answer pays for that. On a full chart (`with_everything`) the
tree took 36 of the chart's 46 milliseconds, 683,000 allocations and a
34 MB peak. Now members are written into the text as they arrive, and an
object whose keys came out of order is put in order when it closes,
through one shared scratch buffer. The same chart reads in 21
milliseconds: the canonical form takes 11.5 of them, 48 allocations and
a 7.9 MB peak, and the chart's whole peak falls from 36 MB to 10 MB. A
chart's foundation allocates 448 times where it did 881. The price is
code: each type serialised now has a second serialiser's code beside
the tree's, and the wasm modules grow by 1.3% (full, 2.83 MB gzipped)
and 2.3% (panchanga, 1.40 MB), with their budgets raised to match.

**The Bangladeshi calendar** (`calendars/bangladeshi.md`). **Numbers:**
none move. `calendar.BANGLADESHI` is the revised Bengali calendar Bangla
Academy keeps, with its rules as revised from 17 October 2019. Year *B*
begins on 14 April of Gregorian *B* + 593. Boishakh to Ashwin have 31
days, Kartik to Magh 30, Falgun 29 (30 in a Gregorian leap year) and
Choitro 30, so each month begins on one Gregorian date every year. Its
dates carry the `BENGALI` era. Earlier dates are reckoned by these
rules, since the 1987 scheme's leap year is not settled by any source
read. Every day of the range round-trips, and every binding converts
Ekushey, 21 February 2025, to 8 Falgun 1431.

**35 civil days as printed** (`festival-classification.md`, Fixed
civil). **Numbers:** none computed move; 35 days that had no rule now
answer. Every page of both editions of the committee's panchanga was
read for the 165 fixed civil days of the consumer's list.
`NEPAL_PANCHANGA` now keeps the 35 that both editions print on one date
and that agree with every verified day of a patro printed in Nepal: 15
on a Bikram Sambat date (Republic day, Law day, Bhanu jayanti and
others) and 20 on a Gregorian one (`GREGORIAN_DAYS`: Christmas, New
Year's day, the UN's days the print names). Each is held to the
Gregorian day both editions print. Eight printed days with no one date
are left out, each with its reason.

**Easter, by both churches' reckonings** (`festival-rule-language.md`
§3.6). **Numbers:** none move; no shipped rule uses the new form.
`teistro_calendar::easter` dates Easter Sunday by the Western
(`GREGORIAN`) or Eastern (`JULIAN`) computus. The Western date is the
1876 algorithm, checked against the Clavian epact rules in every year
from 1583 to 9999; the Eastern is Meeus's, dated in the Julian calendar.
Both match the published dates for 2016 to 2036. A dated rule gains
a fourth form, `{"easter": {"computus": ..., "days": ...}}`, which keeps
the day that many days from Easter, -70 to 70: Good Friday at -2,
Pentecost at 49. Its answer's `on` is Easter Sunday in the reckoning's
own calendar. A day counted from a year before 1583 by the Gregorian
reckoning keeps nothing.

**A count is checked before it is allocated for.** **Numbers:** none
move. The verify run's fuzz smoke handed `ts_intl_load_pack` an 83-byte
locale bundle with a valid checksum and a count of 0x4E490000 packs, and
the reader reserved 29 GB for its index before reading the first entry.
A bundle's index is now refused when the bytes left cannot hold it, and
the answer blob's reader does the same for its table, which trusted its
count the same way. A malformed input is refused as `INVALID_ARG`
rather than aborting the process.

**Four festivals as printed** (`festival-classification.md`, C693).
**Numbers:** none computed move; four festivals that had no rule now
answer. `NEPAL_PANCHANGA` gains `PANAUTI_SNAN_MELA` and `PANAUTI_JATRA`
on Jyeshtha's full moon at sunrise, the day both editions of the
committee's panchanga print them (VS 2082 p. 5, 11 June 2025; VS 2083
p. 7, 29 June 2026, the jatra in the text after Ⓑ). Neither takes the
full-moon fast's day, printed the day before in 2025. Kashi bada Ganesh
utsav (`KASHI_BADA_GANESH_UTSAV`) follows *Dharmasindhu* p. 9's
Sankashta chaturthi: the purnimanta Magha's dark 4th at moonrise, the
earlier day when both hold it. Both editions print it on the day whose
sunrise holds the 3rd (VS 2082 p. 20, 6 January 2026; VS 2083 p. 22, 25
January 2027), where the sunrise rule would give the next. Govatsa
dwadashi (`GOVATSA_DWADASHI`) takes the same decision at pradosha, by
*Dharmasindhu* p. 76: both editions print it beside Rama ekadashi (VS
2082 p. 14, 17 October 2025; VS 2083 p. 16, 5 November 2026). Shipped
rules number 266 of 502 and 25 still need a form.

**The Naisargika dasha** (`dasha-kernels.md`, C743, C744). **Numbers:**
none computed move; a system that refused now answers. Every settings
hash moved with the new knob and `NAISARGIKA`'s `year_length` default of
`SAVANA_360`. BPHS ch. 43 vv. 16 and 17 run the seven from birth in
their natural order for their natural years: the Moon 1, Mars 2, Mercury
9, Venus 20, Jupiter 18, the Sun 20 and Saturn 50. The antardashas are
ch. 51 vv. 13 to 16's shares by default, which v. 13 gives the three
pinda dashas. The dasha group's `naisargika_division` offers the
proportional and the equal division. The coverage page reads 37 computed
and 8 left, every one blocked on text.

**The ayurdaya dasha** (`dasha-kernels.md`, C738, C740 to C742).
**Numbers:** a Karaka or Tara sub-period's ends may move in their last
bits, both ends now read from one running sum so that each meets the
next exactly; nothing else computed moves, and two systems that refused
now answer. Every settings hash moved with the three new knobs and the new
`year_length` defaults. `AAYU` and `ASHTAKAVARGA`, one dasha under BPHS
ch. 46's two names for it (vv. 201 and 203), run the native's span of
life giver by giver. The span is the one the strongest of the lagna, Sun
and Moon names (ch. 43 vv. 30 to 32). The dasha begins from that one, then
runs the kendras, panapharas and apoklimas from it by strength (v. 202).
Its years are the longevity module's net years, in 360-day years. Its
antardashas take ch. 51 vv. 13 to 16's shares, the lagna included, on a
share table `GrahaDasha::with_shares` now takes. The dasha group gains
`ayurdaya_span`, `ayurdaya_readings` and `ayurdaya_place`, and a reading
always stores its second level, which it is rebuilt from. The coverage
page reads 36 computed and 9 left.

**The Tara dasha** (`dasha-kernels.md`, C735, C736). **Numbers:** none
computed move; a system that refused now answers. Every settings hash
moved with the new knob. `TARA` runs on K-graha: Vimshottari's lords and
years from the strongest of the seven in a kendra (BPHS ch. 46 vv. 207 to
209), its antardashas Vimshottari's, with no balance at birth. The
dasha group's `strongest_graha` ranks by the shadbala total
(`SHADBALA_TOTAL`, the default) or against the required rupas
(`SHADBALA_RATIO`). A chart with none of the seven in a kendra is
refused `UNSUPPORTED`, so a request for every system leaves `TARA` out.
The coverage page reads 34 computed and 11 left.

**The Karaka dasha, on a third kernel** (`dasha-kernels.md`, C737 to
C739). **Numbers:** none computed move; a system that refused now
answers. Every settings hash moved with the new knob. `KARAKA` is
computed on K-graha, `teistro_dasha::GrahaDasha`: a graha dasha whose
lords and years both come from the chart, with no seed and no balance.
The karakas run from the Atmakaraka (`RuleChart::chara_karaka_ranking`,
seven or eight as `jaimini.chara_karakas` says), each for the signs from
the lagna to its own (`karaka_years`, BPHS ch. 46 v. 178). Santhanam's
worked table (11, 12, 4, 12, 9, 12, 4 and 3 years) is a test. The dasha
group's `karaka_division` divides a period in proportion (`PROPORTIONAL`,
ch. 51 vv. 1 and 2, the default) or equally (`EQUAL`, vv. 3 and 4). The
`dasha_family` catalogue gains `GRAHA`. The coverage page reads 33
computed and 12 left.

**The Sudarshana chakra's dasha** (`dasha-kernels.md`, C734 to C738).
**Numbers:** none move; a system that refused now answers.
`DashaSystem::SudarshanaChakra` is computed, a K-rashi row: a year a
house forward from the lagna, twelve sub-periods at every level, and the
twelve again for life (BPHS ch. 74 vv. 21–26), whatever the settings'
`after_cycle` says. A `RashiDefinition` can say the same with `recurs`.
The dasha coverage page now says 32 systems are computed and 13 are not,
and it corrects its account of Tara, Karaka and Ashtakavarga from BPHS
ch. 46: Tara takes Vimshottari's years, and Karaka and Ashtakavarga need
a graha kernel, which is planned. The typings of `RashiDefinition` gain
`BRAHMA`, `FORWARD` and `recurs`.

**The samsarpa's second anniversary** (P1-8, `shraddha.md` §2.3, §3.1,
C669). **Numbers:** an ordinary month's shraddha gains a day in the
adhika month of its name before a kshaya month, which only a year with
a kshaya month has (1963 is one, *Dharmasindhu*'s own example); every
other answer is unchanged. `Anniversary.in_samsarpa` (`ALSO` by
default, `NIJA` for the ordinary month alone) and `MonthClause::Samsarpa`
are new; `Almanac::samsarpas` names the lunations past the range, so a
range ending before the kshaya month still knows its samsarpa.
`SAMSARPA_REACH_MONTHS` moves to `teistro_calendar::lunisolar`, the
muhurta season re-exporting it.

**The *Mitākṣarā*'s ashauch table** (P2-3, `ashauch.md` §2.10, C733).
**Numbers:** none move; every *Dharmasindhu* answer is unchanged.
`AshauchTable::mitakshara()` is Vijñāneśvara's table on *Yājñavalkya*
III.18–25: the night halved at its middle, the parents of a child under
two keeping the full period, a child's bands cut by the cūḍākaraṇa, its
own rows for the teacher, the maternal kin, the in-laws, a married
sibling and an adopted son, its late table and its bath for news from
abroad. A query names it with `tradition: "MITAKSHARA"` (every binding;
Java's `ashauch(…, AshauchTradition)` and a three-argument form for the
default), never beside a `table`. An `AshauchBand` gains an optional
`chudakarana`, a band without it holding as before.

**A death's first year** (P1-8, `shraddha.md` §3.3, C673, C674,
C728–C732). **Numbers:** none move; a new call.
`almanac().first_year` (`ts_almanac_first_year`, `almanac.firstYear`,
every binding)
answers the *Dharmasindhu*'s sixteen shraddhas in its order (pp.
329–331), each with its day, its form and the day a sapindana draws it
forward to, then the sapindana and the first abdika. The eleventh day is
the ashauch's under the same night rule; every day kept on a tithi is the
festival evaluator's. `FirstYear::nepal` takes Dhakal's readings for
Nepal. The festival's `DayPart` is `DayFifth` in the schema, as the
chart's daylight or night is the boundary's `DayPart`.

**The ashauch** (P2-3, `ashauch.md`, C713–C727). **Numbers:** none
move; a new call. `almanac().ashauch` (`ts_almanac_ashauch`,
`almanac.ashauch`, every binding) answers the period of impurity after a
birth or a death: its start, its first day and why, its end (a sunrise,
a nightfall, or a bath's start), its last day, its length and the clause
that set it, what a period already running did, and for the mother of a
birth when rites open again. Every rule is data in an `AshauchTable`;
`dharmasindhu()` is the default. The full period is a number the family
gives, ten when left out; nothing asks or stores a caste.

**The Gaudiya Ekadashi** (P1-7, `festival-rules.md` §8.9, C707–C712).
**Numbers:** none move; a new pack. `GAUDIYA` keeps `EKADASHI_GAUDIYA`,
*Hari Bhakti Vilasa*'s Ekadashi: the Vaishnava's vedha and table, and the
eight mahadvadashis (Unmilani, Vyanjuli, Trisprisha, Pakshavardhini,
Jaya, Vijaya, Jayanti, Papanashini) that name the fast or move it onto
the 12th's day. An `EkadashiRule` gains an optional `mahadvadashi`
(`kinds`, `trisprisha`, `joining`, `vyanjuli`, `sampurna`, each
defaulting to the text's reading), a fast gains `mahadvadashi` (`kind`,
`held`, `clause`, `joined`), and a parana's edge may be
`JOINED_NAKSHATRA`. Both are left out when absent, so no other answer's
hash changes. Every binding reads them.

**The Navaratri's close** (P1-7, `festival-rules.md` §8.7, C701–C706).
**Numbers:** `DHARMASINDHU` answers two more rules, `MAHA_NAVAMI` and
`DEVI_VISARJAN`, so its answers' content hashes change; no other day
moves. A vrata's parana gains `NEXT_TITHI` and `AFTER_RITE { rite,
remnant }` (an edge `RITE`), and a parana's `day` is now the day the meal
falls on, which for `AFTER_WINDOW` is the fast day (it said the day
after). `Predicate::Joined` gains `portion`, a share of the nakshatra
searched at its own arc. Every binding reads the new readings.

**The fortnight of the ancestors** (P1-8, `shraddha.md` §3.2).
**Numbers:** none move; a new pack. `PITRI_PAKSHA` names *Dharmasindhu*'s
mahalayas (pp. 61–62) on each death tithi of Bhadrapada's dark half, the
14th kept for the killed by a weapon, and Avidhava Navami, the ascetics'
mahalaya, Magha shraddha and the Bharani shraddha, each at aparahna. Its
mahalayas share `NEPAL_PANCHANGA`'s keys, so a request naming both keeps
the later pack's rule of each. Every binding's pack list gains it.

**Anniversaries kept by the tithi** (P1-8, `shraddha.md`). **Numbers:**
none move; a request asking for none answers as before. A festival
request's `rules` may name an `Anniversary` (an item with an `origin`:
`INSTANT`, `DATE` or `LUNAR`), and the answer gains `anniversaries`,
each `{key, count, kind, origin, monthBy, observance}`: a yearly shraddha
as an ekoddishta (muhurtas 8–9) or a parvana (aparahna) by its origin, a
janma tithi at sunrise with *Dharmasindhu*'s nakshatra tie and
two-muhurta floor as switches, the first anniversary in an adhika month
by `firstYearAdhika` (`ADHIKA`, the texts; `NIJA`, Nepal's custom), and
a kshaya year's joined lunation answering to both names. Every binding
reads it; the iCalendar feed writes it.

**A parana may bar a nakshatra** (P1-7, C700, `festival-rules.md`
§8.5). **Numbers:** none move; the shipped rules bar nothing. A
`ParanaRule` gains `bars`, each a `NakshatraBar { tithi, month,
nakshatra, portion }`; `NakshatraBar::dharmasindhu()` gives the first
quarter of Anuradha, the middle third of Shravana and the last quarter of
Revati after the bright 11ths of Ashadha, Bhadrapada and Kartika, and
`verse()` the whole nakshatras. A barred share is searched at its own
bounds, the meal kept outside it unless it outlasts the 12th, and a
fast's `parana` names it as `barred`. `ParanaEdge` gains `NAKSHATRA`, and
a festival day gains `moonArcs`, searched only for a rule with bars.
Every binding reads `barred`.

**When a vrata's fast is broken** (P1-7, `festival-rules.md` §8.7).
**Numbers:** no day moves. Janmashtami, Shivaratri and Rama Navami gain
`parana`: each reading the rule lists (`TITHI_END`, with a joined
nakshatra or a yamas cap, `WITHIN`, `SUNRISE`, `AFTER_WINDOW`) answered
for the day after, with when the meal may begin and, for a window, when
it must be taken by, and what set each edge. A festival answer over any
of the three gains the field, so its content hash changes. A feed writes
Shivaratri's parana as a timed event. `FestivalRule` gains `parana`, so a
tradition can list its own readings. 13 of a published reference's Delhi
rows, 2023 to 2028, agree. Every binding's `FestivalObservance` carries
`parana`.

**A parana in the iCalendar feed** (P2-2, `icalendar.md` §4).
**Numbers:** no answer moves. A festival feed gains a timed event for
each Ekadashi fast whose rule keeps a parana. The event is the window in
UTC, its start rounded up to the minute and its end down, so a calendar
app shows only minutes inside it. A feed asked for an Ekadashi rule
therefore writes more events than before. `teistro_calendar::ical::Event`
takes `when: When` (`Day` or `Span`) in place of `day`. A new message,
`sdk.calendar.parana`, names the event in en-Latn and ne-Deva-NP.

**When an Ekadashi fast is broken** (P1-7, `festival-rules.md` §8.5).
**Numbers:** no day moves. Each Ekadashi fast under the shipped rules
gains `parana`: the day after the fast, the tithi the meal is kept in,
when the hari vasara (the 12th's first quarter) ends, and the window
kept, with what set each edge (`WINDOW`, `HARI_VASARA`, `TITHI_START`,
`TITHI_END`). A festival answer's JSON gains the field, so its content
hash changes. `EkadashiRule` gains `parana`, a `ParanaRule { at,
hariVasara }`, so a tradition can change the window. The default keeps
pratah, then aparahna when the hari vasara outlasts the morning. All 93 of
a published reference's parana times at Delhi and Kathmandu agree with it,
2025 to 2026. The default is provisional until the maintainer confirms it
(QUESTIONS.md Q41). Every binding's `EkadashiFast` carries `parana`.

**An Ekadashi fast says how far the place can move** (P1-2,
`festival-rules.md` §7.5). **Numbers:** no day moves. Each Ekadashi fast
gains `marginSeconds`, as each observance has: the least time between an
edge of the 10th, the 11th or the 12th and an instant the fast was decided
from (the sunsets that give the 11th its own day, that day's sunrise, its
arunodaya under a Vaishnava vedha, and the two sunrises after). A festival
answer's JSON gains the field, so its content hash changes; every binding's
`EkadashiFast` carries it.

**The committee's star planets** (`committee-star-planets.md`, C38).
**Numbers:** under `nepali-committee` (and so `nepal_official`) every
chart's Mars, Mercury, Jupiter, Venus, Saturn and node move, by 1.6° to
7.7° in root mean square over the printed mornings, Venus by up to 23°; nothing else moves, and no
other profile. The committee prints a modern sky in Lahiri's zodiac for
these and the text for the Sun and the Moon: over 49 printed mornings of
VS 2082 and 2083 the new places miss the print by 9′ to 33′ and the node
by under 2′, where the text's missed by 94′ to 459′. A new
`frame.siddhanta.planets` (`TEXT`, the default, or `MODERN` with an
ayanamsha) asks for it, and `nepali-committee` is version 4.
`teistro_siddhanta::ModernSunrise` is now `ModernParts`, which takes the
sunrise, the star planets or both from the modern entry.

**Every catalogue kind is named, or listed with its reason** (C682,
`entity-names.md` §4). **Numbers:** none move. `check-intl` held the
strict locales to the kinds a chart document carries, so a tithi's
class, a muhurta's nature, a koota or a star could reach a reader with
no name and every gate green. It now holds all 71 kinds; the 259
members that had no vetted name are listed in `xtask/src/intl.rs` with
each kind's reason, and a name added later must take its member off.

**The day's lagna table** (`amrit-kalam-and-lagnas.md` §2, C680,
C681). **Numbers:** none move; a day not asked for its table carries
none and hashes as before. Asked for (`AlmanacRequest::with_lagnas`,
`TS_PANCHANGA_LAGNAS`, `lagnas` in every binding), each day carries
`lagnas`: every sign rising from sunrise to the next sunrise, its whole
rising and the part in the day, found to a second. A new
`panchanga.lagna_table` setting names the ascendant: `CHART`, the
context's own, by default; `SPHERE` with an ayanamsha, the modern
ascendant whatever the provider defines. `nepali-committee` sets the
sphere in Lahiri, measured on the committee's own printed table, whose
every start of eleven days falls within two minutes before the SDK's
cut; the text's own rising times miss it by up to four and a half
minutes. `chart::moment::risings`, `Founder::lagna_table` and
`Founder::spheres_ascendant_at` are new.

**The amrita kalam** (`amrit-kalam-and-lagnas.md`, C677). **Numbers:**
none move; every almanac day gains `omens.amrit_kalam` (`amrit_kalam`,
`amritKalam` in the bindings), each nakshatra's four auspicious ghatis
scaled to its span as the varjyam is. `panchanga.amrit_kalam` chooses
the reading: `RAMAN`, the table the published panchangas print and the
default, whose windows over a week of Drik Panchang's Delhi pages fall
within the printed minute, seven of seven; `PRASNA_MARGA`, the four
ghatis right after the varjyam, which the Praśna Mārga's commentary
gives; or `NONE`.

**A festival rule on the Sun's entry into a nakshatra**
(`festival-rule-language.md` §3.6, C696). **Numbers:** a
`NEPAL_PANCHANGA` answer gains Bhumiraj and the Bhumi puja in its
`dated` list; no day already given moves. A dated rule may now be a
`sunEnters`, the civil day the sidereal Sun enters a `nakshatra` in
the almanac's own sky, or `days` after it (at most 15). The Sun is read
at each midnight only when such a rule is asked. Bhumiraj falls on the
day both of the committee's editions print, at the printed minute of
the entry. Node's `DatedRule` type now also spells a Tibetan date's
`skipped`, which it had left out.

**Sixteen festivals of a solar date in `NEPAL_PANCHANGA`**
(`festival-classification.md`, C619). **Numbers:** a `NEPAL_PANCHANGA`
festival answer gains these days in its `dated` list, and its iCalendar
feed their events; no day already given moves. Bisket's beginning and
end, the Baisakh jatras of Bhaktapur, Tokha and Thimi, Kandakarak puja,
Kheer khane din, Kirtipur's Bagh Bhairav jatra, Vishwakarma puja, Maghi
and the Makar snans, each on the Bikram Sambat day both of the
committee's editions print, and named in en-Latn and ne-Deva-NP.

**Festival rules on a Tibetan date** (`calendars/tibetan.md`).
**Numbers:** none move; a rule on a Tibetan `civilDate` was refused
before. It now keeps the day Dharamsala's almanac prints: in the first
of a doubled month, on the first of a repeated day, and on the day
before a skipped number, or the day after when its `civilDate` says
`"skipped": "AFTER"`. `tibetan::observed` gives the day alone. A
`civilWeekday` on the Tibetan calendar stays refused by name.

**A Tibetan year's names** (`calendars/tibetan.md`). **Numbers:** none
move. `sdk.calendar().tibetan_year`, `ts_calendar_tibetan_year` and every
binding's `tibetanYear` give a year's rabjung cycle and place, the Indian
cycle's name for it and its element, gender and animal: 2026 is the 40th
year of the 17th rabjung, Parabhava, Fire–male–Horse. Two catalogue kinds
are new, `tibetan_element` and `tibetan_animal`.

**The time a sankalpa recites** (`03-design/sankalpa.md`, P2-3).
**Numbers:** none move. A new call, `sankalpa` in the façade, the C
boundary (`ts_almanac_sankalpa`), the agent server and every binding,
answers the parts a sankalpa recites for an instant and a place: the
year, ayana, ritu, month and vara as the day's sunrise holds them, and
the limbs and three signs at the instant, each convention named. The
words are not written yet.

**What each locale says** (`03-design/locale-coverage-measured.md`, P2-5).
**Numbers:** none move. A generated page counts, for every locale, the
catalogue members a document carries that it names and the base messages
it translates, and `check-locale-coverage` fails when a count falls below
its floor in `locale-coverage-floor.json`.

**The built-in ephemeris, made fast** (`03-design/builtin-ephemeris-speed.md`,
P2-6).
**Numbers:** every built-in answer that reads the Sun or the Moon moves
in its last digits, and its content hash with it; no answer over Teimeris
moves. The Moon and the Earth are answered from Chebyshev series fitted
through nine values of their theories over fixed two-day segments, and
the completion's geometric-to-apparent step fits the Earth's state the
same way: within 1.1e-5″ of the Moon's series and 7e-7″ of the Sun's,
which is the resolution of a Julian day itself. The measured pages moved
by as much: the eclipse maxima by 0.0002° and 0.01 s, two KP sub-lords
of 1155 now agree with the reference, Neptune by 0.0001″, the muhurta
search by 202 of 117 808 calls. The Moon's analytic rate was wrong by
4e-5 of itself, inside the provider kit's bound: a perturbation term's
rate turned with Delaunay's arguments alone, leaving out zeta and the
planets' longitudes and pairing table 1's multipliers with the wrong
arguments. It is corrected, and the fit's rate is its derivative.
`Builtin::default()` is now `Builtin::new()`: it was the theory without
its bija. `Builtin::with_series()` sums every theory at every instant as
before, and the provider's `data_version` ends in `+ fitted` when it
fits. One almanac day takes 2.34 ms instead of 32.3, a month grid 38.5
instead of 462 and a year 348 instead of 3805: 1.8×, 1.9× and 2.0×
Teimeris, against the 3× asked.

**Padmini and Parama ekadashi** (`festival-rule-language.md` §3.10,
C694).
**Numbers:** `NEPAL_PANCHANGA` keeps two more festivals, the bright and
the dark 11th of the adhika month, in whichever month is doubled, at
sunrise. VS 2083 prints them on 27 May and 11 June 2026, VS 2082 prints
neither, and the rule gives both printed days and all 17 of the
consumer's days from 2020 to 2042 under the committee's sky. No other
rule's day moves.

**The Tibetan calendar, Phugpa** (`calendars/tibetan.md`).
**Numbers:** none move. `calendar.TIBETAN_PHUGPA` converts any day from
the Tibetan year 1027 to 9998: Janson's arithmetic in integers, giving
Losar on the day his Table 1 prints in all 120 years from 1927 to 2046.
A date gains an optional `leap` mark (`MONTH`, `DAY` or `MONTH_AND_DAY`)
for the first of a repeated month or day. It is left out of the JSON when
absent, so no existing answer's hash changes. At the C boundary it takes
one of `ts_calendar_date`'s reserved bytes, `0xFF` for none, and `0` is
read as none, so a caller compiled before keeps working. Every binding's
date carries it as an optional field, and each `date` helper takes it.
Every other calendar refuses a marked date by name. A skipped number, or
a leap day that is not repeated, is refused saying which day stands in.
English and Nepali date forms say "leap month" and "leap day". A
festival rule on a Tibetan date is refused by name for now. The binding
generators now write a one-byte nullable enum's none as `0xFF`, the most
a byte holds, where they wrote `0xFFFF`, which no byte can hold.

**Twelve festivals that needed a form** (`festival-rule-language.md` §4,
C617, C693).
**Numbers:** `NEPAL_PANCHANGA` now keeps twelve more festivals, each on
the day the committee prints in VS 2082 and VS 2083; all 21 printed rows
agree under the committee's sky, and over the modern sky Lalitpur Narsingh
jatra moves a day in both years. Narasimha jayanti and Kojagrat purnima
take *Dharmasindhu*'s own rule, read off the page images: the earlier day
only when it alone holds the tithi, at sunset (p. 37) and at nishitha
(p. 74). C617 is corrected: the text keeps Kojagara at nishitha, and
pradosha is only some authorities' reading. Si punhi, Hayagriva jayanti
and Shiva pavitraropan are printed on the full-moon fast's day and take
its rule (C200). Kamada ekadashi is the Smartas' 11th (C688). Varaha and
Kalki jayanti, Bahidyo boyegu and Lalitpur Narsingh jatra are kept at
sunrise, and Arjundhara mela on Halesi mela's day. Walke parva falls on
Bhadra 1. Where a consumer's list gives another day, the print refutes it
in at least one edition: Kalki's bright 5th, Varaha's Bhadrapada days,
Si punhi's bright 5th and Arjundhara's day after. The rows still held are
named in C693.

**162 more of Nepal's festivals** (`festival-rules.md` §10.2,
`festival-classification.md`).
**Numbers:** `NEPAL_PANCHANGA` now keeps 162 more festivals: 161 by the
udaya rule, among them the Tihar days, Tol Lhosar, Kushe Aunsi and the
Newar jatras, and the Koka Kaushiki sangam mela on the day after Dhanya
purnima. Each is a festival of a consumer's list whose own sunrise rule
gives every day the consumer verified from 2013 to 2027. Each was then
read off the committee's VS 2082 and VS 2083 pages, and every one of their
318 printed days agrees under the committee's sky. Over the modern sky 25
of those days move, where a tithi's end crosses sunrise. Ganga puja,
Rameshwar puja and Guru Padmasambhava jayanti follow Dashahara into VS
2083's adhika Jyeshtha, as printed. Varuthini and Yogini ekadashi are
the Smartas' day: where the observers part, the print names the Smartas'
day and the Vaishnavas' the day after (C688). Nine of the consumer's rule
festivals are not shipped, each named with its reason and a crux (C685 to
C689): five the committee prints in neither year, Jamare aunsi, two the
print moves (Biruda panchami, Thakali phalo parva), and Sankhu jatra. The measured
page now counts 558 printed rows, of which the same 6 part. A year of the
pack's festivals takes 28.6 ms under the committee's setup over Teimeris
and 63.7 ms under the modern one, under its 80 ms target: a sidereal
longitude no longer recomputes its ayanamsha's epoch, which a year asked
for about 3,000 times (82 ms before). Every value is the same to the bit.
Writing the
canonical JSON that every answer is sealed with no longer allocates for
each string and number. The bytes, and so every hash, are unchanged.

**Three Lhosars and two national days** (`festival-rules.md`).
**Numbers:** `NEPAL_PANCHANGA` now keeps five more days that the
committee prints in VS 2082 and VS 2083. Tamu Lhosar falls on Poush 15,
Martyrs' Day on Magh 16 and Democracy Day on Phalgun 7, all as dated
Bikram Sambat days. Sonam Lhosar and Gyalpo Lhosar fall on Magha's and
Phalgun's bright first at sunrise. Both match the print in both years,
under the committee's sky and under the modern one, and a consumer's
verified days from 2014 to 2027, 14 of 14 and 13 of 13. Gyalpo Lhosar is
not the Tibetan Phugpa new year in Nepal's print: in 2027 the committee
prints it on 9 March, a lunation after the Phugpa Losar. The dated days take the keys the
festival classification gives them, so `SAMVIDHAN_DIWAS` is now
`CONSTITUTION_DAY` and `NATIONAL_EARTHQUAKE_SAFETY_DAY` is
`EARTHQUAKE_SAFETY_DAY`. The measured page now counts 240 printed rows,
of which 6 still part, each for a named reason.

**The tabular Hijri calendar** (`calendars/hijri.md`).
**Numbers:** `calendar.HIJRI_TABULAR` is the arithmetic Islamic calendar
of the civil epoch (Friday, 16 July 622, Julian), and its dates carry the
new `era.HIJRI`. Its months alternate 30 and 29 days, and eleven years in
every thirty are leap years. It gives the same date as ICU's
`islamic-civil` on all 160,249 days checked, every day from 1900 to 2100
and every tenth from 622 to 3000. It is a rule, not a sighting. Countries
that declare a month on the crescent can part from it by a day or two,
and that answer is to come as published data.

**Purnimanta in Hindi.** A Hindi context set to purnimanta now says an
adhika month "अधिक श्रावण" and a kshaya month "क्षय …". It used to fall
back to the English "Adhika". A test holds North India's naming end to
end at Delhi: a dark fortnight takes the next month's name, and an adhika
month keeps its own.

**The Indian national calendar** (`calendars/indian-national.md`).
**Numbers:** `calendar.INDIAN_NATIONAL` is the Saka-era civil calendar
that India adopted in 1957. 1 Chaitra falls on 22 March, or on 21 March
in a Gregorian leap year. Chaitra has 30 days, or 31 in a leap year,
Vaishakha to Bhadra have 31 and the rest 30. Dates convert both ways
through every calendar API and binding, carry the `SHAKA` era, and are
named in en-Latn and ne-Deva-NP.

**A doubled month** (`festival-rule-language.md` §3.7).
**Numbers:** in VS 2083, `NEPAL_PANCHANGA` now keeps Dashahara's
beginning and end, the Gosaikunda bathing and Hatyamochan bathing in the
adhika Jyeshtha, as the committee prints them and as *Dharmasindhu* p. 38
directs. It keeps Anala punhi on that month's full moon, and in VS 2082,
which has no adhika month, it keeps none. A rule's `inAdhika` is now
`"NIJA"`, `"ALSO"`, `"ONLY"` or `"FIRST"`. `false` and `true` still read as
the first two and are written that way, so every rule written before keeps
its bytes. A `FIRST` rule reads the lunation beside its own, so the SDK
reads a month further for a request that holds one, and nothing else
pays for it. The pack disagrees with the print on 6 of 236 rows over the
committee's sky, down from 12.

**Days kept on a date** (`festival-rule-language.md` §3.6).
**Numbers:** `NEPAL_PANCHANGA` gains the twelve sankrantis, each on the
first of its Bikram Sambat month, and four national days (Democracy,
Constitution, Prithvi Jayanti and earthquake safety), every one of VS
2082's printed rows. A festival answer gains a `dated` list of
`{rule, day, on}`. The list is left out when empty, so every answer that
asks for no dated rule keeps its hash. A consumer writes such a rule as a
`civilDate` (a day of a month in a named calendar, counted back from the
end when negative) or a `civilWeekday` (the nth weekday of a month), and
every binding reads the list. The iCalendar feed carries the dated days
as events. The design's `SOLAR_DAY` is a `civilDate` in the Bikram Sambat
calendar, whose months are the solar months.

**Bindings' festival tests** follow the Sankashta and Karaka chaturthis
into `DHARMASINDHU`'s October: the previous change moved them and its
sweep, run against the wrong directory, checked nothing.

**The chaturthis at moonrise** (`festival-rule-language.md` §3.1).
**Numbers:** `DHARMASINDHU` gains `SANKASHTA_CHATURTHI`, every month's
dark 4th at moonrise (p. 9), and `KARAKA_CHATURTHI`, Ashvina's (p. 76):
over 2025 at Delhi, the twelve days a published almanac lists and Karva
Chauth on 10 October. No other rule's day moved, and `NEPAL` and
`NEPAL_PANCHANGA` are unchanged, since the committee prints neither. The
rule language gains the `MOONRISE` window. A day's moonrise is searched
only for a rule that reads one; a day the Moon does not rise on leaves
the occurrence unjudged. The draft rule sent a 4th held only at the
earlier moonrise to the later day; the text gives it the earlier.

**The first crescent** (C684). **Numbers:** `NEPAL_PANCHANGA` gains
`CHANDRODAYA`, the committee's monthly चन्द्रोदय, on all 25 of its rows in
VS 2082 and 2083 over both skies; no other rule's day moved. It is the
bright 2nd, on the earlier day when the 2nd holds the last muhurta before
sunset wholly. The rule language's design had read the row as a fast at
moonrise; it is the day after the new moon.

**A festival year as an iCalendar feed** (`icalendar.md`, P2-2).
**Numbers:** none moved. `AlmanacArea::festival_calendar` writes a
range's observances and Ekadashi fasts as RFC 5545 text a calendar app
subscribes to: one whole-day event each, named in the context's locale,
its description the rule's source and the answer's provenance, its `UID`
stable for the rule, the day and the place. The caller gives the stamp,
so the same request writes the same bytes. Every binding asks it as
`almanac.festivalCalendar`, over `ts_almanac_festival_calendar`. The
writer is `teistro_calendar::ical`. A year at Kathmandu, in English and in
Nepali, parses in Python's `icalendar` with every event read back.
- Three `NEPAL_PANCHANGA` rules' sources no longer say their day parts
  from the print "until GREATER" or "until DAY_MUHURTA"; both forms are
  built and those days agree. No day moved.
- Six fitted fasts gain names in every strict locale, and `check-intl`
  refuses a shipped festival key a strict locale does not name.

**Day muhurtas, the day holding more, and weekdays**
(`festival-rule-language.md` §3.2 to §3.5). **Numbers:** the `NEPAL_PANCHANGA` pack moved, as the
maintainer's rule (C601, C603) and purvahna as six muhurtas (C602)
decide, and it gains six rules kept every month. Over the committee's
sky it parts from the print on 12 of 211 rows, down from 18 of 132:
Sita navami and Upanga lalita in VS 2082, Mha puja
and the Nepal Sambat new year in VS 2083, and Pishachamochana in both
years now fall on the printed day. No other pack's day, case or extent
changed.
- A rule's window may be `{"window": "DAY_MUHURTA", "from": 1, "to": 6}`,
  fifteenths of the daylight counted from sunrise. A range outside 1 to
  15, or one that runs backwards, is refused by its field.
- A guard may ask `{"is": "GREATER", "day": "LATER"}`: that day's window
  holds more of the tithi, in time. An observance decided by it carries a
  margin of at most half the two times' difference.
- A rule may be kept on `{"dayOfPaksha": 13}`, the same day of both
  pakshas, 1 to 14. A guard may ask `{"is": "ON_VARA", "day": "LATER",
  "vara": "SOMAVARA"}`, and a choice may be `NONE`: the rule is not kept
  that time, and nothing is left unjudged.
- `NEPAL_PANCHANGA` gains the pradosha fast (`PRADOSHA_VRATA`) and five
  weekday fasts (`MANGALA_CHATURTHI`, `RAVI_SAPTAMI`, `BHAUMASHTAMI`,
  `BUDHASHTAMI`, `SOMAVATI_AMAVASYA`), kept every month with the adhika
  ones. They give all 79 of their rows printed in VS 2082 and 2083.
- Every share fit of `NEPAL_PANCHANGA` is the maintainer's rule: the day
  holding more of the window, the earlier on a tie (both wholly being
  one) and when neither holds it. Pishachamochana is kept in aparahna, as
  *Dharmasindhu* p. 265 keeps shraddha, and Bala chaturdashi on the
  sunrise tithi.

**Where two reckonings disagree** (`setup-disagreements.md`).
**Numbers:** none moved. `AlmanacArea::disagreements` reckons a range
under two contexts. It answers the days on which some limb's member at
sunrise differs, and for each such limb:
- each side's member, its span and its sunrise;
- the instant the two members meet under each sky, in minutes from that
  sky's sunrise. The two signs are opposite, and that pair is the reason.

`festival_disagreements` does the same for one festival request. It
pairs each occurrence by rule, month and overlapping tithi, and keeps the
moved ones and the ones only one side gives, each with its whole
`Observance` or `EkadashiFast`. Every binding asks it as
`almanac.disagreements(other, request)`, over `ts_almanac_disagreements`:
the days, the festivals or both, read into typed records.

**A cheap, kept festival year.** **Numbers:** every festival answer's
content hash moved, because each observance now carries
`margin_seconds`; no day, case or extent changed.
- `AlmanacArea::festivals` founds only what its rules read of each day
  (`Almanac::festival_days`), and answers what the almanac's own days
  give, to the bit: a year of the Nepal pack's festivals in 74.3 ms over
  Teimeris on the desktop, from 158, and 23.1 ms under the committee's
  setup, from 90.
- Each observance's `margin_seconds` says how far the instants its day
  was decided from may move, as another place moves them, before the day
  can change.
- `Provenance::answer_key` keys a stored answer by the engine and its
  data as well as the request and settings, which `cache_key` does not.
- Every binding asks for festivals without the days: `festivals(...)`,
  or `days: false` on the almanac call (`TS_PANCHANGA_WITHOUT_DAYS`).

**A Flutter app on Teimeris, and without the built-in.** **Numbers:**
none moved.
- The release builds a second slice for each mobile platform, without
  the built-in ephemeris (`android-arm64-no-builtin`), with its own
  digest and bill of materials.
- `hooks: user_defines: teistro_flutter: builtin: false` bundles that
  slice.
- `teistro_ephemeris_teimeris_flutter` bundles the Teimeris adapter with
  its data built in. Its example app checks a month's content hash
  against `teistro-ephemeris-teimeris-day-hash` on a desktop.
- `docs/05-testing/mobile-sizes-measured.md`, written from the record
  `cargo xtask measure-mobile` takes, gives each platform's three
  libraries as built and as an app strips them, and the sum an app on
  Teimeris bundles.
- ADR-0029 records why the combined SDK and Teimeris build is not built,
  and how the adapter loads on iOS.

**Nepal's official days as a preset.** **Numbers:** none moved.
`ContextBuilder::nepal_official(modern)` opens `nepali-committee` over
`[SuryaSiddhanta, modern...]`. Every binding has the same preset:
`nepalOfficial` in Node and Dart, `nepal_official` in Python, and
`ContextOptions.Builder.nepalOfficial` in Java. A new `nepal_official`
example in each prints November 2025 at Kathmandu beside `nepali-default`.

**Fixed:** a binding's chain of `SURYA_SIDDHANTA` and then an adapter
gave the text the built-in's sunrise rather than the adapter's. The
boundary now places a provider behind the text when the selector names
it, as the Rust chain always did.

**The national panchanga's further festival days** (`festival-rules.md`
§10, C600 to C623). **Numbers:** none moved. `DHARMASINDHU` and `NEPAL`
answer as before. A third pack, `NEPAL_PANCHANGA`, is `NEPAL` plus:
- 58 rules fitted to the days Nepal's committee prints in VS 2082 and
  2083, each citing its printed page;
- 13 days counted from another rule's.

`festival-measured.md` §6 holds the pack to the 132 printed days and names
each parting's cause. Measuring it moved one fit: Kuchhi Bhoye takes the
earlier of a vriddhi Ashtami's two sunrises, as VS 2083 prints (C683). The fits use three readings: the tithi at sunrise,
the later of two sunrises, and the share of a window.

Two forms the language lacks are recorded as the cause of six partings:
- a predicate weighing two partial holdings (C601);
- a window of day muhurtas for purvahna (C602).

`festival-rule-language.md` designs those two and the other forms the 57
excluded festivals need. `festival-classification.md` classes 502
festivals and 97 further names.

Festival keys are a new open catalogue kind, `festival` (70). They are
named in English, Nepali and Hindi.

**Brihat Jataka ch. 21, the grahas in the vargas** (`rules-engine.md`,
C595 to C599). **Numbers:** none moved; 73 rules are added
(`classical-bj-vargas.json`, `BJ_VARGA_*`), 4,818 shipped. Read from
Iyer's 1885 translation:
- one to seven grahas in their own houses, in friends' signs, and in
  enemies' signs or debilitated, each count exact;
- a graha exalted with a friend aspecting it or beside it;
- Aquarius rising, and its dwadashamsha rising, as Satya and the Yavanas
  read them;
- the malefics and benefics in their horas;
- the Moon in her own or a friend's drekkana, and in a serpent, armed,
  quadruped or bird drekkana;
- each sign's navamsha rising, plain and vargottama;
- the trimshamshas.

The friendly counts are Jataka Parijata ch. 8 v. 109's, and a test holds
the two to the same charts. Seven in their own houses holds on no day
searched from 1001 BCE to 2398.

**Brihat Jataka chs. 16 to 20 join the readings** (`rules-engine.md`,
C585 to C594). **Numbers:** none moved; 349 rules are added, 4,745
shipped. Read from Iyer's 1885 translation:
- the Moon in each of the 27 nakshatras (ch. 16);
- each of the seven grahas in each sign (chs. 17 and 18);
- the Moon in each sign under each graha's aspect (ch. 19 vv. 1 to 3);
- the Moon, and by v. 8 the Sun, in each lord's navamsa under each aspect
  (vv. 5 to 8);
- each graha in each bhava, with the readings ch. 20 gives when a named
  sign rises.

The Sun has no navamsa rules under Mercury's or Venus's aspect, since
neither ever stands seventh from him. Vv. 4 and 9 of ch. 19 and the
chapters' strength remarks weigh a reading rather than bar one, so they
are not built.

**The shipped packs are embedded compact** (`rules-engine.md`).
**Numbers:** none moved; every pack reads the same value. The rule packs
and tables were embedded as laid out for reading, and the indentation
was 47% of their 5.8 MB, carried by every library, addon and wasm
module. A build script now embeds each without the whitespace between
its tokens, and a test holds each compact copy equal to its source.

**Long work as a task over MCP** (`mcp-server.md`, P7). **Numbers:**
none moved.

- *What changes:* `teistro-mcp` speaks the `io.modelcontextprotocol/tasks`
  extension. A client that declares it gets a call outlasting two seconds
  (`--task-after MS`, `0` for always, `none` for never) back as a task
  handle, which it polls with `tasks/get` and stops with `tasks/cancel`. A
  quicker call is answered inline, as before.
- *Why:* measured through the release binary, a 1,000-birth study at the
  most permutations a test may draw took 431 s, seven times a default
  client's request timeout.
- *Who is unaffected:* a client that does not declare the extension is
  answered exactly as before.
- *For an embedding host:* `Server::with_task_patience` sets the wait,
  and `TASK_PATIENCE` is the shipped one.

**A transit window is bounded over MCP** (`mcp-server.md`, P5).
**Numbers:** none moved. **Fixed:** `Limits` counted only `first` to
`last` dates, so a `hits` section's `from` to `to` passed the day bound
however long it was, and eighty-four years of Saturn's hits held the
fuzzer past its timeout. The window's days now count toward
`--max-days`, and a window past it is a `LIMIT` naming `hits.to`. A
progressions window of life is still not counted.

**Shodashottari and Shattrimsha-sama** (`dasha-kernels.md`). **Numbers:**
none moved; two dashas the catalogue named are computed, 31 in all. BPHS
ch. 46 vv. 24 to 26: from Pushya, by eight, the Sun to Venus without
Rahu, eleven to eighteen years; vv. 42 and 43: from Shravana, by eight,
Yogini's lords and years, which seat the same lord as Yogini on only 6 of
the 27 nakshatras. Each verse's condition (the lagna's hora by the
fortnight, or by day and night) is recorded on its row.

**The month's dasha** (`varshesha.md`). **Numbers:** none moved; a
`masaPravesha` month row with a `place` now carries `dasha`. The *Tajika
Nilakanthi*'s v. 14: the Hudda lords of the stronger of the Muntha's
lord's and the month lagna's lord's sign run the month, each its degrees
in solar days, from the month's opening to the next. The record's new
`dasha` rules name the sign (`OCCUPIED`, `OWNED`), the day (`SUN_DEGREES`,
`EVEN`, `DAYS`) and the Hudda table. `sdk.chart().month_knots` and
`masa_dasha` reach it directly; read in Node, Python, Dart and Java.
Crux C477.

**A graha within a degree of its exaltation is deeply exalted**
(`crates/state/src/dignity.rs`). **Numbers:** a dignity moves. A graha
within `DEEP_EXALTATION_ORB_DEG` (one degree, crux C18's) of its
exaltation point now reads `DEEP_EXALTED` where it read `EXALTED`; a shadow
graha never does. **Fixed:** the ladder made a debilitation deep and never
an exaltation, so Jataka Parijata's Lakshmi, which asks the ninth lord at
its deep exaltation, could never hold. A rule naming `EXALTED` still meets
it under the default deep-meets-plain match, and Garvita and a strong house
lord count it. No recorded corpus answer moves: the corpus holds no exalted
graha within a degree of its point.

**BPHS chs. 24, 30, 33 and 80** (`rules-engine.md`). **Numbers:** none
moved; this adds 419 rules. Ch. 24's lords of the twelve houses in each of
the twelve (`BPHS_BHAVESHA_*`), with the further clause some verses add a
rule of its own; ch. 30's upapada (`BPHS_UPAPADA_*`); ch. 33's Karakamsha,
read in the rasi chart (`BPHS_KARAKAMSHA_*`); ch. 80's woman's chart
(`BPHS_STRI_*`). Read from the Sanskrit and cited in its numbering (C550).
61 share their conditions with the same figure in Brihat Jataka ch. 24,
Phaladeepika ch. 10, Jataka Parijata ch. 3 or BPHS ch. 44, and a test holds
each pair to one answer. Chs. 81 and 82, the marks of the body, name no
chart and are not built. Cruxes C565 to C569.

**Phaladeepika ch. 16 and Jataka Parijata ch. 3 vv. 61 to 79**
(`rules-engine.md`). **Numbers:** none moved; this adds 105 rules.
Phaladeepika ch. 16, the effects of the twelve houses, read in Sastri's
translation with the Sanskrit beside it: 59 rules `PHALADEEPIKA_BHAVA_*`,
following the Sanskrit where its connectives differ from the English
(vv. 3, 8, 14 and 27). Jataka Parijata ch. 3's last verses, the place of
birth, the lamp, the lying-in chamber and a mark on the body: 46 rules
`PARIJATA_JANMA_*`, 22 of them Brihat Jataka ch. 5's figures copied with
their cancellations. Cruxes C575 and C576.

**Saravali ch. 45 and ch. 46 vv. 22 to 45** (`rules-engine.md`).
**Numbers:** none moved; this adds 116 rules. Ch. 45's woman's chart, 73
rules, 67 carrying Brihat Jataka ch. 24's conditions unchanged and six
Saravali's own where the 1907 print differs, v. 20's Moon for Saturn among
them. Ch. 46 vv. 22 to 45, 43 rules: the cause of death by the 22nd
drekkana from the lagna's, one for each of the thirty-six, and by that
drekkana's lord. Cruxes C560 and C561.

**Uttara Kalamrita's yogas** (`rules-engine.md`). **Numbers:** none moved;
this adds 123 rules. Kalidasa's book, read in V. Subrahmanya Sastri's
translation with P. S. Sastri's and S. S. Sareen's beside it. From Kanda I
section 4: the ninth and tenth lords in their several relations, the same
pairs counted from the ninth and the tenth, the sets of lords that give
children and wealth, the lagna lord in the lagna's drekkanas, the full Moon
in a kendra with Jupiter or Venus, the dusthana lords, the Indu lagna held
by a benefic or a malefic, the arudha lagna and the upapada, and the grahas
joining the atmakaraka. Four verses said of every house ship as twelve
rules each under `house-based`. From Kanda II: the eighth and twelfth
lords, the nodes with trikona lords, the exchanged lagna and Moon-sign
lords, each lagna's named pairs, Saturn rising in Pisces, Libra or
Sagittarius, and Vahninipata. Two restate Phaladeepika ch. 7 v. 9 and
Jataka Parijata's Chandradhi and copy their conditions. Cruxes C540 to
C549.

**BPHS chs. 12 to 23, the effects of the houses** (`rules-engine.md`).
**Numbers:** none moved; this adds 234 rules, keyed `BPHS_TANU_` to
`BPHS_VYAYA_`. Every verse of the house chapters that states a figure a
chart holds: the body and its diseases, wealth, brothers, the house and
mother, sons, the sixth's diseases, the wife and the year of marriage, the
length of life, the father, work and fame, gains, and losses. Read from the
Sanskrit and cited in its numbering (C550). Ten copy the same figure's
conditions from Jataka Parijata, Brihat Jataka ch. 5, Phaladeepika ch. 6,
Saravali ch. 34 or BPHS ch. 44, and a test holds each pair to one answer.
Readings by placement alone, the general methods and six verses whose term
the text leaves undefined are not built (C551 to C559).

**Saravali chs. 20, 38, 39, 44 and 46** (`rules-engine.md`). **Numbers:**
none moved; this adds 162 rules. Ch. 20's ascetics: 39 sets of four or
more grahas in one sign, each citing every verse that names it, with the
strongest, combust and aspected leaders and the Moon and Saturn figures.
Ch. 38's undoings of raja yoga, read without asking the chart for one.
Ch. 39's long and unlimited lives. Ch. 44's exact counts of grahas exalted,
in moolatrikona, own, friendly, debilitated and hostile signs. Ch. 46
vv. 1 to 21's manner of death. 57 carry another shipped text's conditions
unchanged, held equal by `crates/rules/tests/saravali_more.rs`. Seven the
sky never holds are listed unseen. Cruxes C530 to C534.

**Jataka Parijata's births, counts and gandas, ch. 3, ch. 8 and ch. 9**
(`rules-engine.md`). **Numbers:** none moved; this adds 169 rules. Ch. 3's
viyoni births, the sex of the child, twins, triplets, eunuchs, the cord and
the parentage; ch. 8's counts of exalted, own, friendly and hostile grahas;
ch. 9's ganda nakshatras, their parts and padas, and the evil tithis, yogas
and karanas, read in Sastri's 1932 translation against the verse and the
Chowkhamba print. Eleven state another text's figure, BPHS chs. 85 to 87's
or Brihat Jataka ch. 5's, and answer what it does; ch. 8's conjunctions are
the shipped together readings and are not repeated. Eight the sky never
holds are listed unseen, five of them the viyoni birth, which asks every
malefic strong and every benefic weak; what the verses leave open is
cruxes C500 to C503.

**Brihat Jataka chs. 5, 7, 22, 24 and 25** (`rules-engine.md`). **Numbers:**
none moved; this adds 189 rules. The chapters of Varahamihira's that still
held unshipped yogas, read in Iyer's 1885 translation against the Sanskrit,
join the nabhasa set: ch. 5's circumstances of the birth (`BJ_JANMA_*`, the
father away or in custody, twins, the cord, the boat, the prison, the
deserted child); ch. 7 v. 14's life beyond reckoning (`BJ_AYUR_*`, as BPHS
ch. 43 v. 55); ch. 22's happy births (`BJ_PRAKIRNA_*`); ch. 24's woman's
horoscope (`BJ_STRI_*`, the lagna and Moon by sign and trimshamsha, the
seventh and the husband, widowhood and the ascetic); and ch. 25's manner of
death and the worlds before and after (`BJ_MARANA_*`, `BJ_LOKA_*`), which
Jataka Parijata ch. 5A restates: 57 of its rules copy Parijata's and answer
what they do. Five the sky cannot hold are listed unseen; cruxes C520 to
C526.

**Phaladeepika chs. 10, 12 and 27** (`rules-engine.md`). **Numbers:** none
moved; this adds 75 rules. Ch. 10's seventh house and the wife (`kalatra`),
ch. 12's children (`miscellaneous`, as Brihat Jataka ch. 23's sons are) and
ch. 27's ascetics (`pravrajya`), read in Sastri's 1937 translation with the
Sanskrit beside it. Where Sastri's English drops what the Sanskrit names,
Taurus among ch. 12 v. 3's signs of few children and the Moon in the fourth
in v. 7, the rules follow the Sanskrit. Ch. 10 v. 1's fifth and seventh
"bearing fruit" are as broad as the verse and hold on most charts. Cruxes
C510 to C513.

**Jataka Parijata's death and marring, ch. 5A and ch. 6** (`rules-engine.md`).
**Numbers:** none moved; this adds 237 rules. Ch. 5A's manner and place of
death, the body's end and the worlds before and after, and ch. 6's low
birth, servitude, Reka, poverty, defective limbs, the eyes and the diseases,
read in Sastri's 1932 translation against the verse and vv. 15 to 18 in the
Chowkhamba print. Nineteen state another text's figure, BPHS ch. 44's,
Brihat Jataka ch. 23's or the chapter's own, and answer what it does. Eight
the sky never or almost never holds are listed unseen, five of them because
no instant can; what the verses leave open is cruxes C497 to C499.

**Brihat Jataka ch. 15's pravrajya yogas** (`rules-engine.md`). **Numbers:**
none moved; this adds 19 rules. Varahamihira's chapter on renunciation, read
in Iyer's 1885 translation against the Sanskrit, joins the nabhasa set as
`BJ_PRAVRAJYA_*`: the strongest of four or more strong grahas in one sign and
the order it gives, paired with the grahas as Varahamihira pairs them; the
combust leader, who leaves the native devoted but uninitiated; the lord of the
Moon's sign and Saturn; the Moon in Saturn's drekkana and a navamsha of Mars
or Saturn; and the two ascetics born in one of ch. 11's raja yogas. Nine state
BPHS ch. 79's yogas and answer what BPHS's do. Ch. 14's pairs ship already.
Crux C490.

**Brihat Jataka chs. 12 and 13, the Nabhasa yogas and the Moon's yogas**
(`rules-engine.md`). **Numbers:** none moved; this adds 54 rules.
Varahamihira's thirty-two Nabhasa yogas and his chapter on the Moon, read in
Chidambaram Iyer's 1885 translation with the Sanskrit checked, join the
nabhasa set as `BJ_NABHASA_*` and `BJ_CHANDRA_*`: the ashraya, dala, akriti
and sankhya yogas with the order in which they stand down to each other, the
Moon's place from the Sun and in her navamsha, Adhi, Sunapha to Kemadruma
with each graha's result, her half of the sky by day and night, and the
benefics in the upachayas from the lagna and the Moon. Twenty-nine state a
yoga as BPHS, Phaladeepika or Jataka Parijata already ship it and are held to
it as twins; Srak, Sarpa, Vajra, Yava and Kemadruma are the chapter's own
readings, and Vajra and Yava hold on no sky, as v. 6 says. Cruxes C483 to
C489.

**Jataka Parijata's raja yogas, ch. 7 vv. 1 to 127** (`rules-engine.md`).
**Numbers:** none moved; this adds 106 rules. The chapter's kings, read in
Sastri's 1932 translation against the verse and vv. 23 to 28 in the
Chowkhamba print, then its Bhaskara, Indra, Marut and Budha, Kemadruma by
its own definition and cancellation, the poverty yogas, Sakata, Chandradhi,
Lagnadhi, Gajakesari, Amala and the kartaris. Eight state another text's
yoga and answer what it does. Four readings the sky forbade were read again,
and what the verses leave open is crux C482.

**Jataka Parijata's named yogas, ch. 7 vv. 128 to 163** (`rules-engine.md`).
**Numbers:** none moved; this adds 31 rules. Parvata to Hariharabrahma, read
in Sastri's 1932 translation against the verse, and the two pages the
translation's scans lack in the Chowkhamba print: where a yoga shares its
name with BPHS ch. 36's and differs, it ships as Jataka Parijata writes it,
and the four it states alike answer what BPHS's do. Crux C481.

**Saravali's yogas of the luminaries, chs. 13 and 14** (`rules-engine.md`).
**Numbers:** none moved; this adds 36 rules. Sunapha, Anapha and Durudhara
around the Moon and veshi, voshi and ubhayachari around the Sun, read in the
1907 Nirnaya Sagar print, each in general and then graha by graha: what
Mars, Mercury, Jupiter, Venus and Saturn give second or twelfth from either
luminary, and what each pair gives with the Moon between them. Crux C480.

**Saravali's sets of grahas together, chs. 15 to 19** (`rules-engine.md`).
**Numbers:** none moved; this adds 119 rules. Kalyana Varma's readings of
every pair, three, four, five and six of the seven grahas sharing a sign
join the readings set as `SARAVALI_TOGETHER_*`, read in the 1907 Nirnaya
Sagar print, beside Jataka Parijata's lists of the same sets. Each verse
names its grahas, and a test holds each chapter to every set of its size
once. Crux C479.

**Saravali ch. 35's raja yogas, vv. 7 to 185** (`rules-engine.md`).
**Numbers:** none moved; this adds 98 rules. Kalyana Varma's chapter on
the birth of kings, read in the 1907 Nirnaya Sagar print, joins the
nabhasa set: the figures of named signs, the Moon aspected and in her
navamshas, the vargottama and exalted grahas, the lords in kendras, and
the Yavanas' houses with Kalasha, and the royal-born's figures, aspects,
lords, nakshatras and degrees with Pushkala, and the closing verses' Moon
and Mars in their nakshatras and the grahas placed from the Moon, Venus
and Saturn. Verses that Brihat Jataka ch. 11 or
Phaladeepika ch. 7 already carry ship once. Crux C478.

**Brihat Jataka ch. 23's evil yogas** (`rules-engine.md`). **Numbers:**
none moved; this adds 42 rules. Varahamihira's chapter on malefic yogas,
read in Iyer's 1885 translation, joins the nabhasa set: the want of sons
and of a wife and the wife's fate in vv. 1 to 6, the diseases of vv. 7 to
12 including the eclipsed luminary rising, and the mind, the body,
bondage and service of vv. 13 to 17. Crux C476.

**Brihat Jataka ch. 11's raja yogas** (`rules-engine.md`). **Numbers:**
none moved; this adds 30 rules. Varahamihira's chapter on the birth of
kings, read in Chidambaram Iyer's 1885 translation, joins the nabhasa set:
exalted malefics, v. 2's 32 yogas of four exalted grahas as two counts,
v. 3's vargottama lagna and Moon aspected by four, the fourteen figures of
named signs that make a king of the low-born, the seven that make one of
the royal-born, and v. 20's two. Eleven figures no sky of 1800 to 2400
holds, and the cofiring page says why of each. Crux C475.

**Phaladeepika ch. 7's Maharaja yogas** (`rules-engine.md`). **Numbers:**
none moved; this adds 46 rules. The chapter's figures that make a king,
read in Sastri's 1937 translation, join the nabhasa set: grahas dignified
in kendras, a debilitated graha bright and retrograde, dig bala by ch. 2
v. 6's houses, the vargottama lagna and Moon, the full Moon's figures by
ch. 19 v. 8's ten middle days, the figures of named signs, a graha at ch. 1
v. 6's highest exaltation, v. 24's four yogas of the learned, and vv. 26 to
30's five kinds of the debilitated graha lifted, which settle part of C87.
Cruxes C472 to C474.

**Phaladeepika ch. 6's yogas** (`rules-engine.md`). **Numbers:** none
moved; this adds 76 rules. The book's catalogue of named yogas, read in
Sastri's 1937 translation with the Sanskrit beside it, joins the nabhasa
set: the five great men and v. 4's grades for how many hold; Sunapha,
Anapha, Durudhara and Kemadruma with v. 5's cancellation; the Vesi family
about the Sun by class; the kartaris and Susubha; Mahabhagya in both its
forms, Kesari, Sakata and the Moon's three places from the Sun; Vasumat,
Amala, Pushkala, the two malas, Lakshmi, Gauri, Saraswati, Srikantha,
Srinatha and Virinchi; the 66 exchanges of lords as Dainya, Khala and
Maha; Parvata, Kahala, Raja, Sankha and Adhi; and the twelve houses' good
and ill yogas, Chamara to Musala and Ava to Vimala, and v. 70's two
figures from the lords of the evil and the good houses. Every rule holds
on some computed sky but three, all five great men at once and v. 70's
two, which instants in 2257, 1823 and 1964 fix. Cruxes C464 to C471.

**The day's results** (`varshesha.md`). **Numbers:** none moved; this
adds answers. `teistro_tajika::dina_phala` and `sdk.chart().dina_phala`
read the *Tajika Nilakanthi*'s day's results (Varsha Tantra, the month's
and the day's results, vv. 18–33) from a day's chart and its lord: the
Moon's state, one of twelve of 2°30′ within her sign; each house's
navamsha lord joined or befriended by a benefic or seen by the Moon; the
Dinesha, the Varshesha, the Masesha and the Muntha's lord where they
stand; and fourteen clauses about the chart as a whole, the papa and
shubha kartari among them, read by motion as the gloss reads them. As
with the month, the clauses that hold are reported and no verdict is
given. Every day row a `masaPravesha` record founds now carries
`dayResults`, read in Node, Python, Dart and Java. The month's and the
day's results count the chapter's own malefics, the Sun, Mars, Saturn and
the waning Moon, under a new `results.kshina`, rather than the year
yogas' Mars and Saturn. Verses 22–25 are not built. Cruxes C460 to C463.

**The day's lord (Dinesha)** (`varshesha.md`). **Numbers:** none moved;
this adds answers. `teistro_tajika::dinesha` and `sdk.chart().dinesha`
read the *Tajika Nilakanthi*'s day's lord (Varsha Tantra, the month's and
the day's results, v. 17). It is the strongest of seven office-bearers
that aspects the day's lagna: the month's six with the day lagna's lord
added. The Muntha moves on 5′ a day. A `masaPravesha` record with a
`month` and a `place`, refused before, now founds each day's chart and
carries its `dinesha` on every day row, read in Node, Python, Dart and
Java. Cruxes C458 and C459.

**The month's results** (`varshesha.md`). **Numbers:** none moved; this
adds answers. `teistro_tajika::masa_phala` and `sdk.chart().masa_phala`
read the *Tajika Nilakanthi*'s month's results (Varsha Tantra, the month's
and the day's results, vv. 7–13) from a month's chart and its lord. Each
house is read through its navamsha lord and its lord's navamsha lord:
friendly or inimical, the Moon's aspect on both, debility and combustion,
and the first's strength, with the lords of v. 10 each sees. The year
lagna's lord, the Masesha, the Varshesha, the month lagna's lord and the
Muntha's lord are judged where they stand (vv. 12–13). The verses state
clauses and weigh none, so the clauses that hold are reported and no
verdict is given. What the verses leave open is cruxes C453 to C457. Every
month row a `masaPravesha` record founds at a `place` now carries
`results` beside `masesha`, under the record's new `results` floors
(`{weakBelow, strongFrom, kshina}`), read in Node, Python, Dart and Java with the
grahas as each binding's own members. The design page's claim that the
verses do not name the day's office-bearers is corrected: v. 17 names
seven, and the Dinesha is still to build.

**The aspect configurations** (`western-configurations.md`). **Numbers:**
none moved; this adds answers. `sdk.chart().western_configurations` reads
the grand trines, T-squares, grand crosses, yods, kites, mystic rectangles
and stellia a chart holds. Each shape is geometry over the aspects
`western_aspects` answers under the same request, so a shape holds exactly
when its aspects do, under the same orbs. The names are modern and no
earlier text states them, so the geometry is the definition and nothing
interpretive ships. A stellium is counted by tropical sign, three by
default (`ConfigurationRules::stellium_least`). A smaller shape names the
larger ones it is inside, rather than being dropped. Edward VII's nativity
holds two T-squares, each read back from his aspect table. The shapes cross
the boundary as the chart-request record `westernConfigurations` (`aspects`,
`orbs` and `stelliumLeast`, laid flat, each optional), read back as every
chart's `westernConfigurations` in Node, Python, Dart and Java, with the
bodies, apex and sign as each binding's own members. The refusal of a
stellium under three names `stelliumLeast`, the field as written.

**The month's lord (Masesha)** (`varshesha.md`). **Numbers:** none moved;
the year's lord is the same chain through a trait. `sdk.chart().masesha`
reads the month's lord from the birth, year and month charts after the
*Tajika Nilakanthi*, Varsha Tantra, vv. 3–5. The six office-bearers are
the lords of the month lagna, the Muntha (moved 2°30′ a month), the birth
lagna, the Tri-Rashi, the Sun's or Moon's sign and the year lagna. Of
these, the strongest that aspects the month lagna is lord. The reading
that "others" hold, the month lagna's lord outright, is
`MaseshaReading::LagnaLord`. `teistro_tajika::Bearers` lets the one chain
choose among any set of office-bearers. The commentary's month example,
which supposes a Muntha only the natal-degree reading gives, is recorded
under crux C107 as evidence; the default is unchanged.
The month's lord crosses the boundary in the `masaPravesha` record. Given a
`place` (`"birth"` or a residence, as `varsha.place` is written) and
optionally `masesha` rules, each of the year's months is founded there and
its row carries `masesha`, read in every binding with the chain as that
binding's own year lord. A place beside a `month` is refused as
`masaPravesha.place`, since a day's lord is not built. The year lord's
`Varshesha` and `Claim` now serialise in camelCase (`moonPassedOver`,
`aspectsLagna`), the spelling every other answer uses.

**The month's and the day's chart (Maasa and Dina Pravesha)**
(`annual-chart.md`). **Numbers:** none moved; this adds answers.
`sdk.chart().masa_praveshas(&birth, reading, year)` answers the twelve
instants at which the Sun stands one sign further than at the year's return.
`dina_praveshas(&birth, reading, year, month)` answers the thirty instants
at which it stands one degree further than at the month's start. The rule
is the *Tajika Nilakanthi*'s (Saṃjñā Tantra, the monthly and daily entry,
v. 1), and its commentary's worked example is asserted. Each instant is read
back through a chart founded at it. The mean year, which places no Sun, is
refused as `reading`; a month outside one to twelve is refused as `month`.
A chart request's `masaPravesha` record (`{year, month?, reading?}`) carries
it across the boundary to Node, Python, Dart and Java. The answer is rows of
`{year, month, day, at, sunDeg}`, with a year's months each as its first day.
The Node and Python types refuse the mean year at compile and type-check
time.

**The dossier: a chart as text for a language model** (`dossier.md`).
**Numbers:** none moved; nothing computed changes. `teistro::dossier::dossier(&document, &options, &[])`
writes a chart document as compact text a model reads in a prompt: the
line `# teistro dossier 2`, a legend of only the sections written, then
each of fifteen sections (`CHART`, `NOW`, `GRAHAS`, `HOUSES`, `VARGAS`,
`DASHAS`, `PANCHANGA`, `ASHTAKAVARGA`, `SHADBALA`, `BHAVA_BALA`,
`VIMSHOPAKA`, `JAIMINI`, `POINTS`, `ASPECTS`, `AVAKAHADA`) as a banner, a
header of `|`-separated columns and rows. A section declares its columns
once and the header and the legend are both written from them, so no
column goes undocumented; members are bare catalogue keys; no clock is
read, so a chart under the same options is the same bytes, and only an
`at` marks the running dasha periods and expands their branch. Presets
choose sections (`FULL`, `FAMILY`) and never thin them; a section named
that the chart lacks is refused by its place with what would compute it.
`DossierSection` is a trait, so a consumer's section is written and
documented the way a built-in one is. A chart request's `dossier` record
writes every chart's dossier on the request's clock, widening the request
with the sections it names, and section 137 carries them across the C
boundary; the agent server reads the record. Every binding reads it as
a string (`chart.dossier`; Java's `chart.dossier()`), the sections typed
as a closed set in Node, Python and Dart, and the parity example holds
the four, wasm and Rust to the same bytes of a dated dossier. A `RULES`
section writes every rule that held under the request's `rules` record
(`RulesSection`, passed by a Rust caller as an extra section), a
`GOCHAR` section each graha's transit at the `gochar` record's instants
(`GocharSection`), the dossier's `fixed`, `word` and `civil` writers are
public for a consumer's own section, and the
API description no longer drops a bracket inside a code span
(`data[len]` had read `datalen`). The dossier is measured
(`dossier-measured.md`, `cargo xtask dossier`): over 53 of the corpus's
births with every section a whole dossier is 0.39 of the document's
canonical JSON, and every section is smaller than the JSON it writes
from. The measurement found the Avakahada the one larger, so format 2
writes a section's columns once, in its header line, and no longer
again in the legend.

Every request record now refuses a record written as a list: serde read
a struct from its fields in order, so `[]` passed for any record whose
fields all default was read as that default record, and `[0.5]` as its
first field. A record is written with its field names, and the refusal
names where the list stands (`dossier`, `shape.rings[1]`).

The conformance corpus moves to 0.12.0, which adds JPL's DE440 itself
(CSPICE's geometric states, evidence rank 1), and every built-in tier is
now scored against it (`kit::jpl`). No SDK number moved. The run measured
what the corpus's charts could not: away from 2000 the full tier's
theories drift from DE440, to about 3″ for the Moon and Mars and 7″ for
Neptune by 2400, and VSOP87's distances for Uranus and Neptune are tens of
thousands of kilometres off; each is a named, measured divergence.

**Numbers:** the reference engine's own corrections moved what the SDK is
measured against, not what it computes. All six findings the SDK filed
against Teimeris were fixed upstream and the recorded tables were taken
again under the engine's corrected profile: its sidereal time no longer
steps by 1.9″ at 2050, its Moon's parallax and disc now come from the
same distance, its Horizon co-ascendant at the equator agrees with every
other system, its star table's five wrong rows are right, and its IAU
2000B nutation carries the model's fixed offsets. The SDK's own numbers
are unchanged: it already computed all six the corrected way, which is
why the comparisons tightened rather than moved (the Moon's parallax from
0.5″ to 0.0002″, the equation of time from 0.2 s to 0.0075 s beyond 2050,
the galactic-centre ayanamshas from 0.68″ to 0.05″).
The Bikram Sambat table's computed rows moved. Every year
outside the official span (BS 1970 to 2095) is now computed by the SDK's
own engine (the Surya Siddhanta as the text prints it, Nepal's clock,
Kathmandu, the punya-kala rule) and the table runs from 1700 to 2500 BS;
the earlier rows for 1856 to 1969 and 2096 to 2457 were the baseline
engine's projections and differ from these by a day at some month
boundaries, and 2096 to 2100 are computed, no longer marked official.
Inside the official span no date moved; eleven boundaries there now
report `Divergent`. Sunrise and sunset from modern positions compute for
the first time (the rise and set solver); Delta T's values are
unchanged by their move from `time` to `astro`. The Surya Siddhanta's
star planets now report the text's daily motion (II.50 to 51) instead of
a central difference of the text's places, up to 0.23° a day apart for
Mars; their longitudes did not move. The text's latitudes, its Lagna and
the planetary hours compute for the first time. Crossings and stations
compute for the first time: sign ingresses with their retrograde
re-entries, the tithi, nakshatra, yoga and karana boundaries, composite
angles and single targets, and the stations, over any source of
longitudes. The boundary solver's narrowing moved from bisection to the
ITP method: every searched instant (a sunrise, a sankranti, a boundary)
is still the middle of a bracket no wider than its tolerance, so an
instant may differ from the previous release's by up to that tolerance
(under a hundredth of a second for the sankranti and the sunrise), in
about a quarter of the evaluations. The twelve star-anchored ayanamshas
(True Chitra, True Revati, True Pushya, True Mula, Sheoran, the four
Galactic Centre and the three Galactic Equator members) compute for the
first time, over the star table's SIMBAD astrometry (Hipparcos, the new
reduction, and Gaia DR3) and the SDK's own Earth ephemeris, so every
provider gives the same sidereal longitudes under them; the star table
itself (128 catalogued members) has places for the first time. The
planetary phenomena compute for the first time: elongation, phase angle
and illuminated fraction, apparent disc and horizontal parallax, and the
visual magnitude under the Astronomical Almanac's models (Mallama and
Hilton 2018 for the planets); so does the equation of time. A provider
may now answer a crossing search itself (the `CROSSINGS` override, with
its vtable slot and two kit checks): under `PREFER_NATIVE` Teimeris's own
search answers within 0.004 s of the SDK's kernel, so no instant moves
beyond that. The kit's Surya Siddhanta ayanamsha expectation for a modern
engine is now the catalogued epoch definition (18.94° at Burgess's 1860
instant), the text's own value being the classical astronomy's alone.
The Greenwich apparent sidereal time is now the IAU 2006 expression with
the IAU 2000B nutation (`gst06b`) instead of the IAU 2000 one (`gst00b`):
the meridian, every house cusp and the equation of time move by under
0.002″ (6e-7°) between 1950 and 2050 and by 0.01″ at 1850, and
Teimeris's sidereal time inside its window is matched within 0.0012″.
Visibility and the heliacal phenomena compute for the first time
(`astro::visibility`): the state of a body near the Sun on a day and the
days it appears and disappears, under the Surya Siddhanta's degrees of
time, the tradition's combustion orb or Ptolemy's arcus visionis, each
named in the call. The local mean midnight helper moved from the
classical crate to `astro::sky` unchanged. A composite quantity's two
bodies (the tithi, the yoga, an aspect) and a visibility reading's body
and Sun are now read in one position request: no instant moves, and the
tithi search costs 45 % less measured against its previous form in the
same run. Teistro Intl computes for the first time (`teistro-intl`): the
stable `MessageFormat 2` grammar with the SDK's functions, validation
with the catalogue as the authority for entity keys, `.tpack` packs and
`.tbundle` locale bundles, typed accessors for TypeScript, Dart and Rust,
and the `teistro-intl` command line; the SDK's `i18n/` ships `en-Latn`
and `ne-Deva-NP` with the entity records of the grahas, the signs, the
nakshatras and the Lagna. The engine's runtime API: a pack or bundle
loaded after construction, in-memory overrides, and the report of what is
loaded and covered. The date functions: `:date`, `:time`, `:datetime`,
`:ghati` and `:duration`, calendar-aware over the calendar crate, with
the patterns and names a locale declares in `sdk.calendar` (shipped for
`en-Latn` and `ne-Deva-NP`), era records for the nine eras, and the
`useGrouping` and `minimumIntegerDigits` options on numbers. The
baseline engine's entity name tables are imported (`teistro-intl migrate
baseline`): 274 records in each of four languages, `hi-Deva-IN` and
`sa-Deva` joining the shipped locales at `base` completeness. The C ABI
computes for the first time (`teistro-ffi`, `bindings/c/include/teistro.h`):
contexts from a profile, a JSON settings patch, a locale and the port's
vtable; the last error with its message, field and hint; keys and ids;
dates in every shipped calendar; civil times to instants with the zone
metadata and the scale conversions; the locale engine over the embedded
bundles; the frame a request asks for by name (centre, equinox,
coordinates, zodiac, corrections) rather than by its packed bits; and
positions through the port completed into that frame, as a result blob
(`TSRB`) with the completion steps and the provenance envelope. The C
binding's own test compiles against the header with warnings as errors
and runs (`cargo xtask check-c`). The Node binding's generated layers
come from the same description: the TypeScript surface (every enum a
string union with a frozen table, every boundary struct a readonly
interface with its units, ranges and examples), the catalogue's tables,
and one decoder per result blob reading columns as views over the blob's
own bytes; `cargo xtask check-node` runs the decoders against blobs the
library produced and type-checks a consumer at maximum strictness. The
Node addon computes for the first time (`bindings/node`, generated napi
glue over the C ABI with a hand-written layer above it): a context from a
profile, a settings patch and a locale; dates in every shipped calendar;
civil times to instants with their zone metadata and the scale
conversions; messages in any loaded locale; and positions through the
ephemeris port, decoded from the result blob on first use. A failed call
is a `TeistroError` carrying the status, the code, the field and the hint
the library gave. An ephemeris written in JavaScript answers the SDK for
the first time: an object with a `positions` callback is bound into the
port's vtable, asked once for a whole grid, and may refuse a frame by
answering with nothing, in which case the astronomy layer completes the
rest from the provider's own frame. The Dart binding computes for the
first time (`bindings/dart`, generated `dart:ffi` declarations, value
classes, catalogue enums and blob decoders with a hand-written layer
above them): the same calls the Node binding answers, with a context
freed by a native finaliser, a bitset field read as a `Set`, and a call
that hands back two things returning a named record whose fields are the
Node object's. An ephemeris written in Dart answers the SDK for the first
time: a class with a `positions` call is bound into the port's vtable
through an isolate-local callback, asked once for a whole grid, and may
refuse a frame by answering with nothing, in which case the astronomy
layer completes the rest from the provider's own frame. The two bindings
are held to each other by a parity gate: one scenario walked through both
ergonomic layers, ninety-six values reported by each, and the two
compared value by value. Both refuse a library that is not the build they
were generated from: `ts_build_info` says what a build is (version, ABI,
commit, profile, target, sanitizer, compiler), and a mismatched version,
a sanitizer build, or an unoptimised one the loader searched out is
refused rather than loaded. Both carry the SDK's typed message accessors,
so an application spells a message key once, in the generator: every
message of the SDK's locale is a function of its typed parameters, and
every catalogued entity is its forms in the locale
(`ctx.messages.sdk.reason.grahaInBhava({ graha: 'graha.JUPITER', bhava: 7 })`,
`ctx.entity('graha.SUN').name`), over the new `ts_intl_entity` entry
point. A time renders on a twelve-hour clock where a locale reads one:
`:time hour12=true` gives every pattern the hour on both clocks, the
locale's word for the part of the day and its am or pm, so English reads
`6:15 am` and Nepali `बिहान ६:१५`. A Sanskrit or Nepali term written in
Devanagari reads in Latin: the transliteration is a table
(`teistro_intl::translit`, `ts_intl_transliterate` at the boundary), and
`sa-Latn` is derived from `sa-Deva` by it, so a Latin-script reader gets
all 274 entities without anyone writing them twice. The sources go to a
translator's own tools and come back: `teistro-intl export xliff` and
`import xliff` round-trip every message and entity form as XLIFF 2.1. A
latitude can no longer be passed where a longitude is wanted: the
description says which quantity a number carries, TypeScript gets a
branded type, Dart an extension type and Python a `float` subclass, and
the constructor checks the range.
A research study's uncertain births moved: an uncertain birth's
window is now read every `uncertaintyStepMinutes` (2 by default) out to
both edges, where it was read at its two edges alone, so a rule that
changes and changes back inside the window is counted unstable on that
chart rather than present or absent (`research-measured.md` §5 counts the
cells the edges alone called stable). A study of births known to the
minute is unchanged, and so is its input hash.

**Five more derived points** (`crates/points`, `derived-points.md` §13).
Kala, Mrityu, Yamaghantaka and Ardhaprahara are the ascendant where the
Sun's, Mars's, Jupiter's and Mercury's eighths of the arc begin (BPHS ch.
3 vv. 66 to 70), the rule Gulika already follows with another lord; the
Indu lagna is a sign counted from the Moon's by the kalas of the two
ninth lords (Uttara Kalamrita, Kanda I section 4 v. 27), at the Moon's
degree. A chart's points go from 14 to 19 and every existing point is
unchanged. Where inside a portion the four are read, and what a sum
twelve divides counts, are cruxes C405 and C406; the Vighati lagna does
not ship, since no text read defines it (C407).

**The Python binding computes for the first time** (`bindings/python`,
generated `ctypes` declarations, value classes, catalogue enums and blob
decoders with a hand-written layer above them): the same calls the Node
and Dart bindings answer, from a package with **no runtime dependency**
and nothing to compile, because it loads the shared library the release
already builds. An ephemeris written in Python answers the SDK for the
first time, through `CFUNCTYPE` trampolines that catch everything a
provider raises, because an exception escaping a `ctypes` callback would
otherwise return zero and the port would read that as success. A decoded
positions column is a read-only `memoryview` over the blob's own bytes,
which `numpy.asarray` wraps without copying, so numpy interop costs
nothing and is not a dependency. The parity gate now walks its scenario
through **three** ergonomic layers and compares 103 values from each.

Every binding gained the eighteen units the boundary had been missing:
`ObliquityC`, `HorizonRequestC`, `CrossingRequestC`, `CrossingEventC`
and `CapabilitiesC` carried floating-point fields with no unit, range or
example, so the C header, the TypeScript surface, the Dart classes and
the documentation site all documented them as bare numbers. A
falsification pass over the API description (`cargo xtask surface`, held
by `check-surface`) found them, along with the parameter role no entry
point uses — which the Python emitter refuses by name rather than
guessing at — and the fact that each binding's reserved-word rule fires
in a different place, so the three word lists moved into one module
where they can be counted.

**The documentation site's guides hold no code of their own.** Every
program a guide shows names the file it was cut from in its title, which
the site prints above it, and `cargo xtask check-guides` holds each run
of its lines to that file, in order and unbroken but for comments: a
shared example, which `check-parity` runs in every binding, or an
adapter's consumer or the Flutter app, which their gates type-check or
build. A guide's output block is held by `check-parity` to what its
example printed. Writing it found the research guide still saying an
uncertain birth was read at its edges, and every install snippet differed
from the example it was copied from. Six guides join it, each walking
through shared examples with what they print: a birth chart, calendars,
an almanac, interpretation, the annual chart, and positions with an
ephemeris of your own.

**The reference names the call each binding makes.** An entry point's
page shows the operation that reaches it in Node, Python, Dart, Java and
Rust, read from the parity runners that compile and run those spellings,
beside the C declaration. Its tabs had named only the Node addon's and
the Dart library's mechanical methods, derived by a naming rule that
spelled napi's `calendarConvert` as `calendar_convert`. Reading the
context's own methods also found that the surface reaches the
`context` module, which the measured areas page had called unreached,
and its sentence on the unreached modules counted five where it listed
four.

**A value a consumer writes can be copied with one field changed.**
Showing the guides' calls in every binding side by side found the
sidereal frame spelt out field by field in Dart and Java, all nine of
them, where Node spreads the canonical frame, Python calls
`dataclasses.replace` and Rust calls `with_zodiac`. Every generated
value a consumer passes in now has Dart's `copyWith` and a Java
`with<Field>` per component, so the frame is
`canonicalFrame.copyWith(sidereal: true, ayanamsha: Ayanamsha.lahiri)`
and `canonicalFrame().withSidereal(true).withAyanamsha(Ayanamsha.LAHIRI)`.
Java's context gains `positions(instants, bodies, frame)`, so a frame
no longer needs a whole `PositionRequest` with a bare `true, null` in
it. A grid's instant count is `jdCount` (`jd_count`) in every binding:
Python and Java had called it `instant_count` and `instantCount`.

**Java's research area is typed.** Its rules, tests and control were
maps, where Dart had typed them all along. A study now takes the
generated `RuleRequest`, a `ResearchGroupTest` built with
`ResearchGroupTest.builder(seed, permutations, ResearchContrast.caseVsRest(1))`,
a `ResearchEventTest`, a `ResearchControl` and a `ResearchReplicateTest`.
A seed is a `long` or a `BigInteger`, written as the decimal string every
binding sends. `typecheck/Wrong.java` holds that a map no longer
compiles in their place, and the eight research entries have left the
lint's list of untyped parameters.

**Java's engine is `engine()`.** Every other binding names the plugged-in
engine's own functions `engine`, and so did the Java design page; the
context called it `ephemeris()`. The reference also gains Java's
`dispose`, which the runner spells as a method reference, `ctx::close`,
and the reader now follows.

**Strata reach research's statistic and its effect.** **Numbers:** a
`compare` whose design has strata ranks by another statistic, so its
`observed`, its p-values and its corrections move. A study without strata,
or with every chart in one stratum, answers exactly as before, which a
test holds. The shuffle was already inside the strata; the statistic was
not, so it mixed the strata's prevalences back in. On a Simpson's table,
where every stratum's ratio is 1 and the crude ratio 0.59, it read an
effect. A case-against-rest test under strata now ranks by the
Cochran–Mantel–Haenszel statistic. The exact p is given under strata
too, as the convolution of the strata's hypergeometrics. The effect
gains `pooled`: Mantel–Haenszel's risk and odds ratios with their
Greenland–Robins and Robins–Breslow–Greenland intervals, and Breslow–Day's
p, with Tarone's correction, that one odds ratio fits every stratum. Each
is held against statsmodels on three strata whose ratios differ (C369).

**An event study's restricted pairing is drawn exactly.** **Numbers:** the
default shuffle is now `research/shuffle/2`. Every study's answer names it,
and its input hash moves with it. A timed study under `RESTRICT_PAIRINGS`
draws other pairings, so its p-values move; every other draw is `/1`'s,
bit for bit. `/1` drew whole permutations and rejected any that put an
event before a birth. It refused after 10 000 draws, which a cohort
spread over decades reaches for want of luck. Each event now takes,
earliest first, a subject uniformly from those born before it and not
yet taken. That makes every allowed pairing equally likely and never
refuses a study that has one (C368). `/1` stays selectable through the
test's `shuffle`.

**A chart says what its instant falls in, and two rules that never could hold now can.**
**Numbers:** no number moved; two rules that could never hold now hold
where their conditions are met. `ChartRequest::with_moment` adds the
chart's `moment`: the sign rising, when it rose and when it sets, and the
eclipse seen where the chart is cast (`NONE`, `LUNAR`, `SOLAR`, or
`UNJUDGED` over a classical sky). A lunar eclipse counts through its
umbral phase with the Moon up, and a solar one with the Sun up (C378).
A request for rules that read either asks for the section itself, and
`with_everything` includes it. A sky of 6000 charts found
`LAGNA_GANDANTA` and `BJ_ECLIPSED_MOON_IN_LAGNA_MARS_EIGHTH` never
holding, because the rules were given no lagna span and no eclipse. The
gandanta now holds in the first and last half ghatika of its signs.
`TS_CHART_MOMENT` carries the section across the C boundary, a row a
chart with an edge or a greatest moment that is not there as NaN, and
`moment` asks for it in Node, Python, Dart and Java (`chart.moment`) and
in a found request's JSON. The type is `RisingSign`, because the catalogue
already names a sign's way of rising `Rising`.

**The boundary runs under Miri and the sanitizers.** **Numbers:** none
moved. Verify runs the unit tests of the two crates that hold `unsafe`
code, the C ABI and the engine vtable, under Miri, and their unit and
integration tests built with AddressSanitizer and LeakSanitizer. It runs
the ephemeris memo, which threads may share, and the surface's
per-thread contexts under ThreadSanitizer. None of them found a defect in
the SDK. Miri found one in sha2 0.11.0's aarch64
backend, already fixed upstream and not yet released, so the Miri job uses
sha2's soft backend until a release carries the fix.

**A context costs a hundredth of what it did.** **Numbers:** none
moved. Each context decoded every embedded message bundle again, about
22,400 allocations and 2 MB. The bundles are now decoded once per
process and shared, and a context copies a locale only when it loads a
pack into it. Building one now takes 212 allocations and 26 KB. A pack
loaded into one context still never reaches another.

**The C ABI gives back everything it hands out.** **Numbers:** none
moved. A test runs each family of entry points a hundred times under an
allocator that counts frees as well as allocations, and requires every
byte back. No family keeps any.

**The cruel shashtyamsha and liberation.** **Numbers:** 1 more evil
joins the arishta set and 2 liberations the `loka` readings (1910 shipped).
Jataka Parijata ch. 4 v. 69 reads the eighth lord or Saturn in a cruel
sixtieth of its sign, by the commentary's own table of which of the sixty
are cruel, and vv. 105 and 106 close the chapter with two figures of
liberation (crux C396).

**The Vaiseshikamsha names, and a count over conditions.** **Numbers:** 3
more long lives join the ayur set (1907 shipped), and the rule language gains
`n-of`, which holds when between `atLeast` and `atMost` of its conditions do.
Jataka Parijata ch. 4 vv. 102 to 104 place a graha in its Gopura, Simhasana,
Paravata or Devaloka amsha, which is a count of its own vargas of the ten,
now written as an `n-of` over `in-varga` conditions. A reading that asks the
shipped rules now computes the D7, D10, D16 and D60 too (crux C396).

**Jataka Parijata's missing pages.** **Numbers:** 3 antidotes join the
arishta set and 3 long lives the ayur set (1904 shipped), and 29 more
firings of the chapter's evils over the corpus are now cancelled. Sastri's
translation lacks four pages of ch. 4, so vv. 71 to 73, 97, 98 and 100 were
read in the Sanskrit commentary instead (crux C396). They give a strong
lagna lord with benefics in a kendra, the full Moon in a benefic's sign or
navamsha, a strong unafflicted benefic in a kendra, and three figures of
very long life. The note on v. 68 now says what vv. 69 and 70 ask, a cruel
shashtyamsha, which is not built.

**Zodiacal releasing reports its peaks and the loosing of the bond.**
**Numbers:** none moved; both read periods the kernel already makes.
`releasing_angle(lot, sign)` is the whole-sign angle a period's sign
holds from a lot, `LotAngle::First`, `Fourth`, `Seventh` or `Tenth`, and
nothing at no angle: the lot standing as the Ascendant (*Anthologies*
II.17K) and Fortune's angles judging a releasing period (IV.7, crux
C423). The lot is Fortune's sign for Daimon's releasing too (C424), and
the angle is reported, not scored (C425, C426).
`ReleasingDasha::loosing(parent)` is the period at which a level, its
twelve signs spent, passes to the sign opposite the parent's (IV.4,
IV.10), and `ReleasingDasha::is_loosed` holds for it and every period
after it, read off the path, so a stored row answers the same (C427).
The Rust surface only: a dasha row already carries the `path` and `sign`
these are read from, so no record gains a field.

**Synastry house overlays.** **Numbers:** none moved.
`ChartArea::synastry_houses` counts each chart's planets and lagna in
the other chart's houses, both ways, on the cusps that chart's own
Western houses use: the division the `HouseRequest` names, else the
profile's, else Placidus. A point on a cusp is in the house it opens
(`western::house_overlays`, C417). Leo reads no planet in another
chart's house, so the overlay is later practice built from the single
chart's rules. The Rust surface only: the `synastry` record gains no
field, since no blob section would answer it.

**Dispositor chains and the final dispositor.** **Numbers:** none
moved. `Dignities` gains `dispositions`: each of the seven's dispositors
followed until one repeats, where each chain stops (a planet in its own
sign, or a cycle reported whole, a mutual reception by house being one of
two), and the final dispositor when every chain stops at one planet in
its own sign (Leo p. 130 and Lilly p. 161 for the dispositor; the chain
is later practice, C413). `ChartArea::dispositions` reads a chart under
the traditional rulers or the modern ones, which give Aquarius, Pisces
and Scorpio to Uranus, Neptune and Pluto (C414). A cycle is never a final
dispositor (C415), and the nodes are refused (C416). At the boundary the
dignities' chains cross in five sections from id 130 (`dispositions`,
`dispositor_chains`, `dispositor_steps`, `dispositor_ends` and
`dispositor_end_members`, with the closed enum `TsChainEnd`), and every
binding's dignities reading gains `dispositions`: its chains, ends and
final dispositor. The modern rulers stay the Rust surface's.

**The tithi pravesha** (`tithi-pravesha.md`, C443 to C447). **Numbers:**
none moved; the solar returns and the hit list are unchanged.
`sdk.chart().tithi_praveshas(&birth, rule, through)` answers, for each
year `1` to `through`, the instant the Moon's elongation from the Sun
returns to the birth's, the hit list's phase return
(`Founder::elongation_events`, C420), chosen around that year's sidereal
solar return. `TithiRule::NatalSign`, the default, takes the return while
the Sun is in its natal sign (C444); of two the nearer the solar return
(C445), and with none the nearest return, reported as
`picked: NEAREST_RETURN` (C446). `TithiRule::NearestReturn` takes the
nearest whatever the sign. Each answer carries the solar return, the
elongation, the rule that picked it and how many returns the sign held.
No classical text defining the chart was found; the rule is the
practice's own sentence, rank 3, and no verse is cited (C443). The year's
chart is the caller's to found where the native is. A chart request's
`tithiPravesha` record (`TithiPraveshaRequest`: `through`, and optionally
`rule`) finds them for every chart in a batch, a refusal named as
`tithiPravesha.through`; section 136 carries each chart's years across
the C boundary as canonical JSON, and the agent server reads the record.
Node, Python, Dart and Java read each chart's years as typed values
(`chart.tithiPravesha`, `chart.tithi_pravesha`, Java's
`chart.tithiPravesha()`), with `fellBack` beside the two rules, and the
shared parity example prints three years alike in all five.

**Half- and quarter-returns.** **Numbers:** none moved. `returns`,
`BodyReturn` and the hit list are unchanged, and offset 0 of the new call
gives `returns`' instants bit for bit. `sdk.chart().returns_at(&birth,
from, to, grahas, offsets)` answers each graha's crossing of the line
`offset` degrees past its natal longitude, forward in the zodiac (crux
C434). The Sun's at `OffsetReturn::HALF` is the demi-solar return, and
at `OffsetReturn::QUARTERS` the quarti-solar returns. These are
twentieth-century practice: Morin has no half- or quarter-revolution, so
none is cited (C433). Any graha takes them, the Moon's quarters falling
over a month (C435). Any whole degree from 0 to 359 can be asked, and
360 or more is refused on `offsets` with the same line named in the hint
(C436). Each row reads like a return: the chart's own zodiac, the
settings' centre, the caller's place (C437). The Sun's quarters of 2000
fall 88 to 95 days apart, each read back to the arcsecond from a chart
founded at it. The Rust surface only. A binding asks for the half-return
as its hit list's opposition, and tells a quarter's side apart from the
chart it founds at the instant.

**A hit list reports an eclipse on a natal point.** **Numbers:** none
moved; both kinds are asked for by name. `SOLAR_ECLIPSE` and
`LUNAR_ECLIPSE` are the almanac's own eclipses whose luminary, at the
greatest moment and in the chart's zodiac, stands within
`eclipseOrbDeg` of a natal point the request names: 3° by default (crux
C422), the Sun's degree for a solar eclipse and the Moon's for a lunar
one, every kind counted and carried on the hit (C421). A classical
astronomy is refused on `kinds`, as its eclipse is its own method. The
`hits` section carries the kind in its `solar_eclipse` or `lunar_eclipse`
column and the point in the `to_*` columns, and every binding reads it.

**The Sarvatobhadra chakra's vedha, gochar's second layer** (`gochar.md`
§8, C428 to C432). **Numbers:** none moved; `gochar()`'s verdicts are
untouched. `teistro_gochar::sarvatobhadra` builds *Narapati Jayacharya
Svarodaya*'s 81-cell chakra from its own rule (vv. 2–9) and holds it to
the 1946 print cell for cell, and `sarvatobhadra()` reads a sky against a
native's star, sign, tithi, weekday and name: each graha's star, the lines
it looks along (the five by their motion, the Sun, the Moon and the nodes
all three), its nature (a benefic in a malefic's sign, and the waning
Moon, malefic), every cell it strikes and how, and for each of the
native's points the malefics and benefics that strike it. It reports
clauses and scores nothing. The front strikes only the star at its far
end, as every worked example prints it (C429); three knobs keep the
rivals. Phaladeepika ch. 26 vv. 26–28, which `gochar.md` had named as this
chakra, are the saptashalaka and the taras, and v. 48 is the chakra's
verse (C428). Through the façade, `sdk.chart().sarvatobhadra(&natal,
&SarvatobhadraRequest)` reads it at many instants, the transit charts
founded in one batch: the native's star and sign the natal Moon's, the
tithi and weekday the birth's from the document's panchanga, the name's
letter and vowel the request's. The five's motion is the sky's by
default, each speed against the *Surya Siddhanta*'s mean motion
(`Motion::by_speed`), since the tika gives vv. 16–18 as the motion
"without computing the grahas"; `SarvatobhadraMotion::Sun` is the
verses' own rule, the sky's where they are silent (a graha in the Sun's
sign), and `Given` the caller's (C430). A chart request's
`sarvatobhadra` record reads it for every chart in a batch, the transit
charts founded once, and section 135 carries the readings across the C
boundary as canonical JSON; the agent server reads the record too.
Node, Python, Dart and Java read it as typed values (`chart.sarvatobhadra`,
`chart.sarvatobhadra()` in Java), one reading an instant, and the shared
parity example prints each graha's strikes alike in all five.

**The fixed significators: sthira karakas and karaka bhavas**
(`jaimini-significators.md` §7, C408 to C412). **Numbers:** none moved;
the Jaimini reading gains two lists and nothing it held changes. BPHS
ch. 32 vv. 18 to 20's sthira karakas, ten (the father the stronger of
the Sun and Venus, the mother of the Moon and Mars, the stronger by the
Jaimini sign strength of ch. 46, then dignity, then the graha named
first, each saying how it was chosen), vv. 22 to 24's karaka bhavas,
seven (the 9th from the Sun the father to the 8th from Saturn death,
each with the sign it falls in), and v. 34's bhava karakas, one a house,
a table no chart changes. `teistro_dasha::jaimini::sthira_karakas`,
`karaka_bhavas` and `bhava_karaka` read them, `sthira_karakas_by` takes
a caller's own comparison, and the document's `jaimini` section and
`sdk.chart().jaimini` carry the first two. At the boundary they cross
in two new sections beside `jaimini`, `jaimini_sthira_karakas` and
`jaimini_karaka_bhavas`, with the closed enums `TsSignification` and
`TsChosenBy`, and every binding's Jaimini reading gains
`sthiraKarakas` and `karakaBhavas` (`sthira_karakas`, `karaka_bhavas`
in Python). The ABI suite holds both to the document's to the bit.
**The Black Moon Lilith in a chart** (`lilith.md`, C438 to C442).
**Numbers:** none moved; a chart that does not ask is the same to the
byte and to the hash. `ChartRequest::with_lilith(Apogee::Mean)` places
the mean lunar apogee beside the nine in `ChartFoundation::lilith`, in
the same request to the ephemeris: ELP2000-82B's mean perigee plus 180°,
in the chart's own zodiac and houses (C439). It is held to Meeus's
Example 47.a (*Astronomical Algorithms*, ch. 47: L′ − M′ + 180° with
the example's nutation, 309.143959°) to a thousandth of a degree, and to
his 40.690° a year. `Apogee::Osculating` places the apogee of the Moon's
instantaneous ellipse, which later practice calls the "true" Lilith
(C440). Both are read in the chart's frame and from its centre, as the
nine are, so a topocentric chart sees the osculating apogee moved by up
to about a degree (C441). The name is later practice; the record is the
lunar apogee, not the asteroid (C442). Lilith is not a graha and not yet
a catalogue point: the first reader that must name it adds the row
(C438). A provider that cannot place the apogee is refused on `lilith`.
At the boundary the request's reserved field becomes `lilith`
(`TS_LILITH_MEAN` or `TS_LILITH_OSCULATING`; zero is none, as it always
was) and each chart's comes back in the new `lilith` section. Node's
`found({ lilith: 'MEAN' })` and `chart.lilith`, Python's
`found(lilith=Lilith.MEAN)` and `chart.lilith`, Dart's
`found(lilith: Lilith.mean)` and `chart.lilith`, and Java's
`ChartOptions.builder().lilith(Lilith.MEAN)` and `chart.lilith()` read it
as one placed position or none, and each refuses `NONE` named, since
leaving it out says that. No reader takes it yet.
**The Nabhasa yogas read against Brihat Jataka and Saravali** (cruxes C448
to C452). **Numbers:** over the 93 recorded charts the seven window yogas
answer 58 times fewer (Nauka 18, Koota 3, Chatra 3, Chapa 2, Ardha Chandra
30, Chakra 1, Samudra 1, now none), the sankhya yogas stand down 17 times
rather than 46, and 42 of the 62 figures answer as the recording engine
does rather than 46. Each of BPHS ch. 35's thirty-two was read again
against the Sanskrit of BPHS ch. 35, Brihat Jataka ch. 12 and Saravali
ch. 21. Nauka, Koota, Chatra, Chapa, Ardha Chandra, Chakra and Samudra now
ask every house of their window to hold one of the seven, where they asked
only that the seven be confined to it: the texts word the windows as they
word the sankhya yogas, which count the signs occupied (C449). The engine
fills its Koota and confines the other six, so Koota now agrees with it and
the six differ. An ashraya yoga, Rajju, Musala or Nala, now stands down
where a dala or akriti yoga holds, as Brihat Jataka ch. 12 v. 12 and
Saravali ch. 21 v. 7 say and BPHS does not (C448); under the filled
windows 20,488 of the 36,864 skies the Sun, Mercury and Venus allow leave
it standing alone, and `crates/rules/tests/classical.rs` holds that the
cancellation falls exactly where another holds. Three readings the texts
leave open are recorded with what each rival answers: Vajra and Yava,
whose all-seven figure Varahamihira himself says the sky forbids (C450);
where Vapi's seven stand (C451); and what "three angles" asks of Maala and
Sarpa (C452).

**A hit list reports the Moon's phases and phase returns.** **Numbers:**
none moved; both kinds are asked for by name. `LUNAR_PHASE` is the new,
first quarter, full and last quarter moon, the Moon's elongation from the
Sun crossing a multiple of 90° in the chart's frame (crux C419);
`PHASE_RETURN` is the elongation returning to the natal chart's, the
directed angle, once a synodic month (C420). Both are searched by the
crossing search a tithi's ends use, over the tithi's own quantity
(`Founder::elongation_events`), and January 2025's full and new moons
fall within three minutes of the almanacs' times. The `hits` section
carries the phase in its `lunar_phase` column, and every binding reads
both.

**A hit list reports varga ingresses.** **Numbers:** none moved: the
new kind is asked for by name, `VARGA_INGRESS`, and a request naming no
kinds asks for the four it always did (`HitKind::DEFAULT`). A graha
entering a new sign of a divisional chart, in the charts `vargas` names
(the navamsha by default, the rashi refused), is reported where the
chart's sign changes and not at every part line, which is how
`vargas::change::changes` already counted them (crux C418); the lines
are `vargas::change::lines`, one more lattice in each graha's one scan.
The `hits` section carries the chart in its `varga` column, and every
binding reads it, with `vargas` and `eclipseOrbDeg` on its request.

**A day's durmuhurtas, and where the Moon points.** **Numbers:** none
moved. Every almanac day gains its `durmuhurtas`, the muhurtas its
weekday censures, chosen by `panchanga.durmuhurta`: Muhurta Chintamani's
(Vivaha Prakarana v. 52, read by deity over vv. 50 and 51, so a
Tuesday's second is the night's seventh) by default, or Raman's as
printed (crux C398). `Panchanga::is_durmuhurta` asks one instant.
`Panchanga::nakshatra_shool` (Yatra Prakarana v. 10, crux C402),
`Panchanga::chandra_vasa` (C403) and `Panchanga::chandrashtama`
(Kalaprakasika, counted inclusively, C404) read the spans the day
already carries. All four cross the C boundary: the `muhurtas` section
gains a `durmuhurta` column, each binding's `Muhurta` a `durmuhurta`
flag, and the blob three span sections, `nakshatra_shool`,
`chandra_vasa` and `chandrashtama`, which Node, Python, Dart and Java
read as a day's `nakshatraShool`, `chandraVasa` and `chandrashtama`
(`nakshatra_shool`, `chandra_vasa` in Python) with the span reader they
already have. Amrita kalam, Vijaya muhurta and Godhuli's span wait on a
text (C399 to C401).

**A day's varjyam.** **Numbers:** every almanac day gains its stars'
varjyam windows, and a muhurta search's windows are cut at each one's
ends and carry a `VARJYAM` clause against the time. So under the texts'
ranking a window inside a varjyam counts one more clause against it and
rankings can move; the `BASELINE` score reads no varjyam and does not
move, though its windows may be cut finer. No chart number moved. The
table is Muhurta Chintamani's (Vivaha Prakarana vv. 49 to 51), which
decides crux C165: `panchanga.varjyam` names it by default, Raman's as
printed, or `NONE` for the old answer. Each window is four sixtieths of
its star from the table's ghati, and it reaches every binding as a day's
`varjyam` spans and a muhurta's `VARJYAM` clause. Phaladeepika's
vishaghati rule reads the same table, and a test holds the two equal.

**Saravali ch. 48's rising signs, carried to the dwadasamsas, and
Phaladeepika's lagna row.** **Numbers:** 156 readings join the readings
set and 1 rule the arishta set (1898 shipped); no other rule's answer
moved. The lagna in each of the twelve signs (ch. 48), and in each
dwadasamsa of each sign, which ch. 51 v. 110 reads as the sign it counts
to. Phaladeepika ch. 13 v. 11's second mrityu-bhaga row is decided as the
lagna's (crux C380) and ships as a table with the rule that reads it.

**A study's dasha may be a registered system.** An event study
(`EventStudy`, a `TIMED` research request and each binding's
`research.timed`) takes a dasha system the context registered, by its key,
as well as a catalogued one, and refuses at `dasha` a key the context did
not register. `ResearchArea::timed` now borrows its study, and `EventStudy`
is `Clone` rather than `Copy`, since it holds the system's name.

**Phaladeepika ch. 13 v. 8's births.** **Numbers:** 3 rules join the
arishta set and 12 the nabhasa set (1741 shipped); no other rule's answer
moved. A birth by day in Dinamrityu or Dinaroga, and in a star's
vishaghati, as the commentaries define them (cruxes C393 and C394), and
the Moon's padas of Pushya, Purva Ashadha, Chitra, Mula and Ashlesha that
the verse gives to a parent, the native or the line (C395).

**BPHS ch. 85's inauspicious births.** **Numbers:** 22 rules join the
nabhasa set (1726 shipped); no other rule's answer moved. Births on
Amavasya, in each sixth of Krishna Chaturdashi, in Bhadra and in Vyatipata,
Parigha or Vajra, on each weekday's named sankranti and in an eclipse, and
ch. 94's nakshatras that harm the in-laws, in a new category,
`ashubha-janma`, each with its chapter's remedy (cruxes C391 and C392). A
rule may say `limb-part`, which of a limb's equal parts the birth falls
in. **Fixed:** `birth-on-sankranti` held on no chart, because every chart
maker set the sankranti flag false; the chart now carries the hours to the
day's sankranti and the condition reads its own window.

**BPHS ch. 83's curses.** **Numbers:** 76 rules join the nabhasa set
(1704 shipped); no other rule's answer moved. The chapter's curses in a
former birth that deny a son, in a new category, `shapa`: a serpent's,
the father's, the mother's, a brother's, the maternal uncle's, a
brahmin's, the wife's and a departed spirit's, each figure's note naming
its remedy, and vv. 7 and 8's two figures for no son. The Sanskrit is
followed where the translation parts from it (cruxes C387 to C390).

**Phaladeepika ch. 14's diseases, death and births.** **Numbers:** 85
rules join the nabhasa set (1628 shipped); no other rule's answer moved.
Thirteen diseases from vv. 10 and 11 in a new category, `roga`; the
death each graha in or aspecting the eighth brings, the eighth's sign
when none does, and the eighth lord's navamsha sign; v. 20's violent
deaths; a death with or without anguish; the way after death and the
world each graha of the twelfth leads to; and the births before and
after, read from the ninth and fifth lords (cruxes C383 to C386). The
nabhasa set now reads the panchanga, for v. 11's waning Moon.

**A timed study reads transits.** **Numbers:** none; no shipped rule
reads transits, and a study that names none asks no sky and hashes as
before. A rule may now say `transit-in-house` (a graha's sign in transit,
counted from a natal sign, as "Saturn in the 12th, 1st or 2nd from the
natal Moon"), and `research.timed` reads it under the sky at each event or
referent instead of through a dasha (C382). The sky costs one reading per
distinct instant per place, so the test's `maxPairs` (1 000 000 when left
out) caps it, and a study above it is refused naming `test.maxPairs` and the
count it needs; every binding carries the field. A natal reading,
`counts`, `compare` and `expected` refuse a transit rule, which a birth
alone cannot answer.

**Phaladeepika ch. 13's evils at birth.** **Numbers:** twelve rules
join the arishta set (1543 shipped); no other rule's answer moved. Nine
evils from vv. 9, 10 and 12 and three antidotes from vv. 21, 23 and 24,
each evil naming the three and BPHS's strong Jupiter in the lagna, which
v. 22 repeats: a birth in a gandanta, the Moon at her mrityu bhaga in a
kendra or the eighth, and v. 12's seven figures, each held only while no
benefic stands in a kendra or joins or aspects the lagna, the Moon or the
figure's malefics (cruxes C379 to C381).

**Mrityu Bhaga and Dagdha Rashi answer through the SDK.** **Numbers:**
the two shipped doshas that read a table held on no chart through the SDK,
in Rust or any binding, because its evaluator was never given the tables
they read; they now hold on 24 and 38 of the corpus charts the built-in
ephemeris reaches, as the engine recorded except one chart born 34 seconds
from a tithi's end. No other rule's answer moved. A rule naming a table
the SDK does not ship is now refused by the request, naming the tables,
instead of never holding.

**BPHS ch. 10's last two antidotes.** **Numbers:** two rules join the
arishta set (1531 shipped); no evil's cancellation moved on the corpus.
A malefic in the fourth or tenth between benefics, with benefics in the
kendras and trikonas, is the father's (v. 8), named by his evils only; a
malefic in the fourth with Jupiter in a kendra or trikona gives long life
(the prints' v. 51), named by every evil.

**The Bhava bala's twilight is BPHS's own three ghatis.** **Numbers:**
under the default `BPHS` special rules, a house in an ubhayodaya sign
(Pisces) gains its 15 virupas for a birth between two and three ghatis
after sunset or before sunrise, and a prishtodaya one loses them there; 2
of the corpus's 852 houses move. The rules were read with a declared
twilight of two ghatis because ch. 27 gives none; ch. 9 v. 14 of the same
text gives three (crux C75).

**The twilight births.** **Numbers:** two arishtas join the shipped set
(1529 rules); no other rule's answer moved. BPHS ch. 9 v. 13, a birth in
the twilight, in the Moon's hora and in a gandanta, and Brihat Jataka ch. 6
v. 1's first figure, the twilight and the lunar hora with a malefic in a
sign's last navamsa. A rule now reads the night as a limb: `at-limb-edge`
with `"limb": "night"` measures the ghatikas since sunset or until the next
sunrise, so v. 14's twilights, three ghatikas either side, need no new
condition. The arishtas carry ch. 92's gandantas written in, so asking for
the arishtas alone still works.

**Progressions read the progressed planets' contacts among themselves.**
**Numbers:** none moved; nothing is read unless asked. `mutual: true` in
a contact window asks for Leo's "P. to P." list (*The Progressed
Horoscope*, p. 41): every instant two of the window's planets stand at
one of its aspects to each other, with the instant of life it measures
to. His three dated lunar ones fall in his months: the Moon quincunx the
progressed Uranus in May 1907, Venus in July and Jupiter in November.
`progressed_mutual_contacts` carries them at the C boundary, and every
binding reads them.

**Progressions read the parallels of declination.** **Numbers:** none
moved; nothing is read unless asked. A contact window's `parallels`
(`{"orbDeg": 1}`, or `{}` for Leo's degree) asks for every stretch of
life a progressed planet stands within the orb of a radical point's
distance from the equator, on either side of it, with when it came
within the orb, when it left and the instant the two stood closest
(*The Progressed Horoscope*, pp. 33–34). Leo's map for 1907 reads as he
prints it: Jupiter and Mercury in force as his year opens, the Moon
coming to Uranus's parallel just after. `progressed_parallels` carries
them at the C boundary, and every binding reads them.

**The radical midheaven is a natal point.** **Numbers:** a request for
progressed contacts that names no points now also finds the contacts to
the lagna and the midheaven, so Leo's lunar year reads his trine to the
midheaven in September 1907 (*The Progressed Horoscope*, p. 41). A hit
request may name `"MIDHEAVEN"`, the hits and the progressed contacts
carry a `to_midheaven` column at the C boundary, and every binding reads
it as its own natal point. Synastry is unchanged.

**A prashna's rising varga can be read over the six vargas.**
**Numbers:** none moved; the default is unchanged. `rules.risingVarga:
SHADVARGA` reads *Shatpanchashika* I.4's "a benefic's varga" as the 1941
gloss's six (C336): the lords of the lagna's rasi, hora, drekkana,
navamsha, dvadashamsha and trimshamsha, a clause for when four or more
are benefics, against when four or more are malefics, and both ways
otherwise. The verdict names it `RISING_SHADVARGA`. Every binding takes
the knob. The prashna sky now carries the lagna's six varga signs in
place of its navamsha alone.

**The kernel crates' tests are held to their mutants.** **Numbers:**
none moved. A weekly workflow runs `cargo mutants` over the dashas, the
rules, the strengths and the vargas, and fails a crate whose tests catch
fewer of its mutants than its recorded floor, or any surviving mutant the
record does not name (`docs/05-testing/mutants-measured.md`). The first
runs found the strengths' Ashtakavarga pindas, Kedarnath Dutt's mean
elements, the Vimshopaka's compound friendships and the day's edges
computed but never checked; each now has a test. Rewrites that cannot
change an answer are listed with the reason in `.cargo/mutants.toml`.

**`teistro-intl` keeps a locale as it was written.** **Numbers:** none
moved. `import xliff` rewrote each entity's forms alphabetically, so
importing an unchanged locale rewrote every entity in it. It now keeps the
order every other writer uses. `derive --out` read the hand corrections
from the output directory and not the tree, which dropped all of them.

**A release keeps the API the last one shipped.** **Numbers:** none moved.
The release gate compares the C ABI's description with the last
release's, and fails a removal or a change a binding generated for the
old one would misread unless `TS_ABI_VERSION` rose; anything added
passes. It runs `cargo semver-checks` over the published crates against
the same release. With no release yet, both say there is nothing to keep.

**Every crate holds a coverage floor.** **Numbers:** none moved. Verify
measures each library crate's line coverage and fails one that falls
under the floor `docs/05-testing/coverage.json` keeps for it. Floors are
whole percents, rise when a run is recorded, and never fall; a crate's
generated tables are not counted. 36 of the 43 measured crates already
cover 90% of their lines; the page names the seven that do not.

**Every rule holds somewhere and fails somewhere, or says why not.**
**Numbers:** seven rules that could never hold now can, and six of them
hold on charts the sky computes. Five read "every malefic in the third,
sixth or eleventh" (BPHS ch. 39 v. 48 and ch. 43 vv. 56 and 65, and two of
Jataka Parijata's long lives) and counted the nodes among the malefics;
the nodes stand six houses apart and no two of those houses do, so they
are left out, as the rule of Scorpio rising already left them. Saravali
ch. 10 vv. 8 and 9 asked three benefics to aspect Venus, when only Jupiter
and the Moon ever can, and now asks those two. Parashara's Koorma asked
Mercury, Jupiter and Venus for the fifth to seventh while the Sun holds the
lagna, third or eleventh, which Mercury never allows, and now counts the
Moon among the benefics as BPHS does. `check-cofiring` now refuses a rule
written as conditions that holds on none of its 6 000 charts unless it is
listed with an instant and a place where it does, which the gate
evaluates (27 rules, found by searching every two hours from 1800 to
2400), or with why none can (11). It refuses a rule held on every chart
unless the rule names grahas rather than asking whether (one).

**The boundary is fuzzed.** **Numbers:** none moved. Three libFuzzer
targets drive the C ABI with a caller's JSON, a pack's bytes and a key
(`05-testing/03-fuzzing.md`): a minute each nightly, an hour each weekly,
from a committed corpus. Their first finding is fixed. A day outside a
calendar's range now gets `OUT_OF_RANGE` before it is converted, where a
progression asked at a Julian day of 1.24e30 used to overflow the
Gregorian year and answer `INTERNAL`. The context's `Limits` is gone.
Nothing read it, and the docs that said it capped iterations and the
memo were wrong: each solver caps itself, and the memo is
`provider.cache_cells`. A request's size is the host's to bound, which
the server does, and `teistro_mcp::Limits::check` is now public for a
host that serves the SDK another way.

**Saravali's readings of a graha under an aspect ship.** **Numbers:**
none moved; 432 readings are added. Chapters 22 to 29 read each graha in
a sign under each other graha's aspect, and `shipped::readings()` now
carries them, read in the 1907 Nirnaya Sagar print: a rule
`SARAVALI_{graha}_IN_{sign}_ASPECTED_BY_{graha}` in category
`graha-aspected-in-rasi` holds where the graha stands in the sign and
the other aspects it, and says what the verse says. The Sun, Mercury and
Venus never aspect one another, so the verses pairing them are not
rules. The readings are 1064 rules and the kernel ships 1527.

**A prashna can read the Bhuvanapradīpa's grades.** **Numbers:** none
moved; the reading is off by default. A prashna's rules gain `graded`
(`OFF`, `PARASHARI` or `TAJIKA`), and its answer `graded`: the lords'
three configurations, the benefics looking at the lagna and at its lord,
whether the Moon is free of a malefic's aspect, each grade whose clauses
hold (*paripūrṇa*, *pāda*, *ardha*, *pādona*, *tribhāga-ūna*, *pūrṇa*,
named and never ranked, since the passage's fractions are not an order)
and the grahas that give ill. Which aspect sees, and one word of the
quarter yoga, wait for the Bhuvanadīpaka's own print (C373). Every
binding reads it.

**A prashna says what its links mean, and grades a Kamboola.**
**Numbers:** none moved; a prashna answer gains `link` and `triKala`, its
rules `offices`, and its question `tense`. The link reads the pair's yogas
as the Prashna Tantra's final section does: promised directly, promised
through another, destroyed by Manau (the Samjna Tantra's v. 35 query,
passing as printed), or separated, which fails a matter to come and finds
one past (C370). A Kamboola carries each of the three grahas' offices
(`kamboola_grade`, every clause reported) and the gloss's cell; which
office counts was not stated, and the order the gloss's own examples
follow reproduces nine of twelve where "the highest" reproduces six
(C371, C372). `triKala` reads the lagnesha's yogas as past, present and
future (C375). Each of the seven carries the Samjna Tantra v. 72's
weaknesses (`weak`, the Sun's setting part read by navāṁśa sign, C377),
and the link v. 96's `moonless` (C376) and Samarasiṁha's conditions; his
clause on loss waits for a second print (C374). The empty road (vv.
55–56) now reads the same offices as Kamboola, so the two cannot
disagree. Every binding reads all of it.

**The Tajika Hudda is the Tajika Nilakanthi's.** **Numbers:** a Hudda
lord in Aquarius 0° to 13° moves: Mercury's to 7° and Venus's to 13°, as
the Egyptian terms have them, where Charak's textbook printed them the
other way round. So every Panchavargiya bala and every "own Hudda" clause
there moves, and with them about 0.1% of the Muntha page's readings
(Kuttha held in 957 judged matters, not 958). The Nilakanthi's own 1893
print gives the whole table and keeps Gemini's and Sagittarius's
transpositions, which one of its worked examples confirms, so those are
the tradition and Charak's Aquarius the slip (C109). `hudda_lord_in`
with `HuddaTable::Charak` still reads Charak's cells.

**A small study is walked whole, and its p-values are exact.**
**Numbers:** the default shuffle is now `research/shuffle/3`, so every
study's input hash moves. A study whose reference set holds no more
arrangements than the permutations asked (twelve charts and four cases
are 495 labellings; five subjects' events are 120 pairings) now reads each
arrangement once, and its p-values, corrections and resolution move to
the exact `b/N`. The answer says `enumerated`, and its `permutations` is
`N`. Every other study draws `/2`'s permutations, bit for bit. On the
measured page, 999 draws put a small study's p more than 0.01 from the
exact one on 318 of 1 600 rows, and the walk on none (C368). `/2` and `/1`
stay selectable through the test's `shuffle`.

**An event study can match each person to themselves.** **Numbers:**
none; a study that does not ask for it answers as before. A dasha is read
by age and a transit by the calendar, so shuffling events among people
breaks one or the other. The `SELF_MATCHED` shuffle is the
case-crossover design: each person is read at their event and at
`referents`, `{windowDays, stepDays}`, the instants every `stepDays` in
the event's window, with windows counted from birth. The null draws each
person's event among their own instants, so nothing fixed about the
person, the chart included, can look delivered. The rows rank by the
Cochran–Mantel–Haenszel statistic with every person a stratum; the exact
p is the Poisson-binomial, and the effect's `pooled` odds ratio is the
matched one, each held against statsmodels (C367). Strata and
`RESTRICT_PAIRINGS` are refused beside it. Node types it as a union that
needs the referents, Python and Dart take a `referents` argument, and
Java a `timed` that takes `ResearchReferents` in place of the shuffle.

**Every binding ships six worked examples** (`bindings/*/example/`), the
same six scenarios in JavaScript, Dart and Python, each a program
`cargo xtask check-{node,dart,python}` runs — every file in the
directory, so a scenario added is a scenario gated. They are the
quickstart, a Nepali birth record placed by sign, nakshatra and pada, the
five limbs of a panchanga, a Bikram Sambat year as a calendar page, a
year of the sky in one call, and an ephemeris of your own. Writing them
was a falsification pass over the three ergonomic layers and it found
nine gaps the parity gate could not: the parity gate compares values, and
these were shapes. Node had no examples at all, no `dispose`, no date or
zone constructors, no `jdCount`, and named the provider's coverage
differently from the other two — and the `dispose` it gained then
reported a call on a freed context as the boundary's bare `invalid
argument`, where Dart and Python both name the context; all three now
name it, and all three now gate it. `whenUnknown` promised in all three
that a resolution "reports rather than guesses" a missing time of day,
where in fact it **refuses** unless the profile sets
`time.unknown_time`; the three docs now say what happens, the birth
chart example shows all three policies, and Python's `context` takes a
`settings` mapping like the other two rather than only a JSON string a
caller had to serialise by hand. The Dart layer wrapped a provider's own
exception in the library's; the Python layer's weekday docstring named
the wrong day as one. Every enum in the TypeScript surface now carries
its id table, not just the two that appear in blob columns.

**A provider's refusal now reads the same in all three bindings.** The
port's `validate` moved to the SDK's side of the boundary
(`VtableProvider::positions`), which is where it had to be: only a code
crosses back, so a refusal raised out in the binding arrived as a number
and the sentence naming the body was lost, and each of the three
bindings had grown its own copy of the policy to get the words back.
Checked on this side, the words survive into every binding at once and
no binding keeps a copy — a body the provider never declared is now
`the provider does not support MARS; it answers SUN, MOON` in
JavaScript, Dart and Python alike, with the status `unsupported` to match
on. What a provider raises on its own side is now given back to its
caller as itself, in all three: the `StateError`, the `RangeError` or the
`FileNotFoundError` the provider wrote, with the library's own refusal
kept as its cause where the language has one, rather than a summary of
it. Coverage stays what the port always said it was — a per-cell
`CellStatus::OutOfRange`, not a reason to refuse a batch — so a year
whose last day runs past the ephemeris keeps the days it can compute; a
binding that would rather refuse early does it in its own adapter and
says so in its own language. Every column a provider supplies is now held
to the cell count, not only the three it must supply, because a speed
column of the wrong length silently padded with zeroes is a wrong answer.

**The mark crosses the boundary.** The panchanga blob's `days` section
gains a `month_kind` column, the three ergonomic layers expose it as
`month.kind` on a day, and `check-parity` compares it: **597** values
across three bindings where it compared 594.

`TsMonthKind` converts **exhaustively**, unlike the three settings knobs
this module also carries. A knob is `#[non_exhaustive]` on purpose, so a
match on one needs a wildcard and a member added later would cross as
whatever came first — which is why `TsSunrise` and its kin convert
fallibly and are guarded by a test over the knob's own `ALL`. `MonthKind`
is the calendar's own and closed, so a kind added there stops this crate
compiling instead. The stronger guard where it is available.

**A lunar month now carries its mark.** `crates/calendar` gains a
`lunisolar` module — a `LunarModel` trait beside `SolarModel`, a
three-way `MonthKind`, `kind_of` for a span whose bounds a caller already
knows, and `month_at` for one that does not — and `panchanga`'s
`LunarMonth` carries the kind beside the name. The rule is the one
`03-design/calendar-indian-lunisolar.md` designs and the measurement
holds: none, one or two sankrantis in the month.

A `LunarModel` of its own rather than a method on `SolarModel`, because a
solar calendar needs no Moon and five implementations of that trait —
three of them test doubles — would have to grow one for nothing. The two
must answer in the same sky, which no type can enforce, so the functions
take them together and say so.

**`panchanga` finds the month's bounds once** where it used to find its
opening new moon and throw the search away. `limb::lunar_month_span`
returns both new moons, `limb::masa_at` names the month from the Sun at
the first, and the kind comes from the sankrantis between them — one
crossing search serving the name and the mark instead of two serving one
each. It applies the rule over **its own** sky rather than the text's,
because the month it marks is the one it named.

**The rule that decides adhika and kshaya is measured** (`cargo xtask
lunisolar` → `03-design/calendar-indian-lunisolar-measured.md`, gated by
`check-lunisolar`). `panchanga` names the lunar month and cannot mark it,
and no other module could either; this is the falsification pass the
calendar that will mark it is designed from.

**The corpus cannot settle it alone**, which is the first thing the pass
had to establish. It records `is_adhika` on every day — the *answer* —
and none of the inputs: not the new moon that opened the month, nor the
sankranti that named it. So unlike the panchanga's conventions, which are
arithmetic over recorded numbers, this has to compute the sky. It
computes it from the **Surya Siddhanta**, as the Bikram Sambat engine
does, so the calendar needs no ephemeris — which is also what the
tradition itself did.

Over **12 368 lunar months of a millennium**: 388 hold no sankranti
(adhika, one every 2.58 years against the classical seven in nineteen),
11 961 hold one, and 19 hold two (kshaya, one in some fifty years). The
rule is that count, and it reproduces the corpus's marking on **all
fifty-five** recorded days, including the two marked adhika — Delhi in
August 1947 and Fairbanks in June 2015.

Two things the measurement settled that reasoning had got wrong.
**An adhika month needs no naming rule of its own.** The usual
formulation is that it takes the following month's name, because it has
no sankranti to be named by; in fact the Sun stands in the same sign at
its new moon as at the following nija month's, so the existing rule gives
both the same name unaided — August 1947 is Shravana twice over. And
**the classification is robust where the month of an instant is not**:
whether a sankranti falls inside a 29.5-day window barely moves when a
boundary shifts by half an hour, but which month a moment belongs to
does. The one recorded day where the text and the recording disagree is
nineteen minutes from a new moon — the eclipse conjunction of 8 April
2024, with the text's instant and the recording's on either side of it.

**And the pass answers the design's central question before the design
asks it.** A lunisolar date's *day* is the tithi running at sunrise, and
a tithi runs twenty-three to twenty-six hours — so it can catch two
sunrises or none. Over 365 234 sunrises at Ujjain the day repeats **one
day in forty-four** and is skipped **one in twenty-six**, so
`(year, month, day)` is not a key: it names two days sometimes and none
at others. A Hindu lunisolar date needs **two** flags — which of a
repeated pair a day is, and whether its month is the adhika one — and
`CalendarDate` carries neither. The calendar therefore cannot be another
`CalendarSystem` without either extending a value that crosses the
boundary and reaches three bindings, or giving `day` a different meaning
and saying plainly that the result is not the date a panchangam prints.
The measurement does not decide which; it establishes that the question
cannot be dodged.

**Kshaya is measured and not tested**, and the page says so rather than
implying otherwise: the corpus records none, so nothing holds the rule to
an authority. What can be said is that its frequency is what the
astronomy predicts and that every one of the nineteen falls between
Vrishchika and Kumbha — the perihelion window where the Sun moves fast
enough to cross two sign boundaries inside one lunar month. Nothing in
the pass looks for that; it falls out of the counts, and a rule producing
a kshaya month in Karka would fail it.

**The parity gate now compares 594 values across the three bindings,
where it compared 103.** All 103 came from `positions`; the chart and the
almanac add 491, and until they did, "the bindings agree" meant something
for one entry point and the chart and almanac examples agreed only
because a person had compared their output by eye.

The scenario needed a second context to say it. The gate runs under
`nepali-default`, whose frame is **topocentric**, and a chart cannot be
founded under it at all — the completion's centre step is Phase 3's. That
refusal is now a compared value in its own right (`chart-under-topocentric`),
so the three bindings must fail the same way and not merely succeed the
same way; everything after it runs on a second context under the SDK's
own geocentric default.

Two instants and three days, deliberately. A per-chart section laid out
charts-outermost the wrong way round shows up as the second chart's
values in the first's place rather than as nothing at all, and a day's
lists are ragged — two consecutive days with the same counts would not
exercise the offsets at all.

**The gate found a gap on its first run.** When `part` and `elapsed` moved
out of the shared day section into the chart's `cast` — they belong to an
instant, not to a day — the columns were added and **no layer surfaced
them**. Node had nothing at all; Dart and Python could only reach them by
indexing the raw column. All three now expose `dayPart` and `dayElapsed`
on a chart, which is where they belong, and the runners read the accessor
rather than the column.

**A daily panchanga crosses the boundary, as a batch of days.**
`ts_panchanga_days` takes a **range** — not a list of dates, because
consecutive days share a boundary, so day *n*'s next sunrise is day
*n+1*'s sunrise and a month costs much less than thirty days computed
separately — and answers with one blob holding the four moving limbs, the
periods, the lunar month under both conventions, what the Moon and the
Sun did, and what each day is said to be. Every per-day list is
concatenated across the batch with a `counts` section saying how many
rows are each day's, which is the layout the measurement settled: one
rule for all thirteen, including the five whose length never moved.

Three things it decides that a chart blob never had to. **A value a day
may not have crosses as a presence flag beside it** — an absent Abhijit
and an Abhijit at Julian day zero are both nought, so no sentinel can
serve. **Two lists answering one question in two halves become one
section with a discriminant**: the muhurtas of the daylight and of the
night, the moonrises and the moonsets. And **the seven span lists do not
share a shape**, which is the first place that rule needed a boundary: a
shape makes two sections decode to one type, which is right for the same
section in two blobs and wrong for a span of tithis and a span of
nakshatras — same structure, different meanings, and one type for both
would let a caller pass either where the other is wanted. A shape is for
sameness of meaning, not similarity of structure.

**The shared day section carried two fields that were never a day's.**
`day_section` held `part` — which arc of the day an instant falls in —
and `elapsed` — how far through that arc it is. Both belong to an
**instant**: a chart has one and a panchanga day has none, so the
panchanga could only have filled them with a lie. The design page had
said all along that a chart's day and a panchanga's are the same
*eighteen* fields while the section held twenty, and nothing noticed
because a chart was the only blob carrying a day — a field that is wrong
for a reader who does not exist reads as right. They now sit in the
chart's `cast` section with the other things an instant decides.

All three bindings gained `almanac(range)` and `almanacDay(one)` over the
one crossing, with each day a view over its batch and its ragged lists
resolved by a prefix sum done **once** when the batch is decoded, rather
than per access — the alternative is quadratic over the year of days an
almanac is actually asked for. Each ships a week's panchangam as a worked
example, and the three print byte-identical pages.

Two gaps the examples found and the SDK now records rather than papers
over: a binding's `has(key)` answers for a *message* and there is no
non-throwing way to ask the same of an **entity**, so all three examples
catch a refusal to do it; and **`masa` and `direction` have no name in
any of the five entity packs**, so an almanac cannot print the lunar
month or the disha shool in the reader's language — the two things a
panchanga page leads with.

**The shape of a batch of almanacs is measured** (`cargo xtask almanac`
→ `03-design/panchanga-at-the-boundary-measured.md`, gated by
`check-almanac`), which is the falsification pass the panchanga blob's
layout is designed from. A chart needed no such pass: its per-chart
sections have a stride the blob states once. A day's do not, and the 450
days the pass founds at three latitudes split its fifteen lists cleanly
in two — a split the names do not suggest. **Every fixed list is a
division of an arc** (twenty-four horas, fifteen muhurtas of the daylight
and fifteen of the night, sixteen choghadiya, three kaalas) and **every
ragged one a crossing inside the window** (a tithi boundary, a moonrise,
the Moon entering a sign). A division's count is a convention, so a polar
day whose synthesised arc runs for a fortnight still has twenty-four
horas — each of them fourteen hours long — while its crossings multiply
to sixty-two tithis and a hundred and twenty-two karanas. That decides
the layout: a rectangular one wastes 10.4% of its rows over ordinary days
and **78.1%** once a single polar day joins the batch, because one such
day sets the stride for every other.

**A Moon that does not rise is an answer; a step budget is not.** The
horizon scan's bracket cap was a constant four hundred, described in its
own comment as "a day of ten-minute steps" though four hundred of them is
two and three-quarter days. A polar day's synthesised arc is longer, so
the panchanga's moonrise search over one met the constant rather than the
horizon and refused with `NOT_CONVERGED` — at both solstices at 69.65°N,
which is every polar range the pass asks for. The cap is now sized from
the span the scan is asked to search, with four hundred as a floor. It
changes only calls that previously failed, so no number moved; until it
was fixed the SDK could not produce a polar day at that latitude at all,
and the five fixed lists looked fixed because nothing had asked them a
hard question.

**A founded chart crosses the boundary, and it crosses as a batch.**
`ts_chart_found` takes a grid of instants and answers with one blob of
charts founded at one place — the grahas placed under both readings, the
twelve bhavas and the chart's chalit, the zodiac, the day and the birth
timing. Every per-chart section runs **charts outermost**, as the
positions blob puts instants outermost, and a batch of one is the
ordinary case. The founder already had the batch form and it was sitting
unused behind a single-instant entry point: the settings resolve once,
the solar model is built once, and the day each instant belongs to is
reckoned against the same sunrise, so a hundred candidate birth times
cost one setup rather than a hundred. A rectification pass is what that
is for, and each binding now ships one as a worked example — the same
program in Node, Dart and Python, printing the same eighteen lagnas.

Each binding's layer offers both shapes over the one crossing:
`found(one)` answers a chart and `foundMany(list)` a batch, with the
charts in it views over the blob's bytes rather than copies. A batch of
none is an empty result rather than a refusal, so a caller who filtered a
list to nothing does not special-case it. The Node binding's TypeScript
surface had **no chart in it at all** — neither `found` nor the class it
returned was declared, so the ergonomic layer's chart path was invisible
to a type checker and its two byte-section accessors had never run; both
double-decoded text the decoder had already decoded.

**A section can name its shape when it is a column section, not only a
fixed one**, which is what a chart's day becoming one row per chart
required: the day a chart carries and the day a panchanga will carry stay
**one** decoded type in each binding rather than two identical ones.
`check_shapes` now refuses two sections that name one shape and disagree
about its kind, its fields or their scalars, because the emitters render
a shape once and would otherwise decode the second through the first
one's type — silently, since both are valid blobs. `Writer::rows` writes
a column section from rows of values, the shape a fixed section takes
repeated, so a per-chart section reuses the one function that knows the
field order; it narrows each value to the scalar the schema declares and
**refuses** one too wide for its column rather than truncating it, which a
fixed section's eight-byte slots cannot catch.

**The chart document's shape is measured** (`cargo xtask schema` →
`03-design/schema-measured.md`, gated by `check-schema`), which is the
falsification pass a JSON Schema for it is designed from. The sample is
built rather than recorded — three document shapes founded over the
analytic provider — because a recorded one goes stale the first time a
section gains a field. All five proposed rules were falsified, and three
of them matter beyond the schema.

**A stored chart reads back.** 60 of the chart layer's 65 types now
derive `Deserialize`, and the five that do not are the five that cannot:
a value whose identity is a shipped constant, holding a `&'static` no
document can produce — a divisional scheme's group table, its listed
signs, an aspect angle's key, the drishti table a chart was read under.
Each has a reader written by hand that reads the value back **by its
identity**, looking the constant up in this build's own table and
checking what the document says about that table against it. A document
that names D9 and describes something else is refused by name, which is
stricter than a derive would have been and is what a stored chart wants.
`canonical::from_hash_form` reads one and `canonical::reads_back` asks
whether a value survives the trip; every sample document now validates
and reads back equal, in bytes, in value and in hash.

**The generated catalogue readers had never worked, and nothing had
tried them.** All sixty used `<&str>::deserialize`, which needs a string
borrowed from the input buffer, so a catalogue enum could be read from
text and never through a `serde_json::Value`. They take a `Cow` now and
are `DeserializeOwned`.

**Numbers: none moved, and three comparisons got sharper.**
`teistro-core` now asks for `serde_json`'s `float_roundtrip` feature.
The default float parser is a fast path that is not correctly rounded —
it read 84 of a chart document's 1518 numbers a unit in the last place
low — and a reader on it cannot reproduce the hash it exists to check.
Because the conformance corpus is JSON too, it had been read the same
way, and several comparisons against it were measuring the parser rather
than the SDK. Nothing the SDK computes changed; what moved is how
closely it is now seen to agree:

| claim | before | now |
|---|---|---|
| the choghadiya are eight equal parts of the daylight and eight of the night | worst 0.040 ms | **0 s, exactly** |
| the horas are twelve over the daylight and twelve over the night | worst 0.040 ms | **0 s, exactly** |
| Brahma muhurta is sized from the night after the day | worst 0.040 ms | **0 s, exactly** |
| rahu kaal, yamaghanda and gulika are each one eighth of the daylight | worst 6.66e-9 | 4.55e-9 |
| the three clock-driven lagnas against the recorded ishtakaal | 25 of 71 disagree | 24 of 71 |

Three claims that had held to within a twenty-fifth of a millisecond
hold **exactly**. The SDK's arithmetic was right all along and the
fixture it was compared against had been read a unit in the last place
low.

`arbitrary_precision` fixes the same numbers and is the wrong tool.
Serde buffers an internally tagged enum before writing it, and that
buffer writes a number as `{"$serde_json::private::Number": …}`, which
breaks `DeltaTModel`, `CalendarResolution`, `Outcome` and every other
`#[serde(tag = …)]` the SDK has; it also leaves `from_str` wrong, so a
reader would have had to go through a `Value` to be correct.
`float_roundtrip` has neither cost. The feature is global to a build, as
`preserve_order` already is, so the defence is a test rather than a
declaration: one that fails if it is ever off.

**Numbers: every content hash moves. No computed value does.** The
canonical form now writes each number as the **shortest** decimal that
reads back as the same double, where it wrote a fixed twelve decimals
before. Nothing the SDK computes has changed — the same longitudes, the
same instants, to the last bit — but the bytes they are written as have,
and `content_hash` is taken over those bytes. A hash recorded from an
earlier build will not match one taken now. **The settings hash does not
move**: no setting holds a number that twelve decimals could not write.

The old form was not a fixed point, which is the one property a content
hash rests on. Twelve decimals was chosen on the stated grounds that
"the SDK's own quantities are degrees, days and scores whose magnitudes
are under 10⁶", and that premise is false: a Julian day is 2.46 × 10⁶,
and a chart document carries the instant it was cast for. At that
magnitude one unit in an `f64`'s last place is about 5 × 10⁻¹⁰, so three
of the twelve digits were the decimal expansion of a binary value rather
than information, and a parse did not return them —
`2460483.108666389249` was written, read, and written again as
`2460483.108666389715`. A consumer that stored a document and hashed it
did not get the producer's hash.

The measurement was already there and had not been read: the canonical
form's own pass had recorded "every number of the corpus round-trips
through the form" as **falsified**, at 22 188 of 193 366, and the module
shipped. It now holds at 0 of 193 366. What made it impossible to leave
was the consequence rather than the count — the schema pass asked what a
consumer would validate and found the bytes were not stable.

The form is exact rather than lossy now. Two doubles that differ at all
are written differently, where the old form rounded them together below
its resolution. That lossiness was deliberate, and is not missed:
rounding never delivered it reliably (two values one unit apart straddle
a rounding boundary some of the time), and "would these compute the
same" is the **settings** hash's question. The content hash asks whether
the bytes are the same bytes.

**A Rust consumer must not read a document through `serde_json`'s
default number path.** It is not correctly rounded — it reads
`218.91170673806658` as the double one unit in the last place below, and
does that to about one number in fifteen — so a reader built on it
cannot reproduce the hash it is meant to check, however correct the
grammar is. `str::parse` is correct, as are JavaScript's `JSON.parse`
and Python's `json`.

**Numbers:** reading a Bikram Sambat date no longer allocates. The date
itself is unchanged; what moved is that `CalendarResolution` borrows the
authority and the edition of the table it came from rather than copying
them, so the path every chart takes for every date it shows allocates
nothing. A counting allocator now holds that and the other hot paths to
their measured budgets.

Four determinism rules no compiler checks are now a gate on every push
(`cargo xtask check-lints`): no unordered iteration in a computation
crate unless the file says why, no reads of the clock or the environment
in one, only the port and the boundary may hold unsafe code, and the
classification functions stay integer arithmetic. Whether the same source
computes the same numbers on another machine is now measured rather than
assumed: `cargo xtask hashes` hashes
a hundred thousand computed values per build, and the nightly matrix
compares Linux x86-64, Linux aarch64 and macOS aarch64. The first run
says the two architectures agree bit for bit, and that macOS differs in
the astronomy and the house systems because its maths library rounds
differently in the last place; the calendars and the classical model
agree everywhere. The API description (`idl/api.json`, `teistro-idl`) is extracted
from the boundary crates' source and gated. **The settings hash moved
for any build that enabled the JSON layer's `preserve_order` feature**:
the canonical document's keys are now sorted by the SDK itself, so the
hash of a settings document is the same in every build (a crate compiled
alone and the workspace hashed the same settings differently before);
the astronomical numbers do not move. Nothing else computes yet.

- Project founded: research, architecture, decisions, roadmap and the
  open-source scaffolding. See `docs/STATUS.md`.
- `knob-has-a-reader`, the fifth determinism lint, and the one settings
  knob it found that was really unread.

  **Numbers:** none moved. `Scheme::cyclic` behaves exactly as it did;
  what changed is that the convention is now asked for rather than
  assumed.

  A settings knob that ships, resolves and is read by nobody is a bug
  whether or not anything crashes, and three had been found by hand in
  as many modules: `state.combustion_orbs`, which made a chart founded
  on the SDK's own default profile fail (registry entry 23);
  `houses.module_overrides`, which quietly gave a KP reading whole-sign
  houses where every shipped profile says Placidus; and
  `output.precision`, which did nothing at all. Three in three is a
  pattern rather than an accident, so `cargo xtask check-lints` now
  finds them by machine.

  The rule enumerates the knobs from `core` itself —
  `Settings::knob_paths`, a new list held to the settings document by
  its own test, so a group added to the document is watched without a
  second list to remember — and counts readers outside the settings
  layer over the source with its whitespace collapsed, because a chain
  the formatter breaks across lines is still one access. It found
  fourteen.

  **One was real.** `crates/vargas`'s `Scheme::cyclic` named a
  convention it never asked for, and the crate's own design page claimed
  `vargas.unattested_dn` chose it. `Scheme::unattested(divisions,
  convention)` now takes the reading and refuses one it has not been
  taught by name, and `Scheme::for_settings` reads the knob — so a
  convention added to the catalogue forces a decision rather than being
  silently read as the cyclic one.

  The other thirteen are **deferred with a reason** written at the
  knob's own declaration and printed on every run: `dasha`, `jaimini`
  and `strength`'s belong to Phase 5 modules, `provider.tier` to Phase
  3's built-in ephemeris, `frame.siddhanta` and `frame.nakshatra_scheme`
  to work each names, and `calendars.civil_calendar` and `.eras` gain a
  reader when something builds a chart from a settings document alone.
  **An allowance that is no longer needed is itself a failure**, so the
  inventory cannot rot.

  All three failure modes were proven red before the rule was trusted,
  as the other four lints were: a knob with no reader and no marker, a
  stale allowance on a knob that is read, and — through the core test —
  a group renamed out of the list.

- `crates/serial`, one JSON document for a chart and one way of writing
  it, and the measurement that decided it first. 22 tests.

  **Numbers:** the canonical form's **bytes moved**, so a stored content
  hash from an earlier build will not match. The form now writes every
  number as a plain decimal to twelve places with trailing zeros
  trimmed, where before it wrote whatever Rust's JSON layer produced —
  `1e-6` where JavaScript's layer writes `0.000001`. The values are
  unchanged; only the way they are written is. Two doubles differing
  below the grammar's resolution now hash alike, deliberately: that is
  what a caller asking "is this the same answer" means.

  This was the first falsification pass to read the **source** rather
  than the corpus, because nothing recorded can say whether the SDK
  fills the fields it documents. Three things were wrong.

  **The content hash was the hash of nothing.** `Provenance` carries
  every field ADR-0020 asks for, and the one the envelope exists for is
  set to `Hash::of(&[])` by `Provenance::new` as a placeholder and was
  replaced by exactly one producer of three. A founded chart and a daily
  panchanga both went out claiming a hash of the empty string. That is a
  shape problem rather than a bug in a producer — the one field that
  cannot be filled until the value exists is the one everybody forgets —
  so `Sealed::new` is the only constructor and it computes the hash. A
  stale one is not representable.

  **The chart layer could not be serialised.** `ChartFoundation`, which
  every other Phase 4 value is computed from, along with `Bhavas`,
  `ChartDay`, `ChartZodiac`, `GrahaPosition`, `Placement`, `Chalit`,
  `Reading`, `DayPart` and `BirthTiming`, derived no `Serialize` at all.
  The SDK could not publish a chart. They do now.

  **Two bindings would have disagreed about a number**, which is the
  reason for the grammar above. A binding implementing it needs no float
  printer of its own.

  `output.precision` gets a reader — the third shipped, populated and
  unread knob found in as many modules, after `state.combustion_orbs`
  (registry entry 23) and `houses.module_overrides`. It governs the
  **rendering** and not the hash: a hash that moved with a display
  setting would be a worse cache key, and the settings hash already
  tells two precisions apart.

  The canonical grammar lives in `core` beside `content_hash`, because
  there is one canonical form in the SDK and not two;
  `core::envelope::canonical_json_at` is what a rendering uses.
  `Document` holds every section the chart layer produces — foundation,
  panchanga, vargas, state, aspects, points, houses — with everything
  but the foundation optional, and the whole sealed once.

- `crates/houses`, which house under which reading, and the measurement
  that decided it first. 26 tests.

  **Numbers:** nothing moved. The geometry was already there — `astro`
  computes twenty-two systems and `chart` makes bhavas of their cusps —
  and this is the service over them, not a second copy.

  The pass had to find its own subject. Most of the corpus's `houses`
  section already had a reader, so it measured the parts that did not,
  and those turned out to be the ones a service depends on.

  **A boolean cannot say what happened.** The engine records
  `is_degenerate` — one bit for "the chosen system had no solution
  here" — and the SDK's `astro::houses` returns an outcome with three
  cases. Nothing had ever compared them, and **they disagree in both
  directions**: the engine flags two charts under Placidus at 64.15° and
  64.84°, *below* the polar circle of 66.56° where the SDK computes
  Placidus without trouble, and leaves one clear at 69.65°, *above* it,
  where the SDK cannot compute the system at all. They are not the same
  quantity read to different precision — they disagree about which
  charts are the difficult ones. Registry entry 26, and the reason
  `Houses` reports an outcome and a policy rather than a flag, and why a
  degenerate chart is reported rather than refused.

  **The shift, counted the other way.** The engine lists the bodies the
  chalit moves out of their whole-sign house; `chart`'s test checks
  every body it lists, and nothing checked that the SDK lists no
  *others*. A rule that shifted one body too many would have passed.
  Both directions now hold on the same 135 bodies over 75 fixtures.

  **A knob worse than unread.** `houses.module_overrides` says which
  system a named module uses, and the root *populates* it — all five
  shipped profiles carry `kp → PLACIDUS` and nothing had ever asked.
  Under the default profile the rest of a chart is whole-sign, so a KP
  reading was quietly the wrong chart rather than an error: registry
  entry 23's failure in a softer form. `system_for` is now the one place
  that question is answered.

  Two fields simply hold: `cusp_sign_index` is the sign each cusp's own
  longitude falls in, exactly, on all 852, and the recorded midheaven is
  the SDK's within 0.0022°.

  The crate also ships the classifications `strength` and `rules` will
  both want — kendra, panapara and apoklima **partitioning** the twelve,
  with trikona, dusthana and upachaya cutting across them — and a
  house's lord taken from the sign its **middle** falls in, because
  under an unequal division a house can begin in one sign and be centred
  in another.

- `crates/strength`, the strength measures, beginning with the Ashtakavarga:
  each graha's bindus, the sarvashtakavarga, and their reductions and pindas
  under BPHS's reading (the default) or the conformance corpus's engine's
  (`strength.shodhana`, `strength.ekadhipatya`).

  **Numbers:** new. Every settings hash moved with the new knob and the
  reshaped `strength.ekadhipatya`, which nothing read before; no number the
  SDK computed before changes.

  The Vimshopaka followed: each graha's strength out of 20 across the
  sixteen vargas under the shadvarga, saptavarga, dashavarga and
  shodashavarga, with BPHS ch. 7's weights, scored by the text's points
  (the default) or the corpus's engine's Saptavargaja virupas
  (`strength.vimshopaka`, crux C63), through `ChartRequest::with_vimshopaka`,
  the document's `vimshopaka` section, the boundary's section 28 and
  `chart.vimshopaka` in every binding.

  **Numbers:** new. Every settings hash moved with `strength.vimshopaka`,
  and `conformance-baseline` is version 5; no number the SDK computed
  before changes.

  The Shadbala followed: each graha's six strengths in virupas, the Sthana
  and Kaala by component, their sum in rupas and whether it reaches the
  requirement, under BPHS ch. 27's reading (the default) or the corpus's
  engine's at eleven forks, each a setting (`strength.saptavargaja`,
  `nathonnatha`, `pre_dawn_night`, `sun_ayana`, `moon_cheshta`, `kranti`,
  `kaala_lords`, `dig`, `drik`, `naisargika`, `required_rupas`; cruxes
  C64–C71), through `ChartRequest::with_shadbala`, the document's `shadbala`
  section, the boundary's section 29 and `chart.shadbala` in every binding.
  `strength.bala_scheme` is now read, and `PARASHARA_EXTENDED` is refused as
  unsupported. `Founder::angles_at` gives a chart's ascendant, midheaven and
  true obliquity at an instant, and the façade re-exports the strength crate
  as `teistro::strength`.

  **Numbers:** new. Every settings hash moved with the eleven knobs, and
  `conformance-baseline` is version 6; no number the SDK computed before
  changes.

  Then Sripati's reading, from B.V. Raman's worked Standard Horoscope:
  `teistro_aspect::sphuta`, the sphuta drishti with the special aspects;
  `ShadbalaRules::SRIPATI`, which reproduces Raman's worked Shadbala; four
  more settings (`strength.drekkana`, `benefics`, `cheshta`, `yuddha`) and
  new values for `kranti` (`HINDU_TABLE`), `drik` (`QUARTER`, the old
  `QUARTER` now `QUARTER_WITH_JUPITER_MERCURY`) and `luminary_cheshta` (which
  replaces `moon_cheshta`; `sun_ayana`'s `CHESHTA_ONLY` is `NOT_IN_KAALA`,
  `required_rupas`'s `RECORDING_ENGINE` is `SRIPATI`); a Yuddha component in
  `KaalaBala` and the boundary's `shadbala` section; and the ahargana's lords
  divided on the count including the day of birth.

  **Numbers:** the default Shadbala moves: the Drik reads the sphuta
  drishti, the benefics are conditional, the Cheshta reads Kedarnath Dutt's
  elements, grahas at war exchange a Yuddha bala, and the Saptavargaja gives
  the moolatrikona's 45 in the rasi alone. `conformance-baseline` is version 7
  and reproduces the corpus exactly as before.

  The Bhava bala followed: each bhava's lord's Shadbala, Dig, drishti and
  special rules under BPHS ch. 27's reading (the default), Sripati's or the
  corpus's engine's (`strength.bhava_dig`, `bhava_drishti`,
  `bhava_special_rules`; cruxes C73–C75), through
  `ChartRequest::with_bhava_bala`, the document's `bhava_bala` section, the
  boundary's section 30 and `chart.bhavaBala` in every binding.

  **Numbers:** new. Every settings hash moved with the three knobs, and
  `conformance-baseline` is version 8.

  The Ishta and Kashta phalas followed, on each graha of the Shadbala reading
  and its boundary section: BPHS ch. 28's rays (the default), Sripati's
  square roots, or the engine's roots of its own Cheshta
  (`strength.ishta_kashta`, crux C76).

  **Numbers:** new; `conformance-baseline` is version 9.

  The Vaiseshikamsa followed: each graha's count of good vargas and the name
  it earns in the shadvarga, saptavarga, dashavarga and shodashavarga, from
  BPHS ch. 6 vv. 42 to 53 (crux C77), through `ChartRequest::with_vaiseshikamsa`,
  the document's `vaiseshikamsa` section, the boundary's section 31 and
  `chart.vaiseshikamsa` in every binding; the thirty names are a new
  catalogue kind, `vaiseshikamsa`.

  **Numbers:** new. No settings hash moved.

  The Sayanadi avasthas followed, from BPHS ch. 45 vv. 30 to 37: every
  graha's state carries `sayanadi`, one of the twelve states and its
  sub-state under each of the five ankas a name's first syllable can have
  (`Sayanadi::cheshta(Anka)`), through the boundary's `states` section and
  every binding. The sub-states are a new catalogue kind, `avastha_cheshta`.
  Two knobs, `state.sayanadi_ghatis` and `state.sayanadi_nodes`, carry
  what the verses leave open (crux C78). A graha in Shayana is now also
  impaired in the Vaiseshikamsa (crux C77).

  **Numbers:** new, and the Vaiseshikamsa's `impaired` moves for a graha in
  Shayana. Every settings hash moved: the `state` group gained two knobs.

  The dasha phala followed, from BPHS ch. 28 vv. 5 and 7 to 10 and ch. 47
  vv. 3 to 6: the Shadbala carries each graha's Subha and Ashubha rays, and
  `ChartRequest::with_dasha_phala` reads each of the nine grahas' Subhankas
  in the seven vargas and their totals, its rasi place's nature, where in
  its dasha its effects come (`DashaPhase`), and whether its placement makes
  the dasha favourable or unfavourable, under a new knob,
  `dasha.shanta_sign` (crux C79). It crosses as the document's
  `dasha_phala` section, boundary section 32 and `chart.dashaPhala` in
  every binding. `teistro_state::dignity::varga_dignity` reads a divisional
  sign's dignity, and the Saptavargaja now shares its temporary friendship.

  **Numbers:** new. Every settings hash moved: the `dasha` group gained a
  knob.

  Jaimini's significators followed, read from BPHS ch. 33 and ch. 46 vv.
  158 to 174 in the Sanskrit beside the translation. `sdk.chart().jaimini`
  and `ChartRequest::with_jaimini` give the karakamsha, the Atmakaraka's
  navamsha sign with every graha's house from it in the rasi chart and the
  navamsha (C130), and the Brahma graha under a new knob, `jaimini.brahma`:
  `VERSES` by default, which finds none on about 45% of charts and says why
  (`NoBrahma`, C128), or `TRANSLATORS_NOTE`. They cross as the document's
  `jaimini` section, boundary sections 51 and 52 (`TS_CHART_JAIMINI`, bit
  2048) and `chart.jaimini` in every binding. The Sthira dasa starts from
  the Brahma graha's sign, forward with its antardashas (C129), and a chart
  with no Brahma refuses it by name; the Yogardha dasa runs half the Chara
  and Sthira years from the stronger of the lagna and the 7th (C131). Both
  are new sign-based rows, and `RashiRow::years` answers `f64` for the
  Yogardha's half-years. `ChartRequest::with_everything` asks for the
  systems every chart gives (`dasha::systems_every_chart_gives`), so a
  request for everything does not refuse a chart with no Brahma.

  **Numbers:** new. Every settings hash moved: the `jaimini` group gained a
  knob. A document read `with_everything` gains the `jaimini` section and
  the Yogardha dasa, so its content hash moves; no value it already carried
  moved. The coverage page's guessed Sthira row (from the lagna,
  consecutive) is gone rather than corrected, because it was never computed.

  The grahas' arudhas followed, from BPHS ch. 29 vv. 6 and 7 read on the
  printed page: `teistro_dasha::jaimini::graha_arudha` counts as many signs
  on from a graha's own sign as that sign stands from the graha, the
  stronger of two own signs by ch. 46's ladder and then the greater count
  (C134). The nodes have arudhas only as co-lords under
  `jaimini.node_co_lordship` (C133), and a new knob,
  `jaimini.graha_arudha_exception`, carries the bhava arudhas' move the
  verses do not state (C132). The Jaimini reading gains `graha_arudhas`,
  and the boundary's per-graha section, renamed `jaimini_grahas` before any
  release carried `jaimini_houses`, gains `arudha` and `arudha_present`.

  **Numbers:** new. Every settings hash moved: the `jaimini` group gained a
  knob.

  The arudha padas now follow `jaimini.node_co_lordship` (BPHS ch. 29 v. 7,
  crux C135): with the nodes as co-lords, a Scorpio or Aquarius house counts
  to the stronger of its two lords by ch. 46's ladder, for the arudha lagna
  the sign dashas start from, the Vaiseshikamsa's and the rules' padas
  alike. `points::arudha` gains `arudha_by`, `pada_by` and
  `arudha_padas_by`, `dasha::jaimini` gains `pada_lord` and `pada_lords`,
  the rules gain `Evaluator::with_pada_lords`, and the façade now re-exports
  `teistro::points`.

  **Numbers:** none under the default: `NONE` gives every sign one lord, the
  catalogue's. Under `STRONGER_LORD` or `BOTH`, 46 of 852 recorded padas
  move, and with them any arudha lagna, Padanadhamsa start or pada-reading
  rule that read one.

  A consumer's own nakshatra-seeded dasha system now registers, the Phase 5
  exit's consumer-row clause. A `UduDefinition` goes on
  `ContextBuilder::dasha_system` or `TsContextOptions.dashas_json`, and
  every binding's context option takes one. Each is checked by the rules a
  shipped row passes and refused by its place and field. A request asks for
  it by key (`dasha_system.ACME_SAPTAKA`, an id from `0x8000`), and the
  answer names it so. The reading carries its `definition`, so a stored
  document rebuilds the cursor in a context that never registered it.
  `DashaReading.system` is now a `DashaName`, a catalogued member or a
  registered key, serialised as the bare key as before.
  `ChartRequest::with_dashas` takes ids, and the boundary request's
  `dashas` array is plain ids rather than an enum.

  **Numbers:** unchanged for every catalogued system; a registered twin of
  Vimshottari reproduces it to the bit.

- Phase 6 begins with the measurement: the corpus moves to 0.10.0, which
  records the recording engine's 605 yoga rules in its condition language
  and their presences on 93 charts. `cargo xtask yogas` (held by
  `check-yogas`) evaluates every rule under each reading of that language.
  The engine's reading reproduces all 55 521 decisions, 5350 presences'
  planets and every cancellation. The Moon's and Mercury's natures and
  sign-against-orb conjunction are decided; five forks the corpus cannot
  see are named; 116 rules with no positive case are listed. The page is
  what the `rules` kernel will be built from.

- `crates/rules`, the rules kernel's first slice: the recording engine's
  condition language typed (three combinators and 22 predicates over the
  grahas and the lagna) and read strictly, so an unknown field, predicate,
  house or body is refused with its path; a `RuleChart`; the seven places
  the language leaves open as `Readings`, the engine's choices the default;
  and an `Evaluator` returning each rule's presence, participants, houses
  and held cancellations. It reproduces every recorded yoga, and
  `cargo xtask yogas` now measures the built kernel rather than a private
  copy of its rules. The engine's 597 written rules over one chart take
  about 10 microseconds.

  **Numbers:** none; nothing in a chart document or the boundary reads the
  kernel yet.

- `teistro-rules` references: a condition can be about the lord of a sign,
  the holder of a chara karaka, an arudha pada, the upapada, a body's
  navamsha, or a sign counted from any of these, as BPHS chs. 29, 30, 33, 34
  and 40 write their rules. A `BodyRef` is a body and a `SignRef` a sign, so a
  rule asking for the dignity of a pada is refused when it is read. The
  engine's rules read unchanged. `Placement` gains `navamsha` and `Readings`
  gains `upapada` (crux C80). `teistro_points::arudha::pada` counts the pada
  of any sign.

  **Numbers:** none; the corpus's yogas reproduce as before.

- `teistro-rules` traces: `Evaluator::explain` returns the rule's answer with
  each condition checked, whether it held, the bodies it added and each
  reference resolved, as a tree that serialises to JSON and prints as prose.
  One evaluator runs both calls, so `evaluate` allocates no trace, costs the
  same, and cannot disagree with an explanation.

  **Numbers:** none.

- `teistro-rules` tables: a rule can look a body's degree up in a
  degrees-by-sign table (`planet-at-table-degree`) or a sign up in a
  signs-by-tithi table (`planet-in-table-sign`), each table data with its
  source. `Tables::classical` ships Jataka Parijata's Mrityu Bhagas (ch. 1
  v. 57 and its translator's table) and Pushkara bhagas (v. 58), Brihat
  Prajapatya's Moon row, and the Dagdha rashis. `Tables::check` refuses a rule
  naming a missing table or the wrong kind. `RuleChart` gains `tithi`,
  `Readings` gains `bhaga` (cruxes C82 to C84), and `Readings::default()` is
  now `Readings::TEXTS`, which differs from `RECORDING_ENGINE` only there.

  **Numbers:** none; no shipped rule reads a table yet.

- The doshas: the corpus moves to 0.11.0, which records the recording engine's
  natal dosha evaluator: 52 rules and their presences on 93 charts, with
  severity, cancellations and net status. `teistro-rules` models what a dosha
  adds once, for yogas too. A `Rule` gains reference groups, labelled
  cancellations, a `Severity` rule, a cancellation threshold, remedies and
  scope, and a `RuleResult` gains where it was found from, its severity and its
  `NetStatus`. The language gains the lord, lagna, gandanta and panchanga
  predicates, and `RuleChart.tithi` becomes `RuleChart.panchanga`. Under
  `Readings::RECORDING_ENGINE_DOSHAS` the kernel reproduces every recorded
  dosha of the 35 rules the language can say (crux C85).

  **Numbers:** none.

- The seventeen doshas the recording engine computes in code are rules:
  `teistro_rules::shipped::computed_doshas` ships Kalsarpa, its twelve named
  forms, Kala Amrita, Mrityu Bhaga, Dagdha Rashi and Badhaka, each with its
  citation and the engine's severity. Each says present exactly where the
  engine's code did on every recorded chart, and the last three reproduce every
  recorded field. `all-planets-between-nodes` takes a `side`, a `SignRef` can
  be `{"badhakaOf": …}` (crux C86), and a group can carry a `weight` a
  count-based severity reads. `cargo xtask doshas` writes
  `03-design/doshas-measured.md`, held by `check-doshas`.

  **Numbers:** none.

- The Neecha Bhanga family is sayable: `teistro_rules::shipped::computed_yogas`
  ships the eight the recording engine computes in its yoga service, each one
  condition over any debilitated graha, and all eight say present where that
  code did. The language gains `for-any`, which binds `SELF` for the condition
  inside it and takes every body that meets it as a participant;
  `{"exaltationOf": …}`, `{"debilitationOf": …}` and `{"exaltedIn": …}`; and
  `same-sign` and `same-body`. `SELF` outside a `for-any` is refused when a
  rule is read. Their citation is unsettled (crux C87).

  **Numbers:** none.

- `in-varga` reads a condition inside a divisional chart: every body in its
  sign there, its houses whole-sign from that division's lagna, its dignity
  from that sign. An evaluator is given the divisions it may step into, and a
  rule that reads a longitude inside one is refused when it is read.

  **Numbers:** none.

- A citation says how good its evidence is: `Source.rank`, 1 for a text, 2 for
  an implementation, 3 for a secondary source, 4 for nothing found. Every rule
  and table the SDK ships sets one, so a consumer can ask for only what a text
  supports. The survey behind it is in
  `01-research/feature-universe/04-yogas-doshas.md`: the "800 yogas" figure is
  a program's screen count, not a classical number; seven of the recording
  engine's doshas have no verse in seven full translations, and four more are
  widened from what their chapters say (cruxes C88 to C91).

  **Numbers:** none.

- A class of bodies can aspect and can be counted: the aspect predicates take
  `any-benefic` or `any-malefic` as well as a body reference, and
  `count-in-houses` asks for at least so many of a class in houses counted from
  any reference. Together with what the language already had, these say the
  arishta verses of BPHS ch. 9 and the papa and shubha kartari of Phaladeepika
  ch. 6 sl. 8.

  **Numbers:** none; every recorded yoga and dosha reproduces as before.

- A rule can name a point: `{"point": "GULIKA"}` resolves any point the
  catalogue names — the upagrahas, the special lagnas, the sphutas — from the
  set an evaluator is given (`with_points`), and resolves to nothing when the
  chart does not carry it.

  **Numbers:** none.

- A chart's panchanga can carry a limb's ghatikas — how far the birth stood
  into the tithi, the Moon's nakshatra and the rising sign, and how much was
  left — and `at-limb-edge` reads them. On that,
  `teistro_rules::shipped::gandantas` ships BPHS ch. 92's tithi, nakshatra and
  lagna gandantas and its Abhukta Moola, at rank 1 with chapter and verse: the
  SDK's first rules written from a text rather than mirrored from an
  implementation. They measure a different quantity from the engine's
  `planet-at-gandanta`, which reads degrees from a sign junction (crux C92).

  **Numbers:** none.

- `teistro_rules::shipped::arishtas` ships eleven of BPHS ch. 9's evils at
  birth and four of ch. 10's antidotes, each read from the verse at rank 1.
  `birth-by-day` reads whether the birth fell between sunrise and sunset, which
  ch. 10 v. 5 asks beside the paksha. The verses that turn on a graha being
  "strong" are deliberately not in the pack: the kernel has no strength
  measure, and a cancellation that fires too often is worse than one that is
  missing.

  **Numbers:** none; these are new rules, and no recorded answer moves.

- A rule can name another: `{"type": "rule", "key": …}` holds when that rule
  holds, read from the set an evaluator is given, and `check_references`
  refuses a set with a dangling key or a circle, naming it. With it, BPHS
  ch. 9's evils carry ch. 10's antidotes as their cancellations while the
  antidotes stay rules of their own, and the pack grew to the evils to the
  mother and to the father: 32 evils and 4 antidotes. `count-aspecting` counts
  how many bodies of a class aspect a reference, which ch. 9 v. 24's three
  malefics on the Moon needed.

  **Numbers:** none.

- Varahamihira's Balarishta: eleven rules from Brihat Jataka ch. 6, read in
  Chidambaram Iyer's 1885 translation, ship beside BPHS's. `planet-in-degrees`
  reads a body's place within its sign, which v. 8's last navamsa needs, and is
  refused inside an `in-varga` as every longitude is. The verses whose escape
  turns on a *powerful* benefic carry that in their notes rather than in a
  cancellation the kernel cannot measure.

  **Numbers:** none.

- A rule can say what happens when it holds: `Rule::outcome`, whose one kind is
  a `life-span` — a count and the unit its verse uses — which a `RuleResult`
  carries. It is what the texts actually grade an affliction by, and it
  replaces an invented score. Ten rules of Saravali ch. 10 ship with the spans
  Kalyana Varma gives them, from sixteen days to nine years.

  **Numbers:** none.

- Saravali chs. 11 and 12, the antidotes to those evils: eleven more rules,
  one of them graded at a hundred years. Each evil of ch. 10 names ch. 12's
  six, which counter the evils at birth generally, and those that name the
  Moon name ch. 11's five beside them, ch. 11 being her chapter. The arishta
  pack is now 53 evils and 15 antidotes over three texts.

  **Numbers:** none.

- The dwigraha generator: Brihat Jataka ch. 14's twenty-one pairs of grahas
  sharing a sign and Phaladeepika ch. 18's seventy-two readings of the Moon in
  each sign under each of six aspects, built from a table of what changes
  rather than written out. Neither text grades anything, so `Outcome` gained a
  second kind, `effect`, carrying what the verse says in words; `days()` now
  answers only where a text counts a span. `shipped::readings()` is the set.

  **Numbers:** none.

- Jataka Parijata's lists beside them, as the appendix to Iyer's 1885 Brihat
  Jataka prints them: every combination of the seven grahas sharing one sign,
  from two to six — 21, 35, 35, 21 and 7. They run in combinatorial order, so
  a rule's grahas are generated and only its reading is data. `readings()` is
  now 212 rules, and the SDK ships 309.

  **Numbers:** none.

- Saravali chs. 22 to 29 beside them: each of the seven grahas in each of the
  twelve signs, eighty-four readings, a chapter to a graha. `readings()` is now
  296 rules, and the SDK ships 393. The chapters' further readings of a graha
  under another's aspect, and ch. 23 v. 88's making the whole of them wait on
  strength, are not here.

  **Numbers:** none.

- Saravali ch. 30 after them: each of the seven grahas in each of the twelve
  bhavas, eighty-four more readings. `readings()` is now 380 rules, and the SDK
  ships 477. The chapter's closing verses — malefics harming the bhava they
  occupy except in the sixth, eighth and twelfth, and all of these readings
  varying with strength — are not here.

  **Numbers:** none.

- The thirty-two Nabhasa yogas of BPHS ch. 35, read from the text, each with
  the effect its verse gives: `shipped::nabhasas()`. The seven sankhya yogas
  name the other twenty-five as cancellations, as v. 17 requires. Twenty-seven
  of the thirty figures the recording engine also carries answer exactly as it
  recorded over the 93 charts; the three that differ are readings, recorded as
  crux C93 and pinned so that a divergence which moves — or disappears — fails
  the build. The SDK ships 509 rules.

  **Numbers:** 27 of 30 Nabhasa figures reproduce the engine's answers exactly;
  every chart answers one sankhya yoga and 46 of the 93 are cancelled.

- BPHS ch. 37's lunar yogas and ch. 38's solar ones beside them: the Moon
  counted from the Sun, Adhi yoga, the three grades of benefics in the
  upachayas from her, Sunapha, Anapha, Duradhara, Kemadruma, Vesi, Vosi and
  Ubhayachari — fourteen rules, each with its verse's effect. The SDK ships
  523 rules.

  **Numbers:** 34 of the 38 figures the engine also carries reproduce its
  answers exactly. Kemadruma is the fourth divergence (crux C94): read whole,
  the verse answers 1 of the 93 charts where the engine answers 57.

- **Sade Sati and Saturn's smaller spells** (`sade-sati.md`).
  `sdk.chart().sade_sati(&natal, &SadeSatiRequest)` answers every Sade Sati
  and smaller spell reaching into a window, **whole**: its first entry and
  last exit however far outside the window, each phase (rising, peak,
  setting) a spell of its own, and every retrograde re-entry a visit. No
  classical text names the seven and a half years, so the definition is
  practice's and every choice in it a knob: whole signs from the natal
  Moon, or 30° arcs centred on its degree (`Reckoning::Degree`, the 45°
  reading; C147); from the Moon or the lagna (C139); the 4th and 8th as
  the smaller spells, or any house 3 to 11 (C149). A re-entry is kept in
  its period by **which circuit of the zodiac** it belongs to (C148), not
  by the baseline engine's 270-day gap; the search widens until no wider
  one could change a bound, and stops at the ephemeris's coverage with
  the bound absent rather than guessed. `sade_sati_many` scans Saturn
  once for many charts. `teistro_gochar::sade_sati` holds the model;
  `cargo xtask sade-sati` measures a century over the recorded births
  (every one of 16 428 bounds read back through the gochar).

  **Numbers:** new.

- **Sade Sati crosses to every binding** (`sade-sati.md` §7 step 4).
  `sadeSati` on a chart request — `{ from, to, countedFrom, reckoning,
  spells }`, all but `from` optional — answers each chart's `sadeSati`:
  in Node, Python and Dart the Rust `Report`, its reference and
  reckoning, each Sade Sati's three phases and each smaller spell with
  every visit, a bound past the ephemeris `null`. The boundary searches
  Saturn once for the batch. The C ABI gains `sade_sati_json` on
  `ts_chart_request`, section 57 `sade_sati` (a row a chart) and section
  58 `sade_sati_visits` (a row a visit, ragged by the new
  `cast.sade_sati_visit_count`, numbered by `period`), and `TsReckoning`.
  A request takes back what a report names: its `reference.from` and
  `reckoning`.

  **Numbers:** new.

- **Where Jupiter gives the Moon a bindu is a setting**
  (`strength.moon_bindu_from_jupiter`, crux C144;
  `gochar-ashtakavarga.md`). BPHS ch. 66 and Varahamihira put it in the
  12th from Jupiter, Phaladeepika ch. 23 v. 4 in the 2nd: `TWELFTH`, the
  default, or `SECOND`. It is the Ashtakavarga's, so a chart's table, its
  reductions and pindas and its transits' bindus are all counted under
  the one reading, and `AshtakavargaRules` reports it. Either way Jupiter
  gives seven, so the Moon keeps 49 and a chart 337.
  `teistro_strength::ashtakavarga::{prastara, bindus}` take the reading,
  and `AshtakavargaRules::of` reads all three knobs from the settings.

  **Numbers:** none under the default; under `SECOND` the Moon's row
  moves one bindu from the 12th from Jupiter to the 2nd.

- **The Sade Sati plan in every binding.** `interpret: { sadeSati: true }`
  beside a chart request's `sadeSati` window answers each chart's
  `plans.sadeSati` in Node, Python and Dart, refused on
  `interpret.sadeSati` without a window. `ChartArea::interpreted` takes
  `impl Into<PlanInputs>` — the rules and the Sade Sati window, a rule
  set or `Option<&RuleSet>` converting into one, so existing calls read
  as before — searches Saturn once for the batch and leaves each chart's
  report on `Interpreted::sade_sati`; the C boundary encodes those
  reports instead of searching a second time. `InterpretArea::plans`
  takes `Answers` (the chart's rule reading and its report) where it took
  the reading, and `PlanRequest::check` takes the `PlanInputs`.

  **Numbers:** none.

- **The transits said in words** (`gochar.md` §7). `teistro_interpret::gochar`
  and `sdk.interpret().gochar(&reading)` say a gochar reading: the sign it
  is counted from, each graha's house and verdict, who obstructs it and
  from which house, where in its sign it bears fruit, and the seven's
  bindus when the reading carries the Ashtakavarga — five messages under
  `sdk.reason.gochar` in English and Nepali, needing no corpus. `gochar`
  in a plan request beside a gochar request answers `plans.gochar`, one
  plan an instant, in Rust, Node, Python, Dart and Java, refused on
  `interpret.gochar` without one. `ChartArea::interpreted` reads the
  transits once and leaves them on `Interpreted::gochar`; `compose` takes
  its `gochar` table from there rather than reading them again.
  `PlanInputs` gains `gochar` and `Answers` gains `with_gochar`.

  **Numbers:** none.

- **81 catalogue members named in English and Nepali**
  (`entity-names.md` §4c): the vargas, 27 of the 30 vaiseshikamsas, the
  Sayanadi and Cheshta avasthas, eleven points, eleven dasha systems and
  the two natures, each Nepali name the BPHS e-text's own term. 72 stay
  on `UNNAMED`, each with its reason (the outer planets, whose Nepali is
  split between usage and Wikipedia; four names the e-text misprints;
  names the text never prints). Every binding gains the new key types.

  **Numbers:** none; an entity that rendered as its key now renders as
  its name.

- **A local Flutter library per platform.** The `library` user define
  also takes a map of release platform to path (`ios-sim-arm64`,
  `ios-sim-x64`, ...), so a build for several architectures names one
  file each; a map missing the platform built is refused with the line
  to add, and a named library built for another processor is refused
  from its ELF or Mach-O header rather than failing in lipo.

  **Numbers:** none.

- **What the baseline corpus says of Sade Sati reaches a reader**
  (`state-readings.md` §8). The five `sade-sati-phala` records land on a
  new open catalogue kind, `gochar_bhava` (number 66): a graha in transit
  through a house from the natal Moon, as `SATURN_IN_12` for the rising
  phase and `SATURN_IN_4` for the small Panoti, under the form
  `sadeSati`. `sdk.interpret().sade_sati(&report)` says the reading of
  each house a report holds, once, in the order Saturn first reaches
  it, through `sdk.phala.sadeSati`, a frame with no words of its own; a
  report counted from the lagna says nothing, since the readings are of
  Saturn's house from the Moon. `teistro_intl::source` gains
  `gochar_bhava_key` and `graha_in_house_member`. `check-state-readings`
  now fails on any of its claims that does not hold, where it wrote a
  falsified one onto its page and passed.

  **Numbers:** none; 27 of the corpus's 38 state categories are mapped
  where 26 were.

- **A slow body's crossing search reads the sky where something
  happens** (`astro-events-and-crossings.md` §4, "a slow body's scan";
  plan A1g). A longitude search samples its fine grid every *stride*
  steps, the stride three quarters of the body's shortest run between
  stations (`events::shortest_run_days`), and reads the grid only
  inside a bracket a line or a station is in, refining the same cells
  from the same samples. Over Jupiter to Pluto it asks the ephemeris for
  10% to 16% of the instants it did; Sade Sati's measured pass fell from
  39.6 s to 15.5 s. `Search::scan_step_days` says the stride chosen. The
  true node turns within a day and keeps the fine scan, as does a search
  given its own step. `cargo xtask stations` holds the table to the
  built-in ephemeris's whole coverage and every crossing to the fine
  scan's, geocentric and topocentric.

  **Numbers:** none; every crossing is the fine scan's to the bit, and
  every measured answer is the same bytes. What moved is how the
  ephemeris is asked: an almanac day asks for 789 cells in 251 calls
  where it asked for 848 in 241.

- **KP begins: the lords of a longitude, exactly, and the 249 numbers**
  (`kp.md`). A new crate, `teistro-kp`: `lords(Nas)` gives the sign,
  star, sub and sub-sub lords, each with the arc it spans, and
  `chain::<N>` any depth to nine levels. Every edge is decided in
  integers scaled by 120 a level, so a sub-sub edge that falls between
  two nanoarcseconds is never settled by rounding; `Span::margin` is the
  arc to the nearer edge, what a sub lord's reliability turns on.
  `KpNumber` is the Reader's 249 horary numbers, generated by its rule
  in a `const fn` and held to every row KP Reader I prints legibly,
  including the six subs a sign's end cuts in two. The nine Vimshottari
  lords are now one list, `teistro_dasha::VIMSHOTTARI_LORDS`, which the
  Vimshottari row borrows. The Readers part from the baseline engine on
  the ruling planets, their day, the significators and the nodes:
  registered as C150 to C157.

  **Numbers:** none; nothing existing reads the new crate, and the
  Vimshottari row is the same nine lords.

- **A chart read as KP** (`kp.md` §6 step 2). `sdk.chart().kp(&chart,
  &KpRequest::new())` answers a `KpChart`: the twelve cusps under the
  house system `houses.module_overrides.kp` names, Placidus's when none
  is, and every graha the chart carries, each with its sign, star, sub
  and sub-sub lords and each graha in the house whose cusp it follows.
  It needs no ephemeris: `teistro_chart::foundation::cusps_of` rebuilds
  any system's cusps from a chart's instant, place and zodiac, the
  founder's own cusps now going through the same function. A chart
  founded outside `KP_AYANAMSHAS` (Krishnamurti and VP291) is refused on
  `frame.ayanamsha` unless the request says `under_any_ayanamsha()`
  (C157). `teistro::Nas` is exported, since a KP chart's longitudes are
  exact angles.

  **Numbers:** none; the founder's cusps are the same function moved.

- **The KP significators** (`kp.md` §6 step 3).
  `sdk.chart().kp_significators(&kp)` and
  `teistro_kp::Significators::of` read, per house, KP Reader VI's four
  levels in order — the planets in the occupants' stars, the occupants,
  the planets in the lord's star, the lord — then the planets conjoined
  with them and the planets they aspect, and the signs intercepted in the
  house; per node, whose results it gives in the Reader's order
  (conjoined, star lord, aspecting, sign lord; C155 settled by the
  Reader's own passage); per planet, the houses it signifies at each
  level. A conjunction is the same sign and an aspect a graha's drishti,
  the aspect crate's table with a node's read from `aspect.node_aspects`.

  **Numbers:** none; nothing existing reads it.

- **The KP ruling planets** (`kp.md` §6 step 4).
  `sdk.chart().kp_ruling(&chart, &KpRequest)` and
  `teistro_kp::RulingPlanets::of` read the ruling planets at the moment a
  chart was cast for: the lagna's and the Moon's star and sign lords and
  the day's lord, each listed once with every reason it rules, the nodes
  that stand for them, and the rulers a retrograde planet rejects, with
  the planet named. A new `kp` settings group carries KP Reader VI's
  readings against the baseline engine's: `ruling_count` (five or seven,
  C150), `day_lord_day` (sunrise or civil, C151, the civil clock named by
  `KpRequest::on_clock`), `node_rulers` (C152) and `retrograde_rejection`
  (C153). Held to the Reader's worked horary: Sun, Jupiter, Venus, Rahu
  and Ketu.

  **Numbers:** none; the settings document gains the `kp` group, and a
  settings hash with it.

- **KP horary from a number** (`kp.md` §6 step 5, crux C156).
  `sdk.chart().kp_horary(&moment, KpNumber::new(74)?, &KpRequest::new())`
  answers the KP chart of the moment of judgement with the lagna at the
  start of the querent's number and the other cusps those that ascendant
  has at the place. `teistro_chart::foundation::cusps_raising` finds the
  meridian that raises a given ascendant at a chart's moment and place,
  and refuses a latitude where none does. Read back through founded
  charts: the moment that day when the lagna reaches the number's start
  has the same cusps to under 0.1″.

  **Numbers:** none; nothing existing reads it.

- **KP crosses to every binding** (`kp.md` §6 step 6).
  `sdk.chart().kp_reading(&chart, &KpRequest)` answers a chart read as
  KP whole: the chart (the horary number's cusps when the request names
  one), its significators and the ruling planets of its moment. A chart
  request's `kp` record — `{number, clock, anyAyanamsha}`, every member
  optional, read by `KpRequest::from_json` — asks for it on every chart
  of a batch. The C ABI gains `kp_json` on `ts_chart_request` and
  section 59 `kp`, canonical JSON with one reading a chart, its
  longitudes in exact nanoarcseconds. A record naming no clock takes the
  chart request's own.

  Node answers `chart.kp` with every key in full, as its other
  accessors do; Python and Dart build typed values over catalogue
  members, compared by value. All five parity runners print every cusp,
  planet, house, node and ruler and agree on each.

  **Numbers:** none; nothing existing reads it.

- **How far a KP reading holds, measured** (`kp-measured.md`, `kp.md` §6
  step 7). `cargo xtask kp`, gated by `check-kp`, measures over the
  recorded births:
  - each cusp's and the Moon's sub-lord margin in minutes of birth time,
    read back through the founder at 0.9 and 1.1 of the way to the edge;
  - the lords Krishnamurti's and VP291's ayanamshas part on;
  - the horary numbers each place can raise, held number by number to
    the start's declination.

  **Fixed:** KP horary beyond the polar circle refused numbers that rise.
  `cusps_raising` bisected the whole day as though the ascendant swept
  once round, which it does only where every ecliptic point rises. At
  Tromsø the jump across a circumpolar arc was bracketed for a crossing,
  and 165 of the 249 numbers were refused where the sky refuses 81.
  There the meridian's turn is now scanned in quarter-degree steps, and
  the first true crossing is bisected.

  **Numbers:** a horary chart beyond the polar circle that was refused
  may now answer. Under the polar circle nothing moves; the search there
  is unchanged.

- **The muhurta search at the C boundary**
  (`muhurta-at-the-boundary.md` §4, §8 step 3). `ts_panchanga_request`
  gains a nullable `muhurta_json`, the record the façade reads as
  `MuhurtaRequest`. The panchanga blob gains a `muhurta` section: the
  search's envelope as canonical JSON, judged over the blob's own days,
  which are founded once. Every catalogue member in it is written as its
  full key (`nakshatra.ROHINI`) from one table,
  `ClauseKey::members`, an exhaustive match. The envelope is sealed over
  the value as written, so its content hash is the hash of what a binding
  holds. A refusal names the key under `muhurta`. The request struct grew,
  so a caller built against the older header is refused with
  `SCHEMA_VERSION` until it rebuilds. `ClauseKey::ALL` lists every clause
  kind. The ABI test counts the kinds its search reaches and declares the
  other four with the reason each cannot appear in that range.

- **A muhurta search in every binding** (`muhurta-at-the-boundary.md`
  §8 step 4). An almanac request takes a `muhurta` record: Node's
  `almanac.of({ ..., muhurta: { rules: 'RAMAN_MARRIAGE' } })`, Python's
  `muhurta={...}`, Dart's `muhurta: MuhurtaRequest(...)`, and wasm through
  Node's own code. The almanac answers it as `muhurta`, `null` when not
  asked. Node hands back the value frozen, with every member as its full
  key and the closed days' dates in Node's date shape, and types each
  clause as one arm of a union over `clause`. Python has a frozen
  dataclass per clause kind, and Dart a sealed class per kind. A clause
  kind handed back in a request's `bars` bars exactly that clause. The
  parity runners search under both rankings and all five bindings agree
  on every window, clause, bar and score, and on the content hash.

  **Numbers:** the wasm module grew by the deserialisers for the request
  and the answer's section. Its size budget was measured again
  (`bindings/wasm/size.json`).

- **Festival rules** (`festival-rules.md` §6 step 1).
  `teistro_panchanga::festival` decides the day of an observance.
  A rule gives:
  - its lunar date;
  - the time of its rite: sunrise, a fifth of the daylight, pradosha or
    niśītha;
  - an ordered list of guards. Each guard is built from the six cases
    between the tithi's two days, a nakshatra joined, and a minimum
    length, and the first guard that holds decides.

  The answer names the case and the guard. `FestivalRule::dharmasindhu()`
  ships four rules from *Dharmasindhu*, each citing its page: Rama
  Navami, Janmashtami, Vijaya Dashami and Lakshmi puja. They are held to
  the book's own worked examples. Forks C168 to C174 are registered.
  `sdk.almanac().festivals(from, to, place, clock, &rules)` answers a
  range of up to a year over days founded once. The widening the rules
  need (a day before the range, two after) is founded apart from the
  caller's limit and declared as `festival.days`.

  `cargo xtask festival` (step 3, gated in fast-check) holds the shipped
  rules to the Government of India's published holidays at Delhi. Its
  page is `festival-measured.md`. It corrected Lakshmi puja, which now
  takes the later day only when the new moon lasts more than a ghati
  past sunset (p. 77). It also corrected Vijaya Dashami's Shravana
  exception (p. 71). A guard's `Lasts` counts ghatis from sunrise or
  sunset, and `Stands` asks for a nakshatra in a window. Forks C175
  and C176 are registered.

  Every binding asks for festivals (step 4, `festival-rules.md` §7).
  `FestivalRequest` names a pack or amends it rule by rule, a later
  rule replacing the one with its key in place, and refuses a key given
  twice. A binding writes it as `festivals` beside `muhurta` on an
  almanac request (`festivals_json` on `ts_panchanga_request`), and
  reads `almanac.festivals` back: an observance's day, case, guard and
  choice, and both days' extents. A refusal names its path, down to a
  rule's own field (`festivals.rules[1].at.window`). The answer's
  catalogue members are written in full, as muhurta's are, through one
  writer in `teistro_core::catalogue`. `sdk.almanac().asked` founds the
  days once when both are asked.

  **Numbers:** none. The festival page is unchanged, and now found by as
  many workers as the machine has cores.

  Ekadashi, both schools (step 5, `festival-rules.md` §8).
  `EkadashiRule` decides the fast by a vedha (arunodaya for the
  Vaishnavas, sunrise for the Smartas) and a table over the text's
  four kinds of excess, pure and pierced. `EkadashiRule::dharmasindhu()`
  ships the Vaishnava, the Smarta householder and the renunciant, each
  held to *Dharmasindhu*'s twelve worked examples, and `ekadashis()`
  answers an `EkadashiFast` per rule with the vedha and excess it found.
  The `DHARMASINDHU` pack names all three beside the karmakala rules; in
  a request an item with a `vedha` is an Ekadashi rule, and a key is one
  rule's across both kinds. Every binding reads `festivals.ekadashis`.
  `cargo xtask festival` holds the rules against Drik Panchang's New
  Delhi lists for 2023 to 2026: the Smarta and renunciant rules fall on
  every published day, and the Vaishnava rule parts on three, each
  ISKCON's Paksha Vardhini Mahadvadashi, which the pass checks holds.
  Measuring corrected two readings of the text (C181, C182).

  **Numbers:** the festival answer's days are founded from two days
  before the range rather than one, so its `festival.days` convention
  and hash change; no observance's day moves.

- **A lunar month said with its kind.** `sdk.calendar.lunarMonth` takes
  a month and its kind's key and says अधिक ज्येष्ठ in Nepali, "Adhika
  Jyeshtha" in English, and the bare month for a nija one. Every binding
  has the accessor, typed (`lunarMonth`, `lunar_month`), and the SDK
  re-exports `MonthKind`.

  **Numbers:** none; a new message.

- **The sixty-year cycle names each lunar year** (`calendar-indian-lunisolar.md`
  §10, C180, C184, C185). `sdk.almanac().years` answers the lunar years a
  range falls in, each with its samvatsara, its Vikrama and Shaka
  numbers, its bounds from one Chaitra Shukla Pratipada's sunrise to the
  next, the Jovian years that ran in it and the one it expunged;
  `AlmanacRequest::with_years` asks for them beside the days.
  `teistro_calendar::samvatsara::JovianYear` is the Surya Siddhanta's
  count (I.55) in integers. The new knob `calendars.samvatsara` is
  `BARHASPATYA` by default, as Nepal's committee reads it: the Jovian
  year that meets the pratipada, with no name naming two years. It can
  also be `BARHASPATYA_RUNNING`, the rule as written, or
  `CHANDRAMANA`, the south's count. `cargo xtask samvatsara` (gated in
  fast-check) holds the count to seven years the committee named, VS
  2076 to 2082, and to Burgess's worked example. Every rival is
  falsified, and over six centuries the page holds the naming's short
  walk back to the full recursion it stands for.

  **Numbers:** none; a new answer and a new knob, whose default is the
  only reading that names every recorded year.

- **The lunar years cross to every binding** (`calendar-indian-lunisolar.md`
  §10). A panchanga request's reserved tail is now `sections`, a bit set
  whose `TS_PANCHANGA_YEARS` asks for the years beside the days. A caller
  compiled against the older header wrote zero there and asks for none.
  The years come back in the blob's new `years` section as the canonical
  envelope, members in full. In Node, Python and Dart, `years: true` (or
  `years=True`) answers `Almanac.years` as `{value, provenance}`, with
  typed `LunarYear` and `JovianYear` records, and every parity runner
  prints them. The twelve `TS_CHART_*` section bits are now described
  constants, so `teistro.h` and every binding generate them, and each
  binding's hand-kept copy of the numbers is gone.

  **Numbers:** none; a new section, and constants that were already the
  values every binding sent.

- **Each day names its season** (`ritu-measured.md`, C178, C186).
  `Panchanga::sun.ritu` is the day's ritu, and a `ritu` day column
  carries it to Node, Python and Dart (`day.ritu`) and every parity
  runner. The season is the sidereal solar month's, two signs each from
  Makara sankranti (Surya Siddhanta XIV.10), and the month is the one the
  civil day belongs to. Two knobs make that a choice.
  `panchanga.ritu` is `SOLAR` by default, or `LUNAR` (the amanta month's)
  or `TROPICAL`. `panchanga.solar_month_start` places a sankranti on a
  day: `PUNYAKALA` by default, the Dharmasindhu's rule, with the five
  regional rules beside it and `BIKRAM_SAMBAT`, the month the shipped
  calendar gives. `nepali-default` (now version 3) reads `BIKRAM_SAMBAT`.
  `cargo xtask ritu` (gated in fast-check) holds it to 341 days of
  Nepal's daily panchanga with no miss. Five of the six rules over the
  modern Sun miss a recorded day, and so does the Sun's sign at sunrise;
  the sixth misses 25 of the calendar's 156 season changes in BS
  2070–2095. The ayana agrees on every recorded day. The entity names
  come from the baseline engine's table in all five locales; `sa-Latn`
  keeps the Sanskrit stem Śarad through its overrides.

  **Numbers:** none moved. Each day gains a field, so a stored day's
  content hash differs, and `nepali-default`'s version is 3.

- **Eclipses** (`eclipses.md`, `eclipses-measured.md`, C188).
  `teistro_astro::eclipse` finds the lunar and solar eclipses of any
  window or the next of each, over any modern sky. A lunar eclipse gives
  its kind, gamma, umbral and penumbral magnitudes and its six contacts,
  with the shadow enlarged by Danjon's rule (the default) or
  Chauvenet's (`ShadowRule`). A solar eclipse gives its kind (partial,
  annular, total or hybrid, read at greatest eclipse), gamma, magnitude
  and the point of greatest eclipse on the flattened Earth. `cargo xtask
  eclipses` (gated in fast-check) holds the search to NASA's five
  millennium canon from 1900 to 2100: all 459 lunar and 454 solar
  eclipses found and no others, every kind agreeing, the greatest moment
  within 2.9 s, gamma within 0.00014, magnitudes within 0.0003, lunar
  phase durations within 0.61 min and the point of greatest eclipse
  within 0.31°. A solar eclipse reads both bodies as light left them
  (astrometric); a lunar one reads both apparent, since the shadow is
  where the Earth was when the light that casts it passed: the page
  measures the rejected placings at 38 s and 77 s off. A classical
  profile's eclipse is refused as unsupported (C188). `solve::minimum`
  narrows a minimum by golden sections, and every search's failure now
  says what was sought through one `SolveError::into_error`.

- **The blackouts and the eclipse kinds are catalogue members**
  (`muhurta.md` §4.1.2, `eclipses.md` §5 and §9, `entity-names.md` §4b).
  - New kinds `blackout_kind` (67), `lunar_eclipse_kind` (68) and
    `solar_eclipse_kind` (69) replace the muhurta's and the eclipses'
    hand-written enums, so every binding reads them as the generated
    types: TypeScript unions of full keys, Python and Dart enums.
  - **Breaking, in the bindings:** a closed day's `by` and an eclipse's
    `kind` now read `blackout_kind.ADHIKA_MASA` and
    `lunar_eclipse_kind.TOTAL` in Node, and the catalogue enums in
    Python and Dart, where they read the bare key or a hand-written
    enum. The boundary's muhurta and eclipse sections write them in
    full, from one table each, held to serde both ways. A request's
    `heeds` takes a member in either spelling.
  - `sdk.entity` names 13 of the 19 members in English and Nepali, the
    Nepali from the Nepal Panchanga Decision Committee's 2083 almanac or
    the rank-1 text's own word. `KHARMAS`, `ECLIPSE_STAR`,
    `ECLIPSE_VEDHA`, `PENUMBRAL`, `ANNULAR` and `HYBRID` stay unnamed
    until a source gives their Nepali, because a strict locale names
    what the base locale names.
  - The lint that held the bindings' hand-written blackout lists is
    retired with the lists.

  **Numbers:** none moved. The eclipse section's content hash changed,
  because it is sealed over the value as it is now spelt; the muhurta
  section's changes only where a day was closed.

- **Nepal Sambat, read off every almanac day**
  (`calendar-indian-lunisolar.md` §11, C201 and C202 registered).
  - `Panchanga::nepal_sambat()` gives a day's `NepalSambatDate`: the
    year, which opens at Kachhala's first day (1146 from 2025-10-22);
    the month counted from Kachhala (amanta Kartika); the month's kind,
    where adhika is Anala; and the half.
  - `AlmanacRequest::with_nepal_sambat` answers one date a day beside
    the days. At the C boundary that is the bit
    `TS_PANCHANGA_NEPAL_SAMBAT` (4) and the panchanga blob's section 25,
    `nepal_sambat`.
  - Node, Python and Dart read it as `nepalSambat` / `nepal_sambat`,
    typed. Every parity runner prints the dates across a turn of the
    year.
  - `sdk.calendar.nepalSambatMonth`, `nepalSambatHalf` and
    `nepalSambatDate` say a date in English and in Nepali, the Nepali
    as the committee's page headers spell it. The half takes the paksha
    bare or in full.
  - `nepal-sambat-measured.md` checks all 51 headers of the committee's
    VS 2082 and 2083 panchanga over its sky, and the year's count
    against the almanac's own lunar years over six centuries.

  **Numbers:** none moved. The days, their hashes and every existing
  section are unchanged, and the new section costs nothing unless it is
  asked for.

- **The saait packs: four of Raman's rites beyond marriage**
  (`muhurta.md` §4.6, C203 to C206 registered).
  - `ActivityRules::raman_namakarana`, `raman_annaprasana`,
    `raman_upanayana` and `raman_griha_pravesha` (nwaran, pasni,
    bratabandha and griha pravesh), read off the page images of
    *Muhurtha* chs. VIII and XII and laid over his general shuddhi.
    `Activity` names them `RAMAN_NAMAKARANA`, `RAMAN_ANNAPRASANA`,
    `RAMAN_UPANAYANA` and `RAMAN_GRIHA_PRAVESHA` in every binding, and
    the `activity-reaches-every-binding` lint holds the four bindings'
    lists to `Activity::ALL` both ways.
  - `ActivityRules.unwanted` lists the houses a graha should not stand
    in, or that should stand empty. A window gets one
    `UNWANTED_PLACEMENT { house, by }` clause per such house, and an
    entry marked `bars` (the chapter's "must") bars the window as its
    own clause, where the rest (its "should") only weigh. Rules spelt
    out without the field still read, and a house outside 1–12 is
    refused at `rules.unwanted[i].houses`.
  - Node, Python and Dart read the new clause typed
    (`UnwantedPlacementClause`), and every parity runner prints a
    thread ceremony's placements.
  - `saait-measured.md` holds the four rites, and Raman's marriage, to
    the committee's VS 2083 muhurta sheet: every readable bratabandha
    and griha pravesh day is clean, 24 of 35 pasni days and 5 of 39
    vivaha days are, and what parts the rest is counted.

  **Numbers:** none moved. The marriage rules carry an empty
  `unwanted`, so their windows, scores and hashes are unchanged.

- **Nepal's monthly full-moon fast, and an observance says its month**
  (`festival-rules.md` §9.6, C200 closed for the `NEPAL` pack).
  - `Window::Sunset`, the instant of sunset; a rule at sunset is a rite
    of the evening, which the `NEPAL` pack keeps as it stands.
  - `FestivalRule.month` is optional: a rule without one is kept every
    month. Rules spelt out with a month read as before.
  - Every `Observance` carries its amanta `month` and whether it is
    `adhika`, as an `EkadashiFast` does; Node, Python and Dart read both,
    typed, and every parity runner prints them.
  - The `NEPAL` pack gains `PURNIMA_VRATA`: the day whose sunset the full
    moon holds, the later when both or neither do, every month and the
    adhika one. `festival-measured.md` §5 holds it to all 24 rows the
    committee printed for VS 2082 and 2083, beside five rivals, each
    falsified.

  **Numbers:** none moved. Every festival section's content changes, as
  each observance now carries its month, so its hash does; the days found
  are the same.

- **A festival rule kept on a nakshatra, and the Samavedis' upakarma**
  (`festival-rules.md` §9.7, C207 closed for the Samavedis).
  - `FestivalRule.occurs` replaces `tithi`: `Occurs::Tithi`, or
    `Occurs::Nakshatra` with the paksha it falls in. The JSON stays flat,
    so every rule spelt before reads as it did. A rule naming both,
    neither, or a nakshatra without its paksha is refused by name, and
    the yugma verse and `JOINED` are refused for a nakshatra rule.
  - A nakshatra's occurrence is judged between its two days as a
    tithi's is, in the month and paksha of the tithi running at its
    middle. Observances come back in the order their occurrences begin.
  - `UPAKARMA_SAMAVEDI` (p. 47) joins `DHARMASINDHU`: Hasta in
    Bhadrapada's bright half at aparahna, the earlier day only when
    Hasta holds that day's aparahna wholly and none of the later's.
    `NEPAL` reads it by the sunrise Hasta holds, and both readings give
    the committee's two printed days.
  - Node types a rule as `FestivalRuleFields & FestivalOccurs`, a union
    that refuses both keys or a nakshatra without its paksha.

  **Numbers:** none moved. Both packs gain an observance where Hasta
  falls in Bhadrapada's bright half, so a festival section over that
  season changes.

- **Essential dignities, the first Hellenistic step**
  (`essential-dignities.md`, `terms-measured.md`, `sect-measured.md`;
  C46 step 1, C208 recorded, C209 decided).
  - A new crate, `teistro-hellenistic`, re-exported as
    `teistro::hellenistic`. The terms are `TermsTable::EGYPTIAN`,
    `PTOLEMAIC_LILLY` and `PTOLEMAIC_ASHMAND`, plus
    `TermsTable::chaldean(sect)` as a rule; `TermsTable::new` takes a
    consumer's own table and refuses a malformed one by sign. Ptolemy's
    and Lilly's triplicities, Lilly's faces, exaltation degrees and
    scores ship too, and `essential_dignity` returns the seven flags.
  - `ChartArea::dignities(&chart, &DignityRequest)` gives the seven
    planets' dignities and scores. It reports the sect, the sect rule,
    the rules and the scores it used. The sect is the Sun's geometric
    altitude by default (`SectRule::Horizon`, Valens's hemisphere), or
    the chart's own daylight, or a sect the caller states.
  - `teistro_astro::sky::altitude_by_midheaven_deg`: a body's altitude
    from a chart's own Midheaven, obliquity and latitude.
  - `Rashi::of_longitude` and `Rashi::opposite` in the catalogue.
  - **Every binding.** A chart request's `dignities` record
    (`dignities_json` in C) is read by `DignityRequest::from_json`, every
    member optional and a misspelt one refused at its path. The answer is
    each chart's `dignities`: the sect, every rule applied and the seven
    planets with their flags and scores. A table of terms of the caller's
    own crosses as `{"TABLE": [...]}`. The boundary adds sections 60
    (`dignities`) and 61 (`dignity_planets`) and the enums `TsSect`,
    `TsSectRule`, `TsTerms` and `TsTriplicities`. All five parity runners
    agree on every value.
  - **Reception** (§Reception, `reception-measured.md`, C210 decided).
    `Dignities.receptions` lists every pair standing in each other's
    dignities, both sides whole (`Reception`, `Reception::mutual`,
    `DignityKind`, `EssentialDignity::holds`), so mutual and mixed
    reception read off one record. `PlanetDignity::reception` adds
    Lilly's house score for a mutual reception by house and his
    exaltation score for one by exaltation, beside `score` and never in
    it; a received planet stays peregrine. Every binding carries both,
    through `reception_count`, `dignity_planets.reception` and section 62
    (`dignity_receptions`).
  - **Accidental fortitudes** (§Accidental fortitudes, C211–C217
    decided). `accidental_dignities` reads Lilly's p. 115 table from the
    seven's longitudes and an `AccidentalSky`: their motions, the cusps,
    the North Node and three stars of date. Each planet gets a
    `PlanetAccidents` with its house by the five-degree rule
    (`house_of`), every other line it meets (`Accident`), and its
    fortitudes and debilities summed apart. Every orb is a field of
    `AccidentalRules` and every line's worth one of `AccidentalScores`.
    Two printed figures are the acceptance test, cell by cell: Chapter
    XXVIII's and Book III's English merchant. Every printed line is
    reproduced except ten listed cells. In three of them the tally
    ignores the beams, and `beams_deg` is the knob that reproduces them.
    The other seven are lines Lilly's own table gives that his tallies
    leave out or score otherwise. `ChartArea::fortitudes` reads both
    halves of the table from a chart, through a `FortitudeRequest`, and
    answers `Fortitudes` with `net(planet)`. It uses Lilly's
    Regiomontanus houses unless a profile overrides them under
    `houses.module_overrides.hellenistic`, and reads the three stars at
    their apparent places of date. `fortitudes-measured.md` counts every
    line over the corpus, along with what each crux's rival moves.
    At the C boundary a chart request's `fortitudes_json` carries the
    `FortitudeRequest`. Its essential half fills the dignity sections,
    and four new sections carry the rest: 63 `fortitudes` (the sky as
    read, every rule as applied and the 26 line scores), 64
    `fortitude_houses`, 65 `fortitude_planets` and 66
    `fortitude_accidents`, ragged by each planet's count. They come with
    three new enums: `TsAccident`, `TsPartile` and `TsSiege`. Node,
    Python and Dart answer `chart.fortitudes` with each planet's lines
    and its `net`, and the parity gate holds them to the Rust runner.
    Asking for `dignities_json` as well is refused (field `dignities`).
    An orb out of range is refused when the request is read, at its
    path (`fortitudes.rules.beamsDeg`), not later when the chart is.
  - **The almuten** (§The almuten, C218–C220). Lilly defines two on p.
    49: of a house, the planet with the most dignities on its cusp, and
    of the figure, the most powerful in essential and accidental dignities
    together. Chapter CV reports a rival, the most essential dignities
    over the ascendant, midheaven, Sun, Moon and Part of Fortune. All three
    ship. `almuten_of` and `almuten_of_places` count a place by its degree
    or by its sign (C218). `part_of_fortune` is Lilly's ascendant + Moon −
    Sun by day and by night, held to his worked example (10°27′ Aquarius);
    the night reversal he sets aside is a knob (C220). An `Almuten`
    reports every planet's total, every planet tied at the top and the
    partakers below, and never breaks a tie (C219). A `FortitudeRequest`
    names its `almuten` rules, and `Fortitudes` answers `almutens`. The
    acceptance test is Book III's merchant, whose "Almuten of the
    Geniture" Lilly names as Venus. `AccidentalSky` now carries the chart's
    ascendant and midheaven from its angles. At the C boundary the
    `fortitudes`, `fortitude_houses` and `fortitude_planets` sections gain
    the almuten columns and two enums (`TsPlaceReading`, `TsFortuneRule`),
    and every binding answers `fortitudes.almutens`.
  - **The lots** (`hellenistic-lots.md`, C221–C222). Valens's fourteen,
    from Fortune, Daimon and Basis to the crisis-producing place, each a
    `LotFormula` of two `LotArc`s over `LotPoint`s, read by `lots` and
    `ChartArea::lots`; a caller's own formula goes through `lot_place`.
    `FortuneRule` gains `ReversedWhileMoonUp`, Valens's III.11 reading,
    and `ChartSky` the Moon's altitude it reads; `part_of_fortune` now
    takes whether Fortune is reversed, which `FortuneRule::reverses`
    decides. `TsFortuneRule` gains the member at the C boundary. `lots-measured.md`
    counts the readings over the corpus: Lilly's rule moves Fortune's
    sign on 30 of 32 night births, and the Moon's ecliptic hemisphere
    disagrees with its altitude on 3 of them. A chart request's `lots_json`
    answers the `lots` and `lot_places` sections (67 and 68) with a new
    `TsLot` enum, and every binding reads them back as `lots`, under the
    parity gate.
  - **Valens's time lords** (`hellenistic-time-lords.md`, C223–C224).
    Zodiacal releasing and the profected year are dashas: `ReleasingDasha`
    and `ProfectionDasha` behind `AspectTimeline`, named by three new
    `DashaSystem` members (`RELEASING_FORTUNE`, `RELEASING_DAIMON`,
    `PROFECTION`) in two new families. Releasing gives each sign its
    lord's minimum years (Capricorn 27, Aquarius 30), four levels deep,
    each a twelfth of the one above, every level below the first loosed
    to the opposite sign once its twelve are spent; its years are 360
    days. When Daimon shares Fortune's sign, activity is released from the
    next sign (IV.4). The profected year counts from the Ascendant's sign
    in years of 365¼ days, and Valens's 35th year from Virgo is Cancer; a
    document stores 120 of them (`PROFECTION_YEARS`), the completed age
    each year's index, and the cursor runs on past them. A
    document records the sign each starts from, and
    `ChartArea::dasha` rebuilds the cursor from it. `time-lords-measured.md`
    finds Daimon in Fortune's sign on 3 of the corpus's 55 births, and
    every start sign reaching the second-level loosing before 52 calendar
    years. Every parity runner asks for `RELEASING_FORTUNE` and
    `PROFECTION`. `ChartRequest::with_lot_rules` names the rules the
    lots are read under (Valens's unless said), and a boundary request's
    `lots` record sets the same; the dasha group's
    `releasing_shared_sign` (`NEXT`, `SAME`) decides C223.
    `ChartArea::profection_from` profects the year from any `LotPoint`
    (IV.11's "every point"), and `ChartArea::point_place` says where one
    falls.
  - **The firdaria** (`hellenistic-firdaria.md`, C225–C226). The Persian
    time lords are a dasha: `FirdariaDasha` behind `AspectTimeline`, named by
    the new `FIRDARIA` member (43) in a new family. A day birth's run
    from the Sun and a night birth's from the Moon (al-Biruni §395), the
    sect read under the request's lot rules; each planet's firdar is
    shared out in sevenths from its lord in descending order, and the
    nodes' three and two years are not; after 75 years the round begins
    again (Abu Ma'shar). A document stores two rounds, 150 years, to the
    sevenths, and `ChartArea::dasha` rebuilds the cursor from the first
    lord and the order the rows show. The dasha group's `firdaria_nodes`
    (`END`, `AFTER_MARS`) decides C225, and the year is the calendar
    one (C226). `time-lords-measured.md` finds one of the corpus's 55
    births whose sect the horizon and daylight rules disagree on. Every
    parity runner asks for `FIRDARIA`.
  - **The decennials** (`hellenistic-decennials.md`, C227–C228). Valens's
    distribution of 10 years 9 months is a dasha: `DecennialDasha` behind
    `AspectTimeline`, named by the new `DECENNIALS` member (44) in a new family.
    It begins from the luminary of the sect, read under the request's lot
    rules, and runs through the seven by longitude
    (`decennial_order`); each star's 129 months are shared by the
    minimum years (`minimum_years`, now public and shared with
    releasing), in 360-day years, and the third stage again in
    proportion, as *Anthologies* VI.6's tables give it: 44 of their 49
    cells agree, and the five that do not disagree with their own twins.
    The dasha group's `decennial_division` (`PROPORTIONAL`, `CYCLES`)
    decides C228, `CYCLES` counting 129-day cycles as Valens's worked
    nativity does, and `ChartArea::decennials_from` begins them from any
    of the seven (C227). A document stores two rounds to its depth, and
    the cursor rebuilds from the order and the division its rows show.
    Every parity runner asks for `DECENNIALS`.
  - **The considerations before judgement** (`hellenistic-considerations.md`,
    C229–C231). Lilly's *Christian Astrology* I.XIX as clauses, never a
    verdict: `considerations(&Fortitudes, hour_lord, ConsiderationRules)`
    and `sdk.chart().considerations(&chart, &FortitudeRequest,
    ConsiderationRules)`, the hour the chart's own planetary hour. A
    figure is radical by one lord, the triplicity or the `Temperament`,
    each `RadicalGround` reported; the Ascendant early, late or in a sign
    of short ascension; the Moon late (C229, `moon_late_from_deg`), in the
    via combusta, and her course to the end of her sign (`moon_course`:
    the first Ptolemaic perfection, its days and `gap_deg`, and the first
    already within Lilly's moieties of orb (`orbs_deg`, p. 107), so void
    by the sign's end and by the moieties are both reported, C230; the
    eased signs); the seventh's cusp, lord and the infortunes in it
    (C231); Saturn in the first or seventh and the Ascendant's lord
    combust. Held to Lilly's radicality examples, the degrees at their
    edges, a step-by-step walk of 200 skies and, in the SDK, the chart
    cast at each promised perfection (0.007°, geocentric). Two of his
    figures recast: "If Presbytery shall stand" is void by the moieties
    as he says, while the ship at sea is void by neither reading, so C230
    stays open with both reported. A third, "A Lady, if marry the
    Gentleman desired?", is void by both: the Sun's opposition is inside
    the moieties but past her sign's end, so the sign's end bounds both.
    Four more figures agree with both readings; of seven, the moieties
    read six as Lilly does and the sign's end five. A topocentric
    Moon swings by parallax beyond what the projection follows (2.3°), so
    a horary figure is read geocentrically. They cross the boundary as the
    chart request's `considerations_json` and three sections (the clauses,
    the Moon's two perfections, the orbs), the grounds and the seventh's
    infortunes as bit sets over the new boundary enums `RadicalGround`
    and `PtolemaicAspect`; Node, wasm, Python and Dart read them into the
    serde shape, an answer's `rules` handed back as a request, and every
    parity runner prints them.
  - **Perfection, the relations between two significators**
    (`hellenistic-perfection.md`, C232–C235). An `AspectTimeline` holds
    the contacts (exact Ptolemaic aspects) and stations ahead of a
    figure, from a search or `AspectTimeline::projected` at the motions
    of the moment, and `perfection(&AspectTimeline, querent, quesited,
    &Standing, &PerfectionRules)` reads a `Matter` off it as clauses: the
    application and which of Lilly's three kinds it is, the separation
    while inside the moieties, each prohibition, frustration and
    refranation before it, each translation with the reception it
    carries, and each collection with the receptions both ways (C233).
    `PerfectionRules` shares Lilly's orb table (`LILLY_ORBS_DEG`) with the
    considerations and sets the horizon, unset the swifter significator's
    sign (C232), and `within_sign`, true by default: a third planet's
    contact counts only before the planet applying leaves its sign, so
    a void Moon prohibits nothing (C234). Held to Lilly's worked examples
    on pp. 107–113, verified on the page images, and to his figures on
    pp. 238, 385 and 437 recast.
    `sdk.chart().perfection(&chart, &FortitudeRequest,
    &PerfectionRequest)` names the significators (both, or the house of
    the matter, whose cusp's lord signifies the quesited, the querent's
    being the Ascendant's lord unless named) and searches the timeline on
    the ephemeris (`Founder::contact_events`: each pair's separation over
    a 30° lattice, and the significators' stations, sharing
    `transit_events`' search source), so a refranation is seen where it
    happens; every promised contact is read back in the chart cast at
    its instant within 3.4 × 10⁻⁹°. `Matter::ways` reports what Lilly's
    seven ways weigh (each significator's house and dignity at its
    degree, mutual reception by house, the infortunes between, the
    Moon's relay, the quesited's significator in the Ascendant) and
    `held`, the `Way`s whose stated conditions hold; "good houses" and
    "well dignified" are left to the reader. Across the boundary the
    chart request's `perfection_json` is the request, and five sections
    carry the answer (a row a chart; its impediments, translations and
    collections ragged by that row's counts; the orbs seven a chart),
    dignities as a bit set in `EssentialDignity`'s order and the ways
    held over `TsWay`. Node, wasm, Python and Dart read it as
    `chart.perfection`, whose `rules` a request takes back as they stand,
    and the five runners agree on it value for value.
  - **Progressions and directions: the measures**
    (`western-progressions.md`, C236–C238). A new crate,
    `teistro-western`, carries the arithmetic. A `Progression` is a
    `Rate` and a `YearMeasure`:
    - the rates are a day for a year, a day for a synodic month, a
      synodic month for a year, or any spans;
    - the years are the tropical, the Julian, or Leo's own rule by
      sidereal time at noon. That rule is in closed form: each ephemeris
      noon measures to one date, and a day of sky to a year and a day.

    Each measure answers `sky_at` and its inverse `life_at`. An
    `ArcMeasure` (Ptolemy's, Naibod's or any rate) turns degrees into
    years and back. All of it is held to Leo's *The Progressed Horoscope*
    (1906), read on the page images:
    - his Appendix V contact, which falls on 22 October 1906 by his rule
      and on the 21st by either year;
    - his November 10th for noon;
    - his Naibod example, and his table to the day and the hour.
  - **Progressed charts and directions through the façade**
    (`western-progressions.md` step 3). `ChartArea::progressed` founds
    the chart at the instant of sky a `ProgressionRequest` matches to an
    instant of life, and answers it with the angles turned by an
    `AngleMethod`: the mean Sun in right ascension (Leo's own map, the
    default), the mean Sun or the solar arc along the ecliptic, the solar
    arc in right ascension, or the quotidian chart's own.
    `ChartArea::directed` moves every planet and both angles of a birth by
    one `DirectionArc`, the Sun's (signed, so a converse arc is negative)
    or an `ArcMeasure`'s. On the built-in ephemeris Leo's Mercury and both
    noon Moons agree to the minute, his contact's 135° to two minutes, and
    his progressed map's 5h 54m 16s to two seconds. `teistro-astro`'s
    `Obliquity::new` is now public, so `circle_point` can be called from
    outside the crate.
  - **Progressed contacts** (`western-progressions.md` step 4).
    `ChartArea::progressed_contacts` answers each exact aspect a
    progressed planet makes to a radical point between two instants of
    life, with the instant it falls due. It runs the transit hit list
    over the sky the progression matches to the window. A
    `ContactRequest` defaults to the seven planets, the seven and the
    ascendant, and Leo's table of aspects (p. 48), which adds the
    semi-square and the sesquiquadrate. Leo's Appendix V contact falls
    on 21 October 1906 under a tropical year and on the 22nd under his
    rule. His lunar year (p. 41) is found contact by contact, each in
    his month or the one before.

    **Changed:** the hit list's aspects may be any whole degree to 180,
    no longer only multiples of 30°. An orb must also be under half the
    step between the aspects' lines. Every request valid before is
    valid now. `aspect_hit` names a crossing by its whole degree, where
    it had named it by the nearest multiple of 30°.
  - **Progressions across the boundary** (`western-progressions.md`
    step 5). One record, `ProgressionsRequest` (Rust `from_json`, the C
    request's `progressions_json`), asks a batch's births for their
    progressed chart and direction at an instant of life and their
    contacts in a window. It is answered in four sections:
    `progressions`, `progressed_grahas`, `directed_grahas` and
    `progressed_contacts`. Node, wasm, Python and Dart read it as
    `chart.progressions`; the measures cross under their Rust spellings
    (`"NOON_SIDEREAL_TIME"`, `{"PER_YEAR": 1.5}`), and a refusal is
    named from the record's root. A progressed chart is founded on the
    batch's place and clock alone, not with every section the batch
    asked for. The parity runners print one record's answers for both
    charts, and the five bindings agree on all 17107 values.
  - **The Western aspects** (`western-aspects.md`,
    `western-aspects-measured.md`). `sdk.chart().western_aspects` finds
    every pair of a chart's planets at one of Leo's nine aspects
    (*How to Judge a Nativity*, pp. 43–47), inside the orb an `OrbModel`
    allows: Leo's by aspect (the default), Lilly's moieties
    (`AspectRequest::lilly`), or a caller's own. Rows come closest
    first, and Leo's reading of Edward VII's nativity is a test. The
    orb engine gains the semi-sextile, semi-square, sesquiquadrate and
    quincunx. They cross the boundary: `western_aspects_json` asks with
    one record (`AspectRequest::from_json`, refused under
    `westernAspects`), and sections 82 and 83 carry each chart's rows,
    the aspect as `TsWesternAspect`. Node, Python and Dart read them as
    `chart.westernAspects` (`western_aspects`), Dart with a typed
    `OrbModel` and `WesternAspectRequest.lilly`, with parity across all
    four runners.
  - **Declinations and parallels** (`western-declinations.md`,
    `declinations-measured.md`). `sdk.chart().declinations` gives each
    planet's distance from the equator, from its tropical longitude,
    ecliptic latitude and the true obliquity, and the lagna's and
    midheaven's as the Sun's at their degree (Leo, p. 141).
    `sdk.chart().parallels` reads Leo's parallel of declination (pp. 42,
    47): two distances within 1°, or the caller's orb up to 10°, on
    either side of the equator, each row saying whether the pair is
    `contrary` (C243). `core::angle::declination_deg` is the one
    formula, now shared with the Shadbala's ayana bala. A
    `parallels_json` record crosses the boundary in sections 86 to 88,
    and Node, Python and Dart read `chart.declinations` and
    `chart.parallels`, with parity across all four runners. A
    synastry's `parallels` reads the parallels across two charts, each
    chart's planets and lagna against the partner's
    (`sdk.chart().synastry_parallels`, `SynastryParallelRow`);
    `ChartArea::synastry_with` now answers a `PartnerReading` of the
    aspects and those parallels. They cross in sections 89 and 90, and
    every binding reads `chart.synastryParallels`
    (`synastry_parallels`), Dart's `SynastryRequest` taking
    `parallels`.
  - **Equal distances** (`western-midpoints.md`,
    `midpoints-measured.md`). `sdk.chart().midpoints` finds every planet
    equally distant from two others along the zodiac (Leo, *How to Judge
    a Nativity*, pp. 47–48): within the orb of the axis through their
    midpoint, 0.5° by default (C245), on the shorter arc's midpoint or
    opposite it (C246), Leo's own example standing on the far point. A
    `midpoints_json` record crosses the boundary in sections 96 and 97,
    and Node, Python and Dart read `chart.midpoints`, with parity.
  - **Composite and Davison charts** (`western-composites.md`,
    `composites-measured.md`). `sdk.chart().composite` makes one chart of
    two: each planet at the near midpoint of its two places with the mean
    speed, the midheaven at the near midpoint of the two, and the lagna at
    theirs, turned by 180° when it stands before the midheaven (Townley;
    C247). `Partner::davison` gives the mean birth, its
    longitude the shorter way round (C248). A synastry's `composite` and
    `davison` flags cross in sections 98 to 100, and Node, Python and
    Dart read `chart.synastryComposite` and `chart.synastryDavison`, the
    Davison birth in the shape a chart request takes, with parity.
    `near_midpoint_deg` is now the same either way round to the bit.
  - **Equal distances across two charts** (`western-midpoints.md`,
    decision 9). `sdk.chart().synastry_midpoints` reads each chart's
    pairs against the other chart's planets, both ways, flagging which
    chart the pair is from (`partners_pair`), in the synastry's zodiac. A
    synastry's `midpoints` crosses in sections 101 and 102, and Node,
    Python and Dart read `chart.synastryMidpoints`, with parity.
  - **Antiscia** (`western-antiscia.md`, `antiscia-measured.md`).
    `sdk.chart().antiscia` gives each planet's reflection about the
    solstices and about the equinoxes (Lilly, *Christian Astrology*,
    pp. 90–92), from its tropical longitude, and every pair standing in
    antiscion or contrantiscion, read at the conjunction's orb: Lilly's
    moieties by default, Leo's or a caller's own instead (C244). A planet
    the moieties give no orb is listed as unpaired rather than refused.
    `antiscion_deg` and `contrantiscion_deg` are the two reflections.
    Lilly's p. 181 table is a test, every antiscion to the minute. An
    `antiscia_json` record crosses the boundary in sections 91 to 93,
    and Node, Python and Dart read `chart.antiscia`, Node's orb models
    now one `WesternOrbModel` type and Dart's `AntisciaRequest` taking an
    `OrbModel`, with parity across all four runners.
    A synastry's `antiscia` reads them across two charts
    (`sdk.chart().synastry_antiscia`, a `PartnerReading`'s `antiscia`),
    each planet of the chart against each of the partner's, George V
    against Queen Mary held to a recast. They cross in sections 94 and
    95, and every binding reads `chart.synastryAntiscia`
    (`synastry_antiscia`), Dart's `SynastryRequest` taking `antiscia`.
  - **Western houses** (`western-houses.md`, `western-houses-measured.md`).
    `sdk.chart().western_houses` counts each planet into the houses of
    the request's division, else the profile's
    `houses.module_overrides.western`, else Placidus, the division Leo's
    p. 150 figure is cast in to half a degree at every printed cusp
    (C249), and says whether Leo reads it with the ascendant: up to the
    degree that rose one sidereal hour before the birth, "15° of Oblique
    Ascension" (C250), which never moves its house. A composite now
    carries its cusps, each the near midpoint of the two charts' same
    cusp turned by the midheaven (`Composite::cusps_deg`,
    `Composite::house_of`), and the antiscia read a reflection upon a
    cusp's very degree when asked (`AntisciaRequest::with_cusps`, C251),
    in Lilly's Regiomontanus unless named; a synastry's antiscia refuse
    `cusps` by name. `house_of` moved to `teistro_core::house`. A
    `western_houses_json` record crosses in sections 103 to 107, the
    antiscia and composite sections gaining their cusp columns, and
    Node, Python and Dart read `chart.westernHouses`, `onCusps`,
    `cuspSystem` and a composite's `cuspsDeg`, with parity.
  - **Harmonics** (`western-harmonics.md`). `sdk.chart().harmonic`
    multiplies each planet, the ascendant and the midheaven by a whole
    number from 1 to 360 (John Addey, *Harmonics in Astrology*), counts
    each into its equal house from the harmonic ascendant (C254), and
    lists every pair meeting within the orb, 12° by default (C252),
    with the multiple of the harmonic's aspect it stands at in the chart
    itself. It is read in the chart's own zodiac (C253), so a sidereal
    chart's 9th harmonic is its navamsa, which a test reads back sign for
    sign. Churchill's 9th harmonic reads as Addey read it. A
    `harmonic_json` record crosses in sections 108 to 110, and Node,
    Python and Dart read `chart.harmonic`, with parity.
  - **Returns** (`western-returns.md`). `sdk.chart().returns` answers
    the instants a graha comes back to its own natal longitude: the
    Moon's is the lunar return after Morin (*Astrologia Gallica* XXIII),
    the Sun's the solar, and a retrograde planet's each crossing. It is
    read in the chart's own zodiac (C256), on the settings' centre
    (C257), and erected wherever the caller founds the chart (C258). It
    is the hit list asked for the 0° aspect to the body's own place
    (`HitRequest::returns`), so Node and wasm (`returnsRequest`), Python
    (`returns_request`) and Dart (`HitRequest.returns`) build it with no
    new section. The Sun's return equals the Tajika pravesha to the
    second.
  - **Synastry** (`western-synastry.md`). `sdk.chart().synastry` reads
    the Western aspects between two charts: every planet and lagna of
    one against every planet and lagna of the other, under the aspect
    table's `aspects` and `orbs` (`SynastryRequest`), in the tropical
    zodiac by default or each chart's own (`SynastryZodiac`, C241). The
    lagna stands as a planet in Leo's orbs and has none among Lilly's
    moieties (C242). Leo's George V and Queen Mary (*How to Judge a
    Nativity*, p. 130) are a test. `OrbModel::point_orb_deg` gives the
    orb between any two `NatalPoint`s, and `NatalPoint` is ordered and
    hashable. `synastry-measured.md` reads every pair of the corpus's
    births both ways and sizes C241. It crosses the boundary as a
    `synastry_json` record on the chart request, the partner's birth
    beside the table's fields (`PartnerSynastry::from_json`, refused
    under `synastry`): the SDK founds the partner once and reads every
    chart of the batch against it (`ChartArea::synastry_with`), and
    sections 84 and 85 carry the rows, each side a natal point. Node,
    Python and Dart read them as `chart.synastry`, Dart with a typed
    `Partner`, `SynastryRequest` and `SynastryZodiac`, with parity
    across all four runners.
  - **The outer planets in a chart** (`western-outer-planets.md`,
    `outer-planets-measured.md`). `ChartRequest::with_outer_planets()`
    places Uranus, Neptune and Pluto in `ChartFoundation::outer`, beside
    the nine and in the same request to the ephemeris, and
    `ChartFoundation::graha` finds them. A chart that does not ask is
    unchanged. They are held to the corpus's recording on 55 births.
    The chart layer gains `body_of`, `OUTER`, `OuterPlanets` and
    `Founder::found_with`.
    The transit hit list and the progressed contacts accept the three
    (a natal point among them where the birth placed it), and a
    progressed or directed chart places them whenever its birth did.
    Leo's progressed Moon quincunx Uranus, April 1907 (p. 41), is a test.
    They cross the boundary: `TS_CHART_OUTER` asks for them and section
    81, `outer`, carries them in the grahas' columns, read back as
    `chart.outer` in Node, Python and Dart (`outerPlanets` /
    `outer_planets`), with parity across all four runners. The analytic
    test provider answers the three as well.
  - **The progressed angles, measured** (`progressed-angles-measured.md`,
    C237 sized). Over 54 births to age 80, a method's midheaven stands
    at most 7.54° from Leo's map. `AngleMethod::ALL` lists the methods.
  - **Fixed:** `western-tropical-default` (now version 2) reckons a polar
    day from civil midnight, as it does every other day. Before, no
    chart could be founded inside a polar day under it.
  - **Fixed:** under `CIVIL_MIDNIGHT` the last polar day runs to the
    first real sunrise. The small hours between it and the first real
    day had belonged to no day, so a chart founded there was refused.
  - **Fixed:** an ephemeris cell past the provider's coverage is
    `OUT_OF_RANGE`, as a refused request already was, not `PROVIDER`.

  **Numbers:** none moved; everything here is new. The pass finds the
  Tajika decanate lord equal to Lilly's face on all 36 decans. Over the
  corpus's 55 births, 260 pairs receive each other and 170 of them are
  mixed; 43 planets score by reception, 21 of them peregrine. In Lilly's
  tropical zodiac the five-degree rule moves 75 of the 385 planets, and
  it never places a planet otherwise than "before the cusp only" does.
  41 planets are under the beams.

- **Matching, the ten considerations of the South** (`matching.md`,
  C267 to C282). `porutham(bride, groom, PoruthamRules)` reads
  Kalaprakasika XIII's ten, Dhinam to Vedhai, each a catalogue koota,
  on the chapter's own tables: whether each agrees and what it read,
  how many agree, how many of the chief five, and the p. 76 exception's
  three clauses, which lift Ganam, Rasi, Rajju and Vedhai and say so.
  It is never a verdict: "at least five" is the reader's. The readings
  the page leaves open are knobs with its own as the default: whose
  quarter comes first in a star across two signs (C270),
  Sthree-Dheergham's reach (C272) and the lords' friendship one way
  (C273). `sdk.chart().porutham` reads two charts, `matching_with` now
  answers both systems a chart, and `matching_json` takes `porutham`
  beside `rules`. Sections 113 and 114 carry the ten with `TsDhinamRule`
  and `TsRajju` held to serde, and Node, Python and Dart read
  `chart.porutham`, the five runners agreeing on every value.
- **Jataka Parijata ch. 4** (C319). Seventy-eight rules from Sastri's
  1932 translation: 59 evils to the child, the mother and the father, 28 of
  them with the span the verse gives (a month, two, or the year of death);
  8 antidotes the evils name with Saravali's two Rahu rules; and 11 middle
  and long lives with their `life-class`. Where the translation and the
  printed Sanskrit part (vv. 25, 29), the Sanskrit is followed. **Numbers:**
  none for an existing rule; a consumer asking for every arishta receives
  the new ones.
- **BPHS ch. 9's last evils.** Seven more evils at birth (ch. 9 vv. 12 and
  15 to 20: the Moon joined by a malefic in the ninth, seventh or lagna;
  Scorpio rising with the malefics east and the benefics west; the hemmed
  lagna; the Moon hemmed or waning in the lagna) and one antidote (ch. 10
  v. 6, the Sun in the twelfth with Libra rising). V. 12's ninth house is
  the Sanskrit's, where an English translation reads the eighth.
  **Numbers:** an arishta that held on a Libra-rising chart with the Sun
  in the twelfth is now cancelled there (446 cancellations over the
  corpus, from 433); nothing else moves.
- **BPHS's strength-bound arishta verses.** Four rules ship that waited on
  a strength measure: ch. 9 v. 23's seven weak in the apoklimas, v. 26's
  Moon among malefics aspected by a strong one, and ch. 10 vv. 3 and 4's
  antidotes, a strong Jupiter in the lagna and a strong lagna lord in a
  kendra. **Numbers:** an arishta that held on a chart with a strong
  Jupiter in the lagna or a strong lagna lord in a kendra is now cancelled
  there (350 cancellations over the corpus, from 324); nothing else moves.
- **The rest of Brihat Jataka ch. 6.** Eight more of Varahamihira's
  Balarishta rules ship, read off the 1905 print's page images: v. 1's
  Moon and three malefics holding the kendras, v. 5's afflicted Moon
  without support, v. 6's Moon in the sixth or eighth under malefics'
  aspect, benefics' (a `life-span` of 8 years) or both (4 years), and
  v. 7's three figures of the waning or hemmed Moon. A rule with an
  outcome may now be Brihat Jataka's as well as Saravali's. **Numbers:**
  none; new rules, which a consumer asking for every arishta now
  receives.
- **The lagna's ashtakavarga and the last of ch. 10's spans**
  (`ayurdaya-spans.md`, C318). The ashtakavarga spans gain `lagna`, the
  lagna's years from its own ashtakavarga (Parasara's table, v. 48's
  note), `occupied`, v. 50's span from each graha's bindus in the seven's
  signs, and `called_for`, v. 49's two clauses; `ashtakavarga.occupied`
  chooses the reduced bindus (default) or the raw. Parity compares
  `occupied`. **Numbers:** none; new readings.
- **Balabhadra's reductions of the ashtakavarga years**
  (`ayurdaya-spans.md`, C317). `ashtakavarga.reductions` chooses v. 46's
  (default) or the note's: the greatest of a half or a third only. The
  spans gain `bhinna_solar`, converted by 324 over 365 under the note's 7
  over 27 and by 360 over 365 under 30, which v. 33's Bhinnashtakavarga
  candidate carries as its solar years. **Numbers:** none under the
  defaults.
- **Numerology in every binding** (`numerology.md`, `surface-areas.md`).
  `sdk.numerology.profile(name, date, rules)` in Rust, Node, Python and
  Dart, a tenth area: one entry point, `ts_numerology_profile`, takes
  `{"name", "date", "rules"}` and answers the profile as canonical JSON,
  which each binding parses into its own frozen types. The date is a
  civil date in every binding (`{ year, month, day }`, `datetime.date`,
  `BirthDate`), never an instant, and one the calendar does not have is
  refused as `numerology.date`. A word's letters cross as
  `{ letter, value }` records. The five parity runners agree on Henry
  Elder and on John Wanamaker under every baseline reading. **Numbers:**
  none move.
- **Remedies, step 1: functional nature** (`remedies.md`, C329 to C333).
  A new crate, `teistro-remedies`, re-exported as `teistro::remedies`,
  reads what a lagna's lordships make of the seven grahas after *Laghu
  Parashari* vv. 6–25 and BPHS ch. 13: every clause with its verse (a
  trikona lord, a lord of 3, 6 or 11, an 8th lord voided for the
  lagnesha or a luminary, a kendra lord losing its natural nature, a
  2nd or 12th lord by association, a yogakaraka, a maraka, the
  badhakesha), and the summary nature by the text's precedence. The
  baseline engine's reading, the lords of 6, 8 and 12 bad, is
  `Scheme::Baseline`. **Numbers:** none move; a new module.
- **Remedies, step 2: graha-śānti** (`remedies.md`, C343 to C347).
  `teistro::remedies::shanti(graha, rules)` gives each graha's image,
  ṛk, japa in thousands, samidh, food and dakṣiṇā from BPHS ch. 84
  read beside *Yājñavalkya* I.295–307, the gem *Jataka Parijata* II.21
  gives it, and its substance and direction from *Brihat Jataka* II.12
  and II.5. Each value is the verse word: Mars's japa is 10 and
  Saturn's 23, Ketu's fee a goat, and Ketu has no direction and the
  nodes no substance. Rahu's ṛk, the one cell the two texts part on,
  is `RikSource`. **Numbers:** none move; a new table.
- **Prashna, step 1: the kernel** (`prashna.md`, C335 to C342).
  `teistro::prashna::read(sky, question, rules)` reads a query chart as
  *Shatpanchashika* prints it: the verdict's clauses with I.4's three
  outcomes (never a score), whether the matter stays or changes
  (II.1–2), when (II.14–15 by default, V.5 and II.17 by name, the
  baseline engine's lagna-modality rule as `BASELINE`), and whom an
  unspoken question is about (VII.7–8, or the Moon's house). **Numbers:**
  none move; a new module.
- **Prashna, step 2: the Tajika links** (`prashna.md`). A question about
  a house now carries `links`: the sixteen Tajika yogas between the
  lagna lord and that house's lord, judged by `crates/tajika` with the
  query chart's retrogression and combustion (`Placed::combust` is new).
  The Prashna Tantra's nakta example (vv. 18–19) passes as printed.
  **Numbers:** none move.
- **The Moon's Tajika weaknesses** (`prashna.md`, C352).
  `teistro::tajika::moon_weakness(sky, rules)` reports each clause of
  Tajika Nilakanthi's Samjna Tantra vv. 73–74 that holds for the Moon,
  read from the 1893 print's page images, and `shunya_marga(graha, sky)`
  says whether a graha travels the empty road of vv. 55–56. Both come
  "at birth or in a query", so a prashna now carries `moon`.
  `KshinaRule` gives the gloss's span of the waning Moon and the one it
  quotes as "some say". **Numbers:** none move.
- **Prashna, step 3: the baseline's readings** (`prashna.md`, C337,
  C339, C340). `PrashnaRules::baseline()` now reaches every one:
  `ScoreRule::Baseline` (the points and their factors, beside the
  clauses), `MookRule::Baseline` (the topic by kendra and trikona) and
  `number_sign` for a querent's 1–108 (`Question::number`). Each is
  transcribed as the engine runs: five dignity factors it names but never
  sets are left out. `Question::about(house)` is new. **Numbers:** none
  under the defaults.
- **Prashna through the façade** (`prashna.md` step 4).
  `sdk.chart().prashna(&document, &PrashnaRequest)` reads the chart cast
  for the moment of the question, and `prashna_sky` says what it read.
  A document without its Shadbala is refused, naming `shadbala`, and a
  refusal of the question is named under `prashna.question`.
  `PrashnaRequest::from_json` reads the record a binding will send.
  **Numbers:** none move.
- **Remedies: the ishṭa-devatā** (`remedies.md` step 4, C354 to C356).
  `teistro::remedies::ishta_devata(karakamsha, signs, rules)` reads BPHS
  (1923) ch. 9 vv. 70–76: each graha in the 12th sign from the
  kārakāṁśa with the deity its verse names and whether Ketu shares the
  sign, and Saturn or Venus there in a malefic's sign as a devotee of
  minor deities. The prints exchange vv. 70–71's fruits; the recension's
  pairing is the default and the prints' *ravi-bhakti* a knob.
  `baseline_ishta_devata(moon)` gives the baseline's Moon-sign table.
  `sdk.chart().ishta_devata(&document, rules)` reads the 12th in the rasi
  chart and the navāṁśa both, from the chart's own kārakāṁśa.
  `House::VYAYA` is new. **Numbers:** none move.
- **Remedies through the façade** (`remedies.md`).
  `sdk.chart().remedies(&document, &RemedyRequest)` reads every step off
  one chart: the functional natures, the subjects, each subject's
  graha-śānti and the ishṭa-devatā. With `at`, the Vimśottarī daśā
  running then names subjects and brings its antardaśā's printed śānti.
  A document without that daśā is refused by `dashas`.
  `RemedyRequest::from_json` reads the record a binding will send.
  **Numbers:** none move.
- **Remedies in every binding** (`remedies.md`). A chart request's
  `remedies` record (`{at, rules}`) reads every chart's remedies, and
  asks for the Vimśottarī daśā itself when `at` is given. The C ABI gains
  `remedies_json` on `ts_chart_request` and section 121 `remedies`,
  canonical JSON with one answer a chart. Node answers `chart.remedies`
  with catalogue keys in full, Python with frozen dataclasses over
  catalogue members, and Dart with final classes over its own enums. Its
  deities are `IshtaDeity` in Node and Dart, because the catalogue's
  `Deity` is the nakshatras' own. A refusal names the field under
  `remedies`, and Dart refuses a non-finite `at` before it is sent. The
  five parity runners print every nature, subject, śānti and devotion,
  and they agree. **Numbers:** none move.
- **Rashifal, the kernel** (`rashifal.md` step 1, C358 to C361). A new
  crate, `teistro-rashifal`. `rashifal(transits, events, rules)` reads
  one period's snapshot and events for each of the twelve signs. Each
  sign gets Phaladeepika ch. 26's gochar from it, Saturn's house with its
  Sade Sati phase and C149's spells, and every event's house from it
  with whether v. 2 calls that house good. `reference_day(days)` is the
  middle day a period is read at. `baseline::baseline_score` reproduces
  the baseline engine's 0–100 score, eight areas, five key influences
  and lucky elements, `BASELINE` and unsourced. `teistro_gochar::good_house`
  is new. **Numbers:** none move; a new module.
- **Rashifal, measured** (`rashifal.md` step 3, C361).
  `rashifal-measured.md`, under `check-rashifal`, reads every day from
  July 2026 to June 2027 at Kathmandu for all twelve signs and counts
  what each of the baseline engine's choices moves: its vedha tables, its
  06:00 clock, the events its scan cannot report, and the day its
  panchanga is taken from. `teistro::rashifal::baseline::baseline_gochar`
  re-judges a reading by the baseline's own tables, `BASELINE`, so its
  score can be read over its own verdicts. **Numbers:** a new page.
- **Rashifal through the façade** (`rashifal.md` step 2, C358 to C360).
  `sdk.chart().rashifal(&RashifalRequest)` reads a period of civil days at
  a place for each of the twelve signs. The sky is read at sunrise on the
  middle day, or at a clock time when asked (`Snapshot::Clock`, the
  baseline engine's 06:00). Every ingress and station of every graha but
  the Moon is found exactly, the nodes included, from local midnight of
  the first day to local midnight after the last. The answer carries
  each graha's motion and the reference day's tithi, yoga and muhurta
  yogas, so `RashifalPeriod::baseline_score` needs nothing more.
  `rashifal_many` reads many periods under one founder. A last day before
  the first is refused naming `last`, a clock off the clock naming
  `snapshot`, a graha asked twice naming `events`. **Numbers:** none move.
- **Rashifal in every binding** (`rashifal.md` step 4). `ts_rashifal`
  takes a batch of periods as JSON (`RashifalBatch::from_json`), with an
  optional baseline period, and answers each period's reading with the
  baseline engine's twelve scores beside it when asked
  (`ChartArea::rashifal_answers`). Node's `chart.rashifal` and
  `rashifalMany`, Python's `chart.rashifal` and `rashifal_many`, and
  Dart's `chart.rashifal` and `rashifalMany` read it into each language's
  own types, with catalogue members in full. A refusal names the period
  it came from, as `rashifal.periods[i].last`. The gochar types now
  serialise camelCase, as every other answer does; nothing read their
  JSON before. The five parity runners print each period's days, limbs
  and transits, and each sign's verdicts, Saturn, events and baseline
  score, and they agree. **Numbers:** none move.
- **The ishṭa-devatā from the amātya** (`remedies.md` step 4, C357).
  BPHS (1923) ch. 9 vv. 76–79 read the same from the amātyakāraka, the
  graha next below the ātmakāraka in degrees.
  `teistro::remedies::amatya_devata(from, amatya, lagna, signs, rules)`
  reads the 12th from `from` as the kārakāṁśa's, with every natural
  malefic there in a malefic's sign a devotee of minor deities (v. 78),
  and the amātya's house from the lagna with each graha joined to it and
  its devotion (v. 79). `IshtaDevatas` gains `amatya`, counted from the
  amātya's navāṁśa in both charts, and section 121 and every binding
  carry it; the parity runners print it. **Numbers:** none move; section
  121's content gains the field, so its hash changes.
- **Prashna in every binding** (`prashna.md` step 4). A chart request's
  `prashna` record (`{question: {house, number}, rules}`) reads every
  chart of a batch as the chart of its question's moment, and asks for the
  Shadbala it weighs. The C ABI gains `prashna_json` on
  `ts_chart_request` and section 120 `prashna`, canonical JSON with one
  reading a chart. Node answers `chart.prashna` with catalogue keys in
  full; Python gives frozen dataclasses over catalogue members; Dart gives
  final classes over its own enums. The Tajika links read as a year's
  matter does, with the states they were judged on. The parity runners now
  print the same matter through one shared function, the varsha's and the
  prashna's alike, and all five agree. **Numbers:** none move.
- **Remedies: the antardaśā śāntis** (`remedies.md`, C348 to C350).
  `teistro::remedies::dasha_shanti(md, ad)` gives what BPHS chs. 37–45
  (the 1923 print) prescribe for each of the 81 antardaśās: the verses,
  the page, the condition as the predicate the verse states, and the
  rites keyed by the verse's words. Venus/Moon and Venus/Mars carry no
  rite because none is printed. Jupiter/Moon's condition differs between
  the 1899 and 1923 prints and stays open. **Numbers:** none move; a new
  table.
- **What each shipped file is made of, and who built it**
  (`06-cicd/03-release-process.md`, Provenance). Every shared library and
  Node addon is built through `cargo auditable` and carries its crates in
  a `.dep-v0` section, which `package` reads back. Every artefact has a
  CycloneDX bill of materials from `cargo tree` for its own package and
  target, with the lock file's checksums. The bills sit inside the C
  bundle, the npm packages and the wasm package, are attached to the
  release and are listed in `checksums.txt`. The release attests every
  file's build provenance. npm and PyPI publish by the runner's OIDC token
  (trusted publishing, PEP 740 attestations); the PyPI step used
  `twine upload`, which exchanges no token and would have failed at the
  first release. **Numbers:** none move.
- **A Python wheel per platform** (`bindings/python/README.md`). Each
  release builds a `py3-none-<platform>` wheel per row of the platform
  table, written by `cargo xtask package stage` from the library that
  platform built (its digest checked first) and carrying it in
  `teistro/_lib/`, which `Teistro.open()` already read. pip picks the
  host's own, so `pip install teistro` needs no second step; where no
  wheel fits, the source distribution and `teistro-install` stand as
  before. A Linux wheel is tagged with the glibc floor and a macOS one
  with the minimum its library's load commands name, and `check-package`
  installs the host's wheel into a fresh environment and runs the consumer
  program. **Numbers:** none move.
- **Rectification's kernel, with the purifier** (`03-design/rectification.md`
  step 3). `crates/rectification` narrows a birth window to the runs the
  purifier of BPHS ch. 2 vv. 67–78 leaves standing. A human lagna must
  stand in a trine of the pranapada, Gulika or the Moon, with v. 76's
  extension for Gulika. Each run is cut where a clause changes, the edge
  pinned to a hundredth of a second, and reports every clause with its
  verses. The verse's pranapada, the reading that reproduces the gloss's
  printed 3s 4°, and the SDK point are knobs, as are Gulika's end or
  start of Saturn's eighth, the species, and bar or weight. The gloss's
  figures are tests: 25 signs and 4° for 6;17 ghatis, Gulika at 16;37
  ghatis. It reads no ephemeris; a caller's `Sky` gives the lagna, the
  Sun, the Moon, the day and the ishtakaal. `sdk.chart().rectify` judges
  over the context's own chart: every clause reads back as the chart
  founded at that instant reads it. The pranapada counts the chart's
  ishtakaal under its ghati reckoning (thirty ghatis of daylight by
  default), not clock hours from sunrise. **Numbers:** none move.
- **A Java binding, begun** (`03-design/java-binding.md` steps 1 and
  2). `cargo xtask gen ffi` writes the Java layer from the description
  into `bindings/java/generated`: every enum with its id, key and, for
  a catalogue kind, `UNKNOWN`; `TeistroException`; and `Native`, the
  raw FFM layer, with each struct's layout and padding, a handle per
  field and a method handle per entry point. The hand-written layer opens
  the library under the three build rules every loader applies and makes
  a context that reads its profile, settings, hash and keys, with each
  refusal carrying the library's record. Every struct a binding shows is
  a record that checks what its C struct cannot hold, naming the field
  as the caller wrote it; every brand is a record that checks its range;
  the calendar, time, keys, frame and intl areas answer through
  generated calls, each under the context's lock; and a result blob is
  decoded by a generated class whose columns read a row at a time,
  every offset checked, so `positions` and `intl().render` answer typed. `cargo xtask check-java`
  compiles both at release 22 with every lint an error and runs the
  tests against the real library, and verify runs it on Java 25. A
  founded chart answers every reading the other bindings do, as typed
  records. Beside the chart are the almanac, matching, numerology,
  rashifal and the engine's own functions. `check-parity` holds Java's
  runner to Node's on every value the other runners print, and
  `gen intl` writes Java's typed messages and entity forms, which
  `intl().messages()` reads. The shared examples run in Java too and
  print what the other bindings' print, the provider example among
  them: an `EphemerisProvider` written in Java answers the SDK through
  FFM upcalls, and what it throws reaches the caller as itself.
- **Typed requests in Java** (`03-design/java-binding.md` §4.1).
  `com.teispace.teistro.request` holds every record entry point's
  request, generated from the façade's own JSON Schema of it: an object
  is a record with a builder where a field is optional, a closed set of
  keys an enum (the boundary's own where the keys are the same), and
  serde's unions sealed interfaces. Each checks a required field, a
  whole number's width and a member's key as it is made or read, naming
  the field, and writes itself as the JSON the SDK reads, a null field
  left out; `Json.write` takes one directly and `Requests.read` reads any
  entry point's request by its name. The agent server's example requests
  moved into `crates/sdk/tests/requests.json`, which the Java tests read
  into their types and back. Four request types took names of their own
  (`GrahaClass`, `YearsRectification`, `SahamFriendship`, `RateSpan`)
  so none reads like an unrelated type. `ChartOptions` takes them: each
  reading's setter takes its request type (`kp(KpRequest)`), and
  `reading(field, request)` still takes any reading as a map or JSON.
  The synastry request is named `PartnerSynastry`, and a varsha's annual
  dashas are typed as `DashaSystem` members in every schema. The areas
  take them too: naam milan's `NaamRules`, numerology's
  `NumerologyRules`, the rashifal's `Snapshot` and the almanac's
  `MuhurtaRequest` and `FestivalRequest`, in place of maps. **Numbers:**
  none move.
- **The Java package, for Maven Central** (`03-design/java-binding.md`
  steps 7 to 9). `cargo xtask package stage` writes Maven's repository
  layout: a jar carrying every platform's library, a classifier jar per
  platform, the sources and javadoc jars and the POM, each with its
  checksums, the same bytes from two stagings of one commit. The loader
  takes the jar's own library for the host, caches it where only its
  owner may write and checks its hash on every load. `check-package`
  installs it on the module path and through Maven, and refuses a
  tampered cache and a wrong checksum. `cargo xtask publish maven` signs,
  bundles and uploads. The Teimeris adapter has a Java package of its
  own, with the engine's façade generated for Java.
- **Rectification's reports beside the purifier** (`03-design/rectification.md`
  steps 4 and 5, X10 to X19). `sdk.chart().conception` reads the
  pranapada's house, the conception instant BPHS counts back to with its
  lagna judged, and the birth Moon *Brihat Jataka* IV.21 foretells from
  it, with Jha's two worked examples as tests. `sdk.chart().circumstance`
  reads what *Brihat Jataka* ch. V says the birth moment shows (the
  father away, the presentation, the lamp, the women attending), each
  weighed against the facts a family gives. Both report and weigh; none
  bars.
- **The baseline engine's rectification, reproduced**
  (`03-design/rectification.md` step 6, X20 to X26).
  `sdk.chart().rectify_baseline` ranks the minutes around a reported time
  by a prior on the report and the tattva of the child's sex, and by how
  well each candidate's Vimshottari periods fit dated life events, on a
  grid refined three times; it answers the intervals carrying a chosen
  share of the posterior, the mode, the likeliest candidates and whether
  each held-out event is supported. Rank 2 and unsourced, a call of its
  own beside the verses' `rectify`. Run beside the baseline engine on
  shared cases, it answers the same intervals to a second.
- **Rectification in every binding** (`03-design/rectification.md`
  step 8). A chart request's `rectification` record reads each chart as
  a birth time to rectify, around its own instant and place on the
  request's clock: `purify` (the purifier over minutes either side),
  `conception`, `circumstance` (with the family's facts) and `baseline`
  (the baseline engine's cascade, its `dasha` naming only what it
  changes). Node, Python, Dart and Java answer `chart.rectification`,
  catalogue keys in full and each member none unless asked; every runner
  prints the same values. The baseline's stage notes now name their own
  fields in camelCase (`admittedMinutes`, `uncertaintyMinutes`,
  `eventKind`), as the rest of the answer does.
- **The Shiva Svarodaya's nadi and tattva** (`03-design/rectification.md`
  step 7, X12). `sdk.chart().svarodaya` reads them at an instant and
  `svarodaya_runs` over a window: the nadi the tithi at sunrise starts,
  its turn of two and a half ghatis, and the tattva flowing in it in the
  order air, fire, earth, water, with ether at the junction, at the
  verse's palas, read in the 1899 Sanskrit where Rama Prasad's English
  mistranslates two verses. The rectification record's `svarodaya`
  member asks for both around a chart, in every binding. A report, never
  a bar: no verse reads either at a birth.
- **The research kernel** (`03-design/research.md` step 2).
  `teistro-research` permutes a study's labels over a chart-by-predicate
  matrix, within strata when the design has them, and answers each
  predicate's permutation p-value `(b + 1)/(m + 1)` with its
  Clopper–Pearson interval, the exact hypergeometric p where it applies,
  the family's max-T, Holm, Bonferroni, BH and BY, and the effect sizes
  with their intervals. Unreadable and unstable charts leave a
  predicate's denominator and are counted apart. The generator and the
  shuffle are written in the crate and versioned (`research/shuffle/1`),
  so a request gives the same bits at any thread count. `ambient-input`
  now refuses the process's randomness. `teistro_core::math` gains
  `ln_gamma` and `erfc`. Two more nulls read the same engine: `timed`
  shuffles events among lives (each subject read at every subject's event,
  pairings that would put an event before a birth refused or drawn around),
  and `replicated` reads a sample against its own recombined replicates,
  the share each predicate is expected at and its rank among them. Every
  predicate is named, and the names answer with it. **Numbers:** none
  move.
- **`sdk.research()`** (`03-design/research.md` steps 3 to 5): the
  studies over a batch of births. `counts` and `compare` read every rule
  of a set on every chart, a place at a time, into the kernel's matrix;
  a birth with a time uncertainty is read at both edges and a rule that
  changes there is unstable, never decided. `timed` reads when a dasha's
  periods deliver each rule at the subjects' events, against events
  shuffled by date or by age, and `expected` reads a sample against its
  own recombined population. Each answer's input hash is the study's
  pre-registration, and the thread count is not in it.
- **Research in every binding** (`03-design/research.md` step 6).
  `ts_research` takes one record naming the study and answers the
  envelope, so Node, Python, Dart and Java carry `research.counts`,
  `compare`, `expected` and `timed` with the study's input hash, and
  every runner agrees value for value. A seed may be sent as a decimal
  string. A row's `observed` is absent where the statistic is unbounded,
  a sample beyond replicates that all agree, rather than the largest
  finite number. **Numbers:** a recombined study whose replicates share
  one value reads them with no spread, where the last bit of their mean
  had read as one.
- **Research, measured** (`03-design/research-measured.md`, held by
  `check-research`): each correction's error rate on null labellings,
  the exact p against the permutation p's interval, a planted effect,
  the Gauquelin artefact against the recombined control, and null event
  studies under each shuffle.
- **A timed study names its shuffle** (`03-design/research.md` step 7,
  C362 to C365). `EventStudy::new` takes the `EventShuffle`, and the
  record and every binding require it, where it had defaulted to the
  date shuffle that moves the age a dasha reads. **Numbers:** a refusal
  of too few permutations hints the fewest its own check accepts, where
  for some alphas and families it had named a count the check refused.
- **Every record refuses a key given twice.** The `rules` and
  `interpret` records were read by plain serde, which keeps the last of
  two duplicate keys and names no field; both are parsed strictly now,
  as every other record is, and so is each MCP message: a key given
  twice is `-32602` inside `params` and `-32600` in the envelope, naming
  its path. `FoundRequest::DESCRIPTION` names `theme`,
  and a test holds it to every section and record a chart request
  carries. A modern MCP request missing its revision or its client's
  capabilities is `-32602` naming the field, and every modern result
  names the server. **Numbers:** none move.
- **Packs and a program's own tools in the agent server.**
  `teistro-mcp --pack PATH` and `Server::with_pack` load a pack into
  every context, verified at start and listed by `settings.describe`;
  `Server::with_tool` serves a program's own tools beside the records,
  refusing a name the SDK holds or a namespace it lists under. Every
  answer stamped through a context, and every interpreted chart, now
  names the packs loaded in `provenance.packs`, which was declared and
  never filled. **Numbers:** none move.
- **The agent server in the release.** Every platform's release assets
  carry `teistro-mcp-{version}-{platform}.tar.gz`, built through
  cargo-auditable, held to the row's glibc floor, digested, attested and
  checked by unpacking it and running a session under each revision.
  `npx -y @teistro/mcp` runs it through npm: a launcher over one
  `@teistro/mcp-<platform>` package a platform, published with the SDK's.
  The release lists it in the MCP Registry as `io.github.teispace/teistro`
  (`crates/mcp/server.json`), whose description is now the server's own,
  and carries `teistro-mcp-{version}.mcpb`, which Claude Desktop installs
  on macOS and Windows. The site's guide to it shows calls a test makes.
- **Registered dasha systems and layouts by key, in a chart request.**
  `FoundRequest` reads a key no catalogue has and
  `FoundRequest::resolved` reads it through a context's registries, so
  `ts_chart_found`, every binding's chart request and the agent server's
  `chart.found` reach a consumer's own system or layout by its key, bare
  or full, refused by its place when nobody registered it. The
  registration readers moved into the façade
  (`teistro::registrations`); the agent server registers through
  `Server::with_layout`, `Server::with_dasha_system`, `--layouts` and
  `--dashas`, and `settings.describe` lists them. **Numbers:** none move.
- **The 2026-07-28 revision's remaining rules.** `server/discover`
  names its revision like every request; a null id, or one that is
  neither a string nor an integer, is `-32600`; `subscriptions/listen`
  is acknowledged with an empty filter and closed gracefully; HTTP
  decodes a Base64 `Mcp-Name` and holds each peer to `--http-rate`
  messages a second (`429`); a plugin operation the tool-name rule
  refuses is reached through `engine.call` only; `serverInfo` carries a
  description and website, and the lists' cache lifetime is an hour
  once a plugin is loaded. **Numbers:** none move.
- **Streamable HTTP.** `teistro-mcp --http ADDRESS` serves the
  2026-07-28 revision statelessly at `/mcp`: the revision, method and
  name headers are checked against the body, a browser origin must be a
  loopback one or named by `--allow-origin`, a call carrying a
  `progressToken` answers as an event stream, and closing the
  connection cancels its call. Each of `--http-workers` threads keeps a
  server of its own; `teistro_mcp::http::serve` does the same for an
  embedding program. **Numbers:** none move.
- **Cancellation and progress.** `teistro-mcp` reads stdin on its own
  thread, so `notifications/cancelled` stops a running call at its next
  engine request and the call is not answered; a call carrying a
  `progressToken` hears `notifications/progress`. `Server::interrupt`
  and `Server::with_notify` do the same for an embedding program, and
  `ContextBuilder::wrapping` lays a provider of the caller's own over
  whichever one a context's chain opens. **Numbers:** none move.
- **Limits.** `teistro-mcp` bounds a message's bytes, any array's
  members and the days a record's ranges span, and refuses a request
  past one as `LIMIT` naming the field, the bound and the option moving
  it (`--max-message-bytes`, `--max-items`, `--max-days`, each taking
  `none`); `Server::with_limits` sets them for a program embedding the
  server, and `Server::handle_bytes` reads a message as a transport's
  bytes. **Numbers:** none move.
- **Resources, completions and prompts.** `teistro-mcp` serves the
  catalogue a kind at a time, the shipped profiles, the settings and
  document schemas and each tool's schemas as resources, completes a
  template's or a prompt's argument from the table that holds it, and
  offers `birth-chart`, `day-panchanga` and `match` as prompts that
  write a checked call from a date, a time, a zone and a place.
  `FoundRequest::sections` names a chart request's section flags.
  **Numbers:** none move.
- **Typed tool schemas.** Every `teistro-mcp` record tool states its
  record's JSON Schema 2020-12 as `inputSchema` and its envelope as
  `outputSchema`, derived from the reader's and answer's types through a
  new `schema` feature on `teistro` (and on `teistro-western`,
  `teistro-kp`, `teistro-rules` and `teistro-interpret`). The list is
  lean by default, each record a request carries by name answered by a
  new `schema.describe` tool; `--schemas full` lists everything inline.
  `CivilTime`'s schema no longer requires `nanos`, which its reader
  never did. **Numbers:** none move.
- **The engine passthrough, and one adapter loader.** The port's
  `load::Adapter` (feature `load`, native only) opens an adapter, and
  every provider it binds keeps the library loaded
  (`VtableProvider::keeping`); `ts_provider_load` now calls it.
  `ProviderVtable::EMPTY` is the zeroed vtable a loader hands `open`.
  `EngineCall` and `ManifestRequest` read the passthrough from JSON, and
  `engine.call` and `engine.manifest` are records, sealed with the
  engine named. `teistro-mcp --plugin PATH [--plugin-config JSON]`
  loads an engine ahead of `--ephemeris` and lists each of its own
  operations as a tool, `engine.<name>`. `crates/test-adapter` is the
  analytic test provider as a loadable library, so every push loads a
  real adapter. **Numbers:** none move.
- **Time and calendar records, and their tools.** `ResolveRequest`,
  `CivilRequest`, `ScaleRequest` and `CalendarRequest` read a civil time
  in a zone, an instant on a zone's clock, an instant between scales and
  a date for another calendar from JSON; the agent server answers them
  as `time.resolve`, `time.civil`, `time.convert` and
  `calendar.convert`. `Scale` and `Conversion` serialise. **Numbers:**
  none move.
- **A range of days read from JSON, and `almanac.days`.**
  `DaysRequest::from_json` reads a range of days, the place and clock,
  a `muhurta` search, a `festivals` reckoning and the section flags.
  `AlmanacAnswer::sections` writes every section asked beside the days
  as a binding holds it, sealed over what it writes; the C boundary and
  the agent server's `almanac.days` share it. A strict reader at the
  empty root now names a missing field by its key. **Numbers:** none
  move.
- **A chart request read from JSON, and `chart.found`**
  (`03-design/mcp-server.md` step 2). `teistro::FoundRequest::from_json`
  reads a whole chart request: the births, the place and clock, the
  catalogue keys, a `true` flag for each section and each record by the
  name every binding writes. `ChartRecords::read` is the one table of
  those names and their readers, and the C boundary reads its fields
  through it. The agent server's `chart.found` takes the record and
  answers the chart documents as `charts` with a row a chart of each
  table. `Composed` serialises, with the annual charts and the
  progressions it carries. A KP refusal of a chart's ayanamsha now hints
  the record's `anyAyanamsha` as well as the Rust call. **Numbers:**
  none move.
- **`sdk.chart().compose`** (`03-design/mcp-server.md` step 2). A chart
  request with its records (`ChartRecords`) is composed in one call
  answering every section the records ask for (`Composed`), where the C
  boundary had composed the sections itself, the annual charts and the
  Western tables included. The boundary now encodes what the façade
  answers. **Numbers:** none move; the blob is byte for
  byte the same.
- **Pancha Pakshi and rashifal answer with their provenance.**
  `ts_pakshi` and `ts_rashifal` now send `{value, provenance}` across
  the boundary, as `ts_research` does. Before, they sent the value alone,
  so a binding could not quote what had sealed its request. In every
  binding, `almanac.pakshi` and `chart.rashifalMany` answer the envelope
  (`value` and `provenance`, as an almanac's years do), and
  `chart.rashifal` answers its period with the provenance beside it. Each
  parity runner prints both input hashes, and they agree. **Numbers:**
  none move; the answers' shape changes.
- **`teistro-mcp`, the SDK as tools an agent calls**
  (`03-design/mcp-server.md` step 1). This is a Model Context Protocol
  server over stdio. It speaks the stateless 2026-07-28 revision and,
  after `initialize`, the 2025-11-25 handshake. Its tools are research,
  Pancha Pakshi, rashifal, numerology and naam milan, each the record its
  binding already sends. Every answer is the provenance envelope, and
  `settings.describe` answers the profiles and the settings patch's JSON
  Schema. A refusal is a tool error naming the field to fix. The
  ephemeris is chosen on the command line, never by an argument.
  `teistro::records` lists the façade's record entry points once, for the
  server and any other caller. **Numbers:** none move.
- **Pancha Pakshi** (`03-design/pakshi.md` steps 1 and 2).
  `teistro-pakshi` reads the five birds' activities by yama as one rule
  held to every cell of the printed tables, with the sub-periods, the
  death birds, the relations and the native's bird from the birth star.
  `sdk.almanac().pakshi_days(first, last, place, offset, native, &rules)`
  reads a range over the almanac's sunrise, sunset and tithi, a native
  named by its bird or by birth star and paksha, and
  `sdk.chart().pakshi_native(document, rule)` a chart's native. `ts_pakshi`
  carries it to Node, Python, Dart and Java as `almanac.pakshi`, and
  every runner agrees value for value. A bird's own sub-period is
  reported as `OWN`, which no source calls a friend. **Numbers:** none
  move.
- **Lal Kitab in every binding** (`03-design/lalkitab.md` steps 2 and
  3). `sdk.chart().lalkitab(document, &request)` reads a chart's teva,
  its 35-year cycle and, for a named year, its ruler, thirds and annual
  teva from a varshphal list the reader supplies. The `lalkitab` request
  and section cross to Node, Python, Dart and Java, each with its own
  types, and every runner agrees value for value. A cycle's planet takes
  the full key or the bare one. **Numbers:** none move.
- **The Lal Kitab kernel** (`03-design/lalkitab.md` step 1).
  `teistro-lalkitab` reads the 1952 edition's computable parts, each table
  cited to its page and written as the book's rule where it states one: a
  teva as whole-sign houses from the lagna, each planet's dignities (the
  exaltations read off the catalogue's signs, debilitation the seventh
  from them), its owners and directed regard, sleep and waking, kayam,
  the forward aspects and the yog drishti rule, masnui pairs, the nine
  debts and the ancestors' first state, the teva's flags, and the
  35-year cycle from the general start or a reader's. The annual list is
  in copyright, so a reader supplies it and the crate checks it, each row
  a permutation and each twelve-year block a Latin square. **Numbers:**
  none move.
- **Python request knobs are `Literal`s.** A rectification, prashna,
  remedies or dasha-definition knob that took a `str` takes its members,
  so mypy refuses a misspelt one before the boundary does.
- **`SIZES.md`** (`03-design/generated-pages.md` §1). What every shipped
  artefact weighs, raw and gzipped, recorded from the verify run that
  built it: each platform's library, C bundle, Node addon, wheel and jar,
  each wasm module and its glue, and every bundle. Verify fails when a
  run moves any figure more than 2% from the record or leaves one out.
  The wasm budgets moved into the record from `bindings/wasm/size.json`,
  with a history row for each move in place of the prose log.
  **Numbers:** none move.
- **JSON is parsed once** (`03-design/wasm-profiles.md` step 4).
  `teistro_core::strict` parses text into a value and reads every type
  from it, so each request type has one deserialiser rather than one per
  input, which made both wasm modules smaller by the same amount of code.
  `strict::parse` refuses a key given twice in one object, naming its
  path: before, a key given twice in a settings patch was refused by
  serde, and in a record read by `strict::read` the last one silently
  won. A settings refusal now names the field and no longer the line and
  column. **Numbers:** none move; a parsed number keeps its bits.
- **`@teistro/sdk-wasm/panchanga`** (`03-design/wasm-profiles.md` step
  3). The wasm package ships a second module beside the full one, built
  with the calendars, the almanac and the muhurta search and without the
  chart area, under its own subpath. It is the package's own layer and
  types over its own loaders, written by `check-wasm`'s staging from the
  package's files, so nothing is kept twice. A bundle that imports only
  the subpath ships only that module, about half the full one. Its
  calendars, almanac and muhurta answers equal the full module's to the
  bit, and a chart is refused as `CAPABILITY` naming `chart`;
  `check-wasm` holds both, holds each bundler to shipping the module its
  entry names, and holds the profile's module to a budget of its own in
  `bindings/wasm/size.json`. fast-check lints the profile for wasm32.
  **Numbers:** none move.
- **Module families** (`03-design/wasm-profiles.md` step 2). KP,
  muhurta, numerology, prashna, rashifal, remedies, SVG, Tajika and
  Western are each an optional crate of `teistro` behind a feature of the
  same name, forwarded by `teistro-ffi` and the wasm crate. Each of them
  but muhurta and numerology requires `chart`, the chart area itself:
  `ChartArea`, interpretation, matching and the rules, dasha, strength,
  gochar, Hellenistic and document crates. So a build without any family
  answers the calendars, the almanac, positions and intl, and refuses
  `ts_chart_found`, `ts_chart_layout_row` and `ts_naam_milan`. `full` names
  them all and is the default, so every existing build is unchanged. A
  Rust consumer who leaves a family out loses its methods and
  re-exports. At the C boundary every entry point stays: a record of a
  left-out family is refused as `CAPABILITY`, naming the record and the
  family, with a hint to build `full`. The chart blob keeps one schema,
  because a left-out family writes its sections with no rows
  (`Writer::empty`). fast-check builds the boundary and the wasm module
  with no family. A lint, `families-are-forwarded`, holds the three
  manifests to the façade's set. **Numbers:** none move.
- **The catalogue tree-shakes** (`07-roadmap/00-roadmap.md`, Track A
  item 5). The generated tables of `catalogue.js` are marked
  `/* @__PURE__ */`, so a bundle that imports one member keeps only that
  member. Bundling one member of `/catalogue` took 38 to 68 kB with
  esbuild, Vite and webpack before, and 278 to 288 bytes after. The three
  bundlers are pinned in `bindings/wasm/bundlers`, and `check-wasm` bundles
  the installed wasm package with each. That bundle must ship no `.wasm`
  and weigh at most 1 kB; the package's entry must ship the module.
  Bundling the entry also got some 40 kB smaller. **Numbers:** none move.
- **Remedies, step 3: whom a remedy is for** (`remedies.md`, C351).
  `teistro::remedies::subjects(sky, functional)` answers each graha with
  every reason that makes it a subject: the running daśā lords,
  debility, combustion, a place in 6, 8 or 12, a functional malefic, a
  maraka or the badhakesha. It ranks none of them. The running
  antardaśā's printed śānti comes with each of its conditions judged by
  `holds`, or left open (`None`) where the verse does not state a
  predicate. **Numbers:** none move.
- **musl ships** (`06-cicd/02-build-matrix.md`). `linux-x64-musl` and
  `linux-arm64-musl` are rows of the platform table, each built, tested
  and packaged in Alpine on the Linux runner of its architecture
  (`xtask/alpine.sh`): its library, its C bundle,
  `@teistro/sdk-linux-<cpu>-musl`, which `@teistro/sdk` now lists, and a
  `musllinux_1_2` Python wheel. The Node and Python loaders name a musl
  host `<os>-<cpu>-musl`. Dart ships no musl SDK, so the Dart package is
  excused there. The table's new `container` field is held to both
  workflows by `runner-matches-the-platform-table`. **Numbers:** none
  move.
- **Windows on Arm ships** (`06-cicd/02-build-matrix.md`). `win32-arm64`
  (`aarch64-pc-windows-msvc`) is a row of the platform table, built, tested
  and packaged natively on GitHub's `windows-11-arm` image like every other
  row: its library, its C bundle and `@teistro/sdk-win32-arm64`, which
  `@teistro/sdk` now lists, and a `win_arm64` Python wheel. The Dart
  installer and `teistro-install` already named the platform from the
  host. The C gates drive clang there, because the image's MinGW gcc
  links x64 only. **Numbers:** none move.
- **A name checked against its birth pada** (`matching.md`, C334).
  `teistro::matching::name_check(name, rules, nakshatra, pada)` reads a
  name's first syllable in the śatapada cakra beside the pada's
  prescribed syllable, and answers `same_star` and `same_pada` as facts,
  not a score. A name in another star is answered rather than refused.
  **Numbers:** none move.
- **Numerology, the kernel** (`numerology.md`, C320 to C328). A new
  crate, `teistro-numerology`, re-exported as `teistro::numerology`,
  reads a name and a civil date under Balliett's letter cycle (1908)
  and Cheiro's Chaldean table, each held to its printed examples:
  names reduced by word, 11 and 22 standing only in the Pythagorean,
  the birth number reduced by part with a master part standing apart,
  and Cheiro's day and year never added. The baseline engine's 33, its
  letter-total compound, its whole-date digit sum and its soul and
  personality numbers are `BASELINE` values of the same rules, so a
  migrating consumer can reproduce them. **Numbers:** none move; the
  bindings follow.
- **Jeevasarman's span** (`ayurdaya-spans.md`, C316). The three spans
  gain a fourth, `ayurdaya.jeevasarman`, *Jataka Parijata* ch. 5 v. 17:
  Pindayu's method with a seventh of 120 years and 5 days for every
  graha, held to the note's 17 years, 1 month, 22 days, 8 ghatikas and
  34.3 vighatikas. `longevity::Method` gains `Jeevasarman`; parity
  compares its years. **Numbers:** none; a new span.
- **Each span in solar years** (`ayurdaya-spans.md`, C315). Each of
  v. 33's candidates carries `solar_years` beside `years`: *Jataka
  Parijata* ch. 5 v. 34's 360 over 365, and Samudaya's own 324 over 365
  (ch. 10 v. 71). **Numbers:** none; a new field.
- **The two ashtakavarga spans** (`ayurdaya-spans.md`, C311 to C314).
  The longevity readings gain `ashtakavarga`, *Jataka Parijata* ch. 10:
  each graha's years from its own reduced ashtakavarga (vv. 44 to 46),
  held to the figure's Sun (162 + 90 → 8.4 years), their sum as
  Bhinnashtakavargaja, and Samudaya from the gathered ashtakavarga
  (vv. 70 and 71) with the product before its hundred is taken off and
  its solar years by the verse's 324 over 365. A
  rule request carries `ashtakavarga` in every binding, `measures` and
  `divisor` choosing BPHS's Virgo and the note's 7 over 27, and v. 33's
  Bhinnashtakavarga and Samudaya candidates carry their years. A
  longevity request now also asks for the ashtakavarga it reads.
  `teistro_strength::ashtakavarga::reduce` is public. **Numbers:** none
  beyond the new reading.
- **The wheel of time's span, Chakrayus** (`ayurdaya-spans.md`, C310).
  The longevity readings gain `chakrayus`, *Jataka Parijata* ch. 5 v. 26:
  each graha's ch. 17 years in proportion to what of its nakshatra is
  still to run, held to the note's figure (the Sun 2.653 years). A rule
  request carries `chakrayus` in every binding, `portion` choosing the
  whole star (default) or the pada the verse names, and v. 33's
  Kalachakra candidate carries its years. **Numbers:** none; a new
  reading.
- **The dashas' span, Dasayus** (`ayurdaya-spans.md`, C309). The
  longevity readings gain `dasayus`, *Jataka Parijata* ch. 5 v. 27: the
  chart's Vimshottari balance and the eight dashas after it, and v. 33's
  Nakshatra candidate carries its years. A longevity request now also
  asks for the Vimshottari dasha it reads, which the returned document
  carries. **Numbers:** none beyond the new reading.
- **The span the strongest names** (`ayurdaya-spans.md`, C308). The
  longevity readings gain `choice`, *Jataka Parijata* ch. 5 v. 33: the
  seven grahas' Shadbala and the lagna's Bhava bala in rupas, each with
  the span it names and that span's years where computed, the strongest
  and its span; a tie names none. **Numbers:** a longevity request now
  asks for the Shadbala and Bhava bala it weighs, which it did only when
  a rule in the set read strength. Without them the visible half's
  "strongest of several" compared nothing and every one of the several
  lost. On the corpus, asked without a strength-reading rule, 40 of the
  51 charts read move: Pindayu by −7.95 to +22.35 years, Nisargayu by
  −7.95 to +29.2, Amsayu by up to +9.67 on 23 of them.
- **The rays, Rasmi** (`ayurdaya-spans.md`, C305 to C307). The longevity
  readings gain `rasmi`: each graha's rays and Rasmija years by *Jataka
  Parijata* ch. 5 vv. 22 to 25, the rays' total and its class by
  Jatakadesa's bands, and the years' sum. A rule request carries `rasmi`
  in every binding, `place` choosing the dwadasamsa (the translator's
  note, default) or the sign (v. 24). Held to the note's full figure.
  **Numbers:** none; a new reading.
- **The spans of life as *Jataka Parijata* reads them** (`rules-engine.md`,
  C302 to C304). `AyurdayaRules` gains `enemy_exempt`, `enmity` and
  `rising`, each defaulting to BPHS's reading, and
  `AyurdayaRules::PARIJATA` reads them as *Jataka Parijata* ch. 5 does:
  Mars exempt in an enemy's sign, compound enmity, and a rising malefic
  taking from every giver. A rule request carries `ayurdaya` and
  `threePairs` in every binding, where the longevity readings were read
  only under their defaults; either without `longevity` is refused by its
  field. Held to the book's 1853 worked example. **Numbers:** none under
  the defaults.
- **The avakahada** (`matching.md`, C297 to C301). A chart asked with
  `with_avakahada` (Node `avakahada: true`, Python `avakahada=True`,
  Dart `avakahada: true`, C `TS_CHART_AVAKAHADA`) carries the Moon's
  avakahada. That is its nakshatra and pada, the sign, both lords, and
  the varna, yoni, gana and nadi, each the reading the Ashta Koota
  takes of the same Moon. It also carries the syllable the child is
  named by: the birth pada's own cell in the śatapada cakra, since
  *Muhurta Chintamani*'s nāmakarma commentary names a child by it.
  That syllable is spelled as p. 173 prints it and in IAST.
  `birth_syllable(nakshatra, pada)` answers it alone. A tropical chart
  refuses the avakahada. Vashya's groups, paya, disha and tatwa are
  not shipped, since no rank 1 text gives them. **Numbers:** the
  catalogue's pada syllables (`nakshatra.yaml` `padas`) now spell the
  page. 13 of the 108 changed from the baseline engine's copy: nine
  vowels lengthened and four pillars.
- **Naam milan in every binding** (`matching.md`, C291 to C296).
  `sdk.matching.naam(bride, groom, rules)` is a new area in Node,
  Python, Dart and Rust, since a match of two names reads no sky.
  `ts_naam_milan` answers the `naam` blob, whose Ashta Koota and ten
  considerations cross in the chart's own shapes and are read by the
  chart's own decoders. `TsNameVarga` and `TsVargaRelation` are held to
  serde. The five parity runners agree on a Devanagari pair with
  Abhijit placed in Shravana and an IAST pair.
- **Naam milan: two names matched star to star** (`matching.md`, C291
  to C296). A name's first syllable gives its star through the śatapada
  cakra, which *Muhurta Chintamani* prints (p. 173) and *Narapati
  Jayacharya Svarodaya* builds as a rule: twenty letters with five
  vowels and four pillars, 112 cells from Krittika with Abhijit among
  them. The rule reproduces the printed table cell for cell.
  `name_syllable` reads the first akshara in Devanagari, or in IAST when
  `latin` says so (an English spelling is never guessed): a conjunct by
  its first consonant, vowel length folded, ṛ as i, b as v and ś as s
  by *Svarodaya*'s v. 22, and ai, au and ḷ refused by name. Abhijit's
  four syllables are answered as Abhijit, and a koota places them by the
  `abhijit` knob or refuses. `naam_milan` reads the Ashta Koota and the
  ten considerations from both name stars, as Vasishtha asks, beside
  VI.35's varga koota, reported as facts. `Native::of_pada` founds a
  native from a nakshatra's pada.
- **Matching's marriage doshas as one list** (`matching.md`, C289,
  C290). `marriage_doshas` gathers what the three readings report: the
  Ashta Koota's Bhakoot, Nadi, Gana and the lords' enmity, each of the
  ten considerations that disagrees or agrees by the p. 76 exception,
  and each side's Kuja dosha, each with its lift and in the answers' own
  order. No severity is shipped, since no text grades one.
  `Matched::doshas` reads it; sections 116 and 117 carry it with
  `TsDoshaSystem` and `TsMatchRole`; Node, Python and Dart read
  `chart.marriageDoshas`, the five runners agreeing. `MatchRole` moves
  into the matching kernel, re-exported where it was.
- **Matching's Kuja dosha** (`matching.md`, C285 to C288).
  *Manasagari*'s jāyābhāva v. 4, read on the 1904 print's page image,
  names Mars in the 1st, 12th, 4th, 7th and 8th, for bride and groom
  alike; the BPHS printings of 1899 and 1923, *Muhurta Chintamani* and
  *Muhurta Martanda* carry no such verse. `kuja(bride, groom,
  KujaRules)` reports Mars's house by sign from the lagna, the Moon and
  Venus on each side, each side's dosha under the rules and whether
  both carry it; nothing is lifted, since no verse read lifts it. The
  six with the 2nd and the three references are knobs naming their
  rank 3 source. `sdk.chart().kuja` reads two charts, `matching_with`
  answers it a chart, `matching_json` takes `kuja`, section 115 carries
  it, and Node, Python and Dart read `chart.kuja`, the five runners
  agreeing.
- **Matching's other doshas carry their exceptions** (`matching.md`,
  C283, C284). *Muhurta Chintamani* VI.33 lifts a Rakshasa beside
  another gana when the sign or navamsha lords are friends, and the
  lords' enmity when the Bhakoot is good; VI.36 lifts the nadi and the
  gana doshas on one sign with two stars or one star across two signs,
  and the nadi on one star in two padas. Graha Maitri, Gana and Nadi
  now say `lifted`, and Gana its `dosha`, in every binding; a lifted
  nadi counts as pure for the Bhakoot's exceptions. No point moves.
  Section 111 gains four columns; the measured page counts each lift.
- **The Ashta Koota, measured** (`matching-measured.md`): every pair of
  the 108 padas, five claims held, the totals' spread, each koota's
  mean, each Bhakoot exception and what each knob moves, held by
  `check-matching` in fast-check.
- **Matching, the Ashta Koota, Phase 8's first step** (`matching.md`).
  The new `teistro-matching` crate reads the eight kootas of *Muhurta
  Chintamani* VI.21–34, with the points *Daivajna-manohara* gives each
  as the *Piyushadhara* commentary cites it, from each native's Moon
  (`Native::of_moon`: nakshatra, pada, sign and navamsha).
  `ashta_koota(bride, groom, KootaRules)` answers each koota's points,
  its most and what it read, and the total out of 36. It is never a
  verdict: Bhakoot's dosha carries its five exceptions as clauses, and
  Nadi's dosha says whether the rules make it one. Every reading the
  sources differ on is a `KootaRules` knob with the verse's own as the
  default: an equal varna (C259), a Deva bride's gana (C262), how a
  bad Bhakoot is lifted, by any exception or by Garga's count (C263),
  and which shared nadi is a dosha (C264). The gana, nadi, yoni, great
  enmities and friendships are tested against the verses, and symmetry
  is tested over all 729 nakshatra pairs. `sdk.chart().matching` reads
  two sidereal charts' Moons and refuses a tropical chart by its role.
  `matching_with` matches a batch with one partner's birth
  (`PartnerMatching`: the partner, `partnerRole` and the rules). A
  `matching_json` record crosses in sections 111 and 112, the relations
  as boundary enums held to serde. Node, Python and Dart read
  `chart.matching`, each reading its own type, and the five runners
  agree on every value.

- **The upakarma, and the `NEPAL` pack keeps a rite of the daylight
  on its sunrise tithi** (`festival-rules.md` §9.5, C197 decided for the
  pack, C200 registered).
  - `UPAKARMA_MADHYANDINA` and `UPAKARMA_TAITTIRIYA` (p. 47) join the
    `DHARMASINDHU` pack: the earlier day when Shravana's full moon holds
    both sunrises, else the later past six muhurtas of the later sunrise
    (the Madhyandina) or two (the Taittiriya).
  - `FestivalRule::udaya` reads a rule as the day whose sunrise holds
    its tithi; `Window::in_daylight` says whether a window lies between
    sunrise and sunset.
  - **The `NEPAL` pack's rules change.** It now ships
    `FestivalRule::nepal()`: a rite of the night or the evening as the
    text has it, and a rite of the daylight on its sunrise tithi. Over
    the committee's sky it falls on all 27 days printed for VS 2082 and
    2083. The text alone parts on three daylight rites, all in VS 2083,
    and every rule read at sunrise parts on ten rites of the night.
    `festival-measured.md` §4 shows all four readings, and the pass
    refuses any printed day the `NEPAL` pack misses.

  **Numbers:** an answer over the `NEPAL` pack moves only where a
  daylight rite's text and its sunrise tithi part. Over the two printed
  years that is three days, all in 2026: Vijaya Dashami, Bali pratipada
  and Janai purnima. `DHARMASINDHU`'s rules are unchanged, and its
  answers gain the two upakarma.

- **Holika, Rakshabandhan, Bali pratipada, and a day counted from
  another's** (`festival-rules.md` §9.4, C197 to C199).
  - The `DHARMASINDHU` pack carries eleven karmakala rules:
    `RAKSHABANDHAN` (p. 49), `BALI_PRATIPADA` (p. 78) and `HOLIKA`
    (p. 94) join the eight. Each is held to its page's clauses on
    synthetic days.
  - `FollowingRule { key, source, after, days }`: an observance a
    number of civil days (0 to 15) after a karmakala rule's day,
    whatever tithi runs then. A request reads one by its `after`, as it
    reads an Ekadashi rule by its `vedha`. One counted from a rule the
    request does not hold, from an Ekadashi rule or from another counted
    day is refused by its path (`festivals.following[0].after`). Its
    observance carries the tithi, case and extents of the one it counts
    from, and `decidedBy` `{by: AFTER, rule, days}`. Every binding reads
    it, and Node's declarations type it.
  - A new pack, `NEPAL`: `DHARMASINDHU` with the committee's two Holis,
    the hills' on the Holika day (`HOLI_HILLS`) and the Terai's the day
    after (`HOLI_TERAI`). The Terai's is not a tithi rule: the full moon
    still holds its sunrise, and *Dharmasindhu* p. 95 honours the ash
    "the morning after".
  - `festival-measured.md` §4 asks the `NEPAL` pack and holds 25 printed
    days. Over the committee's sky 23 agree, and over the modern sky 21.
    The new parting under the committee's sky is Bali pratipada in VS
    2083: the committee again keeps the day the tithi holds at sunrise
    (C197).

  **Numbers:** none moved for the eight rules already shipped. An answer
  over the shipped pack now carries the three new observances where its
  range holds them, and the days it founds beside the range widen by as
  many as a following rule counts.

- **Four of Nepal's observances, and Nepal's printed days measured**
  (`festival-rules.md` §9, C195 to C197).
  - The `DHARMASINDHU` pack carries eight karmakala rules:
    `HARITALIKA` (p. 55), `NAVARATRA_ARAMBHA` (p. 65), `YAMA_DWITIYA`
    (p. 79) and `SHIVARATRI` (p. 90) join the four. Each is held to its
    page's clauses on synthetic days.
  - `Window::NightMuhurta { muhurta }` (`NIGHT_MUHURTA` in a record), a
    fifteenth of the night counted from sunset (Shivaratri's niśītha is
    the 8th), and `Predicate::Wholly { day }` (`WHOLLY`), the tithi
    holding a day's whole window.
    A night muhurta outside 1 to 15 is refused by its path
    (`festivals.rules[0].at.muhurta`). Node's declarations type both.
  - `festival-measured.md` §4 holds every shipped rule at Kathmandu
    against the 15 days the Nepal Panchanga Decision Committee printed
    for VS 2082 and 2083. Over the committee's own sky
    (`nepali-committee`) 14 agree. The one that parts, Vijaya Dashami
    in VS 2083, is named with its cause and checked. Over the modern
    sky 11 agree.

  **Numbers:** none moved for the four rules already shipped. An answer
  over the shipped pack now carries the four new observances where its
  range holds them, so its festival section's content hash changes.

- **Nepal's vedha, and the eye's horizon for an eclipse** (`muhurta.md`
  §4.1.1, `eclipses.md` §5, cruxes C192 and C194).
  - `panchanga.eclipse_vedha` gains `FIXED_HOURS`, Nepal's committee's
    rule: fixed three-hour praharas counted back from the first moment
    seen, twelve hours before a solar eclipse and nine before a lunar
    one, including a Moon that rises eclipsed. `nepali-default`
    (version 4) takes it.
  - A test holds it, within three minutes, to the three eclipses the
    press reported the committee timing: 2022-10-25, 2025-09-07 and
    2026-03-03.
  - The new setting `panchanga.eclipse_horizon` decides when an eclipse
    is seen. It defaults to the upper limb with refraction, the eye's
    horizon, where it was the almanac's sunrise convention.
    *Dharmasindhu* counts an eclipse only while the eye can see it, and
    the committee timed the 2026-03-03 vedha from an 18:03 moonrise. The
    upper limb with refraction gives 18:03.7 over the built-in sky, the
    old default 18:07.7.

  **Numbers:** an eclipse's `seen` begins a few minutes earlier and ends
  a few minutes later where the body rises or sets during it. The new
  setting enters every settings hash. The C boundary's description of a
  lunar `here` now names `umbralSeen`, which already crossed and was
  missing from it.

- **Holashtaka in the muhurta season** (`muhurta.md` §4.1.3, crux C193).
  `HOLASHTAKA` runs from the start of Phalguna's bright eighth to the
  full moon before Holi: eight tithis, by Kashinath's *Shighrabodha*
  (I.137–138). The text bars these days for marriage and other
  auspicious acts only on the Shutudri, the Vipasha and the Iravati and
  at Tripushkara, and calls them auspicious elsewhere. So no shipped
  activity heeds the kind; a consumer whose place is in those lands
  names it. Held to the full moons of 2025 and 2026.

- **A kshaya year in the muhurta season** (`muhurta.md` §4.1.2, crux
  C179). The season now names all three months a kshaya year marks, read
  from *Dharmasindhu* p. 3:
  - `SAMSARPA`, the adhika month before the kshaya month, which the text
    holds fit for every rite;
  - `KSHAYA_MASA`, the kshaya month itself;
  - `ADHIKA_MASA`, which now means every other adhika month, including
    the one after the kshaya month.

  Raman's marriage heeds the kshaya month and no longer lists it as
  unjudged. The baseline engine's marriage heeds `SAMSARPA` beside
  `ADHIKA_MASA`, so it still closes every adhika month. A `Sources`
  implementation or a caller's own rules that heeded `ADHIKA_MASA` to
  mean *every* adhika month adds `SAMSARPA`.

  The season looks `SAMSARPA_REACH_MONTHS` (six) synodic months past
  the range. That is how it can tell whether an adhika month inside the
  range is the samsarpa.

  **Measured:** the lunisolar pass measures the gap and refuses to write
  its page if the constant does not cover it. Over a millennium there
  are 19 kshaya months. Every one has an adhika month 1 to 5 months
  before it and 1 to 5 months after it, and every one falls in the
  text's Kartika, Margashirsha or Pausha. 1982–83 is held as a test:
  Ashwina samsarpa, Pausha kshaya, Phalguna adhika.

  `BlackoutKind::ALL` lists the kinds. A new lint,
  `blackout-kind-reaches-every-binding`, holds the TypeScript union and
  the Python and Dart documentation to that list, both ways, because no
  binding generates these kinds.

- **The eclipse blackouts in the muhurta season** (`muhurta.md` §4.1.1,
  cruxes C189 to C192). `ECLIPSE_STAR` is Raman's grahanotpatha: the
  Moon's star at the greatest eclipse is barred for six synodic months
  after an eclipse the place saw, every stretch the Moon stands in it.
  Raman's marriage now heeds it. `ECLIPSE_VEDHA`, the almanacs' sutak,
  runs from the prahara *Dharmasindhu* counts back to the eclipse's end
  as seen: four praharas before a solar eclipse, three before a lunar
  one, four before a Moon that rises eclipsed. If the body sets eclipsed,
  it runs to the body's next rising. The praharas are the almanac's own
  quarters of the day and the night. The new setting
  `panchanga.eclipse_vedha` chooses `DHARMASINDHU` or
  `FULL_LUNAR_FOUR`. No shipped activity heeds the vedha, because the
  text's vedha is a rule about eating; a consumer's rules name it. Only
  eclipses the place sees count, a lunar one by its umbral phase, so a
  penumbral eclipse bars nothing. Under a classical sky both are
  reported as unjudged, naming C188, rather than failing. The same
  happens over a provider whose frame cannot be completed to an apparent
  Sun and Moon, and the reason quotes the provider's refusal.
  `Sources::season` now returns a `Season`, which holds both the
  blackouts and the kinds left unjudged, so a `Sources` implementation
  reports what it cannot judge where it decides that.

  **Numbers:** Raman's marriage closes more of the year, those stretches
  in which an eclipse's star stands; the muhurta page's counts move
  accordingly. The new setting enters every settings hash.

- **An eclipse as a place sees it, and an almanac's eclipses in every
  binding** (`eclipses.md` §4.5 and §5). `Eclipses::solar_seen` reads a
  solar eclipse from a place: its own kind and magnitude, the
  obscuration, the four contacts, the maximum, and the stretch the place
  sees above its horizon. `lunar_seen` gives a lunar eclipse's contacts
  with the Moon's altitude at each, the stretch seen, and the stretch of
  the umbral phase seen, which is the part the eye sees. `cargo xtask eclipses` holds the
  local circumstances to NASA's bulletins for the eclipses of 2009 July
  22 and 2010 January 15, 214 cities in all, Kathmandu among them. Every
  contact the bulletins print is found and every other is below the
  horizon. The contacts agree within 2.54 s, the maximum within 6.84 s
  and the magnitude within 0.0009.

  `sdk.almanac().eclipses(from, to, place, offset)` answers the eclipses
  whose greatest moment falls in a run of days, each with how the place
  sees it. Node and Dart ask for them with `eclipses: true`, Python
  with `eclipses=True`. Across the boundary the request bit is
  `TS_PANCHANGA_ECLIPSES`, and section 24 of the panchanga blob carries
  the envelope. The new setting `panchanga.eclipse_shadow` (`DANJON` or
  `CHAUVENET`) chooses the shadow's rule. The parity gate holds the wasm
  runner's eclipse lines to their shape, because that build carries the
  built-in sky's compact tier.

  **Numbers:** none moved. The new setting enters every settings hash,
  so a stored hash differs.

- **A modern sky's apparent place is of date and corrected for light
  time.** The completion turned a provider's mean J2000 places into
  apparent ones in the provider's native frame rather than the true
  equator and equinox of date, and its precession dropped the speeds
  that light time needs, so light time was silently skipped whenever
  speeds were not asked. Both are fixed (`Completion::apparent_frame`).

  **Numbers:** every rise, set and apparent place over the built-in
  ephemeris moves. The Sun at the 2024 March equinox now stands within
  0.001° of right ascension zero. Sunrise at Kathmandu moves later by about
  1.5 minutes, so the readings decided at sunrise move with it: the
  muhurta pass's open windows (820 to 821), the Tajika pass's charts
  (2159 to 2155, four more polar years cannot be founded), and the ritu pass's rival rule (25 to 23 of
  156 days). Nepal's daily print is now nearest the disc's centre with
  standard refraction (below).

- **The committee's sky: the text's limbs at a modern sunrise**
  (`nepal-day-measured.md`, C39). `Siddhanta::Surya` gains `sunrise`.
  `TEXT`, the default, is the text's own sunrise. `MODERN` begins the day
  at a modern ephemeris's sunrise under `day.sunrise`, beside the text's
  places, angles and zodiac (`teistro_siddhanta::ModernSunrise`). The
  modern ephemeris is the first modern entry after `SURYA_SIDDHANTA` in
  the chain, or else the built-in one, and the stamp names it.
  `day.sunrise` gains `CENTRE_REFRACTION`, the disc's centre with
  standard refraction, which is within 1.5 minutes of 320 of Nepal's 333
  printed sunrises and 1.7 of every one. `nepali-committee` version 3
  reads both, and every
  printed vriddhi and kshaya agrees except where the source names Shukla
  as Shubha. A new settings warning, `siddhanta-text-sunrise-convention`,
  flags the text's sunrise asked for under a convention the text does
  not give: such a sunrise is neither the text's nor a modern one.

  **Numbers:** under `nepali-committee`, every sunrise and every reading
  that depends on one moves to the modern sunrise: the day's arc, which
  spans a day names (vriddhi, kshaya), ghati ends and muhurta windows.
  Sunrise moves by up to about 20 minutes, and the limbs' ends do not
  move. Nothing outside that profile moves unless `sunrise: MODERN` is
  set.

- **Nepal's daily panchanga, reproduced** (`nepal-day-measured.md`, C28,
  C187). The new `nepali-committee` profile reads the Surya Siddhanta
  with the national committee's bija in the text's own zodiac, and
  `cargo xtask nepal-day` (gated in fast-check) holds it to 333 days of
  Nepal's daily print: all 990 printed tithi, nakshatra and yoga ends
  within 1.5 minutes. `Siddhanta::Surya`'s `bija` was a flag nothing
  read. It is now `SuryaBija`: `NONE`, `NEPAL_COMMITTEE`, or `CUSTOM`
  with the counted revolutions. `Ephemeris::SuryaSiddhanta` opens the
  provider it names, and its data version lists the counts. Each span
  says which of the day's sunrises it held (`span.sunrises`) and its end
  in ghatis and palas from sunrise, in Rust and in Node, Python and Dart.

  **Numbers:** a search over a provider that defines its own ayanamsha
  (the Surya Siddhanta) moved. It shifted the tropical longitudes by the
  catalogue member of the same name, 1.6° from the text's own today, and
  it now reads the provider's sidereal longitudes. The Surya Siddhanta's
  nakshatra and yoga ends, its muhurta windows, transits and
  praveshas move by up to hours. Its tithis and karanas do not move: a
  difference of two longitudes carries no zodiac. Nothing under a modern
  provider moved.

- **Nepal's lunar month, measured** (`calendar-indian-lunisolar.md` §9,
  C177). `cargo xtask nepal-month` (gated in fast-check) founds the almanac at
  Kathmandu and holds the days it marks `ADHIKA` to the five adhika
  months Nepal's panchanga committee announced, BS 2072 to 2083. The
  `nepali-default` profile over the built-in ephemeris and the
  `surya-siddhanta` profile over the text both mark exactly the
  announced days; the text's sky read in Lahiri's zodiac is kept as a
  rival that must stay falsified.

  **Numbers:** an adhika month's dark fortnight now keeps its own name
  in the purnimanta reading. `LunarMonth.purnimanta` (and `month` under
  a purnimanta profile) advanced to the next month through every dark
  fortnight, so Parama Ekadashi, adhika Shravana's dark 11th in 2023,
  read Bhadrapada where purnimanta almanacs print Shravana. About half
  of every adhika month's days change; no other day does.

  **Numbers:** `nepali-default` (version 2) leads its lunar month with
  purnimanta, the month Nepal names (C183): Gai Jatra, the day after
  Shravana's full moon, is Bhadra Krishna Pratipada, and the committee
  rules Mahashivaratri Phalguna Krishna Chaturdashi. Every dark-fortnight
  day's `month` under that profile moves to the next month's name;
  `amanta` and `purnimanta` are unchanged, and no festival, fast or
  muhurta moves, since each reads the amanta month by name.

- **Neutralisation 11 can hold** (crux C167). Raman's eleventh
  neutralisation asks for Jupiter or Venus in a kendra with the malefics
  in the 3rd, 6th or 11th. The clause read that as every natural malefic,
  both nodes included. The nodes always stand opposite, and no two of
  those houses are, so it never held on a real sky. Its own test had put
  both nodes in one sign. The clause now asks the Sun, Mars and Saturn.

  **Numbers:** `KENDRA_BENEFICS` is now reported where it holds, so a
  window it neutralises may move up under the `TEXTS` ranking. Nothing
  else moves.

- **The muhurta search through the façade**
  (`muhurta-at-the-boundary.md` §3, §8 step 2).
  `sdk.almanac().muhurta(&from, &to, &place, clock, &MuhurtaRequest)`
  wires the search from a context. `muhurta_with_days` does the same and
  also returns every day of the range, founded once, with the search
  served its days rather than founding them again. `MuhurtaRequest`
  carries:
  - the activity's rules;
  - a native, when there is one;
  - the ranking;
  - how many days are cut into windows (7 by default);
  - how many windows are kept (50 by default);
  - the asta criterion, now a knob that the search had fixed at the
    Surya Siddhanta's.

  `MuhurtaRequest::from_json` reads the record a binding writes, naming
  `RAMAN_MARRIAGE` or `BASELINE_MARRIAGE` or spelling the rules out, and
  names the field of every refusal. The provenance's
  `applied_conventions` name the criterion and the instant the chart
  zodiac is taken at, which is now the range's middle. The measured
  page holds the façade to the crate wired by hand, and counts the
  provider calls of the search and the almanac apart and together. The
  muhurta crate's field names are now camel-cased, as KP's and
  Tajika's are.

  **Numbers:** a window's edge moves by a fraction of a second where
  the zodiac's instant moved; no clause or judgement moves.

- **A catalogue member reads from its full key**
  (`muhurta-at-the-boundary.md` §2.5). Every catalogue enum's reader
  (`Deserialize`, `FromStr`) now accepts a member's own full key
  (`nakshatra.ROHINI`) as well as its key and former keys, through one
  method, `Catalogued::from_either_key`. Every binding reads a member
  back in full, so a caller can now return what it was given anywhere
  in a request, not only at the two places that stripped the prefix by
  hand (the hit list's grahas and the annual dashas), which now use the
  same method. The prefix must be the member's own kind: `JYESHTHA` is
  both a masa and a star, and `masa.JYESHTHA` is refused where a star is
  read. The document schema lists both spellings of every key, so it is
  no stricter than the reader.

  **Numbers:** none; a reader accepts more, and nothing is written
  differently.

- **Muhurta, measured** (`muhurta-measured.md`, `muhurta.md` §5, §6
  step 6). `cargo xtask muhurta`, gated by `check-muhurta`, measures over
  the built-in ephemeris at Kathmandu:
  - the baseline engine's regression through the search under its own
    rules and ranking;
  - Guru and Shukra asta against the windows published for BS 2083, per
    visibility criterion;
  - every window of two searches held constant, and every clause
    covering its window whole;
  - where the engine's sunrise sampling parts from the SDK's windows;
  - how often Raman's panchaka remainder names the star's kind (C159).

  **Numbers:** none; nothing existing reads it.

- **The baseline engine's ranking** (`muhurta.md` §4.5, §6 step 6).
  `Ranking::Baseline` orders windows by the engine's weights, which the
  roadmap's regression is stated in. The weights are five scorers
  stacked and clamped as the engine clamps them: the day at sunrise; its
  shuddhi, the event and the native; the window's choghadiya or Abhijit;
  the lagna; the karakas. Then the Mahadosha cap: 55 for one uncancelled,
  30 for two, and a combust karaka is never cancelled. Each window's
  `score` carries its factors, one per dimension with its signed weight.
  `ActivityRules::baseline_marriage` states the engine's gates as bars:
  the solar month, the eleven stars and Rahu kaala. The inputs its
  weights take are the rules' `BaselineEvent`; a request for `BASELINE`
  without one is refused, naming `rules.baseline`. A bar may now name one
  clause exactly as well as a kind (`Bar`), and bars a judgement only
  where its clause covers it whole. `Sky` carries the grahas' speeds.

  **Numbers:** none; nothing existing reads it.

- **The search** (`muhurta.md` §6 step 5, its second half).
  `search(&sources, &Request)` gives an activity's windows over a range
  of dates, in three passes whose work tracks the answer rather than the
  range: the season once, closing each day the heeded blackouts cover
  whole and naming what closed it (`Answer::closed`); the remaining days
  judged by their day and month clauses and ordered; and the best
  `days_with_windows` of them cut wherever a clause can change and each
  window judged once. A `Judgement` holds every clause over a window and
  the rules' bars among them; `Ranking::Texts` orders open windows
  first, then fewer clauses against, more for, earliest, and is named on
  the answer. Windows a partial blackout touches are counted
  (`windows_blacked_out`) and left out. `ProviderSources` answers the
  search's `Sources` over an ephemeris provider. A day now also reports
  its kaalas, choghadiyas and an effective Abhijit as clauses (`KAALA`,
  `CHOGHADIYA`, `ABHIJIT`), so a tradition refusing Rahu kaala or
  Abhijit lists the key among its bars; the rules' `abhijit` flag is
  gone.

  **Numbers:** none; nothing existing reads it.

- **An activity's rules** (`muhurta.md` §6 step 5, its first half).
  `Graded<T>` rates a member best, middling or rejected, with what an
  unlisted one is, and `Graded::over` lays a rite's chapter over the
  general shuddhi. `DayRules` now grades its limbs and vara, and a limb
  clause carries its `grade`; the best are reported for the time and the
  rejected against it. `ActivityRules` adds the month rule (lunar or
  solar, crux C161), the lagnas, the rejected padas, the blackouts heeded,
  the clauses that bar the rite (`ClauseKey`, spelled as each clause's
  own tag), and what is not judged. `ActivityRules::raman_marriage`
  is Raman's chapter IX over his shuddhi, heeding Muhurta Chintamani's
  asta and adhika. New clauses: `MONTH`, `SOLAR_MONTH`, `LAGNA`, `PADA`.

  **Numbers:** none; nothing existing reads it.

- **The season** (`muhurta.md` §6 step 4). `season::blackouts(source,
  zodiac, range)` gives the stretches no rite is held in, as instants:
  the adhika month, Chaturmas from the bright eleventh of the nija
  Ashadha to that of the nija Kartika, Pitru paksha from Bhadrapada's
  Purnima to its new moon, Kharmas while the Sun is in Sagittarius or
  Pisces, and Raman's sixteen ghatis either side of each sankranti.
  `season::asta_over(heliacal, body, range)` gives Guru and Shukra asta
  from the heliacal events, last sighting to next first, both of Venus's
  episodes. `season::months` names and marks the lunar months of a span.
  Held against published almanac instants for 2025 and 2026. Crux C166:
  the baseline engine's Sun-sign anchor for Chaturmas runs a month late
  in 2025.

  **Numbers:** none; nothing existing reads it.

- **Fixed: a superior planet read unseen about its opposition.**
  `Heliacal::state` searched the body's own rising or setting half a day
  either side of the sunrise or sunset, which near opposition holds two
  and took the wrong one, so the degrees of time and the arcus visionis
  read Jupiter hidden for about four weeks while it was up all night.
  The search now runs from three quarters of a day before a sunrise to a
  quarter after it, and the mirror for a sunset.

  **Numbers:** `state` near a superior planet's opposition, and the
  heliacal events a scan reports there: a spurious last and first
  sighting around each opposition are gone.

- **The windows** (`muhurta.md` §6 step 3, its second half).
  `window::lagna_cuts(within, lagna_at)` finds each instant the lagna
  enters a navamsa, and so a sign, by sampling once a minute and
  bisecting to about a millisecond; beyond the polar circle a jump is one
  cut. `window::tyajya` gives Raman's lagna tyajya — the first, middle or
  last half ghati of a sign's rising — as a new `LAGNA_TYAJYA` clause for
  every sign risen whole between two cuts. `window::day_cuts(&Panchanga)`
  lists every instant an almanac day's clauses can change at, and
  `window::windows(day, cuts)` splits the day at them, so a judgement
  read anywhere inside a window holds for all of it.

  **Numbers:** none; nothing existing reads it.

- **The clauses of an instant** (`muhurta.md` §6 step 3, its first half).
  `instant::clauses(&Sky, Option<&Limbs>, Option<Rashi>, window)` reads
  the lagna and the grahas' houses from it as Raman's Mahadoshas state
  them: kartari, the Moon in the 6th, 8th or 12th, the Moon joined,
  Venus in the 6th, Mars in the 8th, the ashtama lagna against a birth
  lagna, kunavamsa, and the panchaka remainder (crux C159). It adds the
  marriage chapter's 7th occupied and malefic in the lagna, and four
  neutralisations: a benefic or an exalted graha in the lagna, a
  luminary in the 11th, and Jupiter or Venus in a kendra with every
  malefic in an upachaya. A clause says nothing of when it holds; it is
  judged over the window the caller passes, which the next half cuts so
  that none of these changes inside it.

  **Numbers:** none; nothing existing reads it.

- **Muhurta begins: a day's clauses** (`muhurta.md` §6 step 2). A new
  crate, `teistro-muhurta`, reports a day as **clauses** — one named
  condition from a source and the interval it held over — rather than a
  score, because Raman holds that no moment is free of every defect.
  `clauses(&Panchanga, Option<&Native>, &DayRules)` gives the limbs the
  rules reject (tithi, nakshatra, yoga, karana), a rejected vara, the
  special yogas the almanac found, and, against a native, **Tarabala**
  (the nine taras, with the ghatis an unfavourable one spoils) and
  **Chandrabala** under a table the caller names (Raman's, or the
  baseline engine's; crux C160). `DayRules::raman()` is his panchanga
  shuddhi, taken by name where his numbering slips (he calls Atiganda
  "the 16th"). Tested on his worked examples and over assembled days.

  **Numbers:** none; nothing existing reads it.

- **Panchaka begins where the texts begin it** (`muhurta.md` §6 step 1,
  cruxes C158 and C159). Muhurta Chintamani (*Nakshatra Prakarana* v. 48)
  and Raman's *Muhurtha* both begin panchaka with the Moon in Aquarius,
  which is Dhanishtha's third quarter. The SDK had begun it with the whole
  of Dhanishtha, the recording engine's reading, and had said that
  was "the one the texts state". `panchanga.panchaka_start` names both:
  `AQUARIUS` in the root profile, and `DHANISHTHA` in
  `conformance-baseline`. The kind of a panchaka had been measured as
  "not the classical remainder of tithi, vara and nakshatra". The
  classical remainder has a fourth term, the **lagna**, which is why no
  numbering of three reproduced it. It is now
  `omen::panchaka_remainder`, a clause of an instant, which reproduces
  Raman's worked example. The catalogue's five kinds carry both
  readings (`remainder` beside `nakshatra`, catalogue version 2).

  **Numbers:** under every profile but `conformance-baseline`, a day with
  the Moon in Dhanishtha's first half no longer reports Mrityu panchaka
  for that part, about eleven hours a month. The corpus has no such day,
  and nothing it records moves. An almanac day asks its ephemeris about
  1% more (255.5 calls against 252.9, `batch-and-parallelism-measured.md`)
  for the Moon's entry into Aquarius, asked only on a day Dhanishtha runs.

- **A search over a reference to a source asks for its grids as grids.**
  `impl Longitudes for &S` forwarded the one-instant methods and not the
  grid ones, so a search handed `&source` asked for its window an
  instant at a time.

  **Numbers:** none.

- **A batch of no charts asking for the hit list is an empty answer**,
  as a batch of none is everywhere else at the boundary. It was refused
  by `natals`, a field no caller of the boundary writes, because the
  boundary handed the façade's `hits_many` an empty list.

  **Numbers:** none.

- **A crossing is the same bits in every window that holds it**
  (`astro-events-and-crossings.md` §4). The search unwrapped its curve by
  a sum carried from the window's first sample, which rounds differently
  for every start, so one crossing refined to different bits in two
  windows; each bracket is now unwrapped from its own sample.

  **Numbers:** a crossing instant may move in its last bits (40 µs was the
  largest seen), well inside the search's tolerance; which instants move
  depends on where each window began.

- **The memo remembers a request its provider refused as unsupported**
  (`02-plan-performance-and-passthrough.md` A1f). The completion asks a
  provider for the frame it wants before completing that frame from the
  native one, so a provider that produces its native frame alone refused
  every such request, once per request. `CachingProvider` now keeps a
  `ProviderError::Unsupported` by the request's shape (frame, time scale,
  bodies, speeds, observer; not its instants) and returns the provider's
  own refusal without asking; any other error is asked again, and `clear`
  forgets refusals too. `CacheStats::remembered` counts the cells refused
  from memory. Behind the memo a range of 50 almanac days on the test
  provider asks the engine 2 941 times for 11 117 cells, where it asked
  7 100 times for 22 095.

  **Numbers:** none. A refusal from memory is the refusal the provider
  gave, and the completion answers the frame from the native one exactly
  as it did after the provider's own refusal.

- **A crossing is refined with the rates its samples carry**
  (`astro-events-and-crossings.md` §4). `solve::refine_with_rates` narrows
  a bracket whose ends carry the quantity's rate as well as its value: the
  root of the cubic through both ends' values and rates first, then Newton
  steps kept inside the bracket, a bisection wherever a step would leave it
  or fail to halve the last, and one evaluation a quarter of the tolerance
  past a converged step to close the bracket. It still ends on a bracket at
  most the tolerance wide with both ends evaluated, so a wrong or missing
  rate costs steps and never the answer. Every lattice crossing of a
  longitude or a composite angle uses it; a speed has no rate of its own and
  keeps `refine_known`. Over 2026's 2 630 crossings on the built-in
  ephemeris a crossing took 3.0 evaluations geocentrically and 3.7
  topocentrically, where it took 6.4 and 6.3. The ephemeris-call counter now
  tells cells apart by the memo's own key, and `CacheStats::failed` counts
  the cells of requests the provider refused, which a memo does not keep.

  **Numbers:** every crossing instant moves, by at most 4.3 ms, inside the
  half tolerance (4.32 ms) the old answer, a bracket's middle, was allowed:
  the new instant is the Newton point, on the line to the instant's last
  bits. Tithi, nakshatra, yoga and karana ends, sign ingresses, the transit
  hit list and the solar return move by that much; sankrantis, lunar months
  and stations do not, being other searches. An uncached almanac day makes
  241 provider calls where it made 345.

- **A modern engine's chart keeps the SDK's day and zodiac** (QUESTIONS.md
  Q40, decided; ADR-0013 amended). Measured against the Swiss-based
  recording the SDK's sunrise (9.77 s at worst over 55 charts) and nutated
  zodiac (0.0086″) are closer than Teimeris's own (32.39 s, and a mean
  ayanamsha 18.46″ off), so `prefer-native` governs the completion's steps
  and not a modern chart's conventions; the adapter's fixture test asserts
  the order. A modern provider's native ayanamsha now answers the mean
  basis alone, which is what the port promises: asked for the true basis
  the completion took it anyway, the nutation short; the catalogue answers
  it under `prefer-native` and `native-only` refuses it.

  **Numbers:** none. No caller asked the completion for the true basis,
  and the chart already took its day and zodiac from the SDK.

- **The hit list crosses to every binding** (`transit-hit-list.md` §6
  step 4). `hits` on a chart request — `{ from, to, grahas, kinds,
  points, aspects, orbDeg }`, all but the window optional — answers each
  chart's `hits`: in Node, Python and Dart every hit is the Rust `Hit`,
  its event tagged by `kind` with only that kind's fields, and the
  boundary searches the sky once for the batch. The C ABI gains
  `hits_json` on `ts_chart_request`, section 56 `hits` ragged by the new
  `cast.hit_count`, and `TsHitKind`, `TsMotion` and `TsAspectPhase`.
  `HitRequest::from_json` reads the record; a request names a graha bare
  or full and a point as an aspect's `to` hands it back, and refuses a
  graha outside the nine, or one named twice, by field.

  **Numbers:** none.

- **The hit list, measured, and searched once for many charts**
  (`transit-hit-list.md` §6 step 3). `sdk.chart().hits_many(natals,
  &request)` answers a list per chart from one scan of each graha: the
  sky's ingresses and stations are refined once and handed to every
  chart, and only each chart's aspects are its own; under a topocentric
  frame the charts are searched once per place. Each chart's list is the
  one `hits` gives it alone, to the bit. The crossing search gained
  `Search::each` and `between_each`, several lattices tested against one
  scan at the finest one's step, and `solve::refine_known`, which narrows
  a bracket whose ends the caller already holds without asking for them
  again. An aspect lattice now holds only the lines asked for
  (`hits::aspect_step_deg`: 180° for the default pair, where it was 30°
  and ten of each twelve refinements were thrown away). A year of one
  chart's hits fell from 5.2 s to 1.5 s, and with a 3° orb at three
  angles from 12.9 s to 2.0 s. `Hit` and `NatalPoint` are exported from
  the crate root. The measured page (`transit-hit-list-measured.md`,
  `check-hits`) reads every ingress and exact aspect of 2026 back
  through charts founded at each birth's own place over the 55 recorded
  births, ties every line's crossings to the stations between them, and
  holds each orb's window to opening, exact and closing, in order.

  **Numbers:** none. A single lattice's search asks for the same samples
  and narrows the same brackets from the same values, so every existing
  crossing is bit-identical; only the unreleased hit list's instants move,
  within the search's tolerance. What moved is what the engine is asked:
  an uncached almanac day now makes 345 provider calls where it made 395
  (`batch-and-parallelism-measured.md`), the two ends of every bracket no
  longer asked for twice; behind the memo the count is unchanged, since
  those were the repeats it was already answering.

- **The hit list's aspects to natal points** (`transit-hit-list.md` §6
  step 2). `HitKind::Aspect` reports a transit reaching an aspect's angle
  to a natal graha or the lagna — the conjunction and opposition by
  default (C145), others by `with_aspects` in multiples of 30° — and,
  given `with_orb`, the window's opening and closing (C146), each read
  back through a chart founded at its instant.

  **Numbers:** none.

- **The transit hit list: every ingress and station of a window**
  (`03-design/transit-hit-list.md`). `sdk.chart().hits(&natal,
  &HitRequest::between(from, to))` lists each graha's sign and nakshatra
  ingresses and its stations, sorted by instant, then graha, then kind; a
  retrograde re-entry is its own event, entering the sign before its line.
  The search reads the chart's own zodiac, so a hit's sign is the founded
  chart's: every ingress of a year reads back through charts founded a
  second either side, under the default and the conformance profile.
  `Sidereal::over` builds the chart-zodiac source the panchanga, Tajika
  and the hit list share.

  **Fixed:** a chart founded on a clock far behind the place's own time —
  a UTC clock east of Greenwich — could not be founded between the
  place's sunrise and the clock's midnight: the founder refused with an
  `INTERNAL` error that the day chosen did not hold the instant. It now
  takes the next day. **Numbers:** none that were answered before; the
  instants refused are now founded.

- **Gochar by the Ashtakavarga crosses to every binding.** `gochar: {
  instants, ashtakavarga: true }` answers each reading's seven in Node,
  Python and Dart as `reading.ashtakavarga`, and at the C boundary in
  section 55 (`gochar_ashtakavarga`); `rules.ashtakavargaGoodFrom` says
  the threshold. **Breaking, unreleased:** the Rust crate's
  `ashtakavarga::AshtakavargaRules` is folded into `GocharRules`
  (`ashtakavarga_good_from`), which `transits` now takes.

  **Numbers:** none.

- **Gochar by the Ashtakavarga** (`03-design/gochar-ashtakavarga.md`).
  `GocharRequest::with_ashtakavarga()` judges each of the seven's
  transits by the natal bindus of the sign it crosses, as Phaladeepika ch.
  23 teaches it, read on the printed page: the bindus (v. 11, good from
  five since four is a fear; `gochar.ashtakavarga_good_from = FOUR` for
  the other reading, C141), the kakshya — the eighth of the sign and
  whether its lord gave the bindu (vv. 16 to 19) — and the
  sarvashtakavarga against 28, exactly 28 reported as `EVEN` (v. 20,
  C142). `teistro-strength` gains `prastara`, which contributors gave each
  bindu, and `bindus` is now its count. Measured against PyJHora over
  3 000 drawn charts, the prastara agrees everywhere but three table
  cells, read on the page: the SDK and Phaladeepika part on one, the
  Moon's bindu from Jupiter (the 12th by BPHS, the 2nd by Phaladeepika;
  C144), and PyJHora follows a reading of its own on two.

  **Numbers:** none. `bindus` is unchanged, now counted from the prastara.

- **Gochar crosses to every binding** (`03-design/gochar.md` §6 step 3). A
  chart request's `gochar: { instants, from }` answers each chart's
  transits: in Node, Python and Dart as `chart.gochar`, at the C boundary
  as sections 53 (`gochar`, a row a chart an instant) and 54
  (`gochar_grahas`), fixed rather than ragged since the request settles
  the count. An empty `instants` is refused as `gochar.instants`.
  **Breaking, unreleased:** a `GocharReading`'s `reference` is now a
  `Reference { from, sign }`, so a reading says what it was counted from,
  and `gochar()` takes one (`Reference::moon(sign)`); `GocharFrom` moved
  into `teistro-gochar` and is still `teistro::GocharFrom`.

  **Numbers:** none.

- **Gochar, measured; its batch places the grahas without founding the
  charts** (`03-design/gochar-measured.md`, `cargo xtask gochar`). Over
  every day from 1960 to 2020 read from all twelve reference signs, each
  ordered pair of grahas obstructs every time it stands in the other's
  vedha house, or is spared by exactly the verses' exemptions and C140, or
  never stands there (Mercury and Venus never oppose the Sun); each list
  is written in the pass and held both ways. Over the recorded births,
  counting from the lagna rather than the Moon moves 53% of the verdicts.
  `sdk.chart().gochar` founded a whole chart per instant — day, houses,
  two lagnas — to read nine longitudes; the new `Founder::longitudes`
  places them at every instant in one request, each equal to the founded
  chart's to the bit, and the batch is 2.4× faster (240 instants, 110 ms to
  46 ms). A gochar envelope's steps now say what was done: no day or
  angles.

  **Numbers:** none. Every place is the founded chart's to the bit.

- **Gochar: the transits read from the natal Moon** (`03-design/gochar.md`).
  A new crate, `teistro-gochar`, reads each of the nine grahas in transit
  from the natal Moon's sign as Phaladeepika ch. 26 teaches it, read on the
  printed page: whether its house is good (v. 2), its vedha house and
  **which grahas obstruct it** after the verses' exemptions — the Sun and
  Saturn, the Moon and Mercury, each mutual (vv. 3 to 8) — the verdict, and
  whether it stands in the decanate where its transit bears fruit (v. 25).
  `sdk.chart().gochar(&natal, &GocharRequest::over(instants))` founds the
  transit charts at the natal place in one batch; `counted_from` takes the
  lagna instead of the Moon. A new `gochar` settings group carries the two
  places the text is silent: the nodes' vedha (`node_vedha`, C136) and
  whether they obstruct (`node_obstruction`, C137): the seven, and not
  each other by default, since they stand opposite and the Sun's vedha
  pairs are opposite houses, so obstructing each other would leave a node
  never good (C140; `EACH_OTHER_TOO` for the literal reading).
  `SettingsPatch::is_empty` had left the `panchanga` group out of its
  check, so a patch setting only a panchanga knob called itself empty; it
  now compares with the empty patch.

  **Numbers:** new. Every settings hash moved: the settings gained the
  `gochar` group.

- **A chart over the Surya Siddhanta is the text's, not a hybrid.** A
  chart founded over the text's provider took its planets' positions from
  the text and everything else from the SDK. A new pass, `cargo xtask
  classical-chart` (`check-classical-chart`), founds all 55 recorded births
  over the text and holds each part to the text's own answer, and now
  every part is the text's: the zodiac, the nine grahas, the Lagna and
  midheaven (III.46 to 49), the day and its horas
  (`03-design/classical-chart.md`).
  - **The zodiac and the places.** `ChartZodiac::defined` takes the
    ayanamsha and its rate from a classical provider that defines the
    member. A classical place passes the corrections step, stamped
    `corrections:NATIVE`, and the step refuses distances not in
    astronomical units.
  - **The day and the angles.** The drik solar model asks a classical
    provider for its own sunrise, and a new port override,
    `Overrides::ANGLES`, gives the text's Lagna and meridian. The nine
    house systems built from the two angles
    (`houses::FROM_ANGLES`) follow them; the thirteen that need the sphere
    are refused by name.
  - **The report.** The steps gain `zodiac`, `angles` and `day`; the
    envelope's `deviation` is filled for the first time; and
    `sdk.chart().angles` answers a classical chart's angles from its
    provider.
  - **Reaching it.** `Ephemeris::SuryaSiddhanta`, and
    `TS_EPHEMERIS_SURYA_SIDDHANTA` (3) at the C selector, give every
    binding the text by name, with parity across the four languages.
  - **A profile.** The new `surya-siddhanta` profile is
    `parashari-classical` with `frame.siddhanta = SURYA` and the text's own
    ayanamsha. The `frame.siddhanta` knob, read by nothing since it was
    added, now holds the context to the provider it opens: a modern
    engine under it is refused by name, and the text's provider under
    DRIK settings warns `classical-provider-drik-settings`.
  - **Warnings reach the result.** Settings warnings, computed and then
    said to nobody, now reach every result's envelope, which every
    binding already reads.

  **Numbers:** a chart over the Surya Siddhanta moves. Its zodiac is the
  text's precession, up to 1.6° from the catalogue's `SURYASIDDHANTA`
  member, which moves every graha; the Moon's place drops an 8.3-minute
  light time, about 0.078°; the Lagna is the text's, up to 8° from the
  spherical one and in another sign on 6 of 53 recorded births; and the
  sunrise is the text's, up to 24 minutes from the SDK's solver and in
  another hora on 6 of 53. The midnight both solar models count from is
  now exact rather than a whole second, which moved a classical sunrise
  by up to 0.48 s. No modern chart, calendar, lunisolar, panchanga or
  almanac value moved, and no existing profile's settings changed. A
  modern engine's own overrides at the chart layer are
  QUESTIONS.md Q40, since decided: the SDK's (see below).

- **Breaking:** `Rule::outcome` and `RuleResult::outcome` become `outcomes`, a
  list, because a verse may say more than one thing — Saravali ch. 37's Pancha
  Mahapurusha verses describe the native *and* count his years. `life_span()`
  and `effect()` on a rule and on a result reach either kind without matching.

- The five Pancha Mahapurusha yogas as Saravali ch. 37 gives them, and the
  named yogas of BPHS ch. 36 the language can say: Shubha, Ashubha, Gaja
  Kesari, Amala, Parvata, Chamara, Srinatha, Matsya, Koorma, Khadga, Kalanidhi,
  Kalpadruma, Lagnadhi and the three Trimurthi yogas. The SDK ships 544 rules.

  **Numbers:** every Pancha Mahapurusha yoga reproduces the engine exactly, on
  49 answers over the 93 charts; 41 of the 49 figures both carry now agree
  exactly, and the four new divergences are crux C95.

- Two predicates for everything Jaimini reads by. `rashi-aspects` is BPHS
  ch. 26's aspect of the signs, held to the table the chapter prints over all
  144 pairs; `argala` and `vipareeta-argala` are ch. 31's intervention, with
  `ArgalaPlace` pairing each intervening house to the one that obstructs it so
  a rule cannot pair them wrongly, and counted backwards from a node as the
  verse directs. Seven rules use them: ch. 29 vv. 13 to 15's graded gains of
  the eleventh from the pada of the ascendant, and ch. 39's two associations.
  The SDK ships 551 rules.

  **Numbers:** the graded gains nest as the verse says — 18 charts of the 93
  answer the first grade, 14 the intervention, 12 a benefic's, 1 an exalted
  benefic's.

- Saravali chs. 49, 50 and 51: the part of a sign that rises — two halves,
  three thirds and nine ninths of each of the twelve, a hundred and sixty-eight
  readings. They need no division chart, and the number of parts is data, so
  the chapter that does cut a sign nine ways needed no code at all.
  `readings()` is now 548 rules and the SDK ships 719.

  **Numbers:** one hora, one decanate and one navamsa rise in every chart, so
  each division answers 93 times over the 93 — which says the degree bands tile
  a sign with no gap and no overlap.

- **Strength, which is what every omitted verse wanted.** A chart may carry
  `Strengths` — a measure, each body's number and what it must reach — and
  `planet-strong`, `planet-weak` and `planet-stronger-than` read them. The
  kernel compares; it does not compute, so the measure and the reading of the
  requirement (crux C71) stay with whoever builds the chart. Strong and weak
  are two questions, not one and its negation: a chart that says nothing
  answers false to both. `Rule::reads_strength` says which rules want a chart
  that can answer.

  BPHS ch. 31's intervention is now whole — v. 4 gives two tests and either
  serves — and seven more yogas of ch. 36 ship (Kahala, Sankha, Bheri,
  Mridanga, Lakshmi, Sarada, Kusuma), together with the three Brihat Jataka
  arishtas whose escape is a *powerful* benefic, now carried as cancellations.
  The SDK ships 726 rules.

  **Numbers:** the corpus records the engine's Shadbala for 71 of the 93
  charts. Completing the intervention moved two charts into the graded gains;
  the new cancellations fire on 12 chart-rules where nothing fired before;
  Mridanga answers none of the 93.

- A nakshatra for any body: `planet-in-nakshatra` divides a body's own sidereal
  longitude, and `same-nakshatra` asks whether two stand in one. Four more of
  Saravali ch. 10's evils ship with it — the birth star identical with Ketu's,
  the Sun in a tenth of Mars or Saturn under a strong malefic's aspect, Rahu in
  an angle aspected by malefics, and the three lords combust. The SDK ships
  730 rules.

  **Numbers:** the computed nakshatra and pada agree with the corpus's recorded
  ones over all 27 nakshatras and 4 padas on each of the 77 charts that record
  one, and exactly one pair holds on each.

- **What a house says when several grahas share it** (crux C96). Reading a
  placement one graha at a time cannot say what several grahas in one house say
  together. The texts answer in four shapes and refuse a fifth, and the SDK now
  ships all four: Saravali ch. 31's 84 readings of each pair of the seven in
  each of the four angles — the only family in the corpus keyed to a set in a
  *named* house — and ch. 34's counts, three grahas in the ascendant and the
  enemies answering the number in the sixth. A pair in a named house needed no
  new predicate: a conjunction says one sign and `planet-in-house` says which.
  `readings()` is now 632 rules and the SDK ships 817.

  **Fixed:** the dwigraha pack attributed the pairwise-composition rule to
  Brihat Jataka ch. 14 v. 5. That verse says only "in the case of other
  planetary yogas the effects described shall be determined and applied"; the
  pairwise split is N. Chidambaram Iyer's note (a) on it. Phaladeepika ch. 18
  v. 5 is the verse that carries the rule, and the pack and the design page now
  say so.

  **Numbers:** Saravali ch. 31 v. 87 declines to give the same readings for
  three, four, five or six grahas in an angle, so nothing of that shape ships.
  A pair conjunct in an angle is a pair conjunct, so the four angle readings of
  a pair can never answer more charts than Brihat Jataka's one reading of it —
  which the test holds for all 21.

- **A house read whole.** `Evaluator::house_reading` gathers everything bearing
  on a house — its sign, the grahas standing there, every rule that held whose
  participants stand there — and the `Composition`s the texts give for reading
  them together. A composition is not a reading: it says nothing of the native,
  only how what held is to be taken, and it carries its verse. Six ship, in
  four kinds: `Compose` (Phaladeepika ch. 18 v. 5), `Arbitrate` (ch. 22 v. 19,
  BPHS ch. 79 vv. 2 to 3, Saravali ch. 34 v. 66), `Modulate` (ch. 34 v. 65) and
  `Refuse` (Saravali ch. 31 v. 87). Saravali ch. 19 v. 8's five-or-six-together
  reading ships beside them. The SDK ships 818 rules.

  **Numbers:** 48 of the 1116 houses of the corpus hold three grahas or more —
  35 with three, 10 with four, 3 with five — which is exactly the case a
  reading of one graha at a time cannot answer and the case the texts decline
  to write. Over the 93 charts a consumer receives 4913 results gathered under
  a house and 455 statements of how to read them together.

- **The ascetic yogas of BPHS ch. 79**, the first rules strength unlocked and
  the sharpest measurement the corpus has given. The yoga forms when four or
  more grahas *possessed of strength* share a house, and the native takes the
  order of *the strongest of them alone*; vv. 6 to 8's three further figures
  ship beside them, and v. 4's cancellation with them. Saying "the strongest of
  these" needed no predicate: it is `not` of a `for-any` over `same-sign` and
  `planet-stronger-than`. The SDK ships 829 rules.

  **Numbers:** the recording engine writes the same seven as "this graha shares
  a sign with three others" and answers 34 chart-rules over the 93 where the
  verse answers 1 — and on the one chart that satisfies the verse it fires four
  at once, giving the native four holy orders where Parashara gives him one.
  Crux C97.

- `Evaluator::house_readings` evaluates each rule **once** and hands its result
  to every house its participants stand in, where it had evaluated every rule
  twelve times. A test holds the whole-chart path to the one-house path
  reading for reading.

- Saravali ch. 10 v. 14, the ascendant in a Nigala, Sarpa, Pakshi or Pasa
  decanate, which had shipped as a refusal for want of a catalogue.
  Phaladeepika ch. 3 vv. 13 and 14 give the catalogue in the verse, so the rule
  ships — and with it the finding that **no two texts agree on which decanates
  are the serpent's** (crux C98). It needed no divisional chart: a decanate is
  a sign and a third of it. The SDK ships 830 rules.

- **The rules kernel is reachable.** Until now the only crate that depended on
  `teistro-rules` was `xtask`: every test passed, every gate was green, and 830
  shipped rules could not be called by any consumer. The façade now depends on
  it, re-exports it as `teistro::rules`, and adds `teistro::rule_chart` — the
  join from a chart the SDK computed to the chart the rules read. It leaves
  empty what it cannot fill (the SDK computes no chara karakas) and refuses a
  graha the foundation or the states do not carry rather than defaulting it.

  **Numbers:** `crates/sdk/tests/rules.rs` founds the corpus's first chart with
  the built-in ephemeris, joins it and reads it; the navamsha the bridge
  computes is the D9 the conformance corpus recorded for that chart, body for
  body.

- Saravali ch. 34's readings of a **named set of grahas in a named house** —
  the rarest shape the texts carry and the one a reading of one graha at a time
  cannot say. Fourteen ship: the named triple in the second (Mars, Saturn and
  the Sun), the same under a weak Moon's aspect, named pairs in the second and
  the seventh, Saturn standing *alone* in the second, and Saravali's Lagnadhi
  from the sixth against Parashara's from the seventh. `HouseReading`, `Held`,
  `Composition` and `Kind` now serialise, as a rule result already did. The SDK
  ships 844 rules.

  **Numbers:** over the 93 charts the named triple in the second never happens
  and the named pair in the seventh happens seven times — thirteen answers
  between every named-set-in-a-named-house rule the texts carry, which is how
  rare the shape is.

- **`Readings::TEXTS` now says what the texts say.** It claimed to be the
  texts' reading wherever a text settles one, and was a single field. Two more
  are settled: the nodes' motion, which BPHS ch. 31 v. 6 states plainly and
  which the intervention's backward count already rests on, and which house a
  body is in, which the verses count as whole signs from the lagna where
  `Recorded` follows whatever the caller's chart carries.

  **Numbers:** neither moves an answer over the 93 charts — no rule the SDK
  writes asks whether a node is retrograde, and every house the corpus records
  is already whole-sign. `crates/rules/tests/readings.rs` measures both flips
  at zero and pins the fields, so a silent reversion fails rather than passing
  on a corpus that cannot see it.

- Four invariants over the whole shipped set, which no pack can check for
  itself: a key names one rule, every rule reads back as itself through the
  language, every rule is evaluable, and the categories are a closed vocabulary
  of twenty-seven. Key uniqueness is the load-bearing one — a cancellation
  names another rule by key.

- BPHS ch. 44 vv. 38 and 39, the fate of the corpse, read from the
  twenty-second decanate: a benefic's decanate burns the body, a malefic's
  throws it in water, a mixed planet's lets it dry, a serpent's gives it to the
  animals. It needed no new reference — twenty-one decanates are seven signs,
  so the twenty-second is the eighth house's sign at the lagna's own third. The
  SDK ships 848 rules.

  **Numbers:** exactly one of the three lord-kinds answers each of the 93
  charts, so the benefic, malefic and mixed split is exhaustive and disjoint;
  seven charts take the serpent reading beside it. The serpent list is BPHS's
  own (v. 40), not Phaladeepika's, so crux C98's anticipated table is *not*
  extracted: the two rules cite different texts, and a shared table would have
  coupled them into one answer the sources do not give.

- The composers' first step (`03-design/interpret-composers.md`, built):
  `crates/interpret` gives a **narrative plan** — `Plan`, an ordered list of
  `Item`s, each a message key and its slots — and `placements`, which says
  where each of the nine grahas stands and who shares a sign, from the rules
  kernel's own `RuleChart`. A plan holds no words, reads and writes as JSON,
  and is the same bytes for the same chart, so `sdk.intl` renders one plan in
  every locale. `teistro_intl::Value` reads and writes JSON, because a plan
  that cannot be written down cannot be stored, sent or held by a golden
  file — and it does so in the shape **the C boundary has always taken**:
  text, a number and a list as themselves, and everything else as one
  `$`-tagged object, `{"$entity": "graha.SUN"}` and the four beside it. One
  shape, written once in `teistro_intl::wire`, so a binding can hand a plan's
  slots straight back to `ts_intl_render` without converting them first; the
  boundary's own hand-written reader, ninety lines that knew the same five
  tags, is gone, and its test passes unchanged against the shared one.
  `cargo xtask interpret` measures it and `check-interpret` holds the page.

  A second composer, `readings`, says what each rule a chart held says: its
  verse's statement, who took part with a verb that agrees, whether a
  cancellation moved it and how grave it is. It brings `sdk.reading`, six
  messages in English and Nepali, built on the **typed** accessors the intl
  generator already writes — so a message that gains or loses a slot stops
  the composer compiling, and `KEYS` is the messages' own constants rather
  than a list of strings beside them. The verse's own statement is not
  translated: it crosses as a slot in the words the rule cites, because a
  machine translation of a cited text would be worse than the visible seam.
  `LifeClass::key` and `NetStatus::key` join the kernel, each held to what
  serde writes by a test, so a message selects on one list and not two.

  The façade carries it: `sdk.interpret().placements(&document)` is a ninth
  area — the first that is **Rust only**, since a plan has no crossing of its
  own yet — `teistro::{Plan, Item}` and `teistro::interpret` are re-exported,
  and a tenth worked example says one birth record in English and in Nepali,
  run by `check-rust` like the rest.

  **Numbers:** none move. The placements composer adds no message:
  `sdk.reason` already carried `grahaInRashi`, `grahaInBhava` and `occupants`
  in both strict locales. Over 93 recorded charts and five shipped rule packs
  the two composers write 8347 items, and all 16 694 renderings — every item
  in each strict locale — answer from that locale's own message with nothing
  to warn about. 2449 of those items carry the verse's own words untranslated,
  and the measured page says so rather than letting a reader mistake the seam
  for a defect. What the placements composer cannot say is counted: the lagna
  stands in every chart and in none of its items, one a chart, because those
  messages read a graha and the lagna is `point.LAGNA` — it does take part in
  a reading, where the message names no kind. One measured number moves
  the other way: `ts_intl_render` reaches two crates where it reached three,
  because reading a parameter no longer needs the calendar.

- **A library built at an ephemeris tier could not be asked for it.**
  `teistro-ffi`'s tier features forwarded to the façade without turning on
  the boundary's own `builtin-ephemeris` — `builtin-standard =
  ["teistro/builtin-standard"]` — and that feature is what its `#[cfg]`
  guards read. So `--features builtin-compact`, `builtin-standard` and
  `builtin-full` each linked a library with a built-in ephemeris underneath
  and refused `TsEphemeris::Builtin` as `UNSUPPORTED`: `ts_context_new`
  answered "this build of the library has no built-in ephemeris" to a build
  that had one. The façade's own four features were written the right way
  next door. Each tier now names `builtin-ephemeris` as the façade's does,
  and `check-lints`' `a-tier-turns-on-its-base` reads the sources and the
  manifest together, so only a crate that gates on the feature is held to
  it and one that starts gating cannot forward without it.

- **Eighteen of the twenty-five untouched members are untouched no
  longer**, and the tests that reached them are real coverage rather than
  a number being chased.

  Python had never read an **almanac day** beyond the limbs its example
  prints: its ayana, the direction not to travel in, the signs the
  luminaries stood in, Brahma muhurta, panchaka, the muhurta yogas, the
  window a day's spans are clipped to and the range a per-day list
  occupies were decoded by nothing. It had never read a **founded chart's
  own day** either — which arc of it the instant fell in, how far through,
  the lagna at the sunrise that opened it, the ayanamsha applied — nor the
  twelve bhavas of the **chalit** beside the ones under the placement
  system. Two tests now do, and Python drops from 22 untouched to 4.

  Node and Python's `FrameArea` had never been used: both tests
  round-tripped a frame through the free functions and never through the
  area a consumer with a context reaches for. Both assert it now, and that
  the two paths agree.

  Four more followed: Node's batch never answered a **registered dasha
  system's key by its id**, nor did an almanac ever say where one day's
  rows of a per-day list begin and end; Python had never read a **varga
  placement's** own question — whether the division left a body in the
  sign it was already in, which the D1 always does and a D9 rarely — nor
  the **last error** a refusal leaves on the context.

  **Three of 216 are left, and all three are the same thing**: `callJson`,
  `call_json` and `manifest_json`, the engine passthrough's JSON forms,
  which need a real engine the workspace does not carry. Node is now
  exercised member for member.

  The page reads a **fourth** surface: the Rust areas the bindings' layer
  classes mirror. All 45 of them were already exercised, which is the
  contrast worth having on the same page — the surface the SDK's own tests
  use was whole, and the three that mirror it were not, which is exactly
  why nothing noticed.

- **A page measuring what each binding's own surface has ever been used
  for.** `entry-point-is-reachable` holds that every boundary function is
  *placed* in a binding — exposed, declared, callable — and says nothing
  about whether anyone has called it. That difference cost a whole corpus,
  so `cargo xtask exercised` asks the other question of the layer no
  generator owns: of the members each hand-written binding declares, how
  many does anything in that binding's own tests or examples name?

  **25 of 171 are named by nothing**, and they are listed rather than
  counted: `dashaName` and `range` in Node, `callJson` in Dart, and
  twenty-two in Python. A member that stops being exercised changes the
  page, and one that starts changes it too — the Node frame area's `pack`
  and `unpack` came off the list in this change, because the test that
  round-trips a frame through the free functions now does it through the
  area a consumer with a context actually reaches for.

  A member counts as exercised when its name appears after a dot anywhere
  in the tests or examples, so a property read counts as much as a call
  and the count errs towards *exercised* — a member the page names is
  therefore one nothing touches.

  Getting the three extractors honest took five passes, and each correction
  is in the code: a Dart getter's body (`Foo get x => jsonDecode(y)`), a
  local helper inside a method, and a multi-line call all read as
  declarations until the rule required a **member's own indent** and a
  **return type**; a local function inside a *top-level* function needed
  the enclosing **class** tracked; and tracking it by column zero shut
  every class at its first blank line, which the page's own claim caught by
  reporting a layer with no members at all. A measurement with noise in it
  is worse than none, because the list is the thing a reader acts on.

- **Every binding can read a reading now. None could before.** No binding
  test or example had ever called `loadPack` — the function was generated
  into all three and executed from none — so nothing had shown that the
  path only half worked. The bytes crossed and the record landed, and then
  each binding's generated entity decoded the six forms `i18n/` declares
  and **dropped every other one**. A `phala`, a `timing`, a `namakarana`
  arrived at the boundary and was thrown away on the way out: the whole
  999-record corpus was unreachable from Node, Dart and Python.

  A record's forms are an **open** set, so each binding's entity now
  carries a `forms` map of every form beside its named fields:
  `entity.forms.phala`, `entity.forms['phala']`, `entity.forms["phala"]`.
  The named fields stay, because they are the ones `i18n/` guarantees and
  they type-check. `forms` is a **reserved form name** — a record with a
  form called that would shadow the map in three languages at once.

  Each binding's tests now load a fixture pack that lays one form over
  `graha.SUN` and read it back, asserting the counts the record returns
  (`entries`, `replaced`, `merged`) and that the shipped name survived
  beside the new form. The fixture is written by the same
  `blob_fixtures` example the three gates already run, so no gate gained
  plumbing.

- **A lint holds every composer to every binding.** A `PlanRequest`
  crosses the boundary as JSON rather than as a struct, so none of the
  three bindings generates its plan surface from the API description: each
  spells the record itself, which is three copies of one list that nothing
  held together. Two composers in a row had to be remembered into three
  files by hand.

  `composer-reaches-every-binding` reads `PlanRequest::MEMBERS` and
  requires each name in **both** declarations of each binding — the request
  a caller fills in and the record of plans it gets back — because one
  without the other is a composer that can be asked for and never read, or
  read and never asked for. It reads the declarations by their anchors
  rather than counting words, because `chalit` and `houses` are also names
  of chart sections and a substring count says nothing.

  No other gate sees this failure: `check-parity` compares the values a
  scenario answers, and a composer nobody can ask for answers nothing. The
  lint was proved red by removing one member from one binding before it was
  believed.

- **The reading corpora tell a consumer how to use them.** Two roots of
  649 and 350 records a locale sat in `packs/` with nothing but the design
  pages to explain them: no README, and the top-level one never mentioned
  them. `packs/README.md` says what they are, why they are not in `i18n/`,
  the one command that builds their packs, how each of the four bindings
  loads the bytes, and that a record **merges** rather than replaces.

  The documentation gate could not have seen such a file: `markdown_files`
  walked `docs`, `rfcs`, `.github`, `fixtures`, `spikes`, `adapters` and
  `crates`, and `packs` was not among them — so a README there would have
  rotted unread, which is the trap this project has hit before. The gate
  walks `packs` now, and 326 files pass instead of 325.

- **A fifth locale for both reading corpora, derived rather than
  translated — and the defect deriving it found.** `sa-Latn` is `sa-Deva`
  in Latin script, as it already is in `i18n/`. Transliterating a corpus of
  **prose** through the same path showed that it **title-cased every
  word**: right for a name (`Aśvinī Kumāra`, which is how the sources' own
  `iast` forms are written) and wrong for a passage, which came out
  `Gururlagne Rājayogakārakaḥ. Prajñāvān, Dhārmikaḥ` where the text says a
  sentence.

  Casing is now **declared by the caller** — `derive::Casing::{Names,
  Sentences}`, and `teistro-intl derive --prose` — because the source
  script carries no case and nothing in the text could tell a two-word
  passage from a two-word name. A rule that counted words would be the
  inference this project refuses elsewhere. Sentence casing capitalises
  the first letter of the text and of each sentence after it, treating the
  danda as the stop it is, and touches nothing else.

  Both corpora now carry `packs/readings/sa-Latn` and
  `packs/states/sa-Latn`, and `check-state-readings` re-derives each and
  holds the checked-in files against it, exactly as `check-intl` does for
  `i18n/sa-Latn`. Every claim on both measured pages holds with the fifth
  locale: 1 750 records, 4 850 forms answering from loaded packs, and the
  readings of a rule still standing under the state readings laid over
  them.

- **A tenth composer, `chalit`: where the two house readings disagree.** A
  chart places every graha twice — under the placement system, which is
  what most of the tradition means by "in the seventh", and under the
  chalit, which reads the cusps — and keeps both without recomputing
  either. They differ for **135 of 675** placings in the recorded corpus
  and nothing said so. `sdk.reason.chalitShift` says it: *Sun in house 2 by
  sign and house 1 by chalit*, *सूर्य राशिले २ भावमा, चलितले १ भावमा*.

  **It says only the grahas that differ.** Agreement is the ordinary case
  and an item a graha would bury the disagreement in eight repetitions of
  it; a chart whose readings agree composes to nothing here, which is the
  answer and not a failure. The measured page holds the composer's item
  count against the corpus's own `shifted` list in both directions, so a
  composer that said one shift too many or too few changes that page.

  It reads the chart's own grahas rather than the rules' chart, which
  carries one house a graha — the façade is held by a test to adapt and
  never re-derive — so it is a composer of its own, needs **no section**,
  and is a tenth member of `PlanRequest`, off by default and present in all
  three bindings.

- **The houses say the sign each bhava falls in, beside its lord.** A
  `Bhava` carries the sign its **middle** falls in and the graha that rules
  that sign; for three composers the plan said only the second.
  `sdk.reason.bhavaInRashi` says the first, so `houses` emits two items a
  bhava — *the 1st house in Pisces*, *पहिलो भाव मीनमा*.

  It cost **no new vocabulary**: a `Rashi` is catalogued and named in every
  locale, and the ordinal shape is the one `grahaInBhava` already had
  translated in both strict locales. The composer repeats the record rather
  than choosing between a house's middle and its cusp — they differ only
  under an unequal division, and every division the corpus records is
  whole-sign, so the page says it cannot tell them apart rather than
  claiming a branch it has not exercised.

  What a bhava knows besides — its quadrant, and whether it is a trine, a
  house of difficulty or one that grows better with time — stays unsaid for
  a reason now named rather than assumed: `Quadrant` is a Rust enum and the
  rest are predicates, so none is a catalogue member and a message would
  need words no locale here has been given.

- **The strengths say whether a graha is strong enough, and never say
  "strong".** The Shadbala carries two facts about each graha — the rupas
  it scores and the rupas its text requires, beside whether it reaches them
  — and for four composers the second crossed in the document and was
  absent from the plan, counted at 341 of 497 grahas.
  `sdk.reason.strength.meets` says it, so `strength` now emits two items a
  graha: *Mercury falls short of the 7.00 rupas its text requires*, *बुधले
  आवश्यक ७.०० रूपा पुग्दैन*.

  It names the **requirement** and not a verdict. "Strong" is a word the
  tradition spends carefully and no locale here has been given it; what the
  Shadbala computes is a number and a comparison, so that is what the
  message says. The two items sit together, score then sufficiency, so a
  consumer filtering to `score` still reads the ranking in the items'
  order.

- **The lagna is said.** It stands in every chart and was in none of the
  placement items, because `grahaInRashi`, `grahaInBhava` and `grahaAt`
  read a `Graha` and the lagna is `point.LAGNA` — 93 items a corpus, one a
  chart, unsaid for six composers and counted on the measured page the
  whole time. Two new messages read a **point** instead
  (`sdk.reason.pointInRashi`, `sdk.reason.pointAt`), and `placements` and
  `positions` say them.

  It cost two sentences a locale rather than a translation project,
  because both strict locales already name eight members of the `point`
  kind — the ascendant, the five upagrahas, Gulika and Mandi — so the
  vocabulary was bought before the frame was written. The messages are
  general, so a composer that one day places Gulika says it through the
  same key.

  The lagna is said **first**, because it is what the rest of a chart is
  read against, and by its **sign alone**: its bhava is the first by
  definition. A plan of placements is one item longer, and a plan of
  positions too; 93 charts now compose to 20 406 items and every one of
  the 40 812 renderings answers from its own locale with nothing to warn
  about.

- **The three inauspicious kaalas, and one alias table instead of two.**
  The previous entry's own prose said the `-kaal` families key onto
  subjects the SDK has not modelled. Checking rather than believing it
  found `kaala` is a catalogue kind whose three members —
  `RAHU_KAALA`, `GULIKA_KAALA`, `YAMAGHANDA` — the SDK computes on every
  day it builds an almanac for. The whole gap was spelling: no
  normalisation turns `yamaganda` into `YAMAGHANDA`. Three written aliases
  closed it, and `inauspicious-kaal` is mapped.

  Its other two keys are refused by name for reasons that had to be
  checked too: `dur-muhurta`, because the SDK divides the day into
  muhurtas without naming any of them, and `varjyam`, because it computes
  no such window. Its sibling `auspicious-kaal` stays unmapped for the
  corrected reason — Abhijit and Brahma muhurta **are** computed
  (`panchanga::Muhurtas`), but as fields rather than catalogue members, so
  there is no key space to migrate into and a kind naming them is a
  catalogue decision with its own sourcing.

  The twelve lagna signs and the three kaalas are now one
  `migrate::STATE_KEY_ALIASES` keyed by category, where there had been a
  table for the lagnas and a branch in the resolver for them. 26
  categories map, 425 readings into 350 records a locale, 12 left.

- **A state category may name more than one catalogue kind, and a key with
  no subject is refused by name.** `planet-condition` is the case that
  asked for it: a graha's condition is a `dignity` where the sign gives it
  (`EXALTED`, `OWN_SIGN`) and a `state` where the sky does (`COMBUST`,
  `RETROGRADE`), and the engine keeps both in one table. A category now
  carries the kinds its keys may name and a key must name **exactly one**
  member of them — none means the SDK has no subject for the reading, and
  two would be an ambiguity the table has to settle rather than something
  to pick between. `shadbala-strength` and `muhurta-factor` will want the
  same widening when something says them.

  Its eighth key, `COMBUST_CANCELLED`, names nothing: the SDK computes
  combustion but not its cancellation. `migrate::STATE_REFUSALS` carries it
  with that reason and the gate holds the list **both ways** — a key there
  that names a member now fails, and a key that names none and is not there
  fails. Without it a corpus with one known gap would fail its migration on
  every run, and the pressure would be to widen the check rather than to
  record the gap. 25 categories now map, 422 readings into 347 records a
  locale.

  **Two shortfalls this corpus creates rather than closes are now
  measured.** 26 readings land on a record the base locale does not
  **name** — five special lagnas, three `state` members and the 18 rules
  that had no reading — because `entity-names.md` §4 refuses a translated
  stub and those kinds have no vetted table: the reading answers and the
  subject's own name does not. And 211 of the 422 readings have no composer
  that says them. Both can only shrink, and both are counted on the page
  rather than described.

- **A ninth composer, `phala`: the first that says what a *corpus* carries
  rather than what the SDK computed.** It says the reading a loaded pack
  holds for this chart's subjects — a graha in a bhava, the lagna's sign,
  and each limb of the panchanga — through six messages under `sdk.phala`
  in English and Nepali. It is a member of `PlanRequest` off by default and
  is **silent until a pack of state readings is loaded**, so a chart
  composes to exactly the plan it did before until a consumer asks for the
  words. Over the recorded corpus it says 930 items no composer could say
  before.

  `Vocabulary`, the trait a composer asks before choosing what to say, was
  spelled for one subject (`has_reading(rule)`). A second subject made it
  the general question it always was: `has_form(key, form)` over a
  catalogue key, with `has_reading` the spelling that names a rule's
  record. Existing implementations keep working through the provided
  method.

  `examples/phala.rs` runs the whole path: load both corpora, compose, say
  it in English and Nepali, then read a record that two corpora describe —
  `nakshatra.ASHWINI` with its `name`, its `iast`, its `phala` and its
  `namakarana` together, which is the merge on load seen from the outside.

- **The state readings: a reading for what a chart *is*, not only for what
  it triggers.** The baseline engine exports one `STATE_INTERPRETATIONS` of
  38 categories and 554 records — a graha in a bhava, a nakshatra, a tithi,
  a lagna, a dosha's timing — in the same four languages and the same
  shape the rule readings use. **24 of the categories key onto subjects
  this SDK already has**, and 216 of their 217 keys are the catalogue's own
  spelling character for character; the one exception is an alias the
  catalogue already carried. They are migrated into `packs/states/`,
  **loaded rather than embedded** for the reason the rule readings are, and
  measured by `check-state-readings`. Only two mappings are written by
  hand, and each is a list rather than a rule: twelve lagna signs, because
  stripping a prefix would work for all twelve and mis-file the thirteenth
  silently, and nine graha abbreviations for the one composite key.

  Every shipped rule now carries text in all four languages: 639 a reading,
  and the 18 that had none a `timing`. The measured page prints those apart
  because a timing says when a dosha acts and not what it means.

  **`Intl::load_pack` lays an entity record over the one standing rather
  than replacing it.** This is a behaviour change and a fix: a pack
  carrying one form meant to add that form, and replacing left the record
  with that form **and nothing else** — no name, no transliteration, no
  glyph. A form the file carries is now the file's, a form only the
  standing record carries is kept, and the gender and glyph are the file's
  where it has one; a message entry still replaces, because a message is
  one string and has nothing to merge. It matters because a consumer's own
  pack is the supported way to change what the SDK says, and because two
  corpora now describe one subject: 48 of the states corpus's subjects are
  described by more than one category. `IntlLoaded` reports `merged` beside
  `replaced` in Rust and in all three bindings; the field took the
  `reserved` word `ts_intl_loaded` already held, so the ABI did not grow.

  An **overlay** root — one whose records add a form to records another
  root names — also relaxed three rules that had only ever seen complete
  roots: an entity is recognised by its shape (an object whose values are
  all text) rather than by carrying a `name`, a `name` is owed by a locale
  that declares `strict` completeness rather than by every record, and a
  form name is a `camelCase` word rather than lowercase letters, so
  `phalaProse` and `ishtaDevata` are names a form may have.

  The catalogue gained its **second open kind**, `graha_bhava`, for the one
  genuinely composite key, and open kinds moved from a `const` inside the
  generator into `catalogue/*.yaml` beside every closed kind's file. A kind
  costs the bindings nothing: only a closed kind's members become an enum
  at the boundary.

- **A seventh and an eighth composer, `conditions` and `karakas`: every
  fact a placement carries is now said.** A `Placement` is nine facts.
  `placements` said the sign and the house and `positions` the longitude;
  the other six had no message in any locale, and the measured page had
  counted them for three composers running. `conditions` says four — the
  dignity, the navamsha sign, the vargottama that sign may make, the
  retrogression and the combustion — and `karakas` the two chara karakas.
  Neither costs a request a section: both read the same graha states
  `placements` reads, so one knob now serves four composers.

  **The second time translation debt was spent, and it cost much less than
  the first**, for a reason worth stating as a rule: **where a composer says
  a catalogued value, the vocabulary is already bought.** Four of the seven
  new messages carry a dignity, a rashi or a chara karaka as an `:entity`
  slot, and `sdk.entity` names those in all five shipped locales — so only
  a condition with no value to name had to be written: वक्री, अस्तंगत and
  वर्गोत्तम, the tradition's own terms, flagged for the native review `ne`
  and `hi` already wait on.

  An entity slot is also the **typed** one, and that is not only ergonomics.
  The generated `sdk.condition.dignity` takes a `Dignity`, not a string, and
  renders each member's own word. Eleven `.match` arms with a catch-all —
  the shape `aspects` uses for `Strength`, which is not catalogued — would
  have read a twelfth member as the eleventh, and `Dignity` is
  `#[non_exhaustive]` with members appended by the catalogue. The message
  cannot go wrong by standing still.

  **A dignity is said of every graha, `NEUTRAL` included**, where `aspects`
  skips `Strength::None`. The two look alike and are not: no aspect is an
  absence, and its catch-all would have said "fully" of it, while *sama* is
  a dignity the texts name. The three conditions that **are** absences —
  not retrograde, not burnt, not vargottama — are said only where they hold.
  Vargottama stands beside the navamsha rather than instead of it, for the
  reason `mutual` stands beside its two casts: the fact is the sign, and the
  name is what the texts read.

  **`karakas` emits both schemes because they disagree.** Over the corpus's
  93 charts the seven-karaka scheme and the eight give a graha the same
  karaka 326 times and a different one 325, and the eight rank 93 grahas the
  seven do not rank at all. Emitting one would have chosen for the consumer
  in half of all cases, so both are emitted and **the key** says which —
  `ofSeven`, `ofEight` — so filtering by key gives one scheme whole rather
  than reading a slot to find out. Which order the eight are ranked in stays
  the chart's: `rule_chart` follows BPHS ch. 32 and
  `RuleChart::with_chara_karakas` switches to the recording engine's.

  **The corpus settled a question the design page would otherwise have
  guessed.** Three quarters of the retrogressions these charts hold are the
  nodes' — 182 of 243 — which looked like a tautology worth skipping. It is
  not: 2 of the 93 charts record Rahu and Ketu **direct**, and both are
  `--true-node` variants, of the 6 the corpus holds. The true node turns and
  the mean node does not, so the condition carries information and is said.

  `PlanRequest` gained the two members, and with them a `MEMBERS` list the
  refusal quotes and a test holds against the record's own serialisation,
  both ways. The hint it printed had gone stale one composer earlier — it
  still named five when there were six — which is exactly the shape a list
  written by hand beside a struct takes.

  **Numbers:** none move. 93 charts now compose to 19 061 items, up from
  15 577, and all 38 122 renderings still answer from the strict locale's
  own message with no fallback and nothing to warn about. 21 of 28 messages
  are emitted, across `sdk.aspect`, `sdk.condition`, `sdk.karaka`,
  `sdk.reading` and `sdk.reason`.

- **A sixth composer, `aspects`, and the first whose messages were written
  for it.** Which graha looks at which and how strongly: a `cast` item for
  every drishti a chart holds and a `mutual` item for every pair that looks
  back. Four composers shipped free because the packs held a message nobody
  read and the fifth exhausted them, so **this is where the translation debt
  is first spent** — `sdk.aspect` is a namespace of two messages added in
  English and in Nepali, because no locale carried a word for a drishti: not
  "looks at", not a grading, not the relation.

  **The terms are the tradition's, not a translator's guess.** पाद, अर्ध,
  त्रिपाद and पूर्ण दृष्टि for the quarters a drishti is counted in, and
  परस्पर दृष्टि for a mutual one, so the native review the roadmap already
  requires for `ne` and `hi` is checking grammar and register rather than
  vocabulary. The precedent is `sdk.reading`'s six, written the same way and
  flagged the same way.

  The grading belongs to the message: `Strength` is not a catalogued entity,
  so `cast` selects on the slot as `sdk.reading`'s `lifeClass` does, with
  arms spelled exactly as `Strength::key()` writes them. `Strength::None` is
  never stored by `Aspects` and the composer skips it anyway, because the
  catch-all arm is `FULL` and a catch-all that would say "fully" of no
  aspect at all is worth one branch to make unreachable.

  **`mutual` is a typed pair rather than a list.** It began as
  `{$grahas :list}`, which generated `Vec<crate::Value>` and rendered "Sun
  and Saturn" beside `cast`'s "the Sun casts…"; two entity slots generate
  two `Graha`s, read better and match `Mutual { first, second }` exactly.

  `Aspects::mutual()` took each pair once by the foundation's order. That
  rule is a property of a **set of relations** and not of the container, so
  it moved to `aspect::mutual_pairs` over a slice and `Aspects::mutual()`
  delegates to it — the composer, the façade and the measured pass now share
  one implementation instead of three.

  **Numbers:** none move. 93 charts now compose to 15 577 items, up from
  10 581, and all 31 154 renderings still answer from the strict locale's
  own message with no fallback and nothing to warn about.

  The coverage table that was supposed to catch a message left unread almost
  missed this one: it named `sdk.reason` and `sdk.reading` rather than
  deriving them, so a whole new namespace fell outside its own scope. It now
  takes the namespaces from `KEYS`, so a composer over a new one widens the
  check by itself — 14 of 21 messages emitted, across `sdk.aspect`,
  `sdk.reading` and `sdk.reason`.

- **A consumer's own composer is settled for v1.0 — by testing the promise
  rather than by building a registry.** `03-design/interpret-composers.md`
  §8 said a registry cost nothing to add once a second composer existed to
  prove the interface. Five now exist, and what they proved is that the
  registry was the wrong thing to reach for.

  The extensibility table's promise is *a narrative plan function (Rust)*,
  and it was **already kept**: `Plan`, `Item`, `TypedMessage`, `params` and
  the generated `messages` tree are published through `teistro`, and a
  composer is a function returning a `Plan`. `crates/sdk/tests/plans.rs`
  now writes one with the published surface alone — the grahas sharing the
  Moon's sign, which no shipped composer says — concatenates it with the
  SDK's own and renders the whole plan, so the table's row is a gated fact
  rather than a claim.

  A registry would buy one thing only: naming a consumer's composer **at the
  boundary**, which is the v1.x declarative plan. That trades against
  `interpret_json` refusing an unknown member by design, so it is a decision
  and not a detail. And if it is built, **the subject is not `&Document`**:
  four of the five take a document at the façade, and `readings` takes a
  `RulesReading` because a rule's answers are not in the document and never
  will be. A registry keyed on the document would exclude exactly the
  composer a consumer most wants to extend — the one that says what its own
  rule pack found.

  **The test falsified the documentation on its first run.** Two pages said
  an unknown key surfaces as `Rendered::is_fallback`. It does not:
  `is_fallback` means a *fallback locale* answered, while a key no locale
  carries at all is not a fallback because nothing fell back — it leaves
  `resolved_from` empty, and `Intl::has` answers before rendering. The
  measurement pass had always checked both; only the prose conflated them.
  Both pages now name the right field, and the test names both failures.

- **A fifth composer, `positions`**, and the last the shipped packs can
  carry for free: where each graha stands **to the degree**
  (`sdk.reason.grahaAt`, "Mars at 12°35′ Scorpio" and
  "मंगल १२°३५′ वृश्चिकमा"). It reads what `placements` reads, so it costs a
  request no section of its own, and `grahaAt` was already carried by both
  strict locales, hand-translated and tested, and read by nothing.

  **It is a composer rather than a line inside `placements`** because
  `grahaInRashi` says the sign and `grahaAt` says the sign *and* the degree:
  one subsumes the other, and a composer emitting both would repeat itself
  once a graha. Apart, the precision is a knob — a narrative report asks for
  `placements`, a position table asks for `positions`, and a consumer asking
  for both can see that it pays for the sign twice. It does not emit
  `sdk.reason.exactLongitude`, which renders a longitude alone
  ("222°34′35″"): that is a fragment a consumer formats with and not a
  sentence a plan says, the line `strength` drew at `strength.rank`. The
  rule has now held twice and is stated as one.

  **The measured page now says where the composers stop.** A placement is
  nine facts; three are said, and the six that remain have no message in any
  locale. Over the 837 grahas the corpus places: 243 stand retrograde, 66
  are burnt by the Sun, 534 hold a dignity that is not neutral, 106 are
  vargottama, 651 carry a chara karaka — and the plan says none of it. That
  is not a gap in what the SDK computes but in what a locale can say.

  **Numbers:** none move. 93 charts now compose to 10 581 items, up from
  9744, and all 21 162 renderings still answer from the strict locale's own
  message with no fallback and nothing to warn about.

  With it the free pool is empty, and the page **decides** that rather than
  the prose claiming it: it now lists every message the base locale carries
  under `sdk.reason` and `sdk.reading`, says which composer emits it, and
  prints any that is neither emitted nor given a reason as unaccounted.
  Twelve of nineteen are emitted; the seven left are two fragments
  (`exactLongitude`, `strength.rank`), a fact about the zodiac rather than
  a chart (`rashiNature`), a count of what `occupants` already names
  (`conjunction`), and the packs' three example messages. **The next
  composer must therefore be given a key that does not exist yet**, which
  is a translator's decision and the maintainer's call — the largest gap
  being the drishti, a whole computed section (`Document.aspects`) that no
  locale has a word for.

- **A fourth composer, `houses`**, and the first to say what a graha
  *rules* rather than where it stands: the lord of each of the twelve
  bhavas, the first house first (`03-design/interpret-composers.md` §4).
  Lordship is the relation the rest of the tradition is read through, and no
  other composer said it — `placements` says where a graha stands, and the
  two are different facts about the same graha. Like `placements` and
  `strength` it adds **no message**: `sdk.reason.lordship` was already
  carried by both strict locales, translated by hand, and read by nothing.
  It reads `Document.houses`, which the boundary computes for it, so
  `interpret_json` gains `"houses": true` and `sdk.interpret().houses(…)`
  answers in Rust.

  **It carries the largest silence of the four, and the page counts it.** A
  bhava also knows the sign it falls in, which third of the wheel it stands
  in and whether it is a trine, a house of difficulty or one that grows
  better with time; a chart knows which bodies fall in a different house
  under the chalit, and whether the division came back degenerate. No locale
  carries a message for any of it, so the plan claims none of it: the corpus
  records a division for 75 of the 93 charts and, for those, 135 of 675
  placings shift under the chalit — and the plan says not one of them.

  It also corrected this design's own page. The page claimed the corpus had
  no unequal division to try the "the bhava's sign is its *middle*'s sign"
  branch on; the conformance repository records twenty systems' cusps per
  chart and eight charts selected under Placidus, two of them degenerate.
  What is true is narrower: none of those eight is in the yogas corpus the
  composer is measured over, so all 75 charts it reaches are whole-sign,
  where cusp and middle coincide. The page now says that instead.

  **Numbers:** none move. 93 charts now compose to 9744 items, up from 8844,
  and all 19 488 renderings still answer from the strict locale's own
  message with no fallback and nothing to warn about.

- **A third composer, `strength`**, and the first over a *section*: each
  graha's Shadbala in rupas, the strongest first
  (`03-design/interpret-composers.md` §4). Like `placements` it adds no
  message — `sdk.reason.strength.score` was already carried by both strict
  locales and used by nothing — so it ships with no translation debt, which
  is why it is the composer that follows the crossing. It reads
  `Document.shadbala`, and the boundary computes that section for it exactly
  as it computes what a rule set reads, so `interpret_json` gains
  `"strength": true` and asking for a plan never means also knowing which
  knob it needs.

  **What it does not say is the point.** The Shadbala carries
  `required_rupas` and `strong`, and no locale carries a message for either,
  so the plan claims neither and the measured page counts the silence: the
  corpus records a Shadbala for 71 of the 93 charts, 497 grahas, of which
  341 reach the rupas their text requires. What the plan says instead is the
  **ordering**, which needs no word at all. It also does not emit
  `sdk.reason.strength.rank`, which renders an ordinal alone — `1st`,
  `१लो` — because that is a fragment a consumer formats with and not a
  sentence a plan says; a message in the pack is not automatically a plan
  item.

  **Numbers:** none move. 93 charts now compose to 8844 items, up from 8347,
  and all 17 688 renderings still answer from the strict locale's own
  message with no fallback and nothing to warn about.

- A narrative plan crosses the C boundary
  (`03-design/plans-at-the-boundary.md`, building), so what a chart has to
  say is no longer Rust's alone. It rides on `ts_chart_found` as the rules
  and the SVGs do: a nullable `interpret_json` naming the composers to run,
  `{"placements": true, "readings": true}`, and section 34 of the charts
  blob carrying one entry a chart. The composers run over the charts that
  crossing founded and the rules it just answered, so a plan is a rename of
  work already done and never an evaluation repeated.

  **An item's slots are the renderer's own**, which is the whole point and
  was not true until the params shape was unified: a binding says an item by
  handing `item.params` straight to `ts_intl_render`, with nothing in
  between, in any locale and in as many as it likes — a plan carries no
  locale at all, so two readers of one blob can read it in two languages.
  The ABI test holds exactly that, saying every item of both plans of two
  charts through the renderer rather than merely parsing the section.

  `sdk.interpret().readings(&RulesReading)` joins the façade beside
  `placements`, and `PlanRequest` is the record both the boundary and Rust
  read. A reading asked for without rules is refused as
  `interpret_json.readings` rather than answered with an empty plan, because
  an empty plan and an unasked question look alike and only one of them is
  the consumer's mistake; a composer that is not one is refused beside the
  composers there are.

  Each binding gains a worked example beside its nine, the same record said
  in English and in Nepali, and each is run by that binding's gate.

  **Fixed on the way**: the Dart message accessors did not parse.
  `sdk.reading.lifeClass` selects on a slot called `class`, and the emitter
  wrote `required String class`; Python renamed it to `class_` and
  JavaScript needed no rename, so one generator was right in two targets and
  wrong in the third. The Dart parameter is `class$` now, the slot keeps its
  own name, and `check-intl` reads the identifiers back out of the Dart it
  generates and fails on a keyword among them — because a generated file
  being **up to date** says nothing about its compiling, and the gate that
  compiles Dart runs in the verify matrix rather than in fast-check.

  **Numbers:** none move, and one is new. A plan written down costs 12 573
  bytes a chart over the corpus's 93, 17 425 for the widest and 140 an item
  — and the verses' own cited words, which were expected to be the weight,
  are 9% of it. What a plan costs is its items, each naming its message and
  its rule again. Small enough to cross whole, so nothing is packed or
  paged.

- Every rule renders to prose (`03-design/rule-doc.md`, built). A condition is
  one sentence and a rule a short passage carrying what it holds beside its
  conditions — its groups and their labels, its cancellations and their
  threshold, its severity, its outcomes, its timing, its remedies, its
  citation — from one vocabulary in `teistro_rules::prose`, which the trace
  reads too: a step prints "holds: the lord of house 10 stands in a kendra"
  where it printed the schema's own `planet-in-kendra`. `cargo xtask rule-doc
  <pack|category|key>` prints the passages; `check-rule-doc` holds the
  measurement. `language::KINDS` lists the 64 predicates for whoever walks the
  language, held against `Condition::kind` both ways by `check-lints`'
  `every-predicate-is-listed`.

  **Numbers:** none move. 1654 rules — the 997 shipped and the corpus's own
  beside them — hold 5415 conditions written 2600 ways, which say 2596 things
  and read as 2596 sentences: no two meanings share a sentence. Four
  renderings are shared by two spellings of one meaning, and three of those
  were single-armed combinators in `classical-marana.json`, simplified when
  the pass first found them; `Or` of one condition is that condition, so no
  answer moves. Two of the 64 kinds occur in no pack at all and are held by
  the golden test alone.

- Rules in every binding: Node's `rules` option and `chart.rules`, Python's
  `rules=` and `chart.rules`, Dart's `RuleRequest` and `chart.rules` — shipped
  sets and a consumer's own rules, answered in the chart's own crossing
  (`03-design/rules-at-the-boundary.md`, built).

  **Numbers:** the four parity runners ask for the Nabhasa set with longevity
  and agree on all 6 758 values, each chart's present rules and Pindayu among
  them.

- Rules at the C boundary: `TsChartRequest` gains a nullable `rules_json`, and
  section 33 `rules` of the charts blob carries each chart's answers as
  canonical JSON, rules by key. A held rule in a house reading is written by
  key too (`teistro_rules::key_of`). Refusals are named from the request's
  root, `rules_json.rules[0]` (`03-design/rules-at-the-boundary.md`, step 2 of
  4). No existing section moves.

- A chart reading that answers rules: `RuleRequest` names shipped sets and a
  consumer's own rules, validates into a `RuleSet` (each key once, every
  reference resolved), and `sdk.chart().readings_with_rules` returns each
  document with a `RulesReading` — the present results, and the house and
  longevity readings when asked. A birth with no sunrise is read without the
  points a rule named and says so in `unreadable`
  (`03-design/rules-at-the-boundary.md`, step 1 of 4).

  **Numbers:** over the corpus's 53 readable charts, the text-written and
  generated sets (895 rules) answer 3 145 times, about 59 a chart, each chart
  exactly as the same set evaluated through `RuleInputs`.

- `natural-relation`: how one graha regards another by natural relationship,
  and `Relation::between` for code; BPHS ch. 43 v. 67 and vv. 71 to 73's
  second figure ship with it. The SDK ships 997 rules.

  **Numbers:** the lagna lord's regard for the Sun partitions every chart but
  the seven with Leo rising, 60 friend and 26 enemy; no lagna lord regards the
  Sun as neutral.

- BPHS ch. 44's manner, place and awareness of death (vv. 25 to 37) and the
  worlds before birth and after death (vv. 41 to 45): 34 rules in the new
  `marana` and `loka` categories. The SDK ships 993 rules.

  **Numbers:** over the 93 charts the verses' partitions hold on every chart —
  one place of death on each of the 59 with the third occupied, one by the
  third's modality on all 93, one prenatal world on each of the 71 that compare
  the luminaries' strength.

- The marakas: `Evaluator::marakas` gives every graha's reasons from BPHS ch. 44
  vv. 2 to 24, graded death or difficulty; `Evaluator::vulnerability` reads a
  running chain with v. 8's malefic major period in a malefic sub-period; and
  `teistro::maraka_windows` gives a dasha's windows over the ages a class of
  life runs to. Every result carries `Presentation::Vulnerability` (crux C105).

  **Numbers:** the prime reasons are the kernel's maraka class on all 93
  charts; seven grahas of nine carry a death-bringing reason. The corpus's
  first chart, medium life by its three pairs, has 18 windows from 32 to 64
  years, 7 of them v. 8's fatal kind.

- Pindayu, Nisargayu and Amsayu: `Evaluator::ayurdaya` sums BPHS ch. 43 vv. 4
  to 32's three spans with each giver's basic years, reductions and net, and
  `Ayurdaya::chosen` picks by strength with ties averaged (crux C104).

  **Numbers:** the translator's seven basic years reproduce from his
  longitudes and, to a hundredth, from the SDK's own cast of his chart, with
  his Sun's and Moon's reductions. Over the 93 charts Pindayu averages 85
  years, Nisargayu 79 and Amsayu 39.

- The three pairs: `Evaluator::three_pairs` reads BPHS ch. 43 vv. 33 to 50 —
  each pair's class, how the chart's was decided, Saturn's and Jupiter's
  shifts, the years and their rectification under `ThreePairsRules` (crux
  C103). `PointAt` carries a point's longitude.

  **Numbers:** the translator's worked chart, cast by the SDK, matches his
  longitudes to 0.1° and his three pair classes; the verses then lower his
  short life to Yogarishta, which he does not apply. Over the corpus's 51
  charts with a hora lagna, the pairs agree all three on 9 and differ on 14.

- A class of life is an outcome: `Outcome::LifeClass` with `LifeClass`'s
  seven classes and their spans (BPHS ch. 43 vv. 52 to 54), raised and lowered
  a step as Jupiter and Saturn do (vv. 47 to 50). BPHS ch. 43's 21
  combinations for the class of life ship in `ayur`. The SDK ships 959 rules.

  **Numbers:** over the 93 charts, 97 long, 18 medium and 101 short; vv. 71 to
  73 place the stronger lord in exactly one of the three house groups on every
  chart that compares strength (crux C102).

- BPHS ch. 39 v. 15's and v. 24's figures on the special lagnas, and the
  bhava lagna they name (BPHS ch. 4 vv. 2 to 3, one sign in five ghatis),
  now computed beside the hora and ghatika lagnas. The SDK ships 938 rules.

  **Numbers:** a chart's points gain the bhava lagna; nothing else in the
  points moves. Neither figure answers any of the 51 corpus charts the SDK
  reads with points. V. 12 is not shipped: its two readings answer 6 charts
  and 52 (crux C100).

- **Fixed: a birth or a day near the date line.** Where a civil clock keeps
  more than half a day from the place's mean time — Samoa, Tonga, Tokelau,
  Kiribati's Line Islands — the local day's sunrise was taken from the wrong
  date, and a birth before dawn was refused outright ("not in the local day").
  A civil date now reaches a solar model as the mean-time date at its own noon
  (`calendar::solar::civil_day_light`), in the chart's day, the daily
  panchanga and the solar month-start rules.

  **Numbers:** sunrise, sunset and everything counted from them move by a day
  at those places, and only there; no chart elsewhere moves.

- From a chart reading to rules in one step: `ChartRequest::with_rule_inputs`
  asks for exactly what a rule set reads (derived by `Rule::vargas`,
  `Rule::reads_strength` and `Rule::reads_points`), and
  `teistro::RuleInputs::of(&document).evaluator(readings)` gives an evaluator
  with the chart, its points and its divisions.

  **Numbers:** the SDK's own reading of each of the corpus's charts matches the
  corpus body by body except at one chart cast on a sign boundary, where the
  Sun stands 0.2″ apart.

- A rule result says which dasha periods deliver it. `Rule::timing` is
  `concerned` (BPHS ch. 31: "the Rashi or planet concerned") or `throughout`
  (ch. 35 v. 50, now on all 32 Nabhasa yogas); `Evaluator::delivery` answers
  for a running chain given as `Running` lords and signs, and
  `teistro::rule_periods` gives it the SDK's own. Two timed verses ship: BPHS
  ch. 41 v. 16's wealth-givers and ch. 42 v. 13's harm to finances. The SDK
  ships 936 rules.

  **Numbers:** delivery is held against the verse read directly off each of
  the 93 charts, 327 wealth-giving periods, and every Vimshottari mahadasha of
  a chart the SDK founded agrees.

- Chara karakas and divisions reach a consumer. `RuleChart::with_chara_karakas`
  computes both karaka schemes from the longitudes (BPHS ch. 32, to the
  arc-second), `RuleChart::varga_signs` places a chart in a division, and
  `teistro::rule_vargas` does so under the SDK's classical schemes;
  `teistro::rule_chart` now fills the karakas, so the twenty raja and Jaimini
  rules that read one or a division answer for a chart the SDK computed.

  **Numbers:** the seven-karaka scheme reproduces the corpus on all 93 charts.
  The eight-karaka scheme reproduces on all 93 only in the recording engine's
  order, which puts the Pitrikaraka last where BPHS puts the Darakaraka last;
  `EightKarakas` chooses, defaulting to the verse (crux C101).

- BPHS ch. 39's raja yogas and ch. 40's yogas for royal association: 56
  rules in a new `raja` category, and `count-of`, a counting quantifier that
  shares `for-any`'s evaluation. The SDK ships 934 rules.

  **Numbers:** v. 37's angular lord joining a trinal lord agrees with the
  recording engine on all 42 answers over the 93 charts; the fifth and ninth
  lords answer five wider, the verse adding mutual aspect. "Benefics in
  angles" is not shipped: some benefic answers 67 charts and every benefic 5
  (crux C100).

- BPHS ch. 42's combinations for penury: fifteen rules in a new `daridra`
  category, with v. 17's other half (the Sun in the second unaspected by
  Saturn) as a `dhana` rule. The marakas of BPHS ch. 44 vv. 3 to 5 are a
  class: `any-maraka` beside `any-benefic` and `any-malefic`, a public
  `Class`, a `planet-is` condition, and `except` on `count-in-houses` so a
  body is not counted as joining itself. The SDK ships 878 rules.

  **Numbers:** the sixteen answer between 0 and 40 of the 93 charts; the two
  frequent ones were traced case by case and are the verse's arithmetic. The
  Sun-in-the-second pair partitions the twelve charts with the Sun there.
  Verse 12 is not shipped: its readings answer 57 charts or none (crux C99).

- BPHS ch. 41's combinations for wealth: fourteen rules, the most particular
  figures the SDK ships. Verses 2 to 8 each want the lord of the fifth in the
  fifth and the lord of the eleventh in the eleventh, which holds for one or
  two ascendants apiece, so a chart can answer at most one of the seven — a
  test holds that. The SDK ships 862 rules.

  **Numbers:** one of the fourteen answers once over the 93 charts. A figure
  that pins a graha to a sign, a house and two companions is rare by
  construction, and the SDK reports what the verse says rather than loosening
  it until it fires.

  **Also measured:** 823 rules over the 93 charts answer in 15 ms in release —
  0.16 ms a chart, 0.2 µs a rule. The evaluator resolves a rule reference by
  walking the set, which looked like a scaling defect; at that cost it is not
  worth an index, and an index would have cost the evaluator its `Copy`. The
  measurement stopped the work rather than starting it.

- Rashi bala from BPHS ch. 46: `teistro_dasha::rashi::stronger_sign`
  compares two signs as vv. 158 to 166 do, and two knobs read it.
  `dasha.dual_lord` (`BPHS` by default, `KENDRA` the corpus engine's) finds
  the stronger lord of Scorpio and Aquarius (crux C51). `dasha.rashi_start`
  (`STRONGER` by default, `LAGNA` the engine's) starts Mandooka, Shoola and
  Trikona from the stronger of their signs (crux C53). A rashi reading
  records both in `DashaReading.rashi`. `conformance-baseline` keeps the
  engine's readings as version 10.

  **Numbers:** under the default settings, the Chara family's lords and
  years move wherever the two dual lords' rules differ, 360 of the corpus's
  616 answers, and the three systems' starts 98 of 231. Every settings hash
  moved. The corpus's own readings are unchanged under
  `conformance-baseline`.

- PyJHora cross-checks: the corpus moves to 0.9.0, which records PyJHora
  4.8.7's Vimshottari for 53 charts at evidence rank 3, and
  `crates/dasha/tests/pyjhora.rs` gives the kernel the tool's Moon and each
  of its years and holds every antardasha start to the year constant's
  difference: a tenth of a millisecond where the constants agree. The written
  balance differs as a convention (75 of 212 agree), counted.

- The dasha cursor's budgets are measured: `crates/dasha/benches/dasha.rs`
  times `at(t, 5)` for every kernel and a registered row (119 to 354 ns
  against 20 µs) and a materialised depth-3 tree (15.8 µs against 500 µs).
  `teistro-scenario` gains a `dashas` section, so the instruction-count gate
  and the cross-architecture hash matrix now watch the cursor too.

- `crates/points`, points that are not bodies but behave like them, and
  the measurement that decided them first. 25 tests.

  **Numbers:** the SDK computes an upagraha and a special lagna for the
  first time. Nothing moved.

  The corpus records these answers and every input they are made of, so
  the pass is the sharpest kind the project can run: a formula
  reproduces a recorded value or it does not. **Six of the eight rules
  reproduce it exactly**, to the last bit of a double, over all 71
  fixtures that carry them — the five upagrahas the Sun casts, and the
  Yogi point with its Avayogi. The project's research page marks every
  one of them "verify"; this is that verification.

  - **The five the Sun casts are a chain**, not five offsets, and two of
    its steps are reflections — so Dhuma, Indrachapa and Upaketu advance
    with the Sun while Vyatipata and Parivesha retreat. Written as five
    constants added to the Sun, two would carry the wrong sign and look
    right; `solar::advances` states each direction and a test measures
    it.
  - **The Sree lagna is a fraction of a circle**, not of a sign. The
    three rival readings are wrong by tens of degrees.
  - **Gulika begins Saturn's eighth and Mandi ends it.** Two "verify"
    marks stood over these — where inside the portion each is read, and
    whether the names differ at all — and the pass answered both by
    **deriving** rather than proposing: all twenty-four candidate
    instants tried against every recorded value. They are two readings
    of one portion, and it is start against end rather than the
    start-against-middle the sources are usually said to divide over.
    The eighth's index the catalogue already carried; a night birth
    walks it five weekdays on.
  - **The special lagnas start at the Sun *at birth***, not at sunrise
    as most statements of the rule say.

  One bracketed difference, and it identifies itself. The hora, ghati
  and pranapada lagnas are exact on 46 of 71 and out on the rest by an
  amount **proportional to each one's rate** — 0.82° at 30° an hour,
  1.63° at 60°, 2.04° at 75°. Three rules wrong in proportion to their
  rates are three *right* rules reading one wrong clock, and the pass
  confirmed it: the three imply the same elapsed time as each other on
  every fixture, and against that time all three are exact. The engine's
  clock is at most 1.633 minutes from the ishtakaal recorded beside it
  (registry entry 25); the SDK uses the ishtakaal it computes.

  **The Varnada does not ship.** Every recorded value is a whole sign,
  which is a fact about the field worth having; the received rule
  reproduces 40 of 71 and no variant built from the same parts does
  better. That is crux C22 — five published schools disagree — met in
  the data. The catalogue keeps the `VARNADA_LAGNA` key for whoever
  cites a school, as it keeps 38 other point rows that have no formula
  because the corpus records none of them.

  The two day-division points need the **ascendant at an instant that is
  not the birth**, which is a sidereal time and a latitude rather than
  an ephemeris — so the module takes it through an `Ascendant` trait and
  stays testable without a provider. `GhatiPala::to_hours` was added to
  `crates/time` for the elapsed time the lagnas read.

- `crates/aspect`, which bodies reach which, and the measurement that
  decided it first. 54 tests.

  **Numbers:** the SDK computes a drishti for the first time. Nothing
  moved. `crates/state` moved one reading in the *other* direction: the
  three lajjitadi it reported as undecided everywhere now answer
  `Holds::No` with certainty where the tradition's own necessary
  condition fails — 1301 of 1953 open questions closed, none of them a
  state the recording engine records.

  **The corpus records no aspect.** This is the first Phase 4 module it
  cannot check, and the pass established that rather than assuming it,
  by searching every key of all 115 fixture files for a name an aspect
  could have been recorded under. So `cargo xtask aspect` measured what
  it still could, and it was worth running:

  - **It refused a claim the design had made.** Two grahas aspecting
    each other fully need not be in the seventh from each other: 48 of
    the 1020 sign pairs where they reach each other fully are not, and
    they are two configurations. **Saturn three signs after Mars**
    stands in Mars's fourth and holds Mars in its own tenth, both full,
    on 7 of the 93 recorded charts. The other is Jupiter with itself
    across a trine, which is arithmetic and not astrology — and is why
    `Aspects::mutual` takes a pair of bodies rather than of positions.
  - **The two systems are not variants of one thing.** Over 6696 ordered
    pairs of bodies the graha drishti and the Jaimini rashi drishti
    agree on 4053, and each sees relations the other does not. A rashi
    drishti always looks back; a graha drishti almost never does.
  - **Every recorded placement is in its whole-sign house**, whatever
    bhava chalit its fixture's settings name (registry entry 24). So a
    drishti counted from the sign and one counted from the recorded
    house are the same relation over this corpus and part on any chart
    whose houses come from cusps. The module counts from the sign.
  - **A drishti is a step function**, so a relation carries the distance
    from both ends to the sign edge that decides it and ships no
    threshold: moving every body the engine flagged as near an edge
    across it changes 52 of the 6696 relations. `Boundaries` moved down
    into `teistro-core` for this, since `state` and `aspect` both want
    it; `state::boundary` re-exports it and nothing above changed.

  **The sphuta drishti does not ship.** The degree-based value Drik Bala
  weighs has no construction written down anywhere in this project: the
  research page records that one exists and never gives its terms, and
  the corpus has no drishti value to fit one to. `aspect.drishti_table`
  resolves `PARASHARA` and refuses anything else by name, the thirteen
  values any construction must reproduce are published, and the question
  is registered as crux C45. `Strength::virupas` is the *whole-sign*
  value in the same unit, which is those thirteen values and not an
  interpolation between them.

  **A node's aspect beyond the seventh stays `NONE`**, the root's
  reading, because nothing in the corpus prefers one. The knob's other
  two readings make a node a special graha with a chosen pair of houses,
  exactly as Mars, Jupiter and Saturn have fixed ones.

  What the pass gave back to `crates/state` is the larger half. It
  retried the three lajjitadi that module had refused, with a real
  drishti, over the same 651 readings. No rule is exact — and none
  misses a single recorded reading, while adding the aspect clause makes
  every one of them worse. So the tradition's condition is *necessary*,
  the recording engine applies something narrower, and whatever that is
  it is not a drishti. `Lajjitadi` now carries three lists rather than
  two and `Holds` names the three answers.

  Every shipped profile is tested for naming a drishti table that
  resolves, which is the `state` lesson (registry entry 23) turned into
  a test rather than waited for.

- `crates/state`, what a graha *is* as opposed to where it is, and the
  measurement that decided it first. 43 tests.

  **Numbers:** the SDK computes a planetary state for the first time.
  Nothing moved. One reading of the recording engine's changes by
  design, and it is the shallower one: **no body is ever deeply combust
  under the SDK's default profile.** Both shipped orb tables carry the
  Surya Siddhanta's degrees of time as the outer orb and only `BPHS`
  gives a deeper orb inside it; the text gives none, and the default
  profile is the texts as read (ADR-0024). Over the corpus the same 66
  of 837 readings burn, and the 36 the engine calls deeply combust come
  back merely combust. Set `state.combustion_orbs` to `BPHS` for the
  other reading; `conformance-baseline` already resolves to it.

  `cargo xtask state` proposed a rule for every recorded state field and
  measured it over **837 readings of nine grahas on 93 fixtures**,
  before a line of the crate existed, writing
  `03-design/state-tables-measured.md` (held by `check-state`). It
  settled two rules that a reading of the texts alone gets wrong:

  - **Moolatrikona is tried above exaltation.** Three grahas have a
    moolatrikona span inside their exaltation sign, so taking exaltation
    first is wrong on every reading in one.
  - **The five ages alternate.** Six-degree fifths run forward in an odd
    sign and backward in an even one; reading them forward everywhere is
    wrong on 359 of the 837.

  And it **refused** six avasthas rather than fitting them. The deeptadi
  below its top three, and three of the six lajjitadi, are not a
  function of anything a founded chart holds — combustion,
  retrogradation, the war, the house, the navamsha, a conjunction and
  the drishti were each tried and each falsified — because their
  definitions read "or aspected by". `deeptadi` returns an `Option` and
  `Lajjitadi::undecided` names the three on every reading. They wait on
  `aspect`.

  Two differences are asserted as differences and registered: the deeply
  debilitated body the engine records as dreaming rather than asleep
  (entry 21), and the lagna, which the engine gives a dignity and
  placeholder friendships that do not even compound to what it reports,
  and which this crate does not treat as a graha at all (entry 22).

  Building it found that the SDK's **default profile named a combustion
  table the SDK did not ship** — `parashari-classical` has set
  `state.combustion_orbs` to `SURYA_SIDDHANTA` since ADR-0024 and only
  `BPHS` was ever written, so a chart founded on the default profile
  failed with `UNSUPPORTED`. Both tables now ship, the citation read
  literally, and a test holds their six outer orbs to the same numbers
  `astro`'s heliacal visibility reads from the same verses, so the two
  copies cannot drift.

  `boundary` reports the **distance** to the nearest sign, nakshatra and
  pada edge and ships no threshold: the corpus brackets the engine's own
  between 21 and 43 arcseconds, and a constant compiled into the library
  could not answer "is this classification safe" for two providers of
  different accuracy. The tolerance is the caller's to state.

- `crates/vargas`, the divisional charts, and the measurement that
  decided them first. 41 tests.

  **Numbers:** the SDK computes a divisional chart for the first time.
  Nothing moved; what it computes was decided before it was written.

  A varga is the one thing in the SDK the corpus can settle **outright**.
  Everything else is a comparison within a tolerance against another
  implementation's numbers; a divisional chart is a function of one
  sidereal longitude, and the corpus records the longitude *and* the
  answer. So `cargo xtask vargas` derives each chart's table from the
  corpus, independently of this crate, and holds the design's proposed
  rule to it. It writes `03-design/varga-tables-measured.md`, which
  `check-vargas` holds.

  **The rule survived 19 530 recorded placements over 93 fixtures** — the
  55 charts and the 38 variants that carry divisional sections — with
  nothing left over and no cell pinned twice with different answers. Four
  of the fixtures are *tropical*, which moves every longitude
  twenty-four degrees and lands the bodies in different parts of
  different signs, so the rules are not fitted to one zodiac.

  One evaluator, twenty-one rows: sort the sign into a group, take the
  part of the sign the longitude falls in, and either step through the
  signs (`(a·rashi + step·part + offset) mod 12`, with `a` nought, one or
  the chart's own number) or read the answer off a list. Eighteen step
  and three list; there is no second family, only two ways to fill one
  table. D5 and D30 send their five parts to the **same five signs** and
  differ only in how wide the parts are.

  Three corrections the measurement made to the design page:

  - **The spans belong to the group, not to the chart.** D30's odd signs
    are cut 5, 5, 8, 7, 5 degrees and its even signs the same widths
    reversed, so one chart has two span rules. The page's schema had
    `spans` above both and could not say it. The boundaries were read off
    the corpus rather than assumed: each is bracketed by the last
    placement giving the sign before it and the first giving the sign
    after, and every one is settled by a single whole degree.
  - **`divisions` names the chart and is not always its part count.**
    D30 is called thirty and cuts a sign into five.
  - **Vargottama is a property of a body, not of a graha.** The engine
    computes it for the grahas alone — all 837 readings agree with the
    definition and no lagna is ever marked, though on two recorded charts
    the lagna's navamsha sign *is* its rashi sign. Entry 20 of the
    deliberate-difference registry; the SDK answers for whatever it is
    asked about.

  The crate carries the kernel (`scheme`, `evaluate`), a whole chart of a
  founded moment with the mixed `(grahas, lagna)` axis (`chart`), and the
  varga change search (`change`), which uses `astro::events`'s lattice
  where the parts are equal — twenty of the twenty-one charts and every
  arbitrary D-N — and bisects on the sign for the one chart where they
  are not. Arbitrary D-N takes the cyclic (parivritti) convention that
  `vargas.unattested_dn` names, accepts 1 to 300 and refuses the rest by
  name, and carries the convention in the value's own key.

  The part index is integer arithmetic on the canonical angle (ADR-0016).
  The engine computes it as `floor(deg / (30/N))` in floating point, and
  none of 30/7, 30/11, 30/27 or 0.2 is representable, so a body exactly
  on a part boundary can land either side of it depending on the
  platform. The exhaustive test asserts every boundary of every part of
  every chart in nanoarcseconds, along with the design's other seven
  invariants over all 16 728 cells.

  Also: `xtask`'s two falsification passes now share one `measure` module
  — a claim, a verdict and a page that stays readable however wide the
  numbers turn out to be — rather than each carrying a copy.

- `crates/panchanga`, the daily panchanga built to the design the
  falsification pass produced. 59 tests.

  **Numbers:** the SDK computes a daily panchanga for the first time, so
  nothing moved; what it computes is measured below.

  `limb` finds the four moving limbs in **three** crossing searches, not
  four: a karana is half a tithi, so the six-degree lattice's crossings
  contain the twelve-degree one's. The window is widened by a day and a
  half — longer than any tithi or nakshatra transit — so the first and
  last spans carry the member's **own** bounds and not the window's,
  which is the fact the corpus loses. One source serves all four: the
  provider is asked for tropical longitudes and shifted by the ayanamsha
  *at each instant*, because a fixed shift is two seconds of the Moon's
  time out over a search window, wider than the tolerance the corpus
  declares. The karana is named from its half-tithi of the lunar month
  rather than from the previous karana, so a list that starts mid-month
  is still right.

  `period` divides two arcs and nothing else. The three inauspicious
  eighths are a table; the sixteen choghadiya are the hora's weekday walk
  over a seven-row table of names, which is `time::hora::lord_of` and not
  a grid of fifty-six; the thirty muhurtas are fifteenths, with Abhijit
  named and void on Wednesdays and Brahma muhurta sized from the night
  that **ends** at sunrise. A period whose arc does not exist is absent:
  on a polar day the lists are shorter, where the recording engine writes
  twelve intervals of no length.

  `omen` reports panchaka and the muhurta yogas as **intervals**. A flag
  is what an interval reduces to — "some interval contains sunrise" — so
  the interval is strictly more information and costs nothing, the spans
  being already computed. `sky` reports the Moon's rises and sets as
  lists, because a 24-hour window holds none, one or two of each.
  `almanac` assembles and stamps, by date, by an instant's day, or by a
  range, which is the primary shape.

  New in `core`: `interval::Interval`, with the one divider every period
  is — `divided`, `part`, `part_at`, `clipped_to`, `fraction_at` — half
  open so that a sequence of parts is a partition and an instant belongs
  to exactly one hora. It is in `core` rather than in the module that
  needed it first because dashas, muhurta windows and transits are
  intervals too.

  New knobs: `panchanga.centre` (an almanac is geocentric wherever the
  chart is), `panchanga.moon_events` and `panchanga.muhurta_tables`.
  `conformance-baseline` becomes version 3, setting `moon_events =
  CIVIL_DAY`. New catalogue kinds: `choghadiya`, `kaala`, `panchaka` and
  `muhurta_yoga`, with names in all five locales. And `day.day_boundary`,
  declared in Phase 1 and read by nothing, gets its first reader: it
  moves the window the limbs are clipped to and moves no period, because
  a choghadiya divides the daylight whatever the window is.

  **Against the corpus**, computed from the arcs the corpus itself
  recorded: 159 inauspicious eighths, 848 choghadiya with their lords,
  1272 horas, 53 Abhijit muhurtas, 55 lunar months, 9 panchakas, the
  ayana and the disha shool — every one within 0.04 milliseconds, which
  is the last bit of a double near two and a half million. The
  classification of a real position is checked against the Sun and Moon
  recorded at all 55 birth instants, into all four limbs and their
  attributes. Brahma muhurta is asserted **different** by the registry's
  own amount: a median 10.02 seconds and at worst 27.56.

  What is not yet tested is the limb *instants*: a tithi's boundary is a
  position over time and no provider inside the workspace has real
  positions. Those, and the rank-1 comparison against the eight printed
  tithi ends of Nepal's national panchangam, wait on the conformance
  harness over an adapter.

- The daily panchanga falsified, then designed. `panchanga_day` is the
  largest section of the conformance corpus and the only one nothing had
  read: twenty-seven fields a day, none of which says how it was
  reckoned. `cargo xtask panchanga` proposes a rule for every one of them
  and measures it over all 55 recorded days, writing
  `03-design/panchanga-day-conventions.md`; `check-panchanga` holds the
  page, so its numbers are what this build produces.
  `03-design/panchanga-day.md` is the design written from the result.

  **Numbers:** none moved; this measures numbers that were already there
  and designs a module that does not yet exist.

  What holds, exactly, on every recorded day: the window is sunrise to
  the next sunrise (all four limb lists begin and end at one instant, to
  0 s); every period is an equal division of the daylight or of the night
  (the eighths to 7e-9 of an eighth, the choghadiya and the horas to
  0.04 ms); a choghadiya's lord is the hora's weekday walk, over 1320
  horas and 880 choghadiya with no exceptions; Abhijit is the eighth
  muhurta of the daylight and void on Wednesdays; the purnimanta month is
  the amanta month plus one through the dark fortnight; panchaka's kind
  is its nakshatra's; and the SDK's own catalogue reproduces the engine's
  attribute tables — the tithi's paksha and class, the nakshatra's
  muhurta nature, the yoga's auspiciousness, the karana's Vishti flag —
  member for member.

  What it falsified, each now a row of the deliberate-difference
  registry. **Brahma muhurta is sized from the wrong night** (entry 17):
  it ends before sunrise, so it belongs to the night that ends there, and
  the engine sizes it from the night that follows the day — a median
  10.0 s and at worst 27.6 s out. **The Moon's rise and set are the civil
  day's** (entry 18): every other field is bounded by sunrise and these
  two are the first at or after local midnight, so 24 of the 108 recorded
  events fall outside the window the limbs occupy. **The tithi is
  numbered through the month** (entry 19), one to thirty, where the SDK's
  catalogue numbers it within its paksha, one to fifteen — not a
  disagreement but two fields, and a harness that compares them without
  saying which is comparing nothing.

  And one limb the corpus cannot settle at all: the five muhurta yogas
  fire 13 times on 12 days, which cannot derive a seven-by-twenty-seven
  table, and the engine's positives match no published table under any
  rotation of the weekday or the nakshatra index. The design ships them
  as cited tables with confidence marks and reports them as intervals,
  since the corpus's flags reduce to "some interval contains sunrise".

- The foundation's birth timing and its stamp. The ishtakaal and the
  planetary hour are fields rather than calls, both counted over the arc
  of **the day the chart belongs to** — so a birth in the small hours is
  late in its own day rather than early in the next, which a test asserts
  in both directions. Bhayat and bhabhoga are still absent, and the type
  says why: they are the Moon's nakshatra transit and belong to `dasha`.

  A foundation now comes back inside an `Envelope`, as every result of
  the SDK does: the profile and its settings hash, the calculation and
  catalogue versions, the ephemeris that placed the grahas with the frame
  it answered in and the steps the SDK completed itself, the Delta T
  model and the leap-second table, and a hash of what was asked — which
  tells two questions apart and two askings of one question together. A
  batch carries one stamp, because everything in it was founded under the
  same settings by the same provider.

  **Numbers:** none.
- `ChartFoundation` and `Founder`: the value the three modules beneath
  them were built for. One moment at one place, with the day it belongs
  to, the zodiac it is measured in, the lagna and the sunrise that
  anchors it, **both** divisions of the sky — the placement system and the
  chalit, which are different questions — and every graha placed in each,
  carrying both readings of its longitude and the method that placed it.
  `Founder` is built once with a provider and a profile and founds as many
  charts as are asked for, because batch is the primary shape; Ketu is
  derived as Rahu's opposite point rather than requested, because no body
  is Ketu.

  **Numbers:** none. The test provider is analytic and nothing here is
  compared with an ephemeris; what the tests assert is what only the
  assembled value can show, and each is one of the design's own claims —
  every graha stands in the same zodiac as the cusps it is placed
  against, a placement's `through` and `from_madhya` describe the bhava
  it names, the lagna falls in the first bhava of its own division, the
  day holds the instant, Ketu is half a circle from Rahu with the same
  speed and no distance, and founding a moment twice or in a batch gives
  the same value field for field.

  `Body::graha()` moved into the port that owns `Body`, where the
  siddhanta provider had a private copy of the same mapping.
- `chart::zodiac`, and the ayanamsha basis it found. A chart holds **one**
  ayanamsha value and measures the grahas and the cusps from it, so it
  asks a provider for a tropical frame and shifts what comes back rather
  than letting the provider apply an ayanamsha of its own to the grahas
  while the SDK applies one to the cusps — which would compare two
  zodiacs at every bhava boundary. It also lets a custom ayanamsha work
  at all, where the port's `Zodiac` has nowhere to put an epoch and a
  value.

  The corpus settles the design: over its 55 charts and 550 bodies,
  `sidereal = tropical - ayanamsha` closes to 1.1e-13° with one value per
  chart, and the recorded lagna is the recorded ascendant on every one.

  **Numbers:** `conformance-baseline` moves, and nothing else. The
  recording engine applies the **nutated** ayanamsha and has no knob for
  it: the SDK's mean Lahiri is up to 18.46 arcseconds from the value the
  engine recorded and its true Lahiri within 0.0086, two thousand times
  closer, the difference being the nutation in longitude. The profile
  whose job is to reproduce those charts now sets
  `frame.ayanamsha_basis = TRUE` (version 2); the SDK's own default keeps
  the mean value, which is what the Lahiri definition states. Entry 16 of
  the deliberate-difference registry.
- The chart day against the corpus, and two things it corrected. The day
  selection, the lagna's anchor, day-or-night and the ishtakaal now read
  the corpus's `foundation` section, which nothing had read before.

  **Numbers:** none moved. Over the 50 charts comparable without a
  registered exception, the arc holding the birth, the sunrise anchoring
  the lagna and `is_day_birth` are the recorded ones on every chart, 20
  of them births before sunrise; the ishtakaal agrees over 100 readings
  in both reckonings.

  **Bhayat and bhabhoga are not the day's part**, which the chart
  foundation's design page said they were. They are the duration of the
  Moon's traversal of its nakshatra and the elapsed part of it at birth:
  they reproduce `dashas.methods.temporal.nakshatra_span` over all 55
  charts to within 0.39 minutes, the ghati-pala rounding, and they are
  nowhere near the length of the night. They belong to `dasha`; the page
  is corrected and a test asserts the fact so it cannot drift back.

  **The engine's night is `24h` minus the daylight**, not the interval
  from sunset to the next sunrise. True of all 110 nights the corpus
  records, and up to 1.80 minutes from the real interval; the two agree
  only when consecutive days have equal daylight. It reaches the
  proportional ishtakaal, which spreads thirty ghatis over the night, and
  the SDK — which divides the night it actually has — is up to 3 palas
  from the engine over the corpus. Entry 15 of the deliberate-difference
  registry.
- `crates/chart`, the first code of Phase 4: the two parts the design
  named as easy to get wrong, both against all 55 recorded charts.

  `chart::day` answers which day an instant belongs to. A panchanga day
  runs sunrise to sunrise, so an instant before the civil date's sunrise
  belongs to the day that began the morning before, and the vara, the
  hora, the ishtakaal and the sunrise that anchors the lagna move back
  with it. `time::local_day` answers "the arc of this date"; this is the
  inverse. `DayPart` has two members and not three, because pre-sunrise
  is the previous day's night. The type is `ChartDay` rather than the
  design's `DayArc`, which `calendar::solar` already has for a different
  thing.

  `chart::bhava` turns cusps into bhavas. It is the only place that does,
  and it keeps the madhya beside the sandhi because under an unequal
  division the middles are not midway between the boundaries — Sripati's
  madhya are Porphyry's cusps and cannot be recovered from Sripati's own.
  A `Placement` carries the chalit that made it, how far through its
  bhava the graha is and how far from the madhya.

  **Numbers:** none moved; the corpus's `houses.bhava_chalit` section had
  nothing to compare against until now, and now it does. The SDK's madhya
  and sandhi reproduce the recorded ones over all 55 charts — 1320
  compared, worst 1.7e-13° — every one of the 495 graha placements is the
  recorded one, and the engine's own list of the 107 grahas its chalit
  moves out of their whole-sign house is right in both readings. Sripati
  against Vehlow comes to 21.8% of placements, which is what `cargo xtask
  chalit` measures independently from the SDK's own cusps; the test
  asserts that difference rather than avoiding it, because it is entry 14
  of the deliberate-difference registry.
- The chart foundation's design page
  (`03-design/chart-foundation.md`), Phase 4's first. It settles what
  every module above the chart starts from, and three things in it are
  not obvious.

  **The day a chart belongs to is not its civil date.** A panchanga day
  runs sunrise to sunrise, so an instant before the civil date's sunrise
  belongs to the day that began the morning before — and with it the
  vara, the hora sequence, the ishtakaal and the lagna's anchor all move
  back a day. `c001` was recorded to prove exactly this: a birth at 05:30
  in Kathmandu where sunrise is 05:30:44. An implementation that looks up
  the civil date's sunrise is wrong by a day for every instant between
  midnight and sunrise. `time::local_day` answers "what is the arc of
  this date"; the foundation needs the inverse and carries a `DayArc`
  with two parts, not three: "pre-sunrise" is the previous day's night
  and calling it that stops the question being asked once per module.

  **A house placement is not a number.** It carries the chalit that
  produced it, how far through its bhava the graha is, and how far from
  the madhya — because the falsification pass measured the four methods
  disagreeing on 10% to 51% of placements, and because
  `astro::houses::Houses` has no notion of a madhya at all, which is what
  bhava bala is built on.

  **The foundation holds what is needed to compute, never what is
  computed.** The corpus's own `foundation` carries the arudha and
  navamsha lagnas; the SDK's does not, because both depend on modules
  that depend on the foundation, and the usual way that circle gets
  broken is a second evaluator of the same rule.
- The bhava chalit falsification pass, which the roadmap asks for before
  the chart layer is written. `cargo xtask chalit` computes each of the
  four named methods with the SDK's own house systems over the 55
  recorded charts, places the recorded grahas in them, and writes
  `03-design/chart-bhava-chalit.md`; `check-chalit` holds the page, so
  every number on it is what this build produces.

  **Numbers:** none moved; this measures numbers that were already there.
  What it found: the recording engine's `bhava_chalit` calls itself
  `equal-house` on all 55 charts and is Vehlow, which reproduces every
  recorded placement on 55 of 55 where Sripati manages 20 and Porphyry
  none. And the four methods are not variants of one thing — they put a
  graha in a different house between 10% and 51% of the time depending on
  the pair. The sharpest pair is Sripati against Porphyry at 50.5%: the
  *same cusps*, agreeing to the last decimal, read once as house middles
  and once as house starts. Sripati against Vehlow, the two a Jyotisha
  application actually chooses between, is 21.8% — better than one
  placement in five, and 37.2% beyond 30° of latitude. So a result that
  names a house without naming the method is not reproducible, which is
  what `houses.chalit_system` in the settings hash is for, and the chart
  layer must report the madhya as well as the sandhi: `astro::houses`
  returns cusps alone, which places a graha and cannot say how near the
  middle of its house it sits. Entry 14 of the deliberate-difference
  registry (`05-testing/01-golden-vectors.md`), and principle 4 now cites
  the measurement rather than asserting it.
- The default profile is the texts as read, and inherits nothing else
  (Q34, ADR-0024). `parashari-classical` stays the profile a context gets
  when its options name none, and it now patches the root rather than
  `nepali-default`. It had been declared over that profile, so it
  inherited the recording engine's topocentric centre, Nepal's civil
  calendar and eras, and its synthesised polar days — none of which is in
  any text, while the profile's own documentation said the opposite. It
  is now geocentric, Gregorian, the three pan-Indic eras and an undefined
  polar day, with the four knobs that define it cited: Sripati bhava
  (BPHS), proportional ghatis, eight chara karakas (Jaimini 1.1.10-18)
  and the Surya Siddhanta's combustion orbs. `nepali-default` is
  unchanged and keeps all four, each cited to the engine whose charts it
  reproduces.

  **Numbers:** none today, and a great many later. The centre is the knob
  that moves them, and the SDK's own frame completion does not apply the
  topocentric step yet (Phase 3); what changes today is what a capable
  provider is asked for under `prefer-native`, and the settings hash of
  every result computed under the default, which is how a change of
  defaults is meant to be visible. How much it will move is recorded
  rather than estimated: the corpus holds the same six charts both ways
  (`baseline/variants/*--geocentric.json`), and across them the Moon
  differs by up to 39.1 arcminutes — a fifth of a pada — against 0.135
  for the Sun, 0.246 for Venus and 0.060 for Mars. Two of the six change
  a classification: c049's Moon moves from nakshatra 20 to 21, which
  changes the Vimshottari mahadasha lord and the whole tree under it, and
  c050's from pada 2 to pada 3. A caller at a polar latitude who names no
  profile now gets a reported absence rather than a synthesised day.
- Phase 1, Foundation, met its exit criteria on 2026-09-06. Every one is
  held by a gate rather than by a claim: one scenario through both
  bindings value by value (`check-parity`, 103 values), 100,236 values
  identical across x86-64 and aarch64 (the `hash-matrix` workflow), the
  conformance kit against the Teimeris adapter, the classification
  property tests over every divisor, a swapped latitude and longitude
  refused in Rust, TypeScript and Dart, and all four packages installed
  into throwaway projects and run before they can be published
  (`check-package`). The roadmap records what was deferred by decision
  and what was built beyond the list (`07-roadmap/00-roadmap.md`).
- The conformance corpus left this repository.
  [`teispace/teistro-conformance`](https://github.com/teispace/teistro-conformance)
  v0.1.1 holds it under CC0-1.0 with a version of its own, and `fixtures/`
  is a submodule of it pinned to a tag (ADR-0022). Every file moved byte
  for byte and no recorded value changed: the SDK's gate proves the corpus
  after the move exactly as it did before. A standard obtainable only by
  cloning one implementation is not a standard, which is why it went.
  It took its description and its checking with it — what each of the 55
  charts is for, what each of the 13 profiles changes, what every section
  of a fixture holds, JSON Schemas for a fixture, a manifest, the
  tolerance file and a conformance report, and a validator that runs on
  every push there. What stayed here is what is the SDK's rather than the
  corpus's: the thirteen conventions of the recording engine that the SDK
  deliberately does not copy, now in `05-testing/01-golden-vectors.md`
  where the pages that cite them can reach them. `cargo xtask
  check-fixtures` refuses a checkout with no corpus rather than passing
  over an empty directory, every workflow checks the submodule out, and
  `CONTRIBUTING.md` says to clone with `--recurse-submodules`.
- Teistro Intl: the parts of the day became a locale's own, and
  `:duration` learnt to break a count into several units. A locale states
  `dayPeriods` in its `_meta.json` — the hour each part begins at and the
  key that names it, in order, the last wrapping past midnight — and one
  that states none takes the division English and Nepali share, which is
  what every locale had before. The validator holds a stated division to
  being in order, inside a day and named once, because an order that
  slips silently swallows a part and a key with no message renders as
  itself in the wrong language. `{$v :duration unit=second
  into=|hour,minute,second|}` over 3725 now reads "1 hour, 2 minutes and
  5 seconds", each part through the unit's own plural message and joined
  by the locale's `and` list pattern, in the locale's digits; the units
  may be named in any order, a zero part is dropped unless every part is,
  the shortest unit keeps the remainder rather than rounding it away, and
  a negative duration is negative once rather than on each part. No
  number moves and no rendering changes for a locale that states nothing
  new (`03-design/intl-engine-and-packs.md` §5).
- Instruction-count benchmarks. `crates/scenario` holds the fixed
  scenario the SDK measures itself with — the calendars, the astronomy,
  the house systems and the classical model over the same fixed days and
  instants — lifted out of the hash gate so that the determinism matrix
  and the benchmarks walk the same code and neither measures a path the
  other never checked; every digest is unchanged by the move. `cargo
  xtask bench` runs it under callgrind, once per section and once doing
  nothing at all, and reports the difference as what that section costs;
  `compare-bench` compares two such runs, failing above 3% and reporting
  above 1% (ADR-0022's quality bar). Nothing is timed: wall-clock time on
  a shared runner moves further with a neighbouring job than with most
  changes, while an instruction count is exact. The `benchmarks` workflow
  runs it on every pull request against the base commit measured in the
  same job on the same machine, because an instruction count belongs to a
  compiler and a target as much as to the source.
- The documentation site, `site/`: Fumadocs on Next.js, exported as
  static files. Its reference is generated from the same description every
  binding is generated from (`crates/idl/src/emit/mdx.rs`): one page per
  entry point, grouped by the boundary's own source files, each carrying
  the doc comment, the C declaration, tabs naming what the Node addon and
  the Dart library call it, a parameter table with every role, unit, range
  and example the description knows, what the call hands back, the blob
  schema it fills and its safety contract; with the structs and the enums
  beside them. `cargo xtask gen ffi` writes the tree and `check-ffi` holds
  it — including files the generator does not produce, so a page for a
  removed entry point cannot linger. `cargo xtask check-site` builds the
  site and checks that every generated page was rendered, which is what
  proves the emitter's MDX escaping: a doc comment is prose written for
  Rust, and MDX reads a `{` at the start of a line as an expression even
  inside what a Markdown reader would call code. The `docs` workflow
  publishes to GitHub Pages on a tag, so the site a reader lands on is the
  site of the version they are reading about
  (`docs/06-cicd/05-docs-deploy.md`).
- Packaging and the release matrix. The SDK has one version, declared in
  `[workspace.package]` and held across both package manifests, the five
  platform packages and the API description by `cargo xtask
  check-versions`; `cargo xtask version X` moves it. `cargo xtask package`
  builds what a platform ships — the shared library gzipped, a C bundle
  with the header and both libraries, and the npm package carrying that
  platform's addon — each recorded in a manifest with its size and its
  SHA-256, the library's taken uncompressed. `cargo xtask package stage`
  merges the five and writes the two packages published once, the Node
  package that depends on the platform packages and the Dart package whose
  installer fetches from the release. `cargo xtask check-package` installs
  all of it into throwaway projects and runs a consumer against each: the
  C bundle unpacked and linked both ways, the npm packages packed and
  installed into an empty project, and a Dart project that fetched its
  library through `dart run teistro:install`. Node finds its addon in the
  platform package npm chose (`@teistro/sdk-<platform>`); Dart fetches a
  library and refuses one whose digest is not the one recorded when it was
  built, with SHA-256 the package implements itself rather than take a
  dependency for. Two workflows: `verify`, the bindings' gates and the
  packaging on all five platforms nightly, and `release`, which builds,
  merges, stages and publishes from a tag that must be the version the
  repository carries (`docs/06-cicd/`).
- `crates/core`, `crates/calendar` (the arithmetic calendars and Bikram
  Sambat), `crates/siddhanta` (the Surya Siddhanta model), the seed of
  `crates/astro` (the boundary solver), and the Bikram Sambat engine with
  its measurement (`docs/calendars/bikram-sambat.md`).
- `crates/time` and `crates/port-timezone`: time scales with Delta T as
  the IERS table (1956 to the present) then Espenak and Meeus (2006)
  with Morrison and Stephenson's uncertainties, the IANA leap-second
  table, civil time, zone resolution over the embedded tzdb with the
  metadata a stored chart replays, local mean time, the sunrise-anchored
  day with the polar policies, ghati-pala. Every zone resolution of the
  55 fixture charts reproduces the baseline's instant and metadata.
- `crates/port-ephemeris` (spike 3's port promoted, with the rise and
  set override), `crates/astro` (Delta T moved here from `time`; the
  IAU routines ported from ERFA with a provenance table; sidereal time
  and the obliquity; frame completion over the port; the rise and set
  solver under the sunrise conventions, with polar days reported),
  `crates/ephemeris-kit` (the conformance kit: fifteen checks, both
  engines passing), the drik solar model for the calendars, the local
  day's convention and the `SUNRISE` unknown-time fallback in `time`,
  and the adapters under `adapters/`. Measured: the geometric sunrise
  agrees with Teimeris's own search within 0.13 s; the refracted one
  within 2.5 s of the baseline's fixtures below 60° of latitude (the
  refraction convention, cruxes C34). The committee's stated method for
  Bikram Sambat (the Surya Siddhanta) recorded in the memo, and modern
  positions measured at 65 % of the official months against the text's
  98.5 %.
- `crates/siddhanta` completed to the text: the sighra daily motion
  (II.50 to 51), the latitudes (II.56 to 58) and the Lagna from the
  oblique ascensions (III.42 to 50), each reproduced against Burgess's
  worked computation for 1 January 1860; `SiddhantaProvider` presents the
  model behind the ephemeris port as a classical astronomy and passes
  the kit, whose report publishes the text's distance from modern
  astronomy (the obliquity, the sunrise, the speed rule) instead of
  gating it. The port gained `Astronomy`, `SpeedModel`, `DistanceUnit`
  and the `DUT1` override; the completion orders the zodiac shift and
  the rotation so a sidereal ecliptic provider completes to equatorial
  tropical coordinates. `crates/time` gained the planetary hours under
  the `hora_reckoning` knob (proportional by default, as the baseline's
  fixtures decide) and UT1 from a provider's DUT1.
- `fixtures/official/npns-2082-2083.json`: the national panchanga
  committee's published panchangas for BS 2082 and 2083 read into data
  (24 sankranti instants, printed places, sunrise and sunset, tithi
  ends), with tests that the SDK's engine reproduces every instant
  within 1.6 minutes and every month start, that the committee's Sun is
  the text's within 3″ and its Moon the text's with a bija of four
  revolutions fewer on the apsis, and that its star planets are modern
  positions (`docs/calendars/bikram-sambat.md`, R2; cruxes C38, C39). No
  computed number moved.
- `crates/astro`: precession as a catalogue of models (Vondrák 2011 the
  default, IAU 2006, IAU 1976, Newcomb) over new ERFA ports (the IAU 2006
  angles and matrices, the long-term poles and matrices, the vector
  primitives, each against ERFA's reference values) and Vondrák's own
  obliquity series; the ayanamsha catalogue, every epoch-defined and
  frame member computed from its published definition with the
  fitted-model correction, mean or nutated, custom definitions linear;
  the frame completion now completes a sidereal zodiac from the SDK's
  catalogue when the provider declares no override, so `sdk-only`
  sidereal charts compute for the first time. Against Teimeris's
  recorded values (`fixtures/teimeris/ayanamsha.json`, 1044 rows) the
  definitions stated in TT agree within 1e-7″ and those in Universal
  Time within 2.1e-4″. The twelve star-anchored members are refused by
  name until the star table (`docs/03-design/astro-ayanamsha-catalogue.md`).
- `crates/astro`: the twenty-two catalogued house systems (`houses`) as
  one construction with the circles each system picks, the auxiliary
  points (vertex, equatorial ascendant, the co-ascendants, the polar
  ascendant), the sign-based systems in the zodiac in use, and the four
  polar policies with the outcome reported. Measured within 5e-6° of
  Teimeris over 25 194 cusps and angles at ten latitudes
  (`fixtures/teimeris/houses.json`) and within 0.0002° of the baseline's
  55 charts between 1800 and 2200 (0.0033° beyond, the engines' long-term
  sidereal time). Houses compute for the first time
  (`docs/03-design/astro-house-systems.md`).
