# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (8 828 279 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `c74e6754b525`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 18 246 383 | 3 377 837 |
| `chart.found` | 21.5× | 5.99× | 392 586 078 | 20 225 791 |
| `chart.disagreements` | 3.14× | 10.6× | 57 240 653 | 35 668 642 |
| `almanac.days` | 179× | 366× | 3 266 816 280 | 1 237 492 086 |
| `matching.naam` | 0.0180× | 0.0944× | 327 608 | 318 793 |
| `matching.band` | 1.81× | 0.0226× | 33 094 674 | 76 335 |
| `naming.syllables` | 0.0237× | 0.120× | 431 607 | 404 147 |
| `naming.read` | 0.0241× | 0.0888× | 439 033 | 299 882 |
| `naming.check` | 0.0165× | 0.0808× | 300 987 | 273 016 |
| `naming.of` | 0.00385× | 0.0142× | 70 202 | 47 935 |
| `naming.suggest` | 0.0200× | 0.0982× | 364 478 | 331 683 |
| `time.resolve` | 0.00624× | 0.0289× | 113 859 | 97 570 |
| `geo.resolve` | 0.0590× | 0.0185× | 1 077 134 | 62 490 |
| `geo.search` | 0.0608× | 0.0281× | 1 108 605 | 94 901 |
| `geo.reverse` | 0.0679× | 0.0726× | 1 239 460 | 245 299 |
| `geo.names` | 0.0615× | 0.0356× | 1 122 840 | 120 365 |
| `geo.place` | 0.0593× | 0.0215× | 1 082 598 | 72 584 |
| `geo.list` | 0.0627× | 0.0391× | 1 144 215 | 132 157 |
| `time.civil` | 0.00596× | 0.0212× | 108 789 | 71 496 |
| `time.convert` | 0.00152× | 0.00780× | 27 716 | 26 359 |
| `calendar.convert` | 0.00458× | 0.0134× | 83 554 | 45 147 |
| `calendar.add` | 0.00516× | 0.0164× | 94 238 | 55 510 |
| `calendar.between` | 0.00498× | 0.0148× | 90 905 | 49 938 |
| `numerology.profile` | 0.0153× | 0.0794× | 279 001 | 268 067 |
| `almanac.navatara` | 0.0148× | 0.0789× | 270 056 | 266 458 |
| `almanac.aayadi` | 0.0112× | 0.0596× | 205 234 | 201 270 |
| `intl.inWords` | 1.90× | 0.0413× | 34 725 992 | 139 420 |
| `intl.time` | 1.81× | 0.0308× | 33 098 106 | 104 138 |
| `intl.date` | 1.79× | 0.0486× | 32 734 740 | 164 068 |
| `intl.lexicon` | 7.92× | 0.552× | 144 551 127 | 1 864 316 |
| `intl.lookup` | 19.7× | 0.217× | 360 129 123 | 734 059 |
| `intl.dates` | 4.91× | 0.0453× | 89 631 587 | 153 029 |
| `verify.claims` | 93.4× | 84.6× | 1 704 633 688 | 285 717 931 |
| `verify.issue` | 0.189× | 1.00× | 3 443 069 | 3 389 186 |
| `verify.receipt` | 0.268× | 1.38× | 4 892 351 | 4 672 364 |
| `almanac.digest` | 25.2× | 31.5× | 459 318 230 | 106 422 264 |
| `almanac.festival_calendar` | 36.0× | 53.2× | 657 006 222 | 179 811 990 |
| `almanac.changes` | 4.84× | 3.09× | 88 371 329 | 10 442 079 |
| `almanac.cells` | 15.7× | 15.8× | 287 278 104 | 53 370 942 |
| `almanac.anniversaries` | 1588× | 7903× | 28 978 564 481 | 26 694 393 833 |
| `almanac.next` | 168× | 374× | 3 061 425 768 | 1 261 818 529 |
| `almanac.sentences` | 12.8× | 5.80× | 233 762 694 | 19 583 491 |
| `almanac.publishedReasons` | 33.0× | 51.5× | 602 636 506 | 173 878 181 |
| `almanac.pakshi` | 10.6× | 9.31× | 194 021 919 | 31 457 209 |
| `almanac.sankalpa` | 74.6× | 86.4× | 1 362 083 554 | 291 912 843 |
| `almanac.sankalpaWords` | 75.4× | 84.0× | 1 375 860 253 | 283 662 949 |
| `almanac.ashauch` | 27.8× | 34.7× | 507 986 621 | 117 264 403 |
| `almanac.household` | 36.1× | 73.3× | 658 765 208 | 247 630 969 |
| `almanac.ashauchKin` | 0.00525× | 0.0255× | 95 713 | 86 111 |
| `almanac.ashauchRite` | 0.00330× | 0.0149× | 60 290 | 50 199 |
| `almanac.deathTime` | 91.8× | 180× | 1 674 936 187 | 608 581 617 |
| `almanac.festivalPack` | 0.122× | 0.652× | 2 224 488 | 2 202 666 |
| `almanac.firstYear` | 157× | 319× | 2 856 120 965 | 1 076 551 114 |
| `chart.rashifal` | 9.77× | 8.85× | 178 339 428 | 29 880 939 |
| `research.study` | 3.03× | 2.93× | 55 251 844 | 9 897 219 |
| `chart.mundane` | 2.70× | 0.902× | 49 267 286 | 3 047 344 |
| `chart.relocated` | 1.05× | 0.855× | 19 194 404 | 2 889 434 |
| `chart.astrocartography` | 1.12× | 1.21× | 20 386 094 | 4 083 947 |
| `almanac.skyView` | 0.643× | 1.23× | 11 730 079 | 4 167 347 |
| `almanac.elect` | 280× | 464× | 5 112 410 961 | 1 567 158 641 |
| `almanac.observance` | 204× | 605× | 3 724 302 283 | 2 042 264 579 |
| `almanac.people` | 12.9× | 13.7× | 234 938 495 | 46 390 326 |
| `almanac.skyPose` | 0.735× | 1.73× | 13 409 352 | 5 848 604 |
| `calendar.in_era` | 0.00488× | 0.0148× | 89 003 | 49 965 |
| `settings.explain` | 0.966× | 0.594× | 17 630 690 | 2 007 299 |
| `settings.diff` | 0.128× | 0.688× | 2 331 751 | 2 323 274 |
| `almanac.limbAngles` | 0.476× | 0.323× | 8 680 572 | 1 091 220 |
| `almanac.blackouts` | 135× | 144× | 2 458 013 603 | 485 646 265 |
| `almanac.occurrences` | 410× | 1568× | 7 484 252 066 | 5 294 856 816 |
| `intl.render` | 0.867× | 0.0513× | 15 812 050 | 173 308 |
| `almanac.disagreements` | 30.7× | 63.9× | 560 914 356 | 215 773 410 |
