// The typed accessors: every message of the SDK's own locale as a
// function of its parameters, and every catalogued entity as its forms.

import 'package:teistro/messages.dart' as intl;
import 'package:teistro/teistro.dart';
import 'package:test/test.dart';

final Teistro teistro = Teistro.open();

Context context() => teistro.context(
  profile: 'nepali-drik',
  locale: 'ne-Deva-NP',
  testProvider: true,
);

void main() {
  test('a message is spelled by its accessor, never by its key', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    expect(
      ctx.intl.messages.sdk.reason.grahaInBhava(
        graha: intl.GrahaKey.jupiter,
        bhava: 7,
      ),
      ctx.intl.render('sdk.reason.grahaInBhava', {
        'graha': {r'$entity': 'graha.JUPITER'},
        'bhava': 7,
      }).text,
      reason: 'the accessor wraps the entity as the engine takes it',
    );
    expect(
      ctx.intl.messages.sdk.reason.grahaInBhava(
        graha: intl.GrahaKey.jupiter,
        bhava: 7,
      ),
      contains('७'),
    );

    ctx.intl.locale = 'en-Latn';
    expect(
      ctx.intl.messages.sdk.calendar.bikramSambat.date.long(
        day: 1,
        monthName: 'Baisakh',
        year: 2072,
      ),
      '1 Baisakh 2072 BS',
    );
    expect(
      ctx.intl.messages.sdk.calendar.gregorian.date.numeric(
        day: 14,
        month: 4,
        year: 2015,
      ),
      '2015-04-14',
    );
  });

  test(
    'an instant reads in the zone a message is given, through the context',
    () {
      final ctx = context();
      addTearDown(ctx.dispose);
      ctx.intl.locale = 'en-Latn';
      // Noon at Greenwich on 24 February 2023, and noon on 1 July.
      final inZone = ctx.intl.messages.sdk.calendar.datetime.inZone;
      expect(inZone(at: 2460000, zone: 'Asia/Kathmandu'), '2023-02-24, 17:45');
      expect(
        inZone(at: 2460127, zone: 'America/New_York'),
        '2023-07-01, 08:00',
      );
      expect(inZone(at: 2460000, zone: '-03:00'), '2023-02-24, 09:00');
      final unknown = ctx.intl.render('sdk.calendar.datetime.inZone', {
        'at': {r'$instant': 2460000.0},
        'zone': 'Asia/Kathmandoo',
      });
      expect(
        unknown.warningList.any((w) => w.contains('Asia/Kathmandu')),
        isTrue,
      );
    },
  );

  test("an entity's forms come from the locale, not from the caller", () {
    final ctx = context();
    addTearDown(ctx.dispose);
    final sun = ctx.intl.entity('graha.SUN');
    expect(sun.name, 'सूर्य');
    expect(sun.iast, 'Sūrya');
    expect(sun.glyph, '☉');
    expect(sun.gender, intl.Gender.m);
    expect(
      ctx.intl.messages.sdk.entity.graha.sun.name,
      sun.name,
      reason: 'the accessor reads the same forms',
    );

    ctx.intl.locale = 'en-Latn';
    expect(ctx.intl.entity('graha.SUN').name, 'Sun');
    expect(ctx.intl.entity('rashi.ARIES').name, 'Aries');
  });

  test('a lunar month is said with its kind, an adhika one the Nepali way', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    final said = ctx.intl.messages.sdk.calendar.lunarMonth;
    expect(
      said(kind: MonthKind.adhika.key, masa: intl.MasaKey.jyeshtha),
      'अधिक ज्येष्ठ',
    );
    expect(
      said(kind: MonthKind.nija.key, masa: intl.MasaKey.jyeshtha),
      'ज्येष्ठ',
    );
  });

  test('an entity the locale does not carry is refused by name', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    expect(
      () => ctx.intl.entity('graha.NOT_A_GRAHA'),
      throwsA(
        isA<TeistroException>()
            .having((e) => e.status, 'status', Status.unsupported)
            .having((e) => e.field, 'field', 'key'),
      ),
    );
  });

  test('a term written in one script reads in the other', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    expect(ctx.intl.transliterate('सूर्य बृहस्पति'), 'sūrya bṛhaspati');
    expect(
      ctx.intl.transliterate(ctx.intl.entity('graha.MARS').name),
      'maṅgala',
    );
    expect(
      ctx.intl.transliterate('Jupiter'),
      'Jupiter',
      reason: 'what is not the script passes through',
    );
    expect(
      () => ctx.intl.transliterate('x', from: 'iast', to: 'deva'),
      throwsA(
        isA<TeistroException>().having(
          (e) => e.status,
          'status',
          Status.unsupported,
        ),
      ),
    );
    expect(
      () => ctx.intl.transliterate('x', to: 'taml'),
      throwsA(isA<TeistroException>().having((e) => e.field, 'field', 'to')),
    );
  });

  test('a number and an amount in words, by CLDR', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    final words = ctx.intl.inWords(
      const InWordsRequest(
        amount: WordsAmount(
          currency: 'NPR',
          value: WordsAmountValueMinor(123456),
          only: true,
        ),
        locale: 'ne-Deva-NP',
      ),
    );
    expect(words.text, 'एक हजार दुई सय चौँतिस रुपैयाँ र छपन्न पैसा मात्र');
    expect(words.figure, '१,२३४.५६');
    expect(words.amount?.major, 1234);
    expect(words.amount?.minor, 56);
    final lakh = ctx.intl.inWords(
      const InWordsRequest(
        number: 150000,
        locale: 'en-Latn',
        grouping: WordsGrouping.indian,
      ),
    );
    expect(lakh.text, 'one lakh fifty thousand');
    expect(lakh.amount, isNull);
    expect(lakh.isDraft, isFalse);
    // Sanskrit by the SDK's own rules (Kale §161's
    // 1892).
    final sanskrit = ctx.intl.inWords(
      const InWordsRequest(number: 1892, locale: 'sa-Deva'),
    );
    expect(sanskrit.text, 'द्वानवत्यधिकाष्टशताधिकसहस्रम्');
    expect(sanskrit.rules, 'teistro/sa/spellout-cardinal');
    expect(sanskrit.isDraft, isFalse);
    expect(
      () => ctx.intl.inWords(
        const InWordsRequest(
          number: 1,
          locale: 'sa-Deva',
          grouping: WordsGrouping.international,
        ),
      ),
      throwsA(
        isA<TeistroException>().having(
          (e) => e.field,
          'field',
          'inWords.grouping',
        ),
      ),
    );
  });

  test('a locale\'s names, and the members a text may name', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    final months = ctx.intl.lexicon(
      const LexiconRequest(locale: 'ne', kinds: ['masa']),
    );
    expect(months.locale, 'ne-Deva-NP');
    expect(months.entries, hasLength(12));
    expect(months.entries.first.forms.first.text, 'चैत्र');
    final found = ctx.intl.lookup(
      const LookupRequest(text: 'आज एकादशी हो', kinds: ['tithi']),
    );
    expect(found.matches.single.candidates.map((c) => c.key), [
      'tithi.KRISHNA_EKADASHI',
      'tithi.SHUKLA_EKADASHI',
    ]);
    expect([found.matches.single.start, found.matches.single.end], [3, 9]);
    // Another name it goes by, and a name that is an everyday word too.
    final named = ctx.intl.lookup(
      const LookupRequest(
        text: 'बृहस्पति, गुरु',
        locale: 'ne',
        kinds: ['graha'],
      ),
    );
    expect(
      [
        for (final match in named.matches)
          [
            match.candidates.single.key,
            match.candidates.single.via.first.form,
            match.candidates.single.via.first.everyday,
          ],
      ],
      [
        ['graha.JUPITER', 'also', false],
        ['graha.JUPITER', 'name', true],
      ],
    );
  });

  test('the dates a text names, every reading of each', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    final found = ctx.intl.dates(
      const DatesRequest(text: 'आज २०८२ कात्तिक १५ गते हो'),
    );
    final date = found.dates.single;
    expect([date.start, date.text], [3, '२०८२ कात्तिक १५ गते']);
    final reading = date.readings.single;
    expect(
      [reading.date.calendar, reading.date.year, reading.date.month],
      ['calendar.BIKRAM_SAMBAT', 2082, 7],
    );
    expect(reading.date.day, 15);
    expect(
      [
        reading.gregorian!.year,
        reading.gregorian!.month,
        reading.gregorian!.day,
      ],
      [2025, 11, 1],
    );
    final both = ctx.intl.dates(const DatesRequest(text: '2025/11/01'));
    expect(both.dates.single.readings.map((r) => r.date.calendar), [
      'calendar.BIKRAM_SAMBAT',
      'calendar.GREGORIAN',
    ]);
  });

  test('what a text claims of the time, checked against the almanac', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    final checked = ctx.verify.claims(
      const ClaimsRequest(
        text: 'आज एकादशी हो। The Sun is in Capricorn. Is the Moon in Rohini?',
        at: 2461055.59375,
        latitudeDeg: 27.7172,
        longitudeDeg: 85.324,
        altitudeM: 1400,
        utcOffsetSeconds: 20700,
      ),
    );
    final claims = checked.value.claims;
    expect(claims.map((c) => c.kind), ['tithi', 'rashi', 'nakshatra']);
    expect(claims[0].verdict, isNot('UNREAD'));
    expect(claims[1].graha, 'graha.SUN');
    expect(claims[1].verdict, isIn(['HELD', 'CONTRADICTED']));
    expect([claims[2].verdict, claims[2].reason], ['UNREAD', 'QUESTION']);
  });

  test('a receipt issued, checked again, and caught when edited', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    final issued = ctx.verify.issue(
      const IssueRequest(
        record: 'calendar.convert',
        request: <String, Object?>{
          'date': <String, Object?>{'year': 2026, 'month': 10, 'day': 10},
          'into': 'calendar.BIKRAM_SAMBAT',
        },
      ),
    );
    expect(issued.receipt['format'], 'teistro.receipt/1');
    final held = ctx.verify.receipt(issued.receipt);
    expect(
      [held.verdict, held.moved, held.broken, held.reason],
      ['HELD', isEmpty, isEmpty, isNull],
    );
    final broken = ctx.verify.receipt({
      ...issued.receipt,
      'locale': 'de-Latn-DE',
    });
    expect(
      [broken.verdict, broken.broken],
      [
        'BROKEN',
        ['digest'],
      ],
    );
    expect(
      () => ctx.verify.issue(
        const IssueRequest(
          record: 'almanac.nothing',
          request: <String, Object?>{},
        ),
      ),
      throwsA(
        isA<TeistroException>().having((e) => e.field, 'field', 'issue.record'),
      ),
    );
  });

  test('a date and a time as text and parts', () {
    final ctx = context();
    addTearDown(ctx.dispose);
    final dawn = ctx.intl.time(
      const TimeTextRequest(
        at: ClockTime(hour: 6, minute: 5),
        hour12: true,
        locale: 'hi-Deva-IN',
      ),
    );
    expect(dawn.text, 'सुबह ६:०५');
    expect(dawn.parts.first.kind, 'DAY_PERIOD');
    expect(dawn.parts.map((part) => part.text).join(), dawn.text);
    expect(dawn.isDraft, isFalse);
  });

  test('the accessors are a tree over any renderer', () {
    final asked = <(String, Map<String, Object?>)>[];
    final tree = intl.Messages(_Recording(asked));
    expect(tree.sdk.reason.welcome(), 'sdk.reason.welcome');
    expect(tree.sdk.entity.graha.ketu.name, 'graha.KETU');
    tree.sdk.calendar.ghati.long(ghati: 12, pala: 30);
    expect(asked.last.$1, 'sdk.calendar.ghati.long');
    expect(asked.last.$2, {'ghati': 12, 'pala': 30});
    expect(
      intl.EntityForms.of('{"name":"x"}').iast,
      isEmpty,
      reason: 'a form the locale lacks is empty',
    );
  });

  test('a date, a time and a ghati count reach the engine tagged', () {
    final asked = <(String, Map<String, Object?>)>[];
    final tree = intl.Messages(_Recording(asked));
    tree.sdk.calendar.datetime.join(date: 'a', time: 'b');
    expect(asked.last.$2, {'date': 'a', 'time': 'b'});
    tree.sdk.reason.grahaAt(graha: intl.GrahaKey.sun, longitude: 12.5);
    expect(asked.last.$2['graha'], {r'$entity': 'graha.SUN'});
    expect(asked.last.$2['longitude'], 12.5);
  });
}

/// A renderer that records what it was asked for.
final class _Recording implements intl.Renderer {
  _Recording(this.asked);

  final List<(String, Map<String, Object?>)> asked;

  @override
  String render(String key, [Map<String, Object?> params = const {}]) {
    asked.add((key, params));
    return key;
  }

  @override
  intl.EntityForms entity(String key) => intl.EntityForms.of({'name': key});
}
