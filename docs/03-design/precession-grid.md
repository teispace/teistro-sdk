# Vondrák's precession on a grid (#541)

Status: `implemented`, 2026-12-21, in `astro::precession`. Issue #541
(SR-120's speed work).

## 1. The cost

A time profile of the scenario's `panchanga-year` section (a year of
almanac days on the built-in series, macOS Time Profiler, 4,325
samples) put 60% of the time in the maths library's sines, cosines and
arctangents. Of that, the long-term precession was the second-largest
caller:

| caller | share of the trigonometry |
|---|---:|
| the completion's carrier and cells (`Carrier::carry`, `correct_cell`, `to_spherical`) | 39% |
| Vondrák's equator pole, obliquity and ecliptic pole (`ltpequ`, `ltpeps`, `ltpecl`) | 28% |
| the equation of the equinoxes' complementary terms (`eect00`) | 18% |

`precession::matrix` and `precession::mean_obliquity_rad` under the
default model summed the series at every instant a search tries: 32
periodic terms and their polynomials, each a sine and a cosine. #527
built the matrix once an instant; a search still tries a new instant
every step.

## 2. The grid

The matrix and the mean obliquity are read at nodes every 16 days from
J2000.0 and interpolated by the cubic through the four nearest nodes,
two either side (Lagrange's, with no rates needed). A node is summed
once a thread and kept direct-mapped by its index: 256 nodes, about
eleven years, 23 KiB. On a node the grid is the series' own value.

**Error.** The series are a cubic, which the interpolating cubic holds
exactly, and periodic terms whose shortest period is 157.87 years
(the equator pole's, 403″). The cubic's remainder in the middle step is
at most h⁴/24 · 9/16 · max|f⁗|; with ω = 2π/157.87 years and h = 16
days that is under 1e-15 rad. The test sweep
`the_precession_grid_holds_the_series_from_1800_to_2400` reads every
element of the matrix and the obliquity every 7.381 days over the data
range: the worst is 6.7e-16 rad, the rounding of a number near one.

`ltp::ltp` and `ltp::ltpeps` stay the exact ports, held to ERFA's test
values; a caller that wants the series calls them.

## 3. Measured

User CPU of five scenario sections, three alternating pairs against
main's build on the maintainer's Mac under heavy load from other work
(load average 174), with both grids (§2 and §5):

| section | before, s | after, s |
|---|---|---|
| `panchanga-year` | 0.82, 0.72, 0.72 | 0.51, 0.55, 0.51 |
| `muhurta` | 0.28, 0.25, 0.25 | 0.24, 0.22, 0.20 |
| `festivals` | 0.08, 0.07, 0.07 | 0.08, 0.07, 0.06 |

A year of days takes about 30% less CPU, a muhurta search about 15%.
The precession grid alone took the year from 1.44 to 1.20 s over ten
sections. The instruction counts are the benchmarks workflow's rows on
the pull request.

## 4. What moves

Values read through Vondrák's precession move in their last bits: the
scenario's `judgement` section, which prints raw float bits, moved by a
few units in the last place; the other ten sections print the same.
No settings hash moves, since no setting changed.

## 5. The equation of the equinoxes' complementary terms

`eect00` was the third-largest caller of the trigonometry: 33 sines and
cosines of the fundamental arguments, summed at every instant a sunrise
search reads the sidereal time through `ee06b` and `gst06b_with`. Those
two already read the nutation grid, not the series (`nutation-grid.md`),
so the sky's sidereal time is not ERFA's to the last bit and the
complementary terms may follow it.

They are read on daily nodes, summed once a thread (1,024 nodes,
16 KiB), and the cubic through the four nearest. The terms are at most
2.64 mas; the fastest, 2F + 3Ω, is 2.02 µas over 13.6 days. The test
sweep `the_complementary_grid_holds_the_series_from_1800_to_2400` reads
them every 0.737 days over the data range: the worst is 3.7e-14 rad,
0.008 µas, against a bound of 0.01 µas; in sidereal time that is
5e-10 seconds. `eect00`, `ee00`, `ee00b` and `gst00b` stay the exact
ports.
