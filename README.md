# Teistro SDK

The computational foundation for astrology applications. A Teispace
product, open source under the Apache License 2.0.

Teistro SDK is a low-level astrology engine written in Rust with generated
bindings for the languages applications are written in, so that every
platform gets the same API, the same signatures and the same behaviour. It
owns the whole astronomy layer above raw planetary positions (time scales,
precession and nutation, sidereal time, the full ayanamsha catalogue, every
house system, sunrise and set, crossings), ships its own built-in
ephemeris so it works with nothing else installed, and accepts any other
ephemeris through a small port (an engine plugs in as an adapter under the
engine's own licence; `adapters/` holds a Swiss Ephemeris one you build
from your own copy). It is modular and
tree-shakable, localised through one opinionated standard (Teistro Intl)
that anyone can add a language to without touching the core, and held to
measured claims: every accuracy and performance number in the
documentation is produced by a gate.

The SDK is built and at its last release candidate before 1.0.0. Each tag
has a [GitHub release](https://github.com/teispace/teistro-sdk/releases); no
package registry has it yet. It is reached from Rust, C, Node, Dart, Python, Java and WebAssembly,
and the documentation in `docs/` is organised as a map. Start at
[`docs/README.md`](docs/README.md), and for installing,
[`site/content/docs/install.mdx`](site/content/docs/install.mdx).

| if you want to know | read |
|---|---|
| what we are building and why | [`docs/00-vision/`](docs/00-vision/01-vision.md) |
| what astrology software computes, everywhere, and what the baseline engine does today | [`docs/01-research/`](docs/01-research/README.md) |
| how it is shaped | [`docs/02-architecture/`](docs/02-architecture/00-overview.md) |
| what is decided and what is open | [`docs/08-decisions/`](docs/08-decisions/README.md), [`docs/QUESTIONS.md`](docs/QUESTIONS.md) |
| where the work stands right now | [`docs/STATUS.md`](docs/STATUS.md) |
| the plan | [`docs/07-roadmap/`](docs/07-roadmap/00-roadmap.md) |
| how to contribute | [`CONTRIBUTING.md`](CONTRIBUTING.md), [`GOVERNANCE.md`](GOVERNANCE.md), [`CLEAN_ROOM.md`](CLEAN_ROOM.md) |

## Status

| | |
|---|---|
| stage | release candidates of 1.0.0, tagged and released on GitHub; no package registry has them yet |
| built | the astronomy layer and the built-in ephemeris; charts, vargas, houses, balas and dashas; the panchanga, the Bikram Sambat calendar, festivals and muhurta; rules for yogas and doshas; matching; Tajika annual charts and prashna; KP; the Hellenistic and Western techniques; rectification; numerology, rashifal, remedies and research over chart batches; gochar and Sade Sati; Jaimini; the Indian national, Bangladeshi, tabular Hijri and Tibetan calendars; the sankalpa's parts and the ashauch; an iCalendar feed and signed override packs; an MCP server; interpretation through Teistro Intl, composed text in English and Nepali and the classical readings in English, Nepali, Hindi and Sanskrit |
| held by | generated pages a gate keeps true: [`ACCURACY.md`](docs/05-testing/ACCURACY.md), [`CONFORMANCE.md`](docs/05-testing/CONFORMANCE.md), [`SIZES.md`](docs/05-testing/SIZES.md), and one scenario compared value by value across every binding |
| next | review by the maintainer, astrologers and researchers, then 1.0.0 ([#545](https://github.com/teispace/teistro-sdk/issues/545)) |

## Licence

Apache License 2.0; see [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE). This
covers the SDK and every adapter in this repository; an engine an adapter
links keeps its own licence ([`adapters/README.md`](adapters/README.md)).
Teimeris and its adapters are Teispace-proprietary and are not part of this
repository.
Contributions are accepted under the Developer Certificate of Origin; see
[`CONTRIBUTING.md`](CONTRIBUTING.md).
