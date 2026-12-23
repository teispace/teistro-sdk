# Change points from a pack

Status: `built`, 2026-12-24, in 1.0.0-rc.18; the target of §6 is not met.
For the almanac app's SR-119 (`consumers/addendum-3.md`,
[#539](https://github.com/teispace/teistro-sdk/issues/539)), written before
the code.

A widget or a Live Activity has a few milliseconds to say today's tithi, and
the search for its ends is most of a drik day's cost. The ends do not depend
on the place or the day asked, only on the sky they are read in, so they can
be found once, elsewhere, and read back.

## 1. What a pack holds

The range's crossings the almanac already keeps for a run of days
(`limb::RangeCrossings`), for one sky, over a long run:

| Stream | Lattice | A century holds about |
|---|---|---|
| the Moon less the Sun | 6°, the karanas and so the tithis | 74,200 |
| the Moon | 13°20′, the nakshatras | 36,100 |
| the Moon and the Sun together | 13°20′, the yogas | 38,800 |
| the Moon | 30°, its signs | 16,000 |
| the Sun | 30°, the sankrantis | 1,200 |
| the Moon less the Sun | 360°, the new moons | 1,240 |

About 166,000 instants a century, 333,000 over 1900 to 2100, from the mean
motions.

**No quantity here ever goes backwards**, so a stream is its first boundary's
number and its instants in order: the boundary of each later one is the next
on the lattice. The middle reading that names a span's member
(`RangeCrossings`' `middles`) is not stored either: it only chooses the
division, and the division is the one its opening boundary begins.

**What it does not hold.** Sunrise and moonrise belong to a place, and the
lunar month's kind and margin to the calendar's own sky; they are computed as
before. Sunrise at a named
place is the sunrise packs' ([`sunrise-packs.md`](sunrise-packs.md), SR-121,
[#540](https://github.com/teispace/teistro-sdk/issues/540)).

## 2. The bits

A day read from a pack is the day computed, **to the bit**, or the pack is
wrong. That holds by the property a range of days already rests on: the
search walks an anchored grid, so a crossing refines to the same bits from
any window that holds it.

An instant is therefore stored whole and not rounded. Over the years 1800 to
2400 every Julian day shares one binary exponent, so its 64 bits read as an
integer are evenly spaced, and successive differences of them are small. Each
stream is written as differences of a fixed order in a variable-length
integer. The order is the one that writes that stream smallest and is stored
with it. *Estimate:* about 2 bytes an instant, 0.65 MB for two centuries.

**A pack belongs to the maths library that made it.** Two platforms' `sin`
can differ in the last bit, and so can their crossings. A pack made on one
and read on another gives the making platform's instants, which differ from
the reader's own by at most the search's tolerance. The gate (§5) holds
bit-identity on the platform that made the pack, and the tolerance elsewhere.

## 3. Which sky

A pack names its sky, and answers for no other. The key is a hash over:

- the provider's identity: name, version, data version, tier and data hashes;
- the frame and the search zodiac: centre, equinox, corrections, ayanamsha,
  its basis;
- the models that complete the frame: precession, nutation, frame bias,
  sidereal time, Delta T, and the override policy.

It is not the settings hash: a profile that changes the durmuhurta reads the
same sky and may read the same pack.

**A topocentric panchanga has no pack**, since its Moon moves with the place;
writing one is refused.

A pack whose key is not the context's is refused when it is loaded, on
`sky`, naming what differs. It is never silently passed over: an app that
ships a pack would otherwise find it unused only by its slowness.

## 4. Into a context

As a zone pack (`zone-packs.md` §4), behind a feature of its own,
`change-packs`, which is over the doors alone: the almanac asks for a pack
either way, and without the feature none can be given.

- `ContextBuilder::change_pack(Arc<ChangePack>)` shares one read pack among
  worker contexts, and refuses it on `change_pack.sky` when the context is
  built. `ChangePack::from_bytes` is the door for a consumer whose own
  transport verified the bytes.
- `sdk.almanac().load_change_pack(pack, signature, key)` verifies an Ed25519
  signature over the exact bytes and then installs it. It needs
  `signed-packs` too, and is the only door at the C boundary and in the
  bindings. It takes no oldest version, as a zone pack's does: every pack of
  a sky holds the instants the SDK would find, so a replayed one only covers
  other years.
- `sdk.almanac().write_change_pack(run)` is the one writer, over the
  context's own sky, and `cargo xtask change-pack` runs it for a profile and
  a span of years.

**A fork and a shared context keep the pack. A context derived under other
settings** keeps it while those settings read its sky, as another sunrise
does, and drops it when they read another, as another ayanamsha does. It is
dropped and not refused there, because the caller asked for settings and not
for a pack; `change_pack()` then answers none.

The bytes are a header, the streams, and a SHA-256 over both. The header
gives the format, the key and its parts, and the run; then for each stream
its count, order and first boundary. A count, an order or a varint that runs
past its stream is refused before anything is allocated for it, instants that
do not increase are refused, and so is anything over 16 MiB. The reader is a
fuzz target.

**The memo asks the pack first.** `Memo::crossings_for` cuts the day's own
window out of the pack by binary search and hands it on as the
`RangeCrossings` every part of the day already reads. **Outside the pack's
run the day is computed**, and a window that straddles its end is computed
whole, never half and half.

**Provenance.** A pack changes no value, so the answer's hash does not move
and the settings hash does not change. `almanac().change_pack()` answers what is
loaded: its run, its key and its hash. (`almanac().changes` is taken: it lists
a range's change points.)

## 5. The gate

- **Bit-identity.** Every day of the run at three places, from the pack and
  computed, is equal as a whole value. One decade runs on every pull request
  and the whole run in the nightly verification.
- **The ends.** The first and last windows a pack answers, the ones just
  outside, and one straddling each end equal the computed day.
- **Refusals.** Another ayanamsha, another provider version, a topocentric
  centre, a changed byte, another key and each malformed stream are refused by
  name, and the context stays as it was.
- **Every language.** The parity gate has the Rust runner write and sign a
  change pack and a sunrise pack; each binding loads both, names them alike,
  refuses one under the other's signature, and reads a day equal to the one it
  computes. The wasm module carries another tier of the ephemeris, so there
  both are refused as another sky's.

## 6. The target

SR-119 asks for a drik day under 0.1 ms and a month's grid under 2 ms on the
M2 Pro, where the grid takes 16.9 ms today.

**A pack alone may not reach that**, because the lunar month and the day's
sunrise are still searched for. The month's new moons are elongation
crossings at 0°, but not the ones the tithis read: the month searches on a
grid sized for one line in the circle, the tithis on one sized for sixty, and
the two refine to different last bits. So the pack holds the new moons as a
stream of their own, found as the month finds them, and the month reads its
span from it. Its kind and margin are still reckoned on the calendar's own
sky.

**Measured, and not yet met.** Timed on one GitHub runner, 1.0.0-rc.18 and
rc.19 in turn, twice (`gh workflow run benchmarks.yml -f packs=true`, run
51456192684, 2026-12-24; `nepali-drik` at Kathmandu over the built-in sky):

| | rc.18 | rc.19 | |
|---|---|---|---|
| A day, computed | 1.43 ms | 0.93 ms | 1.5 times faster |
| A day, both packs | 0.55 ms | 0.18 ms | 3.0 times |
| A 42-day grid, computed | 18.7 ms | 12.7 ms | 1.5 times |
| A 42-day grid, both packs | 11.3 ms | 5.3 ms | 2.1 times |

The M2 Pro took 0.32 ms and 6.7 ms for rc.18 with both packs, 0.6 of the
runner's time. At that rate rc.19 is about 0.11 ms a day and 3.1 ms a grid
there, *estimate*: near the target for a day, half as long again for a grid.

What both packs leave in rc.19, as shares of the time:

| | A day | A grid |
|---|---|---|
| The Moon's rise and set | 37% | 45% |
| The answer's content hash | 29% | 40% |

The rest is each day's own reading of the sky. A Rust build without the
`documents` feature stamps no hash ([`documents-switch.md`](documents-switch.md))
and so has that share back. The Moon's events are the largest part and no pack
holds them: a search's last bits depend on the window it starts from, so they
would be held a day and place at a time, and only for the windows the pack's
own sunrises bound.
