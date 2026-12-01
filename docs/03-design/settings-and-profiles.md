# Settings and profiles

Status: `draft`, written 2026-09-05 as a Phase 1 design page; revised
when `core::settings` is built. Derives from
`02-architecture/05-data-model-identifiers.md` (the knob table),
`06-api-conventions.md` (requests declare what to compute; coherence is
validated at the boundary), ADR-0013 (the override policy default),
ADR-0018 (named variants, never a silent school), ADR-0020 (the settings
hash in every result) and `core-types-and-catalogue.md` (every knob
value is a catalogue key or a validated newtype). The knob inventory is
a superset of the settings the baseline engine persists per chart
(`01-research/baseline-engine/00-inventory.md`) and of the thirteen
profiles spike 1's fixtures were exported under.

## 1. Purpose and scope

A computation never has a hidden default. Every module reads one
complete `Settings` value, built by applying an explicit patch to a
named, versioned profile; the value has a canonical serialisation and a
hash, the hash goes into every result, and a fixture that asserts the
hash cannot pass under a substituted default. This page settles the
knob inventory and its types, the profile model and its resolution, the
coherence rules, the canonical form and the hash, the shipped profiles,
and how a request overrides a context.

## 2. Inputs, settings and ports

Inputs are a profile id, an optional patch, and the provider's
capabilities (for the coherence rules that need them). No port; no
environment. The settings model is the one thing in the SDK that every
other module's design page adds a row to.

## 3. The data model

### 3.1 The knobs

`Settings` is a struct of groups; every field is a closed union, a
catalogue key type or a validated newtype; every field has a value in
every shipped profile. The v1 inventory:

| group | knob | type | values |
|---|---|---|---|
| frame | `zodiac` | enum | `TROPICAL`, `SIDEREAL` |
| frame | `ayanamsha` | `AyanamshaKey` or `Custom { epoch_jd_tt, value_deg, rate_deg_per_year }` | the 47 catalogued, or custom |
| frame | `ayanamsha_basis` | enum | `TRUE` (with nutation; the root's since SR-100, the IAE's nirayana longitude: the apparent longitude less the true ayanamsha, C1750), `MEAN` (selectable; a modern sidereal zodiac on it warns, `ayanamsha-mean-basis`) |
| frame | `node` | enum | `MEAN`, `TRUE` |
| frame | `centre` | enum | `GEOCENTRIC`, `TOPOCENTRIC`, `HELIOCENTRIC`, `BARYCENTRIC` (positions and signs only: a lagna or a house refuses them, `frame-knobs.md` §3.2, C2436) |
| frame | `positions` | enum | `APPARENT`, `TRUE` (no light time, aberration or deflection), `ASTROMETRIC` (light time alone), `NO_DEFLECTION`, `NO_ABERRATION` |
| frame | `equinox` | enum | `TRUE_OF_DATE` (the root's), `MEAN_OF_DATE` (no nutation; a sidereal zodiac on it wants `ayanamsha_basis: MEAN`, `equinox-true-basis`), `J2000` (positions only; a sidereal zodiac on it is refused, `equinox-sidereal`) |
| frame | `coordinates` | enum | `ECLIPTIC` (the root's), `EQUATORIAL` (positions only; tropical only, `coordinates-sidereal`) |
| frame | `siddhanta` | enum | `DRIK`, `SURYA { bija, sunrise }`: `bija` is `NONE`, `NEPAL_COMMITTEE` or `CUSTOM { revolutions }` (C28); `sunrise` is `TEXT` (the default, the text's own) or `MODERN` (a modern ephemeris's under `day.sunrise`, from the chain's next modern entry or the built-in one; C39) |
| frame | `nakshatra_scheme` | enum | `TWENTY_SEVEN`, `TWENTY_EIGHT` |
| houses | `placement_system` | `HouseSystemKey` | any registered system |
| houses | `chalit_system` | `HouseSystemKey` | `SRIPATI`, `VEHLOW`, `PORPHYRY`, `KP` |
| houses | `module_overrides` | map module to system | `kp: PLACIDUS` |
| houses | `polar_policy` | enum | `ERROR`, `FALLBACK_WHOLE_SIGN`, `FALLBACK_PORPHYRY`, `CLAMP`: what a system undefined inside the polar circle does (`astro-house-systems.md` §4) |
| day | `sunrise` | enum | `CENTRE_NO_REFRACTION`, `UPPER_LIMB_REFRACTION`, `LOWER_LIMB_REFRACTION`, `CENTRE_REFRACTION` (Nepal's daily print, C39), `CUSTOM { altitude_deg }`, `ATMOSPHERIC { which, air: { pressure_hpa?, temperature_c? } }` (a refracted convention through a named air; `horizon-atmosphere.md`) |
| day | `day_boundary` | enum | `MIDNIGHT`, `SUNRISE`, `SUNSET`, `NOON` |
| day | `polar_day_policy` | enum | `UNDEFINED`, `NEAREST_EVENT`, `CIVIL_MIDNIGHT`. `NEAREST_EVENT` gives every civil date of a polar season a day of its own, 23 to 25 hours long, its sunrise carried in equal steps between the real sunrises that bound the season (or, near the pole, the mean midnight or noon where a polar night meets a midnight sun) (C1900, `time-and-timezone.md` §4); `CIVIL_MIDNIGHT` runs it midnight to midnight, which is what a calendar shows |
| day | `ghati_reckoning` | enum | `CIVIL`, `PROPORTIONAL` |
| day | `hora_reckoning` | enum | `PROPORTIONAL`, `EQUAL` |
| time | `dst_gap` | enum | `ERROR`, `SHIFT_FORWARD` |
| time | `dst_overlap` | enum | `EARLIER`, `LATER`, `ERROR` |
| time | `unknown_time` | enum | `REFUSE`, `NOON`, `SUNRISE`, `MIDNIGHT` |
| time | `delta_t` | enum | `TABLE_THEN_MODEL` (the default; `time-and-timezone.md`), a named model, `PROVIDER` |
| dasha | `balance` | enum | `SPATIAL`, `TEMPORAL` |
| dasha | `year_length` | map system to `YearLengthKey` | `JULIAN_365_25`, `SAVANA_360`, `SIDEREAL`, `TROPICAL`, `LUNAR`, `NAKSHATRA_324` (the defaults per system are crux C6) |
| dasha | `depth` | map system to `Depth` | 1 to 6 |
| dasha | `seed_overflow` | enum | `WRAP_TO_START`, `REJECT` |
| dasha | `birth_period` | enum | `COMPRESSED` (the corpus's, every recorded answer), `ELAPSED` (crux C48) |
| dasha | `after_cycle` | enum | `END` (the corpus's), `REPEAT` (crux C48) |
| dasha | `kalachakra_membership` | enum | `LISTED` (the corpus's), `TRIAD` (crux C54) |
| dasha | `kalachakra_balance` | enum | `FIRST_SIGN` (the corpus's), `WHOLE_PADA` (crux C55) |
| dasha | `kalachakra_after_ninth` | enum | `REVERSE` (the corpus's), `REPEAT` (crux C56) |
| dasha | `dual_lord` | enum | `BPHS` (the default, ch. 46 vv. 158 to 166), `KENDRA` (the corpus's engine; crux C51) |
| dasha | `rashi_start` | enum | `STRONGER` (the default, ch. 46 vv. 179 to 184), `LAGNA` (the corpus's engine; crux C53) |
| dasha | `releasing_shared_sign` | enum | `NEXT` (the default, Valens IV.4: Daimon's releasing begins at the sign after a shared one), `SAME` (Daimon's own sign; crux C223) |
| dasha | `firdaria_nodes` | enum | `END` (the default, al-Biruni §438 and Abu Ma'shar: the Head and the Tail after the seven), `AFTER_MARS` (Bonatti: after Mars by night too; crux C225) |
| dasha | `decennial_division` | enum | `PROPORTIONAL` (the default, Valens VI.6: every level below the first in proportion to the minimum years), `CYCLES` (VI.5's worked count: 129-day cycles at the third level, the minimum years as days at the fourth; crux C228) |
| dasha | `karaka_division` | enum | `PROPORTIONAL` (the default, BPHS ch. 51 vv. 1 and 2: each karaka's years against their total, from the period's own karaka), `EQUAL` (vv. 3 and 4: equal parts, one a karaka); how the Karaka dasha divides a period, which ch. 46 v. 178 leaves unstated (crux C737) |
| dasha | `strongest_graha` | enum | `SHADBALA_TOTAL` (the default: the six strengths together in virupas), `SHADBALA_RATIO` (the shadbala against the rupas the graha must reach, ch. 27 vv. 32 and 33); what "the strongest" means where a dasha begins from it and names no measure, as the Tara dasha does (BPHS ch. 46 v. 208, crux C735) |
| dasha | `ayurdaya_span` | enum | `STRONGEST` (the default: the span of the strongest of the lagna, Sun and Moon, BPHS ch. 43 vv. 30 to 32), `PINDAYU`, `AMSAYU`, `NISARGAYU` (that span, the Paindi, Amshi or Naisargi dasha); which span's years the ayurdaya dasha runs (ch. 46 v. 201, crux C742) |
| dasha | `ayurdaya_readings` | enum | `BPHS` (the default), `JATAKA_PARIJATA` (ch. 5's reductions); whose readings of the reductions give the ayurdaya dasha's years (crux C742) |
| dasha | `ayurdaya_place` | enum | `SHARE` (the default: one body per share the verse names, the two trikonas one place and the fourth and eighth another), `HOUSE` (one per house); which of several in one place takes a share of an ayurdaya dasha's antardashas (BPHS ch. 51 v. 14, crux C741) |
| dasha | `naisargika_division` | enum | `SHARES` (the default: BPHS ch. 51 vv. 13 to 16's shares among the seven, by their signs and shadbala), `PROPORTIONAL` (vv. 1 and 2), `EQUAL` (vv. 3 and 4); how the Naisargika dasha divides a period, which ch. 43 vv. 16 and 17 leave unstated (crux C743) |
| dasha | `shanta_sign` | enum | `FRIENDLY` (the default, a friend's or great friend's sign), `FRIEND` (crux C79) |
| jaimini | `chara_karakas` | enum | `SEVEN`, `EIGHT`, `EIGHT_ON_A_TIE` (BPHS ch. 32 v. 2: eight when two of the seven are equal to the arc-second; crux C2062) |
| jaimini | `eight_karaka_order` | enum | `PARASHARA`, `PITRIKARAKA_LAST` (crux C101) |
| jaimini | `seven_karaka_order` | enum | `JAIMINI` (the Jaimini Sutras 1.1.13 to 18, no Pitrikaraka), `MATRI_IS_PUTRA` (BPHS ch. 32 v. 16: the fifth rank the Pitrikaraka, the children read from the Matrikaraka; crux C2061) |
| jaimini | `node_co_lordship` | enum | `NONE`, `STRONGER_LORD`, `BOTH` |
| jaimini | `brahma` | enum | `VERSES`, `TRANSLATORS_NOTE`: the rule the Brahma graha is found by (BPHS ch. 46 vv. 170 to 173, or the translator's note; C128) |
| gochar | `node_vedha` | enum | `LIKE_THE_SUN`, `NONE`: whether the nodes take the Sun's vedha pairs in transit (Phaladeepika ch. 26 v. 2 makes them "like the Sun"; C136) |
| gochar | `ashtakavarga_good_from` | enum | `FIVE`, `FOUR`: how many bindus in a graha's own Ashtakavarga make its transit good (Phaladeepika ch. 23 v. 11 makes four a fear; C141) |
| gochar | `transit_centre` | enum | `AS_CHART`, `GEOCENTRIC`, `TOPOCENTRIC`: where the gochar readings, Sade Sati and the hit list see a transit from; `AS_CHART` is the chart's own `frame.centre` (C778) |
| gochar | `node_obstruction` | enum | `NOT_EACH_OTHER`, `EACH_OTHER_TOO`, `NONE`: whether the nodes obstruct another graha's transit from its vedha house (vv. 3 to 8 say "planets"; C137), and each other's, which would leave them never good since they stand opposite (C140) |
| rashifal | `score_bands` | list | three thresholds, strictly descending within 0 to 100, that band a baseline score's overall: at or above the first `EXCELLENT`, the second `GOOD`, the third `MIXED`, below it `CARE`; default `[75, 50, 30]`, Tithipatra's home-page design (SR-124), which no text fixes (`03-design/rashifal.md`, "The score band") |
| kp | `ruling_count` | enum | `FIVE`, `WITH_SUBS`: how many ruling planets KP counts, KP Reader VI's five or the baseline engine's seven with the lagna's and the Moon's sub lords (C150) |
| kp | `day_lord_day` | enum | `SUNRISE`, `CIVIL`: the day the ruling day lord belongs to, the chart's own from sunrise as Reader VI says or the civil weekday on a clock the request names (C151) |
| kp | `node_rulers` | enum | `SIGN_OR_CONJOINED`, `SIGN`: when a node joins the ruling planets as a ruler's agent, in its sign or beside it as the Reader's worked example takes Ketu, or in its sign alone (C152) |
| kp | `retrograde_rejection` | enum | `STAR`, `STAR_OR_SUB`: which rulers a retrograde planet rejects, those in its star as the rule is stated or in its star or sub as a later procedure checks; the other's reach is reported either way (C153) |
| jaimini | `graha_arudha_exception` | enum | `NONE`, `AS_BHAVAS`: whether a graha's arudha moves as a bhava's does when the count lands on the graha's sign or the 7th from it (BPHS ch. 29 vv. 6 and 7 state no move; C132) |
| aspect | `node_aspects` | enum | `NONE`, `FIVE_SEVEN_NINE`, `THREE_SEVEN_ELEVEN` |
| aspect | `drishti_table` | key | the aspect model's tables |
| state | `combustion_orbs` | key | the cited orb tables (`BPHS`, `SURYA_SIDDHANTA`) |
| state | `sayanadi_ghatis` | enum | `ELAPSED` (the default), `RUNNING` (crux C78) |
| state | `sayanadi_nodes` | enum | `NINE_GRAHA_ORDER` (the default, Rahu 8 and Ketu 9), `SHARED_WITH_RAHU` (crux C78) |
| state | `pushkara_bhaga` | enum | `VIDYAMADHAVIYA` (the default, *Vidyamadhaviyam* ch. 1 v. 18, one degree a triplicity, every graha), `JATAKA_PARIJATA` (ch. 1 v. 58, the Moon's row and no other's; crux C767) |
| state | `marana_saturn` | enum | `FIRST` (the default, Saturn in the lagna's sign), `BIRTH_STAR` (in the Moon's nakshatra, as Jataka Parijata's translator renders *janmagata*; crux C768) |
| state | `marana_venus` | enum | `SIXTH` (the default, the 6th sign from the lagna's), `ENEMY_SIGN` (a natural enemy's sign, as the translator renders *śatrurāśi*; crux C768) |
| strength | `bala_scheme` | `BalaSchemeKey` | `PARASHARA`, `PARASHARA_EXTENDED` |
| strength | `ekadhipatya` | enum | `BPHS` (the default, ch. 68), `EMPTY_TO_ZERO` (the corpus's engine; crux C60) |
| strength | `shodhana` | enum | `EACH_GRAHA` (the default, chs. 67 to 69), `SARVA` (the corpus's engine; crux C59) |
| strength | `moon_bindu_from_jupiter` | enum | `TWELFTH` (the default, BPHS ch. 66 and Varahamihira, the corpus's engine), `SECOND` (Phaladeepika ch. 23 v. 4): where Jupiter gives the Moon a bindu in the Ashtakavarga, and so in its transits (crux C144) |
| strength | `vimshopaka` | enum | `BPHS` (the default, ch. 7's points by compound relationship), `SAPTAVARGAJA_VIRUPAS` (the corpus's engine; crux C63) |
| strength | `saptavargaja` | enum | `COMPOUND` (the default, Raman's figures by the compound relationship), `NATURAL` (the corpus's engine; crux C64) |
| strength | `nathonnatha` | enum | `MIDNIGHT` (the default, ch. 27 vv. 8 and 9), `ARC` (the corpus's engine; crux C65) |
| strength | `pre_dawn_night` | enum | `PREVIOUS_EVENING` (the default), `SAME_EVENING` (the corpus's engine, which loses the night; crux C65) |
| strength | `sun_ayana` | enum | `DOUBLED` (the default, v. 17, and Sripati), `NOT_IN_KAALA` (the corpus's engine; crux C66) |
| strength | `luminary_cheshta` | enum | `AYANA_AND_PAKSHA` (the default, v. 18), `AYANA_AND_ELONGATION` (the corpus's engine), `NONE` (Sripati; crux C66) |
| strength | `kranti` | enum | `TRUE` (the default, the ephemeris latitude and the date's obliquity), `ECLIPTIC` (the corpus's engine), `HINDU_TABLE` (Sripati's 24° table; crux C66) |
| strength | `kaala_lords` | enum | `AHARGANA` (the default, v. 13), `SANKRANTI` (the corpus's engine; crux C67) |
| strength | `dig` | enum | `ANGLES` (the default, v. 7), `LAGNA_PROJECTION` (the corpus's engine; crux C68) |
| strength | `drik` | enum | `QUARTER_WITH_JUPITER_MERCURY` (the default, v. 19 on the sphuta drishti), `QUARTER` (Sripati), `FULL` (the corpus's engine; crux C69) |
| strength | `naisargika` | enum | `EXACT` (the default, v. 14), `HUNDREDTHS` (the corpus's engine; crux C71) |
| strength | `required_rupas` | enum | `BPHS` (the default, vv. 32 and 33), `SRIPATI` (the Sun's 5, the corpus's engine's too; crux C71) |
| strength | `drekkana` | enum | `MALE_FEMALE_NEUTER` (the default, v. 6, the corpus's engine), `MALE_NEUTER_FEMALE` (Sripati; crux C72) |
| strength | `benefics` | enum | `CONDITIONAL` (the default and Sripati: the Moon by phase, Mercury by company), `FIXED` (the corpus's engine; crux C69) |
| strength | `cheshta` | enum | `SRIPATI` (the default, Kedarnath Dutt's elements), `RECORDING_ENGINE` (crux C70) |
| strength | `yuddha` | enum | `SRIPATI` (the default), `NONE` (the corpus's engine; crux C70) |
| strength | `ishta_kashta` | enum | `RAYS` (the default, ch. 28 vv. 2 to 6), `SQUARE_ROOTS` (Sripati), `SHADBALA_CHESHTA` (the corpus's engine; crux C76) |
| strength | `bhava_dig` | enum | `BPHS` (the default, vv. 26 to 28), `SRIPATI`, `WHOLE_SIGN` (the corpus's engine; crux C73) |
| strength | `bhava_drishti` | enum | `QUARTER_OF_DIG` (the default, v. 29, the corpus's engine), `SPHUTA` (Sripati; crux C74) |
| strength | `bhava_special_rules` | enum | `BPHS` (the default, vv. 30 and 31), `NONE` (Sripati, the corpus's engine; crux C75) |
| varga | `unattested_dn` | enum | `CYCLIC`, or a named scheme |
| varga | `schemes` | map | per varga: `{"kind": "NAMED", "which": …}` (`PARASHARA`, `PARIVRITTI`, `KASHINATHA`, `UMA_SHAMBHU`, `SOMANATHA`, `KRISHNA_MISHRA`, each where its source serves) or `{"kind": "CUSTOM", "classifier": …, "groups": […]}`, a consumer's rows; a varga left out is BPHS ch. 6's (`varga-schemes.md`, cruxes C2060, C2063 to C2068) |
| calendar | `civil_calendar` | `CalendarKey` | `GREGORIAN`, `BIKRAM_SAMBAT`, … |
| calendar | `lunar_month` | enum | `AMANTA`, `PURNIMANTA` |
| calendar | `samvatsara` | enum | `BARHASPATYA`, `BARHASPATYA_RUNNING`, `CHANDRAMANA` |
| calendar | `kirat_yele` | enum | `KIRATI` (default), `YALAMBAR`: where the Kirat Yele Sambat's year 1 stands, read by `calendar.in_era` (`calendars/bikram-sambat.md` §Kirat Yele Sambat, SR-96) |
| calendar | `eras` | set of `EraKey` | which era numbers a date carries |
| festivals | `observer` | enum | `EVERY` (default), `SMARTA`, `SMARTA_RENUNCIANT`, `VAISHNAVA`, `GAUDIYA`: whose reading of a festival an answer keeps where a request carries two or more (the Ekadashi's observers, a Smarta pack's Janmashtami, Rama Navami or Nrisimha jayanti beside `GAUDIYA`'s); drops readings, never moves a day (`festival-traditions.md`, SR-116, C2140) |
| provider | `overrides` | enum | `PREFER_NATIVE`, `SDK_ONLY`, `NATIVE_ONLY` (ADR-0013) |
| provider | `tier` | enum | `COMPACT`, `STANDARD`, `FULL`, `REFERENCE` for the built-in ephemeris |
| provider | `cache_cells` | u32 | how many ephemeris cells a context remembers so a batch asks for each once; nought is off, 65 536 by default, honoured only over a provider that declares `deterministic` (`batch-and-parallelism-measured.md`) |
| output | `precision` | per field family | the rounding contract (`exact-arithmetic.md`) |

A module that adds a knob adds a row here, a default to every shipped
profile and a note to the changelog (`09-guidelines/03-adding-a-module.md`).
A request's size is not bounded by the SDK. A context computes whatever
it is asked, in proportion to what was asked, and bounding a caller is the
host's job: the shipped server bounds a message, a batch and a range of
days (`teistro_mcp::Limits`, `mcp-server.md` P5). Two bounds are not
limits of a request. A solver's iteration cap is a constant of its own,
and the memo's size is the knob `provider.cache_cells` above.

### 3.2 Profiles

```rust
pub struct Profile {
    pub id: ProfileId,               // `nepali-drik`, `kp-default`, ...
    pub version: u16,                // bumps when a default changes (a major release)
    pub base: Option<ProfileId>,     // one level of inheritance
    pub patch: SettingsPatch,        // what this profile sets over its base
    pub sources: Vec<Citation>,      // why each default
    pub mark: Mark,                  // V, T or S per ADR-0018
}
pub struct SettingsPatch { /* every knob as Option<...> */ }
```

The root profile is `sdk-root`: every knob set, cited, and never
selected directly. A shipped profile is a patch over it; a consumer
profile is a patch over a shipped one. Resolution applies root, then the
base, then the profile, then the request's patch, and validates the
result once. Only the resolved `Settings` is hashed, never the profile
id: two consumers with the same resolved value get the same hash
whatever their profiles are called, and a profile version bump that
changes a default changes the hash of every result under it, which is
what makes the change visible.

Shipped in v1, each with its sources in the profile file:

| profile | for | the defaults that define it |
|---|---|---|
| `nepali-drik` (alias `nepali-default`) | charts and days for a place in Nepal on a modern sky: a drik reckoning, **not Nepal's official calendar**, which is `nepali-committee` opened by `Context::builder().nepal_official(...)` | sidereal, `LAHIRI`, mean node, topocentric, `WHOLE_SIGN` placements, the chalit system the baseline engine measures as (`VEHLOW`; documented as Sripati, measured otherwise, so the profile says what it does), `CENTRE_REFRACTION` sunrise (Nepal's print, C39), `SUNRISE` day boundary, `SPATIAL` balance, seven chara karakas, node aspects `NONE`, `PURNIMANTA` months, the Bikram Sambat civil calendar and solar month start, `NEAREST_EVENT` polar day, the committee's fixed-hours eclipse vedha, eras Vikrama, Shaka, Kali, Nepal Sambat; the root's `TRUE` ayanamsha basis (version 6, SR-100) |
| `parashari-classical` **(the default)** | the texts as read | the root with `SRIPATI` chalit (BPHS), `PROPORTIONAL` ghatis, eight chara karakas (Jaimini 1.1.10–18) and `SURYA_SIDDHANTA` orbs where the text gives them; everything else the root's, so geocentric, the Gregorian civil calendar, the three pan-Indic eras and an undefined polar day. It patches the root and not `nepali-drik`, which is what makes "nothing of one country's practice" true rather than stated (ADR-0024) |
| `nepali-committee` | Nepal's national panchanga | `nepali-drik` over the Surya Siddhanta with the committee's bija (`frame.siddhanta: SURYA`, `bija: NEPAL_COMMITTEE`, the Moon's apsis four revolutions an age fewer, measured and not cited, C28), the text's own ayanamsha `SURYASIDDHANTA` and a geocentric chart; open the context over `SURYA_SIDDHANTA`. Version 6. Since version 3 it begins the day at a modern sunrise beside the text's sky (`sunrise: MODERN`), the disc's centre with standard refraction (`day.sunrise: CENTRE_REFRACTION`), from the chain's next modern entry or the built-in ephemeris. Nepal's daily print of tithi, nakshatra and yoga ends is this reading's within 1.5 minutes on every recorded day, its sunrise within 1.5 on 320 of 333 days and 1.7 on every one, and every printed vriddhi and kshaya agrees but where the source names Shukla as Shubha (`nepal-day-measured.md`, C39); the committee's five star planets and its node are modern places under Lahiri (C38), taken from the chain's modern entry (`frame.siddhanta.planets`), and its daily lagna table is the sphere's under Lahiri (`panchanga.lagna_table`, C680) |
| `surya-siddhanta` | the classical panchangas' astronomy | `parashari-classical` with `frame.siddhanta: SURYA` and the text's own ayanamsha, `SURYASIDDHANTA` (III.9 to 12); open the context over `SURYA_SIDDHANTA`, which the profile asks for and never chooses (ADR-0029), and every part of the chart is the text's (`classical-chart.md`) |
| `kp-default` | Krishnamurti Paddhati | sidereal, `KRISHNAMURTI`, true node, `PLACIDUS` placements with the cusp as the house start, `kp: PLACIDUS` module override, node aspects `NONE`, Vimshottari at 365.25 |
| `western-tropical-default` | Western and Hellenistic modules | tropical, `PLACIDUS`, true node, `MIDNIGHT` day boundary and a polar day from `CIVIL_MIDNIGHT` (v2), geocentric apparent positions |
| `conformance-baseline` | the golden-vector runs | the baseline engine's defaults exactly, including every convention the deliberate-difference registry records, so the fixtures' settings hashes reproduce |

**The alias.** `nepali-default` is the name `nepali-drik` carried until 2026-10-31, and it stays
accepted everywhere a profile is named: a context's options, a stored document's opening, an MCP
tool's `profile`. It answers exactly what `nepali-drik` answers: the same settings, the same
settings hash and the same days. Only the name differs, and that way round: a context's `profile`
and an answer's `provenance.profile` say `nepali-drik`, so a caller who opened by the alias reads
the new name back. The old name was misleading: it read as Nepal's calendar, and this is a modern
drik reckoning that differs from the committee's printed days. A caller who wants the printed
calendar wants `nepali-committee`, and no alias changes that. `PROFILE_ALIASES` in
`core/src/settings/profiles.rs` holds the list; `SHIPPED_PROFILES` lists ids only, so an alias is
not a profile and adds no row here. `settings.describe` lists each profile's aliases.

**Consumer profiles** (SR-109, C2432, C2433). A consumer ships its own
profile as a document rather than as code, and a context built with it
names it by id as it names a shipped one:

```json
{"schema": 1, "id": "house.daily", "version": 3, "extends": "nepali-drik",
 "mark": "VERIFIED",
 "patch": {"frame": {"node": "TRUE"}},
 "citations": {"frame.node": {"text": "our editors", "reference": "style guide §2"}},
 "locks": ["frame"]}
```

- **The id** is the consumer's own: lower-case letters, digits, `.` and
  `-`, a letter or digit first, at most 64 bytes, and no shipped
  profile's id or alias, so a consumer profile never shadows one (C2433).
- **`extends`** names a shipped profile, by id or alias, or another
  consumer profile given with it. A chain stands on at most three
  consumer profiles (`MOST_CONSUMER_LEVELS`); a fourth, a cycle and a
  base that is neither are refused at `profiles[i].extends`.
- **Resolution** lays root, the shipped base's own chain, each consumer
  profile from the outermost in (the `CONSUMER` layer, its citations as
  each knob's source), the context's patch, then a request's, and
  validates once with the coherence rules every profile passes.
- **Locks** name groups (`frame`) or knobs (`day.sunrise`) no later
  layer may change: a consumer profile over it, the context's patch, a
  request's patch, or a whole snapshot handed back (`with_settings`). The
  refusal is `INVALID_ARG` at the knob (`settings.frame.node`) naming
  the profile that locked it. A patch that writes a locked knob's own
  value moves nothing and is laid, so a client that round-trips every
  knob is not refused (C2432).
- **Hashes.** The settings hash stays the hash of the resolved values:
  a consumer profile and the shipped profile with the same patch hash
  alike. The document's own hash, the SHA-256 of its canonical JSON, is
  stamped beside it in every answer's provenance as the convention
  `profile.document`, `<id>@<version> sha256:<hash>`, so a stored answer
  says which document it was computed under.
- **Checking.** `Context::check_profile` (`ts_context_check_profile`)
  checks one document over a context's profiles without building, and
  answers its hash, its canonical text and the settings hash it resolves
  to. A document with the id of one of the context's replaces it, so a
  new version is checked against the rest.

An uncited knob is the consumer's own choice, as a patch's is: explain
shows its citation as null.

Spike 1's thirteen fixture profiles are patches over
`conformance-baseline`, checked in beside the fixtures, and the harness
asserts that each resolves to the settings hash the fixture carries.

### 3.3 Coherence rules

Validation runs once on the resolved value and returns every finding,
never the first:

| rule | outcome |
|---|---|
| `SIDEREAL` without an ayanamsha, or a custom ayanamsha without an epoch | error `INVALID_ARG`, fields named |
| `TROPICAL` with an ayanamsha set | warning: the ayanamsha is ignored |
| `TOPOCENTRIC` and a request without a place | error at the request |
| `TWENTY_EIGHT` nakshatras with a dasha seeded on 27 | error: the seed map has no Abhijit row |
| a dasha depth outside 1 to 6 | error `INVALID_ARG`, field `dasha.depth` |
| a dasha depth deeper than the system's sources define (Kalachakra and the firdaria stop at 2, the profected year at 1) | no error: the periods stop at the deepest level defined, and the reading's `depth` is the depth it carries, not the one asked for (C58); measured 2026-10-17 over every computed system at depth 5, each reading's `depth` equal to its deepest period |
| `CLAMP` polar policy with `WHOLE_SIGN` placements | warning: the policy never applies |
| a house system the provider declares it cannot compute natively under `NATIVE_ONLY` | error `CAPABILITY` |
| `SURYA` siddhanta with `TOPOCENTRIC` | warning: the model is geocentric; the correction is applied on top and stamped |
| `SIDEREAL` zodiac, `DRIK` siddhanta and a `MEAN` ayanamsha basis | warning (`ayanamsha-mean-basis`, SR-118): positions are referred to the true equinox of date, apparent and geometric alike, so less the mean ayanamsha every sidereal longitude keeps the nutation in longitude, up to 19″; a shipped profile may carry it only with a citation on `frame.ayanamsha_basis`, which a test holds (C1750) |
| `SURYA` siddhanta at the `TEXT` sunrise with a `day.sunrise` other than `CENTRE_NO_REFRACTION` | warning (`siddhanta-text-sunrise-convention`): the text's sunrise is the centre on the geometric horizon, so another convention is solved over the text's Sun and is neither the text's nor a modern one |
| a year length that is not the system's classical one | warning, recorded in `applied_conventions` |
| `REFUSE` unknown time with a request lacking a time | error, with the fallbacks that would have applied |

Warnings travel in the result's provenance; errors stop the request
with every field involved.

Every rule's id, severity and the knobs a finding of it may name are
declared in one table, `COHERENCE_RULES` (`core/src/settings/mod.rs`,
SR-117, C2437); a debug build panics on a finding the table does not
declare, so every test that fires a rule also checks its row. Each
knob's `incompatible` in `settings.explain` is the ids of the rules
naming it.

### 3.4 The canonical form and the hash

The canonical serialisation is JSON with keys in Unicode code-point
order, no whitespace, integers as integers, floats in the shortest
round-trip form, enums as their catalogue keys, maps as sorted objects,
and every knob present. The hash is SHA-256 of those bytes, rendered as
64 hex digits. The form is versioned by `settings_schema: 1` inside the
document, so a later knob appends and an old document still hashes the
same under the old schema; a hash is never recomputed under a newer
schema without saying so.

### 3.5 Explain and diff (SR-110)

`settings.explain` answers, for each knob of a resolved value, the
**layer** that set it, the source that layer cites for it, what a
difference in it **moves** and a one-line **effect** note.
`settings.diff` answers the knobs on which two resolved values differ,
each with the same note. Both take `{knobs}`, groups (`frame`) or knobs
(`frame.ayanamsha`), every knob when left out, and answer in document
order.

**Provenance is an accounting, not a second resolver.** The merge that
resolves the settings records it: each group's `apply_noting` reports
the knob a patch set, and `Settings::laid` stamps it with the layer and,
for a profile, that profile's citation. `Resolved` carries the result as
`origins`, so explain reads what resolution did rather than redoing it.
A test reads every shipped profile's patch from its JSON, with and
without a context patch, and holds explain's layer to that reading for
every knob.

| Layer | Set by |
|---|---|
| `ROOT` | `root()`, cited knob by knob (`ROOT_SOURCES`, one entry per knob) |
| `PROFILE` | the shipped profile, or the base it extends; `profile` names which |
| `CONSUMER` | a consumer profile (§3.2), or one it extends; `profile` names which and `citation` is its own |
| `CONTEXT` | the patch the context was built with (`options.settings`; an MCP call's `settings`) |
| `REQUEST` | a per-call patch laid over a context (`withSettings`, `ts_context_derive`) |
| `DOCUMENT` | settings read whole, from a snapshot or a recorded document |

The MCP server resolves a call's scope as a
build resolves it, the profile and then the patch, so an MCP call's
`settings` is the `CONTEXT` layer and an explanation through a tool is
the one a context built with the same profile and patch gives.

A snapshot handed back to the context it was taken from
(`Context::with_settings`, which re-runs a receipt) keeps that context's
layers, since the values are the ones they set; any other snapshot is
`DOCUMENT` throughout. So a receipt of `settings.explain` holds where it
was issued, and re-run elsewhere it differs only where the account of
who set a knob does.

**Single source.** A knob's `Moves` sits beside its declaration in the
`group!` table (`frame.node: Node => Sky`), its citation beside the
profile or the root value that sets it, and its effect note in the
`sdk.settings` pack under `effect.<group>.<knob>`, the knob in
camelCase (`effect.frame.ayanamshaBasis`). Tests hold every knob to a
`Moves`, every knob of the root and of every shipped profile to a
citation (a profile's `*` citation covers the knobs it sets wholesale),
and every knob to a note in en-Latn, ne-Deva-NP, hi-Deva-IN and sa-Deva,
with sa-Latn derived.

`Moves` is `SKY` (a position or the frame it is read in), `SUNRISE` (when
the day starts, so every limb read at it), `RULE` (how a text's rule is
read), `TIME` (how a civil time maps to an instant) or `FORM` (how an
answer is written, never what it is). `almanac.compare` (SR-94) maps
`SKY` to its `MODEL` reason and `RULE` to `RULE`, from the same table.

**The numbers in the notes.** The frame notes were measured with the
built-in ephemeris over 1900 to 2100 every 3.1 days
(`crates/sdk/tests/settings_effects.rs`; its full run is ignored by
default and run with `--ignored`, and a coarse sample always runs):

| Knob | Measured |
|---|---|
| `frame.node` | the true node stands up to 117.96′ (1°58′) from the mean |
| `frame.positions` | apparent against true: the Sun 20.9″, the Moon 0.8″, Mercury 60.7″, Venus 49.3″, Mars 41.6″, Jupiter 33.4″, Saturn 28.8″ |
| `frame.centre` | the Moon from Kathmandu stands up to 61.42′ from the geocentric Moon |
| `frame.ayanamsha` | Krishnamurti's against Lahiri's moves the panchanga's sidereal Moon by a constant 5.81′ |
| `frame.ayanamsha_basis` | the mean against the true moves the panchanga's sidereal Moon by up to 18.96″, typically 12.10″: the whole nutation in longitude, whose largest term alone is 17.2″ |
| `time.delta_t` | Espenak and Meeus 2006 against the measured table then the model: typically 0.09 s, up to 12.96 s by 2100 |

`frame.precession` is not in the table: IAU 2006 against Vondrák 2011
leaves the panchanga's sidereal Moon where it was (0.0000″), because
Lahiri's ayanamsha carries its own precession; charts, muhurtas and
mundane work read the knob. The built-in ephemeris refuses the other
values of `frame.nutation` and `frame_bias` as a completion it does not
implement, so their notes give their size.

Each row is also one of `KNOB_EFFECTS` (SR-117), with its typical
difference (the median) beside the largest: the node 62.68′, the Moon's
centre 33.23′, Mercury's place 30.5″, the basis 12.10″, ΔT 0.09 s. `settings.explain` carries a
knob's row as `size`, and the measurement holds each row to a hundredth.

Each knob also declares a **tier** beside what it moves (`BASIC`,
`ADVANCED`, `EXPERT`; C2437) and, read from its type, the **values** it
takes: a closed set's keys, a catalogue kind, a set of one, a map, a
structure, a number or a text. `settings.explain` carries both, so a
settings screen is built from one call.

The rest are standard values rather than measurements: the compact tier's Moon about 1″, and 360 against
365.25 days compounding to about 21 months over 120 years (crux C6).
`kp-default` and `western-tropical-default` set the true node, which
neither tradition's sources name; that choice is cited as the SDK's own
and left open (crux C1990).

| Surface | Explain | Diff |
|---|---|---|
| Rust | `ctx.explain_settings(&query)` | `ctx.diff_settings(&other, &query)` |
| C | `ts_context_explain_settings(ctx, request_json, &out_json)` | `ts_context_diff_settings(ctx, other, request_json, &out_json)` |
| Node, wasm | `ctx.explainSettings({ knobs })` | `ctx.diffSettings(other, { knobs })` |
| Python | `ctx.explain_settings(knobs)` | `ctx.diff_settings(other, knobs)` |
| Dart | `ctx.explainSettings(knobs: ...)` | `ctx.diffSettings(other, knobs: ...)` |
| Java | `ctx.explainSettings(knobs)` | `ctx.diffSettings(other, knobs)` |
| MCP | the `settings.explain` tool | the `settings.diff` tool, `other` naming the second scope |

## 4. Algorithms

Resolution is a fold of patches with `Option::or`; validation is a list
of rules over the resolved value and the capabilities; hashing is the
canonical serialiser plus SHA-256. Nothing iterates; nothing depends on
the request beyond its patch.

**The rules over the capabilities** run when a context opens its
provider, because only then is there one: the settings ask and the
chain supplies (ADR-0029). One is built (2026-09-26): `frame.siddhanta`
naming the Surya Siddhanta over a modern engine is refused, since only
the text defines the text's chart; the text's provider under settings
that say modern astronomy is a declared choice and a warning,
`classical-provider-drik-settings`.

**Every warning reaches every result.** `Resolved::provenance` is the one
constructor a producer's stamp starts from, and it carries the settings'
warnings as the envelope's `warnings`, the rule in its spelling
(`SIDDHANTA_TOPOCENTRIC`) with its message and knobs as slots. Before it,
each producer built its stamp from the profile and the hash, and the
warnings computed at resolution were said to nobody.

## 5. The API

Rust: `Profile::shipped(id)`, `Profile::resolve(&self, patch:
&SettingsPatch, capabilities: &Capabilities) -> Result<Settings,
Diagnostics>`, `Settings::hash()`, `Settings::canonical_json()`,
`Settings::patch(&self, patch) -> Settings` for per-request overrides,
and a typed builder for `SettingsPatch` in every binding (`settings()
.ayanamsha(Ayanamsha::Raman).node(Node::True)`). C ABI, as built
(`ffi-abi-and-api-description.md`, §3.2): the profile id and the patch
as a JSON document travel in `ts_context_options` to `ts_context_new`,
which resolves and validates them once; `ts_context_profile`,
`ts_context_settings_json` (the canonical document) and
`ts_context_settings_hash` read the result back. The patch is JSON rather
than a struct so the ABI does not change when a knob is appended; the
bindings' typed builders serialise to it. A null profile selects
`DEFAULT_PROFILE` (`parashari-classical`), which `ts_default_profile`
names. Bindings expose the resolved value as a readonly typed object and
the patch builder; a request takes an optional patch, never a profile
id, so the context's profile is the one source of defaults. A consumer's
own profiles travel as a JSON array in `options.profiles_json`
(`ContextBuilder::profiles_json`), and `options.profile` then names one
(§3.2).

### Per call

A caller that wants one answer under other settings derives a context
from the one it holds rather than building another. The derived context
shares its parent's ephemeris provider, its cache, its registered layouts
and dasha systems, and copies its locale state; only the settings differ.
The patch is laid over the parent's settings, under the parent's profile,
by the one merge every surface uses (`Settings::derived`: `patched`, then
`validated`), so a derived context's settings and hash are those of a
context built with the same profile and the merged patch. A knob that
does not exist, or a merge that breaks a coherence rule, is refused with
its field under `settings` (`settings.frame.nod`). Either context may be
closed first, and the parent never changes.

A context opened over a classical provider (Surya Siddhanta) was opened
for its `frame.siddhanta` and `time.delta_t`; a patch moving either is
refused at that field, because the provider would have to be opened again.

| Surface | Per-call patch |
|---|---|
| Rust | `ctx.with_patch(&patch, locale)`, `ctx.with_patch_json(json, locale)`; `ctx.with_settings(snapshot, locale)` for a whole snapshot |
| C | `ts_context_derive(ctx, patch_json, locale, &out_ctx, &error)`; a null patch or locale keeps the parent's |
| Node, wasm | `ctx.withSettings(patch, locale?)` |
| Python | `ctx.with_settings(patch, locale=None)` |
| Dart | `ctx.withSettings(patch, locale: ...)` |
| Java | `ctx.withSettings(patch)`, `ctx.withSettings(patch, locale)` |
| MCP | a tool call's `settings` (and `profile`, `locale`) |

The MCP server keeps one base context per provider and derives each
call's scope from it, so a new patch opens no engine; the scopes derived
are kept in a cache of sixteen keyed by the profile, the canonical patch's
hash and the locale, and a full cache lets go of the scope used longest
ago (`mcp-server.md`).

## 6. Errors and degenerate states

Unknown profile: `UNSUPPORTED` with the shipped ids. A consumer
profile's document refused: `INVALID_ARG` at its field under
`profiles[i]` (`options.profiles_json[i]` at the C boundary,
`profile` for `check_profile`). A knob a lock holds moved:
`INVALID_ARG` at the knob under `settings`. A knob value that
is not a catalogue member: `UNSUPPORTED` with the key. A registered but
unsourced variant: `UNSUPPORTED (UNSOURCED)`. Coherence errors:
`INVALID_ARG` with the rule id and the fields. A settings document from
a newer schema: `SCHEMA_VERSION`.

## 7. Performance budget

| operation | budget |
|---|---:|
| resolve a profile with a patch | 5 µs, allocation only for maps |
| canonical JSON and hash | 10 µs for a 1 KB document |
| `Settings` clone | under 1 KB copied |

## 8. Tests

- Completeness: a test enumerates every knob by reflection over the
  patch struct and asserts every shipped profile resolves without a
  `None`.
- Hash stability: the canonical JSON and the hash of every shipped
  profile are snapshots; a change requires a profile version bump and a
  calculation version entry.
- The coherence matrix: every rule fired and not fired by a pair of
  settings documents, with the fields asserted.
- Fixture parity: each of spike 1's thirteen profiles resolves to the
  hash in its manifest; the conformance harness asserts the hash on
  every fixture (ADR-0020).
- Round trip: JSON to `Settings` to JSON is a fixed point; the patch
  builder in every binding produces the same canonical document (the
  shared corpus).
- `trybuild`: a knob cannot take a bare integer or string.

## 9. Localisation

`sdk.settings` holds every knob's effect note under
`effect.<group>.<knob>` (§3.5), which `settings.explain` and
`settings.diff` render in the context's locale, and every knob's label
under `label.<group>.<knob>` (SR-117), which `settings.explain` carries
as `label`; both in en, ne, hi and sa, sa-Latn derived. Every closed
value's label is under `value.<type>.<KEY>`, the value type in camelCase
(`value.ayanamshaBasis.MEAN`), so knobs sharing a type share its labels;
`settings.explain` carries a closed knob's values as `choices`, each a
`key` and its `label`. A test holds the packs to exactly the keys the
knobs' types declare, so a renamed or removed value leaves no label
behind. A catalogue value takes its member's name from the catalogue's
packs.

A knob has no description beside its label and its effect note: the
note, one line on what the knob changes and by how much, is the
description a settings screen shows under the label, and a second
string would say the same thing in four locales (C2437).

## 10. Open questions

- `nepali-drik`'s node type and chalit system are taken from the
  baseline engine's measured behaviour; the maintainer confirms both
  before the profile ships (the chalit finding is in the
  deliberate-difference registry).
- The year-length default per dasha system (crux C6) and the combustion
  orb table default are resolved by reading the texts before Phase 5;
  until then both are marked T in the root profile and stamped in
  `applied_conventions`.
- Whether `precision` belongs in settings (it moves serialised digits,
  not values) or in the serialiser's options; the default is settings,
  so the hash captures it.
