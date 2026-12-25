# Brief and full answers, measured

Status: `generated` by `cargo xtask detail-tokens` and held by
`check-detail-tokens`; do not edit. Each record's example request
(`crates/sdk/tests/requests.json`) answered over the built-in ephemeris
at both details (`result-detail.md`), each written as the envelope an
agent reads (`Answered::envelope`, canonical JSON: what the agent server
sends as a tool's text), and counted by the dependency-free
approximation of `xtask/src/tokens.rs` (C1165), the ruler
`dossier-tokens-measured.md` describes: read the columns against each
other, not as a model's bill. An agent server's result carries the same
JSON twice, as text and as structured content, so a host that reads both
pays each figure twice.

## The claims

| proposed rule | verdict | measured |
|---|---|---|
| every path a brief keeps is a property of its record's answer schema, or runs into a value the schema leaves open | **holds** | 0 of 286 disagree |
| no brief leaves out the tag a `oneOf` branch is told apart by | **holds** | 0 of 286 disagree |
| every brief that keeps fields answers its example's value in fewer tokens than the full answer | **holds** | 0 of 21 disagree |
| every brief that keeps fields belongs to a record whose answer states a schema | **holds** | 0 of 21 disagree |
| every record set aside here is a record, and refuses its example over the built-in ephemeris | **holds** | 0 of 2 disagree |

## Over 76 records

| | full | brief | brief against full |
|---|---|---|---|
| the envelope | 406 249 | 144 492 | 35.6% |
| the value | 377 321 | 139 837 | 37.1% |
| the provenance | 28 130 | 3477 | 12.4% |

21 of the 76 records answered keep fields in brief; the rest answer their whole value, and every one writes the brief provenance (`Brief::PROVENANCE`).

40 of the 286 paths run into a value its schema leaves open, a section the answer carries as any JSON; what lies below is the section's own, unchecked here: `almanac.days` `muhurta.value.windows.at`, `almanac.days` `muhurta.value.windows.barredBy`, `almanac.days` `muhurta.value.windows.score`, `almanac.days` `muhurta.value.closed`, `almanac.days` `muhurta.value.daysJudged`, `almanac.days` `muhurta.value.daysCut`, `almanac.days` `muhurta.value.windowsBlackedOut`, `almanac.days` `muhurta.value.ranking`, `almanac.days` `muhurta.value.unjudged`, `almanac.days` `sky.value.from`, `almanac.days` `sky.value.to`, `almanac.days` `sky.value.sun.state`, `almanac.days` `sky.value.moon.state`, `almanac.disagreements` `days.value.otherProfile`, `almanac.disagreements` `days.value.compared`, `almanac.disagreements` `days.value.months.first`, `almanac.disagreements` `days.value.months.last`, `almanac.disagreements` `days.value.months.official.amanta`, `almanac.disagreements` `days.value.months.official.kind`, `almanac.disagreements` `days.value.months.other.amanta`, `almanac.disagreements` `days.value.months.other.kind`, `almanac.disagreements` `days.value.months.reason`, `almanac.disagreements` `days.value.months.marginMinutes`, `almanac.disagreements` `days.value.days.date`, `almanac.disagreements` `days.value.days.tithi.official.member`, `almanac.disagreements` `days.value.days.tithi.other.member`, `almanac.disagreements` `days.value.days.tithi.reason`, `almanac.disagreements` `days.value.days.tithi.marginMinutes`, `almanac.disagreements` `festivals.value.otherProfile`, `almanac.disagreements` `festivals.value.compared`, `almanac.disagreements` `festivals.value.observances.rule`, `almanac.disagreements` `festivals.value.observances.official.day`, `almanac.disagreements` `festivals.value.observances.other.day`, `almanac.disagreements` `festivals.value.observances.reason`, `almanac.disagreements` `festivals.value.observances.marginMinutes`, `almanac.disagreements` `festivals.value.ekadashis.rule`, `almanac.disagreements` `festivals.value.ekadashis.official.day`, `almanac.disagreements` `festivals.value.ekadashis.other.day`, `almanac.disagreements` `festivals.value.ekadashis.reason`, `almanac.disagreements` `festivals.value.ekadashis.marginMinutes`.

Set aside:

- `engine.call`: asks an engine's own operation, which the built-in ephemeris has none of; its value is the engine's JSON, unread by the SDK, so its brief is the whole (refused here: UNSUPPORTED).
- `engine.manifest`: describes an engine's own operations, which the built-in ephemeris has none of; its brief is the whole (refused here: UNSUPPORTED).

## Each record

Tokens of the envelope at each detail, and what the brief keeps of the
value.

| record | full | brief | brief against full | the brief keeps |
|---|---|---|---|---|
| `almanac.aayadi` | 888 | 888 | 100.0% | the whole value |
| `almanac.anniversaries` | 17 350 | 6364 | 36.7% | `anniversaries.key`, `anniversaries.kind`, `anniversaries.origin`, `anniversaries.observance.rule`, `anniversaries.observance.day`, `anniversaries.observance.tithi`, `anniversaries.observance.month`, `anniversaries.observance.adhika`, `anniversaries.observance.case`, `anniversaries.observance.choice`, `ekadashis`, `observances`, `unjudged` |
| `almanac.ashauch` | 1008 | 193 | 19.1% | `key`, `kind`, `relation`, `start`, `end`, `length`, `days` |
| `almanac.ashauchKin` | 144 | 144 | 100.0% | the whole value |
| `almanac.ashauchRite` | 106 | 106 | 100.0% | the whole value |
| `almanac.blackouts` | 898 | 265 | 29.5% | the whole value |
| `almanac.cells` | 14 089 | 13 524 | 96.0% | the whole value |
| `almanac.changes` | 821 | 250 | 30.5% | the whole value |
| `almanac.daySeries` | 7598 | 6875 | 90.5% | the whole value |
| `almanac.days` | 153 228 | 12 555 | 8.2% | `days.day`, `days.limbs`, `days.kaalas`, `days.durmuhurtas`, `days.month`, `days.moon`, `days.sun`, `days.omens`, `festivals.value`, `years.value`, `eclipses.value`, `nepalSambat.value`, `muhurta.value.windows.at`, `muhurta.value.windows.barredBy`, `muhurta.value.windows.score`, `muhurta.value.closed`, `muhurta.value.daysJudged`, `muhurta.value.daysCut`, `muhurta.value.windowsBlackedOut`, `muhurta.value.ranking`, `muhurta.value.unjudged`, `sky.value.from`, `sky.value.to`, `sky.value.sun.state`, `sky.value.moon.state`, `visible.value` |
| `almanac.deathTime` | 870 | 316 | 36.3% | the whole value |
| `almanac.digest` | 3565 | 179 | 5.0% | `format`, `days`, `size`, `seal` |
| `almanac.disagreements` | 1873 | 115 | 6.1% | `days.value.otherProfile`, `days.value.compared`, `days.value.months.first`, `days.value.months.last`, `days.value.months.official.amanta`, `days.value.months.official.kind`, `days.value.months.other.amanta`, `days.value.months.other.kind`, `days.value.months.reason`, `days.value.months.marginMinutes`, `days.value.days.date`, `days.value.days.tithi.official.member`, `days.value.days.tithi.other.member`, `days.value.days.tithi.reason`, `days.value.days.tithi.marginMinutes`, `festivals.value.otherProfile`, `festivals.value.compared`, `festivals.value.observances.rule`, `festivals.value.observances.official.day`, `festivals.value.observances.other.day`, `festivals.value.observances.reason`, `festivals.value.observances.marginMinutes`, `festivals.value.ekadashis.rule`, `festivals.value.ekadashis.official.day`, `festivals.value.ekadashis.other.day`, `festivals.value.ekadashis.reason`, `festivals.value.ekadashis.marginMinutes` |
| `almanac.elect` | 2631 | 884 | 33.6% | `windows.rank`, `windows.at`, `windows.open`, `windows.holds.clause`, `windows.holds.grade`, `windows.fails.clause`, `windows.barredBy`, `closed`, `daysJudged`, `daysCut`, `windowsBlackedOut`, `ranking`, `unjudged` |
| `almanac.festivalPack` | 3520 | 1644 | 46.7% | `pack`, `rules.key`, `rules.form`, `rules.meta`, `rules.subjectTo`, `rules.lastYear` |
| `almanac.festival_calendar` | 6539 | 5807 | 88.8% | the whole value |
| `almanac.firstYear` | 12 552 | 4199 | 33.5% | `key`, `origin`, `dayOne`, `eleventhDay`, `sapindana`, `rites.rite`, `rites.place`, `rites.month`, `rites.adhika`, `rites.day`, `rites.form`, `rites.year`, `rites.observance.day` |
| `almanac.household` | 1436 | 311 | 21.7% | `observers.key`, `observers.pureAt`, `observers.periods.key`, `observers.periods.kind`, `observers.periods.relation`, `observers.periods.start`, `observers.periods.end`, `observers.periods.length`, `observers.periods.days` |
| `almanac.limbAngles` | 801 | 247 | 30.8% | the whole value |
| `almanac.limbDetails` | 4314 | 3750 | 86.9% | the whole value |
| `almanac.navatara` | 1221 | 1221 | 100.0% | the whole value |
| `almanac.next` | 1632 | 484 | 29.7% | `day`, `keys`, `from`, `searchedDays`, `festivals.observances.rule`, `festivals.observances.day`, `festivals.observances.tithi`, `festivals.observances.month`, `festivals.observances.choice`, `festivals.ekadashis`, `festivals.unjudged` |
| `almanac.observance` | 36 020 | 18 128 | 50.3% | `traditions.name`, `traditions.rule`, `traditions.reckoning`, `traditions.profile`, `occurrences.month`, `occurrences.adhika`, `occurrences.kept.tradition`, `occurrences.kept.day`, `occurrences.kept.fast.rule`, `occurrences.kept.fast.tithi`, `occurrences.kept.fast.month`, `occurrences.kept.fast.adhika`, `occurrences.kept.fast.choice`, `occurrences.kept.fast.day`, `occurrences.kept.fast.parana.day`, `occurrences.kept.fast.parana.kept.span`, `occurrences.agree`, `occurrences.differs`, `occurrences.reason`, `unjudged`, `parted` |
| `almanac.occurrences` | 4075 | 1317 | 32.3% | `keys`, `years.year`, `years.days`, `years.festivals.observances.rule`, `years.festivals.observances.day`, `years.festivals.observances.tithi`, `years.festivals.observances.month`, `years.festivals.ekadashis`, `years.festivals.unjudged` |
| `almanac.pakshi` | 14 007 | 2727 | 19.5% | `date`, `reading.day`, `reading.bird`, `reading.deathBird`, `reading.deadToday`, `reading.eaters`, `reading.yamas.half`, `reading.yamas.yama`, `reading.yamas.span`, `reading.yamas.activity`, `reading.yamas.quality` |
| `almanac.people` | 3800 | 1744 | 45.9% | `day`, `sunrise`, `nextSunrise`, `nakshatra`, `moonSign`, `dasha`, `people.name`, `people.birthStar`, `people.moonSign`, `people.lagna`, `people.dasha`, `people.tara`, `people.chandraHouse`, `people.chandrashtama`, `people.sadeSati`, `people.transits.graha`, `people.transits.house`, `people.transits.verdict`, `people.hits` |
| `almanac.publishedReasons` | 859 | 124 | 14.4% | the whole value |
| `almanac.rangeSpans` | 1523 | 879 | 57.7% | the whole value |
| `almanac.sankalpa` | 1380 | 820 | 59.4% | the whole value |
| `almanac.sankalpaWords` | 1842 | 1290 | 70.0% | the whole value |
| `almanac.sentences` | 3687 | 1012 | 27.4% | `sentences.text`, `locale`, `withheld`, `draft` |
| `almanac.skyPose` | 5686 | 786 | 13.8% | `pose`, `sky.at`, `sky.grahas`, `sky.stars`, `screen.grahas`, `screen.stars` |
| `almanac.skyState` | 1264 | 698 | 55.2% | the whole value |
| `almanac.skyView` | 3742 | 614 | 16.4% | `at`, `grahas`, `stars` |
| `almanac.sunCrossings` | 1274 | 703 | 55.2% | the whole value |
| `calendar.add` | 149 | 149 | 100.0% | the whole value |
| `calendar.between` | 28 | 28 | 100.0% | the whole value |
| `calendar.convert` | 149 | 149 | 100.0% | the whole value |
| `calendar.in_era` | 151 | 151 | 100.0% | the whole value |
| `chart.astrocartography` | 4322 | 3695 | 85.5% | the whole value |
| `chart.disagreements` | 1550 | 882 | 56.9% | `otherProfile`, `at`, `compared`, `lagna`, `grahas`, `nakshatra`, `dashas`, `yogas` |
| `chart.found` | 33 377 | 17 481 | 52.4% | `charts.foundation.instant`, `charts.foundation.place`, `charts.foundation.kind`, `charts.foundation.zodiac`, `charts.foundation.lagna_deg`, `charts.foundation.houses`, `charts.foundation.grahas.graha`, `charts.foundation.grahas.longitude_deg`, `charts.foundation.grahas.speed_deg_per_day`, `charts.foundation.grahas.placement`, `charts.foundation.grahas.house`, `charts.panchanga`, `charts.vargas`, `charts.state`, `charts.aspects`, `charts.points`, `charts.houses`, `charts.ashtakavarga`, `charts.vimshopaka`, `charts.vaiseshikamsa`, `charts.shadbala.grahas.graha`, `charts.shadbala.grahas.rupas`, `charts.shadbala.grahas.required_rupas`, `charts.shadbala.grahas.strong`, `charts.bhava_bala`, `charts.dasha_phala`, `charts.jaimini`, `charts.avakahada`, `charts.moment`, `charts.drawings`, `charts.dashas`, `readings`, `plans`, `sade_sati`, `gochar`, `hits`, `sarvatobhadra`, `dossier`, `dignities`, `fortitudes.scores`, `fortitudes.planets`, `fortitudes.almutens`, `lots.sect`, `lots.lots`, `considerations`, `perfections`, `matchings`, `svgs`, `kp.chart.planets`, `kp.significators`, `kp.ruling`, `prashna`, `remedies`, `lalkitab`, `rectification`, `varsha`, `tithi_pravesha`, `masa_pravesha`, `western` |
| `chart.mundane` | 801 | 185 | 23.1% | the whole value |
| `chart.rashifal` | 18 079 | 4862 | 26.9% | `period.first`, `period.last`, `period.instant`, `period.transits`, `period.retrograde`, `period.panchanga`, `period.readings.rashi`, `period.readings.saturn`, `period.readings.events`, `baseline`, `plans` |
| `chart.relocated` | 1101 | 487 | 44.2% | the whole value |
| `frame.positions` | 1455 | 907 | 62.3% | the whole value |
| `geo.list` | 442 | 442 | 100.0% | the whole value |
| `geo.names` | 316 | 316 | 100.0% | the whole value |
| `geo.place` | 274 | 274 | 100.0% | the whole value |
| `geo.resolve` | 229 | 229 | 100.0% | the whole value |
| `geo.reverse` | 916 | 916 | 100.0% | the whole value |
| `geo.search` | 240 | 240 | 100.0% | the whole value |
| `intl.date` | 238 | 238 | 100.0% | the whole value |
| `intl.dates` | 252 | 252 | 100.0% | the whole value |
| `intl.inWords` | 218 | 218 | 100.0% | the whole value |
| `intl.lexicon` | 5835 | 5835 | 100.0% | the whole value |
| `intl.lookup` | 1008 | 1008 | 100.0% | the whole value |
| `intl.render` | 159 | 159 | 100.0% | the whole value |
| `intl.time` | 183 | 183 | 100.0% | the whole value |
| `matching.band` | 115 | 115 | 100.0% | the whole value |
| `matching.naam` | 1293 | 1293 | 100.0% | the whole value |
| `naming.check` | 1013 | 1013 | 100.0% | the whole value |
| `naming.of` | 120 | 120 | 100.0% | the whole value |
| `naming.read` | 1125 | 1125 | 100.0% | the whole value |
| `naming.suggest` | 584 | 584 | 100.0% | the whole value |
| `naming.syllables` | 1323 | 1323 | 100.0% | the whole value |
| `numerology.profile` | 889 | 889 | 100.0% | the whole value |
| `research.study` | 1466 | 851 | 58.0% | the whole value |
| `settings.diff` | 141 | 141 | 100.0% | the whole value |
| `settings.explain` | 4951 | 4951 | 100.0% | the whole value |
| `time.civil` | 263 | 263 | 100.0% | the whole value |
| `time.convert` | 104 | 104 | 100.0% | the whole value |
| `time.resolve` | 210 | 210 | 100.0% | the whole value |
| `verify.claims` | 965 | 416 | 43.1% | the whole value |
| `verify.issue` | 3651 | 324 | 8.9% | `answer`, `receipt.format`, `receipt.record`, `receipt.requestDigest`, `receipt.outputDigest`, `receipt.digest` |
| `verify.receipt` | 321 | 321 | 100.0% | the whole value |

## What each brief leaves out

Every property the record's answer schema states beside a path its brief
keeps and the brief does not keep, read from the schema rather than from
the example, so a field the example leaves empty is listed too. A field
added to an answer is left out of its brief until its record's list
names it.

- `almanac.anniversaries`: `added`, `anniversaries.count`, `anniversaries.dayRule`, `anniversaries.monthBy`, `anniversaries.observance.barred`, `anniversaries.observance.beginsAfterSunrise`, `anniversaries.observance.decidedBy`, `anniversaries.observance.extents`, `anniversaries.observance.malamasa`, `anniversaries.observance.marginSeconds`, `anniversaries.observance.moonrise`, `anniversaries.observance.parana`, `anniversaries.observance.published`, `anniversaries.observance.sait`, `applied`, `dated`, `groups`, `holidays`, `unplaced`.
- `almanac.ashauch`: `clause`, `dayOne`, `dayOneBy`, `lastDay`, `overlap`, `ritesFrom`, `sex`, `table`.
- `almanac.days`: `dayHashes`, `days.choghadiya`, `days.clock`, `days.ghati_reckoning`, `days.godhuli`, `days.gowri`, `days.homa_ahuti`, `days.horas`, `days.lagnas`, `days.markers`, `days.muhurtas`, `days.named_panchaka`, `days.punya_kala`, `days.shiva_vasa`, `days.uncertainty`, `days.velas`, `days.window`, `eclipses.provenance`, `festivals.provenance`, `muhurta.provenance`, `nepalSambat.provenance`, `sky.provenance`, `visible.provenance`, `years.provenance`.
- `almanac.digest`: `base64`.
- `almanac.disagreements`: `days.provenance`, `festivals.provenance`.
- `almanac.elect`: `windows.fails.at`, `windows.fails.by`, `windows.fails.choghadiya`, `windows.fails.count`, `windows.fails.grade`, `windows.fails.grahas`, `windows.fails.holds`, `windows.fails.house`, `windows.fails.kaala`, `windows.fails.karana`, `windows.fails.lord`, `windows.fails.masa`, `windows.fails.nakshatra`, `windows.fails.navamsa`, `windows.fails.pada`, `windows.fails.panchaka`, `windows.fails.reading`, `windows.fails.row`, `windows.fails.second`, `windows.fails.sign`, `windows.fails.tithi`, `windows.fails.twelfth`, `windows.fails.vara`, `windows.fails.with`, `windows.fails.yoga`, `windows.holds.at`, `windows.holds.by`, `windows.holds.choghadiya`, `windows.holds.count`, `windows.holds.grahas`, `windows.holds.holds`, `windows.holds.house`, `windows.holds.kaala`, `windows.holds.karana`, `windows.holds.lord`, `windows.holds.masa`, `windows.holds.nakshatra`, `windows.holds.navamsa`, `windows.holds.pada`, `windows.holds.panchaka`, `windows.holds.reading`, `windows.holds.row`, `windows.holds.second`, `windows.holds.sign`, `windows.holds.tithi`, `windows.holds.twelfth`, `windows.holds.vara`, `windows.holds.with`, `windows.holds.yoga`, `windows.reasons`, `windows.score`.
- `almanac.festivalPack`: `about`, `holidayYears`, `holidays`, `holidaysSince`, `restDays`, `rules.significance`, `rules.source`, `rules.unsourced`, `unwritten`.
- `almanac.firstYear`: `dayOneBy`, `rites.bars`, `rites.clause`, `rites.drawnTo`, `rites.observance.adhika`, `rites.observance.barred`, `rites.observance.beginsAfterSunrise`, `rites.observance.case`, `rites.observance.choice`, `rites.observance.decidedBy`, `rites.observance.extents`, `rites.observance.malamasa`, `rites.observance.marginSeconds`, `rites.observance.month`, `rites.observance.moonrise`, `rites.observance.parana`, `rites.observance.published`, `rites.observance.rule`, `rites.observance.sait`, `rites.observance.tithi`.
- `almanac.household`: `observers.periods.clause`, `observers.periods.dayOne`, `observers.periods.dayOneBy`, `observers.periods.lastDay`, `observers.periods.overlap`, `observers.periods.ritesFrom`, `observers.periods.sex`, `observers.periods.table`.
- `almanac.next`: `festivals.added`, `festivals.anniversaries`, `festivals.applied`, `festivals.dated`, `festivals.groups`, `festivals.holidays`, `festivals.observances.adhika`, `festivals.observances.barred`, `festivals.observances.beginsAfterSunrise`, `festivals.observances.case`, `festivals.observances.decidedBy`, `festivals.observances.extents`, `festivals.observances.malamasa`, `festivals.observances.marginSeconds`, `festivals.observances.moonrise`, `festivals.observances.parana`, `festivals.observances.published`, `festivals.observances.sait`, `festivals.unplaced`, `group`, `limitDays`.
- `almanac.observance`: `occurrences.kept.fast.days`, `occurrences.kept.fast.excess`, `occurrences.kept.fast.mahadvadashi`, `occurrences.kept.fast.marginSeconds`, `occurrences.kept.fast.parana.barred`, `occurrences.kept.fast.parana.hariVasaraEnds`, `occurrences.kept.fast.parana.kept.at`, `occurrences.kept.fast.parana.kept.fromBy`, `occurrences.kept.fast.parana.kept.toBy`, `occurrences.kept.fast.parana.tithi`, `occurrences.kept.fast.pierced`, `occurrences.kept.fast.piercedAt`, `occurrences.kept.fast.published`, `occurrences.kept.fast.tithis`, `occurrences.kept.observance`, `traditions.provider`, `traditions.settingsHash`.
- `almanac.occurrences`: `years.festivals.added`, `years.festivals.anniversaries`, `years.festivals.applied`, `years.festivals.dated`, `years.festivals.groups`, `years.festivals.holidays`, `years.festivals.observances.adhika`, `years.festivals.observances.barred`, `years.festivals.observances.beginsAfterSunrise`, `years.festivals.observances.case`, `years.festivals.observances.choice`, `years.festivals.observances.decidedBy`, `years.festivals.observances.extents`, `years.festivals.observances.malamasa`, `years.festivals.observances.marginSeconds`, `years.festivals.observances.moonrise`, `years.festivals.observances.parana`, `years.festivals.observances.published`, `years.festivals.observances.sait`, `years.festivals.unplaced`, `years.first`, `years.last`.
- `almanac.pakshi`: `reading.yamas.subs`.
- `almanac.people`: `people.dashaOpens`, `people.transits.fruitfulNow`, `people.transits.fruition`, `people.transits.goodHouse`, `people.transits.obstructedBy`, `people.transits.transit`, `people.transits.vedhaHouse`.
- `almanac.sentences`: `sentences.key`, `sentences.params`.
- `almanac.skyPose`: `screen.ecliptic`, `screen.horizon`, `sky.atmosphere`, `sky.ecliptic`, `sky.eclipticStepDeg`, `sky.horizon`, `sky.horizonStepDeg`, `sky.obliquityDeg`, `sky.siderealTimeDeg`, `verticalFovDeg`.
- `almanac.skyView`: `atmosphere`, `ecliptic`, `eclipticStepDeg`, `horizon`, `horizonStepDeg`, `obliquityDeg`, `siderealTimeDeg`.
- `chart.disagreements`: `otherSettingsHash`.
- `chart.found`: `charts.foundation.chalit`, `charts.foundation.clock`, `charts.foundation.day`, `charts.foundation.day_lagna_deg`, `charts.foundation.grahas.distance_au`, `charts.foundation.grahas.latitude_deg`, `charts.foundation.grahas.tropical_deg`, `charts.foundation.lilith`, `charts.foundation.outer`, `charts.foundation.steps`, `charts.foundation.timing`, `charts.shadbala.grahas.ashubha_rashmi`, `charts.shadbala.grahas.cheshta`, `charts.shadbala.grahas.dig`, `charts.shadbala.grahas.drik`, `charts.shadbala.grahas.ishta`, `charts.shadbala.grahas.kaala`, `charts.shadbala.grahas.kashta`, `charts.shadbala.grahas.naisargika`, `charts.shadbala.grahas.sthana`, `charts.shadbala.grahas.subha_rashmi`, `charts.shadbala.grahas.virupas`, `charts.shadbala.rules`, `fortitudes.dignities`, `fortitudes.rules`, `fortitudes.sky`, `hashes`, `kp.chart.cusps`, `kp.chart.system`, `lots.fortuneReversed`, `lots.request`.
- `chart.rashifal`: `period.readings.gochar`, `period.readings.holds`, `period.reference`, `period.scored`, `readings`, `sadeSati`.
- `verify.issue`: `receipt.calculationVersion`, `receipt.catalogueVersion`, `receipt.locale`, `receipt.packs`, `receipt.provider`, `receipt.request`, `receipt.sdkVersion`, `receipt.settings`, `receipt.tzdb`.

## The fields of the larger answers

Each record whose full answer is 400 tokens or more, its value's
top-level fields (an answer that is a list, its items' fields summed)
with their tokens, largest first; a field the brief keeps any of is
marked.

- `almanac.aayadi`: `quantities` 713 (kept), `clauses` 123 (kept), `unjudged` 18 (kept), `system` 9 (kept), `vyaya` 6 (kept), `tara` 5 (kept).
- `almanac.anniversaries`: `anniversaries` 16 463 (kept), `ekadashis` 8 (kept), `observances` 8 (kept), `unjudged` 7 (kept).
- `almanac.ashauch`: `dayOne` 83, `lastDay` 83, `clause` 64, `dayOneBy` 15, `length` 15 (kept), `end` 11 (kept), `start` 11 (kept), `table` 10, `key` 9 (kept), `relation` 9 (kept), `kind` 8 (kept), `days` 5 (kept).
- `almanac.blackouts`: `at` 91 (kept), `kind` 42 (kept).
- `almanac.cells`: `cells` 13 408 (kept).
- `almanac.changes`: `points` 101 (kept), `window` 32 (kept).
- `almanac.daySeries`: `windows` 6638 (kept), `date` 77 (kept), `nextSunrise` 14 (kept), `sunset` 13 (kept), `sunrise` 12 (kept).
- `almanac.days`: `sky` 96 782 (kept), `muhurta` 33 879 (kept), `days` 16 112 (kept), `years` 2504 (kept), `festivals` 1349 (kept), `nepalSambat` 963 (kept), `eclipses` 686 (kept), `dayHashes` 115.
- `almanac.deathTime`: `death` 88 (kept), `cremation` 86 (kept), `table` 10 (kept), `rites` 7 (kept).
- `almanac.digest`: `base64` 2676, `seal` 44 (kept), `format` 6 (kept), `size` 6 (kept), `days` 5 (kept).
- `almanac.disagreements`: `festivals` 952 (kept), `days` 911 (kept).
- `almanac.elect`: `windows` 1467 (kept), `unjudged` 122 (kept), `ranking` 9 (kept), `windowsBlackedOut` 9 (kept), `closed` 7 (kept), `daysJudged` 7 (kept), `daysCut` 6 (kept).
- `almanac.festivalPack`: `rules` 3499 (kept), `pack` 11 (kept).
- `almanac.festival_calendar`: .
- `almanac.firstYear`: `rites` 11 522 (kept), `origin` 87 (kept), `eleventhDay` 84 (kept), `sapindana` 84 (kept), `dayOne` 83 (kept), `dayOneBy` 15, `key` 9 (kept).
- `almanac.household`: `observers` 767 (kept).
- `almanac.limbAngles`: `elongationDeg` 28 (kept), `moonDeg` 24 (kept), `sunDeg` 24 (kept), `yogaDeg` 24 (kept), `at` 18 (kept).
- `almanac.limbDetails`: `nakshatra` 1687 (kept), `karana` 586 (kept), `yoga` 505 (kept), `tithi` 484 (kept), `date` 154 (kept), `atSunrise` 147 (kept), `nextSunrise` 27 (kept), `sunrise` 25 (kept).
- `almanac.navatara`: `nakshatra` 293 (kept), `tara` 225 (kept), `special` 182 (kept), `count` 162 (kept), `cycle` 162 (kept).
- `almanac.next`: `festivals` 493 (kept), `day` 82 (kept), `from` 82 (kept), `keys` 13 (kept), `limitDays` 7, `searchedDays` 7 (kept).
- `almanac.observance`: `occurrences` 34 700 (kept), `traditions` 441 (kept), `unjudged` 7 (kept), `parted` 6 (kept).
- `almanac.occurrences`: `years` 3286 (kept), `keys` 13 (kept).
- `almanac.pakshi`: `reading` 12 945 (kept), `date` 231 (kept).
- `almanac.people`: `people` 2852 (kept), `day` 59 (kept), `nextSunrise` 13 (kept), `sunrise` 13 (kept), `dasha` 10 (kept), `nakshatra` 10 (kept), `moonSign` 9 (kept).
- `almanac.publishedReasons`: `reasons` 7 (kept).
- `almanac.rangeSpans`: `from` 198 (kept), `to` 198 (kept), `kind` 136 (kept), `member` 133 (kept).
- `almanac.sankalpa`: `year` 226 (kept), `month` 187 (kept), `date` 82 (kept), `tithi` 15 (kept), `nakshatra` 14 (kept), `ayana` 13 (kept), `nextSunrise` 13 (kept), `sunrise` 13 (kept), `jupiter` 12 (kept), `karana` 12 (kept), `paksha` 12 (kept), `sun` 12 (kept), `ayanaReckoning` 11 (kept), `moon` 11 (kept), `rituReckoning` 11 (kept), `at` 10 (kept), `ritu` 10 (kept), `vara` 10 (kept), `yoga` 10 (kept).
- `almanac.sankalpaWords`: `text` 691 (kept), `params` 450 (kept), `tradition` 17 (kept), `locale` 10 (kept).
- `almanac.sentences`: `sentences` 2833 (kept), `locale` 12 (kept), `draft` 7 (kept), `withheld` 7 (kept).
- `almanac.skyPose`: `sky` 2988 (kept), `screen` 1832 (kept), `pose` 48 (kept), `verticalFovDeg` 14.
- `almanac.skyState`: `moonLight` 206 (kept), `moon` 151 (kept), `sun` 151 (kept), `at` 27 (kept), `utcOffsetSeconds` 27 (kept).
- `almanac.skyView`: `ecliptic` 1699, `horizon` 795, `grahas` 262 (kept), `stars` 227 (kept), `atmosphere` 26, `siderealTimeDeg` 14, `obliquityDeg` 13, `at` 9 (kept), `eclipticStepDeg` 8, `horizonStepDeg` 8.
- `almanac.sunCrossings`: `altitudes` 428 (kept), `date` 154 (kept).
- `chart.astrocartography`: `lines` 3494 (kept), `greenwichRamcDeg` 14 (kept), `obliquityDeg` 13 (kept), `projection` 12 (kept), `instant` 10 (kept), `toleranceDeg` 10 (kept), `latitudeLimitDeg` 8 (kept), `stepDeg` 6 (kept).
- `chart.disagreements`: `dashas` 387 (kept), `yogas` 157 (kept), `lagna` 96 (kept), `nakshatra` 83 (kept), `otherSettingsHash` 47, `otherProfile` 15 (kept), `at` 9 (kept), `grahas` 7 (kept), `compared` 6 (kept).
- `chart.found`: `charts` 12 049 (kept), `kp` 10 476 (kept), `fortitudes` 6979 (kept), `lots` 1719 (kept), `western` 930 (kept), `varsha` 251 (kept), `hashes` 81, `tithi_pravesha` 10 (kept), `considerations` 9 (kept), `masa_pravesha` 9 (kept), `rectification` 9 (kept), `sarvatobhadra` 9 (kept), `dignities` 8 (kept), `matchings` 8 (kept), `perfections` 8 (kept), `sade_sati` 8 (kept), `dossier` 7 (kept), `gochar` 7 (kept), `lalkitab` 7 (kept), `plans` 7 (kept), `prashna` 7 (kept), `readings` 7 (kept), `remedies` 7 (kept), `hits` 6 (kept), `svgs` 6 (kept).
- `chart.mundane`: `instant` 12 (kept), `kind` 12 (kept), `latitudeDeg` 10 (kept), `longitudeDeg` 9 (kept), `utcOffsetSeconds` 9 (kept), `altitudeM` 8 (kept).
- `chart.rashifal`: `period` 13 587 (kept), `baseline` 3711 (kept).
- `chart.relocated`: `places` 353 (kept), `obliquityDeg` 13 (kept), `instant` 10 (kept).
- `frame.positions`: `columns` 691 (kept), `steps` 98 (kept).
- `geo.list`: `parents` 160 (kept), `population` 48 (kept), `label` 31 (kept), `latitudeDeg` 20 (kept), `longitudeDeg` 20 (kept), `id` 18 (kept), `kind` 18 (kept), `name` 17 (kept), `nameLang` 16 (kept), `class` 12 (kept), `level` 12 (kept), `code` 10 (kept), `line` 10 (kept), `zone` 10 (kept).
- `geo.reverse`: `near` 572 (kept), `admin` 334 (kept).
- `intl.lexicon`: `entries` 5813 (kept), `locale` 12 (kept).
- `intl.lookup`: `matches` 999 (kept).
- `matching.naam`: `porutham` 602 (kept), `ashta` 563 (kept), `bride` 41 (kept), `groom` 39 (kept), `varga` 35 (kept).
- `naming.check`: `check` 985 (kept), `refused` 12 (kept).
- `naming.read`: `reading` 1097 (kept), `refused` 12 (kept).
- `naming.suggest`: `names` 390 (kept), `prescribed` 134 (kept), `book` 41 (kept), `refused` 7 (kept).
- `naming.syllables`: `initials` 463 (kept), `devanagari` 130 (kept), `rashi` 130 (kept), `nakshatra` 129 (kept), `varga` 104 (kept), `iast` 99 (kept), `cell` 65 (kept), `pada` 65 (kept).
- `numerology.profile`: `chaldeanName` 348 (kept), `pythagoreanName` 348 (kept), `pythagoreanBirth` 114 (kept), `chaldeanBirth` 60 (kept), `baseline` 6 (kept).
- `research.study`: `rows` 733 (kept).
- `settings.explain`: `knobs` 4881 (kept), `settingsHash` 45 (kept), `profile` 14 (kept).
- `verify.claims`: `claims` 297 (kept).
- `verify.issue`: `receipt` 3494 (kept), `answer` 147 (kept).
