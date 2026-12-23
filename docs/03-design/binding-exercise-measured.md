# What each consumer surface exercises, measured

Status: `generated` by `cargo xtask exercised` over each surface's own
declarations and its own tests and examples, 2026-09-22. Do not edit:
`check-exercised` regenerates this page and fails on any difference.

`entry-point-is-reachable` holds that every boundary function is
**placed** in a binding — exposed, declared, callable. It says nothing
about whether anyone has ever called it, and that difference cost a
whole corpus: `loadPack` was generated into three bindings and executed
from none, so nothing showed that a record's forms were being dropped on
the way out. This page asks the other question of the four surfaces a
generator does **not** own — the three bindings' layers and the Rust
areas they mirror, which is the one to read the others against.

A member counts as exercised when its name appears after a dot anywhere
in that surface's own tests or examples, so a property read counts as
much as a call and the count errs towards exercised. A member named here
is therefore one nothing touches.

| surface | declares | exercised | untouched |
|---|---:|---:|---:|
| Node | 113 | 106 | 7 |
| Dart | 95 | 88 | 7 |
| Rust | 244 | 236 | 8 |
| Python | 250 | 239 | 11 |

**33 members nothing names**, of 702 members the four surfaces declare.
They are listed rather than counted, because a member that stops being
exercised has to change this page and one that starts has to as well.

- **Node**: `changePack`, `expected`, `loadChangePack`, `loadSunrisePack`, `loadZones`, `sunrisePack`, `zoneDatabase`
- **Dart**: `callJson`, `changePack`, `loadChangePack`, `loadSunrisePack`, `loadZones`, `sunrisePack`, `zoneDatabase`
- **Rust**: `dates`, `days_omitted`, `holiday_sets`, `in_words`, `lookup`, `named_dossier`, `tibetan_year_in_full`, `with_product`
- **Python**: `call_json`, `change_pack`, `gowri`, `load_change_pack`, `load_sunrise_pack`, `load_zones`, `manifest_json`, `markers`, `sunrise_pack`, `velas`, `zone_database`

| proposed rule | verdict | measured |
|---|---|---|
| every surface is read and its members found | **holds** | 0 of 4 disagree |

