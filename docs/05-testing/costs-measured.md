# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (8 885 526 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `dadc286b7115`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 976 190 | 3 430 932 |
| `chart.found` | 21.9× | 5.69× | 394 032 099 | 19 529 726 |
| `chart.disagreements` | 3.16× | 10.5× | 56 852 553 | 35 918 625 |
| `almanac.days` | 168× | 318× | 3 012 493 985 | 1 090 648 348 |
| `matching.naam` | 0.0183× | 0.0931× | 329 316 | 319 486 |
| `matching.band` | 1.85× | 0.0224× | 33 250 509 | 76 774 |
| `naming.syllables` | 0.0240× | 0.118× | 431 536 | 404 032 |
| `naming.read` | 0.0245× | 0.0873× | 440 935 | 299 594 |
| `naming.check` | 0.0168× | 0.0802× | 301 897 | 275 044 |
| `naming.of` | 0.00400× | 0.0141× | 71 833 | 48 241 |
| `naming.suggest` | 0.0204× | 0.0959× | 366 479 | 329 137 |
| `time.resolve` | 0.00647× | 0.0286× | 116 261 | 98 215 |
| `geo.resolve` | 0.0602× | 0.0186× | 1 082 679 | 63 839 |
| `geo.search` | 0.0621× | 0.0277× | 1 116 864 | 94 875 |
| `geo.reverse` | 0.0708× | 0.0718× | 1 272 301 | 246 430 |
| `geo.names` | 0.0637× | 0.0344× | 1 144 251 | 118 172 |
| `geo.place` | 0.0606× | 0.0214× | 1 089 097 | 73 346 |
| `geo.list` | 0.0640× | 0.0379× | 1 149 762 | 129 912 |
| `time.civil` | 0.00606× | 0.0205× | 108 951 | 70 482 |
| `time.convert` | 0.00165× | 0.00772× | 29 617 | 26 496 |
| `calendar.convert` | 0.00462× | 0.0134× | 83 089 | 46 082 |
| `calendar.add` | 0.00532× | 0.0164× | 95 628 | 56 415 |
| `calendar.between` | 0.00511× | 0.0149× | 91 929 | 50 957 |
| `numerology.profile` | 0.0156× | 0.0778× | 280 216 | 267 002 |
| `almanac.navatara` | 0.0151× | 0.0773× | 270 969 | 265 335 |
| `almanac.aayadi` | 0.0115× | 0.0586× | 206 748 | 201 137 |
| `intl.inWords` | 1.94× | 0.0405× | 34 882 471 | 138 877 |
| `intl.time` | 1.85× | 0.0304× | 33 256 035 | 104 303 |
| `intl.date` | 1.83× | 0.0478× | 32 897 962 | 164 046 |
| `intl.lexicon` | 8.03× | 0.544× | 144 324 636 | 1 867 544 |
| `intl.lookup` | 20.0× | 0.214× | 360 109 151 | 733 748 |
| `intl.dates` | 5.01× | 0.0448× | 90 026 260 | 153 847 |
| `verify.claims` | 95.1× | 81.2× | 1 708 979 370 | 278 734 516 |
| `verify.issue` | 0.193× | 0.996× | 3 476 584 | 3 416 421 |
| `verify.receipt` | 0.271× | 1.36× | 4 879 035 | 4 660 939 |
| `almanac.digest` | 24.6× | 27.1× | 442 707 493 | 93 044 296 |
| `almanac.festival_calendar` | 34.3× | 41.0× | 616 058 621 | 140 659 343 |
| `almanac.changes` | 4.75× | 2.90× | 85 471 997 | 9 937 517 |
| `almanac.cells` | 15.2× | 12.7× | 273 136 109 | 43 595 349 |
| `almanac.anniversaries` | 1421× | 6781× | 25 550 089 885 | 23 264 688 274 |
| `almanac.next` | 150× | 258× | 2 703 223 653 | 883 816 713 |
| `almanac.sentences` | 12.8× | 5.39× | 230 854 261 | 18 509 723 |
| `almanac.publishedReasons` | 30.8× | 36.6× | 553 888 321 | 125 575 902 |
| `almanac.pakshi` | 10.5× | 8.38× | 187 956 734 | 28 750 017 |
| `almanac.sankalpa` | 76.0× | 82.9× | 1 366 275 891 | 284 537 808 |
| `almanac.sankalpaWords` | 76.8× | 80.6× | 1 380 212 875 | 276 596 197 |
| `almanac.ashauch` | 26.4× | 24.9× | 474 896 927 | 85 303 045 |
| `almanac.household` | 32.8× | 52.6× | 588 834 223 | 180 465 609 |
| `almanac.ashauchKin` | 0.00544× | 0.0255× | 97 738 | 87 378 |
| `almanac.ashauchRite` | 0.00342× | 0.0149× | 61 427 | 51 104 |
| `almanac.deathTime` | 93.1× | 174× | 1 673 091 389 | 597 466 955 |
| `almanac.festivalPack` | 0.122× | 0.641× | 2 196 445 | 2 199 996 |
| `almanac.firstYear` | 139× | 205× | 2 500 707 509 | 702 340 066 |
| `chart.rashifal` | 10.4× | 8.54× | 186 080 777 | 29 308 829 |
| `research.study` | 3.02× | 2.89× | 54 343 403 | 9 906 787 |
| `chart.mundane` | 2.73× | 0.888× | 49 070 485 | 3 047 652 |
| `chart.relocated` | 1.05× | 0.840× | 18 945 863 | 2 880 291 |
| `chart.astrocartography` | 1.12× | 1.19× | 20 136 659 | 4 074 994 |
| `almanac.skyView` | 0.655× | 1.22× | 11 776 263 | 4 169 685 |
| `almanac.elect` | 141× | 264× | 2 536 179 147 | 904 181 975 |
| `almanac.observance` | 169× | 387× | 3 029 339 549 | 1 328 655 559 |
| `almanac.people` | 13.2× | 13.1× | 238 096 457 | 44 970 453 |
| `almanac.skyPose` | 0.749× | 1.71× | 13 458 335 | 5 869 691 |
| `calendar.in_era` | 0.00505× | 0.0143× | 90 790 | 49 231 |
| `settings.explain` | 1.01× | 0.693× | 18 219 173 | 2 376 700 |
| `settings.diff` | 0.131× | 0.686× | 2 363 354 | 2 354 638 |
| `almanac.limbAngles` | 0.486× | 0.324× | 8 734 526 | 1 112 145 |
| `frame.positions` | 0.322× | 0.315× | 5 780 530 | 1 079 831 |
| `almanac.blackouts` | 137× | 137× | 2 463 069 169 | 469 691 886 |
| `almanac.occurrences` | 361× | 1240× | 6 482 635 070 | 4 253 681 225 |
| `intl.render` | 0.883× | 0.0505× | 15 878 099 | 173 268 |
| `almanac.disagreements` | 29.6× | 56.5× | 532 818 891 | 193 763 441 |
