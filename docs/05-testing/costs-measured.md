# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (9 016 500 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `d86fc6e194f3`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 757 522 | 3 126 089 |
| `chart.found` | 21.8× | 5.69× | 387 623 860 | 17 785 197 |
| `chart.disagreements` | 3.19× | 11.3× | 56 611 959 | 35 461 252 |
| `almanac.days` | 120× | 113× | 2 134 011 398 | 353 419 539 |
| `matching.naam` | 0.0151× | 0.0812× | 267 258 | 253 944 |
| `matching.band` | 1.91× | 0.0227× | 33 880 116 | 71 024 |
| `naming.syllables` | 0.0203× | 0.106× | 360 148 | 331 025 |
| `naming.read` | 0.0219× | 0.0793× | 388 415 | 247 810 |
| `naming.check` | 0.0143× | 0.0721× | 254 381 | 225 398 |
| `naming.of` | 0.00369× | 0.0128× | 65 561 | 40 157 |
| `naming.suggest` | 0.0189× | 0.0966× | 334 963 | 302 080 |
| `time.resolve` | 0.00578× | 0.0277× | 102 629 | 86 601 |
| `geo.resolve` | 0.0596× | 0.0163× | 1 058 305 | 50 934 |
| `geo.search` | 0.0616× | 0.0260× | 1 093 265 | 81 330 |
| `geo.reverse` | 0.0681× | 0.0643× | 1 208 756 | 201 124 |
| `geo.names` | 0.0634× | 0.0324× | 1 126 008 | 101 195 |
| `geo.place` | 0.0615× | 0.0193× | 1 091 807 | 60 422 |
| `geo.list` | 0.0638× | 0.0345× | 1 133 209 | 107 916 |
| `time.civil` | 0.00551× | 0.0183× | 97 872 | 57 222 |
| `time.convert` | 0.00150× | 0.00699× | 26 627 | 21 865 |
| `calendar.convert` | 0.00439× | 0.0121× | 77 951 | 37 872 |
| `calendar.add` | 0.00488× | 0.0153× | 86 678 | 47 873 |
| `calendar.between` | 0.00500× | 0.0155× | 88 853 | 48 329 |
| `numerology.profile` | 0.0129× | 0.0694× | 228 846 | 216 819 |
| `almanac.navatara` | 0.0119× | 0.0643× | 210 680 | 201 124 |
| `almanac.aayadi` | 0.00915× | 0.0505× | 162 426 | 157 747 |
| `intl.inWords` | 2.00× | 0.0423× | 35 500 431 | 132 101 |
| `intl.time` | 1.91× | 0.0302× | 33 874 844 | 94 259 |
| `intl.date` | 1.89× | 0.0486× | 33 507 171 | 151 878 |
| `intl.lexicon` | 8.28× | 0.548× | 147 079 077 | 1 713 464 |
| `intl.lookup` | 20.6× | 0.234× | 366 534 021 | 730 182 |
| `intl.dates` | 5.16× | 0.0448× | 91 589 462 | 139 929 |
| `verify.claims` | 73.3× | 13.2× | 1 302 476 040 | 41 323 995 |
| `verify.issue` | 0.187× | 1.05× | 3 327 419 | 3 276 988 |
| `verify.receipt` | 0.268× | 1.49× | 4 758 441 | 4 651 010 |
| `almanac.digest` | 19.4× | 25.0× | 345 194 702 | 78 168 893 |
| `almanac.festival_calendar` | 26.5× | 38.5× | 469 710 942 | 120 366 567 |
| `almanac.changes` | 3.96× | 2.90× | 70 248 900 | 9 061 513 |
| `almanac.cells` | 11.3× | 12.3× | 200 982 487 | 38 499 016 |
| `almanac.anniversaries` | 979× | 2509× | 17 380 179 608 | 7 843 058 516 |
| `almanac.next` | 115× | 241× | 2 039 367 692 | 752 835 784 |
| `almanac.sentences` | 10.3× | 5.58× | 182 558 452 | 17 433 389 |
| `almanac.publishedReasons` | 24.4× | 37.1× | 433 869 690 | 115 994 437 |
| `almanac.pakshi` | 8.40× | 8.60× | 149 213 508 | 26 885 920 |
| `almanac.sankalpa` | 52.9× | 12.6× | 939 838 919 | 39 371 085 |
| `almanac.sankalpaWords` | 54.5× | 12.5× | 968 013 791 | 39 217 595 |
| `almanac.ashauch` | 20.0× | 24.4× | 355 554 253 | 76 187 258 |
| `almanac.household` | 25.3× | 51.7× | 449 967 106 | 161 478 992 |
| `almanac.ashauchKin` | 0.00535× | 0.0261× | 94 943 | 81 566 |
| `almanac.ashauchRite` | 0.00332× | 0.0153× | 58 953 | 47 971 |
| `almanac.deathTime` | 55.1× | 24.5× | 979 259 090 | 76 677 344 |
| `almanac.festivalPack` | 0.120× | 0.668× | 2 122 136 | 2 087 511 |
| `almanac.firstYear` | 106× | 202× | 1 889 409 090 | 632 455 936 |
| `chart.rashifal` | 7.88× | 8.89× | 140 007 429 | 27 781 919 |
| `research.study` | 3.03× | 3.00× | 53 836 750 | 9 382 034 |
| `chart.mundane` | 2.76× | 0.916× | 48 952 823 | 2 862 696 |
| `chart.relocated` | 1.06× | 0.856× | 18 829 357 | 2 676 495 |
| `chart.astrocartography` | 1.12× | 1.21× | 19 920 374 | 3 778 133 |
| `almanac.skyView` | 0.662× | 1.30× | 11 758 311 | 4 072 234 |
| `almanac.elect` | 110× | 258× | 1 954 164 211 | 805 639 926 |
| `almanac.observance` | 133× | 369× | 2 353 714 381 | 1 152 631 501 |
| `almanac.people` | 10.8× | 14.1× | 191 130 762 | 43 938 512 |
| `almanac.skyPose` | 0.753× | 1.82× | 13 379 609 | 5 702 726 |
| `almanac.skyState` | 0.506× | 0.401× | 8 979 216 | 1 254 691 |
| `calendar.in_era` | 0.00474× | 0.0138× | 84 231 | 43 150 |
| `settings.explain` | 1.03× | 0.703× | 18 352 935 | 2 196 932 |
| `settings.diff` | 0.133× | 0.751× | 2 364 889 | 2 348 081 |
| `almanac.limbAngles` | 0.495× | 0.345× | 8 787 278 | 1 077 101 |
| `almanac.sunCrossings` | 2.73× | 11.3× | 48 524 594 | 35 282 151 |
| `frame.positions` | 0.325× | 0.337× | 5 771 729 | 1 055 029 |
| `almanac.blackouts` | 90.5× | 13.5× | 1 607 225 599 | 42 174 079 |
| `almanac.occurrences` | 273× | 528× | 4 853 016 088 | 1 651 809 433 |
| `intl.render` | 0.911× | 0.0532× | 16 174 057 | 166 429 |
| `almanac.disagreements` | 23.3× | 52.2× | 414 532 250 | 163 327 560 |
