/**
 * What an app pays on wasm (`05-testing/wasm-speed-measured.md`): the
 * calls an almanac or chart screen makes, timed over the wasm module and
 * over the Node addon in the same Node, request by request, so the gate
 * holds the module to a ratio of native code on one machine at one
 * commit. The requests are the app-speed page's, over the built-in
 * ephemeris, the only one a module carries.
 *
 * Usage: node speed.mjs <staged wasm package> <Node binding>
 *
 * Prints a JSON line a figure: `{ side, request, runs, median_ms, min_ms,
 * max_ms }`. Every run opens a fresh context, so the call memo starts
 * empty; `open` times the opening itself.
 */

import { resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [packageDir, nodeDir] = process.argv.slice(2);
if (!packageDir || !nodeDir) {
  console.error('usage: node speed.mjs <staged wasm package> <Node binding>');
  process.exit(2);
}
const entry = (dir) => import(pathToFileURL(resolve(dir, 'lib', 'index.js')).href);

/** Runs a figure gets: at least three, more while they stay under four seconds, at most 21. */
const MIN_RUNS = 3;
const MAX_RUNS = 21;
const SPEND_MS = 4000;

/** The app-speed binary's place and clock: Kathmandu, UTC+05:45. */
const PLACE = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
const OFFSET = 20700;
/** 1 January 2000, 06:00 UT, the chart's instant. */
const BIRTH = 2451545.25;

/** The requests, each a call on an open context, as the app-speed binary asks them. */
function requests(sdk) {
  const date = (year, month, day) => ({
    calendar: sdk.Calendar.Gregorian,
    year,
    eraYear: 0,
    month,
    day,
    resolution: sdk.Resolution.Defined,
    computedMonth: 0,
    computedDay: 0,
  });
  const days = (from, to) => ({ from, to, place: PLACE, utcOffsetSeconds: OFFSET });
  const day = (year, month, d) => ({ year, month, day: d });
  return {
    day: (ctx) => ctx.almanac.of(days(date(2026, 10, 20), date(2026, 10, 20))),
    month: (ctx) => ctx.almanac.of(days(date(2026, 9, 27), date(2026, 11, 7))),
    year: (ctx) => ctx.almanac.of(days(date(2026, 1, 1), date(2026, 12, 31))),
    festivals: (ctx) =>
      ctx.almanac.festivals({ ...days(date(2026, 1, 1), date(2026, 12, 31)), festivals: { rules: 'NEPAL' } }),
    changes: (ctx) =>
      ctx.almanac.changes({
        first: day(2026, 1, 1),
        last: day(2026, 12, 31),
        latitudeDeg: PLACE.latitude,
        longitudeDeg: PLACE.longitude,
        altitudeM: PLACE.altitude,
        utcOffsetSeconds: OFFSET,
      }),
    muhurta: (ctx) =>
      ctx.almanac.of({ ...days(date(2026, 11, 1), date(2027, 1, 29)), muhurta: { rules: 'RAMAN_MARRIAGE' } }),
    chart: (ctx) =>
      ctx.chart.found({
        instant: BIRTH,
        place: PLACE,
        utcOffsetSeconds: OFFSET,
        dashas: [sdk.DashaSystem.Vimshottari],
      }),
  };
}

const open = (sdk) => new sdk.Context({ profile: 'parashari-classical', locale: 'ne-Deva-NP', ephemeris: 'BUILTIN' });

/** One run's milliseconds: the call alone on a fresh context, or the opening for `open`. */
function once(sdk, call) {
  if (!call) {
    const started = performance.now();
    const ctx = open(sdk);
    const spent = performance.now() - started;
    ctx.dispose();
    return spent;
  }
  const ctx = open(sdk);
  try {
    const started = performance.now();
    call(ctx);
    return performance.now() - started;
  } finally {
    ctx.dispose();
  }
}

/** Rounded to the microsecond, as the app-speed records are. */
const ms = (value) => Math.round(value * 1000) / 1000;

function measure(side, sdk, request, call) {
  // One run untimed: the first call of a kind pays the engine's compile of
  // its code and the layer's first decode, which an app pays once, and
  // which held the first record's ranges open past either side's median.
  once(sdk, call);
  const runs = [];
  let spent = 0;
  while (runs.length < MIN_RUNS || (runs.length < MAX_RUNS && spent < SPEND_MS)) {
    const run = once(sdk, call);
    runs.push(run);
    spent += run;
  }
  runs.sort((a, b) => a - b);
  return {
    side,
    request,
    runs: runs.length,
    median_ms: ms(runs[runs.length >> 1]),
    min_ms: ms(runs[0]),
    max_ms: ms(runs[runs.length - 1]),
  };
}

const sides = [
  ['node', await entry(nodeDir)],
  ['wasm', await entry(packageDir)],
];
const asked = sides.map(([side, sdk]) => [side, sdk, requests(sdk)]);
for (const request of ['open', ...Object.keys(asked[0][2])]) {
  // Each request is timed on both sides before the next, so the two share
  // the machine's state.
  for (const [side, sdk, calls] of asked) {
    const figure = measure(side, sdk, request, calls[request]);
    console.log(JSON.stringify(figure));
  }
}
