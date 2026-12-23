# Sunrises from a pack

Status: `built`, 2026-12-24, in 1.0.0-rc.18. For the almanac app's SR-121
(`consumers/addendum-3.md`,
[#540](https://github.com/teispace/teistro-sdk/issues/540)), written before
the code. The sizes come from ten years at five places on the built-in
ephemeris (§2), before any pack was written.

A change pack ([`change-packs.md`](change-packs.md)) holds what does not
depend on the place. What is left of a drik day's cost is mostly its sunrise
and sunset, which do. An almanac app shows a known list of places, so theirs
can be found once, elsewhere, and read back.

## 1. What a pack holds

For one sky, one horizon and one run of days: a list of places, and for each
place every day's sunrise and sunset.

**A day is the solar model's day.** Every reader of a sunrise in the SDK asks
one question, `SolarModel::day_light(day, place)`: the light of a fixed day,
counted from the place's local mean midnight. The pack holds that answer and
nothing derived from it, so the civil zone, the day's limbs and a zone
database's later release do not touch it.

**A day without a sunrise is held too.** The answer is an arc, a Sun always
up or a Sun never up. Each place carries its exceptions as runs of days; a
place between the polar circles has none and spends one byte saying so.

**A place is its coordinates, not its name.** It is looked up by the exact
bits of its latitude, longitude and altitude. A sunrise moves by four seconds
for each arc minute of longitude, so the nearest place's sunrise is another
place's, and is never given for this one. A place not in the pack is computed.
Names stay with the geo port, which gives the app the same coordinates the
pack was built from.

*Moonrise is not held.* SR-121 does not ask for it, and its convention is a
separate setting (`moonrise-convention.md`).

## 2. The bits

A day read from a pack is the day computed, to the bit, on the platform that
made it, and within the search's tolerance elsewhere: the change packs' rule
(§2 there), for the same reason.

The rule has a premise here: **a day's sunrise must not depend on which days
were asked with it**, since a pack is written from a range and read by a day.
A range solves its days in lockstep and a single day alone, both from the
day's own midnight. Measured: of 522 single days at each of Kathmandu,
Singapore, London, Sydney and Tromso, none differs from the same day in its
range by a bit. The pack's first test keeps it so.

Instants are written as change packs write theirs, as differences of the
order that is smallest. A sunrise is a smooth yearly curve plus the search's
last bits, and those bits are few: away from the poles they scatter by 3 to 6
units in the last place, about a fifth of a millisecond. Bytes an instant,
over 2026 to 2035:

| Order of difference | 1 | 2 | 3 | 4 |
|---|---|---|---|---|
| Singapore | 5.00 | 2.67 | 1.93 | 1.00 |
| Kathmandu | 5.00 | 2.64 | 1.94 | 1.01 |
| Sydney | 5.00 | 2.66 | 1.94 | 1.02 |
| London | 5.00 | 2.68 | 1.96 | 1.20 |
| Tromso, on the 2,472 days it has an arc | 5.01 | 2.97 | 2.42 | 1.98 |

Holding the day's length in place of its sunset saves nothing at the fourth
order. A place and year in Nepal is therefore about 740 bytes:

| Pack | Places | A year | Ten years |
|---|---|---|---|
| Nepal's local levels | 753 | 0.56 MB | 5.6 MB |
| World cities, for each thousand | 1,000 | 0.75 to 0.9 MB | 7.5 to 9 MB |

These are worked out from the bytes an instant. Another engine's search may
leave other last bits, so its packs are measured with it. Two things follow:

- **A pack is cut by place as well as by years.** The writer takes a list, so
  an app ships its default places and fetches a district's or a country's
  pack when it is chosen.
- **There is one form, and it is exact.** A form rounded to a second would no
  longer be the computed day, and at a byte an instant it has nearly nothing
  left to save.

## 3. Which sky and which horizon

The key is a hash over what a sunrise reads:

- the provider's identity, and the models that complete its frame, as a
  change pack's key has them;
- the horizon: the disc's point, the refraction, the altitude and the
  horizon model;
- whether the provider defines the sunrise itself.

It leaves out the ayanamsha, which moves no sunrise, so profiles that differ
only in ayanamsha share a pack. That makes it a different key from the change
pack's over the same context, and the two packs are loaded separately.

**The reference's sunrise is a setting, not a property of packs.** SR-121
asks for the refracted upper limb, `UPPER_LIMB_REFRACTION`. The Nepal
profiles read `CENTRE_REFRACTION`, which is Nepal's print to a median 0.4
minutes ([`sunrise-convention.md`](sunrise-convention.md) §3). A pack is
built for the context that will read it, and one built for the other
convention is refused on `sky`. Nepal's local levels under `nepali-drik`
are therefore written with the centre, and an app that overrides
`day.sunrise` writes its own.

**A terrain horizon has no pack.** It is the caller's own profile of the hills
around one place, asked of its own search
([`terrain-horizon.md`](terrain-horizon.md)), and never a context's sunrise.

## 4. Into a context

As change packs, name for name: a feature `sunrise-packs` over the doors
alone, `ContextBuilder::sunrise_pack`, and on `sdk.almanac()`
`write_sunrise_pack(places, from, to)`, `load_sunrise_pack(pack, signature, key)`
and `sunrise_pack()`. A fork keeps it, and a derived context keeps it while
its own key matches.

The pack is read in one place: a solar model that wraps the context's own,
answers `day_light` and `day_lights` from the pack where it holds the place
and the day, and passes everything else through. The almanac, the calendars
and the muhurta searches then need no change.

The header, the hash, the signature and the refusals are the change pack's.
The code they share (the integer coding, the bounded reader, the sealed body)
moves to one module both packs use, rather than being written twice.

**A place is unpacked when it is first asked for.** A country's sunrises
kept unpacked would be held for the one place shown. Every place is still
read once when the pack is, and let go: a malformed place is then refused by
name with the pack, and no later answer has an error of the pack's to give.

**Who defined the sunrise.** A provider may refuse the convention, which a
model learns only by asking it. The pack keeps what the writer's model
learned, and a day read from the pack answers with that, so the provenance is
the computed one's.

## 5. The builder

`cargo xtask sunrise-pack` takes a file of places and a span of years, over
the built-in ephemeris. **The packs an app ships are built with its own
engine**, by calling `write_sunrise_pack` in its own build, since a pack is of
one sky: the SDK names no engine, and holds no engine's pack.

The list of places comes from the geo port's `list`, below a country and of
one level. A place whose coordinates move in later geo data is computed until
the pack is rebuilt, so the pack needs no word of the geo data's version: a
stale one is slower and never wrong.

A budget of 1,024 bytes a place and year in Nepal is held by the façade's own
test (`crates/sdk/tests/sunrise_pack.rs`), over the 740 worked out in §2.

## 6. The gate

- **Bit-identity.** Each day of a run at a tropical, a mid-latitude and a
  polar place is the same light from the pack and computed; and
  `almanac.days` over a year is equal as a whole value.
- **The premise of §2.** A day alone and the same day in a range agree.
- **Near misses.** A place one bit away in any coordinate, and the days either
  side of the run, are computed.
- **Refusals.** Another horizon, another provider version, a changed byte,
  another key and each malformed place are refused by name.
- **The reader is a fuzz target**, as the change pack's is.

## 7. The order of the work

1. Measure: the premise of §2, and the bytes a place and year takes (done,
   2026-12-23).
2. The shared module, then the pack and the wrapping model.
3. The doors in Rust, the tool, and the fuzz target.
4. The C boundary and the bindings, together with the change pack's, held by
   the parity gate (`change-packs.md` §5).
