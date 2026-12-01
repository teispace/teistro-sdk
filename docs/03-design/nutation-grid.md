# Nutation on a grid (SR-120)

Status: `implemented`, 2026-12-01, in `astro::iau::nutation`. Consumer brief addendum 8, SR-120.

## 1. The cost

IAU 2000B is 77 sines and cosines a sum. The sky asks it at every
instant a search tries: the obliquity of an apparent place, the true
ayanamsha a sidereal place is read less, the Earth's orientation, the
equation of the equinoxes. A per-instant memo (`nut00b_and_rate`, 1024
slots a thread) catches repeats of one instant, but a limb or sunrise
search tries new instants every step, so the series stayed the largest
self cost of the panchanga scenario under callgrind (the consumer
measured 40% of a month's cells).

## 2. The grid

`nutation(date1, date2)` reads the series at nodes every 12 hours from
J2000.0 and interpolates between the two nodes either side with a cubic
Hermite, using the series' own term-by-term rates at each node (both
nutations' rates are summed with the values). A node is summed once a
thread and kept direct-mapped by its index (2048 nodes, 1024 days, about
96 KiB, sized to a year's sweeps and their lookahead: at 512 nodes a
year's almanac cost 7.7% more instructions than the series alone), so a month's sweeps, which revisit the same sixty nodes, sum each
once and every instant between is a few multiplications.

**Error.** The Hermite remainder is at most h⁴/384 · max|f⁗|. The
fortnightly term (0.227″ over 13.66 days) gives 0.0017 mas at h = ½ day;
the 9.13-day and 5.64-day terms less. The test sweep
`the_nutation_grid_holds_the_series_from_1800_to_2400` holds both
nutations to 0.01 mas and the longitude rate to 1e-11 rad a day over the
data range, against the brief's acceptance of 0.1 mas.

**Measured.** The scenario's `panchanga` section under callgrind
(`gates/jobs/cg-panchanga.sh`, same machine and build): 29,822,167
instructions on the series, 14,730,954 on the grid, 49% of the work, a
2.0× speed-up of the almanac's sky.

## 3. What reads it

Every sky the SDK computes: `sky::obliquity_parts` (the obliquity record
every apparent place and sidereal time read), the true ayanamsha basis
and its rate, the star places,
`ee06b` (apparent sidereal time), the completion's nutation step, the
chart's mean planets, and the ephemeris kit's comparisons, so one instant
is read with one nutation everywhere.

`nut00b`, `ee00b` and `gst00b` stay the exact ports of ERFA, held to
ERFA's test values; a caller that wants the series itself calls them.
`sky::earth_at` keeps the series too: the Earth's state is fitted by its
own two-day Chebyshev segments (`earth_at_fitted`), which already make it
cheap, and the grid's seams every twelve hours would cost that fit its
1e-11.

The grid's rate (the cubic's slope) is within 2e-10 rad a day of the
series' derivative, two parts in ten thousand of the fortnightly term's
rate; the true ayanamsha's rate reads it.

## 4. What moves

Every apparent or true-basis value by under 0.01 mas (under 3e-9°, the
last digits of a printed degree). Goldens printed to full precision move
once; no settings hash moves, since no setting changed.
