# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (8 888 833 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `69ccd4d9f2a7`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 796 089 | 3 244 164 |
| `chart.found` | 21.9× | 5.92× | 388 970 538 | 19 196 530 |
| `chart.disagreements` | 3.17× | 11.0× | 56 478 534 | 35 539 215 |
| `almanac.days` | 120× | 109× | 2 135 213 715 | 354 274 031 |
| `matching.naam` | 0.0186× | 0.0992× | 331 861 | 321 683 |
| `matching.band` | 1.87× | 0.0235× | 33 248 586 | 76 312 |
| `naming.syllables` | 0.0244× | 0.125× | 433 450 | 406 235 |
| `naming.read` | 0.0248× | 0.0928× | 442 160 | 301 202 |
| `naming.check` | 0.0171× | 0.0852× | 303 706 | 276 521 |
| `naming.of` | 0.00407× | 0.0150× | 72 424 | 48 746 |
| `naming.suggest` | 0.0207× | 0.102× | 367 979 | 330 257 |
| `time.resolve` | 0.00658× | 0.0303× | 117 106 | 98 257 |
| `geo.resolve` | 0.0609× | 0.0197× | 1 083 267 | 63 858 |
| `geo.search` | 0.0628× | 0.0294× | 1 117 761 | 95 301 |
| `geo.reverse` | 0.0716× | 0.0764× | 1 274 110 | 247 975 |
| `geo.names` | 0.0644× | 0.0365× | 1 145 780 | 118 308 |
| `geo.place` | 0.0612× | 0.0228× | 1 089 124 | 74 103 |
| `geo.list` | 0.0647× | 0.0401× | 1 151 664 | 129 929 |
| `time.civil` | 0.00618× | 0.0218× | 109 910 | 70 796 |
| `time.convert` | 0.00169× | 0.00815× | 30 138 | 26 455 |
| `calendar.convert` | 0.00474× | 0.0142× | 84 327 | 46 065 |
| `calendar.add` | 0.00540× | 0.0174× | 96 144 | 56 367 |
| `calendar.between` | 0.00521× | 0.0157× | 92 662 | 50 839 |
| `numerology.profile` | 0.0159× | 0.0825× | 282 540 | 267 802 |
| `almanac.navatara` | 0.0154× | 0.0822× | 273 889 | 266 578 |
| `almanac.aayadi` | 0.0117× | 0.0625× | 208 547 | 202 689 |
| `intl.inWords` | 1.96× | 0.0430× | 34 880 043 | 139 477 |
| `intl.time` | 1.87× | 0.0321× | 33 253 936 | 104 142 |
| `intl.date` | 1.85× | 0.0507× | 32 897 239 | 164 336 |
| `intl.lexicon` | 8.11× | 0.577× | 144 349 009 | 1 871 508 |
| `intl.lookup` | 20.2× | 0.226× | 360 048 166 | 734 094 |
| `intl.dates` | 5.06× | 0.0471× | 90 026 272 | 152 938 |
| `verify.claims` | 72.8× | 12.7× | 1 295 602 871 | 41 124 235 |
| `verify.issue` | 0.196× | 1.05× | 3 482 321 | 3 420 928 |
| `verify.receipt` | 0.274× | 1.44× | 4 879 786 | 4 663 075 |
| `almanac.digest` | 19.3× | 23.9× | 344 323 969 | 77 682 807 |
| `almanac.festival_calendar` | 26.3× | 36.9× | 468 691 827 | 119 609 745 |
| `almanac.changes` | 3.93× | 2.73× | 69 968 465 | 8 847 548 |
| `almanac.cells` | 11.3× | 12.0× | 201 269 936 | 38 790 235 |
| `almanac.anniversaries` | 974× | 2401× | 17 326 363 982 | 7 788 499 932 |
| `almanac.next` | 114× | 229× | 2 029 628 895 | 742 253 849 |
| `almanac.sentences` | 10.2× | 5.38× | 181 887 979 | 17 467 044 |
| `almanac.publishedReasons` | 24.2× | 34.9× | 431 173 982 | 113 240 851 |
| `almanac.pakshi` | 8.41× | 8.44× | 149 617 665 | 27 368 921 |
| `almanac.sankalpa` | 52.8× | 12.1× | 939 397 411 | 39 236 207 |
| `almanac.sankalpaWords` | 54.3× | 12.0× | 967 009 547 | 39 036 274 |
| `almanac.ashauch` | 19.9× | 23.3× | 355 023 548 | 75 654 387 |
| `almanac.household` | 25.2× | 49.4× | 448 774 840 | 160 186 400 |
| `almanac.ashauchKin` | 0.00554× | 0.0269× | 98 548 | 87 364 |
| `almanac.ashauchRite` | 0.00351× | 0.0156× | 62 479 | 50 683 |
| `almanac.deathTime` | 55.0× | 23.5× | 978 631 027 | 76 224 701 |
| `almanac.festivalPack` | 0.124× | 0.679× | 2 199 329 | 2 202 675 |
| `almanac.firstYear` | 106× | 192× | 1 879 888 193 | 622 647 889 |
| `chart.rashifal` | 7.88× | 8.71× | 140 284 401 | 28 261 711 |
| `research.study` | 3.02× | 2.88× | 53 778 417 | 9 348 089 |
| `chart.mundane` | 2.75× | 0.880× | 48 869 224 | 2 856 080 |
| `chart.relocated` | 1.05× | 0.829× | 18 759 364 | 2 688 903 |
| `chart.astrocartography` | 1.12× | 1.19× | 19 941 524 | 3 874 637 |
| `almanac.skyView` | 0.662× | 1.28× | 11 779 919 | 4 166 400 |
| `almanac.elect` | 109× | 244× | 1 941 190 625 | 791 528 205 |
| `almanac.observance` | 132× | 351× | 2 340 678 756 | 1 137 800 883 |
| `almanac.people` | 10.7× | 13.5× | 190 722 283 | 43 637 982 |
| `almanac.skyPose` | 0.757× | 1.81× | 13 464 600 | 5 868 958 |
| `calendar.in_era` | 0.00514× | 0.0152× | 91 546 | 49 433 |
| `settings.explain` | 1.02× | 0.735× | 18 224 504 | 2 383 141 |
| `settings.diff` | 0.133× | 0.726× | 2 364 164 | 2 355 799 |
| `almanac.limbAngles` | 0.489× | 0.331× | 8 706 032 | 1 075 424 |
| `frame.positions` | 0.325× | 0.333× | 5 780 363 | 1 080 564 |
| `almanac.blackouts` | 90.3× | 12.8× | 1 606 453 027 | 41 447 587 |
| `almanac.occurrences` | 272× | 505× | 4 842 619 303 | 1 639 787 875 |
| `intl.render` | 0.892× | 0.0535× | 15 877 629 | 173 632 |
| `almanac.disagreements` | 23.2× | 50.0× | 413 437 413 | 162 300 908 |
