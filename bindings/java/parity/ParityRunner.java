package com.teispace.teistro;

import java.io.FileDescriptor;
import java.io.FileOutputStream;
import java.io.PrintStream;
import java.math.BigDecimal;
import java.math.RoundingMode;
import java.nio.charset.StandardCharsets;
import java.time.LocalDate;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;
import java.util.Objects;
import java.util.TreeMap;
import java.util.function.Function;

import com.teispace.teistro.blob.IntlRender;
import com.teispace.teistro.messages.Messages;
import com.teispace.teistro.record.Deviation;
import com.teispace.teistro.record.Provenance;
import com.teispace.teistro.request.*;

/**
 * One scenario through the Java binding, printed as the parity report.
 *
 * <p>{@code key<TAB>value} lines, sorted by key. {@code cargo xtask check-parity}
 * runs this beside {@code bindings/python/parity.py},
 * {@code bindings/node/parity.mjs} and {@code bindings/dart/bin/parity.dart}
 * and compares what they print, so a difference between the bindings' layers
 * is a failed gate rather than something a reader has to notice.
 *
 * <p>This is a port of the Python runner, section by section and key by key.
 * Every value is what this binding's own surface gives, written the way the
 * Python runner writes it: an enum as the key it spells, a number to nine
 * decimals as Python's {@code f"{value:.9f}"} formats it (an integral value
 * written plainly), a flag as Python's {@code put} or {@code int(flag)} writes
 * it, a JSON section as its FNV-1a hash over its UTF-8 bytes, and the lines
 * sorted by code point as Python's {@code sorted()} sorts strings.
 *
 * <p>The keys the Java binding cannot yet answer are not printed, and each
 * would be a gap in the binding, so none is left.
 */
public final class ParityRunner {
    private ParityRunner() {}

    /** The report, sorted by code point as Python's {@code sorted()} sorts strings. */
    private static final Map<String, String> REPORT = new TreeMap<>(ParityRunner::byCodePoint);

    /** A member of the surface, referenced and never called. */
    @FunctionalInterface
    private interface Reference {
        void touch();
    }

    /** A chart's Black Moon Lilith as the report prints it, or {@code none}. */
    private static String lilithLine(Chart chart) {
        return chart.lilith().map(lilith -> lilith.apogee().key() + " " + number(lilith.longitudeDeg()) + " "
                + number(lilith.latitudeDeg()) + " " + number(lilith.distanceAu()) + " "
                + number(lilith.speedDegPerDay()) + " " + lilith.house().bhava() + " " + lilith.placement().bhava())
                .orElse("none");
    }

    /**
     * Walks the scenario and prints the report, sorted by key, to standard
     * output in UTF-8.
     *
     * @param args unused
     */
    public static void main(String[] args) {
        try {
            run();
        } catch (Throwable failure) {
            failure.printStackTrace();
            System.exit(1);
        }
        StringBuilder text = new StringBuilder();
        for (Map.Entry<String, String> line : REPORT.entrySet()) {
            text.append(line.getKey()).append('\t').append(line.getValue()).append('\n');
        }
        PrintStream out = new PrintStream(new FileOutputStream(FileDescriptor.out), false, StandardCharsets.UTF_8);
        out.print(text);
        out.flush();
        if (out.checkError()) {
            System.exit(1);
        }
    }

    // ── Formatting, as the Python runner formats ─────────────────────────

    /** Python's {@code sorted()} on {@code str}: by code point, not by UTF-16 unit. */
    static int byCodePoint(String a, String b) {
        int i = 0;
        int j = 0;
        while (i < a.length() && j < b.length()) {
            int x = a.codePointAt(i);
            int y = b.codePointAt(j);
            if (x != y) {
                return Integer.compare(x, y);
            }
            i += Character.charCount(x);
            j += Character.charCount(y);
        }
        return Boolean.compare(i < a.length(), j < b.length());
    }

    /** A list of keys joined by {@code +}, or {@code -} when empty, as every runner prints one. */
    static String plus(List<String> keys) {
        return keys.isEmpty() ? "-" : String.join("+", keys);
    }

    /** A ghati count as the other runners print it. */
    private static String count(GhatiPala g) {
        return g.ghati() + "-" + g.pala() + "-" + g.vipala();
    }

    /** Python's {@code number} on an int: {@code str(value)}. */
    static String number(long value) {
        return Long.toString(value);
    }

    /**
     * Python's {@code number} on a float: an integral value below 1e15 as
     * {@code str(int(value))} (so negative zero is {@code 0}), anything else
     * as {@code f"{value:.9f}"}.
     */
    static String number(double value) {
        if (value == Math.rint(value) && Math.abs(value) < 1e15) {
            return Long.toString((long) value);
        }
        return fixed(value, 9);
    }

    /**
     * Python's {@code f"{value:.Nf}"}: the double's exact binary value
     * rounded half to even, never an exponent, and the sign kept even where
     * the digits round to zero ({@code -0.000000000}).
     */
    static String fixed(double value, int places) {
        if (!Double.isFinite(value)) {
            return Double.isNaN(value) ? "nan" : value > 0 ? "inf" : "-inf";
        }
        String digits = new BigDecimal(Math.abs(value)).setScale(places, RoundingMode.HALF_EVEN).toPlainString();
        boolean negative = value < 0 || (value == 0 && 1 / value < 0);
        return negative ? "-" + digits : digits;
    }

    /**
     * Python's {@code repr(float)}, which {@code str()} and an f-string write:
     * the shortest digits that read back (what {@link Double#toString} gives
     * from JDK 19), fixed where the decimal point falls in (-4, 16] and an
     * exponent of at least two digits otherwise.
     */
    static String repr(double value) {
        if (Double.isNaN(value)) {
            return "nan";
        }
        if (Double.isInfinite(value)) {
            return value > 0 ? "inf" : "-inf";
        }
        if (value == 0) {
            return 1 / value < 0 ? "-0.0" : "0.0";
        }
        BigDecimal shortest = new BigDecimal(Double.toString(Math.abs(value))).stripTrailingZeros();
        String digits = shortest.unscaledValue().toString();
        int point = digits.length() - shortest.scale();
        String sign = value < 0 ? "-" : "";
        if (-4 < point && point <= 16) {
            if (point <= 0) {
                return sign + "0." + "0".repeat(-point) + digits;
            }
            if (point >= digits.length()) {
                return sign + digits + "0".repeat(point - digits.length()) + ".0";
            }
            return sign + digits.substring(0, point) + "." + digits.substring(point);
        }
        String mantissa = digits.length() == 1 ? digits : digits.charAt(0) + "." + digits.substring(1);
        int exponent = point - 1;
        return sign + mantissa + "e" + (exponent < 0 ? "-" : "+") + String.format(Locale.ROOT, "%02d", Math.abs(exponent));
    }

    /** Python's {@code str()} of a value JSON read: what an f-string writes for it. */
    static String py(Object value) {
        if (value == null) {
            return "None";
        }
        if (value instanceof Boolean flag) {
            return flag ? "True" : "False";
        }
        if (value instanceof Double real) {
            return repr(real);
        }
        if (value instanceof Number whole) {
            return Long.toString(whole.longValue());
        }
        if (value instanceof String text) {
            return text;
        }
        return pyRepr(value);
    }

    /** Python's {@code repr()} of a value JSON read, as {@code str()} of a container writes its items. */
    private static String pyRepr(Object value) {
        if (value instanceof String text) {
            return "'" + text.replace("\\", "\\\\").replace("'", "\\'") + "'";
        }
        if (value instanceof List<?> items) {
            List<String> said = new ArrayList<>();
            for (Object item : items) {
                said.add(pyRepr(item));
            }
            return "[" + String.join(", ", said) + "]";
        }
        if (value instanceof Map<?, ?> fields) {
            List<String> said = new ArrayList<>();
            for (Map.Entry<?, ?> field : fields.entrySet()) {
                said.add(pyRepr(field.getKey()) + ": " + pyRepr(field.getValue()));
            }
            return "{" + String.join(", ", said) + "}";
        }
        return py(value);
    }

    /** FNV-1a over UTF-8 bytes, so a JSON section can be compared without a parser. */
    static String fnv(String text) {
        int digest = 0x811C9DC5;
        for (byte b : text.getBytes(StandardCharsets.UTF_8)) {
            digest = (digest ^ (b & 0xFF)) * 0x01000193;
        }
        return String.format(Locale.ROOT, "%08x", digest);
    }

    /** One of the two packs the gate signed, or its signature or key. */
    private static byte[] packFile(String name) {
        try {
            return java.nio.file.Files.readAllBytes(java.nio.file.Path.of(System.getenv("TEISTRO_PARITY_PACKS"), name));
        } catch (java.io.IOException error) {
            throw new java.io.UncheckedIOException(error);
        }
    }

    /**
     * Python's {@code put}: a flag as {@code true} or {@code false}, an int
     * plainly, a float by {@link #number(double)}, none as {@code null} and
     * anything else as its text.
     */
    private static void put(String key, Object value) {
        String text;
        if (value == null) {
            text = "null";
        } else if (value instanceof Boolean flag) {
            text = flag ? "true" : "false";
        } else if (value instanceof Double real) {
            text = number(real.doubleValue());
        } else if (value instanceof Float real) {
            text = number(real.doubleValue());
        } else if (value instanceof Number whole) {
            text = Long.toString(whole.longValue());
        } else {
            text = value.toString();
        }
        REPORT.put(key, text);
    }

    /** Python's {@code int(flag)}, as a runner writes a clause: 1 held, 0 not. */
    private static String flag(boolean value) {
        return value ? "1" : "0";
    }

    /** A fast's parana as the parity line writes it, "-" for none. */
    private static String parana(Parana p) {
        if (p == null) {
            return "-";
        }
        ParanaKept kept = p.kept();
        String tail = kept == null ? "-" : number(kept.span().fromJd()) + " " + number(kept.span().toJd()) + " "
                + kept.fromBy() + " " + kept.toBy();
        return p.day().month() + "-" + p.day().day() + " " + p.tithi().fullKey() + " " + tail;
    }

    /** Python's {@code str(flag).lower()}. */
    private static String lower(boolean value) {
        return value ? "true" : "false";
    }

    /** Items joined, each as {@code said} writes it. */
    private static <T> String join(String separator, List<T> items, Function<? super T, String> said) {
        List<String> out = new ArrayList<>(items.size());
        for (T item : items) {
            out.add(said.apply(item));
        }
        return String.join(separator, out);
    }

    /** Python's {@code text or "-"}. */
    private static String orDash(String text) {
        return text.isEmpty() ? "-" : text;
    }

    /** Python's {@code text or "none"}. */
    private static String orNone(String text) {
        return text.isEmpty() ? "none" : text;
    }

    /** A state the chart may not answer: {@code none}, or the answer. */
    private static String answer(Boolean held) {
        return held == null ? "none" : lower(held);
    }

    /** Graha full keys joined by commas, or {@code -} for none. */
    private static String grahaKeys(List<Graha> grahas) {
        return orDash(join(",", grahas, Graha::fullKey));
    }

    /** Integers joined by a separator. */
    private static String ints(String separator, List<Integer> values) {
        return join(separator, values, value -> Integer.toString(value));
    }

    /** Doubles, each by {@link #number(double)}, joined by a separator. */
    private static String numbers(String separator, List<Double> values) {
        return join(separator, values, ParityRunner::number);
    }

    /** Python's truthiness of a value JSON read. */
    private static boolean truthy(Object value) {
        return switch (value) {
            case null -> false;
            case Boolean flag -> flag;
            case String text -> !text.isEmpty();
            case Double real -> real != 0;
            case Number whole -> whole.longValue() != 0;
            case List<?> items -> !items.isEmpty();
            case Map<?, ?> fields -> !fields.isEmpty();
            default -> true;
        };
    }

    /** Python's {@code record[a][b]...} over JSON: a missing field is a failure, as a KeyError is. */
    private static Object dig(Object record, String... path) {
        Object at = record;
        for (String name : path) {
            if (!(at instanceof Map<?, ?> fields) || !fields.containsKey(name)) {
                throw new IllegalStateException("the JSON has no `" + name + "` along " + String.join(".", path));
            }
            at = fields.get(name);
        }
        return at;
    }

    /** A JSON list, or a failure. */
    private static List<?> list(Object value) {
        if (value instanceof List<?> items) {
            return items;
        }
        throw new IllegalStateException("expected a JSON list, found " + value);
    }

    /** The rotation varshphal list: row {@code y} sends house {@code h} to {@code (h + y) % 12 + 1}. */
    private static List<List<Integer>> varshphalRotation() {
        List<List<Integer>> rows = new ArrayList<>();
        for (int y = 0; y < 120; y++) {
            List<Integer> row = new ArrayList<>();
            for (int h = 0; h < 12; h++) {
                row.add((h + y) % 12 + 1);
            }
            rows.add(row);
        }
        return rows;
    }

    /** A request object, its fields in the order written. */
    private static Map<String, Object> map(Object... fields) {
        Map<String, Object> out = new LinkedHashMap<>();
        for (int at = 0; at < fields.length; at += 2) {
            out.put((String) fields[at], fields[at + 1]);
        }
        return out;
    }

    /** Python's {@code date(Calendar.GREGORIAN, year, month, day)}. */
    private static CalendarDate date(int year, int month, int day) {
        return new CalendarDate(Calendar.GREGORIAN, null, year, 0, month, day, Resolution.DEFINED, 0, 0, null);
    }

    /** The build's text, as Python's {@code BuildInfo.text} reads it. */
    private static String text(Object value) {
        return value == null ? "" : String.valueOf(value);
    }

    /** The build's number, as Python's {@code BuildInfo.number} reads it. */
    private static long whole(Object value) {
        return value instanceof Number n ? n.longValue() : 0;
    }

    // ── The shared readings ───────────────────────────────────────────────

    /** A natal point as every runner prints it: {@code LAGNA}, {@code MIDHEAVEN}, or the graha's full key. */
    private static String natalKey(NatalPoint point) {
        return point.graha() == null ? point.point() : point.graha().fullKey();
    }

    /** A harmonic point as every runner prints it: a graha's full key, or the angle's name. */
    private static String harmonicKey(HarmonicPoint point) {
        return point.graha() == null ? point.point() : point.graha().fullKey();
    }

    /**
     * A koota's reading as every runner prints it: its fields in serde's
     * order, a member by its full key, a flag as 0 or 1 and no dosha as
     * {@code NONE}.
     */
    private static String readingText(KootaReading reading) {
        if (reading instanceof VashyaKoota k) {
            return k.relation().key();
        }
        if (reading instanceof TaraKoota k) {
            return k.brideToGroom() + " " + k.groomToBride();
        }
        if (reading instanceof YoniKoota k) {
            return k.bride().fullKey() + " " + k.groom().fullKey() + " " + k.relation().key();
        }
        if (reading instanceof MaitriKoota k) {
            return k.bride().fullKey() + " " + k.groom().fullKey() + " " + k.relation().key() + " " + flag(k.lifted());
        }
        if (reading instanceof GanaKoota k) {
            return k.bride().fullKey() + " " + k.groom().fullKey() + " " + flag(k.dosha()) + " " + flag(k.lifted());
        }
        if (reading instanceof BhakootKoota k) {
            BhakootExceptions e = k.exceptions();
            String dosha = k.dosha() == null ? "NONE" : k.dosha().key();
            return String.join(" ", String.valueOf(k.apart()), dosha, flag(e.oneLord()), flag(e.lordsFriends()),
                    flag(e.navamshaLordsFriends()), flag(e.taraPure()), flag(e.vashya()), flag(k.lifted()));
        }
        if (reading instanceof NadiKoota k) {
            return k.bride().fullKey() + " " + k.groom().fullKey() + " " + flag(k.dosha()) + " " + flag(k.lifted());
        }
        if (reading instanceof VarnaKoota k) {
            return k.bride().fullKey() + " " + k.groom().fullKey();
        }
        throw new IllegalStateException("a koota this runner does not know: " + reading);
    }

    /**
     * A consideration's reading as every runner prints it: its fields in
     * serde's order, a member by its full key (a boundary enum by its key)
     * and a flag as 0 or 1.
     */
    private static String poruthamText(PoruthamReading reading) {
        if (reading instanceof DhinamPorutham p) {
            return p.count() + " " + p.rule().key();
        }
        if (reading instanceof GanamPorutham p) {
            return p.bride().fullKey() + " " + p.groom().fullKey() + " " + flag(p.diminished());
        }
        if (reading instanceof YoniPorutham p) {
            return p.bride().fullKey() + " " + p.groom().fullKey() + " " + flag(p.hostile());
        }
        if (reading instanceof RasiPorutham p) {
            return String.valueOf(p.apart());
        }
        if (reading instanceof RasyadhipathiPorutham p) {
            return p.bride().fullKey() + " " + p.groom().fullKey() + " " + flag(p.brideCallsFriend()) + " "
                    + flag(p.groomCallsFriend());
        }
        if (reading instanceof VasyamPorutham p) {
            return flag(p.brideToGroom()) + " " + flag(p.groomToBride());
        }
        if (reading instanceof RajjuPorutham p) {
            return p.bride().key() + " " + p.groom().key();
        }
        if (reading instanceof VedhaiPorutham p) {
            return flag(p.pierced());
        }
        if (reading instanceof MahendraPorutham p) {
            return String.valueOf(p.count());
        }
        if (reading instanceof DeerghaPorutham p) {
            return String.valueOf(p.count());
        }
        throw new IllegalStateException("a porutham this runner does not know: " + reading);
    }

    /** A pair as every runner writes it, the degrees rounded alike. */
    private static String pairSaid(TajikaBetween p) {
        String yoga = p.yoga() != null ? p.yoga().key() : "-";
        return p.faster().fullKey() + ">" + p.slower().fullKey() + ":" + p.drishti().key() + ":" + yoga + ":"
                + fixed(p.apartDeg(), 6);
    }

    /** Afflictions joined by {@code +}, or {@code none}. */
    private static String clausesSaid(List<Affliction> clauses) {
        return clauses == null || clauses.isEmpty() ? "none" : join("+", clauses, Affliction::key);
    }

    /** A yoga that held, and what made it; {@code -} wherever there is none. */
    private static String heldSaid(HeldYearYoga h) {
        return String.join(":",
                h.yoga().key(),
                h.through() != null ? h.through().fullKey() : "-",
                h.entering() != null ? h.entering().fullKey() : "-",
                h.between() != null ? "pair" : "-",
                h.legs() != null ? join("/", h.legs(), ParityRunner::pairSaid) : "-",
                h.afflictions() != null
                        ? clausesSaid(h.afflictions().lagnesha()) + "/" + clausesSaid(h.afflictions().karyesha())
                        : "-");
    }

    /** Devotions as {@code graha:deity|deity:verse:withKetu}, joined by commas. */
    private static String devotionsSaid(List<Devotion> devotions) {
        return orDash(join(",", devotions, d -> d.graha().fullKey() + ":" + String.join("|", d.deities()) + ":"
                + d.verse() + ":" + lower(d.withKetu())));
    }

    /** Grahas by their full keys joined by {@code |}, empty for none. */
    private static String piped(List<Graha> grahas) {
        return join("|", grahas, Graha::fullKey);
    }

    /** A chart's Sarvatobhadra chakra, an instant's rows under {@code at}. */
    private static void putSarvatobhadra(String at, List<Sarvatobhadra> readings) {
        for (int k = 0; k < readings.size(); k++) {
            Sarvatobhadra one = readings.get(k);
            String key = at + "-" + k;
            Sarvatobhadra.Native n = one.nativePoints();
            put(key, one.maleficPoints() + " " + n.nakshatra().fullKey() + " " + n.rashi().fullKey() + " "
                    + n.tithi().fullKey() + " " + n.vara().fullKey() + " "
                    + orDash(join(",", one.points(),
                            p -> p.point() + ":" + grahaKeys(p.malefics()) + "/" + grahaKeys(p.benefics()))));
            for (Sarvatobhadra.GrahaVedha v : one.grahas()) {
                String star = v.place().star().abhijit() ? "ABHIJIT" : v.place().star().nakshatra().fullKey();
                put(key + "-" + v.graha().fullKey(), star + ":" + v.place().pada() + " " + v.motion() + " "
                        + v.nature() + " " + orDash(String.join(",", v.lines())) + " " + grahaKeys(v.joinedBy())
                        + " " + v.cells().size() + " "
                        + orDash(join(",", v.points(), Sarvatobhadra.PointStrike::point)));
            }
        }
    }

    /** A chart's Lal Kitab, each row under {@code at}. */
    private static void putLalKitab(String at, LalKitab lk) {
        LalKitab.Reading reading = lk.reading();
        LalKitab.Flags flags = reading.flags();
        LalKitab.Year year = lk.year();
        put(at, lk.cycle().planet().fullKey() + ":" + lk.cycle().year() + " " + year.year() + ":"
                + year.ruler().fullKey() + " " + grahaKeys(year.thirds()) + " " + lower(flags.ratandha()) + " "
                + lower(flags.nabalig()) + " " + grahaKeys(flags.dharmi()) + " "
                + orDash(join(",", flags.sathi(), ParityRunner::piped)));
        for (LalKitab.Planet p : reading.planets()) {
            put(at + "-planet-" + p.graha().fullKey(), p.house() + " " + orDash(String.join(",", p.dignities()))
                    + " " + orDash(join(",", p.owners(), o -> o.owner().fullKey() + ":" + o.regard())) + " "
                    + lower(p.awake()) + " " + lower(p.kayam()) + " "
                    + orDash(join(",", p.casts(), c -> c.to() + ":" + c.strength() + ":" + piped(c.onto()))));
        }
        for (LalKitab.House h : reading.houses()) {
            put(at + "-house-" + h.house(), grahaKeys(h.occupants()) + " "
                    + orDash(join(",", h.lookedAtBy(), l -> l.from() + ":" + l.strength())) + " "
                    + lower(h.awake()) + " " + h.waker().fullKey());
        }
        put(at + "-debts", orDash(join(",", reading.masnui(), m -> piped(m.pair()) + ":" + m.house() + ":"
                + m.countsAs())) + " "
                + orDash(join(",", reading.rinas(), r -> r.rin() + ":" + r.of().fullKey() + ":"
                        + join("|", r.seated(), s -> s.enemy().fullKey() + "@" + s.house())))
                + " " + orDash(join(",", reading.pitri(), p -> p.ninth().fullKey() + ":" + p.mercury())));
        put(at + "-periods", orDash(join(",", lk.periods(), p -> p.planet().fullKey() + ":" + p.from() + "-"
                + p.to())));
        put(at + "-annual", orDash(join(",", year.annual().planets(), p -> p.graha().fullKey() + ":"
                + p.house())));
    }

    /** A chart's remedies, each row under {@code at}. */
    private static void putRemedies(String at, Remedies rm) {
        Functional fn = rm.functional();
        Map<String, Object> rules = rm.rules();
        put(at, py(dig(rules, "functional", "scheme")) + " " + py(dig(rules, "shanti", "rik")) + " "
                + py(dig(rules, "devata", "sunWithKetu")) + " " + fn.lagna().fullKey() + " "
                + grahaKeys(fn.yogakarakas()) + " " + grahaKeys(fn.marakas()) + " " + fn.badhaka().house() + ":"
                + fn.badhaka().lord().fullKey());
        for (FunctionalRow row : fn.rows()) {
            put(at + "-nature-" + row.graha().fullKey(), orDash(ints(",", row.houses())) + " "
                    + orDash(join(",", row.clauses(), c -> c.kind() + ":" + c.house())) + " " + row.nature());
        }
        for (RemedySubject one : rm.subjects().subjects()) {
            put(at + "-subject-" + one.graha().fullKey(), orDash(String.join(",", one.reasons())));
        }
        AntardashaShanti running = rm.subjects().antardasha();
        if (running != null) {
            DashaShanti ds = running.shanti();
            String holds = orDash(join(",", running.holds(), h -> h == null ? "-" : lower(h)));
            put(at + "-antardasha", ds.mahadasha().fullKey() + " " + ds.antardasha().fullKey() + " " + ds.chapter()
                    + " " + ds.verses() + " " + ds.page() + " " + orDash(String.join(",", ds.conditions())) + " "
                    + orDash(String.join(",", ds.remedies())) + " " + holds);
        }
        for (Shanti sh : rm.shantis()) {
            String substance = sh.substance() == null || sh.substance().isEmpty() ? "-" : sh.substance();
            put(at + "-shanti-" + sh.graha().fullKey(), sh.image() + " " + sh.japaThousands() + " " + sh.samidh()
                    + " " + sh.food() + " " + sh.dakshina() + " " + sh.gem() + " " + substance + " "
                    + (sh.direction() != null ? sh.direction().fullKey() : "-") + " " + sh.mandala() + " " + sh.rik());
        }
        IshtaDevatas dv = rm.ishtaDevata();
        put(at + "-devata", dv.atmakaraka().fullKey() + " " + dv.karakamsha().fullKey());
        Map<String, IshtaDevata> devatas = new LinkedHashMap<>();
        devatas.put("rasi", dv.inRasi());
        devatas.put("navamsha", dv.inNavamsha());
        for (Map.Entry<String, IshtaDevata> named : devatas.entrySet()) {
            IshtaDevata one = named.getValue();
            put(at + "-devata-" + named.getKey(), py(dig(one.rules(), "sunWithKetu")) + " " + one.sign().fullKey()
                    + " " + devotionsSaid(one.devotions()) + " " + grahaKeys(one.minor()));
        }
        AmatyaDevatas am = dv.amatya();
        put(at + "-amatya", am.graha().fullKey() + " " + am.amsha().fullKey());
        Map<String, AmatyaDevata> amatyas = new LinkedHashMap<>();
        amatyas.put("rasi", am.inRasi());
        amatyas.put("navamsha", am.inNavamsha());
        for (Map.Entry<String, AmatyaDevata> named : amatyas.entrySet()) {
            AmatyaDevata reading = named.getValue();
            put(at + "-amatya-" + named.getKey(), reading.twelfth().sign().fullKey() + " "
                    + devotionsSaid(reading.twelfth().devotions()) + " " + grahaKeys(reading.twelfth().minor()) + " "
                    + reading.sign().fullKey() + " " + reading.house() + " " + devotionsSaid(reading.joined()));
        }
    }

    /** One matter's Tajika yogas, each row under {@code at}. */
    private static void putMatter(String at, TajikaMatter matter) {
        put(at, matter.sign().fullKey() + " " + matter.lagnesha().fullKey() + ">" + matter.karyesha().fullKey() + " "
                + lower(matter.sameLord()));
        put(at + "-pair", matter.between() != null ? pairSaid(matter.between()) : "-");
        put(at + "-unanswered", join(",", matter.unanswered(), YearYoga::key));
        put(at + "-held", join(" ", matter.held(), ParityRunner::heldSaid));
    }

    /** Pairs in antiscion as every runner prints them: their count, then each pair's planets, side, gap and orb. */
    private static void putAntiscionRows(String key, List<AntiscionRow> rows) {
        put(key + "-count", String.valueOf(rows.size()));
        for (int n = 0; n < rows.size(); n += 1) {
            AntiscionRow row = rows.get(n);
            put(key + "-" + n, row.first().fullKey() + " " + row.second().fullKey() + " " + flag(row.contrary()) + " "
                    + number(row.apartDeg()) + " " + number(row.orbDeg()));
        }
    }

    /** A muhurta answer's counts, hash and every window, as every runner prints them. */
    private static void putMuhurta(String prefix, MuhurtaAnswer answer) {
        put(prefix + "-counts", answer.windows().size() + " " + answer.closed().size() + " " + answer.daysJudged() + " "
                + answer.daysCut() + " " + answer.windowsBlackedOut() + " " + answer.ranking());
        put(prefix + "-hash", answer.provenance().contentHash());
        for (int k = 0; k < answer.windows().size(); k += 1) {
            MuhurtaWindow window = answer.windows().get(k);
            put(prefix + "-" + k, number(window.at().fromJd()) + " " + number(window.at().toJd()));
            put(prefix + "-" + k + "-clauses", join(" ", window.clauses(), clause -> clause.kind().clause()));
            put(prefix + "-" + k + "-bars",
                    orNone(join(" ", window.barredBy(), bar -> bar.tag() != null ? bar.tag() : bar.clause().clause())));
            List<String> placed = new ArrayList<>();
            for (MuhurtaClause c : window.clauses()) {
                if (c.kind() instanceof MuhurtaClauseKind.UnwantedPlacementClause unwanted) {
                    placed.add(unwanted.house() + ":" + join(",", unwanted.by(), Graha::fullKey));
                }
            }
            put(prefix + "-" + k + "-placed", orNone(String.join(" ", placed)));
            MuhurtaScore score = window.score();
            put(prefix + "-" + k + "-score", score == null
                    ? "none"
                    : String.join(" ", String.valueOf(score.value()),
                            score.cappedAt() == null ? "none" : String.valueOf(score.cappedAt()),
                            orNone(join(" ", score.factors(), f -> f.dimension() + ":" + f.weight() + ":"
                                    + (f.graha() == null ? "none" : f.graha().fullKey())))));
        }
        for (int j = 0; j < answer.closed().size(); j += 1) {
            ClosedDay day = answer.closed().get(j);
            put(prefix + "-closed-" + j, day.date().month() + "-" + day.date().day() + " "
                    + orNone(join(" ", day.by(), BlackoutKind::fullKey)));
        }
    }

    /** A festival answer's counts, hash, every observance and every Ekadashi fast, as every runner prints them. */
    private static void putFestivals(String prefix, FestivalAnswer answer) {
        put(prefix + "-counts", answer.observances().size() + " " + answer.unjudged().size());
        put(prefix + "-hash", answer.provenance().contentHash());
        for (int k = 0; k < answer.observances().size(); k += 1) {
            FestivalObservance observance = answer.observances().get(k);
            FestivalDecided decided = observance.decidedBy();
            String by;
            if ("GUARD".equals(decided.by())) {
                by = "guard:" + decided.index();
            } else if ("AFTER".equals(decided.by())) {
                by = "after:" + decided.rule() + ":" + decided.days();
            } else if ("EKADASHI".equals(decided.by())) {
                by = "ekadashi:" + (Boolean.TRUE.equals(decided.pierced()) ? "pierced" : "pure") + ":" + decided.excess();
            } else {
                by = "otherwise";
            }
            if (observance.extents().size() != 2) {
                throw new IllegalStateException("an observance has " + observance.extents().size() + " extents, not two");
            }
            FestivalExtent earlier = observance.extents().get(0);
            FestivalExtent later = observance.extents().get(1);
            put(prefix + "-" + k, String.join(" ",
                    observance.rule(),
                    observance.month().fullKey(),
                    lower(observance.adhika()),
                    observance.day().month() + "-" + observance.day().day(),
                    observance.caseHeld(),
                    by,
                    observance.choice(),
                    number(observance.tithi().fromJd()),
                    number(earlier.held()),
                    number(later.held()),
                    observance.malamasa() == null ? "-" : observance.malamasa().clause().key()));
        }
        for (int k = 0; k < answer.ekadashis().size(); k += 1) {
            EkadashiFast fast = answer.ekadashis().get(k);
            put(prefix + "-ekadashi-" + k, String.join(" ",
                    fast.rule(),
                    fast.tithi().fullKey(),
                    fast.month().fullKey(),
                    lower(fast.adhika()),
                    fast.day().month() + "-" + fast.day().day(),
                    fast.piercedAt() == null || fast.piercedAt().isEmpty() ? "-" : fast.piercedAt(),
                    lower(fast.pierced()),
                    fast.excess(),
                    fast.choice(),
                    number(fast.tithis().get(1).fromJd()),
                    parana(fast.parana())));
        }
        for (int k = 0; k < answer.dated().size(); k += 1) {
            DatedObservance kept = answer.dated().get(k);
            put(prefix + "-dated-" + k, kept.rule() + " " + kept.day().month() + "-" + kept.day().day() + " "
                    + kept.on().calendar().fullKey() + " " + kept.on().month() + "-" + kept.on().day());
        }
        // What published sets did, printed only where they did it, so an
        // answer asked without sets prints as it did.
        for (int k = 0; k < answer.observances().size(); k += 1) {
            FestivalObservance observance = answer.observances().get(k);
            Published p = observance.published();
            if (p == null) {
                continue;
            }
            String computed = p.computed() == null ? "-" : p.computed().month() + "-" + p.computed().day();
            put(prefix + "-published-" + k, observance.rule() + " " + p.status() + " " + p.set() + " "
                    + p.version() + " " + computed);
        }
        for (int k = 0; k < answer.added().size(); k += 1) {
            Published.Added added = answer.added().get(k);
            put(prefix + "-added-" + k, added.key() + " " + added.day().month() + "-" + added.day().day() + " "
                    + added.published().set());
        }
        for (int k = 0; k < answer.unplaced().size(); k += 1) {
            Published.Unplaced u = answer.unplaced().get(k);
            put(prefix + "-unplaced-" + k, u.set() + " " + u.entry() + " " + u.rule() + " " + u.day().month() + "-"
                    + u.day().day());
        }
        for (int k = 0; k < answer.applied().size(); k += 1) {
            Published.Applied a = answer.applied().get(k);
            put(prefix + "-applied-" + k, a.id() + " " + a.version() + " " + a.hash());
        }
        // Each group's span, printed only where there are some.
        java.util.function.Function<CalendarDate, String> on = day -> day.month() + "-" + day.day();
        for (int k = 0; k < answer.groups().size(); k += 1) {
            GroupSpan span = answer.groups().get(k);
            put(prefix + "-group-" + k, span.group() + " " + span.main() + " " + on.apply(span.first()) + " "
                    + on.apply(span.last()));
            put(prefix + "-group-" + k + "-members", span.members().stream()
                    .map(m -> m.rule() + ":" + (m.day() == null ? "-" : on.apply(m.day())))
                    .collect(java.util.stream.Collectors.joining(" ")));
            put(prefix + "-group-" + k + "-days", span.days().stream()
                    .map(d -> on.apply(d.day()) + ":" + (d.gap() ? "-" : String.join("+", d.members())))
                    .collect(java.util.stream.Collectors.joining(" ")));
        }
    }

    /** An Ashta Koota as every runner prints it, under {@code prefix}. */
    private static void putAshta(String prefix, AshtaKoota matched) {
        put(prefix + "-matching", number(matched.total()));
        for (KootaRow koota : matched.kootas()) {
            put(prefix + "-matching-" + koota.reading().koota().fullKey(), number(koota.points()) + " "
                    + number(koota.maxPoints()) + " " + readingText(koota.reading()));
        }
    }

    /** Ten considerations as every runner prints them, under {@code prefix}. */
    private static void putPorutham(String prefix, Porutham ten) {
        PoruthamException clauses = ten.exception();
        put(prefix + "-porutham", ten.agreeing() + " " + ten.chiefAgreeing() + " " + flag(clauses.oneLord()) + " "
                + flag(clauses.lordsFriendly()) + " " + flag(clauses.opposite()));
        for (PoruthamRow consideration : ten.considerations()) {
            put(prefix + "-porutham-" + consideration.reading().koota().fullKey(), flag(consideration.agrees()) + " "
                    + flag(consideration.lifted()) + " " + poruthamText(consideration.reading()));
        }
    }

    /** A reduction's steps, as every runner writes them. */
    private static String steps(Reduction reduction) {
        return ints("/", reduction.steps());
    }

    /**
     * The gloss's 29 by 7 hastas under Muhurta Chintamani and Samarangana: each
     * quantity {@code QUANTITY:count}, the vyaya's kind, the tara, then each
     * clause {@code CLAUSE:holds}.
     */
    private static void putAayadi(Context ctx) {
        for (var line : List.of(
                List.of("aayadi_chintamani", "CHINTAMANI", "ANURADHA"),
                List.of("aayadi_samarangana", "SAMARANGANA", "BHARANI"))) {
            var reading = ctx.almanac().aayadi(
                    com.teispace.teistro.request.AayadiSystem.byKey(line.get(1)).orElseThrow(), 29, 7,
                    Nakshatra.byKey(line.get(2)).orElseThrow(), null);
            var parts = new ArrayList<String>();
            for (var reckoned : reading.quantities()) {
                parts.add(reckoned.quantity().key() + ":" + reckoned.count());
            }
            parts.add("vyaya:" + (reading.vyaya() == null ? "-" : reading.vyaya().fullKey()));
            parts.add("tara:" + (reading.tara() == null ? "-" : reading.tara().key()));
            for (var judged : reading.clauses()) {
                parts.add(judged.clause().key() + ":" + judged.holds());
            }
            put(line.get(0), String.join(" ", parts));
        }
    }

    /** Ashwini's navatara chakra, every row {@code star:tara:round:special}. */
    private static void putNavatara(Context ctx) {
        var rows = new ArrayList<String>();
        for (var row : ctx.almanac().navatara(Nakshatra.ASHWINI)) {
            rows.add(row.nakshatra().fullKey() + ":" + row.tara().key() + ":" + row.cycle() + ":"
                    + (row.special() == null ? "-" : row.special().key()));
        }
        put("navatara", String.join(" ", rows));
    }

    /**
     * Two numerology requests, as every runner asks them: Balliett's own
     * example under the sources' readings, and her John Wanamaker under every
     * baseline reading.
     */
    private static void putNumerology(Context ctx) {
        Map<String, Object> baseline = map(
                "masters", "ELEVEN_TWENTY_TWO_THIRTY_THREE",
                "nameReduction", "WHOLE",
                "chaldeanCompound", "LETTER_TOTAL",
                "birthReduction", "DIGIT_SUM",
                "nonLatin", "SKIP");
        List<String> names = List.of("Henry Elder", "John Wanamaker");
        List<LocalDate> births = List.of(LocalDate.of(1872, 1, 17), LocalDate.of(1838, 7, 11));
        List<Map<String, Object>> rules = new ArrayList<>();
        rules.add(null);
        rules.add(baseline);
        for (int n = 0; n < names.size(); n += 1) {
            NumerologyProfile read = rules.get(n) == null
                    ? ctx.numerology().profile(names.get(n), births.get(n))
                    : ctx.numerology().profile(names.get(n), births.get(n),
                            rules.get(n) == null ? null : NumerologyRules.of(rules.get(n)));
            Map<String, NameNumber> systems = new LinkedHashMap<>();
            systems.put("pythagorean", read.pythagoreanName());
            systems.put("chaldean", read.chaldeanName());
            for (Map.Entry<String, NameNumber> system : systems.entrySet()) {
                NameNumber named = system.getValue();
                String compound = named.compound() == null ? "NONE" : String.valueOf(named.compound());
                String at = "numerology-" + n + "-" + system.getKey();
                put(at, named.total() + " " + compound + " " + steps(named.reduction()));
                for (int w = 0; w < named.words().size(); w += 1) {
                    WordNumber word = named.words().get(w);
                    String letters = join(",", word.letters(), letter -> letter.letter() + letter.value());
                    put(at + "-word-" + w, word.text() + " " + letters + " " + word.total() + " " + steps(word.reduction()));
                }
            }
            BirthNumber birth = read.pythagoreanBirth();
            String summed = birth.sum() == null ? "NONE" : steps(birth.sum());
            String apart = orDash(ints(",", birth.apart()));
            put("numerology-" + n + "-birth", steps(birth.month()) + " " + steps(birth.day()) + " " + steps(birth.year())
                    + " " + summed + " " + apart);
            put("numerology-" + n + "-chaldean-birth",
                    steps(read.chaldeanBirth().birth()) + " " + steps(read.chaldeanBirth().year()));
            BaselineNumerology own = read.baseline();
            put("numerology-" + n + "-baseline", own == null
                    ? "NONE"
                    : steps(own.soul()) + " " + steps(own.personality()) + " " + steps(own.chaldeanDestiny()));
        }
    }

    /** A calendar date as {@code year-month-day}. */
    private static String ymd(CalendarDate day) {
        return day.year() + "-" + day.month() + "-" + day.day();
    }

    /**
     * The studies every runner sends ({@code 03-design/research.md}): eight births at Kathmandu a few
     * years apart, the shipped yogas as the predicates, compared by alternate labels, read against their
     * own recombined population, each delivered by the Vimshottari at an event of its life under the
     * age shuffle, and compared again inside two strata of four.
     */
    private static void putResearch(Context geo) {
        Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(0));
        List<ResearchBirth> births = new ArrayList<>();
        List<Integer> groups = new ArrayList<>();
        for (int i = 0; i < 8; i += 1) {
            births.add(new ResearchBirth(2447000.25 + 977.3 * i, kathmandu, 20_700));
            groups.add(i % 2);
        }
        RuleRequest yogas = RuleRequest.builder().shipped(List.of(ShippedRules.YOGAS)).build();
        ResearchDesign design = ResearchDesign.of(map("groups", groups));
        ResearchCounts table = geo.research().counts(births, yogas, design,
                ResearchOptions.builder().holds(ResearchHolds.FORMED).build());
        put("research-counts-hash", table.provenance().inputHash());
        for (int k = 0; k < table.rows().size(); k += 1) {
            ResearchCounts.Row row = table.rows().get(k);
            put("research-counts-row-" + k, row.predicate() + " " + groupsOf(row.counts()));
        }
        putTested("compare", geo.research().compare(births, yogas, design,
                ResearchGroupTest.builder(5, 199, ResearchContrast.caseVsRest(1)).alpha(0.05).build(), null));
        putTested("expected", geo.research().expected(births, yogas, new ResearchControl(4, 3), null, null));
        List<ResearchSubject> subjects = new ArrayList<>();
        for (int i = 0; i < births.size(); i += 1) {
            ResearchBirth birth = births.get(i);
            subjects.add(new ResearchSubject(birth, birth.instant() + 9000.5 + 211 * i));
        }
        putTested("timed", geo.research().timed(subjects, yogas, DashaSystem.VIMSHOTTARI,
                ResearchEventShuffle.AGES_AT_EVENT, ResearchEventTest.builder(3, 49).build(), null));
        putTested("matched", geo.research().timed(subjects, yogas, DashaSystem.VIMSHOTTARI,
                new ResearchReferents(365.25, 30), ResearchEventTest.builder(7, 99).build(), null));
        List<Long> strata = new ArrayList<>();
        for (int i = 0; i < births.size(); i += 1) {
            strata.add((long) (i / 4));
        }
        putTested("strata", geo.research().compare(births, yogas, new ResearchDesign(groups, strata),
                ResearchGroupTest.builder(6, 199, ResearchContrast.caseVsRest(1)).build(), null));
    }

    private static String groupsOf(List<ResearchCounts.Group> counts) {
        List<String> out = new ArrayList<>();
        for (ResearchCounts.Group c : counts) {
            out.add(c.present() + ":" + c.absent() + ":" + c.unreadable() + ":" + c.unstable());
        }
        return String.join(",", out);
    }

    private static String optional(Double value) {
        return value == null ? "none" : number(value.doubleValue());
    }

    private static void putTested(String name, ResearchTested answer) {
        put("research-" + name + "-hash", answer.provenance().inputHash());
        put("research-" + name + "-test",
                answer.permutations() + " " + number(answer.resolution()) + " " + answer.enumerated() + " "
                        + answer.shuffle());
        for (int k = 0; k < answer.rows().size(); k += 1) {
            ResearchTested.Row r = answer.rows().get(k);
            ResearchTested.Pooled pooled = r.effect() == null ? null : r.effect().pooled();
            put("research-" + name + "-row-" + k, r.predicate() + " " + groupsOf(r.counts()) + " "
                    + optional(r.observed()) + " " + r.p().exceed() + " " + number(r.p().value()) + " "
                    + number(r.adjusted().maxT()) + " " + number(r.adjusted().holm()) + " "
                    + number(r.adjusted().bh()) + " " + optional(r.exact()) + " "
                    + optional(r.effect() == null ? null : r.effect().riskDifference().estimate()) + " "
                    + optional(r.expected() == null ? null : r.expected().expected()) + " "
                    + optional(pooled == null || pooled.riskRatio() == null ? null : pooled.riskRatio().estimate())
                    + " "
                    + optional(pooled == null || pooled.oddsRatio() == null ? null : pooled.oddsRatio().estimate())
                    + " " + optional(pooled == null ? null : pooled.homogeneityP()));
        }
    }

    /**
     * The Pancha Pakshi requests every runner sends, at Madras: a native by
     * birth star in the dark half under Pulippani's lengths and relations
     * over two days, and a bird named outright under the defaults for one.
     */
    private static void putPakshi(Context geo) {
        Observer madras = new Observer(new Longitude(80.2707), new Latitude(13.0827), new Altitude(6));
        List<PakshiDays> asked = List.of(
                geo.almanac().pakshi(date(1984, 10, 30), date(1984, 10, 31), madras, 19_800,
                        new PakshiNative.Star(Nakshatra.UTTARA_ASHADHA, Paksha.KRISHNA, "BY_PAKSHA"),
                        PakshiRules.of(map("subs", "PULIPPANI", "relations", "PULIPPANI"))),
                geo.almanac().pakshi(date(1991, 5, 21), null, madras, 19_800, PakshiNative.bird("OWL")));
        for (int r = 0; r < asked.size(); r += 1) {
            put("pakshi-" + r + "-hash", asked.get(r).provenance().inputHash());
            List<PakshiDay> days = asked.get(r).value();
            for (int n = 0; n < days.size(); n += 1) {
                PakshiDay one = days.get(n);
                String key = "pakshi-" + r + "-" + n;
                PakshiDay.Reading read = one.reading();
                if (read == null) {
                    put(key, ymd(one.date()) + " none");
                    continue;
                }
                PakshiDay.Bounds day = read.day();
                put(key, ymd(one.date()) + " " + day.vara().fullKey() + " " + day.paksha().fullKey() + " "
                        + number(day.sunrise()) + " " + number(day.sunset()) + " " + number(day.nextSunrise()) + " "
                        + read.bird() + " " + read.deathBird() + " " + lower(read.deadToday()) + " "
                        + String.join(",", read.eaters()));
                for (int k = 0; k < read.yamas().size(); k += 1) {
                    PakshiDay.Yama yama = read.yamas().get(k);
                    put(key + "-yama-" + k, yama.half() + " " + yama.yama() + " " + number(yama.span().fromJd()) + " "
                            + number(yama.span().toJd()) + " " + yama.activity() + " " + yama.quality() + " "
                            + join(",", yama.subs(), s -> s.activity() + ":" + s.owner() + ":" + s.share() + ":"
                                    + s.ownerIs() + ":" + number(s.span().toJd())));
                }
            }
        }
    }

    /**
     * One plan as the report prints it under {@code at}: its count, then each
     * item as its key and what {@code sdk}'s locale engine says for it.
     */
    private static void putPlan(Context sdk, String at, List<?> items) {
        put(at + "-count", items.size());
        for (int n = 0; n < items.size(); n += 1) {
            Object item = items.get(n);
            String key = String.valueOf(dig(item, "key"));
            Object params = dig(item, "params");
            String said = sdk.intl().renderJson(key, Json.write(params == null ? Map.of() : params)).text();
            put(at + "-" + n, key + ": " + said);
        }
    }

    /**
     * The rashifal batch every runner sends: a week read at sunrise with the
     * baseline's weekly scores, and a day read at 06:00 reporting only Mars's
     * and Saturn's events; both with each sign's plan.
     */
    private static void putRashifal(Context geo, Observer place) {
        RashifalRequest week = new RashifalRequest(date(2024, 6, 17), date(2024, 6, 23), place, 20700, null, null, null);
        RashifalRequest oneDay = new RashifalRequest(date(2024, 6, 17), null, place, 20700,
                Snapshot.of(map("at", "CLOCK", "hour", 6, "minute", 0)), List.of(Graha.MARS, Graha.SATURN), null);
        RashifalAnswers sealed = geo.chart().rashifalMany(List.of(week, oneDay), "WEEKLY", true);
        put("rashifal-hash", sealed.provenance().inputHash());
        List<RashifalAnswer> answers = sealed.value();
        for (int n = 0; n < answers.size(); n += 1) {
            RashifalAnswer answer = answers.get(n);
            RashifalPeriod period = answer.period();
            put("rashifal-" + n + "-period", ymd(period.first()) + " " + ymd(period.last()) + " "
                    + ymd(period.reference()) + " " + number(period.instant()));
            RashifalPanchanga limbs = period.panchanga();
            put("rashifal-" + n + "-panchanga",
                    limbs.tithi().fullKey() + " " + limbs.yoga().fullKey() + " " + limbs.muhurtaYogas());
            int transits = Math.min(period.transits().size(), period.retrograde().size());
            for (int g = 0; g < transits; g += 1) {
                Transit transit = period.transits().get(g);
                put("rashifal-" + n + "-transit-" + g, transit.sign().fullKey() + " " + number(transit.degrees()) + " "
                        + flag(period.retrograde().get(g)));
            }
            for (int r = 0; r < period.readings().size(); r += 1) {
                RashiReading reading = period.readings().get(r);
                SaturnStanding saturn = reading.saturn();
                String verdicts = join(",", reading.gochar().grahas(), g -> g.verdict().key());
                String sadeSati = saturn.sadeSati() == null || saturn.sadeSati().isEmpty() ? "-" : saturn.sadeSati();
                put("rashifal-" + n + "-" + r, reading.rashi().fullKey() + " " + saturn.house() + " " + sadeSati + " "
                        + flag(saturn.spell()) + " " + verdicts + " " + reading.events().size());
                for (int k = 0; k < reading.events().size(); k += 1) {
                    RashifalEvent event = reading.events().get(k);
                    Hit hit = event.hit();
                    put("rashifal-" + n + "-" + r + "-event-" + k, number(hit.instant()) + " " + hit.graha().fullKey()
                            + " " + hit.event().kind().key() + " " + event.sign().fullKey() + " " + event.house() + " "
                            + flag(event.goodHouse()));
                }
                if (answer.baseline() != null) {
                    BaselineScore score = answer.baseline().get(r);
                    String named = join(",", score.keyInfluences(),
                            k -> k.graha().fullKey() + ":" + k.house() + ":" + k.verdict().key());
                    LuckyElements lucky = score.lucky();
                    put("rashifal-" + n + "-" + r + "-baseline", score.overall() + " "
                            + join(",", score.areas(), area -> String.valueOf(area.getValue())) + " " + orNone(named)
                            + " " + lucky.colour().key() + " " + lucky.number() + " " + lucky.day().fullKey() + " "
                            + lucky.direction().fullKey() + " " + score.band().fullKey());
                }
                if (answer.plans() != null) {
                    putPlan(geo, "rashifal-" + n + "-" + r + "-plan", answer.plans().get(r));
                }
            }
        }
    }

    /**
     * Two pairs of names, as every runner asks them: a Devanagari pair whose
     * groom's syllable is Abhijit's, placed in Shravana, and an IAST pair.
     */
    private static void putNaam(Context ctx) {
        // The same code points as the Python runner's literals, escaped so no
        // editor can normalise them.
        List<String> brides = List.of("प्रिया", "kṛṣṇā");
        List<String> grooms = List.of("ज़ोया", "śyāma");
        List<Map<String, Object>> rules = List.of(
                map("name", map("abhijit", "SHRAVANA"), "koota", map("nadiDosha", "MIDDLE_ONLY")),
                map("name", map("latin", "IAST"), "porutham", map("deerghaBeyond", "SEVENTH")));
        for (int n = 0; n < brides.size(); n += 1) {
            NaamMilan read = ctx.matching().naam(brides.get(n), grooms.get(n),
                    rules.get(n) == null ? null : NaamRules.of(rules.get(n)));
            Map<String, NameSyllable> sides = new LinkedHashMap<>();
            sides.put("bride", read.bride());
            sides.put("groom", read.groom());
            for (Map.Entry<String, NameSyllable> side : sides.entrySet()) {
                NameSyllable name = side.getValue();
                String star = name.nakshatra() == null ? "NONE" : name.nakshatra().fullKey();
                put("naam-" + n + "-" + side.getKey(), name.cell() + " " + star + " " + name.quarter() + " "
                        + name.varga().key());
            }
            VargaKoota varga = read.varga();
            put("naam-" + n + "-varga", varga.bride().key() + " " + varga.groom().key() + " " + varga.relation().key());
            putAshta("naam-" + n, read.ashta());
            putPorutham("naam-" + n, read.porutham());
        }
    }

    /**
     * A child named by the cakra, as every runner asks it: Makara's
     * syllables, three names read under CASUAL and checked against Ardra's
     * third pada, a Krittika birth's names, and a book loaded and suggested
     * from, with one refusal.
     */
    private static void putNaming(Context ctx) {
        Function<Nakshatra, String> star = member -> member == null ? "NONE" : member.fullKey();
        Function<NameClauses, String> rows = clauses -> String.join(",", clauses.rows().stream()
                .map(row -> row.clause().key() + ":" + flag(row.holds()) + ":" + row.source().name()).toList());
        List<PadaSyllable> makara = ctx.naming().syllables(
                SyllablesOf.of(map("of", "RASHI", "rashi", "CAPRICORN")), null);
        for (int i = 0; i < makara.size(); i += 1) {
            PadaSyllable one = makara.get(i);
            String initials = String.join(",", one.initials().stream()
                    .map(initial -> initial.devanagari() + ":" + initial.by().name()).toList());
            put("naming-syllables-" + i, one.cell() + " " + star.apply(one.nakshatra()) + " "
                    + (one.pada() == null ? "NONE" : one.pada()) + " " + one.rashi().fullKey() + " "
                    + one.devanagari() + " " + one.iast() + " " + one.varga().key() + " " + initials);
        }
        List<NameRead> read = ctx.naming().read(List.of("राम", "Shiva", "ऐश्वर्य"),
                NamingRules.of(map("name", map("latin", "CASUAL"))));
        for (int i = 0; i < read.size(); i += 1) {
            NameRead one = read.get(i);
            if (one.refused() != null) {
                put("naming-read-" + i, "refused " + one.refused().field());
                continue;
            }
            put("naming-read-" + i, flag(one.reading().ambiguous()) + " " + one.reading().readings().size());
            for (int j = 0; j < one.reading().readings().size(); j += 1) {
                SpelledName reading = one.reading().readings().get(j);
                NameSyllable s = reading.syllable();
                put("naming-read-" + i + "-" + j, reading.spelled() + " " + s.cell() + " " + star.apply(s.nakshatra())
                        + " " + s.quarter() + " " + s.varga().key() + " " + reading.rashi().fullKey() + " "
                        + reading.clauses().syllables() + " " + reading.clauses().counted().key() + " "
                        + rows.apply(reading.clauses()));
            }
        }
        Birth ardra = Birth.of(map("nakshatra", "ARDRA", "pada", 3));
        List<NameChecked> checked = ctx.naming().check(List.of("चूडामणि", "गणेश", "ऐश्वर्य"), ardra, null);
        for (int i = 0; i < checked.size(); i += 1) {
            NameCheck c = checked.get(i).check();
            put("naming-check-" + i, c == null
                    ? "refused " + checked.get(i).refused().field()
                    : c.read().cell() + " " + c.prescribed().cell() + " " + flag(c.sameStar()) + " "
                            + flag(c.samePada()) + " " + flag(c.bySubstitute()) + " " + c.clauses().syllables());
        }
        Names names = ctx.naming().of(Birth.of(map("nakshatra", "KRITTIKA", "pada", 1)), null);
        put("naming-of", names.syllable().cell() + " " + names.syllable().devanagari() + " " + names.deity().fullKey());
        LoadedBook loaded = ctx.naming().load(Book.of(map("names", List.of(
                map("devanagari", "गणेश", "sex", "MALE"), map("devanagari", "गीता", "sex", "FEMALE"),
                map("devanagari", "गोपाल"), map("devanagari", "औषधि")))));
        String refused = String.join(",", loaded.refused().stream()
                .map(one -> one.index() + ":" + one.error().field()).toList());
        put("naming-load", loaded.book() + " " + loaded.names() + " " + refused);
        Suggestions found = ctx.naming().suggest(loaded.book(), ardra, null,
                NamingRules.of(map("finalA", "SILENT")));
        put("naming-suggest-prescribed", found.prescribed().cell() + " " + found.prescribed().devanagari());
        for (int k = 0; k < found.names().size(); k += 1) {
            Suggested one = found.names().get(k);
            put("naming-suggest-" + k, one.index() + " " + one.by().name() + " " + flag(one.samePada()) + " "
                    + one.reading().spelled() + " " + one.reading().clauses().syllables());
        }
        try {
            ctx.naming().of(Birth.of(map("nakshatra", "KRITTIKA", "pada", 5)), null);
            put("naming-refusal", "none");
        } catch (TeistroException error) {
            put("naming-refusal", error.status().key() + " " + error.field());
        }
    }

    /**
     * A local day's every field, under the same keys for a chart's day and an
     * almanac's, because the two layers hand back one record.
     */
    private static void putDay(String prefix, LocalDay day) {
        put(prefix + "-vara", day.vara().fullKey());
        put(prefix + "-sunrise", day.sunrise());
        put(prefix + "-sunset", day.sunset());
        put(prefix + "-next-sunrise", day.nextSunrise());
        put(prefix + "-date", day.date().year() + "-" + day.date().month() + "-" + day.date().day());
        put(prefix + "-calendar", day.date().calendar().fullKey());
        put(prefix + "-era", day.date().era() == null ? "none" : day.date().era().fullKey());
        put(prefix + "-era-year", day.date().eraYear());
        put(prefix + "-resolution", day.date().resolution().key());
        put(prefix + "-polar", day.polar() == null ? "none" : day.polar().kind().key() + "/" + day.polar().policy().key());
        String convention;
        if (day.air() != null && day.convention() != null) {
            convention = day.convention().key() + " " + number(day.air().pressureHpa()) + " hPa "
                    + number(day.air().temperatureC()) + " C";
        } else if (day.convention() != null) {
            convention = day.convention().key();
        } else {
            double altitude = day.customAltitudeDeg() == null ? 0.0 : day.customAltitudeDeg();
            convention = "custom " + number(altitude);
        }
        put(prefix + "-convention", convention);
    }

    /** A rendered message's parts as every runner writes them, the one text part made where no markup came. */
    private static String partShape(IntlRender rendered) {
        String parts = rendered.parts();
        List<?> written = list(Json.read(parts == null || parts.isEmpty() ? "[]" : parts));
        if (written.isEmpty()) {
            // Python's `message_parts`: no markup is the one text part, made
            // rather than carried. The Java binding has no such helper, so the
            // runner makes it from the blob's `parts` as Python's does.
            return "text:" + rendered.text();
        }
        List<String> said = new ArrayList<>();
        for (Object raw : written) {
            if ("text".equals(dig(raw, "type"))) {
                said.add("text:" + py(dig(raw, "value")));
            } else {
                Map<String, String> options = new TreeMap<>(ParityRunner::byCodePoint);
                if (dig(raw, "options") instanceof Map<?, ?> fields) {
                    for (Map.Entry<?, ?> option : fields.entrySet()) {
                        options.put(String.valueOf(option.getKey()), py(option.getValue()));
                    }
                }
                said.add(py(dig(raw, "kind")) + ":" + py(dig(raw, "name")) + "("
                        + join(",", new ArrayList<>(options.entrySet()), o -> o.getKey() + "=" + o.getValue()) + ")");
            }
        }
        return String.join("|", said);
    }

    /** A Tajika saham as every runner prints it. */
    private static String sahamSaid(TajikaSaham p) {
        String axis = p.inNodeAxis() == null ? "null" : lower(p.inNodeAxis());
        String seven = join(" ", p.seven(), s -> s.drishti().key() + "/" + s.relation().key() + "/" + flag(s.company()));
        return String.join(" | ",
                fixed(p.longitudeDeg(), 6) + " " + p.sign().fullKey() + " " + p.lord().fullKey() + " " + p.house() + " "
                        + lower(p.addedSign()),
                "S:" + join(",", p.strong(), SahamStrong::key) + " W:" + join(",", p.weak(), SahamWeak::key),
                p.lordVishwa() + " " + p.lordHarsha().key() + " " + axis,
                seven);
    }

    /** The dignities an essential dignity holds, in its fields' order, or {@code -}. */
    private static String dignitiesHeld(EssentialDignity dignity) {
        return orDash(String.join(",", dignityFlags(dignity)));
    }

    /** The dignity flags held, in Python's {@code dignity_flags} order. */
    private static List<String> dignityFlags(EssentialDignity d) {
        List<String> held = new ArrayList<>();
        if (d.house()) {
            held.add("house");
        }
        if (d.exaltation()) {
            held.add("exaltation");
        }
        if (d.triplicity()) {
            held.add("triplicity");
        }
        if (d.term()) {
            held.add("term");
        }
        if (d.face()) {
            held.add("face");
        }
        if (d.detriment()) {
            held.add("detriment");
        }
        if (d.fall()) {
            held.add("fall");
        }
        return held;
    }

    /** An almuten's totals, its winners and its partakers. */
    private static String ranked(Almuten almuten) {
        String totals = join(",", almuten.totals(), at -> String.valueOf(at.total()));
        return totals + " " + grahaKeys(almuten.almutens()) + " " + grahaKeys(almuten.partakers());
    }

    /** A perfection ahead, or {@code -}. */
    private static String perfectionSaid(Perfection found) {
        if (found == null) {
            return "-";
        }
        return found.planet().fullKey() + " " + found.aspect().key() + " " + number(found.days()) + " "
                + number(found.gapDeg());
    }

    /** A KP level: its lord and span. */
    private static String level(KpLevel at) {
        return at.lord().fullKey() + " " + at.span().start() + " " + at.span().end();
    }

    /** A KP point's lords. */
    private static String lords(KpLords of) {
        return of.sign().fullKey() + " " + level(of.star()) + " " + level(of.sub()) + " " + level(of.subSub());
    }

    /** A ruler's rejection, or {@code -}. */
    private static String rejection(KpRejection by) {
        return by == null ? "-" : by.retrograde().fullKey() + ":" + lower(by.byStar());
    }

    /** A Julian day that may be absent. */
    private static String bound(Double jd) {
        return jd == null ? "-" : number(jd.doubleValue());
    }

    /** An eclipse's moment, or {@code -}. */
    private static String eclipseMoment(EclipseMoment m) {
        return m == null ? "-" : number(m.at()) + "@" + number(m.altitudeDeg());
    }

    /** An eclipse seen from here, or {@code -}. */
    private static String eclipseSeen(EclipseSeen stretch) {
        return stretch == null ? "-" : number(stretch.from()) + ".." + number(stretch.to());
    }

    /** A segment of an outline by its kind, as Python names its class less {@code Segment}. */
    private static String segmentName(Segment step) {
        return step.getClass().getSimpleName().replaceFirst("Segment$", "").toUpperCase(Locale.ROOT);
    }

    /** A surface line: the canonical {@code area.operation} path, and this binding's member beside it. */
    private static void surface(String path, Reference member) {
        put("surface." + path, member == null ? "missing" : "present");
    }

    // ── The scenario ──────────────────────────────────────────────────────

    private static void run() {
        Teistro teistro = Teistro.open();

        // ── The library itself ────────────────────────────────────────────
        put("abi", teistro.abiVersion());
        put("sdk", teistro.sdkVersion());
        put("catalogue-version", teistro.catalogueVersion());
        put("default-profile", teistro.defaultProfile());
        Map<String, Object> build = teistro.buildInfo();
        put("build-sdk", text(build.get("sdk")));
        put("build-abi", whole(build.get("abi")));
        put("build-catalogue", whole(build.get("catalogue")));
        put("build-commit", text(build.get("commit")));
        put("build-dirty", Boolean.TRUE.equals(build.get("dirty")));
        put("build-target", text(build.get("target")));

        // ── A context ─────────────────────────────────────────────────────
        try (Context ctx = teistro.context(ContextOptions.builder()
                .profile("nepali-drik").locale("ne-Deva-NP").testProvider(true).build())) {
            put("profile", ctx.profile());
            put("locale", ctx.intl().locale());
            put("settings-hash", ctx.settingsHash());
            put("settings-fnv", fnv(ctx.settingsJson()));
            putNaam(ctx);
            putNaming(ctx);
            putNumerology(ctx);
            putNavatara(ctx);
            putAayadi(ctx);

            // ── The calendars ─────────────────────────────────────────────
            CalendarDate day = date(2015, 4, 14);
            CalendarDate bs = ctx.calendar().convert(day, Calendar.BIKRAM_SAMBAT);
            put("bs-year", bs.year());
            put("bs-month", bs.month());
            put("bs-day", bs.day());
            put("bs-era", bs.era() == null ? null : bs.era().fullKey());
            put("bs-era-year", bs.eraYear());
            put("bs-resolution", bs.resolution().key());
            long fixed = ctx.calendar().fixedOf(day);
            put("fixed", fixed);
            put("weekday", ctx.calendar().weekdayOf(day));
            put("month-length", ctx.calendar().monthLength(Calendar.GREGORIAN, 2024, 2));
            put("is-leap", ctx.calendar().isLeap(Calendar.GREGORIAN, 2024));
            CalendarDate jestha = Civil.date(Calendar.BIKRAM_SAMBAT, 2050, 2, 32);
            CalendarDate added = ctx.calendar().add(jestha, 32, 0, 0, Overflow.CONSTRAIN);
            put("bs-add", added.year() + "-" + added.month() + "-" + added.day());
            DateSpan age = ctx.calendar().between(jestha, added, Overflow.CONSTRAIN);
            put("bs-between", age.years() + " " + age.months() + " " + age.days());
            // The Kirat Yele Sambat (SR-96): Magh 1, 2082 BS opened 5086 and
            // the day before closed 5085.
            CalendarDate magh = ctx.calendar().inEra(
                    ctx.calendar().convert(date(2026, 1, 15), Calendar.BIKRAM_SAMBAT), Era.KIRAT_YELE);
            CalendarDate eve = ctx.calendar().inEra(
                    ctx.calendar().convert(date(2026, 1, 14), Calendar.BIKRAM_SAMBAT), Era.KIRAT_YELE);
            put("bs-kirat-yele", (magh.era() == null ? null : magh.era().fullKey()) + " " + magh.eraYear() + " " + eve.eraYear());
            java.util.List<?> packRows = (java.util.List<?>) ctx.almanac().festivalPack("INDIA_CENTRAL").get("rules");
            put("india-pack", packRows.size() + " " + ((java.util.Map<?, ?>) packRows.get(0)).get("key"));
            put("jd-of-fixed", teistro.julianDayOfFixed(fixed));
            CalendarFixedOfJdResult back = teistro.fixedOfJulianDay(2457126.75);
            put("fixed-of-jd", back.value());
            put("fraction-of-jd", back.fraction());

            // ── Time ──────────────────────────────────────────────────────
            CivilDateTime civil = new CivilDateTime(date(1986, 1, 1), new CivilTime(0, 20, 0, true, 0));
            ZoneSpec zone = new ZoneSpec(ZoneKind.IANA, 0, new Longitude(0), "Asia/Kathmandu");
            ZoneResolution resolved = ctx.time().resolve(civil, zone);
            put("resolve-jd", resolved.instantJdUtc());
            put("resolve-offset", resolved.offsetSeconds());
            put("resolve-era", resolved.era().key());
            put("resolve-source", resolved.source().key());
            put("resolve-time-known", resolved.timeKnown());
            put("resolve-tzdb", resolved.tzdbVersion());
            put("resolve-warnings", resolved.warnings().size());
            TimeCivilResult civilBack = ctx.time().civilOf(resolved.instantJdUtc(), zone, Calendar.GREGORIAN);
            put("civil-year", civilBack.civil().date().year());
            put("civil-minute", civilBack.civil().time().minute());
            put("civil-offset", civilBack.resolution().offsetSeconds());
            TimeConversion tt = ctx.time().convert(2451544.5, Scale.UTC, Scale.TT);
            put("tt-jd", tt.jd());
            put("tt-delta-t", tt.deltaTSeconds());
            put("tt-delta-t-source", tt.deltaTSource().key());
            put("tt-delta-t-model", tt.deltaTModel());
            DeltaT delta = ctx.time().deltaT(2451544.5);
            put("delta-t-seconds", delta.seconds());
            put("delta-t-source", delta.source().key());

            // ── Keys ──────────────────────────────────────────────────────
            long identifier = ctx.keys().id("graha.SUN");
            put("key-id", identifier);
            put("key-name", ctx.keys().name(identifier));
            try {
                ctx.keys().id("graha.SUNN");
                put("refusal", "none");
            } catch (TeistroException error) {
                put("refusal-status", error.status().key());
                put("refusal-detail", error.detail());
                put("refusal-hint-names-sun", error.hint().contains("SUN"));
            }

            // ── The locale engine ─────────────────────────────────────────
            IntlRender rendered = ctx.intl().render("sdk.reason.grahaInBhava",
                    map("graha", map("$entity", "graha.JUPITER"), "bhava", 7));
            put("render-fnv", fnv(rendered.text()));
            put("render-length", rendered.text().codePointCount(0, rendered.text().length()));
            put("render-resolved-from", rendered.resolvedFrom());
            put("render-fallback", rendered.isFallback() != 0);
            // A rendered message's parts, which is what a rich renderer walks.
            // `sdk.reason.lordship` is one of the two shipped messages carrying
            // `{#b}`; the plain one beside it holds every binding to the rule
            // that no markup means the one text part, made rather than carried.
            IntlRender rich = ctx.intl().render("sdk.reason.lordship",
                    map("graha", map("$entity", "graha.JUPITER"), "bhava", 5));
            put("render-rich-parts", partShape(rich));
            put("render-plain-parts", partShape(rendered));
            put("has-message", ctx.intl().has("sdk.reason.grahaInBhava"));
            put("has-missing-message", ctx.intl().has("sdk.nope.missing"));
            put("transliterated", ctx.intl().transliterate(
                    "सूर्य बृहस्पति"));
            Messages.EntityForms sun = ctx.intl().entity("graha.SUN");
            put("entity-sun-name", sun.name());
            put("entity-sun-iast", sun.iast());
            put("entity-sun-glyph", sun.glyph());
            put("entity-sun-gender", sun.gender() == null ? null : sun.gender().value());
            put("message-graha-in-bhava",
                    ctx.intl().messages().sdk().reason().grahaInBhava(7, Messages.GrahaKey.JUPITER));
            put("message-bs-date", ctx.intl().messages().sdk().calendar().bikramSambat().date().long_(
                    1, "\u092c\u0948\u0936\u093e\u0916", 2072));

            // ── Positions ─────────────────────────────────────────────────
            Frame frame = teistro.canonicalFrame();
            put("frame-centre", frame.centre().key());
            put("frame-coordinates", frame.coordinates().key());
            put("frame-bits", teistro.packFrame(frame));
            put("frame-round-trip", teistro.unpackFrame(teistro.packFrame(frame)).centre() == frame.centre());
            PositionGrid sky = ctx.positions(new double[] {2451545.0, 2451546.0},
                    List.of(Body.SUN, Body.MOON, Body.MARS));
            put("cells", sky.cellCount());
            put("positions-scale", sky.timeScale().key());
            put("positions-bodies", join(",", sky.bodyKeys(), Body::key));
            for (int index = 0; index < sky.cellCount(); index += 1) {
                Cell cell = sky.at(index / sky.bodyCount(), index % sky.bodyCount());
                put("cell-" + index + "-lon", cell.longitude());
                put("cell-" + index + "-lat", cell.latitude());
                put("cell-" + index + "-dist", cell.distance());
                put("cell-" + index + "-lon-speed", cell.longitudeSpeed());
                put("cell-" + index + "-status", cell.status());
            }
            put("steps", join(",", sky.stepsApplied(), step -> step.name() + ":" + step.implementation().key()));
            put("provenance-fnv", fnv(sky.provenanceJson()));
            Provenance provenance = sky.provenance();
            put("provenance-profile", provenance.profile());
            put("provenance-settings-hash", provenance.settingsHash());
            put("provenance-provider-frame", provenance.provider().frame());

            // ── The chart the topocentric profile founds ──────────────────
            // `nepali-drik`'s frame is topocentric, as every recorded chart
            // in the corpus is; the chart itself is compared.
            Observer place = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            Chart placed = ctx.chart().found(2451545, place, 20700, ChartOptions.none());
            put("chart-under-topocentric", "founded");
            put("topocentric-steps", String.join(",", placed.batch().stepsApplied()));
            put("topocentric-lagna", placed.lagnaDeg());
            for (int j = 0; j < placed.grahas().size(); j += 1) {
                PlacedGraha graha = placed.grahas().get(j);
                put("topocentric-graha-" + j, graha.graha().fullKey());
                put("topocentric-graha-" + j + "-lon", graha.longitudeDeg());
                put("topocentric-graha-" + j + "-lat", graha.latitudeDeg());
                put("topocentric-graha-" + j + "-speed", graha.speedDegPerDay());
            }

            // ── A chart founded on a classical astronomy ──────────────────
            // The Surya Siddhanta by name, which every binding reaches
            // through the selector and must read back alike, deviation and all.
            try (Context classical = teistro.context(ContextOptions.builder()
                    .profile("surya-siddhanta").ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                Chart siddhanta = classical.chart().found(2447995.4895833335, place, 20700, ChartOptions.none());
                put("classical-steps", String.join(",", siddhanta.batch().stepsApplied()));
                put("classical-lagna", siddhanta.lagnaDeg());
                put("classical-sunrise", siddhanta.day().sunrise());
                Deviation deviation = Objects.requireNonNull(siddhanta.provenance().deviation(),
                        "the Surya Siddhanta chart carries no deviation");
                put("classical-deviation", deviation.model() + ": " + deviation.detail());
                for (int j = 0; j < siddhanta.grahas().size(); j += 1) {
                    put("classical-graha-" + j + "-lon", siddhanta.grahas().get(j).longitudeDeg());
                }
            }

            // ── A chart and an almanac, under a geocentric profile ────────
            // A layout of the consumer's own, registered on the context the
            // charts are drawn under: the South Indian row renamed.
            Map<String, Object> kerala;
            try (Context shipped = teistro.context(ContextOptions.builder().testProvider(true).build())) {
                kerala = shipped.chart().layout(ChartLayout.SOUTH_INDIAN);
            }
            kerala.put("key", "ACME_KERALA");
            // A varga scheme the settings choose (`03-design/varga-schemes.md`):
            // Kashinatha's hora for the D2, and a consumer's broken row refused
            // with its field in the message.
            try (Context hora = teistro.context(ContextOptions.builder().testProvider(true)
                    .settingsJson("{\"vargas\":{\"schemes\":{\"D2\":{\"kind\":\"NAMED\",\"which\":\"KASHINATHA\"}}}}")
                    .build())) {
                Observer horaPlace = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                VargaChart d2 = hora.chart()
                        .found(2_451_545.0, horaPlace, 20_700, ChartOptions.builder().vargas(Varga.D2).build())
                        .vargas().get(0);
                for (int j = 0; j < d2.grahas().size(); j++) {
                    PlacedInVarga inHora = d2.grahas().get(j);
                    put("varga-scheme-kashinatha-graha-" + j,
                            inHora.graha().fullKey() + " " + inHora.at().sign().fullKey());
                }
            }
            String broken = "{\"vargas\":{\"schemes\":{\"D9\":{\"kind\":\"CUSTOM\",\"classifier\":\"ALL\","
                    + "\"groups\":[{\"spans\":{\"spans\":\"EQUAL\"},\"map\":{\"map\":\"LISTED\",\"signs\":[0]}}]}}}}";
            try {
                teistro.context(ContextOptions.builder().testProvider(true).settingsJson(broken).build()).close();
                put("varga-scheme-refused", false);
            } catch (TeistroException error) {
                put("varga-scheme-refused", error.getMessage().contains("vargas.schemes.D9.groups[0].map.signs"));
            }
            // A dasha system of the consumer's own, the same definition every
            // runner registers (`03-design/dasha-kernels.md`).
            String parityDasha = "{\"kernel\":\"UDU\",\"key\":\"ACME_PARITY\",\"sources\":[\"the parity scenario\"],"
                    + "\"lords\":[{\"graha\":\"SUN\",\"years\":5},{\"graha\":\"MOON\",\"years\":10},"
                    + "{\"graha\":\"MARS\",\"years\":7},{\"graha\":\"MERCURY\",\"years\":12}],"
                    + "\"reference\":\"MULA\",\"count\":\"TO_REFERENCE\",\"span\":2,\"offset\":1,\"repeats\":true,"
                    + "\"year_length\":\"SAVANA_360\",\"depth\":2}";
            try (Context geo = teistro.context(ContextOptions.builder()
                    .profile("parashari-classical").locale("ne-Deva-NP").testProvider(true)
                    .layoutsJson(Json.write(List.of(kerala))).dashasJson("[" + parityDasha + "]").build())) {
                put("geo-profile", geo.profile());
                put("geo-settings-hash", geo.settingsHash());
                charts(ctx, geo, place);
                almanac(geo, place);
                rites(geo);
                putRashifal(geo, place);
                putPakshi(geo);
                putResearch(geo);
            }
            // `festivals.observer` (festival-traditions.md): the Vaishnava's
            // Ekadashi alone of Dharmasindhu's three, by the setting alone.
            try (Context vaishnava = teistro.context(ContextOptions.builder()
                    .profile("parashari-classical").testProvider(true)
                    .settingsJson("{\"festivals\": {\"observer\": \"VAISHNAVA\"}}").build())) {
                FestivalAnswer kept = vaishnava.almanac().festivals(date(2024, 10, 10), date(2024, 11, 3), place,
                        20700, FestivalRequest.of(map("rules", "DHARMASINDHU")));
                List<String> fasts = new ArrayList<>();
                for (EkadashiFast fast : kept.ekadashis()) {
                    fasts.add(fast.rule() + " " + fast.day().month() + "-" + fast.day().day());
                }
                put("festivals-observer", String.join(",", fasts));
            }

            // ── The Black Moon Lilith ─────────────────────────────────────
            // The osculating apogee of two charts over the built-in sky, which
            // the test provider cannot place: every column moves, and a wrong
            // stride shows (03-design/lilith.md).
            try (Context western = teistro.context(ContextOptions.builder()
                    .profile("western-tropical-default").ephemeris(Ephemeris.BUILTIN).build())) {
                ChartBatch held = western.chart().foundMany(new double[] {2_451_545.0, 2_460_676.5}, place, 20700,
                        ChartOptions.builder().lilith(Lilith.OSCULATING).build());
                int k = 0;
                for (Chart chart : held) {
                    put("lilith-" + k++, lilithLine(chart));
                }
            }

            // ── The zones ─────────────────────────────────────────────────
            // Both packs, signed by the gate over this build's sky
            // (03-design/change-packs.md): each loaded and named, and a day
            // read from them the day computed.
            ContextOptions packSky = ContextOptions.builder().profile("nepali-drik").ephemeris(Ephemeris.BUILTIN).build();
            try (Context computed = teistro.context(packSky); Context packed = teistro.context(packSky)) {
                byte[] publisher = packFile("publisher.key");
                try {
                    put("packs-swapped", packed.almanac().loadChangePack(packFile("change.pack"),
                            packFile("sunrise.sig"), publisher).hash());
                } catch (TeistroException error) {
                    put("packs-swapped", "refused " + error.field());
                }
                ChangePackInfo change = packed.almanac().loadChangePack(packFile("change.pack"),
                        packFile("change.sig"), publisher);
                put("packs-change", change.run().fromJd() + " " + change.run().toJd() + " " + change.sky() + " "
                        + change.hash());
                SunrisePackInfo suns = packed.almanac().loadSunrisePack(packFile("sunrise.pack"),
                        packFile("sunrise.sig"), publisher);
                put("packs-sunrise", suns.run().fromJd() + " " + suns.run().toJd() + " " + suns.places() + " "
                        + suns.sky() + " " + suns.hash());
                String packDay = packed.almanac().day(date(2026, 11, 1), place, 20700).provenance().contentHash();
                put("packs-day", packDay.equals(computed.almanac().day(date(2026, 11, 1), place, 20700).provenance()
                        .contentHash()) ? "as computed" : "another day");
            }
            // A signed one-zone pack of an imagined release, so a provenance
            // naming it can only have come from the pack (03-design/zone-packs.md).
            try (Context zoned = teistro.context(ContextOptions.builder()
                    .profile("nepali-drik").ephemeris(Ephemeris.BUILTIN).build())) {
                java.util.function.Function<ZoneDatabase, String> zonesLine = zones -> zones.source() + " "
                        + zones.version() + " " + zones.zones() + " " + zones.bundled();
                put("time-zone-database", zonesLine.apply(zoned.time().zoneDatabase()));
                // Two Kathmandu noons on its zone, before the pack replaces the
                // database: 1985 on +05:30 and 2026 on +05:45, each chart its own.
                ChartBatch zonedCharts = zoned.chart().foundMany(new double[] {2446217.770833, 2461192.760417},
                        place, Civil.ianaZone("Asia/Kathmandu"), ChartOptions.builder().build());
                var stated = zonedCharts.provenance().time().clock();
                StringBuilder offsets = new StringBuilder();
                for (Chart chart : zonedCharts) {
                    offsets.append(chart.utcOffsetSeconds()).append(' ');
                }
                put("chart-in-zone", offsets + "" + stated.offset() + " " + stated.tzdbVersion());
                java.util.HexFormat hex = java.util.HexFormat.of();
                put("almanac-packs-held", zoned.almanac().changePack().map(ChangePackInfo::hash).orElse("none") + " "
                        + zoned.almanac().sunrisePack().map(SunrisePackInfo::hash).orElse("none"));
                put("time-zone-pack", zonesLine.apply(zoned.time().loadZones(
                        "{\"format\":\"teistro.zones/1\",\"version\":\"2099a\",\"zones\":{\"Asia/Kathmandu\":\"VFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAEAAAAAAAAAVFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAAAAAwAAABD/////ofJ9hAAAAAAeGDCoAQIAAE/8AAAAAE1YAAQAAFDcAApMTVQAKzA1MzAAKzA1NDUACjwrMDU0NT4tNTo0NQo=\"},\"links\":{\"Asia/Katmandu\":\"Asia/Kathmandu\"}}"
                                .getBytes(StandardCharsets.UTF_8),
                        hex.parseHex("73a4a729d2d30fdf174da7411bf20d8ff297231d816d0004b7435b6e7b70449d2e128616f7fb7cdcb2d6d0aecab2e1a287f806da782520c99bfe770dd0b9b406"),
                        hex.parseHex("ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c"),
                        "2099a")));
                var clock = zoned.almanac()
                        .inZone(date(2026, 11, 1), date(2026, 11, 1), place, Civil.ianaZone("Asia/Kathmandu"))
                        .provenance().time().clock();
                put("almanac-in-zone", clock.offset() + " " + clock.abbreviation() + " " + clock.tzdbVersion());
                ChangePoints changes = zoned.almanac().changes(
                        com.teispace.teistro.request.ChangesRequest.builder()
                                .first(new com.teispace.teistro.request.DayAsked(1, 11, 2026))
                                .last(new com.teispace.teistro.request.DayAsked(2, 11, 2026))
                                .latitudeDeg(place.latitudeDeg().value())
                                .longitudeDeg(place.longitudeDeg().value())
                                .altitudeM(place.altitudeM().value())
                                .utcOffsetSeconds(20_700)
                                .build());
                ChangePoints.Point point = changes.points().get(0);
                put("almanac-changes", changes.points().size() + " " + point.kind() + " " + point.from() + " "
                        + point.to());
                // November 2026's calendar cells (03-design/month-cells.md).
                List<DayCells.Cell> cells = zoned.almanac().cells(
                        com.teispace.teistro.request.CellsRequest.builder()
                                .first(new com.teispace.teistro.request.DayAsked(1, 11, 2026))
                                .last(new com.teispace.teistro.request.DayAsked(30, 11, 2026))
                                .latitudeDeg(place.latitudeDeg().value())
                                .longitudeDeg(place.longitudeDeg().value())
                                .altitudeM(place.altitudeM().value())
                                .utcOffsetSeconds(20_700)
                                .build()).cells();
                put("almanac-cells", cells.size() + " " + cells.get(0).tithi().fullKey() + " " + cells.get(0).kind()
                        + " " + cells.stream().filter(cell -> cell.kind() == DayCells.Kind.KSHAYA).count()
                        + " " + cells.stream().filter(cell -> cell.kind() == DayCells.Kind.VRIDDHI).count()
                        + " " + cells.stream().mapToInt(cell -> cell.ends().size()).sum());
            }

            // ── The lagna table and the homa ahuti ────────────────────────
            // 15 June 2025 at Kathmandu over the built-in sky, each sign's span
            // (03-design/amrit-kalam-and-lagnas.md §2) and each graha's share
            // (crux C751).
            try (Context builtin = teistro.context(ContextOptions.builder()
                    .profile("nepali-drik").ephemeris(Ephemeris.BUILTIN).build())) {
                var lagnaDay = builtin.almanac().day(date(2025, 6, 15), place, 20700, true, true);
                var tables = new LinkedHashMap<String, List<? extends Span<? extends Catalogued>>>();
                tables.put("lagnas", lagnaDay.lagnas());
                tables.put("homa-ahuti", lagnaDay.homaAhuti());
                put("lagnas-count", lagnaDay.lagnas().size());
                put("homa-ahuti-count", lagnaDay.homaAhuti().size());
                for (var table : tables.entrySet()) {
                    for (int j = 0; j < table.getValue().size(); j += 1) {
                        var span = table.getValue().get(j);
                        put(table.getKey() + "-" + j, String.join(" ", span.member().fullKey(),
                                number(span.whole().fromJd()), number(span.whole().toJd()),
                                number(span.inside().fromJd()), number(span.inside().toJd())));
                    }
                }
            }

            // ── The day's markers ─────────────────────────────────────────
            // 11 June 2025 at Kathmandu over the built-in sky, the full Moon
            // passing from Jyeshtha in Scorpio to Mula (03-design/day-markers.md
            // §3): the members only.
            try (Context builtin = teistro.context(ContextOptions.builder()
                    .profile("nepali-drik").ephemeris(Ephemeris.BUILTIN).build())) {
                var markedDay = builtin.almanac().of(date(2025, 6, 11), date(2025, 6, 11), place, 20700,
                        null, null, false, false, false, false, false, false, 0, true, true, true, true).at(0);
                var keys = new java.util.ArrayList<String>();
                for (var span : markedDay.markers()) {
                    keys.add(span.member().fullKey());
                }
                put("markers", String.join(" ", keys));
                var gowri = new java.util.ArrayList<String>();
                for (var part : markedDay.gowri()) {
                    gowri.add(part.gowri().fullKey());
                }
                put("gowri", String.join(" ", gowri));
                var velas = new java.util.ArrayList<String>();
                for (var part : markedDay.velas()) {
                    velas.add(part.vela().fullKey());
                }
                put("velas", String.join(" ", velas));
                var band = markedDay.uncertainty().orElseThrow();
                java.util.function.Function<java.util.Optional<Double>, String> sigma =
                        value -> value.map(ParityRunner::number).orElse("-");
                put("uncertainty.band", band.band().key());
                // Each number its own line, so it is compared as a number.
                put("uncertainty.delta-t", number(band.deltaTSeconds()));
                put("uncertainty.limbs", sigma.apply(band.limbsSeconds()));
                put("uncertainty.sunrise", sigma.apply(band.sunriseSeconds()));
                put("uncertainty.moonrise", sigma.apply(band.moonriseSeconds()));
            }

            // ── The sky view ──────────────────────────────────────────────
            // Kathmandu at 18:00 UTC on 31 October 2026 over the built-in sky
            // (03-design/sky-view.md): the hash, each list's length, the Moon
            // and the ascendant.
            SkyViewAnswer skyView;
            try (Context builtin = teistro.context(ContextOptions.builder()
                    .profile("nepali-drik").ephemeris(Ephemeris.BUILTIN).build())) {
                skyView = builtin.almanac().skyView(2_461_345.25, place, null, null, null, null, null, null);
            }
            put("sky-view-hash", skyView.provenance().contentHash());
            put("sky-view-count", skyView.value().grahas().size() + " " + skyView.value().stars().size() + " "
                    + skyView.value().ecliptic().size() + " " + skyView.value().horizon().size());
            GrahaSky skyMoon = skyView.value().graha(Graha.MOON).orElseThrow();
            put("sky-view-moon", String.join(" ", number(skyMoon.altitudeDeg()),
                    number(skyMoon.refractedAltitudeDeg()), number(skyMoon.azimuthDeg())));
            EclipticPoint skyAscendant = skyView.value().ecliptic().stream()
                    .filter(point -> "ASCENDANT".equals(point.kind())).findFirst().orElseThrow();
            put("sky-view-ascendant", String.join(" ", number(skyAscendant.longitudeDeg()),
                    number(skyAscendant.azimuthDeg())));

            // ── The sky pose ──────────────────────────────────────────────
            // The same sky through a phone's camera facing east-south-east,
            // tipped up and turned (03-design/sky-pose.md): the hash, the
            // vertical field, how many of each list are in view, the Moon's
            // placement and the ascendant's.
            SkyPoseAnswer skyPose;
            try (Context builtin = teistro.context(ContextOptions.builder()
                    .profile("nepali-drik").ephemeris(Ephemeris.BUILTIN).build())) {
                skyPose = builtin.almanac().skyPose(2_461_345.25, place, new DevicePose(25.0, 0.5625, 100.0, 66.0,
                        -12.0), null, null, null, null, null, null);
            }
            put("sky-pose-hash", skyPose.provenance().contentHash());
            put("sky-pose-vertical", number(skyPose.value().verticalFovDeg()));
            SkyScreen skyScreen = skyPose.value().screen();
            Function<List<ScreenPlacement>, String> inView = list -> Long.toString(
                    list.stream().filter(ScreenPlacement::inView).count());
            put("sky-pose-in-view", String.join(" ", inView.apply(skyScreen.grahas()),
                    inView.apply(skyScreen.stars()), inView.apply(skyScreen.ecliptic()),
                    inView.apply(skyScreen.horizon())));
            Function<ScreenPlacement, String> onScreen = one -> String.join(" ", Boolean.toString(one.inView()),
                    one.x() == null ? "null" : number(one.x()), one.y() == null ? "null" : number(one.y()),
                    number(one.offAxisDeg()));
            int skyMoonAt = 0;
            while (skyPose.value().sky().grahas().get(skyMoonAt).graha() != Graha.MOON) {
                skyMoonAt++;
            }
            put("sky-pose-moon", onScreen.apply(skyScreen.grahas().get(skyMoonAt)));
            put("sky-pose-ascendant", onScreen.apply(skyPose.value().ascendant().orElseThrow().getValue()));

            // ── The panchanga's own longitudes ────────────────────────────
            // Two instants in Kathmandu over the built-in sky
            // (03-design/panchanga-reach.md §3): the hash, then each
            // instant's Sun, Moon, elongation and yoga sum, and its tithi,
            // nakshatra and yoga.
            LimbAnglesAnswer limbAngles;
            BlackoutsAnswer season;
            try (Context builtin = teistro.context(ContextOptions.builder()
                    .profile("nepali-drik").ephemeris(Ephemeris.BUILTIN).build())) {
                limbAngles = builtin.almanac().limbAngles(place, List.of(2_461_345.25, 2_461_360.5));
                season = builtin.almanac().blackouts(date(2026, 1, 1), date(2026, 12, 31), 20_700,
                        List.of(BlackoutKind.CHATURMAS, BlackoutKind.ADHIKA_MASA, BlackoutKind.KHARMAS));
            }
            put("limb-angles-hash", limbAngles.provenance().contentHash());
            put("limb-angles-count", Integer.toString(limbAngles.value().size()));
            for (int n = 0; n < limbAngles.value().size(); n++) {
                LimbAngles angles = limbAngles.value().get(n);
                put("limb-angles-" + n, String.join(" ", number(angles.sunDeg()), number(angles.moonDeg()),
                        number(angles.elongationDeg()), number(angles.yogaDeg()), angles.tithi().key(),
                        angles.nakshatra().key(), angles.yoga().key()));
            }

            // ── The season's blackouts ────────────────────────────────────
            // Chaturmas, the malmas and Kharmas over 2026 by nepali-drik,
            // days read at +05:45 (03-design/panchanga-reach.md §2): the
            // hash, then each blackout's kind and bounds.
            put("blackouts-hash", season.provenance().contentHash());
            put("blackouts-count", Integer.toString(season.value().size()));
            for (int n = 0; n < season.value().size(); n++) {
                Blackout closed = season.value().get(n);
                put("blackouts-" + n, String.join(" ", closed.kind().key(), number(closed.at().fromJd()),
                        number(closed.at().toJd())));
            }

            // ── The moonrise convention ───────────────────────────────────
            // Kathmandu on 5 January 2026 over the built-in sky under nepali-drik
            // (SR-102, SR-113): the day opens at the disc's centre with refraction
            // while the Moon rises by the upper limb; then the Moon asked for the
            // centre too, and both under the horizon model's refracted dip.
            String[][] moonCases = {
                {"own", "{}"},
                {"centre", "{\"day\":{\"moonrise\":{\"kind\":\"NAMED\",\"which\":\"CENTRE_REFRACTION\"}}}"},
                {"dipped", "{\"day\":{\"horizon\":{\"dip\":\"REFRACTED\"}}}"},
            };
            for (String[] moonCase : moonCases) {
                try (Context moonSky = teistro.context(ContextOptions.builder()
                        .profile("nepali-drik").settingsJson(moonCase[1]).ephemeris(Ephemeris.BUILTIN).build())) {
                    AlmanacDay moonDay = moonSky.almanac().of(date(2026, 1, 5), date(2026, 1, 5), place, 20700)
                            .iterator().next();
                    double firstRise = moonDay.moonEvents().stream().filter(MoonEventMoment::rise)
                            .mapToDouble(MoonEventMoment::instant).findFirst().orElse(0.0);
                    put("moonrise-" + moonCase[0], number(moonDay.day().sunrise()) + " " + number(firstRise));
                }
            }

            // ── The settings explained and compared ───────────────────────
            // nepali-drik with the node patched per call, every knob
            // explained, and the knobs on which the committee's profile and
            // nepali-drik part (03-design/settings-and-profiles.md §3.5).
            try (Context drik = teistro.context(ContextOptions.builder().profile("nepali-drik").build());
                    Context committee = teistro.context(ContextOptions.builder()
                            .profile("nepali-committee").build())) {
                SettingsExplained explained;
                try (Context mean = drik.withSettings(Map.of("frame", Map.of("node", "MEAN")))) {
                    explained = mean.explainSettings();
                }
                SettingsExplained.Knob settingsNode = explained.knobs().stream()
                        .filter(one -> one.knob().equals("frame.node")).findFirst().orElseThrow();
                SettingsExplained.Knob settingsCentre = explained.knobs().stream()
                        .filter(one -> one.knob().equals("frame.centre")).findFirst().orElseThrow();
                long cited = explained.knobs().stream().filter(one -> one.citation() != null).count();
                put("settings-explain", explained.knobs().size() + " " + cited + " " + settingsNode.layer() + " "
                        + settingsCentre.layer() + " "
                        + (settingsCentre.profile() == null ? "-" : settingsCentre.profile()));
                put("settings-explain-hash", explained.settingsHash());
                put("settings-explain-effect", settingsNode.effect());
                SettingsDiff parted = committee.diffSettings(drik);
                put("settings-diff", String.join(",", parted.knobs().stream()
                        .map(one -> one.knob() + ":" + one.moves()).toList()));
            }
            // The range as data (SR-136).
            try (Context rangeSky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Coverage range = rangeSky.coverage();
                Coverage.BikramSambat rangeTable = range.bikramSambat();
                put("coverage", range.ephemeris().first() + " " + range.ephemeris().last() + " "
                        + rangeTable.firstYear() + " " + rangeTable.lastYear() + " " + rangeTable.officialFirstYear() + " "
                        + rangeTable.officialLastYear() + " " + String.join(",", range.holidays().stream()
                                .map(one -> one.set() + ":" + String.join("+",
                                        one.years().stream().map(String::valueOf).toList()))
                                .toList()));
            }

            // ── The eclipses ──────────────────────────────────────────────
            // September 2025 at Kathmandu over the built-in sky: a total lunar
            // eclipse seen whole and a partial solar one the place does not see.
            Eclipses eclipses;
            try (Context builtin = teistro.context(ContextOptions.builder()
                    .profile("nepali-drik").ephemeris(Ephemeris.BUILTIN).build())) {
                eclipses = builtin.almanac().of(date(2025, 9, 1), date(2025, 9, 30), place, 20700,
                        null, null, false, true, false).eclipses().orElseThrow();
            }
            put("eclipses-hash", eclipses.provenance().contentHash());
            put("eclipses-count", eclipses.value().lunar().size() + " " + eclipses.value().solar().size());
            for (int k = 0; k < eclipses.value().lunar().size(); k += 1) {
                LunarEclipseHere lunarEclipse = eclipses.value().lunar().get(k);
                LunarEclipse found = lunarEclipse.eclipse();
                LunarEclipseView view = lunarEclipse.here();
                LunarContacts contacts = found.contacts();
                put("eclipses-lunar-" + k, String.join(" ", found.kind().fullKey(), found.shadow(),
                        number(found.greatest()), number(found.gamma()), number(found.umbralMagnitude()),
                        number(found.penumbralMagnitude())));
                put("eclipses-lunar-" + k + "-contacts", String.join(" ", bound(contacts.p1()), bound(contacts.u1()),
                        bound(contacts.u2()), bound(contacts.u3()), bound(contacts.u4()), bound(contacts.p4())));
                put("eclipses-lunar-" + k + "-here", String.join(" ", eclipseMoment(view.p1()),
                        eclipseMoment(view.u1()), eclipseMoment(view.u2()), eclipseMoment(view.greatest()),
                        eclipseMoment(view.u3()), eclipseMoment(view.u4()), eclipseMoment(view.p4()),
                        eclipseSeen(view.seen()), eclipseSeen(view.umbralSeen())));
                LunarSeenMaximum lunarLargest = view.seenMaximum();
                put("eclipses-lunar-" + k + "-seen-maximum", String.join(" ", lunarLargest.why().key(),
                        eclipseMoment(lunarLargest.moment()), bound(lunarLargest.umbralMagnitude()),
                        bound(lunarLargest.penumbralMagnitude())));
                put("eclipses-lunar-" + k + "-vedha", eclipseSeen(lunarEclipse.vedha()));
            }
            for (int k = 0; k < eclipses.value().solar().size(); k += 1) {
                SolarEclipseHere solarEclipse = eclipses.value().solar().get(k);
                SolarEclipse found = solarEclipse.eclipse();
                SolarEclipseView view = solarEclipse.here();
                put("eclipses-solar-" + k, String.join(" ", found.kind().fullKey(), number(found.greatest()),
                        number(found.gamma()), number(found.magnitude()), number(found.point().latitude()),
                        number(found.point().longitude())));
                put("eclipses-solar-" + k + "-here", view == null
                        ? "-"
                        : String.join(" ", view.kind().fullKey(), number(view.magnitude()), number(view.obscuration()),
                                eclipseMoment(view.first()), eclipseMoment(view.second()),
                                eclipseMoment(view.third()), eclipseMoment(view.fourth()),
                                eclipseMoment(view.maximum()), eclipseSeen(view.seen())));
                put("eclipses-solar-" + k + "-seen-maximum", view == null
                        ? "-"
                        : String.join(" ", view.seenMaximum().why().key(), eclipseMoment(view.seenMaximum().moment()),
                                bound(view.seenMaximum().magnitude()), bound(view.seenMaximum().obscuration())));
                put("eclipses-solar-" + k + "-vedha", eclipseSeen(solarEclipse.vedha()));
            }

            // ── The surface's shape ───────────────────────────────────────
            // These compare where an operation LIVES: every key is the
            // canonical `area.operation` path, and the member beside it is
            // this binding's own spelling of it, referenced in a lambda that
            // is never run so that javac checks it exists.
            surface("calendar.date_of", () -> ctx.calendar().dateOf(Calendar.GREGORIAN, 1));
            surface("calendar.fixed_of", () -> ctx.calendar().fixedOf(day));
            surface("calendar.convert", () -> ctx.calendar().convert(day, Calendar.BIKRAM_SAMBAT));
            surface("calendar.in_era", () -> ctx.calendar().inEra(day, Era.KIRAT_YELE));
            surface("calendar.weekday_of", () -> ctx.calendar().weekdayOf(day));
            surface("calendar.month_length", () -> ctx.calendar().monthLength(Calendar.GREGORIAN, 2024, 2));
            surface("calendar.is_leap", () -> ctx.calendar().isLeap(Calendar.GREGORIAN, 2024));
            surface("calendar.add", () -> ctx.calendar().add(day, 0, 1, 0, Overflow.CONSTRAIN));
            surface("calendar.between", () -> ctx.calendar().between(day, day, Overflow.CONSTRAIN));
            surface("time.resolve", () -> ctx.time().resolve(civil, zone));
            surface("time.civil_of", () -> ctx.time().civilOf(0, zone, Calendar.GREGORIAN));
            surface("time.convert", () -> ctx.time().convert(0, Scale.UTC, Scale.TT));
            surface("time.delta_t", () -> ctx.time().deltaT(0));
            surface("intl.locale", () -> ctx.intl().locale());
            surface("intl.render", () -> ctx.intl().render("", Map.of()));
            surface("intl.has", () -> ctx.intl().has(""));
            surface("intl.transliterate", () -> ctx.intl().transliterate(""));
            surface("intl.entity", () -> ctx.intl().entity(""));
            surface("intl.messages", () -> ctx.intl().messages());
            surface("intl.load_pack", () -> ctx.intl().loadPack(new byte[0]));
            surface("keys.id", () -> ctx.keys().id(""));
            surface("keys.name", () -> ctx.keys().name(0));
            surface("matching.naam", () -> ctx.matching().naam("", ""));
            surface("matching.band", () -> ctx.matching().band(null));
            surface("naming.syllables", () -> ctx.naming().syllables(null, null));
            surface("naming.read", () -> ctx.naming().read(List.of(), null));
            surface("naming.check", () -> ctx.naming().check(List.of(), null, null));
            surface("naming.of", () -> ctx.naming().of(null, null));
            surface("naming.load", () -> ctx.naming().load(null));
            surface("naming.suggest", () -> ctx.naming().suggest("", null, null, null));
            surface("numerology.profile", () -> ctx.numerology().profile("", LocalDate.of(2000, 1, 1)));
            surface("frame.canonical", () -> ctx.frame().canonical());
            surface("frame.pack", () -> ctx.frame().pack(frame));
            surface("frame.unpack", () -> ctx.frame().unpack(0));
            surface("geo.load", () -> ctx.geo().load(""));
            surface("geo.resolve", () -> ctx.geo().resolve(null));
            surface("geo.search", () -> ctx.geo().search(null));
            surface("geo.reverse", () -> ctx.geo().reverse(null));
            surface("geo.names", () -> ctx.geo().names(null));
            surface("geo.place", () -> ctx.geo().place(null));
            surface("geo.list", () -> ctx.geo().list(null));
            surface("chart.layout", () -> ctx.chart().layout(""));
            surface("chart.found", () -> ctx.chart().found(0, place, 0, ChartOptions.none()));
            surface("chart.found_many", () -> ctx.chart().foundMany(new double[] {0}, place, 0, ChartOptions.none()));
            surface("chart.rashifal", () -> ctx.chart().rashifal(null));
            surface("chart.rashifal_many", () -> ctx.chart().rashifalMany(List.of(), null));
            surface("chart.disagreements", () -> ctx.chart().disagreements(ctx, null));
            surface("chart.mundane", () -> ctx.chart().mundane(null, place, null, null, null, null, 0));
            surface("chart.relocated", () -> ctx.chart().relocated(0, null, null));
            surface("chart.astrocartography", () -> ctx.chart().astrocartography(0, null, null, null, null));
            surface("almanac.of", () -> ctx.almanac().of(day, day, place, 0));
            surface("almanac.festivals", () -> ctx.almanac().festivals(day, day, place, 0, null));
            surface("almanac.disagreements", () -> ctx.almanac().disagreements(ctx, day, day, place, 0, true, null));
            surface("almanac.digest", () -> ctx.almanac().digest(null));
            surface("almanac.festival_calendar", () -> ctx.almanac().festivalCalendar(day, day, place, 0, null));
            surface("almanac.festivalPack", () -> ctx.almanac().festivalPack("NEPAL"));
            surface("almanac.next", () -> ctx.almanac().next(0, place, 0, "PURNIMA", null, null, null, null));
            surface("almanac.sentences", () -> ctx.almanac().sentences(day, place, 0, null));
            surface("almanac.anniversaries", () -> ctx.almanac().anniversaries(
                    com.teispace.teistro.request.AnniversariesRequest.of(java.util.Map.of("fromYear", 2026, "years", 0,
                            "latitudeDeg", 0.0, "longitudeDeg", 0.0, "utcOffsetSeconds", 0,
                            "anniversaries", java.util.List.of()))));
            surface("almanac.occurrences", () -> ctx.almanac().occurrences(
                    com.teispace.teistro.request.OccurrencesRequest.of(java.util.Map.of("fromYear", 2026, "years", 0,
                            "latitudeDeg", 0.0, "longitudeDeg", 0.0, "utcOffsetSeconds", 0, "kind", "PURNIMA"))));
            surface("almanac.day", () -> ctx.almanac().day(day, place, 0));
            surface("almanac.pakshi", () -> ctx.almanac().pakshi(day, day, place, 0, new PakshiNative.Bird("OWL")));
            surface("almanac.sankalpa", () -> ctx.almanac().sankalpa(0, place, 0, null));
            surface("almanac.sankalpa_words", () -> ctx.almanac().sankalpaWords(null));
            surface("almanac.ashauch", () -> ctx.almanac().ashauch(null, place, 0));
            surface("almanac.first_year", () -> ctx.almanac().firstYear(null, place, 0));
            surface("almanac.navatara", () -> ctx.almanac().navatara(null));
            surface("almanac.aayadi", () -> ctx.almanac().aayadi(null, 29, 7, null, null));
            surface("almanac.published_reasons", () -> ctx.almanac().publishedReasons(day, day, place, 0, null,
                    List.of(), null));
            surface("almanac.changes", () -> ctx.almanac().changes(null));
            surface("almanac.cells", () -> ctx.almanac().cells(null));
            surface("almanac.in_zone", () -> ctx.almanac().inZone(null, null, null, null));
            surface("time.load_zones", () -> ctx.time().loadZones(null, null, null, null));
            surface("time.zone_database", () -> ctx.time().zoneDatabase());
            surface("almanac.published_from_signed", () -> ctx.almanac().publishedFromSigned(new byte[0],
                    new byte[0], new byte[0], 0));
            surface("almanac.change_pack", () -> ctx.almanac().changePack());
            surface("almanac.load_change_pack", () -> ctx.almanac().loadChangePack(new byte[0], new byte[0], new byte[0]));
            surface("almanac.sunrise_pack", () -> ctx.almanac().sunrisePack());
            surface("almanac.load_sunrise_pack", () -> ctx.almanac().loadSunrisePack(new byte[0], new byte[0], new byte[0]));
            surface("calendar.tibetan_year", () -> ctx.calendar().tibetanYear(2026));
            surface("research.counts", () -> ctx.research().counts(List.of(), null, new ResearchDesign(List.of(), null), null));
            surface("research.compare", () -> ctx.research().compare(List.of(), null, new ResearchDesign(List.of(), null),
                    ResearchGroupTest.builder(0, 1, ResearchContrast.ANY_DIFFERENCE).build(), null));
            surface("research.expected", () -> ctx.research().expected(List.of(), null, new ResearchControl(0, 1), null, null));
            surface("research.timed", () -> ctx.research().timed(List.of(), null, DashaSystem.VIMSHOTTARI,
                    ResearchEventShuffle.AGES_AT_EVENT, ResearchEventTest.builder(0, 1).build(), null));
            surface("engine.names", () -> ctx.engine().names());
            surface("engine.signature", () -> ctx.engine().signature(""));
            surface("engine.call", () -> ctx.engine().call("", Map.of()));
            surface("engine.call_json", () -> ctx.engine().callJson("", "{}"));
            surface("engine.manifest", () -> ctx.engine().manifest());
            surface("engine.manifest_json", () -> ctx.engine().manifestJson());
            surface("(root).engine", () -> ctx.engine());
            surface("(root).positions", () -> ctx.positions(new double[] {0}, List.of(Body.SUN)));
            surface("(root).profile", () -> ctx.profile());
            surface("(root).settings", () -> ctx.settings());
            surface("(root).settings_json", () -> ctx.settingsJson());
            surface("(root).settings_hash", () -> ctx.settingsHash());
            surface("(root).dispose", ctx::close);
        }
    }

    /** The chart request every runner sends: every section, every reading. */
    private static ChartOptions everything() {
        List<Object[]> moieties = List.of(
                new Object[] {"SUN", 17}, new Object[] {"MOON", 12.5}, new Object[] {"MERCURY", 7},
                new Object[] {"VENUS", 8}, new Object[] {"MARS", 7.5}, new Object[] {"JUPITER", 12},
                new Object[] {"SATURN", 10}, new Object[] {"URANUS", 5}, new Object[] {"NEPTUNE", 5},
                new Object[] {"PLUTO", 5});
        List<Object> orbs = new ArrayList<>();
        for (Object[] orb : moieties) {
            orbs.add(map("graha", orb[0], "orbDeg", orb[1]));
        }
        return ChartOptions.builder()
                .vargas(Varga.D9, Varga.D10)
                .dashas(DashaSystem.VIMSHOTTARI, DashaSystem.CHARA, DashaSystem.KALACHAKRA,
                        DashaSystem.RELEASING_FORTUNE, DashaSystem.PROFECTION, DashaSystem.FIRDARIA,
                        DashaSystem.DECENNIALS, "dasha_system.ACME_PARITY")
                .drawing(ChartLayout.NORTH_INDIAN, Varga.D1)
                .drawing(ChartLayout.SOUTH_INDIAN, Varga.D9)
                .drawing(ChartLayout.WESTERN_WHEEL, Varga.D1)
                .drawing("chart_layout.ACME_KERALA", Varga.D9)
                // Python's `theme="DARK"` crosses as `{"extends": "DARK"}`.
                .theme(ThemePatch.of(map("extends", "DARK")))
                .rules(RuleRequest.of(map("shipped", List.of("NABHASAS"), "longevity", true,
                        "ayurdaya", map("enemy_exempt", "mars", "enmity", "compound", "rising", "every"))))
                .interpret(PlanRequest.of(map("placements", true, "readings", true, "strength", true, "houses", true,
                        "positions", true, "aspects", true, "conditions", true, "karakas", true)))
                .aspects(true)
                .points(true)
                .houses(true)
                .ashtakavarga(true)
                .vimshopaka(true)
                .vaiseshikamsa(true)
                .dashaPhala(true)
                .jaimini(true)
                .avakahada(true)
                .moment(true)
                .outerPlanets(true)
                .gochar(GocharRequest.of(map("instants", List.of(2460676.5, 2460736.5), "ashtakavarga", true)))
                .hits(HitRequest.of(map("from", 2460676.5, "to", 2460736.5, "grahas", List.of("SUN", "MERCURY", "SATURN"),
                        "aspects", List.of(0, 90, 180), "orbDeg", 2)))
                .sadeSati(SadeSatiRequest.of(map("from", 2460676.5, "to", 2464329.0, "reckoning", "DEGREE", "spells", List.of(4, 7, 8))))
                .kp(KpRequest.of(map("number", 74, "anyAyanamsha", true)))
                .fortitudes(FortitudeRequest.of(map(
                        "dignities", map("sectRule", "DAYLIGHT",
                                "rules", map("terms", "EGYPTIAN", "triplicities", "PTOLEMY"),
                                "scores", map("peregrine", 0)),
                        "rules", map("beamsDeg", 15, "combustionInSign", false,
                                "partile", map("WITHIN", map("orbDeg", 1)),
                                "siege", map("WITHIN", map("spanDeg", 30))),
                        "scores", map("regulus", 5),
                        "almuten", map("fortune", "REVERSED_BY_NIGHT"))))
                .lots(LotRequest.of(map("fortune", "REVERSED_WHILE_MOON_UP")))
                .considerations(com.teispace.teistro.request.ConsiderationRules.of(map("moonLateFromDeg", 25)))
                .perfection(PerfectionRequest.of(map("house", 7, "rules", map("horizonDays", 120))))
                .prashna(PrashnaRequest.of(map("question", map("house", 7, "number", 14, "tense", "FUTURE"), "rules", map("score", "BASELINE", "graded", "TAJIKA"))))
                .remedies(RemedyRequest.of(map("at", 2460676.5, "rules", map("shanti", map("rik", "YAJNAVALKYA")))))
                // Two instants, the verses' own motion, a name and every cell the front passes.
                .sarvatobhadra(SarvatobhadraRequest.of(map("instants", List.of(2460676.5, 2460776.5), "motion", "SUN",
                        "name", map("letter", "र", "vowel", "A"), "rules", map("front", "EVERY_CELL"))))
                // Three years under the practice's rule.
                .tithiPravesha(TithiPraveshaRequest.builder().through(3).build())
                // The second year's third month, a row a day.
                .masaPravesha(MasaPraveshaRequest.builder().year(2).place(AnnualPlace.BIRTH).build())
                .dossier(DossierRequest.builder().sections(List.of("CHART", "NOW", "GRAHAS", "VARGAS", "DASHAS", "RULES", "GOCHAR"))
                        .at(2460676.5).dashaDepth(2).utcOffsetSeconds(20_700).build())
                // A varshphal list with the book's structure and none of its numbers:
                // year y sends natal house h to h + y - 1, round the twelve.
                .lalkitab(LalKitabRequest.of(map("cycle", map("planet", "graha.VENUS", "year", 17), "year", 43,
                        "varshphal", map("rows", varshphalRotation()))))
                .rectification(RectificationRequest.of(map("purify", map("minutes", 20), "conception", map(),
                        "circumstance", map("facts", map("fatherPresent", false)),
                        "baseline", map("uncertaintyMinutes", 30, "sex", "MALE", "events", List.of(
                                map("kind", "MARRIAGE", "on", 2469000.5),
                                map("kind", "ACCIDENT", "on", 2471000.5, "heldOut", true))),
                        "svarodaya", map("minutes", 20),
                        "sensitivity", map("minutes", 20, "dasha", map("at", 2469000.5)))))
                .westernAspects(WesternAspectRequest.of(map(
                        "aspects", List.of("CONJUNCTION", "SEXTILE", "SQUARE", "TRINE", "QUINCUNX", "OPPOSITION"),
                        "orbs", map("model", "MOIETIES", "orbs", orbs))))
                // Leo's nine under his orbs, a stellium of three.
                .westernConfigurations(ConfigurationRequest.of(map()))
                .parallels(ParallelRequest.of(map("orbDeg", 1.5)))
                .antiscia(AntisciaRequest.of(map("cusps", map())))
                .midpoints(MidpointRequest.of(map("orbDeg", 1.5)))
                .westernHouses(HouseRequest.of(map()))
                .harmonic(HarmonicRequest.of(map("number", 5)))
                .matching(MatchingRequest.of(map("partner", partner(), "partnerRole", "BRIDE", "rules", map("bhakootLift", "GARGA"),
                        "porutham", map("lordsFriendship", "ONE_WAY"),
                        "kuja", map("houses", "WITH_SECOND", "from", "LAGNA_MOON_VENUS"))))
                .synastry(PartnerSynastry.of(map("partner", partner(), "aspects", List.of("CONJUNCTION", "SQUARE", "TRINE", "OPPOSITION"),
                        "zodiac", "CHARTS", "parallels", map("orbDeg", 1.5), "antiscia", map("orbs", map("model", "LEO")),
                        "midpoints", map("orbDeg", 1.5), "composite", true, "davison", true)))
                .progressions(ProgressionsRequest.of(map("at", 2470000.5, "year", "NOON_SIDEREAL_TIME", "angles", "SOLAR_ARC_LONGITUDE",
                        "direction", "NAIBOD", "contacts", map("from", 2462000.5, "to", 2465652.5,
                                "grahas", List.of("MOON", "SUN"), "points", List.of(map("point", "LAGNA"), map("point", "MIDHEAVEN"), map("point", "GRAHA", "graha", "MARS"),
                                        map("point", "GRAHA", "graha", "VENUS")),
                                "aspects", List.of(0, 45, 90, 135, 180), "parallels", map("orbDeg", 1.5), "mutual", true))))
                .shadbala(true)
                .bhavaBala(true)
                .state(true)
                .build();
    }

    /**
     * The partner every runner matches against, as the boundary reads it:
     * Python's {@code _partner_wire} writes the observer as {@code place} and
     * the clock as {@code utcOffsetSeconds}.
     */
    private static Map<String, Object> partner() {
        return map("instant", 2451545.25,
                "place", map("latitude", -33.87, "longitude", 151.21, "altitude", 0.0),
                "utcOffsetSeconds", 36000);
    }

    /** Every chart section, over two instants and the annual charts under all three readings. */
    private static void charts(Context ctx, Context geo, Observer place) {
        // Two instants, so a per-chart section that ran charts-outermost the
        // wrong way round shows up as the second chart's values in the
        // first's place; two divisional charts, so a transposed stride shows.
        ChartBatch charts = geo.chart().foundMany(new double[] {2460482.5, 2460600.25}, place, 20700, everything());
        put("chart-varga-count", charts.decoded().vargaCount());
        put("chart-drishti-table", charts.decoded().drishtiTable());
        put("chart-count", charts.size());
        put("chart-kind", charts.kind().fullKey());
        put("chart-place-lat", charts.place().latitudeDeg().value());
        put("chart-place-lon", charts.place().longitudeDeg().value());
        put("chart-model-fnv", fnv(charts.model()));
        put("chart-steps", String.join(",", charts.stepsApplied()));
        put("chart-provenance-fnv", fnv(charts.provenanceJson()));
        put("chart-provenance-profile", charts.provenance().profile());
        put("chart-graha-count", charts.decoded().grahaCount());

        for (Chart chart : charts) {
            chart(ctx, chart);
        }

        // The annual charts, under all three readings, each asking the
        // sixteen yogas, the sahams and the annual dashas a different way.
        for (String reading : List.of("SIDEREAL", "TROPICAL", "MEAN")) {
            Map<String, Object> varsha = map("reading", reading, "through", 12, "place", "birth");
            if (!reading.equals("MEAN")) {
                varsha.put("matters", "all");
                varsha.put("sahams", "all");
                varsha.put("dashas", "all");
            }
            if (reading.equals("TROPICAL")) {
                // Python writes these rule records in the boundary's casing
                // (`_varsha_json`): `saham_rules` as `sahamRules`, its keys
                // camel-cased, and `dasha_rules` likewise.
                varsha.put("yogas", map("tambira", "EITHER_LORD"));
                varsha.put("sahamRules", map("addSign", "SIGNS", "houses", "EQUAL", "roga", "SATURN"));
                varsha.put("dashaRules", map("clock", "EVEN", "balance", "ENTRY_MOON", "birthPeriod", "ELAPSED",
                        "depth", 3));
            }
            ChartBatch years = geo.chart().foundMany(new double[] {2460482.5, 2460600.25}, place, 20700,
                    ChartOptions.builder().varsha(VarshaRequest.of(varsha)).build());
            for (int i = 0; i < years.size(); i += 1) {
                varsha(years.get(i), i, reading);
            }
        }

        Chart single = geo.chart().found(2460482.5, place, 20700, ChartOptions.none());
        put("chart-single-lagna", single.lagnaDeg());
        put("chart-single-agrees", single.lagnaDeg() == charts.at(0).lagnaDeg());
    }

    /** One chart's every section, under {@code chart-<index>}. */
    private static void chart(Context ctx, Chart chart) {
        int i = chart.index();
        String c = "chart-" + i;
        put(c + "-content-hash", chart.provenance().contentHash());
        put(c + "-instant", chart.instant());
        put(c + "-lagna", chart.lagnaDeg());
        put(c + "-day-lagna", chart.dayLagnaDeg());
        put(c + "-ayanamsha", chart.ayanamshaOffsetDeg());
        put(c + "-day-part", chart.dayPart().key());
        put(c + "-day-elapsed", chart.dayElapsed());
        putDay(c, chart.day());
        ChartTiming timing = chart.timing();
        put(c + "-ghati", timing.ghati());
        put(c + "-pala", timing.pala());
        put(c + "-vipala", timing.vipala());
        put(c + "-hora-number", timing.horaNumber());
        put(c + "-hora-lord", timing.horaLord().fullKey());
        for (int j = 0; j < chart.states().size(); j += 1) {
            GrahaState state = chart.states().get(j);
            String key = c + "-state-" + j;
            put(key, state.graha().fullKey());
            put(key + "-sign", state.sign().fullKey());
            put(key + "-house", state.house());
            put(key + "-dignity", state.dignity().fullKey());
            put(key + "-natural", state.friendship().natural().fullKey());
            put(key + "-compound", state.friendship().compound().fullKey());
            put(key + "-dispositor",
                    state.friendship().dispositor() != null ? state.friendship().dispositor().fullKey() : "none");
            put(key + "-burning", state.combustion().burning().key());
            Double fromSun = state.combustion().fromSunDeg();
            put(key + "-from-sun", fromSun != null ? fromSun : "none");
            Double orb = state.combustion().orbDeg();
            put(key + "-orb", orb != null ? orb : "none");
            put(key + "-age", state.age().fullKey());
            put(key + "-wakefulness", state.wakefulness().fullKey());
            put(key + "-deeptadi", state.deeptadi() != null ? state.deeptadi().fullKey() : "none");
            put(key + "-sayanadi", state.sayanadi() != null
                    ? state.sayanadi().avastha().fullKey() + " "
                            + join(",", state.sayanadi().cheshtas(), AvasthaCheshta::fullKey)
                    : "none");
            put(key + "-holding", orNone(join(",", state.lajjitadi().holding(), AvasthaLajjitadi::fullKey)));
            put(key + "-undecided", orNone(join(",", state.lajjitadi().undecided(), AvasthaLajjitadi::fullKey)));
            put(key + "-war", state.war() != null
                    ? state.war().opponent().fullKey() + ":" + lower(state.war().isWinner())
                    : "none");
            put(key + "-pushkara-navamsha", answer(state.pushkaraNavamsha()));
            put(key + "-pushkara-bhaga", answer(state.pushkaraBhaga()));
            put(key + "-marana-karaka-sthana", answer(state.maranaKarakaSthana()));
            put(key + "-sign-edge", state.boundaries().signDeg());
        }
        for (ServiceBhava read : chart.bhavas()) {
            put(c + "-bhava-" + read.number() + "-sign", read.sign().fullKey());
            put(c + "-bhava-" + read.number() + "-lord", read.lord().fullKey());
            put(c + "-bhava-" + read.number() + "-quadrant", read.quadrant().key());
        }
        List<DerivedPoint> found = chart.points();
        put(c + "-point-count", found.size());
        for (int k = 0; k < found.size(); k += 1) {
            DerivedPoint derived = found.get(k);
            put(c + "-point-" + k, derived.point().fullKey());
            put(c + "-point-" + k + "-lon", derived.longitudeDeg());
            put(c + "-point-" + k + "-sign", derived.sign().fullKey());
            put(c + "-point-" + k + "-sign-edge", derived.boundaries().signDeg());
        }
        // Every drishti, because the count differs from chart to chart.
        List<Drishti> drishti = chart.aspects();
        put(c + "-aspect-count", drishti.size());
        for (int k = 0; k < drishti.size(); k += 1) {
            Drishti one = drishti.get(k);
            put(c + "-aspect-" + k, one.fromGraha().fullKey() + ">" + one.to().fullKey());
            put(c + "-aspect-" + k + "-houses", one.houses());
            put(c + "-aspect-" + k + "-strength", one.strength().key());
            put(c + "-aspect-" + k + "-from-sign", one.fromEdge().signDeg());
            put(c + "-aspect-" + k + "-to-sign", one.toEdge().signDeg());
        }
        List<SphutaDrishti> gazes = chart.sphutaDrishti();
        for (int k = 0; k < gazes.size(); k += 1) {
            SphutaDrishti gaze = gazes.get(k);
            put(c + "-sphuta-" + k, gaze.fromGraha().fullKey() + ">" + gaze.to().fullKey());
            put(c + "-sphuta-" + k + "-virupas", gaze.virupas());
        }
        List<RashiDrishti> reaches = chart.rashiDrishti();
        for (int j = 0; j < reaches.size(); j += 1) {
            RashiDrishti reach = reaches.get(j);
            put(c + "-rashi-" + j, reach.graha().fullKey() + ":" + join(",", reach.signs(), Rashi::fullKey));
        }
        Map<String, Object> answered = chart.rules().orElseThrow();
        put(c + "-rules-present", join(",", list(answered.get("present")), held -> String.valueOf(dig(held, "rule"))));
        put(c + "-rules-pindayu", dig(answered, "longevity", "ayurdaya", "pindayu", "years"));
        put(c + "-rules-jeevasarman", dig(answered, "longevity", "ayurdaya", "jeevasarman", "years"));
        put(c + "-rules-rays", dig(answered, "longevity", "rasmi", "total"));
        Object span = dig(answered, "longevity", "choice", "ayus");
        put(c + "-rules-span", truthy(span) ? span : "");
        Object dasayus = dig(answered, "longevity", "dasayus");
        put(c + "-rules-dasayus", truthy(dasayus) ? dig(dasayus, "years") : (Object) 0.0);
        put(c + "-rules-chakrayus", dig(answered, "longevity", "chakrayus", "years"));
        Object spans = dig(answered, "longevity", "ashtakavarga");
        put(c + "-rules-bhinna", truthy(spans) ? dig(spans, "bhinna") : (Object) 0.0);
        put(c + "-rules-samudaya", truthy(spans) ? dig(spans, "samudaya") : (Object) 0.0);
        put(c + "-rules-occupied", truthy(spans) ? dig(spans, "occupied") : (Object) 0.0);
        // Every item said, not merely counted, over whatever the request
        // asked for rather than a list written here.
        Map<String, Object> plans = chart.plans().orElseThrow();
        for (Map.Entry<String, Object> composed : plans.entrySet()) {
            putPlan(ctx, c + "-plan-" + composed.getKey(), list(composed.getValue()));
        }
        for (int d = 0; d < chart.drawings().size(); d += 1) {
            Drawing drawing = chart.drawings().get(d);
            String key = c + "-drawing-" + d;
            put(key, drawing.layoutKey());
            put(key + "-varga", drawing.varga().fullKey());
            put(key + "-cells", drawing.cells().size());
            put(key + "-frames", drawing.frame().size());
            put(key + "-marks", drawing.marks().size());
            put(key + "-svg", drawing.svg());
            for (int n = 0; n < drawing.cells().size(); n += 1) {
                DrawnCell drawn = drawing.cells().get(n);
                String where = key + "-cell-" + n;
                put(where + "-sign", drawn.sign().fullKey());
                put(where + "-house", drawn.house());
                put(where + "-lagna", drawn.lagna());
                put(where + "-ring", drawn.ring());
                put(where + "-bodies", orNone(String.join(",", drawn.bodies())));
                put(where + "-label", number(drawn.label().x()) + "," + number(drawn.label().y()));
                put(where + "-anchor", number(drawn.anchor().x()) + "," + number(drawn.anchor().y()));
                put(where + "-start", number(drawn.outline().start().x()) + "," + number(drawn.outline().start().y()));
                put(where + "-steps", join(",", drawn.outline().segments(), ParityRunner::segmentName));
            }
            for (int m = 0; m < drawing.marks().size(); m += 1) {
                DrawnMark mark = drawing.marks().get(m);
                String where = key + "-mark-" + m;
                put(where, mark.body());
                put(where + "-at", number(mark.at().x()) + "," + number(mark.at().y()));
                put(where + "-lon", mark.longitudeDeg());
            }
        }
        put(c + "-dasha-count", chart.dashas().size());
        Ashtakavarga av = chart.ashtakavarga().orElseThrow();
        put(c + "-ashtakavarga", av.shodhana().key() + " " + av.ekadhipatya().key());
        for (GrahaAshtakavarga g : av.grahas()) {
            String key = c + "-ashtakavarga-" + g.graha().fullKey();
            put(key, ints(",", g.bindus()));
            put(key + "-reduced", g.reduced() != null && !g.reduced().isEmpty() ? ints(",", g.reduced()) : null);
            put(key + "-pindas", g.rashiPinda() + "," + g.grahaPinda() + "," + g.yogaPinda());
        }
        put(c + "-sarvashtakavarga", ints(",", av.sarva()) + ";" + ints(",", av.trikona()) + ";" + ints(",", av.reduced()));
        for (GrahaShadbala strength : chart.shadbala().orElseThrow().grahas()) {
            String key = c + "-shadbala-" + strength.graha().fullKey();
            SthanaBala st = strength.sthana();
            KaalaBala ka = strength.kaala();
            List<Double> parts = List.of(st.uchcha(), st.saptavargaja(), st.ojayugma(), st.kendradi(), st.drekkana(),
                    strength.dig(), ka.nathonnatha(), ka.paksha(), ka.tribhaga(), ka.abda(), ka.masa(), ka.vara(),
                    ka.hora(), ka.ayana(), ka.yuddha(), strength.cheshta(), strength.naisargika(), strength.drik());
            put(key, numbers(",", parts));
            put(key + "-total", number(strength.virupas()) + "," + number(strength.rupas()) + ","
                    + number(strength.requiredRupas()) + "," + lower(strength.strong()) + "," + number(strength.ishta())
                    + "," + number(strength.kashta()) + "," + number(strength.subhaRashmi()) + ","
                    + number(strength.ashubhaRashmi()));
        }
        for (BhavaStrength house : chart.bhavaBala().orElseThrow().bhavas()) {
            List<Double> values = List.of(house.adhipati(), house.dig(), house.drishti(), house.special(), house.virupas());
            put(c + "-bhava-bala-" + house.bhava(), house.lord().fullKey() + " " + numbers(",", values));
        }
        for (GrahaVaiseshikamsa named : chart.vaiseshikamsa().orElseThrow().grahas()) {
            List<VaiseshikamsaStanding> standings = List.of(named.shadvarga(), named.saptavarga(), named.dashavarga(),
                    named.shodashavarga());
            String said = join(",", standings, st -> st.goodVargas() + ":" + (st.name() != null ? st.name().fullKey() : "null"));
            put(c + "-vaiseshikamsa-" + named.graha().fullKey(), said + " " + lower(named.impaired()));
        }
        for (GrahaDashaPhala phala : chart.dashaPhala().orElseThrow().grahas()) {
            put(c + "-dasha-phala-" + phala.graha().fullKey(), numbers(",", phala.subhankas()) + " "
                    + phala.nature().fullKey() + " " + phala.phase().key() + " " + lower(phala.favourable()) + " "
                    + lower(phala.unfavourable()));
        }
        JaiminiReading jr = chart.jaimini().orElseThrow();
        Karakamsha karakamsha = jr.karakamsha();
        Brahma brahma = jr.brahma();
        put(c + "-jaimini", karakamsha.atmakaraka().fullKey() + " " + karakamsha.sign().fullKey() + " "
                + ints(",", karakamsha.inRasi()) + " " + ints(",", karakamsha.inNavamsha()));
        put(c + "-graha-arudhas", join(",", jr.grahaArudhas(), sign -> sign != null ? sign.fullKey() : "-"));
        // The sthira karakas and karaka bhavas (BPHS ch. 32 vv. 18 to 24).
        for (int at = 0; at < jr.sthiraKarakas().size(); at += 1) {
            SthiraKaraka s = jr.sthiraKarakas().get(at);
            put(c + "-sthira-" + at, s.signification().key() + " " + join(",", s.candidates(), Graha::fullKey) + " "
                    + s.graha().fullKey() + " " + s.chosenBy().key());
        }
        for (int at = 0; at < jr.karakaBhavas().size(); at += 1) {
            KarakaBhava b = jr.karakaBhavas().get(at);
            put(c + "-karaka-bhava-" + at, b.graha().fullKey() + " " + b.house() + " " + b.signification().key()
                    + " " + b.sign().fullKey());
        }
        Avakahada birth = chart.avakahada().orElseThrow();
        put(c + "-avakahada", birth.nakshatra().fullKey() + " " + birth.pada() + " " + birth.rashi().fullKey() + " "
                + birth.nakshatraLord().fullKey() + " " + birth.rashiLord().fullKey() + " " + birth.varna().fullKey()
                + " " + birth.yoni().fullKey() + " " + birth.gana().fullKey() + " " + birth.nadi().fullKey());
        BirthSyllable syllable = birth.syllable();
        put(c + "-avakahada-syllable", syllable.cell() + " " + syllable.devanagari() + " " + syllable.iast() + " "
                + syllable.varga().key());
        Ghata ghata = birth.ghata();
        put(c + "-avakahada-ghata", ghata.chandra().fullKey() + " " + ghata.tithi().fullKey() + " "
                + ghata.vara().fullKey() + " " + ghata.nakshatra().fullKey());
        put(c + "-avakahada-paya", birth.payaByNakshatra().fullKey() + " " + birth.payaByHouse().fullKey());
        Moment fell = chart.moment().orElseThrow();
        put(c + "-moment", fell.rising().sign().fullKey() + " " + bound(fell.rising().rose()) + " "
                + bound(fell.rising().sets()) + " " + fell.eclipse().kind().key() + " "
                + bound(fell.eclipse().greatest()));
        put(c + "-moon-stay", fell.nakshatra()
                .map(stay -> number(stay.entered()) + " " + number(stay.leaves()) + " "
                        + count(stay.bhayat()) + " " + count(stay.bhabhoga()))
                .orElse("-"));
        put(c + "-brahma", brahma.rule().key() + " " + brahma.countedFrom().fullKey() + " "
                + grahaKeys(brahma.qualified())
                + " " + (brahma.graha() != null ? brahma.graha().fullKey() : "-")
                + " " + (brahma.passedFrom() != null ? brahma.passedFrom().fullKey() : "-")
                + " " + (brahma.none() != null ? brahma.none().key() : "-"));
        for (int slot = 0; slot < chart.gochar().size(); slot += 1) {
            GocharReading transit = chart.gochar().get(slot);
            GocharReference ref = transit.reference();
            GocharRules rules = transit.rules();
            String at = c + "-gochar-" + slot;
            put(at, number(transit.instant()) + " " + ref.from().key() + " " + ref.sign().fullKey() + " "
                    + rules.nodeVedha().key() + " " + rules.nodeObstruction().key() + " "
                    + rules.ashtakavargaGoodFrom().key());
            List<AshtakavargaTransit> judgedAll = transit.ashtakavarga() == null ? List.of() : transit.ashtakavarga();
            for (int k = 0; k < judgedAll.size(); k += 1) {
                AshtakavargaTransit judged = judgedAll.get(k);
                put(at + "-av-" + k, judged.graha().fullKey() + " " + judged.bindus() + " " + lower(judged.good()) + " "
                        + judged.kakshya().index() + " " + judged.kakshya().lord().key() + " "
                        + lower(judged.kakshyaBindu()) + " " + judged.sarva() + " " + judged.sarvaStanding().key());
            }
            for (int k = 0; k < transit.grahas().size(); k += 1) {
                GrahaGochar moving = transit.grahas().get(k);
                put(at + "-" + k, moving.graha().fullKey() + " " + moving.transit().sign().fullKey() + " "
                        + number(moving.transit().degrees()) + " " + moving.house() + " " + lower(moving.goodHouse())
                        + " " + (moving.vedhaHouse() != null ? String.valueOf(moving.vedhaHouse()) : "-")
                        + " " + grahaKeys(moving.obstructedBy())
                        + " " + moving.verdict().key() + " " + moving.fruition().key() + " "
                        + lower(moving.fruitfulNow()));
            }
        }
        for (int k = 0; k < chart.hits().size(); k += 1) {
            Hit hit = chart.hits().get(k);
            HitEvent e = hit.event();
            String into = "-";
            String motion;
            String to = "-";
            String angle = "-";
            String phase = "-";
            if (e instanceof SignIngress sign) {
                into = sign.into().fullKey();
                motion = sign.motion().key();
            } else if (e instanceof NakshatraIngress star) {
                into = star.into().fullKey();
                motion = star.motion().key();
            } else if (e instanceof Station station) {
                motion = station.turns().key();
            } else if (e instanceof AspectHit aspect) {
                motion = aspect.motion().key();
                to = natalKey(aspect.to());
                angle = String.valueOf(aspect.angle());
                phase = aspect.phase().key();
            } else {
                throw new IllegalStateException("a hit this runner does not know: " + e);
            }
            put(c + "-hit-" + k, number(hit.instant()) + " " + hit.graha().fullKey() + " " + e.kind().key() + " " + into
                    + " " + motion + " " + to + " " + angle + " " + phase);
        }
        SadeSatiReport ss = chart.sadeSati().orElseThrow();
        put(c + "-sade-sati", ss.reference().from().key() + " " + ss.reference().sign().fullKey() + " "
                + ss.reckoning().key());
        List<List<SadeSatiSpell>> periods = new ArrayList<>();
        for (SadeSati one : ss.sadeSati()) {
            periods.add(one.phases());
        }
        for (SadeSatiSpell spell : ss.spells()) {
            periods.add(List.of(spell));
        }
        List<String> lines = new ArrayList<>();
        for (int period = 0; period < periods.size(); period += 1) {
            for (SadeSatiSpell spell : periods.get(period)) {
                for (SadeSatiVisit v : spell.visits()) {
                    lines.add(period + " " + spell.house() + " " + bound(v.from()) + " " + bound(v.to()));
                }
            }
        }
        for (int k = 0; k < lines.size(); k += 1) {
            put(c + "-sade-sati-" + k, lines.get(k));
        }
        kp(c, chart.kp().orElseThrow());
        western(c, chart);
        put(c + "-dasha-count", chart.dashas().size());
        dashas(c, chart);
        for (int v = 0; v < chart.vargas().size(); v += 1) {
            VargaChart varga = chart.vargas().get(v);
            String at = c + "-varga-" + v;
            put(at, varga.varga().fullKey());
            put(at + "-lagna-rashi", varga.lagna().rashi().fullKey());
            put(at + "-lagna-part", varga.lagna().part());
            put(at + "-lagna-sign", varga.lagna().sign().fullKey());
            for (int j = 0; j < varga.grahas().size(); j += 1) {
                PlacedInVarga inVarga = varga.grahas().get(j);
                put(at + "-graha-" + j, inVarga.graha().fullKey());
                put(at + "-graha-" + j + "-rashi", inVarga.at().rashi().fullKey());
                put(at + "-graha-" + j + "-part", inVarga.at().part());
                put(at + "-graha-" + j + "-sign", inVarga.at().sign().fullKey());
            }
        }
        for (int j = 0; j < chart.grahas().size(); j += 1) {
            PlacedGraha graha = chart.grahas().get(j);
            String at = c + "-graha-" + j;
            put(at, graha.graha().fullKey());
            put(at + "-lon", graha.longitudeDeg());
            put(at + "-lat", graha.latitudeDeg());
            put(at + "-speed", graha.speedDegPerDay());
            put(at + "-retro", graha.retrograde());
            put(at + "-house", graha.house().bhava());
            put(at + "-house-method", graha.house().method().fullKey());
            put(at + "-placement", graha.placement().bhava());
        }
        // Uranus, Neptune and Pluto, which the request asks beside the nine.
        for (int j = 0; j < chart.outer().size(); j += 1) {
            PlacedGraha outer = chart.outer().get(j);
            put(c + "-outer-" + j, outer.graha().fullKey() + " " + number(outer.longitudeDeg()) + " "
                    + number(outer.latitudeDeg()) + " " + number(outer.speedDegPerDay()) + " " + outer.house().bhava()
                    + " " + outer.placement().bhava());
        }
        // No Lilith, since the test provider places no apogee.
        put(c + "-lilith", lilithLine(chart));
        for (int k = 0; k < chart.houses().size(); k += 1) {
            put(c + "-house-" + k + "-madhya", chart.houses().get(k).madhyaDeg());
            put(c + "-house-" + k + "-sandhi", chart.houses().get(k).sandhiDeg());
        }
        for (int k = 0; k < chart.chalit().size(); k += 1) {
            put(c + "-chalit-" + k + "-madhya", chart.chalit().get(k).madhyaDeg());
        }
    }

    /** A chart's KP reading. */
    private static void kp(String c, KpReading kp) {
        KpRulingRules rules = kp.ruling().rules();
        put(c + "-kp", kp.chart().system().fullKey() + " " + rules.count() + " " + rules.nodeRulers() + " "
                + rules.retrogradeRejection());
        for (KpCusp cusp : kp.chart().cusps()) {
            put(c + "-kp-cusp-" + cusp.house(), cusp.longitude() + " " + lords(cusp.lords()));
        }
        for (KpPlanet p : kp.chart().planets()) {
            put(c + "-kp-planet-" + p.graha().fullKey(), p.longitude() + " " + lower(p.retrograde()) + " " + p.house()
                    + " " + lords(p.lords()));
        }
        for (KpHouseSignificators h : kp.significators().houses()) {
            put(c + "-kp-house-" + h.house(), grahaKeys(h.inOccupantsStars()) + " " + grahaKeys(h.occupants()) + " "
                    + grahaKeys(h.inLordsStar()) + " " + h.lord().fullKey() + " " + grahaKeys(h.conjoined()) + " "
                    + grahaKeys(h.aspected()) + " " + orDash(join(",", h.intercepted(), Rashi::fullKey)));
        }
        for (KpNodeAgency agency : kp.significators().nodes()) {
            put(c + "-kp-node-" + agency.node().fullKey(), grahaKeys(agency.conjoined()) + " "
                    + agency.starLord().fullKey() + " " + grahaKeys(agency.aspecting()) + " "
                    + agency.signLord().fullKey());
        }
        for (int k = 0; k < kp.ruling().rulers().size(); k += 1) {
            KpRuler r = kp.ruling().rulers().get(k);
            String reasons = join(",", r.reasons(),
                    why -> why.of() != null ? "AGENT:" + why.of().fullKey() + ":" + why.by() : why.kind());
            put(c + "-kp-ruler-" + k, r.graha().fullKey() + " " + reasons + " " + lower(r.retrograde()) + " "
                    + rejection(r.rejectedBy()) + " " + rejection(r.rejectedBySub()));
        }
    }

    /** A chart's Western and horary readings, matching and synastry. */
    private static void western(String c, Chart chart) {
        Dignities dg = chart.dignities().orElseThrow();
        DignityScores sc = dg.scores();
        List<Integer> worth = List.of(sc.house(), sc.exaltation(), sc.triplicity(), sc.term(), sc.face(),
                sc.detriment(), sc.fall(), sc.peregrine());
        put(c + "-dignities", dg.sect().key() + " " + dg.sectRule().key() + " " + dg.rules().terms().key() + " "
                + dg.rules().triplicities().key() + " " + ints(",", worth));
        for (PlanetDignity planet : dg.planets()) {
            List<String> held = dignityFlags(planet.dignity());
            if (planet.peregrine()) {
                held.add("peregrine");
            }
            put(c + "-dignity-" + planet.planet().fullKey(), number(planet.longitudeDeg()) + " "
                    + orDash(String.join(",", held)) + " " + planet.score() + " " + planet.reception());
        }
        for (int k = 0; k < dg.receptions().size(); k += 1) {
            Reception reception = dg.receptions().get(k);
            put(c + "-reception-" + k, reception.planets().get(0).fullKey() + " " + reception.planets().get(1).fullKey()
                    + " " + String.join(",", dignityFlags(reception.firstIn())) + " "
                    + String.join(",", dignityFlags(reception.secondIn())) + " "
                    + orDash(String.join(",", reception.mutual())));
        }
        // The dispositors: each chain, where it stops, and the final one.
        Dispositions disposed = dg.dispositions();
        put(c + "-final-dispositor", disposed.finalDispositor() != null ? disposed.finalDispositor().fullKey() : "-");
        for (int k = 0; k < disposed.chains().size(); k += 1) {
            DispositorChain chain = disposed.chains().get(k);
            put(c + "-disposition-" + k, chain.planet().fullKey() + " "
                    + orDash(join(",", chain.dispositors(), Graha::fullKey)) + " " + chain.end().kind().key() + ":"
                    + join(",", chain.end().planets(), Graha::fullKey));
        }
        Fortitudes ft = chart.fortitudes().orElseThrow();
        AccidentalSky fsky = ft.sky();
        put(c + "-fortitudes", fsky.houses().fullKey() + " " + numbers(" ", List.of(fsky.northNodeDeg(),
                fsky.regulusDeg(), fsky.spicaDeg(), fsky.algolDeg())));
        AccidentalRules fr = ft.rules();
        String partile = fr.partile().key().equals("WITHIN") ? "WITHIN:" + number(fr.partileOrbDeg()) : fr.partile().key();
        String siege = fr.siege().key().equals("WITHIN") ? "WITHIN:" + number(fr.siegeSpanDeg()) : fr.siege().key();
        put(c + "-fortitude-rules", number(fr.combustionDeg()) + " " + flag(fr.combustionInSign()) + " "
                + numbers(" ", List.of(fr.beamsDeg(), fr.cazimiDeg(), fr.cuspOrbDeg(), fr.starOrbDeg())) + " "
                + partile + " " + siege + " " + numbers(",", fr.meanMotionDeg()));
        AccidentalScores s = ft.scores();
        // Every field of the scores but `houses`, in the record's order, as
        // Python's `dataclass_fields` walks them.
        List<Integer> linesScored = List.of(s.direct(), s.retrograde(), s.swift(), s.slow(), s.superiorOriental(),
                s.superiorOccidental(), s.inferiorOriental(), s.inferiorOccidental(), s.increasing(), s.decreasing(),
                s.freeFromCombustion(), s.cazimi(), s.combust(), s.underBeams(), s.conjunctBenefic(),
                s.conjunctNorthNode(), s.trineBenefic(), s.sextileBenefic(), s.conjunctMalefic(),
                s.conjunctSouthNode(), s.opposedMalefic(), s.squareMalefic(), s.besieged(), s.regulus(), s.spica(),
                s.algol());
        put(c + "-fortitude-scores", ints(",", s.houses()) + " " + ints(",", linesScored));
        put(c + "-fortitude-houses", numbers(",", fsky.cuspsDeg()));
        for (int k = 0; k < ft.planets().size(); k += 1) {
            PlanetAccidents accidents = ft.planets().get(k);
            String met = join(",", accidents.accidents(), line -> line.accident().key() + ":" + line.points());
            put(c + "-fortitude-" + accidents.planet().fullKey(), number(fsky.speedsDegPerDay().get(k)) + " "
                    + accidents.house() + " " + orDash(met) + " " + accidents.fortitude() + " " + accidents.debility()
                    + " " + accidents.net());
        }
        Almutens al = ft.almutens();
        put(c + "-almuten-rules", al.rules().place().key() + " " + al.rules().fortune().key() + " "
                + numbers(" ", List.of(al.fortuneDeg(), fsky.ascendantDeg(), fsky.midheavenDeg())));
        put(c + "-almuten-figure", ranked(al.figure()));
        put(c + "-almuten-places", ranked(al.places()));
        for (int house = 1; house <= al.houses().size(); house += 1) {
            put(c + "-almuten-house-" + house, ranked(al.houses().get(house - 1)));
        }
        Lots lt = chart.lots().orElseThrow();
        put(c + "-lots", lt.sect().key() + " " + lt.request().sectRule().key() + " " + lt.request().fortune().key() + " "
                + flag(lt.fortuneReversed()));
        for (PlacedLot placedLot : lt.lots()) {
            LotPlace lotAt = placedLot.place();
            put(c + "-lot-" + placedLot.lot().key(), number(lotAt.longitudeDeg()) + " " + lotAt.sign().fullKey() + " "
                    + lotAt.lord().fullKey() + " " + lotAt.house());
        }
        Considerations cs = chart.considerations().orElseThrow();
        Radicality rd = cs.radicality();
        AscendantClause asc = cs.ascendant();
        MoonClause mn = cs.moon();
        SeventhClause sv = cs.seventh();
        put(c + "-considerations", rd.hourLord().fullKey() + " " + rd.ascendantLord().fullKey() + " "
                + orDash(join(",", rd.grounds(), RadicalGround::key)) + " " + asc.sign().fullKey() + " "
                + number(asc.degree()) + " " + flag(asc.early()) + " " + flag(asc.late()) + " "
                + flag(asc.shortAscension()));
        put(c + "-considerations-moon", mn.sign().fullKey() + " " + number(mn.degree()) + " " + flag(mn.late()) + " "
                + flag(mn.lateSign()) + " " + flag(mn.viaCombusta()) + " " + number(mn.course().daysInSign()) + " "
                + flag(mn.course().eased()));
        put(c + "-considerations-next", perfectionSaid(mn.course().next()));
        put(c + "-considerations-within", perfectionSaid(mn.course().withinOrb()));
        put(c + "-considerations-seventh", number(sv.cuspDeg()) + " " + sv.lord().fullKey() + " "
                + grahaKeys(sv.infortunesInHouse()) + " " + flag(sv.lordRetrograde()) + " " + flag(sv.lordCombust())
                + " " + flag(sv.lordInFall()) + " " + flag(sv.lordInInfortuneTerm()) + " " + sv.lordNet());
        put(c + "-considerations-saturn", cs.saturnHouse() + " " + flag(cs.saturnRetrograde()) + " "
                + flag(cs.ascendantLordCombust()));
        put(c + "-considerations-rules", number(cs.rules().moonLateFromDeg()) + " "
                + numbers(",", cs.rules().orbsDeg()));
        perfection(c, chart.perfection().orElseThrow());
        prashna(c, chart.prashna().orElseThrow());
        putRemedies(c + "-remedies", chart.remedies().orElseThrow());
        putLalKitab(c + "-lalkitab", chart.lalkitab().orElseThrow());
        putSarvatobhadra(c + "-sarvatobhadra", chart.sarvatobhadra().orElseThrow());
        List<TithiPravesha> years = chart.tithiPravesha().orElseThrow();
        put(c + "-tithi-pravesha-count", String.valueOf(years.size()));
        for (TithiPravesha year : years) {
            put(c + "-tithi-pravesha-" + year.year(), number(year.at()) + " " + number(year.solarReturn()) + " "
                    + number(year.elongationDeg()) + " " + year.rule().key() + " " + year.picked().key() + " "
                    + year.inSign());
        }
        List<MasaPravesha> masa = chart.masaPravesha().orElseThrow();
        put(c + "-masa-pravesha-count", String.valueOf(masa.size()));
        for (MasaPravesha one : masa) {
            String key = c + "-masa-pravesha-" + one.year() + "-" + one.month() + "-" + one.day();
            put(key, number(one.at()) + " " + number(one.sunDeg()));
            Masesha lord = one.masesha();
            if (lord != null) {
                MonthBearers six = lord.bearers();
                List<Graha> bearers = List.of(six.masaLagna(), six.muntha(), six.janmaLagna(), six.triRashi(),
                        six.dinaRatri(), six.varshaLagna());
                put(key + "-masesha", lord.graha().fullKey() + " " + lord.reading().key() + " "
                        + lord.chain().chosen().key() + " " + lord.chain().vishwa() + " "
                        + String.join(",", bearers.stream().map(Graha::fullKey).toList()) + " "
                        + (six.byDay() ? 1 : 0));
            }
            MasaPhala results = one.results();
            if (results != null) {
                put(key + "-results-houses", String.join(" ", results.houses().stream()
                        .map(h -> h.amshaLord().fullKey() + "/" + h.lordAmshaLord().fullKey() + "/"
                                + plus(h.clauses().stream().map(MonthHouseClause::key).toList()) + "/"
                                + plus(h.seenByAmshaLord().stream().map(MonthLord::key).toList()) + "/"
                                + plus(h.seenByMoon().stream().map(MonthLord::key).toList()))
                        .toList()));
                put(key + "-results-lords", String.join(" ", results.lords().stream()
                        .map(l -> l.office().key() + "/" + l.graha().fullKey() + "/" + l.house() + "/"
                                + plus(l.clauses().stream().map(MonthLordClause::key).toList()))
                        .toList()));
            }
        }
        String dossier = chart.dossier().orElseThrow();
        put(c + "-dossier", dossier.getBytes(java.nio.charset.StandardCharsets.UTF_8).length + " " + fnv(dossier));
        rectification(c + "-rectification", chart.rectification().orElseThrow());
        progressions(c, chart.progressions().orElseThrow());
        List<WesternAspectRow> westernAspects = chart.westernAspects().orElseThrow();
        put(c + "-western-aspect-count", String.valueOf(westernAspects.size()));
        for (int n = 0; n < westernAspects.size(); n += 1) {
            WesternAspectRow row = westernAspects.get(n);
            put(c + "-western-aspect-" + n, row.first().fullKey() + " " + row.second().fullKey() + " " + row.aspect().key()
                    + " " + number(row.apartDeg()) + " " + number(row.fromExactDeg()) + " " + number(row.orbDeg()) + " "
                    + flag(row.applying()));
        }
        List<WesternConfiguration> shapes = chart.westernConfigurations().orElseThrow();
        put(c + "-western-configuration-count", String.valueOf(shapes.size()));
        for (int n = 0; n < shapes.size(); n += 1) {
            WesternConfiguration shape = shapes.get(n);
            put(c + "-western-configuration-" + n, shape.kind().key() + " "
                    + String.join(",", shape.bodies().stream().map(Graha::fullKey).toList()) + " "
                    + (shape.apex() == null ? "-" : shape.apex().fullKey()) + " "
                    + (shape.sign() == null ? "-" : shape.sign().fullKey()) + " "
                    + (shape.widestFromExactDeg() == null ? "-" : number(shape.widestFromExactDeg())) + " "
                    + (shape.inside().isEmpty() ? "-"
                            : String.join(",", shape.inside().stream().map(String::valueOf).toList())));
        }
        Declinations declined = chart.declinations().orElseThrow();
        put(c + "-declinations", number(declined.obliquityDeg()) + " " + number(declined.lagnaDeg()) + " "
                + number(declined.midheavenDeg()));
        for (Declined at : declined.grahas()) {
            put(c + "-declination-" + at.graha().fullKey(), number(at.declinationDeg()));
        }
        List<ParallelRow> parallels = chart.parallels().orElseThrow();
        put(c + "-parallel-count", String.valueOf(parallels.size()));
        for (int n = 0; n < parallels.size(); n += 1) {
            ParallelRow pair = parallels.get(n);
            put(c + "-parallel-" + n, pair.first().fullKey() + " " + pair.second().fullKey() + " " + flag(pair.contrary())
                    + " " + number(pair.apartDeg()) + " " + number(pair.orbDeg()));
        }
        Antiscia reflected = chart.antiscia().orElseThrow();
        for (Antiscion reflection : reflected.points()) {
            put(c + "-antiscion-" + reflection.graha().fullKey(), number(reflection.antiscionDeg()) + " "
                    + number(reflection.contrantiscionDeg()));
        }
        put(c + "-antiscia-unpaired", grahaKeys(reflected.unpaired()));
        putAntiscionRows(c + "-antiscia", reflected.pairs());
        HouseSystem cuspSystem = Objects.requireNonNull(reflected.cuspSystem(), "the antiscia name no cusp system");
        put(c + "-antiscia-cusps", cuspSystem.fullKey() + " " + reflected.onCusps().size());
        for (int n = 0; n < reflected.onCusps().size(); n += 1) {
            CuspAntiscion upon = reflected.onCusps().get(n);
            put(c + "-antiscia-cusp-" + n, upon.graha().fullKey() + " " + upon.house() + " " + flag(upon.contrary()));
        }
        WesternHouses houses = chart.westernHouses().orElseThrow();
        put(c + "-western-houses", houses.system().fullKey() + " " + number(houses.ascendantDeg()) + " "
                + number(houses.reachDeg()) + " " + houses.planets().size());
        for (int n = 1; n <= houses.cuspsDeg().size(); n += 1) {
            put(c + "-western-cusp-" + n, number(houses.cuspsDeg().get(n - 1)));
        }
        for (WesternHousePlacement counted : houses.planets()) {
            put(c + "-western-house-" + counted.graha().fullKey(), counted.house() + " " + flag(counted.withAscendant()));
        }
        putAshta(c, chart.matching().orElseThrow());
        putPorutham(c, chart.porutham().orElseThrow());
        Kuja mars = chart.kuja().orElseThrow();
        Map<String, KujaSide> sides = new LinkedHashMap<>();
        sides.put("bride", mars.bride());
        sides.put("groom", mars.groom());
        for (Map.Entry<String, KujaSide> side : sides.entrySet()) {
            String readings = join(" ", side.getValue().readings(),
                    r -> r.reference() + " " + r.house() + " " + flag(r.inHouses()));
            String held = side.getValue().held()
                    .map(lifts -> join("", lifts.clauses(), ParityRunner::flag))
                    .orElse("none");
            put(c + "-kuja-" + side.getKey(), readings + " " + flag(side.getValue().dosha())
                    + " " + held + " " + flag(side.getValue().lifted()));
        }
        put(c + "-kuja", flag(mars.both()));
        List<MarriageDosha> doshas = chart.marriageDoshas().orElseThrow();
        put(c + "-doshas", String.valueOf(doshas.size()));
        for (int n = 0; n < doshas.size(); n += 1) {
            MarriageDosha dosha = doshas.get(n);
            String named = dosha.koota() == null ? "NONE" : dosha.koota().fullKey();
            String carrier = dosha.side() == null ? "NONE" : dosha.side().key();
            put(c + "-dosha-" + n, dosha.system().key() + " " + named + " " + carrier + " " + flag(dosha.lifted()));
        }
        HarmonicChart fifth = chart.harmonic().orElseThrow();
        put(c + "-harmonic", fifth.harmonic() + " " + fifth.points().size() + " " + fifth.rows().size());
        for (HarmonicPlaced raised : fifth.points()) {
            put(c + "-harmonic-" + harmonicKey(raised.point()), number(raised.longitudeDeg()) + " " + raised.house());
        }
        for (int n = 0; n < fifth.rows().size(); n += 1) {
            HarmonicRow meeting = fifth.rows().get(n);
            put(c + "-harmonic-row-" + n, harmonicKey(meeting.first()) + " " + harmonicKey(meeting.second()) + " "
                    + number(meeting.apartDeg()) + " " + meeting.multiple() + " " + number(meeting.orbDeg()));
        }
        List<MidpointRow> between = chart.midpoints().orElseThrow();
        put(c + "-midpoint-count", String.valueOf(between.size()));
        for (int n = 0; n < between.size(); n += 1) {
            MidpointRow equal = between.get(n);
            put(c + "-midpoint-" + n, equal.first().fullKey() + " " + equal.second().fullKey() + " "
                    + equal.middle().fullKey() + " " + flag(equal.far()) + " " + number(equal.distanceDeg()) + " "
                    + number(equal.fromAxisDeg()) + " " + number(equal.orbDeg()));
        }
        List<SynastryRow> synastry = chart.synastry().orElseThrow();
        put(c + "-synastry-count", String.valueOf(synastry.size()));
        for (int n = 0; n < synastry.size(); n += 1) {
            SynastryRow across = synastry.get(n);
            put(c + "-synastry-" + n, natalKey(across.first()) + " " + natalKey(across.second()) + " "
                    + across.aspect().key() + " " + number(across.apartDeg()) + " " + number(across.fromExactDeg()) + " "
                    + number(across.orbDeg()));
        }
        List<SynastryParallelRow> levelled = chart.synastryParallels().orElseThrow();
        put(c + "-synastry-parallel-count", String.valueOf(levelled.size()));
        for (int n = 0; n < levelled.size(); n += 1) {
            SynastryParallelRow level = levelled.get(n);
            put(c + "-synastry-parallel-" + n, natalKey(level.first()) + " " + natalKey(level.second()) + " "
                    + flag(level.contrary()) + " " + number(level.apartDeg()) + " " + number(level.orbDeg()));
        }
        putAntiscionRows(c + "-synastry-antiscia", chart.synastryAntiscia().orElseThrow());
        List<SynastryMidpointRow> acrossEqual = chart.synastryMidpoints().orElseThrow();
        put(c + "-synastry-midpoint-count", String.valueOf(acrossEqual.size()));
        for (int n = 0; n < acrossEqual.size(); n += 1) {
            SynastryMidpointRow pair = acrossEqual.get(n);
            put(c + "-synastry-midpoint-" + n, pair.first().fullKey() + " " + pair.second().fullKey() + " "
                    + pair.middle().fullKey() + " " + flag(pair.partnersPair()) + " " + flag(pair.far()) + " "
                    + number(pair.distanceDeg()) + " " + number(pair.fromAxisDeg()) + " " + number(pair.orbDeg()));
        }
        Composite composite = chart.synastryComposite().orElseThrow();
        put(c + "-composite", number(composite.lagnaDeg()) + " " + number(composite.midheavenDeg()) + " "
                + flag(composite.lagnaTurned()) + " " + composite.planets().size());
        for (int n = 0; n < composite.planets().size(); n += 1) {
            CompositePlanet middle = composite.planets().get(n);
            put(c + "-composite-" + n, middle.graha().fullKey() + " " + number(middle.longitudeDeg()) + " "
                    + number(middle.speedDegPerDay()));
        }
        put(c + "-composite-cusps", composite.cuspsDeg() == null ? "-" : numbers(" ", composite.cuspsDeg()));
        DavisonBirth davison = chart.synastryDavison().orElseThrow();
        put(c + "-davison", number(davison.instant()) + " " + number(davison.place().latitudeDeg().value()) + " "
                + number(davison.place().longitudeDeg().value()) + " " + number(davison.place().altitudeM().value())
                + " " + davison.utcOffsetSeconds());
        Vimshopaka vs = chart.vimshopaka().orElseThrow();
        put(c + "-vimshopaka", vs.scoring().key());
        for (GrahaVimshopaka scored : vs.grahas()) {
            put(c + "-vimshopaka-" + scored.graha().fullKey(), numbers(",", List.of(scored.shadvarga(),
                    scored.saptavarga(), scored.dashavarga(), scored.shodashavarga())));
        }
    }

    /** A chart's horary perfection. */
    private static void perfection(String c, Matter pf) {
        put(c + "-perfection", pf.querent().fullKey() + " " + pf.quesited().fullKey() + " " + number(pf.horizonDays())
                + " " + pf.impediments().size() + " " + pf.translations().size() + " " + pf.collections().size());
        Application ap = pf.application();
        put(c + "-perfection-application", ap == null
                ? "-"
                : ap.aspect().key() + " " + number(ap.days()) + " " + ap.applying().fullKey() + " " + ap.kind().key()
                        + " " + number(ap.gapDeg()) + " " + flag(ap.withinMoieties()));
        Separation sp = pf.separation();
        put(c + "-perfection-separation", sp == null ? "-" : sp.aspect().key() + " " + number(sp.pastDeg()));
        Ways wy = pf.ways();
        put(c + "-perfection-ways", wy.querent().house() + " " + dignitiesHeld(wy.querent().dignity()) + " "
                + wy.quesited().house() + " " + dignitiesHeld(wy.quesited().dignity()) + " " + flag(wy.mutualByHouse())
                + " " + grahaKeys(wy.infortunesBetween()) + " " + flag(wy.moonRelays()) + " "
                + flag(wy.quesitedInAscendant()) + " " + orDash(join(",", wy.held(), Way::key)));
        for (int n = 0; n < pf.impediments().size(); n += 1) {
            Impediment im = pf.impediments().get(n);
            put(c + "-perfection-impediment-" + n, im.kind().key() + " " + im.significator().fullKey() + " "
                    + (im.third() != null ? im.third().fullKey() : "-") + " " + im.aspect().key() + " "
                    + number(im.days()));
        }
        for (int n = 0; n < pf.translations().size(); n += 1) {
            Translation tr = pf.translations().get(n);
            put(c + "-perfection-translation-" + n, tr.translator().fullKey() + " " + tr.from().fullKey() + " "
                    + tr.to().fullKey() + " " + tr.separating().aspect().key() + " " + number(tr.separating().pastDeg())
                    + " " + tr.aspect().key() + " " + number(tr.days()) + " " + dignitiesHeld(tr.received()));
        }
        for (int n = 0; n < pf.collections().size(); n += 1) {
            Collection co = pf.collections().get(n);
            put(c + "-perfection-collection-" + n, co.collector().fullKey() + " " + co.fromQuerent().aspect().key() + " "
                    + number(co.fromQuerent().days()) + " " + co.fromQuesited().aspect().key() + " "
                    + number(co.fromQuesited().days()) + " " + dignitiesHeld(co.collectorInQuerent()) + " "
                    + dignitiesHeld(co.collectorInQuesited()) + " " + dignitiesHeld(co.querentInCollector()) + " "
                    + dignitiesHeld(co.quesitedInCollector()));
        }
        put(c + "-perfection-rules", numbers(",", pf.rules().orbsDeg()) + " " + flag(pf.rules().withinSign()));
    }

    /** A chart's prashna. */
    private static void prashna(String c, Prashna pq) {
        PrashnaLinks links = Objects.requireNonNull(pq.links(), "the prashna has no links");
        PrashnaScore ps = Objects.requireNonNull(pq.score(), "the prashna has no score");
        Map<String, Object> rq = pq.rules();
        put(c + "-prashna", py(dig(rq, "pisces")) + " " + py(dig(rq, "timing")) + " " + py(dig(rq, "mook")) + " "
                + py(dig(rq, "moon", "kshina")) + " " + py(dig(rq, "score")) + " " + pq.verdict().outcome() + " "
                + pq.change() + " " + (pq.numberSign() != null ? pq.numberSign().fullKey() : "-"));
        for (int n = 0; n < pq.verdict().clauses().size(); n += 1) {
            PrashnaClause clause = pq.verdict().clauses().get(n);
            String about = clause.graha() != null ? clause.graha().fullKey() : "-";
            put(c + "-prashna-clause-" + n, clause.kind() + " " + about + " " + clause.favour());
        }
        PrashnaTiming tm = pq.timing();
        put(c + "-prashna-timing", tm.rule() + " " + tm.graha().fullKey() + " " + lower(tm.tie()) + " " + tm.count() + " "
                + tm.multiplier() + " " + (tm.amount() == null ? "-" : String.valueOf(tm.amount())) + " " + tm.unit()
                + " " + grahaKeys(tm.between()));
        PrashnaMook mk = pq.mook();
        put(c + "-prashna-mook", mk.rule() + " " + mk.graha().fullKey() + " " + lower(mk.tie()) + " " + mk.house() + " "
                + (mk.person() == null || mk.person().isEmpty() ? "-" : mk.person()) + " " + mk.thought());
        put(c + "-prashna-moon", orDash(String.join(",", pq.moon().clauses())));
        put(c + "-prashna-score", ps.points() + " " + ps.answer() + " " + lower(ps.isVoid()) + " "
                + (ps.applyingTo() != null ? ps.applyingTo().fullKey() : "-") + " "
                + orDash(join(",", ps.factors(), f -> f.kind() + ":" + f.points())));
        putMatter(c + "-prashna-links", links.matter());
        AnnualStatesRead states = Objects.requireNonNull(links.states(), "the prashna's links have no states");
        put(c + "-prashna-links-states", "R:" + grahaKeys(states.retrograde()) + " C:" + grahaKeys(states.combust()));
        put(c + "-prashna-offices", py(dig(rq, "offices", "order")) + " " + py(dig(rq, "offices", "drekkana")) + " "
                + py(dig(rq, "offices", "enemy")) + " " + py(dig(rq, "offices", "hudda")));
        PrashnaLink ln = Objects.requireNonNull(pq.link(), "the prashna has no link");
        put(c + "-prashna-link", ln.kind() + " " + ln.meaning() + " " + (ln.yoga() != null ? ln.yoga().key() : "-") + " "
                + (ln.through() != null ? ln.through().fullKey() : "-") + " "
                + (ln.moonless() == null ? "-" : lower(ln.moonless())) + " " + orDash(String.join(",", ln.samarasimha())));
        put(c + "-prashna-weak", py(dig(rq, "weakness", "setting")) + " " + py(dig(rq, "moonScope")) + " "
                + join(" ", pq.weak(), w -> w.graha().fullKey() + ":" + orDash(String.join(",", w.clauses()))));
        KamboolaGrade kg = ln.kamboola();
        if (kg != null) {
            put(c + "-prashna-kamboola", (kg.pair() != null ? kg.pair() : "-") + " "
                    + join(" ", List.of(kg.moon(), kg.lagnesha(), kg.karyesha()),
                            o -> o.graha().fullKey() + ":" + orDash(String.join(",", o.held())) + ":" + o.adhikara()));
        }
        TriKala tk = pq.triKala();
        put(c + "-prashna-trikala", tk.lagnesha().fullKey() + " P:" + grahaKeys(tk.past()) + " N:"
                + grahaKeys(tk.present()) + " F:" + grahaKeys(tk.future()));
        PrashnaGraded gd = pq.graded();
        if (gd != null) {
            put(c + "-prashna-graded", gd.rule() + " " + orDash(String.join(",", gd.grades())) + " L:"
                    + orDash(String.join(",", gd.lords())) + " B:" + grahaKeys(gd.onLagna()) + " N:"
                    + grahaKeys(gd.onLagnesha()) + " I:" + grahaKeys(gd.ill()) + " " + lower(gd.moonSeesLagna()) + " "
                    + lower(gd.lagneshaSeesLagna()) + " " + lower(gd.moonFree()));
        }
    }

    /** The purifier's verdict as every runner spells it: whether pure, then each clause colon-joined. */
    private static String verdictSaid(Purified.Verdict verdict) {
        return lower(verdict.pure()) + " " + orDash(join(",", verdict.clauses(), clause -> clause.purifier() + ":"
                + clause.reference() + ":" + clause.sign().fullKey() + ":" + clause.lagna().fullKey() + ":"
                + clause.house() + ":" + lower(clause.held()) + ":" + lower(clause.counted())));
    }

    /** One stage note as every runner spells it: its kind, then its fields in declaration order, colon-joined. */
    private static String noteSaid(BaselineNote note) {
        return switch (note) {
            case BaselineNote.TattvaSex sex -> "TATTVA_SEX:" + sex.sex() + ":" + number(sex.admittedMinutes()) + ":"
                    + sex.penalised() + ":" + sex.of();
            case BaselineNote.ReportedTime time -> "REPORTED_TIME:" + time.accuracy() + ":"
                    + number(time.uncertaintyMinutes());
            case BaselineNote.EventFit fit -> "EVENT_FIT:" + fit.event() + ":" + fit.id().orElse("-") + ":"
                    + fit.eventKind() + ":" + grahaKeys(fit.lords()) + ":" + number(fit.contribution());
        };
    }

    /** One Svarodaya run as every runner spells it. */
    private static String svarodayaRunSaid(SvarodayaAround.Run run) {
        return number(run.from()) + " " + number(run.to()) + " " + run.nadi() + " " + run.turn() + " " + run.tattva()
                + " " + run.sex().key();
    }

    /**
     * A chart read as a birth time to rectify: the purifier's runs and the
     * clauses each held, the conception's answers, the circumstances and
     * their weights, the baseline's interval, stages and best candidate, and
     * the Svarodaya's reading and runs.
     */
    private static void rectification(String at, Rectification rc) {
        Purified purified = rc.purified().orElseThrow();
        put(at + "-purified", purified.grid().cells() + " " + number(purified.grid().stepDays()) + " "
                + purified.intervals().size() + " " + purified.removed().size() + " "
                + orDash(numbers(",", purified.edges())));
        List<Purified.Run> runs = new ArrayList<>(purified.intervals());
        runs.addAll(purified.removed());
        for (int k = 0; k < runs.size(); k += 1) {
            Purified.Run run = runs.get(k);
            put(at + "-purified-" + k, number(run.from()) + " " + number(run.to()) + " " + verdictSaid(run.verdict()));
        }
        Conception conception = rc.conception().orElseThrow();
        Conception.PranapadaHouse pranapada = conception.pranapadaHouse();
        Conception.Nisheka nisheka = conception.nisheka();
        Conception.MonthsBefore written = nisheka.count().span().written();
        put(at + "-conception", number(conception.birth()) + " " + pranapada.house() + " "
                + lower(pranapada.auspicious()) + " " + number(nisheka.count().instant()) + " " + written.months() + ":"
                + written.days() + ":" + written.ghatis() + ":" + written.palas() + " " + number(nisheka.lagnaDeg())
                + " " + verdictSaid(nisheka.verdict()));
        Conception.Moon moon = conception.moon();
        put(at + "-conception-moon", moon.predicted().dvadashamsha() + " " + moon.predicted().sign().fullKey() + " "
                + moon.predicted().nakshatra().map(Nakshatra::fullKey).orElse("-") + " " + moon.moonSign().fullKey()
                + " " + moon.moonNakshatra().map(Nakshatra::fullKey).orElse("-") + " " + lower(moon.signAgrees()) + " "
                + moon.nakshatraAgrees().map(ParityRunner::lower).orElse("-") + " " + moon.rising().fullKey() + " "
                + moon.predictedPart() + " " + lower(moon.bornByDay()) + " " + lower(moon.partAgrees()) + " "
                + number(moon.risenFraction()) + " " + number(moon.elapsedFraction()) + " "
                + number(pranapada.pranapadaDeg()));
        Circumstance circumstance = rc.circumstance().orElseThrow();
        Circumstance.Father father = circumstance.father();
        Circumstance.Presentation presentation = circumstance.presentation();
        Circumstance.Lamp lamp = circumstance.lamp();
        Circumstance.Attending attending = circumstance.attending();
        put(at + "-circumstance", father.moonAspect().key() + " " + lower(father.unseen()) + " "
                + lower(father.saturnRising()) + " " + lower(father.marsSetting()) + " " + lower(father.moonHemmed())
                + " " + lower(father.away()) + " " + father.whereabouts().orElse("-") + " " + father.sunHouse() + " "
                + lower(circumstance.sky().lordRetrograde()));
        put(at + "-circumstance-birth", presentation.by() + " " + presentation.rising().key() + " "
                + presentation.lord().fullKey() + " " + lower(presentation.lordRetrograde()) + " "
                + presentation.foretold() + " " + number(lamp.oil()) + ":" + lamp.oilLevel() + " " + number(lamp.wick())
                + ":" + lamp.wickLevel() + " " + grahaKeys(attending.between()) + " " + grahaKeys(attending.visible())
                + " " + attending.inside() + " " + attending.outside());
        put(at + "-circumstance-weights", orDash(join(",", circumstance.weights(),
                weight -> weight.indication() + ":" + lower(weight.agrees()))));
        BaselineRectification baseline = rc.baseline().orElseThrow();
        put(at + "-baseline", number(baseline.window().fromJd()) + " " + number(baseline.window().toJd()) + " "
                + number(baseline.sunrise()) + " "
                + orDash(join(",", baseline.intervals(), span -> number(span.fromJd()) + ":" + number(span.toJd())))
                + " " + number(baseline.intervalWidthMinutes()) + " " + number(baseline.resolutionMinutes()) + " "
                + number(baseline.suggested()) + " " + number(baseline.concentration()) + " "
                + baseline.candidates().size() + " " + baseline.eventsUsed() + " " + baseline.eventsHeldOut());
        for (int k = 0; k < baseline.stages().size(); k += 1) {
            BaselineRectification.Stage stage = baseline.stages().get(k);
            put(at + "-baseline-stage-" + k, stage.stage() + " " + lower(stage.applied()) + " " + lower(stage.flat())
                    + " " + number(stage.resolutionMinutes()) + " "
                    + orDash(join(",", stage.notes(), ParityRunner::noteSaid)));
        }
        if (!baseline.candidates().isEmpty()) {
            BaselineRectification.Ranked best = baseline.candidates().get(0);
            put(at + "-baseline-best", number(best.at()) + " " + number(best.probability()) + " "
                    + number(best.logPosterior()) + " " + best.lagna().fullKey() + " " + best.lagnaNakshatra().fullKey());
        }
        for (int k = 0; k < baseline.holdOut().size(); k += 1) {
            BaselineRectification.HoldOut held = baseline.holdOut().get(k);
            put(at + "-baseline-held-" + k, held.event() + " " + held.kind() + " " + number(held.scoreAtFit()) + " "
                    + number(held.baseline()) + " " + lower(held.supported()));
        }
        SvarodayaAround svarodaya = rc.svarodaya().orElseThrow();
        SvarodayaAround.Reading reading = svarodaya.at();
        put(at + "-svarodaya", number(reading.sunrise()) + " " + number(reading.nextSunrise()) + " "
                + reading.tithi().fullKey() + " " + reading.sunriseNadi() + " " + number(reading.junctions().get(0))
                + ":" + number(reading.junctions().get(1)) + " " + svarodaya.runs().size());
        put(at + "-svarodaya-at", svarodayaRunSaid(reading.run()));
        for (int k = 0; k < svarodaya.runs().size(); k += 1) {
            put(at + "-svarodaya-" + k, svarodayaRunSaid(svarodaya.runs().get(k)));
        }
        Sensitivity se = rc.sensitivity().orElseThrow();
        Function<Rashi, String> sign = Rashi::fullKey;
        Function<Sensitivity.Pada, String> pada = p -> p.nakshatra().fullKey() + "/" + p.pada();
        put(at + "-sensitivity", number(se.birth()) + " " + number(se.from()) + " " + number(se.to()) + " "
                + number(se.precisionSeconds()) + " " + se.grid().cells() + " " + number(se.grid().stepDays()));
        put(at + "-sensitivity-lagna-sign", factSaid(se.lagnaSign(), sign));
        put(at + "-sensitivity-lagna-pada", factSaid(se.lagnaPada(), pada));
        put(at + "-sensitivity-moon-pada", factSaid(se.moonPada(), pada));
        for (Sensitivity.VargaLagna one : se.vargas()) {
            put(at + "-sensitivity-" + one.varga().fullKey(), factSaid(one.lagna(), sign));
        }
        se.dasha().ifPresent(dasha -> put(at + "-sensitivity-dasha", number(dasha.at()) + " "
                + dasha.system().fullKey() + " " + factSaid(dasha.lords(), ParityRunner::grahaKeys)));
        for (Sensitivity.Cusp cusp : se.cusps()) {
            put(at + "-sensitivity-cusp-" + cusp.house(), factSaid(cusp.sign(), sign));
        }
    }

    /** A sensitivity fact and its nearest change either side, as every runner spells them. */
    private static <T> String factSaid(Sensitivity.Fact<T> fact, Function<T, String> spell) {
        Function<Sensitivity.Change<T>, String> side = change -> number(change.at()) + ":"
                + number(change.minutes()) + ":" + spell.apply(change.to());
        return spell.apply(fact.value()) + " " + fact.earlier().map(side).orElse("-") + " "
                + fact.later().map(side).orElse("-");
    }

    /** A chart's progressions and directions. */
    private static void progressions(String c, Progressions pr) {
        Progressed pg = Objects.requireNonNull(pr.progressed(), "no progressed chart");
        Directed dr = Objects.requireNonNull(pr.directed(), "no directed chart");
        List<ProgressedContact> contacts = Objects.requireNonNull(pr.contacts(), "no progressed contacts");
        put(c + "-progressed", number(pg.life()) + " " + number(pg.sky()) + " " + number(pg.armcDeg()) + " "
                + number(pg.angles().ascendantDeg()) + " " + number(pg.angles().midheavenDeg()));
        for (int n = 0; n < pg.grahas().size(); n += 1) {
            ProgressedPlanet gr = pg.grahas().get(n);
            put(c + "-progressed-graha-" + n, gr.graha().fullKey() + " " + number(gr.longitudeDeg()) + " "
                    + number(gr.tropicalDeg()) + " " + number(gr.speedDegPerDay()));
        }
        put(c + "-directed", number(dr.arcDeg()) + " " + number(dr.ascendantDeg()) + " " + number(dr.midheavenDeg()));
        for (int n = 0; n < dr.planets().size(); n += 1) {
            DirectedPlanet directed = dr.planets().get(n);
            put(c + "-directed-graha-" + n, directed.graha().fullKey() + " " + number(directed.longitudeDeg()));
        }
        put(c + "-progressed-contact-count", String.valueOf(contacts.size()));
        for (int n = 0; n < contacts.size(); n += 1) {
            ProgressedContact ct = contacts.get(n);
            put(c + "-progressed-contact-" + n, number(ct.life()) + " " + number(ct.sky()) + " " + ct.graha().fullKey()
                    + " " + natalKey(ct.to()) + " " + ct.angle() + " " + ct.motion().key());
        }
        List<ProgressedParallel> parallels = Objects.requireNonNull(pr.parallels(), "no progressed parallels");
        put(c + "-progressed-parallel-count", String.valueOf(parallels.size()));
        for (int n = 0; n < parallels.size(); n += 1) {
            ProgressedParallel pl = parallels.get(n);
            put(c + "-progressed-parallel-" + n, number(pl.closest()) + " " + bound(pl.enters()) + " "
                    + bound(pl.leaves()) + " " + pl.graha().fullKey() + " " + natalKey(pl.to()) + " "
                    + number(pl.closestDeg()) + " " + (pl.contrary() ? 1 : 0));
        }
        List<MutualContact> progressedMutual = Objects.requireNonNull(pr.mutual(), "no mutual contacts");
        put(c + "-progressed-mutual-count", String.valueOf(progressedMutual.size()));
        for (int n = 0; n < progressedMutual.size(); n += 1) {
            MutualContact mc = progressedMutual.get(n);
            put(c + "-progressed-mutual-" + n, number(mc.life()) + " " + number(mc.sky()) + " "
                    + mc.first().fullKey() + " " + mc.second().fullKey() + " " + mc.angle());
        }
    }

    /** A chart's dashas and their periods to the second level. */
    private static void dashas(String c, Chart chart) {
        for (int j = 0; j < chart.dashas().size(); j += 1) {
            Dasha dasha = chart.dashas().get(j);
            String key = c + "-dasha-" + j;
            DashaBalance balance = dasha.balance();
            if (dasha.system() instanceof String registered) {
                put(key, registered);
            } else if (dasha.system() instanceof DashaSystem shipped) {
                put(key, shipped.fullKey());
            }
            put(key + "-seed", dasha.seed() != null ? dasha.seed().fullKey() : null);
            put(key + "-first-lord", dasha.firstLord().fullKey());
            put(key + "-overflow", dasha.overflow());
            put(key + "-balance", balance != null ? balance.method().key() : null);
            put(key + "-remaining", balance != null ? (Object) balance.remaining() : null);
            put(key + "-balance-days", balance != null ? (Object) balance.days() : null);
            WrittenBalance written = balance != null ? balance.written() : null;
            put(key + "-balance-written", written != null
                    ? written.years() + "," + written.months() + "," + written.days() + "," + written.hours() + ","
                            + written.minutes()
                    : null);
            put(key + "-moon-span-from", dasha.moonSpan() != null ? (Object) dasha.moonSpan().fromJd() : null);
            put(key + "-moon-span-to", dasha.moonSpan() != null ? (Object) dasha.moonSpan().toJd() : null);
            put(key + "-depth", dasha.depth());
            put(key + "-periods", dasha.periods().size());
            for (int k = 0; k < dasha.periods().size(); k += 1) {
                DashaPeriod period = dasha.periods().get(k);
                if (period.level() > 2) {
                    continue;
                }
                String sign = period.sign() != null ? " " + period.sign().fullKey() : "";
                put(key + "-period-" + k, period.path() + sign + " " + period.lord().fullKey());
                put(key + "-period-" + k + "-from", period.span().fromJd());
                put(key + "-period-" + k + "-to", period.span().toJd());
            }
            put(key + "-at", join(",", dasha.at(chart.instant() + 5000), DashaPeriod::path));
        }
    }

    /** One chart's annual charts under one reading. */
    private static void varsha(Chart chart, int i, String reading) {
        List<Pravesha> returns = chart.praveshas();
        String c = "chart-" + i + "-varsha-" + reading;
        put(c + "-count", returns.size());
        for (TajikaSaham point : chart.sahams()) {
            put(c + "-natal-saham-" + point.saham().key(), sahamSaid(point));
        }
        for (Pravesha pravesha : returns) {
            String stem = c + "-" + pravesha.year();
            put(stem, pravesha.instant());
            put(stem + "-muntha", pravesha.muntha().sign().fullKey());
            put(stem + "-muntha-lord", pravesha.muntha().lord().fullKey());
            put(stem + "-muntha-deg", pravesha.muntha().longitudeDeg());
            AnnualChart annual = Objects.requireNonNull(pravesha.annual(), "a year with no annual chart");
            put(stem + "-annual-lagna", annual.lagnaDeg());
            put(stem + "-annual-by-day", annual.byDay());
            OfficeBearers b = annual.officeBearers();
            put(stem + "-annual-bearers", join(" ", List.of(b.muntha(), b.janmaLagna(), b.varshaLagna(), b.triRashi(),
                    b.dinaRatri()), Graha::fullKey));
            YearLord yearLord = annual.yearLord();
            put(stem + "-year-lord", yearLord.graha().fullKey());
            put(stem + "-year-lord-chosen", yearLord.chosen().key());
            put(stem + "-year-lord-bala", yearLord.vishwa().toString());
            put(stem + "-yogas", join(" ", annual.yogas(), p -> p.faster().fullKey() + ">" + p.slower().fullKey() + ":"
                    + p.drishti().key() + ":" + p.yoga().key() + ":" + fixed(p.apartDeg(), 6)));
            put(stem + "-states", "R:" + join(",", annual.retrograde(), Graha::fullKey) + " C:"
                    + join(",", annual.combust(), Graha::fullKey));
            for (TajikaMatter matter : annual.matters()) {
                putMatter(stem + "-matter-" + matter.house(), matter);
            }
            for (TajikaSaham point : annual.sahams()) {
                put(stem + "-saham-" + point.saham().key(), sahamSaid(point));
            }
            for (AnnualDasha yearDasha : annual.dashas()) {
                String said = stem + "-dasha-" + yearDasha.system().fullKey();
                DashaRing ring = yearDasha.ring();
                String left = ring.remaining() == null ? "null" : fixed(ring.remaining(), 9);
                put(said, (yearDasha.seed() != null ? yearDasha.seed().fullKey() : "-") + " " + ring.first() + " " + left
                        + " " + fixed(yearDasha.year().fromJd(), 9) + " " + fixed(yearDasha.year().toJd(), 9) + " | "
                        + join(" ", ring.shares(), s -> s.lord().fullKey() + "/"
                                + (s.sign() != null ? s.sign().fullKey() : "-") + "/" + fixed(s.weight(), 3)));
                put(said + "-periods", join(" ", yearDasha.periods(), p -> p.path() + ":" + p.lord().fullKey() + ":"
                        + (p.sign() != null ? p.sign().fullKey() : "-") + ":" + fixed(p.span().fromJd(), 9) + ":"
                        + fixed(p.span().toJd(), 9)));
            }
            put(stem + "-harsha", join(" ", annual.harsha(), h -> h.graha().fullKey() + ":" + h.house() + ":"
                    + flag(h.sthana()) + flag(h.uchchaSwakshetra()) + flag(h.striPurusha()) + flag(h.dinaRatri()) + ":"
                    + h.total() + ":" + h.grade().key()));
            put(stem + "-year-claims", join(" ", yearLord.claims(), cl -> cl.graha().fullKey() + ":" + cl.vishwa() + ":"
                    + cl.portfolios() + ":" + lower(cl.aspectsLagna())));
        }
    }

    /** The almanac, the muhurta searches, the festivals, the lunar years and the Nepal Sambat dates. */
    private static void almanac(Context geo, Observer place) {
        // Three days, because a day's lists are ragged and two consecutive
        // days with the same counts would not exercise the offsets.
        Almanac week = geo.almanac().of(date(2024, 6, 17), date(2024, 6, 19), place, 20700);
        put("almanac-days", week.size());
        put("almanac-calendar", week.calendar().fullKey());
        put("almanac-place-lat", week.decoded().latitudeDeg());
        put("almanac-model-fnv", fnv(week.model()));
        put("almanac-provenance-fnv", fnv(week.provenanceJson()));
        for (AlmanacDay almanacDay : week) {
            int i = almanacDay.index();
            String d = "day-" + i;
            put(d + "-content-hash", almanacDay.provenance().contentHash());
            putDay(d, almanacDay.day());
            put(d + "-window-from", almanacDay.window().fromJd());
            put(d + "-window-to", almanacDay.window().toJd());
            put(d + "-month", almanacDay.month().month().fullKey());
            put(d + "-amanta", almanacDay.month().amanta().fullKey());
            put(d + "-purnimanta", almanacDay.month().purnimanta().fullKey());
            put(d + "-paksha", almanacDay.month().paksha().fullKey());
            put(d + "-convention", almanacDay.month().convention().key());
            put(d + "-month-kind", almanacDay.month().kind().key());
            put(d + "-ayana", almanacDay.ayana().fullKey());
            put(d + "-ritu", almanacDay.ritu().fullKey());
            put(d + "-disha-shool", almanacDay.dishaShool().fullKey());
            // An absent value must be absent in all, not nought in one.
            put(d + "-sankranti", almanacDay.sankranti().map(ParityRunner::number).orElse("none"));
            put(d + "-abhijit", almanacDay.abhijit().map(a -> number(a.at().fromJd())).orElse("none"));
            put(d + "-abhijit-effective", almanacDay.abhijit().map(a -> lower(a.effective())).orElse("none"));
            put(d + "-brahma", almanacDay.brahma().map(b -> number(b.fromJd())).orElse("none"));
            put(d + "-tithi-count", almanacDay.tithi().size());
            put(d + "-nakshatra-count", almanacDay.nakshatra().size());
            put(d + "-yoga-count", almanacDay.yoga().size());
            put(d + "-karana-count", almanacDay.karana().size());
            put(d + "-kaala-count", almanacDay.kaalas().size());
            put(d + "-choghadiya-count", almanacDay.choghadiya().size());
            put(d + "-hora-count", almanacDay.horas().size());
            put(d + "-muhurta-count", almanacDay.muhurtas().size());
            put(d + "-moon-event-count", almanacDay.moonEvents().size());
            put(d + "-panchaka-count", almanacDay.panchaka().size());
            put(d + "-moon-sign-count", almanacDay.moonSigns().size());
            put(d + "-sun-sign-count", almanacDay.sunSigns().size());
            put(d + "-muhurta-yoga-count", almanacDay.muhurtaYogas().size());
            put(d + "-varjyam-count", almanacDay.varjyam().size());
            put(d + "-nakshatra-shool-count", almanacDay.nakshatraShool().size());
            put(d + "-chandra-vasa-count", almanacDay.chandraVasa().size());
            put(d + "-chandrashtama-count", almanacDay.chandrashtama().size());
            put(d + "-amrit-kalam-count", almanacDay.amritKalam().size());
            put(d + "-agni-vasa-count", almanacDay.agniVasa().size());
            put(d + "-ashubha-yoga-count", almanacDay.ashubhaYogas().size());
            put(d + "-bhadra-vasa-count", almanacDay.bhadraVasa().size());
            put(d + "-shiva-vasa-count", almanacDay.shivaVasa().size());
            put(d + "-named-panchaka-count", almanacDay.namedPanchaka().size());
            put(d + "-rahu-vasa-count", almanacDay.rahuVasa().size());
            put(d + "-punya-kala-count", almanacDay.punyaKala().size());
            put(d + "-maha-punya-kala-count", almanacDay.mahaPunyaKala().size());
            putSpans(d + "-tithi", almanacDay.tithi(), Tithi::fullKey);
            putSpans(d + "-nakshatra", almanacDay.nakshatra(), Nakshatra::fullKey);
            putSpans(d + "-yoga", almanacDay.yoga(), Yoga::fullKey);
            putSpans(d + "-karana", almanacDay.karana(), Karana::fullKey);
            putSpans(d + "-varjyam", almanacDay.varjyam(), Nakshatra::fullKey);
            putSpans(d + "-nakshatra-shool", almanacDay.nakshatraShool(), Direction::fullKey);
            putSpans(d + "-chandra-vasa", almanacDay.chandraVasa(), Direction::fullKey);
            putSpans(d + "-chandrashtama", almanacDay.chandrashtama(), Rashi::fullKey);
            putSpans(d + "-amrit-kalam", almanacDay.amritKalam(), Nakshatra::fullKey);
            putSpans(d + "-agni-vasa", almanacDay.agniVasa(), AgniVasa::fullKey);
            putSpans(d + "-ashubha-yoga", almanacDay.ashubhaYogas(), AshubhaYoga::fullKey);
            putSpans(d + "-bhadra-vasa", almanacDay.bhadraVasa(), BhadraVasa::fullKey);
            putSpans(d + "-shiva-vasa", almanacDay.shivaVasa(), ShivaVasa::fullKey);
            putSpans(d + "-named-panchaka", almanacDay.namedPanchaka(), Panchaka::fullKey);
            putSpans(d + "-rahu-vasa", almanacDay.rahuVasa(), Direction::fullKey);
            putSpans(d + "-punya-kala", almanacDay.punyaKala(), Rashi::fullKey);
            putSpans(d + "-maha-punya-kala", almanacDay.mahaPunyaKala(), Rashi::fullKey);
            for (int j = 0; j < almanacDay.kaalas().size(); j += 1) {
                KaalaPeriod kaala = almanacDay.kaalas().get(j);
                put(d + "-kaala-" + j, kaala.kaala().fullKey());
                put(d + "-kaala-" + j + "-from", kaala.at().fromJd());
            }
            List<Hora> horas = almanacDay.horas();
            put(d + "-hora-0-lord", horas.get(0).lord().fullKey());
            put(d + "-hora-0-start", horas.get(0).start());
            put(d + "-hora-23-lord", horas.get(horas.size() - 1).lord().fullKey());
            List<ChoghadiyaPeriod> choghadiya = almanacDay.choghadiya();
            put(d + "-choghadiya-0", choghadiya.get(0).choghadiya().fullKey());
            put(d + "-choghadiya-0-daytime", choghadiya.get(0).daytime());
            List<Muhurta> muhurtas = almanacDay.muhurtas();
            put(d + "-muhurta-0-from", muhurtas.get(0).at().fromJd());
            put(d + "-muhurta-last-daylight", muhurtas.get(muhurtas.size() - 1).daylight());
            long daylight = muhurtas.stream().filter(Muhurta::daylight).count();
            List<String> censured = new ArrayList<>();
            for (int k = 0; k < muhurtas.size(); k += 1) {
                if (muhurtas.get(k).durmuhurta()) {
                    censured.add(muhurtas.get(k).daylight() ? "D" + (k + 1) : "N" + (k + 1 - daylight));
                }
            }
            put(d + "-durmuhurtas", String.join(" ", censured));
            for (int j = 0; j < almanacDay.moonEvents().size(); j += 1) {
                MoonEventMoment event = almanacDay.moonEvents().get(j);
                put(d + "-moon-" + j + "-kind", event.rise() ? "RISE" : "SET");
                put(d + "-moon-" + j + "-instant", event.instant());
            }
            for (int j = 0; j < almanacDay.muhurtaYogas().size(); j += 1) {
                HeldYoga held = almanacDay.muhurtaYogas().get(j);
                put(d + "-yoga-held-" + j, held.yoga().fullKey());
                put(d + "-yoga-held-" + j + "-cause", held.tithi() == null ? "VARA_NAKSHATRA" : "VARA_TITHI_NAKSHATRA");
                put(d + "-yoga-held-" + j + "-tithi", held.tithi() == null ? "none" : held.tithi().fullKey());
            }
        }

        // `day` is the range of one unwrapped, and must agree.
        AlmanacDay oneDay = geo.almanac().day(date(2024, 6, 17), place, 20700);
        put("almanac-single-agrees", oneDay.day().sunrise() == week.at(0).day().sunrise());

        // ── A muhurta search ──────────────────────────────────────────────
        // Both rankings over 2024-11-25..27, and a thread ceremony, whose
        // rules want grahas out of houses.
        Map<String, Object> nativeBirth = map("star", "ROHINI", "moonSign", "TAURUS", "lagna", "LEO");
        Map<String, Map<String, Object>> searches = new LinkedHashMap<>();
        searches.put("raman", map("rules", "RAMAN_MARRIAGE", "ranking", "TEXTS"));
        searches.put("baseline", map("rules", "BASELINE_MARRIAGE", "ranking", "BASELINE"));
        searches.put("upanayana", map("rules", "RAMAN_UPANAYANA", "ranking", "TEXTS"));
        searches.put("griharambha", map("rules", "CHINTAMANI_GRIHARAMBHA", "ranking", "TEXTS"));
        searches.put("bratabandha", map("rules", "CHINTAMANI_UPANAYANA", "ranking", "TEXTS"));
        for (Map.Entry<String, Map<String, Object>> search : searches.entrySet()) {
            Map<String, Object> asked = new LinkedHashMap<>(search.getValue());
            asked.put("native", nativeBirth);
            asked.put("daysWithWindows", 3);
            asked.put("most", 12);
            MuhurtaAnswer muhurta = geo.almanac().of(date(2024, 11, 25), date(2024, 11, 27), place, 20700,
                    MuhurtaRequest.of(asked), null, false, false, false).muhurta().orElseThrow();
            putMuhurta("muhurta-" + search.getKey(), muhurta);
        }

        // ── Festivals ─────────────────────────────────────────────────────
        // The shipped pack, the pack amended by a rule of the consumer's own,
        // and the Nepal pack with a following rule of the consumer's own,
        // over 2024-10-10..11-03.
        Map<String, Object> ownRule = map(
                "key", "LAKSHMI_PUJA",
                "source", "the tithi at sunrise",
                "month", "masa.ASHWINA",
                "tithi", "tithi.AMAVASYA",
                "at", map("window", "SUNRISE"),
                "decide", List.of(),
                "otherwise", "LATER");
        Map<String, Object> ownFollowing = map(
                "key", "TWO_AFTER",
                "source", "two days after Lakshmi puja",
                "after", "LAKSHMI_PUJA",
                "days", 2);
        // Two dated rules: the first of Kartik, and October's last Sunday.
        Map<String, Object> kartikFirst = map(
                "key", "KARTIK_FIRST",
                "source", "the first of Kartik",
                "civilDate", map("calendar", "calendar.BIKRAM_SAMBAT", "month", 7, "day", 1));
        Map<String, Object> lastSunday = map(
                "key", "LAST_SUNDAY",
                "source", "October's last Sunday",
                "civilWeekday", map("calendar", "calendar.GREGORIAN", "month", 10, "weekday", "vara.RAVIVARA",
                        "nth", -1));
        Map<String, Map<String, Object>> packs = new LinkedHashMap<>();
        packs.put("shipped", map("rules", "DHARMASINDHU"));
        packs.put("amended", map("rules", List.<Object>of("DHARMASINDHU", ownRule)));
        packs.put("nepal", map("rules", List.<Object>of("NEPAL", ownFollowing)));
        packs.put("dated", map("rules", List.<Object>of("NEPAL", kartikFirst, lastSunday)));
        // A rule kept on the tenth of Rabi II by the tabular Hijri calendar,
        // asked with the calendar moved a day toward a sighting.
        packs.put("hijri", map("rules", List.<Object>of(map(
                "key", "RABI_II_TENTH",
                "source", "the tenth of Rabi II",
                "civilDate", map("calendar", "calendar.HIJRI_TABULAR", "month", 4, "day", 10))),
                "hijriOffset", 1));
        // One published set with each action, as every runner asks it: a SET
        // moving Lakshmi puja, a WITHDRAW, an ADD and a SET no occurrence
        // takes.
        java.util.function.BiFunction<Integer, Integer, Map<String, Object>> day2024 =
                (month, day) -> map("calendar", "calendar.GREGORIAN", "year", 2024, "month", month, "day", day);
        Map<String, Object> publishedSet = map(
                "format", "teistro.published/1",
                "publisher", "a patro printed in Nepal",
                "id", "np-2081",
                "version", 3,
                "entries", List.<Object>of(
                        map("action", "SET", "rule", "LAKSHMI_PUJA", "day", day2024.apply(11, 2), "source", "p. 1"),
                        map("action", "WITHDRAW", "rule", "VIJAYA_DASHAMI", "day", day2024.apply(10, 12),
                                "source", "p. 2"),
                        map("action", "ADD", "key", "MINE", "day", day2024.apply(10, 20),
                                "names", map("en-Latn", "Mine"), "source", "p. 3"),
                        map("action", "SET", "rule", "HOLIKA", "day", day2024.apply(10, 25), "source", "p. 4")));
        packs.put("published", map("rules", "DHARMASINDHU", "published", List.<Object>of(publishedSet)));
        // Two festival groups over Dharmasindhu's pack: the Navaratra, whose
        // span holds gap days, and the Deepavali.
        packs.put("grouped", map("rules", "DHARMASINDHU", "groups", List.<Object>of(
                map("key", "NAVARATRA", "members", List.of("NAVARATRA_ARAMBHA", "MAHA_NAVAMI", "VIJAYA_DASHAMI"),
                        "main", "VIJAYA_DASHAMI", "source", "a test"),
                map("key", "DEEPAVALI", "members", List.of("LAKSHMI_PUJA", "BALI_PRATIPADA", "YAMA_DWITIYA"),
                        "main", "LAKSHMI_PUJA", "source", "a test"))));
        // The shipped pack is asked of the lean call, the others of the
        // almanac's: the two answer alike, so the report cannot tell.
        for (Map.Entry<String, Map<String, Object>> pack : packs.entrySet()) {
            FestivalAnswer festivals = pack.getKey().equals("shipped")
                    ? geo.almanac().festivals(date(2024, 10, 10), date(2024, 11, 3), place, 20700,
                            FestivalRequest.of(pack.getValue()))
                    : geo.almanac().of(date(2024, 10, 10), date(2024, 11, 3), place, 20700,
                            null, FestivalRequest.of(pack.getValue()), false, false, false).festivals().orElseThrow();
            putFestivals("festivals-" + pack.getKey(), festivals);
        }
        // A month the test provider's 2023 doubles: a monthly rule kept in
        // its adhika month says which month rule placed it (SR-93).
        putFestivals("festivals-malamasa", geo.almanac().festivals(date(2023, 8, 20), date(2023, 9, 10), place,
                20700, FestivalRequest.of(map("rules", "DHARMASINDHU"))));

        // The lunar years over 2024-03-20..04-20, which holds a Chaitra Shukla
        // Pratipada: two years, their bounds and their Jovian years.
        LunarYears lunar = geo.almanac().of(date(2024, 3, 20), date(2024, 4, 20), place, 20700,
                null, null, true, false, false).years().orElseThrow();
        put("years-count", lunar.value().size());
        put("years-hash", lunar.provenance().contentHash());
        for (int k = 0; k < lunar.value().size(); k += 1) {
            LunarYear year = lunar.value().get(k);
            put("years-" + k, String.join(" ",
                    year.samvatsara().fullKey(),
                    year.count(),
                    String.valueOf(year.vikrama()),
                    String.valueOf(year.shaka()),
                    String.valueOf(year.kali()),
                    String.valueOf(year.viraNirvana()),
                    number(year.opened()),
                    number(year.began()),
                    number(year.ended()),
                    year.lupta() == null ? "-" : year.lupta().fullKey()));
            put("years-" + k + "-jovian",
                    orNone(join(" ", year.jovian(), j -> j.member().fullKey() + ":" + j.count() + ":" + number(j.from()))));
            put("years-" + k + "-rulers",
                    orNone(join(" ", year.rulers(), r -> r.office().fullKey() + ":" + number(r.event()) + ":"
                            + join(",", r.readings(), d -> d.rule().fullKey() + "=" + d.lord().fullKey()))));
        }

        // The Nepal Sambat dates over 2024-10-30..11-03, which holds
        // Kartika's new moon, where the year turns.
        NepalSambatDates nepalSambat = geo.almanac().of(date(2024, 10, 30), date(2024, 11, 3), place, 20700,
                null, null, false, false, true).nepalSambat().orElseThrow();
        put("nepal-sambat-hash", nepalSambat.provenance().contentHash());
        put("nepal-sambat", orNone(join(" ", nepalSambat.value(),
                one -> one.year() + ":" + one.month() + ":" + one.kind().key() + ":" + one.paksha().fullKey() + ":" + one.day())));

        // The day's sky over two days, at an hour's step.
        DaySkies sky = geo.almanac().of(date(2024, 10, 30), date(2024, 10, 31), place, 20700,
                null, null, false, false, false, false, false, true, 60).sky().orElseThrow();
        put("day-sky-hash", sky.provenance().contentHash());
        put("day-sky", orNone(join(" ", sky.value(), one -> one.sun().state() + ":" + one.sun().track().size() + ":"
                + one.moon().state() + ":" + one.moon().track().size())));
    }

    /**
     * The almanac's rites and the Tibetan year, from the requests every runner sends: a sankalpa, a
     * period of impurity and the first year after a death at Kathmandu, the reasons a published day
     * differs at Pokhara with Kathmandu beside it, and the pack the bindings' own tests pin
     * ({@code crates/sdk/tests/signed_pack.rs}). Each answer's content hash proves the same request
     * reached the same answer, and a line of its fields proves this binding read it.
     */
    private static void rites(Context geo) {
        Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
        Observer mourners = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1337));
        byte[] digest = geo.almanac().digest(com.teispace.teistro.request.DigestRequest.builder()
                .first(new com.teispace.teistro.request.DayAsked(1, 10, 2025)).days(7)
                .latitudeDeg(27.7172).longitudeDeg(85.324).altitudeM(1400).utcOffsetSeconds(20_700)
                .festivals(FestivalRequest.of(Json.read("{\"rules\":\"NEPAL\"}"))).build());
        put("rites-digest-seal", com.teispace.teistro.blob.Digest.decode(digest).seal());
        SankalpaAnswer sankalpa = geo.almanac().sankalpa(2_461_055.593_75, kathmandu, 20_700, AyanaReckoning.TROPICAL);
        put("rites-sankalpa-hash", sankalpa.provenance().contentHash());
        // The same request by name: its brief keeps the answer key. A mask is each binding's own test, since
        // the wasm module carries no schema to check one against.
        SankalpaRequest asked = SankalpaRequest.of(Json.read("{\"at\": 2461055.59375, \"latitudeDeg\": 27.7172, "
                + "\"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700, \"ayana\": \"TROPICAL\"}"));
        Map<?, ?> brief = (Map<?, ?>) geo.record(Requests.ALMANAC_SANKALPA, asked, Detail.BRIEF);
        put("rites-record-brief-key", ((Map<?, ?>) brief.get("provenance")).get("answer_key"));
        Sankalpa recited = sankalpa.value();
        put("rites-sankalpa", String.join(" ", ymd(recited.date()), recited.vara().fullKey(),
                recited.paksha().fullKey(), recited.tithi().fullKey(), recited.nakshatra().fullKey()));
        // The same rite asked on Kathmandu's zone in 1985 and in 2026: each
        // instant read at the offset the zone had then.
        StringBuilder zonedOffsets = new StringBuilder();
        for (double at : new double[] {2_446_217.770_833, 2_461_055.593_75}) {
            SankalpaAnswer zoned = geo.almanac().sankalpa(at, kathmandu, Civil.ianaZone("Asia/Kathmandu"), null);
            zonedOffsets.append(zonedOffsets.isEmpty() ? "" : " ").append(zoned.provenance().time().clock().offset());
        }
        put("requests-in-zone", zonedOffsets.toString());

        AshauchAnswer ashauch = geo.almanac().ashauch(AshauchRequest.builder()
                .key("grandfather").relation(AshauchRelation.SAPINDA)
                .event(AshauchEventDeath.builder().at(2_461_051.677_083).build())
                .build(), mourners, 20_700);
        put("rites-ashauch-hash", ashauch.provenance().contentHash());
        Ashauch period = ashauch.value();
        put("rites-ashauch", number(period.start()) + " " + number(period.end()) + " "
                + (period.days() == null ? "none" : period.days().toString()));

        FirstYearAnswer year = geo.almanac().firstYear(FirstYearRequest.builder()
                .key("grandfather").at(2_461_051.677_083)
                .firstAbdika(FirstAbdika.ELEVENTH_DAY).firstYearAdhika(FirstYearAdhika.NIJA)
                .build(), mourners, 20_700);
        put("rites-first-year-hash", year.provenance().contentHash());
        put("rites-first-year", String.join(" ", ymd(year.value().dayOne()), ymd(year.value().eleventhDay()),
                ymd(year.value().sapindana()), String.valueOf(year.value().rites().size())));

        // One published set, its day a rule's, explained at Pokhara with
        // Kathmandu as the place the publisher may have reckoned at; no
        // second sky.
        FestivalRequest published = FestivalRequest.of(Json.read("{\"rules\":\"NEPAL\",\"published\":[{"
                + "\"format\":\"teistro.published/1\",\"publisher\":\"a patro printed in Nepal\","
                + "\"id\":\"np-2083\",\"version\":3,\"entries\":[{\"action\":\"SET\",\"rule\":\"NAVARATRA_ARAMBHA\","
                + "\"day\":{\"calendar\":\"GREGORIAN\",\"year\":2026,\"month\":10,\"day\":11},"
                + "\"source\":\"p. 41\"}]}]}"));
        Observer pokhara = new Observer(new Longitude(83.9856), new Latitude(28.2096), new Altitude(827));
        PublishedReasons reasons = geo.almanac().publishedReasons(date(2026, 10, 10), date(2026, 10, 12), pokhara,
                20_700, published, List.of(new PublishedReasons.Place("Kathmandu", kathmandu, 20_700)), null);
        put("rites-published-reasons-hash", reasons.provenance().contentHash());
        put("rites-published-reasons", reasons.reasons().size());

        byte[] pack = ("{\"format\":\"teistro.published/1\",\"publisher\":\"a patro printed in Nepal\","
                + "\"id\":\"np-2083\",\"version\":3,\"entries\":[{\"action\":\"SET\",\"rule\":\"GHATASTHAPANA\","
                + "\"day\":{\"calendar\":\"GREGORIAN\",\"year\":2026,\"month\":10,\"day\":11},"
                + "\"source\":\"p. 41\"}]}").getBytes(StandardCharsets.UTF_8);
        java.util.HexFormat hex = java.util.HexFormat.of();
        PublishedSet set = geo.almanac().publishedFromSigned(pack,
                hex.parseHex("cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e213"
                        + "32fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e"),
                hex.parseHex("ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c"), 3);
        put("rites-published-signed", set.id() + " " + set.version() + " " + set.entries().size() + " "
                + set.publisher());

        TibetanYear tibetan = geo.calendar().tibetanYear(2026);
        put("calendar-tibetan-year", tibetan.year() + " " + tibetan.rabjung() + " " + tibetan.yearInRabjung() + " "
                + tibetan.samvatsara().fullKey() + " " + tibetan.element().fullKey() + " "
                + tibetan.gender().fullKey() + " " + tibetan.animal().fullKey());
    }

    /** A day's spans of one limb, each under {@code <name>-<j>}. */
    private static <T> void putSpans(String name, List<Span<T>> spans, Function<? super T, String> key) {
        for (int j = 0; j < spans.size(); j += 1) {
            Span<T> span = spans.get(j);
            put(name + "-" + j, key.apply(span.member()));
            put(name + "-" + j + "-whole-from", span.whole().fromJd());
            put(name + "-" + j + "-inside-to", span.inside().toJd());
            put(name + "-" + j + "-sunrises", span.sunrises().key());
            put(name + "-" + j + "-ends", span.ends().ghati() + "-" + span.ends().pala() + "-" + span.ends().vipala());
        }
    }
}
