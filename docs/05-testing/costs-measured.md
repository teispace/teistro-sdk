# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (9 303 139 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `0f9231616541`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 525 671 | 2 249 483 |
| `chart.found` | 22.0× | 7.04× | 386 277 456 | 15 834 726 |
| `chart.disagreements` | 3.00× | 13.7× | 52 647 135 | 30 746 170 |
| `almanac.days` | 118× | 124× | 2 059 465 809 | 278 149 987 |
| `matching.naam` | 0.0151× | 0.113× | 264 294 | 254 359 |
| `matching.band` | 2.02× | 0.0322× | 35 324 310 | 72 407 |
| `naming.syllables` | 0.0207× | 0.148× | 362 263 | 332 144 |
| `naming.read` | 0.0224× | 0.110× | 392 222 | 247 589 |
| `naming.check` | 0.0145× | 0.1000× | 254 215 | 224 867 |
| `naming.of` | 0.00378× | 0.0181× | 66 170 | 40 821 |
| `naming.suggest` | 0.0191× | 0.135× | 335 487 | 304 552 |
| `time.resolve` | 0.00592× | 0.0391× | 103 688 | 87 904 |
| `geo.resolve` | 0.0607× | 0.0229× | 1 063 806 | 51 480 |
| `geo.search` | 0.0637× | 0.0368× | 1 115 615 | 82 832 |
| `geo.reverse` | 0.0698× | 0.0892× | 1 223 824 | 200 642 |
| `geo.names` | 0.0644× | 0.0452× | 1 128 054 | 101 656 |
| `geo.place` | 0.0622× | 0.0264× | 1 089 876 | 59 494 |
| `geo.list` | 0.0644× | 0.0480× | 1 128 682 | 107 969 |
| `time.civil` | 0.00562× | 0.0255× | 98 502 | 57 326 |
| `time.convert` | 0.00150× | 0.00980× | 26 339 | 22 036 |
| `calendar.convert` | 0.00454× | 0.0170× | 79 494 | 38 338 |
| `calendar.add` | 0.00497× | 0.0219× | 87 092 | 49 339 |
| `calendar.between` | 0.00518× | 0.0220× | 90 709 | 49 535 |
| `numerology.profile` | 0.0131× | 0.0955× | 229 436 | 214 752 |
| `almanac.navatara` | 0.0121× | 0.0898× | 212 879 | 201 960 |
| `almanac.aayadi` | 0.00939× | 0.0698× | 164 561 | 157 000 |
| `intl.inWords` | 2.11× | 0.0588× | 36 946 396 | 132 189 |
| `intl.time` | 2.02× | 0.0418× | 35 323 647 | 94 068 |
| `intl.date` | 2.01× | 0.0677× | 35 269 324 | 152 342 |
| `intl.lexicon` | 8.68× | 0.936× | 152 076 375 | 2 105 993 |
| `intl.lookup` | 25.9× | 0.385× | 453 962 135 | 866 394 |
| `intl.dates` | 5.48× | 0.0612× | 96 058 973 | 137 607 |
| `verify.claims` | 78.8× | 14.4× | 1 381 375 930 | 32 396 590 |
| `verify.issue` | 0.188× | 1.44× | 3 291 411 | 3 232 556 |
| `verify.receipt` | 0.272× | 2.07× | 4 772 382 | 4 659 794 |
| `almanac.digest` | 17.7× | 23.0× | 310 352 631 | 51 796 716 |
| `almanac.festival_calendar` | 24.6× | 39.7× | 430 578 882 | 89 344 180 |
| `almanac.changes` | 3.91× | 2.96× | 68 506 002 | 6 669 142 |
| `almanac.cells` | 10.7× | 13.3× | 188 147 420 | 29 925 149 |
| `almanac.anniversaries` | 891× | 2703× | 15 614 257 382 | 6 080 878 463 |
| `almanac.next` | 107× | 257× | 1 867 358 539 | 578 544 777 |
| `almanac.sentences` | 10.3× | 4.96× | 180 013 547 | 11 154 618 |
| `almanac.publishedReasons` | 23.0× | 37.0× | 402 214 380 | 83 273 873 |
| `almanac.pakshi` | 7.51× | 7.60× | 131 571 519 | 17 098 495 |
| `almanac.sankalpa` | 53.1× | 13.5× | 931 156 274 | 30 379 107 |
| `almanac.sankalpaWords` | 54.8× | 13.5× | 961 248 264 | 30 269 505 |
| `almanac.ashauch` | 19.1× | 26.5× | 334 629 950 | 59 604 029 |
| `almanac.household` | 23.5× | 56.3× | 411 047 693 | 126 671 850 |
| `almanac.ashauchKin` | 0.00535× | 0.0365× | 93 689 | 82 069 |
| `almanac.ashauchRite` | 0.00333× | 0.0210× | 58 418 | 47 197 |
| `almanac.deathTime` | 54.9× | 26.3× | 962 084 539 | 59 097 861 |
| `almanac.festivalPack` | 0.124× | 0.949× | 2 170 824 | 2 134 161 |
| `almanac.firstYear` | 99.9× | 219× | 1 750 172 598 | 491 941 075 |
| `chart.rashifal` | 7.62× | 8.62× | 133 461 507 | 19 400 527 |
| `research.study` | 3.02× | 3.43× | 52 939 425 | 7 713 457 |
| `chart.mundane` | 2.78× | 0.851× | 48 697 770 | 1 915 235 |
| `chart.relocated` | 1.06× | 0.800× | 18 598 617 | 1 800 525 |
| `chart.astrocartography` | 1.13× | 1.30× | 19 718 857 | 2 931 746 |
| `almanac.skyView` | 0.664× | 1.48× | 11 639 983 | 3 326 000 |
| `almanac.elect` | 96.4× | 244× | 1 690 279 018 | 548 082 360 |
| `almanac.observance` | 120× | 401× | 2 105 139 863 | 901 663 971 |
| `almanac.people` | 10.3× | 13.7× | 179 843 648 | 30 889 404 |
| `almanac.skyPose` | 0.756× | 2.19× | 13 242 860 | 4 932 458 |
| `almanac.daySeries` | 6.13× | 3.44× | 107 380 617 | 7 736 031 |
| `almanac.skyState` | 0.509× | 0.253× | 8 925 631 | 569 293 |
| `calendar.in_era` | 0.00478× | 0.0189× | 83 722 | 42 414 |
| `settings.explain` | 1.09× | 0.964× | 19 034 274 | 2 168 168 |
| `settings.diff` | 0.132× | 1.02× | 2 304 872 | 2 290 056 |
| `almanac.limbAngles` | 0.498× | 0.173× | 8 719 665 | 389 040 |
| `almanac.sunCrossings` | 0.781× | 1.23× | 13 679 385 | 2 758 334 |
| `almanac.limbDetails` | 4.15× | 5.92× | 72 721 641 | 13 315 102 |
| `almanac.rangeSpans` | 14.2× | 23.5× | 249 732 820 | 52 802 810 |
| `frame.positions` | 0.327× | 0.185× | 5 739 438 | 416 610 |
| `almanac.blackouts` | 91.2× | 14.8× | 1 598 602 269 | 33 273 208 |
| `almanac.occurrences` | 257× | 581× | 4 507 707 377 | 1 307 586 987 |
| `intl.render` | 0.964× | 0.0746× | 16 888 018 | 167 727 |
| `almanac.disagreements` | 20.1× | 49.1× | 352 574 858 | 110 340 338 |
