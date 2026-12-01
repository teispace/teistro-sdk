# Fitted planets for searches (SR-120)

**Status:** proposed 2026-12-02. Nothing built. Consumer brief addendum 8,
SR-120 (speed); `fitted.rs` decided the planets were not fitted.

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

## 2. Proposal

Fit Mercury to Saturn (and Uranus to Pluto under the same rule) from
their VSOP87A position sums on Chebyshev segments, as the Earth is:

- segments of a power of two in days from J2000, per body: as long as
  the fit stays within the bound in §3, so the slow planets take long
  segments;
- degree 8 (nine nodes), the rate the fit's own derivative, as for the
  Earth;
- a thread's own store, so the answer depends on the instant alone.

Under `fitted: false` (the theory at every instant) nothing changes.

## 3. Acceptance

- **Accuracy:** each planet's fit within 1e-6 arcseconds of its
  VSOP87A sum, seen from the Earth, across the provider's span. That is
  a thousand times under the theory's own truncation. The rate must be
  within 1e-8 degrees a day. This is measured in `tests/fitted.rs` as
  the Moon and the Sun are.
- **Speed:** the muhurta row of `05-testing/wasm-speed-measured.md` and
  the callgrind panchanga scenario fall. The chart row must not rise
  past its spread. If a single chart pays more for nine nodes than it
  did for one sum, segment lengths are tuned until it does not, or the
  proposal is dropped for charts.
- **Numbers:** every value moves by under the accuracy bound. Settings
  hashes do not move, but content hashes do, so the change is a
  calculation-version step with its own CHANGELOG **Numbers** line.

## 4. Open

- How long each planet's segment can be. To measure: the maximum error
  against segment length, for each planet, over 1800–2400.
- Whether a chart's cost is held: one chart fits one segment per planet.
  To measure: chart medians before and after, on both sides of the wasm
  harness.
