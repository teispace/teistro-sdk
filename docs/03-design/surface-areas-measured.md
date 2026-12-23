# The surface areas, measured

Status: `generated` by `cargo xtask areas`, gated by `check-areas`. Do not edit. Read from `idl/api.json`, the boundary's own description, and from `bindings/node/lib/index.js`, the one ergonomic layer whose areas and the entry points they reach can both be read from one file.

The surface is `sdk.<area>.<operation>` (ADR-0030, designed in [`surface-areas.md`](surface-areas.md)). This measured the grouping **before** it was built, and falsified the rule the ADR words it by: five boundary modules were never reached by anything a consumer called, one member reached two, and the areas had to be chosen with the derivation as evidence rather than derived from it. That argument is made and [the design page](surface-areas.md) keeps it.

What this page holds now is **the built thing**: the areas the layer wires, what each reaches, and the properties a namespaced surface has to keep as the remaining phases add to it.

## The properties

| proposed rule | verdict | measured |
|---|---|---|
| a boundary module a consumer reaches is reached from one area | **holds** | 0 of 23 disagree; so no operation can be looked for under two names |
| every area holds an operation that reaches the boundary | **holds** | 0 of 14 disagree |
| no operation's name repeats its own area's | **holds** | 0 of 111 disagree; which is what the namespace is for |
| every boundary module is reached, or is the caller's memory or the context's life | **holds** | 0 of 31 disagree; unreached: `blob`, `lib`, `provider`, `string` |
| an entry point's name already carries its own module | falsified | 48 of 133 disagree; the exceptions are `ts_abi_version`, `ts_sdk_version`, `ts_catalogue_version`, `ts_default_profile`, `ts_build_info`, `ts_status_message`, `ts_error_free`, `ts_frame_positions`, `ts_almanac_disagreements`, `ts_almanac_published_reasons`, `ts_almanac_sankalpa`, `ts_almanac_sankalpa_words`, `ts_almanac_ashauch`, `ts_almanac_household`, `ts_almanac_ashauch_kin`, `ts_almanac_ashauch_rite`, `ts_almanac_death_time`, `ts_almanac_first_year`, `ts_almanac_festival_calendar`, `ts_almanac_digest`, `ts_almanac_next`, `ts_almanac_occurrences`, `ts_almanac_sentences`, `ts_almanac_anniversaries`, `ts_almanac_festival_pack`, `ts_almanac_changes`, `ts_almanac_cells`, `ts_almanac_sky_view`, `ts_almanac_sky_pose`, `ts_almanac_limb_angles`, `ts_almanac_sun_crossings`, `ts_almanac_limb_details`, `ts_almanac_range_spans`, `ts_almanac_blackouts`, `ts_almanac_sky_state`, `ts_almanac_day_series`, `ts_almanac_change_pack`, `ts_almanac_sunrise_pack`, `ts_almanac_load_change_pack`, `ts_almanac_load_sunrise_pack`, `ts_matching_band`, `ts_chart_relocated`, `ts_chart_astrocartography`, `ts_chart_mundane`, `ts_almanac_elect`, `ts_almanac_observance`, `ts_almanac_people`, `ts_context_new_with_provider` |
| every operation the layer declares is listed by every parity runner | falsified | 116 of 499 disagree; unlisted: `(root).with_settings by parity.mjs`, `(root).explain_settings by parity.mjs`, `(root).check_profile by parity.mjs`, `(root).coverage by parity.mjs`, `(root).diff_settings by parity.mjs`, `(root).record by parity.mjs`, `(root).recorded_settings by parity.mjs`, `intl.lookup_locale by parity.mjs`, `intl.in_words by parity.mjs`, `intl.time by parity.mjs`, `intl.date by parity.mjs`, `intl.lexicon by parity.mjs`, `intl.lookup by parity.mjs`, `intl.dates by parity.mjs`, `almanac.household by parity.mjs`, `almanac.ashauch_kin by parity.mjs`, `almanac.ashauch_rite by parity.mjs`, `almanac.death_time by parity.mjs`, `almanac.sky_view by parity.mjs`, `almanac.sky_pose by parity.mjs`, `almanac.limb_angles by parity.mjs`, `almanac.blackouts by parity.mjs`, `almanac.festival_pack by parity.mjs`, `almanac.elect by parity.mjs`, `almanac.observance by parity.mjs`, `almanac.people by parity.mjs`, `verify.claims by parity.mjs`, `verify.issue by parity.mjs`, `verify.receipt by parity.mjs`, `(root).with_settings by parity.dart`, `(root).explain_settings by parity.dart`, `(root).check_profile by parity.dart`, `(root).coverage by parity.dart`, `(root).diff_settings by parity.dart`, `(root).record by parity.dart`, `(root).recorded_settings by parity.dart`, `intl.lookup_locale by parity.dart`, `intl.in_words by parity.dart`, `intl.time by parity.dart`, `intl.date by parity.dart`, `intl.lexicon by parity.dart`, `intl.lookup by parity.dart`, `intl.dates by parity.dart`, `almanac.household by parity.dart`, `almanac.ashauch_kin by parity.dart`, `almanac.ashauch_rite by parity.dart`, `almanac.death_time by parity.dart`, `almanac.sky_view by parity.dart`, `almanac.sky_pose by parity.dart`, `almanac.limb_angles by parity.dart`, `almanac.blackouts by parity.dart`, `almanac.festival_pack by parity.dart`, `almanac.elect by parity.dart`, `almanac.observance by parity.dart`, `almanac.people by parity.dart`, `verify.claims by parity.dart`, `verify.issue by parity.dart`, `verify.receipt by parity.dart`, `(root).with_settings by parity.py`, `(root).explain_settings by parity.py`, `(root).check_profile by parity.py`, `(root).coverage by parity.py`, `(root).diff_settings by parity.py`, `(root).record by parity.py`, `(root).recorded_settings by parity.py`, `intl.lookup_locale by parity.py`, `intl.in_words by parity.py`, `intl.time by parity.py`, `intl.date by parity.py`, `intl.lexicon by parity.py`, `intl.lookup by parity.py`, `intl.dates by parity.py`, `almanac.household by parity.py`, `almanac.ashauch_kin by parity.py`, `almanac.ashauch_rite by parity.py`, `almanac.death_time by parity.py`, `almanac.sky_view by parity.py`, `almanac.sky_pose by parity.py`, `almanac.limb_angles by parity.py`, `almanac.blackouts by parity.py`, `almanac.festival_pack by parity.py`, `almanac.elect by parity.py`, `almanac.observance by parity.py`, `almanac.people by parity.py`, `verify.claims by parity.py`, `verify.issue by parity.py`, `verify.receipt by parity.py`, `(root).with_settings by parity.rs`, `(root).explain_settings by parity.rs`, `(root).check_profile by parity.rs`, `(root).coverage by parity.rs`, `(root).diff_settings by parity.rs`, `(root).record by parity.rs`, `(root).recorded_settings by parity.rs`, `intl.lookup_locale by parity.rs`, `intl.in_words by parity.rs`, `intl.time by parity.rs`, `intl.date by parity.rs`, `intl.lexicon by parity.rs`, `intl.lookup by parity.rs`, `intl.dates by parity.rs`, `almanac.household by parity.rs`, `almanac.ashauch_kin by parity.rs`, `almanac.ashauch_rite by parity.rs`, `almanac.death_time by parity.rs`, `almanac.sky_view by parity.rs`, `almanac.sky_pose by parity.rs`, `almanac.limb_angles by parity.rs`, `almanac.blackouts by parity.rs`, `almanac.festival_pack by parity.rs`, `almanac.elect by parity.rs`, `almanac.observance by parity.rs`, `almanac.people by parity.rs`, `verify.claims by parity.rs`, `verify.issue by parity.rs`, `verify.receipt by parity.rs` |
| every area the layer wires is named by the site's guide, and no other | falsified | 1 of 14 disagree; not on the page: `geo` |

**No operation spells its own area.** Several did on the flat surface — `convertTime`, because `convert` was taken by the calendar, is the one to remember — and each gave the word back when the namespace took it; [`surface-areas.md`](surface-areas.md) lists them. This row is the one that decays quietly as operations are added, which is why it is gated.

The unreached modules are `blob`, `lib`, `provider`, `string`. 4 of them are the plumbing the rule allows for (`blob`, `context`, `lib`, `provider`, `string`: the C caller's memory, the context's own life, and the library itself), and a rule that made an area of each would put them on the surface with nothing ever to be found under them.

### The names that do not carry their module

6 of them are `lib`'s, and `lib` is not a module in the sense the others are: it is the library itself, and `ts_sdk_version` would gain nothing by becoming `ts_lib_sdk_version`. The rule does not apply to it, and this page counts it as a miss rather than writing the exception into the rule — a rule with its exceptions inside it cannot be falsified by anything.

1 is an exception **declared in [`surface-areas.md`](surface-areas.md)** and still counted here for the same reason: `ts_context_new_with_provider`. It belongs to `context`'s family by the name a consumer calls and to `provider`'s by what it depends on, and the name that should read well is the one a consumer calls.

The remaining 41 are not accounted for: `ts_error_free`, `ts_almanac_elect`, `ts_almanac_observance`, `ts_almanac_people`, `ts_chart_relocated`, `ts_chart_astrocartography`, `ts_chart_mundane`, `ts_matching_band`, `ts_almanac_change_pack`, `ts_almanac_sunrise_pack`, `ts_almanac_load_change_pack`, `ts_almanac_load_sunrise_pack`, `ts_almanac_disagreements`, `ts_almanac_published_reasons`, `ts_almanac_sankalpa`, `ts_almanac_sankalpa_words`, `ts_almanac_ashauch`, `ts_almanac_household`, `ts_almanac_ashauch_kin`, `ts_almanac_ashauch_rite`, `ts_almanac_death_time`, `ts_almanac_first_year`, `ts_almanac_festival_calendar`, `ts_almanac_digest`, `ts_almanac_next`, `ts_almanac_occurrences`, `ts_almanac_sentences`, `ts_almanac_anniversaries`, `ts_almanac_festival_pack`, `ts_almanac_changes`, `ts_almanac_cells`, `ts_almanac_sky_view`, `ts_almanac_sky_pose`, `ts_almanac_limb_angles`, `ts_almanac_sun_crossings`, `ts_almanac_limb_details`, `ts_almanac_range_spans`, `ts_almanac_blackouts`, `ts_almanac_sky_state`, `ts_almanac_day_series`, `ts_frame_positions`.

## The areas the layer wires

**14 areas over 111 operations, and a root.** An area is a *value*: built once with the context, frozen, and destructurable, which is what makes the grouping worth having rather than merely tidy.

### The root — `Context`

| operation | reaches |
|---|---|
| `engine` | — |
| `profile` | `ts_context_profile` (context) |
| `settings` | — |
| `settingsJson` | `ts_context_settings_json` (context) |
| `settingsHash` | `ts_context_settings_hash` (context) |
| `withSettings` | `ts_context_derive` (context) |
| `explainSettings` | `ts_context_explain_settings` (context) |
| `checkProfile` | `ts_context_check_profile` (context) |
| `coverage` | `ts_context_coverage` (context) |
| `diffSettings` | `ts_context_diff_settings` (context) |
| `record` | `ts_record_answer` (record) |
| `recordedSettings` | `ts_recorded_settings` (recorded) |
| `positions` | `ts_frame_pack` (frame), `ts_positions` (positions) |
| `dispose` | `ts_context_free` (context) |

### `sdk.calendar` — `CalendarArea`

| operation | reaches |
|---|---|
| `dateOf` | `ts_calendar_from_fixed` (calendar) |
| `fixedOf` | `ts_calendar_to_fixed` (calendar) |
| `convert` | `ts_calendar_convert` (calendar) |
| `inEra` | `ts_calendar_in_era` (calendar) |
| `weekdayOf` | `ts_calendar_weekday` (calendar) |
| `monthLength` | `ts_calendar_month_length` (calendar) |
| `isLeap` | `ts_calendar_is_leap` (calendar) |
| `add` | `ts_calendar_add` (calendar) |
| `between` | `ts_calendar_between` (calendar) |
| `tibetanYear` | `ts_calendar_tibetan_year` (calendar) |

### `sdk.time` — `TimeArea`

| operation | reaches |
|---|---|
| `resolve` | `ts_time_resolve` (time) |
| `civilOf` | `ts_time_civil` (time) |
| `convert` | `ts_time_convert` (time) |
| `deltaT` | `ts_time_delta_t` (time) |
| `zoneDatabase` | `ts_time_zone_database` (time) |
| `loadZones` | `ts_time_load_zones` (time) |

### `sdk.intl` — `IntlArea`

| operation | reaches |
|---|---|
| `locale` | `ts_intl_locale` (intl), `ts_intl_set_locale` (intl) |
| `lookupLocale` | `ts_intl_lookup_locale` (intl) |
| `render` | `ts_intl_render` (intl) |
| `has` | `ts_intl_has` (intl) |
| `transliterate` | `ts_intl_transliterate` (intl) |
| `inWords` | `ts_intl_in_words` (intl) |
| `time` | `ts_intl_time` (intl) |
| `date` | `ts_intl_date` (intl) |
| `lexicon` | `ts_intl_lexicon` (intl) |
| `lookup` | `ts_intl_lookup` (intl) |
| `dates` | `ts_intl_dates` (intl) |
| `entity` | `ts_intl_entity` (intl) |
| `messages` | — |
| `loadPack` | `ts_intl_load_pack` (intl) |

### `sdk.keys` — `KeysArea`

| operation | reaches |
|---|---|
| `id` | `ts_key_parse` (key) |
| `name` | `ts_key_name` (key) |

### `sdk.geo` — `GeoArea`

| operation | reaches |
|---|---|
| `load` | `ts_geo_load` (geo) |
| `resolve` | `ts_geo_resolve` (geo) |
| `search` | `ts_geo_search` (geo) |
| `reverse` | `ts_geo_reverse` (geo) |
| `names` | `ts_geo_names` (geo) |
| `place` | `ts_geo_place` (geo) |
| `list` | `ts_geo_list` (geo) |

### `sdk.frame` — `FrameArea`

| operation | reaches |
|---|---|
| `canonical` | `ts_frame_canonical` (frame) |
| `pack` | `ts_frame_pack` (frame) |
| `unpack` | `ts_frame_unpack` (frame) |

### `sdk.chart` — `ChartArea`

| operation | reaches |
|---|---|
| `layout` | `ts_chart_layout_row` (chart) |
| `disagreements` | `ts_chart_disagreements` (chart) |
| `found` | — |
| `mundane` | `ts_chart_mundane` (mundane) |
| `relocated` | `ts_chart_relocated` (mapping) |
| `astrocartography` | `ts_chart_astrocartography` (mapping) |
| `foundMany` | `ts_chart_found` (chart), `ts_rashifal` (rashifal) |
| `rashifal` | — |
| `rashifalMany` | `ts_rashifal` (rashifal) |

### `sdk.almanac` — `AlmanacArea`

| operation | reaches |
|---|---|
| `of` | — |
| `inZone` | `ts_panchanga_days` (panchanga) |
| `festivals` | — |
| `publishedFromSigned` | `ts_published_verify` (published) |
| `changePack` | `ts_almanac_change_pack` (packs) |
| `loadChangePack` | `ts_almanac_load_change_pack` (packs) |
| `sunrisePack` | `ts_almanac_sunrise_pack` (packs) |
| `loadSunrisePack` | `ts_almanac_load_sunrise_pack` (packs) |
| `day` | `ts_pakshi` (pakshi) |
| `pakshi` | `ts_pakshi` (pakshi) |
| `sankalpa` | `ts_almanac_sankalpa` (panchanga) |
| `sankalpaWords` | `ts_almanac_sankalpa_words` (panchanga) |
| `ashauch` | `ts_almanac_ashauch` (panchanga) |
| `household` | `ts_almanac_household` (panchanga) |
| `ashauchKin` | `ts_almanac_ashauch_kin` (panchanga) |
| `ashauchRite` | `ts_almanac_ashauch_rite` (panchanga) |
| `deathTime` | `ts_almanac_death_time` (panchanga) |
| `skyView` | `ts_almanac_sky_view` (panchanga) |
| `skyPose` | `ts_almanac_sky_pose` (panchanga) |
| `limbAngles` | `ts_almanac_limb_angles` (panchanga) |
| `blackouts` | `ts_almanac_blackouts` (panchanga) |
| `firstYear` | `ts_almanac_first_year` (panchanga), `ts_navatara` (navatara) |
| `navatara` | `ts_navatara` (navatara), `ts_aayadi` (aayadi) |
| `aayadi` | `ts_aayadi` (aayadi) |
| `disagreements` | `ts_almanac_disagreements` (panchanga) |
| `publishedReasons` | `ts_almanac_published_reasons` (panchanga) |
| `festivalCalendar` | `ts_almanac_festival_calendar` (panchanga) |
| `digest` | `ts_almanac_digest` (panchanga) |
| `anniversaries` | `ts_almanac_anniversaries` (panchanga) |
| `next` | `ts_almanac_next` (panchanga) |
| `occurrences` | `ts_almanac_occurrences` (panchanga) |
| `sentences` | `ts_almanac_sentences` (panchanga) |
| `changes` | `ts_almanac_changes` (panchanga) |
| `cells` | `ts_almanac_cells` (panchanga) |
| `festivalPack` | `ts_almanac_festival_pack` (panchanga) |
| `elect` | `ts_almanac_elect` (finders) |
| `observance` | `ts_almanac_observance` (finders) |
| `people` | `ts_almanac_people` (finders) |

### `sdk.matching` — `MatchingArea`

| operation | reaches |
|---|---|
| `naam` | `ts_naam_milan` (naam) |
| `band` | `ts_matching_band` (naam) |

### `sdk.numerology` — `NumerologyArea`

| operation | reaches |
|---|---|
| `profile` | `ts_numerology_profile` (numerology) |

### `sdk.naming` — `NamingArea`

| operation | reaches |
|---|---|
| `syllables` | `ts_naming_syllables` (naming) |
| `read` | `ts_naming_read` (naming) |
| `check` | `ts_naming_check` (naming) |
| `of` | `ts_naming_of` (naming) |
| `load` | `ts_naming_load` (naming) |
| `suggest` | `ts_naming_suggest` (naming) |

### `sdk.verify` — `VerifyArea`

| operation | reaches |
|---|---|
| `claims` | `ts_verify_claims` (verify) |
| `issue` | `ts_verify_issue` (verify) |
| `receipt` | `ts_verify_receipt` (verify) |

### `sdk.research` — `ResearchArea`

| operation | reaches |
|---|---|
| `counts` | `ts_research` (research) |
| `compare` | `ts_research` (research) |
| `expected` | `ts_research` (research) |
| `timed` | `ts_research` (research) |

### `sdk.engine` — `Engine`

| operation | reaches |
|---|---|
| `manifestJson` | `ts_ephemeris_manifest` (ephemeris) |
| `manifest` | — |
| `names` | — |
| `signature` | — |
| `call` | — |
| `callJson` | `ts_ephemeris_call` (ephemeris) |

## What each boundary module holds

| module | entry points | reached from |
|---|---:|---|
| `aayadi` | 1 | `almanac` |
| `blob` | 1 | — |
| `calendar` | 12 | `calendar` |
| `chart` | 3 | `chart` |
| `context` | 12 | `(root)` |
| `ephemeris` | 2 | `engine` |
| `finders` | 3 | `almanac` |
| `frame` | 3 | `(root)`, `frame` |
| `geo` | 7 | `geo` |
| `intl` | 14 | `intl` |
| `key` | 2 | `keys` |
| `lib` | 6 | — |
| `mapping` | 2 | `chart` |
| `mundane` | 1 | `chart` |
| `naam` | 2 | `matching` |
| `naming` | 6 | `naming` |
| `navatara` | 1 | `almanac` |
| `numerology` | 1 | `numerology` |
| `packs` | 4 | `almanac` |
| `pakshi` | 1 | `almanac` |
| `panchanga` | 29 | `almanac` |
| `positions` | 2 | `(root)` |
| `provider` | 3 | — |
| `published` | 1 | `almanac` |
| `rashifal` | 1 | `chart` |
| `record` | 1 | `(root)` |
| `recorded` | 1 | `(root)` |
| `research` | 1 | `research` |
| `string` | 1 | — |
| `time` | 6 | `time` |
| `verify` | 3 | `verify` |

**Entry points do not measure an area's size to a consumer.** `calendar` has the most of them and `chart`, `positions` and `panchanga` have one each — and those three are the operations the SDK exists for. One entry point serves a whole family there, because a chart request carries what would otherwise have been a dozen calls. An area sized by its entry points would rank the surface almost backwards, which is why the design page sizes none of them.

## What this does not measure

**The Dart and Python layers.** Only one of the three declares its surface and reaches the boundary by a name derived from the entry point's own, so only one can be read this way. What holds the other two to this one is `check-parity`, which compares a `surface.<area>.<operation>` line per operation from each runner: this page says what Node's shape *is*, and that gate says the other two share it.

**Whether the area names are the right ones.** This holds the properties a namespaced surface must keep. `almanac` over `panchanga`, and `engine` over `ephemeris`, are arguments and not counts, and [`surface-areas.md`](surface-areas.md) makes them.

**What the remaining phases add.** Every area here is one the SDK already has. Dashas, strengths, rules, interpretation and the application modules are what make a flat surface untenable, and an area invented before its operations exist is a slot that shapes the work to fit it.

