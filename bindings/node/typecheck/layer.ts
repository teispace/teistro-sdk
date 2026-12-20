// The ergonomic layer's declarations, type-checked with the rest.
//
// Its own file so a change to `index.d.ts` fails here rather than in an
// application. Every `@ts-expect-error` is a proof, as in `consumer.ts`.

import type {
  ResolvedPlace,
  FoundPlace,
  NearbyPlaces,
  PlaceNames,
  NamedPlace,
  GeoSource,
  DispositorChain,
  DispositorEnd,
  Dispositions,
  ChakraCell,
  ChakraStar,
  GrahaVedha,
  Sarvatobhadra,
  SarvatobhadraRequest,
  TithiPravesha,
  TithiPraveshaRequest,
  MasaPravesha,
  MasaPraveshaRequest,
  MasaPhala,
  MasaDasha,
  MasaDashaPeriod,
  MonthHouse,
  MonthHouseClause,
  MonthLord,
  MonthLordPlace,
  MonthLordClause,
  Dinesha,
  DayBearers,
  DinaPhala,
  DayHouseClause,
  DayClause,
  DayLord,
  MoonState,
  WesternConfiguration,
  WesternConfigurationRequest,
  DossierRequest,
  TithiRule,
  VedhaMotion,
  VedhaReach,
  KarakaBhava,
  LilithPosition,
  SthiraKaraka,
  Air,
  Antiscia,
  AntisciaRequest,
  AntiscionRow,
  Composite,
  CompositePlanet,
  CuspAntiscion,
  Partner,
  DavisonBirth,
  Declinations,
  MidpointRequest,
  MidpointRow,
  ParallelRequest,
  ParallelRow,
  SynastryMidpointRow,
  SynastryRequest,
  SynastryParallelRow,
  SynastryRow,
  WesternAspectRequest,
  WesternAspectRow,
  WesternHousePlacement,
  WesternHouseRequest,
  WesternHouses,
  AshtaKoota,
  NaamMilan,
  NameChecked,
  NameClauseRow,
  NameInitial,
  NameRead,
  NameRefusal,
  Names,
  LoadedBook,
  PadaSyllable,
  SpelledName,
  Suggested,
  Suggestions,
  Birth,
  Book,
  NamingRules,
  SuggestFilter,
  SyllablesOf,
  Avakahada,
  BirthEclipse,
  BirthSyllable,
  Moment,
  MoonStay,
  GhatiPala,
  RisingSign,
  NaamRules,
  NumerologyProfile,
  CivilPart,
  CivilText,
  Lexicon,
  LexiconRequest,
  DatesRequest,
  FoundDates,
  ClaimsRequest,
  ClaimsAnswer,
  IssueRequest,
  Issued,
  ReceiptCheck,
  ElectRequest,
  ElectAnswer,
  ObservanceRequest,
  ObservanceAnswer,
  PeopleRequest,
  PeopleAnswer,
  Lookup,
  LookupRequest,
  DateTextRequest,
  InWords,
  InWordsRequest,
  TimeTextRequest,
  NumerologyRules,
  RecordedSettings,
  RashifalAnswer,
  RashifalAnswers,
  RashifalSealed,
  ReadingArea,
  ReadingHedge,
  ReadingItem,
  ReadingPlan,
  RashifalRequest,
  BaselineScore,
  NameSyllable,
  KootaReading,
  Kuja,
  KujaLifts,
  KujaReading,
  MarriageDosha,
  Porutham,
  PoruthamReading,
  MatchingRequest,
  HarmonicChart,
  HarmonicPlaced,
  HarmonicRequest,
  HarmonicRow,
  Almanac,
  BlackoutKind,
  LunarEclipseKind,
  AlmanacDay,
  AnnualDashaSystem,
  Body,
  BuildInfo,
  Calendar,
  Chart,
  MundaneChart,
  Relocation,
  Astrocartography,
  AstroLine,
  ChartBatchRequest,
  Charts,
  Context,
  ContextInit,
  NavataraRow,
  SpecialStar,
  Aayadi,
  CellKind,
  DayCell,
  DayCells,
  AayadiReckoned,
  Tara,
  DashaPeriod,
  EphemerisProvider,
  Eclipses,
  NepalSambatDate,
  NepalSambatDates,
  EkadashiKinds,
  EkadashiRule,
  EkadashiVedha,
  Mahadvadashi,
  MahadvadashiKind,
  Parana,
  NakshatraBar,
  Anniversary,
  AnniversaryDay,
  ParanaBarred,
  ParanaEdge,
  ParanaKept,
  ParanaWindow,
  VrataEdge,
  VrataParana,
  VrataParanaTime,
  DatedObservance,
  DatedRule,
  FestivalAnswer,
  MalamasaClause,
  FestivalPack,
  FestivalPackListing,
  FestivalRequest,
  FestivalRule,
  FollowingRule,
  HitRequest,
  SadeSatiRequest,
  AccidentLine,
  Dignities,
  DignityKind,
  DignityRequest,
  FortitudeRequest,
  Fortitudes,
  LotPlace,
  LotRequest,
  ConsiderationRules,
  Considerations,
  Perfection,
  PerfectionRequest,
  Matter,
  ProgressionsRequest,
  Progressions,
  ProgressedContact,
  ProgressedParallel,
  MutualContact,
  NatalPoint,
  Motion,
  Application,
  ApplicationKind,
  Impediment,
  ImpedimentKind,
  Translation,
  Collection,
  Way,
  Lots,
  PlacedLot,
  Almuten,
  Almutens,
  AlmutenTotal,
  PlanetAccidents,
  GrahaName,
  KpLords,
  KpReading,
  KpRequest,
  KamboolaGrade,
  Prashna,
  PrashnaRequest,
  TajikaOffices,
  AmatyaDevata,
  Devotion,
  Remedies,
  RemedyRequest,
  LalKitab,
  LalKitabRequest,
  PakshiActivity,
  PakshiBird,
  PakshiDay,
  PakshiDays,
  DisagreementRequest,
  ChartDisagreementRequest,
  ChartDisagreements,
  SignPlacement,
  MoonStar,
  RunningLord,
  FestivalCalendarRequest,
  Sankalpa,
  SankalpaAnswer,
  SankalpaWordsAnswer,
  BandWords,
  BandRequest,
  GunaBand,
  SankalpaWordsRequest,
  SankalpaRequest,
  Ashauch,
  AshauchAnswer,
  AshauchClause,
  AshauchQuery,
  AshauchRunning,
  FirstYearAnswer,
  FirstYearQuery,
  FirstYearRite,
  FirstYearSchedule,
  TibetanYear,
  Disagreements,
  DayDisagreement,
  DisagreementReason,
  LimbChange,
  EkadashiDisagreement,
  MonthDisagreement,
  PakshiRelation,
  PakshiRequest,
  PakshiSpan,
  ResearchBirth,
  ResearchCounts,
  ResearchRow,
  ResearchTested,
  Rectification,
  RectificationRequest,
  BaselineNote,
  PlanetDignity,
  Reception,
  TermEntry,
  LayoutHolds,
  LayoutKey,
  LayoutRow,
  LunarEclipseHere,
  MuhurtaAnswer,
  MuhurtaBar,
  MuhurtaRequest,
  MuhurtaUnwanted,
  PositionsRequest,
  RashiDashaDefinition,
  RuleRequest,
  Scale,
  SeenAt,
  SolarEclipseHere,
  SolarEclipseView,
  SolarSeenMaximum,
  ShippedTheme,
  Theme,
  nepalOfficial,
} from '../lib/index.js';
import { ChartLayout, Point, Varga, altitude, latitude, longitude } from '../lib/catalogue.js';
import type {
  AgniVasa,
  AshubhaYoga,
  Ayanamsha,
  BhadraVasa,
  DayMarker,
  DeltaTBand,
  Gowri,
  Vela,
  Panchaka,
  ShivaVasa,
  ChainEnd,
  Direction,
  Gender,
  TibetanAnimal,
  TibetanElement,
  ChosenBy,
  Gana,
  Graha,
  Masa,
  MonthKind,
  Paksha,
  Rashi,
  Saham,
  SahamStrong,
  SahamWeak,
  Signification,
  Vara,
  Tithi,
  Nakshatra,
  VastuYoni,
  VyayaKind,
  Colour,
  LifeArea,
  ScoreBand,
} from '../lib/catalogue.js';
import type { CalendarDate, Confidence, PolarDay, Provenance, Step } from '../lib/index.js';
import { ashauchRunning, decodeProvenance, returnsRequest } from '../lib/index.js';

declare const build: BuildInfo;
declare function refuse(info: BuildInfo, named: boolean): string | null;

/** The build handshake, typed. */
function handshake(): string {
  const refusal: string | null = refuse(build, true);
  // @ts-expect-error a build is described, not guessed at
  const missing: number = build.commit;
  // @ts-expect-error the report is read, never edited
  build.sdk = '9.9.9';
  return `${build.sdk} ${String(missing)} ${refusal ?? 'taken'}`;
}

declare const ctx: Context;
declare const someDate: CalendarDate;

/** The whole scenario, typed. */
function scenario(): string {
  const request: PositionsRequest = {
    instants: [2451545, 2451546],
    bodies: ['graha.SUN' as unknown as Body, 'MOON'],
    speeds: true,
  };
  const positions = ctx.positions(request);
  const sun = positions.at(0, 0);
  const rendered = ctx.intl.render('sdk.reason.grahaInBhava', { bhava: 7 });
  const date = ctx.calendar.dateOf('calendar.GREGORIAN' as Calendar, 735702);
  const converted = ctx.calendar.convert(date, 'calendar.BIKRAM_SAMBAT' as Calendar);
  const delta = ctx.time.deltaT(2451544.5);
  const conversion = ctx.time.convert(2451544.5, 'UTC' as Scale, 'TT' as Scale);
  return [
    positions.bodies.join(','),
    positions.scale,
    sun.longitude.toFixed(4),
    rendered.text,
    `${converted.year}-${converted.month}-${converted.day}`,
    delta.seconds.toFixed(3),
    conversion.deltaTModel,
  ].join(' | ');
}

// @ts-expect-error a scale is a member, not a free string
const wrongScale: PositionsRequest = { instants: [], bodies: [], scale: 'gmt' };
// @ts-expect-error the settings hash is read-only
const write = () => { ctx.settingsHash = 'x'; };
const partialObserver: PositionsRequest = {
  instants: [],
  bodies: [],
  // @ts-expect-error an observer names all three of its parts
  observer: { longitudeDeg: 85.324 },
};
/** A place, as the boundary takes one. */
const place: PositionsRequest = {
  instants: [],
  bodies: [],
  observer: {
    latitudeDeg: latitude(27.7172),
    longitudeDeg: longitude(85.324),
    altitudeM: altitude(1400),
  },
};
const swappedPlace: PositionsRequest = {
  instants: [],
  bodies: [],
  observer: {
    // @ts-expect-error a longitude is not a latitude
    latitudeDeg: longitude(85.324),
    // @ts-expect-error and a latitude is not a longitude
    longitudeDeg: latitude(27.7172),
    altitudeM: altitude(1400),
  },
};
const barePlace: PositionsRequest = {
  instants: [],
  bodies: [],
  observer: {
    // @ts-expect-error a latitude is made by `latitude()`, never by a literal
    latitudeDeg: 27.7172,
    longitudeDeg: longitude(85.324),
    altitudeM: altitude(1400),
  },
};
const writeCell = () => {
  // @ts-expect-error a cell is read-only, like every result
  ctx.positions({ instants: [], bodies: [] }).at(0, 0).longitude = 0;
};

export { partialObserver, scenario, write, writeCell, wrongScale };

/** An ephemeris written in JavaScript, typed. */
const provider: EphemerisProvider = {
  name: 'my-engine',
  bodies: ['SUN', 'MOON'],
  jdMin: 2451545,
  jdMax: 2460000,
  positions(request) {
    const cells = request.jds.length * request.bodies.length;
    if (request.frameBits !== 0) return null;
    return { lon: new Float64Array(cells), status: new Int32Array(cells) };
  },
};

// @ts-expect-error a provider names itself and its bodies
const nameless: EphemerisProvider = { bodies: ['SUN'], positions: () => null };
const wrongBody: EphemerisProvider = {
  name: 'x',
  // @ts-expect-error a body is named by its key, not its id
  bodies: [0],
  positions: () => null,
};
const wrongAnswer: EphemerisProvider = {
  name: 'x',
  bodies: ['SUN'],
  // @ts-expect-error a column is numbers, not strings
  positions: () => ({ lon: ['1'] }),
};

// A provider written in JavaScript is a chain entry too, which is how a
// browser puts an engine behind the Surya Siddhanta.
const chained: ContextInit = { profile: 'nepali-committee', ephemeris: ['SURYA_SIDDHANTA', provider] };
declare const preset: typeof nepalOfficial;
const official: ContextInit = preset([provider, { plugin: '/app/adapter.so' }]);
const unnamed: ContextInit = {
  // @ts-expect-error an entry is a name, an adapter's descriptor or a provider
  ephemeris: ['SURYA_SIDDHANTA', { name: 'x' }],
};

export {
  barePlace,
  chained,
  handshake,
  nameless,
  official,
  unnamed,
  place,
  provider,
  swappedPlace,
  wrongAnswer,
  wrongBody,
};

/** A mundane chart, a relocation and the lines, typed. */
function maps(): number {
  const place = { latitude: 27.7172, longitude: 85.324 };
  const year: MundaneChart = ctx.chart.mundane({ kind: 'mundane_kind.MESHA_SANKRANTI', year: 2026, place });
  const cast: Chart = year.chart;
  const before: number | undefined = year.ingress?.instant;
  // @ts-expect-error a kind is a mundane_kind key, not a chart kind
  ctx.chart.mundane({ kind: 'chart_kind.NATAL', year: 2026, place });
  const moved: Relocation = ctx.chart.relocated({
    instant: 2460482.5,
    places: [{ latitudeDeg: place.latitude, longitudeDeg: place.longitude }],
    houseSystem: 'house_system.KOCH',
  });
  const cusp: number = moved.places[0]!.cuspsDeg[0]!;
  const map: Astrocartography = ctx.chart.astrocartography({ instant: 2460482.5, projection: 'ZODIACAL' });
  const line: AstroLine = map.lines[0]!;
  const [longitude, latitude]: readonly [number, number] = line.points[0]!;
  // @ts-expect-error the projections are two
  ctx.chart.astrocartography({ instant: 2460482.5, projection: 'LOCAL_SPACE' });
  return cast.lagnaDeg + (before ?? 0) + cusp + longitude + latitude + (line.polarLimitDeg ?? 0);
}

/** The chart layer, typed: one chart and a batch of them. */
function charts(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const one: Chart = ctx.chart.found({ instant: 2460482.5, place, utcOffsetSeconds: 20700 });
  const lagna: number = one.lagnaDeg;
  const vara: string = one.day.vara;
  const bhava: number = one.grahas[0]!.house.bhava;
  // `dayPart` and `dayElapsed` belong to the instant, not to the day.
  const part: string = one.dayPart;
  const elapsed: number = one.dayElapsed;
  const madhya: number = one.houses[0]!.madhyaDeg;
  // Which ayanamsha, by name, and a tropical chart has none: the absence
  // is in the type, so it cannot be read as a member without a check.
  const ayanamsha: Ayanamsha | 'unknown' | null = one.ayanamsha;
  const custom: boolean = one.ayanamshaCustom;
  // A chart's day is the record an almanac's is: its date is the one
  // `calendar.convert` takes, and a day the Sun rose on has no polar state.
  const date: CalendarDate = one.day.date;
  const polar: PolarDay | null = one.day.polar;
  // @ts-expect-error a day's polar state is absent on a day the Sun rose
  const kind: string = one.day.polar.kind;
  // The air a horizon was refracted through, read all the way down, and
  // absent unless the settings named one.
  const air: Air | null = one.day.air;
  const pressure: number | undefined = air?.pressureHpa;
  // @ts-expect-error a day under the almanac's fixed 34′ has no air
  const temperature: number = one.day.air.temperatureC;
  // @ts-expect-error a chart's ayanamsha may be absent
  const always: Ayanamsha = one.ayanamsha;

  const request: ChartBatchRequest = {
    instants: new Float64Array([2460482.5, 2460600.25]),
    place,
    utcOffsetSeconds: 20700,
  };
  const batch: Charts = ctx.chart.foundMany(request);
  const count: number = batch.length;
  // Iterating a batch gives charts, and the same view `at` gives.
  const first: Chart = batch.at(0);
  const every: readonly Chart[] = [...batch];
  // @ts-expect-error a batch is read, never rewritten
  batch.length = 3;
  // @ts-expect-error `instant` is the singular request's; a batch takes `instants`
  ctx.chart.foundMany({ instant: 2460482.5, place, utcOffsetSeconds: 20700 });
  // @ts-expect-error a chart is a view; its index is not a number to set
  first.index = 2;
  return `${lagna} ${vara} ${bhava} ${part} ${elapsed} ${madhya} ${ayanamsha} ${custom} ${always} ${date.year} ${polar} ${kind} ${pressure} ${temperature} ${count} ${every.length} ${first.instant}`;
}

void charts;

/**
 * The chart reading, typed: every section a request can ask for, read the
 * way an application reads it. `typecheck/surface.mjs` proves each member
 * exists at run time; this proves a consumer can name and use them.
 */
function reading(): string {
  const read: Chart = ctx.chart.found({
    instant: 2460482.5,
    place: { latitude: 27.7172, longitude: 85.324 },
    utcOffsetSeconds: 20700,
    vargas: [Varga.D9, Varga.D10],
    drawings: [
      { layout: ChartLayout.NorthIndian, varga: Varga.D9 },
      { layout: ChartLayout.WesternWheel, varga: Varga.D1 },
    ],
    aspects: true,
    points: true,
    houses: true,
    state: true,
  });
  const drawn = read.drawings[0];
  const firstStep = drawn?.cells[0]?.outline.segments[0];
  const curved: boolean = firstStep?.kind === 'ARC' && firstStep.clockwise;
  const markLon: number = read.drawings[1]?.marks[0]?.longitudeDeg ?? 0;
  // @ts-expect-error a drawing names a layout from the catalogue, not a word
  ctx.chart.found({ instant: 2460482.5, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, drawings: [{ layout: 'lotus', varga: Varga.D1 }] });
  const navamsha = read.vargas[0];
  const vargottama: boolean = navamsha !== undefined && navamsha.lagna.sign === navamsha.lagna.rashi;
  const part: number = navamsha?.grahas[0]?.at.part ?? -1;
  const drishti = read.aspects.map((one) => `${one.from}>${one.to}:${one.houses}:${one.strength}`);
  const edge: number = read.aspects[0]?.toEdge.nakshatraDeg ?? 0;
  const virupas: number = read.sphutaDrishti[0]?.virupas ?? 0;
  const reached: readonly (Rashi | 'unknown')[] = read.rashiDrishti[0]?.signs ?? [];
  const gulika = read.points.find((one) => one.point === Point.Gulika);
  const lord: Graha | 'unknown' = read.bhavas[9]?.lord ?? 'unknown';
  const sun = read.states[0];
  const dispositor: string = sun?.friendship.dispositor ?? 'none';
  const orb: number | null = sun?.combustion.orbDeg ?? null;
  const holding: readonly string[] = sun?.lajjitadi.holding ?? [];
  const war: boolean = sun?.war?.isWinner ?? false;
  // @ts-expect-error a section is read, never replaced
  read.states = [];
  // @ts-expect-error a war is a record, not a number
  const apart: number = sun?.war;
  // @ts-expect-error the varga list takes members of the catalogue, not their names
  ctx.chart.found({ instant: 2460482.5, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, vargas: ['navamsha'] });
  return [
    vargottama, part, drishti.length, edge, gulika?.longitudeDeg ?? 'none', lord,
    dispositor, orb, holding.length, war, apart, read.bhavas.length,
    drawn?.layout ?? 'none', curved, markLon, virupas, reached.length,
  ].join(' ');
}

void reading;

/** The Black Moon Lilith, typed: asked by its apogee, null unless asked. */
function lilith(): string {
  const place = { latitude: 51.5, longitude: 0, altitude: 0 };
  const chart = ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 0, lilith: 'OSCULATING' });
  const at: LilithPosition | null = chart.lilith;
  const apogee: string = at?.apogee ?? 'none';
  const distance: number = at?.distanceAu ?? 0;
  // @ts-expect-error `NONE` is the absence, which leaving the option out asks for
  ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 0, lilith: 'NONE' });
  // @ts-expect-error a Lilith has no graha
  const graha: string = chart.lilith!.graha;
  return `${apogee} ${distance} ${graha}`;
}

void lilith;

/** The fixed karakas and the dispositors, typed: each a closed key, or unknown. */
function karakas(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const chart = ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 20700, jaimini: true, dignities: {} });
  const father: SthiraKaraka = chart.jaimini!.sthiraKarakas[0]!;
  const chosen: ChosenBy | 'unknown' = father.chosenBy;
  const shown: Signification | 'unknown' = father.signification;
  const bhava: KarakaBhava = chart.jaimini!.karakaBhavas[0]!;
  const house: number = bhava.house;
  const disposed: Dispositions = chart.dignities!.dispositions;
  const chain: DispositorChain = disposed.chains[0]!;
  const end: DispositorEnd = chain.end;
  const kind: ChainEnd | 'unknown' = end.kind;
  const last: Graha | 'unknown' | null = disposed.finalDispositor;
  // @ts-expect-error the dignities' rulers are the traditional ones only
  const modern: 'MODERN' = disposed.rulers;
  return `${chosen} ${shown} ${house} ${kind} ${last} ${modern}`;
}

void karakas;

/** The Sarvatobhadra chakra, typed: a reading an instant, its cells tagged. */
function sarvatobhadra(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const asked: SarvatobhadraRequest = { instants: [2460676.5], motion: { GIVEN: ['MEAN', 'MEAN', 'FAST', 'MEAN', 'RETROGRADE'] } };
  const chart = ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 20700, sarvatobhadra: asked });
  const read: Sarvatobhadra = chart.sarvatobhadra![0]!;
  const sun: GrahaVedha = read.grahas[0]!;
  const motion: VedhaMotion = sun.motion;
  const reach: VedhaReach = sun.cells[0]!;
  const cell: ChakraCell | null = reach.by === 'STANDS' ? null : reach.cell;
  const star: ChakraStar | null = cell?.cell === 'STAR' ? cell.star : null;
  const struck: number = read.maleficPoints;
  // @ts-expect-error the motion is one of three
  const crawling: VedhaMotion = 'CRAWLING';
  // @ts-expect-error a request names five motions, not four
  const four: SarvatobhadraRequest = { instants: [0], motion: { GIVEN: ['MEAN', 'MEAN', 'MEAN', 'MEAN'] } };
  return `${motion} ${star?.star} ${struck} ${crawling} ${four.instants.length}`;
}

void sarvatobhadra;

/** The tithi praveshas, typed: a year a row, the rule a word of two. */
function tithiPravesha(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const asked: TithiPraveshaRequest = { through: 40, rule: 'NEAREST_RETURN' };
  const chart = ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 20700, tithiPravesha: asked });
  const year: TithiPravesha = chart.tithiPravesha![0]!;
  const picked: TithiRule = year.picked;
  const at: number = year.at;
  const fell: boolean = year.fellBack;
  // @ts-expect-error a year is asked for by the last one, not a range
  const range: TithiPraveshaRequest = { from: 1, to: 40 };
  // @ts-expect-error the rule is one of two
  const lunar: TithiRule = 'JANMA_MASA';
  return `${picked} ${at} ${fell} ${range} ${lunar}`;
}

void tithiPravesha;

/** The month and day charts, typed: a row each, the mean year refused by its type. */
function masaPravesha(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const asked: MasaPraveshaRequest = { year: 30, month: 4, reading: 'TROPICAL' };
  const chart = ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 20700, masaPravesha: asked });
  const day: MasaPravesha = chart.masaPravesha![0]!;
  const at: number = day.at;
  const sun: number = day.sunDeg;
  // @ts-expect-error the mean year places no Sun, so it divides into nothing
  const mean: MasaPraveshaRequest = { year: 30, reading: 'MEAN' };
  const lords = ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 20700, masaPravesha: { year: 30, place: 'birth', masesha: { reading: 'LAGNA_LORD' } } });
  const lord: Graha | undefined = lords.masaPravesha![0]!.masesha?.graha;
  const tie: string | undefined = lords.masaPravesha![0]!.masesha?.chain.chosen;
  // @ts-expect-error the readings are the verse's and the others'
  const third: MasaPraveshaRequest = { year: 30, masesha: { reading: 'STRONGEST' } };
  const floors: MasaPraveshaRequest = { year: 30, place: 'birth', results: { strongFrom: 9 * 3600 } };
  const results: MasaPhala | undefined = lords.masaPravesha![0]!.results;
  const first: MonthHouse | undefined = results?.houses[0];
  const clause: MonthHouseClause | undefined = first?.clauses[0];
  const amsha: Graha | undefined = first?.amshaLord;
  const seen: readonly MonthLord[] | undefined = first?.seenByMoon;
  const office: MonthLordPlace | undefined = results?.lords[0];
  const placed: MonthLordClause | undefined = office?.clauses[0];
  const dasha: MasaDasha | undefined = lords.masaPravesha![0]!.dasha;
  const run: MasaDashaPeriod | undefined = dasha?.periods[0];
  const runLord: Graha | undefined = run?.lord;
  const whose: 'MUNTHA' | 'MASA_LAGNA' | undefined = dasha?.office;
  const civil: MasaPraveshaRequest = { year: 30, place: 'birth', dasha: { clock: 'DAYS', sign: 'OWNED', table: 'CHARAK' } };
  // @ts-expect-error a degree is the Sun's, an even share or a civil day
  const hours: MasaPraveshaRequest = { year: 30, dasha: { clock: 'HOURS' } };
  const daily = ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 20700, masaPravesha: { year: 30, month: 4, place: 'birth' } });
  const dayLord: Dinesha | undefined = daily.masaPravesha![0]!.dinesha;
  const dayBearers: DayBearers | undefined = dayLord?.bearers;
  const dinaLagna: Graha | undefined = dayBearers?.dinaLagna;
  const dayResults: DinaPhala | undefined = daily.masaPravesha![1]!.dayResults;
  const moonState: MoonState | undefined = dayResults?.moonState;
  const dayHouse: DayHouseClause | undefined = dayResults?.houses[0]?.clauses[0];
  const dayLordOffice: DayLord | undefined = dayResults?.lords[0]?.office;
  const dayClause: DayClause | undefined = dayResults?.clauses[0];
  const waning: MasaPraveshaRequest = { year: 30, month: 4, place: 'birth', results: { kshina: 'DARK_ELEVENTH_TO_NEW_MOON' } };
  // @ts-expect-error a Moon state is a closed set
  const notState: MoonState = 'FULL';
  // @ts-expect-error a house clause is a closed set
  const wrong: MonthHouseClause = 'BENEFIC';
  return `${at} ${sun} ${day.month} ${day.day} ${mean.year} ${lord} ${tie} ${third.year} ${floors.year} ${clause} ${amsha} ${seen?.length} ${office?.house} ${placed} ${wrong} ${dinaLagna} ${moonState} ${dayHouse} ${dayLordOffice} ${dayClause} ${waning.year} ${notState}`;
}

void masaPravesha;

/** The aspect configurations, typed: full catalogue keys, the kind a closed set. */
function westernConfigurations(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const asked: WesternConfigurationRequest = { aspects: ['TRINE', 'SQUARE', 'OPPOSITION'], stelliumLeast: 4 };
  const chart = ctx.chart.found({
    instant: 2451545.0,
    place,
    utcOffsetSeconds: 20700,
    outerPlanets: true,
    westernConfigurations: asked,
  });
  const shape: WesternConfiguration = chart.westernConfigurations![0]!;
  const body: Graha = shape.bodies[0]!;
  const apex: Graha | null = shape.apex;
  const sign: Rashi | null = shape.sign;
  // @ts-expect-error the kinds are a closed set
  const ring: WesternConfiguration['kind'] = 'GRAND_SEXTILE';
  return `${shape.kind} ${body} ${apex} ${sign} ${shape.widestFromExactDeg} ${shape.inside.length} ${ring}`;
}

void westernConfigurations;

/** The dossier, typed: a string a chart, its sections a closed set. */
function dossierText(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const asked: DossierRequest = { sections: ['GRAHAS', 'SHADBALA'], dashaDepth: 2 };
  const text: string | null = ctx.chart.found({ instant: 2451545.0, place, utcOffsetSeconds: 20700, dossier: asked }).dossier;
  // A section is named by its key, an app's own as well as the SDK's.
  const planets: DossierRequest = { sections: ['PLANETS'] };
  return `${text} ${planets}`;
}

void dossierText;

/** The almanac layer, typed: a range of days and one of them. */
function almanac(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const from: CalendarDate = someDate;
  const to: CalendarDate = someDate;
  const batch: Almanac = ctx.almanac.of({ from, to, place, utcOffsetSeconds: 20700 });
  const days: number = batch.length;
  const day: AlmanacDay = batch.at(0);
  const vara: string = day.day.vara;
  const tithi: string = day.tithi[0]!.member;
  const until: number = day.tithi[0]!.inside.to;
  const lord: string = day.horas[0]!.lord;
  const daylight: boolean = day.muhurtas[0]!.daylight;
  const censured: boolean = day.muhurtas[0]!.durmuhurta;
  const blocked: string | undefined = day.nakshatraShool[0]?.member;
  const dwells: string = day.chandraVasa[0]!.member;
  const natal: string = day.chandrashtama[0]!.member;
  const fire: AgniVasa = day.agniVasa[0]!.member;
  const shunned: AshubhaYoga | undefined = day.ashubhaYogas[0]?.member;
  const bhadra: BhadraVasa | undefined = day.bhadraVasa[0]?.member;
  const gowri: Gowri | 'unknown' | undefined = ctx.almanac.of({ from, to, place, utcOffsetSeconds: 20700, gowri: true }).at(0).gowri[0]?.gowri;
  const vela: Vela | 'unknown' | undefined = ctx.almanac.of({ from, to, place, utcOffsetSeconds: 20700, velas: true }).at(0).velas[0]?.vela;
  const banded = ctx.almanac.of({ from, to, place, utcOffsetSeconds: 20700, uncertainty: true }).at(0).uncertainty;
  const band: DeltaTBand | 'unknown' | undefined = banded?.band;
  const limbs: number | null | undefined = banded?.limbsSeconds;
  const marked: DayMarker | undefined = ctx.almanac.of({ from, to, place, utcOffsetSeconds: 20700, markers: true }).at(0).markers[0]?.member;
  const shiva: ShivaVasa = day.shivaVasa[0]!.member;
  const named: Panchaka | undefined = day.namedPanchaka[0]?.member;
  const rahu: Direction = day.rahuVasa[0]!.member;
  // An absent value is null, never a sentinel, and the checker knows it.
  const sankranti: number | null = day.sankranti;
  const effective: boolean = day.abhijit?.effective ?? false;
  const every: readonly AlmanacDay[] = [...batch];
  const one: AlmanacDay = ctx.almanac.day({ date: from, place, utcOffsetSeconds: 20700 });
  // @ts-expect-error an absent sankranti is null, so it is not a number
  const wrong: number = day.sankranti;
  // @ts-expect-error a range needs both ends; `date` is the single-day shape
  ctx.almanac.of({ date: from, place, utcOffsetSeconds: 20700 });
  // @ts-expect-error a batch is read, never rewritten
  batch.length = 3;
  return `${days} ${vara} ${tithi} ${until} ${lord} ${daylight} ${sankranti} ${effective} ${every.length} ${one.index} ${wrong} ${censured} ${blocked} ${dwells} ${natal}`;
}

void almanac;

/** The eclipses beside an almanac's days, typed all the way down. */
function eclipses(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const asked: Almanac = ctx.almanac.of({ from: someDate, to: someDate, place, utcOffsetSeconds: 20700, eclipses: true });
  const found: Eclipses | null = asked.eclipses;
  const lunar: LunarEclipseHere | undefined = found?.value.lunar[0];
  const kind: LunarEclipseKind | undefined = lunar?.eclipse.kind;
  // @ts-expect-error a kind is its catalogue member, never the bare key
  const bare: 'TOTAL' | undefined = lunar?.eclipse.kind;
  const totality: number | null | undefined = lunar?.eclipse.contacts.u2;
  const altitude: number | undefined = lunar?.here.greatest.altitudeDeg;
  const seenFrom: number | undefined = lunar?.here.seen?.from;
  const umbralTo: number | undefined = lunar?.here.umbralSeen?.to;
  const solar: SolarEclipseHere | undefined = found?.value.solar[0];
  const local: SolarEclipseView | null | undefined = solar?.here;
  const obscured: number | undefined = local?.obscuration;
  const where: number | undefined = solar?.eclipse.point.latitude;
  const largest: SolarSeenMaximum | undefined = local?.seenMaximum;
  const why: SeenAt | undefined = largest?.why;
  const seenMagnitude: number | null | undefined = largest?.magnitude;
  const risen: number | null | undefined = lunar?.here.seenMaximum.umbralMagnitude;
  // @ts-expect-error a reason is one of six keys
  const unknownWhy: SeenAt = 'HIDDEN';
  // @ts-expect-error nothing seen leaves the moment null, so it needs a check
  const seenAt: number = largest.moment.at;
  // @ts-expect-error a place's view of a solar eclipse is never hybrid
  const hybrid: SolarEclipseView['kind'] = 'solar_eclipse_kind.HYBRID';
  // @ts-expect-error an eclipse not asked for is null, so it needs a check
  const unchecked: number = asked.eclipses.value.lunar.length;
  return `${kind} ${totality} ${altitude} ${seenFrom} ${umbralTo} ${obscured} ${where} ${hybrid} ${unchecked} ${bare} ${why} ${seenMagnitude} ${risen} ${unknownWhy} ${seenAt}`;
}

void eclipses;

/** Each day's Nepal Sambat date beside an almanac's days, typed all the way down and said. */
function nepalSambat(): string {
  const place = { latitude: 27.7172, longitude: 85.324, altitude: 1400 };
  const asked: Almanac = ctx.almanac.of({ from: someDate, to: someDate, place, utcOffsetSeconds: 20700, nepalSambat: true });
  const found: NepalSambatDates | null = asked.nepalSambat;
  const date: NepalSambatDate | undefined = found?.value[0];
  const year: number | undefined = date?.year;
  const anala: boolean = date?.kind === 'ADHIKA';
  // @ts-expect-error a half is its catalogue member, never the bare key
  const bare: 'SHUKLA' | undefined = date?.paksha;
  // @ts-expect-error dates not asked for are null, so they need a check
  const unchecked: number = asked.nepalSambat.value.length;
  return `${year} ${anala} ${bare} ${unchecked}`;
}

void nepalSambat;

/** A layout of the consumer's own, typed: copied, renamed, registered and drawn. */
function ownLayout(): string {
  const row: LayoutRow = ctx.chart.layout(ChartLayout.SouthIndian);
  const renamed: LayoutRow = { ...row, key: 'ACME_KERALA' };
  const own: Context = ctx;
  const options: ConstructorParameters<typeof Context>[0] = { testProvider: true, layouts: [renamed] };
  const key: LayoutKey = 'chart_layout.ACME_KERALA';
  const drawn = own.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    drawings: [{ layout: key, varga: Varga.D1 }],
  }).drawings[0]!;
  const rings: number = row.shape.kind === 'RADIAL' ? row.shape.rings.length : row.shape.cells.length;
  // @ts-expect-error a layout key names its kind
  own.chart.found({ instant: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, drawings: [{ layout: 'ACME_KERALA', varga: Varga.D1 }] });
  // @ts-expect-error a cell holds a sign by its bare key, not a number
  const wrong: LayoutHolds = { kind: 'SIGN', value: 1 };
  return `${drawn.layout} ${rings} ${wrong.kind} ${options?.layouts?.length}`;
}

void ownLayout;

// A year's own chart, read all the way down. The declarations are
// hand-written and the layer's plain records are not measured against a
// real instance the way its classes are, so a field the layer returns and
// these forget is invisible until someone reads it — which is what this
// does. `yearLord` was missing here once for exactly that reason.
function theYearsOwnChart(ctx: Context): string {
  const year = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    varsha: { through: 2, place: 'birth', varshesha: { moon: 'PASSED_OVER' } },
  }).praveshas[0]!;
  const annual = year.annual!;
  const lord: string = `${annual.yearLord.graha} ${annual.yearLord.chosen}`;
  // Every step of the chain, and no other: a hand-kept copy of this union
  // once shadowed the catalogue's and lacked the Moon's three readings.
  const steps: Record<typeof annual.yearLord.chosen, string> = {
    STRONGEST: 'the strongest',
    MOST_PORTFOLIOS: 'the most portfolios',
    MUNTHA_LORD_UNASPECTED: "the Muntha's lord, unaspected",
    MUNTHA_LORD_ALL_WEAK: "the Muntha's lord, all weak",
    MUNTHA_LORD_TIED: "the Muntha's lord, tied",
    DINA_RATRI_TIED: 'the day or night lord, tied',
    ANNUAL_LAGNA_LORD_UNASPECTED: "the year's lagna lord, unaspected",
    STRONGEST_UNASPECTED: 'the strongest, unaspected',
    MOONS_ITHASALA: "through the Moon's Ithasala",
    MOONS_SIGN_LORD: "the Moon's sign lord",
    unknown: 'a step this build does not know',
  };
  const step: string = steps[annual.yearLord.chosen];
  const bala: number = annual.yearLord.vishwa.units + annual.yearLord.vishwa.total;
  const claim = annual.yearLord.claims[0]!;
  const held: number = claim.portfolios;
  const aspects: boolean = claim.aspectsLagna;
  const pair = annual.yogas[0];
  const orb: number = pair?.orbDeg ?? 0;
  const muntha: string = `${year.muntha.sign} ${year.muntha.lord}`;
  return `${lord} ${step} ${bala} ${held} ${aspects} ${orb} ${muntha} ${annual.byDay}`;
}

void theYearsOwnChart;

// The sixteen Tajika yogas for a year's matters, read all the way down,
// with the rule records in the casing the declarations promise — which
// the boundary once refused for `noneAspects`.
function theYearsMatters(ctx: Context): string {
  const annual = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    varsha: {
      through: 2,
      place: 'birth',
      matters: [7, 10],
      yogas: { drishti: { subDegree: 'ISHRAFA' }, weakBelow: 5 * 3600, tambira: 'EITHER_LORD', moonBenefic: 'WAXING' },
      varshesha: { noneAspects: 'ANNUAL_LAGNA_LORD' },
    },
  }).praveshas[0]!.annual!;
  const matter = annual.matters[0]!;
  const promised: boolean | null = matter.holds('ITHASALA');
  const pair: number = matter.between?.apartDeg ?? 0;
  const held = matter.held[0];
  const legs: number = held?.legs?.[1].orbDeg ?? 0;
  const through: string = held?.through ?? '-';
  const clauses: readonly string[] = held?.afflictions?.karyesha ?? [];
  const states = `${annual.retrograde.join()} ${annual.combust.join()}`;
  // @ts-expect-error a matter is 'all' or house numbers, not a word of its own
  ctx.chart.found({ instant: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, varsha: { through: 1, matters: 'some' } });
  return `${matter.house} ${matter.sign} ${promised} ${pair} ${legs} ${through} ${clauses} ${states} ${matter.unanswered}`;
}

void theYearsMatters;

// A year's sahams, read all the way down, with their rules in the casing
// the declarations promise.
function theYearsSahams(ctx: Context): string {
  const annual = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    varsha: {
      through: 2,
      place: 'birth',
      sahams: ['PUNYA', 'VIVAHA'],
      sahamRules: { addSign: 'SIGNS', houses: 'EQUAL', roga: 'SATURN' },
    },
  }).praveshas[0]!.annual!;
  const one = annual.sahams[0]!;
  const saham: Saham | 'unknown' = one.saham;
  const deg: number = one.longitudeDeg;
  const added: boolean = one.addedSign;
  // @ts-expect-error a saham is one of the forty-one keys, not a word of its own
  ctx.chart.found({ instant: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, varsha: { through: 1, sahams: ['pnya'] } });
  // @ts-expect-error the rules' keys are camelCase
  ctx.chart.found({ instant: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, varsha: { through: 1, sahamRules: { add_sign: 'NEVER' } } });
  const clause: SahamStrong | 'unknown' | undefined = one.strong[0];
  const facing: string = one.seven.map((s) => `${s.graha}:${s.drishti}:${s.relation}:${s.company}`).join();
  const axis: boolean | null = one.inNodeAxis;
  const happy = annual.harsha.map((h) => `${h.graha}:${h.total}:${h.grade}:${h.sthana}`).join();
  return `${saham} ${deg} ${one.sign} ${one.lord} ${one.house} ${added} ${clause} ${facing} ${axis} ${one.lordVishwa} ${one.lordHarsha} ${happy}`;
}

// A year's annual dashas, read all the way down, asked for by the keys
// they are read back as and with their rules in the declared casing.
function theYearsDashas(ctx: Context): string {
  const annual = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    varsha: {
      through: 2,
      place: 'birth',
      dashas: ['dasha_system.MUDDA', 'dasha_system.PATYAYINI'],
      dashaRules: { clock: { DAYS: 365 }, balance: 'ENTRY_MOON', measure: 'TEMPORAL', birthPeriod: 'ELAPSED', depth: 3 },
    },
  }).praveshas[0]!.annual!;
  const dasha = annual.dashas[0]!;
  const system: AnnualDashaSystem | 'unknown' = dasha.system;
  const again: readonly AnnualDashaSystem[] = system === 'unknown' ? [] : [system];
  const seed: string | null = dasha.seed;
  const share = dasha.ring.shares[dasha.ring.first]!;
  const sign: string | null = share.sign;
  const remaining: number | null = dasha.ring.remaining;
  const running: readonly DashaPeriod[] = dasha.at((dasha.year.from + dasha.year.to) / 2);
  // @ts-expect-error an annual dasha is one of the three, not a natal system
  ctx.chart.found({ instant: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, varsha: { through: 1, dashas: ['dasha_system.VIMSHOTTARI'] } });
  // @ts-expect-error the rules' keys are camelCase
  ctx.chart.found({ instant: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, varsha: { through: 1, dashaRules: { birth_period: 'ELAPSED' } } });
  // @ts-expect-error a clock of days is a record, not a bare number
  ctx.chart.found({ instant: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, varsha: { through: 1, dashaRules: { clock: 360 } } });
  return `${system} ${again} ${seed} ${share.lord} ${share.weight} ${sign} ${remaining} ${running.map((p) => p.path)} ${dasha.firstLord} ${dasha.periods.length}`;
}

void theYearsDashas;

// The birth's own sahams, and the readings a saham's strength and the
// Harsha bala part on, in the casing the declarations promise.
function theBirthsSahams(ctx: Context): string {
  const chart = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    varsha: {
      through: 1,
      sahams: 'all',
      sahamStrength: { natures: 'PARASHARI', friendship: 'NATURAL', weakBelow: 4 * 3600 },
      harshaRules: { venus: 'TWELFTH' },
    },
  });
  const weak: readonly (SahamWeak | 'unknown')[] = chart.sahams[0]?.weak ?? [];
  // @ts-expect-error natures are the chapter's or the catalogue's, not a word of its own
  ctx.chart.found({ instant: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, varsha: { through: 1, sahamStrength: { natures: 'vedic' } } });
  return weak.join();
}

void theBirthsSahams;

void theYearsSahams;

/**
 * What computed a result, read typed all the way down (STATUS 2h): the
 * provenance was a `Record<string, unknown>` a consumer read by string.
 */
function theProvenance(ctx: Context): string {
  const chart = ctx.chart.found({ instant: 2451545, place: { latitude: 27.7, longitude: 85.3 }, utcOffsetSeconds: 20700 });
  const provenance: Provenance = chart.provenance;
  const hash: string = provenance.contentHash;
  const major: number = provenance.sdkVersion.major;
  const frame: string = provenance.provider.frame;
  const tier: string | null = provenance.provider.tier;
  // A tagged union narrows by its `kind`.
  const edition: string =
    provenance.calendar?.kind === 'TABULAR' ? provenance.calendar.edition : 'none';
  const sure: Confidence = provenance.confidence;
  // @ts-expect-error a confidence is one of two keys
  const unsure: Confidence = 'MAYBE';
  // @ts-expect-error the wire's snake case is decoded away
  const wire: string = provenance.settings_hash;
  const steps = ctx.positions({ instants: [2451545], bodies: ['SUN'] }).steps;
  const native: boolean = steps.some((step: Step) => step.implementation === 'NATIVE');
  // @ts-expect-error an implementation is one of three keys
  const guessed: boolean = steps.some((step) => step.implementation === 'native');
  const stored: Provenance = decodeProvenance(JSON.parse(chart.batch.provenanceJson));
  return `${hash} ${major} ${frame} ${tier ?? ''} ${edition} ${sure} ${String(unsure)} ${wire} ${native} ${guessed} ${stored.profile}`;
}

void theProvenance;

// The words a request writes are keys, as every answer spells them; the
// lowercase ones they replaced are refused here, before a run.
function theWordsAreKeys(): string {
  const dark: ShippedTheme = 'DARK';
  const glyphs: Theme = { extends: dark, content: { body_form: 'GLYPH', cell_label: 'SIGN_NUMBER' } };
  // @ts-expect-error a shipped theme is named by its key
  const lower: Theme = 'dark';
  const rules: RuleRequest = { shipped: ['NABHASAS'], readings: 'RECORDING_ENGINE' };
  // @ts-expect-error a shipped set is named by its key
  const set: RuleRequest = { shipped: ['nabhasas'] };
  const sthira: RashiDashaDefinition = {
    kernel: 'RASHI',
    key: 'ACME_STHIRA',
    start: 'ARUDHA_LAGNA',
    length: { BY_MODALITY: { movable: 7, fixed: 8, dual: 9 } },
    named_lord: 'FIRST',
    year_length: 'SAVANA_360',
  };
  // @ts-expect-error a field is spelt as the document spells it
  const camel: RashiDashaDefinition = { kernel: 'RASHI', key: 'ACME_STHIRA', namedLord: 'FIRST' };
  return `${String(glyphs)} ${String(lower)} ${String(rules)} ${String(set)} ${sthira.key} ${String(camel)}`;
}

void theWordsAreKeys;

// The transits read all the way down, so a field the layer returns and the
// declarations forget fails here rather than in a consumer's editor.
function theTransits(ctx: Context): string {
  const reading = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    gochar: { instants: [2460676.5], from: 'LAGNA', ashtakavarga: true },
  }).gochar[0]!;
  const judged = reading.ashtakavarga![0]!;
  const lord: 'LAGNA' | typeof judged.kakshya.lord = judged.kakshya.lord;
  const standing: string = `${judged.sarva} ${judged.sarvaStanding} ${reading.rules.ashtakavargaGoodFrom}`;
  const sun = reading.grahas[0]!;
  const vedha: number | null = sun.vedhaHouse;
  const by: readonly Graha[] = sun.obstructedBy;
  const verdicts: Record<typeof sun.verdict, string> = {
    'gochar_verdict.GOOD': 'good',
    'gochar_verdict.OBSTRUCTED': 'obstructed',
    'gochar_verdict.NOT_GOOD': 'not good',
    unknown: 'unknown',
  };
  // @ts-expect-error a reference is named by its key
  const moon: typeof reading.reference.from = 'moon';
  return (
    `${reading.instant} ${reading.reference.from} ${reading.reference.sign} ` +
    `${reading.rules.nodeVedha} ${reading.rules.nodeObstruction} ${sun.graha} ${sun.transit.sign} ` +
    `${sun.transit.degrees} ${sun.house} ${sun.goodHouse} ${String(vedha)} ${by.join()} ` +
    `${verdicts[sun.verdict]} ${sun.fruition} ${sun.fruitfulNow} ${String(moon)} ` +
    `${judged.bindus} ${judged.good} ${judged.kakshya.index} ${lord} ${judged.kakshyaBindu} ${standing}`
  );
}

void theTransits;

// The hit list read all the way down, each event narrowed by its kind, and
// a request that names grahas bare and full and points every way.
function theHitList(ctx: Context): string {
  const hits = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    hits: {
      from: 2460676.5,
      to: 2461041.5,
      grahas: ['SATURN', 'graha.JUPITER'],
      kinds: ['SIGN_INGRESS', 'STATION', 'ASPECT'],
      points: ['LAGNA', 'MOON', { point: 'GRAHA', graha: 'graha.SUN' }, { point: 'LAGNA' }],
      aspects: [0, 90, 180],
      orbDeg: 2,
      vargas: ['D9', 'varga.D30'],
      eclipseOrbDeg: 3,
    },
  }).hits;
  const words: string[] = hits.map((hit) => {
    const { event } = hit;
    switch (event.kind) {
      case 'SIGN_INGRESS':
        return `${hit.instant} ${hit.graha} ${event.into} ${event.motion}`;
      case 'NAKSHATRA_INGRESS':
        return `${event.into} ${event.motion}`;
      case 'STATION':
        return `${event.turns}`;
      case 'ASPECT': {
        const to = event.to.point === 'GRAHA' ? event.to.graha : event.to.point;
        return `${to} ${event.angle} ${event.phase} ${event.motion}`;
      }
      case 'VARGA_INGRESS':
        return `${event.varga} ${event.into} ${event.motion}`;
      case 'LUNAR_PHASE':
        return `${event.phase}`;
      case 'PHASE_RETURN':
        return event.kind;
      case 'SOLAR_ECLIPSE':
      case 'LUNAR_ECLIPSE': {
        const to = event.to.point === 'GRAHA' ? event.to.graha : event.to.point;
        return `${to} ${event.eclipse}`;
      }
    }
  });
  // @ts-expect-error a graha is named by its key, bare or full
  const pluto: HitRequest = { from: 0, to: 1, grahas: ['saturn'] };
  // @ts-expect-error a kind is spelt as an event's `kind`
  const eclipse: HitRequest = { from: 0, to: 1, kinds: ['ECLIPSE'] };
  return `${words.join()} ${String(pluto)} ${String(eclipse)}`;
}

void theHitList;

// Sade Sati read all the way down, and a request in every field.
function theSadeSati(ctx: Context): string {
  const report = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    sadeSati: { from: 2460676.5, to: 2464329, countedFrom: 'LAGNA', reckoning: 'DEGREE', spells: [4, 8] },
  }).sadeSati;
  if (report === null) return 'none';
  const phases = report.sadeSati.flatMap((one) =>
    one.phases.map((spell) => `${spell.house} ${spell.visits.map((v) => `${v.from ?? '-'}..${v.to ?? '-'}`).join()}`),
  );
  const spells = report.spells.map((spell) => `${spell.house} ${spell.visits.length}`);
  // @ts-expect-error a reckoning is spelt as the report reads it back
  const arc: SadeSatiRequest = { from: 0, reckoning: 'ARC' };
  return `${report.reference.from} ${report.reference.sign} ${report.reckoning} ${phases.join()} ${spells.join()} ${String(arc)}`;
}

void theSadeSati;

// KP read all the way down, and a request in every field.
function theKpReading(ctx: Context): string {
  const reading: KpReading | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 13.08, longitude: 80.27, altitude: 6 },
    utcOffsetSeconds: 19800,
    kp: { number: 74, clock: 19800, anyAyanamsha: false },
  }).kp;
  if (reading === null) return 'none';
  const lords = (l: KpLords): string =>
    `${l.sign} ${l.star.lord} ${l.sub.lord} ${l.subSub.lord} ${l.subSub.span.end - l.subSub.span.start}`;
  const cusps = reading.chart.cusps.map((cusp) => `${cusp.house} ${cusp.longitude} ${lords(cusp.lords)}`);
  const planets = reading.chart.planets.map((p) => `${p.graha} ${p.house} ${p.retrograde} ${lords(p.lords)}`);
  const houses = reading.significators.houses.map(
    (h) =>
      `${h.house} ${h.inOccupantsStars.join()} ${h.occupants.join()} ${h.inLordsStar.join()} ${h.lord} ` +
      `${h.conjoined.join()} ${h.aspected.join()} ${h.intercepted.join()}`,
  );
  const nodes = reading.significators.nodes.map(
    (n) => `${n.node} ${n.conjoined.join()} ${n.starLord} ${n.aspecting.join()} ${n.signLord}`,
  );
  const rulers = reading.ruling.rulers.map((ruler) => {
    const why = ruler.reasons.map((reason) => (reason.kind === 'AGENT' ? `${reason.of} ${reason.by}` : reason.kind));
    const rejected = ruler.rejectedBy === null ? '' : `${ruler.rejectedBy.retrograde} ${ruler.rejectedBy.byStar}`;
    return `${ruler.graha} ${why.join()} ${ruler.retrograde} ${rejected} ${ruler.rejectedBySub?.retrograde ?? ''}`;
  });
  const { count, nodeRulers, retrogradeRejection } = reading.ruling.rules;
  // @ts-expect-error a horary number is a number
  const named: KpRequest = { number: '74' };
  return [reading.chart.system, ...cusps, ...planets, ...houses, ...nodes, ...rulers, count, nodeRulers, retrogradeRejection, String(named)].join();
}

void theKpReading;

// A prashna read all the way down, and a request in every field.
function thePrashna(ctx: Context): string {
  const asked: PrashnaRequest = {
    question: { house: 7, number: 14, tense: 'PAST' },
    rules: {
      pisces: 'SHIRSHODAYA',
      risingVarga: 'SHADVARGA',
      timing: 'BASELINE',
      mook: 'MOON_HOUSE',
      moon: { kshina: 'DARK_ELEVENTH_TO_NEW_MOON' },
      offices: { order: 'LOWEST', drekkana: 'PARASHARI', enemy: 'IGNORED', hudda: 'CHARAK' },
      weakness: { setting: 'NAVAMSHA_ARC' },
      moonScope: 'GAIN',
      graded: 'TAJIKA',
      score: 'BASELINE',
    },
  };
  const read: Prashna | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    prashna: asked,
  }).prashna;
  if (read === null) return 'none';
  const clauses = read.verdict.clauses.map((c) => `${c.kind} ${c.graha ?? '-'} ${c.favour}`);
  const { timing, mook, links, link, triKala, moon, score } = read;
  const office = (o: TajikaOffices): string => `${o.graha} ${o.held.join()} ${o.adhikara}`;
  const grade = (g: KamboolaGrade): string =>
    `${g.rules.order} ${g.rules.drekkana} ${g.rules.enemy} ${g.rules.hudda} ${g.pair ?? '-'} ` +
    [g.moon, g.lagnesha, g.karyesha].map(office).join();
  const linked =
    link === null
      ? '-'
      : `${link.kind} ${link.meaning} ${link.yoga ?? '-'} ${link.through ?? '-'} ${link.kamboola === null ? '-' : grade(link.kamboola)}`;
  const time = `${triKala.lagnesha} ${triKala.past.join()} ${triKala.present.join()} ${triKala.future.join()}`;
  const weak = read.weak.map((w) => `${w.graha} ${w.clauses.join()}`).join();
  const g = read.graded;
  const graded =
    g === null
      ? '-'
      : `${g.rule} ${g.lords.join()} ${g.moonSeesLagna} ${g.lagneshaSeesLagna} ${g.onLagna.join()} ` +
        `${g.onLagnesha.join()} ${g.moonFree} ${g.grades.join()} ${g.ill.join()}`;
  const samara = link === null ? '-' : `${link.moonless ?? '-'} ${link.samarasimha.join()}`;
  const when = `${timing.rule} ${timing.graha} ${timing.tie} ${timing.count} ${timing.multiplier} ${timing.amount ?? '-'} ${timing.unit} ${timing.between.join()}`;
  const about = `${mook.rule} ${mook.graha} ${mook.tie} ${mook.house} ${mook.person ?? '-'} ${mook.thought}`;
  const tied =
    links === null
      ? '-'
      : `${links.house} ${links.sign} ${links.lagnesha} ${links.karyesha} ${links.sameLord} ` +
        `${links.between?.orbDeg ?? '-'} ${links.held.map((h) => `${h.yoga} ${h.through ?? '-'}`).join()} ` +
        `${links.states?.combust.join() ?? '-'} ${String(links.holds('NAKTA'))}`;
  const points =
    score === null
      ? '-'
      : `${score.points} ${score.answer} ${score.factors.map((f) => `${f.kind} ${f.points}`).join()} ${score.void} ${score.applyingTo ?? '-'}`;
  // @ts-expect-error a house is a number
  const wrong: PrashnaRequest = { question: { house: '7' } };
  // @ts-expect-error a tense is one of three
  const soon: PrashnaRequest = { question: { tense: 'SOON' } };
  return [
    read.rules.mook,
    read.verdict.outcome,
    read.change,
    ...clauses,
    when,
    about,
    tied,
    moon.rules.kshina,
    moon.clauses.join(),
    points,
    read.numberSign ?? '-',
    linked,
    time,
    weak,
    graded,
    samara,
    read.rules.offices.order ?? '-',
    String(wrong),
    String(soon),
  ].join();
}

void thePrashna;

// A rectification read all the way down, a note narrowed by its kind, and
// a request in every field.
function theRectification(ctx: Context): string {
  const asked: RectificationRequest = {
    purify: {
      minutes: 30,
      rules: {
        native: 'HUMAN',
        pranapada: true,
        gulika: true,
        moon: true,
        gulikaExtension: 'ALWAYS',
        purifyAs: 'WEIGHT',
        pranapadaRule: 'VERSE',
        gulikaAt: 'START',
        seedMinutes: 1,
      },
    },
    conception: {
      pranapadaHouse: { count: 'SRIPATI_BHAVA', firstAuspicious: true },
      nisheka: { month: 'SOLAR', mandiAt: 'END', ninth: 'EQUAL', saturn: 'BHAVA_MADHYA', invisibleHalf: 'BY_SIGN' },
      moon: { count: 'FROM_ARIES', rising: 'NAVAMSHA', pisces: 'DAY' },
    },
    circumstance: {
      facts: { fatherPresent: true, presentation: 'HEAD', oil: 'HALF', wick: 'SPENT', attendants: { total: 3 } },
      rules: { moonSees: 'FULL', sunFallen: 'EITHER_SIDE', presentationBy: 'LAGNA_LORD_MOTION', betweenBy: 'SIGN', outside: 'INVISIBLE' },
    },
    baseline: {
      uncertaintyMinutes: 60,
      accuracy: 'EXACT',
      events: [{ id: 'wedding', kind: 'MARRIAGE', on: 2460000.5, precision: 'MONTH', confidence: 'PROBABLE' }],
      sex: 'FEMALE',
      coverage: 0.9,
      dasha: { yearLength: 'SAVANA_360', birthPeriod: 'ELAPSED' },
    },
    svarodaya: { minutes: 20 },
    sensitivity: { minutes: 60, seedMinutes: 1, dasha: { at: 2460000.5, depth: 2 } },
  };
  const read: Rectification | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    rectification: asked,
  }).rectification;
  if (read === null) return 'none';
  const { purified, conception, circumstance, baseline } = read;
  const runs =
    purified === null
      ? '-'
      : purified.intervals
          .map((run) => `${run.from} ${run.verdict.pure} ${run.verdict.clauses.map((c) => `${c.purifier} ${c.sign}`).join()}`)
          .join();
  const conceived =
    conception === null
      ? '-'
      : `${conception.nisheka.count.instant} ${conception.nisheka.count.span.moonAddedDeg ?? '-'} ` +
        `${conception.moon.predicted.nakshatra ?? '-'} ${conception.moon.nakshatraAgrees ?? '-'} ${conception.pranapadaHouse.house}`;
  const born =
    circumstance === null
      ? '-'
      : `${circumstance.father.moonAspect} ${circumstance.father.whereabouts ?? '-'} ${circumstance.presentation.lord} ` +
        `${circumstance.attending.visible.join()} ${circumstance.weights.map((w) => w.indication).join()}`;
  const said = (note: BaselineNote): string => {
    switch (note.kind) {
      case 'TATTVA_SEX':
        return `${note.sex} ${note.admittedMinutes}`;
      case 'REPORTED_TIME':
        return `${note.accuracy} ${note.uncertaintyMinutes}`;
      case 'EVENT_FIT':
        return `${note.id ?? '-'} ${note.eventKind} ${note.lords.join()}`;
    }
  };
  const cascade =
    baseline === null
      ? '-'
      : `${baseline.suggested} ${baseline.candidates[0]?.lagnaNakshatra ?? '-'} ` +
        `${baseline.stages.flatMap((stage) => stage.notes.map(said)).join()} ${baseline.holdOut.map((h) => h.kind).join()}`;
  // @ts-expect-error the window is a number of minutes
  const wrong: RectificationRequest = { purify: { minutes: '30' } };
  const breath =
    read.svarodaya === null
      ? '-'
      : `${read.svarodaya.at.tithi} ${read.svarodaya.at.run.nadi} ${read.svarodaya.runs.map((r) => `${r.tattva} ${r.sex}`).join()}`;
  const moved = read.sensitivity;
  const sensitive =
    moved === null
      ? '-'
      : `${moved.lagnaSign.value} ${moved.lagnaSign.later?.minutes ?? '-'} ${moved.lagnaPada.value.nakshatra} ` +
        `${moved.vargas.map((v) => `${v.varga} ${v.lagna.earlier?.to ?? '-'}`).join()} ` +
        `${moved.dasha?.lords.value.join() ?? '-'} ${moved.cusps.map((c) => `${c.house} ${c.sign.value}`).join()}`;
  return [runs, conceived, born, cascade, breath, sensitive, String(wrong)].join();
}

void theRectification;

// Lal Kitab read all the way down, and a request in every field.
// Pancha Pakshi read all the way down, from a native by star.
function thePakshi(ctx: Context): string {
  const asked: PakshiRequest = {
    from: someDate,
    place: { latitude: 13.0827, longitude: 80.2707 },
    utcOffsetSeconds: 19800,
    native: { nakshatra: 'nakshatra.UTTARA_ASHADHA', paksha: 'paksha.SHUKLA', rule: 'SINGLE' },
    rules: { clock: 'NAZHIGAI', subs: 'PULIPPANI', relations: 'AGASTYA' },
  };
  const sealed: PakshiDays = ctx.almanac.pakshi(asked);
  const hash: string = sealed.provenance.inputHash;
  const days: readonly PakshiDay[] = sealed.value;
  const read = days[0]?.reading;
  if (read === null || read === undefined) return 'none';
  const vara: Vara = read.day.vara;
  const paksha: Paksha = read.day.paksha;
  const bird: PakshiBird = read.deathBird;
  const sub = read.yamas[0]?.subs[0];
  const activity: PakshiActivity | undefined = sub?.activity;
  const relation: PakshiRelation | undefined = sub?.ownerIs;
  const span: PakshiSpan | undefined = sub?.span;
  return `${hash} ${vara} ${paksha} ${bird} ${activity} ${relation} ${span?.to} ${read.yamas[0]?.quality} ${read.yamas[0]?.half}`;
}
void thePakshi;

// Two reckonings compared all the way down: a day's tithi on both sides
// and the instant it changes, and a moved fast on both sides.
function theDisagreements(official: Context, modern: Context): string {
  const asked: DisagreementRequest = {
    from: someDate,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    days: true,
    festivals: { rules: 'NEPAL' },
  };
  const found: Disagreements = official.almanac.disagreements(modern, asked);
  const day: DayDisagreement | undefined = found.days?.days[0];
  const tithi: Tithi | undefined = day?.tithi?.official.member;
  const change: LimbChange | null | undefined = day?.tithi?.other.change;
  const fast: EkadashiDisagreement | undefined = found.festivals?.ekadashis[0];
  const moved = fast?.official?.day.day;
  const hash: string | undefined = found.days?.provenance.inputHash ?? found.festivals?.otherSettingsHash;
  const why: DisagreementReason | undefined = day?.tithi?.reason ?? fast?.reason;
  const month: MonthDisagreement | undefined = found.days?.months[0];
  const decided: MonthKind | undefined = month?.official.kind;
  // @ts-expect-error a reason is one of the five codes
  const nonsense: DisagreementReason = 'WEATHER';
  // @ts-expect-error the context compared with is a Context, not its options
  official.almanac.disagreements({ profile: 'nepali-drik' }, asked);
  return `${tithi} ${change?.minutesFromSunrise} ${moved} ${hash} ${day?.karana?.other.span.to} ${why} ${decided} ${month?.marginMinutes} ${month?.other.margin.opening.newMoon} ${nonsense}`;
}
void theDisagreements;

// Two charts compared: a lagna's sign on both sides, a Moon's pada, a
// running lord and a rule's status, each by its own type.
function theChartDisagreements(classical: Context, kp: Context): string {
  const asked: ChartDisagreementRequest = {
    first: {
      instant: 2447000.25,
      place: { latitude: 27.7172, longitude: 85.324 },
      utcOffsetSeconds: 20700,
      dashas: ['dasha_system.VIMSHOTTARI'],
      rules: { shipped: ['YOGAS'] },
    },
    at: 2461000.5,
  };
  const found: ChartDisagreements = classical.chart.disagreements(kp, asked);
  const lagna: SignPlacement | undefined = found.lagna?.second;
  const sign: Rashi | undefined = lagna?.sign;
  const star: MoonStar | undefined = found.nakshatra?.first;
  const lord: RunningLord | null | undefined = found.dashas[0]?.second;
  const status = found.yogas[0]?.first;
  const hash: string = found.provenance.inputHash;
  // @ts-expect-error the context compared with is a Context, not its options
  classical.chart.disagreements({ profile: 'kp-default' }, asked);
  // @ts-expect-error a comparison reads one birth a side, not a batch
  classical.chart.disagreements(kp, { first: { instants: [2447000.25], place: asked.first.place, utcOffsetSeconds: 0 } });
  return `${sign} ${lagna?.degreesInSign} ${star?.pada} ${lord?.lord} ${status} ${hash} ${found.otherSettingsHash}`;
}
void theChartDisagreements;

// A sankalpa's parts by their catalogue types, and its ayana by the two
// reckonings alone.
function theSankalpa(ctx: Context): string {
  const asked: SankalpaRequest = {
    at: 2461055.59375,
    place: { latitude: 27.7172, longitude: 85.324 },
    utcOffsetSeconds: 20700,
    ayana: 'TROPICAL',
  };
  const answer: SankalpaAnswer = ctx.almanac.sankalpa(asked);
  const value: Sankalpa = answer.value;
  const tithi: Tithi = value.tithi;
  const masa: Masa | 'unknown' = value.month.month;
  const sun: Rashi = value.sun;
  const vara: Vara = value.vara;
  const date: CalendarDate = value.date;
  // @ts-expect-error an ayana is reckoned sidereally or tropically, nothing else
  ctx.almanac.sankalpa({ ...asked, ayana: 'LUNAR' });
  return `${tithi} ${masa} ${sun} ${vara} ${date.year} ${value.year.samvatsara} ${answer.provenance.inputHash}`;
}
void theSankalpa;

// A total graded by a shipped table or a consumer's own, its band one of
// the five keys; a sankalpa said in words by a tradition's template.
function theBandsAndTheWords(ctx: Context): string {
  const asked: BandRequest = { total: 17, dushkuta: true, shipped: 'NEPALI_ALMANAC' };
  const said: BandWords = ctx.matching.band(asked);
  const band: GunaBand = said.band;
  const own: BandWords = ctx.matching.band({
    total: 22,
    bands: { name: 'MINE', source: '', rows: [{ band: 'UNFIT', from: 0 }, { band: 'GOOD', from: 22, clears: 'AT_LEAST' }] },
  });
  // @ts-expect-error a band is one of the five keys
  const wrong: BandWords = ctx.matching.band({ total: 22, bands: { name: 'X', source: '', rows: [{ band: 'FAIR', from: 0 }] } });
  void wrong;
  const words: SankalpaWordsRequest = {
    at: 2461055.59375,
    latitudeDeg: 27.7172,
    longitudeDeg: 85.324,
    utcOffsetSeconds: 20700,
    slots: { performer: 'हरिनाथशर्मा', gotra: 'कौण्डिन्य', purpose: 'गणेशपूजनम्', pitris: { father: 'राम', grandfather: 'हरि', greatGrandfather: 'शिव' } },
  };
  const answer: SankalpaWordsAnswer = ctx.almanac.sankalpaWords(words);
  return `${band} ${said.text} ${own.row} ${answer.value.tradition} ${answer.value.text} ${answer.provenance.inputHash}`;
}
void theBandsAndTheWords;

// An ashauch's request by its tagged event, its answer's clause narrowed
// by its tag, and a period already running read back from an answer.
function theAshauch(ctx: Context): string {
  const asked: AshauchQuery = {
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1337 },
    utcOffsetSeconds: 20700,
    request: { key: 'grandfather', relation: 'SAPINDA', event: { event: 'DEATH', at: 2461051.677083 } },
  };
  const answer: AshauchAnswer = ctx.almanac.ashauch(asked);
  const value: Ashauch = answer.value;
  const clause: AshauchClause = value.clause;
  const said = clause.clause === 'RELATION' ? clause.said : '';
  const within = clause.clause === 'LATE' ? clause.within_days : 0;
  const days: number | undefined = value.length.length === 'DAYS' ? value.length.days : value.days;
  const date: CalendarDate = value.dayOne;
  const running: AshauchRunning = ashauchRunning(value);
  ctx.almanac.ashauch({ ...asked, request: { ...asked.request, key: 'uncle', during: [running] } });
  // @ts-expect-error a death names no child; a birth does
  ctx.almanac.ashauch({ ...asked, request: { ...asked.request, event: { event: 'DEATH', at: 1, child: 'MALE' } } });
  // @ts-expect-error a relation is the table's, not a free word
  ctx.almanac.ashauch({ ...asked, request: { ...asked.request, relation: 'COUSIN' } });
  return `${said} ${within} ${days} ${date.year} ${value.overlap?.earlier} ${answer.provenance.inputHash}`;
}
void theAshauch;

// A first year's request under Nepal's readings, its rites' optional
// numbers and dates, and its origin's catalogue members.
function theFirstYear(ctx: Context): string {
  const asked: FirstYearQuery = {
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1337 },
    utcOffsetSeconds: 20700,
    request: { key: 'GRANDFATHER', at: 2461333.677083, firstAbdika: 'ELEVENTH_DAY', firstYearAdhika: 'NIJA' },
  };
  const answer: FirstYearAnswer = ctx.almanac.firstYear(asked);
  const value: FirstYearSchedule = answer.value;
  const rite: FirstYearRite | undefined = value.rites.find((one) => one.rite === 'SAPINDANA');
  const place: number | undefined = value.rites[0]?.place;
  const drawn: CalendarDate | undefined = value.rites[0]?.drawnTo;
  const tithi: Tithi = value.origin.tithi;
  const by = value.dayOneBy.by === 'NIGHT' ? value.dayOneBy.rule : 'DAYLIGHT';
  ctx.almanac.firstYear({ ...asked, request: { ...asked.request, window: { window: 'PART', part: 'MADHYAHNA' } } });
  // @ts-expect-error the sapindana's day is the table's, not a free word
  ctx.almanac.firstYear({ ...asked, request: { ...asked.request, sapindana: 'TENTH_DAY' } });
  // @ts-expect-error a first year needs the death's instant
  ctx.almanac.firstYear({ ...asked, request: { key: 'GRANDFATHER' } });
  return `${rite?.day.year} ${place} ${drawn?.day} ${tithi} ${by} ${value.eleventhDay.day} ${answer.provenance.inputHash}`;
}
void theFirstYear;

// The navatara chakra: the rows typed, the special star a key or null.
function theNavatara(ctx: Context): string {
  const chakra: readonly NavataraRow[] = ctx.almanac.navatara('nakshatra.ASHWINI');
  const star: Nakshatra | undefined = ctx.almanac.navatara('ASHWINI')[0]?.nakshatra;
  const karma: SpecialStar | null | undefined = chakra[9]?.special;
  const tara: Tara | undefined = chakra[21]?.tara;
  // @ts-expect-error the birth star is a nakshatra key
  ctx.almanac.navatara('ABHIJIT');
  return `${karma} ${tara} ${star} ${chakra[0]?.cycle}`;
}
void theNavatara;

// Aayadi: the request typed, the members keys or null.
function theAayadi(ctx: Context): string {
  const reading: Aayadi = ctx.almanac.aayadi({ system: 'CHINTAMANI', length: 29, breadth: 7, owner: 'nakshatra.ANURADHA' });
  const aaya: AayadiReckoned | undefined = reading.quantities[0];
  const yoni: VastuYoni | null | undefined = aaya?.yoni;
  const vyaya: VyayaKind | null = ctx.almanac.aayadi({ system: 'SAMARANGANA', length: 29, breadth: 7 }).vyaya;
  // @ts-expect-error the system is one of the four
  ctx.almanac.aayadi({ system: 'BRIHAT_SAMHITA', length: 29, breadth: 7 });
  return `${yoni} ${vyaya} ${reading.tara}`;
}
void theAayadi;

// A Tibetan year's names by their catalogue types.
function theTibetanYear(ctx: Context): string {
  const year: TibetanYear = ctx.calendar.tibetanYear(2026);
  const animal: TibetanAnimal = year.animal;
  const element: TibetanElement = year.element;
  const gender: Gender = year.gender;
  return `${year.rabjung} ${year.yearInRabjung} ${year.samvatsara} ${element} ${gender} ${animal}`;
}
void theTibetanYear;

// A feed is text, and its request names its festivals.
function theFeed(ctx: Context): string {
  const asked: FestivalCalendarRequest = {
    from: someDate,
    place: { latitude: 27.7172, longitude: 85.324 },
    utcOffsetSeconds: 20700,
    festivals: { rules: 'NEPAL' },
    refreshMinutes: 0,
  };
  const ics: string = ctx.almanac.festivalCalendar(asked);
  // @ts-expect-error a feed names its festivals
  ctx.almanac.festivalCalendar({ from: someDate, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0 });
  return ics;
}
void theFeed;

// A date adds by a span and a rule from the catalogue; a difference is a
// span; the next occurrence names a kind or a rule.
import type { DateSpan, NextOccurrence, OccurrenceDay, OccurrenceYear, Occurrences } from '../lib/index.js';
import { Era, Overflow } from '../lib/catalogue.js';
function theArithmetic(ctx: Context): string {
  const on: CalendarDate = ctx.calendar.add(someDate, { months: 1 }, Overflow.Carry);
  // A date viewed in an era the catalogue names.
  const yele: CalendarDate = ctx.calendar.inEra(on, Era.KiratYele);
  // @ts-expect-error an era is a catalogue member
  ctx.calendar.inEra(on, 'KIRAT_YELE');
  const age: DateSpan = ctx.calendar.between(someDate, on);
  // @ts-expect-error a rule is a catalogue member
  ctx.calendar.add(someDate, { months: 1 }, 'CLAMP');
  const listing: FestivalPackListing = ctx.almanac.festivalPack('NEPAL');
  void listing.rules[0]?.unsourced;
  const broken: 'PARANA' | 'NIGHT' | 'MOONRISE' | null | undefined = listing.rules[0]?.meta?.fast?.[0]?.end;
  void broken;
  const next: NextOccurrence = ctx.almanac.next({
    after: 2461042.0,
    place: { latitude: 27.7172, longitude: 85.324 },
    utcOffsetSeconds: 20700,
    kind: 'SANKRANTI',
  });
  const kept = ctx.almanac.anniversaries({
    fromYear: 2026,
    years: 10,
    latitudeDeg: 0,
    longitudeDeg: 0,
    utcOffsetSeconds: 0,
    anniversaries: [],
  });
  void kept.anniversaries[0]?.dayRule.clause;
  // @ts-expect-error a span names how many years
  ctx.almanac.anniversaries({ fromYear: 2026, latitudeDeg: 0, longitudeDeg: 0, utcOffsetSeconds: 0, anniversaries: [] });
  const span: Occurrences = ctx.almanac.occurrences({
    fromYear: 2080,
    years: 8,
    calendar: 'BIKRAM_SAMBAT',
    latitudeDeg: 27.7172,
    longitudeDeg: 85.324,
    utcOffsetSeconds: 20700,
    rule: 'VIJAYA_DASHAMI',
    festivals: { rules: 'NEPAL_PANCHANGA' },
  });
  const firstDay: OccurrenceDay | undefined = span.years[0]?.days[0];
  void firstDay?.keys[0];
  const yearOf: OccurrenceYear | undefined = span.years[0];
  void yearOf?.festivals.observances[0]?.rule;
  // @ts-expect-error a span names how many years
  ctx.almanac.occurrences({ fromYear: 2026, latitudeDeg: 0, longitudeDeg: 0, utcOffsetSeconds: 0, kind: 'PURNIMA' });
  // @ts-expect-error a kind is one of four
  ctx.almanac.next({ after: 0, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0, kind: 'HOLI' });
  return `${age.years} ${yele.eraYear} ${next.keys.join()} ${next.day.day} ${next.searchedDays}`;
}
void theArithmetic;

function theResearch(ctx: Context): string {
  const births: readonly ResearchBirth[] = [
    { instant: 2447000.25, place: { latitude: 27.7, longitude: 85.3 }, utcOffsetSeconds: 20700, uncertaintyMinutes: 10 },
    { instant: 2448000.25, place: { latitude: 27.7, longitude: 85.3, altitude: 1400 }, utcOffsetSeconds: 20700 },
  ];
  const rules = { shipped: ['YOGAS'] as const };
  const counted: ResearchCounts = ctx.research.counts({ births, rules, holds: 'FORMED', design: { groups: [0, 1] } });
  const tested: ResearchTested = ctx.research.compare({
    births,
    rules,
    design: { groups: [0, 1], strata: [0, 0] },
    test: { seed: 1n, permutations: 9, contrast: { kind: 'ANY_DIFFERENCE' }, alternative: 'GREATER', parallelism: { THREADS: 2 } },
  });
  const expected = ctx.research.expected({
    births,
    rules,
    uncertaintyStepMinutes: 5,
    control: { seed: 2, replicates: 3 },
    test: { alpha: 0.05 },
  });
  const timed = ctx.research.timed({
    subjects: births.map((birth) => ({ birth, event: birth.instant + 9000 })),
    rules,
    dasha: 'dasha_system.VIMSHOTTARI',
    depth: 1,
    shuffle: 'AGES_AT_EVENT',
    strata: [0, 0],
    test: { seed: 3, permutations: 9, afterBirth: 'RESTRICT_PAIRINGS' },
  });
  const subjects = births.map((birth) => ({ birth, event: birth.instant + 9000 }));
  const matched = ctx.research.timed({
    subjects,
    rules,
    dasha: 'dasha_system.VIMSHOTTARI',
    shuffle: 'SELF_MATCHED',
    referents: { windowDays: 365.25, stepDays: 30 },
    test: { seed: 4, permutations: 9, maxPairs: 1_000_000 },
  });
  // @ts-expect-error the cap on a transit rule's skies is a count
  ctx.research.timed({ subjects, rules, dasha: 'dasha_system.VIMSHOTTARI', shuffle: 'EVENT_DATES', test: { seed: 4, permutations: 9, maxPairs: 'all' } });
  // @ts-expect-error a self-matched study reads referents
  ctx.research.timed({ subjects, rules, dasha: 'dasha_system.VIMSHOTTARI', shuffle: 'SELF_MATCHED', test: { seed: 4, permutations: 9 } });
  // @ts-expect-error a person matched to themselves has no strata
  ctx.research.timed({ subjects, rules, dasha: 'dasha_system.VIMSHOTTARI', shuffle: 'SELF_MATCHED', referents: { windowDays: 365.25, stepDays: 30 }, strata: [0, 0], test: { seed: 4, permutations: 9 } });
  // @ts-expect-error referents are read only under SELF_MATCHED
  ctx.research.timed({ subjects, rules, dasha: 'dasha_system.VIMSHOTTARI', shuffle: 'EVENT_DATES', referents: { windowDays: 28, stepDays: 7 }, test: { seed: 4, permutations: 9 } });
  const row: ResearchRow | undefined = tested.rows[0];
  const ratio = row?.effect?.riskRatio?.estimate ?? row?.expected?.ratio;
  return `${counted.rows[0]?.counts[0]?.unstable} ${row?.p.exceed} ${row?.adjusted.by} ${ratio} ${row?.underAlpha?.raw} ${expected.shuffle} ${timed.provenance.inputHash} ${matched.rows[0]?.effect?.pooled?.oddsRatio?.estimate}`;
}
void theResearch;

function theLalKitab(ctx: Context): string {
  const asked: LalKitabRequest = {
    cycle: { planet: 'graha.VENUS', year: 17 },
    year: 43,
    varshphal: { rows: [[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]] },
  };
  const read: LalKitab | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    lalkitab: asked,
  }).lalkitab;
  if (read === null) return 'none';
  const teva = (r: LalKitab['reading']) => [
    ...r.planets.map(
      (p) =>
        `${p.graha} ${p.house} ${p.dignities.join()} ${p.owners.map((o) => `${o.owner}:${o.regard}`).join()} ${p.awake} ${p.kayam} ${p.casts.map((c) => `${c.to}:${c.strength}:${c.onto.join('|')}`).join()}`,
    ),
    ...r.houses.map(
      (h) => `${h.house} ${h.occupants.join()} ${h.lookedAtBy.map((l) => `${l.from}:${l.strength}`).join()} ${h.awake} ${h.waker}`,
    ),
    ...r.masnui.map((m) => `${m.pair.join()} ${m.house} ${m.countsAs}`),
    ...r.rinas.map((d) => `${d.rin} ${d.of} ${d.seated.map((s) => `${s.enemy}@${s.house}`).join()}`),
    ...r.pitri.map((s) => `${s.ninth} ${s.mercury}`),
    `${r.flags.ratandha} ${r.flags.nabalig} ${r.flags.dharmi.join()} ${r.flags.sathi.map((pair) => pair.join('|')).join()}`,
  ];
  const year = read.year === null ? [] : [`${read.year.year} ${read.year.ruler} ${read.year.thirds.join()}`, ...(read.year.annual === null ? [] : teva(read.year.annual))];
  // @ts-expect-error a cycle starts at a planet and a year
  const wrong: LalKitabRequest = { cycle: { planet: 'graha.VENUS' } };
  return [
    ...teva(read.reading),
    `${read.cycle.planet} ${read.cycle.year}`,
    ...read.periods.map((p) => `${p.planet}:${p.from}-${p.to}`),
    ...year,
    String(wrong),
  ].join();
}

void theLalKitab;

// Remedies read all the way down, and a request in every field.
function theRemedies(ctx: Context): string {
  const asked: RemedyRequest = {
    at: 2460676.5,
    rules: {
      functional: { scheme: 'BASELINE' },
      shanti: { rik: 'YAJNAVALKYA' },
      devata: { sunWithKetu: 'SURYA' },
    },
  };
  const read: Remedies | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    remedies: asked,
  }).remedies;
  if (read === null) return 'none';
  const { rules, functional, subjects, shantis, ishtaDevata } = read;
  const natures = functional.rows.map(
    (r) => `${r.graha} ${r.houses.join()} ${r.clauses.map((c) => `${c.kind} ${c.house}`).join()} ${r.nature}`,
  );
  const lordships = `${functional.lagna} ${functional.scheme} ${functional.yogakarakas.join()} ${functional.marakas.join()} ${functional.badhaka.house} ${functional.badhaka.lord}`;
  const whom = subjects.subjects.map((s) => `${s.graha} ${s.reasons.join()}`);
  const running =
    subjects.antardasha === null
      ? '-'
      : (({ shanti: d, holds }) =>
          `${d.mahadasha} ${d.antardasha} ${d.chapter} ${d.verses} ${d.page} ${d.conditions.join()} ${d.remedies.join()} ${holds.map((h) => h ?? '-').join()}`)(
          subjects.antardasha,
        );
  const rites = shantis.map(
    (s) =>
      `${s.graha} ${s.image} ${s.rik} ${s.japaThousands} ${s.samidh} ${s.food} ${s.dakshina} ${s.gem} ${s.substance ?? '-'} ${s.direction ?? '-'} ${s.mandala}`,
  );
  const devatas = [ishtaDevata.inRasi, ishtaDevata.inNavamsha].map(
    (d) =>
      `${d.rules.sunWithKetu} ${d.sign} ${d.devotions.map((v) => `${v.graha} ${v.deities.join()} ${v.verse} ${v.withKetu}`).join()} ${d.minor.join()}`,
  );
  const { amatya } = ishtaDevata;
  const fromAmatya = [amatya.inRasi, amatya.inNavamsha].map(
    (a: AmatyaDevata) =>
      `${a.twelfth.sign} ${a.twelfth.minor.join()} ${a.sign} ${a.house} ${a.joined.map((v: Devotion) => `${v.graha} ${v.deities.join()}`).join()}`,
  );
  // @ts-expect-error a rule is one of the texts'
  const wrong: RemedyRequest = { rules: { shanti: { rik: 'MANU' } } };
  return [
    rules.functional.scheme,
    rules.shanti.rik,
    rules.devata.sunWithKetu,
    ...natures,
    lordships,
    ...whom,
    running,
    ...rites,
    ishtaDevata.atmakaraka,
    ishtaDevata.karakamsha,
    ...devatas,
    `${amatya.graha} ${amatya.amsha}`,
    ...fromAmatya,
    String(wrong),
  ].join();
}

void theRemedies;

// The essential dignities read all the way down, and a request in every
// field, a table's lords in either spelling.
function theDignities(ctx: Context): string {
  const term = (lord: GrahaName, end: number): TermEntry => ({ lord, end });
  const sign = [term('JUPITER', 6), term('graha.VENUS', 12), term('MERCURY', 20), term('MARS', 25), term('SATURN', 30)];
  const asked: DignityRequest = {
    sectRule: 'DAYLIGHT',
    rules: { terms: { TABLE: Array.from({ length: 12 }, () => sign) }, triplicities: 'PTOLEMY' },
    scores: { peregrine: 0 },
  };
  const read: Dignities | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    dignities: asked,
  }).dignities;
  if (read === null) return 'none';
  const planets = read.planets.map((at: PlanetDignity) => {
    const d = at.dignity;
    const flags = [d.house, d.exaltation, d.triplicity, d.term, d.face, d.detriment, d.fall, at.peregrine];
    return `${at.planet} ${at.longitudeDeg} ${flags.join()} ${at.score} ${at.reception}`;
  });
  const receptions = read.receptions.map((one: Reception) => {
    const [first, second] = one.planets;
    const kinds: readonly DignityKind[] = one.mutual;
    return `${first} ${second} ${one.firstIn.house} ${one.secondIn.exaltation} ${kinds.join()}`;
  });
  const s = read.scores;
  const scores = [s.house, s.exaltation, s.triplicity, s.term, s.face, s.detriment, s.fall, s.peregrine];
  // @ts-expect-error a sect rule is spelt as the answer reads it back
  const dusk: DignityRequest = { sectRule: 'DUSK' };
  // @ts-expect-error `TABLE` names the request's table in an answer, and is no system to ask for
  const table: DignityRequest = { rules: { terms: 'TABLE' } };
  return [read.sect, read.sectRule, read.rules.terms, read.rules.triplicities, ...scores, ...planets, ...receptions, String(dusk), String(table)].join();
}

void theDignities;

// The accidental fortitudes read all the way down, and a request in every
// field, an answer's rules and scores fed back as they stand.
function theFortitudes(ctx: Context): string {
  const asked: FortitudeRequest = {
    dignities: { sectRule: 'DAYLIGHT' },
    rules: { beamsDeg: 15, combustionInSign: false, partile: { WITHIN: { orbDeg: 1 } }, siege: 'SAME_SIGN' },
    scores: { regulus: 5, houses: [5, 3, 1, 4, 3, -2, 4, -2, 2, 5, 4, -5] },
    almuten: { place: 'SIGN', fortune: 'REVERSED_BY_NIGHT' },
  };
  const read: Fortitudes | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    fortitudes: asked,
  }).fortitudes;
  if (read === null) return 'none';
  const planets = read.planets.map((at: PlanetAccidents) => {
    const lines = at.accidents.map((line: AccidentLine) => `${line.accident} ${line.points}`);
    return `${at.planet} ${at.house} ${lines.join()} ${at.fortitude} ${at.debility} ${at.net}`;
  });
  const sky = read.sky;
  const almutens: Almutens = read.almutens;
  const ranked = (almuten: Almuten) =>
    `${almuten.totals.map((at: AlmutenTotal) => `${at.planet}:${at.total}`).join()} ${almuten.almutens.join()} ${almuten.partakers.join()}`;
  const fedBack: FortitudeRequest = { rules: read.rules, scores: read.scores, almuten: almutens.rules };
  // @ts-expect-error a place is read by `DEGREE` or `SIGN`, nothing else
  const misread: FortitudeRequest = { almuten: { place: 'CUSP' } };
  // @ts-expect-error an orb is written under `WITHIN`, as the answer reads it back
  const bare: FortitudeRequest = { rules: { partile: 'WITHIN' } };
  return [
    read.dignities.sect,
    sky.houses,
    ...sky.cuspsDeg,
    ...sky.speedsDegPerDay,
    sky.northNodeDeg,
    sky.regulusDeg,
    sky.spicaDeg,
    sky.algolDeg,
    sky.ascendantDeg,
    sky.midheavenDeg,
    almutens.fortuneDeg,
    ranked(almutens.figure),
    ranked(almutens.places),
    ...almutens.houses.map(ranked),
    String(misread),
    read.rules.combustionDeg,
    read.scores.algol,
    ...planets,
    String(fedBack),
    String(bare),
  ].join();
}

void theFortitudes;

// The lots read all the way down, and the answer's request fed back as it
// stands.
function theLots(ctx: Context): string {
  const asked: LotRequest = { sectRule: 'DAYLIGHT', fortune: 'REVERSED_WHILE_MOON_UP' };
  const read: Lots | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 27.7, longitude: 85.3, altitude: 1400 },
    utcOffsetSeconds: 20700,
    lots: asked,
  }).lots;
  if (read === null) return 'none';
  const fedBack: LotRequest = read.request;
  // @ts-expect-error Fortune by night is one of the three readings, nothing else
  const misread: LotRequest = { fortune: 'REVERSED' };
  const places = read.lots.map(({ lot, place }: PlacedLot) => {
    const at: LotPlace = place;
    return `${lot} ${at.longitudeDeg} ${at.sign} ${at.lord} ${at.house}`;
  });
  return [read.sect, read.fortuneReversed, ...places, String(fedBack), String(misread)].join();
}

void theLots;

// The considerations read all the way down, and the answer's rules fed
// back as a request.
function theConsiderations(ctx: Context): string {
  const asked: ConsiderationRules = { moonLateFromDeg: 25 };
  const read: Considerations | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 51.5, longitude: -0.12, altitude: 0 },
    utcOffsetSeconds: 0,
    considerations: asked,
  }).considerations;
  if (read === null) return 'none';
  const fedBack: ConsiderationRules = read.rules;
  // @ts-expect-error the orbs are seven, one a planet in the Chaldean order
  const misread: ConsiderationRules = { orbsDeg: [10, 12] };
  const next: Perfection | null = read.moon.course.next;
  const lord: Graha = read.seventh.lord;
  return [
    read.radicality.hourLord,
    read.radicality.grounds.join(),
    read.ascendant.sign,
    read.moon.viaCombusta,
    next?.aspect ?? 'void',
    next?.gapDeg ?? Number.NaN,
    read.moon.course.withinOrb?.planet ?? 'void',
    lord,
    read.seventh.infortunesInHouse.join(),
    read.saturnHouse,
    String(fedBack),
    String(misread),
  ].join();
}

void theConsiderations;

// The perfection read all the way down, a request naming its house.
function thePerfection(ctx: Context): string {
  const asked: PerfectionRequest = { house: 7, rules: { horizonDays: 30, withinSign: false } };
  const read: Matter | null = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 51.5, longitude: -0.12, altitude: 0 },
    utcOffsetSeconds: 0,
    perfection: asked,
  }).perfection;
  if (read === null) return 'none';
  // @ts-expect-error a significator is a graha, not a house number
  const misread: PerfectionRequest = { quesited: 7 };
  const application: Application | null = read.application;
  const kind: ApplicationKind | undefined = application?.kind;
  const impediment: Impediment | undefined = read.impediments[0];
  const third: Graha | null | undefined = impediment?.third;
  const translation: Translation | undefined = read.translations[0];
  const collection: Collection | undefined = read.collections[0];
  const held: readonly Way[] = read.ways.held;
  return [
    read.querent,
    read.quesited,
    kind ?? 'none',
    application?.gapDeg ?? Number.NaN,
    read.separation?.pastDeg ?? Number.NaN,
    impediment?.kind satisfies ImpedimentKind | undefined,
    third ?? 'none',
    translation?.received.term ?? false,
    collection?.fromQuerent.days ?? Number.NaN,
    read.ways.quesited.dignity.exaltation,
    read.ways.infortunesBetween.join(),
    held.join(),
    read.rules.horizonDays ?? 'unset',
    read.rules.withinSign satisfies boolean,
    String(misread),
  ].join();
}

void thePerfection;

// Progressions read all the way down, a request naming both an instant
// and a window.
function theProgressions(ctx: Context): string {
  const asked: ProgressionsRequest = {
    at: 2417505.5,
    year: 'NOON_SIDEREAL_TIME',
    angles: 'SOLAR_ARC_LONGITUDE',
    direction: { PER_YEAR: 1 },
    contacts: {
      from: 2417484.5,
      to: 2417941.5,
      grahas: ['MOON'],
      points: ['LAGNA', 'MERCURY'],
      aspects: [135],
      parallels: { orbDeg: 1 },
      mutual: true,
    },
  };
  const read: Progressions | null = ctx.chart.found({
    instant: 2400629.742361111,
    place: { latitude: 51.5, longitude: 0, altitude: 0 },
    utcOffsetSeconds: 0,
    progressions: asked,
  }).progressions;
  if (read === null) return 'none';
  // @ts-expect-error a year is a measure's name, not a number of days
  const misread: ProgressionsRequest = { year: 365.25 };
  const contact: ProgressedContact | undefined = read.contacts?.[0];
  const to: NatalPoint | undefined = contact?.to;
  const parallel: ProgressedParallel | undefined = read.parallels?.[0];
  const enters: number | null | undefined = parallel?.enters;
  const mutual: MutualContact | undefined = read.mutual?.[0];
  return [
    mutual?.angle ?? Number.NaN,
    mutual?.second ?? 'none',
    enters ?? Number.NaN,
    parallel?.closestDeg ?? Number.NaN,
    parallel?.contrary satisfies boolean | undefined,
    parallel?.to.point ?? 'none',
    read.progressed?.armcDeg ?? Number.NaN,
    read.progressed?.angles.midheavenDeg ?? Number.NaN,
    read.progressed?.grahas[0]?.speedDegPerDay ?? Number.NaN,
    read.directed?.arcDeg ?? Number.NaN,
    read.directed?.planets[0]?.longitudeDeg ?? Number.NaN,
    contact?.life ?? Number.NaN,
    contact?.motion satisfies Motion | 'unknown' | undefined,
    to?.point ?? 'none',
    String(misread),
  ].join();
}

void theProgressions;

// A chart's Western aspects and its synastry with a partner, read all the
// way down; the synastry takes the table's own fields beside the partner.
function theWesternAspects(ctx: Context): string {
  const table: WesternAspectRequest = {
    aspects: ['TRINE', 'SQUARE'],
    orbs: { model: 'BY_ASPECT', orbs: [{ aspect: 'TRINE', orbDeg: 6 }] },
  };
  const asked: SynastryRequest = {
    ...table,
    partner: { instant: 2403113.4993, place: { latitude: 51.5058, longitude: -0.1878, altitude: 0 } },
    lagna: false,
    zodiac: 'CHARTS',
    parallels: { orbDeg: 1.5 },
    antiscia: { orbs: { model: 'LEO' } },
    midpoints: { orbDeg: 1 },
    composite: true,
    davison: true,
  };
  const chart = ctx.chart.found({
    instant: 2402390.5542,
    place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 },
    utcOffsetSeconds: 0,
    westernAspects: table,
    synastry: asked,
  });
  // @ts-expect-error a synastry is asked against a partner
  const alone: SynastryRequest = { lagna: false };
  // @ts-expect-error the zodiac is tropical or each chart's own
  const sidereal: SynastryRequest = { ...asked, zodiac: 'SIDEREAL' };
  const own: WesternAspectRow | undefined = chart.westernAspects?.[0];
  const across: SynastryRow | undefined = chart.synastry?.[0];
  const theirs: NatalPoint | undefined = across?.second;
  const level: SynastryParallelRow | undefined = chart.synastryParallels?.[0];
  const reflected: AntiscionRow | undefined = chart.synastryAntiscia?.[0];
  const equal: SynastryMidpointRow | undefined = chart.synastryMidpoints?.[0];
  const composite: Composite | null = chart.synastryComposite;
  const middle: CompositePlanet | undefined = composite?.planets[0];
  const davison: DavisonBirth | null = chart.synastryDavison;
  // A Davison birth is a partner as it stands, its clock an offset.
  const asPartner: Partner | null = davison;
  void asPartner;
  const between: Chart | null = davison === null ? null : ctx.chart.found({ ...davison });
  return [
    own?.first ?? 'none',
    own?.applying ?? false,
    across?.first.point ?? 'none',
    theirs?.point === 'GRAHA' ? theirs.graha : 'LAGNA',
    across?.aspect ?? 'none',
    across?.fromExactDeg ?? Number.NaN,
    level?.second.point ?? 'none',
    level?.contrary ?? false,
    reflected?.second ?? 'none',
    equal?.partnersPair ?? false,
    equal?.middle ?? 'none',
    middle?.graha ?? 'none',
    middle?.speedDegPerDay ?? Number.NaN,
    composite?.lagnaTurned ?? false,
    composite?.cuspsDeg?.[0] ?? Number.NaN,
    davison?.place.longitude ?? Number.NaN,
    between?.instant ?? Number.NaN,
    String(alone),
    String(sidereal),
  ].join();
}

void theWesternAspects;

// A chart's declinations and parallels, read all the way down.
function theParallels(ctx: Context): string {
  const asked: ParallelRequest = { orbDeg: 1.5 };
  const chart = ctx.chart.found({
    instant: 2402390.5542,
    place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 },
    utcOffsetSeconds: 0,
    parallels: asked,
  });
  // @ts-expect-error the orb is a number of degrees
  const misread: ParallelRequest = { orbDeg: '1' };
  const read: Declinations | null = chart.declinations;
  const row: ParallelRow | undefined = chart.parallels?.[0];
  return [
    read?.obliquityDeg ?? Number.NaN,
    read?.grahas[0]?.graha ?? 'none',
    read?.lagnaDeg ?? Number.NaN,
    row?.contrary ?? false,
    row?.apartDeg ?? Number.NaN,
    String(misread),
  ].join();
}

void theParallels;

// A chart's antiscia, read all the way down; the request takes the aspect
// table's orb models.
function theAntiscia(ctx: Context): string {
  const asked: AntisciaRequest = { orbs: { model: 'BY_ASPECT', orbs: [{ aspect: 'CONJUNCTION', orbDeg: 2 }] } };
  const chart = ctx.chart.found({
    instant: 2402390.5542,
    place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 },
    utcOffsetSeconds: 0,
    antiscia: asked,
  });
  // @ts-expect-error an orb model is named
  const misread: AntisciaRequest = { orbs: { model: 'WIDE' } };
  const read: Antiscia | null = chart.antiscia;
  const row: AntiscionRow | undefined = read?.pairs[0];
  const onCusp: CuspAntiscion | undefined = read?.onCusps[0];
  const lilly: AntisciaRequest = { cusps: {} };
  return [
    onCusp?.house ?? 0,
    onCusp?.contrary ?? false,
    read?.cuspSystem ?? 'none',
    String(lilly),
    read?.points[0]?.antiscionDeg ?? Number.NaN,
    read?.unpaired[0] ?? 'none',
    row?.contrary ?? false,
    row?.orbDeg ?? Number.NaN,
    String(misread),
  ].join();
}

void theAntiscia;

// A chart's Western houses, read all the way down; the request names a
// catalogued division.
function theWesternHouses(ctx: Context): string {
  const asked: WesternHouseRequest = { system: 'house_system.KOCH' };
  const chart = ctx.chart.found({
    instant: 2391625.6125,
    place: { latitude: 51.5, longitude: -0.1, altitude: 0 },
    utcOffsetSeconds: 0,
    westernHouses: asked,
  });
  // @ts-expect-error a division is a catalogued house system
  const misread: WesternHouseRequest = { system: 'KOCHISH' };
  const read: WesternHouses | null = chart.westernHouses;
  const placed: WesternHousePlacement | undefined = read?.planets[0];
  return [
    read?.system ?? 'none',
    read?.cuspsDeg[11] ?? Number.NaN,
    read?.reachDeg ?? Number.NaN,
    placed?.graha ?? 'none',
    placed?.house ?? 0,
    placed?.withAscendant ?? false,
    String(misread),
  ].join();
}

void theWesternHouses;

// A chart's harmonic, read all the way down to a point's tag.
function theHarmonic(ctx: Context): string {
  const asked: HarmonicRequest = { number: 9, orbDeg: 6 };
  const chart = ctx.chart.found({
    instant: 2405857.5649,
    place: { latitude: 51.8414, longitude: -1.3611, altitude: 0 },
    utcOffsetSeconds: 0,
    harmonic: asked,
  });
  // @ts-expect-error the harmonic is required
  const misread: HarmonicRequest = { orbDeg: 6 };
  const read: HarmonicChart | null = chart.harmonic;
  const placed: HarmonicPlaced | undefined = read?.points[0];
  const row: HarmonicRow | undefined = read?.rows[0];
  const first = row?.first;
  return [
    read?.harmonic ?? 0,
    placed?.longitudeDeg ?? Number.NaN,
    placed?.house ?? 0,
    first?.point === 'GRAHA' ? first.graha : (first?.point ?? 'none'),
    row?.multiple ?? 0,
    String(misread),
  ].join();
}

void theHarmonic;

// A chart's match, read all the way down to a koota's own fields.
function theMatching(ctx: Context): string {
  const asked: MatchingRequest = {
    partner: { instant: 2447892.5, place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 } },
    partnerRole: 'BRIDE',
    rules: { nadiDosha: 'MIDDLE_ONLY', gana: 'MUHURTA_MARTANDA', vashya: 'PRINTED_IN_NEPAL' },
    porutham: { deerghaBeyond: 'SEVENTH' },
    kuja: { houses: 'WITH_SECOND', from: 'LAGNA_MOON_VENUS', lifts: { benefic: true, mutual: true } },
  };
  const chart = ctx.chart.found({
    instant: 2451545.0,
    place: { latitude: 27.7172, longitude: 85.324, altitude: 1400 },
    utcOffsetSeconds: 20700,
    matching: asked,
  });
  // @ts-expect-error the partner's side is required
  const unsided: MatchingRequest = { partner: asked.partner };
  // @ts-expect-error a rule takes only its own members
  const misruled: MatchingRequest = { ...asked, rules: { nadiDosha: 'MIDDLE' } };
  // @ts-expect-error the vashya knob takes only its own members
  const misvashya: MatchingRequest = { ...asked, rules: { vashya: 'NEPAL' } };
  const read: AshtaKoota | null = chart.matching;
  const reading: KootaReading | undefined = read?.kootas[6]?.reading;
  const bhakoot = reading?.koota === 'koota.BHAKOOT' ? `${reading.apart} ${reading.dosha ?? 'NONE'} ${reading.exceptions.taraPure}` : '';
  const nadi = read?.kootas[7]?.reading;
  // @ts-expect-error a porutham rule takes only its own members
  const misreach: MatchingRequest = { ...asked, porutham: { deerghaBeyond: 'NINTH' } };
  const ten: Porutham | null = chart.porutham;
  const dhinam: PoruthamReading | undefined = ten?.considerations[0]?.reading;
  const rajju = ten?.considerations[8]?.reading;
  // @ts-expect-error a Kuja rule takes only its own members
  const misplaced: MatchingRequest = { ...asked, kuja: { from: 'SUN' } };
  const mars: Kuja | null = chart.kuja;
  const fromLagna: KujaReading | undefined = mars?.bride.readings[0];
  // @ts-expect-error a lift is one the type names
  const unlifted: MatchingRequest = { ...asked, kuja: { lifts: { jupiter: true } } };
  const held: KujaLifts | null | undefined = mars?.bride.held;
  const first: MarriageDosha | undefined = chart.marriageDoshas?.[0];
  return [
    `${first?.system ?? ''} ${first?.koota ?? 'NONE'} ${first?.side ?? 'NONE'} ${first?.lifted ?? false}`,
    `${fromLagna?.from ?? ''} ${fromLagna?.house ?? 0} ${fromLagna?.inHouses ?? false}`,
    mars?.groom.dosha ?? false,
    `${held?.jupiterAspect ?? 'unread'} ${mars?.bride.lifted ?? false} ${String(unlifted)}`,
    mars?.both ?? false,
    String(misplaced),
    ten?.agreeing ?? 0,
    ten?.chiefAgreeing ?? 0,
    ten?.exception.opposite ?? false,
    ten?.considerations[0]?.lifted ?? false,
    dhinam?.koota === 'koota.TARA' ? `${dhinam.count} ${dhinam.rule}` : '',
    rajju?.koota === 'koota.RAJJU' ? `${rajju.bride} ${rajju.groom}` : '',
    String(misreach),
    read?.total ?? 0,
    read?.kootas[0]?.maxPoints ?? 0,
    bhakoot,
    nadi?.koota === 'koota.NADI' ? `${nadi.bride} ${nadi.dosha}` : '',
    String(unsided),
    String(misruled),
  ].join();
}

void theMatching;

// Two names matched, read all the way down to a koota's own fields.
function theNaam(ctx: Context): string {
  const rules: NaamRules = { name: { latin: 'IAST', abhijit: 'SHRAVANA' }, koota: { nadiDosha: 'MIDDLE_ONLY' } };
  // @ts-expect-error a name rule takes only its own members
  const misread: NaamRules = { name: { latin: 'ENGLISH' } };
  // @ts-expect-error Abhijit is placed in one of its two neighbours
  const misplaced: NaamRules = { name: { abhijit: 'ABHIJIT' } };
  const read: NaamMilan = ctx.matching.naam('sītā', 'rāma', rules);
  const bride: NameSyllable = read.bride;
  const tara = read.ashta.kootas[2]?.reading;
  const rajju = read.porutham.considerations[8]?.reading;
  return [
    `${bride.cell} ${bride.nakshatra ?? 'ABHIJIT'} ${bride.quarter} ${bride.varga}`,
    `${read.varga.bride} ${read.varga.groom} ${read.varga.relation}`,
    read.ashta.total,
    tara?.koota === 'koota.TARA' ? `${tara.brideToGroom}` : '',
    read.porutham.agreeing,
    rajju?.koota === 'koota.RAJJU' ? `${rajju.bride} ${rajju.groom}` : '',
    String(misread),
    String(misplaced),
  ].join();
}

void theNaam;

// A child named by the cakra, read all the way down to a clause's source.
function theNaming(ctx: Context): string {
  const rules: NamingRules = { name: { latin: 'CASUAL' }, sutra: 'ASHVALAYANA', finalA: 'SILENT' };
  // @ts-expect-error a sutra is one of the two the clauses are read from
  const missutra: NamingRules = { sutra: 'GOBHILA' };
  const of: SyllablesOf = { of: 'PADA', nakshatra: 'ASHWINI', pada: 1 };
  const syllables: readonly PadaSyllable[] = ctx.naming.syllables(of, rules);
  const initial: NameInitial | undefined = syllables[0]?.initials[0];
  const read: readonly NameRead[] = ctx.naming.read(['राम'], rules);
  const spelled: SpelledName | undefined = read[0]?.reading?.readings[0];
  const row: NameClauseRow | undefined = spelled?.clauses.rows[0];
  const birth: Birth = { nakshatra: 'ASHWINI', pada: 1 };
  const checked: readonly NameChecked[] = ctx.naming.check(['चूडामणि'], birth);
  const names: Names = ctx.naming.of(birth);
  const book: Book = { names: [{ devanagari: 'चूडामणि', sex: 'MALE', tags: { 'meaning.en': 'crest jewel' } }] };
  const loaded: LoadedBook = ctx.naming.load(book);
  const filter: SuggestFilter = { sex: 'FEMALE', syllables: [3], clauses: ['ODD_FOR_A_GIRL'] };
  const found: Suggestions = ctx.naming.suggest(loaded.book, birth, filter, rules);
  const inline: Suggestions = ctx.naming.suggest(book, birth);
  const first: Suggested | undefined = found.names[0];
  const refusal: NameRefusal | undefined = read[0]?.refused ?? loaded.refused[0]?.error;
  return [
    `${initial?.devanagari ?? ''} ${initial?.by ?? ''}`,
    `${row?.clause ?? ''} ${row?.holds ?? ''} ${row?.source ?? ''}`,
    checked[0]?.check?.samePada ?? '',
    `${names.deity} ${names.syllable.rashi}`,
    `${first?.index ?? ''} ${first?.by ?? ''} ${inline.book}`,
    refusal?.field ?? '',
    String(missutra),
  ].join();
}

void theNaming;

// A name and a date read under numerology, all the way down to a letter.
function theNumerology(ctx: Context): string {
  const rules: NumerologyRules = { masters: 'NONE', nonLatin: 'SKIP' };
  // @ts-expect-error a masters reading takes only its own members
  const misread: NumerologyRules = { masters: 'ELEVEN' };
  const read: NumerologyProfile = ctx.numerology.profile('Henry Elder', { year: 1872, month: 1, day: 17 }, rules);
  // A rule set the SDK ships whole, by its name; a name it lacks does not type.
  const baseline = ctx.numerology.profile('Henry Elder', { year: 1872, month: 1, day: 17 }, 'BASELINE');
  // @ts-expect-error the presets are named, and this is not one
  ctx.numerology.profile('Henry Elder', { year: 1872, month: 1, day: 17 }, 'BASELIN');
  const first = read.pythagoreanName.words[0]?.letters[0];
  return [
    `${first?.letter ?? ''}${first?.value ?? 0}`,
    read.pythagoreanName.reduction.steps.join('/'),
    read.chaldeanName.compound ?? 'NONE',
    read.pythagoreanBirth.sum?.number ?? 'NONE',
    read.pythagoreanBirth.apart.join(','),
    read.chaldeanBirth.year.number,
    read.baseline?.chaldeanDestiny.number ?? 'NONE',
    baseline.baseline?.soul.number ?? 'NONE',
    String(misread),
  ].join();
}

void theNumerology;

// A number and an amount in words: the value never a float.
function theWords(ctx: Context): string {
  const asked: InWordsRequest = {
    amount: { currency: 'NPR', value: { minor: 123456 }, only: true, rounding: 'HALF_EVEN' },
    locale: 'ne-Deva-NP',
    grouping: 'INDIAN',
    digits: 'DEVA',
  };
  const words: InWords = ctx.intl.inWords(asked);
  // @ts-expect-error a grouping takes only its own members
  const misgrouped: InWordsRequest = { number: 5, grouping: 'WESTERN' };
  const draft: boolean = words.isDraft;
  return [words.text, words.figure, words.amount?.majorWords ?? '', String(misgrouped), String(draft)].join();
}

void theWords;

// A time and a date as text and parts.
function theClock(ctx: Context): string {
  const asked: TimeTextRequest = { at: { hour: 6, minute: 5 }, style: 'LONG', hour12: true, digits: 'LATN' };
  const dawn: CivilText = ctx.intl.time(asked);
  const day: DateTextRequest = {
    at: { calendar: 'calendar.GREGORIAN', year: 2026, month: 10, day: 31 },
    style: 'FULL',
  };
  // @ts-expect-error a time's style has no `FULL`
  const misstyled: TimeTextRequest = { at: { hour: 1, minute: 2 }, style: 'FULL' };
  const part: CivilPart | undefined = dawn.parts[0];
  return [dawn.text, part?.kind ?? '', ctx.intl.date(day).text, String(misstyled)].join();
}

void theClock;

// A locale's names, and the members a text may name.
function theLexicon(ctx: Context): string {
  const asked: LexiconRequest = { locale: 'ne', kinds: ['masa'] };
  const months: Lexicon = ctx.intl.lexicon(asked);
  const text: LookupRequest = { text: 'आज एकादशी', kinds: ['tithi'] };
  const found: Lookup = ctx.intl.lookup(text);
  // @ts-expect-error a lookup reads a text
  const untexted: LookupRequest = { kinds: ['tithi'] };
  const first = found.matches[0]?.candidates[0]?.key ?? '';
  return [months.entries[0]?.forms[0]?.text ?? '', first, String(untexted)].join();
}

void theLexicon;

// The dates a text names.
function theDates(ctx: Context): string {
  const asked: DatesRequest = { text: '२०८२ कात्तिक १५ गते', calendars: ['calendar.BIKRAM_SAMBAT'] };
  const found: FoundDates = ctx.intl.dates(asked);
  // @ts-expect-error a reading's order is one of three
  const order: 'YDM' = found.dates[0]?.readings[0]?.order ?? 'YMD';
  return [found.dates[0]?.readings[0]?.gregorian?.year ?? 0, order].join();
}

void theDates;

// What a text claims of the time, checked.
function theClaims(ctx: Context): string {
  const asked: ClaimsRequest = { text: 'आज एकादशी हो', at: 2461055.59375, latitudeDeg: 27.7172, longitudeDeg: 85.324, utcOffsetSeconds: 20700 };
  const checked: ClaimsAnswer = ctx.verify.claims(asked);
  // @ts-expect-error a verdict is one of three
  const verdict: 'TRUE' = checked.value.claims[0]?.verdict ?? 'HELD';
  return [checked.provenance.inputHash, verdict].join();
}

void theClaims;

// A receipt issued and checked again.
function theReceipt(ctx: Context): string {
  const asked: IssueRequest = { record: 'calendar.convert', request: { date: { year: 2026, month: 10, day: 10 } } };
  const issued: Issued = ctx.verify.issue(asked);
  const check: ReceiptCheck = ctx.verify.receipt(issued.receipt);
  // @ts-expect-error a verdict is one of four
  const verdict: 'TRUE' = check.verdict;
  // @ts-expect-error a receipt is the record or its JSON
  ctx.verify.receipt(1);
  return [ctx.verify.receipt(JSON.stringify(issued.receipt)).verdict, verdict, check.reason?.cause].join();
}

void theReceipt;

// The finders: an election, an observance across two reckonings, a day for many.
function theFinders(ctx: Context, official: Context): string {
  const place = { latitudeDeg: 27.7172, longitudeDeg: 85.324, utcOffsetSeconds: 20700 };
  const elect: ElectRequest = { first: { year: 2026, month: 11, day: 25 }, ...place, muhurta: { rules: 'RAMAN_MARRIAGE' } };
  const elected: ElectAnswer = ctx.almanac.elect(elect);
  const observance: ObservanceRequest = {
    year: 2026, ...place,
    traditions: [{ name: 'official', festivals: { rules: 'NEPAL_PANCHANGA' }, rule: 'HARIBODHINI_EKADASHI', reckoning: 'OTHER' }],
  };
  const found: ObservanceAnswer = ctx.almanac.observance(observance, official);
  // @ts-expect-error a reason is one of four
  const reason: 'CALENDAR' = found.value.occurrences[0]?.reason ?? 'SKY';
  const people: PeopleRequest = { day: { year: 2026, month: 11, day: 1 }, ...place, people: [{ name: 'Asha', instant: 2447000.25, ...place }] };
  const digest: PeopleAnswer = ctx.almanac.people(people);
  return [elected.value.windows[0]?.rank, reason, digest.value.people[0]?.dasha[0]?.lord].join();
}

void theFinders;

// Any record by its name, its request typed by the name (C1260).
function theRecordCall(ctx: Context): unknown {
  const asked = { date: { year: 2026, month: 10, day: 10 }, into: 'calendar.BIKRAM_SAMBAT' } as const;
  ctx.record('calendar.convert', asked, { detail: 'BRIEF' });
  // @ts-expect-error a request of another record's is refused
  ctx.record('naming.of', asked);
  // @ts-expect-error no record of that name
  ctx.record('calendar.nothing', asked);
  // @ts-expect-error a mask is never asked brief
  ctx.record('calendar.convert', asked, { detail: 'BRIEF', fields: ['weekday'] });
  return ctx.record('calendar.convert', asked, { fields: ['weekday'] });
}

void theRecordCall;

// A stored baseline snapshot translated into the contexts to open.
function theRecordedSettings(ctx: Context): string {
  const translated: RecordedSettings = ctx.recordedSettings({ ayanamsaId: 1, houseSystem: 'placidus' });
  const fromText = ctx.recordedSettings('{"siddhanta": "surya"}');
  // @ts-expect-error a snapshot is the stored record or its JSON
  ctx.recordedSettings(1);
  return [
    translated.natal.profile,
    translated.kp.profile,
    translated.muhurta.profile,
    fromText.ephemeris ?? 'NONE',
    translated.locale ?? 'NONE',
    translated.notes.map((note) => note.field).join(','),
  ].join();
}

void theRecordedSettings;

// A rashifal week read all the way down: a sign's gochar, Saturn, an event's
// hit and the baseline's score.
function theRashifal(ctx: Context): string {
  const week: RashifalRequest = {
    first: { calendar: 'calendar.GREGORIAN', year: 2026, month: 10, day: 4 },
    last: { year: 2026, month: 10, day: 10 },
    place: { latitude: 27.7172, longitude: 85.324 },
    utcOffsetSeconds: 20700,
    snapshot: { at: 'CLOCK', hour: 6, minute: 0 },
    events: ['SATURN', 'graha.JUPITER'],
  };
  // @ts-expect-error a snapshot's clock needs its minute
  const misread: RashifalRequest = { ...week, snapshot: { at: 'CLOCK', hour: 6 } };
  const read: RashifalSealed = ctx.chart.rashifal(week, 'WEEKLY');
  const answer: RashifalAnswer = read;
  const many: RashifalAnswers = ctx.chart.rashifalMany([week]);
  const leo = read.period.readings[4];
  const first = leo?.events[0];
  const event = first?.event.hit.event;
  const score: BaselineScore | undefined = read.baseline?.[4];
  return [
    read.period.reference.day,
    read.period.panchanga.tithi,
    leo?.gochar.grahas[0]?.verdict ?? 'NONE',
    leo?.saturn.sadeSati ?? 'NONE',
    first?.house ?? 0,
    event?.kind === 'SIGN_INGRESS' ? event.into : 'NONE',
    score?.areas[0]?.area ?? 'NONE',
    score?.keyInfluences[0]?.graha ?? 'NONE',
    score?.lucky.day ?? 'NONE',
    // A rashifal's words are catalogue members, each named by its full key.
    (score?.band satisfies ScoreBand | undefined) ?? 'NONE',
    (score?.lucky.colour satisfies Colour | undefined) ?? 'NONE',
    (score?.areas[0]?.area satisfies LifeArea | undefined) ?? 'NONE',
    many.value.length,
    many.provenance.inputHash,
    answer.baseline?.length ?? 0,
    read.provenance.inputHash,
    String(misread),
    theReadingVoice(ctx.chart.rashifal(week, 'WEEKLY', false, true)),
  ].join();
}

void theRashifal;

// A rashifal in the reading voice: each item's facts a narrowed union.
function theReadingVoice(voiced: RashifalSealed): string {
  const plan: ReadingPlan | undefined = voiced.readings?.[0];
  const item: ReadingItem | undefined = plan?.parts[0]?.items[0];
  const fact = item?.restsOn[0];
  const said = fact?.fact === 'TRANSIT' ? fact.graha : fact?.fact === 'EVENT' ? String(fact.index) : 'NONE';
  const hedge: ReadingHedge | undefined = item?.hedge;
  // @ts-expect-error an area is one of the four
  const nowhere: ReadingArea = 'TRAVEL';
  return [said, hedge ?? 'NONE', plan?.areas[0]?.area ?? 'NONE', plan?.bestDay ?? 'NONE', String(nowhere)].join();
}

// A chart's avakahada, read down to its syllable's own fields.
function theAvakahada(ctx: Context): string {
  const place = { latitude: 27.7, longitude: 85.3 };
  const read: Avakahada | null = ctx.chart.found({ instant: 2460482.5, place, utcOffsetSeconds: 20700, avakahada: true })
    .avakahada;
  if (read === null) return '';
  const syllable: BirthSyllable = read.syllable;
  const gana: Gana = read.gana;
  return [
    `${read.nakshatra} ${read.pada} ${read.rashi} ${read.nakshatraLord} ${read.rashiLord}`,
    `${read.varna} ${read.yoni} ${gana} ${read.nadi}`,
    `${syllable.cell} ${syllable.devanagari} ${syllable.iast} ${syllable.varga}`,
  ].join();
}

void theAvakahada;

// A chart's moment, read down to its rising sign's edges and its eclipse.
function theMoment(ctx: Context): string {
  const place = { latitude: 40.71, longitude: -74.0 };
  const moment: Moment | null = ctx.chart.found({ instant: 2460748.7908, place, utcOffsetSeconds: 0, moment: true })
    .moment;
  if (moment === null) return '';
  const rising: RisingSign = moment.rising;
  const rose: number | null = rising.rose;
  const kind: BirthEclipse | 'unknown' = moment.eclipse.kind;
  const greatest: number | null = moment.eclipse.greatest;
  const stay: MoonStay | null = moment.nakshatra;
  const bhayat: GhatiPala | undefined = stay?.bhayat;
  return `${rising.sign} ${rose ?? '-'} ${rising.sets ?? '-'} ${kind} ${greatest ?? '-'} ${bhayat?.ghati ?? '-'} ${stay?.bhabhoga.ghati ?? '-'}`;
}

void theMoment;

// A lunar and a solar return, asked through the hit list.
function theReturns(ctx: Context): string {
  const lunar: HitRequest = returnsRequest(2451546, 2451911.25);
  const both: HitRequest = returnsRequest(2451546, 2451911.25, ['SUN', 'graha.MOON']);
  // @ts-expect-error a graha's name, not a number
  const misread = returnsRequest(2451546, 2451911.25, [1]);
  const hits = ctx.chart.found({
    instant: 2451545,
    place: { latitude: 48.8534, longitude: 2.3488, altitude: 0 },
    utcOffsetSeconds: 0,
    hits: both,
  }).hits;
  const back = hits.filter(
    (hit) => hit.event.kind === 'ASPECT' && hit.event.to.point === 'GRAHA' && hit.event.to.graha === hit.graha,
  );
  return [lunar.grahas?.length ?? 0, back.length, String(misread)].join();
}

void theReturns;

// A chart's equal distances, read all the way down.
function theMidpoints(ctx: Context): string {
  const asked: MidpointRequest = { orbDeg: 1 };
  const chart = ctx.chart.found({
    instant: 2402390.5542,
    place: { latitude: 51.5045, longitude: -0.1366, altitude: 0 },
    utcOffsetSeconds: 0,
    midpoints: asked,
  });
  // @ts-expect-error the orb is a number of degrees
  const misread: MidpointRequest = { orbDeg: '1' };
  const row: MidpointRow | undefined = chart.midpoints?.[0];
  return [
    row?.middle ?? 'none',
    row?.far ?? false,
    row?.distanceDeg ?? Number.NaN,
    row?.fromAxisDeg ?? Number.NaN,
    String(misread),
  ].join();
}

void theMidpoints;

// A festival answer read all the way down, and a rule written the way the
// shipped pack is, its catalogue members in full as answers give them
// (`03-design/festival-rules.md` §7).
function theFestivals(almanac: Almanac): string {
  const answer: FestivalAnswer | null = almanac.festivals;
  if (answer === null) return '';
  const said = answer.observances.map((o) => {
    const decided = o.decidedBy;
    const by =
      decided.by === 'GUARD'
        ? `guard ${decided.index}`
        : decided.by === 'AFTER'
          ? `${decided.days} after ${decided.rule}`
          : 'otherwise';
    const [earlier, later] = o.extents;
    const month: Masa = o.month;
    const adhika: boolean = o.adhika;
    // The month rule a year with an adhika or a kshaya month placed it by.
    const clause: MalamasaClause | undefined = o.malamasa?.clause;
    // @ts-expect-error a clause is one of the four the texts give
    const unknownClause: MalamasaClause = 'KSHAYA';
    return `${o.rule} ${month} ${adhika} ${o.day.calendar} ${o.day.month}/${o.day.day} ${o.case} ${by} ${o.choice} ${earlier.held} ${later.window.from} ${clause} ${o.malamasa?.source} ${unknownClause}`;
  });
  const parana = (p: Parana | undefined): string => {
    if (p === undefined) return '-';
    const kept: ParanaKept | null = p.kept;
    const at: ParanaWindow | undefined = kept?.at;
    const edge: ParanaEdge | undefined = kept?.fromBy;
    const ends: number | null = p.hariVasaraEnds;
    const barred: ParanaBarred | undefined = p.barred;
    return `${p.day.day} ${p.tithi} ${ends} ${kept?.span.from} ${at?.window} ${edge} ${barred?.bar.nakshatra} ${barred?.span.to} ${barred?.setAside}`;
  };
  const fasts = answer.ekadashis.map((fast) => {
    const [first, second] = fast.days;
    const [, eleventh] = fast.tithis;
    const at: EkadashiVedha | null = fast.piercedAt;
    const great: Mahadvadashi | undefined = fast.mahadvadashi;
    const kinds: readonly MahadvadashiKind[] = great?.held ?? [];
    return `${fast.rule} ${fast.tithi} ${fast.month} ${fast.adhika} ${eleventh.from} ${first.day} ${second.day} ${at} ${fast.pierced} ${fast.excess} ${fast.choice} ${fast.day.day} ${fast.marginSeconds} ${parana(fast.parana)} ${great?.kind} ${kinds.length} ${great?.clause} ${great?.joined?.nakshatra} ${great?.joined?.span.to}`;
  });
  const unjudged = answer.unjudged.map((u) => `${u.rule} ${u.tithi.from} ${u.why}`);
  const madhava: EkadashiRule = {
    key: 'EKADASHI_SMARTA_HEMADRI',
    source: 'Dharmasindhu p. 12, Hemadri',
    vedha: 'SUNRISE',
    table: {
      pure: { eleventh: 'EARLIER', twelfth: 'LATER', both: 'LATER', neither: 'EARLIER' },
      pierced: { eleventh: 'EARLIER', twelfth: 'LATER', both: 'LATER', neither: 'EARLIER' },
    },
  };
  // @ts-expect-error a table's day is the earlier or the later, not a yugma
  const yugma: EkadashiKinds = { eleventh: 'BY_YUGMA', twelfth: 'LATER', both: 'LATER', neither: 'EARLIER' };
  const morningOnly: EkadashiRule = {
    ...madhava,
    key: 'EKADASHI_SMARTA_MORNING',
    parana: { at: [{ window: 'PART', part: 'PRATAH' }, { window: 'DAY_MUHURTA', from: 1, to: 5 }], hariVasara: true },
  };
  const gaudiya: EkadashiRule = {
    ...madhava,
    key: 'EKADASHI_GAUDIYA_LETTER',
    vedha: 'ARUNODAYA',
    mahadvadashi: { kinds: ['PAKSHAVARDHINI', 'TRISPRISHA'], trisprisha: 'ARUNODAYA', joining: 'OUTLASTS_TWELFTH', vyanjuli: 'HALF_MUHURTA', sampurna: false },
  };
  const textual: EkadashiRule = { ...gaudiya, mahadvadashi: {} };
  // @ts-expect-error the mahadvadashis are eight, and Gaura is none of them
  const gaura: MahadvadashiKind = 'GAURA';
  // @ts-expect-error a parana is kept in the daylight, not at pradosha
  const atNight: ParanaWindow = { window: 'PRADOSHA' };
  const anuradha: NakshatraBar = { tithi: 'tithi.SHUKLA_EKADASHI', month: 'masa.ASHADHA', nakshatra: 'nakshatra.ANURADHA', portion: { parts: 4, which: 1 } };
  const barredRule: EkadashiRule = { ...morningOnly, parana: { at: [{ window: 'PART', part: 'PRATAH' }], hariVasara: true, bars: [anuradha] } };
  // @ts-expect-error a bar follows the fast of an 11th, not a 12th
  const twelfthBar: NakshatraBar = { tithi: 'tithi.SHUKLA_DWADASHI', month: 'masa.ASHADHA', nakshatra: 'nakshatra.ANURADHA' };
  const barkhi: Anniversary = { key: 'GRANDFATHER', origin: { by: 'LUNAR', month: 'masa.KARTIKA', tithi: 'tithi.SHUKLA_DASHAMI' }, kind: 'PARVANA' };
  const born: Anniversary = { key: 'BIRTH', origin: { by: 'INSTANT', at: 2451545 }, kind: 'JANMA_TITHI', janma: { twoMuhurtaFloor: true } };
  // @ts-expect-error an origin is a moment, a date or a lunar date
  const nowhere: Anniversary = { key: 'NOWHERE', origin: { by: 'SOLAR', at: 1 } };
  const remembered = answer.anniversaries.map((day: AnniversaryDay) =>
    `${day.key} ${day.count ?? '-'} ${day.kind} ${day.monthBy} ${day.origin.tithi} ${day.origin.candidates.length} ${day.observance.day.day}`,
  );
  const vrata = answer.observances.flatMap((o) =>
    (o.parana ?? []).map((time: VrataParanaTime) => {
      const reading: VrataParana = time.reading;
      const by: VrataEdge = time.fromBy;
      return `${o.rule} ${reading.kind} ${time.day.day} ${time.from} ${by} ${time.to} ${time.toBy}`;
    }),
  );
  const modern: VrataParana = { kind: 'AFTER_WINDOW', at: { window: 'NIGHT_MUHURTA', muhurta: 8 } };
  // @ts-expect-error a WITHIN reading counts its yamas
  const yamaless: VrataParana = { kind: 'WITHIN' };
  const afterRite: VrataParana = { kind: 'AFTER_RITE', rite: 'DEVI_VISARJAN', remnant: 0 };
  const onTheTenth: VrataParana = { kind: 'NEXT_TITHI' };
  // @ts-expect-error an AFTER_RITE names the rite it follows
  const riteless: VrataParana = { kind: 'AFTER_RITE' };
  const byRite: VrataEdge = 'RITE';
  const rule: FestivalRule = {
    key: 'LAKSHMI_PUJA',
    source: 'Dharmasindhu p. 77',
    month: 'masa.ASHWINA',
    tithi: 'tithi.AMAVASYA',
    at: { window: 'PRADOSHA' },
    decide: [{ when: [{ is: 'LASTS', day: 'LATER', from: 'SUNSET', ghatis: 1 }], choose: 'LATER' }],
    otherwise: 'EARLIER',
  };
  // Shivaratri as the Kaustubha reads it: both nights holding niśītha
  // take the earlier, as does the earlier holding it whole.
  const kaustubha: FestivalRule = {
    key: 'SHIVARATRI',
    source: 'Dharmasindhu p. 90, the Kaustubha',
    month: 'masa.MAGHA',
    tithi: 'tithi.KRISHNA_CHATURDASHI',
    at: { window: 'NIGHT_MUHURTA', muhurta: 8 },
    decide: [
      { when: [{ is: 'CASE', case: 'BOTH' }], choose: 'EARLIER' },
      { when: [{ is: 'WHOLLY', day: 'EARLIER' }], choose: 'EARLIER' },
    ],
    otherwise: 'LATER',
  };
  // A full moon kept every month, judged at the instant of sunset: a rule
  // that names no month is kept in each.
  const everyMonth: FestivalRule = {
    key: 'EVERY_FULL_MOON',
    source: 'mine',
    tithi: 'tithi.PURNIMA',
    inAdhika: true,
    at: { window: 'SUNSET' },
    decide: [{ when: [{ is: 'CASE', case: 'EARLIER_ONLY' }], choose: 'EARLIER' }],
    otherwise: 'LATER',
  };
  // @ts-expect-error a month is a member, not a number
  const numbered: FestivalRule = { ...everyMonth, month: 5 };
  // The Samavedis' upakarma, kept on a nakshatra in a paksha.
  const samavedi: FestivalRule = {
    key: 'UPAKARMA_SAMAVEDI',
    source: 'Dharmasindhu p. 47',
    month: 'masa.BHADRAPADA',
    nakshatra: 'nakshatra.HASTA',
    paksha: 'paksha.SHUKLA',
    at: { window: 'PART', part: 'APARAHNA' },
    decide: [{ when: [{ is: 'CASE', case: 'EARLIER_ONLY' }, { is: 'WHOLLY', day: 'EARLIER' }], choose: 'EARLIER' }],
    otherwise: 'LATER',
  };
  // Purvahna as six day muhurtas, the day holding more of it winning.
  const purvahna: FestivalRule = {
    key: 'BHIMA_EKADASHI',
    source: 'the committee',
    month: 'masa.MAGHA',
    tithi: 'tithi.SHUKLA_EKADASHI',
    at: { window: 'DAY_MUHURTA', from: 1, to: 6 },
    decide: [
      { when: [{ is: 'CASE', case: 'LATER_ONLY' }], choose: 'LATER' },
      { when: [{ is: 'CASE', case: 'BOTH' }], choose: 'EARLIER' },
      { when: [{ is: 'GREATER', day: 'LATER' }], choose: 'LATER' },
    ],
    otherwise: 'EARLIER',
  };
  // The pradosha fast on both 13ths, and Mangala chaturthi kept only on
  // a Tuesday.
  const pradosha: FestivalRule = {
    key: 'PRADOSHA_VRATA',
    source: 'the committee',
    dayOfPaksha: 13,
    inAdhika: true,
    at: { window: 'PRADOSHA' },
    decide: [{ when: [{ is: 'CASE', case: 'LATER_ONLY' }], choose: 'LATER' }],
    otherwise: 'EARLIER',
  };
  // Dashahara kept in a doubled Jyeshtha's adhika month.
  const dashahara: FestivalRule = { ...pradosha, key: 'DASHAHARA', inAdhika: 'FIRST' };
  const unread: FestivalRule = {
    key: 'BOTH',
    source: 'the committee',
    tithi: 'tithi.SHUKLA_DASHAMI',
    // @ts-expect-error inAdhika is one of the four, or a yes or no
    inAdhika: 'BOTH',
    at: { window: 'PRADOSHA' },
    decide: [],
    otherwise: 'EARLIER',
  };
  void [dashahara, unread];
  const mangala: FestivalRule = {
    ...pradosha,
    key: 'MANGALA_CHATURTHI',
    dayOfPaksha: 4,
    at: { window: 'SUNRISE' },
    decide: [{ when: [{ is: 'ON_VARA', day: 'EARLIER', vara: 'vara.MANGALAVARA' }], choose: 'EARLIER' }],
    otherwise: 'NONE',
  };
  // @ts-expect-error a day of either paksha names no tithi
  const twice: FestivalRule = { ...pradosha, tithi: 'tithi.PURNIMA' };
  // @ts-expect-error a range of day muhurtas names where it ends
  const endless: FestivalRule = { ...purvahna, at: { window: 'DAY_MUHURTA', from: 1 } };
  // @ts-expect-error a rule is kept on a tithi or a nakshatra, not both
  const both: FestivalRule = { ...samavedi, tithi: 'tithi.PURNIMA' };
  // @ts-expect-error a nakshatra names its paksha
  const halfless: FestivalRule = { key: 'X', source: 'x', nakshatra: 'nakshatra.HASTA', at: { window: 'SUNRISE' }, decide: [], otherwise: 'LATER' };
  // The Terai's Holi, a day after the Holika fire.
  const terai: FollowingRule = { key: 'HOLI_TERAI', source: 'the committee', after: 'HOLIKA', days: 1 };
  // The Sankashta chaturthi at moonrise, and two days kept on a date.
  const sankashta: FestivalRule = { ...rule, key: 'SANKASHTA_CHATURTHI', at: { window: 'MOONRISE' } };
  const maghe: DatedRule = {
    key: 'MAKARA_SANKRANTI',
    source: 'the committee',
    civilDate: { calendar: 'calendar.BIKRAM_SAMBAT', month: 10, day: 1 },
  };
  const safer: DatedRule = {
    key: 'SAFER_INTERNET_DAY',
    source: 'the organisers',
    civilWeekday: { calendar: 'calendar.GREGORIAN', month: 2, weekday: 'vara.MANGALAVARA', nth: 2 },
  };
  // @ts-expect-error a dated rule is kept on one date, not two
  const twoDates: DatedRule = { ...maghe, civilWeekday: safer.civilWeekday };
  // Bhumi puja, three days after the Sun enters Ardra, and Chotrul Duchen
  // kept the day after when its 15th is skipped.
  const bhumi: DatedRule = { key: 'BHUMI_PUJA', source: 'the committee', sunEnters: { nakshatra: 'nakshatra.ARDRA', days: 3 } };
  const chotrul: DatedRule = {
    key: 'CHOTRUL_DUCHEN',
    source: 'Tushita',
    civilDate: { calendar: 'calendar.TIBETAN_PHUGPA', month: 1, day: 15, skipped: 'AFTER' },
  };
  const goodFriday: DatedRule = { key: 'GOOD_FRIDAY', source: 'the churches', easter: { computus: 'GREGORIAN', days: -2 } };
  // @ts-expect-error a count from Easter is no Sun's entry
  const easterAndEntry: DatedRule = { ...goodFriday, sunEnters: bhumi.sunEnters };
  // @ts-expect-error the Sun's entry is no date
  const entryAndDate: DatedRule = { ...bhumi, civilDate: { calendar: 'calendar.BIKRAM_SAMBAT', month: 3, day: 8 } };
  const kept = answer.dated.map((one: DatedObservance) => `${one.rule} ${one.day.day} ${one.on.month}/${one.on.day}`);
  const asked: FestivalRequest = { rules: ['NEPAL', rule, madhava, kaustubha, everyMonth, samavedi, purvahna, pradosha, mangala, terai, sankashta, maghe, safer, bhumi, chotrul, goodFriday] };
  const pack: FestivalPack = 'NEPAL';
  // @ts-expect-error a following rule counts days, a number
  const spelt: FollowingRule = { ...terai, days: 'one' };
  // @ts-expect-error a night muhurta names which one
  const unnumbered: FestivalRule = { ...kaustubha, at: { window: 'NIGHT_MUHURTA' } };
  // @ts-expect-error a predicate asks what its kind asks, not another's
  const wrong: FestivalRule = { ...rule, decide: [{ when: [{ is: 'CASE', day: 'LATER' }], choose: 'LATER' }] };
  // @ts-expect-error an unshipped pack is not one
  const unshipped: FestivalRequest = { rules: 'NIRNAYA_SINDHU' };
  return [...said, ...fasts, ...unjudged, ...kept, String(twoDates), String(entryAndDate), String(easterAndEntry), String(yugma), String(morningOnly.parana?.at.length), gaudiya.key, String(textual.mahadvadashi?.kinds), String(gaura), String(atNight), ...vrata, modern.kind, String(yamaless), afterRite.kind, onTheTenth.kind, String(riteless), byRite, barredRule.key, String(twelfthBar), barkhi.key, born.key, String(nowhere), ...remembered, String(asked.rules.length), String(wrong), String(unshipped), String(unnumbered), String(endless), String(twice), String(numbered), String(both), String(halfless), pack, String(spelt), answer.provenance.contentHash].join();
}

void theFestivals;

// A muhurta answer read all the way down, and a clause it gives handed back
// as a bar (`03-design/muhurta-at-the-boundary.md` §2.5): the request and
// the answer share one union, so what one gives the other takes.
function theMuhurta(almanac: Almanac): string {
  const answer: MuhurtaAnswer | null = almanac.muhurta;
  if (answer === null) return '';
  const windows = answer.windows.map((window) => {
    const clauses = window.clauses.map((clause) => {
      switch (clause.clause) {
        case 'NAKSHATRA':
          return `${clause.nakshatra} ${clause.grade} ${clause.at.from}`;
        case 'MUHURTA_YOGA':
          return clause.yoga;
        case 'PADA':
          return `${clause.pada.nakshatra} ${clause.pada.pada}`;
        case 'TARABALA':
          return `${clause.reading.tara} ${clause.reading.count}`;
        case 'KUNAVAMSA':
          return `${clause.navamsa} ${clause.lord}`;
        case 'KENDRA_BENEFICS':
          return clause.grahas.join();
        case 'UNWANTED_PLACEMENT':
          return `${clause.house} ${clause.by.join()}`;
        case 'VARJYAM':
          return clause.nakshatra;
        case 'GHATA':
          return clause.row;
        case 'ASHUBHA_YOGA':
          return clause.yoga;
        case 'VRISHA_VASTU':
          return `${clause.count} ${clause.grade}`;
        case 'PRADOSHA':
          return clause.tithi;
        default:
          return clause.clause;
      }
    });
    const bars = window.barredBy.map((bar) => (typeof bar === 'string' ? bar : bar.clause));
    const factors = window.score?.factors.map((f) => `${f.dimension} ${f.weight} ${f.graha ?? ''}`) ?? [];
    return [...clauses, ...bars, ...factors, String(window.score?.cappedAt)].join();
  });
  const closedBy: readonly BlackoutKind[] = answer.closed.flatMap((day) => day.by);
  const closed = answer.closed.map((day) => `${day.date.calendar} ${day.date.month} ${day.by.join()}`);
  const found = answer.windows[0]?.clauses[0];
  if (found === undefined) return '';
  const { at: _, ...first } = found;
  const bar: MuhurtaBar = first;
  const asked: MuhurtaRequest = {
    rules: 'RAMAN_MARRIAGE',
    native: { star: 'nakshatra.ROHINI', moonSign: 'rashi.TAURUS', lagna: null },
    ranking: answer.ranking,
    asta: { kind: 'TIME_DEGREES', thresholds: { kind: 'CUSTOM', venus: { direct: 10, retrograde: 8 } } },
  };
  // @ts-expect-error a clause's member is its kind's, not another's
  const wrong: MuhurtaBar = { clause: 'MUHURTA_YOGA', yoga: 'yoga.SIDDHI' };
  // @ts-expect-error a shipped set is named, not guessed
  const guessed: MuhurtaRequest = { rules: 'RAMAN' };
  const thread: MuhurtaRequest = { rules: 'RAMAN_UPANAYANA' };
  const unwanted: MuhurtaUnwanted = { grahas: ['graha.MARS', 'graha.SATURN'], houses: [2, 5, 12], bars: true };
  // @ts-expect-error a house is a number, not a sign
  const misplaced: MuhurtaUnwanted = { grahas: ['graha.MARS'], houses: ['ARIES'] };
  const knobs = answer.provenance.appliedConventions.map((c) => c.knob);
  return [...windows, ...closed, ...closedBy, JSON.stringify(bar), JSON.stringify(asked), String(wrong), String(guessed), JSON.stringify(thread), JSON.stringify(unwanted), String(misplaced), ...knobs, answer.daysJudged, answer.unjudged.map((u) => u.what)].join();
}

void theMuhurta;

// A sait rule is a festival request's item, its members full keys
// (`03-design/festival-sait.md`).
import type { SaitRule } from '../lib/index.js';
const abhijit: SaitRule = {
  rule: 'NAVARATRA_ARAMBHA',
  source: 'mine',
  windows: [{ within: { window: 'DAY_MUHURTA', from: 8, to: 8 }, avoid: [{ avoid: 'KAALA', kaala: 'kaala.RAHU_KAALA' }] }],
  rising: { of: 'NAVAMSA', modalities: ['modality.DWISWABHAVA'], freeOf: ['graha.SUN'] },
  choose: 'EARLIEST',
};
const withSait: FestivalRequest = { rules: ['NEPAL', abhijit] };
// @ts-expect-error a window is one the rule language names
const notAWindow: SaitRule = { rule: 'X', source: '', windows: [{ within: { window: 'NOON' } }] };
void withSait;
void notAWindow;


// A host's crash reporter hears a report without the message (SR-52).
import { INTERNAL_CODE, onInternalError } from '../lib/index.js';
import type { InternalReport } from '../lib/index.js';
const stop: () => void = onInternalError((report: InternalReport) => {
  const kind: 'boundary' | 'trap' = report.kind;
  void [kind, report.sdkVersion, report.code === INTERNAL_CODE];
});
// @ts-expect-error a report carries no message
onInternalError((report) => report.message);
stop();
// A day in sentences names its template keys and its draft flag.
import type { DaySentences } from '../lib/index.js';
function theSentences(ctx: Context): string {
  const day: DaySentences = ctx.almanac.sentences({
    date: { year: 2026, month: 3, day: 18 },
    place: { latitude: 27.7172, longitude: 85.324 },
    utcOffsetSeconds: 20700,
  });
  // @ts-expect-error a date is its three parts
  ctx.almanac.sentences({ date: 1, place: { latitude: 0, longitude: 0 }, utcOffsetSeconds: 0 });
  return `${day.locale} ${day.draft} ${day.sentences[0]?.text} ${day.withheld.length}`;
}
void theSentences;
void maps;

// Cells: the range typed, the kind one of four, the members keys.
function theCells(ctx: Context): string {
  const month: DayCells = ctx.almanac.cells({
    from: { year: 2026, month: 11, day: 1 },
    to: { year: 2026, month: 11, day: 30 },
    place: { latitude: 27.7172, longitude: 85.324 },
    utcOffsetSeconds: 20700,
  });
  const cell: DayCell | undefined = month.cells[0];
  const kind: CellKind | undefined = cell?.kind;
  // @ts-expect-error a cell's kind is one of four
  const wrong: CellKind = 'SKIPPED';
  return `${kind} ${cell?.tithi} ${cell?.ends[0]?.at} ${month.observances?.observances.length} ${wrong}`;
}
void theCells;

// Geo: a resolved place typed, its height optional, and a chart request
// taking it whole.
function thePlace(ctx: Context): string {
  const source: GeoSource = ctx.geo.load('{"source": {}, "areas": []}');
  const place: ResolvedPlace = ctx.geo.resolve({ latitudeDeg: 27.7172, longitudeDeg: 85.324 });
  // @ts-expect-error a place is asked by its coordinates in degrees
  ctx.geo.resolve({ latitude: 27.7172, longitude: 85.324 });
  const chart = ctx.record('chart.found', { instant: 2461192.760417, place });
  return `${source.dataVersion} ${place.zone} ${place.height?.metres} ${place.admin[0]?.code} ${String(chart)}`;
}
void thePlace;

// The place catalogue: each answer typed, a listing's population with its
// kind, and a request's misspelt field refused.
function theCatalogue(ctx: Context): string {
  const found: readonly FoundPlace[] = ctx.geo.search({ query: 'काठमाडौं', lang: 'en' });
  const nearby: NearbyPlaces = ctx.geo.reverse({ latitudeDeg: 27.7172, longitudeDeg: 85.324 });
  const names: PlaceNames = ctx.geo.names({ id: 'np-ktm', langs: ['ne'] });
  const listed: readonly NamedPlace[] = ctx.geo.list({ within: 'NP', level: 1 });
  // @ts-expect-error a search asks by `query`
  ctx.geo.search({ text: 'Kathmandu' });
  return `${found[0]?.place.label} ${nearby.admin[0]?.code} ${names.best[0]?.name?.text} ${listed[0]?.population?.kind}`;
}
void theCatalogue;
