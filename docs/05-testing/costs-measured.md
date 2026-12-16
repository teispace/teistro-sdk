# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (8 876 585 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `3288efc9f006`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 758 588 | 3 122 213 |
| `chart.found` | 21.8× | 5.69× | 387 582 528 | 17 751 757 |
| `chart.disagreements` | 3.18× | 11.4× | 56 515 959 | 35 509 394 |
| `almanac.days` | 120× | 113× | 2 134 530 097 | 353 185 971 |
| `matching.naam` | 0.0149× | 0.0814× | 264 343 | 254 234 |
| `matching.band` | 1.87× | 0.0228× | 33 240 915 | 71 312 |
| `naming.syllables` | 0.0203× | 0.106× | 359 792 | 330 848 |
| `naming.read` | 0.0218× | 0.0789× | 387 982 | 246 417 |
| `naming.check` | 0.0142× | 0.0717× | 251 441 | 223 727 |
| `naming.of` | 0.00374× | 0.0130× | 66 449 | 40 717 |
| `naming.suggest` | 0.0187× | 0.0970× | 332 447 | 302 972 |
| `time.resolve` | 0.00577× | 0.0279× | 102 486 | 87 038 |
| `geo.resolve` | 0.0604× | 0.0163× | 1 073 305 | 50 955 |
| `geo.search` | 0.0622× | 0.0261× | 1 105 379 | 81 544 |
| `geo.reverse` | 0.0692× | 0.0642× | 1 228 956 | 200 590 |
| `geo.names` | 0.0635× | 0.0319× | 1 127 924 | 99 627 |
| `geo.place` | 0.0607× | 0.0195× | 1 078 145 | 60 972 |
| `geo.list` | 0.0635× | 0.0342× | 1 128 475 | 106 896 |
| `time.civil` | 0.00549× | 0.0183× | 97 509 | 57 054 |
| `time.convert` | 0.00152× | 0.00671× | 26 912 | 20 938 |
| `calendar.convert` | 0.00444× | 0.0119× | 78 859 | 37 303 |
| `calendar.add` | 0.00493× | 0.0154× | 87 557 | 48 085 |
| `calendar.between` | 0.00506× | 0.0153× | 89 792 | 47 887 |
| `numerology.profile` | 0.0130× | 0.0684× | 230 115 | 213 639 |
| `almanac.navatara` | 0.0118× | 0.0641× | 209 905 | 200 237 |
| `almanac.aayadi` | 0.00924× | 0.0504× | 164 128 | 157 206 |
| `intl.inWords` | 1.96× | 0.0425× | 34 868 458 | 132 829 |
| `intl.time` | 1.87× | 0.0302× | 33 241 579 | 94 304 |
| `intl.date` | 1.85× | 0.0486× | 32 874 789 | 151 883 |
| `intl.lexicon` | 8.12× | 0.540× | 144 250 600 | 1 687 185 |
| `intl.lookup` | 20.3× | 0.229× | 360 053 360 | 715 476 |
| `intl.dates` | 5.07× | 0.0448× | 90 013 097 | 139 743 |
| `verify.claims` | 73.0× | 13.2× | 1 296 156 352 | 41 296 450 |
| `verify.issue` | 0.187× | 1.05× | 3 324 467 | 3 271 661 |
| `verify.receipt` | 0.268× | 1.49× | 4 757 272 | 4 660 855 |
| `almanac.digest` | 19.4× | 25.0× | 344 928 482 | 78 100 203 |
| `almanac.festival_calendar` | 26.4× | 38.5× | 469 610 767 | 120 294 356 |
| `almanac.changes` | 3.96× | 2.90× | 70 270 765 | 9 053 028 |
| `almanac.cells` | 11.3× | 12.3× | 201 051 234 | 38 488 429 |
| `almanac.anniversaries` | 979× | 2514× | 17 388 681 733 | 7 848 165 967 |
| `almanac.next` | 115× | 241× | 2 041 056 682 | 753 108 067 |
| `almanac.sentences` | 10.2× | 5.59× | 181 952 515 | 17 439 386 |
| `almanac.publishedReasons` | 24.5× | 37.1× | 434 213 930 | 115 927 801 |
| `almanac.pakshi` | 8.40× | 8.60× | 149 230 485 | 26 858 953 |
| `almanac.sankalpa` | 52.9× | 12.6× | 939 986 026 | 39 386 552 |
| `almanac.sankalpaWords` | 54.5× | 12.6× | 967 488 079 | 39 274 614 |
| `almanac.ashauch` | 20.0× | 24.4× | 355 733 436 | 76 182 193 |
| `almanac.household` | 25.3× | 51.7× | 450 130 537 | 161 332 685 |
| `almanac.ashauchKin` | 0.00520× | 0.0262× | 92 358 | 81 905 |
| `almanac.ashauchRite` | 0.00335× | 0.0150× | 59 569 | 46 954 |
| `almanac.deathTime` | 55.2× | 24.5× | 979 389 534 | 76 616 137 |
| `almanac.festivalPack` | 0.119× | 0.666× | 2 107 473 | 2 079 300 |
| `almanac.firstYear` | 106× | 203× | 1 890 424 979 | 632 459 127 |
| `chart.rashifal` | 7.89× | 8.89× | 140 042 107 | 27 761 263 |
| `research.study` | 3.03× | 3.04× | 53 890 851 | 9 476 986 |
| `chart.mundane` | 2.76× | 0.917× | 48 957 543 | 2 863 553 |
| `chart.relocated` | 1.06× | 0.858× | 18 829 897 | 2 680 052 |
| `chart.astrocartography` | 1.12× | 1.21× | 19 920 814 | 3 774 646 |
| `almanac.skyView` | 0.662× | 1.30× | 11 757 347 | 4 074 455 |
| `almanac.elect` | 110× | 258× | 1 955 316 996 | 805 536 929 |
| `almanac.observance` | 133× | 369× | 2 355 911 903 | 1 152 510 623 |
| `almanac.people` | 10.8× | 14.1× | 191 188 386 | 43 903 615 |
| `almanac.skyPose` | 0.753× | 1.83× | 13 367 507 | 5 703 189 |
| `calendar.in_era` | 0.00467× | 0.0134× | 82 973 | 41 906 |
| `settings.explain` | 1.02× | 0.702× | 18 034 686 | 2 193 336 |
| `settings.diff` | 0.133× | 0.751× | 2 362 711 | 2 345 835 |
| `almanac.limbAngles` | 0.495× | 0.345× | 8 786 420 | 1 076 480 |
| `frame.positions` | 0.325× | 0.337× | 5 774 016 | 1 051 606 |
| `almanac.blackouts` | 90.5× | 13.5× | 1 607 306 764 | 42 178 610 |
| `almanac.occurrences` | 274× | 529× | 4 857 288 222 | 1 651 439 651 |
| `intl.render` | 0.893× | 0.0533× | 15 867 196 | 166 381 |
| `almanac.disagreements` | 23.3× | 52.3× | 414 598 729 | 163 338 184 |
