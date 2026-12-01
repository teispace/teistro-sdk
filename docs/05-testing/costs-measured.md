# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (8 427 922 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `1409494f8a52`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 18 247 257 | 3 377 552 |
| `chart.found` | 21.5× | 5.99× | 392 588 074 | 20 227 226 |
| `chart.disagreements` | 3.14× | 10.6× | 57 236 917 | 35 664 328 |
| `almanac.days` | 179× | 366× | 3 266 854 270 | 1 237 532 198 |
| `matching.naam` | 0.0180× | 0.0943× | 327 853 | 318 352 |
| `matching.band` | 1.70× | 0.0227× | 31 033 426 | 76 553 |
| `naming.syllables` | 0.0237× | 0.120× | 431 679 | 404 190 |
| `naming.read` | 0.0241× | 0.0887× | 439 124 | 299 435 |
| `naming.check` | 0.0165× | 0.0811× | 300 743 | 273 796 |
| `naming.of` | 0.00384× | 0.0142× | 70 137 | 47 994 |
| `naming.suggest` | 0.0200× | 0.0983× | 364 334 | 331 852 |
| `time.resolve` | 0.00629× | 0.0287× | 114 695 | 96 885 |
| `geo.resolve` | 0.0590× | 0.0186× | 1 077 048 | 62 979 |
| `geo.search` | 0.0608× | 0.0280× | 1 108 904 | 94 690 |
| `geo.reverse` | 0.0679× | 0.0728× | 1 239 788 | 245 989 |
| `geo.names` | 0.0615× | 0.0357× | 1 122 006 | 120 623 |
| `geo.place` | 0.0593× | 0.0218× | 1 081 983 | 73 676 |
| `geo.list` | 0.0627× | 0.0392× | 1 143 881 | 132 297 |
| `time.civil` | 0.00595× | 0.0213× | 108 481 | 71 878 |
| `time.convert` | 0.00151× | 0.00802× | 27 617 | 27 082 |
| `calendar.convert` | 0.00457× | 0.0135× | 83 353 | 45 701 |
| `calendar.add` | 0.00518× | 0.0162× | 94 605 | 54 831 |
| `calendar.between` | 0.00499× | 0.0149× | 91 109 | 50 394 |
| `numerology.profile` | 0.0153× | 0.0792× | 279 124 | 267 523 |
| `almanac.navatara` | 0.0148× | 0.0788× | 270 167 | 266 203 |
| `almanac.aayadi` | 0.0113× | 0.0596× | 205 675 | 201 307 |
| `intl.inWords` | 1.79× | 0.0412× | 32 663 433 | 139 108 |
| `intl.time` | 1.70× | 0.0306× | 31 036 540 | 103 325 |
| `intl.date` | 1.68× | 0.0486× | 30 676 854 | 163 985 |
| `intl.lexicon` | 7.79× | 0.556× | 142 123 668 | 1 879 151 |
| `intl.lookup` | 19.4× | 0.217× | 354 564 518 | 734 225 |
| `intl.dates` | 4.63× | 0.0453× | 84 405 819 | 153 063 |
| `verify.claims` | 93.1× | 84.6× | 1 698 903 877 | 285 720 638 |
| `verify.issue` | 0.189× | 1.00× | 3 443 171 | 3 389 893 |
| `verify.receipt` | 0.268× | 1.38× | 4 890 894 | 4 673 765 |
| `almanac.digest` | 25.1× | 31.5× | 458 329 862 | 106 430 259 |
| `almanac.festival_calendar` | 36.0× | 53.2× | 656 021 712 | 179 822 549 |
| `almanac.changes` | 4.84× | 3.09× | 88 373 106 | 10 441 953 |
| `almanac.cells` | 15.7× | 15.8× | 287 287 329 | 53 377 814 |
| `almanac.anniversaries` | 1588× | 7904× | 28 979 133 903 | 26 694 962 196 |
| `almanac.next` | 168× | 374× | 3 061 495 088 | 1 261 886 947 |
| `almanac.sentences` | 12.7× | 5.80× | 231 702 208 | 19 583 561 |
| `almanac.publishedReasons` | 33.0× | 51.5× | 602 646 102 | 173 887 459 |
| `almanac.pakshi` | 10.6× | 9.31× | 194 014 911 | 31 450 101 |
| `almanac.sankalpa` | 74.6× | 86.4× | 1 362 086 525 | 291 916 605 |
| `almanac.sankalpaWords` | 75.3× | 84.0× | 1 373 791 551 | 283 665 267 |
| `almanac.ashauch` | 27.8× | 34.7× | 507 992 569 | 117 270 790 |
| `almanac.household` | 36.1× | 73.3× | 658 779 892 | 247 646 135 |
| `almanac.ashauchKin` | 0.00523× | 0.0258× | 95 392 | 87 237 |
| `almanac.ashauchRite` | 0.00330× | 0.0149× | 60 231 | 50 160 |
| `almanac.deathTime` | 91.8× | 180× | 1 674 941 660 | 608 586 590 |
| `almanac.festivalPack` | 0.122× | 0.652× | 2 225 081 | 2 202 189 |
| `almanac.firstYear` | 157× | 319× | 2 856 180 769 | 1 076 611 828 |
| `chart.rashifal` | 9.77× | 8.85× | 178 342 134 | 29 882 869 |
| `research.study` | 3.03× | 2.93× | 55 243 981 | 9 889 076 |
| `chart.mundane` | 2.70× | 0.902× | 49 267 732 | 3 047 558 |
| `chart.relocated` | 1.05× | 0.856× | 19 194 989 | 2 890 116 |
| `chart.astrocartography` | 1.12× | 1.21× | 20 386 705 | 4 084 129 |
| `almanac.skyView` | 0.643× | 1.23× | 11 730 833 | 4 167 398 |
| `almanac.elect` | 280× | 464× | 5 112 430 852 | 1 567 179 427 |
| `almanac.observance` | 204× | 605× | 3 724 407 930 | 2 042 369 252 |
| `almanac.people` | 12.9× | 13.7× | 234 939 173 | 46 391 706 |
| `almanac.skyPose` | 0.735× | 1.73× | 13 409 647 | 5 849 051 |
| `calendar.in_era` | 0.00489× | 0.0147× | 89 169 | 49 710 |
| `settings.explain` | 0.892× | 0.518× | 16 269 048 | 1 748 093 |
| `settings.diff` | 0.128× | 0.688× | 2 330 198 | 2 323 090 |
| `almanac.limbAngles` | 0.476× | 0.323× | 8 681 018 | 1 092 013 |
| `almanac.blackouts` | 135× | 144× | 2 458 016 715 | 485 650 001 |
| `almanac.occurrences` | 410× | 1568× | 7 484 401 040 | 5 295 006 608 |
| `intl.render` | 0.812× | 0.0513× | 14 816 156 | 173 273 |
| `almanac.disagreements` | 30.7× | 63.9× | 560 927 040 | 215 848 436 |
