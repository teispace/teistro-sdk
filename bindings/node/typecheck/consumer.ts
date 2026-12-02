// A consumer of the generated types at maximum strictness (ADR-0023).
//
// Every `@ts-expect-error` below is a proof: TypeScript fails the check
// when the line it marks does *not* error, so a surface that stopped
// refusing a wrong usage fails here rather than in someone's application.
//
// Type-checked by `cargo xtask check-node`.

import type { Body, Graha, Status, TimeScale } from '../lib/catalogue.js';
import type { CalendarDate, Conventions, DeltaT, PositionRequest, ZoneResolution } from '../lib/types.js';
import type { IntlRender, Positions } from '../lib/blob.js';

// A catalogue member is its full key, everywhere.
const sun: Graha = 'graha.SUN';
const ketu: Graha = 'graha.KETU';
// A member from a newer library falls into the one arm every catalogue
// union carries, so a `switch` over it can be exhaustive.
const newer: Graha = 'unknown';

// @ts-expect-error a key that is not a graha
const notAGraha: Graha = 'graha.PLOOTO';
// @ts-expect-error the key of another kind
const wrongKind: Graha = 'rashi.ARIES';
// @ts-expect-error a bare member name is not a key
const bareName: Graha = 'SUN';

// Any other enum is its name in kebab case.
const ok: Status = 'OK';
const refused: Status = 'INVALID_ARG';
const ut1: TimeScale = 'UT1';
const node: Body = 'MEAN_NODE';
// @ts-expect-error not a status
const notAStatus: Status = 'invalid_arg';

/** Exhaustive over a closed union: adding a member breaks this on purpose. */
function scaleName(scale: TimeScale): string {
  switch (scale) {
    case 'UT1':
      return 'Universal Time';
    case 'TT':
      return 'Terrestrial Time';
    default: {
      const unreachable: never = scale;
      return unreachable;
    }
  }
}

/** A boundary struct is readonly: a result is a fact, not a variable. */
function describe(delta: DeltaT, zone: ZoneResolution, date: CalendarDate): string {
  // @ts-expect-error a result's fields cannot be written
  delta.seconds = 0;
  return `${delta.seconds} s by ${delta.model ?? 'the default model'}, ${
    zone.offsetSeconds
  } s in ${zone.tzdbVersion}, ${date.year}-${date.month}-${date.day}`;
}

/**
 * A field the library may not fill is an optional property, which is what
 * the addon carries on both sides, so it cannot be used without a check.
 */
function abbreviation(zone: ZoneResolution): string {
  // @ts-expect-error the abbreviation may be absent
  const bad: string = zone.abbreviation;
  return zone.abbreviation ?? '';
}

/** A decoded blob's columns are typed arrays, indexed with a check. */
function firstLongitude(positions: Positions): number {
  const cells = positions.cells;
  // `noUncheckedIndexedAccess` makes an index `number | undefined`.
  const first = cells.lon[0];
  return first ?? Number.NaN;
}

/** A rendered message's parts are what the schema says they are. */
function rendered(message: IntlRender): string {
  // @ts-expect-error the text is a string, not bytes
  const bytes: Uint8Array = message.text;
  return `${message.text} (${message.resolvedFrom}, ${message.warningCount} warnings)`;
}

/**
 * A position request names its bodies by key and its instants as numbers;
 * the counts and the presence flags the C struct carries are the
 * boundary's business, not a consumer's.
 */
/** The standard conventions, zeroed as they cross. */
const conventions: Conventions = { deltaTModel: 0, models: 0, deltaTSeconds: 0 };

function request(instants: readonly number[], bodies: readonly Body[]): PositionRequest {
  return { scale: 'UT1', frameBits: 0, speeds: true, sweep: false, jds: instants, bodies, conventions };
}

// @ts-expect-error `jdCount` is the boundary's bookkeeping, not a field
const withCount: PositionRequest = { scale: 'UT1', frameBits: 0, speeds: true, sweep: false, jds: [], bodies: [], jdCount: 0, conventions };
// @ts-expect-error a body is named by its key, not its id
const byId: PositionRequest = { scale: 'UT1', frameBits: 0, speeds: true, sweep: false, jds: [], bodies: [0], conventions };
// @ts-expect-error `speeds` is a boolean, not the integer the C struct holds
const byInteger: PositionRequest = { scale: 'UT1', frameBits: 0, speeds: 1, sweep: false, jds: [], bodies: [], conventions };

export {
  abbreviation,
  bareName,
  byId,
  byInteger,
  describe,
  firstLongitude,
  ketu,
  newer,
  node,
  notAGraha,
  notAStatus,
  ok,
  refused,
  rendered,
  request,
  scaleName,
  sun,
  ut1,
  withCount,
  wrongKind,
};
