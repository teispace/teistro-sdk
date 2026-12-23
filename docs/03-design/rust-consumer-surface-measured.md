# The Rust consumer surface, measured

Status: `generated` by `cargo xtask rust-surface`, gated by `check-rust-surface`. Do not edit. Read from `idl/api.json`, the boundary's own description; from `crates/ffi/src/`, for what every function of it names and calls; from `crates/*/Cargo.toml`, for which crates depend on which; and from `bindings/node/lib/index.js`, the one ergonomic layer whose areas and the entry points they reach can both be read from one file.

ADR-0030 §9 leaves Rust's own consumer surface to the Rust binding's own page, and the obvious proposal is that it mirrors the other three: **14 areas and a root**, 125 operations, over one context. What that proposal is worth depends on how far a Rust consumer is from it today, which is the thing this page measures rather than argues. The design it decided is [`rust-consumer-surface.md`](rust-consumer-surface.md), and this page's second property is that design's acceptance test.

**The method**, because the number is only as good as it. Every function of the boundary crate is read for the SDK crates it names — by a path, or by a name its module imported — and for the boundary's own functions it calls, resolved through `use crate::<module>::…` and `crate::<module>::<name>` rather than by bare name. Those calls are then closed over until nothing new is added, so a function whose own lines name no crate still reaches whatever it calls: `ts_calendar_convert` names none, calls `system_of`, which calls `teistro-calendar`'s `shipped`. Which of the 133 entry points each area's operations reach comes from the Node layer, as [`surface-areas-measured.md`](surface-areas-measured.md) reads it.

**A context and its areas need 13 of the SDK's crates**: `teistro-aspect`, `teistro-astro`, `teistro-calendar`, `teistro-chart`, `teistro-core`, `teistro-geometry`, `teistro-houses`, `teistro-intl`, `teistro-panchanga`, `teistro-port-ephemeris`, `teistro-serial`, `teistro-state`, `teistro-time`.

## The properties

| proposed rule | verdict | measured |
|---|---|---|
| an area's operations come from one SDK crate, so a Rust consumer already has the area | falsified | 7 of 14 disagree; more than one: `almanac (5)`, `calendar (2)`, `chart (11)`, `engine (2)`, `frame (2)`, `intl (2)`, `time (5)` |
| every area reaches the boundary, so every area names crates | **holds** | 0 of 15 disagree; so every row of the table below is a measurement and not a gap |
| an entry point's work reaches one SDK crate, so a façade over it is a rename | falsified | 25 of 133 disagree; 25 reach two or more; 8 reach none at all, and those are the C caller's memory: `ts_abi_version`, `ts_sdk_version`, `ts_default_profile`, `ts_build_info`, `ts_string_free`, `ts_blob_free`, `ts_context_free`, `ts_provider_free` |
| the façade owns the composition: every crate a context needs is one it depends on | **holds** | 0 of 13 disagree; so every area's composition has a home outside the C boundary |
| and the boundary is inverted onto it, so the composition is written once | **holds** | 0 of 1 disagree; `teistro-ffi` depends on `teistro` |
| every type an area's signature names is reachable from the crate root | falsified | 5 of 323 disagree; not reachable: `Aayadi`, `BlobSchema`, `FestivalObserver`, `Sensitivity`, `SensitivityRules` |

**The composition has one home**, and it is the façade: every crate a context needs is one the façade depends on, and the boundary depends on the façade rather than composing them itself. That is the state [the design page](rust-consumer-surface.md) asks for, and these two rows are its acceptance test.

## What each area needs

| area | crates | which |
|---|---|---|
| `(root)` | 3 | `teistro-astro`, `teistro-core`, `teistro-port-ephemeris` |
| `almanac` | 5 | `teistro-calendar`, `teistro-chart`, `teistro-core`, `teistro-panchanga`, `teistro-time` |
| `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `chart` | 11 | `teistro-aspect`, `teistro-astro`, `teistro-calendar`, `teistro-chart`, `teistro-core`, `teistro-geometry`, `teistro-houses`, `teistro-port-ephemeris`, `teistro-serial`, `teistro-state`, `teistro-time` |
| `engine` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `frame` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `geo` | 1 | `teistro-core` |
| `intl` | 2 | `teistro-core`, `teistro-intl` |
| `keys` | 1 | `teistro-core` |
| `matching` | 1 | `teistro-core` |
| `naming` | 1 | `teistro-core` |
| `numerology` | 1 | `teistro-core` |
| `research` | 1 | `teistro-core` |
| `time` | 5 | `teistro-astro`, `teistro-calendar`, `teistro-core`, `teistro-port-ephemeris`, `teistro-time` |
| `verify` | 1 | `teistro-core` |

## What each entry point reaches

Widest first. Read through the boundary's own helpers, because a body that names no crate still reaches whatever it calls: `ts_calendar_convert` names none, calls `system_of`, which calls `teistro-calendar`'s `shipped`.

| entry point | module | crates | which |
|---|---|---|---|
| `ts_chart_found` | `chart` | 11 | `teistro-aspect`, `teistro-astro`, `teistro-calendar`, `teistro-chart`, `teistro-core`, `teistro-geometry`, `teistro-houses`, `teistro-port-ephemeris`, `teistro-serial`, `teistro-state`, `teistro-time` |
| `ts_panchanga_days` | `panchanga` | 5 | `teistro-calendar`, `teistro-chart`, `teistro-core`, `teistro-panchanga`, `teistro-time` |
| `ts_time_civil` | `time` | 5 | `teistro-astro`, `teistro-calendar`, `teistro-core`, `teistro-port-ephemeris`, `teistro-time` |
| `ts_time_convert` | `time` | 4 | `teistro-astro`, `teistro-core`, `teistro-port-ephemeris`, `teistro-time` |
| `ts_time_delta_t` | `time` | 4 | `teistro-astro`, `teistro-core`, `teistro-port-ephemeris`, `teistro-time` |
| `ts_time_resolve` | `time` | 4 | `teistro-astro`, `teistro-core`, `teistro-port-ephemeris`, `teistro-time` |
| `ts_positions` | `positions` | 3 | `teistro-astro`, `teistro-core`, `teistro-port-ephemeris` |
| `ts_calendar_add` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_calendar_between` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_calendar_convert` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_calendar_from_fixed` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_calendar_in_era` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_calendar_is_leap` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_calendar_month_length` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_calendar_to_fixed` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_calendar_weekday` | `calendar` | 2 | `teistro-calendar`, `teistro-core` |
| `ts_context_new` | `context` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `ts_ephemeris_call` | `ephemeris` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `ts_ephemeris_manifest` | `ephemeris` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `ts_frame_canonical` | `frame` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `ts_frame_pack` | `frame` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `ts_frame_unpack` | `frame` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `ts_intl_render` | `intl` | 2 | `teistro-core`, `teistro-intl` |
| `ts_intl_transliterate` | `intl` | 2 | `teistro-core`, `teistro-intl` |
| `ts_provider_load` | `provider` | 2 | `teistro-core`, `teistro-port-ephemeris` |
| `ts_aayadi` | `aayadi` | 1 | `teistro-core` |
| `ts_almanac_anniversaries` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_ashauch` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_ashauch_kin` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_ashauch_rite` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_blackouts` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_cells` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_change_pack` | `packs` | 1 | `teistro-core` |
| `ts_almanac_changes` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_day_series` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_death_time` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_digest` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_disagreements` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_elect` | `finders` | 1 | `teistro-core` |
| `ts_almanac_festival_calendar` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_festival_pack` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_first_year` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_household` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_limb_angles` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_limb_details` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_load_change_pack` | `packs` | 1 | `teistro-core` |
| `ts_almanac_load_sunrise_pack` | `packs` | 1 | `teistro-core` |
| `ts_almanac_next` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_observance` | `finders` | 1 | `teistro-core` |
| `ts_almanac_occurrences` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_people` | `finders` | 1 | `teistro-core` |
| `ts_almanac_published_reasons` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_range_spans` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_sankalpa` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_sankalpa_words` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_sentences` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_sky_pose` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_sky_state` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_sky_view` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_sun_crossings` | `panchanga` | 1 | `teistro-core` |
| `ts_almanac_sunrise_pack` | `packs` | 1 | `teistro-core` |
| `ts_calendar_fixed_of_jd` | `calendar` | 1 | `teistro-calendar` |
| `ts_calendar_jd_of_fixed` | `calendar` | 1 | `teistro-calendar` |
| `ts_calendar_tibetan_year` | `calendar` | 1 | `teistro-core` |
| `ts_catalogue_version` | `lib` | 1 | `teistro-core` |
| `ts_chart_astrocartography` | `mapping` | 1 | `teistro-core` |
| `ts_chart_disagreements` | `chart` | 1 | `teistro-core` |
| `ts_chart_layout_row` | `chart` | 1 | `teistro-core` |
| `ts_chart_mundane` | `mundane` | 1 | `teistro-core` |
| `ts_chart_relocated` | `mapping` | 1 | `teistro-core` |
| `ts_context_check_profile` | `context` | 1 | `teistro-core` |
| `ts_context_coverage` | `context` | 1 | `teistro-core` |
| `ts_context_derive` | `context` | 1 | `teistro-core` |
| `ts_context_diff_settings` | `context` | 1 | `teistro-core` |
| `ts_context_explain_settings` | `context` | 1 | `teistro-core` |
| `ts_context_last_error` | `context` | 1 | `teistro-core` |
| `ts_context_new_with_provider` | `provider` | 1 | `teistro-core` |
| `ts_context_profile` | `context` | 1 | `teistro-core` |
| `ts_context_settings_hash` | `context` | 1 | `teistro-core` |
| `ts_context_settings_json` | `context` | 1 | `teistro-core` |
| `ts_error_free` | `context` | 1 | `teistro-core` |
| `ts_frame_positions` | `positions` | 1 | `teistro-core` |
| `ts_geo_list` | `geo` | 1 | `teistro-core` |
| `ts_geo_load` | `geo` | 1 | `teistro-core` |
| `ts_geo_names` | `geo` | 1 | `teistro-core` |
| `ts_geo_place` | `geo` | 1 | `teistro-core` |
| `ts_geo_resolve` | `geo` | 1 | `teistro-core` |
| `ts_geo_reverse` | `geo` | 1 | `teistro-core` |
| `ts_geo_search` | `geo` | 1 | `teistro-core` |
| `ts_intl_date` | `intl` | 1 | `teistro-core` |
| `ts_intl_dates` | `intl` | 1 | `teistro-core` |
| `ts_intl_entity` | `intl` | 1 | `teistro-core` |
| `ts_intl_has` | `intl` | 1 | `teistro-core` |
| `ts_intl_in_words` | `intl` | 1 | `teistro-core` |
| `ts_intl_lexicon` | `intl` | 1 | `teistro-core` |
| `ts_intl_load_pack` | `intl` | 1 | `teistro-core` |
| `ts_intl_locale` | `intl` | 1 | `teistro-core` |
| `ts_intl_lookup` | `intl` | 1 | `teistro-core` |
| `ts_intl_lookup_locale` | `intl` | 1 | `teistro-core` |
| `ts_intl_set_locale` | `intl` | 1 | `teistro-core` |
| `ts_intl_time` | `intl` | 1 | `teistro-core` |
| `ts_key_name` | `key` | 1 | `teistro-core` |
| `ts_key_parse` | `key` | 1 | `teistro-core` |
| `ts_matching_band` | `naam` | 1 | `teistro-core` |
| `ts_naam_milan` | `naam` | 1 | `teistro-core` |
| `ts_naming_check` | `naming` | 1 | `teistro-core` |
| `ts_naming_load` | `naming` | 1 | `teistro-core` |
| `ts_naming_of` | `naming` | 1 | `teistro-core` |
| `ts_naming_read` | `naming` | 1 | `teistro-core` |
| `ts_naming_suggest` | `naming` | 1 | `teistro-core` |
| `ts_naming_syllables` | `naming` | 1 | `teistro-core` |
| `ts_navatara` | `navatara` | 1 | `teistro-core` |
| `ts_numerology_profile` | `numerology` | 1 | `teistro-core` |
| `ts_pakshi` | `pakshi` | 1 | `teistro-core` |
| `ts_published_verify` | `published` | 1 | `teistro-core` |
| `ts_rashifal` | `rashifal` | 1 | `teistro-core` |
| `ts_record_answer` | `record` | 1 | `teistro-core` |
| `ts_recorded_settings` | `recorded` | 1 | `teistro-core` |
| `ts_research` | `research` | 1 | `teistro-core` |
| `ts_status_message` | `lib` | 1 | `teistro-core` |
| `ts_time_load_zones` | `time` | 1 | `teistro-core` |
| `ts_time_zone_database` | `time` | 1 | `teistro-core` |
| `ts_verify_claims` | `verify` | 1 | `teistro-core` |
| `ts_verify_issue` | `verify` | 1 | `teistro-core` |
| `ts_verify_receipt` | `verify` | 1 | `teistro-core` |
| `ts_abi_version` | `lib` | 0 | — |
| `ts_blob_free` | `blob` | 0 | — |
| `ts_build_info` | `lib` | 0 | — |
| `ts_context_free` | `context` | 0 | — |
| `ts_default_profile` | `lib` | 0 | — |
| `ts_provider_free` | `provider` | 0 | — |
| `ts_sdk_version` | `lib` | 0 | — |
| `ts_string_free` | `string` | 0 | — |

## What this does not measure

- **What a Rust façade's signatures would look like.** This page counts crates, which decides *whether* the composition exists in Rust; it says nothing about whether a Rust consumer wants a context object, a builder, or free functions over a settings value. That is the design page's question.
- **What each crate's public API already offers.** A crate behind an area may already expose exactly the operation, or may expose the pieces it is built from. Counting crates cannot tell the two apart.
- **What a build script composes.** The locale bundles are built into `crates/ffi` by its own build script and reach the source as a `pub(crate) static` in `OUT_DIR`, so no reading of dependencies or of function bodies sees them. The façade needs them, and [the design page](rust-consumer-surface.md) says where they go.
- **A crate reached by inference alone.** A name resolves here through an import, a path, or the module it is declared in; a method called on a value whose type is never written, in a module that imports nothing of that crate, is invisible. Nothing in the boundary is written that way today — the readings agree with a second, coarser one that attributes a whole module's imports to each of its entry points — but a body that grew that shape would read low rather than loudly, so it is said here.
- **What the C caller's memory costs.** `blob`, `string` and `support` are listed below and add nothing to any area, because no area's operations reach them: they are the C caller's memory and its handshake, and a Rust consumer of the crates has neither — the crates hand back their own types. [`surface-areas-measured.md`](surface-areas-measured.md) calls them plumbing for the same reason. So a Rust façade is smaller than the boundary, not larger.

