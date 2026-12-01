# Frame knobs: centre, corrections, equinox, coordinates and mean planets

Status: `accepted` 2026-12-01 for SR-111 (addendum 8, P2); §3.1 and §3.2
built in SR-111a. Derives
from `settings-and-profiles.md` (§3.1 the knobs, §3.3 coherence, §3.4 the
hash), `ephemeris-port-and-adapters.md` (the port's `Frame`),
`astro-timescales-and-frames.md` (the reductions) and the boundary audit's
A11 ("record 'mean planets: none defined'"). Cruxes C2434 to C2436.

## 1. What is asked

The consumer asks for the frame choices Swiss Ephemeris exposes as flags,
each as its own knob, beside today's `APPARENT` and `TRUE`: heliocentric
and barycentric centres, the corrections switched off one by one (no
nutation, no aberration, no light deflection), the J2000 equinox, the
equatorial system, and **mean planets** ("no equation of centre, for the
texts that use mean positions"). Acceptance: each checked against DE440,
or against Swiss where DE440 has no counterpart.

## 2. What exists

- **The port already has every frame.** `Frame` is a centre (geocentric,
  topocentric, heliocentric, barycentric), an equinox (of date, J2000),
  coordinates (ecliptic, equatorial), a zodiac and four correction
  switches (`light_time`, `aberration`, `deflection`, `nutation`). C and
  every binding reach all of them through `ts_positions` today, over an
  engine that answers them (Teimeris maps every bit).
- **The settings have two of them.** `frame.centre` is geocentric or
  topocentric; `frame.positions` is `APPARENT` or `TRUE` (geometric,
  nutation kept). `chart::zodiac::request_of` folds anything else into
  the root's values.
- **One road to the sky.** Every chart, transit, muhurta and panchanga
  reading asks for its frame through `request_of` (the panchanga then
  replaces the centre with `panchanga.centre`). So a knob widened there
  reaches all of them.
- **The built-in** is native in geocentric J2000 ecliptic geometric
  coordinates; completion adds the rest except a heliocentric or
  barycentric centre and an of-date-to-J2000 step, which it refuses.
- **Mean longitudes** exist only as the texts': the Surya Siddhanta's
  madhyama (`siddhanta` `mean_deg`) and Kedarnath Dutt's elements for the
  cheshta bala (`strength.cheshta`, C70). Neither engine has a modern mean
  planet.

## 3. Decisions

### 3.1 The knobs

| Knob | Values (root first) | Swiss | Port |
|---|---|---|---|
| `frame.centre` (widened) | `GEOCENTRIC`, `TOPOCENTRIC`, `HELIOCENTRIC`, `BARYCENTRIC` | `TOPOCTR`, `HELCTR`, `BARYCTR` | `Centre` |
| `frame.positions` (widened) | `APPARENT`, `TRUE`, `ASTROMETRIC`, `NO_DEFLECTION`, `NO_ABERRATION` | `TRUEPOS`, `NOABERR\|NOGDEFL`, `NOGDEFL`, `NOABERR` | `Corrections` |
| `frame.equinox` (new) | `TRUE_OF_DATE`, `MEAN_OF_DATE`, `J2000` | `NONUT`, `J2000` | `Equinox` and `Corrections.nutation` |
| `frame.coordinates` (new) | `ECLIPTIC`, `EQUATORIAL` | `EQUATORIAL` | `Coordinates` |
| `frame.planets` (new, §4) | `TRUE`, `MEAN` | none | a mean-longitude question |

`ASTROMETRIC` is light time alone (Swiss's `NOABERR|NOGDEFL`); `TRUE` stays
the geometric position. `frame.positions` takes the five combinations a
reduction uses rather than three switches: no reduction applies aberration
without light time, so three switches would admit states nothing computes
(C2436). `TRUE_OF_DATE` is today's behaviour, so the root does not move
any number.

### 3.2 Who reads which (C2436)

A sign, a nakshatra, a house, a lagna and a panchanga limb are defined on
the ecliptic of date seen from the Earth. A knob that leaves that
definition is honoured where an answer is a position, and refused where an
answer is one of those:

- **Positions** (the positions record, `ts_positions`' settings default,
  the chart's grahas as longitudes, declinations, the sky view): every
  knob.
- **Signs, nakshatras and the chart's grahas in them**: `centre`
  (geocentric, topocentric, heliocentric, barycentric) and `positions` and
  `equinox: MEAN_OF_DATE`. `J2000` and `EQUATORIAL` are refused.
- **Lagna, houses, aspects to angles**: a geocentric or topocentric centre
  only.
- **The panchanga** (limbs, months, years, days): its own
  `panchanga.centre`, `positions` and `equinox: MEAN_OF_DATE`; never
  `J2000`, `EQUATORIAL` or another centre.

A refusal is `UNSUPPORTED` at the knob (`settings.frame.equinox`), raised
by the reader, not at resolution: a heliocentric profile still resolves and
answers its planets, and only a request for its lagna is refused. Not
`CAPABILITY`, which says a provider lacks something: here no provider
could answer, since the reading is not defined there. One function,
`chart::zodiac::sign_frame(settings) -> Result<Frame, Error>`, answers the
frame every sign reader asks for and refuses there, so no reader can
forget the rule; `ChartZodiac::angles_defined` refuses the centres in the
one computation behind every lagna and cusp.

Coherence errors at resolution, where no reader could ever answer:
`equinox-sidereal` (a sidereal zodiac on `J2000`: no ayanamsha is defined
on a fixed equinox until a sidereal projection exists, A11's
`SE_SIDBIT_*`), `coordinates-sidereal` (right ascension has no sidereal
form), and `panchanga-centre` (`panchanga.centre` is the same `Centre`
type, and a tithi is the Earth's).

One warning, the twin of `ayanamsha-mean-basis`: `equinox-true-basis`,
`MEAN_OF_DATE` with `ayanamsha_basis: TRUE`, which takes away the nutation
the equinox already left out. `ayanamsha-mean-basis` now fires on the true
equinox of date alone, since on the mean one the mean basis is the right
one (memory: a one-sided branch has a twin).

### 3.3 The built-in

- `HELIOCENTRIC` by the completion, for every provider: a geometric
  place less the geometric geocentric Sun, in whatever frame the columns
  hold (SR-111b). Apparent heliocentric places are refused: light time,
  aberration and deflection are about the light reaching the Earth. The
  Sun and the lunar points have no heliocentric place. The Earth as a body
  (Swiss's `SE_EARTH`, 14) is open: `rules` indexes placements by
  `Body::ALL` and reads each as a graha, so a fifteenth body is its own
  change.
- `BARYCENTRIC` refused by capability: VSOP87E would cost wasm size for a
  centre no reading uses (memory: measure what ships).
- `J2000`: geometric J2000 is the built-in's own frame; a corrected or
  topocentric J2000 request goes by the mean equinox of date and comes
  back by the inverse rotation, since the corrections' Earth and the
  station are of date (SR-111b). True-of-date columns are refused J2000:
  the precession alone would leave the nutation in.
- `EQUATORIAL` already completes.

### 3.4 The hash

New knobs change every canonical document, so every settings hash and
every golden's `settingsHash` moves once, as each earlier knob's arrival
did (`day.moonrise`, `calendars.hijri_criterion`). No value moves: each new
knob's root is today's behaviour. No profile's `version` moves, since no
profile but the root sets them (the `calendars.hijri_*` precedent).

## 4. Mean planets (C2434, C2435)

A modern madhyama graha is the planet's **mean longitude** on the mean
equinox of date: Simon et al. 1994 (A&A 282, 663) as the IERS Conventions
2003 (ch. 5, the planetary arguments of the nutation) state it, the
J2000 mean longitude `L` linear in time plus the general precession
`p_A` (`eraFame03` to `eraFane03`, `eraFapa03`; the SDK ports
`fave03`, `fae03` and `fapa03` already). No equation of centre, no
perturbation.

- The Sun is the Earth's mean longitude + 180°.
- The Moon is the Delaunay `L = F + Ω` (IERS Conventions 2010, Simon's
  lunar arguments, already in `astro` for the nutation series).
- Mercury and Venus take the mean Sun, as the Indian texts do and as
  `strength::shadbala::cheshta` already does (C2435): their heliocentric
  mean motion is not the madhyama a text means.
- Under `frame.siddhanta: SURYA`, `MEAN` is the text's own `mean_deg`.
- The nodes keep `frame.node`; `planets-mean-node` warns when `MEAN`
  planets meet `TRUE` nodes.

There is no DE440 or Swiss counterpart. The acceptance check is ERFA's
own test values at 0.8 centuries for each argument (to 1e-12 rad), and
the mean Sun against the true one within the equation of centre's 1.92°.
Teimeris gains `tm_mean_longitude` with the same arguments, and the kit
holds the two to 1e-9°.

## 5. Order

1. **SR-111a, the frame knobs** (this lane): `frame.centre` and
   `frame.positions` widened, `frame.equinox` and `frame.coordinates`, `sign_frame`
   and the refusals, the coherence rules, the effects and four-locale
   text, the hash move. Readers over Teimeris answer every frame at once;
   the built-in answers what it already completes.
2. **SR-111b, the built-in's centres and J2000**: `Body::Earth`,
   heliocentric natively, the J2000 completion step, the kit's bounds.
3. **SR-111c, mean planets**: the port's mean-longitude question
   (vtable), `frame.planets`, Simon's polynomial in `astro` and in
   Teimeris, the printed-value check.
4. **The positions record** (done): `frame.positions`
   (`FrameArea::positions`, `ts_frame_positions`), a JSON record over the
   completion `ts_positions` answers through, so the MCP reaches every
   frame. A request names the parts of a frame it wants and takes the
   rest from `sdk.frame().profile()` (the profile's centre, equinox,
   coordinates and corrections, tropical); the corrections it leaves out
   drop nutation under J2000 and are geometric from the Sun or the
   barycentre, the frames the completion computes.
5. **The frame oracle**: `oracle/frames.json` from DE440 (jplephem plus
   the IAU reductions), 50 instants × 10 bodies per combination, held to
   1 mas on Teimeris in its gate and to the built-in's tier bounds.

## 6. Tests

`chart::zodiac` unit tests for each mapping and each refusal;
`crates/sdk/tests/settings_effects.rs` measures each new knob for the
effects table; a new `crates/sdk/tests/frames.rs` (a heliocentric Earth
against the geocentric Sun, J2000 against the of-date precession, `MEAN`
against Simon's printed values); `every_profile.rs`; the goldens
regenerated once.
