# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (9 153 586 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `cc2c2f8eaf48`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 585 738 | 2 912 679 |
| `chart.found` | 22.0× | 5.71× | 386 461 039 | 16 623 706 |
| `chart.disagreements` | 3.20× | 12.0× | 56 253 885 | 34 970 666 |
| `almanac.days` | 118× | 101× | 2 075 919 372 | 294 788 571 |
| `matching.naam` | 0.0150× | 0.0874× | 264 135 | 254 682 |
| `matching.band` | 1.94× | 0.0245× | 34 165 323 | 71 309 |
| `naming.syllables` | 0.0206× | 0.114× | 362 334 | 333 151 |
| `naming.read` | 0.0221× | 0.0851× | 387 973 | 247 848 |
| `naming.check` | 0.0145× | 0.0781× | 254 138 | 227 601 |
| `naming.of` | 0.00377× | 0.0143× | 66 212 | 41 772 |
| `naming.suggest` | 0.0190× | 0.104× | 334 281 | 302 516 |
| `time.resolve` | 0.00590× | 0.0299× | 103 765 | 86 996 |
| `geo.resolve` | 0.0602× | 0.0174× | 1 059 112 | 50 645 |
| `geo.search` | 0.0631× | 0.0285× | 1 109 459 | 82 986 |
| `geo.reverse` | 0.0694× | 0.0693× | 1 220 763 | 201 732 |
| `geo.names` | 0.0633× | 0.0350× | 1 113 604 | 102 062 |
| `geo.place` | 0.0616× | 0.0210× | 1 082 646 | 61 196 |
| `geo.list` | 0.0644× | 0.0367× | 1 132 422 | 106 989 |
| `time.civil` | 0.00558× | 0.0199× | 98 157 | 57 980 |
| `time.convert` | 0.00152× | 0.00729× | 26 805 | 21 238 |
| `calendar.convert` | 0.00453× | 0.0133× | 79 622 | 38 864 |
| `calendar.add` | 0.00494× | 0.0166× | 86 944 | 48 306 |
| `calendar.between` | 0.00514× | 0.0165× | 90 305 | 48 138 |
| `numerology.profile` | 0.0131× | 0.0746× | 230 016 | 217 429 |
| `almanac.navatara` | 0.0121× | 0.0695× | 212 634 | 202 352 |
| `almanac.aayadi` | 0.00937× | 0.0538× | 164 780 | 156 680 |
| `intl.inWords` | 2.04× | 0.0456× | 35 791 997 | 132 693 |
| `intl.time` | 1.94× | 0.0326× | 34 167 474 | 95 010 |
| `intl.date` | 1.92× | 0.0522× | 33 796 786 | 152 060 |
| `intl.lexicon` | 8.42× | 0.592× | 148 080 881 | 1 723 459 |
| `intl.lookup` | 21.0× | 0.250× | 369 378 518 | 727 937 |
| `intl.dates` | 5.25× | 0.0481× | 92 299 847 | 140 076 |
| `verify.claims` | 73.9× | 12.0× | 1 298 964 810 | 34 918 303 |
| `verify.issue` | 0.190× | 1.12× | 3 335 072 | 3 273 702 |
| `verify.receipt` | 0.272× | 1.60× | 4 775 241 | 4 654 009 |
| `almanac.digest` | 18.9× | 22.3× | 332 386 690 | 65 076 619 |
| `almanac.festival_calendar` | 25.5× | 33.8× | 448 310 494 | 98 390 096 |
| `almanac.changes` | 3.90× | 2.50× | 68 510 404 | 7 269 976 |
| `almanac.cells` | 11.0× | 10.9× | 194 299 763 | 31 616 855 |
| `almanac.anniversaries` | 911× | 2225× | 16 015 143 298 | 6 479 405 659 |
| `almanac.next` | 107× | 207× | 1 890 329 893 | 601 633 725 |
| `almanac.sentences` | 10.3× | 5.09× | 180 267 047 | 14 813 353 |
| `almanac.publishedReasons` | 23.3× | 31.2× | 409 336 131 | 90 884 553 |
| `almanac.pakshi` | 8.26× | 7.83× | 145 192 656 | 22 819 060 |
| `almanac.sankalpa` | 53.1× | 11.3× | 933 432 053 | 32 891 469 |
| `almanac.sankalpaWords` | 54.7× | 11.3× | 961 940 650 | 32 820 143 |
| `almanac.ashauch` | 19.4× | 21.0× | 340 794 728 | 61 107 532 |
| `almanac.household` | 23.8× | 44.5× | 418 555 693 | 129 706 473 |
| `almanac.ashauchKin` | 0.00529× | 0.0280× | 93 112 | 81 609 |
| `almanac.ashauchRite` | 0.00325× | 0.0163× | 57 227 | 47 442 |
| `almanac.deathTime` | 55.0× | 22.0× | 966 739 343 | 64 159 885 |
| `almanac.festivalPack` | 0.121× | 0.718× | 2 122 511 | 2 090 605 |
| `almanac.firstYear` | 100× | 172× | 1 759 245 560 | 500 299 850 |
| `chart.rashifal` | 7.77× | 8.39× | 136 705 131 | 24 428 693 |
| `research.study` | 3.02× | 2.93× | 53 124 988 | 8 534 240 |
| `chart.mundane` | 2.77× | 0.887× | 48 761 173 | 2 584 004 |
| `chart.relocated` | 1.06× | 0.844× | 18 663 457 | 2 457 380 |
| `chart.astrocartography` | 1.12× | 1.23× | 19 783 601 | 3 587 597 |
| `almanac.skyView` | 0.670× | 1.40× | 11 781 406 | 4 067 376 |
| `almanac.elect` | 99.3× | 206× | 1 747 039 559 | 598 886 756 |
| `almanac.observance` | 121× | 315× | 2 122 340 067 | 917 887 944 |
| `almanac.people` | 10.7× | 13.9× | 187 804 178 | 40 533 669 |
| `almanac.skyPose` | 0.761× | 1.95× | 13 387 173 | 5 678 957 |
| `almanac.daySeries` | 6.20× | 3.75× | 108 966 023 | 10 911 108 |
| `almanac.skyState` | 0.509× | 0.408× | 8 948 859 | 1 188 530 |
| `calendar.in_era` | 0.00477× | 0.0145× | 83 879 | 42 319 |
| `settings.explain` | 1.05× | 0.754× | 18 496 637 | 2 196 561 |
| `settings.diff` | 0.135× | 0.806× | 2 365 319 | 2 348 522 |
| `almanac.limbAngles` | 0.497× | 0.348× | 8 742 149 | 1 014 354 |
| `almanac.sunCrossings` | 2.18× | 8.58× | 38 324 101 | 24 989 701 |
| `almanac.limbDetails` | 4.13× | 4.76× | 72 698 265 | 13 853 243 |
| `almanac.rangeSpans` | 15.7× | 26.0× | 275 957 191 | 75 606 595 |
| `frame.positions` | 0.328× | 0.363× | 5 772 190 | 1 056 296 |
| `almanac.blackouts` | 90.9× | 11.6× | 1 598 631 285 | 33 889 289 |
| `almanac.occurrences` | 258× | 455× | 4 533 027 531 | 1 326 634 385 |
| `intl.render` | 0.928× | 0.0573× | 16 319 625 | 167 005 |
| `almanac.disagreements` | 22.1× | 46.9× | 387 942 431 | 136 527 328 |
