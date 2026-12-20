package com.teispace.teistro;

import java.util.List;
import java.util.Optional;
import java.util.function.IntFunction;
import java.util.function.IntToDoubleFunction;
import java.util.function.IntUnaryOperator;

import com.teispace.teistro.blob.Panchanga;
import com.teispace.teistro.record.Provenance;

/** One day of an almanac: a view over its batch, not a copy. */
public final class AlmanacDay {
    private final Almanac batch;
    private final int index;

    AlmanacDay(Almanac batch, int index) {
        this.batch = batch;
        this.index = index;
    }

    /**
     * The batch this day belongs to.
     *
     * @return the batch
     */
    public Almanac batch() {
        return batch;
    }

    /**
     * Where in that batch it sits.
     *
     * @return the index, from 0
     */
    public int index() {
        return index;
    }

    private Panchanga.Days days() {
        return batch.decoded().days();
    }

    /**
     * What computed this day, and under what: the batch's provenance stamped
     * with this day's own content hash.
     *
     * @return the provenance
     */
    public Provenance provenance() {
        Provenance p = batch.provenance();
        String own = batch.decoded().contentHashes().substring(64 * index, 64 * index + 64);
        return new Provenance(p.answerKey(), p.appliedConventions(), p.calculationVersion(), p.calendar(),
                p.catalogueVersion(), p.confidence(), own, p.deviation(), p.fallbacksUsed(), p.inputHash(),
                p.moduleVersions(), p.packs(), p.profile(), p.provider(), p.sdkVersion(), p.settingsHash(), p.time(),
                p.warnings());
    }

    /**
     * The day itself: its date, weekday and sunrises.
     *
     * @return the day
     */
    public LocalDay day() {
        return VedicReads.localDay(batch.decoded().day(), index);
    }

    /**
     * What the spans are clipped to.
     *
     * @return the window
     */
    public Interval window() {
        return new Interval(days().windowFrom(index), days().windowTo(index));
    }

    /**
     * The lunar month, under both conventions.
     *
     * @return the month
     */
    public Month month() {
        Panchanga.Days days = days();
        return new Month(Masa.of(days.month(index)), Masa.of(days.amanta(index)), Masa.of(days.purnimanta(index)),
                Paksha.of(days.paksha(index)), LunarMonth.of(batch.decoded().lunarMonth()),
                MonthKind.of(days.monthKind(index)),
                new MonthMargin(
                        new NewMoonMargin(days.openingNewMoon(index), days.openingMarginDeg(index),
                                days.openingMarginMinutes(index)),
                        new NewMoonMargin(days.closingNewMoon(index), days.closingMarginDeg(index),
                                days.closingMarginMinutes(index)),
                        days.monthMarginal(index) != 0));
    }

    /**
     * Which half of the year the day falls in.
     *
     * @return the ayana
     */
    public Ayana ayana() {
        return Ayana.of(days().ayana(index));
    }

    /**
     * Which season the day falls in, under {@code panchanga.ritu}: by default
     * the season of the sidereal solar month the day belongs to, its first
     * day placed by {@code panchanga.solar_month_start}
     * ({@code 03-design/ritu-measured.md}).
     *
     * @return the ritu
     */
    public Ritu ritu() {
        return Ritu.of(days().ritu(index));
    }

    /**
     * A tithi's number in the lunar month, 1 for Shukla Pratipada to 30 for
     * Amavasya. A tithi is named by its number in the paksha; this is the
     * count through the month, the catalogue's id and one.
     *
     * @param tithi the tithi
     * @return 1 to 30
     */
    public static int tithiMonthNumber(Tithi tithi) {
        return tithi.id() + 1;
    }

    /**
     * The clock the day was read on: a zone's offset at the day's opening,
     * which moves across a clock change, or the offset the caller stated.
     *
     * @return seconds east of UTC
     */
    public int utcOffsetSeconds() {
        return days().utcOffsetSeconds(index);
    }

    /**
     * The direction not to travel in, which is the vara's.
     *
     * @return the direction
     */
    public Direction dishaShool() {
        return Direction.of(days().dishaShool(index));
    }

    /**
     * When the Sun entered a new sign inside the day.
     *
     * @return the instant, a Julian day (UTC), if it did
     */
    public Optional<Double> sankranti() {
        Panchanga.Days days = days();
        return days.hasSankranti(index) == 0 ? Optional.empty() : Optional.of(days.sankranti(index));
    }

    /**
     * Abhijit; empty on a day with no daylight.
     *
     * @return abhijit, if the day has one
     */
    public Optional<Abhijit> abhijit() {
        Panchanga.Days days = days();
        if (days.hasAbhijit(index) == 0) {
            return Optional.empty();
        }
        return Optional.of(new Abhijit(new Interval(days.abhijitFrom(index), days.abhijitTo(index)),
                days.abhijitEffective(index) != 0));
    }

    /**
     * Brahma muhurta; empty when the night before is not known.
     *
     * @return its interval, if known
     */
    public Optional<Interval> brahma() {
        Panchanga.Days days = days();
        if (days.hasBrahma(index) == 0) {
            return Optional.empty();
        }
        return Optional.of(new Interval(days.brahmaFrom(index), days.brahmaTo(index)));
    }

    /**
     * The tithis that touch the day.
     *
     * @return the spans
     */
    public List<Span<Tithi>> tithi() {
        Panchanga.Tithi c = batch.decoded().tithi();
        return spans("tithi", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Tithi::of);
    }

    /**
     * The nakshatras the Moon was in.
     *
     * @return the spans
     */
    public List<Span<Nakshatra>> nakshatra() {
        Panchanga.Nakshatra c = batch.decoded().nakshatra();
        return spans("nakshatra", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Nakshatra::of);
    }

    /**
     * The nitya yogas.
     *
     * @return the spans
     */
    public List<Span<Yoga>> yoga() {
        Panchanga.Yoga c = batch.decoded().yoga();
        return spans("yoga", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Yoga::of);
    }

    /**
     * The karanas: half-tithis, so three or four on an ordinary day.
     *
     * @return the spans
     */
    public List<Span<Karana>> karana() {
        Panchanga.Karana c = batch.decoded().karana();
        return spans("karana", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Karana::of);
    }

    /**
     * Panchaka, while the Moon is in the last five nakshatras.
     *
     * @return the spans
     */
    public List<Span<Panchaka>> panchaka() {
        Panchanga.Panchaka c = batch.decoded().panchaka();
        return spans("panchaka", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Panchaka::of);
    }

    /**
     * The varjyam: each nakshatra's four ghatis of poison, placed by {@code panchanga.varjyam} (crux C165). A span's whole is the window itself and its inside the part of it
     * in the day; empty under {@code NONE}.
     *
     * @return the spans
     */
    public List<Span<Nakshatra>> varjyam() {
        Panchanga.Varjyam c = batch.decoded().varjyam();
        return spans("varjyam", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Nakshatra::of);
    }

    /**
     * The amrita kalam: each nakshatra's four auspicious ghatis, placed by {@code panchanga.amrit_kalam} (crux
     * C677). A span's whole is the window itself and its inside the part of it in the day; empty under
     * {@code NONE}.
     *
     * @return the spans
     */
    public List<Span<Nakshatra>> amritKalam() {
        Panchanga.AmritKalam c = batch.decoded().amritKalam();
        return spans("amrit_kalam", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Nakshatra::of);
    }

    /**
     * The lagna table, when the request asked for it: each sign rising from sunrise to the next sunrise, from the
     * ascendant {@code panchanga.lagna_table} names (crux C680). A span's whole is the sign's rising and its inside the
     * part of it in the day (C681); empty when not asked for.
     *
     * @return the spans
     */
    public List<Span<Rashi>> lagnas() {
        Panchanga.Lagnas c = batch.decoded().lagnas();
        return spans("lagnas", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Rashi::of);
    }

    /**
     * The nakshatra shool: while the Moon is in one of the four nakshatras that block a direction, that direction
     * (Muhurta Chintamani, Yatra Prakarana v. 10, crux C402); empty on a day the Moon crosses none of them. The vara's
     * own direction is {@link #dishaShool()}.
     *
     * @return the spans
     */
    public List<Span<Direction>> nakshatraShool() {
        Panchanga.NakshatraShool c = batch.decoded().nakshatraShool();
        return spans("nakshatra_shool", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Direction::of);
    }

    /**
     * The chandra vasa: the direction the Moon dwells in, by the sign she stands in (crux C403).
     *
     * @return the spans
     */
    public List<Span<Direction>> chandraVasa() {
        Panchanga.ChandraVasa c = batch.decoded().chandraVasa();
        return spans("chandra_vasa", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Direction::of);
    }

    /**
     * Whose chandrashtama the day holds (Kalaprakasika, crux C404): each member is a <b>natal</b> Moon sign, and its
     * intervals the Moon's own run through the eighth sign from it.
     *
     * @return the spans
     */
    public List<Span<Rashi>> chandrashtama() {
        Panchanga.Chandrashtama c = batch.decoded().chandrashtama();
        return spans("chandrashtama", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Rashi::of);
    }

    /**
     * Where fire dwells for a kamya homa, one span for each tithi the day held, read with the day's vara (Muhurta
     * Chintamani, Nakshatra-prakarana v. 36, crux C748); {@link AgniVasa#PRITHVI}, the earth, is the favourable one.
     *
     * @return the spans
     */
    public List<Span<AgniVasa>> agniVasa() {
        Panchanga.AgniVasa c = batch.decoded().agniVasa();
        return spans("agni_vasa", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), AgniVasa::of);
    }

    /**
     * The inauspicious yogas the day's tithis and nakshatras make with its vara (Muhurta Chintamani,
     * Shubhashubha-prakarana vv. 8-9, crux C760): dagdha, visha and hutashana by the tithi, yamaghanta by the
     * nakshatra, each span the limb's own.
     *
     * @return the spans
     */
    public List<Span<AshubhaYoga>> ashubhaYogas() {
        Panchanga.AshubhaYogas c = batch.decoded().ashubhaYogas();
        return spans("ashubha_yogas", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), AshubhaYoga::of);
    }

    /**
     * Where Bhadra dwells while the vishti karana holds, by the sign the Moon stands in (Muhurta Chintamani,
     * Shubhashubha-prakarana v. 45, crux C820); only MARTYA, the earth, is harmful, and a sign change in Bhadra
     * splits it.
     *
     * @return the spans
     */
    public List<Span<BhadraVasa>> bhadraVasa() {
        Panchanga.BhadraVasa c = batch.decoded().bhadraVasa();
        return spans("bhadra_vasa", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), BhadraVasa::of);
    }

    /**
     * Where Shiva dwells, one span for each tithi the day held: a printed convention with no text behind it, chosen
     * by panchanga.shiva_vasa and named in the provenance's applied_conventions (crux C750).
     *
     * @return the spans
     */
    public List<Span<ShivaVasa>> shivaVasa() {
        Panchanga.ShivaVasa c = batch.decoded().shivaVasa();
        return spans("shiva_vasa", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), ShivaVasa::of);
    }

    /**
     * The panchaka the day holds, named by the vara it began on (Sunday Roga, Monday Raja, Tuesday Agni, Friday
     * Chora, Saturday Mrityu): a printed convention, chosen by panchanga.panchaka_name and named in the provenance's
     * applied_conventions (crux C821). At most one; whole runs from the panchaka's first instant to the Moon's
     * leaving Revati.
     *
     * @return the spans
     */
    public List<Span<Panchaka>> namedPanchaka() {
        Panchanga.NamedPanchaka c = batch.decoded().namedPanchaka();
        return spans("named_panchaka", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Panchaka::of);
    }

    /**
     * Rahu's direction over the daylight, an eighth of sunrise to sunset each from the east (Jyotirnibandha p. 337,
     * crux C749); none after sunset, and none on a day with no daylight.
     *
     * @return the spans
     */
    public List<Span<Direction>> rahuVasa() {
        Panchanga.RahuVasa c = batch.decoded().rahuVasa();
        return spans("rahu_vasa", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Direction::of);
    }

    /**
     * The punya kala of a sankranti, when the day's daylight holds one (Dharmasindhu pp. 2-3, crux C752): the sign
     * the Sun entered, {@code whole} the ghatis {@code panchanga.punya_kala} gives or the half day a night's entry
     * makes meritorious, {@code inside} the window; empty on all but some twelve days a year.
     *
     * @return the spans
     */
    public List<Span<Rashi>> punyaKala() {
        Panchanga.PunyaKala c = batch.decoded().punyaKala();
        return spans("punya_kala", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Rashi::of);
    }

    /**
     * The maha punya kala inside {@link #punyaKala()}, on the same day (Dharmasindhu, the Pausha chapter, crux
     * C2421): the five ghatis of the window nearest the sankranti, or the whole window when it is shorter;
     * {@code whole} and {@code inside} are both the five ghatis.
     *
     * @return the spans
     */
    public List<Span<Rashi>> mahaPunyaKala() {
        Panchanga.MahaPunyaKala c = batch.decoded().mahaPunyaKala();
        return spans("maha_punya_kala", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Rashi::of);
    }

    /**
     * The homa ahuti, when the request asked for it: the graha whose mouth an oblation falls in, by the Moon's
     * nakshatra counted from the Sun's in threes (Muhurta Chintamani, Nakshatra-prakarana v. 35, crux C751), one
     * span for each stretch the two stars both held; empty when not asked for.
     *
     * @return the spans
     */
    public List<Span<Graha>> homaAhuti() {
        Panchanga.HomaAhuti c = batch.decoded().homaAhuti();
        return spans("homa_ahuti", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Graha::of);
    }

    /**
     * The day's markers from the Moon alone, when the request asked for them ({@code 03-design/day-markers.md}
     * §3): {@code GANDA_MULA} over each of the six junction stars, {@code GANDANTA} over two ghatis each side of a
     * junction (Muhurta Chintamani, Vivaha-prakarana v. 41) and {@code VINCHUDO} while the Moon is in Scorpio, in
     * the order they begin; ganda mula's whole star and vinchudo are printed readings (crux C1051). Empty when not
     * asked for.
     *
     * @return the spans
     */
    public List<Span<DayMarker>> markers() {
        Panchanga.Markers c = batch.decoded().markers();
        return spans("markers", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom,
                c::insideTo, c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), DayMarker::of);
    }

    /**
     * The signs the Moon stood in.
     *
     * @return the spans
     */
    public List<Span<Rashi>> moonSigns() {
        Panchanga.MoonSigns c = batch.decoded().moonSigns();
        return spans("moon_signs", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Rashi::of);
    }

    /**
     * The signs the Sun stood in; two only on a sankranti day.
     *
     * @return the spans
     */
    public List<Span<Rashi>> sunSigns() {
        Panchanga.SunSigns c = batch.decoded().sunSigns();
        return spans("sun_signs", new SpanColumns(c::member, c::wholeFrom, c::wholeTo, c::insideFrom, c::insideTo,
                c::sunrises, c::endsGhati, c::endsPala, c::endsVipala, c::marginMinutes), Rashi::of);
    }

    /**
     * The inauspicious eighths of the daylight.
     *
     * @return the periods
     */
    public List<KaalaPeriod> kaalas() {
        Panchanga.Kaalas c = batch.decoded().kaalas();
        return rows("kaalas", i -> new KaalaPeriod(Kaala.of(c.kaala(i)), new Interval(c.from(i), c.to(i))));
    }

    /**
     * Eight choghadiya of the daylight and eight of the night.
     *
     * @return the periods
     */
    public List<ChoghadiyaPeriod> choghadiya() {
        Panchanga.Choghadiya c = batch.decoded().choghadiya();
        return rows("choghadiya", i -> new ChoghadiyaPeriod(Choghadiya.of(c.choghadiya(i)), Graha.of(c.lord(i)),
                new Interval(c.from(i), c.to(i)), c.daytime(i) != 0));
    }

    /**
     * The Gowri panchangam, when the request asked for it ({@code 03-design/gowri-panchangam.md}): eight Gowri of
     * the daylight and eight of the night, each an eighth of its arc, a printed reading (crux C1052). Empty when not
     * asked for.
     *
     * @return the periods
     */
    public List<GowriPeriod> gowri() {
        Panchanga.Gowri c = batch.decoded().gowri();
        return rows("gowri", i -> new GowriPeriod(Gowri.of(c.gowri(i)), new Interval(c.from(i), c.to(i)),
                c.daytime(i) != 0));
    }

    /**
     * The vara vela, kaala vela and kaala ratri, when the request asked for them (#533, crux C2448), in the order
     * they run: each an eighth of the daylight or of the night, in which nothing auspicious is begun. Empty when
     * not asked for.
     *
     * @return the stretches
     */
    public List<VelaPeriod> velas() {
        Panchanga.Velas c = batch.decoded().velas();
        return rows("velas", i -> new VelaPeriod(Vela.of(c.vela(i)), new Interval(c.from(i), c.to(i)),
                c.daytime(i) != 0));
    }

    /**
     * The day's times' ± band from Delta T, when the request asked for it (SR-104,
     * {@code 03-design/time-and-timezone.md} §3.5): a limb's end takes on Delta T's whole uncertainty, a sunrise a
     * 365th of it and a moonrise a 26th. Empty when not asked for.
     *
     * @return the band
     */
    public Optional<TimesUncertainty> uncertainty() {
        Panchanga.Uncertainty c = batch.decoded().uncertainty();
        List<TimesUncertainty> rows = rows("uncertainty", i -> {
            boolean stated = c.stated(i) != 0;
            return new TimesUncertainty(c.deltaTSeconds(i), DeltaTBand.of(c.band(i)),
                    stated ? Optional.of(c.limbsSeconds(i)) : Optional.empty(),
                    stated ? Optional.of(c.sunriseSeconds(i)) : Optional.empty(),
                    stated ? Optional.of(c.moonriseSeconds(i)) : Optional.empty());
        });
        return rows.stream().findFirst();
    }

    /**
     * The twenty-four horas, from sunrise.
     *
     * @return the horas
     */
    public List<Hora> horas() {
        Panchanga.Horas c = batch.decoded().horas();
        return rows("horas", i -> new Hora(c.number(i), Graha.of(c.lord(i)), c.start(i), c.end(i)));
    }

    /**
     * The thirty muhurtas: fifteen of the daylight, then of the night.
     *
     * @return the muhurtas
     */
    public List<Muhurta> muhurtas() {
        Panchanga.Muhurtas c = batch.decoded().muhurtas();
        return rows("muhurtas", i -> new Muhurta(new Interval(c.from(i), c.to(i)), c.daylight(i) != 0,
                c.durmuhurta(i) != 0));
    }

    /**
     * Every moonrise and moonset inside the day's moon window.
     *
     * @return the events
     */
    public List<MoonEventMoment> moonEvents() {
        Panchanga.MoonEvents c = batch.decoded().moonEvents();
        return rows("moon_events", i -> new MoonEventMoment(c.kind(i) == 0, c.instant(i)));
    }

    /**
     * The muhurta yogas that held, with what made each hold.
     *
     * @return the yogas
     */
    public List<HeldYoga> muhurtaYogas() {
        Panchanga.MuhurtaYogas c = batch.decoded().muhurtaYogas();
        // A VARA_NAKSHATRA cause has no tithi, and the blob leaves the column
        // at nought rather than at a tithi that did not make it.
        return rows("muhurta_yogas", i -> new HeldYoga(MuhurtaYoga.of(c.yoga(i)), new Interval(c.from(i), c.to(i)),
                Vara.of(c.becauseVara(i)), c.becauseKind(i) == 0 ? null : Tithi.of(c.becauseTithi(i)),
                Nakshatra.of(c.becauseNakshatra(i))));
    }

    private <T> List<T> rows(String listName, IntFunction<T> build) {
        int[] range = batch.range(listName, index);
        return Reads.rows(range[0], range[1], build);
    }

    /** The columns every limb's section shares. */
    private record SpanColumns(
            IntUnaryOperator member, IntToDoubleFunction wholeFrom, IntToDoubleFunction wholeTo,
            IntToDoubleFunction insideFrom, IntToDoubleFunction insideTo, IntUnaryOperator sunrises,
            IntUnaryOperator endsGhati, IntUnaryOperator endsPala, IntUnaryOperator endsVipala,
            IntToDoubleFunction marginMinutes) {}

    private <T> List<Span<T>> spans(String listName, SpanColumns c, IntFunction<T> member) {
        return rows(listName, i -> new Span<T>(
                member.apply(c.member().applyAsInt(i)),
                new Interval(c.wholeFrom().applyAsDouble(i), c.wholeTo().applyAsDouble(i)),
                new Interval(c.insideFrom().applyAsDouble(i), c.insideTo().applyAsDouble(i)),
                Sunrises.of(c.sunrises().applyAsInt(i)),
                new GhatiPala(c.endsGhati().applyAsInt(i), c.endsPala().applyAsInt(i), c.endsVipala().applyAsInt(i)),
                c.marginMinutes().applyAsDouble(i)));
    }
}
