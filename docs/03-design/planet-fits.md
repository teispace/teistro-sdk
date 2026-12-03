# Fitted planets for searches (SR-120)

Status: `implemented`, 2026-12-02: segment lengths measured (§2), the
hint decided (§3), built and measured (§5). Consumer brief addendum 8,
SR-120 (speed).

## 1. What was measured

A 90-day marriage muhurta over the built-in ephemeris, sampled on the
Node addon (macOS, M2 Pro): 77% of the time in `libm`'s `sincos` and
`rem_pio2`, and 62% under `Builtin::heliocentric`. That is VSOP87A's
planet series, summed term by term at every instant a search asks for.
Since `a33c6629c` the search asks for a sky in one call (22 488 provider
calls, down from 116 065). The series is then the cost left, and no
batching shares it: each planet at each instant is its own sum.

`fitted.rs` fitted the Earth and the Moon and left the planets: "a chart
asks for each once, where a fit would cost nine". That holds for a chart.
It inverts for a search, which asks for each planet at thousands of
instants over weeks.

## 2. How long a segment can be

Measured by `tests/planet_fits.rs` (ignored; run with `--ignored
--nocapture`). Each planet was fitted at degree 8 on segments of 2 to
256 days, at 1,500 instants spread over 1800–2400, and compared with its
standard-tier sum. Both errors are seen from the Earth at the planet's
closest approach, where an error in its heliocentric place looks
largest.

| planet | segment kept | worst position | worst rate | next length up, worst tier |
|---|---:|---:|---:|---|
| Mercury | 4 days | 2.7e-6″ | 1.0e-8 °/day | 8 days: 2.3e-4″ (full) |
| Venus | 16 days | 2.7e-6″ | 2.2e-9 °/day | 32 days: 4.3e-5″ (full) |
| Mars | 16 days | 1.3e-6″ | 1.2e-9 °/day | 32 days: 7.8e-6″ (full) |
| Jupiter | 16 days | 6.8e-8″ | 6.4e-11 °/day | 32 days: 7.1e-7″ (full) |
| Saturn | 16 days | 2.7e-8″ | 2.6e-11 °/day | 32 days: 5.4e-6″ (full) |
| Uranus | 16 days | 1.3e-8″ | 9.7e-12 °/day | 32 days: 3.8e-6″ (full) |
| Neptune | 8 days | 7.0e-9″ | 4.9e-12 °/day | 16 days: 2.3e-7″ (standard) |

The lengths above are the full tier's. The tier is fixed when the crate
is built, so each tier keeps its own lengths (`fitted::PLANET_SEGMENT_DAYS`):
the longest at which the worst error stays within twice the two-day
fit's, which is the instant's floor. Measured at each tier:

| tier | Mercury | Venus | Mars | Jupiter | Saturn | Uranus | Neptune |
|---|---:|---:|---:|---:|---:|---:|---:|
| full | 4 | 16 | 16 | 16 | 16 | 16 | 8 |
| standard | 4 | 16 | 32 | 32 | 32 | 16 | 8 |
| compact | 4 | 16 | 32 | 128 | 128 | 128 | 128 |

The full tier carries short-period terms that the standard tier
truncates, so its outer planets need shorter segments; the compact
tier's series is smooth enough that its outer planets hold at 128 days.
The standard tier stops one step short of what its errors alone would
suggest at a glance: Jupiter and Saturn at 64 days are 2.3 and 3.0 times
their two-day error, and the rule is twice. A longer segment matters to
the sparse caller, not the dense one: a search asks some 250 times a day
and fits a segment once for thousands of answers, while Sade Sati's
ten-year Saturn walk asks about once a segment and pays a fit each time
(§3).

The inner planets have a floor of about 2e-6″ that is the same at 2
days as at 8. That floor is the instant, not the fit: a Julian day near
2.4 million is an `f64` good to 40 microseconds, and Mercury moves that
much in that time. This is the floor `fitted.rs` states for the Moon.
The §4 bound is therefore the floor, not the 1e-6″ first proposed.

Neptune loses accuracy on a shorter segment than its slow motion
suggests, at every tier: its series carries short-period terms. Every
length above is still a thousand times under the standard tier's own
truncation.

### 2a. The Earth and the Moon

The same measurement taken for the two bodies fitted for every request,
not only a sweep: `the_earth_and_the_moon_against_segment_length` in
`tests/planet_fits.rs`, 6,000 instants over 1800–2400, the Sun's place
seen from 0.983 au and the Moon's from its least distance, 356,400 km;
and `the_earth_against_segment_length` in `astro::sky`, the completion's
Earth state (`eraEpv00` turned to date) as the largest share of itself
any of its six components is off, at 8,000 instants.

| body, tier | 2 days | 4 days | 8 days | 16 days |
|---|---:|---:|---:|---:|
| Sun, standard | 7.2e-7″ | 8.2e-7″ | 4.1e-6″ | 1.2e-3″ |
| Sun, full | 7.2e-7″ | 8.2e-7″ | 6.9e-6″ | 1.7e-3″ |
| Sun, compact | 7.3e-7″ | 8.2e-7″ | 9.8e-7″ | 3.1e-5″ |
| Moon, standard | 1.2e-5″ | 7.6e-4″ | 3.1e-1″ | 6.7e1″ |
| Earth state, velocity | 3.3e-12 | 7.1e-12 | 1.9e-9 | 4.1e-7 |
| Earth state, position | 3.4e-12 | 3.8e-12 | 2.0e-10 | 3.8e-8 |

By §2's rule the Sun takes four days at every tier
(`fitted::EARTH_SEGMENT_DAYS`), and the Moon keeps two. The compact
tier's Sun holds at eight, but the rule judged the Earth from the Sun's
distance, and every planet's place carries the Earth's: seen from
Venus at 0.26 au the error is four times larger, and eight days put Mars
at 2.2e-6″ and Venus's distance at 1.1e-11 of itself, past
`tests/fitted.rs`'s 2e-6″ and 1e-11. So the compact tier keeps four too. The Earth state is held to its own test's bound instead, 1e-11 of
itself, which is the instant's resolution: four days is inside it, and
its velocity at 2.2 times its two-day error is a ten-millionth of a
milliarcsecond of aberration. In a profile of fifty people's
anniversaries over a decade on the built-in series, `eraEpv00` alone
was 28% of the time.

## 3. Who pays for the fit

The standard tier sums 15,000 terms for the seven planets at an
instant. Mercury has 410, Saturn 4,169 and Uranus 4,616. A chart asks
for each planet once, so fitting would cost it nine sums where it now
pays one. That is about 2.5 ms on a chart the Node addon answers in
1.4 ms. A search asks for the same planet thousands of times inside one
segment, and there a fit pays for itself on the ninth instant. So the
choice is made by whether the caller is sweeping, not by the provider.

**Decision: the request carries a `sweep` hint.** `PositionRequest`
gains `sweep: bool`, meaning "the caller will ask again at nearby
instants". The C request takes it in one of its two reserved bytes, so
the struct keeps its size and its offsets.

- **The built-in:** fits the planets under the hint and sums them
  without it. The Moon and the Earth stay fitted either way. A sweep is
  not always dense: Sade Sati walks Saturn across ten years in steps of
  days, about one ask a segment, and at 16 days its fits cost the `hits`
  bench 14% more instructions. The standard tier's 32-day segments
  halve them (§2).
- **Callers:** a search sets the hint (`FrameLongitudes`, the events
  and muhurta paths). A chart, a single position or a grid of instants
  does not.
- **Other providers:** may ignore the hint. A hosted provider sees one
  more byte it can read or skip.

A request's answer still depends on the request alone. The same request
is the same bits on every thread, whatever was asked before. A chart and
a search at the same instant may differ in a planet by under 3e-6″,
which is the floor in §2.

Three alternatives were rejected:

- **Fit only where a request's instants are dense.** Fitting a planet
  when the mean spacing was a ninth of its segment or less recovered
  the bench, but made an instant's bits depend on its neighbours in the
  request. The strided crossing scan (`03-design/station-runs-measured.md`)
  then disagreed with the fine scan on 5 of 140,507 crossings, where the
  two must agree to the bit.

- **Fit on the second ask in a segment.** A first answer from the sum
  and later ones from the fit would make an instant's bits depend on
  what was asked before it.
- **A provider option the consumer sets.** That leaves the default slow,
  and the choice belongs to the caller who knows it is sweeping. No
  consumer can know that for every request a context makes.

## 4. Acceptance

- **Accuracy:** each swept planet within 5e-6″ of its sum, seen from
  the Earth, and its rate within 2e-8 degrees a day, at every tier.
  This is checked in `tests/fitted.rs` as the Moon and the Sun are. The
  measured worst is 3.8e-6″ (Venus) and 1.2e-8 degrees a day: the
  planet's fit and the Earth's together, at the instant's floor.
- **Speed:** the muhurta and changes rows of
  `05-testing/wasm-speed-measured.md` fall. The chart row does not move
  past its spread, since a chart does not set the hint.
- **Numbers:** a search's values move by under the floor. Settings
  hashes do not move. Content hashes of searched values may, so this is
  a calculation-version step with its own CHANGELOG **Numbers** line.

## 5. Measured

The wasm speed record (`05-testing/wasm-speed-measured.md`) taken on
this change, against the record before it (95dd78ffe), Node medians:

| request | before | after |
|---|---:|---:|
| muhurta | 290.6 ms | 101.1 ms |
| changes | 111.9 ms | 57.4 ms |
| chart | 1.42 ms | 1.44 ms |

The earlier record predates two other changes, so these figures are
not the fits' alone. The muhurta sky asked in one call (`a33c6629c`)
cut provider calls by five times. The year-sized nutation cache made
the year row 1.9 times faster. The chart row stayed inside its spread,
as §3 intends: a chart does not sweep.
