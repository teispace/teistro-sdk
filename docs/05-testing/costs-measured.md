# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (8 884 872 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `da60922b1f71`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 18 014 165 | 3 430 459 |
| `chart.found` | 21.9× | 5.69× | 394 079 943 | 19 533 812 |
| `chart.disagreements` | 3.16× | 10.5× | 56 956 418 | 35 854 107 |
| `almanac.days` | 164× | 112× | 2 955 224 467 | 385 517 846 |
| `matching.naam` | 0.0183× | 0.0932× | 329 704 | 319 626 |
| `matching.band` | 1.85× | 0.0223× | 33 251 238 | 76 412 |
| `naming.syllables` | 0.0240× | 0.118× | 431 701 | 403 444 |
| `naming.read` | 0.0245× | 0.0873× | 441 524 | 299 365 |
| `naming.check` | 0.0168× | 0.0802× | 302 551 | 275 162 |
| `naming.of` | 0.00402× | 0.0141× | 72 428 | 48 279 |
| `naming.suggest` | 0.0204× | 0.0959× | 367 247 | 329 139 |
| `time.resolve` | 0.00648× | 0.0286× | 116 649 | 98 259 |
| `geo.resolve` | 0.0602× | 0.0184× | 1 083 639 | 63 177 |
| `geo.search` | 0.0621× | 0.0276× | 1 117 883 | 94 599 |
| `geo.reverse` | 0.0707× | 0.0718× | 1 273 060 | 246 261 |
| `geo.names` | 0.0636× | 0.0345× | 1 145 205 | 118 217 |
| `geo.place` | 0.0605× | 0.0214× | 1 088 992 | 73 387 |
| `geo.list` | 0.0639× | 0.0375× | 1 151 418 | 128 568 |
| `time.civil` | 0.00610× | 0.0206× | 109 806 | 70 620 |
| `time.convert` | 0.00166× | 0.00775× | 29 936 | 26 574 |
| `calendar.convert` | 0.00465× | 0.0134× | 83 795 | 45 822 |
| `calendar.add` | 0.00533× | 0.0164× | 96 057 | 56 257 |
| `calendar.between` | 0.00513× | 0.0148× | 92 447 | 50 676 |
| `numerology.profile` | 0.0156× | 0.0777× | 280 956 | 266 444 |
| `almanac.navatara` | 0.0151× | 0.0774× | 271 555 | 265 575 |
| `almanac.aayadi` | 0.0115× | 0.0587× | 207 106 | 201 335 |
| `intl.inWords` | 1.94× | 0.0404× | 34 882 970 | 138 602 |
| `intl.time` | 1.85× | 0.0303× | 33 256 308 | 104 069 |
| `intl.date` | 1.83× | 0.0479× | 32 898 036 | 164 232 |
| `intl.lexicon` | 8.01× | 0.544× | 144 311 265 | 1 867 432 |
| `intl.lookup` | 20.0× | 0.214× | 360 059 338 | 733 917 |
| `intl.dates` | 5.00× | 0.0443× | 90 026 735 | 151 949 |
| `verify.claims` | 92.4× | 13.4× | 1 664 345 889 | 46 124 006 |
| `verify.issue` | 0.193× | 0.996× | 3 477 460 | 3 417 151 |
| `verify.receipt` | 0.271× | 1.36× | 4 879 651 | 4 660 963 |
| `almanac.digest` | 24.4× | 24.8× | 438 843 491 | 85 024 371 |
| `almanac.festival_calendar` | 34.0× | 38.7× | 612 258 640 | 132 639 038 |
| `almanac.changes` | 4.75× | 2.90× | 85 519 834 | 9 941 662 |
| `almanac.cells` | 15.2× | 12.7× | 273 208 438 | 43 611 809 |
| `almanac.anniversaries` | 1387× | 6241× | 24 990 676 938 | 21 408 252 206 |
| `almanac.next` | 149× | 244× | 2 679 622 922 | 836 172 358 |
| `almanac.sentences` | 12.8× | 5.40× | 230 906 254 | 18 517 103 |
| `almanac.publishedReasons` | 30.8× | 36.6× | 554 027 465 | 125 624 323 |
| `almanac.pakshi` | 10.4× | 8.38× | 188 019 478 | 28 760 238 |
| `almanac.sankalpa` | 72.7× | 12.9× | 1 309 503 023 | 44 086 112 |
| `almanac.sankalpaWords` | 74.1× | 12.8× | 1 335 686 273 | 43 985 341 |
| `almanac.ashauch` | 26.4× | 24.9× | 475 020 384 | 85 336 530 |
| `almanac.household` | 32.7× | 52.6× | 589 006 334 | 180 531 222 |
| `almanac.ashauchKin` | 0.00548× | 0.0253× | 98 674 | 86 646 |
| `almanac.ashauchRite` | 0.00345× | 0.0149× | 62 237 | 51 063 |
| `almanac.deathTime` | 75.9× | 25.1× | 1 367 773 998 | 86 126 562 |
| `almanac.festivalPack` | 0.122× | 0.641× | 2 196 897 | 2 200 398 |
| `almanac.firstYear` | 139× | 205× | 2 501 461 539 | 702 632 134 |
| `chart.rashifal` | 10.3× | 8.55× | 186 133 180 | 29 315 293 |
| `research.study` | 3.02× | 2.89× | 54 382 070 | 9 907 022 |
| `chart.mundane` | 2.73× | 0.888× | 49 108 613 | 3 047 609 |
| `chart.relocated` | 1.05× | 0.840× | 18 983 258 | 2 880 176 |
| `chart.astrocartography` | 1.12× | 1.19× | 20 174 082 | 4 074 248 |
| `almanac.skyView` | 0.656× | 1.22× | 11 810 412 | 4 168 548 |
| `almanac.elect` | 141× | 264× | 2 536 667 662 | 904 382 181 |
| `almanac.observance` | 167× | 373× | 3 002 252 353 | 1 281 260 392 |
| `almanac.people` | 13.2× | 13.1× | 238 147 389 | 44 976 581 |
| `almanac.skyPose` | 0.749× | 1.71× | 13 489 726 | 5 864 194 |
| `calendar.in_era` | 0.00508× | 0.0143× | 91 469 | 49 126 |
| `settings.explain` | 1.01× | 0.693× | 18 219 966 | 2 376 367 |
| `settings.diff` | 0.131× | 0.687× | 2 365 880 | 2 356 019 |
| `almanac.limbAngles` | 0.487× | 0.324× | 8 772 831 | 1 112 092 |
| `frame.positions` | 0.321× | 0.315× | 5 781 046 | 1 080 046 |
| `almanac.blackouts` | 131× | 14.5× | 2 365 501 422 | 49 577 201 |
| `almanac.occurrences` | 358× | 540× | 6 447 657 649 | 1 853 966 771 |
| `intl.render` | 0.881× | 0.0504× | 15 878 343 | 172 993 |
| `almanac.disagreements` | 29.1× | 51.8× | 524 902 354 | 177 802 827 |
