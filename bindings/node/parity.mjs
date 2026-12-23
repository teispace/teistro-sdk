// One scenario through the Node binding, printed as the parity report:
// `key<TAB>value` lines, sorted by key. `cargo xtask check-parity` runs
// this and `bindings/dart/bin/parity.dart` and compares what they print,
// so a difference between the two bindings' layers is a failed gate
// rather than something a reader has to notice.
//
// Every value is what this binding's own surface gives: an enum as the
// key it spells, a number formatted to nine decimals, a JSON section as
// its length and its FNV-1a hash, because the point is that the two
// bindings agree, not that they agree with a literal written here.

import { readFileSync } from 'node:fs';
import {
  Body,
  Calendar,
  Context,
  Nakshatra,
  Tithi,
  Yoga,
  Era,
  ianaZone,
  Scale,
  abiVersion,
  buildInfo,
  canonicalFrame,
  catalogueVersion,
  defaultProfile,
  fixedOfJulianDay,
  julianDayOfFixed,
  packFrame,
  sdkVersion,
  unpackFrame,
  ChartLayout,
  DashaSystem,
  Varga,
  decodeDigest,
} from './lib/index.js';

const report = new Map();

/** A number as every binding spells it: nine decimals, never an exponent. */
const number = (value) => (Number.isInteger(value) ? String(value) : value.toFixed(9));
/** A number, or `-` where there is none, as every runner prints it. */
const numberOrDash = (value) => (value === null ? '-' : number(value));
// A natal point as every runner prints it: `LAGNA`, `MIDHEAVEN`, or the
// graha's full key.
const point = (p) => (p.point === 'GRAHA' ? p.graha : p.point);

/** FNV-1a over UTF-8 bytes, so a JSON section can be compared without a parser. */
/** A chart's Black Moon Lilith as the report prints it, or `none`. */
function lilithLine(lilith) {
  if (lilith === null) return 'none';
  return `${lilith.apogee} ${number(lilith.longitudeDeg)} ${number(lilith.latitudeDeg)} ${number(lilith.distanceAu)} ${number(lilith.speedDegPerDay)} ${lilith.house.bhava} ${lilith.placement.bhava}`;
}

function fnv(text) {
  const bytes = new TextEncoder().encode(text);
  let hash = 0x811c9dc5;
  for (const byte of bytes) {
    hash = Math.imul(hash ^ byte, 0x01000193) >>> 0;
  }
  return hash.toString(16).padStart(8, '0');
}

const put = (key, value) => report.set(key, typeof value === 'number' ? number(value) : String(value));

/**
 * One plan as the report prints it under `key`: its count, then each item
 * as its key and what `sdk`'s locale engine says for it.
 */
const putPlan = (sdk, key, items) => {
  put(`${key}-count`, items.length);
  items.forEach((item, n) => {
    put(`${key}-${n}`, `${item.key}: ${sdk.intl.render(item.key, item.params).text}`);
  });
};

/**
 * A local day's every field, under the same keys for a chart's day and an
 * almanac's, because the two layers hand back one record.
 */
const putDay = (prefix, day) => {
  put(`${prefix}-vara`, day.vara);
  put(`${prefix}-sunrise`, day.sunrise);
  put(`${prefix}-sunset`, day.sunset);
  put(`${prefix}-next-sunrise`, day.nextSunrise);
  put(`${prefix}-date`, `${day.date.year}-${day.date.month}-${day.date.day}`);
  put(`${prefix}-calendar`, day.date.calendar);
  put(`${prefix}-era`, day.date.era ?? 'none');
  put(`${prefix}-era-year`, day.date.eraYear);
  put(`${prefix}-resolution`, day.date.resolution);
  put(`${prefix}-polar`, day.polar === null ? 'none' : `${day.polar.kind}/${day.polar.policy}`);
  put(
    `${prefix}-convention`,
    day.air !== null
      ? `${day.convention} ${number(day.air.pressureHpa)} hPa ${number(day.air.temperatureC)} C`
      : (day.convention ?? `custom ${number(day.customAltitudeDeg)}`),
  );
};

// ── The library itself ─────────────────────────────────────────────────
put('abi', abiVersion());
put('sdk', sdkVersion());
put('catalogue-version', catalogueVersion());
put('default-profile', defaultProfile());
put('build-sdk', buildInfo.sdk);
put('build-abi', buildInfo.abi);
put('build-catalogue', buildInfo.catalogue);
put('build-commit', buildInfo.commit);
put('build-dirty', buildInfo.dirty);
put('build-target', buildInfo.target);

// ── A context ──────────────────────────────────────────────────────────
const ctx = new Context({ profile: 'nepali-drik', locale: 'ne-Deva-NP', testProvider: true });
put('profile', ctx.profile);
put('locale', ctx.intl.locale);
put('settings-hash', ctx.settingsHash);
put('settings-fnv', fnv(ctx.settingsJson));

// ── The calendars ──────────────────────────────────────────────────────
const gregorian = (year, month, day) => ({
  calendar: Calendar.Gregorian,
  year,
  eraYear: 0,
  month,
  day,
  resolution: 'DEFINED',
  computedMonth: 0,
  computedDay: 0,
});
const date = gregorian(2015, 4, 14);
const bs = ctx.calendar.convert(date, Calendar.BikramSambat);
put('bs-year', bs.year);
put('bs-month', bs.month);
put('bs-day', bs.day);
put('bs-era', bs.era);
put('bs-era-year', bs.eraYear);
put('bs-resolution', bs.resolution);
const fixed = ctx.calendar.fixedOf(date);
put('fixed', fixed);
put('weekday', ctx.calendar.weekdayOf(date));
put('month-length', ctx.calendar.monthLength(Calendar.Gregorian, 2024, 2));
put('is-leap', ctx.calendar.isLeap(Calendar.Gregorian, 2024));
{
  const jestha = { ...gregorian(2050, 2, 32), calendar: Calendar.BikramSambat };
  const added = ctx.calendar.add(jestha, { years: 32 });
  put('bs-add', `${added.year}-${added.month}-${added.day}`);
  const age = ctx.calendar.between(jestha, added);
  put('bs-between', `${age.years} ${age.months} ${age.days}`);
  // The Kirat Yele Sambat (SR-96): Magh 1, 2082 BS opened 5086 and the day
  // before closed 5085.
  const yele = (y, m, d) => ctx.calendar.inEra(ctx.calendar.convert(gregorian(y, m, d), Calendar.BikramSambat), Era.KiratYele);
  const magh = yele(2026, 1, 15);
  put('bs-kirat-yele', `${magh.era} ${magh.eraYear} ${yele(2026, 1, 14).eraYear}`);
  const pack = ctx.almanac.festivalPack('INDIA_CENTRAL');
  put('india-pack', `${pack.rules.length} ${pack.rules[0].key}`);
}
put('jd-of-fixed', julianDayOfFixed(fixed));
const back = fixedOfJulianDay(2457126.75);
put('fixed-of-jd', back.value);
put('fraction-of-jd', back.fraction);

// ── Time ───────────────────────────────────────────────────────────────
const civil = {
  date: gregorian(1986, 1, 1),
  time: { hour: 0, minute: 20, second: 0, hasTime: true, nanos: 0 },
};
const zone = { kind: 'IANA', offsetSeconds: 0, longitudeDeg: 0, zone: 'Asia/Kathmandu' };
const resolved = ctx.time.resolve(civil, zone);
put('resolve-jd', resolved.instantJdUtc);
put('resolve-offset', resolved.offsetSeconds);
put('resolve-era', resolved.era);
put('resolve-source', resolved.source);
put('resolve-time-known', resolved.timeKnown);
put('resolve-tzdb', resolved.tzdbVersion);
put('resolve-warnings', resolved.warnings.length);
const civilBack = ctx.time.civilOf(resolved.instantJdUtc, zone, Calendar.Gregorian);
put('civil-year', civilBack.civil.date.year);
put('civil-minute', civilBack.civil.time.minute);
put('civil-offset', civilBack.resolution.offsetSeconds);
const tt = ctx.time.convert(2451544.5, Scale.Utc, Scale.Tt);
put('tt-jd', tt.jd);
put('tt-delta-t', tt.deltaTSeconds);
put('tt-delta-t-source', tt.deltaTSource);
put('tt-delta-t-model', tt.deltaTModel);
const delta = ctx.time.deltaT(2451544.5);
put('delta-t-seconds', delta.seconds);
put('delta-t-source', delta.source);

// ── Keys ───────────────────────────────────────────────────────────────
const id = ctx.keys.id('graha.SUN');
put('key-id', id);
put('key-name', ctx.keys.name(id));
try {
  ctx.keys.id('graha.SUNN');
  put('refusal', 'none');
} catch (error) {
  put('refusal-status', error.status);
  put('refusal-detail', error.detail);
  put('refusal-hint-names-sun', error.hint.includes('SUN'));
}

// ── The locale engine ──────────────────────────────────────────────────
const rendered = ctx.intl.render('sdk.reason.grahaInBhava', {
  graha: { $entity: 'graha.JUPITER' },
  bhava: 7,
});
put('render-fnv', fnv(rendered.text));
put('render-length', [...rendered.text].length);
put('render-resolved-from', rendered.resolvedFrom);
put('render-fallback', rendered.isFallback);
// A rendered message's parts, which is what a rich renderer walks.
// `sdk.reason.lordship` is one of the two shipped messages carrying
// `{#b}`; the plain one beside it holds every binding to the rule that
// no markup means the one text part, made rather than carried.
const partShape = (parts) =>
  parts
    .map((part) =>
      part.type === 'text'
        ? `text:${part.value}`
        : `${part.kind}:${part.name}(${Object.entries(part.options)
            .sort()
            .map(([name, value]) => `${name}=${value}`)
            .join(',')})`,
    )
    .join('|');
const rich = ctx.intl.render('sdk.reason.lordship', {
  graha: { $entity: 'graha.JUPITER' },
  bhava: 5,
});
put('render-rich-parts', partShape(rich.parts));
put('render-plain-parts', partShape(rendered.parts));
put('has-message', ctx.intl.has('sdk.reason.grahaInBhava'));
put('has-missing-message', ctx.intl.has('sdk.nope.missing'));
put('transliterated', ctx.intl.transliterate('सूर्य बृहस्पति'));
put('entity-sun-name', ctx.intl.entity('graha.SUN').name);
put('entity-sun-iast', ctx.intl.entity('graha.SUN').iast);
put('entity-sun-glyph', ctx.intl.entity('graha.SUN').glyph);
put('entity-sun-gender', ctx.intl.entity('graha.SUN').gender);
put(
  'message-graha-in-bhava',
  ctx.intl.messages.sdk.reason.grahaInBhava({ graha: 'graha.JUPITER', bhava: 7 }),
);
put(
  'message-bs-date',
  ctx.intl.messages.sdk.calendar.bikramSambat.date.long({ day: 1, monthName: 'बैशाख', year: 2072 }),
);

const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };

// ── Positions ──────────────────────────────────────────────────────────
const frame = canonicalFrame();
put('frame-centre', frame.centre);
put('frame-coordinates', frame.coordinates);
put('frame-bits', packFrame(frame));
put('frame-round-trip', unpackFrame(packFrame(frame)).centre === frame.centre);
const positions = ctx.positions({
  instants: [2451545.0, 2451546.0],
  bodies: [Body.Sun, Body.Moon, Body.Mars],
});
put('cells', positions.cells.length);
put('positions-scale', positions.scale);
put('positions-bodies', positions.bodies.join(','));
for (let i = 0; i < positions.cells.length; i += 1) {
  const instant = Math.floor(i / positions.bodies.length);
  const body = i % positions.bodies.length;
  const cell = positions.at(instant, body);
  put(`cell-${i}-lon`, cell.longitude);
  put(`cell-${i}-lat`, cell.latitude);
  put(`cell-${i}-dist`, cell.distance);
  put(`cell-${i}-lon-speed`, cell.longitudeSpeed);
  put(`cell-${i}-status`, cell.status);
}
put('steps', positions.steps.map((step) => `${step.name}:${step.implementation}`).join(','));
put('provenance-fnv', fnv(positions.provenanceJson));
put('provenance-profile', positions.provenance.profile);
put('provenance-settings-hash', positions.provenance.settingsHash);
put('provenance-provider-frame', positions.provenance.provider.frame);

// ── The chart the topocentric profile founds ───────────────────────────
// The scenario above runs under `nepali-drik`, whose frame is
// **topocentric** — inherited from the baseline engine, and what every
// recorded chart in the corpus is. Until the completion's centre step
// this could not found a chart at all, and the refusal was what the three
// bindings compared. Now the chart itself is, which is the stronger
// comparison: the step runs per body, per instant, inside the library, so
// three bindings agreeing on its output is three bindings agreeing on the
// whole of it.
const placed = ctx.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700 });
put('chart-under-topocentric', 'founded');
put('topocentric-steps', placed.batch.steps.join(','));
put('topocentric-lagna', placed.lagnaDeg);
placed.grahas.forEach((graha, j) => {
  put(`topocentric-graha-${j}`, graha.graha);
  put(`topocentric-graha-${j}-lon`, graha.longitudeDeg);
  put(`topocentric-graha-${j}-lat`, graha.latitudeDeg);
  put(`topocentric-graha-${j}-speed`, graha.speedDegPerDay);
});

// ── A chart founded on a classical astronomy ───────────────────────────
// The Surya Siddhanta by name: the text's zodiac, places, Lagna and day
// (docs/03-design/classical-chart.md), which every binding reaches through
// the selector and must read back alike, deviation and all.
const classical = new Context({
  profile: 'surya-siddhanta',
  ephemeris: 'SURYA_SIDDHANTA',
});
const text = classical.chart.found({ instant: 2447995.4895833335, place, utcOffsetSeconds: 20700 });
put('classical-steps', text.batch.steps.join(','));
put('classical-lagna', text.lagnaDeg);
put('classical-sunrise', text.day.sunrise);
put('classical-deviation', `${text.provenance.deviation.model}: ${text.provenance.deviation.detail}`);
text.grahas.forEach((graha, j) => put(`classical-graha-${j}-lon`, graha.longitudeDeg));
classical.dispose();

// ── A chart and an almanac, under a geocentric profile ─────────────────
// Everything after this runs on the SDK's own default profile, which is
// geocentric, so that the two centres are both exercised.
// A layout of the consumer's own, registered on the context the charts are
// drawn under: the South Indian row renamed, as every runner registers it
// (`03-design/chart-geometry.md` §7f).
const shipped = new Context({ testProvider: true });
const kerala = { ...shipped.chart.layout('SOUTH_INDIAN'), key: 'ACME_KERALA' };
shipped.dispose();
// A dasha system of the consumer's own, the same definition every runner
// registers: a backward count, a two-nakshatra window, an offset, a savana
// year and a depth of two (`03-design/dasha-kernels.md`).
const parityDasha = JSON.parse('{"kernel":"UDU","key":"ACME_PARITY","sources":["the parity scenario"],"lords":[{"graha":"SUN","years":5},{"graha":"MOON","years":10},{"graha":"MARS","years":7},{"graha":"MERCURY","years":12}],"reference":"MULA","count":"TO_REFERENCE","span":2,"offset":1,"repeats":true,"year_length":"SAVANA_360","depth":2}');
const geo = new Context({
  profile: 'parashari-classical',
  locale: 'ne-Deva-NP',
  testProvider: true,
  layouts: [kerala],
  dashaSystems: [parityDasha],
});
put('geo-profile', geo.profile);
put('geo-settings-hash', geo.settingsHash);

// ── Charts ─────────────────────────────────────────────────────────────
// Two instants, so a per-chart section that ran charts-outermost the
// wrong way round shows up as the second chart's values in the first's
// place rather than as nothing at all.
// **Two divisional charts asked for**, and two rather than one because
// the layout is charts outermost then charts asked for: one varga over
// two instants and one instant over two vargas are the same number of
// rows, and only asking for two of each can catch a transposed stride.
const charts = geo.chart.foundMany({
  instants: [2460482.5, 2460600.25],
  place,
  utcOffsetSeconds: 20700,
  vargas: [Varga.D9, Varga.D10],
  dashas: [
    DashaSystem.Vimshottari,
    DashaSystem.Chara,
    DashaSystem.Kalachakra,
    DashaSystem.ReleasingFortune,
    DashaSystem.Profection,
    DashaSystem.Firdaria,
    DashaSystem.Decennials,
    'dasha_system.ACME_PARITY',
  ],
  // A grid of the founded chart, a grid of a divisional one, and the wheel:
  // straight edges, a divisional chart's own lagna, arcs, marks and the
  // rounded coordinates the wheel's trigonometry leaves.
  drawings: [
    { layout: ChartLayout.NorthIndian, varga: Varga.D1 },
    { layout: ChartLayout.SouthIndian, varga: Varga.D9 },
    { layout: ChartLayout.WesternWheel, varga: Varga.D1 },
    { layout: 'chart_layout.ACME_KERALA', varga: Varga.D9 },
  ],
  // Every drawing written as SVG too, so the four agree on the bytes.
  theme: 'DARK',
  // The text-written rules and the longevity readings, so the four agree on
  // what every chart answers by rule.
  rules: {
    shipped: ['NABHASAS'],
    longevity: true,
    ayurdaya: { enemy_exempt: 'mars', enmity: 'compound', rising: 'every' },
  },
  // Every composer, so the four agree on what every chart *says* and not
  // only on what it computes (`03-design/plans-at-the-boundary.md`).
  interpret: {
    placements: true,
    readings: true,
    strength: true,
    houses: true,
    positions: true,
    aspects: true,
    conditions: true,
    karakas: true,
  },
  aspects: true,
  points: true,
  houses: true,
  ashtakavarga: true,
  vimshopaka: true,
  vaiseshikamsa: true,
  dashaPhala: true,
  jaimini: true,
  avakahada: true,
  moment: true,
  outerPlanets: true,
  gochar: { instants: [2460676.5, 2460736.5], ashtakavarga: true },
  hits: { from: 2460676.5, to: 2460736.5, grahas: ['SUN', 'MERCURY', 'SATURN'], aspects: [0, 90, 180], orbDeg: 2 },
  sadeSati: { from: 2460676.5, to: 2464329, reckoning: 'DEGREE', spells: [4, 7, 8] },
  kp: { number: 74, anyAyanamsha: true },
  fortitudes: {
    dignities: { sectRule: 'DAYLIGHT', rules: { terms: 'EGYPTIAN', triplicities: 'PTOLEMY' }, scores: { peregrine: 0 } },
    rules: { beamsDeg: 15, combustionInSign: false, partile: { WITHIN: { orbDeg: 1 } }, siege: { WITHIN: { spanDeg: 30 } } },
    scores: { regulus: 5 },
    almuten: { fortune: 'REVERSED_BY_NIGHT' },
  },
  lots: { fortune: 'REVERSED_WHILE_MOON_UP' },
  considerations: { moonLateFromDeg: 25 },
  perfection: { house: 7, rules: { horizonDays: 120 } },
  prashna: { question: { house: 7, number: 14, tense: 'FUTURE' }, rules: { score: 'BASELINE', graded: 'TAJIKA' } },
  remedies: { at: 2460676.5, rules: { shanti: { rik: 'YAJNAVALKYA' } } },
  // Two instants, the verses' own motion, a name and every cell the front
  // passes.
  sarvatobhadra: {
    instants: [2460676.5, 2460776.5],
    motion: 'SUN',
    name: { letter: 'र', vowel: 'A' },
    rules: { front: 'EVERY_CELL' },
  },
  // Three years under the practice's rule.
  tithiPravesha: { through: 3 },
  // The second year's months, each founded at birth and its lord read.
  masaPravesha: { year: 2, place: 'birth' },
  dossier: { sections: ['CHART', 'NOW', 'GRAHAS', 'VARGAS', 'DASHAS', 'RULES', 'GOCHAR'], at: 2460676.5, dashaDepth: 2, utcOffsetSeconds: 20700 },
  // A varshphal list with the book's structure and none of its numbers:
  // year y sends natal house h to h + y − 1, round the twelve.
  lalkitab: {
    cycle: { planet: 'graha.VENUS', year: 17 },
    year: 43,
    varshphal: { rows: Array.from({ length: 120 }, (_, y) => Array.from({ length: 12 }, (_, h) => ((h + y) % 12) + 1)) },
  },
  rectification: {
    purify: { minutes: 20 },
    conception: {},
    circumstance: { facts: { fatherPresent: false } },
    baseline: {
      uncertaintyMinutes: 30,
      sex: 'MALE',
      events: [
        { kind: 'MARRIAGE', on: 2469000.5 },
        { kind: 'ACCIDENT', on: 2471000.5, heldOut: true },
      ],
    },
    svarodaya: { minutes: 20 },
    sensitivity: { minutes: 20, dasha: { at: 2469000.5 } },
  },
  westernAspects: {
    aspects: ['CONJUNCTION', 'SEXTILE', 'SQUARE', 'TRINE', 'QUINCUNX', 'OPPOSITION'],
    orbs: {
      model: 'MOIETIES',
      orbs: [
        ['SUN', 17], ['MOON', 12.5], ['MERCURY', 7], ['VENUS', 8], ['MARS', 7.5],
        ['JUPITER', 12], ['SATURN', 10], ['URANUS', 5], ['NEPTUNE', 5], ['PLUTO', 5],
      ].map(([graha, orbDeg]) => ({ graha, orbDeg })),
    },
  },
  // Leo's nine under his orbs, a stellium of three.
  westernConfigurations: {},
  parallels: { orbDeg: 1.5 },
  antiscia: { cusps: {} },
  midpoints: { orbDeg: 1.5 },
  westernHouses: {},
  harmonic: { number: 5 },
  matching: {
    partner: { instant: 2451545.25, place: { latitude: -33.87, longitude: 151.21, altitude: 0 }, utcOffsetSeconds: 36000 },
    partnerRole: 'BRIDE',
    rules: { bhakootLift: 'GARGA' },
    porutham: { lordsFriendship: 'ONE_WAY' },
    kuja: { houses: 'WITH_SECOND', from: 'LAGNA_MOON_VENUS' },
  },
  synastry: {
    partner: { instant: 2451545.25, place: { latitude: -33.87, longitude: 151.21, altitude: 0 }, utcOffsetSeconds: 36000 },
    aspects: ['CONJUNCTION', 'SQUARE', 'TRINE', 'OPPOSITION'],
    zodiac: 'CHARTS',
    parallels: { orbDeg: 1.5 },
    antiscia: { orbs: { model: 'LEO' } },
    midpoints: { orbDeg: 1.5 },
    composite: true,
    davison: true,
  },
  progressions: {
    at: 2470000.5,
    year: 'NOON_SIDEREAL_TIME',
    angles: 'SOLAR_ARC_LONGITUDE',
    direction: 'NAIBOD',
    contacts: {
      from: 2462000.5,
      to: 2465652.5,
      grahas: ['MOON', 'SUN'],
      points: ['LAGNA', 'MIDHEAVEN', 'MARS', 'VENUS'],
      aspects: [0, 45, 90, 135, 180],
      parallels: { orbDeg: 1.5 },
      mutual: true,
    },
  },
  shadbala: true,
  bhavaBala: true,
  state: true,
});
put('chart-varga-count', charts.vargaCount);
put('chart-drishti-table', charts.drishtiTable);
put('chart-count', charts.length);
put('chart-kind', charts.kind);
put('chart-place-lat', charts.place.latitude);
put('chart-place-lon', charts.place.longitude);
put('chart-model-fnv', fnv(charts.model));
put('chart-steps', charts.steps.join(','));
put('chart-provenance-fnv', fnv(charts.provenanceJson));
put('chart-provenance-profile', charts.provenance.profile);
put('chart-graha-count', charts.decoded.grahaCount);

/** A clause as every runner prints it: 1 held, 0 not. */
const flag = (value) => (value ? 1 : 0);

/** A pair as every runner writes it, the degrees rounded alike. */
function pairSaid(p) {
  return `${p.faster}>${p.slower}:${p.drishti}:${p.yoga ?? '-'}:${p.apartDeg.toFixed(6)}`;
}

/** A yoga that held, and what made it; `-` wherever there is none. */
function heldSaid(h) {
  return [
    h.yoga,
    h.through ?? '-',
    h.entering ?? '-',
    h.between === null ? '-' : 'pair',
    h.legs === null ? '-' : h.legs.map(pairSaid).join('/'),
    h.afflictions === null
      ? '-'
      : [h.afflictions.lagnesha, h.afflictions.karyesha]
          .map((clauses) => (clauses.length === 0 ? 'none' : clauses.join('+')))
          .join('/'),
  ].join(':');
}

/** One matter's Tajika yogas, each row under `at`. */
function matterSaid(at, m) {
  put(at, `${m.sign} ${m.lagnesha}>${m.karyesha} ${m.sameLord}`);
  put(`${at}-pair`, m.between === null ? '-' : pairSaid(m.between));
  put(`${at}-unanswered`, m.unanswered.join(','));
  put(`${at}-held`, m.held.map(heldSaid).join(' '));
}

/**
 * A chart read as a birth time to rectify, as every runner prints it under
 * `prefix`: the purifier's runs, the conception, the circumstances and the
 * baseline's cascade.
 */
function putRectification(prefix, read) {
  const list = (values) => values.join(',') || '-';
  const some = (value) => (value === null ? '-' : `${value}`);
  const verdict = (one) =>
    `${one.pure} ${list(one.clauses.map((c) => `${c.purifier}:${c.reference}:${c.sign}:${c.lagna}:${c.house}:${c.held}:${c.counted}`))}`;
  const { purified, conception, circumstance, baseline } = read;
  put(
    `${prefix}-purified`,
    `${purified.grid.cells} ${number(purified.grid.stepDays)} ${purified.intervals.length} ${purified.removed.length} ${list(purified.edges.map(number))}`,
  );
  [...purified.intervals, ...purified.removed].forEach((run, k) =>
    put(`${prefix}-purified-${k}`, `${number(run.from)} ${number(run.to)} ${verdict(run.verdict)}`),
  );
  const { pranapadaHouse, nisheka, moon } = conception;
  const { written } = nisheka.count.span;
  put(
    `${prefix}-conception`,
    `${number(conception.birth)} ${pranapadaHouse.house} ${pranapadaHouse.auspicious} ${number(nisheka.count.instant)} ${written.months}:${written.days}:${written.ghatis}:${written.palas} ${number(nisheka.lagnaDeg)} ${verdict(nisheka.verdict)}`,
  );
  put(
    `${prefix}-conception-moon`,
    `${moon.predicted.dvadashamsha} ${moon.predicted.sign} ${some(moon.predicted.nakshatra)} ${moon.moonSign} ${some(moon.moonNakshatra)} ${moon.signAgrees} ${some(moon.nakshatraAgrees)} ${moon.rising} ${moon.predictedPart} ${moon.bornByDay} ${moon.partAgrees} ${number(moon.risenFraction)} ${number(moon.elapsedFraction)} ${number(pranapadaHouse.pranapadaDeg)}`,
  );
  const { father, presentation, lamp, attending } = circumstance;
  put(
    `${prefix}-circumstance`,
    `${father.moonAspect} ${father.unseen} ${father.saturnRising} ${father.marsSetting} ${father.moonHemmed} ${father.away} ${some(father.whereabouts)} ${father.sunHouse} ${circumstance.sky.lordRetrograde}`,
  );
  put(
    `${prefix}-circumstance-birth`,
    `${presentation.by} ${presentation.rising} ${presentation.lord} ${presentation.lordRetrograde} ${presentation.foretold} ${number(lamp.oil)}:${lamp.oilLevel} ${number(lamp.wick)}:${lamp.wickLevel} ${list(attending.between)} ${list(attending.visible)} ${attending.inside} ${attending.outside}`,
  );
  put(`${prefix}-circumstance-weights`, list(circumstance.weights.map((w) => `${w.indication}:${w.agrees}`)));
  put(
    `${prefix}-baseline`,
    `${number(baseline.window.from)} ${number(baseline.window.to)} ${number(baseline.sunrise)} ${list(baseline.intervals.map((at) => `${number(at.from)}:${number(at.to)}`))} ${number(baseline.intervalWidthMinutes)} ${number(baseline.resolutionMinutes)} ${number(baseline.suggested)} ${number(baseline.concentration)} ${baseline.candidates.length} ${baseline.eventsUsed} ${baseline.eventsHeldOut}`,
  );
  const note = (one) => {
    switch (one.kind) {
      case 'TATTVA_SEX':
        return `TATTVA_SEX:${one.sex}:${number(one.admittedMinutes)}:${one.penalised}:${one.of}`;
      case 'REPORTED_TIME':
        return `REPORTED_TIME:${one.accuracy}:${number(one.uncertaintyMinutes)}`;
      case 'EVENT_FIT':
        return `EVENT_FIT:${one.event}:${some(one.id)}:${one.eventKind}:${list(one.lords)}:${number(one.contribution)}`;
    }
  };
  baseline.stages.forEach((stage, k) =>
    put(
      `${prefix}-baseline-stage-${k}`,
      `${stage.stage} ${stage.applied} ${stage.flat} ${number(stage.resolutionMinutes)} ${list(stage.notes.map(note))}`,
    ),
  );
  const [best] = baseline.candidates;
  if (best !== undefined) {
    put(
      `${prefix}-baseline-best`,
      `${number(best.at)} ${number(best.probability)} ${number(best.logPosterior)} ${best.lagna} ${best.lagnaNakshatra}`,
    );
  }
  baseline.holdOut.forEach((held, k) =>
    put(
      `${prefix}-baseline-held-${k}`,
      `${held.event} ${held.kind} ${number(held.scoreAtFit)} ${number(held.baseline)} ${held.supported}`,
    ),
  );
  const { at, runs } = read.svarodaya;
  const runSaid = (one) => `${number(one.from)} ${number(one.to)} ${one.nadi} ${one.turn} ${one.tattva} ${one.sex}`;
  put(
    `${prefix}-svarodaya`,
    `${number(at.sunrise)} ${number(at.nextSunrise)} ${at.tithi} ${at.sunriseNadi} ${number(at.junctions[0])}:${number(at.junctions[1])} ${runs.length}`,
  );
  put(`${prefix}-svarodaya-at`, runSaid(at.run));
  runs.forEach((one, k) => put(`${prefix}-svarodaya-${k}`, runSaid(one)));
  const moved = read.sensitivity;
  const fact = (one, spell) => {
    const side = (change) => (change === null ? '-' : `${number(change.at)}:${number(change.minutes)}:${spell(change.to)}`);
    return `${spell(one.value)} ${side(one.earlier)} ${side(one.later)}`;
  };
  const sign = (rashi) => rashi;
  const pada = (one) => `${one.nakshatra}/${one.pada}`;
  put(
    `${prefix}-sensitivity`,
    `${number(moved.birth)} ${number(moved.span.from)} ${number(moved.span.to)} ${number(moved.precisionSeconds)} ` +
      `${moved.grid.cells} ${number(moved.grid.stepDays)}`,
  );
  put(`${prefix}-sensitivity-lagna-sign`, fact(moved.lagnaSign, sign));
  put(`${prefix}-sensitivity-lagna-pada`, fact(moved.lagnaPada, pada));
  put(`${prefix}-sensitivity-moon-pada`, fact(moved.moonPada, pada));
  moved.vargas.forEach((one) => put(`${prefix}-sensitivity-${one.varga}`, fact(one.lagna, sign)));
  if (moved.dasha !== null) {
    put(
      `${prefix}-sensitivity-dasha`,
      `${number(moved.dasha.at)} ${moved.dasha.system} ${fact(moved.dasha.lords, (lords) => lords.join(',') || '-')}`,
    );
  }
  moved.cusps.forEach((one) => put(`${prefix}-sensitivity-cusp-${one.house}`, fact(one.sign, sign)));
}

/** An Ashta Koota as every runner prints it, under `prefix`. */
function putAshta(prefix, matched) {
  const readingText = (r) => {
    switch (r.koota) {
      case 'koota.VASHYA':
        return r.relation;
      case 'koota.TARA':
        return `${r.brideToGroom} ${r.groomToBride}`;
      case 'koota.YONI':
        return `${r.bride} ${r.groom} ${r.relation}`;
      case 'koota.GRAHA_MAITRI':
        return `${r.bride} ${r.groom} ${r.relation} ${flag(r.lifted)}`;
      case 'koota.GANA':
        return `${r.bride} ${r.groom} ${flag(r.dosha)} ${flag(r.lifted)}`;
      case 'koota.BHAKOOT': {
        const e = r.exceptions;
        return [r.apart, r.dosha ?? 'NONE', e.oneLord, e.lordsFriends, e.navamshaLordsFriends, e.taraPure, e.vashya, r.lifted]
          .map((cell) => (typeof cell === 'boolean' ? flag(cell) : cell))
          .join(' ');
      }
      case 'koota.NADI':
        return `${r.bride} ${r.groom} ${flag(r.dosha)} ${flag(r.lifted)}`;
      default:
        return `${r.bride} ${r.groom}`;
    }
  };
  put(`${prefix}-matching`, number(matched.total));
  matched.kootas.forEach((row) =>
    put(
      `${prefix}-matching-${row.reading.koota}`,
      `${number(row.points)} ${number(row.maxPoints)} ${readingText(row.reading)}`,
    ),
  );
}

/** Ten considerations as every runner prints them, under `prefix`. */
function putPorutham(prefix, ten) {
  const e = ten.exception;
  put(
    `${prefix}-porutham`,
    `${ten.agreeing} ${ten.chiefAgreeing} ${flag(e.oneLord)} ${flag(e.lordsFriendly)} ${flag(e.opposite)}`,
  );
  const tenText = (r) => {
    switch (r.koota) {
      case 'koota.TARA':
        return `${r.count} ${r.rule}`;
      case 'koota.GANA':
        return `${r.bride} ${r.groom} ${flag(r.diminished)}`;
      case 'koota.MAHENDRA':
      case 'koota.STREE_DEERGHA':
        return `${r.count}`;
      case 'koota.YONI':
        return `${r.bride} ${r.groom} ${flag(r.hostile)}`;
      case 'koota.BHAKOOT':
        return `${r.apart}`;
      case 'koota.GRAHA_MAITRI':
        return `${r.bride} ${r.groom} ${flag(r.brideCallsFriend)} ${flag(r.groomCallsFriend)}`;
      case 'koota.VASHYA':
        return `${flag(r.brideToGroom)} ${flag(r.groomToBride)}`;
      case 'koota.VEDHA':
        return `${flag(r.pierced)}`;
      default:
        return `${r.bride} ${r.groom}`;
    }
  };
  ten.considerations.forEach((row) =>
    put(`${prefix}-porutham-${row.reading.koota}`, `${flag(row.agrees)} ${flag(row.lifted)} ${tenText(row.reading)}`),
  );
}

// Two pairs of names, as every runner asks them: a Devanagari pair whose
// groom's syllable is Abhijit's, placed in Shravana, and an IAST pair.
for (const [n, [bride, groom, rules]] of [
  ['प्रिया', 'ज़ोया', { name: { abhijit: 'SHRAVANA' }, koota: { nadiDosha: 'MIDDLE_ONLY' } }],
  ['kṛṣṇā', 'śyāma', { name: { latin: 'IAST' }, porutham: { deerghaBeyond: 'SEVENTH' } }],
].entries()) {
  const read = ctx.matching.naam(bride, groom, rules);
  for (const [who, name] of [['bride', read.bride], ['groom', read.groom]]) {
    put(`naam-${n}-${who}`, `${name.cell} ${name.nakshatra ?? 'NONE'} ${name.quarter} ${name.varga}`);
  }
  put(`naam-${n}-varga`, `${read.varga.bride} ${read.varga.groom} ${read.varga.relation}`);
  putAshta(`naam-${n}`, read.ashta);
  putPorutham(`naam-${n}`, read.porutham);
}

// A child named by the cakra, as every runner asks it: Makara's
// syllables, three names read under CASUAL and checked against Ardra's
// third pada, a Krittika birth's names, and a book loaded and suggested
// from, with one refusal.
{
  const star = (member) => member ?? 'NONE';
  const rows = (clauses) => clauses.rows.map((row) => `${row.clause}:${flag(row.holds)}:${row.source}`).join(',');
  ctx.naming.syllables({ of: 'RASHI', rashi: 'CAPRICORN' }).forEach((one, i) => {
    const initials = one.initials.map((initial) => `${initial.devanagari}:${initial.by}`).join(',');
    put(
      `naming-syllables-${i}`,
      `${one.cell} ${star(one.nakshatra)} ${one.pada ?? 'NONE'} ${one.rashi} ${one.devanagari} ${one.iast} ${one.varga} ${initials}`,
    );
  });
  ctx.naming.read(['राम', 'Shiva', 'ऐश्वर्य'], { name: { latin: 'CASUAL' } }).forEach((one, i) => {
    if (one.refused !== null) {
      put(`naming-read-${i}`, `refused ${one.refused.field}`);
      return;
    }
    put(`naming-read-${i}`, `${flag(one.reading.ambiguous)} ${one.reading.readings.length}`);
    one.reading.readings.forEach((reading, j) => {
      const s = reading.syllable;
      put(
        `naming-read-${i}-${j}`,
        `${reading.spelled} ${s.cell} ${star(s.nakshatra)} ${s.quarter} ${s.varga} ${reading.rashi} ${reading.clauses.syllables} ${reading.clauses.counted} ${rows(reading.clauses)}`,
      );
    });
  });
  ctx.naming.check(['चूडामणि', 'गणेश', 'ऐश्वर्य'], { nakshatra: 'ARDRA', pada: 3 }).forEach((one, i) => {
    const c = one.check;
    put(
      `naming-check-${i}`,
      c === null
        ? `refused ${one.refused.field}`
        : `${c.read.cell} ${c.prescribed.cell} ${flag(c.sameStar)} ${flag(c.samePada)} ${flag(c.bySubstitute)} ${c.clauses.syllables}`,
    );
  });
  const names = ctx.naming.of({ nakshatra: 'KRITTIKA', pada: 1 });
  put('naming-of', `${names.syllable.cell} ${names.syllable.devanagari} ${names.deity}`);
  const loaded = ctx.naming.load({
    names: [{ devanagari: 'गणेश', sex: 'MALE' }, { devanagari: 'गीता', sex: 'FEMALE' }, { devanagari: 'गोपाल' }, { devanagari: 'औषधि' }],
  });
  const refused = loaded.refused.map((one) => `${one.index}:${one.error.field}`).join(',');
  put('naming-load', `${loaded.book} ${loaded.names} ${refused}`);
  const found = ctx.naming.suggest(loaded.book, { nakshatra: 'ARDRA', pada: 3 }, {}, { finalA: 'SILENT' });
  put('naming-suggest-prescribed', `${found.prescribed.cell} ${found.prescribed.devanagari}`);
  found.names.forEach((one, k) => {
    put(`naming-suggest-${k}`, `${one.index} ${one.by} ${flag(one.samePada)} ${one.reading.spelled} ${one.reading.clauses.syllables}`);
  });
  try {
    ctx.naming.of({ nakshatra: 'KRITTIKA', pada: 5 });
    put('naming-refusal', 'none');
  } catch (error) {
    put('naming-refusal', `${error.status} ${error.field}`);
  }
}

// Two numerology requests, as every runner asks them: Balliett's own
// example under the sources' readings, and her John Wanamaker under every
// baseline reading.
const steps = (reduction) => reduction.steps.join('/');
for (const [n, [name, date, rules]] of [
  ['Henry Elder', { year: 1872, month: 1, day: 17 }, undefined],
  [
    'John Wanamaker',
    { year: 1838, month: 7, day: 11 },
    { masters: 'ELEVEN_TWENTY_TWO_THIRTY_THREE', nameReduction: 'WHOLE', chaldeanCompound: 'LETTER_TOTAL', birthReduction: 'DIGIT_SUM', nonLatin: 'SKIP' },
  ],
].entries()) {
  const read = ctx.numerology.profile(name, date, rules);
  for (const [system, named] of [['pythagorean', read.pythagoreanName], ['chaldean', read.chaldeanName]]) {
    put(`numerology-${n}-${system}`, `${named.total} ${named.compound ?? 'NONE'} ${steps(named.reduction)}`);
    named.words.forEach((word, at) => {
      const letters = word.letters.map((letter) => `${letter.letter}${letter.value}`).join(',');
      put(`numerology-${n}-${system}-word-${at}`, `${word.text} ${letters} ${word.total} ${steps(word.reduction)}`);
    });
  }
  const birth = read.pythagoreanBirth;
  put(
    `numerology-${n}-birth`,
    `${steps(birth.month)} ${steps(birth.day)} ${steps(birth.year)} ${birth.sum === null ? 'NONE' : steps(birth.sum)} ${birth.apart.length === 0 ? '-' : birth.apart.join(',')}`,
  );
  put(`numerology-${n}-chaldean-birth`, `${steps(read.chaldeanBirth.birth)} ${steps(read.chaldeanBirth.year)}`);
  const own = read.baseline;
  put(`numerology-${n}-baseline`, own === null ? 'NONE' : `${steps(own.soul)} ${steps(own.personality)} ${steps(own.chaldeanDestiny)}`);
}

for (const chart of charts) {
  const i = chart.index;
  put(`chart-${i}-content-hash`, chart.provenance.contentHash);
  put(`chart-${i}-instant`, chart.instant);
  put(`chart-${i}-lagna`, chart.lagnaDeg);
  put(`chart-${i}-day-lagna`, chart.dayLagnaDeg);
  put(`chart-${i}-ayanamsha`, chart.ayanamshaOffsetDeg);
  put(`chart-${i}-day-part`, chart.dayPart);
  put(`chart-${i}-day-elapsed`, chart.dayElapsed);
  putDay(`chart-${i}`, chart.day);
  put(`chart-${i}-ghati`, chart.timing.ghati);
  put(`chart-${i}-pala`, chart.timing.pala);
  put(`chart-${i}-vipala`, chart.timing.vipala);
  put(`chart-${i}-hora-number`, chart.timing.horaNumber);
  put(`chart-${i}-hora-lord`, chart.timing.horaLord);
  chart.states.forEach((state, j) => {
    const key = `chart-${i}-state-${j}`;
    put(key, state.graha);
    put(`${key}-sign`, state.sign);
    put(`${key}-house`, state.house);
    put(`${key}-dignity`, state.dignity);
    put(`${key}-natural`, state.friendship.natural);
    put(`${key}-compound`, state.friendship.compound);
    put(`${key}-dispositor`, state.friendship.dispositor ?? 'none');
    put(`${key}-burning`, state.combustion.burning);
    put(`${key}-from-sun`, state.combustion.fromSunDeg ?? 'none');
    put(`${key}-orb`, state.combustion.orbDeg ?? 'none');
    put(`${key}-age`, state.age);
    put(`${key}-wakefulness`, state.wakefulness);
    put(`${key}-deeptadi`, state.deeptadi ?? 'none');
    put(`${key}-holding`, state.lajjitadi.holding.join(',') || 'none');
    put(`${key}-undecided`, state.lajjitadi.undecided.join(',') || 'none');
    put(`${key}-war`, state.war ? `${state.war.opponent}:${state.war.isWinner}` : 'none');
    put(
      `${key}-sayanadi`,
      state.sayanadi ? `${state.sayanadi.avastha} ${state.sayanadi.cheshtas.join(',')}` : 'none',
    );
    put(`${key}-pushkara-navamsha`, state.pushkaraNavamsha ?? 'none');
    put(`${key}-pushkara-bhaga`, state.pushkaraBhaga ?? 'none');
    put(`${key}-marana-karaka-sthana`, state.maranaKarakaSthana ?? 'none');
    put(`${key}-sign-edge`, state.boundaries.signDeg);
  });
  chart.bhavas.forEach((bhava) => {
    put(`chart-${i}-bhava-${bhava.number}-sign`, bhava.sign);
    put(`chart-${i}-bhava-${bhava.number}-lord`, bhava.lord);
    put(`chart-${i}-bhava-${bhava.number}-quadrant`, bhava.quadrant);
  });
  chart.points.forEach((found, k) => {
    put(`chart-${i}-point-${k}`, found.point);
    put(`chart-${i}-point-${k}-lon`, found.longitudeDeg);
    put(`chart-${i}-point-${k}-sign`, found.sign);
    put(`chart-${i}-point-${k}-sign-edge`, found.boundaries.signDeg);
  });
  put(`chart-${i}-point-count`, chart.points.length);
  // **Every drishti**, because the count differs from chart to chart —
  // which is why the section is ragged — so a runner that printed only
  // the count would agree while the rows disagreed.
  put(`chart-${i}-aspect-count`, chart.aspects.length);
  chart.aspects.forEach((drishti, k) => {
    put(`chart-${i}-aspect-${k}`, `${drishti.from}>${drishti.to}`);
    put(`chart-${i}-aspect-${k}-houses`, drishti.houses);
    put(`chart-${i}-aspect-${k}-strength`, drishti.strength);
    put(`chart-${i}-aspect-${k}-from-sign`, drishti.fromEdge.signDeg);
    put(`chart-${i}-aspect-${k}-to-sign`, drishti.toEdge.signDeg);
  });
  chart.sphutaDrishti.forEach((gaze, k) => {
    put(`chart-${i}-sphuta-${k}`, `${gaze.from}>${gaze.to}`);
    put(`chart-${i}-sphuta-${k}-virupas`, gaze.virupas);
  });
  chart.rashiDrishti.forEach((gaze, j) => put(`chart-${i}-rashi-${j}`, `${gaze.graha}:${gaze.signs.join(',')}`));
  put(`chart-${i}-rules-present`, chart.rules.present.map((held) => held.rule).join(','));
  put(`chart-${i}-rules-pindayu`, chart.rules.longevity.ayurdaya.pindayu.years);
  put(`chart-${i}-rules-jeevasarman`, chart.rules.longevity.ayurdaya.jeevasarman.years);
  put(`chart-${i}-rules-rays`, chart.rules.longevity.rasmi.total);
  put(`chart-${i}-rules-span`, chart.rules.longevity.choice.ayus ?? '');
  put(`chart-${i}-rules-dasayus`, chart.rules.longevity.dasayus?.years ?? 0);
  put(`chart-${i}-rules-chakrayus`, chart.rules.longevity.chakrayus.years);
  put(`chart-${i}-rules-bhinna`, chart.rules.longevity.ashtakavarga?.bhinna ?? 0);
  put(`chart-${i}-rules-samudaya`, chart.rules.longevity.ashtakavarga?.samudaya ?? 0);
  put(`chart-${i}-rules-occupied`, chart.rules.longevity.ashtakavarga?.occupied ?? 0);
  // **Every item said**, not merely counted: this is the only place the
  // four bindings are compared on text, and it exercises the composers,
  // the params shape and the locale engine in one comparison.
  for (const [composer, items] of Object.entries(chart.plans)) {
    putPlan(ctx, `chart-${i}-plan-${composer}`, items);
  }
  chart.drawings.forEach((drawing, d) => {
    const key = `chart-${i}-drawing-${d}`;
    put(key, drawing.layout);
    put(`${key}-varga`, drawing.varga);
    put(`${key}-cells`, drawing.cells.length);
    put(`${key}-frames`, drawing.frame.length);
    put(`${key}-marks`, drawing.marks.length);
    put(`${key}-svg`, drawing.svg);
    drawing.cells.forEach((cell, c) => {
      const at = `${key}-cell-${c}`;
      put(`${at}-sign`, cell.sign);
      put(`${at}-house`, cell.house);
      put(`${at}-lagna`, cell.lagna);
      put(`${at}-ring`, cell.ring);
      put(`${at}-bodies`, cell.bodies.join(',') || 'none');
      put(`${at}-label`, `${number(cell.label.x)},${number(cell.label.y)}`);
      put(`${at}-anchor`, `${number(cell.anchor.x)},${number(cell.anchor.y)}`);
      put(`${at}-start`, `${number(cell.outline.start.x)},${number(cell.outline.start.y)}`);
      put(`${at}-steps`, cell.outline.segments.map((step) => step.kind).join(','));
    });
    drawing.marks.forEach((mark, m) => {
      const at = `${key}-mark-${m}`;
      put(at, mark.body);
      put(`${at}-at`, `${number(mark.at.x)},${number(mark.at.y)}`);
      put(`${at}-lon`, mark.longitudeDeg);
    });
  });
  put(`chart-${i}-dasha-count`, chart.dashas.length);
  const av = chart.ashtakavarga;
  put(`chart-${i}-ashtakavarga`, `${av.shodhana} ${av.ekadhipatya}`);
  av.grahas.forEach((g) => {
    const key = `chart-${i}-ashtakavarga-${g.graha}`;
    put(key, g.bindus.join(','));
    put(`${key}-reduced`, g.reduced ? g.reduced.join(',') : null);
    put(`${key}-pindas`, `${g.rashiPinda},${g.grahaPinda},${g.yogaPinda}`);
  });
  put(`chart-${i}-sarvashtakavarga`, `${av.sarva.join(',')};${av.trikona.join(',')};${av.reduced.join(',')}`);
  chart.shadbala.grahas.forEach((g) => {
    const key = `chart-${i}-shadbala-${g.graha}`;
    const { sthana: st, kaala: ka } = g;
    const parts = [st.uchcha, st.saptavargaja, st.ojayugma, st.kendradi, st.drekkana, g.dig];
    parts.push(ka.nathonnatha, ka.paksha, ka.tribhaga, ka.abda, ka.masa, ka.vara, ka.hora, ka.ayana, ka.yuddha);
    parts.push(g.cheshta, g.naisargika, g.drik);
    put(key, parts.map(number).join(','));
    put(`${key}-total`, `${number(g.virupas)},${number(g.rupas)},${number(g.requiredRupas)},${g.strong},${number(g.ishta)},${number(g.kashta)},${number(g.subhaRashmi)},${number(g.ashubhaRashmi)}`);
  });
  chart.bhavaBala.bhavas.forEach((b) => {
    put(`chart-${i}-bhava-bala-${b.bhava}`, `${b.lord} ${[b.adhipati, b.dig, b.drishti, b.special, b.virupas].map(number).join(',')}`);
  });
  chart.vaiseshikamsa.grahas.forEach((g) => {
    const standings = [g.shadvarga, g.saptavarga, g.dashavarga, g.shodashavarga];
    put(`chart-${i}-vaiseshikamsa-${g.graha}`, `${standings.map((s) => `${s.goodVargas}:${s.name}`).join(',')} ${g.impaired}`);
  });
  chart.dashaPhala.grahas.forEach((g) => {
    put(
      `chart-${i}-dasha-phala-${g.graha}`,
      `${g.subhankas.map(number).join(',')} ${g.nature} ${g.phase} ${g.favourable} ${g.unfavourable}`,
    );
  });
  const { karakamsha: k, brahma: b } = chart.jaimini;
  put(`chart-${i}-jaimini`, `${k.atmakaraka} ${k.sign} ${k.inRasi.join(',')} ${k.inNavamsha.join(',')}`);
  put(`chart-${i}-graha-arudhas`, chart.jaimini.grahaArudhas.map((sign) => sign ?? '-').join(','));
  // The sthira karakas and karaka bhavas (BPHS ch. 32 vv. 18 to 24).
  chart.jaimini.sthiraKarakas.forEach((s, at) =>
    put(`chart-${i}-sthira-${at}`, `${s.signification} ${s.candidates.join(',')} ${s.graha} ${s.chosenBy}`),
  );
  chart.jaimini.karakaBhavas.forEach((b, at) =>
    put(`chart-${i}-karaka-bhava-${at}`, `${b.graha} ${b.house} ${b.signification} ${b.sign}`),
  );
  const birth = chart.avakahada;
  put(
    `chart-${i}-avakahada`,
    `${birth.nakshatra} ${birth.pada} ${birth.rashi} ${birth.nakshatraLord} ${birth.rashiLord} ${birth.varna} ${birth.yoni} ${birth.gana} ${birth.nadi}`,
  );
  const syllable = birth.syllable;
  put(`chart-${i}-avakahada-syllable`, `${syllable.cell} ${syllable.devanagari} ${syllable.iast} ${syllable.varga}`);
  const ghata = birth.ghata;
  put(`chart-${i}-avakahada-ghata`, `${ghata.chandra} ${ghata.tithi} ${ghata.vara} ${ghata.nakshatra}`);
  put(`chart-${i}-avakahada-paya`, `${birth.payaByNakshatra} ${birth.payaByHouse}`);
  const { rising, eclipse } = chart.moment;
  put(
    `chart-${i}-moment`,
    `${rising.sign} ${numberOrDash(rising.rose)} ${numberOrDash(rising.sets)} ${eclipse.kind} ${numberOrDash(eclipse.greatest)}`,
  );
  const stay = chart.moment.nakshatra;
  const count = (g) => `${g.ghati}-${g.pala}-${g.vipala}`;
  put(
    `chart-${i}-moon-stay`,
    stay === null ? '-' : `${number(stay.entered)} ${number(stay.leaves)} ${count(stay.bhayat)} ${count(stay.bhabhoga)}`,
  );
  chart.gochar.forEach((reading, at) => {
    const { reference: ref, rules } = reading;
    put(
      `chart-${i}-gochar-${at}`,
      `${number(reading.instant)} ${ref.from} ${ref.sign} ${rules.nodeVedha} ${rules.nodeObstruction} ${rules.ashtakavargaGoodFrom}`,
    );
    reading.ashtakavarga.forEach((a, k) => {
      put(
        `chart-${i}-gochar-${at}-av-${k}`,
        `${a.graha} ${a.bindus} ${a.good} ${a.kakshya.index} ${a.kakshya.lord} ${a.kakshyaBindu} ${a.sarva} ${a.sarvaStanding}`,
      );
    });
    reading.grahas.forEach((g, k) => {
      put(
        `chart-${i}-gochar-${at}-${k}`,
        `${g.graha} ${g.transit.sign} ${number(g.transit.degrees)} ${g.house} ${g.goodHouse} ` +
          `${g.vedhaHouse ?? '-'} ${g.obstructedBy.join(',') || '-'} ${g.verdict.slice(g.verdict.indexOf('.') + 1)} ${g.fruition} ${g.fruitfulNow}`,
      );
    });
  });
  chart.hits.forEach((hit, k) => {
    const e = hit.event;
    const to = e.to === undefined ? '-' : point(e.to);
    put(
      `chart-${i}-hit-${k}`,
      `${number(hit.instant)} ${hit.graha} ${e.kind} ${e.into ?? '-'} ${e.motion ?? e.turns} ${to} ` +
        `${e.angle ?? '-'} ${e.phase ?? '-'}`,
    );
  });
  const ss = chart.sadeSati;
  put(`chart-${i}-sade-sati`, `${ss.reference.from} ${ss.reference.sign} ${ss.reckoning}`);
  const bound = (jd) => (jd === null ? '-' : number(jd));
  [...ss.sadeSati.map((one) => one.phases), ...ss.spells.map((spell) => [spell])]
    .flatMap((spells, period) => spells.flatMap((spell) => spell.visits.map((v) => `${period} ${spell.house} ${bound(v.from)} ${bound(v.to)}`)))
    .forEach((line, k) => put(`chart-${i}-sade-sati-${k}`, line));
  const kp = chart.kp;
  const keys = (list) => (list.length === 0 ? '-' : list.join(','));
  const level = ({ lord, span }) => `${lord} ${span.start} ${span.end}`;
  const lords = (l) => `${l.sign} ${level(l.star)} ${level(l.sub)} ${level(l.subSub)}`;
  const rules = kp.ruling.rules;
  put(`chart-${i}-kp`, `${kp.chart.system} ${rules.count} ${rules.nodeRulers} ${rules.retrogradeRejection}`);
  for (const cusp of kp.chart.cusps) put(`chart-${i}-kp-cusp-${cusp.house}`, `${cusp.longitude} ${lords(cusp.lords)}`);
  for (const p of kp.chart.planets) {
    put(`chart-${i}-kp-planet-${p.graha}`, `${p.longitude} ${p.retrograde} ${p.house} ${lords(p.lords)}`);
  }
  for (const h of kp.significators.houses) {
    put(
      `chart-${i}-kp-house-${h.house}`,
      `${keys(h.inOccupantsStars)} ${keys(h.occupants)} ${keys(h.inLordsStar)} ${h.lord} ` +
        `${keys(h.conjoined)} ${keys(h.aspected)} ${keys(h.intercepted)}`,
    );
  }
  for (const n of kp.significators.nodes) {
    put(`chart-${i}-kp-node-${n.node}`, `${keys(n.conjoined)} ${n.starLord} ${keys(n.aspecting)} ${n.signLord}`);
  }
  const rejection = (by) => (by === null ? '-' : `${by.retrograde}:${by.byStar}`);
  kp.ruling.rulers.forEach((r, k) => {
    const reasons = r.reasons.map((why) => (why.kind === 'AGENT' ? `AGENT:${why.of}:${why.by}` : why.kind));
    put(
      `chart-${i}-kp-ruler-${k}`,
      `${r.graha} ${reasons.join(',')} ${r.retrograde} ${rejection(r.rejectedBy)} ${rejection(r.rejectedBySub)}`,
    );
  });
  const dg = chart.dignities;
  const s = dg.scores;
  put(
    `chart-${i}-dignities`,
    `${dg.sect} ${dg.sectRule} ${dg.rules.terms} ${dg.rules.triplicities} ` +
      [s.house, s.exaltation, s.triplicity, s.term, s.face, s.detriment, s.fall, s.peregrine].join(','),
  );
  const DIGNITY_FLAGS = ['house', 'exaltation', 'triplicity', 'term', 'face', 'detriment', 'fall'];
  for (const at of dg.planets) {
    const held = [...DIGNITY_FLAGS.filter((flag) => at.dignity[flag]), ...(at.peregrine ? ['peregrine'] : [])];
    put(
      `chart-${i}-dignity-${at.planet}`,
      `${number(at.longitudeDeg)} ${held.join(',') || '-'} ${at.score} ${at.reception}`,
    );
  }
  dg.receptions.forEach((one, k) => {
    const [firstIn, secondIn] = [one.firstIn, one.secondIn].map((side) =>
      DIGNITY_FLAGS.filter((flag) => side[flag]).join(','),
    );
    put(
      `chart-${i}-reception-${k}`,
      `${one.planets[0]} ${one.planets[1]} ${firstIn} ${secondIn} ${one.mutual.join(',') || '-'}`,
    );
  });
  // The dispositors: each chain, where it stops, and the final one.
  put(`chart-${i}-final-dispositor`, dg.dispositions.finalDispositor ?? '-');
  dg.dispositions.chains.forEach((chain, k) =>
    put(
      `chart-${i}-disposition-${k}`,
      `${chain.planet} ${chain.dispositors.join(',') || '-'} ${chain.end.kind}:${chain.end.planets.join(',')}`,
    ),
  );
  const ft = chart.fortitudes;
  const withOrb = (reading) => (typeof reading === 'string' ? reading : `WITHIN:${number(Object.values(reading.WITHIN)[0])}`);
  const numbers = (values) => values.map(number).join(',');
  put(
    `chart-${i}-fortitudes`,
    `${ft.sky.houses} ${[ft.sky.northNodeDeg, ft.sky.regulusDeg, ft.sky.spicaDeg, ft.sky.algolDeg].map(number).join(' ')}`,
  );
  const fr = ft.rules;
  put(
    `chart-${i}-fortitude-rules`,
    `${number(fr.combustionDeg)} ${fr.combustionInSign ? 1 : 0} ` +
      `${[fr.beamsDeg, fr.cazimiDeg, fr.cuspOrbDeg, fr.starOrbDeg].map(number).join(' ')} ` +
      `${withOrb(fr.partile)} ${withOrb(fr.siege)} ${numbers(fr.meanMotionDeg)}`,
  );
  const { houses: houseScores, ...lineScores } = ft.scores;
  put(`chart-${i}-fortitude-scores`, `${houseScores.join(',')} ${Object.values(lineScores).join(',')}`);
  put(`chart-${i}-fortitude-houses`, numbers(ft.sky.cuspsDeg));
  ft.planets.forEach((at, k) => {
    const lines = at.accidents.map((line) => `${line.accident}:${line.points}`);
    put(
      `chart-${i}-fortitude-${at.planet}`,
      `${number(ft.sky.speedsDegPerDay[k])} ${at.house} ${lines.join(',') || '-'} ${at.fortitude} ${at.debility} ${at.net}`,
    );
  });
  const al = ft.almutens;
  put(
    `chart-${i}-almuten-rules`,
    `${al.rules.place} ${al.rules.fortune} ${[al.fortuneDeg, ft.sky.ascendantDeg, ft.sky.midheavenDeg].map(number).join(' ')}`,
  );
  const ranked = (almuten) =>
    `${almuten.totals.map((at) => at.total).join(',')} ${almuten.almutens.join(',') || '-'} ${almuten.partakers.join(',') || '-'}`;
  put(`chart-${i}-almuten-figure`, ranked(al.figure));
  put(`chart-${i}-almuten-places`, ranked(al.places));
  al.houses.forEach((almuten, h) => put(`chart-${i}-almuten-house-${h + 1}`, ranked(almuten)));
  const lt = chart.lots;
  put(`chart-${i}-lots`, `${lt.sect} ${lt.request.sectRule} ${lt.request.fortune} ${lt.fortuneReversed ? 1 : 0}`);
  lt.lots.forEach(({ lot, place }) =>
    put(`chart-${i}-lot-${lot}`, `${number(place.longitudeDeg)} ${place.sign} ${place.lord} ${place.house}`),
  );
  const cs = chart.considerations;
  const list = (values) => values.join(',') || '-';
  const perfection = (found) => (found === null ? '-' : `${found.planet} ${found.aspect} ${number(found.days)} ${number(found.gapDeg)}`);
  put(
    `chart-${i}-considerations`,
    `${cs.radicality.hourLord} ${cs.radicality.ascendantLord} ${list(cs.radicality.grounds)} ${cs.ascendant.sign} ${number(cs.ascendant.degree)} ${flag(cs.ascendant.early)} ${flag(cs.ascendant.late)} ${flag(cs.ascendant.shortAscension)}`,
  );
  put(
    `chart-${i}-considerations-moon`,
    `${cs.moon.sign} ${number(cs.moon.degree)} ${flag(cs.moon.late)} ${flag(cs.moon.lateSign)} ${flag(cs.moon.viaCombusta)} ${number(cs.moon.course.daysInSign)} ${flag(cs.moon.course.eased)}`,
  );
  put(`chart-${i}-considerations-next`, perfection(cs.moon.course.next));
  put(`chart-${i}-considerations-within`, perfection(cs.moon.course.withinOrb));
  const sv = cs.seventh;
  put(
    `chart-${i}-considerations-seventh`,
    `${number(sv.cuspDeg)} ${sv.lord} ${list(sv.infortunesInHouse)} ${flag(sv.lordRetrograde)} ${flag(sv.lordCombust)} ${flag(sv.lordInFall)} ${flag(sv.lordInInfortuneTerm)} ${sv.lordNet}`,
  );
  put(`chart-${i}-considerations-saturn`, `${cs.saturnHouse} ${flag(cs.saturnRetrograde)} ${flag(cs.ascendantLordCombust)}`);
  put(`chart-${i}-considerations-rules`, `${number(cs.rules.moonLateFromDeg)} ${cs.rules.orbsDeg.map(number).join(',')}`);
  const pf = chart.perfection;
  const held = (dignity) => list(Object.keys(dignity).filter((name) => dignity[name]));
  put(
    `chart-${i}-perfection`,
    `${pf.querent} ${pf.quesited} ${number(pf.horizonDays)} ${pf.impediments.length} ${pf.translations.length} ${pf.collections.length}`,
  );
  const ap = pf.application;
  put(
    `chart-${i}-perfection-application`,
    ap === null
      ? '-'
      : `${ap.aspect} ${number(ap.days)} ${ap.applying} ${ap.kind} ${number(ap.gapDeg)} ${flag(ap.withinMoieties)}`,
  );
  put(
    `chart-${i}-perfection-separation`,
    pf.separation === null ? '-' : `${pf.separation.aspect} ${number(pf.separation.pastDeg)}`,
  );
  const wy = pf.ways;
  put(
    `chart-${i}-perfection-ways`,
    `${wy.querent.house} ${held(wy.querent.dignity)} ${wy.quesited.house} ${held(wy.quesited.dignity)} ${flag(wy.mutualByHouse)} ${list(wy.infortunesBetween)} ${flag(wy.moonRelays)} ${flag(wy.quesitedInAscendant)} ${list(wy.held)}`,
  );
  pf.impediments.forEach((at, n) =>
    put(`chart-${i}-perfection-impediment-${n}`, `${at.kind} ${at.significator} ${at.third ?? '-'} ${at.aspect} ${number(at.days)}`),
  );
  pf.translations.forEach((at, n) =>
    put(
      `chart-${i}-perfection-translation-${n}`,
      `${at.translator} ${at.from} ${at.to} ${at.separating.aspect} ${number(at.separating.pastDeg)} ${at.aspect} ${number(at.days)} ${held(at.received)}`,
    ),
  );
  pf.collections.forEach((at, n) =>
    put(
      `chart-${i}-perfection-collection-${n}`,
      `${at.collector} ${at.fromQuerent.aspect} ${number(at.fromQuerent.days)} ${at.fromQuesited.aspect} ${number(at.fromQuesited.days)} ${held(at.collectorInQuerent)} ${held(at.collectorInQuesited)} ${held(at.querentInCollector)} ${held(at.quesitedInCollector)}`,
    ),
  );
  put(`chart-${i}-perfection-rules`, `${pf.rules.orbsDeg.map(number).join(',')} ${flag(pf.rules.withinSign)}`);
  const pr = chart.prashna;
  const some = (value) => value ?? '-';
  const pRules = pr.rules;
  put(
    `chart-${i}-prashna`,
    `${pRules.pisces} ${pRules.timing} ${pRules.mook} ${pRules.moon.kshina} ${pRules.score} ${pr.verdict.outcome} ${pr.change} ${some(pr.numberSign)}`,
  );
  pr.verdict.clauses.forEach((at, n) => put(`chart-${i}-prashna-clause-${n}`, `${at.kind} ${some(at.graha)} ${at.favour}`));
  const tm = pr.timing;
  put(
    `chart-${i}-prashna-timing`,
    `${tm.rule} ${tm.graha} ${tm.tie} ${tm.count} ${tm.multiplier} ${some(tm.amount)} ${tm.unit} ${list(tm.between)}`,
  );
  const mk = pr.mook;
  put(`chart-${i}-prashna-mook`, `${mk.rule} ${mk.graha} ${mk.tie} ${mk.house} ${some(mk.person)} ${mk.thought}`);
  put(`chart-${i}-prashna-moon`, list(pr.moon.clauses));
  const sc = pr.score;
  put(
    `chart-${i}-prashna-score`,
    `${sc.points} ${sc.answer} ${sc.void} ${some(sc.applyingTo)} ${list(sc.factors.map((f) => `${f.kind}:${f.points}`))}`,
  );
  matterSaid(`chart-${i}-prashna-links`, pr.links);
  put(`chart-${i}-prashna-links-states`, `R:${list(pr.links.states.retrograde)} C:${list(pr.links.states.combust)}`);
  const ro = pRules.offices;
  put(`chart-${i}-prashna-offices`, `${ro.order} ${ro.drekkana} ${ro.enemy} ${ro.hudda}`);
  const ln = pr.link;
  put(
    `chart-${i}-prashna-link`,
    `${ln.kind} ${ln.meaning} ${some(ln.yoga)} ${some(ln.through)} ${some(ln.moonless)} ${list(ln.samarasimha)}`,
  );
  put(
    `chart-${i}-prashna-weak`,
    `${pRules.weakness.setting} ${pRules.moonScope} ${pr.weak.map((w) => `${w.graha}:${list(w.clauses)}`).join(' ')}`,
  );
  const kg = ln.kamboola;
  if (kg !== null) {
    const office = (o) => `${o.graha}:${list(o.held)}:${o.adhikara}`;
    put(`chart-${i}-prashna-kamboola`, `${some(kg.pair)} ${[kg.moon, kg.lagnesha, kg.karyesha].map(office).join(' ')}`);
  }
  const tk = pr.triKala;
  put(`chart-${i}-prashna-trikala`, `${tk.lagnesha} P:${list(tk.past)} N:${list(tk.present)} F:${list(tk.future)}`);
  const gd = pr.graded;
  if (gd !== null) {
    put(
      `chart-${i}-prashna-graded`,
      `${gd.rule} ${list(gd.grades)} L:${list(gd.lords)} B:${list(gd.onLagna)} N:${list(gd.onLagnesha)} I:${list(gd.ill)} ${gd.moonSeesLagna} ${gd.lagneshaSeesLagna} ${gd.moonFree}`,
    );
  }
  const rm = chart.remedies;
  const fn = rm.functional;
  put(
    `chart-${i}-remedies`,
    `${rm.rules.functional.scheme} ${rm.rules.shanti.rik} ${rm.rules.devata.sunWithKetu} ${fn.lagna} ${list(fn.yogakarakas)} ${list(fn.marakas)} ${fn.badhaka.house}:${fn.badhaka.lord}`,
  );
  fn.rows.forEach((row) =>
    put(
      `chart-${i}-remedies-nature-${row.graha}`,
      `${list(row.houses)} ${list(row.clauses.map((c) => `${c.kind}:${c.house}`))} ${row.nature}`,
    ),
  );
  rm.subjects.subjects.forEach((one) => put(`chart-${i}-remedies-subject-${one.graha}`, list(one.reasons)));
  const ad = rm.subjects.antardasha;
  if (ad !== null) {
    const ds = ad.shanti;
    put(
      `chart-${i}-remedies-antardasha`,
      `${ds.mahadasha} ${ds.antardasha} ${ds.chapter} ${ds.verses} ${ds.page} ${list(ds.conditions)} ${list(ds.remedies)} ${list(ad.holds.map(some))}`,
    );
  }
  rm.shantis.forEach((sh) =>
    put(
      `chart-${i}-remedies-shanti-${sh.graha}`,
      `${sh.image} ${sh.japaThousands} ${sh.samidh} ${sh.food} ${sh.dakshina} ${sh.gem} ${some(sh.substance)} ${some(sh.direction)} ${sh.mandala} ${sh.rik}`,
    ),
  );
  const dv = rm.ishtaDevata;
  put(`chart-${i}-remedies-devata`, `${dv.atmakaraka} ${dv.karakamsha}`);
  const devotions = (all) => list(all.map((d) => `${d.graha}:${d.deities.join('|')}:${d.verse}:${d.withKetu}`));
  for (const [name, one] of [['rasi', dv.inRasi], ['navamsha', dv.inNavamsha]]) {
    put(
      `chart-${i}-remedies-devata-${name}`,
      `${one.rules.sunWithKetu} ${one.sign} ${devotions(one.devotions)} ${list(one.minor)}`,
    );
  }
  const { amatya } = dv;
  put(`chart-${i}-remedies-amatya`, `${amatya.graha} ${amatya.amsha}`);
  for (const [name, one] of [['rasi', amatya.inRasi], ['navamsha', amatya.inNavamsha]]) {
    put(
      `chart-${i}-remedies-amatya-${name}`,
      `${one.twelfth.sign} ${devotions(one.twelfth.devotions)} ${list(one.twelfth.minor)} ${one.sign} ${one.house} ${devotions(one.joined)}`,
    );
  }
  const lk = chart.lalkitab;
  const lkFlags = lk.reading.flags;
  put(
    `chart-${i}-lalkitab`,
    `${lk.cycle.planet}:${lk.cycle.year} ${lk.year.year}:${lk.year.ruler} ${list(lk.year.thirds)} ${lkFlags.ratandha} ${lkFlags.nabalig} ${list(lkFlags.dharmi)} ${list(lkFlags.sathi.map((pair) => pair.join('|')))}`,
  );
  lk.reading.planets.forEach((p) =>
    put(
      `chart-${i}-lalkitab-planet-${p.graha}`,
      `${p.house} ${list(p.dignities)} ${list(p.owners.map((o) => `${o.owner}:${o.regard}`))} ${p.awake} ${p.kayam} ${list(p.casts.map((c) => `${c.to}:${c.strength}:${c.onto.join('|')}`))}`,
    ),
  );
  lk.reading.houses.forEach((h) =>
    put(
      `chart-${i}-lalkitab-house-${h.house}`,
      `${list(h.occupants)} ${list(h.lookedAtBy.map((l) => `${l.from}:${l.strength}`))} ${h.awake} ${h.waker}`,
    ),
  );
  put(
    `chart-${i}-lalkitab-debts`,
    `${list(lk.reading.masnui.map((m) => `${m.pair.join('|')}:${m.house}:${m.countsAs}`))} ${list(lk.reading.rinas.map((r) => `${r.rin}:${r.of}:${r.seated.map((s) => `${s.enemy}@${s.house}`).join('|')}`))} ${list(lk.reading.pitri.map((p) => `${p.ninth}:${p.mercury}`))}`,
  );
  put(`chart-${i}-lalkitab-periods`, list(lk.periods.map((p) => `${p.planet}:${p.from}-${p.to}`)));
  put(`chart-${i}-lalkitab-annual`, list(lk.year.annual.planets.map((p) => `${p.graha}:${p.house}`)));
  chart.sarvatobhadra.forEach((one, at) => {
    const key = `chart-${i}-sarvatobhadra-${at}`;
    const n = one.native;
    put(
      key,
      `${one.maleficPoints} ${n.nakshatra} ${n.rashi} ${n.tithi} ${n.vara} ${list(one.points.map((p) => `${p.point}:${list(p.malefics)}/${list(p.benefics)}`))}`,
    );
    for (const v of one.grahas) {
      const star = v.place.star.star === 'ABHIJIT' ? 'ABHIJIT' : v.place.star.nakshatra;
      put(
        `${key}-${v.graha}`,
        `${star}:${v.place.pada} ${v.motion} ${v.nature} ${list(v.lines)} ${list(v.joinedBy)} ${v.cells.length} ${list(v.points.map((p) => p.point))}`,
      );
    }
  });
  put(`chart-${i}-tithi-pravesha-count`, String(chart.tithiPravesha.length));
  for (const year of chart.tithiPravesha) {
    put(
      `chart-${i}-tithi-pravesha-${year.year}`,
      `${number(year.at)} ${number(year.solarReturn)} ${number(year.elongationDeg)} ${year.rule} ${year.picked} ${year.inSign}`,
    );
  }
  put(`chart-${i}-masa-pravesha-count`, String(chart.masaPravesha.length));
  for (const one of chart.masaPravesha) {
    const key = `chart-${i}-masa-pravesha-${one.year}-${one.month}-${one.day}`;
    put(key, `${number(one.at)} ${number(one.sunDeg)}`);
    if (one.masesha === undefined) continue;
    const { graha, reading, bearers: b, chain } = one.masesha;
    const bearers = [b.masaLagna, b.muntha, b.janmaLagna, b.triRashi, b.dinaRatri, b.varshaLagna];
    put(
      `${key}-masesha`,
      `${graha} ${reading} ${chain.chosen} ${chain.vishwa.toString()} ${bearers.join(',')} ${b.byDay ? 1 : 0}`,
    );
    const list = (keys) => (keys.length === 0 ? '-' : keys.join('+'));
    const { houses, lords } = one.results;
    put(
      `${key}-results-houses`,
      houses
        .map((h) => `${h.amshaLord}/${h.lordAmshaLord}/${list(h.clauses)}/${list(h.seenByAmshaLord)}/${list(h.seenByMoon)}`)
        .join(' '),
    );
    put(`${key}-results-lords`, lords.map((l) => `${l.office}/${l.graha}/${l.house}/${list(l.clauses)}`).join(' '));
  }
  put(`chart-${i}-dossier`, `${Buffer.byteLength(chart.dossier)} ${fnv(chart.dossier)}`);
  const {
    progressed: pg,
    directed: dr,
    contacts,
    parallels: progressedParallels,
    mutual: progressedMutual,
  } = chart.progressions;
  put(
    `chart-${i}-progressed`,
    `${number(pg.life)} ${number(pg.sky)} ${number(pg.armcDeg)} ${number(pg.angles.ascendantDeg)} ${number(pg.angles.midheavenDeg)}`,
  );
  pg.grahas.forEach((at, n) =>
    put(
      `chart-${i}-progressed-graha-${n}`,
      `${at.graha} ${number(at.longitudeDeg)} ${number(at.tropicalDeg)} ${number(at.speedDegPerDay)}`,
    ),
  );
  put(`chart-${i}-directed`, `${number(dr.arcDeg)} ${number(dr.ascendantDeg)} ${number(dr.midheavenDeg)}`);
  dr.planets.forEach((at, n) => put(`chart-${i}-directed-graha-${n}`, `${at.graha} ${number(at.longitudeDeg)}`));
  put(`chart-${i}-progressed-contact-count`, `${contacts.length}`);
  contacts.forEach((at, n) =>
    put(
      `chart-${i}-progressed-contact-${n}`,
      `${number(at.life)} ${number(at.sky)} ${at.graha} ${point(at.to)} ${at.angle} ${at.motion}`,
    ),
  );
  put(`chart-${i}-progressed-parallel-count`, `${progressedParallels.length}`);
  progressedParallels.forEach((at, n) =>
    put(
      `chart-${i}-progressed-parallel-${n}`,
      `${number(at.closest)} ${numberOrDash(at.enters)} ${numberOrDash(at.leaves)} ${at.graha} ${point(at.to)} ` +
        `${number(at.closestDeg)} ${at.contrary ? 1 : 0}`,
    ),
  );
  put(`chart-${i}-progressed-mutual-count`, `${progressedMutual.length}`);
  progressedMutual.forEach((at, n) =>
    put(
      `chart-${i}-progressed-mutual-${n}`,
      `${number(at.life)} ${number(at.sky)} ${at.first} ${at.second} ${at.angle}`,
    ),
  );
  const western = chart.westernAspects;
  put(`chart-${i}-western-aspect-count`, `${western.length}`);
  western.forEach((at, n) =>
    put(
      `chart-${i}-western-aspect-${n}`,
      `${at.first} ${at.second} ${at.aspect} ${number(at.apartDeg)} ${number(at.fromExactDeg)} ${number(at.orbDeg)} ${at.applying ? 1 : 0}`,
    ),
  );
  const shapes = chart.westernConfigurations;
  put(`chart-${i}-western-configuration-count`, `${shapes.length}`);
  shapes.forEach((at, n) =>
    put(
      `chart-${i}-western-configuration-${n}`,
      `${at.kind} ${at.bodies.join(',')} ${at.apex ?? '-'} ${at.sign ?? '-'} ${at.widestFromExactDeg === null ? '-' : number(at.widestFromExactDeg)} ${at.inside.join(',') || '-'}`,
    ),
  );
  const declined = chart.declinations;
  put(
    `chart-${i}-declinations`,
    `${number(declined.obliquityDeg)} ${number(declined.lagnaDeg)} ${number(declined.midheavenDeg)}`,
  );
  declined.grahas.forEach((at) => put(`chart-${i}-declination-${at.graha}`, number(at.declinationDeg)));
  const parallels = chart.parallels;
  put(`chart-${i}-parallel-count`, `${parallels.length}`);
  parallels.forEach((at, n) =>
    put(
      `chart-${i}-parallel-${n}`,
      `${at.first} ${at.second} ${at.contrary ? 1 : 0} ${number(at.apartDeg)} ${number(at.orbDeg)}`,
    ),
  );
  const reflected = chart.antiscia;
  reflected.points.forEach((at) =>
    put(`chart-${i}-antiscion-${at.graha}`, `${number(at.antiscionDeg)} ${number(at.contrantiscionDeg)}`),
  );
  put(`chart-${i}-antiscia-unpaired`, reflected.unpaired.join(',') || '-');
  const putAntiscionRows = (key, rows) => {
    put(`${key}-count`, `${rows.length}`);
    rows.forEach((at, n) =>
      put(`${key}-${n}`, `${at.first} ${at.second} ${at.contrary ? 1 : 0} ${number(at.apartDeg)} ${number(at.orbDeg)}`),
    );
  };
  putAntiscionRows(`chart-${i}-antiscia`, reflected.pairs);
  put(`chart-${i}-antiscia-cusps`, `${reflected.cuspSystem} ${reflected.onCusps.length}`);
  reflected.onCusps.forEach((at, n) =>
    put(`chart-${i}-antiscia-cusp-${n}`, `${at.graha} ${at.house} ${at.contrary ? 1 : 0}`),
  );
  const houses = chart.westernHouses;
  put(
    `chart-${i}-western-houses`,
    `${houses.system} ${number(houses.ascendantDeg)} ${number(houses.reachDeg)} ${houses.planets.length}`,
  );
  houses.cuspsDeg.forEach((at, n) => put(`chart-${i}-western-cusp-${n + 1}`, number(at)));
  houses.planets.forEach((at) =>
    put(`chart-${i}-western-house-${at.graha}`, `${at.house} ${at.withAscendant ? 1 : 0}`),
  );
  const fifth = chart.harmonic;
  const pointKey = (one) => (one.point === 'GRAHA' ? one.graha : one.point);
  put(`chart-${i}-harmonic`, `${fifth.harmonic} ${fifth.points.length} ${fifth.rows.length}`);
  fifth.points.forEach((at) => put(`chart-${i}-harmonic-${pointKey(at.point)}`, `${number(at.longitudeDeg)} ${at.house}`));
  fifth.rows.forEach((at, n) =>
    put(
      `chart-${i}-harmonic-row-${n}`,
      `${pointKey(at.first)} ${pointKey(at.second)} ${number(at.apartDeg)} ${at.multiple} ${number(at.orbDeg)}`,
    ),
  );
  const between = chart.midpoints;
  put(`chart-${i}-midpoint-count`, `${between.length}`);
  between.forEach((at, n) =>
    put(
      `chart-${i}-midpoint-${n}`,
      `${at.first} ${at.second} ${at.middle} ${at.far ? 1 : 0} ${number(at.distanceDeg)} ${number(at.fromAxisDeg)} ${number(at.orbDeg)}`,
    ),
  );
  putRectification(`chart-${i}-rectification`, chart.rectification);
  putAshta(`chart-${i}`, chart.matching);
  putPorutham(`chart-${i}`, chart.porutham);
  const mars = chart.kuja;
  for (const [who, side] of [['bride', mars.bride], ['groom', mars.groom]]) {
    const readings = side.readings.map((r) => `${r.from} ${r.house} ${flag(r.inHouses)}`);
    const held = side.held === null ? 'none' : Object.values(side.held).map(flag).join('');
    put(`chart-${i}-kuja-${who}`, `${readings.join(' ')} ${flag(side.dosha)} ${held} ${flag(side.lifted)}`);
  }
  put(`chart-${i}-kuja`, flag(mars.both));
  const doshas = chart.marriageDoshas;
  put(`chart-${i}-doshas`, `${doshas.length}`);
  doshas.forEach((d, n) =>
    put(`chart-${i}-dosha-${n}`, `${d.system} ${d.koota ?? 'NONE'} ${d.side ?? 'NONE'} ${flag(d.lifted)}`),
  );
  const synastry = chart.synastry;
  put(`chart-${i}-synastry-count`, `${synastry.length}`);
  synastry.forEach((at, n) =>
    put(
      `chart-${i}-synastry-${n}`,
      `${point(at.first)} ${point(at.second)} ${at.aspect} ${number(at.apartDeg)} ${number(at.fromExactDeg)} ${number(at.orbDeg)}`,
    ),
  );
  const levelled = chart.synastryParallels;
  put(`chart-${i}-synastry-parallel-count`, `${levelled.length}`);
  levelled.forEach((at, n) =>
    put(
      `chart-${i}-synastry-parallel-${n}`,
      `${point(at.first)} ${point(at.second)} ${at.contrary ? 1 : 0} ${number(at.apartDeg)} ${number(at.orbDeg)}`,
    ),
  );
  putAntiscionRows(`chart-${i}-synastry-antiscia`, chart.synastryAntiscia);
  const across = chart.synastryMidpoints;
  put(`chart-${i}-synastry-midpoint-count`, `${across.length}`);
  across.forEach((at, n) =>
    put(
      `chart-${i}-synastry-midpoint-${n}`,
      `${at.first} ${at.second} ${at.middle} ${at.partnersPair ? 1 : 0} ${at.far ? 1 : 0} ${number(at.distanceDeg)} ${number(at.fromAxisDeg)} ${number(at.orbDeg)}`,
    ),
  );
  const composite = chart.synastryComposite;
  put(
    `chart-${i}-composite`,
    `${number(composite.lagnaDeg)} ${number(composite.midheavenDeg)} ${composite.lagnaTurned ? 1 : 0} ${composite.planets.length}`,
  );
  composite.planets.forEach((at, n) =>
    put(`chart-${i}-composite-${n}`, `${at.graha} ${number(at.longitudeDeg)} ${number(at.speedDegPerDay)}`),
  );
  put(`chart-${i}-composite-cusps`, composite.cuspsDeg === null ? '-' : composite.cuspsDeg.map(number).join(' '));
  const davison = chart.synastryDavison;
  put(
    `chart-${i}-davison`,
    `${number(davison.instant)} ${number(davison.place.latitude)} ${number(davison.place.longitude)} ${number(davison.place.altitude)} ${davison.utcOffsetSeconds}`,
  );
  put(
    `chart-${i}-brahma`,
    `${b.rule} ${b.countedFrom} ${b.qualified.join(',') || '-'} ${b.graha ?? '-'} ${b.passedFrom ?? '-'} ${b.none ?? '-'}`,
  );
  const vs = chart.vimshopaka;
  put(`chart-${i}-vimshopaka`, vs.scoring);
  vs.grahas.forEach((g) => {
    put(`chart-${i}-vimshopaka-${g.graha}`, [g.shadvarga, g.saptavarga, g.dashavarga, g.shodashavarga].map(number).join(','));
  });
  chart.dashas.forEach((dasha, j) => {
    const key = `chart-${i}-dasha-${j}`;
    const balance = dasha.balance;
    put(key, dasha.system);
    put(`${key}-seed`, dasha.seed);
    put(`${key}-first-lord`, dasha.firstLord);
    put(`${key}-overflow`, dasha.overflow);
    put(`${key}-balance`, balance?.method ?? null);
    put(`${key}-remaining`, balance?.remaining ?? null);
    put(`${key}-balance-days`, balance?.days ?? null);
    const w = balance?.written;
    put(`${key}-balance-written`, w ? [w.years, w.months, w.days, w.hours, w.minutes].join(',') : null);
    put(`${key}-moon-span-from`, dasha.moonSpan?.from ?? null);
    put(`${key}-moon-span-to`, dasha.moonSpan?.to ?? null);
    put(`${key}-depth`, dasha.depth);
    put(`${key}-periods`, dasha.periods.length);
    dasha.periods.forEach((period, k) => {
      if (period.level > 2) return;
      put(`${key}-period-${k}`, `${period.path}${period.sign ? ` ${period.sign}` : ''} ${period.lord}`);
      put(`${key}-period-${k}-from`, period.from);
      put(`${key}-period-${k}-to`, period.to);
    });
    put(`${key}-at`, dasha.at(chart.instant + 5000).map((period) => period.path).join(','));
  });
  chart.vargas.forEach((varga, v) => {
    put(`chart-${i}-varga-${v}`, varga.varga);
    put(`chart-${i}-varga-${v}-lagna-rashi`, varga.lagna.rashi);
    put(`chart-${i}-varga-${v}-lagna-part`, varga.lagna.part);
    put(`chart-${i}-varga-${v}-lagna-sign`, varga.lagna.sign);
    varga.grahas.forEach((placed, j) => {
      put(`chart-${i}-varga-${v}-graha-${j}`, placed.graha);
      put(`chart-${i}-varga-${v}-graha-${j}-rashi`, placed.at.rashi);
      put(`chart-${i}-varga-${v}-graha-${j}-part`, placed.at.part);
      put(`chart-${i}-varga-${v}-graha-${j}-sign`, placed.at.sign);
    });
  });
  chart.grahas.forEach((graha, j) => {
    put(`chart-${i}-graha-${j}`, graha.graha);
    put(`chart-${i}-graha-${j}-lon`, graha.longitudeDeg);
    put(`chart-${i}-graha-${j}-lat`, graha.latitudeDeg);
    put(`chart-${i}-graha-${j}-speed`, graha.speedDegPerDay);
    put(`chart-${i}-graha-${j}-retro`, graha.retrograde);
    put(`chart-${i}-graha-${j}-house`, graha.house.bhava);
    put(`chart-${i}-graha-${j}-house-method`, graha.house.method);
    put(`chart-${i}-graha-${j}-placement`, graha.placement.bhava);
  });
  // Uranus, Neptune and Pluto, which the request asks beside the nine.
  chart.outer.forEach((at, j) =>
    put(
      `chart-${i}-outer-${j}`,
      `${at.graha} ${number(at.longitudeDeg)} ${number(at.latitudeDeg)} ${number(at.speedDegPerDay)} ${at.house.bhava} ${at.placement.bhava}`,
    ),
  );
  // The osculating Lilith: latitude, distance and a retrograde motion.
  put(
    `chart-${i}-lilith`,
    // No Lilith, since the test provider places no apogee.
    lilithLine(chart.lilith),
  );
  chart.houses.forEach((bhava, k) => {
    put(`chart-${i}-house-${k}-madhya`, bhava.madhyaDeg);
    put(`chart-${i}-house-${k}-sandhi`, bhava.sandhiDeg);
  });
  chart.chalit.forEach((bhava, k) => {
    put(`chart-${i}-chalit-${k}-madhya`, bhava.madhyaDeg);
  });
}
// `found` is the batch of one unwrapped, and must agree with the batch.
// **The annual charts, under all three readings.** One crossing each,
// because `varsha_json` names one reading per request — and all three,
// because the point of naming a reading is that a consumer can ask for
// the one they mean, and a reading that crossed as another would be
// invisible in a report that only printed the default.
// Each reading also asks the sixteen yogas a different way, so all three
// ways cross: every matter under the source's readings, every matter under
// Tambira's "some authorities", and no matter at all.
// The sahams likewise: every one under the source's rules, every one
// under each rival rule, and none; and the annual dashas: every one under
// the sources' readings, every one under a rival clock, balance and birth
// period three levels deep, and none.
const MATTERS = {
  SIDEREAL: { matters: 'all', sahams: 'all', dashas: 'all' },
  TROPICAL: {
    matters: 'all',
    yogas: { tambira: 'EITHER_LORD' },
    sahams: 'all',
    sahamRules: { addSign: 'SIGNS', houses: 'EQUAL', roga: 'SATURN' },
    dashas: 'all',
    dashaRules: { clock: 'EVEN', balance: 'ENTRY_MOON', birthPeriod: 'ELAPSED', depth: 3 },
  },
  MEAN: {},
};
// One annual dasha as every runner prints it: its seed, ring and year on
// one line, and its periods on another.
const dashaSaid = (d) =>
  [
    `${d.seed ?? '-'} ${d.ring.first} ${d.ring.remaining === null ? 'null' : d.ring.remaining.toFixed(9)}`,
    `${d.year.from.toFixed(9)} ${d.year.to.toFixed(9)}`,
    '|',
    d.ring.shares.map((s) => `${s.lord}/${s.sign ?? '-'}/${s.weight.toFixed(3)}`).join(' '),
  ].join(' ');
const periodsSaid = (d) =>
  d.periods.map((p) => `${p.path}:${p.lord}:${p.sign ?? '-'}:${p.from.toFixed(9)}:${p.to.toFixed(9)}`).join(' ');
// One saham as every runner prints it: its place, its clauses, its lord's
// strengths and how the seven stand to it.
const sahamSaid = (p) =>
  [
    `${p.longitudeDeg.toFixed(6)} ${p.sign} ${p.lord} ${p.house} ${p.addedSign}`,
    `S:${p.strong.join(',')} W:${p.weak.join(',')}`,
    `${p.lordVishwa} ${p.lordHarsha} ${p.inNodeAxis}`,
    p.seven.map((s) => `${s.drishti}/${s.relation}/${+s.company}`).join(' '),
  ].join(' | ');
for (const reading of ['SIDEREAL', 'TROPICAL', 'MEAN']) {
  const years = geo.chart.foundMany({
    instants: [2460482.5, 2460600.25],
    place,
    utcOffsetSeconds: 20700,
    varsha: { reading, through: 12, place: 'birth', ...MATTERS[reading] },
  });
  let i = 0;
  for (const chart of years) {
    put(`chart-${i}-varsha-${reading}-count`, chart.praveshas.length);
    for (const p of chart.sahams) put(`chart-${i}-varsha-${reading}-natal-saham-${p.saham}`, sahamSaid(p));
    for (const one of chart.praveshas) {
      put(`chart-${i}-varsha-${reading}-${one.year}`, one.instant);
      put(`chart-${i}-varsha-${reading}-${one.year}-muntha`, one.muntha.sign);
      put(`chart-${i}-varsha-${reading}-${one.year}-muntha-lord`, one.muntha.lord);
      put(`chart-${i}-varsha-${reading}-${one.year}-muntha-deg`, one.muntha.longitudeDeg);
      put(`chart-${i}-varsha-${reading}-${one.year}-annual-lagna`, one.annual.lagnaDeg);
      put(`chart-${i}-varsha-${reading}-${one.year}-annual-by-day`, one.annual.byDay);
      const b = one.annual.officeBearers;
      put(
        `chart-${i}-varsha-${reading}-${one.year}-annual-bearers`,
        [b.muntha, b.janmaLagna, b.varshaLagna, b.triRashi, b.dinaRatri].join(' '),
      );
      const lord = one.annual.yearLord;
      put(`chart-${i}-varsha-${reading}-${one.year}-year-lord`, lord.graha);
      put(`chart-${i}-varsha-${reading}-${one.year}-year-lord-chosen`, lord.chosen);
      put(`chart-${i}-varsha-${reading}-${one.year}-year-lord-bala`, lord.vishwa.toString());
      put(
        `chart-${i}-varsha-${reading}-${one.year}-yogas`,
        one.annual.yogas
          .map((p) => `${p.faster}>${p.slower}:${p.drishti}:${p.yoga}:${p.apartDeg.toFixed(6)}`)
          .join(' '),
      );
      const at = `chart-${i}-varsha-${reading}-${one.year}`;
      put(`${at}-states`, `R:${one.annual.retrograde.join(',')} C:${one.annual.combust.join(',')}`);
      for (const m of one.annual.matters) {
        matterSaid(`${at}-matter-${m.house}`, m);
      }
      for (const p of one.annual.sahams) put(`${at}-saham-${p.saham}`, sahamSaid(p));
      for (const d of one.annual.dashas) {
        put(`${at}-dasha-${d.system}`, dashaSaid(d));
        put(`${at}-dasha-${d.system}-periods`, periodsSaid(d));
      }
      put(
        `${at}-harsha`,
        one.annual.harsha
          .map((h) => `${h.graha}:${h.house}:${+h.sthana}${+h.uchchaSwakshetra}${+h.striPurusha}${+h.dinaRatri}:${h.total}:${h.grade}`)
          .join(' '),
      );
      put(
        `chart-${i}-varsha-${reading}-${one.year}-year-claims`,
        lord.claims
          .map((c) => `${c.graha}:${c.vishwa}:${c.portfolios}:${c.aspectsLagna}`)
          .join(' '),
      );
    }
    i += 1;
  }
}

const single = geo.chart.found({ instant: 2460482.5, place, utcOffsetSeconds: 20700 });
put('chart-single-lagna', single.lagnaDeg);
put('chart-single-agrees', single.lagnaDeg === charts.at(0).lagnaDeg);

// ── An almanac ─────────────────────────────────────────────────────────
// Three days, because a day's lists are ragged and two consecutive days
// with the same counts would not exercise the offsets.
const week = geo.almanac.of({
  from: gregorian(2024, 6, 17),
  to: gregorian(2024, 6, 19),
  place,
  utcOffsetSeconds: 20700,
});
put('almanac-days', week.length);
put('almanac-calendar', week.calendar);
put('almanac-place-lat', week.place.latitude);
put('almanac-model-fnv', fnv(week.model));
put('almanac-provenance-fnv', fnv(week.provenanceJson));

for (const day of week) {
  const i = day.index;
  put(`day-${i}-content-hash`, day.provenance.contentHash);
  putDay(`day-${i}`, day.day);
  put(`day-${i}-window-from`, day.window.from);
  put(`day-${i}-window-to`, day.window.to);
  put(`day-${i}-month`, day.month.month);
  put(`day-${i}-amanta`, day.month.amanta);
  put(`day-${i}-purnimanta`, day.month.purnimanta);
  put(`day-${i}-paksha`, day.month.paksha);
  put(`day-${i}-convention`, day.month.convention);
  put(`day-${i}-month-kind`, day.month.kind);
  put(`day-${i}-ayana`, day.ayana);
  put(`day-${i}-ritu`, day.ritu);
  put(`day-${i}-disha-shool`, day.dishaShool);
  // An absent value must be absent in all three, not nought in one.
  put(`day-${i}-sankranti`, day.sankranti === null ? 'none' : number(day.sankranti));
  put(`day-${i}-abhijit`, day.abhijit === null ? 'none' : number(day.abhijit.from));
  put(`day-${i}-abhijit-effective`, day.abhijit === null ? 'none' : day.abhijit.effective);
  put(`day-${i}-brahma`, day.brahma === null ? 'none' : number(day.brahma.from));
  // The counts are what the ragged layout turns on: if a binding's
  // prefix sum were off by a day, these would still agree and the spans
  // below would not.
  put(`day-${i}-tithi-count`, day.tithi.length);
  put(`day-${i}-nakshatra-count`, day.nakshatra.length);
  put(`day-${i}-yoga-count`, day.yoga.length);
  put(`day-${i}-karana-count`, day.karana.length);
  put(`day-${i}-kaala-count`, day.kaalas.length);
  put(`day-${i}-choghadiya-count`, day.choghadiya.length);
  put(`day-${i}-hora-count`, day.horas.length);
  put(`day-${i}-muhurta-count`, day.muhurtas.length);
  put(`day-${i}-moon-event-count`, day.moonEvents.length);
  put(`day-${i}-panchaka-count`, day.panchaka.length);
  put(`day-${i}-moon-sign-count`, day.moonSigns.length);
  put(`day-${i}-sun-sign-count`, day.sunSigns.length);
  put(`day-${i}-muhurta-yoga-count`, day.muhurtaYogas.length);
  put(`day-${i}-varjyam-count`, day.varjyam.length);
  put(`day-${i}-nakshatra-shool-count`, day.nakshatraShool.length);
  put(`day-${i}-chandra-vasa-count`, day.chandraVasa.length);
  put(`day-${i}-chandrashtama-count`, day.chandrashtama.length);
  put(`day-${i}-amrit-kalam-count`, day.amritKalam.length);
  put(`day-${i}-agni-vasa-count`, day.agniVasa.length);
  put(`day-${i}-ashubha-yoga-count`, day.ashubhaYogas.length);
  put(`day-${i}-bhadra-vasa-count`, day.bhadraVasa.length);
  put(`day-${i}-shiva-vasa-count`, day.shivaVasa.length);
  put(`day-${i}-named-panchaka-count`, day.namedPanchaka.length);
  put(`day-${i}-rahu-vasa-count`, day.rahuVasa.length);
  put(`day-${i}-punya-kala-count`, day.punyaKala.length);
  put(`day-${i}-maha-punya-kala-count`, day.mahaPunyaKala.length);
  for (const [limb, spans] of [
    ['tithi', day.tithi],
    ['nakshatra', day.nakshatra],
    ['yoga', day.yoga],
    ['karana', day.karana],
    ['varjyam', day.varjyam],
    ['nakshatra-shool', day.nakshatraShool],
    ['chandra-vasa', day.chandraVasa],
    ['chandrashtama', day.chandrashtama],
    ['amrit-kalam', day.amritKalam],
    ['agni-vasa', day.agniVasa],
    ['ashubha-yoga', day.ashubhaYogas],
    ['bhadra-vasa', day.bhadraVasa],
    ['shiva-vasa', day.shivaVasa],
    ['named-panchaka', day.namedPanchaka],
    ['rahu-vasa', day.rahuVasa],
    ['punya-kala', day.punyaKala],
    ['maha-punya-kala', day.mahaPunyaKala],
  ]) {
    spans.forEach((span, j) => {
      put(`day-${i}-${limb}-${j}`, span.member);
      put(`day-${i}-${limb}-${j}-whole-from`, span.whole.from);
      put(`day-${i}-${limb}-${j}-inside-to`, span.inside.to);
      put(`day-${i}-${limb}-${j}-sunrises`, span.sunrises);
      put(`day-${i}-${limb}-${j}-ends`, `${span.ends.ghati}-${span.ends.pala}-${span.ends.vipala}`);
    });
  }
  day.kaalas.forEach((kaala, j) => {
    put(`day-${i}-kaala-${j}`, kaala.kaala);
    put(`day-${i}-kaala-${j}-from`, kaala.from);
  });
  put(`day-${i}-hora-0-lord`, day.horas[0].lord);
  put(`day-${i}-hora-0-start`, day.horas[0].start);
  put(`day-${i}-hora-23-lord`, day.horas[day.horas.length - 1].lord);
  put(`day-${i}-choghadiya-0`, day.choghadiya[0].choghadiya);
  put(`day-${i}-choghadiya-0-daytime`, day.choghadiya[0].daytime);
  put(`day-${i}-muhurta-0-from`, day.muhurtas[0].from);
  put(`day-${i}-muhurta-last-daylight`, day.muhurtas[day.muhurtas.length - 1].daylight);
  {
    const daylight = day.muhurtas.filter((m) => m.daylight).length;
    put(
      `day-${i}-durmuhurtas`,
      day.muhurtas
        .flatMap((m, k) => (m.durmuhurta ? [m.daylight ? `D${k + 1}` : `N${k + 1 - daylight}`] : []))
        .join(' '),
    );
  }
  day.moonEvents.forEach((event, j) => {
    put(`day-${i}-moon-${j}-kind`, event.kind);
    put(`day-${i}-moon-${j}-instant`, event.instant);
  });
  day.muhurtaYogas.forEach((held, j) => {
    put(`day-${i}-yoga-held-${j}`, held.yoga);
    put(`day-${i}-yoga-held-${j}-cause`, held.because.kind);
    put(`day-${i}-yoga-held-${j}-tithi`, held.because.tithi ?? 'none');
  });
}
// `almanacDay` is the range of one unwrapped, and must agree.
const oneDay = geo.almanac.day({ date: gregorian(2024, 6, 17), place, utcOffsetSeconds: 20700 });
put('almanac-single-agrees', oneDay.day.sunrise === week.at(0).day.sunrise);

// ── A muhurta search ───────────────────────────────────────────────────
// Both rankings over 2024-11-25..27: the texts bar the windows for
// different reasons and the baseline scores them; and a thread ceremony,
// whose rules want grahas out of houses.
const listed = (items) => (items.length === 0 ? 'none' : items.join(' '));
for (const [name, rules, ranking] of [
  ['raman', 'RAMAN_MARRIAGE', 'TEXTS'],
  ['baseline', 'BASELINE_MARRIAGE', 'BASELINE'],
  ['upanayana', 'RAMAN_UPANAYANA', 'TEXTS'],
  ['griharambha', 'CHINTAMANI_GRIHARAMBHA', 'TEXTS'],
  ['bratabandha', 'CHINTAMANI_UPANAYANA', 'TEXTS'],
]) {
  const { muhurta } = geo.almanac.of({
    from: gregorian(2024, 11, 25),
    to: gregorian(2024, 11, 27),
    place,
    utcOffsetSeconds: 20700,
    muhurta: {
      rules,
      ranking,
      native: { star: 'ROHINI', moonSign: 'TAURUS', lagna: 'LEO' },
      daysWithWindows: 3,
      most: 12,
    },
  });
  const key = (what) => `muhurta-${name}${what}`;
  put(
    key('-counts'),
    [
      muhurta.windows.length,
      muhurta.closed.length,
      muhurta.daysJudged,
      muhurta.daysCut,
      muhurta.windowsBlackedOut,
      muhurta.ranking,
    ].join(' '),
  );
  put(key('-hash'), muhurta.provenance.contentHash);
  muhurta.windows.forEach((window, k) => {
    put(key(`-${k}`), `${number(window.at.from)} ${number(window.at.to)}`);
    put(key(`-${k}-clauses`), window.clauses.map((clause) => clause.clause).join(' '));
    put(
      key(`-${k}-bars`),
      listed(window.barredBy.map((bar) => (typeof bar === 'string' ? bar : bar.clause))),
    );
    put(
      key(`-${k}-placed`),
      listed(
        window.clauses
          .filter((clause) => clause.clause === 'UNWANTED_PLACEMENT')
          .map((clause) => `${clause.house}:${clause.by.join(',')}`),
      ),
    );
    put(
      key(`-${k}-score`),
      window.score === null
        ? 'none'
        : [
            window.score.value,
            window.score.cappedAt ?? 'none',
            listed(
              window.score.factors.map((f) => `${f.dimension}:${f.weight}:${f.graha ?? 'none'}`),
            ),
          ].join(' '),
    );
  });
  muhurta.closed.forEach((day, j) => {
    put(key(`-closed-${j}`), `${day.date.month}-${day.date.day} ${listed(day.by)}`);
  });
}

// ── Festivals ──────────────────────────────────────────────────────────
// The shipped pack, the pack amended by a rule of the consumer's own
// (Lakshmi puja on whichever day holds the new moon at sunrise), and the
// Nepal pack with a following rule of the consumer's own (two days after
// Lakshmi puja), over 2024-10-10..11-03.
const ownRule = {
  key: 'LAKSHMI_PUJA',
  source: 'the tithi at sunrise',
  month: 'masa.ASHWINA',
  tithi: 'tithi.AMAVASYA',
  at: { window: 'SUNRISE' },
  decide: [],
  otherwise: 'LATER',
};
// Two dated rules: the first of Kartik, and October's last Sunday.
const ownDated = [
  {
    key: 'KARTIK_FIRST',
    source: 'the first of Kartik',
    civilDate: { calendar: 'calendar.BIKRAM_SAMBAT', month: 7, day: 1 },
  },
  {
    key: 'LAST_SUNDAY',
    source: "October's last Sunday",
    civilWeekday: { calendar: 'calendar.GREGORIAN', month: 10, weekday: 'vara.RAVIVARA', nth: -1 },
  },
];
// A rule kept on the tenth of Rabi II by the tabular Hijri calendar,
// asked with the calendar moved a day toward a sighting.
const ownHijri = {
  key: 'RABI_II_TENTH',
  source: 'the tenth of Rabi II',
  civilDate: { calendar: 'calendar.HIJRI_TABULAR', month: 4, day: 10 },
};
const ownFollowing = {
  key: 'TWO_AFTER',
  source: 'two days after Lakshmi puja',
  after: 'LAKSHMI_PUJA',
  days: 2,
};
// One published set with each action, as every runner asks it: a SET
// moving Lakshmi puja, a WITHDRAW, an ADD and a SET no occurrence takes.
const day2024 = (month, day) => ({ calendar: 'GREGORIAN', year: 2024, month, day });
const publishedSet = {
  format: 'teistro.published/1',
  publisher: 'a patro printed in Nepal',
  id: 'np-2081',
  version: 3,
  entries: [
    { action: 'SET', rule: 'LAKSHMI_PUJA', day: day2024(11, 2), source: 'p. 1' },
    { action: 'WITHDRAW', rule: 'VIJAYA_DASHAMI', day: day2024(10, 12), source: 'p. 2' },
    { action: 'ADD', key: 'MINE', day: day2024(10, 20), names: { 'en-Latn': 'Mine' }, source: 'p. 3' },
    { action: 'SET', rule: 'HOLIKA', day: day2024(10, 25), source: 'p. 4' },
  ],
};
// Two festival groups over Dharmasindhu's pack: the Navaratra, whose span
// crosses the range's first day, and Deepavali's three days.
const ownGroups = [
  { key: 'NAVARATRA', members: ['NAVARATRA_ARAMBHA', 'MAHA_NAVAMI', 'VIJAYA_DASHAMI'], main: 'VIJAYA_DASHAMI', source: 'a test' },
  { key: 'DEEPAVALI', members: ['LAKSHMI_PUJA', 'BALI_PRATIPADA', 'YAMA_DWITIYA'], main: 'LAKSHMI_PUJA', source: 'a test' },
];
for (const [name, rules, published, hijriOffset, span, groups] of [
  ['shipped', 'DHARMASINDHU'],
  ['amended', ['DHARMASINDHU', ownRule]],
  ['nepal', ['NEPAL', ownFollowing]],
  ['dated', ['NEPAL', ...ownDated]],
  ['hijri', [ownHijri], undefined, 1],
  ['published', 'DHARMASINDHU', [publishedSet]],
  // A month the test provider's 2023 doubles: a monthly rule kept in its
  // adhika month says which month rule placed it (SR-93).
  ['malamasa', 'DHARMASINDHU', undefined, undefined, [gregorian(2023, 8, 20), gregorian(2023, 9, 10)]],
  ['grouped', 'DHARMASINDHU', undefined, undefined, undefined, ownGroups],
]) {
  // The shipped pack is asked of the lean call, the others of the
  // almanac's: the two answer alike, so the report cannot tell.
  const asked = {
    from: span ? span[0] : gregorian(2024, 10, 10),
    to: span ? span[1] : gregorian(2024, 11, 3),
    place,
    utcOffsetSeconds: 20700,
    festivals: {
      rules,
      ...(published ? { published } : {}),
      ...(hijriOffset ? { hijriOffset } : {}),
      ...(groups ? { groups } : {}),
    },
  };
  const festivals =
    name === 'shipped' ? geo.almanac.festivals(asked) : geo.almanac.of(asked).festivals;
  const key = (what) => `festivals-${name}${what}`;
  put(key('-counts'), `${festivals.observances.length} ${festivals.unjudged.length}`);
  put(key('-hash'), festivals.provenance.contentHash);
  festivals.observances.forEach((observance, k) => {
    const decided = observance.decidedBy;
    const by =
      decided.by === 'GUARD'
        ? `guard:${decided.index}`
        : decided.by === 'AFTER'
          ? `after:${decided.rule}:${decided.days}`
          : decided.by === 'EKADASHI'
            ? `ekadashi:${decided.pierced ? 'pierced' : 'pure'}:${decided.excess}`
            : 'otherwise';
    const [earlier, later] = observance.extents;
    put(
      key(`-${k}`),
      [
        observance.rule,
        observance.month,
        observance.adhika,
        `${observance.day.month}-${observance.day.day}`,
        observance.case,
        by,
        observance.choice,
        number(observance.tithi.from),
        number(earlier.held),
        number(later.held),
        observance.malamasa?.clause ?? '-',
      ].join(' '),
    );
  });
  festivals.ekadashis.forEach((fast, k) => {
    put(
      key(`-ekadashi-${k}`),
      [
        fast.rule,
        fast.tithi,
        fast.month,
        fast.adhika,
        `${fast.day.month}-${fast.day.day}`,
        fast.piercedAt ?? '-',
        fast.pierced,
        fast.excess,
        fast.choice,
        number(fast.tithis[1].from),
        fast.parana === undefined
          ? '-'
          : `${fast.parana.day.month}-${fast.parana.day.day} ${fast.parana.tithi} ${
              fast.parana.kept === null
                ? '-'
                : `${number(fast.parana.kept.span.from)} ${number(fast.parana.kept.span.to)} ${fast.parana.kept.fromBy} ${fast.parana.kept.toBy}`
            }`,
      ].join(' '),
    );
  });
  festivals.dated.forEach((kept, k) => {
    put(
      key(`-dated-${k}`),
      `${kept.rule} ${kept.day.month}-${kept.day.day} ${kept.on.calendar} ${kept.on.month}-${kept.on.day}`,
    );
  });
  // What published sets did, printed only where they did it, so an answer
  // asked without sets prints as it did.
  festivals.observances.forEach((observance, k) => {
    const p = observance.published;
    if (!p) return;
    const computed = p.computed ? `${p.computed.month}-${p.computed.day}` : '-';
    put(key(`-published-${k}`), `${observance.rule} ${p.status} ${p.set} ${p.version} ${computed}`);
  });
  festivals.added.forEach((added, k) => {
    put(key(`-added-${k}`), `${added.key} ${added.day.month}-${added.day.day} ${added.published.set}`);
  });
  festivals.unplaced.forEach((u, k) => {
    put(key(`-unplaced-${k}`), `${u.set} ${u.entry} ${u.rule} ${u.day.month}-${u.day.day}`);
  });
  festivals.applied.forEach((a, k) => {
    put(key(`-applied-${k}`), `${a.id} ${a.version} ${a.hash}`);
  });
  // Each group's span, printed only where there are some.
  const on = (d) => `${d.month}-${d.day}`;
  festivals.groups.forEach((span, k) => {
    put(key(`-group-${k}`), `${span.group} ${span.main} ${on(span.first)} ${on(span.last)}`);
    put(key(`-group-${k}-members`), span.members.map((m) => `${m.rule}:${m.day ? on(m.day) : '-'}`).join(' '));
    put(key(`-group-${k}-days`), span.days.map((d) => `${on(d.day)}:${d.gap ? '-' : d.members.join('+')}`).join(' '));
  });
}
// `festivals.observer` (festival-traditions.md): the Vaishnava's Ekadashi
// alone of Dharmasindhu's three, by the setting alone.
{
  const vaishnava = new Context({
    profile: 'parashari-classical',
    testProvider: true,
    settings: { festivals: { observer: 'VAISHNAVA' } },
  });
  const { ekadashis } = vaishnava.almanac.festivals({
    from: gregorian(2024, 10, 10),
    to: gregorian(2024, 11, 3),
    place,
    utcOffsetSeconds: 20700,
    festivals: { rules: 'DHARMASINDHU' },
  });
  put('festivals-observer', ekadashis.map((f) => `${f.rule} ${f.day.month}-${f.day.day}`).join(','));
  vaishnava.dispose();
}

// ── The lunar years ────────────────────────────────────────────────────
// 2024-03-20..04-20 holds a Chaitra Shukla Pratipada: two years, their
// bounds and their Jovian years.
{
  const { years } = geo.almanac.of({
    from: gregorian(2024, 3, 20),
    to: gregorian(2024, 4, 20),
    place,
    utcOffsetSeconds: 20700,
    years: true,
  });
  put('years-count', years.value.length);
  put('years-hash', years.provenance.contentHash);
  years.value.forEach((year, k) => {
    put(
      `years-${k}`,
      [
        year.samvatsara,
        year.count,
        year.vikrama,
        year.shaka,
        year.kali,
        year.viraNirvana,
        number(year.opened),
        number(year.began),
        number(year.ended),
        year.lupta ?? '-',
      ].join(' '),
    );
    put(
      `years-${k}-jovian`,
      listed(year.jovian.map((jovian) => `${jovian.member}:${jovian.count}:${number(jovian.from)}`)),
    );
    put(
      `years-${k}-rulers`,
      listed(
        year.rulers.map(
          (ruler) =>
            `${ruler.office}:${number(ruler.event)}:${ruler.readings.map((reading) => `${reading.rule}=${reading.lord}`).join(',')}`,
        ),
      ),
    );
  });
}

// ── The Nepal Sambat dates ─────────────────────────────────────────────
// 2024-10-30..11-03 holds Kartika's new moon, where the year turns.
{
  const { nepalSambat } = geo.almanac.of({
    from: gregorian(2024, 10, 30),
    to: gregorian(2024, 11, 3),
    place,
    utcOffsetSeconds: 20700,
    nepalSambat: true,
  });
  put('nepal-sambat-hash', nepalSambat.provenance.contentHash);
  put('nepal-sambat', listed(nepalSambat.value.map((d) => `${d.year}:${d.month}:${d.kind}:${d.paksha}:${d.day}`)));
}

// ── The day's sky ──────────────────────────────────────────────────────
{
  const { sky } = geo.almanac.of({
    from: gregorian(2024, 10, 30),
    to: gregorian(2024, 10, 31),
    place,
    utcOffsetSeconds: 20700,
    sky: true,
    skyStepMinutes: 60,
  });
  put('day-sky-hash', sky.provenance.contentHash);
  put('day-sky', listed(sky.value.map((d) => `${d.sun.state}:${d.sun.track.length}:${d.moon.state}:${d.moon.track.length}`)));
}

// ── The rites and the Tibetan year ─────────────────────────────────────
// The requests every runner sends: a sankalpa, a period of impurity and
// the first year after a death at Kathmandu, and the reasons a published
// day differs at Pokhara with Kathmandu beside it. Each answer's content
// hash proves the same request reached the same answer, and a line of its
// fields proves this binding read it.
{
  const ymd = (date) => `${date.year}-${date.month}-${date.day}`;
  const kathmandu = { latitude: 27.7172, longitude: 85.324, altitude: 1337 };
  const digest = geo.almanac.digest({
    from: { year: 2025, month: 10, day: 1 },
    days: 7,
    place: { ...kathmandu, altitude: 1400 },
    utcOffsetSeconds: 20700,
    festivals: { rules: 'NEPAL' },
  });
  put('rites-digest-seal', decodeDigest(digest).seal);
  const sankalpa = geo.almanac.sankalpa({
    at: 2461055.59375,
    place: { ...kathmandu, altitude: 1400 },
    utcOffsetSeconds: 20700,
    ayana: 'TROPICAL',
  });
  put('rites-sankalpa-hash', sankalpa.provenance.contentHash);
  // The same request by name: its brief keeps the answer key. A mask is
  // each binding's own test, since the wasm module carries no schema to
  // check one against.
  const asked = { at: 2461055.59375, latitudeDeg: 27.7172, longitudeDeg: 85.324, altitudeM: 1400, utcOffsetSeconds: 20700, ayana: 'TROPICAL' };
  put('rites-record-brief-key', geo.record('almanac.sankalpa', asked, { detail: 'BRIEF' }).provenance.answer_key);
  {
    const { date: day, vara, paksha, tithi, nakshatra } = sankalpa.value;
    put('rites-sankalpa', `${ymd(day)} ${vara} ${paksha} ${tithi} ${nakshatra}`);
  }
  // The same rite asked on Kathmandu's zone in 1985 and in 2026: each
  // instant read at the offset the zone had then.
  put(
    'requests-in-zone',
    [2446217.770833, 2461055.59375]
      .map((at) => geo.almanac.sankalpa({ at, place: { ...kathmandu, altitude: 1400 }, zone: ianaZone('Asia/Kathmandu') }))
      .map((answer) => answer.provenance.time.clock.offset)
      .join(' '),
  );
  const ashauch = geo.almanac.ashauch({
    place: kathmandu,
    utcOffsetSeconds: 20700,
    request: { key: 'grandfather', relation: 'SAPINDA', event: { event: 'DEATH', at: 2461051.677083 } },
  });
  put('rites-ashauch-hash', ashauch.provenance.contentHash);
  {
    const { start, end, days } = ashauch.value;
    put('rites-ashauch', `${number(start)} ${number(end)} ${days ?? 'none'}`);
  }
  const year = geo.almanac.firstYear({
    place: kathmandu,
    utcOffsetSeconds: 20700,
    request: { key: 'grandfather', at: 2461051.677083, firstAbdika: 'ELEVENTH_DAY', firstYearAdhika: 'NIJA' },
  });
  put('rites-first-year-hash', year.provenance.contentHash);
  {
    const { dayOne, eleventhDay, sapindana, rites } = year.value;
    put('rites-first-year', `${ymd(dayOne)} ${ymd(eleventhDay)} ${ymd(sapindana)} ${rites.length}`);
  }
  // No second sky: this context stands as the other, which tries none.
  // The days carry no calendar, as every runner writes them.
  const reasons = geo.almanac.publishedReasons({
    from: { year: 2026, month: 10, day: 10 },
    to: { year: 2026, month: 10, day: 12 },
    place: { latitude: 28.2096, longitude: 83.9856, altitude: 827 },
    utcOffsetSeconds: 20700,
    festivals: {
      rules: 'NEPAL',
      published: [
        {
          format: 'teistro.published/1',
          publisher: 'a patro printed in Nepal',
          id: 'np-2083',
          version: 3,
          entries: [
            {
              action: 'SET',
              rule: 'NAVARATRA_ARAMBHA',
              day: { calendar: 'GREGORIAN', year: 2026, month: 10, day: 11 },
              source: 'p. 41',
            },
          ],
        },
      ],
    },
    places: [{ name: 'Kathmandu', place: { ...kathmandu, altitude: 1400 }, utcOffsetSeconds: 20700 }],
  });
  put('rites-published-reasons-hash', reasons.provenance.contentHash);
  put('rites-published-reasons', reasons.reasons.length);
  // The signed pack the bindings' own tests pin
  // (`crates/sdk/tests/signed_pack.rs`): its bytes, signature and key.
  const hex = (text) => Uint8Array.from(text.match(/../gu).map((pair) => Number.parseInt(pair, 16)));
  const set = geo.almanac.publishedFromSigned(
    new TextEncoder().encode(
      '{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2083","version":3,' +
        '"entries":[{"action":"SET","rule":"GHATASTHAPANA","day":{"calendar":"GREGORIAN","year":2026,' +
        '"month":10,"day":11},"source":"p. 41"}]}',
    ),
    hex(
      'cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e213' +
        '32fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e',
    ),
    hex('ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c'),
    3,
  );
  put('rites-published-signed', `${set.id} ${set.version} ${set.entries.length} ${set.publisher}`);
  const tibetan = geo.calendar.tibetanYear(2026);
  put(
    'calendar-tibetan-year',
    [
      tibetan.year,
      tibetan.rabjung,
      tibetan.yearInRabjung,
      tibetan.samvatsara,
      tibetan.element,
      tibetan.gender,
      tibetan.animal,
    ].join(' '),
  );
}

// The rashifal batch every runner sends: a week read at sunrise with the
// baseline's weekly scores, and a day read at 06:00 reporting only Mars's
// and Saturn's events; both with each sign's plan.
{
  const week = { first: gregorian(2024, 6, 17), last: gregorian(2024, 6, 23), place, utcOffsetSeconds: 20700 };
  const day = { first: gregorian(2024, 6, 17), place, utcOffsetSeconds: 20700, snapshot: { at: 'CLOCK', hour: 6, minute: 0 }, events: ['MARS', 'SATURN'] };
  const ymd = (date) => `${date.year}-${date.month}-${date.day}`;
  const bare = (key) => key.slice(key.indexOf('.') + 1);
  const sealed = geo.chart.rashifalMany([week, day], 'WEEKLY', true);
  put('rashifal-hash', sealed.provenance.inputHash);
  sealed.value.forEach(({ period, baseline, plans }, n) => {
    const key = (what) => `rashifal-${n}${what}`;
    put(key('-period'), `${ymd(period.first)} ${ymd(period.last)} ${ymd(period.reference)} ${number(period.instant)}`);
    put(key('-panchanga'), `${period.panchanga.tithi} ${period.panchanga.yoga} ${period.panchanga.muhurtaYogas}`);
    period.transits.forEach((transit, g) => {
      put(key(`-transit-${g}`), `${transit.sign} ${number(transit.degrees)} ${period.retrograde[g] ? 1 : 0}`);
    });
    period.readings.forEach((reading, r) => {
      const { saturn } = reading;
      const verdicts = reading.gochar.grahas.map((g) => bare(g.verdict)).join(',');
      put(key(`-${r}`), `${reading.rashi} ${saturn.house} ${saturn.sadeSati ?? '-'} ${saturn.spell ? 1 : 0} ${verdicts} ${reading.events.length}`);
      reading.events.forEach((from, k) => {
        const { hit, sign } = from.event;
        put(key(`-${r}-event-${k}`), `${number(hit.instant)} ${hit.graha} ${hit.event.kind} ${sign} ${from.house} ${from.goodHouse ? 1 : 0}`);
      });
      const score = baseline?.[r];
      if (score) {
        const named = score.keyInfluences.map((k) => `${k.graha}:${k.house}:${bare(k.verdict)}`);
        put(
          key(`-${r}-baseline`),
          `${score.overall} ${score.areas.map((a) => a.score).join(',')} ${named.length ? named.join(',') : 'none'} ${bare(score.lucky.colour)} ${score.lucky.number} ${score.lucky.day} ${score.lucky.direction} ${score.band}`,
        );
      }
      if (plans) putPlan(geo, key(`-${r}-plan`), plans[r]);
    });
  });
}

// The Pancha Pakshi requests every runner sends, at Madras: a native by
// birth star in the dark half under Pulippani's lengths and relations over
// two days, and a bird named outright under the defaults for one.
{
  const madras = { latitude: 13.0827, longitude: 80.2707, altitude: 6 };
  const ymd = (date) => `${date.year}-${date.month}-${date.day}`;
  const asked = [
    {
      from: gregorian(1984, 10, 30),
      to: gregorian(1984, 10, 31),
      place: madras,
      utcOffsetSeconds: 19800,
      native: { nakshatra: 'nakshatra.UTTARA_ASHADHA', paksha: 'paksha.KRISHNA', rule: 'BY_PAKSHA' },
      rules: { subs: 'PULIPPANI', relations: 'PULIPPANI' },
    },
    { from: gregorian(1991, 5, 21), place: madras, utcOffsetSeconds: 19800, native: { bird: 'OWL' } },
  ];
  asked.forEach((request, r) => {
    const sealed = geo.almanac.pakshi(request);
    put(`pakshi-${r}-hash`, sealed.provenance.inputHash);
    sealed.value.forEach(({ date: civil, reading }, n) => {
      const key = `pakshi-${r}-${n}`;
      if (reading === null) {
        put(key, `${ymd(civil)} none`);
        return;
      }
      const { day } = reading;
      put(
        key,
        `${ymd(civil)} ${day.vara} ${day.paksha} ${number(day.sunrise)} ${number(day.sunset)} ${number(day.nextSunrise)} ${reading.bird} ${reading.deathBird} ${reading.deadToday} ${reading.eaters.join(',')}`,
      );
      reading.yamas.forEach((yama, k) => {
        const subs = yama.subs.map((s) => `${s.activity}:${s.owner}:${s.share}:${s.ownerIs}:${number(s.span.to)}`);
        put(
          `${key}-yama-${k}`,
          `${yama.half} ${yama.yama} ${number(yama.span.from)} ${number(yama.span.to)} ${yama.activity} ${yama.quality} ${subs.join(',')}`,
        );
      });
    });
  });
}

// The studies every runner sends (`03-design/research.md`): eight births
// at Kathmandu a few years apart, the shipped yogas as the predicates,
// compared by alternate labels, read against their own recombined
// population, each delivered by the Vimshottari at an event of its life
// under the age shuffle, and compared again inside two strata of four.
{
  const kathmandu = { latitude: 27.7172, longitude: 85.324 };
  const births = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => ({
    instant: 2447000.25 + 977.3 * i,
    place: kathmandu,
    utcOffsetSeconds: 20700,
  }));
  const rules = { shipped: ['YOGAS'] };
  const row = (r) => {
    const counts = r.counts.map((c) => `${c.present}:${c.absent}:${c.unreadable}:${c.unstable}`).join(',');
    if (r.p === undefined) return `${r.predicate} ${counts}`;
    const optional = (value) => (value === undefined || value === null ? 'none' : number(value));
    return `${r.predicate} ${counts} ${optional(r.observed)} ${r.p.exceed} ${number(r.p.value)} ${number(r.adjusted.maxT)} ${number(r.adjusted.holm)} ${number(r.adjusted.bh)} ${optional(r.exact)} ${optional(r.effect?.riskDifference.estimate)} ${optional(r.expected?.expected)} ${optional(r.effect?.pooled?.riskRatio?.estimate)} ${optional(r.effect?.pooled?.oddsRatio?.estimate)} ${optional(r.effect?.pooled?.homogeneityP)}`;
  };
  const putStudy = (name, answer) => {
    put(`research-${name}-hash`, answer.provenance.inputHash);
    if (answer.permutations !== undefined) {
      put(`research-${name}-test`, `${answer.permutations} ${number(answer.resolution)} ${answer.enumerated} ${answer.shuffle}`);
    }
    answer.rows.forEach((r, k) => put(`research-${name}-row-${k}`, row(r)));
  };
  const groups = births.map((_, i) => i % 2);
  putStudy('counts', geo.research.counts({ births, rules, holds: 'FORMED', design: { groups } }));
  putStudy(
    'compare',
    geo.research.compare({
      births,
      rules,
      design: { groups },
      test: { seed: 5, permutations: 199, contrast: { kind: 'CASE_VS_REST', case: 1 }, alpha: 0.05 },
    }),
  );
  putStudy('expected', geo.research.expected({ births, rules, control: { seed: 4, replicates: 3 } }));
  putStudy(
    'timed',
    geo.research.timed({
      subjects: births.map((birth, i) => ({ birth, event: birth.instant + 9000.5 + 211 * i })),
      rules,
      dasha: 'dasha_system.VIMSHOTTARI',
      shuffle: 'AGES_AT_EVENT',
      test: { seed: 3, permutations: 49 },
    }),
  );
  putStudy(
    'matched',
    geo.research.timed({
      subjects: births.map((birth, i) => ({ birth, event: birth.instant + 9000.5 + 211 * i })),
      rules,
      dasha: 'dasha_system.VIMSHOTTARI',
      shuffle: 'SELF_MATCHED',
      referents: { windowDays: 365.25, stepDays: 30 },
      test: { seed: 7, permutations: 99 },
    }),
  );
  putStudy(
    'strata',
    geo.research.compare({
      births,
      rules,
      design: { groups, strata: births.map((_, i) => Math.floor(i / 4)) },
      test: { seed: 6, permutations: 199, contrast: { kind: 'CASE_VS_REST', case: 1 } },
    }),
  );
}
geo.dispose();

// ── The Black Moon Lilith ──────────────────────────────────────────────
// The osculating apogee of two charts over the built-in sky, which the test
// provider cannot place: every column moves, and a wrong stride shows
// (`03-design/lilith.md`).
{
  // A signed one-zone pack of an imagined release, so a provenance naming
  // it can only have come from the pack (`03-design/zone-packs.md`).
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const hex = (text) => Uint8Array.from(text.match(/../gu).map((pair) => Number.parseInt(pair, 16)));
  const zonesLine = (zones) => `${zones.source} ${zones.version} ${zones.zones} ${zones.bundled}`;
  put('time-zone-database', zonesLine(sky.time.zoneDatabase()));
  // Two Kathmandu noons on its zone, before the pack replaces the database:
  // 1985 on +05:30 and 2026 on +05:45, each chart its own.
  const zonedCharts = sky.chart.foundMany({
    instants: [2446217.770833, 2461192.760417],
    place,
    zone: ianaZone('Asia/Kathmandu'),
  });
  const stated = zonedCharts.provenance.time.clock;
  const offsets = [...zonedCharts].map((chart) => chart.utcOffsetSeconds).join(' ');
  put('chart-in-zone', `${offsets} ${stated.offset} ${stated.tzdbVersion}`);
  put('almanac-packs-held', `${sky.almanac.changePack()?.hash ?? 'none'} ${sky.almanac.sunrisePack()?.hash ?? 'none'}`);
  const loaded = sky.time.loadZones(
    new TextEncoder().encode(
      '{"format":"teistro.zones/1","version":"2099a","zones":{"Asia/Kathmandu":"VFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAEAAAAAAAAAVFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAAAAAwAAABD/////ofJ9hAAAAAAeGDCoAQIAAE/8AAAAAE1YAAQAAFDcAApMTVQAKzA1MzAAKzA1NDUACjwrMDU0NT4tNTo0NQo="},"links":{"Asia/Katmandu":"Asia/Kathmandu"}}',
    ),
    hex('73a4a729d2d30fdf174da7411bf20d8ff297231d816d0004b7435b6e7b70449d2e128616f7fb7cdcb2d6d0aecab2e1a287f806da782520c99bfe770dd0b9b406'),
    hex('ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c'),
    '2099a',
  );
  put('time-zone-pack', zonesLine(loaded));
  const first = gregorian(2026, 11, 1);
  const { clock } = sky.almanac.inZone({ from: first, to: first, place, zone: ianaZone('Asia/Kathmandu') }).provenance.time;
  put('almanac-in-zone', `${clock.offset} ${clock.abbreviation} ${clock.tzdbVersion}`);
  const changes = sky.almanac.changes({
    first: { year: 2026, month: 11, day: 1 },
    last: { year: 2026, month: 11, day: 2 },
    latitudeDeg: place.latitude,
    longitudeDeg: place.longitude,
    altitudeM: place.altitude,
    utcOffsetSeconds: 20700,
  });
  const [point] = changes.points;
  put('almanac-changes', `${changes.points.length} ${point.kind} ${point.from} ${point.to}`);
  // November 2026's calendar cells (`03-design/month-cells.md`).
  const { cells } = sky.almanac.cells({
    from: { year: 2026, month: 11, day: 1 },
    to: { year: 2026, month: 11, day: 30 },
    place,
    utcOffsetSeconds: 20700,
  });
  const counted = (kind) => cells.filter((cell) => cell.kind === kind).length;
  put(
    'almanac-cells',
    `${cells.length} ${cells[0].tithi} ${cells[0].kind} ${counted('KSHAYA')} ${counted('VRIDDHI')} ${cells.reduce((sum, cell) => sum + cell.ends.length, 0)}`,
  );
  sky.dispose();
}
{
  // Both packs, signed by the gate over the standard tier's sky
  // (`03-design/change-packs.md`): each loaded and named, and a day read
  // from them the day computed. The wasm module's own tier is another sky,
  // so there each is refused by name.
  const file = (name) => readFileSync(`${process.env.TEISTRO_PARITY_PACKS}/${name}`);
  const key = file('publisher.key');
  const computed = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const packed = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const loaded = (load, line) => {
    try {
      return line(load());
    } catch (error) {
      return `refused ${error.field}`;
    }
  };
  put('packs-swapped', loaded(() => packed.almanac.loadChangePack(file('change.pack'), file('sunrise.sig'), key), (held) => held.hash));
  put('packs-change', loaded(() => packed.almanac.loadChangePack(file('change.pack'), file('change.sig'), key), (held) => `${held.run.from} ${held.run.to} ${held.sky} ${held.hash}`));
  put('packs-sunrise', loaded(() => packed.almanac.loadSunrisePack(file('sunrise.pack'), file('sunrise.sig'), key), (held) => `${held.run.from} ${held.run.to} ${held.places} ${held.sky} ${held.hash}`));
  const day = (sky) => sky.almanac.day({ date: gregorian(2026, 11, 1), place, utcOffsetSeconds: 20700 }).provenance.contentHash;
  put('packs-day', day(packed) === day(computed) ? 'as computed' : 'another day');
  computed.dispose();
  packed.dispose();
}
{
  const sky = new Context({ profile: 'western-tropical-default', ephemeris: 'BUILTIN' });
  const held = sky.chart.foundMany({ instants: [2451545.0, 2460676.5], place, utcOffsetSeconds: 20700, lilith: 'OSCULATING' });
  let k = 0;
  for (const chart of held) put(`lilith-${k++}`, lilithLine(chart.lilith));
  sky.dispose();
}

// ── The lagna table and the homa ahuti ─────────────────────────────────
// 15 June 2025 at Kathmandu over the built-in sky, each sign's span
// (`03-design/amrit-kalam-and-lagnas.md` §2) and each graha's share
// (crux C751).
{
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const day = sky.almanac.day({ date: gregorian(2025, 6, 15), place, utcOffsetSeconds: 20700, lagnas: true, homaAhuti: true });
  const tables = { lagnas: day.lagnas, 'homa-ahuti': day.homaAhuti };
  sky.dispose();
  put('lagnas-count', tables.lagnas.length);
  put('homa-ahuti-count', tables['homa-ahuti'].length);
  for (const [name, table] of Object.entries(tables)) {
    table.forEach((span, j) => {
      put(
        `${name}-${j}`,
        [span.member, number(span.whole.from), number(span.whole.to), number(span.inside.from), number(span.inside.to)].join(' '),
      );
    });
  }
}

// ── The day's markers ──────────────────────────────────────────────────
// 11 June 2025 at Kathmandu over the built-in sky, the full Moon passing
// from Jyeshtha in Scorpio to Mula (`03-design/day-markers.md` §3): the
// members only.
{
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const day = sky.almanac.of({ from: gregorian(2025, 6, 11), to: gregorian(2025, 6, 11), place, utcOffsetSeconds: 20700, markers: true, gowri: true, velas: true, uncertainty: true }).at(0);
  put('markers', day.markers.map((span) => span.member).join(' '));
  put('gowri', day.gowri.map((part) => part.gowri).join(' '));
  put('velas', day.velas.map((part) => part.vela).join(' '));
  const band = day.uncertainty;
  put(
    'uncertainty.band',
    band.band,
  );
  // Each number its own line, so it is compared as a number.
  put('uncertainty.delta-t', number(band.deltaTSeconds));
  put('uncertainty.limbs', numberOrDash(band.limbsSeconds));
  put('uncertainty.sunrise', numberOrDash(band.sunriseSeconds));
  put('uncertainty.moonrise', numberOrDash(band.moonriseSeconds));
  sky.dispose();
}

// ── The navatara chakra ────────────────────────────────────────────────
// Ashwini's, every row `star:tara:round:special` (`03-design/navatara-chakra.md`).
put(
  'navatara',
  ctx.almanac
    .navatara('nakshatra.ASHWINI')
    .map((row) => `${row.nakshatra}:${row.tara}:${row.cycle}:${row.special ?? '-'}`)
    .join(' '),
);

// ── The sky view ───────────────────────────────────────────────────────
// Kathmandu at 18:00 UTC on 31 October 2026 over the built-in sky
// (`03-design/sky-view.md`): the hash, each list's length, the Moon and
// the ascendant.
{
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const { value, provenance } = sky.almanac.skyView({ place, at: 2461345.25 });
  sky.dispose();
  put('sky-view-hash', provenance.contentHash);
  put('sky-view-count', `${value.grahas.length} ${value.stars.length} ${value.ecliptic.length} ${value.horizon.length}`);
  const moon = value.grahas.find((one) => one.graha === 'graha.MOON');
  put('sky-view-moon', `${number(moon.altitudeDeg)} ${number(moon.refractedAltitudeDeg)} ${number(moon.azimuthDeg)}`);
  const ascendant = value.ecliptic.find((point) => point.kind === 'ASCENDANT');
  put('sky-view-ascendant', `${number(ascendant.longitudeDeg)} ${number(ascendant.azimuthDeg)}`);
}

// ── The sky pose ───────────────────────────────────────────────────────
// The same sky through a phone's camera facing east-south-east, tipped up
// and turned (`03-design/sky-pose.md`): the hash, the vertical field, how
// many of each list are in view, the Moon's placement and the ascendant's.
{
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const pose = { azimuthDeg: 100, altitudeDeg: 25, rollDeg: -12, horizontalFovDeg: 66, aspectRatio: 0.5625 };
  const { value, provenance } = sky.almanac.skyPose({ place, at: 2461345.25, pose });
  sky.dispose();
  put('sky-pose-hash', provenance.contentHash);
  put('sky-pose-vertical', number(value.verticalFovDeg));
  const seen = (list) => list.filter((placed) => placed.inView).length;
  const { grahas, stars, ecliptic, horizon } = value.screen;
  put('sky-pose-in-view', `${seen(grahas)} ${seen(stars)} ${seen(ecliptic)} ${seen(horizon)}`);
  const placed = (one) =>
    `${one.inView} ${one.x === null ? 'null' : number(one.x)} ${one.y === null ? 'null' : number(one.y)} ${number(one.offAxisDeg)}`;
  put('sky-pose-moon', placed(grahas[value.sky.grahas.findIndex((one) => one.graha === 'graha.MOON')]));
  put('sky-pose-ascendant', placed(ecliptic[value.sky.ecliptic.findIndex((point) => point.kind === 'ASCENDANT')]));
}

// ── The panchanga's own longitudes ─────────────────────────────────────
// Two instants in Kathmandu over the built-in sky
// (`03-design/panchanga-reach.md` §3): the hash, then each instant's Sun,
// Moon, elongation and yoga sum, and its tithi, nakshatra and yoga.
{
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const { value, provenance } = sky.almanac.limbAngles({ place, instants: [2461345.25, 2461360.5] });
  sky.dispose();
  const bare = (members, degrees, count) => Object.values(members)[Math.min(Math.floor(degrees / (360 / count)), count - 1)].split('.')[1];
  put('limb-angles-hash', provenance.contentHash);
  put('limb-angles-count', String(value.length));
  value.forEach((one, n) => {
    put(
      `limb-angles-${n}`,
      `${number(one.sunDeg)} ${number(one.moonDeg)} ${number(one.elongationDeg)} ${number(one.yogaDeg)} ` +
        `${bare(Tithi, one.elongationDeg, 30)} ${bare(Nakshatra, one.moonDeg, 27)} ${bare(Yoga, one.yogaDeg, 27)}`,
    );
  });
}

// ── The season's blackouts ─────────────────────────────────────────────
// Chaturmas, the malmas and Kharmas over 2026 by `nepali-drik`, days read
// at +05:45 (`03-design/panchanga-reach.md` §2): the hash, then each
// blackout's kind and bounds.
{
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const { value, provenance } = sky.almanac.blackouts({
    from: gregorian(2026, 1, 1),
    to: gregorian(2026, 12, 31),
    utcOffsetSeconds: 20700,
    kinds: ['CHATURMAS', 'ADHIKA_MASA', 'KHARMAS'],
  });
  sky.dispose();
  put('blackouts-hash', provenance.contentHash);
  put('blackouts-count', String(value.length));
  value.forEach((one, n) => {
    put(`blackouts-${n}`, `${one.kind.split('.')[1]} ${number(one.at.from)} ${number(one.at.to)}`);
  });
}

// ── The settings explained and compared ────────────────────────────────
// `nepali-drik` with the node patched per call, every knob explained, and
// the knobs on which the committee's profile and `nepali-drik` part
// (`03-design/settings-and-profiles.md` §3.5).
{
  const drik = new Context({ profile: 'nepali-drik' });
  const mean = drik.withSettings({ frame: { node: 'MEAN' } });
  const explained = mean.explainSettings();
  const knob = (name) => explained.knobs.find((one) => one.knob === name);
  const [node, centre] = [knob('frame.node'), knob('frame.centre')];
  const cited = explained.knobs.filter((one) => one.citation !== null).length;
  put('settings-explain', `${explained.knobs.length} ${cited} ${node.layer} ${centre.layer} ${centre.profile ?? '-'}`);
  put('settings-explain-hash', explained.settingsHash);
  put('settings-explain-effect', node.effect);
  const committee = new Context({ profile: 'nepali-committee' });
  const diff = committee.diffSettings(drik);
  put('settings-diff', diff.knobs.map((one) => `${one.knob}:${one.moves}`).join(','));
  committee.dispose();
  mean.dispose();
  drik.dispose();
  // The range as data (SR-136).
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const { ephemeris: span, bikramSambat: bs, holidays } = sky.coverage();
  const day = (date) => `${date.year}-${String(date.month).padStart(2, '0')}-${String(date.day).padStart(2, '0')}`;
  put(
    'coverage',
    `${day(span.first)} ${day(span.last)} ${bs.firstYear} ${bs.lastYear} ${bs.officialFirstYear} ${bs.officialLastYear} `
      + holidays.map((one) => `${one.set}:${one.years.join('+')}`).join(','),
  );
  sky.dispose();
}

// ── Aayadi ─────────────────────────────────────────────────────────────
// The gloss's 29 by 7 hastas under Muhurta Chintamani and Samarangana:
// each quantity `QUANTITY:count`, the vyaya's kind, the tara, then each
// clause `CLAUSE:holds` (`03-design/aayadi.md`).
for (const [line, system, owner] of [
  ['aayadi_chintamani', 'CHINTAMANI', 'ANURADHA'],
  ['aayadi_samarangana', 'SAMARANGANA', 'BHARANI'],
]) {
  const reading = ctx.almanac.aayadi({ system, length: 29, breadth: 7, owner });
  put(
    line,
    [
      ...reading.quantities.map((reckoned) => `${reckoned.quantity}:${reckoned.count}`),
      `vyaya:${reading.vyaya ?? '-'}`,
      `tara:${reading.tara ?? '-'}`,
      ...reading.clauses.map((judged) => `${judged.clause}:${judged.holds}`),
    ].join(' '),
  );
}

// ── The moonrise convention ────────────────────────────────────────────
// Kathmandu on 5 January 2026 over the built-in sky under nepali-drik
// (SR-102, SR-113): the day opens at the disc's centre with refraction
// while the Moon rises by the upper limb; then the Moon asked for the
// centre too, and both under the horizon model's refracted dip.
for (const [name, settings] of [
  ['own', {}],
  ['centre', { day: { moonrise: { kind: 'NAMED', which: 'CENTRE_REFRACTION' } } }],
  ['dipped', { day: { horizon: { dip: 'REFRACTED' } } }],
]) {
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN', settings });
  const days = sky.almanac.of({
    from: gregorian(2026, 1, 5),
    to: gregorian(2026, 1, 5),
    place,
    utcOffsetSeconds: 20700,
  });
  const [day] = days;
  sky.dispose();
  const rise = day.moonEvents.find((event) => event.kind === 'RISE');
  put(`moonrise-${name}`, `${number(day.day.sunrise)} ${number(rise === undefined ? 0 : rise.instant)}`);
}

// ── The eclipses ───────────────────────────────────────────────────────
// September 2025 at Kathmandu over the built-in sky, which the test
// provider cannot complete: a total lunar eclipse seen whole and a
// partial solar one the place does not see (`03-design/eclipses.md`).
{
  const sky = new Context({ profile: 'nepali-drik', ephemeris: 'BUILTIN' });
  const { eclipses } = sky.almanac.of({
    from: gregorian(2025, 9, 1),
    to: gregorian(2025, 9, 30),
    place,
    utcOffsetSeconds: 20700,
    eclipses: true,
  });
  sky.dispose();
  const maybe = (value) => (value === null ? '-' : number(value));
  const moment = (m) => (m === null ? '-' : `${number(m.at)}@${number(m.altitudeDeg)}`);
  const seen = (s) => (s === null ? '-' : `${number(s.from)}..${number(s.to)}`);
  put('eclipses-hash', eclipses.provenance.contentHash);
  put('eclipses-count', `${eclipses.value.lunar.length} ${eclipses.value.solar.length}`);
  eclipses.value.lunar.forEach(({ eclipse, here, vedha }, k) => {
    const c = eclipse.contacts;
    put(
      `eclipses-lunar-${k}`,
      [eclipse.kind, eclipse.shadow, number(eclipse.greatest), number(eclipse.gamma), number(eclipse.umbralMagnitude), number(eclipse.penumbralMagnitude)].join(' '),
    );
    put(`eclipses-lunar-${k}-contacts`, [c.p1, c.u1, c.u2, c.u3, c.u4, c.p4].map(maybe).join(' '));
    put(
      `eclipses-lunar-${k}-here`,
      [here.p1, here.u1, here.u2, here.greatest, here.u3, here.u4, here.p4].map(moment).concat(seen(here.seen), seen(here.umbralSeen)).join(' '),
    );
    const largest = here.seenMaximum;
    put(
      `eclipses-lunar-${k}-seen-maximum`,
      [largest.why, moment(largest.moment), maybe(largest.umbralMagnitude), maybe(largest.penumbralMagnitude)].join(' '),
    );
    put(`eclipses-lunar-${k}-vedha`, seen(vedha));
  });
  eclipses.value.solar.forEach(({ eclipse, here, vedha }, k) => {
    put(
      `eclipses-solar-${k}`,
      [eclipse.kind, number(eclipse.greatest), number(eclipse.gamma), number(eclipse.magnitude), number(eclipse.point.latitude), number(eclipse.point.longitude)].join(' '),
    );
    put(
      `eclipses-solar-${k}-here`,
      here === null
        ? '-'
        : [here.kind, number(here.magnitude), number(here.obscuration)]
            .concat([here.first, here.second, here.third, here.fourth, here.maximum].map(moment), seen(here.seen))
            .join(' '),
    );
    const largest = here?.seenMaximum;
    put(
      `eclipses-solar-${k}-seen-maximum`,
      largest === undefined
        ? '-'
        : [largest.why, moment(largest.moment), maybe(largest.magnitude), maybe(largest.obscuration)].join(' '),
    );
    put(`eclipses-solar-${k}-vedha`, seen(vedha));
  });
}

// ── The surface's shape ─────────────────────────────────────────────
//
// The lines above compare what the bindings ANSWER. These compare where
// an operation LIVES: every key is the canonical `area.operation` path,
// and the member each binding references beside it is its own spelling
// of it. A binding that moved an operation to another area, or renamed
// one, prints a key the others do not and the gate fails — which is what
// `03-design/surface-areas.md` asks of this runner, and what
// `check-parity` could not see before.
//
// Referenced rather than called: a call needs arguments and some of them
// need an ephemeris, and what is being compared is the shape.
const shape = new Context({ testProvider: true, profile: 'nepali-drik' });
for (const [path, member] of [
  ['calendar.date_of', shape.calendar.dateOf],
  ['calendar.fixed_of', shape.calendar.fixedOf],
  ['calendar.convert', shape.calendar.convert],
  ['calendar.in_era', shape.calendar.inEra],
  ['calendar.weekday_of', shape.calendar.weekdayOf],
  ['calendar.month_length', shape.calendar.monthLength],
  ['calendar.is_leap', shape.calendar.isLeap],
  ['calendar.add', shape.calendar.add],
  ['calendar.between', shape.calendar.between],
  ['calendar.tibetan_year', shape.calendar.tibetanYear],
  ['time.resolve', shape.time.resolve],
  ['time.civil_of', shape.time.civilOf],
  ['time.convert', shape.time.convert],
  ['time.delta_t', shape.time.deltaT],
  ['intl.locale', shape.intl.locale],
  ['intl.render', shape.intl.render],
  ['intl.has', shape.intl.has],
  ['intl.transliterate', shape.intl.transliterate],
  ['intl.entity', shape.intl.entity],
  ['intl.messages', shape.intl.messages],
  ['intl.load_pack', shape.intl.loadPack],
  ['keys.id', shape.keys.id],
  ['keys.name', shape.keys.name],
  ['matching.naam', shape.matching.naam],
  ['matching.band', shape.matching.band],
  ['numerology.profile', shape.numerology.profile],
  ['naming.syllables', shape.naming.syllables],
  ['naming.read', shape.naming.read],
  ['naming.check', shape.naming.check],
  ['naming.of', shape.naming.of],
  ['naming.load', shape.naming.load],
  ['naming.suggest', shape.naming.suggest],
  ['frame.canonical', shape.frame.canonical],
  ['frame.pack', shape.frame.pack],
  ['frame.unpack', shape.frame.unpack],
  ['geo.load', shape.geo.load],
  ['geo.resolve', shape.geo.resolve],
  ['geo.search', shape.geo.search],
  ['geo.reverse', shape.geo.reverse],
  ['geo.names', shape.geo.names],
  ['geo.place', shape.geo.place],
  ['geo.list', shape.geo.list],
  ['chart.layout', shape.chart.layout],
  ['chart.found', shape.chart.found],
  ['chart.found_many', shape.chart.foundMany],
  ['chart.rashifal', shape.chart.rashifal],
  ['chart.rashifal_many', shape.chart.rashifalMany],
  ['chart.disagreements', shape.chart.disagreements],
  ['chart.mundane', shape.chart.mundane],
  ['chart.relocated', shape.chart.relocated],
  ['chart.astrocartography', shape.chart.astrocartography],
  ['almanac.of', shape.almanac.of],
  ['almanac.festivals', shape.almanac.festivals],
  ['almanac.disagreements', shape.almanac.disagreements],
  ['almanac.digest', shape.almanac.digest],
  ['almanac.festival_calendar', shape.almanac.festivalCalendar],
  ['almanac.next', shape.almanac.next],
  ['almanac.sentences', shape.almanac.sentences],
  ['almanac.anniversaries', shape.almanac.anniversaries],
  ['almanac.occurrences', shape.almanac.occurrences],
  ['almanac.festivalPack', shape.almanac.festivalPack],
  ['almanac.day', shape.almanac.day],
  ['almanac.pakshi', shape.almanac.pakshi],
  ['almanac.sankalpa', shape.almanac.sankalpa],
  ['almanac.sankalpa_words', shape.almanac.sankalpaWords],
  ['almanac.ashauch', shape.almanac.ashauch],
  ['almanac.first_year', shape.almanac.firstYear],
  ['almanac.navatara', shape.almanac.navatara],
  ['almanac.aayadi', shape.almanac.aayadi],
  ['almanac.published_reasons', shape.almanac.publishedReasons],
  ['almanac.published_from_signed', shape.almanac.publishedFromSigned],
  ['almanac.change_pack', shape.almanac.changePack],
  ['almanac.load_change_pack', shape.almanac.loadChangePack],
  ['almanac.sunrise_pack', shape.almanac.sunrisePack],
  ['almanac.load_sunrise_pack', shape.almanac.loadSunrisePack],
  ['almanac.changes', shape.almanac.changes],
  ['almanac.cells', shape.almanac.cells],
  ['almanac.in_zone', shape.almanac.inZone],
  ['time.load_zones', shape.time.loadZones],
  ['time.zone_database', shape.time.zoneDatabase],
  ['research.counts', shape.research.counts],
  ['research.compare', shape.research.compare],
  ['research.expected', shape.research.expected],
  ['research.timed', shape.research.timed],
  ['engine.names', shape.engine.names],
  ['engine.signature', shape.engine.signature],
  ['engine.call', shape.engine.call],
  ['engine.call_json', shape.engine.callJson],
  ['engine.manifest', shape.engine.manifest],
  ['engine.manifest_json', shape.engine.manifestJson],
  ['(root).engine', shape.engine],
  ['(root).positions', shape.positions],
  ['(root).profile', shape.profile],
  ['(root).settings', shape.settings],
  ['(root).settings_json', shape.settingsJson],
  ['(root).settings_hash', shape.settingsHash],
  ['(root).dispose', shape.dispose],
]) {
  put(`surface.${path}`, member === undefined || member === null ? 'missing' : 'present');
}
shape.dispose();

// A varga scheme the settings choose (`03-design/varga-schemes.md`):
// Kashinatha's hora for the D2, and a consumer's broken row refused with
// its field in the message.
{
  const kashinatha = { D2: { kind: 'NAMED', which: 'KASHINATHA' } };
  const hora = new Context({ testProvider: true, settings: { vargas: { schemes: kashinatha } } });
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const [d2] = hora.chart.found({ instant: 2451545, place, utcOffsetSeconds: 20700, vargas: ['varga.D2'] }).vargas;
  d2.grahas.forEach((placed, j) => put(`varga-scheme-kashinatha-graha-${j}`, `${placed.graha} ${placed.at.sign}`));
  hora.dispose();
  const broken = { kind: 'CUSTOM', classifier: 'ALL', groups: [{ spans: { spans: 'EQUAL' }, map: { map: 'LISTED', signs: [0] } }] };
  try {
    new Context({ testProvider: true, settings: { vargas: { schemes: { D9: broken } } } }).dispose();
    put('varga-scheme-refused', 'false');
  } catch (error) {
    put('varga-scheme-refused', `${error.message.includes('vargas.schemes.D9.groups[0].map.signs')}`);
  }
}

for (const key of [...report.keys()].sort()) {
  process.stdout.write(`${key}\t${report.get(key)}\n`);
}
