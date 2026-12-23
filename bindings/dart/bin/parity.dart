// One scenario through the Dart binding, printed as the parity report:
// `key<TAB>value` lines, sorted by key. `cargo xtask check-parity` runs
// this and `bindings/node/parity.mjs` and compares what they print, so a
// difference between the two bindings' layers is a failed gate rather
// than something a reader has to notice.
//
// Every value is what this binding's own surface gives: an enum as the
// key it spells, a number formatted to nine decimals, a JSON section as
// its length and its FNV-1a hash, because the point is that the two
// bindings agree, not that they agree with a literal written here.

import 'dart:convert';
import 'dart:io';
import 'dart:typed_data';

import 'package:teistro/messages.dart' as intl;
import 'package:teistro/teistro.dart';

final Map<String, String> report = {};

/// A number as every binding spells it: nine decimals, never an exponent,
/// and an integer value written plainly.
/// A natal point as every runner prints it: `LAGNA`, `MIDHEAVEN`, or the
/// graha's full key.
String natalKey(NatalPoint point) => switch (point) {
  NatalLagna() => 'LAGNA',
  NatalMidheaven() => 'MIDHEAVEN',
  NatalGraha(:final graha) => graha.fullKey,
};

/// A clause as every runner prints it: 1 held, 0 not.
String flag(bool held) => held ? '1' : '0';

/// A consideration's reading as every runner prints it: its fields in
/// serde's order, a member by its full key (a boundary enum by its key)
/// and a flag as 0 or 1.
String poruthamText(PoruthamReading reading) {
  return switch (reading) {
    DhinamPorutham(:final count, :final rule) => '$count ${rule.key}',
    GanamPorutham(:final bride, :final groom, :final diminished) =>
      '${bride.fullKey} ${groom.fullKey} ${flag(diminished)}',
    MahendraPorutham(:final count) => '$count',
    DeerghaPorutham(:final count) => '$count',
    YoniPorutham(:final bride, :final groom, :final hostile) =>
      '${bride.fullKey} ${groom.fullKey} ${flag(hostile)}',
    RasiPorutham(:final apart) => '$apart',
    RasyadhipathiPorutham(
      :final bride,
      :final groom,
      :final brideCallsFriend,
      :final groomCallsFriend,
    ) =>
      '${bride.fullKey} ${groom.fullKey} ${flag(brideCallsFriend)} '
          '${flag(groomCallsFriend)}',
    VasyamPorutham(:final brideToGroom, :final groomToBride) =>
      '${flag(brideToGroom)} ${flag(groomToBride)}',
    RajjuPorutham(:final bride, :final groom) => '${bride.key} ${groom.key}',
    VedhaiPorutham(:final pierced) => flag(pierced),
  };
}

/// A koota's reading as every runner prints it: its fields in serde's
/// order, a member by its full key, a flag as 0 or 1 and no dosha as
/// `NONE`.
String readingText(KootaReading reading) {
  return switch (reading) {
    VarnaKoota(:final bride, :final groom) =>
      '${bride.fullKey} ${groom.fullKey}',
    VashyaKoota(:final relation) => relation.key,
    TaraKoota(:final brideToGroom, :final groomToBride) =>
      '$brideToGroom $groomToBride',
    YoniKoota(:final bride, :final groom, :final relation) =>
      '${bride.fullKey} ${groom.fullKey} ${relation.key}',
    MaitriKoota(:final bride, :final groom, :final relation, :final lifted) =>
      '${bride.fullKey} ${groom.fullKey} ${relation.key} ${flag(lifted)}',
    GanaKoota(:final bride, :final groom, :final dosha, :final lifted) =>
      '${bride.fullKey} ${groom.fullKey} ${flag(dosha)} ${flag(lifted)}',
    BhakootKoota(
      :final apart,
      :final dosha,
      :final exceptions,
      :final lifted,
    ) =>
      [
        '$apart',
        dosha?.key ?? 'NONE',
        flag(exceptions.oneLord),
        flag(exceptions.lordsFriends),
        flag(exceptions.navamshaLordsFriends),
        flag(exceptions.taraPure),
        flag(exceptions.vashya),
        flag(lifted),
      ].join(' '),
    NadiKoota(:final bride, :final groom, :final dosha, :final lifted) =>
      '${bride.fullKey} ${groom.fullKey} ${flag(dosha)} ${flag(lifted)}',
  };
}

String number(num value) {
  if (value is int) return value.toString();
  final double d = value.toDouble();
  return d == d.truncateToDouble() && d.abs() < 1e15
      ? d.toInt().toString()
      : d.toStringAsFixed(9);
}

/// [number], or `-` for a value that is absent.
String numberOrDash(double? value) => value == null ? '-' : number(value);

/// FNV-1a over UTF-8 bytes, so a JSON section can be compared without a
/// parser.
String fnv(String text) {
  var hash = 0x811c9dc5;
  for (final byte in utf8.encode(text)) {
    hash = ((hash ^ byte) * 0x01000193) & 0xffffffff;
  }
  return hash.toRadixString(16).padLeft(8, '0');
}

void put(String key, Object? value) {
  report[key] = switch (value) {
    num n => number(n),
    bool b => b.toString(),
    _ => '$value',
  };
}

/// A pair as every runner writes it, the degrees rounded alike.
String pairSaid(TajikaBetween p) =>
    '${p.faster.fullKey}>${p.slower.fullKey}:${p.drishti.key}:'
    '${p.yoga?.key ?? '-'}:${p.apartDeg.toStringAsFixed(6)}';

String clausesSaid(List<Affliction> clauses) =>
    clauses.isEmpty ? 'none' : clauses.map((c) => c.key).join('+');

/// A yoga that held, and what made it; `-` wherever there is none.
String heldSaid(HeldYearYoga h) => [
  h.yoga.key,
  h.through?.fullKey ?? '-',
  h.entering?.fullKey ?? '-',
  h.between == null ? '-' : 'pair',
  h.legs?.map(pairSaid).join('/') ?? '-',
  if (h.afflictions case final a?)
    '${clausesSaid(a.lagnesha)}/${clausesSaid(a.karyesha)}'
  else
    '-',
].join(':');

/// One matter's Tajika yogas, each row under [at].
void putMatter(String at, TajikaMatter m) {
  put(
    at,
    '${m.sign.fullKey} ${m.lagnesha.fullKey}>${m.karyesha.fullKey} ${m.sameLord}',
  );
  put('$at-pair', m.between == null ? '-' : pairSaid(m.between!));
  put('$at-unanswered', m.unanswered.map((y) => y.key).join(','));
  put('$at-held', m.held.map(heldSaid).join(' '));
}

/// A chart's Sarvatobhadra chakra, an instant's rows under [at].
void putSarvatobhadra(String at, List<Sarvatobhadra> readings) {
  String keys(Iterable<Graha> grahas) => joined(grahas.map((g) => g.fullKey));
  for (final (k, one) in readings.indexed) {
    final key = '$at-$k';
    final n = one.native;
    put(
      key,
      '${one.maleficPoints} ${n.nakshatra.fullKey} ${n.rashi.fullKey} '
      '${n.tithi.fullKey} ${n.vara.fullKey} '
      '${joined(one.points.map((p) => '${p.point.key}:${keys(p.malefics)}/${keys(p.benefics)}'))}',
    );
    for (final v in one.grahas) {
      final star =
          v.place.star.abhijit ? 'ABHIJIT' : v.place.star.nakshatra!.fullKey;
      put(
        '$key-${v.graha.fullKey}',
        '$star:${v.place.pada} ${v.motion.key} ${v.nature.key} '
            '${joined(v.lines.map((l) => l.key))} ${keys(v.joinedBy)} '
            '${v.cells.length} ${joined(v.points.map((p) => p.point.key))}',
      );
    }
  }
}

/// A chart's Lal Kitab, each row under [at].
void putLalKitab(String at, LalKitab lk) {
  String keys(Iterable<Graha> grahas) => joined(grahas.map((g) => g.fullKey));
  String piped(Iterable<Graha> grahas) =>
      grahas.map((g) => g.fullKey).join('|');
  final reading = lk.reading;
  final flags = reading.flags;
  final year = lk.year!;
  put(
    at,
    '${lk.cycle.planet.fullKey}:${lk.cycle.year} '
    '${year.year}:${year.ruler.fullKey} ${keys(year.thirds)} '
    '${flags.ratandha} ${flags.nabalig} ${keys(flags.dharmi)} '
    '${joined(flags.sathi.map(piped))}',
  );
  for (final p in reading.planets) {
    put(
      '$at-planet-${p.graha.fullKey}',
      '${p.house} ${joined(p.dignities.map((d) => d.key))} '
          '${joined(p.owners.map((o) => '${o.owner.fullKey}:${o.regard.key}'))} '
          '${p.awake} ${p.kayam} '
          '${joined(p.casts.map((c) => '${c.to}:${c.strength.key}:${piped(c.onto)}'))}',
    );
  }
  for (final h in reading.houses) {
    put(
      '$at-house-${h.house}',
      '${keys(h.occupants)} '
          '${joined(h.lookedAtBy.map((l) => '${l.from}:${l.strength.key}'))} '
          '${h.awake} ${h.waker.fullKey}',
    );
  }
  put(
    '$at-debts',
    '${joined(reading.masnui.map((m) => '${piped(m.pair)}:${m.house}:${m.countsAs.key}'))} '
        '${joined(reading.rinas.map((r) => '${r.rin.key}:${r.of.fullKey}:${r.seated.map((s) => '${s.enemy.fullKey}@${s.house}').join('|')}'))} '
        '${joined(reading.pitri.map((p) => '${p.ninth.fullKey}:${p.mercury}'))}',
  );
  put(
    '$at-periods',
    joined(lk.periods.map((p) => '${p.planet.fullKey}:${p.from}-${p.to}')),
  );
  put(
    '$at-annual',
    joined(year.annual!.planets.map((p) => '${p.graha.fullKey}:${p.house}')),
  );
}

/// A chart's remedies, each row under [at].
void putRemedies(String at, Remedies rm) {
  String keys(Iterable<Graha> grahas) => joined(grahas.map((g) => g.fullKey));
  final fn = rm.functional;
  put(
    at,
    '${rm.rules.functional.scheme.key} ${rm.rules.shanti.rik.key} '
    '${rm.rules.devata.sunWithKetu.key} ${fn.lagna.fullKey} '
    '${keys(fn.yogakarakas)} ${keys(fn.marakas)} '
    '${fn.badhaka.house}:${fn.badhaka.lord.fullKey}',
  );
  for (final row in fn.rows) {
    put(
      '$at-nature-${row.graha.fullKey}',
      '${joined(row.houses.map((h) => '$h'))} '
          '${joined(row.clauses.map((c) => '${c.kind.key}:${c.house}'))} '
          '${row.nature.key}',
    );
  }
  for (final one in rm.subjects.subjects) {
    put(
      '$at-subject-${one.graha.fullKey}',
      joined(one.reasons.map((r) => r.key)),
    );
  }
  final running = rm.subjects.antardasha;
  if (running != null) {
    final ds = running.shanti;
    put(
      '$at-antardasha',
      '${ds.mahadasha.fullKey} ${ds.antardasha.fullKey} ${ds.chapter} '
          '${ds.verses} ${ds.page} ${joined(ds.conditions.map((c) => c.key))} '
          '${joined(ds.remedies.map((r) => r.key))} '
          '${joined(running.holds.map((h) => h?.toString() ?? '-'))}',
    );
  }
  for (final sh in rm.shantis) {
    put(
      '$at-shanti-${sh.graha.fullKey}',
      '${sh.image.key} ${sh.japaThousands} ${sh.samidh.key} ${sh.food.key} '
          '${sh.dakshina.key} ${sh.gem.key} ${sh.substance?.key ?? '-'} '
          '${sh.direction?.fullKey ?? '-'} ${sh.mandala.key} ${sh.rik}',
    );
  }
  final dv = rm.ishtaDevata;
  put('$at-devata', '${dv.atmakaraka.fullKey} ${dv.karakamsha.fullKey}');
  for (final (name, one) in [
    ('rasi', dv.inRasi),
    ('navamsha', dv.inNavamsha),
  ]) {
    put(
      '$at-devata-$name',
      '${one.rules.sunWithKetu.key} ${one.sign.fullKey} '
          '${devotionsSaid(one.devotions)} ${keys(one.minor)}',
    );
  }
  final am = dv.amatya;
  put('$at-amatya', '${am.graha.fullKey} ${am.amsha.fullKey}');
  for (final (name, one) in [
    ('rasi', am.inRasi),
    ('navamsha', am.inNavamsha),
  ]) {
    put(
      '$at-amatya-$name',
      '${one.twelfth.sign.fullKey} ${devotionsSaid(one.twelfth.devotions)} '
          '${keys(one.twelfth.minor)} ${one.sign.fullKey} ${one.house} '
          '${devotionsSaid(one.joined)}',
    );
  }
}

/// The rectification every runner asks of each chart.
const rectificationAsked = RectificationRequest(
  purify: PurifyRequest(minutes: 20),
  conception: ConceptionRules(),
  circumstance: CircumstanceRequest(facts: BirthFacts(fatherPresent: false)),
  baseline: BaselineRectificationRequest(
    uncertaintyMinutes: 30,
    sex: Sex.male,
    events: [
      LifeEvent(kind: LifeEventKind.marriage, on: 2469000.5),
      LifeEvent(kind: LifeEventKind.accident, on: 2471000.5, heldOut: true),
    ],
  ),
  svarodaya: SvarodayaRequest(minutes: 20),
  sensitivity: SensitivityRequest(
    minutes: 20,
    dasha: SensitivityDasha(at: 2469000.5),
  ),
);

/// A purifier's verdict and each clause it judged, colon-joined.
String verdictSaid(PurifierVerdict verdict) {
  final clauses = joined(
    verdict.clauses.map(
      (c) =>
          '${c.purifier.key}:${c.reference.key}:${c.sign.fullKey}:'
          '${c.lagna.fullKey}:${c.house}:${c.held}:${c.counted}',
    ),
  );
  return '${verdict.pure} $clauses';
}

/// One stage note as every runner spells it: its kind, then its fields in
/// declaration order, colon-joined.
String noteSaid(StageNote note) => [
  note.kind,
  ...switch (note) {
    TattvaSexNote n => [
      n.sex.key,
      number(n.admittedMinutes),
      '${n.penalised}',
      '${n.of}',
    ],
    ReportedTimeNote n => [n.accuracy.key, number(n.uncertaintyMinutes)],
    EventFitNote n => [
      '${n.event}',
      n.id ?? '-',
      n.eventKind.key,
      joined(n.lords.map((g) => g.fullKey)),
      number(n.contribution),
    ],
  },
].join(':');

/// A chart read as a birth time to rectify, each row under [at]: the
/// purifier's runs and the clauses each held, the conception's answers,
/// the circumstances and their weights, and the baseline's interval,
/// stages and best candidate.
void putRectification(String at, Rectification rc) {
  String keys(Iterable<Graha> grahas) => joined(grahas.map((g) => g.fullKey));
  final pu = rc.purified!;
  put(
    '$at-purified',
    '${pu.grid.cells} ${number(pu.grid.stepDays)} ${pu.intervals.length} '
        '${pu.removed.length} ${joined(pu.edges.map(number))}',
  );
  for (final (k, run) in [...pu.intervals, ...pu.removed].indexed) {
    put(
      '$at-purified-$k',
      '${number(run.from)} ${number(run.to)} ${verdictSaid(run.verdict)}',
    );
  }
  final co = rc.conception!;
  final pp = co.pranapadaHouse;
  final ns = co.nisheka;
  final wr = ns.count.span.written;
  put(
    '$at-conception',
    '${number(co.birth)} ${pp.house} ${pp.auspicious} '
        '${number(ns.count.instant)} '
        '${wr.months}:${wr.days}:${wr.ghatis}:${wr.palas} '
        '${number(ns.lagnaDeg)} ${verdictSaid(ns.verdict)}',
  );
  final mo = co.moon;
  put(
    '$at-conception-moon',
    '${mo.predicted.dvadashamsha} ${mo.predicted.sign.fullKey} '
        '${mo.predicted.nakshatra?.fullKey ?? '-'} ${mo.moonSign.fullKey} '
        '${mo.moonNakshatra?.fullKey ?? '-'} ${mo.signAgrees} '
        '${mo.nakshatraAgrees ?? '-'} ${mo.rising.fullKey} '
        '${mo.predictedPart.key} ${mo.bornByDay} ${mo.partAgrees} '
        '${number(mo.risenFraction)} ${number(mo.elapsedFraction)} '
        '${number(pp.pranapadaDeg)}',
  );
  final ci = rc.circumstance!;
  final fa = ci.father;
  put(
    '$at-circumstance',
    '${fa.moonAspect.key} ${fa.unseen} ${fa.saturnRising} ${fa.marsSetting} '
        '${fa.moonHemmed} ${fa.away} ${fa.whereabouts?.key ?? '-'} '
        '${fa.sunHouse} ${ci.sky.lordRetrograde}',
  );
  final pr = ci.presentation;
  final lp = ci.lamp;
  final ad = ci.attending;
  put(
    '$at-circumstance-birth',
    '${pr.by.key} ${pr.rising.key} ${pr.lord.fullKey} ${pr.lordRetrograde} '
        '${pr.foretold.key} ${number(lp.oil)}:${lp.oilLevel.key} '
        '${number(lp.wick)}:${lp.wickLevel.key} ${keys(ad.between)} '
        '${keys(ad.visible)} ${ad.inside} ${ad.outside}',
  );
  put(
    '$at-circumstance-weights',
    joined(ci.weights.map((w) => '${w.indication.key}:${w.agrees}')),
  );
  final bl = rc.baseline!;
  final spans = joined(
    bl.intervals.map((iv) => '${number(iv.from)}:${number(iv.to)}'),
  );
  put(
    '$at-baseline',
    '${number(bl.window.from)} ${number(bl.window.to)} '
        '${number(bl.sunrise)} '
        '$spans '
        '${number(bl.intervalWidthMinutes)} ${number(bl.resolutionMinutes)} '
        '${number(bl.suggested)} ${number(bl.concentration)} '
        '${bl.candidates.length} ${bl.eventsUsed} ${bl.eventsHeldOut}',
  );
  for (final (k, stage) in bl.stages.indexed) {
    put(
      '$at-baseline-stage-$k',
      '${stage.stage.key} ${stage.applied} ${stage.flat} '
          '${number(stage.resolutionMinutes)} '
          '${joined(stage.notes.map(noteSaid))}',
    );
  }
  if (bl.candidates.isNotEmpty) {
    final best = bl.candidates.first;
    put(
      '$at-baseline-best',
      '${number(best.at)} ${number(best.probability)} '
          '${number(best.logPosterior)} ${best.lagna.fullKey} '
          '${best.lagnaNakshatra.fullKey}',
    );
  }
  for (final (k, held) in bl.holdOut.indexed) {
    put(
      '$at-baseline-held-$k',
      '${held.event} ${held.kind.key} ${number(held.scoreAtFit)} '
          '${number(held.baseline)} ${held.supported}',
    );
  }
  final sv = rc.svarodaya!;
  final sa = sv.at;
  put(
    '$at-svarodaya',
    '${number(sa.sunrise)} ${number(sa.nextSunrise)} ${sa.tithi.fullKey} '
        '${sa.sunriseNadi.key} '
        '${number(sa.junctions.$1)}:${number(sa.junctions.$2)} '
        '${sv.runs.length}',
  );
  put('$at-svarodaya-at', runSaid(sa.run));
  for (final (k, one) in sv.runs.indexed) {
    put('$at-svarodaya-$k', runSaid(one));
  }
  final se = rc.sensitivity!;
  String fact<T>(SensitivityFact<T> one, String Function(T) spell) {
    String side(SensitivityChange<T>? change) =>
        change == null
            ? '-'
            : '${number(change.at)}:${number(change.minutes)}:${spell(change.to)}';
    return '${spell(one.value)} ${side(one.earlier)} ${side(one.later)}';
  }

  String sign(Rashi rashi) => rashi.fullKey;
  String pada(SensitivityPada one) => '${one.nakshatra.fullKey}/${one.pada}';
  put(
    '$at-sensitivity',
    '${number(se.birth)} ${number(se.span.$1)} ${number(se.span.$2)} '
        '${number(se.precisionSeconds)} ${se.grid.cells} '
        '${number(se.grid.stepDays)}',
  );
  put('$at-sensitivity-lagna-sign', fact(se.lagnaSign, sign));
  put('$at-sensitivity-lagna-pada', fact(se.lagnaPada, pada));
  put('$at-sensitivity-moon-pada', fact(se.moonPada, pada));
  for (final one in se.vargas) {
    put('$at-sensitivity-${one.varga.fullKey}', fact(one.lagna, sign));
  }
  if (se.dasha case final dasha?) {
    put(
      '$at-sensitivity-dasha',
      '${number(dasha.at)} ${dasha.system.fullKey} '
          '${fact(dasha.lords, (List<Graha> lords) => joined(lords.map((g) => g.fullKey)))}',
    );
  }
  for (final cusp in se.cusps) {
    put('$at-sensitivity-cusp-${cusp.house}', fact(cusp.sign, sign));
  }
}

/// A Svarodaya run as every runner spells it.
String runSaid(SvarodayaRun run) =>
    '${number(run.from)} ${number(run.to)} ${run.nadi.key} ${run.turn} '
    '${run.tattva.key} ${run.sex.key}';

/// Devotions as `graha:deity|deity:verse:withKetu`, joined by commas.
String devotionsSaid(List<Devotion> devotions) => joined(
  devotions.map(
    (d) =>
        '${d.graha.fullKey}:${d.deities.map((x) => x.key).join('|')}:'
        '${d.verse}:${d.withKetu}',
  ),
);

String joined(Iterable<String> items) {
  final all = items.join(',');
  return all.isEmpty ? '-' : all;
}

/// The items joined by spaces, or `none`.
String listed(Iterable<String> items) {
  final joined = items.join(' ');
  return joined.isEmpty ? 'none' : joined;
}

/// Pairs in antiscion as every runner prints them, a chart's own or across
/// a synastry: their count, then each pair's planets, side, gap and orb.
void putAntiscionRows(String key, List<AntiscionRow> rows) {
  put('$key-count', '${rows.length}');
  for (final (n, row) in rows.indexed) {
    put(
      '$key-$n',
      '${row.first.fullKey} ${row.second.fullKey} ${row.contrary ? 1 : 0} '
          '${number(row.apartDeg)} ${number(row.orbDeg)}',
    );
  }
}

/// A festival answer's counts, hash, every observance and every Ekadashi
/// fast, as every runner prints them.
void putFestivals(String prefix, FestivalAnswer answer) {
  put(
    '$prefix-counts',
    '${answer.observances.length} ${answer.unjudged.length}',
  );
  put('$prefix-hash', answer.provenance.contentHash);
  for (final (k, observance) in answer.observances.indexed) {
    final decided = observance.decidedBy;
    final by = switch (decided.by) {
      'GUARD' => 'guard:${decided.index}',
      'AFTER' => 'after:${decided.rule}:${decided.days}',
      'EKADASHI' =>
        'ekadashi:${decided.pierced == true ? 'pierced' : 'pure'}:${decided.excess}',
      _ => 'otherwise',
    };
    final (earlier, later) = observance.extents;
    put(
      '$prefix-$k',
      [
        observance.rule,
        observance.month.fullKey,
        observance.adhika,
        '${observance.day.month}-${observance.day.day}',
        observance.case_,
        by,
        observance.choice,
        number(observance.tithi.from),
        number(earlier.held),
        number(later.held),
        observance.malamasa?.clause.key ?? '-',
      ].join(' '),
    );
  }
  for (final (k, fast) in answer.ekadashis.indexed) {
    put(
      '$prefix-ekadashi-$k',
      [
        fast.rule,
        fast.tithi.fullKey,
        fast.month.fullKey,
        fast.adhika,
        '${fast.day.month}-${fast.day.day}',
        fast.piercedAt ?? '-',
        fast.pierced,
        fast.excess,
        fast.choice,
        number(fast.tithis.$2.from),
        switch (fast.parana) {
          null => '-',
          final p =>
            '${p.day.month}-${p.day.day} ${p.tithi.fullKey} ${switch (p.kept) {
              null => '-',
              final kept => '${number(kept.span.from)} ${number(kept.span.to)} ${kept.fromBy} ${kept.toBy}',
            }}',
        },
      ].join(' '),
    );
  }
  for (final (k, kept) in answer.dated.indexed) {
    put(
      '$prefix-dated-$k',
      '${kept.rule} ${kept.day.month}-${kept.day.day} '
          '${kept.on.calendar.fullKey} ${kept.on.month}-${kept.on.day}',
    );
  }
  // What published sets did, printed only where they did it, so an answer
  // asked without sets prints as it did.
  for (final (k, observance) in answer.observances.indexed) {
    final p = observance.published;
    if (p == null) continue;
    final computed = switch (p.computed) {
      null => '-',
      final day => '${day.month}-${day.day}',
    };
    put(
      '$prefix-published-$k',
      '${observance.rule} ${p.status} ${p.set} ${p.version} $computed',
    );
  }
  for (final (k, added) in answer.added.indexed) {
    put(
      '$prefix-added-$k',
      '${added.key} ${added.day.month}-${added.day.day} ${added.published.set}',
    );
  }
  for (final (k, u) in answer.unplaced.indexed) {
    put(
      '$prefix-unplaced-$k',
      '${u.set} ${u.entry} ${u.rule} ${u.day.month}-${u.day.day}',
    );
  }
  for (final (k, a) in answer.applied.indexed) {
    put('$prefix-applied-$k', '${a.id} ${a.version} ${a.hash}');
  }
  // Each group's span, printed only where there are some.
  String on(CalendarDate day) => '${day.month}-${day.day}';
  for (final (k, span) in answer.groups.indexed) {
    put(
      '$prefix-group-$k',
      '${span.group} ${span.main} ${on(span.first)} ${on(span.last)}',
    );
    put(
      '$prefix-group-$k-members',
      span.members
          .map((m) => '${m.rule}:${m.day == null ? '-' : on(m.day!)}')
          .join(' '),
    );
    put(
      '$prefix-group-$k-days',
      span.days
          .map((d) => '${on(d.day)}:${d.gap ? '-' : d.members.join('+')}')
          .join(' '),
    );
  }
}

/// A muhurta answer's counts, hash and every window, as every runner
/// prints them.
void putMuhurta(String prefix, MuhurtaAnswer answer) {
  put(
    '$prefix-counts',
    [
      answer.windows.length,
      answer.closed.length,
      answer.daysJudged,
      answer.daysCut,
      answer.windowsBlackedOut,
      answer.ranking.key,
    ].join(' '),
  );
  put('$prefix-hash', answer.provenance.contentHash);
  for (final (k, window) in answer.windows.indexed) {
    put('$prefix-$k', '${number(window.at.from)} ${number(window.at.to)}');
    put(
      '$prefix-$k-clauses',
      window.clauses.map((c) => c.kind.clause).join(' '),
    );
    put('$prefix-$k-bars', listed(window.barredBy.map((bar) => bar.clause)));
    put(
      '$prefix-$k-placed',
      listed([
        for (final c in window.clauses)
          if (c.kind case UnwantedPlacementClause(:final house, :final by))
            '$house:${by.map((g) => g.fullKey).join(',')}',
      ]),
    );
    final score = window.score;
    put(
      '$prefix-$k-score',
      score == null
          ? 'none'
          : [
            score.value,
            score.cappedAt ?? 'none',
            listed(
              score.factors.map(
                (f) =>
                    '${f.dimension}:${f.weight}:${f.graha?.fullKey ?? 'none'}',
              ),
            ),
          ].join(' '),
    );
  }
  for (final (j, day) in answer.closed.indexed) {
    put(
      '$prefix-closed-$j',
      '${day.date.month}-${day.date.day} ${listed(day.by.map((kind) => kind.fullKey))}',
    );
  }
}

/// A local day's every field, under the same keys for a chart's day and
/// an almanac's, because the two layers hand back one record.
/// An Ashta Koota as every runner prints it, under [prefix].
void putAshta(String prefix, AshtaKoota matched) {
  put('$prefix-matching', number(matched.total));
  for (final row in matched.kootas) {
    put(
      '$prefix-matching-${row.reading.koota.fullKey}',
      '${number(row.points)} ${number(row.maxPoints)} '
          '${readingText(row.reading)}',
    );
  }
}

/// Ten considerations as every runner prints them, under [prefix].
void putPorutham(String prefix, Porutham ten) {
  final e = ten.exception;
  put(
    '$prefix-porutham',
    '${ten.agreeing} ${ten.chiefAgreeing} ${flag(e.oneLord)} '
        '${flag(e.lordsFriendly)} ${flag(e.opposite)}',
  );
  for (final row in ten.considerations) {
    put(
      '$prefix-porutham-${row.reading.koota.fullKey}',
      '${flag(row.agrees)} ${flag(row.lifted)} '
          '${poruthamText(row.reading)}',
    );
  }
}

/// A child named by the cakra, as every runner asks it: Makara's
/// syllables, three names read under CASUAL and checked against Ardra's
/// third pada, a Krittika birth's names, and a book loaded and suggested
/// from, with one refusal.
void putNaming(Context ctx) {
  String star(Nakshatra? member) => member?.fullKey ?? 'NONE';
  String rows(NameClauses clauses) => [
    for (final row in clauses.rows)
      '${row.clause.key}:${flag(row.holds)}:${row.source.key}',
  ].join(',');
  for (final (i, one)
      in ctx.naming
          .syllables(const SyllablesOfRashi(rashi: Rashi.capricorn))
          .indexed) {
    final initials = [
      for (final initial in one.initials)
        '${initial.devanagari}:${initial.by.key}',
    ].join(',');
    put(
      'naming-syllables-$i',
      '${one.cell} ${star(one.nakshatra)} ${one.pada ?? 'NONE'} '
          '${one.rashi.fullKey} ${one.devanagari} ${one.iast} '
          '${one.varga.key} $initials',
    );
  }
  final read = ctx.naming.read([
    'राम',
    'Shiva',
    'ऐश्वर्य',
  ], const NamingRules(name: NameRules(latin: LatinName.casual)));
  for (final (i, one) in read.indexed) {
    final reading = one.reading;
    if (reading == null) {
      put('naming-read-$i', 'refused ${one.refused?.field}');
      continue;
    }
    put(
      'naming-read-$i',
      '${flag(reading.ambiguous)} ${reading.readings.length}',
    );
    for (final (j, spelled) in reading.readings.indexed) {
      final s = spelled.syllable;
      put(
        'naming-read-$i-$j',
        '${spelled.spelled} ${s.cell} ${star(s.nakshatra)} ${s.quarter} '
            '${s.varga.key} ${spelled.rashi.fullKey} '
            '${spelled.clauses.syllables} ${spelled.clauses.counted.key} '
            '${rows(spelled.clauses)}',
      );
    }
  }
  const ardra = Birth(nakshatra: Nakshatra.ardra, pada: 3);
  for (final (i, one)
      in ctx.naming.check(['चूडामणि', 'गणेश', 'ऐश्वर्य'], ardra).indexed) {
    final c = one.check;
    put(
      'naming-check-$i',
      c == null
          ? 'refused ${one.refused?.field}'
          : '${c.read.cell} ${c.prescribed.cell} ${flag(c.sameStar)} '
              '${flag(c.samePada)} ${flag(c.bySubstitute)} '
              '${c.clauses.syllables}',
    );
  }
  final names = ctx.naming.of(
    const Birth(nakshatra: Nakshatra.krittika, pada: 1),
  );
  put(
    'naming-of',
    '${names.syllable.cell} ${names.syllable.devanagari} '
        '${names.deity.fullKey}',
  );
  final loaded = ctx.naming.load(
    const Book(
      names: [
        BookName(devanagari: 'गणेश', sex: Sex.male),
        BookName(devanagari: 'गीता', sex: Sex.female),
        BookName(devanagari: 'गोपाल'),
        BookName(devanagari: 'औषधि'),
      ],
    ),
  );
  final refused = [
    for (final one in loaded.refused) '${one.index}:${one.error.field}',
  ].join(',');
  put('naming-load', '${loaded.book} ${loaded.names} $refused');
  final found = ctx.naming.suggest(
    loaded.book,
    ardra,
    const SuggestFilter(),
    const NamingRules(finalA: FinalA.silent),
  );
  put(
    'naming-suggest-prescribed',
    '${found.prescribed.cell} ${found.prescribed.devanagari}',
  );
  for (final (k, one) in found.names.indexed) {
    put(
      'naming-suggest-$k',
      '${one.index} ${one.by.key} ${flag(one.samePada)} '
          '${one.reading.spelled} ${one.reading.clauses.syllables}',
    );
  }
  try {
    ctx.naming.of(const Birth(nakshatra: Nakshatra.krittika, pada: 5));
    put('naming-refusal', 'none');
  } on TeistroException catch (error) {
    put('naming-refusal', '${error.status.key} ${error.field}');
  }
}

/// Two pairs of names, as every runner asks them: a Devanagari pair whose
/// groom's syllable is Abhijit's, placed in Shravana, and an IAST pair.
void putNaam(Context ctx) {
  const pairs = [
    (
      'प्रिया',
      'ज़ोया',
      NaamRules(
        name: NameRules(abhijit: AbhijitPada.shravana),
        koota: KootaRules(nadiDosha: NadiDosha.middleOnly),
      ),
    ),
    (
      'kṛṣṇā',
      'śyāma',
      NaamRules(
        name: NameRules(latin: LatinName.iast),
        porutham: PoruthamRules(deerghaBeyond: DeerghaBeyond.seventh),
      ),
    ),
  ];
  for (final (n, (bride, groom, rules)) in pairs.indexed) {
    final read = ctx.matching.naam(bride, groom, rules);
    for (final (who, name) in [('bride', read.bride), ('groom', read.groom)]) {
      put(
        'naam-$n-$who',
        '${name.cell} ${name.nakshatra?.fullKey ?? 'NONE'} ${name.quarter} '
            '${name.varga.key}',
      );
    }
    final varga = read.varga;
    put(
      'naam-$n-varga',
      '${varga.bride.key} ${varga.groom.key} ${varga.relation.key}',
    );
    putAshta('naam-$n', read.ashta);
    putPorutham('naam-$n', read.porutham);
  }
}

/// Two numerology requests, as every runner asks them: Balliett's own
/// example under the sources' readings, and her John Wanamaker under every
/// baseline reading.
void putNumerology(Context ctx) {
  String steps(Reduction reduction) => reduction.steps.join('/');
  final asked = [
    ('Henry Elder', const BirthDate(1872, 1, 17), const NumerologyRules()),
    (
      'John Wanamaker',
      const BirthDate(1838, 7, 11),
      const NumerologyRules.baseline(),
    ),
  ];
  for (final (n, (name, born, rules)) in asked.indexed) {
    final read = ctx.numerology.profile(name, born, rules);
    for (final (system, named) in [
      ('pythagorean', read.pythagoreanName),
      ('chaldean', read.chaldeanName),
    ]) {
      put(
        'numerology-$n-$system',
        '${named.total} ${named.compound ?? 'NONE'} ${steps(named.reduction)}',
      );
      for (final (at, word) in named.words.indexed) {
        final letters = word.letters
            .map((letter) => '${letter.letter}${letter.value}')
            .join(',');
        put(
          'numerology-$n-$system-word-$at',
          '${word.text} $letters ${word.total} ${steps(word.reduction)}',
        );
      }
    }
    final birth = read.pythagoreanBirth;
    final sum = birth.sum;
    put(
      'numerology-$n-birth',
      '${steps(birth.month)} ${steps(birth.day)} ${steps(birth.year)} '
          '${sum == null ? 'NONE' : steps(sum)} '
          '${birth.apart.isEmpty ? '-' : birth.apart.join(',')}',
    );
    put(
      'numerology-$n-chaldean-birth',
      '${steps(read.chaldeanBirth.birth)} ${steps(read.chaldeanBirth.year)}',
    );
    final own = read.baseline;
    put(
      'numerology-$n-baseline',
      own == null
          ? 'NONE'
          : '${steps(own.soul)} ${steps(own.personality)} '
              '${steps(own.chaldeanDestiny)}',
    );
  }
}

/// One plan as the report prints it under [at]: its count, then each item
/// as its key and what [sdk]'s locale engine says for it.
void putPlan(Context sdk, String at, List<Map<String, Object?>> items) {
  put('$at-count', items.length);
  for (final (n, item) in items.indexed) {
    final key = item['key']! as String;
    final params = item['params']! as Map<String, Object?>;
    put('$at-$n', '$key: ${sdk.intl.render(key, params).text}');
  }
}

void putDay(String prefix, LocalDay day) {
  put('$prefix-vara', day.vara.fullKey);
  put('$prefix-sunrise', day.sunrise);
  put('$prefix-sunset', day.sunset);
  put('$prefix-next-sunrise', day.nextSunrise);
  put('$prefix-date', '${day.date.year}-${day.date.month}-${day.date.day}');
  put('$prefix-calendar', day.date.calendar.fullKey);
  put('$prefix-era', day.date.era?.fullKey ?? 'none');
  put('$prefix-era-year', day.date.eraYear);
  put('$prefix-resolution', day.date.resolution.key);
  final polar = day.polar;
  put(
    '$prefix-polar',
    polar == null ? 'none' : '${polar.kind.key}/${polar.policy.key}',
  );
  final air = day.air;
  put(
    '$prefix-convention',
    air != null
        ? '${day.convention?.key} ${number(air.pressureHpa)} hPa ${number(air.temperatureC)} C'
        : day.convention?.key ?? 'custom ${number(day.customAltitudeDeg ?? 0)}',
  );
}

/// The almanac's rites and the Tibetan year, as every runner asks them: a
/// sankalpa, a period of impurity and the first year after a death at
/// Kathmandu, the reasons a published day differs at Pokhara with
/// Kathmandu beside it, the signed pack the bindings' tests pin
/// (`crates/sdk/tests/signed_pack.rs`), and 2026's Tibetan names. Each
/// answer's content hash proves the same request reached the same answer,
/// and a line of its fields proves this binding read it.
void putRites(Context geo) {
  String ymd(CalendarDate day) => '${day.year}-${day.month}-${day.day}';
  final kathmandu = Observer(
    latitudeDeg: Latitude(27.7172),
    longitudeDeg: Longitude(85.324),
    altitudeM: Altitude(1400),
  );
  final mourning = Observer(
    latitudeDeg: Latitude(27.7172),
    longitudeDeg: Longitude(85.324),
    altitudeM: Altitude(1337),
  );

  final digest = geo.almanac.digest(
    from: Calendar.gregorian.date(2025, 10, 1),
    days: 7,
    place: kathmandu,
    utcOffsetSeconds: 20700,
    festivals: const FestivalRequest(rules: FestivalPack.nepal),
  );
  put('rites-digest-seal', decodeDigest(digest).seal);
  final sankalpa = geo.almanac.sankalpa(
    at: 2461055.59375,
    place: kathmandu,
    utcOffsetSeconds: 20700,
    ayana: AyanaReckoning.tropical,
  );
  put('rites-sankalpa-hash', sankalpa.provenance.contentHash);
  // The same request by name: its brief keeps the answer key. A mask is
  // each binding's own test, since the wasm module carries no schema to
  // check one against.
  final asked = Records.almanacSankalpa(
    const SankalpaRequest(
      at: 2461055.59375,
      latitudeDeg: 27.7172,
      longitudeDeg: 85.324,
      altitudeM: 1400,
      utcOffsetSeconds: 20700,
      ayana: AyanaReckoning.tropical,
    ),
  );
  final brief =
      geo.record(asked, detail: Detail.brief)! as Map<String, Object?>;
  put(
    'rites-record-brief-key',
    (brief['provenance']! as Map<String, Object?>)['answer_key'],
  );

  final recited = sankalpa.value;
  put(
    'rites-sankalpa',
    '${ymd(recited.date)} ${recited.vara.fullKey} ${recited.paksha.fullKey} '
        '${recited.tithi.fullKey} ${recited.nakshatra.fullKey}',
  );
  // The same rite asked on Kathmandu's zone in 1985 and in 2026: each
  // instant read at the offset the zone had then.
  put(
    'requests-in-zone',
    [
      for (final at in const <double>[2446217.770833, 2461055.59375])
        geo.almanac
            .sankalpa(
              at: at,
              place: kathmandu,
              zone: ianaZone('Asia/Kathmandu'),
            )
            .provenance
            .time
            .clock!
            .offset,
    ].join(' '),
  );

  final ashauch = geo.almanac.ashauch(
    request: const AshauchRequest(
      key: 'grandfather',
      relation: AshauchRelation.sapinda,
      event: AshauchDeath(at: 2461051.677083),
    ),
    place: mourning,
    utcOffsetSeconds: 20700,
  );
  put('rites-ashauch-hash', ashauch.provenance.contentHash);
  final period = ashauch.value;
  put(
    'rites-ashauch',
    '${number(period.start)} ${number(period.end)} ${period.days ?? 'none'}',
  );

  final year = geo.almanac.firstYear(
    request: const FirstYearRequest(
      key: 'grandfather',
      at: 2461051.677083,
      firstAbdika: FirstAbdika.eleventhDay,
      firstYearAdhika: FirstYearAdhika.nija,
    ),
    place: mourning,
    utcOffsetSeconds: 20700,
  );
  put('rites-first-year-hash', year.provenance.contentHash);
  final schedule = year.value;
  put(
    'rites-first-year',
    '${ymd(schedule.dayOne)} ${ymd(schedule.eleventhDay)} '
        '${ymd(schedule.sapindana)} ${schedule.rites.length}',
  );

  // No second sky: the places and the shipped packs are the changes tried.
  final reasons = geo.almanac.publishedReasons(
    from: Calendar.gregorian.date(2026, 10, 10),
    to: Calendar.gregorian.date(2026, 10, 12),
    place: Observer(
      latitudeDeg: Latitude(28.2096),
      longitudeDeg: Longitude(83.9856),
      altitudeM: Altitude(827),
    ),
    utcOffsetSeconds: 20700,
    festivals: const FestivalRequest(
      rules: FestivalPack.nepal,
      published: [
        {
          'format': 'teistro.published/1',
          'publisher': 'a patro printed in Nepal',
          'id': 'np-2083',
          'version': 3,
          'entries': [
            {
              'action': 'SET',
              'rule': 'NAVARATRA_ARAMBHA',
              'day': {
                'calendar': 'GREGORIAN',
                'year': 2026,
                'month': 10,
                'day': 11,
              },
              'source': 'p. 41',
            },
          ],
        },
      ],
    ),
    places: [
      ReckonedPlace(
        name: 'Kathmandu',
        place: kathmandu,
        utcOffsetSeconds: 20700,
      ),
    ],
  );
  put('rites-published-reasons-hash', reasons.provenance.contentHash);
  put('rites-published-reasons', reasons.reasons.length);

  // The pinned vector: the pack's exact bytes, its signature and the key.
  final pack = Uint8List.fromList(
    utf8.encode(
      '{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2083","version":3,'
      '"entries":[{"action":"SET","rule":"GHATASTHAPANA","day":{"calendar":"GREGORIAN","year":2026,'
      '"month":10,"day":11},"source":"p. 41"}]}',
    ),
  );
  Uint8List hex(String text) => Uint8List.fromList([
    for (var at = 0; at < text.length; at += 2)
      int.parse(text.substring(at, at + 2), radix: 16),
  ]);
  final set = geo.almanac.publishedFromSigned(
    pack,
    hex(
      'cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e213'
      '32fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e',
    ),
    hex('ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c'),
    atLeast: 3,
  );
  put(
    'rites-published-signed',
    '${set['id']} ${set['version']} ${(set['entries']! as List).length} '
        '${set['publisher']}',
  );

  final tibetan = geo.calendar.tibetanYear(2026);
  put(
    'calendar-tibetan-year',
    [
      tibetan.year,
      tibetan.rabjung,
      tibetan.yearInRabjung,
      tibetan.samvatsara.fullKey,
      tibetan.element.fullKey,
      tibetan.gender.fullKey,
      tibetan.animal.fullKey,
    ].join(' '),
  );
}

/// A chart's Black Moon Lilith as the report prints it, or `none`.
String lilithLine(LilithPosition? lilith) =>
    lilith == null
        ? 'none'
        : '${lilith.apogee.key} ${number(lilith.longitudeDeg)} '
            '${number(lilith.latitudeDeg)} ${number(lilith.distanceAu)} '
            '${number(lilith.speedDegPerDay)} ${lilith.house.bhava} '
            '${lilith.placement.bhava}';

void main() {
  final teistro = Teistro.open();

  // ── The library itself ───────────────────────────────────────────────
  put('abi', teistro.abi);
  put('sdk', teistro.version);
  put('catalogue-version', teistro.catalogue);
  put('default-profile', teistro.defaultProfileId);
  put('build-sdk', teistro.build.sdk);
  put('build-abi', teistro.build.abi);
  put('build-catalogue', teistro.build.catalogue);
  put('build-commit', teistro.build.commit);
  put('build-dirty', teistro.build.dirty);
  put('build-target', teistro.build.target);

  // ── A context ────────────────────────────────────────────────────────
  final ctx = teistro.context(
    profile: 'nepali-drik',
    locale: 'ne-Deva-NP',
    testProvider: true,
  );
  put('profile', ctx.profile);
  put('locale', ctx.intl.locale);
  put('settings-hash', ctx.settingsHash);
  put('settings-fnv', fnv(ctx.settingsJson));
  putNaam(ctx);
  putNaming(ctx);
  putNumerology(ctx);

  // ── The calendars ────────────────────────────────────────────────────
  final date = Calendar.gregorian.date(2015, 4, 14);
  final bs = ctx.calendar.convert(date, Calendar.bikramSambat);
  put('bs-year', bs.year);
  put('bs-month', bs.month);
  put('bs-day', bs.day);
  put('bs-era', bs.era?.fullKey);
  put('bs-era-year', bs.eraYear);
  put('bs-resolution', bs.resolution.key);
  final fixed = ctx.calendar.fixedOf(date);
  put('fixed', fixed);
  put('weekday', ctx.calendar.weekdayOf(date));
  put('month-length', ctx.calendar.monthLength(Calendar.gregorian, 2024, 2));
  put('is-leap', ctx.calendar.isLeap(Calendar.gregorian, 2024));
  final jestha = Calendar.bikramSambat.date(2050, 2, 32);
  final added = ctx.calendar.add(jestha, years: 32);
  put('bs-add', '${added.year}-${added.month}-${added.day}');
  final age = ctx.calendar.between(jestha, added);
  put('bs-between', '${age.years} ${age.months} ${age.days}');
  // The Kirat Yele Sambat (SR-96): Magh 1, 2082 BS opened 5086 and the day
  // before closed 5085.
  CalendarDate yele(int year, int month, int day) => ctx.calendar.inEra(
    ctx.calendar.convert(
      Calendar.gregorian.date(year, month, day),
      Calendar.bikramSambat,
    ),
    Era.kiratYele,
  );
  final magh = yele(2026, 1, 15);
  put(
    'bs-kirat-yele',
    '${magh.era?.fullKey} ${magh.eraYear} ${yele(2026, 1, 14).eraYear}',
  );
  final pack = ctx.almanac.festivalPack('INDIA_CENTRAL');
  final packRows = pack['rules']! as List<Object?>;
  put(
    'india-pack',
    '${packRows.length} ${(packRows.first! as Map<String, Object?>)['key']}',
  );
  put('jd-of-fixed', teistro.julianDayOfFixed(fixed));
  final back = teistro.fixedOfJulianDay(2457126.75);
  put('fixed-of-jd', back.value);
  put('fraction-of-jd', back.fraction);

  // ── Time ─────────────────────────────────────────────────────────────
  final civil = Calendar.gregorian.date(1986, 1, 1).at(hour: 0, minute: 20);
  final zone = ianaZone('Asia/Kathmandu');
  final resolved = ctx.time.resolve(civil, zone);
  put('resolve-jd', resolved.instantJdUtc);
  put('resolve-offset', resolved.offsetSeconds);
  put('resolve-era', resolved.era.key);
  put('resolve-source', resolved.source.key);
  put('resolve-time-known', resolved.timeKnown);
  put('resolve-tzdb', resolved.tzdbVersion);
  put('resolve-warnings', resolved.warnings.length);
  final civilBack = ctx.time.civilOf(
    resolved.instantJdUtc,
    zone,
    Calendar.gregorian,
  );
  put('civil-year', civilBack.civil.date.year);
  put('civil-minute', civilBack.civil.time.minute);
  put('civil-offset', civilBack.resolution.offsetSeconds);
  final tt = ctx.time.convert(2451544.5, Scale.utc, Scale.tt);
  put('tt-jd', tt.jd);
  put('tt-delta-t', tt.deltaTSeconds);
  put('tt-delta-t-source', tt.deltaTSource.key);
  put('tt-delta-t-model', tt.deltaTModel);
  final delta = ctx.time.deltaT(2451544.5);
  put('delta-t-seconds', delta.seconds);
  put('delta-t-source', delta.source.key);

  // ── Keys ─────────────────────────────────────────────────────────────
  final id = ctx.keys.id('graha.SUN');
  put('key-id', id);
  put('key-name', ctx.keys.name(id));
  try {
    ctx.keys.id('graha.SUNN');
    put('refusal', 'none');
  } on TeistroException catch (error) {
    put('refusal-status', error.status.key);
    put('refusal-detail', error.detail);
    put('refusal-hint-names-sun', error.hint?.contains('SUN'));
  }

  // ── The locale engine ────────────────────────────────────────────────
  final rendered = ctx.intl.render('sdk.reason.grahaInBhava', {
    'graha': {r'$entity': 'graha.JUPITER'},
    'bhava': 7,
  });
  put('render-fnv', fnv(rendered.text));
  put('render-length', rendered.text.runes.length);
  put('render-resolved-from', rendered.resolvedFrom);
  put('render-fallback', rendered.fallback);
  // A rendered message's parts, which is what a rich renderer walks.
  // `sdk.reason.lordship` is one of the two shipped messages carrying
  // `{#b}`; the plain one beside it holds every binding to the rule that
  // no markup means the one text part, made rather than carried.
  String partShape(List<MessagePart> parts) => parts
      .map(
        (part) =>
            part.isText
                ? 'text:${part.value}'
                : '${part.kind}:${part.name}('
                    '${(part.options.entries.toList()..sort((a, b) => a.key.compareTo(b.key))).map((o) => '${o.key}=${o.value}').join(',')})',
      )
      .join('|');
  final rich = ctx.intl.render('sdk.reason.lordship', {
    'graha': {r'$entity': 'graha.JUPITER'},
    'bhava': 5,
  });
  put('render-rich-parts', partShape(rich.partList));
  put('render-plain-parts', partShape(rendered.partList));
  put('has-message', ctx.intl.has('sdk.reason.grahaInBhava'));
  put('has-missing-message', ctx.intl.has('sdk.nope.missing'));
  put('transliterated', ctx.intl.transliterate('सूर्य बृहस्पति'));
  put('entity-sun-name', ctx.intl.entity('graha.SUN').name);
  put('entity-sun-iast', ctx.intl.entity('graha.SUN').iast);
  put('entity-sun-glyph', ctx.intl.entity('graha.SUN').glyph);
  put('entity-sun-gender', ctx.intl.entity('graha.SUN').gender?.key);
  put(
    'message-graha-in-bhava',
    ctx.intl.messages.sdk.reason.grahaInBhava(
      graha: intl.GrahaKey.jupiter,
      bhava: 7,
    ),
  );
  put(
    'message-bs-date',
    ctx.intl.messages.sdk.calendar.bikramSambat.date.long(
      day: 1,
      monthName: 'बैशाख',
      year: 2072,
    ),
  );

  // ── Positions ────────────────────────────────────────────────────────
  final frame = teistro.canonicalFrame;
  put('frame-centre', frame.centre.key);
  put('frame-coordinates', frame.coordinates.key);
  put('frame-bits', teistro.packFrame(frame));
  put(
    'frame-round-trip',
    teistro.unpackFrame(teistro.packFrame(frame)).centre == frame.centre,
  );
  final positions = ctx.positions(
    instants: [2451545.0, 2451546.0],
    bodies: [Body.sun, Body.moon, Body.mars],
  );
  put('cells', positions.cells.length);
  put('positions-scale', positions.timeScale.key);
  put('positions-bodies', positions.bodyKeys.map((b) => b.key).join(','));
  for (var i = 0; i < positions.cells.length; i++) {
    final instant = i ~/ positions.bodyCount;
    final body = i % positions.bodyCount;
    final cell = positions.at(instant, body);
    put('cell-$i-lon', cell.longitude);
    put('cell-$i-lat', cell.latitude);
    put('cell-$i-dist', cell.distance);
    put('cell-$i-lon-speed', cell.longitudeSpeed);
    put('cell-$i-status', cell.status);
  }
  put(
    'steps',
    positions.stepsApplied
        .map((step) => '${step.name}:${step.implementation.key}')
        .join(','),
  );
  put('provenance-fnv', fnv(positions.provenanceJson));
  put('provenance-profile', positions.provenance.profile);
  put('provenance-settings-hash', positions.provenance.settingsHash);
  put('provenance-provider-frame', positions.provenance.provider.frame);

  // ── The chart the topocentric profile founds ─────────────────────────
  // The scenario above runs under `nepali-drik`, whose frame is
  // **topocentric** — inherited from the baseline engine, and what every
  // recorded chart in the corpus is. Until the completion's centre step
  // this could not found a chart at all, and the refusal was what the
  // three bindings compared. Now the chart itself is, which is the
  // stronger comparison: the step runs per body, per instant, inside the
  // library, so three bindings agreeing on its output is three bindings
  // agreeing on the whole of it.
  final place = Observer(
    latitudeDeg: Latitude(27.7172),
    longitudeDeg: Longitude(85.324),
    altitudeM: Altitude(1400),
  );
  final placed = ctx.chart.found(
    instant: 2451545,
    place: place,
    utcOffsetSeconds: 20700,
  );
  put('chart-under-topocentric', 'founded');
  put('topocentric-steps', placed.batch.stepsApplied.join(','));
  put('topocentric-lagna', placed.lagnaDeg);
  var j = 0;
  for (final graha in placed.grahas) {
    put('topocentric-graha-$j', graha.graha.fullKey);
    put('topocentric-graha-$j-lon', graha.longitudeDeg);
    put('topocentric-graha-$j-lat', graha.latitudeDeg);
    put('topocentric-graha-$j-speed', graha.speedDegPerDay);
    j += 1;
  }

  // ── A chart founded on a classical astronomy ─────────────────────────
  // The Surya Siddhanta by name: the text's zodiac, places, Lagna and day
  // (docs/03-design/classical-chart.md), which every binding reaches
  // through the selector and must read back alike, deviation and all.
  final classical = teistro.context(
    profile: 'surya-siddhanta',
    ephemeris: const [NamedEphemeris(Ephemeris.suryaSiddhanta)],
  );
  final text = classical.chart.found(
    instant: 2447995.4895833335,
    place: place,
    utcOffsetSeconds: 20700,
  );
  put('classical-steps', text.batch.stepsApplied.join(','));
  put('classical-lagna', text.lagnaDeg);
  put('classical-sunrise', text.day.sunrise);
  final deviation = text.provenance.deviation!;
  put('classical-deviation', '${deviation.model}: ${deviation.detail}');
  var k = 0;
  for (final graha in text.grahas) {
    put('classical-graha-$k-lon', graha.longitudeDeg);
    k += 1;
  }
  classical.dispose();

  // ── A chart and an almanac, under a geocentric profile ───────────────
  // Everything after this runs on the SDK's own default profile, which is
  // geocentric, so that the two centres are both exercised.

  // A layout of the consumer's own, registered on the context the charts
  // are drawn under: the South Indian row renamed, as every runner
  // registers it (`03-design/chart-geometry.md` §7f).
  final shipped = teistro.context(testProvider: true);
  final kerala = shipped.chart
      .layout(ChartLayout.southIndian)
      .copyWith(key: 'ACME_KERALA');
  shipped.dispose();
  // A dasha system of the consumer's own, the same definition every runner
  // registers (`03-design/dasha-kernels.md`).
  const parityDasha = UduDashaDefinition(
    key: 'ACME_PARITY',
    sources: ['the parity scenario'],
    lords: [
      DashaLord(Graha.sun, 5),
      DashaLord(Graha.moon, 10),
      DashaLord(Graha.mars, 7),
      DashaLord(Graha.mercury, 12),
    ],
    reference: Nakshatra.mula,
    count: 'TO_REFERENCE',
    span: 2,
    offset: 1,
    repeats: true,
    yearLength: 'SAVANA_360',
    depth: 2,
  );
  final geo = teistro.context(
    profile: 'parashari-classical',
    locale: 'ne-Deva-NP',
    testProvider: true,
    layouts: [kerala],
    dashaSystems: [parityDasha],
  );
  put('geo-profile', geo.profile);
  put('geo-settings-hash', geo.settingsHash);

  // ── Charts ───────────────────────────────────────────────────────────
  // Two instants, so a per-chart section that ran charts-outermost the
  // wrong way round shows up as the second chart's values in the first's
  // place rather than as nothing at all.
  // Two divisional charts asked for, and two rather than one because
  // the layout is charts outermost then charts asked for: only two of
  // each can catch a transposed stride.
  final charts = geo.chart.foundMany(
    instants: <double>[2460482.5, 2460600.25],
    place: place,
    utcOffsetSeconds: 20700,
    vargas: <Varga>[Varga.d9, Varga.d10],
    dashas: [
      DashaSystem.vimshottari,
      DashaSystem.chara,
      DashaSystem.kalachakra,
      DashaSystem.releasingFortune,
      DashaSystem.profection,
      DashaSystem.firdaria,
      DashaSystem.decennials,
      DashaSystem.registered('ACME_PARITY'),
    ],
    drawings: [
      ChartDrawing(ChartLayout.northIndian, Varga.d1),
      ChartDrawing(ChartLayout.southIndian, Varga.d9),
      ChartDrawing(ChartLayout.westernWheel, Varga.d1),
      ChartDrawing(ChartLayout.registered('ACME_KERALA'), Varga.d9),
    ],
    theme: ChartTheme.dark,
    rules: const RuleRequest(
      shipped: [ShippedRules.nabhasas],
      longevity: true,
      ayurdaya: AyurdayaRules.parijata,
    ),
    // Every composer, so the four agree on what every chart *says* and not
    // only on what it computes (`03-design/plans-at-the-boundary.md`).
    interpret: const PlanRequest(
      placements: true,
      readings: true,
      strength: true,
      houses: true,
      positions: true,
      aspects: true,
      conditions: true,
      karakas: true,
    ),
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
    gochar: const GocharRequest(
      instants: [2460676.5, 2460736.5],
      ashtakavarga: true,
    ),
    hits: const HitRequest(
      from: 2460676.5,
      to: 2460736.5,
      grahas: [Graha.sun, Graha.mercury, Graha.saturn],
      aspects: [0, 90, 180],
      orbDeg: 2,
    ),
    sadeSati: const SadeSatiRequest(
      from: 2460676.5,
      to: 2464329,
      reckoning: Reckoning.degree,
      spells: [4, 7, 8],
    ),
    kp: const KpRequest(number: 74, anyAyanamsha: true),
    fortitudes: const FortitudeRequest(
      dignities: DignityRequest(
        sectRule: SectRule.daylight,
        terms: Terms.egyptian,
        triplicities: Triplicities.ptolemy,
        scores: DignityScores(peregrine: 0),
      ),
      rules: AccidentalRules(
        beamsDeg: 15,
        combustionInSign: false,
        partile: Partile.within,
        partileOrbDeg: 1,
        siege: Siege.within,
        siegeSpanDeg: 30,
      ),
      scores: AccidentalScores(regulus: 5),
      almuten: AlmutenRules(fortune: FortuneRule.reversedByNight),
    ),
    lots: const LotRequest(fortune: FortuneRule.reversedWhileMoonUp),
    considerations: const ConsiderationRules(moonLateFromDeg: 25),
    perfection: const PerfectionRequest.ofHouse(
      7,
      rules: PerfectionRules(horizonDays: 120),
    ),
    prashna: const PrashnaRequest(
      house: 7,
      number: 14,
      tense: PrashnaTense.future,
      rules: PrashnaRules(score: ScoreRule.baseline, graded: GradedRule.tajika),
    ),
    remedies: const RemedyRequest(
      at: 2460676.5,
      rules: RemedyRules(shanti: ShantiRules(rik: RikSource.yajnavalkya)),
    ),
    // Two instants, the verses' own motion, a name and every cell the
    // front passes.
    sarvatobhadra: const SarvatobhadraRequest(
      instants: [2460676.5, 2460776.5],
      motion: SarvatobhadraMotion.sun,
      name: NameSounds(letter: 'र', vowel: ChakraVowel.a),
      rules: SarvatobhadraRules(front: FrontVedha.everyCell),
    ),
    // Three years under the practice's rule.
    tithiPravesha: const TithiPraveshaRequest(through: 3),
    // The second year's third month, a row a day.
    masaPravesha: const MasaPraveshaRequest(year: 2, place: AnnualPlace.birth),
    dossier: const DossierRequest(
      sections: [
        DossierSection.chart,
        DossierSection.now,
        DossierSection.grahas,
        DossierSection.vargas,
        DossierSection.dashas,
        DossierSection.rules,
        DossierSection.gochar,
      ],
      at: 2460676.5,
      dashaDepth: 2,
      utcOffsetSeconds: 20700,
    ),
    // A varshphal list with the book's structure and none of its numbers:
    // year y sends natal house h to h + y − 1, round the twelve.
    lalkitab: LalKitabRequest(
      cycle: const LalKitabCycle(planet: Graha.venus, year: 17),
      year: 43,
      varshphal: [
        for (var y = 0; y < 120; y++)
          [for (var h = 0; h < 12; h++) (h + y) % 12 + 1],
      ],
    ),
    rectification: rectificationAsked,
    // Leo's nine under his orbs, a stellium of three.
    westernConfigurations: const WesternConfigurationRequest(),
    westernAspects: const WesternAspectRequest(
      aspects: [
        WesternAspect.conjunction,
        WesternAspect.sextile,
        WesternAspect.square,
        WesternAspect.trine,
        WesternAspect.quincunx,
        WesternAspect.opposition,
      ],
      orbs: OrbModel.moieties({
        Graha.sun: 17,
        Graha.moon: 12.5,
        Graha.mercury: 7,
        Graha.venus: 8,
        Graha.mars: 7.5,
        Graha.jupiter: 12,
        Graha.saturn: 10,
        Graha.uranus: 5,
        Graha.neptune: 5,
        Graha.pluto: 5,
      }),
    ),
    parallels: const ParallelRequest(orbDeg: 1.5),
    antiscia: const AntisciaRequest(cusps: WesternHouseRequest()),
    midpoints: const MidpointRequest(orbDeg: 1.5),
    westernHouses: const WesternHouseRequest(),
    harmonic: const HarmonicRequest(5),
    matching: MatchingRequest(
      Partner(
        instant: 2451545.25,
        place: Observer(
          latitudeDeg: Latitude(-33.87),
          longitudeDeg: Longitude(151.21),
          altitudeM: Altitude(0),
        ),
        utcOffsetSeconds: 36000,
      ),
      partnerRole: MatchRole.bride,
      rules: const KootaRules(bhakootLift: BhakootLift.garga),
      porutham: const PoruthamRules(lordsFriendship: LordsFriendship.oneWay),
      kuja: const KujaRules(
        houses: KujaHouses.withSecond,
        from: KujaFrom.lagnaMoonVenus,
      ),
    ),
    synastry: SynastryRequest(
      Partner(
        instant: 2451545.25,
        place: Observer(
          latitudeDeg: Latitude(-33.87),
          longitudeDeg: Longitude(151.21),
          altitudeM: Altitude(0),
        ),
        utcOffsetSeconds: 36000,
      ),
      table: const WesternAspectRequest(
        aspects: [
          WesternAspect.conjunction,
          WesternAspect.square,
          WesternAspect.trine,
          WesternAspect.opposition,
        ],
      ),
      zodiac: SynastryZodiac.charts,
      parallels: const ParallelRequest(orbDeg: 1.5),
      antiscia: const AntisciaRequest(orbs: OrbModel.leo),
      midpoints: const MidpointRequest(orbDeg: 1.5),
      composite: true,
      davison: true,
    ),
    progressions: const ProgressionsRequest(
      at: 2470000.5,
      year: YearMeasure.noonSiderealTime,
      angles: AngleMethod.solarArcLongitude,
      direction: DirectionArc.naibod,
      contacts: ProgressionContacts(
        from: 2462000.5,
        to: 2465652.5,
        grahas: [Graha.moon, Graha.sun],
        points: [
          NatalLagna(),
          NatalMidheaven(),
          NatalGraha(Graha.mars),
          NatalGraha(Graha.venus),
        ],
        aspects: [0, 45, 90, 135, 180],
        parallels: ParallelRequest(orbDeg: 1.5),
        mutual: true,
      ),
    ),
    shadbala: true,
    bhavaBala: true,
    state: true,
  );
  put('chart-varga-count', charts.vargaCount);
  put('chart-drishti-table', charts.drishtiTable);
  put('chart-count', charts.chartCount);
  put('chart-kind', ChartKind.byId(charts.kind).fullKey);
  put('chart-place-lat', charts.latitudeDeg);
  put('chart-place-lon', charts.longitudeDeg);
  put('chart-model-fnv', fnv(charts.model));
  put('chart-steps', charts.stepsApplied.join(','));
  put('chart-provenance-fnv', fnv(charts.provenanceJson));
  put('chart-provenance-profile', charts.provenance.profile);
  put('chart-graha-count', charts.grahaCount);

  for (final chart in charts.each) {
    final i = chart.index;
    put('chart-$i-content-hash', chart.provenance.contentHash);
    put('chart-$i-instant', chart.instant);
    put('chart-$i-lagna', chart.lagnaDeg);
    put('chart-$i-day-lagna', chart.dayLagnaDeg);
    put('chart-$i-ayanamsha', chart.ayanamshaOffsetDeg);
    put('chart-$i-day-part', chart.dayPart.key);
    put('chart-$i-day-elapsed', chart.dayElapsed);
    putDay('chart-$i', chart.day);
    final timing = chart.timing;
    put('chart-$i-ghati', timing.ghati);
    put('chart-$i-pala', timing.pala);
    put('chart-$i-vipala', timing.vipala);
    put('chart-$i-hora-number', timing.horaNumber);
    put('chart-$i-hora-lord', timing.horaLord.fullKey);
    final states = chart.states;
    for (var j = 0; j < states.length; j += 1) {
      final state = states[j];
      final key = 'chart-$i-state-$j';
      put(key, state.graha.fullKey);
      put('$key-sign', state.sign.fullKey);
      put('$key-house', state.house);
      put('$key-dignity', state.dignity.fullKey);
      put('$key-natural', state.friendship.natural.fullKey);
      put('$key-compound', state.friendship.compound.fullKey);
      put('$key-dispositor', state.friendship.dispositor?.fullKey ?? 'none');
      put('$key-burning', state.combustion.burning.key);
      put('$key-from-sun', state.combustion.fromSunDeg ?? 'none');
      put('$key-orb', state.combustion.orbDeg ?? 'none');
      put('$key-age', state.age.fullKey);
      put('$key-wakefulness', state.wakefulness.fullKey);
      put('$key-deeptadi', state.deeptadi?.fullKey ?? 'none');
      final sayanadi = state.sayanadi;
      put(
        '$key-sayanadi',
        sayanadi == null
            ? 'none'
            : '${sayanadi.avastha.fullKey} '
                '${sayanadi.cheshtas.map((c) => c.fullKey).join(',')}',
      );
      put(
        '$key-holding',
        state.lajjitadi.holding.isEmpty
            ? 'none'
            : state.lajjitadi.holding.map((m) => m.fullKey).join(','),
      );
      put(
        '$key-undecided',
        state.lajjitadi.undecided.isEmpty
            ? 'none'
            : state.lajjitadi.undecided.map((m) => m.fullKey).join(','),
      );
      put(
        '$key-war',
        state.war == null
            ? 'none'
            : '${state.war!.opponent.fullKey}:${state.war!.isWinner}',
      );
      put('$key-pushkara-navamsha', state.pushkaraNavamsha ?? 'none');
      put('$key-pushkara-bhaga', state.pushkaraBhaga ?? 'none');
      put('$key-marana-karaka-sthana', state.maranaKarakaSthana ?? 'none');
      put('$key-sign-edge', state.boundaries.signDeg);
    }
    for (final bhava in chart.bhavas) {
      put('chart-$i-bhava-${bhava.number}-sign', bhava.sign.fullKey);
      put('chart-$i-bhava-${bhava.number}-lord', bhava.lord.fullKey);
      put('chart-$i-bhava-${bhava.number}-quadrant', bhava.quadrant.key);
    }
    final found = chart.points;
    put('chart-$i-point-count', found.length);
    for (var k = 0; k < found.length; k += 1) {
      final one = found[k];
      put('chart-$i-point-$k', one.point.fullKey);
      put('chart-$i-point-$k-lon', one.longitudeDeg);
      put('chart-$i-point-$k-sign', one.sign.fullKey);
      put('chart-$i-point-$k-sign-edge', one.boundaries.signDeg);
    }
    // Every drishti, because the count differs from chart to chart --
    // which is why the section is ragged.
    final drishti = chart.aspects;
    put('chart-$i-aspect-count', drishti.length);
    for (var k = 0; k < drishti.length; k += 1) {
      final one = drishti[k];
      put('chart-$i-aspect-$k', '${one.from.fullKey}>${one.to.fullKey}');
      put('chart-$i-aspect-$k-houses', one.houses);
      put('chart-$i-aspect-$k-strength', one.strength.key);
      put('chart-$i-aspect-$k-from-sign', one.fromEdge.signDeg);
      put('chart-$i-aspect-$k-to-sign', one.toEdge.signDeg);
    }
    for (final (k, gaze) in chart.sphutaDrishti.indexed) {
      put('chart-$i-sphuta-$k', '${gaze.from.fullKey}>${gaze.to.fullKey}');
      put('chart-$i-sphuta-$k-virupas', gaze.virupas);
    }
    for (final (j, reach) in chart.rashiDrishti.indexed) {
      put(
        'chart-$i-rashi-$j',
        '${reach.graha.fullKey}:${reach.signs.map((s) => s.fullKey).join(',')}',
      );
    }
    final answered = chart.rules!;
    put(
      'chart-$i-rules-present',
      (answered['present']! as List<Object?>)
          .map((held) => (held! as Map<String, Object?>)['rule'])
          .join(','),
    );
    final longevity = answered['longevity']! as Map<String, Object?>;
    final ayurdaya = longevity['ayurdaya']! as Map<String, Object?>;
    put(
      'chart-$i-rules-pindayu',
      (ayurdaya['pindayu']! as Map<String, Object?>)['years'],
    );
    put(
      'chart-$i-rules-jeevasarman',
      (ayurdaya['jeevasarman']! as Map<String, Object?>)['years'],
    );
    put(
      'chart-$i-rules-rays',
      (longevity['rasmi']! as Map<String, Object?>)['total'],
    );
    put(
      'chart-$i-rules-span',
      (longevity['choice']! as Map<String, Object?>)['ayus'] ?? '',
    );
    put(
      'chart-$i-rules-dasayus',
      (longevity['dasayus'] as Map<String, Object?>?)?['years'] ?? 0.0,
    );
    put(
      'chart-$i-rules-chakrayus',
      (longevity['chakrayus']! as Map<String, Object?>)['years'],
    );
    final spans = longevity['ashtakavarga'] as Map<String, Object?>?;
    put('chart-$i-rules-bhinna', spans?['bhinna'] ?? 0.0);
    put('chart-$i-rules-samudaya', spans?['samudaya'] ?? 0.0);
    put('chart-$i-rules-occupied', spans?['occupied'] ?? 0.0);
    // **Every item said**, not merely counted: the only place the four
    // bindings are compared on text, which exercises the composers, the
    // params shape and the locale engine at once.
    for (final composed in chart.plans!.entries) {
      putPlan(
        ctx,
        'chart-$i-plan-${composed.key}',
        (composed.value! as List<Object?>).cast<Map<String, Object?>>(),
      );
    }
    final drawings = chart.drawings;
    for (var d = 0; d < drawings.length; d += 1) {
      final drawing = drawings[d];
      final key = 'chart-$i-drawing-$d';
      put(key, drawing.layout.fullKey);
      put('$key-varga', drawing.varga.fullKey);
      put('$key-cells', drawing.cells.length);
      put('$key-frames', drawing.frame.length);
      put('$key-marks', drawing.marks.length);
      put('$key-svg', drawing.svg);
      for (var c = 0; c < drawing.cells.length; c += 1) {
        final cell = drawing.cells[c];
        final at = '$key-cell-$c';
        put('$at-sign', cell.sign.fullKey);
        put('$at-house', cell.house);
        put('$at-lagna', cell.lagna);
        put('$at-ring', cell.ring);
        put('$at-bodies', cell.bodies.isEmpty ? 'none' : cell.bodies.join(','));
        put('$at-label', '${number(cell.label.x)},${number(cell.label.y)}');
        put('$at-anchor', '${number(cell.anchor.x)},${number(cell.anchor.y)}');
        put(
          '$at-start',
          '${number(cell.outline.start.x)},${number(cell.outline.start.y)}',
        );
        put(
          '$at-steps',
          cell.outline.segments
              .map(
                (step) => switch (step) {
                  QuadSegment() => 'QUAD',
                  ArcSegment() => 'ARC',
                  LineSegment() => 'LINE',
                },
              )
              .join(','),
        );
      }
      for (var m = 0; m < drawing.marks.length; m += 1) {
        final mark = drawing.marks[m];
        final at = '$key-mark-$m';
        put(at, mark.body);
        put('$at-at', '${number(mark.at.x)},${number(mark.at.y)}');
        put('$at-lon', mark.longitudeDeg);
      }
    }
    put('chart-$i-dasha-count', chart.dashas.length);
    final av = chart.ashtakavarga!;
    put('chart-$i-ashtakavarga', '${av.shodhana.key} ${av.ekadhipatya.key}');
    for (final g in av.grahas) {
      final key = 'chart-$i-ashtakavarga-${g.graha.fullKey}';
      put(key, g.bindus.join(','));
      put('$key-reduced', g.reduced?.join(','));
      put('$key-pindas', '${g.rashiPinda},${g.grahaPinda},${g.yogaPinda}');
    }
    put(
      'chart-$i-sarvashtakavarga',
      [av.sarva, av.trikona, av.reduced].map((row) => row.join(',')).join(';'),
    );
    for (final g in chart.shadbala!.grahas) {
      final key = 'chart-$i-shadbala-${g.graha.fullKey}';
      final (st, ka) = (g.sthana, g.kaala);
      put(
        key,
        [
          st.uchcha,
          st.saptavargaja,
          st.ojayugma,
          st.kendradi,
          st.drekkana,
          g.dig,
          ka.nathonnatha,
          ka.paksha,
          ka.tribhaga,
          ka.abda,
          ka.masa,
          ka.vara,
          ka.hora,
          ka.ayana,
          ka.yuddha,
          g.cheshta,
          g.naisargika,
          g.drik,
        ].map(number).join(','),
      );
      put(
        '$key-total',
        '${number(g.virupas)},${number(g.rupas)},${number(g.requiredRupas)},${g.strong},${number(g.ishta)},${number(g.kashta)},${number(g.subhaRashmi)},${number(g.ashubhaRashmi)}',
      );
    }
    for (final b in chart.bhavaBala!.bhavas) {
      put(
        'chart-$i-bhava-bala-${b.bhava}',
        '${b.lord.fullKey} ${[b.adhipati, b.dig, b.drishti, b.special, b.virupas].map(number).join(',')}',
      );
    }
    for (final g in chart.vaiseshikamsa!.grahas) {
      final standings = [
        g.shadvarga,
        g.saptavarga,
        g.dashavarga,
        g.shodashavarga,
      ];
      put(
        'chart-$i-vaiseshikamsa-${g.graha.fullKey}',
        '${standings.map((s) => '${s.goodVargas}:${s.name?.fullKey}').join(',')} ${g.impaired}',
      );
    }
    for (final g in chart.dashaPhala!.grahas) {
      put(
        'chart-$i-dasha-phala-${g.graha.fullKey}',
        '${g.subhankas.map(number).join(',')} ${g.nature.fullKey} ${g.phase.key} ${g.favourable} ${g.unfavourable}',
      );
    }
    final jr = chart.jaimini!;
    final k = jr.karakamsha;
    final b = jr.brahma;
    put(
      'chart-$i-jaimini',
      '${k.atmakaraka.fullKey} ${k.sign.fullKey} ${k.inRasi.join(',')} ${k.inNavamsha.join(',')}',
    );
    put(
      'chart-$i-graha-arudhas',
      jr.grahaArudhas.map((sign) => sign?.fullKey ?? '-').join(','),
    );
    // The sthira karakas and karaka bhavas (BPHS ch. 32 vv. 18 to 24).
    for (final (at, s) in jr.sthiraKarakas.indexed) {
      put(
        'chart-$i-sthira-$at',
        '${s.signification.key} ${s.candidates.map((g) => g.fullKey).join(',')} '
            '${s.graha.fullKey} ${s.chosenBy.key}',
      );
    }
    for (final (at, b) in jr.karakaBhavas.indexed) {
      put(
        'chart-$i-karaka-bhava-$at',
        '${b.graha.fullKey} ${b.house} ${b.signification.key} ${b.sign.fullKey}',
      );
    }
    final birth = chart.avakahada!;
    put(
      'chart-$i-avakahada',
      '${birth.nakshatra.fullKey} ${birth.pada} ${birth.rashi.fullKey} '
          '${birth.nakshatraLord.fullKey} ${birth.rashiLord.fullKey} ${birth.varna.fullKey} '
          '${birth.yoni.fullKey} ${birth.gana.fullKey} ${birth.nadi.fullKey}',
    );
    final syllable = birth.syllable;
    put(
      'chart-$i-avakahada-syllable',
      '${syllable.cell} ${syllable.devanagari} ${syllable.iast} ${syllable.varga.key}',
    );
    final ghata = birth.ghata;
    put(
      'chart-$i-avakahada-ghata',
      '${ghata.chandra.fullKey} ${ghata.tithi.fullKey} ${ghata.vara.fullKey} ${ghata.nakshatra.fullKey}',
    );
    put(
      'chart-$i-avakahada-paya',
      '${birth.payaByNakshatra.fullKey} ${birth.payaByHouse.fullKey}',
    );
    final fell = chart.moment!;
    put(
      'chart-$i-moment',
      '${fell.rising.sign.fullKey} ${numberOrDash(fell.rising.rose)} '
          '${numberOrDash(fell.rising.sets)} ${fell.eclipse.kind.key} '
          '${numberOrDash(fell.eclipse.greatest)}',
    );
    final stay = fell.nakshatra;
    String count(GhatiPala g) => '${g.ghati}-${g.pala}-${g.vipala}';
    put(
      'chart-$i-moon-stay',
      stay == null
          ? '-'
          : '${number(stay.entered)} ${number(stay.leaves)} '
              '${count(stay.bhayat)} ${count(stay.bhabhoga)}',
    );
    final qualified = b.qualified.map((g) => g.fullKey).join(',');
    put(
      'chart-$i-brahma',
      '${b.rule.key} ${b.countedFrom.fullKey} ${qualified.isEmpty ? '-' : qualified} '
          '${b.graha?.fullKey ?? '-'} ${b.passedFrom?.fullKey ?? '-'} ${b.none?.key ?? '-'}',
    );
    for (final (at, reading) in chart.gochar.indexed) {
      final ref = reading.reference;
      put(
        'chart-$i-gochar-$at',
        '${number(reading.instant)} ${ref.from.key} ${ref.sign.fullKey} '
            '${reading.rules.nodeVedha.key} ${reading.rules.nodeObstruction.key} '
            '${reading.rules.ashtakavargaGoodFrom.key}',
      );
      for (final (k, a) in (reading.ashtakavarga ?? const []).indexed) {
        put(
          'chart-$i-gochar-$at-av-$k',
          '${a.graha.fullKey} ${a.bindus} ${a.good} ${a.kakshya.index} '
              '${a.kakshya.lord.key} ${a.kakshyaBindu} ${a.sarva} ${a.sarvaStanding.key}',
        );
      }
      for (final (k, g) in reading.grahas.indexed) {
        final by = g.obstructedBy.map((o) => o.fullKey).join(',');
        put(
          'chart-$i-gochar-$at-$k',
          '${g.graha.fullKey} ${g.transit.sign.fullKey} ${number(g.transit.degrees)} '
              '${g.house} ${g.goodHouse} ${g.vedhaHouse ?? '-'} ${by.isEmpty ? '-' : by} '
              '${g.verdict.key} ${g.fruition.key} ${g.fruitfulNow}',
        );
      }
    }
    for (final (k, hit) in chart.hits.indexed) {
      final e = hit.event;
      final (into, motion, to, angle, phase) = switch (e) {
        SignIngress(:final into, :final motion) => (
          into.fullKey,
          motion.key,
          '-',
          '-',
          '-',
        ),
        NakshatraIngress(:final into, :final motion) => (
          into.fullKey,
          motion.key,
          '-',
          '-',
          '-',
        ),
        Station(:final turns) => ('-', turns.key, '-', '-', '-'),
        AspectHit(:final to, :final angle, :final phase, :final motion) => (
          '-',
          motion.key,
          natalKey(to),
          '$angle',
          phase.key,
        ),
        // Asked for by name, so not by the parity request.
        _ => ('-', '-', '-', '-', '-'),
      };
      put(
        'chart-$i-hit-$k',
        '${number(hit.instant)} ${hit.graha.fullKey} ${e.kind.key} $into $motion $to $angle $phase',
      );
    }
    final ss = chart.sadeSati!;
    put(
      'chart-$i-sade-sati',
      '${ss.reference.from.key} ${ss.reference.sign.fullKey} ${ss.reckoning.key}',
    );
    final periods = [
      for (final one in ss.sadeSati) one.phases,
      for (final spell in ss.spells) [spell],
    ];
    final lines = [
      for (final (period, spells) in periods.indexed)
        for (final spell in spells)
          for (final v in spell.visits)
            '$period ${spell.house} ${numberOrDash(v.from)} ${numberOrDash(v.to)}',
    ];
    for (final (k, line) in lines.indexed) {
      put('chart-$i-sade-sati-$k', line);
    }
    final kp = chart.kp!;
    String keys(List<KeyOf<Object>> members) =>
        members.isEmpty ? '-' : members.map((m) => m.fullKey).join(',');
    String level(KpLevel at) =>
        '${at.lord.fullKey} ${at.span.start} ${at.span.end}';
    String lords(KpLords of) =>
        '${of.sign.fullKey} ${level(of.star)} ${level(of.sub)} ${level(of.subSub)}';
    String rejection(KpRejection? by) =>
        by == null ? '-' : '${by.retrograde.fullKey}:${by.byStar}';
    final rules = kp.ruling.rules;
    put(
      'chart-$i-kp',
      '${kp.chart.system.fullKey} ${rules.count} ${rules.nodeRulers} ${rules.retrogradeRejection}',
    );
    for (final cusp in kp.chart.cusps) {
      put(
        'chart-$i-kp-cusp-${cusp.house}',
        '${cusp.longitude} ${lords(cusp.lords)}',
      );
    }
    for (final p in kp.chart.planets) {
      put(
        'chart-$i-kp-planet-${p.graha.fullKey}',
        '${p.longitude} ${p.retrograde} ${p.house} ${lords(p.lords)}',
      );
    }
    for (final h in kp.significators.houses) {
      put(
        'chart-$i-kp-house-${h.house}',
        '${keys(h.inOccupantsStars)} ${keys(h.occupants)} ${keys(h.inLordsStar)} ${h.lord.fullKey} '
            '${keys(h.conjoined)} ${keys(h.aspected)} ${keys(h.intercepted)}',
      );
    }
    for (final n in kp.significators.nodes) {
      put(
        'chart-$i-kp-node-${n.node.fullKey}',
        '${keys(n.conjoined)} ${n.starLord.fullKey} ${keys(n.aspecting)} ${n.signLord.fullKey}',
      );
    }
    for (final (k, r) in kp.ruling.rulers.indexed) {
      final reasons = [
        for (final why in r.reasons)
          why.of == null ? why.kind : 'AGENT:${why.of!.fullKey}:${why.by}',
      ].join(',');
      put(
        'chart-$i-kp-ruler-$k',
        '${r.graha.fullKey} $reasons ${r.retrograde} ${rejection(r.rejectedBy)} ${rejection(r.rejectedBySub)}',
      );
    }
    final dg = chart.dignities!;
    final sc = dg.scores;
    put(
      'chart-$i-dignities',
      '${dg.sect.key} ${dg.sectRule.key} ${dg.rules.terms.key} '
          '${dg.rules.triplicities.key} '
          '${[sc.house, sc.exaltation, sc.triplicity, sc.term, sc.face, sc.detriment, sc.fall, sc.peregrine].join(',')}',
    );
    List<String> flagsHeld(EssentialDignity d) => [
      if (d.house) 'house',
      if (d.exaltation) 'exaltation',
      if (d.triplicity) 'triplicity',
      if (d.term) 'term',
      if (d.face) 'face',
      if (d.detriment) 'detriment',
      if (d.fall) 'fall',
    ];
    String listed(List<String> names) => names.isEmpty ? '-' : names.join(',');
    for (final at in dg.planets) {
      final held = [...flagsHeld(at.dignity), if (at.peregrine) 'peregrine'];
      put(
        'chart-$i-dignity-${at.planet.fullKey}',
        '${number(at.longitudeDeg)} ${listed(held)} ${at.score} ${at.reception}',
      );
    }
    for (final (k, one) in dg.receptions.indexed) {
      put(
        'chart-$i-reception-$k',
        '${one.planets.$1.fullKey} ${one.planets.$2.fullKey} '
            '${flagsHeld(one.firstIn).join(',')} '
            '${flagsHeld(one.secondIn).join(',')} '
            '${listed([for (final kind in one.mutual) kind.name])}',
      );
    }
    // The dispositors: each chain, where it stops, and the final one.
    final disposed = dg.dispositions;
    put('chart-$i-final-dispositor', disposed.finalDispositor?.fullKey ?? '-');
    for (final (k, chain) in disposed.chains.indexed) {
      put(
        'chart-$i-disposition-$k',
        '${chain.planet.fullKey} '
            '${listed([for (final g in chain.dispositors) g.fullKey])} '
            '${chain.end.kind.key}:'
            '${chain.end.planets.map((g) => g.fullKey).join(',')}',
      );
    }
    final ft = chart.fortitudes!;
    String numbers(List<double> values) => values.map(number).join(',');
    put(
      'chart-$i-fortitudes',
      '${ft.sky.houses.fullKey} '
          '${[ft.sky.northNodeDeg, ft.sky.regulusDeg, ft.sky.spicaDeg, ft.sky.algolDeg].map(number).join(' ')}',
    );
    final fr = ft.rules;
    final partile =
        fr.partile == Partile.within
            ? 'WITHIN:${number(fr.partileOrbDeg)}'
            : fr.partile.key;
    final siege =
        fr.siege == Siege.within
            ? 'WITHIN:${number(fr.siegeSpanDeg)}'
            : fr.siege.key;
    put(
      'chart-$i-fortitude-rules',
      '${number(fr.combustionDeg)} ${fr.combustionInSign ? 1 : 0} '
          '${[fr.beamsDeg, fr.cazimiDeg, fr.cuspOrbDeg, fr.starOrbDeg].map(number).join(' ')} '
          '$partile $siege ${numbers(fr.meanMotionDeg)}',
    );
    put(
      'chart-$i-fortitude-scores',
      '${ft.scores.houses.join(',')} ${ft.scores.lines.values.join(',')}',
    );
    put('chart-$i-fortitude-houses', numbers(ft.sky.cuspsDeg));
    for (final (k, at) in ft.planets.indexed) {
      final lines = [
        for (final line in at.accidents) '${line.accident.key}:${line.points}',
      ];
      put(
        'chart-$i-fortitude-${at.planet.fullKey}',
        '${number(ft.sky.speedsDegPerDay[k])} ${at.house} ${listed(lines)} '
            '${at.fortitude} ${at.debility} ${at.net}',
      );
    }
    final al = ft.almutens;
    put(
      'chart-$i-almuten-rules',
      '${al.rules.place.key} ${al.rules.fortune.key} '
          '${[al.fortuneDeg, ft.sky.ascendantDeg, ft.sky.midheavenDeg].map(number).join(' ')}',
    );
    String ranked(Almuten almuten) =>
        '${almuten.totals.map((at) => at.total).join(',')} '
        '${listed([for (final planet in almuten.almutens) planet.fullKey])} '
        '${listed([for (final planet in almuten.partakers) planet.fullKey])}';
    put('chart-$i-almuten-figure', ranked(al.figure));
    put('chart-$i-almuten-places', ranked(al.places));
    for (final (k, almuten) in al.houses.indexed) {
      put('chart-$i-almuten-house-${k + 1}', ranked(almuten));
    }
    final lt = chart.lots!;
    put(
      'chart-$i-lots',
      '${lt.sect.key} ${lt.request.sectRule.key} ${lt.request.fortune.key} '
          '${lt.fortuneReversed ? 1 : 0}',
    );
    for (final placed in lt.lots) {
      final at = placed.place;
      put(
        'chart-$i-lot-${placed.lot.key}',
        '${number(at.longitudeDeg)} ${at.sign.fullKey} ${at.lord.fullKey} '
            '${at.house}',
      );
    }
    final cs = chart.considerations!;
    int flag(bool value) => value ? 1 : 0;
    String perfection(Perfection? found) =>
        found == null
            ? '-'
            : '${found.planet.fullKey} ${found.aspect.key} ${number(found.days)} '
                '${number(found.gapDeg)}';
    final rd = cs.radicality;
    final asc = cs.ascendant;
    put(
      'chart-$i-considerations',
      '${rd.hourLord.fullKey} ${rd.ascendantLord.fullKey} '
          '${listed([for (final g in rd.grounds) g.key])} ${asc.sign.fullKey} '
          '${number(asc.degree)} ${flag(asc.early)} ${flag(asc.late)} '
          '${flag(asc.shortAscension)}',
    );
    final mn = cs.moon;
    put(
      'chart-$i-considerations-moon',
      '${mn.sign.fullKey} ${number(mn.degree)} ${flag(mn.late)} '
          '${flag(mn.lateSign)} ${flag(mn.viaCombusta)} '
          '${number(mn.course.daysInSign)} ${flag(mn.course.eased)}',
    );
    put('chart-$i-considerations-next', perfection(mn.course.next));
    put('chart-$i-considerations-within', perfection(mn.course.withinOrb));
    final sv = cs.seventh;
    put(
      'chart-$i-considerations-seventh',
      '${number(sv.cuspDeg)} ${sv.lord.fullKey} '
          '${listed([for (final g in sv.infortunesInHouse) g.fullKey])} '
          '${flag(sv.lordRetrograde)} ${flag(sv.lordCombust)} '
          '${flag(sv.lordInFall)} ${flag(sv.lordInInfortuneTerm)} ${sv.lordNet}',
    );
    put(
      'chart-$i-considerations-saturn',
      '${cs.saturnHouse} ${flag(cs.saturnRetrograde)} '
          '${flag(cs.ascendantLordCombust)}',
    );
    put(
      'chart-$i-considerations-rules',
      '${number(cs.rules.moonLateFromDeg)} '
          '${cs.rules.orbsDeg.map(number).join(',')}',
    );
    final pf = chart.perfection!;
    String commas(Iterable<String> values) {
      final joined = values.join(',');
      return joined.isEmpty ? '-' : joined;
    }

    String held(EssentialDignity d) => commas([
      if (d.house) 'house',
      if (d.exaltation) 'exaltation',
      if (d.triplicity) 'triplicity',
      if (d.term) 'term',
      if (d.face) 'face',
      if (d.detriment) 'detriment',
      if (d.fall) 'fall',
    ]);
    put(
      'chart-$i-perfection',
      '${pf.querent.fullKey} ${pf.quesited.fullKey} ${number(pf.horizonDays)} '
          '${pf.impediments.length} ${pf.translations.length} '
          '${pf.collections.length}',
    );
    final ap = pf.application;
    put(
      'chart-$i-perfection-application',
      ap == null
          ? '-'
          : '${ap.aspect.key} ${number(ap.days)} ${ap.applying.fullKey} '
              '${ap.kind.key} ${number(ap.gapDeg)} ${flag(ap.withinMoieties)}',
    );
    final sp = pf.separation;
    put(
      'chart-$i-perfection-separation',
      sp == null ? '-' : '${sp.aspect.key} ${number(sp.pastDeg)}',
    );
    final wy = pf.ways;
    put(
      'chart-$i-perfection-ways',
      '${wy.querent.house} ${held(wy.querent.dignity)} ${wy.quesited.house} '
          '${held(wy.quesited.dignity)} ${flag(wy.mutualByHouse)} '
          '${commas([for (final g in wy.infortunesBetween) g.fullKey])} '
          '${flag(wy.moonRelays)} ${flag(wy.quesitedInAscendant)} '
          '${commas([for (final w in wy.held) w.key])}',
    );
    for (final (n, at) in pf.impediments.indexed) {
      put(
        'chart-$i-perfection-impediment-$n',
        '${at.kind.key} ${at.significator.fullKey} ${at.third?.fullKey ?? '-'} '
            '${at.aspect.key} ${number(at.days)}',
      );
    }
    for (final (n, at) in pf.translations.indexed) {
      put(
        'chart-$i-perfection-translation-$n',
        '${at.translator.fullKey} ${at.from.fullKey} ${at.to.fullKey} '
            '${at.separating.aspect.key} ${number(at.separating.pastDeg)} '
            '${at.aspect.key} ${number(at.days)} ${held(at.received)}',
      );
    }
    for (final (n, at) in pf.collections.indexed) {
      put(
        'chart-$i-perfection-collection-$n',
        '${at.collector.fullKey} ${at.fromQuerent.aspect.key} '
            '${number(at.fromQuerent.days)} ${at.fromQuesited.aspect.key} '
            '${number(at.fromQuesited.days)} ${held(at.collectorInQuerent)} '
            '${held(at.collectorInQuesited)} ${held(at.querentInCollector)} '
            '${held(at.quesitedInCollector)}',
      );
    }
    put(
      'chart-$i-perfection-rules',
      '${pf.rules.orbsDeg.map(number).join(',')} ${flag(pf.rules.withinSign)}',
    );
    final pq = chart.prashna!;
    final rq = pq.rules;
    put(
      'chart-$i-prashna',
      '${rq.pisces.key} ${rq.timing.key} ${rq.mook.key} ${rq.moon.kshina.key} '
          '${rq.score.key} ${pq.verdict.outcome.key} ${pq.change.key} '
          '${pq.numberSign?.fullKey ?? '-'}',
    );
    for (final (n, clause) in pq.verdict.clauses.indexed) {
      put(
        'chart-$i-prashna-clause-$n',
        '${clause.kind.key} ${clause.graha?.fullKey ?? '-'} ${clause.favour.key}',
      );
    }
    final tm = pq.timing;
    put(
      'chart-$i-prashna-timing',
      '${tm.rule.key} ${tm.graha.fullKey} ${tm.tie} ${tm.count} '
          '${tm.multiplier} ${tm.amount ?? '-'} ${tm.unit.key} '
          '${joined(tm.between.map((g) => g.fullKey))}',
    );
    final mk = pq.mook;
    put(
      'chart-$i-prashna-mook',
      '${mk.rule.key} ${mk.graha.fullKey} ${mk.tie} ${mk.house} '
          '${mk.person?.key ?? '-'} ${mk.thought.key}',
    );
    put('chart-$i-prashna-moon', joined(pq.moon.clauses.map((c) => c.key)));
    final ps = pq.score!;
    put(
      'chart-$i-prashna-score',
      '${ps.points} ${ps.answer.key} ${ps.isVoid} '
          '${ps.applyingTo?.fullKey ?? '-'} '
          '${joined(ps.factors.map((f) => '${f.kind.key}:${f.points}'))}',
    );
    final links = pq.links!;
    putMatter('chart-$i-prashna-links', links);
    put(
      'chart-$i-prashna-links-states',
      'R:${joined(links.states!.retrograde.map((g) => g.fullKey))} '
          'C:${joined(links.states!.combust.map((g) => g.fullKey))}',
    );
    final ro = rq.offices;
    put(
      'chart-$i-prashna-offices',
      '${ro.order.key} ${ro.drekkana.key} ${ro.enemy.key} ${ro.hudda.key}',
    );
    final ln = pq.link!;
    put(
      'chart-$i-prashna-link',
      '${ln.kind.key} ${ln.meaning.key} ${ln.yoga?.key ?? '-'} '
          '${ln.through?.fullKey ?? '-'} ${ln.moonless ?? '-'} '
          '${joined(ln.samarasimha.map((c) => c.key))}',
    );
    put(
      'chart-$i-prashna-weak',
      '${rq.weakness.setting.key} ${rq.moonScope.key} '
          '${pq.weak.map((w) => '${w.graha.fullKey}:${joined(w.clauses.map((c) => c.key))}').join(' ')}',
    );
    final kg = ln.kamboola;
    if (kg != null) {
      String office(TajikaOffices o) =>
          '${o.graha.fullKey}:${joined(o.held.map((c) => c.key))}:${o.adhikara.key}';
      put(
        'chart-$i-prashna-kamboola',
        '${kg.pair?.key ?? '-'} '
            '${[kg.moon, kg.lagnesha, kg.karyesha].map(office).join(' ')}',
      );
    }
    final tk = pq.triKala;
    put(
      'chart-$i-prashna-trikala',
      '${tk.lagnesha.fullKey} P:${joined(tk.past.map((g) => g.fullKey))} '
          'N:${joined(tk.present.map((g) => g.fullKey))} '
          'F:${joined(tk.future.map((g) => g.fullKey))}',
    );
    final gd = pq.graded;
    if (gd != null) {
      put(
        'chart-$i-prashna-graded',
        '${gd.rule.key} ${joined(gd.grades.map((g) => g.key))} '
            'L:${joined(gd.lords.map((l) => l.key))} '
            'B:${joined(gd.onLagna.map((g) => g.fullKey))} '
            'N:${joined(gd.onLagnesha.map((g) => g.fullKey))} '
            'I:${joined(gd.ill.map((g) => g.fullKey))} '
            '${gd.moonSeesLagna} ${gd.lagneshaSeesLagna} ${gd.moonFree}',
      );
    }
    putRemedies('chart-$i-remedies', chart.remedies!);
    putLalKitab('chart-$i-lalkitab', chart.lalkitab!);
    putSarvatobhadra('chart-$i-sarvatobhadra', chart.sarvatobhadra!);
    final years = chart.tithiPravesha!;
    put('chart-$i-tithi-pravesha-count', '${years.length}');
    for (final year in years) {
      put(
        'chart-$i-tithi-pravesha-${year.year}',
        '${number(year.at)} ${number(year.solarReturn)} '
            '${number(year.elongationDeg)} ${year.rule.key} ${year.picked.key} '
            '${year.inSign}',
      );
    }
    final masa = chart.masaPravesha!;
    put('chart-$i-masa-pravesha-count', '${masa.length}');
    for (final one in masa) {
      final key = 'chart-$i-masa-pravesha-${one.year}-${one.month}-${one.day}';
      put(key, '${number(one.at)} ${number(one.sunDeg)}');
      if (one.masesha case final lord?) {
        final six = lord.bearers;
        final bearers = [
          six.masaLagna,
          six.muntha,
          six.janmaLagna,
          six.triRashi,
          six.dinaRatri,
          six.varshaLagna,
        ];
        put(
          '$key-masesha',
          '${lord.graha.fullKey} ${lord.reading.key} ${lord.chain.chosen.key} '
              '${lord.chain.vishwa} ${bearers.map((g) => g.fullKey).join(',')} '
              '${six.byDay ? 1 : 0}',
        );
      }
      if (one.results case final results?) {
        String list(Iterable<String> keys) =>
            keys.isEmpty ? '-' : keys.join('+');
        put(
          '$key-results-houses',
          results.houses
              .map(
                (h) =>
                    '${h.amshaLord.fullKey}/${h.lordAmshaLord.fullKey}/'
                    '${list(h.clauses.map((c) => c.key))}/'
                    '${list(h.seenByAmshaLord.map((l) => l.key))}/'
                    '${list(h.seenByMoon.map((l) => l.key))}',
              )
              .join(' '),
        );
        put(
          '$key-results-lords',
          results.lords
              .map(
                (l) =>
                    '${l.office.key}/${l.graha.fullKey}/${l.house}/'
                    '${list(l.clauses.map((c) => c.key))}',
              )
              .join(' '),
        );
      }
    }
    final dossier = chart.dossier!;
    put('chart-$i-dossier', '${utf8.encode(dossier).length} ${fnv(dossier)}');
    putRectification('chart-$i-rectification', chart.rectification!);
    final pr = chart.progressions!;
    final pg = pr.progressed!;
    final dr = pr.directed!;
    final contacts = pr.contacts!;
    put(
      'chart-$i-progressed',
      '${number(pg.life)} ${number(pg.sky)} ${number(pg.armcDeg)} '
          '${number(pg.angles.ascendantDeg)} ${number(pg.angles.midheavenDeg)}',
    );
    for (final (n, g) in pg.grahas.indexed) {
      put(
        'chart-$i-progressed-graha-$n',
        '${g.graha.fullKey} ${number(g.longitudeDeg)} ${number(g.tropicalDeg)} '
            '${number(g.speedDegPerDay)}',
      );
    }
    put(
      'chart-$i-directed',
      '${number(dr.arcDeg)} ${number(dr.ascendantDeg)} ${number(dr.midheavenDeg)}',
    );
    for (final (n, p) in dr.planets.indexed) {
      put(
        'chart-$i-directed-graha-$n',
        '${p.graha.fullKey} ${number(p.longitudeDeg)}',
      );
    }
    put('chart-$i-progressed-contact-count', '${contacts.length}');
    for (final (n, c) in contacts.indexed) {
      put(
        'chart-$i-progressed-contact-$n',
        '${number(c.life)} ${number(c.sky)} ${c.graha.fullKey} ${natalKey(c.to)} '
            '${c.angle} ${c.motion.key}',
      );
    }
    final progressedParallels = pr.parallels!;
    put('chart-$i-progressed-parallel-count', '${progressedParallels.length}');
    for (final (n, p) in progressedParallels.indexed) {
      put(
        'chart-$i-progressed-parallel-$n',
        '${number(p.closest)} ${numberOrDash(p.enters)} '
            '${numberOrDash(p.leaves)} ${p.graha.fullKey} ${natalKey(p.to)} '
            '${number(p.closestDeg)} ${p.contrary ? 1 : 0}',
      );
    }
    final progressedMutual = pr.mutual!;
    put('chart-$i-progressed-mutual-count', '${progressedMutual.length}');
    for (final (n, m) in progressedMutual.indexed) {
      put(
        'chart-$i-progressed-mutual-$n',
        '${number(m.life)} ${number(m.sky)} ${m.first.fullKey} '
            '${m.second.fullKey} ${m.angle}',
      );
    }
    final western = chart.westernAspects!;
    put('chart-$i-western-aspect-count', '${western.length}');
    for (final (n, row) in western.indexed) {
      put(
        'chart-$i-western-aspect-$n',
        '${row.first.fullKey} ${row.second.fullKey} ${row.aspect.key} '
            '${number(row.apartDeg)} ${number(row.fromExactDeg)} '
            '${number(row.orbDeg)} ${row.applying ? 1 : 0}',
      );
    }
    final shapes = chart.westernConfigurations!;
    put('chart-$i-western-configuration-count', '${shapes.length}');
    for (final (n, shape) in shapes.indexed) {
      final widest = shape.widestFromExactDeg;
      put(
        'chart-$i-western-configuration-$n',
        '${shape.kind.key} ${shape.bodies.map((b) => b.fullKey).join(',')} '
            '${shape.apex?.fullKey ?? '-'} ${shape.sign?.fullKey ?? '-'} '
            '${widest == null ? '-' : number(widest)} '
            '${shape.inside.isEmpty ? '-' : shape.inside.join(',')}',
      );
    }
    final declined = chart.declinations!;
    put(
      'chart-$i-declinations',
      '${number(declined.obliquityDeg)} ${number(declined.lagnaDeg)} '
          '${number(declined.midheavenDeg)}',
    );
    for (final at in declined.grahas) {
      put(
        'chart-$i-declination-${at.graha.fullKey}',
        number(at.declinationDeg),
      );
    }
    final parallels = chart.parallels!;
    put('chart-$i-parallel-count', '${parallels.length}');
    for (final (n, row) in parallels.indexed) {
      put(
        'chart-$i-parallel-$n',
        '${row.first.fullKey} ${row.second.fullKey} ${row.contrary ? 1 : 0} '
            '${number(row.apartDeg)} ${number(row.orbDeg)}',
      );
    }
    final reflected = chart.antiscia!;
    for (final reflection in reflected.points) {
      put(
        'chart-$i-antiscion-${reflection.graha.fullKey}',
        '${number(reflection.antiscionDeg)} '
            '${number(reflection.contrantiscionDeg)}',
      );
    }
    put(
      'chart-$i-antiscia-unpaired',
      reflected.unpaired.isEmpty
          ? '-'
          : reflected.unpaired.map((one) => one.fullKey).join(','),
    );
    putAntiscionRows('chart-$i-antiscia', reflected.pairs);
    put(
      'chart-$i-antiscia-cusps',
      '${reflected.cuspSystem!.fullKey} ${reflected.onCusps.length}',
    );
    for (final (n, at) in reflected.onCusps.indexed) {
      put(
        'chart-$i-antiscia-cusp-$n',
        '${at.graha.fullKey} ${at.house} ${at.contrary ? 1 : 0}',
      );
    }
    final counted = chart.westernHouses!;
    put(
      'chart-$i-western-houses',
      '${counted.system.fullKey} ${number(counted.ascendantDeg)} '
          '${number(counted.reachDeg)} ${counted.planets.length}',
    );
    for (final (n, at) in counted.cuspsDeg.indexed) {
      put('chart-$i-western-cusp-${n + 1}', number(at));
    }
    for (final at in counted.planets) {
      put(
        'chart-$i-western-house-${at.graha.fullKey}',
        '${at.house} ${at.withAscendant ? 1 : 0}',
      );
    }
    putAshta('chart-$i', chart.matching!);
    putPorutham('chart-$i', chart.porutham!);
    final mars = chart.kuja!;
    for (final (who, side) in [('bride', mars.bride), ('groom', mars.groom)]) {
      final readings = [
        for (final r in side.readings)
          '${r.from.key} ${r.house} ${flag(r.inHouses)}',
      ];
      final held = side.held?.clauses.map(flag).join() ?? 'none';
      put(
        'chart-$i-kuja-$who',
        '${readings.join(' ')} ${flag(side.dosha)} $held ${flag(side.lifted)}',
      );
    }
    put('chart-$i-kuja', '${flag(mars.both)}');
    final doshas = chart.marriageDoshas!;
    put('chart-$i-doshas', '${doshas.length}');
    for (final (n, d) in doshas.indexed) {
      put(
        'chart-$i-dosha-$n',
        '${d.system.key} ${d.koota?.fullKey ?? 'NONE'} '
            '${d.side?.key ?? 'NONE'} ${flag(d.lifted)}',
      );
    }
    final fifth = chart.harmonic!;
    String pointKey(HarmonicPoint point) => switch (point) {
      HarmonicGraha(:final graha) => graha.fullKey,
      HarmonicAngle(:final point) => point,
    };
    put(
      'chart-$i-harmonic',
      '${fifth.harmonic} ${fifth.points.length} ${fifth.rows.length}',
    );
    for (final at in fifth.points) {
      put(
        'chart-$i-harmonic-${pointKey(at.point)}',
        '${number(at.longitudeDeg)} ${at.house}',
      );
    }
    for (final (n, at) in fifth.rows.indexed) {
      put(
        'chart-$i-harmonic-row-$n',
        '${pointKey(at.first)} ${pointKey(at.second)} ${number(at.apartDeg)} '
            '${at.multiple} ${number(at.orbDeg)}',
      );
    }
    final between = chart.midpoints!;
    put('chart-$i-midpoint-count', '${between.length}');
    for (final (n, row) in between.indexed) {
      put(
        'chart-$i-midpoint-$n',
        '${row.first.fullKey} ${row.second.fullKey} ${row.middle.fullKey} '
            '${row.far ? 1 : 0} ${number(row.distanceDeg)} '
            '${number(row.fromAxisDeg)} ${number(row.orbDeg)}',
      );
    }
    final synastry = chart.synastry!;
    put('chart-$i-synastry-count', '${synastry.length}');
    for (final (n, row) in synastry.indexed) {
      put(
        'chart-$i-synastry-$n',
        '${natalKey(row.first)} ${natalKey(row.second)} ${row.aspect.key} '
            '${number(row.apartDeg)} ${number(row.fromExactDeg)} '
            '${number(row.orbDeg)}',
      );
    }
    final levelled = chart.synastryParallels!;
    put('chart-$i-synastry-parallel-count', '${levelled.length}');
    for (final (n, row) in levelled.indexed) {
      put(
        'chart-$i-synastry-parallel-$n',
        '${natalKey(row.first)} ${natalKey(row.second)} '
            '${row.contrary ? 1 : 0} ${number(row.apartDeg)} '
            '${number(row.orbDeg)}',
      );
    }
    putAntiscionRows('chart-$i-synastry-antiscia', chart.synastryAntiscia!);
    final across = chart.synastryMidpoints!;
    put('chart-$i-synastry-midpoint-count', '${across.length}');
    for (final (n, row) in across.indexed) {
      put(
        'chart-$i-synastry-midpoint-$n',
        '${row.first.fullKey} ${row.second.fullKey} ${row.middle.fullKey} '
            '${row.partnersPair ? 1 : 0} ${row.far ? 1 : 0} '
            '${number(row.distanceDeg)} ${number(row.fromAxisDeg)} '
            '${number(row.orbDeg)}',
      );
    }
    final composite = chart.synastryComposite!;
    put(
      'chart-$i-composite',
      '${number(composite.lagnaDeg)} ${number(composite.midheavenDeg)} '
          '${composite.lagnaTurned ? 1 : 0} ${composite.planets.length}',
    );
    for (final (n, at) in composite.planets.indexed) {
      put(
        'chart-$i-composite-$n',
        '${at.graha.fullKey} ${number(at.longitudeDeg)} ${number(at.speedDegPerDay)}',
      );
    }
    put(
      'chart-$i-composite-cusps',
      composite.cuspsDeg?.map(number).join(' ') ?? '-',
    );
    final davison = chart.synastryDavison!;
    put(
      'chart-$i-davison',
      '${number(davison.instant)} ${number(davison.place.latitudeDeg)} '
          '${number(davison.place.longitudeDeg)} ${number(davison.place.altitudeM)} '
          '${davison.utcOffsetSeconds}',
    );
    final vs = chart.vimshopaka!;
    put('chart-$i-vimshopaka', vs.scoring.key);
    for (final g in vs.grahas) {
      put(
        'chart-$i-vimshopaka-${g.graha.fullKey}',
        [
          g.shadvarga,
          g.saptavarga,
          g.dashavarga,
          g.shodashavarga,
        ].map(number).join(','),
      );
    }
    for (final (j, dasha) in chart.dashas.indexed) {
      final key = 'chart-$i-dasha-$j';
      final balance = dasha.balance;
      put(key, dasha.system.fullKey);
      put('$key-seed', dasha.seed?.fullKey);
      put('$key-first-lord', dasha.firstLord.fullKey);
      put('$key-overflow', dasha.overflow);
      put('$key-balance', balance?.method.key);
      put('$key-remaining', balance?.remaining);
      put('$key-balance-days', balance?.days);
      final w = balance?.written;
      put(
        '$key-balance-written',
        w == null
            ? null
            : '${w.years},${w.months},${w.days},${w.hours},${w.minutes}',
      );
      put('$key-moon-span-from', dasha.moonSpan?.from);
      put('$key-moon-span-to', dasha.moonSpan?.to);
      put('$key-depth', dasha.depth);
      put('$key-periods', dasha.periods.length);
      for (final (k, period) in dasha.periods.indexed) {
        if (period.level > 2) continue;
        final sign = period.sign == null ? '' : ' ${period.sign!.fullKey}';
        put('$key-period-$k', '${period.path}$sign ${period.lord.fullKey}');
        put('$key-period-$k-from', period.from);
        put('$key-period-$k-to', period.to);
      }
      put(
        '$key-at',
        [
          for (final period in dasha.at(chart.instant + 5000)) period.path,
        ].join(','),
      );
    }
    final vargas = chart.vargas;
    for (var v = 0; v < vargas.length; v += 1) {
      final varga = vargas[v];
      put('chart-$i-varga-$v', varga.varga.fullKey);
      put('chart-$i-varga-$v-lagna-rashi', varga.lagna.rashi.fullKey);
      put('chart-$i-varga-$v-lagna-part', varga.lagna.part);
      put('chart-$i-varga-$v-lagna-sign', varga.lagna.sign.fullKey);
      for (var j = 0; j < varga.grahas.length; j += 1) {
        final placed = varga.grahas[j];
        put('chart-$i-varga-$v-graha-$j', placed.graha.fullKey);
        put('chart-$i-varga-$v-graha-$j-rashi', placed.at.rashi.fullKey);
        put('chart-$i-varga-$v-graha-$j-part', placed.at.part);
        put('chart-$i-varga-$v-graha-$j-sign', placed.at.sign.fullKey);
      }
    }
    final grahas = chart.grahas;
    for (var j = 0; j < grahas.length; j += 1) {
      final graha = grahas[j];
      put('chart-$i-graha-$j', graha.graha.fullKey);
      put('chart-$i-graha-$j-lon', graha.longitudeDeg);
      put('chart-$i-graha-$j-lat', graha.latitudeDeg);
      put('chart-$i-graha-$j-speed', graha.speedDegPerDay);
      put('chart-$i-graha-$j-retro', graha.retrograde);
      put('chart-$i-graha-$j-house', graha.house.bhava);
      put('chart-$i-graha-$j-house-method', graha.house.method.fullKey);
      put('chart-$i-graha-$j-placement', graha.placement.bhava);
    }
    // Uranus, Neptune and Pluto, which the request asks beside the nine.
    final outer = chart.outer;
    for (var j = 0; j < outer.length; j += 1) {
      final at = outer[j];
      put(
        'chart-$i-outer-$j',
        '${at.graha.fullKey} ${number(at.longitudeDeg)} '
            '${number(at.latitudeDeg)} ${number(at.speedDegPerDay)} '
            '${at.house.bhava} ${at.placement.bhava}',
      );
    }
    // No Lilith, since the test provider places no apogee.
    put('chart-$i-lilith', lilithLine(chart.lilith));
    final houses = chart.houses;
    for (var k = 0; k < houses.length; k += 1) {
      put('chart-$i-house-$k-madhya', houses[k].madhyaDeg);
      put('chart-$i-house-$k-sandhi', houses[k].sandhiDeg);
    }
    final chalit = chart.chalit;
    for (var k = 0; k < chalit.length; k += 1) {
      put('chart-$i-chalit-$k-madhya', chalit[k].madhyaDeg);
    }
  }
  // `found` is the batch of one unwrapped, and must agree with the batch.
  // **The annual charts, under all three readings.** One crossing each,
  // because `varshaJson` names one reading per request — and all three,
  // because a reading that crossed as another would be invisible in a
  // report that only printed the default.
  // Each reading also asks the sixteen yogas a different way, so all three
  // ways cross: every matter under the source's readings, every matter
  // under Tambira's "some authorities", and no matter at all.
  // One saham as every runner prints it: its place, its clauses, its
  // lord's strengths and how the seven stand to it.
  String sahamSaid(TajikaSaham p) => [
    '${p.longitudeDeg.toStringAsFixed(6)} ${p.sign.fullKey} '
        '${p.lord.fullKey} ${p.house} ${p.addedSign}',
    'S:${p.strong.map((c) => c.key).join(',')} '
        'W:${p.weak.map((c) => c.key).join(',')}',
    '${p.lordVishwa} ${p.lordHarsha.key} ${p.inNodeAxis}',
    p.seven
        .map((s) => '${s.drishti.key}/${s.relation.key}/${s.company ? 1 : 0}')
        .join(' '),
  ].join(' | ');
  for (final reading in ReturnLongitude.values) {
    final years = geo.chart.foundMany(
      instants: <double>[2460482.5, 2460600.25],
      place: place,
      utcOffsetSeconds: 20700,
      varsha: VarshaRequest(
        through: 12,
        reading: reading,
        place: AnnualPlace.birth,
        matters: reading == ReturnLongitude.mean ? null : Matters.all,
        yogas:
            reading == ReturnLongitude.tropical
                ? const YogaRules(tambira: TambiraMover.eitherLord)
                : const YogaRules(),
        // The sahams likewise: every one under the source's rules, every
        // one under each rival rule, and none.
        sahams: reading == ReturnLongitude.mean ? null : Sahams.all,
        sahamRules:
            reading == ReturnLongitude.tropical
                ? const SahamRules(
                  addSign: AddSign.signs,
                  houses: HousePoints.equal,
                  roga: RogaReading.saturn,
                )
                : const SahamRules(),
        // And the annual dashas: every one under the sources' readings,
        // every one under a rival clock, balance and birth period three
        // levels deep, and none.
        dashas: reading == ReturnLongitude.mean ? null : AnnualDashas.all,
        dashaRules:
            reading == ReturnLongitude.tropical
                ? const AnnualDashaRules(
                  clock: YearClock.even,
                  balance: MuddaBalance.entryMoon,
                  birthPeriod: BirthPeriod.elapsed,
                  depth: 3,
                )
                : const AnnualDashaRules(),
      ),
    );
    var i = 0;
    for (final chart in years.each) {
      final found = chart.praveshas;
      put('chart-$i-varsha-${reading.key}-count', found.length);
      for (final p in chart.sahams) {
        put(
          'chart-$i-varsha-${reading.key}-natal-saham-${p.saham.key}',
          sahamSaid(p),
        );
      }
      for (final one in found) {
        final stem = 'chart-$i-varsha-${reading.key}-${one.year}';
        put(stem, one.instant);
        put('$stem-muntha', one.muntha.sign.fullKey);
        put('$stem-muntha-lord', one.muntha.lord.fullKey);
        put('$stem-muntha-deg', one.muntha.longitudeDeg);
        final annual = one.annual!;
        put('$stem-annual-lagna', annual.lagnaDeg);
        put('$stem-annual-by-day', annual.byDay);
        final b = annual.officeBearers;
        put(
          '$stem-annual-bearers',
          [
            b.muntha,
            b.janmaLagna,
            b.varshaLagna,
            b.triRashi,
            b.dinaRatri,
          ].map((lord) => lord.fullKey).join(' '),
        );
        final yearLord = annual.yearLord;
        put('$stem-year-lord', yearLord.graha.fullKey);
        put('$stem-year-lord-chosen', yearLord.chosen.key);
        put('$stem-year-lord-bala', yearLord.vishwa.toString());
        put(
          '$stem-yogas',
          annual.yogas
              .map(
                (p) =>
                    '${p.faster.fullKey}>${p.slower.fullKey}:'
                    '${p.drishti.key}:${p.yoga.key}:${p.apartDeg.toStringAsFixed(6)}',
              )
              .join(' '),
        );
        put(
          '$stem-states',
          'R:${annual.retrograde.map((g) => g.fullKey).join(',')} '
              'C:${annual.combust.map((g) => g.fullKey).join(',')}',
        );
        for (final m in annual.matters) {
          putMatter('$stem-matter-${m.house}', m);
        }
        for (final p in annual.sahams) {
          put('$stem-saham-${p.saham.key}', sahamSaid(p));
        }
        for (final d in annual.dashas) {
          final said = '$stem-dasha-${d.system.fullKey}';
          final ring = d.ring;
          put(
            said,
            '${d.seed?.fullKey ?? '-'} ${ring.first} '
            '${ring.remaining?.toStringAsFixed(9) ?? 'null'} '
            '${d.year.from.toStringAsFixed(9)} ${d.year.to.toStringAsFixed(9)} | '
            '${ring.shares.map((s) => '${s.lord.fullKey}/${s.sign?.fullKey ?? '-'}/${s.weight.toStringAsFixed(3)}').join(' ')}',
          );
          put(
            '$said-periods',
            d.periods
                .map(
                  (p) =>
                      '${p.path}:${p.lord.fullKey}:${p.sign?.fullKey ?? '-'}:'
                      '${p.from.toStringAsFixed(9)}:${p.to.toStringAsFixed(9)}',
                )
                .join(' '),
          );
        }
        put(
          '$stem-harsha',
          annual.harsha
              .map(
                (h) =>
                    '${h.graha.fullKey}:${h.house}:'
                    '${h.sthana ? 1 : 0}${h.uchchaSwakshetra ? 1 : 0}'
                    '${h.striPurusha ? 1 : 0}${h.dinaRatri ? 1 : 0}:'
                    '${h.total}:${h.grade.key}',
              )
              .join(' '),
        );
        put(
          '$stem-year-claims',
          yearLord.claims
              .map(
                (c) =>
                    '${c.graha.fullKey}:${c.vishwa}:${c.portfolios}:${c.aspectsLagna}',
              )
              .join(' '),
        );
      }
      i += 1;
    }
  }

  final single = geo.chart.found(
    instant: 2460482.5,
    place: place,
    utcOffsetSeconds: 20700,
  );
  put('chart-single-lagna', single.lagnaDeg);
  put('chart-single-agrees', single.lagnaDeg == charts.at(0).lagnaDeg);

  // ── An almanac ───────────────────────────────────────────────────────
  // Three days, because a day's lists are ragged and two consecutive days
  // with the same counts would not exercise the offsets.
  final week = geo.almanac.of(
    from: Calendar.gregorian.date(2024, 6, 17),
    to: Calendar.gregorian.date(2024, 6, 19),
    place: place,
    utcOffsetSeconds: 20700,
  );
  put('almanac-days', week.length);
  put('almanac-calendar', week.calendar.fullKey);
  put('almanac-place-lat', week.decoded.latitudeDeg);
  put('almanac-model-fnv', fnv(week.model));
  put('almanac-provenance-fnv', fnv(week.provenanceJson));

  for (final day in week.each) {
    final i = day.index;
    put('day-$i-content-hash', day.provenance.contentHash);
    putDay('day-$i', day.day);
    put('day-$i-window-from', day.window.from);
    put('day-$i-window-to', day.window.to);
    put('day-$i-month', day.month.month.fullKey);
    put('day-$i-amanta', day.month.amanta.fullKey);
    put('day-$i-purnimanta', day.month.purnimanta.fullKey);
    put('day-$i-paksha', day.month.paksha.fullKey);
    put('day-$i-convention', day.month.convention.key);
    put('day-$i-month-kind', day.month.kind.key);
    put('day-$i-ayana', day.ayana.fullKey);
    put('day-$i-ritu', day.ritu.fullKey);
    put('day-$i-disha-shool', day.dishaShool.fullKey);
    // An absent value must be absent in all three, not nought in one.
    final sankranti = day.sankranti;
    put('day-$i-sankranti', sankranti == null ? 'none' : number(sankranti));
    final abhijit = day.abhijit;
    put('day-$i-abhijit', abhijit == null ? 'none' : number(abhijit.at.from));
    put(
      'day-$i-abhijit-effective',
      abhijit == null ? 'none' : abhijit.effective.toString(),
    );
    final brahma = day.brahma;
    put('day-$i-brahma', brahma == null ? 'none' : number(brahma.from));
    // The counts are what the ragged layout turns on: if a binding's
    // prefix sum were off by a day, these would still agree and the spans
    // below would not.
    put('day-$i-tithi-count', day.tithi.length);
    put('day-$i-nakshatra-count', day.nakshatra.length);
    put('day-$i-yoga-count', day.yoga.length);
    put('day-$i-karana-count', day.karana.length);
    put('day-$i-kaala-count', day.kaalas.length);
    put('day-$i-choghadiya-count', day.choghadiya.length);
    put('day-$i-hora-count', day.horas.length);
    put('day-$i-muhurta-count', day.muhurtas.length);
    put('day-$i-moon-event-count', day.moonEvents.length);
    put('day-$i-panchaka-count', day.panchaka.length);
    put('day-$i-moon-sign-count', day.moonSigns.length);
    put('day-$i-sun-sign-count', day.sunSigns.length);
    put('day-$i-muhurta-yoga-count', day.muhurtaYogas.length);
    put('day-$i-varjyam-count', day.varjyam.length);
    put('day-$i-nakshatra-shool-count', day.nakshatraShool.length);
    put('day-$i-chandra-vasa-count', day.chandraVasa.length);
    put('day-$i-chandrashtama-count', day.chandrashtama.length);
    put('day-$i-amrit-kalam-count', day.amritKalam.length);
    put('day-$i-agni-vasa-count', day.agniVasa.length);
    put('day-$i-ashubha-yoga-count', day.ashubhaYogas.length);
    put('day-$i-bhadra-vasa-count', day.bhadraVasa.length);
    put('day-$i-shiva-vasa-count', day.shivaVasa.length);
    put('day-$i-named-panchaka-count', day.namedPanchaka.length);
    put('day-$i-rahu-vasa-count', day.rahuVasa.length);
    put('day-$i-punya-kala-count', day.punyaKala.length);
    put('day-$i-maha-punya-kala-count', day.mahaPunyaKala.length);
    void limb(String name, List<Span<dynamic>> spans) {
      for (var j = 0; j < spans.length; j += 1) {
        final span = spans[j];
        put('day-$i-$name-$j', (span.member as dynamic).fullKey);
        put('day-$i-$name-$j-whole-from', span.whole.from);
        put('day-$i-$name-$j-inside-to', span.inside.to);
        put('day-$i-$name-$j-sunrises', span.sunrises.key);
        put(
          'day-$i-$name-$j-ends',
          '${span.ends.ghati}-${span.ends.pala}-${span.ends.vipala}',
        );
      }
    }

    limb('tithi', day.tithi);
    limb('nakshatra', day.nakshatra);
    limb('yoga', day.yoga);
    limb('karana', day.karana);
    limb('varjyam', day.varjyam);
    limb('nakshatra-shool', day.nakshatraShool);
    limb('chandra-vasa', day.chandraVasa);
    limb('chandrashtama', day.chandrashtama);
    limb('amrit-kalam', day.amritKalam);
    limb('agni-vasa', day.agniVasa);
    limb('ashubha-yoga', day.ashubhaYogas);
    limb('bhadra-vasa', day.bhadraVasa);
    limb('shiva-vasa', day.shivaVasa);
    limb('named-panchaka', day.namedPanchaka);
    limb('rahu-vasa', day.rahuVasa);
    limb('punya-kala', day.punyaKala);
    limb('maha-punya-kala', day.mahaPunyaKala);
    final kaalas = day.kaalas;
    for (var j = 0; j < kaalas.length; j += 1) {
      put('day-$i-kaala-$j', kaalas[j].kaala.fullKey);
      put('day-$i-kaala-$j-from', kaalas[j].at.from);
    }
    final horas = day.horas;
    put('day-$i-hora-0-lord', horas.first.lord.fullKey);
    put('day-$i-hora-0-start', horas.first.start);
    put('day-$i-hora-23-lord', horas.last.lord.fullKey);
    final choghadiya = day.choghadiya;
    put('day-$i-choghadiya-0', choghadiya.first.choghadiya.fullKey);
    put('day-$i-choghadiya-0-daytime', choghadiya.first.daytime);
    final muhurtas = day.muhurtas;
    put('day-$i-muhurta-0-from', muhurtas.first.at.from);
    put('day-$i-muhurta-last-daylight', muhurtas.last.daylight);
    final daylight = muhurtas.where((m) => m.daylight).length;
    put(
      'day-$i-durmuhurtas',
      [
        for (var k = 0; k < muhurtas.length; k += 1)
          if (muhurtas[k].durmuhurta)
            muhurtas[k].daylight ? 'D${k + 1}' : 'N${k + 1 - daylight}',
      ].join(' '),
    );
    final moon = day.moonEvents;
    for (var j = 0; j < moon.length; j += 1) {
      put('day-$i-moon-$j-kind', moon[j].rise ? 'RISE' : 'SET');
      put('day-$i-moon-$j-instant', moon[j].instant);
    }
    final held = day.muhurtaYogas;
    for (var j = 0; j < held.length; j += 1) {
      put('day-$i-yoga-held-$j', held[j].yoga.fullKey);
      put(
        'day-$i-yoga-held-$j-cause',
        held[j].tithi == null ? 'VARA_NAKSHATRA' : 'VARA_TITHI_NAKSHATRA',
      );
      put('day-$i-yoga-held-$j-tithi', held[j].tithi?.fullKey ?? 'none');
    }
  }
  // `almanacDay` is the range of one unwrapped, and must agree.
  final oneDay = geo.almanac.day(
    date: Calendar.gregorian.date(2024, 6, 17),
    place: place,
    utcOffsetSeconds: 20700,
  );
  put('almanac-single-agrees', oneDay.day.sunrise == week.at(0).day.sunrise);

  // ── A muhurta search ─────────────────────────────────────────────────
  // Both rankings over 2024-11-25..27: the texts bar the windows for
  // different reasons and the baseline scores them; and a thread ceremony,
  // whose rules want grahas out of houses.
  for (final (name, rules, ranking) in [
    ('raman', MuhurtaActivity.ramanMarriage, MuhurtaRanking.texts),
    ('baseline', MuhurtaActivity.baselineMarriage, MuhurtaRanking.baseline),
    ('upanayana', MuhurtaActivity.ramanUpanayana, MuhurtaRanking.texts),
    (
      'griharambha',
      MuhurtaActivity.chintamaniGriharambha,
      MuhurtaRanking.texts,
    ),
    ('bratabandha', MuhurtaActivity.chintamaniUpanayana, MuhurtaRanking.texts),
  ]) {
    final muhurta =
        geo.almanac
            .of(
              from: Calendar.gregorian.date(2024, 11, 25),
              to: Calendar.gregorian.date(2024, 11, 27),
              place: place,
              utcOffsetSeconds: 20700,
              muhurta: MuhurtaRequest(
                rules: rules,
                ranking: ranking,
                native: const MuhurtaNative(
                  star: Nakshatra.rohini,
                  moonSign: Rashi.taurus,
                  lagna: Rashi.leo,
                ),
                daysWithWindows: 3,
                most: 12,
              ),
            )
            .muhurta!;
    putMuhurta('muhurta-$name', muhurta);
  }

  // ── Festivals ────────────────────────────────────────────────────────
  // The shipped pack, the pack amended by a rule of the consumer's own
  // (Lakshmi puja on whichever day holds the new moon at sunrise), and the
  // Nepal pack with a following rule of the consumer's own (two days after
  // Lakshmi puja), over 2024-10-10..11-03.
  const ownRule = <String, Object?>{
    'key': 'LAKSHMI_PUJA',
    'source': 'the tithi at sunrise',
    'month': 'masa.ASHWINA',
    'tithi': 'tithi.AMAVASYA',
    'at': {'window': 'SUNRISE'},
    'decide': <Object?>[],
    'otherwise': 'LATER',
  };
  // Two dated rules: the first of Kartik, and October's last Sunday.
  const ownDated = <Map<String, Object?>>[
    {
      'key': 'KARTIK_FIRST',
      'source': 'the first of Kartik',
      'civilDate': {'calendar': 'calendar.BIKRAM_SAMBAT', 'month': 7, 'day': 1},
    },
    {
      'key': 'LAST_SUNDAY',
      'source': "October's last Sunday",
      'civilWeekday': {
        'calendar': 'calendar.GREGORIAN',
        'month': 10,
        'weekday': 'vara.RAVIVARA',
        'nth': -1,
      },
    },
  ];
  // A rule kept on the tenth of Rabi II by the tabular Hijri calendar,
  // asked with the calendar moved a day toward a sighting.
  const ownHijri = <String, Object?>{
    'key': 'RABI_II_TENTH',
    'source': 'the tenth of Rabi II',
    'civilDate': {'calendar': 'calendar.HIJRI_TABULAR', 'month': 4, 'day': 10},
  };
  const ownFollowing = <String, Object?>{
    'key': 'TWO_AFTER',
    'source': 'two days after Lakshmi puja',
    'after': 'LAKSHMI_PUJA',
    'days': 2,
  };
  // One published set with each action, as every runner asks it: a SET
  // moving Lakshmi puja, a WITHDRAW, an ADD and a SET no occurrence takes.
  Map<String, Object?> day2024(int month, int day) => {
    'calendar': 'GREGORIAN',
    'year': 2024,
    'month': month,
    'day': day,
  };
  final publishedSet = <String, Object?>{
    'format': 'teistro.published/1',
    'publisher': 'a patro printed in Nepal',
    'id': 'np-2081',
    'version': 3,
    'entries': [
      {
        'action': 'SET',
        'rule': 'LAKSHMI_PUJA',
        'day': day2024(11, 2),
        'source': 'p. 1',
      },
      {
        'action': 'WITHDRAW',
        'rule': 'VIJAYA_DASHAMI',
        'day': day2024(10, 12),
        'source': 'p. 2',
      },
      {
        'action': 'ADD',
        'key': 'MINE',
        'day': day2024(10, 20),
        'names': {'en-Latn': 'Mine'},
        'source': 'p. 3',
      },
      {
        'action': 'SET',
        'rule': 'HOLIKA',
        'day': day2024(10, 25),
        'source': 'p. 4',
      },
    ],
  };
  // Two festival groups over Dharmasindhu's pack: the Navaratra, whose span
  // holds gap days, and the Deepavali.
  const ownGroups = <Map<String, Object?>>[
    {
      'key': 'NAVARATRA',
      'members': ['NAVARATRA_ARAMBHA', 'MAHA_NAVAMI', 'VIJAYA_DASHAMI'],
      'main': 'VIJAYA_DASHAMI',
      'source': 'a test',
    },
    {
      'key': 'DEEPAVALI',
      'members': ['LAKSHMI_PUJA', 'BALI_PRATIPADA', 'YAMA_DWITIYA'],
      'main': 'LAKSHMI_PUJA',
      'source': 'a test',
    },
  ];
  for (final (name, rules, published, hijriOffset, groups) in <
    (
      String,
      Object,
      List<Map<String, Object?>>,
      int?,
      List<Map<String, Object?>>,
    )
  >[
    ('shipped', FestivalPack.dharmasindhu, const [], null, const []),
    ('amended', [FestivalPack.dharmasindhu, ownRule], const [], null, const []),
    ('nepal', [FestivalPack.nepal, ownFollowing], const [], null, const []),
    ('dated', [FestivalPack.nepal, ...ownDated], const [], null, const []),
    ('hijri', [ownHijri], const [], 1, const []),
    ('published', FestivalPack.dharmasindhu, [publishedSet], null, const []),
    ('grouped', FestivalPack.dharmasindhu, const [], null, ownGroups),
  ]) {
    // The shipped pack is asked of the lean call, the others of the
    // almanac's: the two answer alike, so the report cannot tell.
    final festivals =
        name == 'shipped'
            ? geo.almanac.festivals(
              from: Calendar.gregorian.date(2024, 10, 10),
              to: Calendar.gregorian.date(2024, 11, 3),
              place: place,
              utcOffsetSeconds: 20700,
              festivals: FestivalRequest(
                rules: rules,
                published: published,
                hijriOffset: hijriOffset,
              ),
            )
            : geo.almanac
                .of(
                  from: Calendar.gregorian.date(2024, 10, 10),
                  to: Calendar.gregorian.date(2024, 11, 3),
                  place: place,
                  utcOffsetSeconds: 20700,
                  festivals: FestivalRequest(
                    rules: rules,
                    published: published,
                    hijriOffset: hijriOffset,
                    groups: groups,
                  ),
                )
                .festivals!;
    putFestivals('festivals-$name', festivals);
  }
  // A month the test provider's 2023 doubles: a monthly rule kept in its
  // adhika month says which month rule placed it (SR-93).
  putFestivals(
    'festivals-malamasa',
    geo.almanac.festivals(
      from: Calendar.gregorian.date(2023, 8, 20),
      to: Calendar.gregorian.date(2023, 9, 10),
      place: place,
      utcOffsetSeconds: 20700,
      festivals: const FestivalRequest(rules: FestivalPack.dharmasindhu),
    ),
  );
  // `festivals.observer` (festival-traditions.md): the Vaishnava's Ekadashi
  // alone of Dharmasindhu's three, by the setting alone.
  final vaishnava = teistro.context(
    profile: 'parashari-classical',
    testProvider: true,
    settings: {
      'festivals': {'observer': 'VAISHNAVA'},
    },
  );
  final kept = vaishnava.almanac.festivals(
    from: Calendar.gregorian.date(2024, 10, 10),
    to: Calendar.gregorian.date(2024, 11, 3),
    place: place,
    utcOffsetSeconds: 20700,
    festivals: FestivalRequest(rules: FestivalPack.dharmasindhu),
  );
  put(
    'festivals-observer',
    kept.ekadashis
        .map((f) => '${f.rule} ${f.day.month}-${f.day.day}')
        .join(','),
  );
  vaishnava.dispose();

  // ── The lunar years ─────────────────────────────────────────────────
  // 2024-03-20..04-20 holds a Chaitra Shukla Pratipada: two years, their
  // bounds and their Jovian years.
  final years =
      geo.almanac
          .of(
            from: Calendar.gregorian.date(2024, 3, 20),
            to: Calendar.gregorian.date(2024, 4, 20),
            place: place,
            utcOffsetSeconds: 20700,
            years: true,
          )
          .years!;
  put('years-count', years.value.length);
  put('years-hash', years.provenance.contentHash);
  for (final (k, year) in years.value.indexed) {
    put(
      'years-$k',
      [
        year.samvatsara.fullKey,
        year.count,
        year.vikrama,
        year.shaka,
        year.kali,
        year.viraNirvana,
        number(year.opened),
        number(year.began),
        number(year.ended),
        year.lupta?.fullKey ?? '-',
      ].join(' '),
    );
    put(
      'years-$k-jovian',
      listed([
        for (final jovian in year.jovian)
          '${jovian.member.fullKey}:${jovian.count}:${number(jovian.from)}',
      ]),
    );
    put(
      'years-$k-rulers',
      listed([
        for (final ruler in year.rulers)
          '${ruler.office.fullKey}:${number(ruler.event)}:'
              '${[for (final r in ruler.readings) '${r.rule.fullKey}=${r.lord.fullKey}'].join(',')}',
      ]),
    );
  }

  // ── The Nepal Sambat dates ─────────────────────────────────────────
  // 2024-10-30..11-03 holds Kartika's new moon, where the year turns.
  final nepalSambat =
      geo.almanac
          .of(
            from: Calendar.gregorian.date(2024, 10, 30),
            to: Calendar.gregorian.date(2024, 11, 3),
            place: place,
            utcOffsetSeconds: 20700,
            nepalSambat: true,
          )
          .nepalSambat!;
  put('nepal-sambat-hash', nepalSambat.provenance.contentHash);
  put(
    'nepal-sambat',
    listed([
      for (final d in nepalSambat.value)
        '${d.year}:${d.month}:${d.kind.key}:${d.paksha.fullKey}:${d.day}',
    ]),
  );

  // The day's sky over two days, at an hour's step.
  final sky =
      geo.almanac
          .of(
            from: Calendar.gregorian.date(2024, 10, 30),
            to: Calendar.gregorian.date(2024, 10, 31),
            place: place,
            utcOffsetSeconds: 20700,
            sky: true,
            skyStepMinutes: 60,
          )
          .sky!;
  put('day-sky-hash', sky.provenance.contentHash);
  put(
    'day-sky',
    listed([
      for (final d in sky.value)
        '${d.sun.state}:${d.sun.track.length}:${d.moon.state}:${d.moon.track.length}',
    ]),
  );

  // The rashifal batch every runner sends: a week read at sunrise with the
  // baseline's weekly scores, and a day read at 06:00 reporting only Mars's
  // and Saturn's events; both with each sign's plan.
  String ymd(CalendarDate day) => '${day.year}-${day.month}-${day.day}';
  final rashifal = geo.chart.rashifalMany(
    [
      RashifalRequest(
        first: Calendar.gregorian.date(2024, 6, 17),
        last: Calendar.gregorian.date(2024, 6, 23),
        place: place,
        utcOffsetSeconds: 20700,
      ),
      RashifalRequest(
        first: Calendar.gregorian.date(2024, 6, 17),
        place: place,
        utcOffsetSeconds: 20700,
        snapshot: const AtClock(hour: 6),
        events: const [Graha.mars, Graha.saturn],
      ),
    ],
    baseline: BaselinePeriod.weekly,
    plans: true,
  );
  put('rashifal-hash', rashifal.provenance.inputHash);
  for (final (n, answer) in rashifal.value.indexed) {
    final period = answer.period;
    put(
      'rashifal-$n-period',
      '${ymd(period.first)} ${ymd(period.last)} ${ymd(period.reference)} '
          '${number(period.instant)}',
    );
    final limbs = period.panchanga;
    put(
      'rashifal-$n-panchanga',
      '${limbs.tithi.fullKey} ${limbs.yoga.fullKey} ${limbs.muhurtaYogas}',
    );
    for (final (g, transit) in period.transits.indexed) {
      put(
        'rashifal-$n-transit-$g',
        '${transit.sign.fullKey} ${number(transit.degrees)} '
            '${flag(period.retrograde[g])}',
      );
    }
    for (final (r, reading) in period.readings.indexed) {
      final saturn = reading.saturn;
      final verdicts = [
        for (final g in reading.gochar.grahas) g.verdict.key,
      ].join(',');
      put(
        'rashifal-$n-$r',
        '${reading.rashi.fullKey} ${saturn.house} '
            '${saturn.sadeSati?.key ?? '-'} ${flag(saturn.spell)} $verdicts '
            '${reading.events.length}',
      );
      for (final (k, event) in reading.events.indexed) {
        final hit = event.hit;
        final kind = switch (hit.event) {
          SignIngress() => 'SIGN_INGRESS',
          Station() => 'STATION',
          _ => 'OTHER',
        };
        put(
          'rashifal-$n-$r-event-$k',
          '${number(hit.instant)} ${hit.graha.fullKey} $kind '
              '${event.sign.fullKey} ${event.house} ${flag(event.goodHouse)}',
        );
      }
      if (answer.baseline case final scores?) {
        final score = scores[r];
        final named = [
          for (final k in score.keyInfluences)
            '${k.graha.fullKey}:${k.house}:${k.verdict.key}',
        ];
        final lucky = score.lucky;
        put(
          'rashifal-$n-$r-baseline',
          '${score.overall} ${[for (final a in score.areas) a.score].join(',')} '
              '${named.isEmpty ? 'none' : named.join(',')} ${lucky.colour.key} '
              '${lucky.number} ${lucky.day.fullKey} ${lucky.direction.fullKey} '
              '${score.band.fullKey}',
        );
      }
      if (answer.plans case final plans?) {
        putPlan(geo, 'rashifal-$n-$r-plan', plans[r]);
      }
    }
  }

  // The Pancha Pakshi requests every runner sends, at Madras: a native by
  // birth star in the dark half under Pulippani's lengths and relations
  // over two days, and a bird named outright under the defaults for one.
  final madras = Observer(
    latitudeDeg: Latitude(13.0827),
    longitudeDeg: Longitude(80.2707),
    altitudeM: Altitude(6),
  );
  final pakshi = [
    geo.almanac.pakshi(
      from: Calendar.gregorian.date(1984, 10, 30),
      to: Calendar.gregorian.date(1984, 10, 31),
      place: madras,
      utcOffsetSeconds: 19800,
      native: const PakshiNative.star(
        Nakshatra.uttaraAshadha,
        Paksha.krishna,
        rule: PakshiBirthRule.byPaksha,
      ),
      rules: const PakshiRules(
        subs: PakshiSubLengths.pulippani,
        relations: PakshiRelations.pulippani,
      ),
    ),
    geo.almanac.pakshi(
      from: Calendar.gregorian.date(1991, 5, 21),
      place: madras,
      utcOffsetSeconds: 19800,
      native: const PakshiNative.bird(PakshiBird.owl),
    ),
  ];
  for (final (r, days) in pakshi.indexed) {
    put('pakshi-$r-hash', days.provenance.inputHash);
    for (final (n, one) in days.value.indexed) {
      final key = 'pakshi-$r-$n';
      final read = one.reading;
      if (read == null) {
        put(key, '${ymd(one.date)} none');
        continue;
      }
      final day = read.day;
      put(
        key,
        '${ymd(one.date)} ${day.vara.fullKey} ${day.paksha.fullKey} '
        '${number(day.sunrise)} ${number(day.sunset)} ${number(day.nextSunrise)} '
        '${read.bird.key} ${read.deathBird.key} ${read.deadToday} '
        '${read.eaters.map((b) => b.key).join(',')}',
      );
      for (final (k, yama) in read.yamas.indexed) {
        final subs = yama.subs.map(
          (s) =>
              '${s.activity.key}:${s.owner.key}:${s.share}:${s.ownerIs.key}:'
              '${number(s.span.to)}',
        );
        put(
          '$key-yama-$k',
          '${yama.half.key} ${yama.yama} ${number(yama.span.from)} '
              '${number(yama.span.to)} ${yama.activity.key} ${yama.quality.key} '
              '${subs.join(',')}',
        );
      }
    }
  }

  // The rites and the Tibetan year.
  putRites(geo);

  // The studies every runner sends (`03-design/research.md`): eight births
  // at Kathmandu a few years apart, the shipped yogas as the predicates,
  // compared by alternate labels, read against their own recombined
  // population, each delivered by the Vimshottari at an event of its life
  // under the age shuffle, and compared again inside two strata of four.
  final kathmandu = Observer(
    latitudeDeg: Latitude(27.7172),
    longitudeDeg: Longitude(85.324),
    altitudeM: Altitude(0),
  );
  final births = [
    for (var i = 0; i < 8; i++)
      ResearchBirth(
        instant: 2447000.25 + 977.3 * i,
        place: kathmandu,
        utcOffsetSeconds: 20700,
      ),
  ];
  const yogas = RuleRequest(shipped: [ShippedRules.yogas]);
  final groups = ResearchDesign(groups: [for (var i = 0; i < 8; i++) i % 2]);
  String optional(double? value) => value == null ? 'none' : number(value);
  String counted(List<ResearchGroupCount> counts) => counts
      .map((c) => '${c.present}:${c.absent}:${c.unreadable}:${c.unstable}')
      .join(',');
  void putTested(String name, ResearchTested answer) {
    put('research-$name-hash', answer.provenance.inputHash);
    put(
      'research-$name-test',
      '${answer.permutations} ${number(answer.resolution)} ${answer.enumerated} ${answer.shuffle}',
    );
    for (final (k, r) in answer.rows.indexed) {
      put(
        'research-$name-row-$k',
        '${r.predicate} ${counted(r.counts)} ${optional(r.observed)} '
            '${r.p.exceed} ${number(r.p.value)} ${number(r.adjusted.maxT)} '
            '${number(r.adjusted.holm)} ${number(r.adjusted.bh)} '
            '${optional(r.exact)} ${optional(r.effect?.riskDifference.estimate)} '
            '${optional(r.expected?.expected)} '
            '${optional(r.effect?.pooled?.riskRatio?.estimate)} '
            '${optional(r.effect?.pooled?.oddsRatio?.estimate)} '
            '${optional(r.effect?.pooled?.homogeneityP)}',
      );
    }
  }

  final table = geo.research.counts(
    births: births,
    rules: yogas,
    holds: ResearchHolds.formed,
    design: groups,
  );
  put('research-counts-hash', table.provenance.inputHash);
  for (final (k, r) in table.rows.indexed) {
    put('research-counts-row-$k', '${r.predicate} ${counted(r.counts)}');
  }
  putTested(
    'compare',
    geo.research.compare(
      births: births,
      rules: yogas,
      design: groups,
      test: ResearchGroupTest(
        seed: BigInt.from(5),
        permutations: 199,
        contrast: const ResearchContrast.caseVsRest(1),
        alpha: 0.05,
      ),
    ),
  );
  putTested(
    'expected',
    geo.research.expected(
      births: births,
      rules: yogas,
      control: ResearchControl(seed: BigInt.from(4), replicates: 3),
    ),
  );
  putTested(
    'timed',
    geo.research.timed(
      subjects: [
        for (final (i, birth) in births.indexed)
          ResearchSubject(
            birth: birth,
            event: birth.instant + 9000.5 + 211 * i,
          ),
      ],
      rules: yogas,
      dasha: DashaSystem.vimshottari,
      shuffle: ResearchEventShuffle.agesAtEvent,
      test: ResearchEventTest(seed: BigInt.from(3), permutations: 49),
    ),
  );
  putTested(
    'matched',
    geo.research.timed(
      subjects: [
        for (final (i, birth) in births.indexed)
          ResearchSubject(
            birth: birth,
            event: birth.instant + 9000.5 + 211 * i,
          ),
      ],
      rules: yogas,
      dasha: DashaSystem.vimshottari,
      shuffle: ResearchEventShuffle.selfMatched,
      referents: const ResearchReferents(windowDays: 365.25, stepDays: 30),
      test: ResearchEventTest(seed: BigInt.from(7), permutations: 99),
    ),
  );
  putTested(
    'strata',
    geo.research.compare(
      births: births,
      rules: yogas,
      design: ResearchDesign(
        groups: groups.groups,
        strata: [for (var i = 0; i < 8; i++) i ~/ 4],
      ),
      test: ResearchGroupTest(
        seed: BigInt.from(6),
        permutations: 199,
        contrast: const ResearchContrast.caseVsRest(1),
      ),
    ),
  );
  geo.dispose();

  // ── The Black Moon Lilith ────────────────────────────────────────────
  // The osculating apogee of two charts over the built-in sky, which the
  // test provider cannot place: every column moves, and a wrong stride
  // shows (`03-design/lilith.md`).
  // Both packs, signed by the gate over this build's sky
  // (`03-design/change-packs.md`): each loaded and named, and a day read
  // from them the day computed.
  Uint8List packFile(String name) =>
      File(
        '${Platform.environment['TEISTRO_PARITY_PACKS']}/$name',
      ).readAsBytesSync();
  Context packSky() => teistro.context(
    profile: 'nepali-drik',
    ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
  );
  String packDay(Context sky) =>
      sky.almanac
          .day(
            date: Calendar.gregorian.date(2026, 11, 1),
            place: place,
            utcOffsetSeconds: 20700,
          )
          .provenance
          .contentHash;
  final publisher = packFile('publisher.key');
  final computed = packSky();
  final packed = packSky();
  try {
    final swapped = packed.almanac.loadChangePack(
      packFile('change.pack'),
      packFile('sunrise.sig'),
      publisher,
    );
    put('packs-swapped', swapped.hash);
  } on TeistroException catch (error) {
    put('packs-swapped', 'refused ${error.field}');
  }
  final change = packed.almanac.loadChangePack(
    packFile('change.pack'),
    packFile('change.sig'),
    publisher,
  );
  put(
    'packs-change',
    '${change.run.from} ${change.run.to} ${change.sky} ${change.hash}',
  );
  final suns = packed.almanac.loadSunrisePack(
    packFile('sunrise.pack'),
    packFile('sunrise.sig'),
    publisher,
  );
  put(
    'packs-sunrise',
    '${suns.run.from} ${suns.run.to} ${suns.places} ${suns.sky} ${suns.hash}',
  );
  put(
    'packs-day',
    packDay(packed) == packDay(computed) ? 'as computed' : 'another day',
  );
  computed.dispose();
  packed.dispose();
  // A signed one-zone pack of an imagined release, so a provenance naming
  // it can only have come from the pack (`03-design/zone-packs.md`).
  final zoned = teistro.context(
    profile: 'nepali-drik',
    ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
  );
  Uint8List unhex(String text) => Uint8List.fromList([
    for (var at = 0; at < text.length; at += 2)
      int.parse(text.substring(at, at + 2), radix: 16),
  ]);
  String zonesLine(ZoneDatabase zones) =>
      '${zones.source} ${zones.version} ${zones.zones} ${zones.bundled}';
  put('time-zone-database', zonesLine(zoned.time.zoneDatabase()));
  // Two Kathmandu noons on its zone, before the pack replaces the database:
  // 1985 on +05:30 and 2026 on +05:45, each chart its own.
  final zonedCharts = zoned.chart.foundMany(
    instants: <double>[2446217.770833, 2461192.760417],
    place: place,
    zone: ianaZone('Asia/Kathmandu'),
  );
  final stated = zonedCharts.provenance.time.clock!;
  final offsets = [
    for (final chart in zonedCharts.each) chart.utcOffsetSeconds,
  ].join(' ');
  put('chart-in-zone', '$offsets ${stated.offset} ${stated.tzdbVersion}');
  put(
    'almanac-packs-held',
    '${zoned.almanac.changePack()?.hash ?? 'none'} '
        '${zoned.almanac.sunrisePack()?.hash ?? 'none'}',
  );
  final loaded = zoned.time.loadZones(
    Uint8List.fromList(
      utf8.encode(
        r'{"format":"teistro.zones/1","version":"2099a","zones":{"Asia/Kathmandu":"VFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAEAAAAAAAAAVFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAAAAAwAAABD/////ofJ9hAAAAAAeGDCoAQIAAE/8AAAAAE1YAAQAAFDcAApMTVQAKzA1MzAAKzA1NDUACjwrMDU0NT4tNTo0NQo="},"links":{"Asia/Katmandu":"Asia/Kathmandu"}}',
      ),
    ),
    unhex(
      '73a4a729d2d30fdf174da7411bf20d8ff297231d816d0004b7435b6e7b70449d2e128616f7fb7cdcb2d6d0aecab2e1a287f806da782520c99bfe770dd0b9b406',
    ),
    unhex('ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c'),
    atLeast: '2099a',
  );
  put('time-zone-pack', zonesLine(loaded));
  final november = Calendar.gregorian.date(2026, 11, 1);
  final clock =
      zoned.almanac
          .inZone(
            from: november,
            to: november,
            place: place,
            zone: ianaZone('Asia/Kathmandu'),
          )
          .provenance
          .time
          .clock!;
  put(
    'almanac-in-zone',
    '${clock.offset} ${clock.abbreviation} ${clock.tzdbVersion}',
  );
  final changes = zoned.almanac.changes(
    ChangesRequest(
      first: const DayAsked(year: 2026, month: 11, day: 1),
      last: const DayAsked(year: 2026, month: 11, day: 2),
      latitudeDeg: place.latitudeDeg,
      longitudeDeg: place.longitudeDeg,
      altitudeM: place.altitudeM,
      utcOffsetSeconds: 20700,
    ),
  );
  final point = changes.points.first;
  put(
    'almanac-changes',
    '${changes.points.length} ${point.kind.key} ${point.from} ${point.to}',
  );
  // November 2026's calendar cells (`03-design/month-cells.md`).
  final cells =
      zoned.almanac
          .cells(
            CellsRequest(
              first: const DayAsked(year: 2026, month: 11, day: 1),
              last: const DayAsked(year: 2026, month: 11, day: 30),
              latitudeDeg: place.latitudeDeg,
              longitudeDeg: place.longitudeDeg,
              altitudeM: place.altitudeM,
              utcOffsetSeconds: 20700,
            ),
          )
          .cells;
  int ofKind(CellKind kind) => cells.where((cell) => cell.kind == kind).length;
  put(
    'almanac-cells',
    '${cells.length} ${cells.first.tithi.fullKey} ${cells.first.kind.key} '
        '${ofKind(CellKind.kshaya)} ${ofKind(CellKind.vriddhi)} '
        '${cells.fold<int>(0, (sum, cell) => sum + cell.ends.length)}',
  );
  zoned.dispose();

  final western = teistro.context(
    profile: 'western-tropical-default',
    ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
  );
  final held = western.chart.foundMany(
    instants: const [2451545.0, 2460676.5],
    place: place,
    utcOffsetSeconds: 20700,
    lilith: Lilith.osculating,
  );
  for (final (at, chart) in held.each.indexed) {
    put('lilith-$at', lilithLine(chart.lilith));
  }
  western.dispose();

  // ── The sky view ─────────────────────────────────────────────────────
  // Kathmandu at 18:00 UTC on 31 October 2026 over the built-in sky
  // (`03-design/sky-view.md`): the hash, each list's length, the Moon and
  // the ascendant.
  final skyContext = teistro.context(
    profile: 'nepali-drik',
    ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
  );
  final skyView = skyContext.almanac.skyView(at: 2461345.25, place: place);
  skyContext.dispose();
  put('sky-view-hash', skyView.provenance.contentHash);
  put(
    'sky-view-count',
    '${skyView.value.grahas.length} ${skyView.value.stars.length} '
        '${skyView.value.ecliptic.length} ${skyView.value.horizon.length}',
  );
  final skyMoon = skyView.value.graha(Graha.moon)!;
  put(
    'sky-view-moon',
    '${number(skyMoon.altitudeDeg)} ${number(skyMoon.refractedAltitudeDeg)} '
        '${number(skyMoon.azimuthDeg)}',
  );
  final skyAscendant = skyView.value.ecliptic.firstWhere(
    (EclipticPoint point) => point.kind == 'ASCENDANT',
  );
  put(
    'sky-view-ascendant',
    '${number(skyAscendant.longitudeDeg)} ${number(skyAscendant.azimuthDeg)}',
  );

  // ── The sky pose ─────────────────────────────────────────────────────
  // The same sky through a phone's camera facing east-south-east, tipped up
  // and turned (`03-design/sky-pose.md`): the hash, the vertical field, how
  // many of each list are in view, the Moon's placement and the ascendant's.
  final poseContext = teistro.context(
    profile: 'nepali-drik',
    ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
  );
  final skyPose = poseContext.almanac.skyPose(
    at: 2461345.25,
    place: place,
    pose: const DevicePose(
      azimuthDeg: 100,
      altitudeDeg: 25,
      rollDeg: -12,
      horizontalFovDeg: 66,
      aspectRatio: 0.5625,
    ),
  );
  poseContext.dispose();
  put('sky-pose-hash', skyPose.provenance.contentHash);
  put('sky-pose-vertical', number(skyPose.value.verticalFovDeg));
  final poseScreen = skyPose.value.screen;
  int inView(List<ScreenPlacement> list) =>
      list.where((one) => one.inView).length;
  String placement(ScreenPlacement one) =>
      '${one.inView} ${one.x == null ? 'null' : number(one.x!)} '
      '${one.y == null ? 'null' : number(one.y!)} ${number(one.offAxisDeg)}';
  put(
    'sky-pose-in-view',
    '${inView(poseScreen.grahas)} ${inView(poseScreen.stars)} '
        '${inView(poseScreen.ecliptic)} ${inView(poseScreen.horizon)}',
  );
  put(
    'sky-pose-moon',
    placement(
      poseScreen.grahas[skyPose.value.sky.grahas.indexWhere(
        (one) => one.graha == Graha.moon,
      )],
    ),
  );
  put('sky-pose-ascendant', placement(skyPose.value.ascendant()!.$2));

  // ── The panchanga's own longitudes ───────────────────────────────────
  // Two instants in Kathmandu over the built-in sky
  // (`03-design/panchanga-reach.md` §3): the hash, then each instant's
  // Sun, Moon, elongation and yoga sum, and its tithi, nakshatra and yoga.
  final reachContext = teistro.context(
    profile: 'nepali-drik',
    ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
  );
  final limbAngles = reachContext.almanac.limbAngles(
    place: place,
    instants: const [2461345.25, 2461360.5],
  );
  put('limb-angles-hash', limbAngles.provenance.contentHash);
  put('limb-angles-count', '${limbAngles.value.length}');
  for (final (n, angles) in limbAngles.value.indexed) {
    put(
      'limb-angles-$n',
      '${number(angles.sunDeg)} ${number(angles.moonDeg)} '
          '${number(angles.elongationDeg)} ${number(angles.yogaDeg)} '
          '${angles.tithi.key} ${angles.nakshatra.key} ${angles.yoga.key}',
    );
  }

  // ── The season's blackouts ───────────────────────────────────────────
  // Chaturmas, the malmas and Kharmas over 2026 by `nepali-drik`, days
  // read at +05:45 (`03-design/panchanga-reach.md` §2): the hash, then each
  // blackout's kind and bounds.
  final season = reachContext.almanac.blackouts(
    from: Calendar.gregorian.date(2026, 1, 1),
    to: Calendar.gregorian.date(2026, 12, 31),
    utcOffsetSeconds: 20700,
    kinds: const [
      BlackoutKind.chaturmas,
      BlackoutKind.adhikaMasa,
      BlackoutKind.kharmas,
    ],
  );
  reachContext.dispose();
  put('blackouts-hash', season.provenance.contentHash);
  put('blackouts-count', '${season.value.length}');
  for (final (n, closed) in season.value.indexed) {
    put(
      'blackouts-$n',
      '${closed.kind.key} ${number(closed.at.from)} ${number(closed.at.to)}',
    );
  }

  // ── The moonrise convention ──────────────────────────────────────────
  // Kathmandu on 5 January 2026 over the built-in sky under nepali-drik
  // (SR-102, SR-113): the day opens at the disc's centre with refraction
  // while the Moon rises by the upper limb; then the Moon asked for the
  // centre too, and both under the horizon model's refracted dip.
  for (final (name, moonSettings) in <(String, Map<String, Object?>)>[
    ('own', {}),
    (
      'centre',
      {
        'day': {
          'moonrise': {'kind': 'NAMED', 'which': 'CENTRE_REFRACTION'},
        },
      },
    ),
    (
      'dipped',
      {
        'day': {
          'horizon': {'dip': 'REFRACTED'},
        },
      },
    ),
  ]) {
    final moonSky = teistro.context(
      profile: 'nepali-drik',
      settings: moonSettings,
      ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
    );
    final moonDays = moonSky.almanac.of(
      from: Calendar.gregorian.date(2026, 1, 5),
      to: Calendar.gregorian.date(2026, 1, 5),
      place: place,
      utcOffsetSeconds: 20700,
    );
    final moonDay = moonDays.each.first;
    final rises = moonDay.moonEvents.where((event) => event.rise);
    put(
      'moonrise-$name',
      '${number(moonDay.day.sunrise)} ${number(rises.isEmpty ? 0 : rises.first.instant)}',
    );
    moonSky.dispose();
  }
  // ── The settings explained and compared ──────────────────────────────
  // `nepali-drik` with the node patched per call, every knob explained, and
  // the knobs on which the committee's profile and `nepali-drik` part
  // (`03-design/settings-and-profiles.md` §3.5).
  final drik = teistro.context(profile: 'nepali-drik');
  final mean = drik.withSettings({
    'frame': {'node': 'MEAN'},
  });
  final explained = mean.explainSettings();
  mean.dispose();
  KnobExplained knob(String name) =>
      explained.knobs.firstWhere((one) => one.knob == name);
  final settingsNode = knob('frame.node');
  final settingsCentre = knob('frame.centre');
  final cited = explained.knobs.where((one) => one.citation != null).length;
  put(
    'settings-explain',
    '${explained.knobs.length} $cited ${settingsNode.layer} '
        '${settingsCentre.layer} ${settingsCentre.profile ?? '-'}',
  );
  put('settings-explain-hash', explained.settingsHash);
  put('settings-explain-effect', settingsNode.effect);
  final committee = teistro.context(profile: 'nepali-committee');
  final parted = committee.diffSettings(drik);
  committee.dispose();
  drik.dispose();
  put(
    'settings-diff',
    parted.knobs.map((one) => '${one.knob}:${one.moves}').join(','),
  );
  // The range as data (SR-136).
  final rangeSky = teistro.context(
    profile: 'nepali-drik',
    ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
  );
  final range = rangeSky.coverage();
  rangeSky.dispose();
  String rangeDay(DateTime date) =>
      '${date.year}-${date.month.toString().padLeft(2, '0')}-'
      '${date.day.toString().padLeft(2, '0')}';
  final rangeTable = range.bikramSambat;
  final rangeSets = range.holidays
      .map((one) => '${one.set}:${one.years.join('+')}')
      .join(',');
  put(
    'coverage',
    '${rangeDay(range.ephemeris!.first)} '
        '${rangeDay(range.ephemeris!.last)} ${rangeTable.firstYear} '
        '${rangeTable.lastYear} ${rangeTable.officialFirstYear} '
        '${rangeTable.officialLastYear} $rangeSets',
  );

  // ── The eclipses ─────────────────────────────────────────────────────
  // September 2025 at Kathmandu over the built-in sky, which the test
  // provider cannot complete: a total lunar eclipse seen whole and a
  // partial solar one the place does not see (`03-design/eclipses.md`).
  final builtin = teistro.context(
    profile: 'nepali-drik',
    ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
  );
  // ── The lagna table and the homa ahuti ───────────────────────────────
  // 15 June 2025 at Kathmandu over the same sky, each sign's span
  // (`03-design/amrit-kalam-and-lagnas.md` §2) and each graha's share
  // (crux C751).
  final lagnaDay = builtin.almanac.day(
    date: Calendar.gregorian.date(2025, 6, 15),
    place: place,
    utcOffsetSeconds: 20700,
    lagnas: true,
    homaAhuti: true,
  );
  final spanTables = <String, List<(String, Span<Object>)>>{
    'lagnas': [for (final s in lagnaDay.lagnas) (s.member.fullKey, s)],
    'homa-ahuti': [for (final s in lagnaDay.homaAhuti) (s.member.fullKey, s)],
  };
  put('lagnas-count', spanTables['lagnas']!.length);
  put('homa-ahuti-count', spanTables['homa-ahuti']!.length);
  for (final MapEntry(key: name, value: table) in spanTables.entries) {
    for (final (j, (member, span)) in table.indexed) {
      put(
        '$name-$j',
        [
          member,
          number(span.whole.from),
          number(span.whole.to),
          number(span.inside.from),
          number(span.inside.to),
        ].join(' '),
      );
    }
  }
  // ── The day's markers ────────────────────────────────────────────────
  // 11 June 2025 at Kathmandu over the same sky, the full Moon passing
  // from Jyeshtha in Scorpio to Mula (`03-design/day-markers.md` §3): the
  // members only.
  final markedDay = builtin.almanac
      .of(
        from: Calendar.gregorian.date(2025, 6, 11),
        to: Calendar.gregorian.date(2025, 6, 11),
        place: place,
        utcOffsetSeconds: 20700,
        markers: true,
        gowri: true,
        velas: true,
        uncertainty: true,
      )
      .at(0);
  put(
    'markers',
    [for (final s in markedDay.markers) s.member.fullKey].join(' '),
  );
  put('gowri', [for (final p in markedDay.gowri) p.gowri.fullKey].join(' '));
  put('velas', [for (final p in markedDay.velas) p.vela.fullKey].join(' '));
  final band = markedDay.uncertainty!;
  put('uncertainty.band', band.band.key);
  // Each number its own line, so it is compared as a number.
  put('uncertainty.delta-t', number(band.deltaTSeconds));
  put('uncertainty.limbs', numberOrDash(band.limbsSeconds));
  put('uncertainty.sunrise', numberOrDash(band.sunriseSeconds));
  put('uncertainty.moonrise', numberOrDash(band.moonriseSeconds));
  // Ashwini's navatara chakra, every row `star:tara:round:special`
  // (`03-design/navatara-chakra.md`).
  put(
    'navatara',
    [
      for (final row in ctx.almanac.navatara(Nakshatra.ashwini))
        '${row.nakshatra.fullKey}:${row.tara.key}:${row.cycle}:'
            '${row.special?.key ?? '-'}',
    ].join(' '),
  );
  // The gloss's 29 by 7 hastas under Muhurta Chintamani and Samarangana:
  // each quantity `QUANTITY:count`, the vyaya's kind, the tara, then each
  // clause `CLAUSE:holds` (`03-design/aayadi.md`).
  for (final (line, system, owner) in [
    ('aayadi_chintamani', AayadiSystem.chintamani, Nakshatra.anuradha),
    ('aayadi_samarangana', AayadiSystem.samarangana, Nakshatra.bharani),
  ]) {
    final reading = ctx.almanac.aayadi(system, 29, 7, owner: owner);
    put(
      line,
      [
        for (final reckoned in reading.quantities)
          '${reckoned.quantity.key}:${reckoned.count}',
        'vyaya:${reading.vyaya?.fullKey ?? '-'}',
        'tara:${reading.tara?.key ?? '-'}',
        for (final judged in reading.clauses)
          '${judged.clause.key}:${judged.holds}',
      ].join(' '),
    );
  }
  final eclipses =
      builtin.almanac
          .of(
            from: Calendar.gregorian.date(2025, 9, 1),
            to: Calendar.gregorian.date(2025, 9, 30),
            place: place,
            utcOffsetSeconds: 20700,
            eclipses: true,
          )
          .eclipses!;
  builtin.dispose();
  String moment(EclipseMoment? m) =>
      m == null ? '-' : '${number(m.at)}@${number(m.altitudeDeg)}';
  String seen(EclipseSeen? s) =>
      s == null ? '-' : '${number(s.from)}..${number(s.to)}';
  put('eclipses-hash', eclipses.provenance.contentHash);
  put(
    'eclipses-count',
    '${eclipses.value.lunar.length} ${eclipses.value.solar.length}',
  );
  for (final (k, LunarEclipseHere(:eclipse, :here, :vedha))
      in eclipses.value.lunar.indexed) {
    final c = eclipse.contacts;
    put(
      'eclipses-lunar-$k',
      [
        eclipse.kind.fullKey,
        eclipse.shadow.key,
        number(eclipse.greatest),
        number(eclipse.gamma),
        number(eclipse.umbralMagnitude),
        number(eclipse.penumbralMagnitude),
      ].join(' '),
    );
    put(
      'eclipses-lunar-$k-contacts',
      [c.p1, c.u1, c.u2, c.u3, c.u4, c.p4].map(numberOrDash).join(' '),
    );
    put(
      'eclipses-lunar-$k-here',
      [
        for (final m in [
          here.p1,
          here.u1,
          here.u2,
          here.greatest,
          here.u3,
          here.u4,
          here.p4,
        ])
          moment(m),
        seen(here.seen),
        seen(here.umbralSeen),
      ].join(' '),
    );
    final lunarLargest = here.seenMaximum;
    put(
      'eclipses-lunar-$k-seen-maximum',
      [
        lunarLargest.why.key,
        moment(lunarLargest.moment),
        numberOrDash(lunarLargest.umbralMagnitude),
        numberOrDash(lunarLargest.penumbralMagnitude),
      ].join(' '),
    );
    put('eclipses-lunar-$k-vedha', seen(vedha));
  }
  for (final (k, SolarEclipseHere(:eclipse, :here, :vedha))
      in eclipses.value.solar.indexed) {
    put(
      'eclipses-solar-$k',
      [
        eclipse.kind.fullKey,
        number(eclipse.greatest),
        number(eclipse.gamma),
        number(eclipse.magnitude),
        number(eclipse.latitude),
        number(eclipse.longitude),
      ].join(' '),
    );
    put(
      'eclipses-solar-$k-here',
      here == null
          ? '-'
          : [
            here.kind.fullKey,
            number(here.magnitude),
            number(here.obscuration),
            for (final m in [
              here.first,
              here.second,
              here.third,
              here.fourth,
              here.maximum,
            ])
              moment(m),
            seen(here.seen),
          ].join(' '),
    );
    final solarLargest = here?.seenMaximum;
    put(
      'eclipses-solar-$k-seen-maximum',
      solarLargest == null
          ? '-'
          : [
            solarLargest.why.key,
            moment(solarLargest.moment),
            numberOrDash(solarLargest.magnitude),
            numberOrDash(solarLargest.obscuration),
          ].join(' '),
    );
    put('eclipses-solar-$k-vedha', seen(vedha));
  }

  // ── The surface's shape ───────────────────────────────────────────
  //
  // The lines above compare what the bindings ANSWER. These compare
  // where an operation LIVES: every key is the canonical
  // `area.operation` path, and the member each binding references beside
  // it is its own spelling of it. A binding that moved an operation to
  // another area, or renamed one, prints a key the others do not and the
  // gate fails — which is what `03-design/surface-areas.md` asks of this
  // runner, and what `check-parity` could not see before.
  //
  // In Dart a tear-off is resolved at compile time, so a member that
  // moved does not merely print `missing` here: the runner stops
  // building.
  for (final entry in <(String, Object?)>[
    ('calendar.date_of', ctx.calendar.dateOf),
    ('calendar.fixed_of', ctx.calendar.fixedOf),
    ('calendar.convert', ctx.calendar.convert),
    ('calendar.in_era', ctx.calendar.inEra),
    ('calendar.weekday_of', ctx.calendar.weekdayOf),
    ('calendar.month_length', ctx.calendar.monthLength),
    ('calendar.is_leap', ctx.calendar.isLeap),
    ('calendar.add', ctx.calendar.add),
    ('calendar.between', ctx.calendar.between),
    ('calendar.tibetan_year', ctx.calendar.tibetanYear),
    ('time.resolve', ctx.time.resolve),
    ('time.civil_of', ctx.time.civilOf),
    ('time.convert', ctx.time.convert),
    ('time.delta_t', ctx.time.deltaT),
    ('intl.locale', ctx.intl.locale),
    ('intl.render', ctx.intl.render),
    ('intl.has', ctx.intl.has),
    ('intl.transliterate', ctx.intl.transliterate),
    ('intl.entity', ctx.intl.entity),
    ('intl.messages', ctx.intl.messages),
    ('intl.load_pack', ctx.intl.loadPack),
    ('keys.id', ctx.keys.id),
    ('keys.name', ctx.keys.name),
    ('matching.naam', ctx.matching.naam),
    ('matching.band', ctx.matching.band),
    ('naming.syllables', ctx.naming.syllables),
    ('naming.read', ctx.naming.read),
    ('naming.check', ctx.naming.check),
    ('naming.of', ctx.naming.of),
    ('naming.load', ctx.naming.load),
    ('naming.suggest', ctx.naming.suggest),
    ('numerology.profile', ctx.numerology.profile),
    ('frame.canonical', ctx.frame.canonical),
    ('frame.pack', ctx.frame.pack),
    ('frame.unpack', ctx.frame.unpack),
    ('geo.load', ctx.geo.load),
    ('geo.resolve', ctx.geo.resolve),
    ('geo.search', ctx.geo.search),
    ('geo.reverse', ctx.geo.reverse),
    ('geo.names', ctx.geo.names),
    ('geo.place', ctx.geo.place),
    ('geo.list', ctx.geo.list),
    ('chart.layout', ctx.chart.layout),
    ('chart.found', ctx.chart.found),
    ('chart.found_many', ctx.chart.foundMany),
    ('chart.rashifal', ctx.chart.rashifal),
    ('chart.rashifal_many', ctx.chart.rashifalMany),
    ('chart.disagreements', ctx.chart.disagreements),
    ('chart.mundane', ctx.chart.mundane),
    ('chart.relocated', ctx.chart.relocated),
    ('chart.astrocartography', ctx.chart.astrocartography),
    ('almanac.of', ctx.almanac.of),
    ('almanac.festivals', ctx.almanac.festivals),
    ('almanac.disagreements', ctx.almanac.disagreements),
    ('almanac.digest', ctx.almanac.digest),
    ('almanac.festival_calendar', ctx.almanac.festivalCalendar),
    ('almanac.next', ctx.almanac.next),
    ('almanac.sentences', ctx.almanac.sentences),
    ('almanac.anniversaries', ctx.almanac.anniversaries),
    ('almanac.occurrences', ctx.almanac.occurrences),
    ('almanac.festivalPack', ctx.almanac.festivalPack),
    ('almanac.day', ctx.almanac.day),
    ('almanac.pakshi', ctx.almanac.pakshi),
    ('almanac.sankalpa', ctx.almanac.sankalpa),
    ('almanac.sankalpa_words', ctx.almanac.sankalpaWords),
    ('almanac.ashauch', ctx.almanac.ashauch),
    ('almanac.first_year', ctx.almanac.firstYear),
    ('almanac.navatara', ctx.almanac.navatara),
    ('almanac.aayadi', ctx.almanac.aayadi),
    ('almanac.published_reasons', ctx.almanac.publishedReasons),
    ('almanac.published_from_signed', ctx.almanac.publishedFromSigned),
    ('almanac.change_pack', ctx.almanac.changePack),
    ('almanac.load_change_pack', ctx.almanac.loadChangePack),
    ('almanac.sunrise_pack', ctx.almanac.sunrisePack),
    ('almanac.load_sunrise_pack', ctx.almanac.loadSunrisePack),
    ('almanac.changes', ctx.almanac.changes),
    ('almanac.cells', ctx.almanac.cells),
    ('almanac.in_zone', ctx.almanac.inZone),
    ('time.load_zones', ctx.time.loadZones),
    ('time.zone_database', ctx.time.zoneDatabase),
    ('research.counts', ctx.research.counts),
    ('research.compare', ctx.research.compare),
    ('research.expected', ctx.research.expected),
    ('research.timed', ctx.research.timed),
    ('engine.names', ctx.engine.names),
    ('engine.signature', ctx.engine.signature),
    ('engine.call', ctx.engine.call),
    ('engine.call_json', ctx.engine.callJson),
    ('engine.manifest', ctx.engine.manifest),
    ('engine.manifest_json', ctx.engine.manifestJson),
    ('(root).engine', ctx.engine),
    ('(root).positions', ctx.positions),
    ('(root).profile', ctx.profile),
    ('(root).settings', ctx.settings),
    ('(root).settings_json', ctx.settingsJson),
    ('(root).settings_hash', ctx.settingsHash),
    ('(root).dispose', ctx.dispose),
  ]) {
    put('surface.${entry.$1}', entry.$2 == null ? 'missing' : 'present');
  }

  // A varga scheme the settings choose (`03-design/varga-schemes.md`):
  // Kashinatha's hora for the D2, and a consumer's broken row refused with
  // its field in the message.
  final hora = teistro.context(
    testProvider: true,
    settings: {
      'vargas': {
        'schemes': {
          'D2': {'kind': 'NAMED', 'which': 'KASHINATHA'},
        },
      },
    },
  );
  final d2 =
      hora.chart
          .found(
            instant: 2451545,
            place: Observer(
              latitudeDeg: Latitude(27.7172),
              longitudeDeg: Longitude(85.324),
              altitudeM: Altitude(1400),
            ),
            utcOffsetSeconds: 20700,
            vargas: const [Varga.d2],
          )
          .vargas
          .single;
  for (final (j, placed) in d2.grahas.indexed) {
    put(
      'varga-scheme-kashinatha-graha-$j',
      '${placed.graha.fullKey} ${placed.at.sign.fullKey}',
    );
  }
  hora.dispose();
  try {
    teistro
        .context(
          testProvider: true,
          settings: {
            'vargas': {
              'schemes': {
                'D9': {
                  'kind': 'CUSTOM',
                  'classifier': 'ALL',
                  'groups': [
                    {
                      'spans': {'spans': 'EQUAL'},
                      'map': {
                        'map': 'LISTED',
                        'signs': [0],
                      },
                    },
                  ],
                },
              },
            },
          },
        )
        .dispose();
    put('varga-scheme-refused', false);
  } on TeistroException catch (error) {
    put(
      'varga-scheme-refused',
      error.message.contains('vargas.schemes.D9.groups[0].map.signs'),
    );
  }

  final keys = report.keys.toList()..sort();
  for (final key in keys) {
    stdout.write('$key\t${report[key]}\n');
  }
  ctx.dispose();
}
