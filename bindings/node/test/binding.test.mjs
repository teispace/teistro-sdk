// The Node binding end to end: the same scenario the C binding's smoke
// test walks, through the addon and the ergonomic layer.
//
// `cargo xtask check-node` builds the addon and runs this file. Node's own
// test runner and assertions only, so the binding's tests need no install.

import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';
import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
  Body,
  decodeProvenance,
  Calendar,
  ProviderCode,
  ProviderCodeById,
  LotById,
  RashiById,
  SahamById,
  ChartKind,
  ChartFrame,
  ChartLayout,
  Leap,
  Lilith,
  DashaSystem,
  Varga,
  altitude,
  ashauchRunning,
  at,
  date,
  ianaZone,
  returnsRequest,
  latitude,
  longitude,
  whenUnknown,
  Context,
  Era,
  Resolution,
  Scale,
  TeistroError,
  ZoneKind,
  abiVersion,
  buildInfo,
  canonicalFrame,
  catalogueVersion,
  defaultProfile,
  fixedOfJulianDay,
  julianDayOfFixed,
  nepalOfficial,
  packFrame,
  sdkVersion,
  unpackFrame,
  decodeDigest,
  tithiMonthNumber,
} from '../lib/index.js';
import * as catalogue from '../lib/catalogue.js';

/**
 * The fixture directory the gate names in `TEISTRO_FIXTURES`, and a reader
 * for the files in it — the same convention `blob.test.mjs` follows. An
 * environment variable and not an argument: `node --test` reads its
 * arguments as test files and hands a test file none of them.
 */
const fixtures = process.env.TEISTRO_FIXTURES ?? 'target/tsrb';
const read = (name) => new Uint8Array(readFileSync(join(fixtures, name)));

/** A context with the analytic test provider; every test builds its own. */
function context(options = {}) {
  return new Context({ testProvider: true, profile: 'nepali-drik', locale: 'ne-Deva-NP', ...options });
}

/** A Gregorian date as the boundary takes one. */
function gregorian(year, month, day) {
  return {
    calendar: Calendar.Gregorian,
    year,
    eraYear: 0,
    month,
    day,
    resolution: Resolution.Defined,
    computedMonth: 0,
    computedDay: 0,
  };
}

test('the addon and the types were generated for the same ABI', () => {
  assert.equal(abiVersion(), 6);
  assert.equal(catalogueVersion(), 1);
  assert.equal(defaultProfile(), 'parashari-classical');
  assert.match(sdkVersion(), /^\d+\.\d+\.\d+(?:-(?:alpha|beta|rc)(?:\.\d+)?)?$/u);
});

/**
 * SR-102 and SR-113: the Moon rises by `day.moonrise`, the almanacs' upper
 * limb with refraction, not by the day's sunrise; and the dip of
 * `day.horizon` lowers both bodies' horizons.
 */
test('the moon rises by its own convention and the horizon model dips both', () => {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  // Over the built-in sky, whose Moon has her real distance; read before
  // the context is disposed.
  const of = (settings) => {
    const each = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN', settings });
    try {
      const [one] = each.almanac.of({ from: gregorian(2026, 1, 5), to: gregorian(2026, 1, 5), place, utcOffsetSeconds: 20700 });
      return { day: { ...one.day }, rise: one.moonEvents.find((event) => event.kind === 'RISE').instant };
    } finally {
      each.dispose();
    }
  };
  const own = of({});
  const centre = of({ day: { moonrise: { kind: 'NAMED', which: 'CENTRE_REFRACTION' } } });
  assert.equal(own.day.sunrise, centre.day.sunrise, 'the day keeps its sunrise');
  const later = (centre.rise - own.rise) * 86400;
  assert.ok(later > 55 && later < 110, `${later} s`);
  const dipped = of({ day: { horizon: { dip: 'REFRACTED' } } });
  assert.equal(dipped.day.convention, 'CENTRE_REFRACTION');
  assert.ok(dipped.day.sunrise < own.day.sunrise, 'the dipped horizon is cleared sooner');
  assert.ok(dipped.rise < own.rise, 'and the Moon clears it sooner too');
  assert.throws(
    () => of({ day: { moonrise: { kind: 'CUSTOM', altitude_deg: 91 } } }),
    (error) => /^(settings\.)?day\.moonrise$/u.test(error.field),
  );
});

test('a context resolves its settings and reports them', () => {
  const ctx = context();
  assert.equal(ctx.profile, 'nepali-drik');
  assert.equal(ctx.intl.locale, 'ne-Deva-NP');
  assert.match(ctx.settingsHash, /^[0-9a-f]{64}$/u);
  assert.equal(ctx.settings.frame.zodiac, 'SIDEREAL');
  assert.equal(ctx.settings.schema, 1);

  // A patch over the profile changes the settings and therefore the hash.
  const patched = context({ settings: { frame: { zodiac: 'TROPICAL' } } });
  assert.equal(patched.settings.frame.zodiac, 'TROPICAL');
  assert.notEqual(patched.settingsHash, ctx.settingsHash);

  // The default profile is the one `defaultProfile()` names.
  assert.equal(new Context({ testProvider: true }).profile, defaultProfile());

  // An older name opens the profile it names, and the answer says the id.
  const named = context({ profile: 'nepali-default' });
  assert.equal(named.profile, 'nepali-drik');
  assert.equal(named.settingsHash, ctx.settingsHash);
});

test('coverage is the range as data (SR-136)', () => {
  const coverage = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' }).coverage();
  assert.equal(new Context({ profile: 'nepali-committee' }).coverage().ephemeris, undefined);
  const { first, last, fromJd, toJd } = coverage.ephemeris;
  assert.deepEqual([first.year, first.month, first.day], [1800, 1, 1]);
  assert.deepEqual([last.year, last.month, last.day], [2399, 12, 31]);
  assert.ok(fromJd < toJd);
  assert.ok(coverage.bikramSambat.officialFirstYear <= 2083);
  assert.deepEqual(coverage.holidays[0], { set: 'NEPAL_GAZETTE', years: [2076, 2077, 2078, 2079, 2080, 2081, 2082, 2083] });
  assert.ok(Object.isFrozen(coverage));
});

test('a consumer profile is named, explained, locked and checked', () => {
  // SR-109: a profile of the caller's own, named like a shipped one.
  const house = {
    schema: 1, id: 'house', version: 2, extends: 'nepali-drik', mark: 'VERIFIED',
    patch: { frame: { node: 'TRUE' } },
    citations: { 'frame.node': { text: 'our editors', reference: 'style guide §2' } },
    locks: ['frame.node'],
  };
  const ctx = context({ profile: 'house', profiles: [house] });
  assert.equal(ctx.profile, 'house');
  const [node] = ctx.explainSettings({ knobs: ['frame.node'] }).knobs;
  assert.deepEqual([node.layer, node.profile, node.value], ['CONSUMER', 'house', 'TRUE']);
  assert.deepEqual(node.citation, { text: 'our editors', reference: 'style guide §2' });
  assert.throws(
    () => ctx.withSettings({ frame: { node: 'MEAN' } }),
    (error) => error instanceof TeistroError && error.field === 'settings.frame.node',
  );
  const checked = ctx.checkProfile({ ...house, id: 'house.daily', extends: 'house', patch: {}, locks: [] });
  assert.deepEqual([checked.id, checked.version], ['house.daily', 2]);
  assert.equal(createHash('sha256').update(checked.canonical).digest('hex'), checked.hash);
  assert.throws(
    () => ctx.checkProfile({ ...house, id: 'house.daily', extends: 'house', patch: { frame: { node: 'MEAN' } } }),
    (error) => error instanceof TeistroError && error.field === 'profile.patch.frame.node',
  );
  assert.throws(
    () => context({ profiles: [{ ...house, extends: 'nowhere' }] }),
    (error) => error instanceof TeistroError && error.field === 'options.profiles_json[0].extends',
  );
});

test('explainSettings names each knob\'s layer and source, and diffSettings where two contexts part', () => {
  // The context's own patch is its layer, a per-call patch the request's.
  const ctx = context({ settings: { frame: { node: 'TRUE' } } });
  const derived = ctx.withSettings({ day: { ghati_reckoning: 'PROPORTIONAL' } });
  const explained = derived.explainSettings();
  const knob = (name) => explained.knobs.find((one) => one.knob === name);
  assert.equal(explained.profile, 'nepali-drik');
  assert.equal(explained.settingsHash, derived.settingsHash);
  assert.deepEqual(
    ['frame.node', 'day.ghati_reckoning', 'frame.centre', 'output.precision'].map((name) => knob(name).layer),
    ['CONTEXT', 'REQUEST', 'PROFILE', 'ROOT'],
  );
  assert.equal(knob('frame.node').citation, null, 'a patch is the caller\'s choice');
  assert.equal(knob('frame.centre').profile, 'nepali-drik');
  assert.equal(typeof knob('frame.centre').citation.reference, 'string');
  assert.equal(knob('frame.siddhanta').moves, 'SKY');
  // The note in the context's locale, Nepali here.
  assert.match(knob('frame.node').effect, /राहु/);
  // SR-117: where a settings screen shows it, its values named, its rules and its measured size.
  const node = knob('frame.node');
  assert.deepEqual([knob('frame.zodiac').tier, knob('frame.precession').tier], ['BASIC', 'EXPERT']);
  assert.equal(node.values.kind, 'CLOSED');
  assert.deepEqual(node.values.choices.map((one) => one.key), ['MEAN', 'TRUE']);
  assert.ok(node.values.choices.every((one) => one.label && one.label !== one.key));
  assert.ok(knob('frame.centre').incompatible.includes('siddhanta-topocentric'));
  assert.deepEqual([node.size.unit, node.size.value], ['ARCMIN', 'TRUE']);
  assert.ok(node.size.largest > node.size.typical);
  assert.equal(knob('output.precision').size, null);
  // A shipped profile cites every knob.
  const shipped = context();
  assert.ok(shipped.explainSettings().knobs.every((one) => one.citation !== null));
  // A selection keeps the document's order; an unknown knob is named.
  assert.deepEqual(
    shipped.explainSettings({ knobs: ['day.sunrise', 'frame'] }).knobs.map((one) => one.knob).slice(0, 2),
    ['frame.zodiac', 'frame.ayanamsha'],
  );
  assert.throws(() => shipped.explainSettings({ knobs: ['frame.nod'] }), (e) => e.field === 'knobs[0]');
  assert.throws(() => shipped.explainSettings({ knobs: 'frame' }), TypeError);

  const committee = new Context({ profile: 'nepali-committee' });
  const drik = new Context({ profile: 'nepali-drik' });
  const diff = committee.diffSettings(drik);
  assert.equal(diff.otherProfile, 'nepali-drik');
  assert.deepEqual(
    diff.knobs.map((one) => one.knob),
    ['frame.ayanamsha', 'frame.centre', 'frame.siddhanta', 'panchanga.lagna_table'],
  );
  assert.deepEqual(committee.diffSettings(committee).knobs, []);
  assert.throws(() => committee.diffSettings({}), TypeError);
  for (const one of [ctx, derived, shipped, committee, drik]) one.dispose();
});

test('withSettings derives a context under a patch and leaves its parent as it was', () => {
  const at = {
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const moon = (sdk) => sdk.chart.found(at).grahas.find((g) => g.graha === 'graha.MOON').longitudeDeg;
  const ctx = context();
  const hash = ctx.settingsHash;
  const answer = moon(ctx);

  const tropical = ctx.withSettings({ frame: { zodiac: 'TROPICAL' } }, 'en-Latn');
  assert.equal(tropical.settings.frame.zodiac, 'TROPICAL');
  assert.equal(tropical.profile, 'nepali-drik', 'the parent\'s profile id is kept');
  assert.equal(tropical.intl.locale, 'en-Latn');
  // A tropical Moon is the sidereal one plus the ayanamsha, some 23 degrees.
  assert.ok(Math.abs(moon(tropical) - answer) > 20, `${moon(tropical)} and ${answer}`);
  // The same settings a context built with the patch resolves.
  assert.equal(tropical.settingsHash, context({ settings: { frame: { zodiac: 'TROPICAL' } } }).settingsHash);
  // A patch over a derived context is laid over its settings in turn.
  const mean = tropical.withSettings({ frame: { node: 'MEAN' } });
  assert.deepEqual([mean.settings.frame.zodiac, mean.settings.frame.node], ['TROPICAL', 'MEAN']);

  // The parent is unchanged.
  assert.equal(ctx.settings.frame.zodiac, 'SIDEREAL');
  assert.equal(ctx.settingsHash, hash);
  assert.equal(ctx.intl.locale, 'ne-Deva-NP');
  assert.equal(moon(ctx), answer);

  // A refusal names the knob under `settings`.
  assert.throws(
    () => ctx.withSettings({ frame: { nod: 'MEAN' } }),
    (error) => error instanceof TeistroError && error.field === 'settings.frame.nod',
  );
  assert.throws(() => ctx.withSettings('frame'), TypeError);

  // Either may be disposed first.
  ctx.dispose();
  assert.equal(tropical.settings.frame.zodiac, 'TROPICAL');
  tropical.dispose();
  mean.dispose();
});

test('a varga scheme the settings choose places the chart, and a broken row is refused by its field', () => {
  // Kashinatha's hora (Narasimha Rao 2003; `03-design/varga-schemes.md`):
  // each sign's two halves, as sign indices.
  const kashinatha = [[7, 0], [1, 6], [5, 2], [3, 4], [4, 3], [2, 5], [6, 1], [0, 7], [11, 8], [9, 10], [10, 9], [8, 11]];
  const signs = Object.values(catalogue.Rashi);
  const ctx = context({ settings: { vargas: { schemes: { D2: { kind: 'NAMED', which: 'KASHINATHA' } } } } });
  const at = { instant: 2451545, place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const [hora] = ctx.chart.found({ ...at, vargas: [Varga.D2] }).vargas;
  assert.equal(hora.varga, 'varga.D2');
  for (const { at: placed } of hora.grahas) {
    assert.equal(placed.sign, signs[kashinatha[signs.indexOf(placed.rashi)][placed.part]]);
  }
  ctx.dispose();
  const broken = { kind: 'CUSTOM', classifier: 'ALL', groups: [{ spans: { spans: 'EQUAL' }, map: { map: 'LISTED', signs: [0] } }] };
  assert.throws(
    () => context({ settings: { vargas: { schemes: { D9: broken } } } }),
    (error) => error instanceof TeistroError && /vargas\.schemes\.D9\.groups\[0\]\.map\.signs/u.test(error.message),
  );
});

test('a context derived over an ephemeris written in JavaScript outlives its parent', () => {
  const { calls, provider } = jsProvider();
  const ctx = new Context({ provider, profile: 'nepali-drik' });
  const derived = ctx.withSettings({ frame: { node: 'MEAN' } });
  ctx.dispose();
  const positions = derived.positions({ instants: [2451545.0], bodies: [Body.Sun] });
  assert.equal(calls.length, 1, 'the parent\'s provider answers the derived context');
  assert.equal(positions.provenance.provider.name, 'a-provider-in-javascript');
  derived.dispose();
});

test('a short tag finds the locale it means, and says which', () => {
  const ctx = context({ locale: 'ne' });
  assert.equal(ctx.intl.locale, 'ne-Deva-NP');
  assert.equal(ctx.intl.lookupLocale('sa'), 'sa-Deva');
  assert.equal(ctx.intl.locale, 'ne-Deva-NP', 'a lookup changes nothing');
  ctx.intl.locale = 'hi';
  assert.equal(ctx.intl.locale, 'hi-Deva-IN');
  for (const tag of ['de', 'hi-Latn']) {
    assert.throws(() => ctx.intl.lookupLocale(tag), (error) => error.field === 'locale');
    assert.throws(() => { ctx.intl.locale = tag; }, (error) => error.field === 'locale');
  }
  assert.equal(ctx.intl.locale, 'hi-Deva-IN', 'a refused tag leaves the locale');
});

test('a tithi says its number in the month', () => {
  assert.equal(tithiMonthNumber(catalogue.Tithi.ShuklaPratipada), 1);
  assert.equal(tithiMonthNumber(catalogue.Tithi.Purnima), 15);
  assert.equal(tithiMonthNumber(catalogue.Tithi.KrishnaPratipada), 16);
  assert.equal(tithiMonthNumber(catalogue.Tithi.Amavasya), 30);
  assert.throws(() => tithiMonthNumber('tithi.NO_SUCH'), TypeError);
});

test('a day says the clock it was read on, and a digest keeps it', () => {
  const ctx = context();
  const place = { latitude: 40.7128, longitude: -74.006, altitude: 10 };
  const from = gregorian(2026, 10, 31);
  const zone = ianaZone('America/New_York');
  const zoned = ctx.almanac.inZone({ from, to: gregorian(2026, 11, 2), place, zone });
  assert.deepEqual([...zoned].map((day) => day.utcOffsetSeconds), [-14400, -18000, -18000]);
  const stated = ctx.almanac.of({ from, to: from, place, utcOffsetSeconds: 20700 });
  assert.equal(stated.at(0).utcOffsetSeconds, 20700);
  const digest = decodeDigest(ctx.almanac.digest({ from, days: 3, place, zone }));
  assert.deepEqual([...digest.clock.utcOffsetSeconds], [-14400, -18000, -18000]);
  assert.throws(
    () => ctx.almanac.digest({ from, days: 3, place, zone, utcOffsetSeconds: 0 }),
    (error) => error.field === 'digest.zone',
  );
  assert.throws(() => ctx.almanac.digest({ from, days: 3, place }), TypeError);
});

test('a pack loads at runtime and lays its record over the one standing', () => {
  // The fixture pack is the base locale's, so this context reads that one:
  // a record is a locale's, and loading into `en-Latn` does not touch what
  // `ne-Deva-NP` says of the same key.
  const ctx = context({ locale: 'en-Latn' });
  const before = ctx.intl.entity('graha.SUN');
  assert.ok(before.name, 'the engine names the Sun');
  assert.equal(before.forms.phala, undefined);

  const loaded = ctx.intl.loadPack(read('overlay.tpack'));
  assert.equal(loaded.entries, 1);
  assert.equal(loaded.replaced, 0, 'nothing was thrown away');
  assert.equal(loaded.merged, 1, 'the record kept what the pack did not carry');
  assert.equal(loaded.locale, 'en-Latn');
  assert.match(loaded.sha256, /^[0-9a-f]{64}$/u);

  // The form the pack brought answers, and the shipped name still does.
  // A record's forms are an open set, so a form no locale of `i18n/`
  // carries is reached through `forms` rather than by a named field.
  const after = ctx.intl.entity('graha.SUN');
  assert.equal(after.forms.phala, 'a reading of the Sun');
  assert.equal(after.name, before.name);
  assert.equal(after.forms.name, before.name, 'the map carries the named ones too');

  // Bytes are bytes whatever holds them: a browser has no `Buffer`, and
  // `fetch` hands back an `ArrayBuffer`.
  const file = read('overlay.tpack');
  const buffer = file.buffer.slice(file.byteOffset, file.byteOffset + file.byteLength);
  assert.equal(ctx.intl.loadPack(buffer).entries, 1);
  assert.throws(() => ctx.intl.loadPack('overlay.tpack'), /bytes: expected bytes/u);
});

test('the Surya Siddhanta opens by name, and its chart says which parts are the text\'s', () => {
  // A classical astronomy's chart is the text's throughout
  // (docs/03-design/classical-chart.md), and the envelope says so, where a
  // modern chart's says nothing.
  const at = {
    instant: 2447995.4895833335,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const text = new Context({
    profile: 'surya-siddhanta',
    ephemeris: catalogue.Ephemeris.SuryaSiddhanta,
  });
  assert.deepEqual(
    { ...text.chart.found(at).provenance.deviation },
    {
      model: 'SURYA_SIDDHANTA',
      detail: "the zodiac, the places, the angles and the day are the provider's own",
    },
  );
  text.dispose();
  const modern = context();
  assert.equal(modern.chart.found(at).provenance.deviation, null);
  modern.dispose();
});

test('a chart handed out alone carries its own hash, and the batch the list\'s', () => {
  // STATUS 2h: a batch's provenance hashes the list, and a chart of it the
  // value it holds, which is what a stored chart is checked against.
  const ctx = context();
  const batch = ctx.chart.foundMany({
    instants: [2451545.0, 2451546.0],
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  });
  const [first, second] = [batch.at(0).provenance, batch.at(1).provenance];
  assert.equal(new Set([first.contentHash, second.contentHash, batch.provenance.contentHash]).size, 3);
  assert.equal(first.settingsHash, batch.provenance.settingsHash);
  assert.deepEqual(decodeProvenance(JSON.parse(batch.provenanceJson)), { ...batch.provenance });
  assert.throws(
    () => decodeProvenance({ ...JSON.parse(batch.provenanceJson), confidence: 'MAYBE' }),
    TypeError,
  );
});

test('a chart carries the sphuta drishti by degree and the rashi drishti by sign', () => {
  const ctx = context();
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const batch = ctx.chart.foundMany({ instants: [2451545.0, 2451546.0], ...at, aspects: true });
  for (const chart of [batch.at(0), batch.at(1)]) {
    // The seven at the eight others, zeros included, and no node looks.
    assert.equal(chart.sphutaDrishti.length, 7 * 8);
    assert.ok(chart.sphutaDrishti.every((g) => g.from !== 'graha.RAHU' && g.from !== 'graha.KETU' && g.from !== g.to));
    assert.ok(chart.sphutaDrishti.every((g) => g.virupas >= 0 && g.virupas < 90));
    // Each body's sign reaches three, and each of them reaches back.
    assert.equal(chart.rashiDrishti.length, 9);
    assert.ok(chart.rashiDrishti.every((r) => r.signs.length === 3));
  }
  assert.notDeepEqual(batch.at(0).sphutaDrishti, batch.at(1).sphutaDrishti, 'each chart its own rows');
  const bare = ctx.chart.found({ instant: 2451545.0, ...at });
  assert.deepEqual([bare.sphutaDrishti, bare.rashiDrishti], [[], []], 'nothing unless asked');
});

test('an almanac keeps each day\'s rows of a per-day list by range', () => {
  const ctx = context();
  const week = ctx.almanac.of({
    from: { calendar: Calendar.Gregorian, year: 2024, eraYear: 0, month: 6, day: 17, resolution: Resolution.Defined, computedMonth: 0, computedDay: 0 },
    to: { calendar: Calendar.Gregorian, year: 2024, eraYear: 0, month: 6, day: 19, resolution: Resolution.Defined, computedMonth: 0, computedDay: 0 },
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  });
  assert.equal(week.length, 3);

  // The rows of a per-day list are one run inside a column the whole
  // batch shares, and the batch knows where each day's run begins.
  const [start, end] = week.range('kaalas', 0);
  assert.ok(start <= end, `${start} to ${end}`);
  assert.equal(end - start, week.at(0).kaalas.length, 'the run is that day\'s rows');
  const [nextStart] = week.range('kaalas', 1);
  assert.equal(nextStart, end, 'one day\'s run ends where the next begins');
});

test('a refusal carries its status, its field and its hint', () => {
  const ctx = context();
  assert.throws(
    () => ctx.keys.id('graha.SUNN'),
    (error) => {
      assert.ok(error instanceof TeistroError, 'a TeistroError, not a bare Error');
      assert.equal(error.status, 'UNSUPPORTED');
      assert.equal(error.code, -6);
      assert.equal(error.detail, 'UNKNOWN_KEY');
      assert.match(error.hint, /did you mean `SUN`/u);
      assert.match(String(error), /TeistroError \[UNSUPPORTED\]/u);
      return true;
    },
  );
  // No context exists to keep these refusals, so the record crosses whole
  // from the call that failed (`ffi-abi-and-api-description.md` §6.1).
  assert.throws(
    () => new Context({ profile: 'vedic-classic' }),
    (error) => {
      assert.ok(error instanceof TeistroError, 'a TeistroError, not a bare Error');
      assert.equal(error.status, 'UNSUPPORTED');
      assert.match(error.message, /no shipped profile `vedic-classic`/u);
      assert.equal(error.field, 'profile');
      assert.match(error.hint, /parashari-classical/u);
      return true;
    },
  );
  assert.throws(
    () => context({ locale: 'xx-Latn' }),
    (error) => error.field === 'locale' && /ne-Deva-NP/u.test(error.hint),
  );
  assert.throws(
    () => ctx.calendar.fixedOf(gregorian(2023, 2, 29)),
    (error) => error.detail === 'NONEXISTENT_DATE' && error.status === 'INVALID_ARG',
  );
});

test('a date converts into Bikram Sambat with its era and its resolution', () => {
  const ctx = context();
  const date = gregorian(2015, 4, 14);
  const bs = ctx.calendar.convert(date, Calendar.BikramSambat);
  assert.equal(bs.year, 2072);
  assert.equal(bs.month, 1);
  assert.equal(bs.day, 1);
  assert.equal(bs.era, Era.Vikrama);
  assert.equal(bs.eraYear, 2072);
  assert.equal(bs.resolution, Resolution.Tabular, 'inside the official table');

  const fixed = ctx.calendar.fixedOf(date);
  assert.equal(fixed, 735702);
  assert.equal(ctx.calendar.weekdayOf(date), 2, 'a Tuesday');
  assert.equal(ctx.calendar.dateOf(Calendar.Gregorian, fixed).era, Era.CommonEra);
  assert.equal(ctx.calendar.monthLength(Calendar.Gregorian, 2024, 2), 29);
  assert.equal(ctx.calendar.isLeap(Calendar.Gregorian, 2024), true);
  assert.equal(julianDayOfFixed(fixed), 2457126.5);
  assert.deepEqual(fixedOfJulianDay(2457126.75), { value: fixed, fraction: 0.25 });
});

/**
 * Bikram Sambat arithmetic (`03-design/calendar-bikram-sambat.md` §11): a
 * 32nd a month on under each rule, and an age counted from a 32nd.
 */
test('a Bikram Sambat date adds and an age is counted', () => {
  const ctx = context();
  const bs = (y, m, d) => ({ ...gregorian(y, m, d), calendar: Calendar.BikramSambat });
  const jestha = bs(2081, 2, 32);
  const ashadh = ctx.calendar.monthLength(Calendar.BikramSambat, 2081, 3);
  assert.equal(ashadh, 31);
  const constrained = ctx.calendar.add(jestha, { months: 1 });
  assert.deepEqual([constrained.month, constrained.day], [3, 31]);
  const carried = ctx.calendar.add(jestha, { months: 1 }, catalogue.Overflow.Carry);
  assert.deepEqual([carried.month, carried.day], [4, 1]);
  assert.throws(
    () => ctx.calendar.add(jestha, { months: 1 }, catalogue.Overflow.Reject),
    (e) => e instanceof TeistroError && e.field === 'day',
  );
  assert.deepEqual(ctx.calendar.between(bs(2050, 2, 32), bs(2082, 2, 31)), { years: 32, months: 0, days: 0 });
  assert.deepEqual(ctx.calendar.between(bs(2081, 7, 10), bs(2050, 1, 15)), { years: -31, months: -5, days: -26 });
  assert.ok(Object.isFrozen(ctx.calendar.between(jestha, jestha)));
  ctx.dispose();
});

/**
 * The Kirat Yele Sambat (SR-96): 15 January 2026 was Magh 1, 2082 BS, the
 * first day of Kirati Sambat 5086 (Kantipur); the day before closed 5085;
 * `calendars.kirat_yele` chooses Regmi's epoch from Yalambar; an era the
 * Bikram Sambat cannot give is refused by its field.
 */
test('a Bikram Sambat date is viewed in the Kirat Yele Sambat', () => {
  const ctx = context();
  const bs = (y, m, d) => ctx.calendar.convert(gregorian(y, m, d), Calendar.BikramSambat);
  const magh = bs(2026, 1, 15);
  assert.deepEqual([magh.year, magh.month, magh.day], [2082, 10, 1]);
  const yele = ctx.calendar.inEra(magh, Era.KiratYele);
  assert.deepEqual([yele.era, yele.eraYear, yele.year, yele.month, yele.day], [Era.KiratYele, 5086, 2082, 10, 1]);
  assert.equal(ctx.calendar.inEra(bs(2026, 1, 14), Era.KiratYele).eraYear, 5085);
  assert.equal(ctx.calendar.inEra(magh, Era.Vikrama).eraYear, 2082);
  const regmi = context({ settings: { calendars: { kirat_yele: 'YALAMBAR' } } });
  assert.equal(regmi.calendar.inEra(magh, Era.KiratYele).eraYear, 3805);
  assert.throws(
    () => ctx.calendar.inEra(magh, Era.Hijri),
    (e) => e instanceof TeistroError && e.field === 'era',
  );
  regmi.dispose();
  ctx.dispose();
});

test('a Nepali birth time resolves with the metadata a stored chart keeps', () => {
  const ctx = context();
  const civil = {
    date: gregorian(1986, 1, 1),
    time: { hour: 0, minute: 20, second: 0, hasTime: true, nanos: 0 },
  };
  const zone = { kind: ZoneKind.Iana, offsetSeconds: 0, longitudeDeg: 0, zone: 'Asia/Kathmandu' };
  const resolved = ctx.time.resolve(civil, zone);
  assert.ok(Math.abs(resolved.instantJdUtc - 2446431.2743056) < 1e-6);
  assert.equal(resolved.offsetSeconds, 20700, '+05:45, the offset that began that midnight');
  assert.equal(resolved.era, 'CURRENT');
  assert.equal(resolved.source, 'IANA');
  assert.equal(resolved.timeKnown, true);
  assert.deepEqual(resolved.warnings, []);
  assert.match(resolved.tzdbVersion, /^20\d\d[a-z]$/u);

  const back = ctx.time.civilOf(resolved.instantJdUtc, zone, Calendar.Gregorian);
  assert.equal(back.civil.date.year, 1986);
  assert.equal(back.civil.time.minute, 20);
  assert.equal(back.civil.time.hasTime, true);
  assert.equal(back.resolution.offsetSeconds, 20700);

  const unknown = { kind: ZoneKind.Iana, offsetSeconds: 0, longitudeDeg: 0, zone: 'Asia/Kathmandou' };
  assert.throws(() => ctx.time.resolve(civil, unknown), (error) => error instanceof TeistroError);
});

test('the time scales convert with what they applied', () => {
  const ctx = context();
  const tt = ctx.time.convert(2451544.5, Scale.Utc, Scale.Tt);
  assert.ok(Math.abs(tt.deltaTSeconds - 64.184) < 1e-9, 'exact through the leap-second table');
  assert.equal(tt.deltaTSource, 'LEAP_SECONDS');
  assert.equal(tt.deltaTModel, 'TABLE_THEN_MODEL');
  assert.ok(Math.abs(tt.jd - (2451544.5 + 64.184 / 86400)) < 1e-12);
  const back = ctx.time.convert(tt.jd, Scale.Tt, Scale.Utc);
  assert.ok(Math.abs(back.jd - 2451544.5) < 1e-9);

  const delta = ctx.time.deltaT(2451544.5);
  assert.ok(Math.abs(delta.seconds - 63.83) < 0.02);
  assert.equal(delta.source, 'TABLE');
  assert.throws(() => ctx.time.deltaT(Number.NaN), /expected a finite number/u);
});

test('positions come back in the frame asked for, decoded on first use', () => {
  const ctx = context();
  const frame = ctx.frame.canonical();
  assert.equal(frame.centre, 'GEOCENTRIC');
  assert.equal(frame.coordinates, 'ECLIPTIC');
  assert.equal(frame.sidereal, false);
  assert.equal(frame.ayanamsha, undefined, 'a tropical frame carries none');
  assert.deepEqual(unpackFrame(packFrame(frame)), frame, 'the packing round-trips');
  // And through the area a consumer with a context reaches for, which is
  // a different path to the same answer.
  assert.equal(ctx.frame.pack(frame), packFrame(frame));
  assert.deepEqual(ctx.frame.unpack(ctx.frame.pack(frame)), frame);

  const positions = ctx.positions({
    instants: [2451545.0, 2451546.0],
    bodies: [Body.Sun, Body.Moon, Body.Mars],
  });
  assert.deepEqual(positions.bodies, ['SUN', 'MOON', 'MARS']);
  assert.deepEqual(Array.from(positions.instants), [2451545, 2451546]);
  assert.equal(positions.scale, 'UT1');
  assert.equal(positions.cells.length, 6, 'two instants by three bodies');

  const sun = positions.at(0, 0);
  assert.ok(sun.longitude >= 0 && sun.longitude < 360);
  assert.equal(sun.status, 0);
  assert.ok(
    Math.abs(positions.at(0, 1).longitudeSpeed) > Math.abs(sun.longitudeSpeed),
    'the Moon moves faster than the Sun',
  );
  assert.throws(() => positions.at(2, 0), RangeError);

  assert.ok(positions.steps.every((step) => typeof step.name === 'string'));
  assert.equal(positions.provenance.profile, 'nepali-drik');
  assert.equal(positions.provenance.calculationVersion, 3);
  assert.equal(positions.provenance.settingsHash, ctx.settingsHash);
  assert.equal(
    positions.provenance.provider.frame,
    'GEOCENTRIC/OF_DATE/ECLIPTIC/TROPICAL/APPARENT',
  );

  // The same request twice gives the same bytes: the result is a fact.
  const again = ctx.positions({
    instants: [2451545.0, 2451546.0],
    bodies: [Body.Sun, Body.Moon, Body.Mars],
  });
  assert.deepEqual(Buffer.from(again.bytes), Buffer.from(positions.bytes));

  // Without an ephemeris the call is a missing capability naming the
  // option a consumer sets -- `ephemeris`, which this binding spells the
  // way the other two do, and not the C entry point they have no access
  // to. The hint says what to pass, so the refusal is actionable here.
  const bare = new Context({});
  assert.throws(
    () => bare.positions({ instants: [2451545.0], bodies: [Body.Sun] }),
    (error) =>
      error.status === 'CAPABILITY' &&
      error.field === 'ephemeris' &&
      error.hint.includes('BUILTIN'),
  );
  assert.throws(() => ctx.positions({ instants: [], bodies: [Body.Sun] }), TypeError);
  assert.throws(() => ctx.positions({ instants: [Number.NaN], bodies: [Body.Sun] }), TypeError);
  assert.throws(() => ctx.positions({ instants: [2451545.0], bodies: ['graha.PLOOTO'] }), Error);
});

test('the locale engine renders typed parameters, and says where from', () => {
  const ctx = context();
  const rendered = ctx.intl.render('sdk.reason.grahaInBhava', {
    graha: { $entity: 'graha.JUPITER' },
    bhava: 7,
  });
  assert.equal(rendered.resolvedFrom, 'ne-Deva-NP');
  assert.equal(rendered.isFallback, false);
  assert.equal(rendered.isOverride, false);
  assert.deepEqual(rendered.warnings, []);
  assert.match(rendered.text, /७/u, 'the Nepali numeral seven');
  assert.equal(String(rendered), rendered.text);
  assert.equal(ctx.intl.has('sdk.reason.grahaInBhava'), true);
  assert.equal(ctx.intl.has('sdk.nope.missing'), false);

  // A missing message renders as its key with a warning, never an error.
  const missing = ctx.intl.render('sdk.nope.missing');
  assert.equal(missing.resolvedFrom, null);
  assert.ok(missing.warnings.length > 0);

  ctx.intl.locale = 'en-Latn';
  assert.equal(ctx.intl.locale, 'en-Latn');
  const english = ctx.intl.render('sdk.reason.grahaInBhava', {
    graha: { $entity: 'graha.JUPITER' },
    bhava: 7,
  });
  assert.match(english.text, /Jupiter/u);
  assert.throws(() => {
    ctx.intl.locale = 'fr-Latn';
  }, /sa-Deva/u);
  assert.throws(
    () => ctx.intl.render('sdk.reason.grahaInBhava', 'not an object'),
    (error) => error.status === 'INVALID_ARG' && error.field === 'params_json',
  );
});

test('a rendered message carries its markup in parts, and plain text in one', () => {
  const ctx = context();
  ctx.intl.locale = 'en-Latn';
  // `sdk.reason.lordship` is one of the two shipped messages that use
  // MF2 markup. Without the parts a renderer can only ever print the
  // text, which is why the message may as well not have had the tag.
  const rich = ctx.intl.render('sdk.reason.lordship', {
    graha: { $entity: 'graha.JUPITER' },
    bhava: 5,
  });
  assert.equal(rich.text, 'Jupiter rules house 5');
  assert.deepEqual(rich.parts, [
    { type: 'markup', kind: 'open', name: 'b', options: {} },
    { type: 'text', value: 'Jupiter' },
    { type: 'markup', kind: 'close', name: 'b', options: {} },
    { type: 'text', value: ' rules house 5' },
  ]);
  // A renderer that knows no tag joins the text parts and loses nothing.
  const joined = rich.parts
    .filter((part) => part.type === 'text')
    .map((part) => part.value)
    .join('');
  assert.equal(joined, rich.text);

  // A message with no markup is the one text part, made here rather than
  // carried: the boundary sends nothing for it.
  const plain = ctx.intl.render('sdk.reason.grahaInBhava', {
    graha: { $entity: 'graha.JUPITER' },
    bhava: 7,
  });
  assert.deepEqual(plain.parts, [{ type: 'text', value: plain.text }]);
});

test('a quantity is its own type, and its constructor checks the range', () => {
  const ctx = context();
  assert.equal(latitude(27.7172), 27.7172, 'a branded number is a number at run time');
  assert.throws(() => latitude(91), RangeError);
  assert.throws(() => longitude(-181), RangeError);
  assert.throws(() => altitude(20000), RangeError);
  assert.throws(() => latitude(Number.NaN), TypeError);
  assert.throws(() => longitude('85.3'), TypeError);

  // The place reaches the boundary and comes back through the frame.
  const positions = ctx.positions({
    instants: [2451545.0],
    bodies: [Body.Sun],
    observer: {
      latitudeDeg: latitude(27.7172),
      longitudeDeg: longitude(85.324),
      altitudeM: altitude(1400),
    },
  });
  assert.equal(positions.cells.length, 1);
});

test('a catalogue key packs to an id and back', () => {
  const ctx = context();
  const id = ctx.keys.id('graha.SUN');
  assert.equal(id, (1 << 16) | 0, 'the kind in the high half, the member in the low');
  assert.equal(ctx.keys.name(id), 'graha.SUN');
  assert.equal(ctx.keys.name(ctx.keys.id('nakshatra.ASHWINI')), 'nakshatra.ASHWINI');
  assert.throws(() => ctx.keys.name(0xffffffff), (error) => error.status === 'UNSUPPORTED');
});

/**
 * How far each instant a provider was asked for stands after the UT1 one
 * it was asked for, whole seconds: the Delta T the SDK carried it by.
 */
function aheadBySeconds(asked, ut1) {
  return Array.from(asked, (jd, i) => Math.round((jd - ut1[i]) * 86400));
}

/** An ephemeris written in JavaScript: a straight line per body. */
function jsProvider(over = {}) {
  const calls = [];
  return {
    calls,
    provider: {
      name: 'a-provider-in-javascript',
      bodies: [Body.Sun, Body.Moon],
      version: '1.2.3',
      positions(request) {
        calls.push(request);
        const cells = request.jds.length * request.bodies.length;
        const lon = new Float64Array(cells);
        const lonSpeed = new Float64Array(cells);
        for (let i = 0; i < request.jds.length; i += 1) {
          for (let j = 0; j < request.bodies.length; j += 1) {
            const k = i * request.bodies.length + j;
            lon[k] = (request.jds[i] + j * 100) % 360;
            lonSpeed[k] = j === 0 ? 0.9856 : 13.176;
          }
        }
        return { frameBits: request.frameBits, lon, lonSpeed, status: new Int32Array(cells) };
      },
      ...over,
    },
  };
}

test('an ephemeris written in JavaScript answers the SDK', () => {
  const { calls, provider } = jsProvider();
  const ctx = new Context({ provider, profile: 'nepali-drik' });
  const positions = ctx.positions({
    instants: [2451545.0, 2451546.0],
    bodies: [Body.Sun, Body.Moon],
  });

  // One call for the whole grid: the port is a batch call, not a loop.
  assert.equal(calls.length, 1);
  const asked = calls[0];
  // A provider that answers no Delta T of its own is asked on TT: the SDK
  // carries each UT1 instant there under `time.delta_t`, about 64 s at
  // J2000.0.
  assert.equal(asked.scale, 'TT');
  assert.deepEqual(aheadBySeconds(asked.jds, [2451545, 2451546]), [64, 64]);
  assert.deepEqual(asked.bodies, ['SUN', 'MOON']);
  assert.equal(asked.speeds, true);
  assert.equal(asked.observer, undefined, 'a geocentric frame needs none');

  assert.equal(positions.cells.length, 4);
  assert.ok(Math.abs(positions.at(0, 0).longitude - ((asked.jds[0] + 0) % 360)) < 1e-9);
  assert.equal(positions.at(0, 1).longitudeSpeed, 13.176);
  assert.equal(positions.provenance.provider.name, 'a-provider-in-javascript');
  assert.equal(positions.provenance.provider.version, '1.2.3');
});

test('an instant outside its coverage is a cell, and never asked for', () => {
  // As a native provider answers it: the batch keeps what it can compute,
  // and the provider sees only the instants it declared. The Dart and
  // Python bindings hold the same.
  const { calls, provider } = jsProvider({ jdMin: 2451545.0, jdMax: 2451546.0 });
  const ctx = new Context({ provider, profile: 'nepali-drik' });
  const positions = ctx.positions({ instants: [2400000.0, 2451545.5], bodies: [Body.Sun] });
  assert.equal(ProviderCodeById.get(positions.at(0, 0).status), ProviderCode.OutOfRange);
  assert.equal(ProviderCodeById.get(positions.at(1, 0).status), ProviderCode.Ok);
  assert.equal(calls.length, 1);
  assert.deepEqual(aheadBySeconds(calls[0].jds, [2451545.5]), [64]);
  assert.ok(Math.abs(positions.at(1, 0).longitude - (calls[0].jds[0] % 360)) < 1e-9);
  ctx.positions({ instants: [2400000.0], bodies: [Body.Sun] });
  assert.equal(calls.length, 1, 'nothing it covers, so it is not asked at all');
  ctx.dispose();
});

test('a provider that refuses a frame is completed by the SDK', () => {
  const equatorial = { ...canonicalFrame(), coordinates: 'EQUATORIAL' };
  const asked = [];
  const provider = {
    name: 'equatorial-provider',
    bodies: [Body.Sun],
    nativeFrame: equatorial,
    positions(request) {
      asked.push(request.frameBits);
      // Nothing means "not in that frame"; the SDK asks again in ours.
      if (request.frameBits !== packFrame(equatorial)) return null;
      const cells = request.jds.length * request.bodies.length;
      return {
        frameBits: request.frameBits,
        lon: new Float64Array(cells).fill(280),
        lat: new Float64Array(cells),
        status: new Int32Array(cells),
      };
    },
  };
  const positions = new Context({ provider }).positions({
    instants: [2451545.0],
    bodies: [Body.Sun],
    frame: canonicalFrame(),
  });
  assert.equal(asked.length, 2, "the canonical frame, then the provider's own");
  const steps = positions.steps.map((step) => `${step.name}:${step.implementation}`);
  assert.deepEqual(steps, [
    'positions:NATIVE',
    'delta-t:SDK',
    'obliquity:SDK',
    'rotate-equatorial-to-ecliptic:SDK',
  ]);
  assert.ok(Math.abs(positions.at(0, 0).longitude - 280.8787) < 1e-3, 'rotated onto the ecliptic');
});

test('a provider that fails says so in its own words', () => {
  const throwing = {
    name: 'throws',
    bodies: [Body.Sun],
    positions() {
      throw new Error('no data for that instant');
    },
  };
  // The provider's **own** error reaches the caller, not a summary of it:
  // only a code crosses the C boundary, so the layer keeps the object it
  // threw and puts it back. The boundary's refusal is kept as its cause,
  // so nothing the library said is lost. The Dart and Python bindings
  // surface a provider's failure the same way.
  assert.throws(
    () => new Context({ provider: throwing }).positions({ instants: [2451545.0], bodies: [Body.Sun] }),
    (error) => {
      assert.equal(error.message, 'no data for that instant');
      assert.equal(error.status, undefined, 'the provider threw an Error, not a TeistroError');
      assert.equal(error.cause?.status, 'PROVIDER', "the library's own refusal, kept as the cause");
      return true;
    },
  );

  const short = { name: 'short', bodies: [Body.Sun], positions: () => ({ lon: [1], status: [0] }) };
  assert.throws(
    () => new Context({ provider: short }).positions({ instants: [2451545.0, 2451546.0], bodies: [Body.Sun] }),
    /returned 1 values in `lon` for 2 cells/u,
  );

  // A body the provider never declared is refused by the port, on the
  // SDK's side of the boundary and before the provider is asked, so the
  // sentence survives: it names the body and what the provider answers.
  const onlySun = {
    name: 'only-sun',
    bodies: [Body.Sun],
    positions: () => assert.fail('the provider must not be asked'),
  };
  assert.throws(
    () => new Context({ provider: onlySun }).positions({ instants: [2451545.0], bodies: [Body.Mars] }),
    (error) => {
      assert.equal(error.status, 'UNSUPPORTED');
      assert.match(error.message, /MARS; it answers SUN/u);
      return true;
    },
  );

  // A provider is checked at the door, before a call can reach it.
  assert.throws(() => new Context({ provider: { name: 'x', bodies: [Body.Sun] } }), TypeError);
  assert.throws(() => new Context({ provider: { bodies: [Body.Sun], positions() {} } }), TypeError);
  assert.throws(() => new Context({ provider: { name: 'x', bodies: [], positions() {} } }), TypeError);
  assert.throws(
    () => new Context({ provider: { name: 'x', bodies: ['graha.PLOOTO'], positions() {} } }),
    /not a body the port knows/u,
  );
});

test('a provider answers only the bodies it declared', () => {
  const { provider } = jsProvider({ bodies: [Body.Sun] });
  const ctx = new Context({ provider });
  assert.throws(
    () => ctx.positions({ instants: [2451545.0], bodies: [Body.Sun, Body.Mars] }),
    (error) => error.status === 'UNSUPPORTED' || error.status === 'CAPABILITY',
  );
});

test('a disposed context says so, and disposing twice is allowed', () => {
  const ctx = new Context({ testProvider: true });
  assert.equal(typeof ctx.profile, 'string');
  ctx.dispose();
  // Idempotent, because a `using` scope and an explicit call both run it.
  ctx.dispose();
  // Named here rather than at the boundary, which would only say
  // `invalid argument` and not which argument. The Dart and Python
  // bindings answer the same way.
  assert.throws(() => ctx.profile, /this context was disposed/u);
  assert.throws(
    () => ctx.positions({ instants: [2451545.0], bodies: [Body.Sun] }),
    /this context was disposed/u,
  );
});

test('every catalogue enum has a complete id table', () => {
  // The tables let a caller turn an id the boundary gave back — a cell's
  // source, a decoded column, a key's low half — into the enum value it
  // stands for. They are generated, so what is worth holding is that
  // each one is *complete* and agrees with its own enum in both
  // directions; a table missing a member fails silently at the one
  // lookup that needs it.
  const tables = Object.keys(catalogue).filter(
    (name) => name.endsWith('ById') && catalogue[name] instanceof Map,
  );
  assert.ok(tables.length > 50, `expected the whole catalogue, got ${tables.length} tables`);
  let entries = 0;
  for (const name of tables) {
    const base = name.slice(0, -'ById'.length);
    const values = catalogue[base];
    assert.ok(values, `${name} has no companion \`${base}\``);
    const known = new Set(Object.values(values));
    const mapped = new Set();
    for (const [id, key] of catalogue[name]) {
      entries += 1;
      assert.equal(typeof id, 'number', `${name} is keyed by ${typeof id}, not an id`);
      assert.ok(known.has(key), `${name}[${id}] is \`${key}\`, not a value of ${base}`);
      mapped.add(key);
    }
    for (const key of known) {
      assert.ok(mapped.has(key), `${base}.\`${key}\` is missing from ${name}`);
    }
  }
  // The total is a canary for a whole enum vanishing, which the
  // per-enum check above cannot see. It moves whenever the catalogue or
  // the boundary gains a member, which is a deliberate change: the
  // description's own page reports the same figure.
  // 967 since chart_layout joined the catalogue: six layouts and its UNKNOWN;
  // 969 since the dasha balance crossed as `TsBalance`, spatial and temporal;
  // 973 since the Ashtakavarga's `TsShodhana` and `TsEkadhipatya`, two each;
  // 975 since the Vimshopaka's `TsVimshopakaScoring`, two;
  // 1006 since the vaiseshikamsa catalogue kind: thirty names and its UNKNOWN;
  // 1010 since the avastha_cheshta catalogue kind: three and its UNKNOWN;
  // 1013 since the dasha phala's `TsDashaPhase`, three;
  // 1020 since the year lord's `TsVarsheshaChosen`, seven steps of its chain;
  // 1028 since the Tajika aspects: `TsTajikaDrishti`'s five and
  // `TsTajikaYoga`'s three;
  // 1029 since Table X-3 gave the Ithasala a third kind, `Poorna`;
  // 1050 since the sixteen Tajika yogas crossed: `TsYearYoga`'s sixteen and
  // `TsAffliction`'s five clauses;
  // 1091 since the sahams crossed: `TsSaham`'s forty-one;
  // 1117 since their strength crossed: `TsSahamStrong`'s twelve clauses,
  // `TsSahamWeak`'s five, `TsHarshaGrade`'s five and `TsTajikaRelation`'s
  // four; 1121 since `TsEphemeris` named the Surya Siddhanta; 1127 since
  // Jaimini's `TsBrahmaRule`, two, and `TsBrahmaOutcome`, four; 1141 since
  // gochar's `TsGocharFrom`, two, `TsNodeVedha`, two, `TsNodeObstruction`,
  // three, `TsGocharVerdict`, three, and `TsFruition`, four; 1154 since the
  // Ashtakavarga's `TsAshtakavargaGoodFrom`, two, `TsKakshyaLord`, eight,
  // and `TsSarvaStanding`, three; 1163 since the hit list's `TsHitKind`,
  // four, `TsMotion`, two, and `TsAspectPhase`, three; 1165 since Sade
  // Sati's `TsReckoning`, two; 1169 since a span's `TsSunrises`, four;
  // 1170 since `TsSunrise` named the upper limb unrefracted; 1192 since
  // the blackouts and the eclipses were named: `blackout_kind`'s twelve,
  // `lunar_eclipse_kind`'s three and `solar_eclipse_kind`'s four, each
  // with its UNKNOWN; 1205 since the essential dignities' `TsSect`, two,
  // `TsSectRule`, four, `TsTerms`, five, and `TsTriplicities`, two; 1233
  // since the accidental fortitudes' `TsAccident`, twenty-four, and
  // `TsPartile` and `TsSiege`, two each; 1237 since the almuten's
  // `TsPlaceReading` and `TsFortuneRule`, two each; 1238 since Valens's
  // reading of Fortune by night; 1252 since his fourteen `TsLot`s; 1257
  // since his time lords, three `TsDashaSystem`s in two `TsDashaFamily`s;
  // 1259 since the firdaria, a `TsDashaSystem` in a `TsDashaFamily`, and
  // 1261 since the decennials, the same; 1269 since Lilly's considerations,
  // five `TsPtolemaicAspect`s and three `TsRadicalGround`s; 1282 since
  // Lilly's perfection, three `TsApplicationKind`s, three
  // `TsImpedimentKind`s and seven `TsWay`s; 1291 since the Western
  // aspects, nine `TsWesternAspect`s; 1309 since the matching's
  // `TsVashyaRelation`, four, `TsYoniRelation`, three, `TsMaitriRelation`,
  // seven, and `TsBhakootDosha`, four; 1325 since the ten considerations'
  // `TsDhinamRule`, eleven, and `TsRajju`, five; 1330 since the marriage
  // doshas' `TsDoshaSystem`, three, and `TsMatchRole`, two; 1341 since
  // naam milan's `TsNameVarga`, eight, and `TsVargaRelation`, three;
  // 1345 since the moment's `TsBirthEclipse`, four; 1354 since the hit
  // list's five further `TsHitKind`s and `TsMoonPhase`, four; 1357 since
  // the chart request's `TsLilith`, three; 1375 since the fixed karakas'
  // `TsSignification`, thirteen, and `TsChosenBy`, five; 1377 since the
  // dispositors' `TsChainEnd`, two; 1378 since `TsCalendar` gained the
  // Indian national calendar; 1380 since the tabular Hijri calendar and
  // its era; 1384 since the Tibetan calendar and `TsLeap`, three; 1403
  // since the Tibetan year's `TsTibetanElement`, five, and
  // `TsTibetanAnimal`, twelve, with their two members of `TsKind`; 1404
  // since `TsDashaFamily` gained `GRAHA`, the Karaka dasha's kernel; 1405
  // since `TsCalendar` gained the Bangladeshi calendar; 1409 since the
  // agni vasa's `TsAgniVasa`, three, with its member of `TsKind`; 1414
  // since the inauspicious yogas' `TsAshubhaYoga`, four, with its member;
  // 1418 since `TsCalendar` gained the four regional solar calendars;
  // 1433 since Bhadra's `TsBhadraVasa`, three, and the Shiva vasa's
  // `TsShivaVasa`, seven, each with its member of `TsKind`, after date
  // arithmetic's `TsOverflow`, three; 1463 since the digest's `TsDigestSpan`,
  // eighteen; 1478 since the day's markers' `TsDayMarker`, three, and the
  // Gowri panchangam's `TsGowri`, eight, each with its member of `TsKind`,
  // and `TsMuhurtaYoga`'s Ravi and Guru Pushya; 1486 since a vrata's
  // `TsFastKind`, seven, with its member of `TsKind`; 1506 since the
  // year's rulers' `TsYearOffice`, nine, `TsRulerText`, three, and
  // `TsRulerDayRule`, five, with their three members of `TsKind`; 1515
  // since the birth paya's `TsPaya`, four, and the classical doshas'
  // `TsTridosha`, three, each with its member of `TsKind`; 1516 since
  // `TsEra` gained `VIRA_NIRVANA`; 1531 since the mundane charts'
  // `TsMundaneKind`, thirteen, with its member of `TsKind`, and
  // `TsChartKind`'s `MUNDANE`; 1544 since aayadi's `TsVastuYoni`, eight,
  // and `TsVyayaKind`, three, each with its member of `TsKind`; 1545
  // since `TsCalendar` gained `TAMIL_VAKYA`; 1546 since `TsTradition`
  // gained `ZOROASTRIAN`; 1548 since a record call's `TsDetail`, two;
  // 1550 since `TsCalendar` gained `ASSAM_SOLAR` and `TsEra` `BHASKARABDA`;
  // 1552 since `TsChartLayout` gained `NEPALI_CIRCLE` and `NORTH_INDIAN_PETALS`;
  // 1557 since a drawing's `TsChartFrame`, four, with its member of `TsKind`;
  // 1558 since `TsDeltaTSource` gained `PROVIDER`.
  // 1559 since `TsEra` gained `KIRAT_YELE`.
  // 1569 since a holiday's `TsHolidayScope`, nine, with its member of `TsKind`.
  // 1591 since a rashifal's words became catalogue kinds (SR-124):
  // `life_area`'s eight, `colour`'s six, `score_band`'s four and
  // `gochar_verdict`'s three, each with its member of `TsKind`, the last in
  // place of `TsGocharVerdict`'s three.
  // 1592 since `TsDeltaTSource` gained `EXTRAPOLATED`.
  // 1597 since Delta T's band, `TsDeltaTBand`, five.
  // 1599 since `TsSunrise` gained `UPPER_LIMB_NO_REFRACTION` and
  // `LOWER_LIMB_NO_REFRACTION`.
  // 1600 since `TsAyanamsha` gained `KETAKI`.
  // 1601 since `TsCalendar` gained `HIJRI_SIGHTED`.
  // 1602 since `TsHolidayScope` gained `OFFICES_AND_SCHOOLS` (SR-163).
  // 1621 since the panchanga's words, `panchanga_term`'s ten, and
  // Saturn's spells, `saturn_spell`'s seven, each with its member of
  // `TsKind` (#550).
  // 1651 since a period's nature, `period_nature`'s three (#534), the
  // rites, `muhurta_rite`'s twenty-one (#549), and the velas, `vela`'s three
  // (#533), each with its member of `TsKind`.
  // 1674 since the nakshatras' figures, `nakshatra_symbol`'s twenty-two,
  // with its member of `TsKind` (#557).
  // 1678 since what a rule's day rests on, `rule_basis`'s three, with its
  // member of `TsKind`.
  // 1709 since the thirty muhurtas' names, `muhurta_name`'s thirty, with its
  // member of `TsKind` (#586).
  assert.equal(entries, 1709, 'every member of every enum is in a table');
});

test('a birth with no time is refused, or reported, but never guessed', () => {
  const day = date(Calendar.BikramSambat, 2042, 9, 17);
  const zone = ianaZone('Asia/Kathmandu');

  // No policy: refused by name, with the hint naming the three choices.
  const strict = new Context({ profile: 'nepali-drik', testProvider: true });
  assert.throws(
    () => strict.time.resolve(whenUnknown(day), zone),
    (error) => {
      assert.match(error.message, /has no time of day/u);
      assert.match(error.hint, /NOON, MIDNIGHT or SUNRISE/u);
      assert.equal(error.field, 'time');
      return true;
    },
  );
  strict.dispose();

  // NOON: answered, and said twice — the resolution reports the time as
  // unknown *and* warns, so a stored chart cannot claim a time it never
  // had.
  const noon = new Context({
    profile: 'nepali-drik',
    testProvider: true,
    settings: { time: { unknown_time: 'NOON' } },
  });
  const resolved = noon.time.resolve(whenUnknown(day), zone);
  assert.equal(resolved.timeKnown, false);
  assert.ok(resolved.warnings.includes('TIME_UNKNOWN_FALLBACK'), 'the fallback is warned about');
  assert.ok(Number.isFinite(resolved.instantJdUtc));
  noon.dispose();

  // A known time on the same date resolves with the time known and no
  // warning: this record sits on the day Nepal moved to +05:45.
  const known = new Context({ profile: 'nepali-drik', testProvider: true });
  const exact = known.time.resolve(at(day, { hour: 0, minute: 20 }), zone);
  assert.equal(exact.timeKnown, true);
  assert.equal(exact.offsetSeconds, 5 * 3600 + 45 * 60);
  assert.deepEqual(exact.warnings, []);
  known.dispose();
});


// ── The engine's own operations ──────────────────────────────────────
// The test provider ships a two-function manifest, so these run with no
// real engine present and still exercise the whole route.

test('the engine names its own operations', () => {
  const engine = context().engine;
  assert.ok(engine.names.includes('tp_echo'));
  assert.equal(engine.manifest.engine, 'test-provider');
});

test('an operation is called by the name the engine gives it', () => {
  const engine = context().engine;
  assert.deepEqual(engine.call('tp_echo', { value: 6 }), { value: 6 });
  assert.equal(engine.call('tp_sum', { values: [1, 2, 3.5] }).total, 6.5);
  // The JSON form, for an answer being handed on rather than read.
  assert.equal(engine.callJson('tp_echo', '{"value":6}'), '{"value":6.0}');
});

test('the names come from the engine and not from the package', () => {
  const engine = context().engine;
  assert.equal(engine.signature('tm_eclipse_when'), undefined);
  // And the manifest carries the role of every parameter.
  assert.deepEqual(
    engine.signature('tp_sum').params.map((p) => p.role),
    ['array_in', 'array_len', 'scalar_out'],
  );
});

/**
 * There is no index signature and no proxy: a name is reached by `call`
 * and not by spelling it on the object.
 *
 * ADR-0030 considered the proxy and rejected it under ADR-0023 — it
 * type-checks the misspelling, and Dart and Rust cannot express it — so
 * this asserts the absence, because the absence is the decision.
 */
test('an operation is not a property of the engine', () => {
  const engine = context().engine;
  assert.equal(engine.tp_echo, undefined, 'reached by `call`, not by name');
  assert.ok(Object.isFrozen(engine), 'and nothing can be added to it');
});

test("the engine's own refusal comes back", () => {
  const engine = context().engine;
  assert.throws(() => engine.call('tm_eclipse_when'), /tm_eclipse_when/);
});

/**
 * An area is a **value**: built once with the context, destructurable,
 * and passable to something that needs only that much of the SDK. That
 * is what makes the grouping worth having rather than merely tidy
 * (`03-design/surface-areas.md`).
 */
test('an area is a value that can be destructured and kept', () => {
  const ctx = context();
  const { calendar, time, keys } = ctx;
  assert.equal(calendar, ctx.calendar, 'the same object every read');
  assert.equal(calendar.isLeap(Calendar.Gregorian, 2024), true);
  assert.equal(time.deltaT(2451545.0).seconds > 60, true);
  assert.equal(keys.name(keys.id('graha.SUN')), 'graha.SUN');
  assert.ok(Object.isFrozen(calendar), 'and nothing can be added to it');
});

/**
 * The engine a plugged-in adapter should report: `TEISTRO_ADAPTER_ENGINE`,
 * which `cargo xtask check-adapter` sets from the adapter's own manifest.
 */
function expectedEngine() {
  const engine = process.env.TEISTRO_ADAPTER_ENGINE;
  assert.ok(engine, 'set TEISTRO_ADAPTER_ENGINE to the engine the adapter reports');
  return engine;
}

/**
 * **An engine, plugged in** (ADR-0029): the 98% path, where a consumer
 * names an adapter's platform binary and never sees a vtable.
 *
 * It runs only where the adapter has been built and its data is present,
 * because a checkout has neither and a test that failed for that would
 * fail for everyone. `TEISTRO_ADAPTER_LIBRARY` names the library — the
 * same variable `crates/ffi/tests/abi.rs` reads for the same reason — and
 * `TEISTRO_ADAPTER_ENGINE` the engine it should report, both set by
 * `cargo xtask check-adapter`.
 */
test('an ephemeris is plugged in by naming its platform binary', () => {
  const plugin = process.env.TEISTRO_ADAPTER_LIBRARY;
  if (!plugin) {
    console.log(
      "skipped: the adapter is built separately; set TEISTRO_ADAPTER_LIBRARY to its library",
    );
    return;
  }
  // `dispose()` in a `finally`, not `using`: the explicit resource
  // management syntax needs Node 24 and this suite runs on 20.
  const ctx = new Context({
    profile: 'parashari-classical',
    ephemeris: { plugin },
  });
  try {
    const sky = ctx.positions({ instants: [2451545.0], bodies: [Body.Sun] });
    // The Sun at J2000 is near 280.4°, which is astronomy rather than
    // this package: what is being tested is that a real engine answered.
    assert.ok(
      Math.abs(sky.at(0, 0).longitude - 280.37) < 0.5,
      `the Sun at J2000 came back as ${sky.at(0, 0).longitude}`,
    );
    // And its own functions came with it, which no SDK operation offers:
    // the engine names itself and describes each of them.
    assert.equal(ctx.engine.manifest.engine, expectedEngine());
    assert.ok(ctx.engine.names.length > 0, 'the engine brought none of its own operations');
    for (const name of ctx.engine.names) {
      assert.ok(ctx.engine.signature(name), `${name} came without its signature`);
    }
  } finally {
    ctx.dispose();
  }
});

/**
 * A chain is **ordered and explicit** (ADR-0029): tried in order, and a
 * refusal names every entry that failed rather than only the last, which
 * would hide the one the caller actually wanted. Needs no adapter.
 */
test('an ephemeris chain is tried in order and refuses naming each', () => {
  // An adapter that is not there, then the built-in: the fallback the
  // caller wrote down.
  const fellBack = new Context({
    profile: 'parashari-classical',
    ephemeris: [{ plugin: '/nowhere/adapter.so' }, 'BUILTIN'],
  });
  try {
    const sky = fellBack.positions({ instants: [2451545.0], bodies: [Body.Sun] });
    assert.ok(Math.abs(sky.at(0, 0).longitude - 280.37) < 0.5);
  } finally {
    fellBack.dispose();
  }

  // Nothing in the chain opening is one refusal that names each.
  assert.throws(
    () => new Context({ ephemeris: [{ plugin: '/a.so' }, { plugin: '/b.so' }] }),
    (error) => /a\.so/u.test(error.message) && /b\.so/u.test(error.message),
  );

  // A chain of none names nothing, which is a mistake rather than a
  // default; and a descriptor without a `plugin` is not a descriptor.
  assert.throws(() => new Context({ ephemeris: [] }), /names nothing/u);
  assert.throws(() => new Context({ ephemeris: [{ config: {} }] }), /descriptor/u);
});

/**
 * **Nepal's official days**: the Surya Siddhanta takes the adapters after
 * it, as the façade's chain does, so the committee's limbs are the text's
 * and its sunrise the engine's. Before this, each entry opened alone and
 * the adapter after the text was never asked. The preset is that chain
 * under the committee's profile.
 */
test('the Surya Siddhanta takes its sunrise from the adapter after it', () => {
  assert.deepEqual(nepalOfficial(), {
    profile: 'nepali-committee',
    ephemeris: ['SURYA_SIDDHANTA'],
  });
  const stamp = (ctx) =>
    ctx.positions({ instants: [2451545.0], bodies: [Body.Sun] }).provenance.provider.dataVersion;
  // An adapter that is not there is passed over, as the façade passes
  // over it, and the text keeps the built-in's sunrise.
  const fellBack = new Context(nepalOfficial({ plugin: '/nowhere/adapter.so' }));
  try {
    assert.match(stamp(fellBack), /sunrise from teistro-builtin/u);
  } finally {
    fellBack.dispose();
  }
  const plugin = process.env.TEISTRO_ADAPTER_LIBRARY;
  if (!plugin) {
    console.log('skipped the engine: set TEISTRO_ADAPTER_LIBRARY to its library');
    return;
  }
  const official = new Context({
    ...nepalOfficial({ plugin }),
    locale: 'en-Latn',
  });
  try {
    assert.ok(
      stamp(official).includes(`sunrise from ${expectedEngine()}`),
      `the engine's sunrise: ${stamp(official)}`,
    );
  } finally {
    official.dispose();
  }
});

/**
 * An ephemeris written in JavaScript is a chain entry too, which is how a
 * browser (which cannot open an adapter's binary) puts an engine behind
 * the Surya Siddhanta: the text asks it for the modern sunrise, and what
 * it throws reaches the caller as its own error.
 */
test('the Surya Siddhanta takes its sunrise from a provider written in JavaScript', () => {
  const day = { calendar: Calendar.Gregorian, year: 2025, eraYear: 0, month: 11, day: 1, resolution: Resolution.Defined, computedMonth: 0, computedDay: 0 };
  const oneDay = { from: day, to: day, place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const { calls, provider } = jsProvider();
  const official = new Context(nepalOfficial(provider));
  try {
    const stamp = official.positions({ instants: [2451545.0], bodies: [Body.Sun] }).provenance
      .provider.dataVersion;
    assert.match(stamp, /sunrise from a-provider-in-javascript/u);
  } finally {
    official.dispose();
  }
  // The committee's profile takes the day's sunrise from the engine
  // behind the text; another profile reckons it by the text and never asks.
  calls.length = 0;
  const chained = new Context({ profile: 'nepali-committee', ephemeris: ['SURYA_SIDDHANTA', provider] });
  try {
    chained.almanac.of(oneDay);
  } finally {
    chained.dispose();
  }
  assert.ok(calls.length > 0, 'the provider behind the text was never asked');
  // Described when the chain is read, so a malformed provider is refused
  // there rather than passed over for the next entry.
  assert.throws(
    () => new Context({ ephemeris: [{ bodies: [Body.Sun], positions() {} }, 'BUILTIN'] }),
    /expected a `name`/u,
  );
  const thrown = new Error('the engine is not ready');
  const failing = new Context(
    nepalOfficial(
      jsProvider({
        positions() {
          throw thrown;
        },
      }).provider,
    ),
  );
  try {
    assert.throws(
      () =>
        failing.almanac.of(oneDay),
      (error) => error === thrown,
    );
  } finally {
    failing.dispose();
  }
});

/**
 * A wasm build cannot open a shared library, so a plugin there is refused
 * by name with what to give instead, and a chain falls past it as it
 * falls past a missing file.
 */
test('a plugin is refused by name where the build cannot open one', (t) => {
  if (!buildInfo.target.startsWith('wasm32')) {
    t.skip('this build loads plugins; the test above opens one');
    return;
  }
  assert.throws(
    () => new Context({ ephemeris: { plugin: '/any/adapter.so' } }),
    (error) =>
      error instanceof TypeError &&
      /cannot; give `provider`/u.test(error.message) &&
      error.message.includes(buildInfo.target),
  );
  const fellBack = new Context({ ephemeris: [{ plugin: '/any/adapter.so' }, 'BUILTIN'] });
  fellBack.dispose();
});

/**
 * `provider` and `ephemeris` each answer one question, so both together
 * is a refusal rather than one silently winning.
 */
test('a provider and a named ephemeris together are refused', () => {
  assert.throws(
    () =>
      new Context({
        ephemeris: 'BUILTIN',
        provider: { name: 'x', bodies: [], positions: () => null },
      }),
    /give one of them/u,
  );
});

test('a context without an ephemeris says so', () => {
  const bare = new Context({ profile: 'nepali-drik' });
  assert.throws(() => bare.engine);
});

/**
 * A drawing is a `{ layout, varga }` pair of catalogue keys; anything else
 * is refused naming its place in the list, before the boundary is crossed
 * (`03-design/chart-geometry.md`).
 */
test('a drawing names a layout and a varga or is refused', () => {
  const ctx = context();
  const asked = (wrong) => () =>
    ctx.chart.found({
      instant: 2451545,
      place: { latitude: 27.7172, longitude: 85.324, altitude: 0 },
      utcOffsetSeconds: 0,
      drawings: [{ layout: ChartLayout.SouthIndian, varga: Varga.D9 }, wrong],
    });
  assert.throws(asked({ layout: Varga.D1, varga: Varga.D1 }), /drawings\[1\]\.layout/u);
  assert.throws(asked({ layout: ChartLayout.NorthIndian, varga: 'varga.D99' }), /drawings\[1\]\.varga/u);
  assert.throws(asked(null), /drawings\[1\]\.layout/u);
  assert.throws(
    () => ctx.chart.found({ instant: 2451545, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, drawings: {} }),
    /expected an array/u,
  );
  ctx.dispose();
});

/**
 * A drawing counts its houses from the lagna unless it names the Moon, the
 * Sun or the bhavas: the Moon's chart keeps each sign's grahas and puts the
 * Moon in house 1; the bhava chalit keeps the houses and moves the grahas
 * (`03-design/chart-geometry.md` §7h).
 */
test('a Moon chart and a bhava chalit count their houses from what they name', () => {
  const ctx = context();
  const [lagna, moon, bhava] = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 0 },
    utcOffsetSeconds: 20700,
    drawings: [
      { layout: ChartLayout.NorthIndian, varga: Varga.D1 },
      { layout: ChartLayout.NorthIndian, varga: Varga.D1, countsFrom: ChartFrame.Moon },
      { layout: ChartLayout.NorthIndian, varga: Varga.D1, countsFrom: ChartFrame.Bhava },
    ],
  }).drawings;
  assert.deepEqual(
    [lagna, moon, bhava].map((drawing) => drawing.countsFrom),
    [ChartFrame.Lagna, ChartFrame.Moon, ChartFrame.Bhava],
  );
  const bySign = (drawing) => Object.fromEntries(drawing.cells.map((cell) => [cell.sign, cell.bodies]));
  const first = (drawing) => drawing.cells.find((cell) => cell.house === 1);
  assert.deepEqual(bySign(moon), bySign(lagna), 'every sign holds the same grahas');
  assert.ok(first(moon).bodies.includes('graha.MOON'), 'the Moon stands in house 1');
  assert.deepEqual(
    moon.cells.filter((cell) => cell.lagna).map((cell) => cell.sign),
    [first(lagna).sign],
    "the lagna flag stays on the lagna's sign",
  );
  const houses = (drawing) => drawing.cells.map((cell) => `${cell.house}:${cell.sign}`);
  assert.deepEqual(houses(bhava), houses(lagna), 'the same houses on the same signs');
  const every = (drawing) => drawing.cells.flatMap((cell) => cell.bodies).sort();
  assert.deepEqual(every(bhava), every(lagna), 'every graha drawn once');
  assert.throws(
    () =>
      ctx.chart.found({
        instant: 2451545,
        place: { latitude: 0, longitude: 0 },
        utcOffsetSeconds: 0,
        drawings: [{ layout: ChartLayout.NorthIndian, varga: Varga.D1, countsFrom: 'chart_frame.MARS' }],
      }),
    /drawings\[0\]\.countsFrom/u,
  );
  ctx.dispose();
});

/**
 * A request's rules come back as each chart's `rules`: the shipped set's and a
 * consumer's own, the consumer's naming a shipped one by key, with the
 * longevity readings asked for; a rule that does not read is refused by its
 * place (`03-design/rules-at-the-boundary.md`).
 */
test('rules are answered in the same crossing, and a wrong one is refused by its field', () => {
  const ctx = context();
  const request = {
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  assert.equal(ctx.chart.found(request).rules, null, 'no rules, no answers');

  const answered = ctx.chart.found({ ...request, rules: { shipped: ['NABHASAS'], longevity: true } }).rules;
  assert.ok(answered.present.length > 0);
  for (const held of answered.present) {
    assert.equal(typeof held.rule, 'string');
    assert.equal(held.result.present, true);
  }
  assert.equal(typeof answered.longevity.ayurdaya.pindayu.years, 'number');
  // Jeevasarman's span, worked as Pindayu (Jataka Parijata ch. 5 v. 17).
  assert.equal(answered.longevity.ayurdaya.jeevasarman.method, 'jeevasarman');
  assert.equal(answered.longevity.ayurdaya.rules.enmity, 'natural', "BPHS's readings by default");
  assert.ok(Object.isFrozen(answered.present[0].result), 'a reading handed out is a reading kept');
  // The spans read as *Jataka Parijata* reads them, and a choice nothing reads refused.
  const parijata = { enemy_exempt: 'mars', enmity: 'compound', rising: 'every' };
  const chosen = ctx.chart.found({ ...request, rules: { longevity: true, ayurdaya: parijata, threePairs: { saturn: 'raises' } } })
    .rules.longevity.ayurdaya.rules;
  assert.deepEqual([chosen.enemy_exempt, chosen.enmity, chosen.rising, chosen.combine], ['mars', 'compound', 'every', 'largest']);
  // The rays, the note's by default, and as the verses read them.
  const rays = answered.longevity.rasmi;
  assert.equal(rays.grahas.length, 7);
  assert.deepEqual(rays.rules, { place: 'dwadasamsa' });
  assert.ok(['short', 'medium', 'long'].includes(rays.class), rays.class);
  assert.ok(rays.grahas[0].basic_years >= rays.grahas[0].basic, 'years keep half at debilitation');
  const verse = ctx.chart.found({ ...request, rules: { longevity: true, rasmi: { place: 'sign' } } })
    .rules.longevity.rasmi;
  assert.deepEqual(verse.rules, { place: 'sign' });
  // v. 33: eight candidates, the lagna weighed by its Bhava bala.
  const choice = answered.longevity.choice;
  assert.equal(choice.candidates.length, 8);
  assert.equal(choice.all_weighed, true);
  // v. 34: each span in solar years too, 360 days a year to 365.
  const pinda = choice.candidates.find((c) => c.ayus === 'pinda');
  assert.ok(Math.abs(pinda.solar_years * 365 - pinda.years * 360) < 1e-9, String(pinda.solar_years));
  // v. 27: the dashas' span, a cycle of 120 years less what had run.
  const { years } = answered.longevity.dasayus;
  assert.ok(years >= 100 && years <= 120, String(years));
  // v. 26: the wheel of time's span, the note's figure's portion by default.
  assert.deepEqual(answered.longevity.chakrayus.rules, { portion: 'star' });
  const byPada = ctx.chart.found({ ...request, rules: { longevity: true, chakrayus: { portion: 'pada' } } })
    .rules.longevity.chakrayus;
  assert.deepEqual(byPada.rules, { portion: 'pada' });
  // ch. 10: the ashtakavarga spans, the seven's years summed, and the
  // candidate Mars names carries their sum.
  const spans = answered.longevity.ashtakavarga;
  assert.deepEqual(spans.rules, { measures: 'parijata', divisor: 'thirty', reductions: 'verse', occupied: 'reduced' });
  // v. 48: the lagna's own ashtakavarga holds 49 bindus.
  assert.equal(spans.lagna.bindus.reduce((sum, b) => sum + b, 0), 49);
  assert.equal(spans.grahas.length, 7);
  const bhinna = spans.grahas.reduce((sum, giver) => sum + giver.years, 0);
  assert.ok(Math.abs(bhinna - spans.bhinna) < 1e-9, String(bhinna));
  assert.equal(choice.candidates.find((c) => c.ayus === 'bhinnashtakavarga').years, spans.bhinna);
  const balabhadra = {
    measures: 'bphs',
    divisor: 'seven-over-twenty-seven',
    reductions: 'balabhadra',
    occupied: 'raw',
  };
  const byBalabhadra = ctx.chart.found({ ...request, rules: { longevity: true, ashtakavarga: balabhadra } })
    .rules.longevity.ashtakavarga;
  assert.deepEqual(byBalabhadra.rules, balabhadra);
  for (const [rules, field] of [
    [{ ayurdaya: parijata }, 'rules.ayurdaya'],
    [{ rasmi: { place: 'sign' } }, 'rules.rasmi'],
    [{ longevity: true, ayurdaya: { enmity: 'temporary' } }, 'rules.ayurdaya.enmity'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ ...request, rules }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }

  // A consumer's rule naming a shipped one holds where it holds.
  const shipped = answered.present[0].rule;
  const mine = {
    key: 'MINE',
    category: 'raja',
    source: { text: 'BPHS' },
    conditions: [{ type: 'rule', key: shipped }],
  };
  const withMine = ctx.chart.found({ ...request, rules: { shipped: ['NABHASAS'], rules: [mine] } }).rules;
  assert.ok(withMine.present.some((held) => held.rule === 'MINE'));

  assert.throws(
    () => ctx.chart.found({ ...request, rules: { rules: [{ key: 'X', category: 'raja' }] } }),
    (error) => error instanceof TeistroError && error.field === 'rules.rules[0]',
  );
  assert.throws(() => ctx.chart.found({ ...request, rules: ['NABHASAS'] }), /rules: expected/u);
  ctx.dispose();
});

/**
 * A request's plans come back as each chart's `plans`, holding no words —
 * and the test says them, by handing each item's `params` straight to
 * `intl.render`. That is the property the crossing exists for: no step
 * between the plan and the renderer (`03-design/plans-at-the-boundary.md`).
 */
test('plans compose in the same crossing, and render with nothing in between', () => {
  const ctx = context();
  const request = {
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  assert.equal(ctx.chart.found(request).plans, null, 'no composer, no plans');

  const plans = ctx.chart.found({
    ...request,
    rules: { shipped: ['NABHASAS'] },
    interpret: {
      placements: true,
      readings: true,
      strength: true,
      houses: true,
      positions: true,
      aspects: true,
      conditions: true,
      karakas: true,
      chalit: true,
      states: true,
      bhavaBala: true,
      vimshopaka: true,
      panchanga: true,
      dashaPhala: true,
      ashtakavarga: true,
    },
  }).plans;
  assert.ok(plans.placements.length > 0, 'every chart places its grahas');
  assert.ok(Array.isArray(plans.readings), 'asked for, so present');
  // The strengths read the Shadbala, which this request never asked for:
  // a composer's own section is computed for it.
  assert.equal(
    plans.strength.length,
    7 * 2,
    'the seven grahas, a score and a sufficiency each',
  );
  // And the houses read the bhavas, which this request never asked for either.
  assert.equal(plans.houses.length, 12 * 2, 'a sign and a lord each');
  // And the positions read the same states the placements do.
  assert.equal(plans.positions.length, 10, 'the lagna, then the nine grahas');
  // The drishtis read the aspects section, which this request never asked for.
  assert.ok(plans.aspects.length > 0, 'every chart holds a drishti');
  // The conditions and the karakas read the same states the placements do.
  assert.ok(plans.conditions.length >= 18, 'a dignity and a navamsha for each of the nine');
  assert.equal(plans.karakas.length, 15, 'seven of the seven, eight of the eight');
  // The chalit reads the chart's own grahas, so it needs no section at all;
  // it says only the placings the two house readings disagree on, and an
  // agreeing chart says none.
  assert.ok(Array.isArray(plans.chalit), 'asked for, so present');
  assert.ok(plans.chalit.length <= 9, 'at most one a graha');
  // The dasha phala reads its own section, computed for it like the rest:
  // three items a graha always, and a fourth only where the placement
  // tilts the dasha one way or the other.
  assert.ok(plans.dashaPhala.length >= 9 * 3, 'three a graha at least');
  assert.ok(plans.dashaPhala.length <= 9 * 4, 'and four at most');
  // The states read the same section the conditions do, and say the half
  // of it a `Placement` never carried: three items a graha at least, the
  // friendships and the two avasthas every chart decides.
  assert.ok(plans.states.length >= 9 * 3, 'three a graha at least');
  // The almanac says the five limbs and the Moon's pada; whether the birth
  // fell by day is said only where the chart says it.
  assert.equal(plans.bhavaBala.length, 12, 'one a bhava, in the wheel order');
  assert.equal(plans.vimshopaka.length, 7 * 4, 'seven grahas, four schemes each');
  assert.ok(plans.panchanga.length >= 6, 'five limbs and a pada');
  assert.ok(plans.panchanga.length <= 7, 'and the day at most');
  // The Ashtakavarga reads its own section *and* the placements: a graha's
  // bindus are the ones of the sign it stands in.
  assert.equal(plans.ashtakavarga.length, 7 + 12, 'a graha each, then a sign each');
  assert.ok(Object.isFrozen(plans.placements[0]), 'a plan handed out is a plan kept');

  let said = 0;
  for (const item of [
    ...plans.placements,
    ...plans.readings,
    ...plans.strength,
    ...plans.houses,
    ...plans.positions,
    ...plans.aspects,
    ...plans.conditions,
    ...plans.karakas,
    ...plans.dashaPhala,
    ...plans.states,
    ...plans.panchanga,
    ...plans.bhavaBala,
    ...plans.vimshopaka,
  ]) {
    assert.match(item.key, /^sdk\./u);
    const rendered = ctx.intl.render(item.key, item.params);
    assert.ok(rendered.text.length > 0, `${item.key} said nothing`);
    assert.equal(rendered.isFallback, false, `${item.key} fell back`);
    assert.deepEqual(rendered.warnings, [], `${item.key} warned`);
    said += 1;
  }
  assert.ok(said > 20, `only ${said} items said`);

  // One plan, said again in another locale: a plan carries no locale.
  ctx.intl.locale = 'ne-Deva-NP';
  const nepali = ctx.intl.render(plans.placements[0].key, plans.placements[0].params);
  assert.equal(nepali.isFallback, false);
  assert.notEqual(nepali.text, ctx.chart.found(request).plans, 'said, not empty');

  // A reading says what the rules answered, so it needs rules beside it.
  assert.throws(
    () => ctx.chart.found({ ...request, interpret: { readings: true } }),
    (error) => error instanceof TeistroError && error.field === 'interpret.readings',
  );
  // The Sade Sati plan says what a window found, so it needs one beside it;
  // with one and no pack loaded it is present and empty, which is an answer.
  assert.throws(
    () => ctx.chart.found({ ...request, interpret: { sadeSati: true } }),
    (error) => error instanceof TeistroError && error.field === 'interpret.sadeSati',
  );
  const periods = ctx.chart.found({
    ...request,
    sadeSati: { from: 2451545, to: 2462502.5 },
    interpret: { sadeSati: true },
  });
  assert.deepEqual(periods.plans.sadeSati, [], 'no pack, no words');
  assert.ok(periods.sadeSati.sadeSati.length > 0, 'the report is on the chart beside the plan');
  // The transits are said one plan an instant, from the readings beside
  // them, and need no corpus; asked without a gochar request, refused.
  assert.throws(
    () => ctx.chart.found({ ...request, interpret: { gochar: true } }),
    (error) => error instanceof TeistroError && error.field === 'interpret.gochar',
  );
  const transits = ctx.chart.found({
    ...request,
    gochar: { instants: [2461000.5, 2461365.5], ashtakavarga: true },
    interpret: { gochar: true },
  });
  assert.equal(transits.plans.gochar.length, 2, 'one plan an instant');
  assert.equal(transits.gochar.length, 2, 'the readings beside the plans');
  for (const plan of transits.plans.gochar) {
    assert.equal(plan[0].key, 'sdk.reason.gochar.from');
    assert.equal(plan.filter((item) => item.key === 'sdk.reason.gochar.transit').length, 9);
    for (const item of plan) {
      const said = ctx.intl.render(item.key, item.params);
      assert.equal(said.isFallback, false, item.key);
      assert.deepEqual(said.warnings, [], item.key);
    }
  }
  // And a composer that is not one is refused beside the ones that are.
  assert.throws(
    () => ctx.chart.found({ ...request, interpret: { readigns: true } }),
    (error) => error instanceof TeistroError && error.field === 'interpret',
  );
  assert.throws(() => ctx.chart.found({ ...request, interpret: ['placements'] }), /interpret: expected/u);
  ctx.dispose();
});

/**
 * A theme writes every drawing as SVG in the context's locale; every field a
 * theme record can name is one the SDK reads, and a wrong one is refused by
 * its path.
 */
test('a theme writes each drawing as SVG, and a wrong one is refused by its field', () => {
  const ctx = context();
  const request = {
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    drawings: [
      { layout: ChartLayout.NorthIndian, varga: Varga.D1 },
      { layout: ChartLayout.WesternWheel, varga: Varga.D1 },
    ],
  };
  assert.equal(ctx.chart.found(request).drawings[0].svg, undefined, 'no theme, no SVG');

  const [north, wheel] = ctx.chart.found({ ...request, theme: 'DARK' }).drawings;
  assert.match(north.svg, /^<svg xmlns="http:\/\/www\.w3\.org\/2000\/svg"/u);
  assert.match(north.svg, /data-body="graha\.SUN">सू/u, 'written in the locale');
  assert.match(north.svg, /fill="#121212"/u, 'in the dark theme');
  assert.match(wheel.svg, /<line /u, 'a wheel ticks its marks');

  // Every field a record can name, so a key the SDK does not read fails here.
  const every = {
    extends: 'LIGHT',
    style: {
      size: 600,
      background: '#fafafa',
      ink: '#202020',
      cell: '#ffffff',
      lagna_cell: '#fff0d0',
      accent: '#aa0000',
      stroke: 0.003,
      font_family: 'Noto Sans Devanagari, sans-serif',
      body_size: 0.04,
      label_size: 0.03,
      mark_size: 0.03,
      advance: 0.6,
      line_height: 1.25,
      baseline_shift: 0.35,
      body_colours: { 'graha.SUN': '#e53935' },
    },
    content: {
      body_form: 'GLYPH',
      cell_label: 'HOUSE',
      lagna_mark: false,
      retrograde_mark: '*',
      retrograde_place: 'BEFORE',
      mark_nodes: true,
      degrees: true,
      minutes: true,
      degree_separator: '',
    },
  };
  const custom = ctx.chart.found({ ...request, theme: every }).drawings[0].svg;
  assert.match(custom, /viewBox="0 0 600 600"/u);
  assert.match(custom, /fill="#e53935" text-anchor="middle" data-body="graha\.SUN">☉[०-९]{2}°[०-९]{2}&#39;/u, 'its own colour, joined, and the degree and minute in two of the locale\'s digits');

  assert.throws(
    () => ctx.chart.found({ ...request, theme: { style: { ink: 'black' } } }),
    (error) => error instanceof TeistroError && error.field === 'theme.style.ink',
  );
  // A theme is named by its key, as every other word is; the lowercase
  // name is refused with the keys it could have been.
  for (const name of ['sepia', 'dark']) {
    assert.throws(
      () => ctx.chart.found({ ...request, theme: name }),
      (error) => error instanceof TeistroError && error.field === 'theme.extends' && /"DARK"/u.test(error.hint),
    );
  }
  assert.throws(() => ctx.chart.found({ ...request, theme: 7 }), /theme: expected/u);
  ctx.dispose();
});

/**
 * A consumer's own layout: a shipped row copied, renamed and registered,
 * drawn by its key, and a wrong row refused by its place and field
 * (`03-design/chart-geometry.md` §7f).
 */
test('a layout of your own is registered, drawn by its key, and refused by its field', () => {
  const base = context();
  const row = base.chart.layout('SOUTH_INDIAN');
  assert.deepEqual(base.chart.layout(ChartLayout.SouthIndian), row, 'bare or full');
  assert.equal(row.shape.kind, 'GRID');
  assert.equal(row.shape.direction, 'CLOCKWISE', 'the words a row answers are keys');
  assert.throws(
    () => base.chart.layout('ACME_KERALA'),
    (error) => error instanceof TeistroError && error.field === 'key' && /NORTH_INDIAN/u.test(error.hint),
  );
  base.dispose();

  const kerala = { ...row, key: 'ACME_KERALA' };
  const ctx = context({ layouts: [kerala] });
  assert.deepEqual(ctx.chart.layout('chart_layout.ACME_KERALA'), kerala);
  assert.equal(ctx.keys.name(ctx.keys.id('chart_layout.ACME_KERALA')), 'chart_layout.ACME_KERALA');

  const [south, own] = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    drawings: [
      { layout: ChartLayout.SouthIndian, varga: Varga.D1 },
      { layout: 'chart_layout.ACME_KERALA', varga: Varga.D1 },
    ],
    theme: 'LIGHT',
  }).drawings;
  assert.equal(own.layout, 'chart_layout.ACME_KERALA');
  assert.deepEqual(own.cells, south.cells, 'the same row draws the same chart');
  assert.equal(own.svg, south.svg);
  // A key this context did not register is refused here, before the boundary.
  assert.throws(
    () =>
      ctx.chart.found({
        instant: 2451545,
        place: { latitude: 0, longitude: 0 },
        utcOffsetSeconds: 0,
        drawings: [{ layout: 'chart_layout.ACME_ODIA', varga: Varga.D1 }],
      }),
    /drawings\[0\]\.layout: expected .* registered/u,
  );
  ctx.dispose();

  const refused = (layouts) => () => context({ layouts });
  const field = (name) => (error) => error instanceof TeistroError && error.field === name;
  assert.throws(refused([kerala, row]), field('options.layouts_json[1].key'), 'a shipped key');
  assert.throws(refused([kerala, kerala]), field('options.layouts_json[1].key'), 'a key taken twice');
  assert.throws(
    refused([{ ...kerala, shape: { ...kerala.shape, heading: 'CLOCKWISE' } }]),
    field('options.layouts_json[0].shape.heading'),
    'a misspelt field',
  );
  assert.throws(() => context({ layouts: kerala }), /layouts: expected an array/u);
});

/**
 * A chart's Ashtakavarga crosses whole: each graha's bindus holding the
 * classical totals, the sum, and each graha's reductions under the default
 * reading; `null` unless asked.
 */
test('a chart carries its Ashtakavarga, each graha\'s bindus and their reductions', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const chart = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, ashtakavarga: true });
  assert.equal(ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).ashtakavarga, null);
  const { shodhana, ekadhipatya, grahas, sarva, reduced } = chart.ashtakavarga;
  assert.deepEqual([shodhana, ekadhipatya], ['EACH_GRAHA', 'BPHS']);
  assert.deepEqual(
    grahas.map((g) => g.bindus.reduce((a, b) => a + b, 0)),
    [48, 49, 39, 54, 56, 52, 39],
  );
  assert.equal(sarva.reduce((a, b) => a + b, 0), 337);
  assert.deepEqual(
    reduced,
    sarva.map((_, sign) => grahas.reduce((sum, g) => sum + g.reduced[sign], 0)),
    'the reduced sum is the grahas\' own reductions summed',
  );
  assert.ok(grahas.every((g) => g.yogaPinda === g.rashiPinda + g.grahaPinda));
  ctx.dispose();
});

/** Vimshottari's table, under a consumer's key. */
const VIMSHOTTARI_TWIN = {
  kernel: 'UDU',
  key: 'ACME_VIMSHOTTARI',
  lords: [['KETU', 7], ['VENUS', 20], ['SUN', 6], ['MOON', 10], ['MARS', 7], ['RAHU', 18], ['JUPITER', 16], ['SATURN', 19], ['MERCURY', 17]]
    .map(([graha, years]) => ({ graha, years })),
  reference: 'ASHWINI',
};

/** Chara's row under a consumer's key, the other kernel's twin. */
const CHARA_TWIN = { kernel: 'RASHI', key: 'ACME_CHARA' };

/**
 * A consumer's system may count over the twenty-eight nakshatras with Abhijit
 * in groups of its own: Shashtihayani stated as BPHS states it reads as the
 * catalogued one (`docs/03-design/dasha-kernels.md`, crux C1).
 */
test('a consumer system counted over the wheel with Abhijit reads as the text row', () => {
  const shashti = {
    kernel: 'UDU',
    key: 'ACME_SHASHTI',
    lords: [['JUPITER', 10], ['SUN', 10], ['MARS', 10], ['MOON', 6], ['MERCURY', 6], ['VENUS', 6], ['SATURN', 6], ['RAHU', 6]]
      .map(([graha, years]) => ({ graha, years })),
    reference: 'ASHWINI',
    groups: [3, 4, 3, 4, 3, 4, 3, 4],
    wheel: 'WITH_ABHIJIT',
    repeats: false,
  };
  const ctx = context({ dashaSystems: [shashti] });
  const [consumer, shipped] = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    dashas: ['dasha_system.ACME_SHASHTI', DashaSystem.Shashtihayani],
  }).dashas;
  assert.deepEqual(consumer.periods, shipped.periods);
  assert.deepEqual(consumer.balance, shipped.balance);
  assert.throws(
    () => context({ dashaSystems: [{ ...shashti, groups: [3, 4] }] }),
    (error) => error instanceof TeistroError && error.field === 'options.dashas_json[0].groups',
  );
  ctx.dispose();
});

/**
 * A study's dasha may be a consumer's own: its periods deliver as its twin's
 * do, and only the registration the input hash seals differs.
 */
test('an event study reads a dasha system the context registered', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', dashaSystems: [VIMSHOTTARI_TWIN] });
  const place = { latitude: 27.7172, longitude: 85.324 };
  const subjects = [0, 1, 2, 3, 4, 5].map((i) => ({
    birth: { instant: 2447000.25 + 977.3 * i, place, utcOffsetSeconds: 20700 },
    event: 2447000.25 + 977.3 * i + 9000.5,
  }));
  const timed = (dasha) =>
    ctx.research.timed({
      subjects,
      rules: { shipped: ['YOGAS'] },
      dasha,
      shuffle: 'AGES_AT_EVENT',
      test: { seed: 1, permutations: 19 },
    });
  const own = timed('dasha_system.ACME_VIMSHOTTARI');
  const shipped = timed(DashaSystem.Vimshottari);
  assert.deepEqual(own.rows, shipped.rows);
  assert.notEqual(own.provenance.inputHash, shipped.provenance.inputHash);
  assert.throws(
    () => timed('dasha_system.ACME_OTHER'),
    (error) => error instanceof TeistroError && error.field === 'dasha',
  );
  ctx.dispose();
});

/**
 * A consumer's own dasha system crosses: registered on the context, asked for
 * by its key, named by it in the answer, and every period its catalogued
 * twin's; a definition the checks refuse is named by its place and field.
 */
test('a consumer dasha system registers, is asked for by its key and reads as its twin', () => {
  const ctx = context({ dashaSystems: [VIMSHOTTARI_TWIN, CHARA_TWIN] });
  const chart = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    dashas: ['dasha_system.ACME_VIMSHOTTARI', DashaSystem.Vimshottari],
  });
  const [consumer, shipped] = chart.dashas;
  assert.equal(consumer.system, 'dasha_system.ACME_VIMSHOTTARI');
  assert.equal(shipped.system, DashaSystem.Vimshottari);
  assert.deepEqual(consumer.periods, shipped.periods);
  assert.deepEqual(consumer.balance, shipped.balance);
  assert.equal(ctx.keys.name(ctx.keys.id('dasha_system.ACME_VIMSHOTTARI')), 'dasha_system.ACME_VIMSHOTTARI');
  // The batch knows a registered system's key by the id inside its packed
  // key — the low half — which is how a consumer reads back a name the
  // catalogue never had. An id the batch never saw answers with nothing
  // rather than with a guess.
  const registered = ctx.keys.id('dasha_system.ACME_VIMSHOTTARI') & 0xffff;
  assert.equal(chart.batch.dashaName(registered), 'dasha_system.ACME_VIMSHOTTARI');
  assert.equal(chart.batch.dashaName(0xfffe), undefined, 'an id it never saw');
  // The other kernel, the same way: a sign-based system of one's own answers
  // as the catalogued row it copies (`03-design/dasha-coverage-measured.md`).
  const signs = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    dashas: ['dasha_system.ACME_CHARA', DashaSystem.Chara],
  });
  const [own, chara] = signs.dashas;
  assert.equal(own.system, 'dasha_system.ACME_CHARA');
  assert.equal(chara.system, DashaSystem.Chara);
  assert.deepEqual(own.periods, chara.periods);
  assert.equal(own.seed, null, 'a sign-based dasha has no seed');
  assert.throws(
    () => ctx.chart.found({ instant: 2451545, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, dashas: ['dasha_system.ACME_OTHER'] }),
    (error) => error instanceof TypeError && error.message.startsWith('dashas[0]'),
  );
  ctx.dispose();
  assert.throws(
    () => context({ dashaSystems: [{ ...VIMSHOTTARI_TWIN, span: 0 }] }),
    (error) => error instanceof TeistroError && error.field === 'options.dashas_json[0].span',
  );
  assert.throws(
    () => context({ dashaSystems: [{ ...CHARA_TWIN, stronger_of: [1, 13] }] }),
    (error) => error instanceof TeistroError && error.field === 'options.dashas_json[0].stronger_of[1]',
  );
  // A field in another spelling is refused by name, not read as its default.
  assert.throws(
    () => context({ dashaSystems: [{ ...CHARA_TWIN, namedLord: 'FIRST' }] }),
    (error) => error instanceof TeistroError && error.field === 'options.dashas_json[0].namedLord',
  );
});

/**
 * The annual charts cross: a request's `varsha` answers each chart's
 * returns in year order, ragged per chart, and the instant founds as a
 * chart of its own (`03-design/annual-chart.md`).
 */
test('a chart carries the annual charts its birth opens', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const chart = ctx.chart.found({
    instant: 2447995.4895833335,
    place,
    utcOffsetSeconds: 20700,
    varsha: { reading: 'SIDEREAL', through: 12 },
  });
  const years = chart.praveshas;
  assert.equal(years.length, 12);
  assert.deepEqual(years.map((one) => one.year), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
  assert.ok(years[0].instant > 2447995.4895833335, 'a return is after its birth');
  // Eleven sidereal years between the first and the twelfth, to a day.
  const span = years[11].instant - years[0].instant;
  assert.ok(Math.abs(span - 11 * 365.2564) < 1, `${span} days`);

  // The Muntha advances one sign a year from the birth lagna, and comes
  // home after twelve — the whole of its rule, asserted against the rule
  // and not against a recorded answer.
  const natal = ctx.chart.found({ instant: 2447995.4895833335, place, utcOffsetSeconds: 20700 });
  const lagna = Math.floor(natal.lagnaDeg / 30);
  const signs = years.map((one) => one.muntha.sign);
  assert.deepEqual(
    signs,
    years.map((one) => RashiById.get((lagna + one.year) % 12)),
  );
  assert.equal(signs[11], RashiById.get(lagna % 12));
  assert.ok(years.every((one) => one.muntha.lord !== 'unknown'));

  // Both readings of the degree give the same sign and part inside it.
  const carried = ctx.chart.found({
    instant: 2447995.4895833335,
    place,
    utcOffsetSeconds: 20700,
    varsha: { through: 12, muntha: 'NATAL_DEGREE' },
  }).praveshas;
  assert.deepEqual(carried.map((one) => one.muntha.sign), signs);
  assert.ok(
    carried.every((one, i) => one.muntha.longitudeDeg >= years[i].muntha.longitudeDeg),
    'the natal degree is carried forward, never backward',
  );

  // No place, no chart founded: the instants alone, as before.
  assert.ok(years.every((one) => one.annual === null));

  // At the birthplace each year's chart comes back with its five
  // office-bearers; the birth lagna's lord is the one every year shares,
  // and the Muntha's lord is the one already on the return.
  const cast = ctx.chart.found({
    instant: 2447995.4895833335,
    place,
    utcOffsetSeconds: 20700,
    varsha: { through: 12, place: 'birth' },
  }).praveshas;
  assert.ok(cast.every((one) => one.annual !== null));
  assert.ok(cast.every((one) => one.annual.officeBearers.janmaLagna === cast[0].annual.officeBearers.janmaLagna));
  assert.ok(cast.every((one) => one.annual.officeBearers.muntha === one.muntha.lord));
  assert.ok(cast.every((one) => typeof one.annual.byDay === 'boolean'));
  // Founding the same instant here gives the same lagna the batch read.
  const again = ctx.chart.found({ instant: cast[3].instant, place, utcOffsetSeconds: 20700 });
  assert.equal(again.lagnaDeg, cast[3].annual.lagnaDeg);

  // Each year names a lord, chosen among its own claimants and for a
  // reason the answer carries.
  for (const one of cast) {
    const lord = one.annual.yearLord;
    assert.ok(lord.claims.length >= 1 && lord.claims.length <= 5);
    // Among its own claimants, unless it succeeds the Moon, whose Ithasala
    // may be with any planet.
    const succeedsTheMoon = ['MOONS_ITHASALA', 'MOONS_SIGN_LORD'].includes(lord.chosen);
    assert.ok(succeedsTheMoon || lord.claims.some((claim) => claim.graha === lord.graha));
    if (succeedsTheMoon) assert.equal(lord.moonPassedOver, true);
    // Ranked strongest first, and the strength reads as the sources write it.
    const ranked = lord.claims.map((claim) => claim.vishwa.total);
    assert.deepEqual(ranked, [...ranked].sort((a, b) => b - a));
    assert.match(lord.vishwa.toString(), /^\d\d:\d\d:\d\d$/);
    assert.equal(lord.vishwa.units, Math.trunc(lord.vishwa.total / 3600));
    assert.ok(typeof lord.chosen === 'string' && lord.chosen !== 'unknown');
    assert.equal(typeof lord.moonPassedOver, 'boolean');
  }

  // The pairs that make a yoga: never a neutral aspect, and each of Table
  // X-3's four kinds standing where its own degrees put it. Vartamana is
  // a degree or more behind, Poorna inside that degree, Ishrafa a degree
  // or more past, and only Bhavishyat may sit outside the orb -- it acts
  // from the next sign, where the distance is a different one.
  const kinds = new Set();
  for (const one of cast) {
    for (const pair of one.annual.yogas) {
      assert.notEqual(pair.drishti, 'NONE', 'a neutral pair makes no yoga');
      assert.ok(pair.orbDeg > 0);
      kinds.add(pair.yoga);
      if (pair.yoga === 'ITHASALA_VARTAMANA') assert.ok(pair.apartDeg >= 1);
      if (pair.yoga === 'ITHASALA_POORNA') assert.ok(Math.abs(pair.apartDeg) < 1);
      if (pair.yoga === 'ISHRAFA') assert.ok(pair.apartDeg <= -1);
      assert.ok(
        Math.abs(pair.apartDeg) <= pair.orbDeg || pair.yoga === 'ITHASALA_BHAVISHYAT',
      );
    }
  }
  // The corpus's own years reach every kind the boundary can say, so a
  // variant that stopped crossing would be noticed here and not only in
  // the enum's member count.
  assert.deepEqual(
    [...kinds].sort(),
    ['ISHRAFA', 'ITHASALA_BHAVISHYAT', 'ITHASALA_POORNA', 'ITHASALA_VARTAMANA'],
  );

  // At a residence, in the place shape `found` takes, the lagnas move.
  const delhi = ctx.chart.found({
    instant: 2447995.4895833335,
    place,
    utcOffsetSeconds: 20700,
    varsha: {
      through: 12,
      place: { latitude: 28.6139, longitude: 77.209, altitude: 216, utcOffsetSeconds: 19800 },
    },
  }).praveshas;
  assert.ok(delhi.every((one, i) => Math.abs(one.annual.lagnaDeg - cast[i].annual.lagnaDeg) > 0.1));
  assert.throws(
    () => ctx.chart.found({
      instant: 2447995.4895833335,
      place,
      utcOffsetSeconds: 20700,
      varsha: { through: 12, place: 'home' },
    }),
    (error) => error.field === 'varsha.place' && /"birth"/.test(error.message),
  );

  // The instant founds as a chart of its own; the place is the caller's.
  const annual = ctx.chart.found({ instant: years[11].instant, place, utcOffsetSeconds: 20700 });
  assert.equal(annual.instant, years[11].instant);

  // Not asked for is empty, not zeroes.
  assert.deepEqual(
    ctx.chart.found({ instant: 2447995.4895833335, place, utcOffsetSeconds: 20700 }).praveshas,
    [],
  );

  // The rivals are asked for by name and are not the same instant.
  const tropical = ctx.chart.found({
    instant: 2447995.4895833335,
    place,
    utcOffsetSeconds: 20700,
    varsha: { reading: 'TROPICAL', through: 12 },
  }).praveshas;
  assert.notEqual(tropical[11].instant, years[11].instant);

  assert.throws(
    () => ctx.chart.found({
      instant: 2447995.4895833335,
      place,
      utcOffsetSeconds: 20700,
      varsha: { reading: 'SIDEREAL', through: 0 },
    }),
    (error) => error instanceof TeistroError && error.field === 'varsha.through',
  );
  ctx.dispose();
});

/**
 * A year's chart answers the sixteen Tajika yogas for the matters the
 * request names, in its order, each carrying its question, the lords'
 * pair and what it could not answer (`03-design/tajika-yogas.md`).
 */
test("a year's chart answers the Tajika yogas for the matters asked", () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const years = (varsha) =>
    ctx.chart.found({ instant: 2447995.4895833335, place, utcOffsetSeconds: 20700, varsha })
      .praveshas;

  const asked = years({ through: 6, place: 'birth', matters: [7, 1] });
  for (const one of asked) {
    const { matters, retrograde, combust } = one.annual;
    assert.deepEqual(matters.map((matter) => matter.house), [7, 1]);
    assert.ok([...retrograde, ...combust].every((graha) => graha.startsWith('graha.')));
    for (const matter of matters) {
      // The build computes all sixteen, and the façade reads the states,
      // so every one answers true or false and none is left unanswered.
      assert.deepEqual(matter.unanswered, []);
      assert.equal(typeof matter.holds('KUTTHA'), 'boolean');
      assert.equal(typeof matter.holds('ITHASALA'), 'boolean');
      assert.equal(matter.karyesha !== matter.lagnesha, !matter.sameLord);
      for (const held of matter.held) {
        // A yoga made by the pair carries the matter's own pair.
        if (held.between !== null) assert.equal(held.between, matter.between);
        if (held.legs !== null) assert.equal(held.legs.length, 2);
        assert.equal(held.afflictions !== null, ['RUDDA', 'DURAPHA'].includes(held.yoga));
      }
      // An Ithasala holds exactly where the pair make one.
      const pairYoga = matter.between?.yoga ?? null;
      assert.equal(matter.holds('ITHASALA'), pairYoga !== null && pairYoga.startsWith('ITHASALA'));
    }
    // The first house's lord is the lagnesha: no pair, and only the two
    // facts about the chart can hold.
    const [, first] = matters;
    assert.ok(first.sameLord);
    assert.equal(first.between, null);
    assert.ok(first.held.every((held) => ['IKABALA', 'INDUVARA'].includes(held.yoga)));
  }

  // `'all'` is the twelve, first to twelfth; unasked is none.
  const every = years({ through: 2, place: 'birth', matters: 'all' });
  assert.deepEqual(every[0].annual.matters.map((matter) => matter.house), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
  assert.deepEqual(years({ through: 2, place: 'birth' })[0].annual.matters, []);
  // Tambira's "some authorities" can only add.
  const tambiras = (found) =>
    found.flatMap((one) => one.annual.matters).filter((matter) => matter.holds('TAMBIRA')).length;
  const either = years({ through: 2, place: 'birth', matters: 'all', yogas: { tambira: 'EITHER_LORD' } });
  assert.ok(tambiras(either) >= tambiras(every));
  // The commentary's full Moon can only take a Kuttha away.
  const kutthas = (found) =>
    found.flatMap((one) => one.annual.matters).filter((matter) => matter.holds('KUTTHA')).length;
  const waxing = years({ through: 2, place: 'birth', matters: 'all', yogas: { moonBenefic: 'WAXING' } });
  assert.ok(kutthas(waxing) <= kutthas(every));

  // The rule records read in the casing these types declare.
  years({ through: 2, place: 'birth', varshesha: { noneAspects: 'ANNUAL_LAGNA_LORD' } });
  years({
    through: 2,
    place: 'birth',
    varshesha: { noneAspects: 'STRONGEST', moon: 'ITHASALA', moonPartner: 'OFFICE_BEARER', drishti: { subDegree: 'ISHRAFA' } },
  });
  years({ through: 2, place: 'birth', matters: [10], yogas: { weakBelow: 4 * 3600, strongFrom: 12 * 3600 } });

  // Each refusal names the field written.
  const refused = (varsha, field) =>
    assert.throws(() => years(varsha), (error) => error instanceof TeistroError && error.field === field);
  refused({ through: 2, matters: [7] }, 'varsha.matters');
  refused({ through: 2, place: 'birth', matters: [7, 7] }, 'varsha.matters');
  refused({ through: 2, place: 'birth', matters: [13] }, 'varsha.matters');
  refused(
    { through: 2, place: 'birth', matters: [7], yogas: { weakBelow: 12 * 3600, strongFrom: 4 * 3600 } },
    'varsha.yogas.strongFrom',
  );
  ctx.dispose();
});

/**
 * A year's chart answers the annual dashas the request names, in its order:
 * each opens on its return and closes on the next, and its periods run end
 * to end (`03-design/annual-dashas.md`).
 */
test("a year's chart answers the annual dashas asked for", () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const years = (varsha) =>
    ctx.chart.found({ instant: 2447995.4895833335, place, utcOffsetSeconds: 20700, varsha })
      .praveshas;

  // A system is asked for by the key it is read back as.
  const asked = years({ through: 3, place: 'birth', dashas: [DashaSystem.Mudda, DashaSystem.Patyayini] });
  for (const [k, { instant, annual }] of asked.entries()) {
    const [mudda, patyayini] = annual.dashas;
    assert.deepEqual(annual.dashas.map((one) => one.system), [DashaSystem.Mudda, DashaSystem.Patyayini]);
    for (const dasha of annual.dashas) {
      assert.equal(dasha.year.from, instant);
      if (k + 1 < asked.length) assert.ok(Math.abs(dasha.year.to - asked[k + 1].instant) < 2e-7);
      assert.equal(dasha.firstLord, dasha.ring.shares[dasha.ring.first].lord);
      // The mahadashas run end to end across the year.
      const mahas = dasha.periods.filter((period) => period.level === 1);
      assert.equal(mahas[0].from, dasha.year.from);
      assert.equal(mahas.at(-1).to, dasha.year.to);
      for (let i = 1; i < mahas.length; i += 1) assert.equal(mahas[i].from, mahas[i - 1].to);
      // The chain running mid-year is a mahadasha and one of its own.
      const chain = dasha.at((dasha.year.from + dasha.year.to) / 2);
      assert.equal(chain.length, 2);
      assert.ok(chain[1].path.startsWith(`${chain[0].path}/`));
      assert.deepEqual(dasha.at(dasha.year.to), []);
    }
    // The Mudda is seeded by the birth Moon and runs round the nine; the
    // Patyayini is read from the year's chart, its lagna a sign's share.
    assert.ok(mudda.seed.startsWith('nakshatra.'));
    assert.equal(mudda.ring.shares.length, 9);
    assert.ok(mudda.ring.remaining > 0 && mudda.ring.remaining <= 1);
    assert.equal(patyayini.seed, null);
    assert.equal(patyayini.ring.remaining, null);
    assert.equal(patyayini.ring.shares.filter((share) => share.sign !== null).length, 1);
    assert.ok(patyayini.periods.some((period) => period.sign !== null));
  }
  const firsts = asked.map(({ annual }) => annual.dashas[0].ring.first);
  assert.deepEqual(firsts.slice(1), firsts.slice(0, -1).map((first) => (first + 1) % 9));

  // `'all'` is the three in the catalogue's order; unasked is none.
  const every = years({ through: 1, place: 'birth', dashas: 'all' })[0].annual.dashas;
  assert.deepEqual(every.map((one) => one.system), [
    DashaSystem.Patyayini,
    DashaSystem.Mudda,
    DashaSystem.VarshaYogini,
  ]);
  assert.deepEqual(years({ through: 1, place: 'birth' })[0].annual.dashas, []);
  // The rules read in the casing these types declare.
  const days = years({
    through: 1,
    place: 'birth',
    dashas: ['dasha_system.MUDDA'],
    dashaRules: { clock: { DAYS: 360 }, depth: 1, birthPeriod: 'ELAPSED', measure: 'TEMPORAL' },
  })[0].annual.dashas[0];
  assert.equal(days.year.to - days.year.from, 360);
  assert.ok(days.periods.every((period) => period.level === 1));

  // Each refusal names the field written.
  const refused = (varsha, field) =>
    assert.throws(() => years(varsha), (error) => error instanceof TeistroError && error.field === field);
  refused({ through: 2, dashas: [DashaSystem.Mudda] }, 'varsha.dashas');
  refused({ through: 2, place: 'birth', dashas: [DashaSystem.Vimshottari] }, 'varsha.dashas');
  refused({ through: 2, place: 'birth', dashas: ['MUDDA', DashaSystem.Mudda] }, 'varsha.dashas');
  refused({ through: 2, place: 'birth', dashas: 'all', dashaRules: { clock: { DAYS: -1 } } }, 'varsha.dashaRules.clock');
  refused({ through: 2, place: 'birth', dashas: 'all', dashaRules: { birth_period: 'ELAPSED' } }, 'varsha.dashaRules.birth_period');
  ctx.dispose();
});

/**
 * A year's chart answers the sahams the request names, in its order, each
 * where it fell and what it fell in (`03-design/tajika-sahams.md`).
 */
test("a year's chart answers the sahams asked for", () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const years = (varsha) =>
    ctx.chart.found({ instant: 2447995.4895833335, place, utcOffsetSeconds: 20700, varsha })
      .praveshas;
  const signs = [...RashiById.values()];

  const asked = years({ through: 4, place: 'birth', sahams: ['VIVAHA', 'PUNYA'] });
  for (const { annual } of asked) {
    assert.deepEqual(annual.sahams.map((one) => one.saham), ['VIVAHA', 'PUNYA']);
    const lagna = Math.floor(annual.lagnaDeg / 30);
    for (const one of annual.sahams) {
      assert.ok(one.longitudeDeg >= 0 && one.longitudeDeg < 360);
      const sign = Math.floor(one.longitudeDeg / 30);
      assert.equal(one.sign, signs[sign]);
      assert.equal(one.house, ((sign - lagna + 12) % 12) + 1);
      assert.ok(one.lord.startsWith('graha.'));
      assert.equal(typeof one.addedSign, 'boolean');
    }
  }

  // `'all'` is the forty-one in the source's order; unasked is none.
  const every = years({ through: 1, place: 'birth', sahams: 'all' })[0].annual.sahams;
  assert.deepEqual(every.map((one) => one.saham), [...SahamById.values()]);
  assert.deepEqual(years({ through: 1, place: 'birth' })[0].annual.sahams, []);
  // The rules read in the casing these types declare.
  const never = years({ through: 2, place: 'birth', sahams: 'all', sahamRules: { addSign: 'NEVER' } });
  assert.ok(never.every(({ annual }) => annual.sahams.every((one) => !one.addedSign)));
  years({ through: 1, place: 'birth', sahams: ['MRITYU'], sahamRules: { houses: 'EQUAL', roga: 'SATURN' } });

  // Each refusal names the field written.
  const refused = (varsha, field) =>
    assert.throws(() => years(varsha), (error) => error instanceof TeistroError && error.field === field);
  refused({ through: 2, place: 'birth', sahams: ['PUNYA', 'PUNYA'] }, 'varsha.sahams');
  refused({ through: 2, place: 'birth', sahams: ['pnya'] }, 'varsha.sahams[0]');
  refused({ through: 2, place: 'birth', sahams: ['PUNYA'], sahamRules: { add_sign: 'NEVER' } }, 'varsha.sahamRules.add_sign');
  refused({ through: 1, sahams: ['PUNYA'], sahamStrength: { natures: 'vedic' } }, 'varsha.sahamStrength.natures');
  refused({ through: 1, place: 'birth', harshaRules: { venus: 'sixth' } }, 'varsha.harshaRules.venus');

  // Each saham carries its strength, clause by clause and never weighed.
  const found = ctx.chart.found({
    instant: 2447995.4895833335,
    place,
    utcOffsetSeconds: 20700,
    varsha: { through: 2, place: 'birth', sahams: 'all', harshaRules: { venus: 'TWELFTH' } },
  });
  for (const { annual } of found.praveshas) {
    for (const one of annual.sahams) {
      // The two (c) clauses negate each other: exactly one holds.
      const near = one.strong.includes('LORD_CONJOINS') || one.strong.includes('LORD_ASPECTS_SAHAM');
      assert.notEqual(near, one.weak.includes('LORD_APART'));
      assert.equal(one.seven.length, 7);
      assert.equal(one.seven.find((s) => s.graha === one.lord)?.company, one.strong.includes('LORD_CONJOINS'));
      assert.equal(typeof one.inNodeAxis, 'boolean');
      assert.equal(one.handicapped, [6, 8, 12].includes(one.house));
      assert.ok(one.lordVishwa.total >= 0);
    }
    // The Harsha bala, every year, seven planets, five units a part.
    assert.equal(annual.harsha.length, 7);
    for (const h of annual.harsha) {
      const parts = [h.sthana, h.uchchaSwakshetra, h.striPurusha, h.dinaRatri].filter(Boolean).length;
      assert.equal(h.total, 5 * parts);
    }
  }
  // The birth's own sahams come beside the years', and need no place.
  assert.equal(found.sahams.length, 41);
  assert.ok(found.sahams.every((one) => !one.strong.includes('WITH_YEAR_LORD')));
  const natal = ctx.chart.found({ instant: 2447995.4895833335, place, utcOffsetSeconds: 20700, varsha: { through: 1, sahams: ['PUNYA'] } });
  assert.deepEqual(natal.sahams.map((one) => one.saham), ['PUNYA']);
  assert.equal(natal.praveshas[0].annual, null);
  ctx.dispose();
});

/**
 * A chart's dasha phala crosses whole: the nine grahas' Subhankas within
 * each varga's share and complementary in total, a nature and a phase each;
 * `null` unless asked, and the Shadbala's rays beside the phalas.
 */
/**
 * A chart's Jaimini significators cross whole: the karakamsha with nine
 * houses in each chart, the Atmakaraka's own navamsha the first from it, and
 * the Brahma graha found or its absence named — never both, never neither;
 * `null` unless asked.
 */
test('a chart carries its karakamsha and its Brahma graha, or why there is none', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  assert.equal(ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).jaimini, null);
  const outcomes = new Set();
  for (let step = 0; step < 40; step += 1) {
    const chart = ctx.chart.found({ instant: 2451545 + step * 0.37, place, utcOffsetSeconds: 20700, jaimini: true });
    const { karakamsha: k, brahma: b } = chart.jaimini;
    assert.match(k.atmakaraka, /^graha\./);
    assert.match(k.sign, /^rashi\./);
    for (const houses of [k.inRasi, k.inNavamsha]) {
      assert.equal(houses.length, 9);
      houses.forEach((house) => assert.ok(house >= 1 && house <= 12, `${house}`));
    }
    const at = ['graha.SUN', 'graha.MOON', 'graha.MARS', 'graha.MERCURY', 'graha.JUPITER', 'graha.VENUS', 'graha.SATURN', 'graha.RAHU', 'graha.KETU'].indexOf(k.atmakaraka);
    assert.equal(k.inNavamsha[at], 1, 'the Atmakaraka stands in the karakamsha');
    assert.equal(b.rule, 'VERSES');
    assert.equal(b.graha === null, b.none !== null, `${b.graha} ${b.none}`);
    if (b.graha !== null) assert.ok(b.qualified.includes(b.passedFrom ?? b.graha), `${b.graha}`);
    outcomes.add(b.none ?? 'FOUND');
    const arudhas = chart.jaimini.grahaArudhas;
    assert.equal(arudhas.length, 9);
    arudhas.slice(0, 7).forEach((sign) => assert.match(sign, /^rashi\./));
    // The default co-lordship gives the nodes no own sign, so no arudha.
    assert.deepEqual(arudhas.slice(7), [null, null]);
  }
  assert.ok(outcomes.has('FOUND') && outcomes.size > 1, [...outcomes].join());
  ctx.dispose();
});

test('a chart carries its sthira karakas and karaka bhavas', () => {
  // BPHS ch. 32 vv. 18 to 24, as `03-design/jaimini-significators.md` §7
  // tabulates them: the table's order, the verse's candidates, a pair's
  // stronger chosen and saying how, and each house counted from its graha.
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const grahas = ['graha.SUN', 'graha.MOON', 'graha.MARS', 'graha.MERCURY', 'graha.JUPITER', 'graha.VENUS', 'graha.SATURN'];
  const [sun, moon, mars, mercury, jupiter, venus, saturn] = grahas;
  const sthira = [
    ['FATHER', [sun, venus]],
    ['MOTHER', [moon, mars]],
    ['SISTER', [mars]],
    ['WIFES_BROTHER', [mars]],
    ['YOUNGER_BROTHER', [mars]],
    ['MATERNAL_RELATIVES', [mercury]],
    ['MATERNAL_UNCLE', [mercury]],
    ['PATERNAL_GRANDFATHER', [jupiter]],
    ['HUSBAND', [venus]],
    ['SON', [saturn]],
  ];
  const bhavas = [
    [sun, 9, 'FATHER'],
    [moon, 4, 'MOTHER'],
    [mars, 3, 'BROTHER'],
    [mercury, 6, 'MATERNAL_UNCLE'],
    [jupiter, 5, 'SON'],
    [venus, 7, 'WIFE'],
    [saturn, 8, 'DEATH'],
  ];
  const rashis = ['ARIES', 'TAURUS', 'GEMINI', 'CANCER', 'LEO', 'VIRGO', 'LIBRA', 'SCORPIO', 'SAGITTARIUS', 'CAPRICORN', 'AQUARIUS', 'PISCES'].map((r) => `rashi.${r}`);
  const chosen = new Set();
  for (let step = 0; step < 40; step += 1) {
    const chart = ctx.chart.found({ instant: 2451545 + step * 2.9, place, utcOffsetSeconds: 20700, jaimini: true });
    const { sthiraKarakas, karakaBhavas } = chart.jaimini;
    assert.ok(Object.isFrozen(sthiraKarakas[0]) && Object.isFrozen(karakaBhavas[0]), 'frozen to its leaves');
    assert.deepEqual(
      sthiraKarakas.map((k) => [k.signification, k.candidates]),
      sthira,
    );
    for (const k of sthiraKarakas) {
      assert.ok(k.candidates.includes(k.graha), `${k.signification}: ${k.graha}`);
      assert.equal(k.chosenBy === 'ALONE', k.candidates.length === 1, `${k.signification}: ${k.chosenBy}`);
      if (k.candidates.length === 2) chosen.add(k.chosenBy);
    }
    assert.deepEqual(
      karakaBhavas.map((b) => [b.graha, b.house, b.signification]),
      bhavas,
    );
    for (const b of karakaBhavas) {
      const own = Math.floor(chart.grahas[grahas.indexOf(b.graha)].longitudeDeg / 30);
      assert.equal(b.sign, rashis[(own + b.house - 1) % 12], `${b.graha} ${b.house}`);
    }
  }
  assert.ok(chosen.has('SIGN') && chosen.size > 1, [...chosen].join());
  ctx.dispose();
});

/**
 * A chart's transits cross whole: a reading an instant in the order asked,
 * counted from what was asked, nine grahas each whose verdict agrees with
 * its own house, vedha and obstructors; the nodes always opposite; empty
 * unless asked; and a request naming no instant refused by the field.
 */
test('a chart carries its transits, each verdict its own house and vedha', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const birth = { instant: 2447995.4895833335, place, utcOffsetSeconds: 20700 };
  assert.deepEqual(ctx.chart.found(birth).gochar, []);
  const instants = Array.from({ length: 24 }, (_, k) => 2460676.5 + 30 * k);
  const verdicts = new Set();
  for (const from of ['MOON', 'LAGNA']) {
    const readings = ctx.chart.found({ ...birth, gochar: { instants, from } }).gochar;
    assert.equal(readings.length, instants.length);
    readings.forEach((reading, k) => {
      assert.equal(reading.instant, instants[k]);
      assert.equal(reading.reference.from, from);
      assert.match(reading.reference.sign, /^rashi\./);
      assert.deepEqual(reading.rules, {
        nodeVedha: 'LIKE_THE_SUN',
        nodeObstruction: 'NOT_EACH_OTHER',
        ashtakavargaGoodFrom: 'FIVE',
      });
      assert.equal(reading.grahas.length, 9);
      for (const g of reading.grahas) {
        assert.ok(g.house >= 1 && g.house <= 12, `${g.house}`);
        assert.ok(g.transit.degrees >= 0 && g.transit.degrees < 30, `${g.transit.degrees}`);
        // A catalogue member by its full key, as every other one reads.
        const expected = `gochar_verdict.${!g.goodHouse ? 'NOT_GOOD' : g.obstructedBy.length > 0 ? 'OBSTRUCTED' : 'GOOD'}`;
        assert.equal(g.verdict, expected, `${g.graha} in ${g.house}`);
        if (!g.goodHouse) assert.equal(g.vedhaHouse, null);
        verdicts.add(g.verdict);
      }
      const [rahu, ketu] = [reading.grahas[7], reading.grahas[8]];
      assert.equal((ketu.house - rahu.house + 12) % 12, 6, 'the nodes stand opposite');
      assert.ok(!rahu.obstructedBy.includes('graha.KETU'), 'C140: the nodes spare each other');
    });
  }
  assert.deepEqual([...verdicts].sort(), ['gochar_verdict.GOOD', 'gochar_verdict.NOT_GOOD', 'gochar_verdict.OBSTRUCTED']);
  // Asked for, the seven judged by the natal Ashtakavarga; not asked, null.
  const lords = ['SATURN', 'JUPITER', 'MARS', 'SUN', 'VENUS', 'MERCURY', 'MOON', 'LAGNA'];
  for (const reading of ctx.chart.found({ ...birth, gochar: { instants, ashtakavarga: true } }).gochar) {
    assert.equal(reading.rules.ashtakavargaGoodFrom, 'FIVE');
    assert.equal(reading.ashtakavarga.length, 7);
    reading.ashtakavarga.forEach((one, k) => {
      const moving = reading.grahas[k];
      assert.equal(one.graha, moving.graha);
      assert.equal(one.good, one.bindus >= 5);
      assert.equal(one.kakshya.index, Math.floor(moving.transit.degrees / 3.75) + 1);
      assert.equal(one.kakshya.lord, lords[one.kakshya.index - 1]);
      assert.equal(one.sarvaStanding, one.sarva > 28 ? 'ABOVE' : one.sarva === 28 ? 'EVEN' : 'BELOW');
    });
  }
  assert.equal(ctx.chart.found({ ...birth, gochar: { instants } }).gochar[0].ashtakavarga, null);
  assert.throws(
    () => ctx.chart.found({ ...birth, gochar: { instants: [] } }),
    (error) => error instanceof TeistroError && error.field === 'gochar.instants',
  );
  ctx.dispose();
});

/**
 * The transit hit list crosses whole: empty unless asked; the sky's events
 * every chart's alike and the aspects each chart's own; sorted; each event
 * carrying its kind's fields; an aspect's `to` taken back as a point; and a
 * bad request refused by the field the caller wrote.
 */
test('a chart carries its hit list, the sky once for the batch', () => {
  // The built-in ephemeris, whose Mercury turns retrograde in the window:
  // the test provider's planets never stand still.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const at = { place, utcOffsetSeconds: 20700 };
  assert.deepEqual(ctx.chart.found({ instant: 2451545, ...at }).hits, []);
  const hits = { from: 2460676.5, to: 2460866.5, grahas: ['SUN', 'graha.MERCURY', 'SATURN'], aspects: [0, 90, 180], orbDeg: 2 };
  const batch = ctx.chart.foundMany({ instants: [2447995.4895833335, 2451545], ...at, hits });
  const [first, second] = [batch.at(0).hits, batch.at(1).hits];
  const sky = (list) => list.filter((h) => h.event.kind !== 'ASPECT');
  assert.deepEqual(sky(first), sky(second), "the sky's events are every chart's");
  assert.notDeepEqual(first, second, 'the aspects are each chart\'s own');
  const kinds = new Set();
  first.forEach((hit, k) => {
    if (k > 0) assert.ok(first[k - 1].instant <= hit.instant, 'sorted by instant');
    assert.ok(['graha.SUN', 'graha.MERCURY', 'graha.SATURN'].includes(hit.graha), hit.graha);
    const e = hit.event;
    kinds.add(e.kind);
    if (e.kind === 'SIGN_INGRESS') assert.match(e.into, /^rashi\./);
    if (e.kind === 'NAKSHATRA_INGRESS') assert.match(e.into, /^nakshatra\./);
    if (e.kind === 'STATION') assert.ok(['DIRECT', 'RETROGRADE'].includes(e.turns));
    if (e.kind === 'ASPECT') {
      assert.ok([0, 90, 180].includes(e.angle), `${e.angle}`);
      assert.ok(['ENTERING', 'EXACT', 'LEAVING'].includes(e.phase));
      assert.ok(e.to.point === 'LAGNA' || /^graha\./.test(e.to.graha), JSON.stringify(e.to));
    }
  });
  assert.deepEqual([...kinds].sort(), ['ASPECT', 'NAKSHATRA_INGRESS', 'SIGN_INGRESS', 'STATION']);
  // What an aspect names as `to` is what a request takes back as a point.
  const aspect = first.find((h) => h.event.kind === 'ASPECT');
  const again = ctx.chart.found({
    instant: 2447995.4895833335,
    ...at,
    hits: { ...hits, kinds: ['ASPECT'], points: [aspect.event.to] },
  }).hits;
  assert.ok(again.length > 0 && again.every((h) => JSON.stringify(h.event.to) === JSON.stringify(aspect.event.to)));
  for (const [asked, field] of [
    [{ from: 2460676.5, to: 2460600.5 }, 'hits.to'],
    [{ ...hits, orbDeg: 20 }, 'hits.orbDeg'],
    [{ ...hits, grahas: ['PLUTO', 'PLUTO'] }, 'hits.grahas'],
    [{ ...hits, points: ['ASCENDANT'] }, 'hits.points[0]'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: 2451545, ...at, hits: asked }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

/**
 * The five kinds past the default four cross with their own fields: a
 * varga ingress's chart and sign, a lunar phase, a phase return, and an
 * eclipse's kind and natal point. The birth is an hour after the solar
 * eclipse of 29 March 2025, so 2025 holds an eclipse on its luminaries.
 */
test('a hit list carries varga ingresses, lunar phases and eclipses', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 0 };
  const hits = {
    from: 2460676.5,
    to: 2461041.5,
    grahas: ['SUN', 'MARS'],
    kinds: ['VARGA_INGRESS', 'LUNAR_PHASE', 'PHASE_RETURN', 'SOLAR_ECLIPSE', 'LUNAR_ECLIPSE'],
    vargas: ['D9', 'varga.D30'],
    eclipseOrbDeg: 3,
  };
  const list = ctx.chart.found({ instant: 2460764, ...at, hits }).hits;
  const kinds = new Set(list.map((h) => h.event.kind));
  assert.deepEqual([...kinds].sort(), [...hits.kinds].sort());
  for (const { graha, event: e } of list) {
    if (e.kind === 'VARGA_INGRESS') {
      assert.ok(['varga.D9', 'varga.D30'].includes(e.varga), e.varga);
      assert.match(e.into, /^rashi\./);
      assert.ok(['DIRECT', 'RETROGRADE'].includes(e.motion));
    } else {
      const luminary = e.kind === 'SOLAR_ECLIPSE' ? 'graha.SUN' : 'graha.MOON';
      assert.equal(graha, luminary, 'a phase is the Moon\'s hit and an eclipse its luminary\'s');
    }
    if (e.kind === 'LUNAR_PHASE') assert.ok(['NEW', 'FIRST_QUARTER', 'FULL', 'LAST_QUARTER'].includes(e.phase));
    if (e.kind === 'PHASE_RETURN') assert.deepEqual(e, { kind: 'PHASE_RETURN' });
    if (e.kind === 'SOLAR_ECLIPSE') assert.match(e.eclipse, /^solar_eclipse_kind\./);
    if (e.kind === 'LUNAR_ECLIPSE') assert.match(e.eclipse, /^lunar_eclipse_kind\./);
    if (e.kind.endsWith('_ECLIPSE')) assert.ok(['GRAHA', 'LAGNA', 'MIDHEAVEN'].includes(e.to.point));
  }
  const phases = list.filter((h) => h.event.kind === 'LUNAR_PHASE');
  assert.ok(phases.length >= 48 && phases.length <= 50, `${phases.length}`);
  for (const [asked, field] of [
    [{ ...hits, vargas: ['D1'] }, 'hits.vargas'],
    [{ ...hits, eclipseOrbDeg: 20 }, 'hits.eclipseOrbDeg'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: 2460764, ...at, hits: asked }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

/**
 * A body's returns are the hit list asked for its conjunction with its own
 * natal place (`03-design/western-returns.md`): the Moon's thirteen a year,
 * a sidereal month apart, and nothing else.
 */
test('a lunar return is the Moon back on her own natal place', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 48.8534, longitude: 2.3488, altitude: 0 }, utcOffsetSeconds: 0 };
  assert.deepEqual(returnsRequest(2451546, 2451911.25), {
    from: 2451546,
    to: 2451911.25,
    grahas: ['MOON'],
    kinds: ['ASPECT'],
    points: ['MOON'],
    aspects: [0],
  });
  const lunar = ctx.chart.found({ instant: 2451545, ...at, hits: returnsRequest(2451546, 2451911.25) }).hits;
  assert.equal(lunar.length, 13);
  lunar.forEach((hit, k) => {
    assert.equal(hit.graha, 'graha.MOON');
    assert.deepEqual(hit.event, { kind: 'ASPECT', to: { point: 'GRAHA', graha: 'graha.MOON' }, angle: 0, phase: 'EXACT', motion: 'DIRECT' });
    if (k > 0) {
      const month = hit.instant - lunar[k - 1].instant;
      assert.ok(month > 27 && month < 27.7, `${month}`);
    }
  });
  // The figure: a chart founded at the return, its Moon on the radical one.
  const radical = ctx.chart.found({ instant: 2451545, ...at }).grahas.find((g) => g.graha === 'graha.MOON');
  const figure = ctx.chart.found({ instant: lunar[0].instant, ...at }).grahas.find((g) => g.graha === 'graha.MOON');
  assert.ok(Math.abs(figure.longitudeDeg - radical.longitudeDeg) < 1 / 3600);
  ctx.dispose();
});

/**
 * Sade Sati crosses whole: `null` unless asked; each Sade Sati its three
 * phases in order; a period asked about at one instant inside it the one a
 * decade's window finds, bound for bound; a batch each chart alone; and a
 * bad request refused by the field the caller wrote.
 */
test('a chart carries its Sade Sati, each period whole', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const at = { place, utcOffsetSeconds: 20700 };
  const births = [2447995.4895833335, 2451545.2];
  assert.equal(ctx.chart.found({ instant: births[0], ...at }).sadeSati, null);
  const sadeSati = { from: 2460676.5, to: 2464329, spells: [4, 7, 8] };
  for (const reckoning of ['SIGN', 'DEGREE']) {
    const asked = { ...sadeSati, reckoning };
    const batch = ctx.chart.foundMany({ instants: births, ...at, sadeSati: asked });
    births.forEach((instant, k) => {
      const report = batch.at(k).sadeSati;
      assert.deepEqual(report, ctx.chart.found({ instant, ...at, sadeSati: asked }).sadeSati, 'a batch is each chart alone');
      assert.equal(report.reckoning, reckoning);
      assert.equal(report.reference.from, 'MOON');
      assert.match(report.reference.sign, /^rashi\./);
      assert.ok(report.sadeSati.length + report.spells.length > 0, 'a decade holds a period');
      for (const one of report.sadeSati) {
        assert.deepEqual(one.phases.map((spell) => spell.house), [12, 1, 2]);
        const visits = one.phases.flatMap((spell) => spell.visits).sort((a, b) => a.from - b.from);
        visits.forEach((visit, v) => {
          assert.ok(visit.from < visit.to, 'a visit is forward in time');
          if (v > 0) assert.ok(visits[v - 1].to <= visit.from, 'visits never overlap');
        });
        // Asked at one instant inside its peak, the same Sade Sati, whole.
        const peak = one.phases[1].visits[0];
        const now = ctx.chart.found({
          instant,
          ...at,
          sadeSati: { from: (peak.from + peak.to) / 2, reckoning },
        }).sadeSati;
        assert.deepEqual(now.sadeSati, [one], `${reckoning}: whole however the window is drawn`);
      }
      for (const spell of report.spells) assert.ok([4, 7, 8].includes(spell.house), `${spell.house}`);
    });
  }
  for (const [asked, field] of [
    [{ from: 2460676.5, to: 2460600.5 }, 'sadeSati.to'],
    [{ from: 2460676.5, spells: [2] }, 'sadeSati.spells'],
    [{ from: 2460676.5, reckoning: 'ARC' }, 'sadeSati.reckoning'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: births[0], ...at, sadeSati: asked }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.throws(() => ctx.chart.found({ instant: births[0], ...at, sadeSati: 2460676.5 }), TypeError);
  ctx.dispose();
});

/**
 * The dispositors cross whole: each chain the sign lords followed from the
 * planet's own sign until one repeats, its end one of the chart's ends,
 * and the final dispositor exactly when every chain stops at one planet in
 * its own sign (`03-design/essential-dignities.md` §Dispositors).
 */
test('a chart carries its dispositors', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'conformance-baseline' });
  const kathmandu = { place: { latitude: 27.7172, longitude: 85.324, altitude: 0 }, utcOffsetSeconds: 20700 };
  // The traditional lords, Aries to Pisces.
  const lords = ['MARS', 'VENUS', 'MERCURY', 'MOON', 'SUN', 'MERCURY', 'VENUS', 'MARS', 'JUPITER', 'SATURN', 'SATURN', 'JUPITER'].map((g) => `graha.${g}`);
  const finals = new Set();
  for (let step = 0; step < 30; step += 1) {
    const { planets, dispositions } = ctx.chart.found({ instant: 2460676.5 + step * 23.7, ...kathmandu, dignities: {} }).dignities;
    const lordOf = new Map(planets.map((p) => [p.planet, lords[Math.floor(p.longitudeDeg / 30)]]));
    assert.equal(dispositions.rulers, 'TRADITIONAL');
    assert.deepEqual(dispositions.chains.map((c) => c.planet), planets.map((p) => p.planet));
    assert.ok(Object.isFrozen(dispositions.chains[0].dispositors), 'frozen to its leaves');
    for (const chain of dispositions.chains) {
      const walked = [];
      for (let at = lordOf.get(chain.planet); at !== chain.planet && !walked.includes(at); at = lordOf.get(at)) walked.push(at);
      assert.deepEqual(chain.dispositors, walked, chain.planet);
      assert.ok(dispositions.ends.includes(chain.end), 'one of the chart\'s ends, the same object');
      const last = walked.at(-1) ?? chain.planet;
      if (chain.end.kind === 'OWN_SIGN') {
        assert.deepEqual(chain.end.planets, [last]);
        assert.equal(lordOf.get(last), last, `${last} in its own sign`);
      } else {
        assert.equal(chain.end.kind, 'CYCLE');
        assert.ok(chain.end.planets.length >= 2 && chain.end.planets.includes(last), chain.end.planets.join());
      }
    }
    const one = dispositions.ends.length === 1 && dispositions.ends[0].kind === 'OWN_SIGN';
    assert.equal(dispositions.finalDispositor, one ? dispositions.ends[0].planets[0] : null);
    finals.add(dispositions.finalDispositor === null ? 'none' : 'one');
  }
  assert.deepEqual([...finals].sort(), ['none', 'one'], 'both a final dispositor and none');
  ctx.dispose();
});

/**
 * The essential dignities cross whole: the sect and every rule applied
 * reported back, the seven in the Chaldean order with their flags and the
 * score those flags give, a polar-night noon read as a night chart, a
 * table of the caller's own obeyed, and a refusal named in the record
 * (`03-design/essential-dignities.md`).
 */
test('a chart carries its essential dignities', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'conformance-baseline' });
  const kathmandu = { place: { latitude: 27.7172, longitude: 85.324, altitude: 0 }, utcOffsetSeconds: 20700 };
  const instants = [2460676.5, 2460676.75];
  assert.equal(ctx.chart.found({ instant: instants[0], ...kathmandu }).dignities, null);

  const read = ctx.chart.found({ instant: instants[0], ...kathmandu, dignities: {} }).dignities;
  assert.equal(read.sectRule, 'HORIZON');
  assert.deepEqual(read.rules, { terms: 'PTOLEMAIC_LILLY', triplicities: 'LILLY' });
  const lilly = { house: 5, exaltation: 4, triplicity: 3, term: 2, face: 1, detriment: -5, fall: -4, peregrine: -5 };
  assert.deepEqual(read.scores, lilly);
  assert.deepEqual(
    read.planets.map((at) => at.planet),
    ['graha.SATURN', 'graha.JUPITER', 'graha.MARS', 'graha.SUN', 'graha.VENUS', 'graha.MERCURY', 'graha.MOON'],
  );
  assert.ok(Object.isFrozen(read.planets[0].dignity), 'frozen to its leaves');
  const flags = ['house', 'exaltation', 'triplicity', 'term', 'face', 'detriment', 'fall'];
  for (const at of read.planets) {
    const held = flags.filter((flag) => at.dignity[flag]);
    assert.equal(at.peregrine, !held.some((flag) => flags.indexOf(flag) < 5), at.planet);
    const score = held.reduce((sum, flag) => sum + lilly[flag], at.peregrine ? lilly.peregrine : 0);
    assert.equal(at.score, score, at.planet);
  }
  // Each reception whole both ways, in the Chaldean order, and scored by
  // Lilly's table only when mutual by house or by exaltation.
  const order = read.planets.map((at) => at.planet);
  assert.ok(read.receptions.length > 0);
  for (const one of read.receptions) {
    const [first, second] = one.planets;
    assert.ok(order.indexOf(first) < order.indexOf(second), `${first} ${second}`);
    for (const side of [one.firstIn, one.secondIn]) {
      assert.ok(flags.slice(0, 5).some((flag) => side[flag]), `${first} ${second}`);
    }
    assert.deepEqual(
      one.mutual,
      flags.slice(0, 5).filter((flag) => one.firstIn[flag] && one.secondIn[flag]),
    );
  }
  for (const at of read.planets) {
    const by = (kind) => read.receptions.some((one) => one.planets.includes(at.planet) && one.mutual.includes(kind));
    assert.equal(at.reception, (by('house') ? lilly.house : 0) + (by('exaltation') ? lilly.exaltation : 0), at.planet);
  }
  // Every rule reported as asked, and a score left out stays Lilly's.
  const asked = { sectRule: 'NIGHT', rules: { triplicities: 'PTOLEMY' }, scores: { peregrine: 0 } };
  const night = ctx.chart.found({ instant: instants[0], ...kathmandu, dignities: asked }).dignities;
  assert.equal(night.sect, 'NIGHT');
  assert.deepEqual(night.rules, { terms: 'PTOLEMAIC_LILLY', triplicities: 'PTOLEMY' });
  assert.deepEqual(night.scores, { ...lilly, peregrine: 0 });

  // 21 December 1988 at Tromsø: the Sun culminates under the horizon.
  const tromso = { place: { latitude: 69.6492, longitude: 18.9553, altitude: 0 }, utcOffsetSeconds: 3600 };
  assert.equal(ctx.chart.found({ instant: 2447516.9583333335, ...tromso, dignities: {} }).dignities.sect, 'NIGHT');

  // A table of the caller's own: Aries' Egyptian terms in every sign, the
  // lords in either spelling.
  const row = [['JUPITER', 6], ['graha.VENUS', 12], ['MERCURY', 20], ['MARS', 25], ['SATURN', 30]];
  const table = Array.from({ length: 12 }, () => row.map(([lord, end]) => ({ lord, end })));
  const own = ctx.chart.found({ instant: instants[0], ...kathmandu, dignities: { rules: { terms: { TABLE: table } } } })
    .dignities;
  assert.equal(own.rules.terms, 'TABLE');
  for (const at of own.planets) {
    const degree = at.longitudeDeg % 30;
    const [lord] = row.find(([, end]) => degree < end);
    assert.equal(at.dignity.term, `graha.${lord.replace('graha.', '')}` === at.planet, at.planet);
  }

  const batch = ctx.chart.foundMany({ instants, ...kathmandu, dignities: {} });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).dignities, ctx.chart.found({ instant, ...kathmandu, dignities: {} }).dignities),
  );
  for (const [refused, field] of [
    [{ sectRule: 'DUSK' }, 'dignities.sectRule'],
    [{ scores: { peregrin: 0 } }, 'dignities.scores.peregrin'],
    [{ rules: { terms: { TABLE: table.slice(1) } } }, 'dignities.rules.terms.TABLE'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: instants[0], ...kathmandu, dignities: refused }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.throws(() => ctx.chart.found({ instant: instants[0], ...kathmandu, dignities: 'LILLY' }), TypeError);
  ctx.dispose();
});

/**
 * Lilly's considerations cross whole: each clause read from the chart's
 * own fortitudes, the Moon's two readings of her course, the rules read
 * back as a request would write them, a batch the charts one at a time, and
 * a refusal named in the record (`03-design/hellenistic-considerations.md`).
 */
test('a chart carries its considerations', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'conformance-baseline' });
  const london = { place: { latitude: 51.5, longitude: -0.12, altitude: 0 }, utcOffsetSeconds: 0 };
  const instants = Array.from({ length: 16 }, (_, k) => 2451545 + k / 8);
  assert.equal(ctx.chart.found({ instant: instants[0], ...london }).considerations, null);

  let voids = 0;
  for (const instant of instants) {
    const chart = ctx.chart.found({ instant, ...london, considerations: {}, fortitudes: {} });
    const read = chart.considerations;
    assert.deepEqual(read.rules, { moonLateFromDeg: 27, orbsDeg: [10, 12, 7.5, 17, 8, 7, 12.5] });
    assert.ok(Object.isFrozen(read.moon.course), 'frozen to its leaves');
    const sky = chart.fortitudes.sky;
    assert.equal(read.ascendant.sign, RashiById.get(Math.floor(sky.ascendantDeg / 30)));
    assert.equal(read.seventh.cuspDeg, sky.cuspsDeg[6]);
    assert.equal(read.ascendant.early, read.ascendant.degree < 3);
    const { next, withinOrb } = read.moon.course;
    // A perfection within the moieties is one before the sign ends.
    if (next === null) assert.equal(withinOrb, null);
    if (withinOrb !== null) assert.ok(withinOrb.days >= next.days && withinOrb.days <= read.moon.course.daysInSign);
    if (next === null || withinOrb === null) voids += 1;
    for (const ground of read.radicality.grounds) assert.ok(['ONE_LORD', 'TRIPLICITY', 'NATURE'].includes(ground));
    assert.equal(read.radicality.grounds.includes('ONE_LORD'), read.radicality.hourLord === read.radicality.ascendantLord);
  }
  assert.ok(voids > 0, 'a void Moon in the batch');

  const asked = { moonLateFromDeg: 25, orbsDeg: [9, 9, 7, 15, 7, 7, 12] };
  assert.deepEqual(ctx.chart.found({ instant: instants[0], ...london, considerations: asked }).considerations.rules, asked);

  const batch = ctx.chart.foundMany({ instants, ...london, considerations: {} });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).considerations, ctx.chart.found({ instant, ...london, considerations: {} }).considerations),
  );
  for (const [request, field] of [
    [{ considerations: { moonLateFromDeg: 31 } }, 'considerations.moonLateFromDeg'],
    [{ considerations: { moonLate: 25 } }, 'considerations.moonLate'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: instants[0], ...london, ...request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

/**
 * Lilly's perfection crosses whole: the significators the asked house
 * names, where each stands on the chart's own fortitudes, the ways held
 * agreeing with the application they rest on, the rules read back, a batch
 * the charts one at a time, and refusals named in the record
 * (`03-design/hellenistic-perfection.md`).
 */
test('a chart carries its perfection', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'conformance-baseline' });
  const london = { place: { latitude: 51.5, longitude: -0.12, altitude: 0 }, utcOffsetSeconds: 0 };
  const instants = Array.from({ length: 12 }, (_, k) => 2451545 + 23 * k + k / 7);
  assert.equal(ctx.chart.found({ instant: instants[0], ...london }).perfection, null);

  let applying = 0;
  let hindered = 0;
  for (const instant of instants) {
    const chart = ctx.chart.found({ instant, ...london, perfection: { house: 7 }, fortitudes: {} });
    const read = chart.perfection;
    assert.ok(Object.isFrozen(read.ways.querent.dignity), 'frozen to its leaves');
    assert.deepEqual(read.rules, { orbsDeg: [10, 12, 7.5, 17, 8, 7, 12.5], horizonDays: null, withinSign: true });
    assert.notEqual(read.querent, read.quesited);
    const houseOf = (planet) => chart.fortitudes.planets.find((at) => at.planet === planet).house;
    assert.equal(read.ways.querent.house, houseOf(read.querent));
    assert.equal(read.ways.quesited.house, houseOf(read.quesited));
    assert.equal(read.ways.querent.planet, read.querent);
    assert.ok(read.horizonDays > 0);
    if (read.application !== null) {
      applying += 1;
      assert.ok(read.application.days >= 0 && read.application.days <= read.horizonDays);
      assert.ok([read.querent, read.quesited].includes(read.application.applying));
    }
    for (const way of ['CONJUNCTION', 'SEXTILE_OR_TRINE', 'SQUARE', 'OPPOSITION']) {
      if (read.ways.held.includes(way)) assert.notEqual(read.application, null, way);
    }
    for (const impediment of read.impediments) {
      hindered += 1;
      assert.equal(impediment.third === null, impediment.kind === 'REFRANATION');
      assert.ok([read.querent, read.quesited].includes(impediment.significator));
    }
    for (const translation of read.translations) {
      assert.deepEqual(new Set([translation.from, translation.to]), new Set([read.querent, read.quesited]));
    }
  }
  assert.ok(applying > 0 && hindered > 0, 'the sweep applies and is hindered');

  const named = { querent: 'VENUS', quesited: 'graha.MARS', rules: { horizonDays: 30 } };
  const read = ctx.chart.found({ instant: instants[0], ...london, perfection: named }).perfection;
  assert.deepEqual([read.querent, read.quesited, read.rules.horizonDays, read.horizonDays], ['graha.VENUS', 'graha.MARS', 30, 30]);
  const every = ctx.chart.found({ instant: instants[0], ...london, perfection: { ...named, rules: { withinSign: false } } });
  assert.equal(every.perfection.rules.withinSign, false);

  const batch = ctx.chart.foundMany({ instants, ...london, perfection: { house: 7 } });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).perfection, ctx.chart.found({ instant, ...london, perfection: { house: 7 } }).perfection),
  );
  for (const [request, field] of [
    [{ perfection: {} }, 'perfection.quesited'],
    [{ perfection: { house: 7, quesited: 'MARS' } }, 'perfection.house'],
    [{ perfection: { house: 7, rules: { horizonDays: -1 } } }, 'perfection.rules.horizonDays'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: instants[0], ...london, ...request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.throws(() => ctx.chart.found({ instant: instants[0], ...london, perfection: 7 }), TypeError);
  ctx.dispose();
});

/**
 * Progressions cross whole on Leo's own birth: his progressed map's
 * sidereal time, his Appendix V contact on the day each year measure gives,
 * the planets and the direction a row a graha, a batch the charts one at a
 * time, and refusals named in the record (`03-design/western-progressions.md`).
 */
test('a chart carries its progressions', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const london = { place: { latitude: 51.5, longitude: 0, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2400629.742361111;
  assert.equal(ctx.chart.found({ instant: birth, ...london }).progressions, null);

  // His forty-seventh year: the map at sidereal time 5h 54m 16s (p. 35).
  const at = birth + 46 * 365.242189;
  const read = ctx.chart.found({ instant: birth, ...london, progressions: { at } }).progressions;
  assert.ok(Object.isFrozen(read.progressed.grahas[0]), 'frozen to its leaves');
  assert.ok(Math.abs(read.progressed.sky - (birth + 46)) < 1e-9);
  assert.ok(Math.abs(read.progressed.armcDeg / 15 - (5 + 54 / 60 + 16 / 3600)) < 2 / 3600);
  assert.equal(read.progressed.grahas.length, read.directed.planets.length);
  assert.equal(read.contacts, null);
  const sun = read.progressed.grahas.find((g) => g.graha === 'graha.SUN');
  const directedSun = read.directed.planets.find((g) => g.graha === 'graha.SUN');
  assert.ok(Math.abs(sun.longitudeDeg - directedSun.longitudeDeg) < 1e-9, 'the solar arc moves the Sun to its progressed place');

  // The Moon sesquiquadrate Mercury (p. 305): the 21st by a year, the 22nd by his rule.
  const october = { from: 2417484.5, to: 2417515.5, grahas: ['MOON'], points: ['MERCURY'], aspects: [135] };
  for (const [year, day] of [['TROPICAL', 21], ['NOON_SIDEREAL_TIME', 22]]) {
    const found = ctx.chart.found({ instant: birth, ...london, progressions: { year, contacts: october } }).progressions;
    assert.equal(found.progressed, null);
    assert.equal(found.contacts.length, 1, year);
    const [contact] = found.contacts;
    assert.deepEqual([contact.graha, contact.to, contact.angle, contact.motion], ['graha.MOON', { point: 'GRAHA', graha: 'graha.MERCURY' }, 135, 'DIRECT']);
    assert.equal(Math.floor(contact.life - 2417484.5) + 1, day, year);
  }
  const none = ctx.chart.found({ instant: birth, ...london, progressions: { contacts: { ...october, aspects: [90] } } });
  assert.deepEqual(none.progressions.contacts, [], 'a window asked holding none is empty, not null');
  assert.equal(none.progressions.parallels, null, 'no parallels unless the window asks them');

  // Jupiter "has moved to the parallel of the radical Sun" (p. 33): within
  // Leo's degree as his year opens, and separating.
  const fortySeventh = { from: 2417523.5, to: 2417888.5, grahas: ['JUPITER'], points: ['SUN'], parallels: {} };
  const leo = ctx.chart.found({ instant: birth, ...london, progressions: { contacts: fortySeventh } }).progressions;
  assert.equal(leo.parallels.length, 1);
  const [parallel] = leo.parallels;
  assert.deepEqual(
    [parallel.graha, parallel.to, parallel.enters, parallel.closest, parallel.contrary],
    ['graha.JUPITER', { point: 'GRAHA', graha: 'graha.SUN' }, null, 2417523.5, false],
  );
  assert.ok(parallel.closestDeg < 1);
  assert.equal(leo.mutual, null, 'no mutual contacts unless asked');

  // The progressed Moon quincunx the progressed Venus (p. 41, "P. to P."),
  // July 1907 by Leo's month for each degree.
  const mutual = { from: 2417484.5, to: 2417941.5, grahas: ['MOON', 'VENUS'], aspects: [150], mutual: true };
  const pp = ctx.chart.found({ instant: birth, ...london, progressions: { contacts: mutual } }).progressions;
  assert.equal(pp.mutual.length, 1);
  const [venus] = pp.mutual;
  assert.deepEqual([venus.first, venus.second, venus.angle], ['graha.MOON', 'graha.VENUS', 150]);
  assert.ok(venus.life >= 2417712.5 && venus.life < 2417773.5, `${venus.life}`);

  const instants = [birth, birth + 3000.25, birth + 9000.5];
  const asked = { at: 2430000.5, angles: 'SOLAR_ARC_LONGITUDE', direction: 'NAIBOD' };
  const batch = ctx.chart.foundMany({ instants, ...london, progressions: asked });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).progressions, ctx.chart.found({ instant, ...london, progressions: asked }).progressions),
  );
  for (const [request, field] of [
    [{}, 'progressions.at'],
    [{ at, year: 'SIDEREAL' }, 'progressions.year'],
    [{ at, direction: { PER_YEAR: 0 } }, 'progressions.direction'],
    [{ contacts: { from: 2, to: 1 } }, 'progressions.contacts.to'],
    [{ contacts: { from: 1, to: 2, parallels: { orbDeg: 11 } } }, 'progressions.contacts.parallels.orbDeg'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...london, progressions: request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

/**
 * The Western aspects cross whole on King Edward VII's nativity: Leo's
 * four (*How to Judge a Nativity*, pp. 295–296) under his orbs, Lilly's
 * moieties refusing the outer three they give no orb, a batch the charts
 * one at a time, and refusals named in the record
 * (`03-design/western-aspects.md`).
 */
test('a chart places the Black Moon Lilith its request names', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const london = { place: { latitude: 51.5, longitude: 0, altitude: 0 }, utcOffsetSeconds: 0 };
  const plain = ctx.chart.found({ instant: 2451545.0, ...london });
  assert.equal(plain.lilith, null);

  const mean = ctx.chart.found({ instant: 2451545.0, ...london, lilith: Lilith.Mean });
  // ELP2000-82B's mean perigee at J2000 is 83.3532°, so the apogee stands
  // half a circle on, in Sagittarius (Meeus, ch. 47).
  assert.equal(mean.lilith.apogee, 'MEAN');
  assert.ok(mean.lilith.longitudeDeg > 263 && mean.lilith.longitudeDeg < 264, `${mean.lilith.longitudeDeg}`);
  // A direction on the ecliptic of date, with no distance: the latitude
  // is the frame's rounding, a ten-billionth of a degree.
  assert.ok(Math.abs(mean.lilith.latitudeDeg) < 1e-6, `${mean.lilith.latitudeDeg}`);
  assert.equal(mean.lilith.distanceAu, 0);
  assert.equal(mean.lilith.retrograde, false);
  assert.ok(mean.lilith.house.bhava >= 1 && mean.lilith.house.bhava <= 12);
  // Asking for it leaves the nine as they were, to the bit.
  assert.deepEqual(mean.grahas, plain.grahas);

  const osculating = ctx.chart.found({ instant: 2451545.0, ...london, lilith: Lilith.Osculating });
  assert.equal(osculating.lilith.apogee, 'OSCULATING');
  assert.ok(osculating.lilith.distanceAu > 0.0026, 'the far end of the ellipse');
  // The two apogees part by no more than about thirty degrees.
  const apart = Math.abs(((osculating.lilith.longitudeDeg - mean.lilith.longitudeDeg + 540) % 360) - 180);
  assert.ok(apart < 31, `${apart}`);

  assert.throws(() => ctx.chart.found({ instant: 2451545.0, ...london, lilith: 'TRUE' }), /lilith/);
  ctx.dispose();
});

test('a chart carries its Western aspects', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const palace = { place: { latitude: 51.501, longitude: -0.142, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2393783.95;
  assert.equal(ctx.chart.found({ instant: birth, ...palace }).westernAspects, null);

  const rows = ctx.chart.found({ instant: birth, ...palace, outerPlanets: true, westernAspects: {} }).westernAspects;
  assert.ok(Object.isFrozen(rows[0]), 'frozen to its leaves');
  const holds = (a, aspect, b) =>
    rows.some((row) => row.aspect === aspect && [row.first, row.second].sort().join() === [a, b].sort().join());
  for (const [a, aspect, b] of [
    ['graha.SUN', 'TRINE', 'graha.URANUS'],
    ['graha.SUN', 'SEXTILE', 'graha.MARS'],
    ['graha.SUN', 'SQUARE', 'graha.NEPTUNE'],
    ['graha.MOON', 'SQUARE', 'graha.SATURN'],
  ]) {
    assert.ok(holds(a, aspect, b), `${a} ${aspect} ${b}`);
  }
  assert.ok(rows.every((row) => row.fromExactDeg <= row.orbDeg && typeof row.applying === 'boolean'));

  // Lilly's moieties over the seven: the Moon (12½) and Saturn (10) square within 11¼.
  const lilly = {
    aspects: ['CONJUNCTION', 'SEXTILE', 'SQUARE', 'TRINE', 'OPPOSITION'],
    orbs: {
      model: 'MOIETIES',
      orbs: [
        ['SUN', 17], ['MOON', 12.5], ['MERCURY', 7], ['VENUS', 8], ['MARS', 7.5], ['JUPITER', 12], ['SATURN', 10],
      ].map(([graha, orbDeg]) => ({ graha, orbDeg })),
    },
  };
  const square = ctx.chart
    .found({ instant: birth, ...palace, westernAspects: lilly })
    .westernAspects.find((row) => row.first === 'graha.MOON' && row.second === 'graha.SATURN');
  assert.equal(square.aspect, 'SQUARE');
  assert.equal(square.orbDeg, 11.25);

  const instants = [birth, birth + 3000.25, birth + 9000.5];
  const batch = ctx.chart.foundMany({ instants, ...palace, westernAspects: { aspects: ['TRINE', 'SQUARE'] } });
  instants.forEach((instant, k) =>
    assert.deepEqual(
      batch.at(k).westernAspects,
      ctx.chart.found({ instant, ...palace, westernAspects: { aspects: ['TRINE', 'SQUARE'] } }).westernAspects,
    ),
  );
  for (const [request, field, outer] of [
    [{ aspects: [] }, 'westernAspects.aspects', false],
    [{ aspects: ['TRINE', 'TRINE'] }, 'westernAspects.aspects', false],
    [{ aspects: ['QUINTILE'] }, 'westernAspects.aspects[0]', false],
    [lilly, 'westernAspects.orbs.orbs', true],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...palace, outerPlanets: outer, westernAspects: request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.throws(() => ctx.chart.found({ instant: birth, ...palace, westernAspects: [] }), TypeError);
  ctx.dispose();
});

test('a chart carries its aspect configurations', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const palace = { place: { latitude: 51.501, longitude: -0.142, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2393783.95;
  assert.equal(ctx.chart.found({ instant: birth, ...palace }).westernConfigurations, null);

  const chart = ctx.chart.found({ instant: birth, ...palace, outerPlanets: true, westernAspects: {}, westernConfigurations: {} });
  const shapes = chart.westernConfigurations;
  assert.ok(Object.isFrozen(shapes[0].bodies), 'frozen to its leaves');
  // Edward VII's two T-squares, as the SDK's own test pins them.
  assert.deepEqual(
    shapes.map((shape) => [shape.kind, shape.bodies, shape.apex, shape.sign, shape.inside]),
    [
      ['T_SQUARE', ['graha.MOON', 'graha.JUPITER', 'graha.URANUS'], 'graha.JUPITER', null, []],
      ['T_SQUARE', ['graha.MARS', 'graha.VENUS', 'graha.PLUTO'], 'graha.MARS', null, []],
    ],
  );
  // Each read back from the chart's own aspect table.
  const holds = (a, aspect, b) =>
    chart.westernAspects.some((row) => row.aspect === aspect && [row.first, row.second].sort().join() === [a, b].sort().join());
  for (const shape of shapes) {
    const [x, y] = shape.bodies.filter((body) => body !== shape.apex);
    assert.ok(holds(x, 'OPPOSITION', y) && holds(shape.apex, 'SQUARE', x) && holds(shape.apex, 'SQUARE', y));
    assert.ok(shape.widestFromExactDeg > 0 && shape.widestFromExactDeg <= 10);
  }
  // Without the squares no T-square holds.
  const trines = ctx.chart.found({ instant: birth, ...palace, outerPlanets: true, westernConfigurations: { aspects: ['TRINE'] } });
  assert.ok(trines.westernConfigurations.every((shape) => shape.kind !== 'T_SQUARE'));

  for (const [request, field] of [
    [{ stelliumLeast: 2 }, 'westernConfigurations.stelliumLeast'],
    [{ aspects: [] }, 'westernConfigurations.aspects'],
    [{ stellium: 3 }, 'westernConfigurations.stellium'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...palace, westernConfigurations: request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

test('a chart carries its declinations and parallels', () => {
  // King George V (Leo, How to Judge a Nativity, p. 130), whose
  // declinations the SDK's test holds against a Moshier recast.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const george = { place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2402390.554166667;
  const bare = ctx.chart.found({ instant: birth, ...george });
  assert.equal(bare.declinations, null);
  assert.equal(bare.parallels, null);

  const chart = ctx.chart.found({ instant: birth, ...george, outerPlanets: true, parallels: {} });
  const read = chart.declinations;
  assert.ok(Object.isFrozen(read) && Object.isFrozen(read.grahas[0]), 'frozen to its leaves');
  assert.equal(read.grahas.length, 10, 'the nodes are not read');
  const of = (graha) => read.grahas.find((one) => one.graha === graha).declinationDeg;
  assert.ok(Math.abs(of('graha.SUN') - 22.2997) < 0.01);
  assert.ok(Math.abs(read.lagnaDeg - 0.8366) < 0.01);
  assert.ok(Math.abs(read.midheavenDeg + 23.452) < 0.01);
  assert.deepEqual(
    chart.parallels.map((row) => [row.first, row.second, row.contrary]),
    [
      ['graha.MOON', 'graha.NEPTUNE', true],
      ['graha.SUN', 'graha.JUPITER', true],
      ['graha.JUPITER', 'graha.URANUS', true],
      ['graha.MERCURY', 'graha.VENUS', false],
    ],
  );

  const instants = [birth, birth - 3000.25];
  const asked = { orbDeg: 1.5 };
  const batch = ctx.chart.foundMany({ instants, ...george, parallels: asked });
  instants.forEach((instant, k) => {
    const one = ctx.chart.found({ instant, ...george, parallels: asked });
    assert.deepEqual(batch.at(k).parallels, one.parallels);
    assert.deepEqual(batch.at(k).declinations, one.declinations);
  });
  for (const [request, field] of [
    [{ orbDeg: 0 }, 'parallels.orbDeg'],
    [{ orbDeg: 11 }, 'parallels.orbDeg'],
    [{ orb: 1 }, 'parallels.orb'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...george, parallels: request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

test('a chart carries its equal distances', () => {
  // King George V (Leo, How to Judge a Nativity, p. 130), whose equal
  // distances the SDK's test holds against a Moshier recast: under the
  // default 0.5°, Pluto on the far point of the Moon and Jupiter.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const george = { place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2402390.554166667;
  assert.equal(ctx.chart.found({ instant: birth, ...george }).midpoints, null);

  const rows = ctx.chart.found({ instant: birth, ...george, outerPlanets: true, midpoints: {} }).midpoints;
  assert.ok(Object.isFrozen(rows) && Object.isFrozen(rows[0]), 'frozen to its leaves');
  assert.equal(rows.length, 1);
  const [row] = rows;
  assert.deepEqual([row.first, row.second, row.middle, row.far], ['graha.MOON', 'graha.JUPITER', 'graha.PLUTO', true]);
  assert.ok(Math.abs(row.fromAxisDeg - 0.052) < 0.01, `${row.fromAxisDeg}`);
  assert.ok(Math.abs(row.distanceDeg - 137.69) < 0.01, `${row.distanceDeg}`);
  assert.equal(row.orbDeg, 0.5);

  const wide = { orbDeg: 1.5 };
  const eight = ctx.chart.found({ instant: birth, ...george, outerPlanets: true, midpoints: wide }).midpoints;
  assert.equal(eight.length, 8);
  assert.ok(eight.every((at, n) => at.fromAxisDeg <= at.orbDeg && (n === 0 || eight[n - 1].fromAxisDeg <= at.fromAxisDeg)));
  const instants = [birth, birth - 3000.25];
  const batch = ctx.chart.foundMany({ instants, ...george, midpoints: wide });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).midpoints, ctx.chart.found({ instant, ...george, midpoints: wide }).midpoints),
  );
  for (const [request, field] of [
    [{ orbDeg: 11 }, 'midpoints.orbDeg'],
    [{ orb: 1 }, 'midpoints.orb'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...george, midpoints: request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

test('a chart carries its antiscia', () => {
  // King George V (Leo, How to Judge a Nativity, p. 130), whose antiscia
  // the SDK's test holds against a Moshier recast: under Lilly's moieties
  // one pair, Mars's antiscion 5.94° from Mercury.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const george = { place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2402390.554166667;
  assert.equal(ctx.chart.found({ instant: birth, ...george }).antiscia, null);

  const read = ctx.chart.found({ instant: birth, ...george, outerPlanets: true, antiscia: {} }).antiscia;
  assert.ok(Object.isFrozen(read) && Object.isFrozen(read.points[0]), 'frozen to its leaves');
  const sun = read.points.find((at) => at.graha === 'graha.SUN');
  assert.ok(Math.abs(sun.antiscionDeg - 107.5685) < 0.01, `${sun.antiscionDeg}`);
  assert.ok(Math.abs(((sun.contrantiscionDeg - sun.antiscionDeg + 360) % 360) - 180) < 1e-9);
  assert.equal(read.pairs.length, 1);
  const [pair] = read.pairs;
  assert.deepEqual([pair.first, pair.second, pair.contrary], ['graha.MARS', 'graha.MERCURY', false]);
  assert.ok(Math.abs(pair.apartDeg - 5.935) < 0.02, `${pair.apartDeg}`);
  assert.deepEqual(read.unpaired, ['graha.URANUS', 'graha.NEPTUNE', 'graha.PLUTO']);
  assert.deepEqual([read.onCusps, read.cuspSystem], [[], null], 'no cusps unless asked');

  // On the cusps, Lilly's Regiomontanus unless named: his Uranus reflects
  // 0.63° past the fourth cusp, into the next degree, so on none.
  const cusps = ctx.chart.found({ instant: birth, ...george, outerPlanets: true, antiscia: { cusps: {} } }).antiscia;
  assert.deepEqual([cusps.onCusps, cusps.cuspSystem], [[], 'house_system.REGIOMONTANUS']);

  const leo = { orbs: { model: 'LEO' } };
  const wide = ctx.chart.found({ instant: birth, ...george, outerPlanets: true, antiscia: leo }).antiscia;
  assert.deepEqual(wide.unpaired, [], "Leo's orbs give every planet one");
  const instants = [birth, birth - 3000.25];
  const batch = ctx.chart.foundMany({ instants, ...george, antiscia: leo });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).antiscia, ctx.chart.found({ instant, ...george, antiscia: leo }).antiscia),
  );
  for (const [request, field] of [
    [{ orbs: { model: 'BY_ASPECT', orbs: [{ aspect: 'TRINE', orbDeg: 3 }] } }, 'antiscia.orbs.orbs'],
    [{ orb: 1 }, 'antiscia.orb'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...george, antiscia: request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

test('a chart carries its Western houses', () => {
  // Leo's own illustration (How to Judge a Nativity, p. 150), "a female
  // born at 2.42 A.M. 13th December, 1835, London", against the SDK test's
  // Moshier recast: Placidus, Saturn rising.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const london = { place: { latitude: 51.5, longitude: -0.1, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2391625.6125;
  assert.equal(ctx.chart.found({ instant: birth, ...london }).westernHouses, null);

  const houses = ctx.chart.found({ instant: birth, ...london, outerPlanets: true, westernHouses: {} }).westernHouses;
  assert.ok(Object.isFrozen(houses) && Object.isFrozen(houses.planets[0]), 'frozen to its leaves');
  assert.equal(houses.system, 'house_system.PLACIDUS');
  const near = (a, b) => Math.abs(((a - b + 540) % 360) - 180) < 0.01;
  assert.equal(houses.cuspsDeg.length, 12);
  assert.ok(near(houses.cuspsDeg[0], 202.1436) && near(houses.cuspsDeg[9], 119.3147), `${houses.cuspsDeg}`);
  assert.ok(near(houses.reachDeg, 191.6089), `${houses.reachDeg}`);
  const placed = (graha) => houses.planets.find((one) => one.graha === graha);
  assert.deepEqual([placed('graha.SATURN').house, placed('graha.SATURN').withAscendant], [1, true]);
  assert.deepEqual([placed('graha.SUN').house, placed('graha.SUN').withAscendant], [2, false]);
  assert.equal(placed('graha.MARS').house, 3);

  // Another division by name, a batch reading each chart as alone, and a
  // refusal named by its field.
  const koch = ctx.chart.found({ instant: birth, ...london, westernHouses: { system: 'house_system.KOCH' } });
  assert.equal(koch.westernHouses.system, 'house_system.KOCH');
  const instants = [birth, birth + 100.5];
  const batch = ctx.chart.foundMany({ instants, ...london, westernHouses: {} });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).westernHouses, ctx.chart.found({ instant, ...london, westernHouses: {} }).westernHouses),
  );
  assert.throws(
    () => ctx.chart.found({ instant: birth, ...london, westernHouses: { system: 'NOWHERE' } }),
    (error) => error instanceof TeistroError && error.field === 'westernHouses.system',
  );
  ctx.dispose();
});

test('a chart carries its harmonic', () => {
  // Churchill's 9th harmonic as Addey reads it (Harmonics in Astrology,
  // pp. 97-98): the Moon on Saturn in the third, Venus rising, Pluto in
  // the tenth.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const blenheim = { place: { latitude: 51.8414, longitude: -1.3611, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2405857.564892;
  assert.equal(ctx.chart.found({ instant: birth, ...blenheim }).harmonic, null);

  const ninth = ctx.chart.found({ instant: birth, ...blenheim, outerPlanets: true, harmonic: { number: 9 } }).harmonic;
  assert.ok(Object.isFrozen(ninth) && Object.isFrozen(ninth.rows[0].first), 'frozen to its leaves');
  assert.equal(ninth.harmonic, 9);
  assert.equal(ninth.points.length, 12);
  const house = (graha) => ninth.points.find((one) => one.point.graha === graha).house;
  assert.deepEqual([house('graha.MOON'), house('graha.SATURN'), house('graha.VENUS'), house('graha.PLUTO')], [3, 3, 1, 10]);
  const ascendant = ninth.points.find((one) => one.point.point === 'ASCENDANT');
  assert.deepEqual([ascendant.house, ninth.points.at(-1).point], [1, { point: 'MIDHEAVEN' }]);
  const row = ninth.rows.find((one) => one.first.graha === 'graha.MOON' && one.second.graha === 'graha.SATURN');
  assert.ok(row.apartDeg < 0.6, `${row.apartDeg}`);
  assert.deepEqual([row.multiple, row.orbDeg], [4, 12]);

  // A batch reads each chart as alone, and a refusal is named by its field.
  const instants = [birth, birth + 100.5];
  const batch = ctx.chart.foundMany({ instants, ...blenheim, harmonic: { number: 5, orbDeg: 3 } });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).harmonic, ctx.chart.found({ instant, ...blenheim, harmonic: { number: 5, orbDeg: 3 } }).harmonic),
  );
  for (const [request, field] of [
    [{ number: 0 }, 'harmonic.number'],
    [{ number: 9, orbDeg: 31 }, 'harmonic.orbDeg'],
    [{}, 'harmonic'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...blenheim, harmonic: request }),
      (error) => error instanceof TeistroError && error.field === field,
    );
  }
  ctx.dispose();
});

test('a chart carries its match with a partner', () => {
  // A birth matched with itself: one sign and one nakshatra, so every
  // koota but Nadi takes its whole points and the shared nadi none, 28,
  // whatever the Moon (Muhurta Chintamani VI.21-34).
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const kathmandu = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const birth = 2451545.0;
  assert.equal(ctx.chart.found({ instant: birth, ...kathmandu }).matching, null);

  const partner = { instant: birth, ...kathmandu };
  const self = ctx.chart.found({ instant: birth, ...kathmandu, matching: { partner, partnerRole: 'BRIDE' } }).matching;
  assert.ok(Object.isFrozen(self) && Object.isFrozen(self.kootas[6].reading.exceptions), 'frozen to its leaves');
  assert.equal(self.total, 28);
  assert.deepEqual(
    self.kootas.map((row) => row.reading.koota),
    ['VARNA', 'VASHYA', 'TARA', 'YONI', 'GRAHA_MAITRI', 'GANA', 'BHAKOOT', 'NADI'].map((koota) => `koota.${koota}`),
  );
  assert.deepEqual(
    self.kootas.map((row) => row.maxPoints),
    [1, 2, 3, 4, 5, 6, 7, 8],
  );
  const [, vashya, tara, yoni, maitri, gana, bhakoot, nadi] = self.kootas.map((row) => row.reading);
  assert.deepEqual([vashya.relation, yoni.relation, maitri.relation], ['MUTUAL', 'SAME', 'ONE_LORD']);
  assert.deepEqual([tara.brideToGroom, tara.groomToBride], [1, 1]);
  assert.deepEqual([bhakoot.apart, bhakoot.dosha, bhakoot.lifted, bhakoot.exceptions.oneLord], [1, null, false, true]);
  assert.ok(nadi.dosha && nadi.bride === nadi.groom && nadi.bride.startsWith('nadi.'));
  // One star in one pada is the nadi dosha VI.36 does not lift; one gana
  // and one lord leave nothing to lift.
  assert.deepEqual([nadi.lifted, gana.dosha, gana.lifted, maitri.lifted], [false, false, false, false]);

  // The ten considerations ride on the same request (Kalaprakasika XIII):
  // one star in one sign shares its Rajju, which the one lord lifts.
  const ten = ctx.chart.found({ instant: birth, ...kathmandu, matching: { partner, partnerRole: 'BRIDE' } }).porutham;
  assert.ok(Object.isFrozen(ten) && Object.isFrozen(ten.exception), 'frozen to its leaves');
  assert.deepEqual(
    ten.considerations.map((row) => row.reading.koota),
    ['TARA', 'GANA', 'MAHENDRA', 'STREE_DEERGHA', 'YONI', 'BHAKOOT', 'GRAHA_MAITRI', 'VASHYA', 'RAJJU', 'VEDHA'].map(
      (koota) => `koota.${koota}`,
    ),
  );
  const [dhinam, , , deergha, , , , vasyam, rajju] = ten.considerations;
  assert.equal(dhinam.reading.count, 1);
  assert.ok(dhinam.reading.rule.startsWith('COMMON_'));
  assert.equal(deergha.agrees, false);
  assert.deepEqual([vasyam.reading.brideToGroom, vasyam.agrees], [false, false]);
  assert.deepEqual([rajju.reading.bride === rajju.reading.groom, rajju.agrees, rajju.lifted], [true, true, true]);
  assert.deepEqual([ten.exception.oneLord, ten.exception.opposite], [true, false]);
  assert.equal(ten.agreeing, ten.considerations.filter((row) => row.agrees).length);
  assert.equal(ctx.chart.found({ instant: birth, ...kathmandu }).porutham, null);

  // The Kuja dosha rides on it too (Manasagari): one birth on both sides
  // reads Mars alike, so both carry it or neither does.
  const kuja = { from: 'LAGNA_MOON_VENUS' };
  const mars = ctx.chart.found({ instant: birth, ...kathmandu, matching: { partner, partnerRole: 'BRIDE', kuja } }).kuja;
  assert.ok(Object.isFrozen(mars) && Object.isFrozen(mars.bride.readings[0]), 'frozen to its leaves');
  assert.deepEqual(mars.bride, mars.groom);
  assert.deepEqual(
    mars.bride.readings.map((reading) => reading.from),
    ['LAGNA', 'MOON', 'VENUS'],
  );
  for (const reading of mars.bride.readings) {
    assert.equal(reading.inHouses, [1, 4, 7, 8, 12].includes(reading.house));
  }
  assert.equal(mars.bride.dosha, mars.bride.readings.some((reading) => reading.inHouses));
  assert.equal(mars.both, mars.bride.dosha);
  assert.equal(ctx.chart.found({ instant: birth, ...kathmandu }).kuja, null);

  // The marriage doshas gather the three (C289): the shared nadi in one
  // pada first, then each consideration that disagrees or was lifted, then
  // the Kuja sides.
  const paired = ctx.chart.found({ instant: birth, ...kathmandu, matching: { partner, partnerRole: 'BRIDE' } });
  const doshas = paired.marriageDoshas;
  assert.ok(Object.isFrozen(doshas) && Object.isFrozen(doshas[0]), 'frozen to its leaves');
  assert.deepEqual(doshas[0], { system: 'ASHTA_KOOTA', koota: 'koota.NADI', side: null, lifted: false });
  assert.deepEqual(
    doshas.filter((d) => d.system === 'PORUTHAM').map((d) => [d.koota, d.lifted]),
    paired.porutham.considerations.filter((row) => !row.agrees || row.lifted).map((row) => [row.reading.koota, row.lifted]),
  );
  assert.deepEqual(
    doshas.filter((d) => d.system === 'KUJA').map((d) => d.side),
    paired.kuja.bride.dosha ? ['BRIDE', 'GROOM'] : [],
  );
  assert.equal(ctx.chart.found({ instant: birth, ...kathmandu }).marriageDoshas, null);

  // A batch reads each chart as alone; the sides swap Varna and Gana's
  // reading; a refusal is named by its field.
  const instants = [birth, birth + 9.5, birth + 17.25];
  const matching = { partner: { instant: 2447892.5, ...kathmandu }, partnerRole: 'GROOM', rules: { nadiDosha: 'MIDDLE_ONLY' } };
  const batch = ctx.chart.foundMany({ instants, ...kathmandu, matching });
  instants.forEach((instant, k) => {
    const one = ctx.chart.found({ instant, ...kathmandu, matching });
    const alone = one.matching;
    assert.deepEqual(batch.at(k).matching, alone);
    assert.deepEqual(batch.at(k).porutham, one.porutham);
    assert.deepEqual(batch.at(k).kuja, one.kuja);
    assert.deepEqual(batch.at(k).marriageDoshas, one.marriageDoshas);
    const swapped = ctx.chart.found({ instant, ...kathmandu, matching: { ...matching, partnerRole: 'BRIDE' } }).matching;
    const varna = (one) => one.kootas[0].reading;
    assert.deepEqual([varna(swapped).bride, varna(swapped).groom], [varna(alone).groom, varna(alone).bride]);
  });
  // The Nepal knobs reach the koota: Muhurta Martanda's gana (C761), bride
  // row by groom column.
  const martanda = {
    'gana.DEVA': { 'gana.DEVA': 6, 'gana.MANUSHYA': 5, 'gana.RAKSHASA': 1 },
    'gana.MANUSHYA': { 'gana.DEVA': 6, 'gana.MANUSHYA': 6, 'gana.RAKSHASA': 0 },
    'gana.RAKSHASA': { 'gana.DEVA': 0, 'gana.MANUSHYA': 0, 'gana.RAKSHASA': 6 },
  };
  const nepal = { ...matching, rules: { gana: 'MUHURTA_MARTANDA', vashya: 'PRINTED_IN_NEPAL' } };
  for (const instant of instants) {
    const gana = ctx.chart.found({ instant, ...kathmandu, matching: nepal }).matching.kootas[5];
    assert.equal(gana.points, martanda[gana.reading.bride][gana.reading.groom]);
  }
  for (const [request, field] of [
    [{ ...matching, partnerRole: 'UNCLE' }, 'matching.partnerRole'],
    [{ ...matching, rules: { nadi: 'ANY' } }, 'matching.rules.nadi'],
    [{ ...matching, rules: { vashya: 'NEPAL' } }, 'matching.rules.vashya'],
    [{ ...matching, porutham: { deergha: 'SEVENTH' } }, 'matching.porutham.deergha'],
    [{ ...matching, kuja: { house: 'WITH_SECOND' } }, 'matching.kuja.house'],
    [{ partner: matching.partner }, 'matching'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...kathmandu, matching: request }),
      (error) => error instanceof TeistroError && error.field === field,
    );
  }
  const western = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  assert.throws(
    () => western.chart.found({ instant: birth, ...kathmandu, matching }),
    (error) => error instanceof TeistroError && error.field === 'matching.partner',
  );
  western.dispose();
  ctx.dispose();
});

test('two names match star to star without a chart', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  // प्रि is Uttara Phalguni's 4th syllable and कृ Mrigashira's 4th
  // (Svarodaya vv. 3-8, the first consonant taking the cluster's vowel);
  // pa and ka stand 4 vargas apart, eater and eaten (VI.35).
  const read = ctx.matching.naam('प्रिया', 'कृष्ण');
  assert.ok(Object.isFrozen(read) && Object.isFrozen(read.bride) && Object.isFrozen(read.varga), 'frozen');
  assert.deepEqual(
    [read.bride.nakshatra, read.bride.quarter, read.bride.varga],
    ['nakshatra.UTTARA_PHALGUNI', 4, 'RAT'],
  );
  assert.deepEqual([read.groom.nakshatra, read.groom.quarter, read.groom.varga], ['nakshatra.MRIGASHIRA', 4, 'CAT']);
  assert.deepEqual(read.varga, { bride: 'RAT', groom: 'CAT', relation: 'ENEMY' });
  assert.equal(read.ashta.kootas.length, 8);
  assert.equal(read.ashta.total, read.ashta.kootas.reduce((sum, row) => sum + row.points, 0));
  assert.equal(read.porutham.considerations.length, 10);
  // The ten considerations count the groom's star from the bride's.
  assert.equal(read.porutham.considerations[0].reading.count, 21);

  // IAST, when declared, is the same name.
  assert.deepEqual(ctx.matching.naam('priyā', 'kṛṣṇa', { name: { latin: 'IAST' } }), read);

  // Abhijit's row is none of the 27: refused, unless the rules place it.
  const abhijit = ctx.matching.naam('सीता', 'ज़ोया', { name: { abhijit: 'SHRAVANA' } });
  assert.deepEqual([abhijit.groom.nakshatra, abhijit.groom.quarter], [null, 3]);
  for (const [run, field] of [
    [() => ctx.matching.naam('सीता', 'ज़ोया'), 'naam.groom.abhijit'],
    [() => ctx.matching.naam('Sita', 'राम'), 'naam.bride.name'],
    [() => ctx.matching.naam('सीता', 'राम', { nam: {} }), 'naam.rules.nam'],
    [() => ctx.matching.naam('सीता', 'राम', { name: { latin: 'ENGLISH' } }), 'naam.rules.name.latin'],
  ]) {
    assert.throws(run, (error) => error instanceof TeistroError && error.field === field, field);
  }
  assert.throws(() => ctx.matching.naam('सीता', 'राम', 'IAST'), TypeError);
  ctx.dispose();
});

test('a child named by the cakra, and a name book suggested from', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  // Ashvini's four padas are cū ce co la; Makara holds nine and Abhijit's four.
  const ashvini = ctx.naming.syllables({ of: 'NAKSHATRA', nakshatra: 'ASHWINI' });
  assert.deepEqual(ashvini.map((one) => one.devanagari), ['चू', 'चे', 'चो', 'ला']);
  assert.ok(Object.isFrozen(ashvini) && Object.isFrozen(ashvini[0].initials), 'frozen');
  assert.deepEqual([ashvini[0].nakshatra, ashvini[0].rashi, ashvini[0].pada], ['nakshatra.ASHWINI', 'rashi.ARIES', 1]);
  const makara = ctx.naming.syllables({ of: 'RASHI', rashi: 'rashi.CAPRICORN' });
  assert.equal(makara.filter((one) => one.pada === null).length, 4);

  // राम is two syllables; ऐ is no cell, refused alone by its place.
  const [ram, aishvarya] = ctx.naming.read(['राम', 'ऐश्वर्य']);
  assert.deepEqual([ram.reading.readings[0].clauses.syllables, ram.reading.readings[0].rashi], [2, 'rashi.LIBRA']);
  assert.equal(aishvarya.reading, null);
  assert.equal(aishvarya.refused.field, 'naming.names[1]');
  // CASUAL answers every cell a spelling reaches.
  const [shiva] = ctx.naming.read(['Shiva'], { name: { latin: 'CASUAL' } });
  assert.ok(shiva.reading.ambiguous);

  // Dharmasindhu's Cūḍāmaṇi for an Ashvini first-pada birth.
  const [chudamani] = ctx.naming.check(['चूडामणि'], { nakshatra: 'ASHWINI', pada: 1 });
  assert.deepEqual([chudamani.check.samePada, chudamani.check.prescribed.devanagari], [true, 'चू']);
  // Dharmasindhu's Āgniśarman: a Krittika birth named after Agni.
  assert.equal(ctx.naming.of({ nakshatra: 'KRITTIKA', pada: 1 }).deity, 'deity.AGNI');

  // A book loaded once, suggested from by its id; the same book is one book.
  const book = { names: [{ devanagari: 'गणेश', sex: 'MALE' }, { devanagari: 'गीता', sex: 'FEMALE' }, { devanagari: 'औषधि' }] };
  const loaded = ctx.naming.load(book);
  assert.deepEqual([loaded.names, loaded.refused[0].index], [3, 2]);
  assert.equal(ctx.naming.load(book).book, loaded.book);
  // Ardra's third pada is ङ, which the patro reads as ग.
  const found = ctx.naming.suggest(loaded.book, { nakshatra: 'ARDRA', pada: 3 }, { sex: 'FEMALE' });
  assert.deepEqual(found.names.map((name) => [name.index, name.by, name.samePada]), [[1, 'SUBSTITUTE', false]]);
  assert.deepEqual(ctx.naming.suggest(book, { nakshatra: 'ARDRA', pada: 3 }, { sex: 'FEMALE' }), found);

  for (const [run, field] of [
    [() => ctx.naming.of({ nakshatra: 'KRITTIKA', pada: 5 }), 'naming.birth.pada'],
    [() => ctx.naming.load({ names: [{ devanagari: 'राम', sex: 'BOY' }] }), 'naming.book.names[0].sex'],
    [() => ctx.naming.suggest('0'.repeat(64), { nakshatra: 'ASHWINI', pada: 1 }), 'naming.bookId'],
    [() => ctx.naming.check([], { nakshatra: 'ASHWINI', pada: 1 }, { sutras: 'PARASKARA' }), 'naming.rules.sutras'],
  ]) {
    assert.throws(run, (error) => error instanceof TeistroError && error.field === field, field);
  }
  assert.throws(() => ctx.naming.read('राम'), TypeError);
  assert.throws(() => ctx.naming.of(null), TypeError);
  ctx.dispose();
});

test('a locale\'s names, and the members a text may name', () => {
  const ctx = context({ locale: 'en-Latn' });
  const months = ctx.intl.lexicon({ locale: 'ne', kinds: ['masa'] });
  assert.ok(Object.isFrozen(months) && Object.isFrozen(months.entries), 'frozen');
  assert.equal(months.locale, 'ne-Deva-NP');
  assert.equal(months.entries.length, 12);
  assert.deepEqual(months.entries[0].forms[0], {
    form: 'name', text: 'चैत्र', locale: 'ne-Deva-NP', everyday: false,
  });
  const found = ctx.intl.lookup({ text: 'आज एकादशी हो', kinds: ['tithi'] });
  assert.deepEqual(
    found.matches[0].candidates.map((candidate) => candidate.key),
    ['tithi.KRISHNA_EKADASHI', 'tithi.SHUKLA_EKADASHI'],
  );
  assert.deepEqual([found.matches[0].start, found.matches[0].end, found.matches[0].text], [3, 9, 'एकादशी']);
  // Another name it goes by, and a name that is an everyday word too.
  const named = ctx.intl.lookup({ text: 'बृहस्पति, गुरु', locale: 'ne', kinds: ['graha'] });
  assert.deepEqual(
    named.matches.map(({ candidates: [{ key, via }] }) => [key, via[0].form, via[0].everyday]),
    [['graha.JUPITER', 'also', false], ['graha.JUPITER', 'name', true]],
  );
  assert.throws(
    () => ctx.intl.lookup({ text: 'x', kinds: ['planet'] }),
    (error) => error instanceof TeistroError && error.field === 'lookup.kinds',
  );
  ctx.dispose();
});

test('the dates a text names, every reading of each', () => {
  const ctx = context({ locale: 'en-Latn' });
  const found = ctx.intl.dates({ text: 'आज २०८२ कात्तिक १५ गते हो' });
  assert.ok(Object.isFrozen(found) && Object.isFrozen(found.dates), 'frozen');
  const [date] = found.dates;
  assert.deepEqual([date.start, date.text], [3, '२०८२ कात्तिक १५ गते']);
  const [reading] = date.readings;
  assert.deepEqual(
    [reading.date.calendar, reading.date.year, reading.date.month, reading.date.day, reading.order],
    ['calendar.BIKRAM_SAMBAT', 2082, 7, 15, 'YMD'],
  );
  assert.deepEqual([reading.gregorian.year, reading.gregorian.month, reading.gregorian.day], [2025, 11, 1]);
  const both = ctx.intl.dates({ text: '2025/11/01' });
  assert.deepEqual(
    both.dates[0].readings.map((r) => r.date.calendar),
    ['calendar.BIKRAM_SAMBAT', 'calendar.GREGORIAN'],
  );
  assert.throws(
    () => ctx.intl.dates({ text: 'x', calendars: ['calendar.JULIAN'] }),
    (error) => error instanceof TeistroError && error.field === 'dates.calendars',
  );
  ctx.dispose();
});

test('what a text claims of the time, checked against the almanac', () => {
  const ctx = context();
  const { value, provenance } = ctx.verify.claims({
    text: 'आज एकादशी हो। The Sun is in Capricorn. Is the Moon in Rohini?',
    at: 2461055.59375, latitudeDeg: 27.7172, longitudeDeg: 85.324, altitudeM: 1400, utcOffsetSeconds: 20700,
  });
  assert.ok(Object.isFrozen(value.claims), 'frozen');
  assert.ok(provenance, 'sealed');
  assert.deepEqual(value.claims.map((c) => c.kind), ['tithi', 'rashi', 'nakshatra']);
  assert.notEqual(value.claims[0].verdict, 'UNREAD');
  assert.equal(value.claims[1].graha, 'graha.SUN');
  assert.ok(['HELD', 'CONTRADICTED'].includes(value.claims[1].verdict), 'judged');
  assert.equal(value.claims[1].computed.startsWith('rashi.'), true);
  assert.deepEqual([value.claims[2].verdict, value.claims[2].reason], ['UNREAD', 'QUESTION']);
  assert.throws(
    () => ctx.verify.claims({ text: 'x', at: 2461055.59375, latitudeDeg: 97, longitudeDeg: 85.324, utcOffsetSeconds: 20700 }),
    (error) => error instanceof TeistroError && error.field === 'claims.latitudeDeg',
  );
  ctx.dispose();
});

test('a receipt issued, checked again, and caught when edited', () => {
  const ctx = context();
  const { answer, receipt } = ctx.verify.issue({
    record: 'calendar.convert',
    request: { date: { year: 2026, month: 10, day: 10 }, into: 'calendar.BIKRAM_SAMBAT' },
  });
  assert.ok(Object.isFrozen(receipt), 'frozen');
  assert.equal(receipt.format, 'teistro.receipt/1');
  assert.equal(receipt.record, 'calendar.convert');
  assert.ok(answer, 'answered');
  const held = ctx.verify.receipt(receipt);
  assert.deepEqual([held.verdict, held.moved, held.broken, held.reason], ['HELD', [], [], null]);
  assert.equal(ctx.verify.receipt(JSON.stringify(receipt)).verdict, 'HELD');
  const edited = ctx.verify.receipt({ ...receipt, locale: 'de-Latn-DE' });
  assert.deepEqual([edited.verdict, edited.broken], ['BROKEN', ['digest']]);
  assert.throws(
    () => ctx.verify.issue({ record: 'almanac.nothing', request: {} }),
    (error) => error instanceof TeistroError && error.field === 'issue.record',
  );
  assert.throws(
    () => ctx.verify.receipt({ ...receipt, format: 'teistro.receipt/2' }),
    (error) => error instanceof TeistroError && error.field === 'receipt.format',
  );
  ctx.dispose();
});

test('a place resolved through a geo table, and a chart on it that replays without one', () => {
  // The SDK's test table (`crates/sdk/tests/geo-table.json`), the same the
  // Rust suite loads. The wasm check runs a staged copy of this suite
  // from the build directory and names the checkout it came from.
  const root = process.env.TEISTRO_SDK_ROOT ?? fileURLToPath(new URL('../../..', import.meta.url));
  const table = readFileSync(join(root, 'crates', 'sdk', 'tests', 'geo-table.json'), 'utf8');
  const bare = context();
  // No provider unless one is given.
  assert.throws(
    () => bare.geo.resolve({ latitudeDeg: 27.7172, longitudeDeg: 85.324 }),
    (error) => error instanceof TeistroError && error.status === 'CAPABILITY' && error.field === 'geo',
  );
  const ctx = context();
  assert.equal(ctx.geo.load(table).dataVersion, '2026.11.0');
  const place = ctx.geo.resolve({ latitudeDeg: 27.7172, longitudeDeg: 85.324 });
  assert.ok(Object.isFrozen(place) && Object.isFrozen(place.admin), 'frozen');
  // Each question: the zone, the height with its source, resolution and
  // datum, the admin codes, and who answered from which data.
  assert.equal(place.zone, 'Asia/Kathmandu');
  assert.deepEqual(place.height, { metres: 1337, source: 'the test table', resolutionM: 30, datum: 'EGM2008' });
  assert.deepEqual(place.admin.map((unit) => unit.code), ['NP', 'NP-P3', null]);
  assert.deepEqual([place.source.name, place.source.dataVersion, place.source.tzdb], ['teistro-test-places', '2026.11.0', '2026c']);
  // At sea: a zone and nothing else.
  const bay = ctx.geo.resolve({ latitudeDeg: 15, longitudeDeg: 88 });
  assert.deepEqual([bay.zone, bay.height, bay.admin], ['Asia/Kolkata', null, []]);
  assert.throws(
    () => ctx.geo.resolve({ latitudeDeg: 91, longitudeDeg: 0 }),
    (error) => error instanceof TeistroError && error.field === 'latitudeDeg',
  );
  // A chart on the place keeps it in its receipt, and replays on a context
  // with no provider.
  const { receipt } = ctx.verify.issue({ record: 'chart.found', request: { instant: 2461192.760417, place, state: true } });
  assert.equal(receipt.request.place.zone, 'Asia/Kathmandu');
  assert.equal(receipt.request.place.height.metres, 1337);
  assert.equal(receipt.request.place.source.dataVersion, '2026.11.0');
  assert.equal(bare.verify.receipt(receipt).verdict, 'HELD');
  bare.dispose();
  ctx.dispose();
});

test('the place catalogue: a search across scripts, a point named, a place\'s names, a unit\'s places', () => {
  const root = process.env.TEISTRO_SDK_ROOT ?? fileURLToPath(new URL('../../..', import.meta.url));
  const table = readFileSync(join(root, 'crates', 'sdk', 'tests', 'geo-table.json'), 'utf8');
  const bare = context();
  assert.throws(
    () => bare.geo.search({ query: 'x' }),
    (error) => error instanceof TeistroError && error.status === 'CAPABILITY' && error.field === 'geo',
  );
  bare.dispose();
  const ctx = context();
  ctx.geo.load(table);
  const found = ctx.geo.search({ query: 'काठमाडौं', lang: 'en' });
  assert.deepEqual(
    [found[0].place.id, found[0].place.name, found[0].place.label, found[0].place.kind],
    ['np-ktm', 'Kathmandu', 'Kathmandu, Bagmati, Nepal', 'SETTLEMENT'],
  );
  const nearby = ctx.geo.reverse({ latitudeDeg: 27.7172, longitudeDeg: 85.324, limit: 1, lang: 'ne' });
  assert.equal(nearby.near[0].place.name, 'काठमाडौं');
  assert.equal(nearby.admin[1].code, 'NP-P3');
  const names = ctx.geo.names({ id: 'np-ktm', langs: ['ne', 'sa'] });
  assert.equal(names.best[0].name.text, 'काठमाडौं');
  assert.equal(names.best[1].asked, 'sa');
  const read = ctx.geo.place({ id: 'np-ktm', lang: 'ne' });
  assert.deepEqual([read.place.name, read.moved], ['काठमाडौं', false]);
  const listed = ctx.geo.list({ within: 'NP', depth: null, kinds: ['SETTLEMENT'] });
  assert.deepEqual(listed.map((place) => place.id), ['np-ktm', 'np-ltp', 'np-pkr']);
  assert.equal(listed[1].population.kind, 'MODELLED');
  assert.throws(
    () => ctx.geo.search({ query: '' }),
    (error) => error instanceof TeistroError && error.status === 'INVALID_ARG' && error.field === 'query',
  );
  ctx.dispose();
});

test('a date and a time as text and parts, in the locale\'s pattern', () => {
  const ctx = context({ locale: 'en-Latn' });
  const dawn = ctx.intl.time({ at: { hour: 6, minute: 5 }, hour12: true, locale: 'hi-Deva-IN' });
  assert.ok(Object.isFrozen(dawn) && Object.isFrozen(dawn.parts), 'frozen');
  assert.equal(dawn.text, 'सुबह ६:०५');
  assert.deepEqual(dawn.parts[0], { kind: 'DAY_PERIOD', text: 'सुबह' });
  assert.equal(dawn.parts.map((part) => part.text).join(''), dawn.text);
  assert.deepEqual([dawn.resolvedFrom, dawn.isFallback, dawn.isDraft], ['hi-Deva-IN', false, false]);
  assert.equal(ctx.intl.time({ at: { hour: 18, minute: 30 }, hour12: true }).text, '6:30 pm');
  const day = ctx.intl.date({ at: { calendar: 'calendar.GREGORIAN', year: 2026, month: 10, day: 31 }, style: 'FULL' });
  assert.equal(day.text, 'Saturday, 31 October 2026');
  assert.equal(day.isDraft, false);
  assert.throws(
    () => ctx.intl.time({ at: { hour: 24, minute: 0 } }),
    (error) => error instanceof TeistroError && error.field === 'time.at.hour',
  );
  ctx.dispose();
});

test('a number and an amount in words, by CLDR, in every language it has', () => {
  const ctx = context({ locale: 'en-Latn' });
  // 1,234.56 rupees on a cheque in Nepal, with the legal amount's "only".
  const nepali = ctx.intl.inWords({ amount: { currency: 'NPR', value: { minor: 123456 }, only: true }, locale: 'ne-Deva-NP' });
  assert.ok(Object.isFrozen(nepali) && Object.isFrozen(nepali.amount), 'frozen');
  assert.equal(nepali.text, 'एक हजार दुई सय चौँतिस रुपैयाँ र छपन्न पैसा मात्र');
  assert.equal(nepali.figure, '१,२३४.५६');
  assert.deepEqual([nepali.amount.major, nepali.amount.minor, nepali.amount.rounded], [1234, 56, false]);
  assert.equal(ctx.intl.inWords({ number: 150000, grouping: 'INDIAN' }).text, 'one lakh fifty thousand');
  assert.equal(ctx.intl.inWords({ number: 1500000 }).text, 'one million five hundred thousand');
  const hindi = ctx.intl.inWords({ number: 10000000, locale: 'hi-Deva-IN' });
  assert.deepEqual([hindi.text, hindi.rules, hindi.amount, hindi.isDraft], ['एक करोड़', 'cldr-48/hi/spellout-cardinal', null, false]);
  // Sanskrit by the SDK's own rules (Kale §161's 1892).
  const sanskrit = ctx.intl.inWords({ number: 1892, locale: 'sa-Deva' });
  assert.deepEqual(
    [sanskrit.text, sanskrit.rules, sanskrit.isDraft],
    ['द्वानवत्यधिकाष्टशताधिकसहस्रम्', 'teistro/sa/spellout-cardinal', false],
  );
  for (const [request, field] of [
    [{ number: 1, locale: 'sa-Deva', grouping: 'INTERNATIONAL' }, 'inWords.grouping'],
    [{ number: 1, locale: 'xx-Latn' }, 'inWords.locale'],
    [{ number: 1, locale: 'ne-Deva-NP', grouping: 'INTERNATIONAL' }, 'inWords.grouping'],
    [{ amount: { currency: 'USD', value: { minor: 1 } } }, 'inWords.amount.currency'],
    [{ amount: { currency: 'NPR', value: { decimal: '1.005' }, rounding: 'EXACT' } }, 'inWords.amount.value.decimal'],
  ]) {
    assert.throws(() => ctx.intl.inWords(request), (error) => error instanceof TeistroError && error.field === field, field);
  }
  ctx.dispose();
});

test('a name and a birth date read under numerology without a chart', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  // Balliett pp. 18-19: Henry 34/7, Elder 26/8, the name 15/6; born
  // 17 January 1872, 1 + 8 + 9 = 18 = 9.
  const read = ctx.numerology.profile('Henry Elder', { year: 1872, month: 1, day: 17 });
  assert.ok(Object.isFrozen(read) && Object.isFrozen(read.pythagoreanName.words[0].letters[0]), 'frozen');
  const name = read.pythagoreanName;
  assert.deepEqual(
    name.words.map((word) => [word.text, word.total, word.reduction.number]),
    [
      ['Henry', 34, 7],
      ['Elder', 26, 8],
    ],
  );
  assert.deepEqual(name.words[0].letters[0], { letter: 'H', value: 8 });
  assert.deepEqual([name.system, name.compound, name.reduction.steps], ['PYTHAGOREAN', null, [15, 6]]);
  assert.deepEqual(read.pythagoreanBirth.sum, { steps: [18, 9], number: 9 });
  assert.deepEqual(read.pythagoreanBirth.apart, []);
  // Cheiro p. 70: Henry 18/9 and Elder 19/1, their singles 10, so 1.
  assert.deepEqual([read.chaldeanName.system, read.chaldeanName.compound], ['CHALDEAN', 10]);
  assert.equal(read.chaldeanBirth.birth.number, 8);
  assert.equal(read.baseline, null);

  // Balliett p. 90: born 11 July 1838 is "9, 11", the day apart.
  const wanamaker = ctx.numerology.profile('John Wanamaker', { year: 1838, month: 7, day: 11 }, { masters: 'ELEVEN_TWENTY_TWO' });
  assert.deepEqual([wanamaker.pythagoreanBirth.sum.number, wanamaker.pythagoreanBirth.apart], [9, [11]]);

  for (const [run, field] of [
    [() => ctx.numerology.profile('Kṛṣṇa', { year: 1990, month: 1, day: 1 }), 'numerology.name'],
    [() => ctx.numerology.profile('Rama', { year: 1900, month: 2, day: 29 }), 'numerology.date'],
    [() => ctx.numerology.profile('Rama', { year: 1990, month: 1, day: 1 }, { master: 'NONE' }), 'numerology.rules.master'],
  ]) {
    assert.throws(run, (error) => error instanceof TeistroError && error.field === field, field);
  }
  assert.throws(() => ctx.numerology.profile('Rama', '1990-01-01'), TypeError);
  // A string is a preset's name, and the SDK names one it does not have.
  assert.throws(
    () => ctx.numerology.profile('Rama', { year: 1990, month: 1, day: 1 }, 'NONE'),
    (error) => error instanceof TeistroError && error.field === 'numerology.rules',
  );
  assert.throws(() => ctx.numerology.profile('Rama', { year: 1990, month: 1, day: 1 }, 7), TypeError);
  ctx.dispose();
});

test('a birth star reads into its navatara chakra without a sky', () => {
  const ctx = context({ testProvider: false, ephemeris: 'NONE' });
  const chakra = ctx.almanac.navatara('nakshatra.ASHWINI');
  assert.ok(Object.isFrozen(chakra) && Object.isFrozen(chakra[0]), 'frozen');
  assert.equal(chakra.length, 27);
  assert.deepEqual(ctx.almanac.navatara('ASHWINI'), chakra, 'a bare key reads as the full one');
  // Raman, Muhurtha ch. III: from Ashwini, Shravana is the 22nd, Kshema.
  const shravana = chakra.find((row) => row.nakshatra === 'nakshatra.SHRAVANA');
  assert.deepEqual([shravana.count, shravana.tara, shravana.cycle, shravana.special], [22, 'KSHEMA', 3, null]);
  // Muhurta Chintamani, Nakshatra-prakarana v. 43: the special stars' counts.
  assert.deepEqual(
    chakra.filter((row) => row.special !== null).map((row) => [row.count, row.nakshatra, row.special]),
    [
      [1, 'nakshatra.ASHWINI', 'JANMA'],
      [10, 'nakshatra.MAGHA', 'KARMA'],
      [16, 'nakshatra.VISHAKHA', 'SANGHATIKA'],
      [18, 'nakshatra.JYESHTHA', 'SAMUDAYA'],
      [23, 'nakshatra.DHANISHTHA', 'VAINASHIKA'],
      [25, 'nakshatra.PURVA_BHADRAPADA', 'MANASA'],
    ],
  );
  assert.throws(
    () => ctx.almanac.navatara('ABHIJIT'),
    (error) => error instanceof TeistroError && error.field === 'navatara.birth',
  );
  assert.throws(() => ctx.almanac.navatara(1), TypeError);
  ctx.dispose();
});

test('a month of cells is its full days\' own', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  // October 2026 at Kathmandu (`03-design/month-cells.md`).
  const month = ctx.almanac.cells({
    from: gregorian(2026, 10, 1),
    to: { year: 2026, month: 10, day: 31 },
    place,
    utcOffsetSeconds: 20700,
  });
  assert.equal(month.cells.length, 31);
  assert.equal(month.observances, null);
  assert.ok(Object.isFrozen(month.cells[0]), 'frozen');
  assert.ok(month.cells.every((cell) => cell.tithi.startsWith('tithi.') && cell.month.amanta.startsWith('masa.')));
  for (let i = 1; i < month.cells.length; i++) {
    assert.equal(month.cells[i].sunrise, month.cells[i - 1].nextSunrise);
  }
  const days = ctx.almanac.of({ from: gregorian(2026, 10, 1), to: gregorian(2026, 10, 1), place, utcOffsetSeconds: 20700 });
  assert.equal(days.at(0).day.sunrise, month.cells[0].sunrise);
  const kept = ctx.almanac.cells({
    from: gregorian(2026, 10, 1),
    to: { year: 2026, month: 10, day: 31 },
    place,
    utcOffsetSeconds: 20700,
    festivals: { rules: 'NEPAL' },
  });
  assert.ok(kept.observances.observances.length > 0);
  assert.ok(kept.cells.some((cell) => cell.festivals.length > 0));
  // A cell's date is a date every other call takes back unchanged, in the
  // catalogue's spelling: month cells once handed back serde's
  // `BIKRAM_SAMBAT`, which `calendar.convert` refused.
  const nepali = ctx.almanac.cells({
    from: { calendar: Calendar.BikramSambat, year: 2082, month: 7, day: 1 },
    place,
    utcOffsetSeconds: 20700,
  }).cells[0].date;
  assert.deepEqual([nepali.calendar, nepali.era], [Calendar.BikramSambat, 'era.VIKRAMA']);
  const back = ctx.calendar.convert(nepali, Calendar.Gregorian);
  assert.deepEqual([back.calendar, back.year, back.month, back.day], [Calendar.Gregorian, 2025, 10, 18]);
  ctx.dispose();
});

test('a measure reads into its aayadi without a sky', () => {
  const ctx = context({ testProvider: false, ephemeris: 'NONE' });
  // Muhurta Chintamani XII v. 3 with Mahidhara's gloss: Anuradha's owner,
  // Rohini and the lion give 203, 29 by 7 hastas.
  const reading = ctx.almanac.aayadi({ system: 'CHINTAMANI', length: 29, breadth: 7, owner: 'nakshatra.ANURADHA' });
  assert.ok(Object.isFrozen(reading) && Object.isFrozen(reading.quantities[0]), 'frozen');
  assert.deepEqual(
    reading.quantities.map((reckoned) => reckoned.count),
    [3, 7, 3, 4, 1, 4, 4, 2, 64, 4],
  );
  const [aaya, vara] = reading.quantities;
  assert.deepEqual([aaya.value, aaya.multiplier, aaya.divisor, aaya.yoni], [203, 9, 8, 'vastu_yoni.SIMHA']);
  assert.equal(vara.vara, 'vara.SHANIVARA');
  assert.equal(reading.quantities[5].nakshatra, 'nakshatra.ROHINI');
  assert.equal(reading.quantities[7].yoga, 'yoga.PRITI');
  assert.deepEqual([reading.tara, reading.vyaya], ['SADHANA', null]);
  assert.ok(reading.clauses.some((judged) => judged.clause === 'AAYA_ODD' && judged.holds));
  const samarangana = ctx.almanac.aayadi({ system: 'SAMARANGANA', length: 29, breadth: 7 });
  assert.equal(samarangana.vyaya, 'vyaya_kind.RAKSHASA');
  assert.ok(samarangana.unjudged.includes('AMSHA'));
  const mayamata = ctx.almanac.aayadi({ system: 'MAYAMATA', length: 29, breadth: 7 });
  assert.equal(mayamata.quantities.find((reckoned) => reckoned.quantity === 'TITHI').tithi, 'tithi.SHUKLA_DWADASHI');
  for (const [asked, field] of [
    [{ system: 'MAYAMATA', length: 0, breadth: 7 }, 'aayadi.length'],
    [{ system: 'MAYAMATA', length: 7, breadth: 7, measure: 'SUM' }, 'aayadi.measure'],
  ]) {
    assert.throws(
      () => ctx.almanac.aayadi(asked),
      (error) => error instanceof TeistroError && error.field === field,
    );
  }
  assert.throws(() => ctx.almanac.aayadi(null), TypeError);
  ctx.dispose();
});

test('any record is answered by its name, brief, full or masked (C1260)', () => {
  const ctx = context();
  const sankalpa = { at: 2461055.59375, latitudeDeg: 27.7172, longitudeDeg: 85.324, altitudeM: 1400, utcOffsetSeconds: 20700, ayana: 'TROPICAL' };
  const full = ctx.record('almanac.sankalpa', sankalpa);
  assert.ok('input_hash' in full.provenance);
  assert.equal(full.detail, undefined);
  const brief = ctx.record('almanac.sankalpa', sankalpa, { detail: 'BRIEF' });
  assert.equal(brief.detail, 'brief');
  assert.equal(brief.provenance.answer_key, full.provenance.answer_key);
  assert.ok(!('input_hash' in brief.provenance));
  // A mask is checked against the record's answer schema, which the wasm
  // package does not carry: there every mask is refused as a missing
  // capability, and the rest of this suite runs unchanged.
  let schemas = true;
  try {
    ctx.record('almanac.sankalpa', sankalpa, { fields: ['tithi'] });
  } catch (error) {
    assert.ok(error instanceof TeistroError && error.status === 'CAPABILITY', String(error));
    schemas = false;
  }
  if (schemas) {
    const masked = ctx.record('almanac.sankalpa', JSON.stringify(sankalpa), { fields: ['tithi'] });
    assert.deepEqual(masked.value, { tithi: full.value.tithi });
    assert.deepEqual(masked.fields, ['tithi']);
    // A record that seals nothing answers its value alone.
    assert.deepEqual(
      ctx.record('calendar.convert', { date: { year: 2026, month: 10, day: 10 }, into: 'calendar.BIKRAM_SAMBAT' }, { fields: ['weekday'] }),
      { weekday: 'SATURDAY' },
    );
  }
  const refusals = [['calendar.nothing', {}, 'name']];
  if (schemas) {
    refusals.push(
      ['almanac.sankalpa', { fields: ['tithi', 'tithii'] }, 'fields[1]'],
      ['almanac.sankalpa', { detail: 'BRIEF', fields: ['tithi'] }, 'fields_json'],
    );
  }
  for (const [name, options, field] of refusals) {
    assert.throws(
      () => ctx.record(name, sankalpa, options),
      (error) => error instanceof TeistroError && error.status === 'INVALID_ARG' && error.field === field,
    );
  }
  assert.throws(() => ctx.record('almanac.sankalpa', sankalpa, { fields: 'tithi' }), TypeError);
  assert.throws(() => ctx.record('almanac.sankalpa', null), TypeError);
  ctx.dispose();
});

test('a stored baseline settings snapshot translates into the contexts it opens', () => {
  const ctx = context({ testProvider: false, ephemeris: 'NONE' });
  const translated = ctx.recordedSettings({ ayanamsaId: 3, houseSystem: 'placidus', engineVersion: '1.8.0' });
  assert.ok(Object.isFrozen(translated.natal.settings), 'frozen');
  assert.deepEqual(
    [translated.natal.profile, translated.kp.profile, translated.muhurta.profile],
    ['conformance-baseline', 'kp-default', 'conformance-baseline'],
  );
  assert.deepEqual(translated.muhurta.settings.frame, { ...translated.natal.settings.frame, node: 'TRUE', centre: 'GEOCENTRIC' });
  assert.equal(translated.natal.settings.houses.placement_system, 'PLACIDUS');
  assert.deepEqual([translated.ephemeris, translated.locale], [null, null]);
  assert.deepEqual(translated.notes.map((note) => note.field), ['engineVersion']);
  // The translation opens a context as it is.
  const opened = context({ testProvider: false, ephemeris: 'NONE', profile: translated.natal.profile, settings: translated.natal.settings });
  assert.equal(opened.profile, 'conformance-baseline');
  opened.dispose();
  // The same snapshot as its JSON reads the same.
  assert.deepEqual(ctx.recordedSettings('{"ayanamsaId": 3, "houseSystem": "placidus", "engineVersion": "1.8.0"}'), translated);
  assert.equal(ctx.recordedSettings({ siddhanta: 'surya' }).ephemeris, 'SURYA_SIDDHANTA');
  // A decision is refused with its crux; a value the table lacks names its field.
  assert.throws(
    () => ctx.recordedSettings({ suryaBija: true }),
    (error) => error instanceof TeistroError && error.status === 'UNSUPPORTED' && error.field === 'snapshot.suryaBija' && error.hint === 'C777',
  );
  assert.throws(
    () => ctx.recordedSettings({ nodeType: 'osculating' }),
    (error) => error instanceof TeistroError && error.field === 'snapshot.nodeType',
  );
  assert.throws(() => ctx.recordedSettings([1]), TypeError);
  ctx.dispose();
});

/**
 * A chart's avakahada crosses whole, and its syllable names the child back
 * to the Moon's own star and pada (C297): read as a name, the birth syllable
 * is the birth pada. `null` unless asked; a tropical chart refuses it.
 */
const SIGNS = ['ARIES', 'TAURUS', 'GEMINI', 'CANCER', 'LEO', 'VIRGO', 'LIBRA', 'SCORPIO', 'SAGITTARIUS', 'CAPRICORN', 'AQUARIUS', 'PISCES'];
const GHATA_COUNTS = [1, 5, 9, 2, 6, 10, 3, 7, 4, 8, 11, 12];

test('a chart carries its avakahada, whose syllable names the birth pada', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  assert.equal(ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).avakahada, null);
  const padas = new Set();
  for (let step = 0; step < 28; step += 1) {
    const read = ctx.chart.found({ instant: 2451545 + step * 0.83, place, utcOffsetSeconds: 20700, avakahada: true })
      .avakahada;
    assert.ok(Object.isFrozen(read) && Object.isFrozen(read.syllable), 'frozen');
    for (const [value, prefix] of [
      [read.nakshatra, 'nakshatra'],
      [read.rashi, 'rashi'],
      [read.nakshatraLord, 'graha'],
      [read.rashiLord, 'graha'],
      [read.varna, 'varna'],
      [read.yoni, 'yoni'],
      [read.gana, 'gana'],
      [read.nadi, 'nadi'],
    ]) {
      assert.ok(value.startsWith(`${prefix}.`), value);
    }
    const named = ctx.matching.naam(read.syllable.devanagari, read.syllable.devanagari).bride;
    assert.deepEqual(
      [named.cell, named.nakshatra, named.quarter, named.varga],
      [read.syllable.cell, read.nakshatra, read.pada, read.syllable.varga],
      read.syllable.devanagari,
    );
    assert.deepEqual(
      ctx.matching.naam(read.syllable.iast, read.syllable.iast, { name: { latin: 'IAST' } }).bride,
      named,
      read.syllable.iast,
    );
    padas.add(`${read.nakshatra} ${read.pada}`);
    // The ghata Moon is Muhurta Chintamani's count from the Moon's own sign (C758).
    const at = SIGNS.indexOf(read.rashi.slice('rashi.'.length));
    assert.equal(read.ghata.chandra, `rashi.${SIGNS[(at + GHATA_COUNTS[at] - 1) % 12]}`);
    assert.ok(Object.isFrozen(read.ghata) && read.ghata.tithi.startsWith('tithi_class.'), read.ghata.tithi);
    // The paya by star is the Vishwavidyalaya Panchang's four runs (C1106);
    // by house it is one of the four, read from the lagna (C1105).
    const star = [...catalogue.NakshatraById].find(([, key]) => key === read.nakshatra)[0];
    const byStar = star >= 5 && star <= 16 ? 'RAJATA' : star >= 17 && star <= 23 ? 'SUVARNA' : star >= 2 && star <= 4 ? 'LOHA' : 'TAMRA';
    assert.equal(read.payaByNakshatra, `paya.${byStar}`);
    assert.ok(read.payaByHouse.startsWith('paya.'), read.payaByHouse);
  }
  assert.ok(padas.size > 20, `${padas.size} padas`);
  const western = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  assert.throws(
    () => western.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, avakahada: true }),
    (error) => error instanceof TeistroError && error.field === 'avakahada',
  );
  western.dispose();
  ctx.dispose();
});

/**
 * A chart's moment crosses whole: the rising sign's edges bound the
 * instant, and the lunar eclipse of 2025 March 14, seen from New York, is
 * the instant's and not a day later's (C378). `null` unless asked.
 */
test('a chart carries its moment, the eclipse its place sees', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const place = { latitude: 40.71, longitude: -74.0 };
  const eclipse = 2460748.7908;
  assert.equal(ctx.chart.found({ instant: eclipse, place, utcOffsetSeconds: 0 }).moment, null);
  const batch = ctx.chart.foundMany({ instants: [eclipse, eclipse + 1], place, utcOffsetSeconds: 0, moment: true });
  const [during, after] = [batch.at(0).moment, batch.at(1).moment];
  for (const [moment, instant] of [
    [during, eclipse],
    [after, eclipse + 1],
  ]) {
    assert.ok(Object.isFrozen(moment) && Object.isFrozen(moment.rising) && Object.isFrozen(moment.eclipse));
    assert.ok(moment.rising.sign.startsWith('rashi.'), moment.rising.sign);
    assert.ok(moment.rising.rose <= instant && instant < moment.rising.sets);
  }
  assert.equal(during.eclipse.kind, 'LUNAR');
  assert.ok(Math.abs(during.eclipse.greatest - eclipse) < 0.1, `${during.eclipse.greatest}`);
  assert.deepEqual(after.eclipse, { kind: 'NONE', greatest: null });
  ctx.dispose();
});

test('a chart carries its synastry with a partner', () => {
  // King George V and Queen Mary (Leo, How to Judge a Nativity, p. 130),
  // whose cross contacts the SDK's test holds against a Moshier recast.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const george = { place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2402390.554166667;
  const partner = { instant: 2403113.499305556, place: { latitude: 51.5058, longitude: -0.1878, altitude: 0 } };
  assert.equal(ctx.chart.found({ instant: birth, ...george }).synastry, null);

  const rows = ctx.chart.found({ instant: birth, ...george, outerPlanets: true, synastry: { partner } }).synastry;
  assert.ok(Object.isFrozen(rows[0]) && Object.isFrozen(rows[0].first), 'frozen to its leaves');
  const find = (first, aspect, second) =>
    rows.find(
      (row) =>
        row.aspect === aspect &&
        JSON.stringify([row.first, row.second]) === JSON.stringify([first, second]),
    );
  const mars = { point: 'GRAHA', graha: 'graha.MARS' };
  for (const [first, aspect, second, fromExactDeg] of [
    [mars, 'OPPOSITION', { point: 'LAGNA' }, 0.32],
    [mars, 'SEXTILE', { point: 'GRAHA', graha: 'graha.SUN' }, 0.39],
    [{ point: 'GRAHA', graha: 'graha.PLUTO' }, 'CONJUNCTION', { point: 'GRAHA', graha: 'graha.PLUTO' }, 1.69],
  ]) {
    const row = find(first, aspect, second);
    assert.ok(row, `${JSON.stringify(first)} ${aspect} ${JSON.stringify(second)}`);
    assert.ok(Math.abs(row.fromExactDeg - fromExactDeg) < 0.01, `${row.fromExactDeg} against ${fromExactDeg}`);
  }
  assert.ok(rows.every((row, n) => row.fromExactDeg <= row.orbDeg && (n === 0 || rows[n - 1].fromExactDeg <= row.fromExactDeg)));

  const without = ctx.chart.found({ instant: birth, ...george, synastry: { partner, lagna: false } }).synastry;
  assert.ok(without.every((row) => row.first.point === 'GRAHA' && row.second.point === 'GRAHA'));

  const instants = [birth, birth - 3000.25];
  const asked = { partner, aspects: ['SEXTILE', 'OPPOSITION'] };
  const batch = ctx.chart.foundMany({ instants, ...george, synastry: asked });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).synastry, ctx.chart.found({ instant, ...george, synastry: asked }).synastry),
  );

  // The parallels across: none unless asked, then the recast's closest
  // (Uranus with Uranus, 0.05°), and a contrary pair within 0.95°.
  assert.equal(ctx.chart.found({ instant: birth, ...george, synastry: { partner } }).synastryParallels, null);
  const parallels = ctx.chart.found({
    instant: birth,
    ...george,
    outerPlanets: true,
    synastry: { partner, parallels: {} },
  }).synastryParallels;
  const uranus = { point: 'GRAHA', graha: 'graha.URANUS' };
  assert.deepEqual([parallels[0].first, parallels[0].second], [uranus, uranus]);
  assert.ok(Math.abs(parallels[0].apartDeg - 0.049) < 0.005, `${parallels[0].apartDeg}`);
  assert.ok(parallels.some((row) => row.contrary && row.apartDeg < 0.95));
  assert.ok(parallels.every((row, n) => row.apartDeg <= row.orbDeg && row.orbDeg === 1 && (n === 0 || parallels[n - 1].apartDeg <= row.apartDeg)));
  const none = ctx.chart.found({ instant: birth, ...george, synastry: { partner, parallels: { orbDeg: 0.000001 } } });
  assert.deepEqual(none.synastryParallels, [], 'asked and none within the orb is an empty list');

  // The antiscia across: none unless asked, then the recast's seven under
  // Lilly's moieties, closest first (Saturn's antiscion on Jupiter, 0.09°).
  assert.equal(ctx.chart.found({ instant: birth, ...george, synastry: { partner } }).synastryAntiscia, null);
  const reflected = ctx.chart.found({ instant: birth, ...george, synastry: { partner, antiscia: {} } }).synastryAntiscia;
  assert.deepEqual(
    reflected.map((row) => [row.first, row.second, row.contrary]),
    [
      ['graha.SATURN', 'graha.JUPITER', false],
      ['graha.SATURN', 'graha.MOON', false],
      ['graha.MERCURY', 'graha.MARS', false],
      ['graha.MARS', 'graha.SATURN', true],
      ['graha.VENUS', 'graha.MARS', false],
      ['graha.MARS', 'graha.MERCURY', false],
      ['graha.MARS', 'graha.SUN', false],
    ],
  );
  assert.ok(Math.abs(reflected[0].apartDeg - 0.089) < 0.005, `${reflected[0].apartDeg}`);
  assert.ok(Object.isFrozen(reflected[0]), 'frozen');

  const north = { ...partner, place: { ...partner.place, latitude: 95 } };
  for (const [request, field] of [
    [{ partner: north }, 'synastry.partner.place.latitude'],
    [{ partner, parallels: { orbDeg: 11 } }, 'synastry.parallels.orbDeg'],
    [{ partner, antiscia: { orbs: { model: 'BY_ASPECT', orbs: [{ aspect: 'TRINE', orbDeg: 3 }] } } }, 'synastry.antiscia.orbs.orbs'],
    [{ partner, antiscia: { cusps: {} } }, 'synastry.antiscia.cusps'],
    [{ partner, zodiac: 'SIDEREAL' }, 'synastry.zodiac'],
    [{ partner, orbs: { model: 'MOIETIES', orbs: [{ graha: 'SUN', orbDeg: 17 }] } }, 'synastry.lagna'],
    [{ lagna: false }, 'synastry.partner'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...george, synastry: request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

/**
 * The outer planets cross when asked: none unless `outerPlanets`, then
 * Uranus, Neptune and Pluto in the grahas' shape with the nine unmoved,
 * a progression's later charts carrying them, and Leo's progressed Moon
 * quincunx Uranus in April 1907 (p. 41) (`03-design/western-outer-planets.md`).
 */
test('a synastry reads the equal distances across and makes the composite and the Davison birth', () => {
  // King George V and Queen Mary, against the SDK test's Moshier recast.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const george = { place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2402390.554166667;
  const partner = { instant: 2403113.499305556, place: { latitude: 51.5058, longitude: -0.1878, altitude: 0 } };
  const plain = ctx.chart.found({ instant: birth, ...george, outerPlanets: true, synastry: { partner } });
  assert.equal(plain.synastryComposite, null);
  assert.equal(plain.synastryDavison, null);

  const chart = ctx.chart.found({
    instant: birth,
    ...george,
    outerPlanets: true,
    synastry: { partner, composite: true, davison: true },
  });
  const composite = chart.synastryComposite;
  assert.ok(Object.isFrozen(composite) && Object.isFrozen(composite.planets[0]), 'frozen to its leaves');
  assert.equal(composite.planets.length, 10);
  const near = (a, b) => Math.abs(((a - b + 540) % 360) - 180) < 0.01;
  for (const [graha, longitude] of [
    ['graha.SUN', 68.8193],
    ['graha.MOON', 259.7289],
    ['graha.MARS', 130.5171],
    ['graha.PLUTO', 44.2555],
  ]) {
    const at = composite.planets.find((one) => one.graha === graha);
    assert.ok(near(at.longitudeDeg, longitude), `${graha} ${at.longitudeDeg}`);
  }
  assert.ok(near(composite.midheavenDeg, 258.1797), `${composite.midheavenDeg}`);
  assert.ok(near(composite.lagnaDeg, 334.007), `${composite.lagnaDeg}`);
  assert.equal(composite.lagnaTurned, false);
  // Its Placidus cusps, the near midpoints of the two charts', the first
  // and tenth its lagna and midheaven.
  assert.equal(composite.cuspsDeg.length, 12);
  assert.ok(near(composite.cuspsDeg[2], 57.8601), `${composite.cuspsDeg[2]}`);
  assert.deepEqual([composite.cuspsDeg[0], composite.cuspsDeg[9]], [composite.lagnaDeg, composite.midheavenDeg]);

  // The Davison birth founds a chart as a birth does.
  const davison = chart.synastryDavison;
  assert.ok(Math.abs(davison.instant - 2402752.026736111) < 1e-8, `${davison.instant}`);
  assert.ok(Math.abs(davison.place.longitude + 0.1622) < 1e-9, `${davison.place.longitude}`);
  assert.equal(davison.utcOffsetSeconds, 0);
  const between = ctx.chart.found({ ...davison });
  const mars = between.grahas.find((one) => one.graha === 'graha.MARS');
  assert.ok(near(mars.tropicalDeg, 20.1267), `${mars.tropicalDeg}`);

  // The equal distances across: none unless asked, then the SDK test's
  // recast within 1°, her Venus on his Sun and Neptune the closest.
  assert.equal(plain.synastryMidpoints, null);
  const equal = ctx.chart.found({
    instant: birth,
    ...george,
    outerPlanets: true,
    synastry: { partner, midpoints: { orbDeg: 1 } },
  }).synastryMidpoints;
  assert.equal(equal.length, 10);
  assert.deepEqual(
    [equal[0].first, equal[0].second, equal[0].middle, equal[0].partnersPair, equal[0].far],
    ['graha.SUN', 'graha.NEPTUNE', 'graha.VENUS', true, false],
  );
  assert.ok(Math.abs(equal[0].fromAxisDeg - 0.14) < 0.01, `${equal[0].fromAxisDeg}`);
  assert.ok(Object.isFrozen(equal[0]), 'frozen');

  for (const [request, field] of [
    [{ partner, midpoints: { orbDeg: 11 } }, 'synastry.midpoints.orbDeg'],
    [{ partner, composite: 'yes' }, 'synastry.composite'],
    [{ partner, davison: 1 }, 'synastry.davison'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: birth, ...george, synastry: request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

test('a chart carries the outer planets when asked', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'western-tropical-default' });
  const london = { place: { latitude: 51.5, longitude: 0, altitude: 0 }, utcOffsetSeconds: 0 };
  const birth = 2400629.742361111;
  const bare = ctx.chart.found({ instant: birth, ...london });
  assert.deepEqual(bare.outer, []);
  const asked = ctx.chart.found({ instant: birth, ...london, outerPlanets: true });
  assert.deepEqual(
    asked.outer.map((at) => at.graha),
    ['graha.URANUS', 'graha.NEPTUNE', 'graha.PLUTO'],
  );
  assert.deepEqual(asked.grahas, bare.grahas, 'the nine are unmoved');
  for (const at of asked.outer) {
    assert.ok(at.distanceAu > 15 && at.house.bhava >= 1 && at.house.bhava <= 12, at.graha);
  }

  const at = birth + 46 * 365.242189;
  const later = ctx.chart.found({ instant: birth, ...london, outerPlanets: true, progressions: { at } }).progressions;
  assert.equal(later.progressed.grahas.length, 12);
  assert.equal(later.directed.planets.length, 12);
  assert.equal(later.progressed.grahas[11].graha, 'graha.PLUTO');

  const contacts = { from: 2417484.5, to: 2417941.5, grahas: ['MOON'], points: ['URANUS'] };
  const found = ctx.chart.found({ instant: birth, ...london, outerPlanets: true, progressions: { contacts } }).progressions;
  assert.equal(found.contacts.length, 1);
  const [contact] = found.contacts;
  assert.deepEqual([contact.to, contact.angle], [{ point: 'GRAHA', graha: 'graha.URANUS' }, 150]);
  assert.ok(contact.life >= 2417635.5 && contact.life < 2417696.5, `${contact.life}: March or April 1907`);
  assert.throws(
    () => ctx.chart.found({ instant: birth, ...london, progressions: { contacts } }),
    (error) => error instanceof TeistroError,
    'a birth that did not place Uranus has no Uranus to reach',
  );
  ctx.dispose();
});

/**
 * Valens's lots cross whole: the sect and the rules read back as a request
 * would write them, all fourteen in the catalogue's order, Fortune where
 * its formula puts it and Daimon its mirror in the ascendant, a batch the
 * charts one at a time, and a refusal named in the record
 * (`03-design/hellenistic-lots.md`).
 */
test('a chart carries its lots', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'conformance-baseline' });
  const kathmandu = { place: { latitude: 27.7172, longitude: 85.324, altitude: 0 }, utcOffsetSeconds: 20700 };
  const instants = [2460676.5, 2460676.75];
  assert.equal(ctx.chart.found({ instant: instants[0], ...kathmandu }).lots, null);

  const normalised = (deg) => ((deg % 360) + 360) % 360;
  const apart = (one, other) => Math.min(normalised(one - other), normalised(other - one));
  for (const instant of instants) {
    const chart = ctx.chart.found({ instant, ...kathmandu, lots: {}, fortitudes: {} });
    const read = chart.lots;
    assert.deepEqual(read.request, { sectRule: 'HORIZON', fortune: 'REVERSED_BY_NIGHT' });
    assert.equal(read.fortuneReversed, read.sect === 'NIGHT');
    assert.deepEqual(
      read.lots.map((at) => at.lot),
      [...LotById.values()],
    );
    assert.ok(Object.isFrozen(read.lots[0].place), 'frozen to its leaves');
    const at = (lot) => read.lots.find((one) => one.lot === lot).place.longitudeDeg;
    const longitude = (planet) => chart.fortitudes.dignities.planets.find((one) => one.planet === planet).longitudeDeg;
    const ascendant = chart.fortitudes.sky.ascendantDeg;
    const [from, to] = read.fortuneReversed ? ['graha.MOON', 'graha.SUN'] : ['graha.SUN', 'graha.MOON'];
    const fortune = normalised(ascendant + longitude(to) - longitude(from));
    assert.ok(apart(at('FORTUNE'), fortune) < 1e-9, `${at('FORTUNE')} against ${fortune}`);
    assert.ok(apart(at('DAIMON'), 2 * ascendant - fortune) < 1e-9, 'Daimon mirrors Fortune');
    for (const { place } of read.lots) {
      assert.ok(place.longitudeDeg >= 0 && place.longitudeDeg < 360);
      assert.ok(place.house >= 1 && place.house <= 12);
    }
  }

  const asked = { sectRule: 'DAYLIGHT', fortune: 'REVERSED_WHILE_MOON_UP' };
  assert.deepEqual(ctx.chart.found({ instant: instants[0], ...kathmandu, lots: asked }).lots.request, asked);

  const batch = ctx.chart.foundMany({ instants, ...kathmandu, lots: {} });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).lots, ctx.chart.found({ instant, ...kathmandu, lots: {} }).lots),
  );
  for (const [request, field] of [
    [{ lots: { fortuna: 'DAY_AND_NIGHT' } }, 'lots.fortuna'],
    [{ lots: { fortune: 'REVERSED' } }, 'lots.fortune'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: instants[0], ...kathmandu, ...request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.throws(() => ctx.chart.found({ instant: instants[0], ...kathmandu, lots: 'VALENS' }), TypeError);
  ctx.dispose();
});

/**
 * The accidental fortitudes cross whole: the sky and every rule and score
 * applied reported back as a request would write them, the seven with
 * their lines, each line's points and Lilly's net, the essential half the
 * chart's own dignities, and a refusal named in the record
 * (`03-design/essential-dignities.md` §Accidental fortitudes).
 */
test('a chart carries its accidental fortitudes', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'conformance-baseline' });
  const kathmandu = { place: { latitude: 27.7172, longitude: 85.324, altitude: 0 }, utcOffsetSeconds: 20700 };
  const instants = [2460676.5, 2460676.75];
  assert.equal(ctx.chart.found({ instant: instants[0], ...kathmandu }).fortitudes, null);

  const chart = ctx.chart.found({ instant: instants[0], ...kathmandu, fortitudes: {} });
  const read = chart.fortitudes;
  assert.equal(read.dignities, chart.dignities, 'the essential half is the chart\'s dignities');
  assert.equal(read.sky.houses, 'house_system.REGIOMONTANUS');
  assert.equal(read.sky.cuspsDeg.length, 12);
  assert.equal(read.sky.speedsDegPerDay.length, 7);
  assert.deepEqual(
    { ...read.rules, meanMotionDeg: undefined },
    {
      combustionDeg: 8.5,
      combustionInSign: true,
      beamsDeg: 17,
      cazimiDeg: 17 / 60,
      cuspOrbDeg: 5,
      starOrbDeg: 5,
      partile: 'SAME_DEGREE',
      siege: 'SAME_SIGN',
      meanMotionDeg: undefined,
    },
  );
  assert.deepEqual(read.scores.houses, [5, 3, 1, 4, 3, -2, 4, -2, 2, 5, 4, -5]);
  assert.equal(read.scores.regulus, 6);
  assert.ok(Object.isFrozen(read.planets[0].accidents), 'frozen to its leaves');
  assert.deepEqual(
    read.planets.map((at) => at.planet),
    read.dignities.planets.map((at) => at.planet),
  );
  for (const [k, at] of read.planets.entries()) {
    const own = read.dignities.planets[k];
    const house = read.scores.houses[at.house - 1];
    const points = [house, ...at.accidents.map((line) => line.points)];
    assert.equal(at.fortitude, points.filter((n) => n > 0).reduce((a, b) => a + b, 0), at.planet);
    assert.equal(at.debility, points.filter((n) => n < 0).reduce((a, b) => a - b, 0), at.planet);
    assert.equal(at.net, own.score + own.reception + at.fortitude - at.debility, at.planet);
    const solar = at.accidents.filter((line) =>
      ['CAZIMI', 'COMBUST', 'UNDER_BEAMS', 'FREE_FROM_COMBUSTION'].includes(line.accident),
    );
    assert.equal(solar.length, at.planet === 'graha.SUN' ? 0 : 1, at.planet);
  }

  // The almutens: Lilly's of the figure is the greatest net, Fortune is
  // the ascendant plus the Moon less the Sun, and every house has one.
  const almutens = read.almutens;
  assert.deepEqual(almutens.rules, { place: 'DEGREE', fortune: 'DAY_AND_NIGHT' });
  assert.deepEqual(
    almutens.figure.totals,
    read.planets.map((at) => ({ planet: at.planet, total: at.net })),
  );
  const greatest = Math.max(...read.planets.map((at) => at.net));
  assert.deepEqual(
    almutens.figure.almutens,
    read.planets.filter((at) => at.net === greatest).map((at) => at.planet),
  );
  const longitude = (planet) => read.dignities.planets.find((at) => at.planet === planet).longitudeDeg;
  const fortune = (((read.sky.ascendantDeg + longitude('graha.MOON') - longitude('graha.SUN')) % 360) + 360) % 360;
  assert.ok(Math.abs(almutens.fortuneDeg - fortune) < 1e-9, `${almutens.fortuneDeg} against ${fortune}`);
  assert.equal(almutens.houses.length, 12);
  for (const almuten of [almutens.figure, almutens.places, ...almutens.houses]) {
    assert.ok(almuten.almutens.length >= 1);
    assert.ok(almuten.partakers.every((planet) => !almuten.almutens.includes(planet)));
  }

  // The answer's rules and scores are requests as they stand.
  const asked = {
    rules: { ...read.rules, beamsDeg: 15, partile: { WITHIN: { orbDeg: 1 } }, siege: { WITHIN: { spanDeg: 30 } } },
    scores: { ...read.scores, regulus: 5 },
    almuten: { place: 'SIGN', fortune: 'REVERSED_BY_NIGHT' },
  };
  const again = ctx.chart.found({ instant: instants[0], ...kathmandu, fortitudes: asked }).fortitudes;
  assert.deepEqual(again.rules, asked.rules);
  assert.deepEqual(again.scores, asked.scores);
  assert.deepEqual(again.almutens.rules, asked.almuten);

  const batch = ctx.chart.foundMany({ instants, ...kathmandu, fortitudes: {} });
  instants.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).fortitudes, ctx.chart.found({ instant, ...kathmandu, fortitudes: {} }).fortitudes),
  );
  for (const [request, field] of [
    [{ fortitudes: { rules: { beamDeg: 15 } } }, 'fortitudes.rules.beamDeg'],
    [{ fortitudes: { rules: { beamsDeg: -1 } } }, 'fortitudes.rules.beamsDeg'],
    [{ fortitudes: { almuten: { place: 'CUSP' } } }, 'fortitudes.almuten.place'],
    [{ fortitudes: {}, dignities: {} }, 'dignities'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: instants[0], ...kathmandu, ...request }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

/**
 * KP crosses whole: a chart's reading is `{ chart, significators, ruling }`
 * frozen to its leaves, a horary number's lagna the exact start of its sub,
 * a batch each chart alone, and a chart in another zodiac refused by name
 * unless the request takes any (`03-design/kp.md`).
 */
test('a chart carries its KP reading', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'kp-default' });
  const at = { place: { latitude: 13.08, longitude: 80.27, altitude: 6 }, utcOffsetSeconds: 19800 };
  const births = [2447995.4895833335, 2451545.2];
  assert.equal(ctx.chart.found({ instant: births[0], ...at }).kp, null);

  const reading = ctx.chart.found({ instant: births[0], ...at, kp: {} }).kp;
  assert.deepEqual(Object.keys(reading).sort(), ['chart', 'ruling', 'significators']);
  assert.equal(reading.chart.cusps.length, 12);
  assert.equal(reading.significators.houses.length, 12);
  assert.ok(Object.isFrozen(reading.chart.cusps[0].lords.sub.span), 'frozen to its leaves');
  for (const planet of reading.chart.planets) {
    const { start, end } = planet.lords.subSub.span;
    assert.ok(start <= planet.longitude && planet.longitude < end, `${planet.graha} inside its sub-sub`);
  }
  assert.equal(reading.ruling.rules.count, 'FIVE');
  assert.ok(reading.ruling.rulers.every((ruler) => ruler.reasons.length > 0));
  // Keys in full, as every other accessor gives them.
  assert.equal(reading.chart.system, 'house_system.PLACIDUS');
  assert.ok(reading.chart.planets.every((planet) => planet.graha.startsWith('graha.')));
  assert.ok(reading.chart.cusps.every((cusp) => cusp.lords.subSub.lord.startsWith('graha.')));
  assert.ok(reading.significators.houses.every((house) => house.lord.startsWith('graha.')));
  assert.ok(reading.significators.houses.flatMap((house) => house.intercepted).every((sign) => sign.startsWith('rashi.')));
  assert.ok(reading.ruling.rulers.every((ruler) => ruler.graha.startsWith('graha.')));

  // A horary number casts the cusps; the ruling planets stay the moment's.
  const horary = ctx.chart.found({ instant: births[0], ...at, kp: { number: 74 } }).kp;
  const lagna = horary.chart.cusps[0];
  assert.equal(lagna.longitude, lagna.lords.sub.span.start, 'the number opens its sub');
  assert.deepEqual(horary.ruling, reading.ruling);

  const batch = ctx.chart.foundMany({ instants: births, ...at, kp: { number: 74 } });
  births.forEach((instant, k) =>
    assert.deepEqual(batch.at(k).kp, ctx.chart.found({ instant, ...at, kp: { number: 74 } }).kp, 'a batch is each chart alone'),
  );

  for (const [asked, field] of [
    [{ number: 250 }, 'kp.number'],
    [{ clock: 90000 }, 'kp.clock'],
  ]) {
    assert.throws(
      () => ctx.chart.found({ instant: births[0], ...at, kp: asked }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.throws(() => ctx.chart.found({ instant: births[0], ...at, kp: 74 }), TypeError);
  ctx.dispose();

  const lahiri = context({ testProvider: false, ephemeris: 'BUILTIN' });
  assert.throws(
    () => lahiri.chart.found({ instant: births[0], ...at, kp: {} }),
    (error) => error instanceof TeistroError && error.field === 'frame.ayanamsha',
  );
  assert.equal(lahiri.chart.found({ instant: births[0], ...at, kp: { anyAyanamsha: true } }).kp.chart.cusps.length, 12);
  lahiri.dispose();
});

/**
 * A muhurta search crosses beside the days it judged
 * (`03-design/muhurta-at-the-boundary.md`): frozen to its leaves, its members
 * in full, its days the almanac's own, and a clause it answers read straight
 * back into a request's rules (§2.5).
 */
test('an almanac carries the muhurta search it was asked for', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const days = {
    from: date(Calendar.Gregorian, 2026, 11, 25),
    to: date(Calendar.Gregorian, 2026, 12, 3),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const plain = ctx.almanac.of(days);
  assert.equal(plain.muhurta, null);

  const asked = {
    rules: 'RAMAN_MARRIAGE',
    native: { star: 'ROHINI', moonSign: 'rashi.TAURUS', lagna: 'LEO' },
    daysWithWindows: 9,
    most: 1000,
  };
  const almanac = ctx.almanac.of({ ...days, muhurta: asked });
  const answer = almanac.muhurta;
  assert.ok(answer.windows.length > 0);
  assert.equal(answer.ranking, 'TEXTS');
  assert.ok(Object.isFrozen(answer.windows[0].clauses[0].at), 'frozen to its leaves');
  // The days are the ones asked without a search.
  for (let k = 0; k < plain.length; k += 1) {
    assert.equal(almanac.at(k).provenance.contentHash, plain.at(k).provenance.contentHash);
  }
  // Members in full, as every other accessor gives them.
  const clauses = answer.windows.flatMap((window) => window.clauses);
  assert.ok(clauses.filter((c) => c.clause === 'NAKSHATRA').every((c) => c.nakshatra.startsWith('nakshatra.')));
  assert.ok(clauses.filter((c) => c.clause === 'LAGNA').every((c) => c.sign.startsWith('rashi.')));
  assert.ok(clauses.some((c) => c.clause === 'TARABALA'), 'the native is read');
  const knobs = answer.provenance.appliedConventions.map((c) => c.knob);
  assert.ok(knobs.includes('muhurta.asta') && knobs.includes('muhurta.zodiacAt'), knobs.join());

  // Asked, each window says why it is good (SR-154), and every item renders
  // from the pack with no warning; not asked, none.
  assert.deepEqual(answer.reasons, []);
  const why = ctx.almanac.of({ ...days, muhurta: { ...asked, reasons: true } }).muhurta;
  assert.equal(why.reasons.length, why.windows.length);
  why.reasons.forEach((said, w) => {
    assert.equal(said.line.intent, 'sdk.voice.muhurta.line');
    for (const reason of said.reasons) {
      assert.equal(reason.clause == null, reason.side === 'AVOIDED', reason.intent);
      if (reason.clause != null) assert.equal(why.windows[w].clauses[reason.clause].clause, reason.key);
    }
    for (const item of [said.line, ...said.reasons]) {
      const rendered = ctx.intl.render(item.intent, item.params);
      assert.ok(!rendered.isFallback && !rendered.text.includes('{'), item.intent);
      assert.deepEqual(rendered.warnings, [], item.intent);
    }
  });

  // A clause answered is a bar a request may name, as it was read.
  const { at: _, ...amrit } = clauses.find((c) => c.clause === 'CHOGHADIYA' && c.choghadiya === 'choghadiya.AMRIT');
  const graded = { best: [], middling: [], rejected: [], otherwise: 'MIDDLING' };
  const rules = {
    day: { tithis: graded, nakshatras: graded, yogas: graded, karanas: graded, varas: graded, chandrabala: { avoid: [] } },
    months: { reckoning: 'ANY' },
    lagnas: graded,
    padas: [],
    heeds: [],
    bars: [amrit],
    unjudged: [],
    baseline: null,
  };
  // One day and every window of it, since a barred window ranks last.
  const barred = ctx.almanac.of({ ...days, to: days.from, muhurta: { rules, daysWithWindows: 1, most: 100000 } }).muhurta;
  const struck = barred.windows.filter((window) => window.barredBy.length > 0);
  assert.ok(struck.length > 0, 'the bar read back strikes the windows it names');
  assert.ok(struck.every((window) => window.barredBy[0].choghadiya === 'choghadiya.AMRIT'));

  // A closed day names its blackouts in full, and a request takes a
  // blackout in either spelling: 1 June 2026 is in Jyeshtha's adhika month.
  const june = date(Calendar.Gregorian, 2026, 6, 1);
  const closedBy = (muhurta) => ctx.almanac.of({ ...days, from: june, to: june, muhurta }).muhurta.closed[0].by;
  assert.ok(closedBy({ rules: 'RAMAN_MARRIAGE' }).includes(catalogue.BlackoutKind.AdhikaMasa));
  for (const heed of [catalogue.BlackoutKind.AdhikaMasa, 'ADHIKA_MASA']) {
    assert.deepEqual(closedBy({ rules: { ...rules, bars: [], heeds: [heed] } }), ['blackout_kind.ADHIKA_MASA']);
  }

  for (const [muhurta, field] of [
    [{ rules: 'RAMAN' }, 'muhurta.rules'],
    [{ rules: 'RAMAN_MARRIAGE', most: 0 }, 'muhurta.most'],
    [{ rules: 'RAMAN_MARRIAGE', native: { star: 'ROHINI', moonSign: 'TAURUS', lagnaa: 'LEO' } }, 'muhurta.native.lagnaa'],
  ]) {
    assert.throws(
      () => ctx.almanac.of({ ...days, muhurta }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.throws(() => ctx.almanac.of({ ...days, muhurta: 'RAMAN_MARRIAGE' }), TypeError);

  // A rite beyond marriage, by name: its unwanted placements come back
  // with their house and their grahas in full, and an 8th the thread
  // ceremony says must be empty bars the window as its own clause.
  const thread = ctx.almanac.of({ ...days, muhurta: { rules: 'RAMAN_UPANAYANA', daysWithWindows: 9, most: 1000 } }).muhurta;
  const placed = thread.windows.flatMap((w) => w.clauses).filter((c) => c.clause === 'UNWANTED_PLACEMENT');
  assert.ok(placed.length > 0);
  assert.ok(placed.every((c) => c.house >= 1 && c.house <= 12 && c.by.every((g) => g.startsWith('graha.'))));
  const eighth = thread.windows.flatMap((w) => w.barredBy).filter((b) => typeof b !== 'string' && b.clause === 'UNWANTED_PLACEMENT');
  assert.ok(eighth.every((b) => b.house === 8), JSON.stringify(eighth));
  // A house that does not exist is refused at its field.
  const nowhere = { ...rules, unwanted: [{ grahas: ['MARS'], houses: [13] }] };
  assert.throws(
    () => ctx.almanac.of({ ...days, muhurta: { rules: nowhere } }),
    (error) => error instanceof TeistroError && error.field === 'muhurta.rules.unwanted[0].houses',
  );
  ctx.dispose();
});

/**
 * The lunar years cross beside the days they hold
 * (`03-design/calendar-indian-lunisolar.md` §10): asked by name, frozen,
 * their members full keys, abutting, and the days the almanac's own.
 */
test('an almanac carries the lunar years it was asked for', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  // Across Chaitra Shukla Pratipada of VS 2083, 19 March 2026.
  const days = {
    from: date(Calendar.Gregorian, 2026, 3, 10),
    to: date(Calendar.Gregorian, 2026, 4, 10),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const plain = ctx.almanac.of(days);
  assert.equal(plain.years, null);

  const almanac = ctx.almanac.of({ ...days, years: true });
  const { value, provenance } = almanac.years;
  assert.deepEqual(value.map((year) => year.samvatsara), ['samvatsara.SIDDHARTHI', 'samvatsara.RAUDRA']);
  assert.deepEqual(value.map((year) => year.vikrama), [2082, 2083]);
  assert.deepEqual(value.map((year) => year.count), ['BARHASPATYA', 'BARHASPATYA']);
  assert.equal(value[0].ended, value[1].began);
  assert.ok(value[1].opened < value[1].began);
  assert.equal(value[1].jovian[0].member.split('.')[0], 'samvatsara');
  assert.ok(Object.isFrozen(value[1].jovian[0]), 'frozen to its leaves');
  // Thursday 19 March 2026 opened VS 2083: Jupiter is raja (`03-design/year-rulers.md`).
  const [raja] = value[1].rulers;
  assert.deepEqual(
    [raja.office, raja.readings[0].rule, raja.readings[0].lord],
    ['year_office.RAJA', 'ruler_day_rule.SUNRISE', 'graha.JUPITER'],
  );
  assert.equal(typeof provenance.contentHash, 'string');
  for (let k = 0; k < plain.length; k += 1) {
    assert.equal(almanac.at(k).provenance.contentHash, plain.at(k).provenance.contentHash);
  }
  ctx.dispose();
});

/**
 * The eclipses cross beside the days they fall in (`03-design/eclipses.md`
 * §5): asked by name, frozen, their kinds bare keys, each with how the
 * almanac's place sees it, and the shadow knob moving the umbra.
 */
test('a day carries each star\'s varjyam and amrita kalam, four sixtieths of it, unless the settings name none', () => {
  const days = {
    from: date(Calendar.Gregorian, 2024, 6, 15),
    to: date(Calendar.Gregorian, 2024, 6, 21),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const of = (settings) => {
    const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', settings });
    const week = ctx.almanac.of(days);
    const read = Array.from({ length: week.length }, (_, i) => {
      const day = week.at(i);
      return { varjyam: day.varjyam, amritKalam: day.amritKalam, nakshatra: day.nakshatra };
    });
    ctx.dispose();
    return read;
  };
  let seen = 0;
  for (const day of of(undefined)) {
    for (const window of day.varjyam) {
      const star = day.nakshatra.find((span) => span.member === window.member);
      const length = (span) => span.whole.to - span.whole.from;
      assert.ok(Math.abs(length(window) * 15 - length(star)) < 1e-6, window.member);
      assert.ok(window.whole.from >= star.whole.from);
      seen += 1;
    }
  }
  assert.ok(seen >= 5 && seen <= 9, `${seen}`);
  assert.deepEqual(of({ panchanga: { varjyam: 'NONE' } }).map((day) => day.varjyam.length), [0, 0, 0, 0, 0, 0, 0]);
  // The amrita kalam is the same arithmetic on the published table (C677).
  let amrita = 0;
  for (const day of of(undefined)) {
    for (const window of day.amritKalam) {
      const star = day.nakshatra.find((span) => span.member === window.member);
      const length = (span) => span.whole.to - span.whole.from;
      assert.ok(Math.abs(length(window) * 15 - length(star)) < 1e-6, window.member);
      amrita += 1;
    }
  }
  assert.ok(amrita >= 5 && amrita <= 9, `${amrita}`);
  assert.deepEqual(of({ panchanga: { amrit_kalam: 'NONE' } }).map((day) => day.amritKalam.length), [0, 0, 0, 0, 0, 0, 0]);
});

test('a day asked for its lagnas carries the signs rising from sunrise to the next, and one not asked none', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const request = {
    date: date(Calendar.Gregorian, 2024, 6, 15),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const day = ctx.almanac.day({ ...request, lagnas: true });
  const plain = ctx.almanac.day(request);
  ctx.dispose();
  const table = day.lagnas;
  assert.ok(table.length >= 13 && table.length <= 14, `${table.length}`);
  assert.equal(table[0].inside.from, day.day.sunrise);
  assert.equal(table[table.length - 1].inside.to, day.day.nextSunrise);
  for (let j = 1; j < table.length; j += 1) {
    assert.equal(table[j - 1].whole.to, table[j].whole.from);
    assert.match(table[j].member, /^rashi\./);
  }
  assert.equal(plain.lagnas.length, 0);
});

test('a day asked for its homa ahuti gives a graha to each stretch of its stars, and one not asked none', () => {
  // Muhurta Chintamani, Nakshatra-prakarana v. 35 (crux C751): the Moon's
  // star counted from the Sun's, in threes, from the Sun to Ketu.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const request = {
    date: date(Calendar.Gregorian, 2024, 6, 15),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const day = ctx.almanac.day({ ...request, homaAhuti: true });
  const plain = ctx.almanac.day(request);
  ctx.dispose();
  const shares = day.homaAhuti;
  assert.ok(shares.length >= day.nakshatra.length, `${shares.length}`);
  assert.equal(shares[0].inside.from, day.window.from);
  assert.equal(shares[shares.length - 1].inside.to, day.window.to);
  for (let j = 1; j < shares.length; j += 1) {
    assert.equal(shares[j - 1].whole.to, shares[j].whole.from);
  }
  for (const share of shares) assert.match(share.member, /^graha\./);
  assert.equal(plain.homaAhuti.length, 0);
});

test('fire follows each tithi with the vara, and Rahu walks the daylight from the east', () => {
  // Muhurta Chintamani, Nakshatra-prakarana v. 36: the tithi from Shukla
  // Pratipada as 1, one more, the vara from Sunday as 1, by four (C748);
  // Jyotirnibandha p. 337's eight directions from the east (C749).
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const week = ctx.almanac.of({
    from: date(Calendar.Gregorian, 2024, 6, 15),
    to: date(Calendar.Gregorian, 2024, 6, 21),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  });
  const idOf = (byId, key) => [...byId.entries()].find(([, k]) => k === key)[0];
  const place = { 1: 'agni_vasa.SVARGA', 2: 'agni_vasa.PATALA' };
  const walk = ['EAST', 'NORTHWEST', 'SOUTH', 'NORTHEAST', 'WEST', 'SOUTHEAST', 'NORTH', 'SOUTHWEST'].map((d) => `direction.${d}`);
  for (let i = 0; i < week.length; i += 1) {
    const day = week.at(i);
    assert.deepEqual(day.agniVasa.map((v) => v.whole), day.tithi.map((t) => t.whole));
    const vara = idOf(catalogue.VaraById, day.day.vara) + 1;
    day.tithi.forEach((tithi, k) => {
      const remainder = (idOf(catalogue.TithiById, tithi.member) + 1 + 1 + vara) % 4;
      assert.equal(day.agniVasa[k].member, place[remainder] ?? 'agni_vasa.PRITHVI');
    });
    assert.deepEqual(day.rahuVasa.map((span) => span.member), walk);
    assert.equal(day.rahuVasa[0].whole.from, day.day.sunrise);
    assert.ok(Math.abs(day.rahuVasa[7].whole.to - day.day.sunset) < 1e-9);
  }
  // Muhurta Chintamani, Shubhashubha-prakarana vv. 8-9 (C760): the dagdha,
  // visha and hutashana tithis by number in either paksha, Sunday first,
  // and the Yamaghanta nakshatra; each yoga runs as its limb does.
  const rows = [[12, 4, 12], [11, 6, 6], [5, 7, 7], [3, 2, 8], [6, 8, 9], [8, 9, 10], [9, 7, 11]];
  const yogas = ['DAGDHA', 'VISHA', 'HUTASHANA'].map((y) => `ashubha_yoga.${y}`);
  const stars = ['MAGHA', 'VISHAKHA', 'ARDRA', 'MULA', 'KRITTIKA', 'ROHINI', 'HASTA'].map((n) => `nakshatra.${n}`);
  let shunned = 0;
  for (let i = 0; i < week.length; i += 1) {
    const day = week.at(i);
    const vara = idOf(catalogue.VaraById, day.day.vara);
    const expected = [
      ...day.tithi.flatMap((tithi) => {
        const number = (idOf(catalogue.TithiById, tithi.member) % 15) + 1;
        return yogas.filter((_, k) => rows[vara][k] === number).map((yoga) => [yoga, tithi.whole.from]);
      }),
      ...day.nakshatra.filter((star) => star.member === stars[vara]).map((star) => ['ashubha_yoga.YAMAGHANTA', star.whole.from]),
    ].sort((a, b) => a[1] - b[1]);
    assert.deepEqual(day.ashubhaYogas.map((span) => [span.member, span.whole.from]), expected);
    shunned += expected.length;
  }
  assert.ok(shunned > 0, 'a week holds an inauspicious yoga');
  // Muhurta Chintamani, Shubhashubha-prakarana v. 45 (C820): Bhadra dwells
  // by the Moon's sign, Aries first, inside a Vishti; and the Surya
  // Panchanga's Shiva vasa, (2t + 5) mod 7 over the tithi t from 1 (C750).
  const loka = ['SVARGA', 'SVARGA', 'SVARGA', 'MARTYA', 'MARTYA', 'PATALA', 'PATALA', 'SVARGA', 'PATALA', 'PATALA', 'MARTYA', 'MARTYA'];
  const shiva = ['SHMASHANA', 'KAILASA', 'GAURI', 'VRISHABHA', 'SABHA', 'BHOJANA', 'KRIDA'];
  let dwelt = 0;
  for (let i = 0; i < week.length; i += 1) {
    const day = week.at(i);
    for (const span of day.bhadraVasa) {
      const vishti = day.karana.find((k) => k.member === 'karana.VISHTI' && k.whole.from <= span.whole.from && span.whole.to <= k.whole.to);
      assert.ok(vishti, 'Bhadra dwells only in a Vishti');
      const sign = day.moonSigns.find((s) => s.whole.from <= span.whole.from && span.whole.from < s.whole.to);
      assert.equal(span.member, `bhadra_vasa.${loka[idOf(catalogue.RashiById, sign.member)]}`);
      dwelt += 1;
    }
    assert.deepEqual(
      day.shivaVasa.map((span) => [span.member, span.whole.from]),
      day.tithi.map((tithi) => [`shiva_vasa.${shiva[(2 * (idOf(catalogue.TithiById, tithi.member) + 1) + 5) % 7]}`, tithi.whole.from]),
    );
    assert.ok(day.namedPanchaka.length <= (day.panchaka.length > 0 ? 1 : 0), 'a name only for a panchaka');
  }
  assert.ok(dwelt > 0, 'a week holds a Vishti');
  // The Sun entered Mithuna on 15 June 2024: one day of the week holds its
  // punya kala, inside that day's daylight (Dharmasindhu p. 2, C752).
  const held = [];
  for (let i = 0; i < week.length; i += 1) {
    const day = week.at(i);
    for (const kala of day.punyaKala) held.push([day, kala]);
  }
  assert.equal(held.length, 1);
  const [day, kala] = held[0];
  assert.equal(kala.member, 'rashi.GEMINI');
  assert.ok(kala.inside.from >= day.day.sunrise && kala.inside.to <= day.day.sunset);
  assert.ok(kala.inside.from < kala.inside.to);
  // Its maha punya kala lies inside the window (C2421).
  assert.equal(day.mahaPunyaKala.length, 1);
  const [maha] = day.mahaPunyaKala;
  assert.equal(maha.member, 'rashi.GEMINI');
  assert.ok(maha.inside.from >= kala.inside.from && maha.inside.to <= kala.inside.to);
  assert.ok(maha.inside.from < maha.inside.to);
  ctx.dispose();
});

test('a day marks its durmuhurtas and carries the shool, the chandra vasa and the chandrashtama', () => {
  // 15 to 21 June 2024 at Kathmandu, Saturday first. Muhurta Chintamani's
  // table (Vivaha Prakarana v. 52, crux C398) censures muhurtas by their
  // deities, so Tuesday's second is the night's seventh; Raman's numbers
  // his own daylight list, so his Tuesday's second is the daylight's 11th.
  const days = {
    from: date(Calendar.Gregorian, 2024, 6, 15),
    to: date(Calendar.Gregorian, 2024, 6, 21),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const of = (settings) => {
    const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', settings });
    const week = ctx.almanac.of(days);
    const read = Array.from({ length: week.length }, (_, i) => week.at(i));
    const censured = read.map((day) =>
      day.muhurtas.flatMap((muhurta, k) =>
        muhurta.durmuhurta ? [muhurta.daylight ? `D${k + 1}` : `N${k - 14}`] : [],
      ),
    );
    const omens = read.map((day) => ({
      moonSigns: day.moonSigns,
      nakshatra: day.nakshatra,
      shool: day.nakshatraShool,
      vasa: day.chandraVasa,
      ashtama: day.chandrashtama,
    }));
    ctx.dispose();
    return { censured, omens };
  };
  const texts = of(undefined);
  assert.deepEqual(texts.censured, [
    ['D1', 'D2'],
    ['D14'],
    ['D9', 'D12'],
    ['D4', 'N7'],
    ['D8'],
    ['D6', 'D12'],
    ['D4', 'D9'],
  ]);
  assert.deepEqual(of({ panchanga: { durmuhurta: 'RAMAN' } }).censured[3], ['D4', 'D11']);

  const signs = [...RashiById.entries()].sort(([a], [b]) => a - b).map(([, key]) => key).filter((key) => key !== 'rashi.UNKNOWN');
  let shools = 0;
  for (const day of texts.omens) {
    // The Moon's own signs, each read twice: for the direction she dwells
    // in, and as the eighth from the natal sign it is chandrashtama for.
    assert.equal(day.vasa.length, day.moonSigns.length);
    assert.equal(day.ashtama.length, day.moonSigns.length);
    day.moonSigns.forEach((sign, k) => {
      assert.deepEqual(day.vasa[k].whole, sign.whole);
      assert.deepEqual(day.ashtama[k].whole, sign.whole);
      assert.equal(signs[(signs.indexOf(day.ashtama[k].member) + 7) % 12], sign.member);
    });
    // A shool is a nakshatra's own run.
    for (const shool of day.shool) {
      assert.ok(day.nakshatra.some((star) => star.whole.from === shool.whole.from && star.whole.to === shool.whole.to));
      assert.ok(shool.member.startsWith('direction.'), shool.member);
      shools += 1;
    }
  }
  // Four nakshatras of twenty-seven block a direction, so a week of the
  // Moon's course passes one or two of them.
  assert.ok(shools >= 1 && shools <= 3, `${shools}`);
});

test('an almanac carries the eclipses it was asked for', () => {
  // September 2025 at Kathmandu: the total lunar eclipse of the 7th, seen
  // whole near midnight, and the partial solar eclipse of the 21st over
  // the South Pacific, which Nepal does not see.
  const days = {
    from: date(Calendar.Gregorian, 2025, 9, 1),
    to: date(Calendar.Gregorian, 2025, 9, 30),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const asked = (settings) => {
    const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', settings });
    const almanac = ctx.almanac.of({ ...days, eclipses: true });
    const plain = ctx.almanac.of(days);
    ctx.dispose();
    return { almanac, plain };
  };
  const { almanac, plain } = asked();
  assert.equal(plain.eclipses, null);
  const { value, provenance } = almanac.eclipses;
  assert.deepEqual(value.lunar.map((e) => e.eclipse.kind), ['lunar_eclipse_kind.TOTAL']);
  assert.deepEqual(value.solar.map((e) => e.eclipse.kind), ['solar_eclipse_kind.PARTIAL']);
  const [lunar] = value.lunar;
  assert.equal(lunar.eclipse.shadow, 'DANJON');
  assert.ok(lunar.eclipse.contacts.u2 < lunar.eclipse.greatest);
  assert.ok(lunar.here.greatest.altitudeDeg > 40);
  assert.deepEqual(lunar.here.seen, { from: lunar.here.p1.at, to: lunar.here.p4.at });
  assert.deepEqual(lunar.here.umbralSeen, { from: lunar.here.u1.at, to: lunar.here.u4.at });
  assert.ok(Object.isFrozen(lunar.here.seen), 'frozen to its leaves');
  // The sutak opens praharas before the umbra is seen and closes as it
  // ends (Dharmasindhu p. 28); the unseen solar eclipse has none.
  assert.ok(lunar.vedha.from < lunar.here.umbralSeen.from);
  assert.equal(lunar.vedha.to, lunar.here.umbralSeen.to);
  const [solar] = value.solar;
  assert.ok(solar.here === null || solar.here.seen === null);
  assert.equal(solar.vedha, null);
  assert.ok(provenance.appliedConventions.some((c) => c.knob === 'eclipse.window'));
  // Seen whole, the greatest eclipse is the largest phase seen; unseen,
  // nothing is, which is a state and not a zero.
  assert.equal(lunar.here.seenMaximum.why, 'MAXIMUM');
  assert.deepEqual(lunar.here.seenMaximum.moment, lunar.here.greatest);
  assert.equal(lunar.here.seenMaximum.umbralMagnitude, lunar.eclipse.umbralMagnitude);
  if (solar.here !== null) {
    assert.deepEqual(solar.here.seenMaximum, { why: 'NOT_SEEN', moment: null, magnitude: null, obscuration: null });
  }

  const chauvenet = asked({ panchanga: { eclipse_shadow: 'CHAUVENET' } }).almanac.eclipses;
  assert.equal(chauvenet.value.lunar[0].eclipse.shadow, 'CHAUVENET');
  assert.ok(chauvenet.value.lunar[0].eclipse.umbralMagnitude > lunar.eclipse.umbralMagnitude);
  assert.notEqual(chauvenet.provenance.settingsHash, provenance.settingsHash);
});

test('an eclipse below the horizon at its maximum answers the largest phase seen', () => {
  // October and November 2022 at Kathmandu: the partial solar eclipse of
  // 25 October is greatest 5.7° below the horizon, so the largest phase
  // seen is at sunset (SR-106); the total lunar eclipse of 8 November
  // rises in totality, so its largest phase seen is at moonrise.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const { value } = ctx.almanac.of({
    from: date(Calendar.Gregorian, 2022, 10, 20),
    to: date(Calendar.Gregorian, 2022, 11, 10),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    eclipses: true,
  }).eclipses;
  ctx.dispose();
  const [solar] = value.solar;
  assert.ok(solar.here.maximum.altitudeDeg < -5);
  assert.ok(Math.abs(solar.here.magnitude - 0.49) < 0.001);
  const set = solar.here.seenMaximum;
  assert.equal(set.why, 'SETTING');
  assert.equal(set.moment.at, solar.here.seen.to);
  assert.ok(Math.abs(set.magnitude - 0.376) < 0.002, `${set.magnitude}`);
  assert.ok(set.obscuration < solar.here.obscuration);
  const [lunar] = value.lunar;
  const rose = lunar.here.seenMaximum;
  assert.equal(rose.why, 'RISING');
  assert.equal(rose.moment.at, lunar.here.seen.from);
  assert.ok(rose.umbralMagnitude > 1 && rose.umbralMagnitude < lunar.eclipse.umbralMagnitude);
});

/**
 * Each day's Nepal Sambat date crosses beside the days
 * (`03-design/calendar-indian-lunisolar.md` §11): asked by name, one a
 * day, the year turning at Kachhala's first day, and said as the
 * committee's page header prints it straight from the answer.
 */
test('an almanac carries each day\'s band from Delta T when asked', () => {
  // SR-104: a limb's end takes on Delta T's whole uncertainty, a sunrise a
  // 365th of it; far beyond the IERS table the band is Huber's walk.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const on = (year) => ({
    from: date(Calendar.Gregorian, year, 6, 1),
    to: date(Calendar.Gregorian, year, 6, 1),
    place,
    utcOffsetSeconds: 20700,
  });
  assert.equal(ctx.almanac.of(on(2025)).at(0).uncertainty, null);
  const now = ctx.almanac.of({ ...on(2025), uncertainty: true }).at(0).uncertainty;
  assert.equal(now.band, 'MEASURED');
  assert.ok(Math.abs(now.deltaTSeconds - 69.2) < 0.2, String(now.deltaTSeconds));
  assert.ok(now.limbsSeconds < 0.01);
  const far = ctx.almanac.of({ ...on(2100), uncertainty: true }).at(0).uncertainty;
  assert.equal(far.band, 'HUBER_2000');
  assert.ok(far.limbsSeconds > 20, String(far.limbsSeconds));
  assert.ok(far.sunriseSeconds < far.limbsSeconds / 300);
  assert.ok(far.moonriseSeconds > far.sunriseSeconds && far.moonriseSeconds < far.limbsSeconds);
  ctx.dispose();
});

test('an almanac carries each day\'s Nepal Sambat date', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const days = {
    from: date(Calendar.Gregorian, 2025, 10, 20),
    to: date(Calendar.Gregorian, 2025, 10, 23),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  assert.equal(ctx.almanac.of(days).nepalSambat, null);
  const almanac = ctx.almanac.of({ ...days, nepalSambat: true });
  const { value, provenance } = almanac.nepalSambat;
  assert.equal(value.length, almanac.length);
  assert.deepEqual(
    value.map(({ year, month, paksha, day }) => [year, month, paksha, day]),
    [
      [1145, 12, 'paksha.KRISHNA', 14],
      [1145, 12, 'paksha.KRISHNA', 15],
      [1146, 1, 'paksha.SHUKLA', 1],
      [1146, 1, 'paksha.SHUKLA', 2],
    ],
  );
  assert.ok(Object.isFrozen(value[0]), 'frozen to its leaves');
  assert.equal(provenance.inputHash, almanac.provenance.inputHash);
  const said = ctx.intl.render('sdk.calendar.nepalSambatDate', value[2]);
  assert.deepEqual(said.warnings, []);
  assert.equal(said.text, 'ने.सं. ११४६ कछलाथ्व १');
  // Beside the days, as a flag with its step.
  assert.equal(ctx.almanac.of(days).sky, null);
  const { sky } = ctx.almanac.of({ ...days, sky: true, skyStepMinutes: 60 });
  assert.equal(sky.value.length, almanac.length);
  const [first] = sky.value;
  assert.equal(first.stepMinutes, 60);
  assert.equal(first.sun.state, 'CROSSES');
  const noon = first.sun.track.filter((point) => point.kind === 'TRANSIT');
  assert.equal(noon.length, 1);
  assert.ok(noon[0].altitudeDeg > 40 && noon[0].altitudeDeg < 70);
  assert.ok(first.moon.track.every((point) => point.moon.illuminatedFraction >= 0));
  assert.ok(first.sun.track.every((point) => point.moon === undefined));
  assert.throws(() => ctx.almanac.of({ ...days, skyStepMinutes: 60 }), /sky/);
  ctx.dispose();
});

/**
 * A day's season is its solar month's, and a month begins on the day
 * Nepal's calendar begins it (`03-design/ritu-measured.md`).
 */
test('a day\'s season turns on the first of its solar month', () => {
  const seasons = (settings) => {
    const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', settings });
    const days = ctx.almanac.of({
      from: date(Calendar.Gregorian, 2026, 3, 13),
      to: date(Calendar.Gregorian, 2026, 3, 16),
      place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
      utcOffsetSeconds: 20700,
    });
    const named = Array.from({ length: days.length }, (_, k) => days.at(k).ritu);
    ctx.dispose();
    return named;
  };
  // 15 March 2026 is 1 Chaitra 2082: Vasanta from that day.
  assert.deepEqual(seasons(), [catalogue.Ritu.Shishira, catalogue.Ritu.Shishira, catalogue.Ritu.Vasanta, catalogue.Ritu.Vasanta]);
  // Amanta Phalguna runs to the new moon of 19 March: Shishira.
  assert.deepEqual(seasons({ panchanga: { ritu: 'LUNAR' } }), Array(4).fill(catalogue.Ritu.Shishira));
});

/**
 * A limb's member naming two days or none, and its end in ghatis
 * (`03-design/nepal-day-measured.md`): Nepal's print, under the
 * committee's Surya Siddhanta.
 */
test('a span says which sunrises it held and when it ended in ghatis', () => {
  const ctx = new Context({ profile: 'nepali-committee', ephemeris: catalogue.Ephemeris.SuryaSiddhanta });
  const day = (y, m, d) => ctx.almanac.of({
    from: date(Calendar.Gregorian, y, m, d),
    to: date(Calendar.Gregorian, y, m, d),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  }).at(0);
  // 13 April 2025: Krishna Pratipada day and night, a vriddhi.
  const vriddhi = day(2025, 4, 13).tithi.filter((span) => span.sunrises === catalogue.Sunrises.Both);
  assert.deepEqual(vriddhi.map((span) => span.member), ['tithi.KRISHNA_PRATIPADA']);
  // 26 April 2025: Krishna Chaturdashi between the sunrises, a kshaya.
  const kshaya = day(2025, 4, 26).tithi;
  assert.deepEqual(kshaya.map((span) => span.sunrises), [
    catalogue.Sunrises.Opening, catalogue.Sunrises.Neither, catalogue.Sunrises.Next,
  ]);
  assert.equal(kshaya[1].member, 'tithi.KRISHNA_CHATURDASHI');
  // 25 September 2026: Chaturdashi ended at 22:16, sunrise 05:54, which
  // is past 40 ghatis; frozen, as every part of a day is.
  const ends = day(2026, 9, 25).tithi[0].ends;
  assert.ok(ends.ghati >= 40 && ends.ghati <= 41, `${ends.ghati}`);
  assert.ok(ends.pala < 60 && ends.vipala < 60);
  assert.ok(Object.isFrozen(ends));
  ctx.dispose();
});

/**
 * A day in sentences (`03-design/day-in-sentences.md`): English and Nepali
 * say the same day, Hindi says it as a draft, a locale not loaded is
 * refused on `locale`, and Tromso under the midnight sun says so.
 */
test('a day is said in sentences and a locale without templates is refused', () => {
  const ctx = new Context({ ephemeris: catalogue.Ephemeris.SuryaSiddhanta });
  const asked = {
    date: { year: 2026, month: 3, day: 18 },
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const en = ctx.almanac.sentences({ ...asked, locale: 'en-Latn' });
  assert.equal(en.sentences[0].text, 'The day is Wednesday.');
  assert.equal(en.draft, false);
  const ne = ctx.almanac.sentences({ ...asked, locale: 'ne-Deva-NP' });
  assert.equal(ne.sentences[0].text, 'यो दिन बुधबार हो।');
  assert.equal(ne.draft, false);
  assert.ok(Object.isFrozen(ne));
  const hi = ctx.almanac.sentences({ ...asked, locale: 'hi-Deva-IN' });
  assert.equal(hi.sentences[0].text, 'यह दिन बुधवार है।');
  assert.equal(hi.draft, false);
  assert.throws(
    () => ctx.almanac.sentences({ ...asked, locale: 'xx-Latn' }),
    (e) => e instanceof TeistroError && e.field === 'locale',
  );
  // The same day asked on Nepal's zone is the day on +05:45; both clocks
  // together are refused naming `zone`.
  const placed = { date: asked.date, place: asked.place };
  const zone = ianaZone('Asia/Kathmandu');
  assert.deepEqual(ctx.almanac.sentences({ ...placed, zone, locale: 'en-Latn' }), en);
  assert.throws(
    () => ctx.almanac.sentences({ ...asked, zone }),
    (e) => e instanceof TeistroError && e.field === 'sentences.zone',
  );
  ctx.dispose();
});

/**
 * The next occurrence (`03-design/next-occurrence.md`): Maghe sankranti
 * from 1 January 2026 in the first window, Vijaya Dashami within the
 * default limit, and a search too short refused on `limitDays`.
 */
/**
 * In 1983 the lunation from 14 January is Pausha and Magha both: Shivaratri
 * keeps its tithi in it and names the clause and the texts that placed it
 * (SR-93, `03-design/festival-malamasa.md`).
 */
test('a kshaya lunation keeps both months\' festivals and says why', () => {
  const ctx = new Context(nepalOfficial());
  try {
    const answer = ctx.almanac.of({
      from: date('calendar.GREGORIAN', 1983, 2, 9),
      to: date('calendar.GREGORIAN', 1983, 2, 13),
      place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
      utcOffsetSeconds: 20700,
      festivals: { rules: 'NEPAL_PANCHANGA' },
    }).festivals;
    const shivaratri = answer.observances.find((o) => o.rule === 'SHIVARATRI');
    assert.deepEqual([shivaratri.day.month, shivaratri.day.day], [2, 11]);
    assert.equal(shivaratri.malamasa.clause, 'KSHAYA_SECOND');
    assert.ok(shivaratri.malamasa.source.includes('Dharmasindhu'));
  } finally {
    ctx.dispose();
  }
});

test('the next sankranti and a pack\'s festival are found', () => {
  const ctx = new Context({ profile: 'nepali-committee', ephemeris: catalogue.Ephemeris.SuryaSiddhanta });
  const asked = {
    after: 2461042.0,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const sankranti = ctx.almanac.next({ ...asked, kind: 'SANKRANTI' });
  assert.deepEqual(sankranti.keys, ['MAKARA_SANKRANTI']);
  assert.deepEqual([sankranti.day.month, sankranti.day.day], [1, 15]);
  assert.deepEqual([sankranti.searchedDays, sankranti.limitDays], [32, 400]);
  assert.equal(sankranti.festivals.dated.length, 1);
  assert.ok(Object.isFrozen(sankranti));
  const dashami = ctx.almanac.next({ ...asked, rule: 'VIJAYA_DASHAMI', festivals: { rules: 'NEPAL_PANCHANGA' } });
  assert.deepEqual(dashami.keys, ['VIJAYA_DASHAMI']);
  assert.equal(dashami.festivals.observances[0].rule, 'VIJAYA_DASHAMI');
  assert.throws(
    () => ctx.almanac.next({ ...asked, rule: 'VIJAYA_DASHAMI', festivals: { rules: 'NEPAL_PANCHANGA' }, limitDays: 20 }),
    (e) => e instanceof TeistroError && e.field === 'limitDays',
  );
  ctx.dispose();
});

/**
 * A government's holidays on their days (`03-design/nepal-gazette-holidays.md`
 * §7): BS 2083's Dashain as its notice prints it, Asoj 31 to Kartik 6, and
 * BS 2085's Tihar, which no notice lists, parted by the leap Kartik.
 */
test('a festival answer carries the holidays it was asked for', () => {
  const ctx = new Context({ profile: 'nepali-committee', ephemeris: catalogue.Ephemeris.SuryaSiddhanta });
  const break_ = (year, group, asked) =>
    ctx.almanac
      .festivals({
        from: date(Calendar.BikramSambat, year, 7, 1),
        to: date(Calendar.BikramSambat, year, 7, 1),
        place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
        utcOffsetSeconds: 20700,
        festivals: { rules: 'NEPAL_PANCHANGA', ...asked },
      })
      .holidays.filter((kept) => kept.holiday.group === group);
  const days = (kept) => kept.runs.map((r) => [r.first.month, r.first.day, r.last.month, r.last.day]);
  const [dashain] = break_(2083, 'DASHAIN', { holidays: 'NEPAL_GAZETTE' });
  assert.deepEqual([dashain.basis, dashain.follows, dashain.parted], ['PUBLISHED', undefined, false]);
  assert.deepEqual(days(dashain), [[6, 31, 7, 6]]);
  assert.equal(dashain.holiday.scope, catalogue.HolidayScope.National);
  assert.deepEqual([dashain.holiday.first.calendar, dashain.holiday.first.day], [Calendar.BikramSambat, 31]);
  assert.deepEqual(dashain.holiday.changes, []);
  const [tihar] = break_(2085, 'TIHAR', { holidays: 'NEPAL_GAZETTE' });
  assert.deepEqual([tihar.basis, tihar.follows, tihar.parted], ['EXPECTED', 2083, true]);
  assert.deepEqual(days(tihar), [[7, 1, 7, 1], [8, 2, 8, 4]]);
  assert.equal(tihar.holiday.first, undefined);
  assert.deepEqual(break_(2083, 'DASHAIN', {}), []);
  ctx.dispose();
});

/**
 * Festival groups (`03-design/festival-groups.md`, SR-125): BS 2083's
 * Tihar, 7 to 11 November 2026, is whole however short the range, its
 * Kartik 23 the cows' worship (C2301), and `almanac.next` finds Dashain's
 * span, 19 October a gap between the Mahashtami and the Mahanavami.
 */
test('a festival group spans its members and marks a gap day', () => {
  const ctx = new Context({ profile: 'nepali-committee', ephemeris: catalogue.Ephemeris.SuryaSiddhanta });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const festivals = ctx.almanac.festivals({
    from: date(Calendar.Gregorian, 2026, 11, 9),
    to: date(Calendar.Gregorian, 2026, 11, 9),
    place,
    utcOffsetSeconds: 20700,
    festivals: { rules: 'NEPAL_PANCHANGA' },
  });
  const [tihar] = festivals.groups;
  assert.equal(tihar.group, 'TIHAR');
  assert.equal(tihar.main, 'LAKSHMI_PUJA');
  assert.deepEqual(
    tihar.days.map((d) => `${d.day.day}:${d.gap ? '-' : d.members.join('+')}`),
    [
      '7:KAG_TIHAR',
      '8:LAKSHMI_PUJA+KUKUR_TIHAR+NARAK_CHATURDASHI+SUKHRATRI',
      '9:GAI_PUJA',
      '10:GORU_PUJA+GOVARDHAN_PUJA+MHA_PUJA+HALI_TIHAR',
      '11:YAMA_DWITIYA+KIJA_PUJA',
    ],
  );
  assert.deepEqual([tihar.first.day, tihar.last.day], [7, 11]);
  assert.ok(tihar.members.every((m) => m.day !== null));
  const dashain = ctx.almanac.next({
    after: 2461041.76,
    place,
    utcOffsetSeconds: 20700,
    group: 'DASHAIN',
    festivals: { rules: 'NEPAL_PANCHANGA' },
  });
  assert.deepEqual([dashain.day.month, dashain.day.day], [10, 11]);
  assert.deepEqual([dashain.group.last.month, dashain.group.last.day], [10, 25]);
  const gap = dashain.group.days[8];
  assert.deepEqual([gap.day.day, gap.gap], [19, true], 'the 8th holds two sunrises');
  assert.equal(dashain.keys.length, 8);
  assert.throws(
    () => ctx.almanac.next({ after: 2461041.76, place, utcOffsetSeconds: 20700, group: 'HOLI', festivals: { rules: 'NEPAL_PANCHANGA' } }),
    (e) => e instanceof TeistroError && e.field === 'group',
  );
  ctx.dispose();
});

/**
 * Anniversaries over a span of years (`03-design/anniversary-span.md`): a
 * barkhi and an event, each year's day naming the rule that chose it, and
 * a span too long refused on `years`.
 */
test('anniversaries over a span name the rule of each day', () => {
  const ctx = new Context({ profile: 'nepali-committee', ephemeris: catalogue.Ephemeris.SuryaSiddhanta });
  const origin = { by: 'LUNAR', month: 'KARTIKA', tithi: 'SHUKLA_DASHAMI' };
  const asked = {
    fromYear: 2026,
    years: 2,
    latitudeDeg: 27.7172,
    longitudeDeg: 85.324,
    altitudeM: 1400,
    utcOffsetSeconds: 20700,
    anniversaries: [{ key: 'BARKHI', origin }, { key: 'WEDDING', origin, kind: 'EVENT' }],
  };
  const span = ctx.almanac.anniversaries(asked);
  assert.equal(span.anniversaries.length, 4);
  assert.ok(Object.isFrozen(span));
  const barkhi = span.anniversaries.find((day) => day.key === 'BARKHI');
  assert.equal(barkhi.kind, 'EKODDISHTA');
  assert.equal(barkhi.observance.day.year, 2026);
  assert.equal(barkhi.dayRule.at.window, 'DAY_MUHURTA');
  assert.ok(['ORDINARY', 'KSHAYA', 'VRIDDHI'].includes(barkhi.dayRule.tithi));
  assert.match(barkhi.dayRule.source, /Dharmasindhu/);
  const wedding = span.anniversaries.find((day) => day.key === 'WEDDING');
  assert.equal(wedding.dayRule.at.window, 'SUNRISE');
  assert.match(wedding.dayRule.source, /convention/);
  assert.ok(span.provenance.appliedConventions.some((c) => c.knob === 'anniversary.event'));
  assert.throws(
    () => ctx.almanac.anniversaries({ ...asked, years: 101 }),
    (e) => e instanceof TeistroError && e.field === 'anniversaries.years',
  );
  ctx.dispose();
});

/**
 * `festivals.observer` (`03-design/festival-traditions.md`, SR-116): of
 * Dharmasindhu's three Ekadashi observers, each observer keeps its own fast
 * and no other, on the day the default answer gives it, by the setting
 * alone; the Gaudiya, with no Gaudiya reading asked, keeps the Vaishnava's;
 * an observer no tradition is refused by its field. Asked of the test
 * provider, so the wasm build's sky answers alike.
 */
test('the festivals observer keeps one tradition\'s ekadashi', () => {
  const fasts = (observer) => {
    const ctx = context(observer ? { settings: { festivals: { observer } } } : {});
    const answer = ctx.almanac.festivals({
      from: date(Calendar.Gregorian, 2026, 10, 15),
      to: date(Calendar.Gregorian, 2026, 11, 10),
      place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
      utcOffsetSeconds: 20700,
      festivals: { rules: 'DHARMASINDHU' },
    });
    ctx.dispose();
    return answer.ekadashis.map((f) => `${f.rule} ${f.day.month}-${f.day.day}`);
  };
  const every = fasts();
  const of = (rule) => every.filter((fast) => fast.startsWith(`${rule} `));
  assert.equal(of('EKADASHI_SMARTA').length + of('EKADASHI_VAISHNAVA').length + of('EKADASHI_SMARTA_RENUNCIANT').length, every.length);
  assert.ok(of('EKADASHI_SMARTA').length > 0);
  assert.deepEqual(fasts('SMARTA'), of('EKADASHI_SMARTA'));
  assert.deepEqual(fasts('SMARTA_RENUNCIANT'), of('EKADASHI_SMARTA_RENUNCIANT'));
  assert.deepEqual(fasts('VAISHNAVA'), of('EKADASHI_VAISHNAVA'));
  assert.deepEqual(fasts('GAUDIYA'), of('EKADASHI_VAISHNAVA'));
  assert.deepEqual(fasts('EVERY'), every);
  assert.throws(
    () => context({ settings: { festivals: { observer: 'SHAIVA' } } }),
    (e) => e instanceof TeistroError && e.field === 'settings.festivals.observer',
  );
});

/**
 * A rule's days year by year (`03-design/rule-years.md`): Pausha's bright
 * Ekadashi falls twice in 2025 and on no day of 2026, each year listing
 * what its dates hold, and a span too long refused on `years`.
 */
test('a rule\'s days are answered year by year', () => {
  const ctx = new Context({ profile: 'nepali-committee', ephemeris: catalogue.Ephemeris.SuryaSiddhanta });
  const asked = {
    fromYear: 2025,
    years: 2,
    latitudeDeg: 27.7172,
    longitudeDeg: 85.324,
    altitudeM: 1400,
    utcOffsetSeconds: 20700,
    rule: 'PAUSHA_PUTRADA_EKADASHI',
    festivals: { rules: 'NEPAL_PANCHANGA' },
  };
  const span = ctx.almanac.occurrences(asked);
  assert.ok(Object.isFrozen(span));
  assert.deepEqual(span.keys, ['PAUSHA_PUTRADA_EKADASHI']);
  assert.deepEqual(span.years.map((y) => y.year), [2025, 2026]);
  assert.deepEqual(
    span.years[0].days.map((d) => [d.day.month, d.day.day, d.keys.join()]),
    [[1, 10, 'PAUSHA_PUTRADA_EKADASHI'], [12, 30, 'PAUSHA_PUTRADA_EKADASHI']],
  );
  assert.deepEqual(span.years[1].days, []);
  assert.equal(span.years[0].first.calendar, 'calendar.GREGORIAN');
  assert.equal(span.years[0].festivals.ekadashis.length + span.years[0].festivals.observances.length, 2);
  assert.ok(span.provenance.appliedConventions.some((c) => c.knob === 'festival.years'));
  assert.throws(
    () => ctx.almanac.occurrences({ ...asked, years: 51 }),
    (e) => e instanceof TeistroError && e.field === 'occurrences.years',
  );
  ctx.dispose();
});

/**
 * Festival rules cross beside the days they fall on
 * (`03-design/festival-rules.md` §7): frozen, their dates in this layer's
 * shape, the days the almanac's own, a shipped rule replaced by its key,
 * a day counted from another rule's, and a refusal named by the item and
 * field that was wrong.
 */
test('an almanac carries the festivals it was asked for', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const days = {
    from: date(Calendar.Gregorian, 2026, 10, 15),
    to: date(Calendar.Gregorian, 2026, 11, 10),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const plain = ctx.almanac.of(days);
  assert.equal(plain.festivals, null);

  const almanac = ctx.almanac.of({ ...days, festivals: { rules: 'DHARMASINDHU' } });
  const answer = almanac.festivals;
  // Without the days: founded as only what the rules read, and the same
  // answer to the bit, stamp and all; the blob holds no day.
  assert.deepEqual(ctx.almanac.festivals({ ...days, festivals: { rules: 'DHARMASINDHU' } }), answer);
  const bare = ctx.almanac.of({ ...days, festivals: { rules: 'DHARMASINDHU' }, days: false });
  assert.equal(bare.length, 0);
  assert.ok(answer.observances.every((o) => o.marginSeconds >= 0));
  assert.ok(answer.ekadashis.length > 0);
  assert.ok(answer.ekadashis.every((f) => f.marginSeconds > 0));
  // Each fast's parana: the day after it, as a date, and a window kept.
  for (const fast of answer.ekadashis) {
    assert.equal(fast.parana.kept.at.window, 'PART');
    assert.ok(fast.parana.kept.span.from < fast.parana.kept.span.to);
    assert.equal(typeof fast.parana.day.day, 'number');
  }
  // A vrata's parana (§8.7): Shivaratri 2026, inside the 14th within three
  // yamas, then at its end.
  const night = ctx.almanac.festivals({
    ...days,
    from: date(Calendar.Gregorian, 2026, 2, 10),
    to: date(Calendar.Gregorian, 2026, 2, 20),
    festivals: { rules: 'DHARMASINDHU' },
  });
  const shivaratri = night.observances.find((o) => o.rule === 'SHIVARATRI');
  const [within, atEnd] = shivaratri.parana;
  assert.deepEqual([within.reading.kind, within.reading.yamas], ['WITHIN', 3]);
  assert.equal(within.day.day, shivaratri.day.day + 1);
  assert.ok(within.from < within.to);
  assert.deepEqual([within.fromBy, atEnd.reading.kind, atEnd.to], ['SUNRISE', 'TITHI_END', undefined]);
  // The parana's nakshatra bar (C700): Kathmandu, 7 July 2025, the meal
  // held past Anuradha's first quarter, which ends at 05:36.
  const kinds = { eleventh: 'EARLIER', twelfth: 'EARLIER', both: 'LATER', neither: 'EARLIER' };
  const smarta = {
    key: 'EKADASHI_SMARTA',
    source: '',
    vedha: 'SUNRISE',
    table: { pure: kinds, pierced: { ...kinds, twelfth: 'LATER' } },
    parana: {
      at: [{ window: 'PART', part: 'PRATAH' }],
      hariVasara: true,
      bars: [{ tithi: 'tithi.SHUKLA_EKADASHI', month: 'masa.ASHADHA', nakshatra: 'nakshatra.ANURADHA', portion: { parts: 4, which: 1 } }],
    },
  };
  const july = ctx.almanac.festivals({
    ...days,
    from: date(Calendar.Gregorian, 2025, 7, 1),
    to: date(Calendar.Gregorian, 2025, 7, 10),
    festivals: { rules: [smarta] },
  });
  const shayani = july.ekadashis[0].parana;
  assert.deepEqual(shayani.barred.bar, smarta.parana.bars[0]);
  assert.equal(shayani.barred.setAside, false);
  assert.deepEqual([shayani.kept.fromBy, shayani.kept.span.from], ['NAKSHATRA', shayani.barred.span.to]);
  // An anniversary kept by the tithi (`03-design/shraddha.md`): a parvana of
  // Bhadrapada's dark 1st falls on 2 September 2020.
  const sora = ctx.almanac.festivals({
    ...days,
    from: date(Calendar.Gregorian, 2020, 8, 25),
    to: date(Calendar.Gregorian, 2020, 9, 20),
    festivals: {
      rules: [{ key: 'PRATIPADA', origin: { by: 'LUNAR', month: 'BHADRAPADA', tithi: 'KRISHNA_PRATIPADA' }, kind: 'PARVANA' }],
    },
  });
  assert.equal(sora.anniversaries.length, 1);
  const [pratipada] = sora.anniversaries;
  assert.deepEqual([pratipada.key, pratipada.kind, pratipada.monthBy, pratipada.origin.tithi], ['PRATIPADA', 'PARVANA', 'NIJA', 'tithi.KRISHNA_PRATIPADA']);
  assert.deepEqual(pratipada.origin.candidates, []);
  assert.equal(pratipada.count, undefined);
  assert.deepEqual([pratipada.observance.day.month, pratipada.observance.day.day], [9, 2]);
  assert.deepEqual(july.anniversaries, []);
  assert.throws(() => ctx.almanac.festivals(days), /festivals: expected a festivals request/);
  assert.deepEqual(
    answer.observances.map((o) => o.rule),
    ['MAHA_NAVAMI', 'VIJAYA_DASHAMI', 'DEVI_VISARJAN', 'SANKASHTA_CHATURTHI', 'KARAKA_CHATURTHI', 'LAKSHMI_PUJA', 'BALI_PRATIPADA'],
  );
  assert.ok(Object.isFrozen(answer.observances[0].extents[0].window), 'frozen to its leaves');
  const [, dashami] = answer.observances;
  assert.equal(dashami.day.calendar, 'calendar.GREGORIAN');
  assert.equal(dashami.day.month, 10);
  assert.equal(dashami.extents[0].day.calendar, 'calendar.GREGORIAN');
  assert.ok(['GUARD', 'OTHERWISE'].includes(dashami.decidedBy.by));
  assert.deepEqual(answer.unjudged, []);
  // Two Ekadashis in the range, each under the pack's three observers.
  const observers = ['EKADASHI_VAISHNAVA', 'EKADASHI_SMARTA', 'EKADASHI_SMARTA_RENUNCIANT'];
  assert.deepEqual(
    answer.ekadashis.map((fast) => fast.rule),
    [...observers, ...observers],
  );
  const [fast] = answer.ekadashis;
  assert.equal(fast.tithi, 'tithi.SHUKLA_EKADASHI');
  assert.equal(fast.month, 'masa.ASHWINA');
  assert.equal(fast.days[0].calendar, 'calendar.GREGORIAN');
  assert.equal(fast.day.calendar, 'calendar.GREGORIAN');
  assert.ok(['EARLIER', 'LATER'].includes(fast.choice));
  assert.ok(Object.isFrozen(fast.days[1]), 'frozen to its leaves');
  for (let k = 0; k < plain.length; k += 1) {
    assert.equal(almanac.at(k).provenance.contentHash, plain.at(k).provenance.contentHash);
  }
  const knobs = answer.provenance.appliedConventions.map((c) => c.knob);
  assert.ok(knobs.includes('festival.days'), knobs.join());

  // Lakshmi puja moved to whichever day holds its tithi at sunrise: a
  // rule of the consumer's own, replacing the shipped one by its key.
  const sunrise = {
    key: 'LAKSHMI_PUJA',
    source: 'the tithi at sunrise',
    month: 'masa.ASHWINA',
    tithi: 'tithi.AMAVASYA',
    at: { window: 'SUNRISE' },
    decide: [],
    otherwise: 'LATER',
  };
  const moved = ctx.almanac.of({ ...days, festivals: { rules: ['DHARMASINDHU', sunrise] } }).festivals;
  assert.equal(moved.observances.length, 7);
  assert.equal(moved.observances.find((o) => o.rule === 'LAKSHMI_PUJA')?.decidedBy.by, 'OTHERWISE');
  assert.notEqual(moved.provenance.inputHash, answer.provenance.inputHash);

  // Nepal's pack, and a day of the consumer's own counted two days from
  // Lakshmi puja's: it names the rule it counts from and the count.
  const following = { key: 'TWO_AFTER', source: 'mine', after: 'LAKSHMI_PUJA', days: 2 };
  const counted = ctx.almanac.of({ ...days, festivals: { rules: ['NEPAL', following] } }).festivals;
  const lakshmi = counted.observances.find((o) => o.rule === 'LAKSHMI_PUJA');
  const two = counted.observances.find((o) => o.rule === 'TWO_AFTER');
  assert.deepEqual(two.decidedBy, { by: 'AFTER', rule: 'LAKSHMI_PUJA', days: 2 });
  assert.equal(two.day.day, lakshmi.day.day + 2);
  assert.deepEqual(two.tithi, lakshmi.tithi);

  // Every observance says its month; Nepal's monthly full-moon fast is
  // judged at the instant of sunset, and a consumer's own rule kept every
  // month leaves its month out.
  assert.equal(dashami.month, 'masa.ASHWINA');
  assert.equal(dashami.adhika, false);
  const vrata = counted.observances.find((o) => o.rule === 'PURNIMA_VRATA');
  assert.equal(vrata.month, 'masa.ASHWINA');
  assert.equal(vrata.extents[0].window.from, vrata.extents[0].window.to, 'an instant');
  const everyMonth = {
    key: 'EVERY_FULL_MOON',
    source: 'mine',
    tithi: 'tithi.PURNIMA',
    inAdhika: true,
    at: { window: 'SUNSET' },
    decide: [],
    otherwise: 'LATER',
  };
  const mine = ctx.almanac.of({ ...days, festivals: { rules: [everyMonth] } }).festivals;
  assert.deepEqual(
    mine.observances.map((o) => [o.rule, o.month]),
    [['EVERY_FULL_MOON', 'masa.ASHWINA']],
  );

  // A rule kept on a nakshatra in a paksha, every month: Hasta in the dark
  // half falls once in the range, its occurrence the nakshatra's own.
  const hasta = { ...everyMonth, key: 'DARK_HASTA', nakshatra: 'nakshatra.HASTA', paksha: 'paksha.KRISHNA' };
  delete hasta.tithi;
  const kept = ctx.almanac.of({ ...days, festivals: { rules: [hasta] } }).festivals;
  assert.deepEqual(
    kept.observances.map((o) => [o.rule, o.month]),
    [['DARK_HASTA', 'masa.ASHWINA']],
  );

  for (const [festivals, field] of [
    [{ rules: 'DHARMA' }, 'festivals.rules'],
    [{ rules: ['DHARMASINDHU', { ...sunrise, key: '' }] }, 'festivals.rules[1].key'],
    [{ rules: [{ ...sunrise, at: { window: 'DUSK' } }] }, 'festivals.rules[0].at.window'],
    [{ rules: [{ ...sunrise, nakshatra: 'nakshatra.HASTA', paksha: 'paksha.SHUKLA' }] }, 'festivals.rules[0]'],
    [{ rules: [{ ...sunrise, at: { window: 'NIGHT_MUHURTA', muhurta: 16 } }] }, 'festivals.rules[0].at.muhurta'],
    [{ rules: [{ ...sunrise, at: { window: 'DAY_MUHURTA', from: 7, to: 6 } }] }, 'festivals.rules[0].at.to'],
    [{ rules: ['DHARMASINDHU', { key: 'MINE', source: '', vedha: 'DUSK', table: {} }] }, 'festivals.rules[1].vedha'],
    [{ rules: ['DHARMASINDHU', { key: 'MINE', source: '', after: 'HOLIKA', days: 16 }] }, 'festivals.rules[1].days'],
    [{ rules: ['DHARMASINDHU', { key: 'MINE', source: '', after: 'NOBODY', days: 1 }] }, 'festivals.following[0].after'],
  ]) {
    assert.throws(
      () => ctx.almanac.of({ ...days, festivals }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.throws(() => ctx.almanac.of({ ...days, festivals: 'DHARMASINDHU' }), TypeError);
  ctx.dispose();
});

test('a signed pack answers its set or is refused by name', () => {
  // The vector the Rust suite pins (crates/sdk/tests/signed_pack.rs).
  const pack = new TextEncoder().encode(
    '{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2083","version":3,' +
      '"entries":[{"action":"SET","rule":"GHATASTHAPANA","day":{"calendar":"GREGORIAN","year":2026,' +
      '"month":10,"day":11},"source":"p. 41"}]}',
  );
  const hex = (text) => Uint8Array.from(text.match(/../gu).map((pair) => Number.parseInt(pair, 16)));
  const key = hex('ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c');
  const signature = hex(
    'cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e213' +
      '32fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e',
  );
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const set = ctx.almanac.publishedFromSigned(pack, signature, key, 3);
  assert.deepEqual([set.id, set.version, set.entries[0].rule], ['np-2083', 3, 'GHATASTHAPANA']);
  const tampered = pack.slice();
  tampered[tampered.length - 20] ^= 1;
  for (const [args, field] of [
    [[tampered, signature, key, 0], 'signature'],
    [[pack, signature, key, 4], 'version'],
    [[pack, signature, key.slice(0, 31), 0], 'key'],
  ]) {
    assert.throws(
      () => ctx.almanac.publishedFromSigned(...args),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

/**
 * `almanac.publishedReasons` (`03-design/published-overrides.md` §4): the
 * committee's day published over the modern sky is the committee's sky,
 * and a day no change gives is the publisher's own, every change tried
 * listed.
 */
test('a published day is explained by the change that gives it', () => {
  const modern = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const committee = new Context({ profile: 'nepali-committee', ephemeris: 'SURYA_SIDDHANTA' });
  const days = {
    from: date(Calendar.Gregorian, 2027, 9, 1),
    to: date(Calendar.Gregorian, 2027, 11, 30),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const fixed = (on) => modern.calendar.fixedOf(on);
  const ours = modern.almanac.festivals({ ...days, festivals: { rules: 'NEPAL' } });
  const theirs = committee.almanac.festivals({ ...days, festivals: { rules: 'NEPAL' } });
  const [observance, committees] = ours.observances
    .flatMap((o) => theirs.observances.map((t) => [o, t]))
    .find(([o, t]) => o.rule === t.rule && fixed(o.day) !== fixed(t.day) && Math.abs(fixed(o.day) - fixed(t.day)) <= 3);
  const published = (on) => ({
    rules: 'NEPAL',
    published: [
      {
        format: 'teistro.published/1',
        publisher: 'a patro printed in Nepal',
        id: 'np',
        version: 1,
        entries: [
          {
            action: 'SET',
            rule: observance.rule,
            source: 'p. 1',
            day: { calendar: 'GREGORIAN', year: on.year, month: on.month, day: on.day },
          },
        ],
      },
    ],
  });
  const found = modern.almanac.publishedReasons({ ...days, festivals: published(committees.day), sky: committee });
  assert.equal(found.reasons.length, 1);
  const [reason] = found.reasons;
  assert.deepEqual(
    [reason.rule, fixed(reason.day), fixed(reason.computed)],
    [observance.rule, fixed(committees.day), fixed(observance.day)],
  );
  assert.deepEqual([reason.reason.by, reason.reason.profile], ['SKY', 'nepali-committee']);

  const far = modern.calendar.dateOf(Calendar.Gregorian, fixed(observance.day) + 5);
  const delhi = { name: 'Delhi', place: { latitude: 28.6139, longitude: 77.209, altitude: 216 }, utcOffsetSeconds: 19800 };
  const [own] = modern.almanac.publishedReasons({ ...days, festivals: published(far), places: [delhi] }).reasons;
  assert.equal(own.reason.by, 'PUBLISHER');
  assert.deepEqual(own.tried[0].change, { by: 'PLACE', name: 'Delhi' });
  assert.ok(own.tried.every((t) => !t.reproduces));
  assert.throws(() => modern.almanac.publishedReasons({ ...days, festivals: published(far), sky: {} }), TypeError);
  modern.dispose();
  committee.dispose();
});

test('a festival day carries its elected sait', () => {
  // The NEPAL pack elects Ghatasthapana's in 2025 at the committee's
  // printed 09:13, a Pisces navamsa in a Libra lagna (`festival-sait.md`).
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const day = date(Calendar.Gregorian, 2025, 9, 22);
  const answer = ctx.almanac.festivals({
    from: day,
    to: day,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    festivals: { rules: 'NEPAL' },
  });
  const { sait } = answer.observances.find((o) => o.rule === 'NAVARATRA_ARAMBHA');
  const chosen = sait.candidates[sait.chosen];
  assert.deepEqual([chosen.lagna, chosen.navamsa, chosen.whole, sait.window], ['rashi.LIBRA', 'rashi.PISCES', true, 0]);
  const minutes = ((sait.at + 0.5 + 5.75 / 24) % 1) * 1440;
  assert.ok(Math.abs(minutes - (9 * 60 + 13)) < 2, `${minutes}`);
  assert.ok(answer.observances.filter((o) => o.rule !== 'NAVARATRA_ARAMBHA').every((o) => o.sait === undefined));

  // A request's own sait replaces the pack's for its rule: Abhijit alone,
  // the earliest whole dual navamsa there.
  const abhijit = ctx.almanac.festivals({
    from: day,
    to: day,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    festivals: {
      rules: [
        'NEPAL',
        {
          rule: 'NAVARATRA_ARAMBHA',
          source: 'mine',
          windows: [{ within: { window: 'DAY_MUHURTA', from: 8, to: 8 } }],
          rising: { of: 'NAVAMSA', modalities: ['modality.DWISWABHAVA'], freeOf: ['graha.SUN'] },
          choose: 'EARLIEST',
        },
      ],
    },
  }).observances.find((o) => o.rule === 'NAVARATRA_ARAMBHA').sait;
  assert.equal(abhijit.window, 0);
  assert.ok(abhijit.at > sait.at, 'midday, after the forenoon navamsa');
});

test('a published set lays its days over the rules', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const days = {
    from: date(Calendar.Gregorian, 2025, 9, 26),
    to: date(Calendar.Gregorian, 2025, 10, 6),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const plain = ctx.almanac.festivals({ ...days, festivals: { rules: 'DHARMASINDHU' } });
  assert.deepEqual([plain.added, plain.unplaced, plain.applied], [[], [], []]);
  assert.ok(plain.observances.every((o) => o.published === undefined));
  const navami = plain.observances.find((o) => o.rule === 'MAHA_NAVAMI');
  const visarjana = plain.observances.find((o) => o.rule === 'DEVI_VISARJAN');
  const on = (of, by = 0) => ({ calendar: 'GREGORIAN', year: of.year, month: of.month, day: of.day + by });
  const set = {
    format: 'teistro.published/1',
    publisher: 'a patro printed in Nepal',
    id: 'np-2082',
    version: 2,
    entries: [
      { action: 'SET', rule: 'MAHA_NAVAMI', day: on(navami.day, 1), source: 'p. 1' },
      { action: 'WITHDRAW', rule: 'DEVI_VISARJAN', day: on(visarjana.day), source: 'p. 2' },
      { action: 'ADD', key: 'MINE', day: on(navami.day), names: { 'en-Latn': 'Mine' }, source: 'p. 3' },
      { action: 'SET', rule: 'HOLIKA', day: on(navami.day, 2), source: 'p. 4' },
    ],
  };
  const answer = ctx.almanac.festivals({ ...days, festivals: { rules: 'DHARMASINDHU', published: [set] } });
  const moved = answer.observances.find((o) => o.rule === 'MAHA_NAVAMI');
  assert.deepEqual(moved.published, {
    status: 'PUBLISHED',
    publisher: 'a patro printed in Nepal',
    set: 'np-2082',
    version: 2,
    source: 'p. 1',
    computed: navami.day,
  });
  assert.equal(moved.day.day, navami.day.day + 1);
  assert.equal(moved.parana, undefined);
  const withdrawn = answer.observances.find((o) => o.rule === 'DEVI_VISARJAN');
  assert.deepEqual([withdrawn.published.status, withdrawn.day], ['WITHDRAWN', visarjana.day]);
  assert.equal(answer.added.length, 1);
  assert.deepEqual([answer.added[0].key, answer.added[0].day, answer.added[0].names], ['MINE', navami.day, { 'en-Latn': 'Mine' }]);
  assert.deepEqual(
    answer.unplaced.map((u) => [u.set, u.entry, u.rule]),
    [['np-2082', 3, 'HOLIKA']],
  );
  assert.deepEqual(
    answer.applied.map((a) => [a.id, a.version, a.hash.length]),
    [['np-2082', 2, 64]],
  );
  assert.notEqual(answer.provenance.inputHash, plain.provenance.inputHash);
  const stray = { ...set, entries: [{ ...set.entries[0], rule: 'NO_SUCH_RULE' }] };
  assert.throws(
    () => ctx.almanac.festivals({ ...days, festivals: { rules: 'DHARMASINDHU', published: [stray] } }),
    (error) => error instanceof TeistroError && error.field === 'festivals.published[0].entries[0].rule',
  );
  ctx.dispose();
});

test('a chart carries its dasha phala, and the Shadbala its rays', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const chart = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, dashaPhala: true, shadbala: true });
  assert.equal(ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).dashaPhala, null);
  const { grahas } = chart.dashaPhala;
  assert.equal(grahas.length, 9);
  assert.equal(grahas[8].graha, 'graha.KETU');
  for (const g of grahas) {
    assert.equal(g.subhankas.length, 7);
    g.subhankas.forEach((points, k) => assert.ok(points >= 0 && points <= (k === 0 ? 60 : 30), `${g.graha} ${k}`));
    assert.ok(Math.abs(g.subhanka + g.asubhanka - 240) < 1e-9, g.graha);
    assert.match(g.nature, /^nature\./);
    assert.ok(['COMMENCEMENT', 'MIDDLE', 'END'].includes(g.phase), g.graha);
    assert.equal(typeof g.favourable, 'boolean');
  }
  for (const g of chart.shadbala.grahas) {
    assert.ok(g.subhaRashmi >= 1 && g.subhaRashmi <= 7, g.graha);
    assert.ok(Math.abs(g.subhaRashmi + g.ashubhaRashmi - 8) < 1e-9, g.graha);
  }
  ctx.dispose();
});

/**
 * Every graha's state carries its Sayanadi: the nine grahas a state and a
 * sub-state under each of the five ankas, the outer planets none.
 */
test('a graha\'s state carries its Sayanadi and a sub-state for every anka', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const { states } = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, state: true });
  const nine = ['SUN', 'MOON', 'MARS', 'MERCURY', 'JUPITER', 'VENUS', 'SATURN', 'RAHU', 'KETU'].map((g) => `graha.${g}`);
  for (const state of states) {
    if (!nine.includes(state.graha)) {
      assert.equal(state.sayanadi, null, state.graha);
      continue;
    }
    assert.match(state.sayanadi.avastha, /^avastha_sayanadi\./, state.graha);
    assert.equal(state.sayanadi.cheshtas.length, 5, state.graha);
    for (const cheshta of state.sayanadi.cheshtas) {
      assert.match(cheshta, /^avastha_cheshta\./, state.graha);
    }
  }
  assert.ok(states.some((s) => s.sayanadi !== null));
  ctx.dispose();
});

/**
 * The three states the verses define cross as booleans, and as `null`
 * where the verses give the body no answer: Ketu and the outer planets
 * have no marana karaka sthana, the outer planets no pushkara.
 */
test('a graha\'s state carries its pushkara and marana karaka sthana answers', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const { states } = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, state: true });
  const named = ['SUN', 'MOON', 'MARS', 'MERCURY', 'JUPITER', 'VENUS', 'SATURN', 'RAHU'].map((g) => `graha.${g}`);
  for (const state of states) {
    const classical = named.includes(state.graha) || state.graha === 'graha.KETU';
    assert.equal(state.pushkaraNavamsha === null, !classical, state.graha);
    assert.equal(state.pushkaraBhaga === null, !classical, state.graha);
    assert.equal(state.maranaKarakaSthana === null, !named.includes(state.graha), state.graha);
  }
  assert.equal(states.filter((s) => s.maranaKarakaSthana !== null).length, 8);
  ctx.dispose();
});

/**
 * A chart's Vaiseshikamsa crosses whole: each scheme's count within its
 * vargas, a name for every count from two; `null` unless asked.
 */
test('a chart carries its Vaiseshikamsa, each scheme\'s count and name', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const chart = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, vaiseshikamsa: true });
  assert.equal(ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).vaiseshikamsa, null);
  const { grahas } = chart.vaiseshikamsa;
  assert.equal(grahas.length, 7);
  for (const g of grahas) {
    for (const [scheme, vargas] of [['shadvarga', 6], ['saptavarga', 7], ['dashavarga', 10], ['shodashavarga', 16]]) {
      const { goodVargas, name } = g[scheme];
      assert.ok(goodVargas <= vargas, `${g.graha} ${scheme}`);
      assert.equal(name === null, goodVargas < 2, `${g.graha} ${scheme}`);
    }
  }
  ctx.dispose();
});

/**
 * A chart's Vimshopaka crosses whole: every graha's four scores out of 20
 * under the default reading, the text's, whose least in any varga is 5;
 * `null` unless asked.
 */
/**
 * A chart names the ayanamsha it was read under. The blob carried it and no
 * layer read it, so a reader could see an offset and not whose; and a
 * tropical chart has none, which is not an ayanamsha of nought.
 */
test('a chart names its ayanamsha, and a tropical one has none', () => {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const sidereal = context();
  const chart = sidereal.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 });
  assert.equal(chart.ayanamsha, 'ayanamsha.LAHIRI');
  assert.equal(chart.ayanamshaCustom, false);
  assert.notEqual(chart.ayanamshaOffsetDeg, 0);
  sidereal.dispose();
  const tropical = context({ settings: { frame: { zodiac: 'TROPICAL' } } });
  const western = tropical.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 });
  assert.equal(western.ayanamsha, null);
  assert.equal(western.ayanamshaCustom, false);
  tropical.dispose();
});

/**
 * A custom ayanamsha a settings document names (SR-112): Spica held at 180°
 * founds the chart where True Chitra does, and the chart says the zodiac is
 * the settings' own; a value carried by a named precession is accepted too.
 */
test('a custom ayanamsha held by a star is the catalogued member it restates', () => {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  // Each chart read while its context is open.
  const at = (ayanamsha) => {
    const ctx = context({ settings: { frame: { ayanamsha } } });
    const chart = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 });
    const read = {
      ayanamsha: chart.ayanamsha,
      ayanamshaCustom: chart.ayanamshaCustom,
      ayanamshaOffsetDeg: chart.ayanamshaOffsetDeg,
    };
    ctx.dispose();
    return read;
  };
  const held = at({ kind: 'ANCHORED', star: 'SPICA', longitude_deg: 180 });
  const member = at({ kind: 'CATALOGUED', id: 'TRUE_CHITRA' });
  assert.equal(held.ayanamsha, null);
  assert.equal(held.ayanamshaCustom, true);
  assert.ok(Math.abs(held.ayanamshaOffsetDeg - member.ayanamshaOffsetDeg) < 1e-9);
  const precessed = at({
    kind: 'PRECESSED', epoch_jd_tt: 2435553.5, value_deg: 23.245560954594648, basis: 'MEAN', precession: 'IAU_2006',
  });
  const lahiri = at({ kind: 'CATALOGUED', id: 'LAHIRI' });
  assert.equal(precessed.ayanamshaCustom, true);
  assert.ok(Math.abs(precessed.ayanamshaOffsetDeg - lahiri.ayanamshaOffsetDeg) * 3600 < 0.01);
});

/**
 * A chart's day and an almanac's are one record, and its date is the one
 * `calendar.convert` takes. Before, a chart's day named its weekday and
 * handed back every other id as a number, under the blob's own names.
 */
test('a chart\'s day is the almanac\'s, and its date is one calendar.convert takes', () => {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const ctx = context();
  const day = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).day;
  assert.deepEqual(ctx.almanac.day({ date: day.date, place, utcOffsetSeconds: 20700 }).day, day);
  assert.deepEqual(
    [day.date.calendar, day.date.era, day.date.year, day.date.month, day.date.day],
    ['calendar.BIKRAM_SAMBAT', 'era.VIKRAMA', 2056, 9, 17],
  );
  const gregorian = ctx.calendar.convert(day.date, Calendar.Gregorian);
  assert.deepEqual([gregorian.year, gregorian.month, gregorian.day], [2000, 1, 1]);
  // India's independence in the Indian national calendar: Shravana 24, 1869.
  const independence = { ...gregorian, year: 1947, eraYear: 1947, month: 8, day: 15 };
  const saka = ctx.calendar.convert(independence, Calendar.IndianNational);
  assert.deepEqual([saka.era, saka.year, saka.month, saka.day], ['era.SHAKA', 1869, 5, 24]);
  // Ekushey in the Bangladeshi calendar: 21 February 2025 is 8 Falgun 1431.
  const ekushey = ctx.calendar.convert({ ...gregorian, year: 2025, eraYear: 2025, month: 2, day: 21 }, Calendar.Bangladeshi);
  assert.deepEqual([ekushey.era, ekushey.year, ekushey.month, ekushey.day], ['era.BENGALI', 1431, 11, 8]);
  // 1 Chingam, Kollam 1201, in the Malayalam solar calendar: 17 August 2025.
  const chingam = ctx.calendar.convert({ ...gregorian, year: 2025, eraYear: 2025, month: 8, day: 17 }, Calendar.MalayalamSolar);
  assert.deepEqual([chingam.era, chingam.year, chingam.month, chingam.day], ['era.KOLLAM', 1201, 1, 1]);
  // 18 October 2021 opens Aippasi in the vakya almanacs and is its second day in the drik calendar.
  const aippasi = { ...gregorian, year: 2021, eraYear: 2021, month: 10, day: 18 };
  const vakya = ctx.calendar.convert(aippasi, Calendar.TamilVakya);
  assert.deepEqual([vakya.calendar, vakya.era, vakya.year, vakya.month, vakya.day], ['calendar.TAMIL_VAKYA', 'era.SHAKA', 1943, 7, 1]);
  const drik = ctx.calendar.convert(aippasi, Calendar.TamilSolar);
  assert.deepEqual([drik.year, drik.month, drik.day], [1943, 7, 2]);
  // 15 April 2025 opened Bhaskarabda 1432 in the Assamese calendar, 1 Bohag.
  const bohag = ctx.calendar.convert({ ...gregorian, year: 2025, eraYear: 2025, month: 4, day: 15 }, Calendar.AssamSolar);
  assert.deepEqual([bohag.calendar, bohag.era, bohag.year, bohag.month, bohag.day], ['calendar.ASSAM_SOLAR', 'era.BHASKARABDA', 1432, 1, 1]);
  // And the tabular Hijri calendar's: 1 Ramadan 1446 is 1 March 2025.
  const ramadan = ctx.calendar.convert({ ...gregorian, year: 2025, eraYear: 2025, month: 3, day: 1 }, Calendar.HijriTabular);
  assert.deepEqual([ramadan.era, ramadan.year, ramadan.month, ramadan.day], ['era.HIJRI', 1446, 9, 1]);
  // The Tibetan year 2000 began with a leap month 1, on 6 February.
  const losar = ctx.calendar.convert(date(Calendar.Gregorian, 2000, 2, 6), Calendar.TibetanPhugpa);
  assert.deepEqual([losar.year, losar.month, losar.day, losar.leap], [2000, 1, 1, Leap.Month]);
  const back = ctx.calendar.convert(date(Calendar.TibetanPhugpa, 2000, 1, 1, Leap.Month), Calendar.Gregorian);
  assert.deepEqual([back.year, back.month, back.day, back.leap ?? null], [2000, 2, 6, null]);
  assert.throws(() => ctx.calendar.convert(date(Calendar.Gregorian, 2000, 2, 6, Leap.Month), Calendar.Julian), TeistroError);
  assert.equal(day.vara, 'vara.SHANIVARA');
  assert.ok(day.sunrise < day.sunset && day.sunset < 2451545 && 2451545 < day.nextSunrise);
  assert.equal(day.polar, null);
  assert.equal(day.convention, 'CENTRE_REFRACTION');
  assert.equal(day.customAltitudeDeg, null);
  ctx.dispose();

  // A custom altitude is a number and no named convention.
  const custom = context({ settings: { day: { sunrise: { kind: 'CUSTOM', altitude_deg: -0.5 } } } });
  const own = custom.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).day;
  assert.deepEqual([own.convention, own.customAltitudeDeg, own.air], [null, -0.5, null]);
  custom.dispose();

  // An air named for a refracted convention: what was left out comes back
  // resolved at the place, 856 hPa at 1400 m, and the thinner air lifts
  // the Sun less, so it clears the horizon later than under the fixed 34′.
  const refracted = (sunrise) => {
    const each = context({ settings: { day: { sunrise } } });
    const got = each.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).day;
    each.dispose();
    return got;
  };
  const almanac = refracted({ kind: 'NAMED', which: 'UPPER_LIMB_REFRACTION' });
  const standard = refracted({ kind: 'ATMOSPHERIC', which: 'UPPER_LIMB_REFRACTION', air: {} });
  assert.equal(almanac.air, null);
  assert.equal(standard.convention, 'UPPER_LIMB_REFRACTION');
  assert.ok(Math.abs(standard.air.pressureHpa - 855.99) < 0.01, `${standard.air.pressureHpa}`);
  assert.equal(standard.air.temperatureC, 15);
  const later = (standard.sunrise - almanac.sunrise) * 86400;
  assert.ok(later > 20 && later < 35, `${later} s`);
  const weather = refracted({
    kind: 'ATMOSPHERIC',
    which: 'LOWER_LIMB_REFRACTION',
    air: { pressure_hpa: 870, temperature_c: -4.5 },
  });
  assert.deepEqual(weather.air, { pressureHpa: 870, temperatureC: -4.5 });
  // An air for a convention that does not refract is refused, by name.
  assert.throws(
    () => refracted({ kind: 'ATMOSPHERIC', which: 'CENTRE_NO_REFRACTION', air: {} }),
    /does not refract/,
  );

  // Tromsø at midsummer: the Sun does not set. Civil midnight holds the
  // instant and says so, and so does the nearest event's synthesised day,
  // each date its own (C1900).
  const tromso = { latitude: 69.65, longitude: 18.96, altitude: 0 };
  const midsummer = { instant: 2451716.5, place: tromso, utcOffsetSeconds: 7200 };
  const civil = context({ settings: { day: { polar_day_policy: 'CIVIL_MIDNIGHT' } } });
  assert.deepEqual(civil.chart.found(midsummer).day.polar, { kind: 'DAY', policy: 'CIVIL_MIDNIGHT' });
  civil.dispose();
  const nearest = context({ settings: { day: { polar_day_policy: 'NEAREST_EVENT' } } });
  assert.deepEqual(nearest.chart.found(midsummer).day.polar, { kind: 'DAY', policy: 'NEAREST_EVENT' });
  nearest.dispose();
});

test('a chart carries its Vimshopaka, each graha\'s four scores', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const chart = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, vimshopaka: true });
  assert.equal(ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).vimshopaka, null);
  const { scoring, grahas } = chart.vimshopaka;
  assert.equal(scoring, 'BPHS');
  assert.deepEqual(
    grahas.map((g) => g.graha),
    ['SUN', 'MOON', 'MARS', 'MERCURY', 'JUPITER', 'VENUS', 'SATURN'].map((key) => `graha.${key}`),
  );
  for (const g of grahas) {
    for (const score of [g.shadvarga, g.saptavarga, g.dashavarga, g.shodashavarga]) {
      assert.ok(score >= 5 && score <= 20, `${g.graha}: ${score}`);
    }
  }
  ctx.dispose();
});

/**
 * A chart's Shadbala crosses whole: every graha's six strengths under the
 * default reading, the chapter's, whose natural strengths are 28 sevenths of
 * a rupa and whose totals are their components'; `null` unless asked.
 */
test('a chart carries its Shadbala, each graha\'s six strengths', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const chart = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, shadbala: true });
  assert.equal(ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).shadbala, null);
  const { grahas } = chart.shadbala;
  assert.equal(grahas.length, 7);
  const sum = (values) => values.reduce((a, b) => a + b, 0);
  assert.ok(Math.abs(sum(grahas.map((g) => g.naisargika)) - 240) < 1e-9);
  for (const g of grahas) {
    const six = sum(Object.values(g.sthana)) + g.dig + sum(Object.values(g.kaala)) + g.cheshta + g.naisargika + g.drik;
    assert.ok(Math.abs(six - g.virupas) < 1e-9, g.graha);
    assert.equal(g.strong, g.rupas >= g.requiredRupas);
  }
  ctx.dispose();
});

/**
 * A chart's Bhava bala crosses whole: every bhava's components under the
 * default reading, the verses', whose totals are their parts'; `null` unless
 * asked.
 */
test('a chart carries its Bhava bala, each bhava\'s strength', () => {
  const ctx = context();
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const chart = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, bhavaBala: true });
  assert.equal(ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 }).bhavaBala, null);
  const { bhavas } = chart.bhavaBala;
  assert.deepEqual(bhavas.map((b) => b.bhava), [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]);
  for (const b of bhavas) {
    assert.ok(Math.abs(b.adhipati + b.dig + b.drishti + b.special - b.virupas) < 1e-9, `${b.bhava}`);
    assert.ok(b.dig >= 0 && b.dig <= 60);
  }
  ctx.dispose();
});

/**
 * A chart's dashas cross whole: the balance, the periods to the settings'
 * depth with their paths, and the chain at an instant read off them.
 */
test('a chart carries its dashas, their periods, and the chain at an instant', () => {
  const ctx = context();
  const chart = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    dashas: [DashaSystem.Vimshottari, DashaSystem.Chara],
  });
  assert.equal(ctx.chart.found({ instant: 2451545, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0 }).dashas.length, 0);
  const [dasha, chara] = chart.dashas;
  assert.equal(dasha.system, DashaSystem.Vimshottari);
  assert.equal(dasha.balance.method, 'SPATIAL');
  assert.ok(dasha.balance.remaining > 0 && dasha.balance.remaining <= 1);
  assert.equal(dasha.moonSpan, null);
  assert.equal(dasha.depth, 3);
  assert.equal(dasha.periods.length, 9 + 81 + 729);
  const [first, second] = dasha.periods;
  assert.deepEqual([first.path, first.level, first.from], ['0', 1, 2451545]);
  assert.equal(first.lord, dasha.firstLord);
  assert.deepEqual([second.path, second.level, second.lord], ['0/0', 2, dasha.firstLord]);
  assert.equal(dasha.periods.at(-1).path, '8/8/8');
  assert.equal(first.sign, null, 'a nakshatra-seeded period is its lord\'s');

  // A sign-based dasha: no seed, no balance, twelve signs each divided in
  // twelve from its own sign.
  assert.equal(chara.system, DashaSystem.Chara);
  assert.deepEqual([chara.seed, chara.balance], [null, null]);
  assert.equal(chara.periods.length, 12 + 144 + 1728);
  const [maha, own] = chara.periods;
  assert.deepEqual([maha.path, own.path, own.sign, maha.from], ['0', '0/0', maha.sign, 2451545]);
  assert.ok(typeof maha.sign === 'string' && maha.sign.startsWith('rashi.'));
  assert.equal(chara.firstLord, maha.lord);
  const mahadashas = chara.periods.filter((period) => period.level === 1);
  assert.equal(new Set(mahadashas.map((period) => period.sign)).size, 12, 'every sign once');
  assert.equal(chara.at(2451545 + 5000).length, 3);

  const chain = dasha.at(2451545 + 5000);
  assert.equal(chain.length, 3);
  assert.ok(chain.every((period) => period.from <= 2451545 + 5000 && 2451545 + 5000 < period.to));
  assert.equal(chain[2].path.split('/').length, 3);
  assert.deepEqual(dasha.at(2451544), [], 'before birth');

  assert.throws(
    () =>
      ctx.chart.found({
        instant: 2451545,
        place: { latitude: 0, longitude: 0 },
        utcOffsetSeconds: 0,
        dashas: [DashaSystem.Vimshottari, DashaSystem.Panchaswara],
      }),
    (error) => error instanceof TeistroError && error.field === 'dashas[1]',
  );
  ctx.dispose();
});

/**
 * A prashna crosses whole: the chart of the question's moment read with its
 * Shadbala asked for on the caller's behalf, every catalogue key in full,
 * the links in a year's shape, and a bad house refused by its record's name
 * (`03-design/prashna.md`).
 */
test('a chart carries its prashna', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2447995.4895833335;
  assert.equal(ctx.chart.found({ instant, ...at }).prashna, null);

  const plain = ctx.chart.found({ instant, ...at, prashna: {} }).prashna;
  assert.equal(plain.links, null, 'no house, no links');
  assert.equal(plain.score, null, 'no points unless asked');
  assert.equal(plain.rules.mook, 'SHATPANCHASHIKA');
  assert.ok(['SUCCEEDS', 'WITH_DIFFICULTY', 'FAILS'].includes(plain.verdict.outcome));
  assert.ok(Object.isFrozen(plain.verdict.clauses), 'frozen to its leaves');

  const read = ctx.chart.found({
    instant,
    ...at,
    prashna: { question: { house: 7, number: 14 }, rules: { score: 'BASELINE', mook: 'BASELINE', graded: 'PARASHARI' } },
  }).prashna;
  // Keys in full, as every other accessor gives them.
  assert.ok(read.timing.graha.startsWith('graha.'));
  assert.ok(read.mook.graha.startsWith('graha.'));
  assert.ok(read.verdict.clauses.every((clause) => clause.graha === null || clause.graha.startsWith('graha.')));
  assert.equal(read.numberSign, 'rashi.TAURUS');
  assert.equal(read.links.house, 7);
  assert.ok(read.links.sign.startsWith('rashi.') && read.links.lagnesha.startsWith('graha.'));
  assert.deepEqual(Object.keys(read.links.between).sort(), ['apartDeg', 'drishti', 'faster', 'orbDeg', 'slower', 'yoga']);
  assert.equal(typeof read.links.holds('ITHASALA'), 'boolean');
  assert.ok(['YES', 'NO', 'UNCERTAIN'].includes(read.score.answer));
  assert.equal(
    read.score.factors.reduce((sum, factor) => sum + factor.points, 0),
    read.score.points,
    'the points are the factors added',
  );

  assert.equal(plain.link, null);
  assert.ok(['PROMISED', 'FAILS', 'PAST', 'FAILS_OR_PAST', 'UNREAD'].includes(read.link.meaning));
  assert.ok(read.triKala.lagnesha.startsWith('graha.'));
  assert.ok([...read.triKala.past, ...read.triKala.present, ...read.triKala.future].every((g) => g.startsWith('graha.')));
  assert.equal(plain.graded, null);
  assert.equal(read.graded.rule, 'PARASHARI');
  assert.ok(read.graded.grades.every((g) => ['PARIPURNA', 'PADA', 'ARDHA', 'PADONA', 'TRIBHAGONA', 'PURNA'].includes(g)));
  assert.ok([...read.graded.onLagna, ...read.graded.onLagnesha, ...read.graded.ill].every((g) => g.startsWith('graha.')));
  assert.deepEqual(read.rules.offices, { order: 'GLOSS', drekkana: 'TAJIKA', enemy: 'TAJIKA', hudda: 'NILAKANTHI' });
  assert.throws(
    () => ctx.chart.found({ instant, ...at, prashna: { question: { house: 7, tense: 'SOON' } } }),
    (error) => error.field === 'prashna.question.tense',
  );
  assert.throws(
    () => ctx.chart.found({ instant, ...at, prashna: { question: { house: 13 } } }),
    (error) => error.field === 'prashna.question.house',
  );
  ctx.dispose();
});

/**
 * Lal Kitab crosses whole: grahas as full keys, the cycle from the
 * book's general start unless asked, the year and its annual teva only
 * when asked, and a bad year refused by its record's name
 * (`03-design/lalkitab.md`).
 */
test('the finders: an election ranked, an observance paired, a day for many', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const official = new Context(nepalOfficial());
  const place = { latitudeDeg: 27.7172, longitudeDeg: 85.324, altitudeM: 1400, utcOffsetSeconds: 20700 };
  try {
    const elected = ctx.almanac.elect({
      first: { year: 2026, month: 11, day: 25 }, last: { year: 2026, month: 11, day: 27 },
      ...place, muhurta: { rules: 'RAMAN_MARRIAGE', most: 3 },
    });
    assert.ok(Object.isFrozen(elected.value.windows), 'frozen');
    assert.equal(typeof elected.provenance.inputHash, 'string');
    elected.value.windows.forEach((w, at) => assert.equal(w.rank, at + 1));
    assert.throws(
      () => ctx.almanac.elect({ first: { year: 2026, month: 11, day: 25 }, ...place, latitudeDeg: 97, muhurta: { rules: 'RAMAN_MARRIAGE' } }),
      (error) => error instanceof TeistroError && error.field === 'elect.latitudeDeg',
    );

    const traditions = [
      { name: 'modern', festivals: { rules: 'DHARMASINDHU' }, rule: 'EKADASHI_SMARTA' },
      { name: 'official', festivals: { rules: 'DHARMASINDHU' }, rule: 'EKADASHI_SMARTA', reckoning: 'OTHER' },
    ];
    const asked = { first: { year: 2025, month: 10, day: 25 }, last: { year: 2025, month: 11, day: 10 }, ...place, traditions };
    const found = ctx.almanac.observance(asked, official);
    assert.deepEqual(found.value.traditions.map((t) => t.reckoning), ['THIS', 'OTHER']);
    assert.ok(found.value.occurrences.length > 0, 'an Ekadashi in the range');
    assert.equal(found.value.parted, found.value.occurrences.filter((o) => !o.agree).length);
    for (const parted of found.value.occurrences.filter((o) => !o.agree)) {
      assert.ok(['SKY', 'PUBLISHED'].includes(parted.reason), 'one rule parts on its sky');
    }
    assert.throws(
      () => ctx.almanac.observance(asked),
      (error) => error instanceof TeistroError && error.field === 'observance.traditions[1].reckoning',
    );

    const digest = ctx.almanac.people({
      day: { year: 2026, month: 11, day: 1 }, ...place,
      people: [{ name: 'Asha', instant: 2447000.25, ...place }],
    });
    const [asha] = digest.value.people;
    assert.equal(asha.name, 'Asha');
    assert.equal(asha.dasha.length, 3);
    assert.equal(asha.transits.length, 9);
    assert.ok(digest.value.sunrise < digest.value.nextSunrise, 'a day runs sunrise to sunrise');
  } finally {
    official.dispose();
    ctx.dispose();
  }
});

/**
 * Two reckonings of November 2025 at Kathmandu: the committee's over the
 * Surya Siddhanta and the modern one. Each tithi difference names both
 * members and the instant they meet under each sky, on opposite sides of
 * its sunrise; Haribodhini Ekadashi is fasted on the 1st by the text and
 * the 2nd by the modern sky (`03-design/setup-disagreements.md`).
 */
test('two reckonings say where they disagree and why', () => {
  const official = new Context(nepalOfficial());
  const modern = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  try {
    const month = {
      from: date('calendar.GREGORIAN', 2025, 11, 1),
      to: date('calendar.GREGORIAN', 2025, 11, 30),
      place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
      utcOffsetSeconds: 20700,
      festivals: { rules: 'NEPAL' },
    };
    const { days, festivals } = official.almanac.disagreements(modern, month);
    assert.equal(days.compared, 30);
    assert.equal(days.otherProfile, 'nepali-drik');
    assert.equal(days.otherSettingsHash, modern.settingsHash);
    assert.deepEqual(
      days.days.filter((d) => d.tithi !== null).map((d) => d.date.day),
      [1, 2, 9, 10, 11],
    );
    const [first] = days.days;
    assert.equal(first.date.calendar, 'calendar.GREGORIAN');
    assert.equal(first.tithi.official.member, 'tithi.SHUKLA_EKADASHI');
    assert.equal(first.tithi.other.member, 'tithi.SHUKLA_DASHAMI');
    assert.ok(first.tithi.official.change.minutesFromSunrise < 0, 'the text ran ahead');
    assert.ok(first.tithi.other.change.minutesFromSunrise > 0, 'the modern sky follows');
    assert.equal(typeof days.provenance.inputHash, 'string');
    // Every row says why, from the closed set, and the minutes it turned on.
    const reasons = ['MONTH_DECISION', 'LIMB_AT_SUNRISE', 'SUNRISE', 'MODEL', 'RULE'];
    assert.ok(reasons.includes(first.tithi.reason), first.tithi.reason);
    assert.ok(Number.isFinite(first.tithi.marginMinutes));
    assert.deepEqual(days.months, [], 'BS 2082 decides no month apart');
    const haribodhini = festivals.ekadashis.find((fast) => fast.tithi === 'tithi.SHUKLA_EKADASHI');
    assert.deepEqual([haribodhini.official.day.day, haribodhini.other.day.day], [1, 2]);
    assert.equal(haribodhini.reason, first.tithi.reason, "the 1st's tithi row is the fast's reason");
    assert.equal(haribodhini.marginMinutes, first.tithi.marginMinutes);
    const label = official.intl.render('sdk.settings.reason.limbAtSunrise.label', {}).text;
    assert.ok(label.length > 0 && !label.includes('sdk.'), label);
    assert.ok(Object.isFrozen(haribodhini.official), 'frozen to its leaves');

    const lean = official.almanac.disagreements(modern, { ...month, days: false });
    assert.equal(lean.days, null);
    assert.deepEqual(lean.festivals.ekadashis, festivals.ekadashis);
    assert.throws(
      () => official.almanac.disagreements(modern, { ...month, days: false, festivals: undefined }),
      (error) => error.field === 'disagreements.days',
    );
    assert.throws(() => official.almanac.disagreements({}, month), TypeError);
    const gone = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
    gone.dispose();
    assert.throws(() => official.almanac.disagreements(gone, month), /compared with was disposed/u);
  } finally {
    official.dispose();
  }
});

/**
 * Two births twelve hours apart under one setting, and one birth under two
 * (`03-design/chart-disagreements.md`): half a day turns the lagna half
 * the circle and moves the Moon by a pada at least, and one context
 * compared with itself disagrees on nothing.
 */
test('two charts say where they disagree', () => {
  const classical = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'parashari-classical', locale: 'en-Latn' });
  const kp = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'kp-default', locale: 'en-Latn' });
  try {
    const birth = {
      instant: 2447000.25,
      place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
      utcOffsetSeconds: 20700,
    };
    const twins = classical.chart.disagreements(classical, {
      first: birth,
      second: { ...birth, instant: 2447000.75 },
    });
    assert.notEqual(twins.lagna, null, 'half a day turns the lagna');
    assert.notEqual(twins.lagna.first.sign, twins.lagna.second.sign);
    assert.ok(twins.lagna.first.degreesInSign >= 0 && twins.lagna.first.degreesInSign < 30);
    assert.notEqual(twins.nakshatra, null, 'the Moon moves a pada at least');
    assert.ok(twins.compared >= 12, `compared ${twins.compared}`);
    assert.equal(twins.otherSettingsHash, classical.settingsHash);
    assert.equal(typeof twins.provenance.inputHash, 'string');
    assert.ok(Object.isFrozen(twins.lagna.first), 'frozen to its leaves');

    const same = classical.chart.disagreements(classical, { first: birth });
    assert.deepEqual([same.lagna, same.grahas, same.nakshatra, same.dashas, same.yogas], [null, [], null, [], []]);
    const settings = classical.chart.disagreements(kp, { first: birth, at: 2461000.5 });
    assert.equal(settings.otherProfile, 'kp-default');
    assert.equal(settings.at, 2461000.5);

    assert.throws(() => classical.chart.disagreements({}, { first: birth }), TypeError);
    assert.throws(() => classical.chart.disagreements(kp, { first: { ...birth, instant: 'noon' } }), TypeError);
    assert.throws(
      () => classical.chart.disagreements(kp, { first: { ...birth, utcOffsetSeconds: 999999 } }),
      (error) => error.field?.startsWith('disagreements.first'),
    );
  } finally {
    classical.dispose();
    kp.dispose();
  }
});

/**
 * A sankalpa at 08:00 on 15 January 2026 in Kathmandu, the morning after
 * Makara sankranti: Siddharthi's year, Magha (purnimanta) and Shishira at
 * sunrise, Krishna Dwadashi in Jyeshtha at the rite, the Sun in Capricorn
 * and Jupiter in Gemini; at 04:00 it is still the 14th's, and the
 * tropical ayana turned at the solstice (`03-design/sankalpa.md`).
 */
test('a guna total is graded into bands and said in words', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const said = ctx.matching.band({ total: 28, shipped: 'NEPALI_ALMANAC', locale: 'en-Latn' });
  assert.ok(Object.isFrozen(said), 'frozen');
  assert.deepEqual(
    [said.band, said.bands, said.words, said.text],
    ['GOOD', 'NEPALI_ALMANAC', 'a good match', '28 of 36 gunas: a good match'],
  );
  // Muhurta Martanda's floor is the default: above 18, and no band above it.
  assert.equal(ctx.matching.band({ total: 28, locale: 'en-Latn' }).band, 'FIT');
  // The almanacs join a dushkuta match at 18 and a satkuta one above 16.
  assert.equal(ctx.matching.band({ total: 17, dushkuta: true, shipped: 'NEPALI_ALMANAC' }).band, 'UNFIT');
  assert.equal(ctx.matching.band({ total: 17, shipped: 'NEPALI_ALMANAC' }).band, 'MIDDLING');
  assert.equal(
    ctx.matching.band({ total: 28, shipped: 'NEPALI_ALMANAC', locale: 'ne-Deva-NP' }).text,
    '३६ मध्ये २८ गुण: उत्तम',
  );
  const own = ctx.matching.band({
    total: 22,
    bands: { name: 'MINE', source: 'a consumer', rows: [{ band: 'UNFIT', from: 0 }, { band: 'EXCELLENT', from: 22 }] },
  });
  assert.deepEqual([own.band, own.bands, own.row], ['EXCELLENT', 'MINE', 1]);
  for (const [request, field] of [
    [{ total: 37 }, 'band.total'],
    [{ total: 20, shipped: 'LAHIRI' }, 'band.shipped'],
    [{ total: 20, bands: { name: 'X', source: '', rows: [{ band: 'FIT', from: 18 }] } }, 'band.bands.rows[0]'],
    [{ total: 20, locale: 'xx-Latn' }, 'band.locale'],
  ]) {
    assert.throws(
      () => ctx.matching.band(request),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

test('a sankalpa is said in words by its tradition\'s template', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const asked = {
    at: 2461055.59375,
    latitudeDeg: 27.7172,
    longitudeDeg: 85.324,
    altitudeM: 1400,
    utcOffsetSeconds: 20700,
    slots: { performer: 'हरिनाथशर्मा', gotra: 'कौण्डिन्य', purpose: 'वाग्मतीस्नानम्', river: 'वाग्मती', kshetra: 'पाशुपत' },
  };
  const { value, provenance } = ctx.almanac.sankalpaWords({ ...asked, locale: 'sa-Deva' });
  assert.equal(typeof provenance.inputHash, 'string', 'the request is sealed');
  assert.equal(value.tradition, 'sdk.sankalpa.himavatkhande');
  assert.equal(value.locale, 'sa-Deva');
  assert.ok(value.text.startsWith('हरिः ॐ तत्सत्'), value.text);
  for (const piece of [
    'वाग्मतीनद्याः समीपे पाशुपतक्षेत्रे पुण्यभूमौ',
    '२०८२ वैक्रमाब्दे',
    'गुरुवासरान्वितायां',
    'कौण्डिन्यगोत्रोत्पन्नः हरिनाथशर्मा अहं वाग्मतीस्नानम् करिष्ये ।',
  ]) {
    assert.ok(value.text.includes(piece), piece);
  }
  assert.equal(value.params.vara.$entity, 'vara.GURUVARA');
  // The same slots, said in IAST.
  assert.ok(ctx.almanac.sankalpaWords({ ...asked, locale: 'en-Latn' }).value.text.startsWith('hariḥ oṃ tatsat'));
  for (const [request, field] of [
    [{ ...asked, slots: { ...asked.slots, gotra: ' ' } }, 'sankalpaWords.slots.gotra'],
    [{ ...asked, tradition: 'sdk.sankalpa.nowhere' }, 'sankalpaWords.tradition'],
    [{ ...asked, locale: 'xx-Latn' }, 'sankalpaWords.locale'],
    [{ ...asked, utcOffsetSeconds: 999999 }, 'sankalpaWords.utcOffsetSeconds'],
  ]) {
    assert.throws(
      () => ctx.almanac.sankalpaWords(request),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  ctx.dispose();
});

test('an almanac says the time a sankalpa recites', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const kathmandu = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const ask = (at, ayana) =>
    ctx.almanac.sankalpa({ at, place: kathmandu, utcOffsetSeconds: 20700, ...(ayana ? { ayana } : {}) });
  const { value, provenance } = ask(2461055.59375);
  assert.equal(typeof provenance.inputHash, 'string', 'the request is sealed');
  assert.deepEqual([value.date.year, value.date.month, value.date.day], [2026, 1, 15]);
  assert.equal(value.date.calendar, 'calendar.GREGORIAN');
  assert.equal(value.vara, 'vara.GURUVARA');
  assert.equal(value.year.samvatsara, 'samvatsara.SIDDHARTHI');
  assert.equal(value.year.vikrama, 2082);
  assert.equal(value.year.kali, 5126);
  assert.equal(value.year.viraNirvana, 2552);
  assert.equal(value.month.month, 'masa.MAGHA');
  assert.equal(value.month.amanta, 'masa.PAUSHA');
  assert.equal(value.ritu, 'ritu.SHISHIRA');
  assert.equal(value.ayana, 'ayana.UTTARAYANA');
  assert.equal(value.ayanaReckoning, 'SIDEREAL');
  assert.equal(value.tithi, 'tithi.KRISHNA_DWADASHI');
  assert.equal(value.paksha, 'paksha.KRISHNA');
  assert.equal(value.nakshatra, 'nakshatra.JYESHTHA');
  assert.deepEqual([value.sun, value.moon, value.jupiter], ['rashi.CAPRICORN', 'rashi.SCORPIO', 'rashi.GEMINI']);
  assert.ok(value.sunrise < value.at && value.at < value.nextSunrise);
  assert.ok(Object.isFrozen(value.year.jovian[0]), 'frozen to its leaves');

  const dawn = ask(2461055.59375 - 4 / 24).value;
  assert.equal(dawn.date.day, 14, 'a rite before dawn is the day before\'s');
  const between = 2461045.6; // 5 January: past the solstice, before Makara
  assert.equal(ask(between).value.ayana, 'ayana.DAKSHINAYANA');
  assert.equal(ask(between, 'TROPICAL').value.ayana, 'ayana.UTTARAYANA');
  assert.throws(
    () => ctx.almanac.sankalpa({ at: 2461055.6, place: kathmandu, utcOffsetSeconds: 20700, when: 1 }),
    (error) => error.field === 'sankalpa.when',
  );
  assert.throws(() => ctx.almanac.sankalpa(null), TypeError);
});

/**
 * A sapinda's death at 10:00 on 11 January 2026 in Kathmandu: the
 * *Dharmasindhu*'s ten days by the relation's row, the 11th the first;
 * heard 50 days on, three days from the hearing by the late table's first
 * row (within 90 days); and a second sapinda's death three days in ends
 * with the first (Manu V.79, `03-design/ashauch.md`).
 */
test('an almanac says the period of impurity after a death', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const kathmandu = { latitude: 27.7172, longitude: 85.324, altitude: 1337 };
  const died = 2461051.677083;
  const ask = (request) => ctx.almanac.ashauch({ place: kathmandu, utcOffsetSeconds: 20700, request });
  const grandfather = { key: 'grandfather', relation: 'SAPINDA', event: { event: 'DEATH', at: died } };
  const { value, provenance } = ask(grandfather);
  assert.equal(typeof provenance.inputHash, 'string', 'the request is sealed');
  assert.equal(value.key, 'grandfather');
  assert.equal(value.kind, 'DEATH');
  assert.equal(value.clause.clause, 'RELATION');
  assert.equal(typeof value.clause.said, 'string');
  assert.equal(value.days, 10);
  assert.deepEqual(value.length, { length: 'FULL' });
  assert.deepEqual([value.dayOne.year, value.dayOne.month, value.dayOne.day], [2026, 1, 11]);
  assert.equal(value.dayOne.calendar, 'calendar.GREGORIAN');
  assert.equal(value.dayOneBy.by, 'DAYLIGHT');
  assert.ok(value.end > value.start);
  assert.equal(value.table, 'DHARMASINDHU');
  assert.ok(Object.isFrozen(value.clause), 'frozen to its leaves');

  const late = ask({ ...grandfather, heardAt: died + 50 }).value;
  assert.equal(late.clause.clause, 'LATE');
  assert.equal(late.clause.within_days, 90);
  assert.equal(late.clause.abroad, false);
  assert.deepEqual(late.length, { length: 'DAYS', days: 3 });

  const uncle = { key: 'uncle', relation: 'SAPINDA', event: { event: 'DEATH', at: died + 3 } };
  const during = ask({ ...uncle, during: [ashauchRunning(value)] }).value;
  assert.equal(during.overlap.overlap, 'ENDS_WITH_EARLIER');
  assert.equal(during.overlap.earlier, 'grandfather');
  assert.ok(Math.abs(during.end - value.end) < 1e-9, 'it ends with the earlier period');

  assert.throws(
    () => ask({ ...grandfather, caste: 'any' }),
    (error) => error.field === 'ashauch.request.caste',
  );
  assert.throws(() => ctx.almanac.ashauch(null), TypeError);

  const named = ctx.almanac.ashauch({ place: kathmandu, utcOffsetSeconds: 20700, request: grandfather, tradition: 'MITAKSHARA' });
  assert.equal(named.value.table, 'MITAKSHARA');
});

/**
 * A household at Kathmandu (`03-design/ashauch.md` §11): a father dies at
 * 10:00 on 11 January 2026 and the mother at 14:00 on 15 January. The son
 * keeps the father's end and a pakshini; a sapinda's second period ends
 * with the first. The relation resolver and the rite answer without a sky
 * (§§10, 12), and the death-time check reads the Moon (`death-time.md`).
 */
test('an almanac says a household, a relation, a rite and the death time', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const kathmandu = { latitude: 27.7172, longitude: 85.324, altitude: 1337 };
  const father = 2461051.677083;
  const mother = 2461055.84375;
  const { value, provenance } = ctx.almanac.household({
    place: kathmandu,
    utcOffsetSeconds: 20700,
    household: {
      events: [
        { key: 'father', event: { event: 'DEATH', at: father, deceased: { sex: 'MALE' } } },
        { key: 'mother', event: { event: 'DEATH', at: mother, deceased: { sex: 'FEMALE' } } },
      ],
      observers: [
        { key: 'son', ties: [{ event: 'father', relation: 'CHILD' }, { event: 'mother', relation: 'CHILD' }] },
        { key: 'nephew', ties: [{ event: 'father', relation: 'SAPINDA' }, { event: 'mother', relation: 'SAPINDA' }] },
      ],
    },
  });
  assert.equal(typeof provenance.inputHash, 'string', 'the request is sealed');
  const [son, nephew] = value.observers;
  assert.equal(son.periods[1].overlap.overlap, 'MOTHER_AFTER_FATHER');
  assert.equal(son.pureAt, son.periods[1].end);
  assert.equal(nephew.periods[1].overlap.overlap, 'ENDS_WITH_EARLIER');
  assert.equal(nephew.pureAt, nephew.periods[0].end);
  assert.equal(nephew.periods[0].dayOne.calendar, 'calendar.GREGORIAN', 'its days are dates');
  assert.ok(Object.isFrozen(son.periods[0].clause), 'frozen to its leaves');
  assert.throws(
    () => ctx.almanac.household({
      place: kathmandu,
      utcOffsetSeconds: 20700,
      household: { events: [], observers: [{ key: 'son', ties: [{ event: 'uncle', relation: 'CHILD' }] }] },
    }),
    (error) => error.field === 'household.household.observers[0].ties[0].event',
  );
  assert.throws(() => ctx.almanac.household(null), TypeError);

  // A last night's added days cross back in a running period.
  const first = ctx.almanac.ashauch({
    place: kathmandu, utcOffsetSeconds: 20700,
    request: { key: 'first', relation: 'SAPINDA', event: { event: 'DEATH', at: father } },
  }).value;
  const lastNight = ctx.almanac.ashauch({
    place: kathmandu, utcOffsetSeconds: 20700,
    request: { key: 'second', relation: 'SAPINDA', event: { event: 'DEATH', at: father + 9.55 }, during: [ashauchRunning(first)] },
  }).value;
  assert.equal(lastNight.overlap.overlap, 'LAST_NIGHT');
  assert.equal(lastNight.overlap.from, first.end);
  assert.deepEqual(
    [ashauchRunning(lastNight).extendedFrom, ashauchRunning(lastNight).extendedDays],
    [first.end, lastNight.overlap.days],
  );

  const kin = ctx.almanac.ashauchKin({ kin: { path: ['FATHER', 'FATHER', 'SON', 'SON'], observer: { sex: 'MALE' } } });
  assert.equal(kin.relation, 'SAPINDA');
  assert.equal(kin.keeps, 'PERIOD');
  assert.equal(kin.degree.observer, 3);
  assert.ok(Object.isFrozen(kin.degree));
  assert.throws(
    () => ctx.almanac.ashauchKin({ kin: { path: ['SON', 'FATHER'], observer: { sex: 'MALE' } } }),
    (error) => error.field === 'kin.kin.path[1]',
  );
  const rite = ctx.almanac.ashauchRite({ rite: { rite: 'MARRIAGE', begun: true, noOtherWay: true } });
  assert.equal(rite.verdict, 'GOES_ON');
  assert.equal(ctx.almanac.ashauchRite({ rite: { rite: 'MARRIAGE' } }).verdict, 'BARRED');

  const death = ctx.almanac.deathTime({ place: kathmandu, utcOffsetSeconds: 20700, at: father });
  assert.equal(death.value.table, 'DHARMASINDHU');
  assert.ok(death.value.death.nakshatra.startsWith('nakshatra.'));
  assert.ok(death.value.death.moon.startsWith('rashi.'));
  assert.equal(death.value.death.panchaka, ['rashi.AQUARIUS', 'rashi.PISCES'].includes(death.value.death.moon));
  assert.ok(Array.isArray(death.value.rites));
  assert.throws(
    () => ctx.almanac.deathTime({ place: kathmandu, utcOffsetSeconds: 20700, at: father, crematedAt: father - 1 }),
    (error) => error.field === 'deathTime.crematedAt',
  );
});

/**
 * The sky at Kathmandu at 18:00 UTC on 31 October 2026 over the built-in
 * sky (`03-design/sky-view.md`): the nine grahas, the twenty-seven
 * yogataras with Spica Chitra's, the ecliptic at every fifth degree with
 * its two crossings and the horizon at every fifth degree of azimuth.
 */
test('an almanac draws the sky at a place and an instant', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const { value, provenance } = ctx.almanac.skyView({ place, at: 2461345.25 });
  assert.equal(typeof provenance.contentHash, 'string');
  assert.equal(value.grahas.length, 9);
  assert.equal(value.grahas[1].graha, 'graha.MOON');
  assert.equal(value.stars.length, 27);
  assert.equal(value.stars[13].star, 'star.SPICA');
  assert.equal(value.stars[13].nakshatra, 'nakshatra.CHITRA');
  assert.equal(value.ecliptic.length, 74);
  assert.equal(value.horizon.length, 72);
  assert.equal(value.ecliptic.filter((point) => point.kind === 'ASCENDANT').length, 1);
  assert.ok(Object.isFrozen(value.grahas[0]));
  const few = ctx.almanac.skyView({ place, at: 2461345.25, grahas: ['MOON'], stars: [], eclipticStepDeg: 30, pressureHpa: 0 });
  assert.equal(few.value.grahas.length, 1);
  assert.equal(few.value.ecliptic.length, 14);
  assert.equal(few.value.grahas[0].refractedAltitudeDeg, few.value.grahas[0].altitudeDeg);
  assert.throws(
    () => ctx.almanac.skyView({ place, at: 2461345.25, eclipticStepDeg: 0 }),
    (error) => error.field === 'skyView.eclipticStepDeg',
  );
  ctx.dispose();
});

/**
 * The panchanga's own longitudes (`03-design/panchanga-reach.md` §3): one
 * answer for each instant in its order, the elongation and the sum
 * consistent with the two longitudes, and no instant refused by name.
 */
test('an almanac reads the panchanga\'s own longitudes', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const { value, provenance } = ctx.almanac.limbAngles({ place, instants: [2461345.25, 2461360.5] });
  assert.equal(typeof provenance.contentHash, 'string');
  assert.deepEqual(value.map((one) => one.at), [2461345.25, 2461360.5]);
  const [first] = value;
  assert.ok(Math.abs(first.elongationDeg - ((first.moonDeg - first.sunDeg + 360) % 360)) < 1e-9);
  assert.ok(Math.abs(first.yogaDeg - ((first.moonDeg + first.sunDeg) % 360)) < 1e-9);
  assert.equal(Math.floor(first.elongationDeg / 12), 21); // Krishna Saptami
  assert.ok(Object.isFrozen(first));
  assert.throws(
    () => ctx.almanac.limbAngles({ place, instants: [] }),
    (error) => error.field === 'limbAngles.instants',
  );
  ctx.dispose();
});

/**
 * Chaturmas, the malmas and Kharmas over 2026 by `nepali-drik`
 * (`03-design/panchanga-reach.md` §2): five stretches in order, the malmas
 * in May and June, and asta refused by name.
 */
test('an almanac reads the season\'s blackouts', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const { value } = ctx.almanac.blackouts({
    from: date(Calendar.Gregorian, 2026, 1, 1),
    to: date(Calendar.Gregorian, 2026, 12, 31),
    utcOffsetSeconds: 20700,
    kinds: [catalogue.BlackoutKind.Chaturmas, catalogue.BlackoutKind.AdhikaMasa, catalogue.BlackoutKind.Kharmas],
  });
  assert.deepEqual(
    value.map((one) => one.kind),
    [
      'blackout_kind.KHARMAS',
      'blackout_kind.KHARMAS',
      'blackout_kind.ADHIKA_MASA',
      'blackout_kind.CHATURMAS',
      'blackout_kind.KHARMAS',
    ],
  );
  const malmas = value[2].at;
  assert.ok(2461177 < malmas.from && malmas.from < malmas.to && malmas.to < 2461207);
  assert.throws(
    () =>
      ctx.almanac.blackouts({
        from: date(Calendar.Gregorian, 2026, 1, 1),
        utcOffsetSeconds: 20700,
        kinds: [catalogue.BlackoutKind.GuruAsta],
      }),
    (error) => error.field === 'blackouts.kinds',
  );
  ctx.dispose();
});

/**
 * The same sky through a camera (`03-design/sky-pose.md`): the sky is the
 * sky view's, one placement for each of its points, the Moon in the middle
 * of a camera pointed at it, and a field of a half-sky refused by name.
 */
test('an almanac places the sky in a camera picture', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const view = ctx.almanac.skyView({ place, at: 2461345.25 }).value;
  const moon = view.grahas[1];
  const pose = { azimuthDeg: moon.azimuthDeg, altitudeDeg: moon.refractedAltitudeDeg, rollDeg: 30, horizontalFovDeg: 50, aspectRatio: 0.75 };
  const { value, provenance } = ctx.almanac.skyPose({ place, at: 2461345.25, pose });
  assert.equal(typeof provenance.contentHash, 'string');
  assert.deepEqual(value.sky, view);
  assert.equal(value.screen.grahas.length, 9);
  assert.equal(value.screen.stars.length, 27);
  assert.equal(value.screen.ecliptic.length, value.sky.ecliptic.length);
  const centre = value.screen.grahas[1];
  assert.ok(centre.inView);
  assert.ok(Math.abs(centre.x - 0.5) < 1e-9 && Math.abs(centre.y - 0.5) < 1e-9);
  assert.ok(value.verticalFovDeg > 50);
  assert.ok(Object.isFrozen(value.screen.grahas[0]));
  assert.throws(
    () => ctx.almanac.skyPose({ place, at: 2461345.25, pose: { ...pose, horizontalFovDeg: 180 } }),
    (error) => error.field === 'skyPose.pose.horizontalFovDeg',
  );
  ctx.dispose();
});

/**
 * A death at 10:00 on 20 October 2026 in Kathmandu: the *Dharmasindhu*'s
 * sixteen in place order, the first monthly first, fifteen of them drawn
 * to the sapindana on the twelfth day; and under Nepal's readings the
 * first abdika on the eleventh day with the anniversary the second
 * (`03-design/shraddha.md` §3.3).
 */
test('an almanac says the rites of the first year after a death', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const kathmandu = { latitude: 27.7172, longitude: 85.324, altitude: 1337 };
  const died = 2461333.677083;
  const ask = (request) => ctx.almanac.firstYear({ place: kathmandu, utcOffsetSeconds: 20700, request });
  const grandfather = { key: 'GRANDFATHER', at: died };
  const { value, provenance } = ask(grandfather);
  assert.equal(typeof provenance.inputHash, 'string', 'the request is sealed');
  assert.equal(value.key, 'GRANDFATHER');
  assert.equal(value.dayOne.calendar, 'calendar.GREGORIAN');
  assert.ok(value.origin.tithi.startsWith('tithi.'), 'the origin names its tithi in full');
  assert.equal(value.rites.filter((rite) => rite.place != null).length, 16);
  assert.equal(value.rites.filter((rite) => rite.drawnTo != null).length, 15);
  assert.equal(value.rites[0].rite, 'ADYA_MASIKA');
  const sapindana = value.rites.find((rite) => rite.rite === 'SAPINDANA');
  assert.deepEqual(sapindana.day, value.sapindana);
  assert.ok(Object.isFrozen(value.rites[0]), 'frozen to its leaves');

  const nepal = ask({ ...grandfather, firstAbdika: 'ELEVENTH_DAY', firstYearAdhika: 'NIJA' }).value;
  const abdikas = nepal.rites.filter((rite) => rite.rite === 'ABDIKA');
  const first = abdikas.find((rite) => rite.year === 1);
  assert.ok(first, 'a first abdika');
  assert.deepEqual(first.day, nepal.eleventhDay);
  assert.ok(abdikas.some((rite) => rite.year === 2), 'the anniversary is the second');

  assert.throws(
    () => ask({ ...grandfather, key: '' }),
    (error) => error.field === 'firstYear.request.key',
  );
  assert.throws(() => ctx.almanac.firstYear(null), TypeError);
});

/**
 * 2026 is the 40th year of the 17th rabjung, Parabhava, Fire–male–Horse
 * (Janson, appendix B), and a year before the first rabjung is refused by
 * name (`calendars/tibetan.md`).
 */
test('a Tibetan year says its names', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const year = ctx.calendar.tibetanYear(2026);
  assert.deepEqual(year, {
    year: 2026,
    rabjung: 17,
    yearInRabjung: 40,
    samvatsara: 'samvatsara.PARABHAVA',
    element: 'tibetan_element.FIRE',
    gender: 'gender.MALE',
    animal: 'tibetan_animal.HORSE',
  });
  assert.ok(Object.isFrozen(year));
  assert.throws(() => ctx.calendar.tibetanYear(1026), (error) => error.field === 'year');
});

/**
 * Dashain 2025 at Kathmandu as an iCalendar feed: one event for each
 * observance and fast the festival answer gives, Vijaya Dashami on 2
 * October, every line CRLF and at most 75 octets, and the same request
 * the same bytes (`03-design/icalendar.md`).
 */
test('an almanac writes its festivals as an iCalendar feed', () => {
  const ctx = new Context(nepalOfficial());
  try {
    const season = {
      from: date('calendar.GREGORIAN', 2025, 9, 20),
      to: date('calendar.GREGORIAN', 2025, 11, 10),
      place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
      utcOffsetSeconds: 20700,
      festivals: { rules: 'NEPAL_PANCHANGA' },
    };
    const ics = ctx.almanac.festivalCalendar({ ...season, stampUnixSeconds: 1767225600, name: 'Dashain' });
    const hinted = ctx.almanac.festivalCalendar({
      ...season,
      stampUnixSeconds: 1767225600,
      color: 'gold',
      categories: ['Nepal'],
      alarm: { triggerMinutes: -60 },
      events: [{ uid: 'mine@app', summary: 'Mine', day: { year: 2025, month: 10, day: 5 } }],
    });
    assert.ok(hinted.includes('COLOR:gold\r\n'));
    assert.ok(hinted.includes('UID:mine@app\r\n'));
    assert.ok(hinted.includes('BEGIN:VALARM\r\n'));
    const digest = ctx.almanac.digest({ from: season.from, days: 3, place: season.place, utcOffsetSeconds: 20700, festivals: season.festivals });
    assert.ok(digest instanceof Uint8Array);
    assert.equal(decodeDigest(digest).dayCount, 3);
    assert.throws(() => ctx.almanac.digest({ ...season, days: 0 }), (error) => error.field === 'days');
    assert.throws(() => ctx.almanac.digest(null), TypeError);
    assert.ok(ics.startsWith('BEGIN:VCALENDAR\r\nVERSION:2.0\r\n'));
    assert.ok(ics.endsWith('END:VCALENDAR\r\n'));
    assert.ok(ics.includes('X-WR-CALNAME:Dashain\r\n'));
    const answer = ctx.almanac.festivals(season);
    assert.equal(
      ics.split('DTSTART;VALUE=DATE:').length - 1,
      answer.observances.length + answer.ekadashis.length + answer.dated.length,
    );
    // And a timed event for each fast's parana.
    const parana = answer.ekadashis.filter((fast) => fast.parana?.kept).length;
    assert.ok(parana > 0);
    assert.equal(ics.split('\r\nDTSTART:').length - 1, parana);
    // Kartik's sankranti on the first of the Bikram Sambat month.
    const tula = answer.dated.find((day) => day.rule === 'TULA_SANKRANTI');
    assert.equal(tula.rule, 'TULA_SANKRANTI');
    assert.deepEqual([tula.day.month, tula.day.day], [10, 18]);
    assert.deepEqual([tula.on.calendar, tula.on.month, tula.on.day], ['calendar.BIKRAM_SAMBAT', 7, 1]);
    assert.ok(Object.isFrozen(tula.on), 'frozen to its leaves');
    const unfolded = ics.replaceAll('\r\n ', '');
    assert.ok(unfolded.includes('DTSTART;VALUE=DATE:20251002\r\nDTEND;VALUE=DATE:20251003\r\nSUMMARY:Vijaya Dashami\r\n'));
    for (const line of ics.split('\r\n')) assert.ok(Buffer.byteLength(line) <= 75, line);
    assert.equal(ctx.almanac.festivalCalendar({ ...season, stampUnixSeconds: 1767225600, name: 'Dashain' }), ics);
    assert.ok(ctx.almanac.festivalCalendar(season).includes('DTSTAMP:'), 'stamped now when left out');
    assert.ok(!ctx.almanac.festivalCalendar({ ...season, refreshMinutes: 0 }).includes('REFRESH-INTERVAL'), 'zero is no refresh');
    assert.throws(
      () => ctx.almanac.festivalCalendar({ ...season, place: { latitude: 91, longitude: 85.324 } }),
      (error) => error.field === 'festivalCalendar.latitudeDeg',
    );
  } finally {
    ctx.dispose();
  }
});

/**
 * Pancha Pakshi crosses as days, each its yamas over the almanac's own
 * sunrise, the weekday and paksha by full key and the birds bare; a day
 * the Sun does not both rise and set has none, and a native that is both
 * a bird and a star is refused by name (`03-design/pakshi.md`).
 */
test('an almanac reads a native\'s bird over its days', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const madras = { latitude: 13.0827, longitude: 80.2707, altitude: 6 };
  const { value: days, provenance } = ctx.almanac.pakshi({
    from: date('calendar.GREGORIAN', 1984, 10, 30),
    to: date('calendar.GREGORIAN', 1984, 10, 31),
    place: madras,
    utcOffsetSeconds: 19800,
    native: { nakshatra: 'nakshatra.UTTARA_ASHADHA', paksha: 'paksha.SHUKLA' },
  });
  assert.equal(days.length, 2);
  assert.equal(typeof provenance.inputHash, 'string', 'the request is sealed');
  const [tuesday, wednesday] = days.map((d) => d.reading);
  assert.equal(tuesday.day.nextSunrise, wednesday.day.sunrise, 'one day runs into the next');
  assert.deepEqual([wednesday.day.vara, wednesday.day.paksha], ['vara.BUDHAVARA', 'paksha.SHUKLA']);
  assert.equal(wednesday.bird, 'COCK');
  // PUL p. vii: the cock sleeps in the day's second yama and dies from the third.
  assert.deepEqual(wednesday.yamas.slice(1, 3).map((y) => y.activity), ['SLEEPING', 'DYING']);
  assert.equal(wednesday.yamas.length, 10);
  assert.equal(wednesday.yamas[0].subs[0].ownerIs, 'OWN', "the native's own sub-period");
  assert.equal(days[1].date.day, 31);
  assert.ok(Object.isFrozen(wednesday.yamas[0].subs), 'frozen to its leaves');

  const polar = context({ testProvider: false, ephemeris: 'BUILTIN', settings: { day: { polar_day_policy: 'NEAREST_EVENT' } } });
  const [midsummer] = polar.almanac.pakshi({
    from: date('calendar.GREGORIAN', 2024, 6, 21),
    place: { latitude: 69.6492, longitude: 18.9553 },
    utcOffsetSeconds: 7200,
    native: { bird: 'OWL' },
  }).value;
  assert.equal(midsummer.reading, null, 'no sunset, no yamas');

  assert.throws(
    () =>
      ctx.almanac.pakshi({
        from: date('calendar.GREGORIAN', 1984, 10, 31),
        place: madras,
        utcOffsetSeconds: 19800,
        native: { bird: 'OWL', nakshatra: 'nakshatra.BHARANI', paksha: 'paksha.SHUKLA' },
      }),
    (error) => error.field === 'pakshi.native.bird',
  );
});

/**
 * A study crosses with its provenance, whose input hash is its
 * pre-registration: the same study under a seed sent as a number and as a
 * bigint is one study, and a field it does not read is refused by name
 * (`03-design/research.md`).
 */
test('a study counts and tests its rules over a batch of births', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const place = { latitude: 27.7172, longitude: 85.324 };
  const births = [0, 1, 2, 3, 4, 5].map((i) => ({ instant: 2447000.25 + 977.3 * i, place, utcOffsetSeconds: 20700 }));
  const rules = { shipped: ['YOGAS'] };
  const design = { groups: [0, 1, 0, 1, 0, 1] };
  const counted = ctx.research.counts({ births, rules, design });
  assert.ok(counted.rows.length > 0);
  for (const row of counted.rows) {
    const [rest, cases] = row.counts;
    assert.equal(rest.present + rest.absent + rest.unreadable + rest.unstable, 3, row.predicate);
    assert.equal(cases.present + cases.absent + cases.unreadable + cases.unstable, 3, row.predicate);
  }
  const contrast = { kind: 'CASE_VS_REST', case: 1 };
  const tested = ctx.research.compare({ births, rules, design, test: { seed: 9, permutations: 19, contrast } });
  const big = ctx.research.compare({ births, rules, design, test: { seed: 9n, permutations: 19, contrast } });
  assert.equal(tested.provenance.inputHash, big.provenance.inputHash, 'one seed, however it is written');
  assert.equal(tested.permutations, 19);
  assert.equal(tested.resolution, 1 / 20);
  assert.ok(tested.rows.every((row) => row.p.value >= tested.resolution && row.adjusted.maxT >= row.p.value));
  assert.notEqual(tested.provenance.inputHash, counted.provenance.inputHash);
  assert.ok(Object.isFrozen(tested.rows[0].adjusted), 'frozen to its leaves');
  const huge = ctx.research.compare({ births, rules, design, test: { seed: 2n ** 64n - 1n, permutations: 19, contrast } });
  assert.notEqual(huge.provenance.inputHash, tested.provenance.inputHash);
  assert.throws(
    () => ctx.research.counts({ births, rules, design, dasha: 'dasha_system.VIMSHOTTARI' }),
    (error) => error.field === 'research.dasha',
  );
  assert.throws(
    () => ctx.research.compare({ births, rules, design }),
    (error) => error.field === 'research.test',
  );
  // A transit rule is read at each pairing's instant, the sky's cost chosen
  // with maxPairs: six lives under the age shuffle need the sky at up to 36
  // instants.
  const subjects = births.map((birth) => ({ birth, event: birth.instant + 9000.5 }));
  const saturnReturn = {
    rules: [
      {
        key: 'SATURN_RETURN',
        category: 'transit',
        source: { text: 'a test' },
        conditions: [{ type: 'transit-in-house', planet: 'SATURN', houses: [1], from: 'SATURN' }],
      },
    ],
  };
  const timed = (test) =>
    ctx.research.timed({ subjects, rules: saturnReturn, dasha: 'dasha_system.VIMSHOTTARI', shuffle: 'AGES_AT_EVENT', test });
  assert.deepEqual(
    timed({ seed: 1, permutations: 19 }).rows.map((row) => row.predicate),
    ['SATURN_RETURN'],
  );
  assert.throws(
    () => timed({ seed: 1, permutations: 19, maxPairs: 2 }),
    (error) => error.field === 'test.maxPairs',
  );
  // An uncertain birth's window is read every step, and the step is part
  // of the study it pre-registers.
  const uncertain = births.map((birth) => ({ ...birth, uncertaintyMinutes: 30 }));
  const stepped = (step) => ctx.research.counts({ births: uncertain, rules, design, uncertaintyStepMinutes: step });
  assert.notEqual(stepped(10).provenance.inputHash, stepped(undefined).provenance.inputHash);
  assert.throws(
    () => stepped(0),
    (error) => error.field === 'uncertaintyStepMinutes',
  );
});

/**
 * The Sarvatobhadra chakra crosses whole (`03-design/gochar.md` §8): every
 * transit read back from a chart founded at its instant, the sky's motion
 * from that chart's speed, the native's points from the natal Moon.
 */
test('a chart reads the Sarvatobhadra chakra', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2447995.4895833335;
  assert.equal(ctx.chart.found({ instant, ...at }).sarvatobhadra, null);

  const instants = [2460676.5, 2460776.5, 2460876.5];
  const natal = ctx.chart.found({ instant, ...at, sarvatobhadra: { instants } });
  const read = natal.sarvatobhadra;
  assert.equal(read.length, instants.length);
  assert.ok(Object.isFrozen(read[0].grahas), 'frozen to its leaves');
  const star = (lon) => catalogue.NakshatraById.get(Math.floor((lon * 27) / 360));
  const moon = natal.grahas.find((g) => g.graha === 'graha.MOON').longitudeDeg;
  const five = ['graha.MARS', 'graha.MERCURY', 'graha.JUPITER', 'graha.VENUS', 'graha.SATURN'];
  read.forEach((one, k) => {
    assert.equal(one.native.nakshatra, star(moon));
    assert.equal(one.native.rashi, RashiById.get(Math.floor(moon / 30)));
    assert.ok(one.native.tithi.startsWith('tithi.') && one.native.vara.startsWith('vara.'));
    const sky = ctx.chart.found({ instant: instants[k], place: at.place, utcOffsetSeconds: 0 }).grahas;
    assert.deepEqual(
      one.grahas.map((g) => g.graha),
      sky.map((g) => g.graha),
      'the nine, the Sun to Ketu',
    );
    one.grahas.forEach((g, n) => {
      assert.equal(g.place.nakshatra, star(sky[n].longitudeDeg), g.graha);
      if (five.includes(g.graha)) {
        assert.equal(g.motion === 'RETROGRADE', sky[n].retrograde, `${g.graha} by the sky`);
      }
    });
    assert.equal(one.grahas[0].motion, 'FAST');
    assert.equal(one.grahas[8].motion, 'RETROGRADE');
    // The count is of v. 28's five a malefic strikes.
    const five28 = ['NAKSHATRA', 'LETTER', 'VOWEL', 'TITHI', 'RASHI'];
    assert.equal(
      one.maleficPoints,
      one.points.filter((p) => five28.includes(p.point) && p.malefics.length > 0).length,
    );
  });

  const given = ['RETROGRADE', 'MEAN', 'FAST', 'MEAN', 'RETROGRADE'];
  const asked = ctx.chart.found({
    instant,
    ...at,
    sarvatobhadra: { instants, motion: { GIVEN: given }, name: { letter: 'र', vowel: 'A' }, rules: { sight: 'ALL_THREE' } },
  }).sarvatobhadra[0];
  assert.deepEqual(
    five.map((graha) => asked.grahas.find((g) => g.graha === graha).motion),
    given,
  );
  assert.ok(asked.grahas.every((g) => g.lines.length === 3), 'all three under ALL_THREE');
  assert.deepEqual(asked.native.name, { letter: 'र', vowel: 'A' });
  assert.deepEqual(
    asked.points.map((p) => p.point),
    ['NAKSHATRA', 'LETTER', 'VOWEL', 'TITHI', 'RASHI', 'VARA'],
  );

  assert.throws(
    () => ctx.chart.found({ instant, ...at, sarvatobhadra: { instants: [] } }),
    (error) => error.field === 'sarvatobhadra.instants',
  );
});

test('a chart writes its dossier', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2447995.4895833335;
  assert.equal(ctx.chart.found({ instant, ...at }).dossier, null);
  const text = ctx.chart.found({ instant, ...at, dossier: { sections: ['CHART', 'GRAHAS', 'SHADBALA'] } }).dossier;
  assert.match(text, /^# teistro dossier \d+\n== LEGEND ==\n/);
  const banners = text.split('\n').filter((line) => line.startsWith('== ')).map((line) => line.slice(3, -3));
  assert.deepEqual(banners, ['LEGEND', 'CHART', 'GRAHAS', 'SHADBALA'], 'the record widened the request');
  assert.ok(text.includes('+05:45'), "the request's clock");
  const again = ctx.chart.found({ instant, ...at, dossier: { sections: ['CHART', 'GRAHAS', 'SHADBALA'] } }).dossier;
  assert.equal(again, text, 'the same bytes');
  assert.throws(
    () => ctx.chart.found({ instant, ...at, dossier: { sections: ['DASHAS'] } }),
    (error) => error.field === 'dossier.sections[0]',
  );
});

test('a chart reads its tithi praveshas', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2447995.4895833335;
  assert.equal(ctx.chart.found({ instant, ...at }).tithiPravesha, null);

  const natal = ctx.chart.found({ instant, ...at, tithiPravesha: { through: 3 } });
  const years = natal.tithiPravesha;
  assert.deepEqual(
    years.map((y) => y.year),
    [1, 2, 3],
  );
  assert.ok(Object.isFrozen(years[0]), 'frozen');
  const sun = natal.grahas.find((g) => g.graha === 'graha.SUN').longitudeDeg;
  const moon = natal.grahas.find((g) => g.graha === 'graha.MOON').longitudeDeg;
  const born = (((moon - sun) % 360) + 360) % 360;
  for (const year of years) {
    assert.equal(year.rule, 'NATAL_SIGN');
    assert.equal(year.fellBack, year.rule !== year.picked);
    assert.ok(Math.abs(year.elongationDeg - born) < 1e-9, 'the birth elongation');
    assert.ok(Math.abs(year.at - year.solarReturn) < 33, 'inside the window');
    assert.ok(year.inSign >= 0 && year.inSign <= 2);
    // Read back: the year's chart holds the birth's elongation.
    const sky = ctx.chart.found({ instant: year.at, ...at }).grahas;
    const then =
      (((sky.find((g) => g.graha === 'graha.MOON').longitudeDeg - sky.find((g) => g.graha === 'graha.SUN').longitudeDeg) %
        360) +
        360) %
      360;
    assert.ok(Math.abs(then - born) < 1e-3, `year ${year.year}: ${then} against ${born}`);
  }

  const nearest = ctx.chart.found({ instant, ...at, tithiPravesha: { through: 3, rule: 'NEAREST_RETURN' } });
  for (const year of nearest.tithiPravesha) {
    assert.equal(year.picked, 'NEAREST_RETURN');
    assert.equal(year.fellBack, false);
    assert.ok(Math.abs(year.at - year.solarReturn) < 16, 'within a half month');
  }

  assert.throws(
    () => ctx.chart.found({ instant, ...at, tithiPravesha: { through: 0 } }),
    (error) => error.field === 'tithiPravesha.through',
  );
});

test('a chart reads its month and day charts', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2447995.4895833335;
  assert.equal(ctx.chart.found({ instant, ...at }).masaPravesha, null);

  const sunAt = (when) => ctx.chart.found({ instant: when, ...at }).grahas.find((g) => g.graha === 'graha.SUN').longitudeDeg;
  const apart = (a, b) => {
    const d = (((a - b) % 360) + 360) % 360;
    return Math.min(d, 360 - d);
  };
  const born = sunAt(instant);
  const months = ctx.chart.found({ instant, ...at, masaPravesha: { year: 3 } }).masaPravesha;
  assert.deepEqual(
    months.map((m) => [m.year, m.month, m.day]),
    Array.from({ length: 12 }, (_, i) => [3, i + 1, 1]),
  );
  assert.ok(Object.isFrozen(months[0]), 'frozen');
  for (const month of months) {
    assert.ok(apart(month.sunDeg, born + 30 * (month.month - 1)) < 1e-9, `month ${month.month}`);
  }
  // Read back: the fifth month's chart holds the Sun four signs on.
  assert.ok(apart(sunAt(months[4].at), months[4].sunDeg) < 1e-4);

  const days = ctx.chart.found({ instant, ...at, masaPravesha: { year: 3, month: 5 } }).masaPravesha;
  assert.equal(days.length, 30);
  assert.equal(days[0].at, months[4].at, 'the first day is the month');
  assert.ok(apart(sunAt(days[9].at), months[4].sunDeg + 9) < 1e-4, 'the tenth day nine degrees on');

  assert.throws(
    () => ctx.chart.found({ instant, ...at, masaPravesha: { year: 3, month: 13 } }),
    (error) => error.field === 'masaPravesha.month',
  );
  assert.throws(
    () => ctx.chart.found({ instant, ...at, masaPravesha: { year: 3, reading: 'MEAN' } }),
    (error) => error.field === 'masaPravesha.reading',
  );

  // A place founds each month and reads its lord; the first month's is the year's.
  assert.equal(months[0].masesha, undefined, 'no lord without a place');
  const third = ctx.chart.found({ instant, ...at, varsha: { through: 3, place: 'birth' } }).praveshas[2];
  assert.equal(third.year, 3);
  const lords = ctx.chart.found({ instant, ...at, masaPravesha: { year: 3, place: 'birth' } }).masaPravesha;
  assert.equal(lords.length, 12);
  assert.ok(Object.isFrozen(lords[0].masesha.chain.claims), 'frozen to its leaves');
  assert.equal(lords[0].masesha.graha, third.annual.yearLord.graha, "the first month's lord is the year's");
  for (const { masesha } of lords) {
    assert.equal(masesha.reading, 'CHAIN');
    assert.equal(masesha.graha, masesha.chain.graha);
    assert.ok(masesha.chain.claims.every((claim) => claim.graha.startsWith('graha.') && claim.vishwa.total > 0));
  }
  const others = ctx.chart.found({ instant, ...at, masaPravesha: { year: 3, place: 'birth', masesha: { reading: 'LAGNA_LORD' } } })
    .masaPravesha;
  others.forEach(({ masesha }) => assert.equal(masesha.graha, masesha.bearers.masaLagna));
  // Beside a month, a place founds each day and reads its lord; the first
  // day's is the month's.
  const daysWithLords = ctx.chart.found({ instant, ...at, masaPravesha: { year: 3, month: 2, place: 'birth' } })
    .masaPravesha;
  assert.equal(daysWithLords.length, 30);
  assert.equal(daysWithLords[0].dinesha.graha, lords[1].masesha.graha, "the first day's lord is the month's");
  for (const { dinesha, masesha } of daysWithLords) {
    assert.equal(masesha, undefined);
    assert.equal(dinesha.graha, dinesha.chain.graha);
    assert.equal(dinesha.bearers.masaLagna, lords[1].masesha.bearers.masaLagna);
    assert.ok(dinesha.bearers.dinaLagna.startsWith('graha.') && typeof dinesha.bearers.byDay === 'boolean');
  }
  // Each day's results beside its lord: the four lords the day's, the
  // year's, the month's and the Muntha's.
  for (const { dinesha, dayResults } of daysWithLords) {
    assert.equal(dayResults.houses.length, 12);
    assert.deepEqual(
      dayResults.lords.map((one) => one.graha),
      [dinesha.graha, third.annual.yearLord.graha, lords[1].masesha.graha, dinesha.bearers.muntha],
    );
    assert.ok(dayResults.houses.every((one) => one.amshaLord.startsWith('graha.')));
    assert.match(dayResults.moonState, /^[A-Z]+$/);
  }
  assert.ok(new Set(daysWithLords.map((one) => one.dayResults.moonState)).size > 1, 'the Moon moves through her states');

  // Each month's results beside its lord: twelve houses, five lords.
  assert.equal(months[0].results, undefined, 'no results without a place');
  for (const { masesha, results } of lords) {
    assert.equal(results.houses.length, 12);
    assert.deepEqual(
      results.lords.map((one) => one.office),
      ['VARSHA_LAGNA', 'MASESHA', 'VARSHESHA', 'MASA_LAGNA', 'MUNTHA'],
    );
    assert.equal(results.lords[1].graha, masesha.graha);
    assert.equal(results.lords[2].graha, third.annual.yearLord.graha, 'the year lord read on the year chart');
    assert.equal(results.lords[3].graha, masesha.bearers.masaLagna);
    assert.ok(results.houses.every((one) => one.amshaLord.startsWith('graha.') && one.lordAmshaLord.startsWith('graha.')));
  }
  assert.ok(Object.isFrozen(lords[0].results.houses[0].clauses), 'frozen to its leaves');
  // Each month's dasha: the five Huddas of the Muntha's lord's sign or the
  // month lagna's lord's, end to end from the month's opening to the next.
  assert.equal(months[0].dasha, undefined, 'no dasha without a place');
  lords.forEach(({ masesha, dasha, at: opens }, index) => {
    const lord = dasha.office === 'MUNTHA' ? masesha.bearers.muntha : masesha.bearers.masaLagna;
    assert.equal(dasha.graha, lord);
    assert.ok(dasha.sign.startsWith('rashi.'));
    assert.equal(dasha.periods.reduce((sum, one) => sum + one.degrees, 0), 30);
    assert.equal(dasha.periods[0].starts, opens);
    if (index < 11) assert.ok(Math.abs(dasha.periods[4].ends - lords[index + 1].at) < 1e-6, 'ends as the next opens');
    assert.ok(dasha.periods.every((one) => one.lord.startsWith('graha.') && one.ends > one.starts));
  });
  const civil = ctx.chart.found({ instant, ...at, masaPravesha: { year: 3, place: 'birth', dasha: { clock: 'DAYS', sign: 'OWNED' } } })
    .masaPravesha;
  assert.deepEqual(civil[0].dasha.rules, { sign: 'OWNED', clock: 'DAYS', table: 'NILAKANTHI' });
  assert.ok(Math.abs(civil[0].dasha.periods[4].ends - civil[0].at - 30) < 1e-9, 'thirty civil days');
  assert.throws(
    () => ctx.chart.found({ instant, ...at, masaPravesha: { year: 3, place: 'birth', dasha: { clock: 'HOURS' } } }),
    (error) => error.field.startsWith('masaPravesha.dasha'),
  );
  assert.throws(
    () =>
      ctx.chart.found({
        instant,
        ...at,
        masaPravesha: { year: 3, place: 'birth', results: { weakBelow: 9 * 3600, strongFrom: 3600 } },
      }),
    (error) => error.field === 'masaPravesha.results.strongFrom',
  );
});

test('a chart carries its Lal Kitab', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2447995.4895833335;
  assert.equal(ctx.chart.found({ instant, ...at }).lalkitab, null);

  const plain = ctx.chart.found({ instant, ...at, lalkitab: {} }).lalkitab;
  assert.deepEqual(plain.cycle, { planet: 'graha.SATURN', year: 1 });
  assert.equal(plain.year, null, 'no year asked, none read');
  assert.equal(plain.reading.planets.length, 9);
  assert.equal(plain.reading.houses.length, 12);
  assert.ok(plain.reading.planets.every((p) => p.graha.startsWith('graha.') && p.house >= 1 && p.house <= 12));
  assert.equal(plain.periods[0].from, 1);
  assert.equal(plain.periods.at(-1).to, 120);
  assert.ok(Object.isFrozen(plain.reading.planets), 'frozen to its leaves');

  const rows = Array.from({ length: 120 }, (_, y) => Array.from({ length: 12 }, (_, h) => ((h + y) % 12) + 1));
  const read = ctx.chart.found({
    instant,
    ...at,
    lalkitab: { cycle: { planet: 'graha.VENUS', year: 17 }, year: 43, varshphal: { rows } },
  }).lalkitab;
  assert.equal(read.year.ruler, 'graha.JUPITER', 'Venus from the 17th year gives the 43rd to Jupiter');
  assert.deepEqual(read.year.thirds, ['graha.KETU', 'graha.JUPITER', 'graha.SUN']);
  read.reading.planets.forEach((natal, n) =>
    assert.equal(read.year.annual.planets[n].house, ((natal.house + 41) % 12) + 1, 'the list moves each house 42 on'),
  );

  assert.throws(
    () => ctx.chart.found({ instant, ...at, lalkitab: { year: 121 } }),
    (error) => error.field === 'lalkitab.year',
  );
});

/**
 * Remedies cross whole: every catalogue key in full, the antardaśā's śānti
 * only once `at` asks for the running periods (the request asks for the
 * Vimśottarī daśā itself), and a bad rule refused by its record's name
 * (`03-design/remedies.md`).
 */
test('a chart carries its remedies', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2447995.4895833335;
  assert.equal(ctx.chart.found({ instant, ...at }).remedies, null);

  const plain = ctx.chart.found({ instant, ...at, remedies: {} }).remedies;
  assert.equal(plain.subjects.antardasha, null, 'no instant, no running periods');
  assert.deepEqual(plain.rules, {
    functional: { scheme: 'LAGHU_PARASHARI' },
    shanti: { rik: 'BPHS' },
    devata: { sunWithKetu: 'SHIVA' },
  });
  assert.equal(plain.functional.rows.length, 7, 'the seven that own signs');
  assert.ok(Object.isFrozen(plain.functional.rows), 'frozen to its leaves');

  const read = ctx.chart.found({
    instant,
    ...at,
    remedies: { at: instant + 20 * 365.25, rules: { shanti: { rik: 'YAJNAVALKYA' } } },
  }).remedies;
  // Keys in full, as every other accessor gives them.
  assert.ok(read.functional.lagna.startsWith('rashi.'));
  assert.ok(read.functional.rows.every((row) => row.graha.startsWith('graha.')));
  assert.ok(read.functional.badhaka.lord.startsWith('graha.'));
  assert.ok(read.subjects.subjects.every((one) => one.graha.startsWith('graha.') && one.reasons.length > 0));
  assert.deepEqual(
    read.shantis.map((one) => one.graha),
    read.subjects.subjects.map((one) => one.graha),
    'a śānti for each subject, in their order',
  );
  assert.ok(read.shantis.every((one) => one.direction === null || one.direction.startsWith('direction.')));
  const { shanti, holds } = read.subjects.antardasha;
  assert.ok(shanti.mahadasha.startsWith('graha.') && shanti.antardasha.startsWith('graha.'));
  assert.equal(holds.length, shanti.conditions.length, 'one verdict a condition');
  const { ishtaDevata } = read;
  assert.ok(ishtaDevata.atmakaraka.startsWith('graha.') && ishtaDevata.karakamsha.startsWith('rashi.'));
  for (const one of [ishtaDevata.inRasi, ishtaDevata.inNavamsha]) {
    assert.ok(one.sign.startsWith('rashi.'));
    assert.ok(one.devotions.every((devotion) => devotion.graha.startsWith('graha.') && devotion.deities.length > 0));
  }
  const { amatya } = ishtaDevata;
  assert.ok(amatya.graha.startsWith('graha.') && amatya.amsha.startsWith('rashi.'));
  assert.notEqual(amatya.graha, ishtaDevata.atmakaraka, 'the amātya is not the ātmakāraka');
  for (const one of [amatya.inRasi, amatya.inNavamsha]) {
    assert.ok(one.sign.startsWith('rashi.') && one.twelfth.sign.startsWith('rashi.'));
    assert.ok(one.house >= 1 && one.house <= 12);
    assert.ok(one.joined.every((devotion) => devotion.graha.startsWith('graha.') && devotion.graha !== amatya.graha));
    assert.ok(one.twelfth.minor.every((graha) => graha.startsWith('graha.')));
  }
  assert.equal(amatya.inNavamsha.sign, amatya.amsha, 'in the navāṁśa it stands in its own navāṁśa');

  assert.throws(
    () => ctx.chart.found({ instant, ...at, remedies: { rules: { devatas: {} } } }),
    (error) => error.field === 'remedies.rules.devatas',
  );
  ctx.dispose();
});

test('a rashifal period is read for each of the twelve signs', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const gregorian = (day) => ({ calendar: 'calendar.GREGORIAN', year: 2026, month: 10, day });
  const week = {
    first: gregorian(4),
    last: gregorian(10),
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
  };
  const read = ctx.chart.rashifal(week, 'WEEKLY');
  assert.ok(Object.isFrozen(read) && Object.isFrozen(read.period.readings[0].gochar.grahas[0]), 'frozen');
  const { period } = read;
  assert.equal(typeof read.provenance.inputHash, 'string', 'the request is sealed');
  assert.deepEqual([period.reference.calendar, period.reference.day], ['calendar.GREGORIAN', 7]);
  assert.equal(period.transits.length, 9);
  assert.equal(period.retrograde.length, 9);
  // A score counts every graha's events but the Moon's, whatever is reported (C2331).
  assert.ok(period.scored.length > 0 && period.scored.every((e) => e.hit.graha !== 'graha.MOON' && e.sign.startsWith('rashi.')));
  assert.ok(period.panchanga.tithi.startsWith('tithi.') && period.panchanga.yoga.startsWith('yoga.'));
  assert.deepEqual(
    [period.readings.length, period.readings[0].rashi, period.readings[11].rashi],
    [12, 'rashi.ARIES', 'rashi.PISCES'],
  );
  // Each sign's houses are counted from itself: the Sun's sign is the
  // same in every reading, its house one less from each next sign.
  const signs = period.readings.map((r) => r.rashi);
  const sun = period.transits[0].sign;
  for (const [index, reading] of period.readings.entries()) {
    const house = ((signs.indexOf(sun) - index + 12) % 12) + 1;
    assert.equal(reading.gochar.grahas[0].house, house, reading.rashi);
    assert.equal(reading.gochar.grahas[0].graha, 'graha.SUN');
    assert.equal(reading.gochar.instant, period.instant);
  }
  assert.equal(read.baseline.length, 12);
  // Tithipatra's bands by default (SR-124): 75, 50 and 30.
  const banded = (overall, [excellent, good, mixed]) =>
    `score_band.${overall >= excellent ? 'EXCELLENT' : overall >= good ? 'GOOD' : overall >= mixed ? 'MIXED' : 'CARE'}`;
  assert.deepEqual(ctx.settings.rashifal.score_bands, [75, 50, 30]);
  for (const score of read.baseline) {
    assert.ok(score.overall >= 0 && score.overall <= 100);
    assert.equal(score.areas.length, 8);
    assert.ok(score.lucky.day.startsWith('vara.') && score.lucky.direction.startsWith('direction.'));
    // Every word a score carries is a catalogue member, named by its full key.
    assert.equal(score.areas[0].area, 'life_area.OVERALL');
    assert.ok(score.lucky.colour.startsWith('colour.'), score.lucky.colour);
    assert.ok(score.keyInfluences.every((k) => k.verdict.startsWith('gochar_verdict.')));
    assert.equal(score.band, banded(score.overall, [75, 50, 30]));
    assert.ok(ctx.intl.entity(score.band).name.length > 0, score.band);
  }
  // A call's own thresholds band the same scores otherwise.
  const strict = ctx.withSettings({ rashifal: { score_bands: [99, 98, 97] } });
  const rebanded = strict.chart.rashifal(week, 'WEEKLY').baseline;
  for (const [k, score] of rebanded.entries()) {
    assert.equal(score.overall, read.baseline[k].overall, 'the score does not move');
    assert.equal(score.band, banded(score.overall, [99, 98, 97]));
  }
  strict.dispose();
  for (const [bands, field] of [
    [[101, 50, 30], 'settings.rashifal.score_bands[0]'],
    [[75, 75, 30], 'settings.rashifal.score_bands[1]'],
    [[75, 50, 60], 'settings.rashifal.score_bands[2]'],
  ]) {
    assert.throws(
      () => ctx.withSettings({ rashifal: { score_bands: bands } }),
      (error) => error instanceof TeistroError && error.field === field,
      field,
    );
  }
  assert.equal(ctx.chart.rashifal(week).baseline, null);
  assert.equal(read.plans, null, 'words only when asked for');

  // Each sign's reading in words (SR-37), rendered by the context.
  const said = ctx.chart.rashifal(week, null, true);
  assert.equal(said.baseline, null);
  assert.equal(said.plans.length, 12);
  for (const plan of said.plans) {
    assert.equal(plan[0].key, 'sdk.reason.gochar.from');
    const saturn = plan.find((item) => item.key === 'sdk.rashifal.saturn');
    assert.ok(saturn, 'Saturn is said for every sign');
    const rendered = ctx.intl.render(saturn.key, saturn.params);
    assert.ok(rendered.text.length > 0 && !rendered.isFallback, saturn.key);
    assert.deepEqual(rendered.warnings, []);
  }

  // Each sign in the reading voice (SR-152): intents with their facts.
  const voiced = ctx.chart.rashifal(week, 'WEEKLY', false, true);
  assert.deepEqual(voiced.readings.map((plan) => plan.rashi), voiced.period.readings.map((one) => one.rashi));
  for (const plan of voiced.readings) {
    assert.equal(plan.period, 'WEEKLY');
    assert.deepEqual(plan.areas.map((area) => area.area), ['WORK', 'MONEY', 'LOVE_FAMILY', 'HEALTH']);
    assert.equal(plan.syllables.length, 9);
    const items = [plan.headline, ...plan.why, ...plan.parts.flatMap((part) => part.items)];
    assert.ok(items.every((item) => item.restsOn.length > 0 && item.intent.startsWith('sdk.voice.rashifal.')));
    for (const item of items) {
      const said = ctx.intl.render(item.intent, item.params);
      assert.ok(!said.isFallback && !said.text.includes('{'), item.intent);
      assert.deepEqual(said.warnings, [], item.intent);
    }
    assert.ok(plan.bestDay === null || plan.bestDay < 7);
    for (const item of items) {
      for (const fact of item.restsOn) {
        if (fact.fact === 'TRANSIT') assert.ok(fact.graha.startsWith('graha.'), fact.graha);
      }
    }
  }
  assert.equal(read.readings, null, 'the reading voice only when asked for');

  // 06:00 at +05:45 is 00:15 UTC on the reference day.
  const six = ctx.chart.rashifal({ ...week, snapshot: { at: 'CLOCK', hour: 6, minute: 0 } });
  assert.ok(Math.abs(six.period.instant - (2461320.5 + 15 / 1440)) < 1e-9);
  // A batch reads each period as it reads alone.
  const { value: [alone], provenance } = ctx.chart.rashifalMany([week]);
  assert.deepEqual({ ...alone, provenance }, ctx.chart.rashifal(week));

  for (const [request, field] of [
    [{ ...week, last: gregorian(3) }, 'rashifal.periods[0].last'],
    [{ ...week, events: ['MARS', 'graha.MARS'] }, 'rashifal.periods[0].events'],
    [{ ...week, spell: [4] }, 'rashifal.periods[0].spell'],
  ]) {
    assert.throws(() => ctx.chart.rashifal(request), (error) => error instanceof TeistroError && error.field === field, field);
  }
  assert.throws(() => ctx.chart.rashifal(week, 'HOURLY'), (error) => error instanceof TeistroError && error.field === 'rashifal.baseline');
  assert.throws(() => ctx.chart.rashifalMany(week), TypeError);
  ctx.dispose();
});

/**
 * A rectification crosses whole: each reading the record names around the
 * chart's instant, catalogue keys in full, a member not asked for `null`,
 * and a bad window refused by the field the caller sent
 * (`03-design/rectification.md`).
 */
test('a chart carries its rectification', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2460482.5;
  assert.equal(ctx.chart.found({ instant, ...at }).rectification, null);

  const only = ctx.chart.found({ instant, ...at, rectification: { purify: { minutes: 20 } } }).rectification;
  assert.equal(only.conception, null, 'not asked, not read');
  assert.equal(only.baseline, null);
  assert.ok(only.purified.intervals.length + only.purified.removed.length > 0);
  assert.ok(Object.isFrozen(only.purified.intervals), 'frozen to its leaves');

  const read = ctx.chart.found({
    instant,
    ...at,
    rectification: {
      conception: {},
      circumstance: { facts: { fatherPresent: false } },
      baseline: {
        uncertaintyMinutes: 30,
        sex: 'MALE',
        events: [{ id: 'wedding', kind: 'MARRIAGE', on: 2469000.5 }, { kind: 'ACCIDENT', on: 2471000.5, heldOut: true }],
      },
    },
  }).rectification;
  assert.equal(read.purified, null);
  // Keys in full, as every other accessor gives them.
  assert.ok(read.conception.moon.moonSign.startsWith('rashi.'));
  assert.ok(read.conception.nisheka.verdict.clauses.every((c) => c.sign.startsWith('rashi.') && c.lagna.startsWith('rashi.')));
  assert.ok(read.circumstance.presentation.lord.startsWith('graha.'));
  assert.deepEqual(read.circumstance.weights.map((w) => w.indication), ['FATHER']);
  const { baseline } = read;
  assert.ok(baseline.candidates.every((c) => c.lagna.startsWith('rashi.') && c.lagnaNakshatra.startsWith('nakshatra.')));
  const notes = baseline.stages.flatMap((stage) => stage.notes);
  assert.deepEqual([...new Set(notes.map((n) => n.kind))].sort(), ['EVENT_FIT', 'REPORTED_TIME', 'TATTVA_SEX']);
  const fit = notes.find((n) => n.kind === 'EVENT_FIT');
  assert.equal(fit.id, 'wedding');
  assert.ok(fit.lords.every((lord) => lord.startsWith('graha.')));
  assert.equal(typeof notes.find((n) => n.kind === 'TATTVA_SEX').admittedMinutes, 'number');
  assert.equal(baseline.eventsHeldOut, 1);
  assert.equal(baseline.holdOut[0].kind, 'ACCIDENT');

  const { svarodaya } = ctx.chart.found({ instant, ...at, rectification: { svarodaya: { minutes: 20 } } }).rectification;
  assert.ok(svarodaya.at.tithi.startsWith('tithi.'));
  assert.ok(svarodaya.runs.slice(1).every((run, k) => run.from === svarodaya.runs[k].to), 'the runs tile the window');
  assert.ok(svarodaya.at.run.from <= instant && instant < svarodaya.at.run.to);

  // The birth-time sensitivity: keys in full, and the lagna's sign read
  // back through the chart a second either side of its nearest change.
  const reference = instant + 30 * 365.25;
  const { sensitivity } = ctx.chart.found({
    instant,
    ...at,
    rectification: { sensitivity: { minutes: 180, dasha: { at: reference } } },
  }).rectification;
  assert.ok(sensitivity.lagnaSign.value.startsWith('rashi.') && sensitivity.lagnaPada.value.nakshatra.startsWith('nakshatra.'));
  assert.deepEqual(sensitivity.vargas.slice(0, 2).map((one) => one.varga), ['varga.D9', 'varga.D10']);
  assert.equal(sensitivity.dasha.system, 'dasha_system.VIMSHOTTARI');
  assert.ok(sensitivity.dasha.lords.value.every((lord) => lord.startsWith('graha.')));
  assert.equal(sensitivity.cusps.length, 12);
  const sign = (when) => Math.floor(ctx.chart.found({ instant: when, ...at }).lagnaDeg / 30);
  for (const [change, side] of [[sensitivity.lagnaSign.earlier, -1], [sensitivity.lagnaSign.later, 1]]) {
    if (change === null) continue;
    assert.ok(Math.abs(Math.abs(change.at - instant) * 1440 - change.minutes) < 1e-6);
    assert.equal(sign(change.at - side / 86400), sign(instant), 'a second inside the change');
    assert.equal((sign(change.at + side / 86400) - sign(instant) + 12) % 12, side === 1 ? 1 : 11, 'a second past it');
  }
  assert.throws(
    () => ctx.chart.found({ instant, ...at, rectification: { sensitivity: { minutes: 30, seedMinutes: 90 } } }),
    (error) => error.field === 'rectification.sensitivity.seedMinutes',
  );

  assert.throws(
    () => ctx.chart.found({ instant, ...at, rectification: { purify: { minutes: 0 } } }),
    (error) => error.field === 'rectification.purify.minutes',
  );
  ctx.dispose();
});

test('a rule set the SDK ships whole is asked by its name, and answers as spelt out', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const date = { year: 1872, month: 1, day: 17 };
  const named = ctx.numerology.profile('Henry Elder', date, 'BASELINE');
  const spelt = ctx.numerology.profile('Henry Elder', date, {
    masters: 'ELEVEN_TWENTY_TWO_THIRTY_THREE',
    nameReduction: 'WHOLE',
    chaldeanCompound: 'LETTER_TOTAL',
    birthReduction: 'DIGIT_SUM',
    nonLatin: 'SKIP',
  });
  assert.deepEqual(named, spelt);
  assert.notEqual(named.baseline, null, 'the baseline engine\'s own numbers come with its rules');

  // The prashna's answer echoes its rules, so the name is held against
  // the record it stands for, asked back spelt out.
  const at = { place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const instant = 2447995.4895833335;
  const byName = ctx.chart.found({ instant, ...at, prashna: { question: { house: 7 }, rules: 'BASELINE' } }).prashna;
  assert.equal(byName.rules.timing, 'BASELINE');
  assert.notEqual(byName.score, null, 'the baseline engine\'s points');
  const spelled = ctx.chart.found({ instant, ...at, prashna: { question: { house: 7 }, rules: byName.rules } }).prashna;
  // Compared as written: an answer's accessors are functions of their own.
  assert.equal(JSON.stringify(spelled), JSON.stringify(byName));
  assert.throws(
    () => ctx.chart.found({ instant, ...at, prashna: { rules: 'BASE' } }),
    (error) => error instanceof TeistroError && error.field === 'prashna.rules',
  );
  ctx.dispose();
});

test('a provenance carries its answer key, the hash its documented fields give', async () => {
  const { createHash } = await import('node:crypto');
  const ctx = context();
  const at = { instants: [2451545.0, 2451546.0], place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 }, utcOffsetSeconds: 20700 };
  const chart = ctx.chart.foundMany(at);
  const key = chart.provenance.answerKey;
  assert.match(key, /^[0-9a-f]{64}$/);
  assert.equal(ctx.chart.foundMany(at).provenance.answerKey, key, 'the same answer, the same key');
  // A chart handed out alone keeps the batch's key: only its content hash is its own.
  assert.equal(chart.at(1).provenance.answerKey, key);
  // Recomputed as `serial-and-the-envelope.md` §3 states it: the SHA-256
  // of the canonical JSON (sorted keys, no whitespace) of the fields named.
  const canonical = (value) =>
    Array.isArray(value)
      ? `[${value.map(canonical).join(',')}]`
      : value !== null && typeof value === 'object'
        ? `{${Object.keys(value).sort().map((k) => `${JSON.stringify(k)}:${canonical(value[k])}`).join(',')}}`
        : JSON.stringify(value);
  const raw = JSON.parse(chart.provenanceJson);
  const { name, version, data_version, data_hashes, tier } = raw.provider;
  const fields = {
    sdk_version: raw.sdk_version,
    calculation_version: raw.calculation_version,
    catalogue_version: raw.catalogue_version,
    settings_hash: raw.settings_hash,
    input_hash: raw.input_hash,
    provider: { name, version, data_version, data_hashes, tier },
    packs: raw.packs,
  };
  assert.equal(createHash('sha256').update(canonical(fields)).digest('hex'), key);
  assert.equal(raw.answer_key, key);
  ctx.dispose();
});

/**
 * The central holidays' pack says what each rule is, and marks a day the
 * moon decides (`03-design/india-central-holidays.md`).
 */
test('a festival pack lists its rules with their values', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN', profile: 'nepali-drik' });
  const { pack, rules } = ctx.almanac.festivalPack('INDIA_CENTRAL');
  assert.equal(pack, 'INDIA_CENTRAL');
  const row = (key) => rules.find((rule) => rule.key === key);
  assert.equal(row('EID_AL_FITR').subjectTo, 'MOON_SIGHTING');
  assert.equal(row('HOLI').meta.kind, 'GAZETTED');
  assert.ok(row('JANMASHTAMI').source.includes('C851'));
  // The fast a text gives (SR-62): Shivaratri's, and the lighter one beside
  // Janmashtami's for one unable.
  const text = ctx.almanac.festivalPack('DHARMASINDHU').rules;
  const [shivaratri] = text.find((rule) => rule.key === 'SHIVARATRI').meta.fast;
  assert.deepEqual([shivaratri.kind, shivaratri.start, shivaratri.end], ['UPAVASA', 'AFTER_EKABHAKTA', 'PARANA']);
  const janmashtami = text.find((rule) => rule.key === 'JANMASHTAMI').meta.fast;
  assert.deepEqual(janmashtami.map((fast) => [fast.kind, fast.ifUnable]), [['UPAVASA', undefined], ['PHALAHARA', true]]);
  const jain = ctx.almanac.festivalPack('JAIN').rules;
  assert.deepEqual(jain.find((rule) => rule.key === 'DASA_LAKSHANA').meta.communities, ['DIGAMBARA']);
  // Asked with about, each described festival renders whole (SR-153).
  assert.equal(ctx.almanac.festivalPack('INDIA_CENTRAL').about, undefined);
  const nepal = ctx.almanac.festivalPack('NEPAL_PANCHANGA', { about: true });
  const tihar = nepal.about.find((said) => said.key === 'TIHAR');
  assert.ok(tihar.sources.length > 0);
  for (const item of [tihar.about, ...tihar.observance, tihar.who]) {
    const rendered = ctx.intl.render(item.key, item.params);
    assert.equal(rendered.isFallback, false, item.key);
    assert.deepEqual(rendered.warnings, [], item.key);
  }
  assert.ok(!nepal.unwritten.includes('TIHAR'));
  assert.throws(() => ctx.almanac.festivalPack(null), TypeError);
  assert.throws(() => ctx.almanac.festivalPack('NO_SUCH_PACK'), (error) => error.field === 'pack.pack');
  ctx.dispose();
});

test('a mundane chart finds its moment and casts the chart there', () => {
  // The Aries ingress of 2024 (USNO, 20 March 03:06 UTC), the new moon
  // before it, an event on record, and the refusal of an event's year.
  // Three minutes, because the wasm build's compact tier puts the Sun
  // up to 5.45″ off (`completion-measured.md`), 2.2 minutes of ingress.
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const place = { latitude: 27.7172, longitude: 85.324 };
  const aries = ctx.chart.mundane({ kind: 'mundane_kind.ARIES_INGRESS', year: 2024, place });
  assert.equal(aries.kind, 'mundane_kind.ARIES_INGRESS');
  assert.ok(Math.abs(aries.instant - (2460389.5 + (3 + 6 / 60) / 24)) < 3 / 1440, String(aries.instant));
  assert.equal(aries.chart.kind, ChartKind.Mundane);
  assert.equal(aries.chart.instant, aries.instant);
  assert.ok(Object.isFrozen(aries) && aries.provenance.inputHash.length > 0);
  const lunation = ctx.chart.mundane({
    kind: 'NEW_MOON_BEFORE_INGRESS',
    year: 2024,
    ingress: 'ARIES_INGRESS',
    place,
  });
  assert.equal(lunation.ingress.kind, 'mundane_kind.ARIES_INGRESS');
  assert.ok(lunation.instant < lunation.ingress.instant);
  const event = ctx.chart.mundane({
    kind: 'mundane_kind.EVENT',
    event: { name: 'A founding', instant: 2451545, source: 'a record' },
    place,
    utcOffsetSeconds: 20700,
  });
  assert.equal(event.chart.kind, ChartKind.Event);
  assert.deepEqual([event.name, event.source, event.instant], ['A founding', 'a record', 2451545]);
  assert.throws(
    () => ctx.chart.mundane({ kind: 'EVENT', year: 2024, place }),
    (error) => error instanceof TeistroError && error.field.startsWith('mundane.'),
  );
});

test('a relocated chart and the astrocartography lines answer their places', () => {
  const ctx = context({ testProvider: false, ephemeris: 'BUILTIN' });
  const moved = ctx.chart.relocated({
    instant: 2447000.25,
    places: [
      { latitudeDeg: 51.5, longitudeDeg: -0.12 },
      { latitudeDeg: 27.7172, longitudeDeg: 85.324 },
    ],
    houseSystem: 'house_system.PLACIDUS',
  });
  assert.equal(moved.places.length, 2);
  for (const place of moved.places) {
    assert.equal(place.cuspsDeg.length, 12);
    assert.equal(place.houseSystem, 'house_system.PLACIDUS');
    assert.ok(Math.abs(place.cuspsDeg[0] - place.ascendantDeg) < 1e-9);
  }
  assert.throws(() => ctx.chart.relocated({ instant: 2447000.25, places: [] }), (error) => error.field === 'relocated.places');
  const map = ctx.chart.astrocartography({ instant: 2447000.25, bodies: ['graha.SUN', 'MOON'], stepDeg: 5 });
  assert.equal(map.lines.length, 8);
  assert.deepEqual(
    map.lines.map((line) => line.angle),
    ['MC', 'IC', 'ASC', 'DSC', 'MC', 'IC', 'ASC', 'DSC'],
  );
  assert.equal(map.lines[0].body, 'graha.SUN');
  assert.ok(map.lines.every((line) => line.points.length > 0));
  assert.ok(Object.isFrozen(map.lines[0].points[0]));
  assert.throws(
    () => ctx.chart.astrocartography({ instant: 2447000.25, stepDeg: 0 }),
    (error) => error.field === 'astrocartography.stepDeg',
  );
});
