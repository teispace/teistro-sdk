# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (8 882 382 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `fb789fbb995a`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 974 816 | 3 428 595 |
| `chart.found` | 21.9× | 5.69× | 394 027 352 | 19 524 759 |
| `chart.disagreements` | 3.16× | 10.5× | 56 861 426 | 35 927 836 |
| `almanac.days` | 175× | 318× | 3 141 241 512 | 1 090 712 709 |
| `matching.naam` | 0.0184× | 0.0934× | 329 854 | 320 293 |
| `matching.band` | 1.85× | 0.0221× | 33 246 940 | 75 716 |
| `naming.syllables` | 0.0240× | 0.118× | 431 518 | 404 167 |
| `naming.read` | 0.0246× | 0.0872× | 441 514 | 298 928 |
| `naming.check` | 0.0168× | 0.0803× | 302 382 | 275 221 |
| `naming.of` | 0.00403× | 0.0142× | 72 350 | 48 535 |
| `naming.suggest` | 0.0204× | 0.0961× | 366 841 | 329 344 |
| `time.resolve` | 0.00649× | 0.0286× | 116 574 | 98 166 |
| `geo.resolve` | 0.0603× | 0.0183× | 1 083 533 | 62 707 |
| `geo.search` | 0.0622× | 0.0277× | 1 117 611 | 94 984 |
| `geo.reverse` | 0.0708× | 0.0718× | 1 272 784 | 246 033 |
| `geo.names` | 0.0637× | 0.0343× | 1 145 217 | 117 585 |
| `geo.place` | 0.0606× | 0.0214× | 1 088 672 | 73 309 |
| `geo.list` | 0.0640× | 0.0376× | 1 150 993 | 129 061 |
| `time.civil` | 0.00609× | 0.0206× | 109 548 | 70 656 |
| `time.convert` | 0.00165× | 0.00768× | 29 746 | 26 346 |
| `calendar.convert` | 0.00466× | 0.0134× | 83 783 | 46 101 |
| `calendar.add` | 0.00534× | 0.0163× | 95 982 | 55 841 |
| `calendar.between` | 0.00515× | 0.0148× | 92 501 | 50 646 |
| `numerology.profile` | 0.0156× | 0.0780× | 280 189 | 267 277 |
| `almanac.navatara` | 0.0151× | 0.0773× | 271 700 | 265 012 |
| `almanac.aayadi` | 0.0115× | 0.0585× | 207 584 | 200 647 |
| `intl.inWords` | 1.94× | 0.0406× | 34 877 839 | 139 297 |
| `intl.time` | 1.85× | 0.0303× | 33 252 283 | 103 785 |
| `intl.date` | 1.83× | 0.0478× | 32 895 274 | 163 759 |
| `intl.lexicon` | 8.03× | 0.545× | 144 322 638 | 1 867 674 |
| `intl.lookup` | 20.0× | 0.214× | 360 047 679 | 733 605 |
| `intl.dates` | 5.01× | 0.0447× | 90 021 555 | 153 209 |
| `verify.claims` | 94.9× | 81.3× | 1 706 674 037 | 278 606 884 |
| `verify.issue` | 0.193× | 0.997× | 3 476 778 | 3 416 856 |
| `verify.receipt` | 0.271× | 1.36× | 4 879 242 | 4 661 844 |
| `almanac.digest` | 24.6× | 27.1× | 442 651 596 | 92 999 638 |
| `almanac.festival_calendar` | 34.3× | 41.0× | 615 971 809 | 140 586 845 |
| `almanac.changes` | 4.75× | 2.90× | 85 464 858 | 9 931 888 |
| `almanac.cells` | 15.2× | 12.7× | 273 113 700 | 43 573 648 |
| `almanac.anniversaries` | 1421× | 6784× | 25 546 179 609 | 23 260 853 567 |
| `almanac.next` | 150× | 258× | 2 702 723 155 | 883 361 166 |
| `almanac.sentences` | 12.8× | 5.40× | 230 835 104 | 18 502 148 |
| `almanac.publishedReasons` | 30.8× | 36.6× | 553 807 713 | 125 509 787 |
| `almanac.pakshi` | 10.5× | 8.38× | 187 942 208 | 28 738 596 |
| `almanac.sankalpa` | 75.9× | 83.0× | 1 364 132 234 | 284 533 303 |
| `almanac.sankalpaWords` | 76.7× | 80.7× | 1 378 075 707 | 276 572 315 |
| `almanac.ashauch` | 26.4× | 24.9× | 474 843 996 | 85 257 792 |
| `almanac.household` | 32.8× | 52.6× | 588 729 166 | 180 369 431 |
| `almanac.ashauchKin` | 0.00544× | 0.0256× | 97 799 | 87 715 |
| `almanac.ashauchRite` | 0.00345× | 0.0149× | 62 038 | 50 971 |
| `almanac.deathTime` | 92.9× | 174× | 1 670 663 938 | 597 323 228 |
| `almanac.festivalPack` | 0.122× | 0.642× | 2 196 892 | 2 201 005 |
| `almanac.firstYear` | 139× | 205× | 2 500 307 941 | 701 968 039 |
| `chart.rashifal` | 9.75× | 8.55× | 175 321 169 | 29 322 571 |
| `research.study` | 3.02× | 2.89× | 54 339 085 | 9 904 187 |
| `chart.mundane` | 2.73× | 0.888× | 49 067 652 | 3 045 902 |
| `chart.relocated` | 1.05× | 0.840× | 18 944 240 | 2 878 583 |
| `chart.astrocartography` | 1.12× | 1.19× | 20 134 407 | 4 073 043 |
| `almanac.skyView` | 0.655× | 1.22× | 11 775 157 | 4 170 085 |
| `almanac.elect` | 245× | 264× | 4 407 516 709 | 903 927 122 |
| `almanac.observance` | 168× | 387× | 3 028 625 238 | 1 327 981 406 |
| `almanac.people` | 12.9× | 13.1× | 231 539 953 | 44 976 878 |
| `almanac.skyPose` | 0.749× | 1.71× | 13 457 680 | 5 869 308 |
| `calendar.in_era` | 0.00506× | 0.0145× | 91 030 | 49 675 |
| `settings.explain` | 1.01× | 0.693× | 18 219 201 | 2 377 370 |
| `settings.diff` | 0.132× | 0.687× | 2 364 383 | 2 354 640 |
| `almanac.limbAngles` | 0.486× | 0.324× | 8 734 600 | 1 111 468 |
| `frame.positions` | 0.322× | 0.315× | 5 780 287 | 1 079 853 |
| `almanac.blackouts` | 137× | 137× | 2 463 042 460 | 469 662 994 |
| `almanac.occurrences` | 361× | 1240× | 6 481 586 116 | 4 252 727 565 |
| `intl.render` | 0.883× | 0.0505× | 15 878 283 | 173 224 |
| `almanac.disagreements` | 29.6× | 56.5× | 532 715 925 | 193 671 243 |
