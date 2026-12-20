# Timing the SDK on a low-end Android phone

Status: `built`, 2026-12-21 (#541, SR-120). The record is taken once a
release candidate, by hand, on a phone; no runner has one.

The consumer's reference low-end Android is a phone whose cores are all
Cortex-A53 or A55, with 3 to 4 GB of memory (a Samsung Galaxy A0x or a
Redmi A-series). An emulator on a Mac runs the Mac's own cores and says
nothing of such a phone (C913), so its record is a phone's.

## What the record is held to

`cargo xtask app-speed-device` reads the device's cores from
`/proc/cpuinfo` and stamps the record's `class`:

- `low-end` when every core is a Cortex-A53, A55 or A35;
- `emulator` when the kernel says it is one;
- `phone` otherwise.

A `low-end` record is gated like the desktop one, at twice its budget,
with every budget times 8: the upper end of the brief's estimate that
such a core is 5 to 8 times slower than an M2 Pro on one thread.
`app-speed-measured.md` prints, beside it, the ratio the phone
measured against the desktop record (the median over the gated
requests both hold), which settles C913.

## Taking the record

1. On the phone, turn on **Developer options** and **USB debugging**,
   connect it by cable, and accept the computer's key on the phone.
   `adb devices` lists it as `device`.
2. Point the harness at the Teimeris adapter: run from an SDK checkout
   with `TEISTRO_ADAPTER_DIR` naming the private adapter's `teistro`
   directory (`06-cicd/adapter-gate.md`), and the adapter's `sdk` link
   at the same checkout (`teistro/sdk.sh`).
3. Close other apps on the phone, keep it on its charger and let it
   cool, then run:

   ```sh
   cargo xtask app-speed-device android-arm64
   ```

   It cross-builds the adapter's app-speed binary with the engine's data
   built in, pushes it to `/data/local/tmp`, runs it, and writes
   `docs/05-testing/app-speed/android-arm64-<model>.json` and the page.
   It says `a low-end record` when every core qualifies.
4. Run `cargo xtask check-app-speed`. A median past its ceiling names
   the request; commit the record and the page together.
