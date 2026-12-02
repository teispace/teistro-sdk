# What an app pays on wasm

Status: `generated` by `cargo xtask wasm-speed` from `docs/05-testing/wasm-speed/*.json`, gated by `check-wasm-speed`. Do not edit. Each record is written by `cargo xtask measure-wasm-speed`, which builds the Node addon in release, stages the wasm package as the wasm binding's check does, and runs `bindings/wasm/speed.mjs` (consumer brief SR-120).

The harness asks the app-speed page's requests (`05-testing/app-speed-measured.md`) over the built-in ephemeris, the only one a module carries, under the `parashari-classical` profile in `ne-Deva-NP`, at Kathmandu on UTC+05:45. Every run opens a fresh context, so the call memo starts empty, after one untimed run that pays the first call's compile and decode, and each request is timed on both sides before the next, so the two share the machine's state. Both sides are the same Rust behind the same JavaScript layer, so **wasm ÷ addon** is what compiling to wasm costs, whatever the machine. The gate fails a module median past 3× the addon's, where the two figures' fastest-to-slowest ranges are apart (`within spread` where they meet), a figure from fewer than three runs or whose median lies outside its own range, and a record missing a request on a side or measured from a tree with changes.

- **node**: the Node addon, the SDK compiled for the machine
- **wasm**: the wasm module, in the same Node

## `macos-aarch64`

macos aarch64, commit `v1.0.0-rc.14-49-g2dbbfdeae`, Node v26.13.1.

| request | Node addon | wasm | wasm ÷ addon |
|---|---:|---:|---:|
| open (a context opened) | 0.026 | 0.051 | within spread |
| day (one almanac day) | 1.29 | 3.07 | 2.38× |
| month (a month grid, 42 days in one call) | 16.3 | 36.9 | 2.26× |
| year (a year of almanac days) | 138 | 297 | 2.15× |
| festivals (a year of the Nepal pack's festivals) | 73.8 | 146 | 1.98× |
| changes (a year of change points) | 57.4 | 112 | 1.96× |
| muhurta (a 90-day marriage muhurta search, with its days) | 101 | 181 | 1.79× |
| chart (a birth chart with its Vimshottari) | 1.44 | 2.14 | 1.49× |

Medians in milliseconds. The spread of every figure:

| side | request | runs | fastest | slowest |
|---|---|---:|---:|---:|
| node | open | 21 | 0.018 | 0.055 |
| wasm | open | 21 | 0.038 | 0.148 |
| node | day | 21 | 1.26 | 1.42 |
| wasm | day | 21 | 2.84 | 3.96 |
| node | month | 21 | 16.3 | 16.5 |
| wasm | month | 21 | 36.0 | 38.5 |
| node | year | 21 | 138 | 143 |
| wasm | year | 14 | 295 | 315 |
| node | festivals | 21 | 72.8 | 77.1 |
| wasm | festivals | 21 | 140 | 150 |
| node | changes | 21 | 57.0 | 61.4 |
| wasm | changes | 21 | 112 | 116 |
| node | muhurta | 21 | 101 | 106 |
| wasm | muhurta | 21 | 180 | 185 |
| node | chart | 21 | 1.30 | 1.89 |
| wasm | chart | 21 | 1.98 | 2.57 |
