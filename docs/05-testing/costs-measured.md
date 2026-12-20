# What each entry point costs, measured

Status: `generated` by `cargo xtask costs --from FILE` from instructions counted under callgrind (`cargo xtask costs --measure FILE`, Linux); `check-costs` holds this page to [`costs.json`](costs.json), and the benchmarks workflow holds every pull request's count to it within 10%, or within 0.0100× the unit where that is more. Do not edit.

Each entry point is a record, the name the C boundary, every binding and the agent server's tools share, answered on the example request of `crates/sdk/tests/requests.json` over the built-in ephemeris. The unit is a plain chart, `chart.found` at Kathmandu with nothing read of it but the chart. **First call** is the entry point's first answer on a fresh context, what a one-off call pays, the ephemeris's segments decoded for it included; **again** is the same request a second time on that context, what a consumer that keeps its context pays per call. Both are instructions above the context alone (9 150 727 to build it), so they are counts, not times: a relative cost is the same on a phone and a server where a time is not, and an entry point's figure says how its work compares, not how long it takes on any machine. The engine's records (`engine.*`) answer from the consumer's own engine and are not priced.

Counted at `80f50ee4e3c1`, `rustc 1.100.1 (20ddd0171 2026-11-25)`, x86_64-linux.

| entry point | first call | again | instructions, first call | instructions, again |
|---|---:|---:|---:|---:|
| `chart.found` (the unit) | 1.00× | 1.00× | 17 757 092 | 3 125 870 |
| `chart.found` | 21.8× | 5.69× | 387 609 886 | 17 774 249 |
| `chart.disagreements` | 3.19× | 11.3× | 56 568 695 | 35 344 204 |
| `almanac.days` | 120× | 113× | 2 134 016 964 | 353 258 967 |
| `matching.naam` | 0.0149× | 0.0813× | 264 668 | 254 059 |
| `matching.band` | 1.92× | 0.0227× | 34 165 761 | 70 970 |
| `naming.syllables` | 0.0204× | 0.107× | 362 546 | 333 482 |
| `naming.read` | 0.0219× | 0.0792× | 388 222 | 247 695 |
| `naming.check` | 0.0143× | 0.0726× | 254 753 | 227 057 |
| `naming.of` | 0.00376× | 0.0132× | 66 756 | 41 214 |
| `naming.suggest` | 0.0188× | 0.0968× | 334 608 | 302 618 |
| `time.resolve` | 0.00584× | 0.0280× | 103 788 | 87 386 |
| `geo.resolve` | 0.0596× | 0.0166× | 1 058 678 | 51 829 |
| `geo.search` | 0.0625× | 0.0266× | 1 109 703 | 83 002 |
| `geo.reverse` | 0.0687× | 0.0647× | 1 220 553 | 202 114 |
| `geo.names` | 0.0627× | 0.0326× | 1 113 320 | 102 036 |
| `geo.place` | 0.0610× | 0.0196× | 1 082 901 | 61 315 |
| `geo.list` | 0.0638× | 0.0339× | 1 133 284 | 105 904 |
| `time.civil` | 0.00554× | 0.0185× | 98 419 | 57 771 |
| `time.convert` | 0.00155× | 0.00674× | 27 454 | 21 061 |
| `calendar.convert` | 0.00446× | 0.0125× | 79 205 | 39 094 |
| `calendar.add` | 0.00492× | 0.0155× | 87 361 | 48 545 |
| `calendar.between` | 0.00511× | 0.0154× | 90 827 | 48 126 |
| `numerology.profile` | 0.0130× | 0.0694× | 230 392 | 216 889 |
| `almanac.navatara` | 0.0120× | 0.0648× | 212 304 | 202 674 |
| `almanac.aayadi` | 0.00928× | 0.0502× | 164 855 | 156 806 |
| `intl.inWords` | 2.02× | 0.0424× | 35 792 197 | 132 385 |
| `intl.time` | 1.92× | 0.0303× | 34 167 518 | 94 712 |
| `intl.date` | 1.90× | 0.0488× | 33 796 500 | 152 387 |
| `intl.lexicon` | 8.34× | 0.551× | 148 078 191 | 1 723 425 |
| `intl.lookup` | 20.8× | 0.233× | 369 370 642 | 727 945 |
| `intl.dates` | 5.20× | 0.0447× | 92 299 958 | 139 748 |
| `verify.claims` | 73.5× | 13.2× | 1 305 352 097 | 41 354 548 |
| `verify.issue` | 0.188× | 1.05× | 3 335 369 | 3 273 057 |
| `verify.receipt` | 0.269× | 1.49× | 4 775 061 | 4 654 346 |
| `almanac.digest` | 19.4× | 25.0× | 345 284 760 | 78 154 375 |
| `almanac.festival_calendar` | 26.5× | 38.5× | 469 911 287 | 120 321 396 |
| `almanac.changes` | 3.96× | 2.90× | 70 254 507 | 9 056 166 |
| `almanac.cells` | 11.3× | 12.3× | 200 974 937 | 38 507 171 |
| `almanac.anniversaries` | 979× | 2509× | 17 380 413 172 | 7 842 466 594 |
| `almanac.next` | 115× | 241× | 2 039 319 777 | 752 836 347 |
| `almanac.sentences` | 10.3× | 5.58× | 182 851 303 | 17 432 715 |
| `almanac.publishedReasons` | 24.4× | 37.1× | 434 059 870 | 115 940 636 |
| `almanac.pakshi` | 8.40× | 8.60× | 149 204 403 | 26 872 057 |
| `almanac.sankalpa` | 52.9× | 12.6× | 939 878 004 | 39 384 858 |
| `almanac.sankalpaWords` | 54.5× | 12.6× | 968 327 710 | 39 257 005 |
| `almanac.ashauch` | 20.0× | 24.4× | 355 585 331 | 76 158 547 |
| `almanac.household` | 25.3× | 51.6× | 449 896 738 | 161 361 843 |
| `almanac.ashauchKin` | 0.00524× | 0.0262× | 93 116 | 81 745 |
| `almanac.ashauchRite` | 0.00324× | 0.0151× | 57 462 | 47 195 |
| `almanac.deathTime` | 55.1× | 24.5× | 979 277 880 | 76 698 010 |
| `almanac.festivalPack` | 0.120× | 0.669× | 2 122 895 | 2 090 482 |
| `almanac.firstYear` | 106× | 202× | 1 888 854 472 | 632 201 601 |
| `chart.rashifal` | 7.88× | 8.88× | 140 001 877 | 27 766 807 |
| `research.study` | 3.03× | 3.00× | 53 827 348 | 9 362 900 |
| `chart.mundane` | 2.76× | 0.918× | 48 955 092 | 2 868 489 |
| `chart.relocated` | 1.06× | 0.857× | 18 829 811 | 2 678 729 |
| `chart.astrocartography` | 1.12× | 1.21× | 19 919 734 | 3 778 091 |
| `almanac.skyView` | 0.662× | 1.30× | 11 755 196 | 4 073 067 |
| `almanac.elect` | 110× | 258× | 1 953 978 457 | 805 883 757 |
| `almanac.observance` | 133× | 368× | 2 353 931 852 | 1 151 604 530 |
| `almanac.people` | 10.8× | 14.1× | 191 125 276 | 43 942 952 |
| `almanac.skyPose` | 0.753× | 1.82× | 13 374 889 | 5 697 207 |
| `almanac.daySeries` | 6.28× | 4.33× | 111 540 300 | 13 524 692 |
| `almanac.skyState` | 0.506× | 0.402× | 8 983 647 | 1 257 753 |
| `calendar.in_era` | 0.00471× | 0.0140× | 83 626 | 43 693 |
| `settings.explain` | 1.04× | 0.703× | 18 497 638 | 2 196 592 |
| `settings.diff` | 0.133× | 0.751× | 2 365 415 | 2 348 846 |
| `almanac.limbAngles` | 0.495× | 0.345× | 8 786 877 | 1 076 963 |
| `almanac.sunCrossings` | 2.74× | 11.3× | 48 578 332 | 35 300 194 |
| `almanac.limbDetails` | 4.29× | 5.53× | 76 096 117 | 17 293 339 |
| `almanac.rangeSpans` | 17.0× | 32.5× | 301 735 219 | 101 581 160 |
| `frame.positions` | 0.325× | 0.338× | 5 774 732 | 1 057 609 |
| `almanac.blackouts` | 90.5× | 13.5× | 1 607 220 811 | 42 171 326 |
| `almanac.occurrences` | 273× | 528× | 4 852 953 642 | 1 651 568 106 |
| `intl.render` | 0.919× | 0.0533× | 16 320 023 | 166 720 |
| `almanac.disagreements` | 23.3× | 52.2× | 414 520 497 | 163 323 913 |
