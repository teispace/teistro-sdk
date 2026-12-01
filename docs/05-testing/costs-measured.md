# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (8 878 571 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `e6d62d7a9b8b`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 975 035 | 3 428 834 |
| `chart.found` | 21.9× | 5.74× | 394 036 705 | 19 692 987 |
| `chart.disagreements` | 3.16× | 10.5× | 56 864 867 | 35 931 417 |
| `almanac.days` | 176× | 328× | 3 155 970 565 | 1 124 203 334 |
| `matching.naam` | 0.0183× | 0.0931× | 329 815 | 319 326 |
| `matching.band` | 1.85× | 0.0222× | 33 246 538 | 75 993 |
| `naming.syllables` | 0.0240× | 0.118× | 431 928 | 404 046 |
| `naming.read` | 0.0245× | 0.0872× | 441 100 | 299 055 |
| `naming.check` | 0.0168× | 0.0804× | 301 667 | 275 748 |
| `naming.of` | 0.00403× | 0.0141× | 72 485 | 48 177 |
| `naming.suggest` | 0.0204× | 0.0960× | 366 705 | 329 026 |
| `time.resolve` | 0.00649× | 0.0286× | 116 582 | 98 193 |
| `geo.resolve` | 0.0603× | 0.0184× | 1 083 266 | 63 175 |
| `geo.search` | 0.0622× | 0.0275× | 1 117 708 | 94 249 |
| `geo.reverse` | 0.0708× | 0.0717× | 1 273 481 | 245 680 |
| `geo.names` | 0.0637× | 0.0345× | 1 145 084 | 118 327 |
| `geo.place` | 0.0606× | 0.0215× | 1 088 615 | 73 704 |
| `geo.list` | 0.0640× | 0.0375× | 1 150 992 | 128 527 |
| `time.civil` | 0.00609× | 0.0205× | 109 493 | 70 271 |
| `time.convert` | 0.00168× | 0.00763× | 30 186 | 26 160 |
| `calendar.convert` | 0.00465× | 0.0134× | 83 641 | 46 016 |
| `calendar.add` | 0.00534× | 0.0163× | 96 062 | 55 721 |
| `calendar.between` | 0.00514× | 0.0148× | 92 406 | 50 884 |
| `numerology.profile` | 0.0156× | 0.0778× | 280 689 | 266 668 |
| `almanac.navatara` | 0.0151× | 0.0774× | 271 567 | 265 303 |
| `almanac.aayadi` | 0.0115× | 0.0587× | 207 060 | 201 332 |
| `intl.inWords` | 1.94× | 0.0405× | 34 878 362 | 138 779 |
| `intl.time` | 1.85× | 0.0305× | 33 251 791 | 104 482 |
| `intl.date` | 1.83× | 0.0478× | 32 895 195 | 163 755 |
| `intl.lexicon` | 8.03× | 0.545× | 144 322 717 | 1 868 302 |
| `intl.lookup` | 20.0× | 0.214× | 360 055 455 | 734 461 |
| `intl.dates` | 5.01× | 0.0445× | 90 021 344 | 152 450 |
| `verify.claims` | 95.0× | 82.3× | 1 706 850 315 | 282 258 843 |
| `verify.issue` | 0.193× | 0.996× | 3 477 092 | 3 416 820 |
| `verify.receipt` | 0.271× | 1.36× | 4 878 244 | 4 663 461 |
| `almanac.digest` | 24.6× | 27.2× | 442 810 241 | 93 238 287 |
| `almanac.festival_calendar` | 34.3× | 41.1× | 616 236 358 | 140 929 497 |
| `almanac.changes` | 4.76× | 2.90× | 85 484 940 | 9 952 570 |
| `almanac.cells` | 15.2× | 12.7× | 273 194 447 | 43 654 324 |
| `almanac.anniversaries` | 1683× | 8158× | 30 258 931 420 | 27 973 595 012 |
| `almanac.next` | 150× | 263× | 2 704 661 502 | 901 559 493 |
| `almanac.sentences` | 12.8× | 5.41× | 230 867 296 | 18 533 392 |
| `almanac.publishedReasons` | 30.8× | 36.7× | 554 067 925 | 125 769 507 |
| `almanac.pakshi` | 10.5× | 8.39× | 187 974 292 | 28 771 143 |
| `almanac.sankalpa` | 75.9× | 84.0× | 1 364 247 082 | 288 185 429 |
| `almanac.sankalpaWords` | 76.7× | 81.7× | 1 378 189 049 | 280 224 749 |
| `almanac.ashauch` | 26.4× | 24.9× | 475 027 230 | 85 441 423 |
| `almanac.household` | 32.8× | 52.7× | 589 115 241 | 180 754 858 |
| `almanac.ashauchKin` | 0.00545× | 0.0255× | 97 960 | 87 267 |
| `almanac.ashauchRite` | 0.00345× | 0.0148× | 61 929 | 50 875 |
| `almanac.deathTime` | 93.1× | 176× | 1 674 346 538 | 604 481 813 |
| `almanac.festivalPack` | 0.122× | 0.642× | 2 197 140 | 2 199 952 |
| `almanac.firstYear` | 139× | 210× | 2 502 079 545 | 719 363 126 |
| `chart.rashifal` | 9.76× | 8.56× | 175 354 379 | 29 355 659 |
| `research.study` | 3.02× | 2.89× | 54 344 536 | 9 910 043 |
| `chart.mundane` | 2.73× | 0.889× | 49 071 362 | 3 048 586 |
| `chart.relocated` | 1.05× | 0.840× | 18 946 004 | 2 880 021 |
| `chart.astrocartography` | 1.12× | 1.19× | 20 136 419 | 4 074 257 |
| `almanac.skyView` | 0.655× | 1.22× | 11 775 897 | 4 170 279 |
| `almanac.elect` | 246× | 271× | 4 424 187 469 | 928 544 613 |
| `almanac.observance` | 221× | 666× | 3 972 637 864 | 2 285 015 812 |
| `almanac.people` | 12.9× | 13.1× | 231 575 426 | 45 012 678 |
| `almanac.skyPose` | 0.749× | 1.71× | 13 458 514 | 5 869 447 |
| `calendar.in_era` | 0.00507× | 0.0143× | 91 130 | 48 933 |
| `settings.explain` | 1.01× | 0.694× | 18 222 511 | 2 379 103 |
| `settings.diff` | 0.132× | 0.687× | 2 364 263 | 2 356 236 |
| `almanac.limbAngles` | 0.486× | 0.324× | 8 735 619 | 1 112 497 |
| `frame.positions` | 0.322× | 0.315× | 5 780 364 | 1 080 453 |
| `almanac.blackouts` | 139× | 152× | 2 491 156 656 | 519 809 527 |
| `almanac.occurrences` | 439× | 1660× | 7 886 200 794 | 5 692 811 624 |
| `intl.render` | 0.883× | 0.0505× | 15 878 178 | 173 121 |
| `almanac.disagreements` | 29.7× | 56.6× | 533 125 393 | 194 159 478 |
