# What an app pays on wasm

Status: `generated` by `cargo xtask wasm-speed` from `docs/05-testing/wasm-speed/*.json`, gated by `check-wasm-speed`. Do not edit. Each record is written by `cargo xtask measure-wasm-speed`, which builds the Node addon in release, stages the wasm package as the wasm binding's check does, and runs `bindings/wasm/speed.mjs` (consumer brief SR-120).

The harness asks the app-speed page's requests (`05-testing/app-speed-measured.md`) over the built-in ephemeris, the only one a module carries, under the `parashari-classical` profile in `ne-Deva-NP`, at Kathmandu on UTC+05:45. Every run opens a fresh context, so the call memo starts empty, after one untimed run that pays the first call's compile and decode, and each request is timed on both sides before the next, so the two share the machine's state. Both sides are the same Rust behind the same JavaScript layer, so **wasm ÷ addon** is what compiling to wasm costs, whatever the machine. The gate fails a module median past 3× the addon's, where the two figures' fastest-to-slowest ranges are apart (`within spread` where they meet), a figure from fewer than three runs or whose median lies outside its own range, and a record missing a request on a side or measured from a tree with changes.

- **node**: the Node addon, the SDK compiled for the machine
- **wasm**: the wasm module, in the same Node

## `macos-aarch64`

macos aarch64, commit `v1.0.0-rc.14-22-g95dd78ffe`, Node v26.13.1.

| request | Node addon | wasm | wasm ÷ addon |
|---|---:|---:|---:|
| open (a context opened) | 0.021 | 0.043 | within spread |
| day (one almanac day) | 1.28 | 3.05 | 2.38× |
| month (a month grid, 42 days in one call) | 16.6 | 37.7 | 2.27× |
| year (a year of almanac days) | 269 | 447 | 1.66× |
| festivals (a year of the Nepal pack's festivals) | 129 | 206 | 1.60× |
| changes (a year of change points) | 112 | 174 | 1.55× |
| muhurta (a 90-day marriage muhurta search, with its days) | 291 | 270 | 0.93× |
| chart (a birth chart with its Vimshottari) | 1.42 | 2.27 | 1.59× |

Medians in milliseconds. The spread of every figure:

| side | request | runs | fastest | slowest |
|---|---|---:|---:|---:|
| node | open | 21 | 0.015 | 0.046 |
| wasm | open | 21 | 0.034 | 0.106 |
| node | day | 21 | 1.26 | 1.33 |
| wasm | day | 21 | 2.85 | 3.83 |
| node | month | 21 | 16.4 | 18.2 |
| wasm | month | 21 | 36.3 | 38.5 |
| node | year | 15 | 264 | 271 |
| wasm | year | 9 | 441 | 457 |
| node | festivals | 21 | 125 | 198 |
| wasm | festivals | 19 | 203 | 382 |
| node | changes | 21 | 110 | 131 |
| wasm | changes | 21 | 171 | 211 |
| node | muhurta | 14 | 285 | 297 |
| wasm | muhurta | 15 | 266 | 275 |
| node | chart | 21 | 1.29 | 1.69 |
| wasm | chart | 21 | 2.00 | 2.80 |
