package com.teispace.teistro;

import java.lang.foreign.StructLayout;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Optional;

import com.teispace.teistro.blob.BlobFormatException;
import com.teispace.teistro.blob.IntlRender;
import com.teispace.teistro.blob.Positions;
import com.teispace.teistro.ffi.Native;
import com.teispace.teistro.record.Provenance;
import com.teispace.teistro.record.Step;
import com.teispace.teistro.request.*;

/**
 * The binding's tests, with no test framework: each is a method, a failure
 * is an {@link AssertionError}, and the run prints one line per test and
 * exits non-zero when any failed. Run by {@code cargo xtask check-java}.
 */
public final class BindingTest {
    private BindingTest() {}

    @FunctionalInterface
    interface Test {
        void run() throws Exception;
    }

    private static void check(boolean holds, String what) {
        if (!holds) {
            throw new AssertionError(what);
        }
    }

    private static <T> void same(T expected, T found, String what) {
        if (!expected.equals(found)) {
            throw new AssertionError(what + ": expected " + expected + ", found " + found);
        }
    }

    /**
     * The engine a plugged-in adapter should report: {@code TEISTRO_ADAPTER_ENGINE},
     * which {@code cargo xtask check-adapter} sets from the adapter's own manifest.
     */
    private static String expectedEngine() {
        String engine = System.getenv("TEISTRO_ADAPTER_ENGINE");
        check(engine != null && !engine.isEmpty(), "set TEISTRO_ADAPTER_ENGINE to the engine the adapter reports");
        return engine;
    }

    private static TeistroException refusal(Runnable call) {
        try {
            call.run();
        } catch (TeistroException e) {
            return e;
        }
        throw new AssertionError("the call was not refused");
    }

    private static IllegalArgumentException refused(java.util.function.Supplier<ChartOptions> options, Context sky,
            Observer place) {
        try {
            sky.chart().found(2_460_000.0, place, 0, options.get());
        } catch (IllegalArgumentException e) {
            return e;
        }
        throw new AssertionError("the options were not refused");
    }

    /** A straight-line Sun and Moon, counting its calls, throwing {@code fails} when it is set. */
    private static class Line extends EphemerisProvider {
        private final RuntimeException fails;
        private final List<Body> bodies;
        int calls;

        Line(RuntimeException fails) {
            this(fails, List.of(Body.SUN, Body.MOON));
        }

        Line(RuntimeException fails, List<Body> bodies) {
            this.fails = fails;
            this.bodies = bodies;
        }

        @Override
        public String name() {
            return "line";
        }

        @Override
        public List<Body> bodies() {
            return bodies;
        }

        @Override
        public java.util.Optional<PositionAnswer> positions(PositionQuery query) {
            calls += 1;
            if (fails != null) {
                throw fails;
            }
            double[] lon = new double[query.cellCount()];
            for (int cell = 0; cell < lon.length; cell += 1) {
                lon[cell] = (280.46 + 0.9856 * (query.jds()[cell / query.bodies().size()] - 2_451_545.0)) % 360.0;
            }
            double[] zeros = new double[lon.length];
            double[] ones = new double[lon.length];
            java.util.Arrays.fill(ones, 1.0);
            return java.util.Optional.of(PositionAnswer.of(lon, zeros, ones));
        }
    }

    private static IllegalArgumentException refusedProvider(java.util.function.Supplier<EphemerisProvider> provider) {
        try {
            Teistro.open().context(ContextOptions.builder().provider(provider.get()).build()).close();
        } catch (IllegalArgumentException e) {
            return e;
        }
        throw new AssertionError("the provider was not refused");
    }

    private static Context context(Teistro teistro) {
        return teistro.context(ContextOptions.builder().profile("nepali-drik").testProvider(true).build());
    }

    /**
     * Runs every test.
     *
     * @param args unused
     */
    public static void main(String[] args) {
        Map<String, Test> tests = new java.util.LinkedHashMap<>();
        Teistro teistro = Teistro.open();

        tests.put("the library is the build these declarations describe", () -> {
            same(Native.GENERATED_ABI_VERSION, teistro.abiVersion(), "abi");
            same(Native.GENERATED_SDK_VERSION, teistro.sdkVersion(), "sdk");
            same(Native.GENERATED_SDK_VERSION, teistro.buildInfo().get("sdk"), "build info");
            check(!teistro.defaultProfile().isEmpty(), "a default profile");
        });

        tests.put("every layout FFM built is the size the description computes", () -> {
            for (Map.Entry<String, StructLayout> entry : Native.LAYOUTS.entrySet()) {
                same(Native.SIZES.get(entry.getKey()), entry.getValue().byteSize(), entry.getKey());
            }
            same(Native.SIZES.size(), Native.LAYOUTS.size(), "one size per layout");
        });

        tests.put("a context answers its profile, settings and hash", () -> {
            try (Context sky = context(teistro)) {
                same("nepali-drik", sky.profile(), "profile");
                check(sky.settingsJson().startsWith("{"), "settings are a JSON object");
                Json.object(sky.settingsJson());
                same(64, sky.settingsHash().length(), "a SHA-256 in hexadecimal");
                same(sky.settingsHash(), sky.settingsHash(), "the hash is stable");
            }
        });

        tests.put("coverage is the range as data (SR-136)", () -> {
            try (Context ctx = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build());
                    Context bare = teistro.context(ContextOptions.builder().profile("nepali-committee").build())) {
                check(bare.coverage().ephemeris() == null, "no ephemeris, no span");
                Coverage coverage = ctx.coverage();
                check(coverage.ephemeris().first().equals(java.time.LocalDate.of(1800, 1, 1)),
                        "the first date answered is 1800-01-01: " + coverage);
                check(coverage.ephemeris().last().equals(java.time.LocalDate.of(2399, 12, 31)),
                        "the last date answered is 2399-12-31: " + coverage);
                check(coverage.ephemeris().fromJd() < coverage.ephemeris().toJd(), "the span runs forward");
                check(coverage.bikramSambat().officialFirstYear() <= 2083, "VS 2083 is official");
                check(coverage.holidays().get(0).equals(new Coverage.Holidays("NEPAL_GAZETTE", List.of(2076, 2077, 2078, 2079, 2080, 2081, 2082, 2083))),
                        "the gazette's years: " + coverage.holidays());
            }
        });
        tests.put("a consumer profile is named, explained, locked and checked", () -> {
            // SR-109: a profile of the caller's own, named like a shipped one.
            String house = "{\"schema\":1,\"id\":\"house\",\"version\":2,\"extends\":\"nepali-drik\","
                    + "\"mark\":\"VERIFIED\",\"patch\":{\"frame\":{\"node\":\"TRUE\"}},"
                    + "\"citations\":{\"frame.node\":{\"text\":\"our editors\",\"reference\":\"style guide\"}},"
                    + "\"locks\":[\"frame.node\"]}";
            try (Context ours = teistro.context(ContextOptions.builder().profile("house")
                    .profilesJson("[" + house + "]").testProvider(true).build())) {
                same("house", ours.profile(), "named like a shipped one");
                SettingsExplained.Knob node = ours.explainSettings(List.of("frame.node")).knobs().get(0);
                same(List.of("CONSUMER", "house"), List.of(node.layer(), node.profile()), "its layer");
                same("our editors", node.citation().text(), "its citation");
                TeistroException moved = refusal(() -> ours.withSettings(Map.of("frame", Map.of("node", "MEAN"))));
                same("settings.frame.node", moved.field(), "a lock holds a request's patch");
                ProfileChecked checked = ours.checkProfile("{\"schema\":1,\"id\":\"house.daily\",\"version\":2,"
                        + "\"extends\":\"house\",\"mark\":\"VERIFIED\"}");
                same(List.of("house.daily", 2), List.of(checked.id(), checked.version()), "the document checked");
                check(checked.hash().matches("[0-9a-f]{64}"), "its hash");
                TeistroException breaks = refusal(() -> ours.checkProfile("{\"schema\":1,\"id\":\"house.daily\","
                        + "\"version\":2,\"extends\":\"house\",\"mark\":\"VERIFIED\","
                        + "\"patch\":{\"frame\":{\"node\":\"MEAN\"}}}"));
                same("profile.patch.frame.node", breaks.field(), "a child moving a lock");
            }
        });
        tests.put("explainSettings names each knob's layer and source, and diffSettings where two part", () -> {
            // The context's own patch is its layer, a per-call patch the request's.
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .settingsJson("{\"frame\":{\"node\":\"TRUE\"}}").testProvider(true).build());
                    Context derived = sky.withSettings(Map.of("day", Map.of("ghati_reckoning", "PROPORTIONAL")))) {
                SettingsExplained explained = derived.explainSettings();
                java.util.function.Function<String, SettingsExplained.Knob> knob = name -> explained.knobs().stream()
                        .filter(one -> one.knob().equals(name)).findFirst().orElseThrow();
                same(derived.settingsHash(), explained.settingsHash(), "the settings explained");
                same(List.of("CONTEXT", "REQUEST", "PROFILE", "ROOT"),
                        List.of("frame.node", "day.ghati_reckoning", "frame.centre", "output.precision").stream()
                                .map(name -> knob.apply(name).layer()).toList(),
                        "each layer");
                check(knob.apply("frame.node").citation() == null, "a patch is the caller's choice");
                same("nepali-drik", knob.apply("frame.centre").profile(), "the profile that set it");
                same("SKY", knob.apply("frame.siddhanta").moves(), "what it moves");
                check(knob.apply("frame.node").effect().contains("Rahu"), "the note in the context's locale");
                // SR-117: where a settings screen shows it, its values named, its rules and its measured size.
                SettingsExplained.Knob node = knob.apply("frame.node");
                same(List.of("BASIC", "EXPERT"),
                        List.of(knob.apply("frame.zodiac").tier(), knob.apply("frame.precession").tier()), "the tiers");
                same("CLOSED", node.values().kind(), "a closed knob");
                same(List.of(new SettingsExplained.Choice("MEAN", "Mean node"),
                        new SettingsExplained.Choice("TRUE", "True node")), node.values().choices(), "its values named");
                check(knob.apply("frame.centre").incompatible().contains("siddhanta-topocentric"), "its rules");
                same(List.of("ARCMIN", "TRUE"), List.of(node.size().unit(), node.size().value()), "its size");
                check(node.size().largest() > node.size().typical(), "the largest over the typical");
                check(knob.apply("output.precision").size() == null, "no size where the note alone says it");
                check(sky.explainSettings().knobs().stream()
                                .allMatch(one -> one.citation() != null || one.layer().equals("CONTEXT")),
                        "a shipped profile cites every knob the caller did not set");
                same(List.of("frame.zodiac", "frame.ayanamsha"),
                        sky.explainSettings(List.of("day.sunrise", "frame")).knobs().stream().limit(2)
                                .map(SettingsExplained.Knob::knob).toList(),
                        "the document's order");
                TeistroException refused = refusal(() -> sky.explainSettings(List.of("frame.nod")));
                same("knobs[0]", refused.field(), "the knob refused");
            }
            try (Context committee = teistro.context(ContextOptions.builder().profile("nepali-committee").build());
                    Context drik = teistro.context(ContextOptions.builder().profile("nepali-drik").build())) {
                SettingsDiff diff = committee.diffSettings(drik);
                same("nepali-drik", diff.otherProfile(), "the other profile");
                same(List.of("frame.ayanamsha", "frame.centre", "frame.siddhanta", "panchanga.lagna_table"),
                        diff.knobs().stream().map(SettingsDiff.Knob::knob).toList(), "the knobs they part on");
                check(committee.diffSettings(committee).knobs().isEmpty(), "a context agrees with itself");
            }
        });

        tests.put("withSettings derives a context under a patch and leaves its parent as it was", () -> {
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            java.util.function.ToDoubleFunction<Context> moon = sdk -> sdk.chart()
                    .found(2_451_545.0, kathmandu, 20_700, ChartOptions.none()).grahas().stream()
                    .filter(g -> g.graha() == Graha.MOON).findFirst().orElseThrow().longitudeDeg();
            java.util.function.Function<Context, Object> zodiac =
                    sdk -> ((Map<?, ?>) Json.object(sdk.settingsJson()).get("frame")).get("zodiac");
            Context sky = context(teistro);
            String hash = sky.settingsHash();
            double sidereal = moon.applyAsDouble(sky);
            Context tropical = sky.withSettings(Map.of("frame", Map.of("zodiac", "TROPICAL")), "hi-Deva-IN");
            same("TROPICAL", zodiac.apply(tropical), "the patch");
            same("nepali-drik", tropical.profile(), "the parent's profile id is kept");
            same("hi-Deva-IN", tropical.intl().locale(), "the locale named");
            check(Math.abs(moon.applyAsDouble(tropical) - sidereal) > 20, "a tropical Moon");
            try (Context built = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .settingsJson("{\"frame\":{\"zodiac\":\"TROPICAL\"}}").testProvider(true).build())) {
                same(built.settingsHash(), tropical.settingsHash(), "a built context's settings");
            }
            try (Context mean = tropical.withSettings(Map.of("frame", Map.of("node", "MEAN")))) {
                same("TROPICAL", zodiac.apply(mean), "laid over the derived settings");
            }
            same("SIDEREAL", zodiac.apply(sky), "the parent is unchanged");
            same(hash, sky.settingsHash(), "its hash");
            same("en-Latn", sky.intl().locale(), "its locale");
            same(sidereal, moon.applyAsDouble(sky), "its answer");
            TeistroException refused = refusal(() -> sky.withSettings(Map.of("frame", Map.of("nod", "MEAN"))).close());
            same("settings.frame.nod", refused.field(), "the knob refused");
            // Either may be closed first.
            sky.close();
            same("TROPICAL", zodiac.apply(tropical), "a derived context outlives its parent");
            tropical.close();
        });

        tests.put("a varga scheme the settings choose places the chart, and a broken row is refused by its field", () -> {
            // Kashinatha's hora (Narasimha Rao 2003; `03-design/varga-schemes.md`):
            // each sign's two halves, as sign indices.
            int[][] kashinatha = {{7, 0}, {1, 6}, {5, 2}, {3, 4}, {4, 3}, {2, 5}, {6, 1}, {0, 7}, {11, 8}, {9, 10},
                {10, 9}, {8, 11}};
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = context(teistro);
                    Context hora = sky.withSettings(Map.of("vargas", Map.of("schemes",
                            Map.of("D2", Map.of("kind", "NAMED", "which", "KASHINATHA")))))) {
                VargaChart d2 = hora.chart()
                        .found(2_451_545.0, kathmandu, 20_700, ChartOptions.builder().vargas(Varga.D2).build())
                        .vargas().get(0);
                same(Varga.D2, d2.varga(), "the chart asked");
                for (PlacedInVarga placed : d2.grahas()) {
                    VargaPlacement at = placed.at();
                    same(Rashi.values()[kashinatha[at.rashi().ordinal()][at.part()]], at.sign(), placed.graha().name());
                }
                Map<String, Object> broken = Map.of("kind", "CUSTOM", "classifier", "ALL", "groups",
                        List.of(Map.of("spans", Map.of("spans", "EQUAL"), "map",
                                Map.of("map", "LISTED", "signs", List.of(0)))));
                TeistroException refused = refusal(
                        () -> sky.withSettings(Map.of("vargas", Map.of("schemes", Map.of("D9", broken)))).close());
                check(refused.getMessage().contains("vargas.schemes.D9.groups[0].map.signs"), refused.getMessage());
            }
        });

        tests.put("a context derived over a provider written in Java outlives its parent", () -> {
            Line line = new Line(null);
            Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik").provider(line).build());
            Context derived = sky.withSettings(Map.of("frame", Map.of("node", "MEAN")));
            sky.close();
            try {
                derived.positions(new double[] {2_451_545.0}, List.of(Body.SUN));
                same(1, line.calls, "the parent's provider answers it");
                check(derived.provider().orElseThrow() == line, "and is named");
            } finally {
                derived.close();
            }
        });

        tests.put("a key and its id read back", () -> {
            try (Context sky = context(teistro)) {
                long sun = sky.keys().id("graha.SUN");
                same((long) Kind.GRAHA.id(), sun >>> 16, "the kind is the high half");
                same((long) Graha.SUN.id(), sun & 0xFFFF, "the member is the low half");
                same("graha.SUN", sky.keys().name(sun), "the name");
                same(Graha.SUN, Graha.of(Graha.SUN.id()), "of");
                same(Graha.UNKNOWN, Graha.of(0xFFFE), "an unknown id from a newer library");
                same(Graha.SUN, Graha.byKey("graha.SUN").orElseThrow(), "byKey, full");
                same("graha.SUN", Graha.SUN.fullKey(), "fullKey");
            }
        });

        tests.put("a refusal carries its status, its field and its hint", () -> {
            try (Context sky = context(teistro)) {
                TeistroException typo = refusal(() -> sky.keys().id("graha.SUNN"));
                same(Status.UNSUPPORTED, typo.status(), "status");
                same("UNKNOWN_KEY", typo.detail(), "detail");
                check(typo.hint().contains("SUN"), "the hint names the near key: " + typo.hint());
                // The second refusal carries the second record, not the first.
                TeistroException other = refusal(() -> sky.keys().id("rashi.ARIESS"));
                check(other.hint().contains("ARIES"), "the second record: " + other.hint());
            }
        });

        tests.put("a short tag finds the locale it means, and says which", () -> {
            try (Context sky = context(teistro)) {
                same("sa-Deva", sky.intl().lookupLocale("sa"), "a lookup");
                same("en-Latn", sky.intl().locale(), "a lookup changes nothing");
                same("hi-Deva-IN", sky.intl().setLocale("hi"), "the locale chosen");
                refusal(() -> sky.intl().lookupLocale("hi-Latn"));
                refusal(() -> sky.intl().setLocale("de"));
                same("hi-Deva-IN", sky.intl().locale(), "a refused tag leaves the locale");
            }
        });

        tests.put("a tithi says its number in the month", () -> {
            same(1, AlmanacDay.tithiMonthNumber(Tithi.SHUKLA_PRATIPADA), "the first");
            same(15, AlmanacDay.tithiMonthNumber(Tithi.PURNIMA), "the full moon");
            same(16, AlmanacDay.tithiMonthNumber(Tithi.KRISHNA_PRATIPADA), "the dark half's first");
            same(30, AlmanacDay.tithiMonthNumber(Tithi.AMAVASYA), "the last");
        });

        tests.put("the moon rises by its own convention and the horizon model dips both", () -> {
            // SR-102 and SR-113: the Moon rises by `day.moonrise`, the almanacs' upper
            // limb with refraction, not by the day's sunrise; the dip of `day.horizon`
            // lowers both bodies' horizons.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            CalendarDate fifth = new CalendarDate(Calendar.GREGORIAN, null, 2026, 0, 1, 5,
                    Resolution.DEFINED, 0, 0, null);
            // {sunrise, first moonrise}, read before the context is closed.
            java.util.function.Function<String, double[]> of = (settings) -> {
                // Over the built-in sky, whose Moon has her real distance.
                try (Context each = teistro.context(ContextOptions.builder().profile("nepali-drik")
                        .settingsJson(settings).ephemeris(Ephemeris.BUILTIN).build())) {
                    AlmanacDay day = each.almanac().of(fifth, fifth, kathmandu, 20_700).get(0);
                    double rise = day.moonEvents().stream().filter(MoonEventMoment::rise).findFirst()
                            .orElseThrow().instant();
                    return new double[] {day.day().sunrise(), rise};
                }
            };
            double[] own = of.apply("{}");
            double[] centre = of.apply("{\"day\":{\"moonrise\":{\"kind\":\"NAMED\",\"which\":\"CENTRE_REFRACTION\"}}}");
            same(own[0], centre[0], "the day keeps its sunrise");
            double later = (centre[1] - own[1]) * 86_400.0;
            check(later > 55.0 && later < 110.0, later + " s");
            double[] dipped = of.apply("{\"day\":{\"horizon\":{\"dip\":\"REFRACTED\"}}}");
            check(dipped[0] < own[0], "the dipped horizon is cleared sooner");
            check(dipped[1] < own[1], "and the Moon clears it sooner too");
            TeistroException refused = refusal(() -> of.apply(
                    "{\"day\":{\"moonrise\":{\"kind\":\"CUSTOM\",\"altitude_deg\":91}}}"));
            check(refused.field().endsWith("day.moonrise"), "the knob refused: " + refused.field());
        });

        tests.put("a day says the clock it was read on, and a digest keeps it", () -> {
            Observer newYork = new Observer(new Longitude(-74.006), new Latitude(40.7128), new Altitude(10));
            CalendarDate first = new CalendarDate(Calendar.GREGORIAN, null, 2026, 0, 10, 31,
                    Resolution.DEFINED, 0, 0, null);
            CalendarDate last = new CalendarDate(Calendar.GREGORIAN, null, 2026, 0, 11, 2,
                    Resolution.DEFINED, 0, 0, null);
            ZoneSpec zone = Civil.ianaZone("America/New_York");
            try (Context sky = context(teistro)) {
                same(List.of(-14_400, -18_000, -18_000),
                        sky.almanac().inZone(first, last, newYork, zone).stream()
                                .map(AlmanacDay::utcOffsetSeconds).toList(),
                        "each day's own offset");
                same(20_700, sky.almanac().of(first, first, newYork, 20_700).get(0).utcOffsetSeconds(),
                        "the stated offset");
                byte[] digest = sky.almanac().digest(com.teispace.teistro.request.DigestRequest.builder()
                        .first(new com.teispace.teistro.request.DayAsked(31, 10, 2026)).days(3)
                        .latitudeDeg(40.7128).longitudeDeg(-74.006)
                        .zone(new com.teispace.teistro.request.ZoneSpecIana("America/New_York")).build());
                same(-18_000, com.teispace.teistro.blob.Digest.decode(digest).clock().utcOffsetSeconds(2),
                        "the digest keeps each day's");
            }
        });

        tests.put("an older profile name answers as the profile it names", () -> {
            try (Context sky = context(teistro);
                    Context named = teistro.context(ContextOptions.builder().profile("nepali-default").
                            testProvider(true).build())) {
                same("nepali-drik", named.profile(), "the id, not the alias");
                same(sky.settingsHash(), named.settingsHash(), "the same settings");
            }
        });

        tests.put("a context the library refuses carries the record it wrote", () -> {
            TeistroException refused = refusal(() -> teistro.context(
                    ContextOptions.builder().profile("no-such-profile").build()).close());
            check(refused.status() != Status.OK, "refused");
            check(!refused.getMessage().isEmpty(), "with a message");
            check(refused.toString().startsWith("TeistroException ["), "and says so");
        });

        // The leak checks print their skip, since a run where the allocator
        // cannot be read proves nothing (BytesInUse).
        java.util.Optional<java.util.function.Supplier<BytesInUse.Counts>> inUse = BytesInUse.reader();
        tests.put("a cycle that frees nothing is a leak", () -> {
            if (inUse.isEmpty()) {
                System.out.println("skip  the allocator's bytes in use cannot be read faithfully here");
                return;
            }
            BytesInUse.refusesAKeptBlock(inUse.get());
        });
        tests.put("a context closed or dropped gives back its native memory", () -> {
            if (inUse.isEmpty()) {
                System.out.println("skip  the allocator's bytes in use cannot be read faithfully here");
                return;
            }
            BytesInUse.givesBack(inUse.get(), () -> {
                try (Context sky = context(teistro)) {
                    check(!sky.profile().isEmpty(), "a profile");
                }
            });
            // Dropped unclosed: the cleaner frees it once it is collected.
            BytesInUse.givesBack(inUse.get(), () -> check(!context(teistro).profile().isEmpty(), "a profile"));
        });

        // A custom ayanamsha a settings document names (SR-112): Spica held at
        // 180° founds the chart where True Chitra does, and the chart says the
        // zodiac is the settings' own; a value carried by a named precession
        // is accepted too.
        tests.put("a custom ayanamsha held by a star is the catalogued member it restates", () -> {
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = context(teistro)) {
                // The offset, and whether the zodiac is the settings' own, read
                // while the derived context is open.
                java.util.function.Function<Map<String, Object>, double[]> at = ayanamsha -> {
                    try (Context custom = sky.withSettings(Map.of("frame", Map.of("ayanamsha", ayanamsha)))) {
                        Chart chart = custom.chart().found(2_451_545.0, kathmandu, 20_700, ChartOptions.none());
                        check(chart.ayanamsha().isEmpty() == chart.ayanamshaCustom(), "a member or the settings' own");
                        return new double[] {chart.ayanamshaOffsetDeg(), chart.ayanamshaCustom() ? 1 : 0};
                    }
                };
                double[] held = at.apply(Map.of("kind", "ANCHORED", "star", "SPICA", "longitude_deg", 180.0));
                double[] member = at.apply(Map.of("kind", "CATALOGUED", "id", "TRUE_CHITRA"));
                same(List.of(1.0, 0.0), List.of(held[1], member[1]), "the held star is the settings' own zodiac");
                check(Math.abs(held[0] - member[0]) < 1e-9, "True Chitra's offset");
                double[] precessed = at.apply(Map.of("kind", "PRECESSED", "epoch_jd_tt", 2_435_553.5,
                        "value_deg", 23.245560954594648, "basis", "MEAN", "precession", "IAU_2006"));
                double[] lahiri = at.apply(Map.of("kind", "CATALOGUED", "id", "LAHIRI"));
                same(1.0, precessed[1], "a precessed value is the settings' own");
                check(Math.abs(precessed[0] - lahiri[0]) * 3600 < 0.01, "Lahiri to 0.01 arcseconds");
            }
        });

        tests.put("charts and positions give back their answers", () -> {
            if (inUse.isEmpty()) {
                System.out.println("skip  the allocator's bytes in use cannot be read faithfully here");
                return;
            }
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik").locale("en-Latn")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                BytesInUse.givesBack(inUse.get(), () -> {
                    sky.chart().found(2_451_545.0, kathmandu, 20_700, ChartOptions.builder().build());
                    sky.positions(new double[] {2_451_545.0, 2_451_546.0}, List.of(Body.SUN, Body.MOON));
                });
            }
        });

        tests.put("an almanac carries each day's band from Delta T when asked", () -> {
            // SR-104: a limb's end takes on Delta T's whole uncertainty, a
            // sunrise a 365th of it; far beyond the IERS table the band is
            // Huber's walk.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = context(teistro)) {
                java.util.function.BiFunction<Integer, Boolean, AlmanacDay> on = (year, asked) -> {
                    CalendarDate day = Civil.date(Calendar.GREGORIAN, year, 6, 1);
                    return sky.almanac().of(day, day, kathmandu, 20_700, null, null, false, false, false, false,
                            false, false, 0, false, false, asked).get(0);
                };
                check(on.apply(2025, false).uncertainty().isEmpty(), "not asked for");
                TimesUncertainty now = on.apply(2025, true).uncertainty().orElseThrow();
                same(DeltaTBand.MEASURED, now.band(), "measured in 2025");
                check(Math.abs(now.deltaTSeconds() - 69.2) < 0.2, "Delta T " + now.deltaTSeconds());
                check(now.limbsSeconds().orElseThrow() < 0.01, "milliseconds");
                TimesUncertainty far = on.apply(2100, true).uncertainty().orElseThrow();
                same(DeltaTBand.HUBER_2000, far.band(), "extrapolated in 2100");
                double limbs = far.limbsSeconds().orElseThrow();
                check(limbs > 20.0, "half a minute: " + limbs);
                check(far.sunriseSeconds().orElseThrow() < limbs / 300, "a 365th for the sunrise");
                check(far.moonriseSeconds().orElseThrow() > far.sunriseSeconds().orElseThrow(), "the Moon moves faster");
            }
        });

        tests.put("a muhurta search, a match and a sade sati are refused naming their field", () -> {
            // The parity runner holds their answers to the other bindings';
            // these hold their refusals, each named under its section.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = context(teistro)) {
                CalendarDate first = Civil.date(Calendar.GREGORIAN, 2024, 11, 25);
                CalendarDate last = Civil.date(Calendar.GREGORIAN, 2024, 11, 27);
                DaySkies daySkies = sky.almanac().of(first, first, kathmandu, 20_700, null, null, false, false, false,
                        false, false, true, 60).sky().orElseThrow();
                DaySky today = daySkies.value().get(0);
                same(60, today.stepMinutes(), "the step asked");
                same("CROSSES", today.sun().state(), "a temperate Sun crosses");
                same(1L, today.sun().track().stream().filter(point -> point.kind().equals("TRANSIT")).count(), "a noon");
                check(today.moon().track().stream().allMatch(point -> point.moon().isPresent()), "her shape");
                check(today.sun().track().stream().allMatch(point -> point.moon().isEmpty()), "no shape on the Sun");

                TeistroException muhurta = refusal(() -> sky.almanac().of(first, last, kathmandu, 20_700,
                        MuhurtaRequest.of(Map.of("rules", "RAMAN_MARRIAGE", "most", 0)), null, false, false, false));
                check("muhurta.most".equals(muhurta.field()), "muhurta: " + muhurta.field());
                // A key the SDK does not read is refused by the request type
                // itself, before anything crosses, naming the field.
                try {
                    MatchingRequest.of(Map.of("partnerRole", "AUNT",
                            "partner", Map.of("instant", 2_451_545.25, "utcOffsetSeconds", 36_000,
                                    "place", Map.of("latitude", -33.87, "longitude", 151.21, "altitude", 0.0))));
                    throw new AssertionError("an unknown partner role was not refused");
                } catch (IllegalArgumentException e) {
                    check(e.getMessage().contains("MatchingRequest.partnerRole"), "matching: " + e.getMessage());
                }
                TeistroException sadeSati = refusal(() -> sky.chart().found(2_451_545.0, kathmandu, 20_700,
                        ChartOptions.builder().sadeSati(SadeSatiRequest.of(Map.of("from", 2_460_676.5, "to", 2_464_329.0,
                                "spells", List.of(13)))).build()));
                check(sadeSati.field() != null && sadeSati.field().startsWith("sadeSati"), "sade sati: " + sadeSati.field());
            }
        });

        tests.put("a name is transliterated, and a script the library lacks is refused", () -> {
            try (Context sky = context(teistro)) {
                same("sūrya", sky.intl().transliterate("सूर्य", "deva", "iast"), "Devanagari into IAST");
                TeistroException unknown = refusal(() -> sky.intl().transliterate("सूर्य", "deva", "klingon"));
                check(unknown.status() != Status.OK && unknown.field() != null, "named: " + unknown.field());
            }
        });

        tests.put("a number and an amount are written in words by CLDR's rules", () -> {
            try (Context sky = context(teistro)) {
                InWords words = sky.intl().inWords(com.teispace.teistro.request.InWordsRequest.builder()
                        .amount(com.teispace.teistro.request.WordsAmount.builder().currency("NPR")
                                .value(new com.teispace.teistro.request.WordsAmountValueMinor(123_456)).only(true).build())
                        .locale("ne-Deva-NP").build());
                same("एक हजार दुई सय चौँतिस रुपैयाँ र छपन्न पैसा मात्र", words.text(), "the legal amount");
                same("१,२३४.५६", words.figure(), "the figures");
                check(words.amount() != null && words.amount().major() == 1234 && words.amount().minor() == 56,
                        "the parts: " + words.amount());
                InWords lakh = sky.intl().inWords(com.teispace.teistro.request.InWordsRequest.builder()
                        .number(150_000L).locale("en-Latn")
                        .grouping(com.teispace.teistro.request.WordsGrouping.INDIAN).build());
                same("one lakh fifty thousand", lakh.text(), "a lakh");
                check(!lakh.isDraft(), "CLDR's words are final");
                InWords sanskrit = sky.intl().inWords(com.teispace.teistro.request.InWordsRequest.builder()
                        .number(1892L).locale("sa-Deva").build());
                same("द्वानवत्यधिकाष्टशताधिकसहस्रम्", sanskrit.text(), "Kale §161's 1892");
                same("teistro/sa/spellout-cardinal", sanskrit.rules(), "the drafted rules");
                check(!sanskrit.isDraft(), "Sanskrit's words are final");
                TeistroException international = refusal(() -> sky.intl().inWords(
                        com.teispace.teistro.request.InWordsRequest.builder().number(1L).locale("sa-Deva")
                                .grouping(com.teispace.teistro.request.WordsGrouping.INTERNATIONAL).build()));
                same("inWords.grouping", international.field(), "Sanskrit counts in lakhs alone");
                CivilText dawn = sky.intl().time(com.teispace.teistro.request.TimeTextRequest.builder()
                        .at(com.teispace.teistro.request.ClockTime.builder().hour(6).minute(5).build())
                        .hour12(true).locale("hi-Deva-IN").build());
                same("सुबह ६:०५", dawn.text(), "the locale's clock");
                same("DAY_PERIOD", dawn.parts().get(0).kind(), "the day's part is typed");
                check(!dawn.isDraft(), "Hindi's calendar text is final");
                Lexicon months = sky.intl().lexicon(com.teispace.teistro.request.LexiconRequest.builder()
                        .locale("ne").kinds(java.util.List.of("masa")).build());
                same("ne-Deva-NP", months.locale(), "a short tag means the loaded one");
                same("चैत्र", months.entries().get(0).forms().get(0).text(), "the month's name");
                Lookup found = sky.intl().lookup(com.teispace.teistro.request.LookupRequest.builder()
                        .text("आज एकादशी हो").kinds(java.util.List.of("tithi")).build());
                same(2, found.matches().get(0).candidates().size(), "both fortnights' Ekadashi");
                same(3, found.matches().get(0).start(), "counted in code points");
                Lookup named = sky.intl().lookup(com.teispace.teistro.request.LookupRequest.builder()
                        .text("बृहस्पति, गुरु").locale("ne").kinds(java.util.List.of("graha")).build());
                same("also", named.matches().get(0).candidates().get(0).via().get(0).form(), "another name it goes by");
                check(!named.matches().get(0).candidates().get(0).via().get(0).everyday(), "and only its name");
                check(named.matches().get(1).candidates().get(0).via().get(0).everyday(), "a teacher too");
                FoundDates dated = sky.intl().dates(com.teispace.teistro.request.DatesRequest.builder()
                        .text("आज २०८२ कात्तिक १५ गते हो").build());
                FoundDates.Reading reading = dated.dates().get(0).readings().get(0);
                same("calendar.BIKRAM_SAMBAT", reading.date().calendar(), "a Bikram Sambat day");
                same(15, reading.date().day(), "its day");
                same(1, reading.gregorian().day(), "the Gregorian day it is");
                same(3, dated.dates().get(0).start(), "counted in code points");
            }
            try (Context sankalpa = teistro.context(ContextOptions.builder().profile("nepali-drik").testProvider(true).build())) {
                ClaimsAnswer checked = sankalpa.verify().claims(com.teispace.teistro.request.ClaimsRequest.builder()
                        .text("आज एकादशी हो। The Sun is in Capricorn. Is the Moon in Rohini?").at(2461055.59375).latitudeDeg(27.7172).longitudeDeg(85.324)
                        .altitudeM(1400.0).utcOffsetSeconds(20700).build());
                same("graha.SUN", checked.claims().get(1).graha(), "the Sun is the subject");
                check(!checked.claims().get(1).verdict().equals("UNREAD"), "the Sun's sign is judged");
                same("QUESTION", checked.claims().get(2).reason(), "a question is not judged");
            }
            try (Context issuing = teistro.context(ContextOptions.builder().profile("nepali-drik").testProvider(true).build())) {
                Issued issued = issuing.verify().issue(new com.teispace.teistro.request.IssueRequest("calendar.convert",
                        Map.of("date", Map.of("year", 2026, "month", 10, "day", 10), "into", "calendar.BIKRAM_SAMBAT")));
                check(issued.receipt().contains("\"format\":\"teistro.receipt/1\""), "a receipt");
                ReceiptCheck held = issuing.verify().receipt(issued.receipt());
                same("HELD", held.verdict(), "held: " + held.reason());
                check(held.moved().isEmpty() && held.broken().isEmpty(), "nothing moved");
                ReceiptCheck broken = issuing.verify().receipt(issued.receipt().replace("\"locale\":\"", "\"locale\":\"x"));
                same("BROKEN", broken.verdict(), "an edit is caught");
                TeistroException none = refusal(() -> issuing.verify().issue(
                        new com.teispace.teistro.request.IssueRequest("almanac.nothing", Map.of())));
                same("issue.record", none.field(), "a record this build lacks");
            }
            try (Context bare = teistro.context(ContextOptions.builder().profile("nepali-drik").testProvider(true).build());
                    Context placed = teistro.context(ContextOptions.builder().profile("nepali-drik").testProvider(true).build())) {
                // The SDK's test table, the same the Rust suite loads.
                String table = java.nio.file.Files.readString(java.nio.file.Path.of("crates/sdk/tests/geo-table.json"));
                com.teispace.teistro.request.PlaceRequest kathmandu =
                        com.teispace.teistro.request.PlaceRequest.of(Json.read("{\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324}"));
                TeistroException unprovided = refusal(() -> bare.geo().resolve(kathmandu));
                same(Status.CAPABILITY, unprovided.status(), "no provider unless one is given");
                same("geo", unprovided.field(), "named on geo");
                same("2026.11.0", placed.geo().load(table).dataVersion(), "the table's data version");
                com.teispace.teistro.request.ResolvedPlace place = placed.geo().resolve(kathmandu);
                same("Asia/Kathmandu", place.zone(), "the zone");
                same(1337.0, place.height().metres(), "the height");
                same("EGM2008", place.height().datum(), "its datum");
                same(30.0, place.height().resolutionM(), "its resolution");
                same("NP-P3", place.admin().get(1).code(), "the province's ISO 3166-2 code");
                same("2026.11.0", place.source().dataVersion(), "who answered, from which data");
                Issued issued = placed.verify().issue(new com.teispace.teistro.request.IssueRequest("chart.found",
                        Json.read("{\"instant\": 2461192.760417, \"state\": true, \"place\": " + Json.write(place) + "}")));
                check(issued.receipt().contains("\"zone\":\"Asia/Kathmandu\""), "the receipt keeps the zone");
                check(issued.receipt().contains("\"dataVersion\":\"2026.11.0\""), "and the data version");
                check(issued.receipt().contains("\"metres\":1337"), "and the height");
                ReceiptCheck replayed = bare.verify().receipt(issued.receipt());
                same("HELD", replayed.verdict(), "replayed without the provider: " + replayed.reason());
            }
            try (Context bare = teistro.context(ContextOptions.builder().profile("nepali-drik").testProvider(true).build());
                    Context placed = teistro.context(ContextOptions.builder().profile("nepali-drik").testProvider(true).build())) {
                // The place catalogue over the same table.
                String table = java.nio.file.Files.readString(java.nio.file.Path.of("crates/sdk/tests/geo-table.json"));
                TeistroException unprovided = refusal(() -> bare.geo().search(
                        com.teispace.teistro.request.PlaceSearch.of(Json.read("{\"query\": \"x\"}"))));
                same(Status.CAPABILITY, unprovided.status(), "no catalogue without a provider");
                placed.geo().load(table);
                List<?> found = placed.geo().search(
                        com.teispace.teistro.request.PlaceSearch.of(Json.read("{\"query\": \"काठमाडौं\", \"lang\": \"en\"}")));
                Map<?, ?> first = Reads.object(Reads.object(found.get(0)), "place");
                same("np-ktm", first.get("id"), "the same place in another script");
                same("Kathmandu, Bagmati, Nepal", first.get("label"), "labelled to its parents");
                Map<String, Object> nearby = placed.geo().reverse(com.teispace.teistro.request.PlaceReverse.of(Json.read(
                        "{\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"limit\": 1, \"lang\": \"ne\"}")));
                same("NP-P3", Reads.object(((List<?>) nearby.get("admin")).get(1)).get("code"), "the province holding it");
                Map<String, Object> names = placed.geo().names(com.teispace.teistro.request.PlaceNamesRequest.of(
                        Json.read("{\"id\": \"np-ktm\", \"langs\": [\"ne\", \"sa\"]}")));
                same("काठमाडौं", Reads.object(Reads.object(((List<?>) names.get("best")).get(0)).get("name")).get("text"),
                        "its Nepali name");
                Map<String, Object> read = placed.geo().place(com.teispace.teistro.request.PlaceLookup.of(
                        Json.read("{\"id\": \"np-ktm\", \"lang\": \"ne\"}")));
                same("काठमाडौं", Reads.object(read.get("place")).get("name"), "a place read back by its id");
                same(false, read.get("moved"), "an id not retired");
                List<?> listed = placed.geo().list(
                        com.teispace.teistro.request.PlaceListing.of(Json.read("{\"within\": \"NP-P3\"}")));
                same(2, listed.size(), "the province's places");
                same("MODELLED", Reads.object(Reads.object(listed.get(1)).get("population")).get("kind"), "counted or modelled");
                TeistroException empty = refusal(() -> placed.geo().search(
                        com.teispace.teistro.request.PlaceSearch.of(Json.read("{\"query\": \"\"}"))));
                same("query", empty.field(), "an empty query is refused on its field");
            }
            try (Context modern = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build());
                    Context official = teistro.context(ContextOptions.builder().profile("nepali-committee")
                            .ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                String place = "\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, \"utcOffsetSeconds\": 20700";
                FinderAnswer elected = modern.almanac().elect(com.teispace.teistro.request.ElectRequest.of(Json.read(
                        "{\"first\": {\"year\": 2026, \"month\": 11, \"day\": 25}, \"last\": {\"year\": 2026, \"month\": 11, \"day\": 27}, "
                                + place + ", \"muhurta\": {\"rules\": \"RAMAN_MARRIAGE\", \"most\": 3}}")));
                List<?> windows = (List<?>) elected.value().get("windows");
                for (int k = 0; k < windows.size(); k++) {
                    same(k + 1, (int) Reads.number(Reads.object(windows.get(k)), "rank"), "ranked from 1");
                }
                com.teispace.teistro.request.ObservanceRequest asked = com.teispace.teistro.request.ObservanceRequest.of(Json.read(
                        "{\"first\": {\"year\": 2025, \"month\": 10, \"day\": 25}, \"last\": {\"year\": 2025, \"month\": 11, \"day\": 10}, "
                                + place + ", \"traditions\": ["
                                + "{\"name\": \"modern\", \"festivals\": {\"rules\": \"DHARMASINDHU\"}, \"rule\": \"EKADASHI_SMARTA\"}, "
                                + "{\"name\": \"official\", \"festivals\": {\"rules\": \"DHARMASINDHU\"}, \"rule\": \"EKADASHI_SMARTA\", \"reckoning\": \"OTHER\"}]}"));
                FinderAnswer found = modern.almanac().observance(asked, official);
                List<?> traditions = (List<?>) found.value().get("traditions");
                same("OTHER", Reads.string(Reads.object(traditions.get(1)), "reckoning"), "the second under the other sky");
                check(!((List<?>) found.value().get("occurrences")).isEmpty(), "an Ekadashi in the range");
                same("observance.traditions[1].reckoning", refusal(() -> modern.almanac().observance(asked, null)).field(),
                        "an OTHER tradition needs another context");
                FinderAnswer digest = modern.almanac().people(com.teispace.teistro.request.PeopleRequest.of(Json.read(
                        "{\"day\": {\"year\": 2026, \"month\": 11, \"day\": 1}, " + place
                                + ", \"people\": [{\"name\": \"Asha\", \"instant\": 2447000.25, " + place + "}]}")));
                Map<?, ?> asha = Reads.object(((List<?>) digest.value().get("people")).get(0));
                same("Asha", Reads.string(asha, "name"), "the person named");
                same(3, Reads.array(asha, "dasha").size(), "three levels of dasha");
                same(9, Reads.array(asha, "transits").size(), "every graha's transit");
            }
        });

        tests.put("a pack lays its record over the one standing, and a damaged one is refused whole", () -> {
            String dir = System.getenv("TEISTRO_FIXTURES");
            check(dir != null, "TEISTRO_FIXTURES names the files `cargo xtask check-java` writes");
            byte[] pack;
            try {
                pack = java.nio.file.Files.readAllBytes(java.nio.file.Path.of(dir, "overlay.tpack"));
            } catch (java.io.IOException e) {
                throw new AssertionError("the overlay pack", e);
            }
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik").locale("en-Latn")
                    .testProvider(true).build())) {
                String name = sky.intl().entity("graha.SUN").name();
                byte[] damaged = pack.clone();
                damaged[damaged.length / 2] ^= 1;
                TeistroException refused = refusal(() -> sky.intl().loadPack(damaged));
                same(Status.PACK, refused.status(), "a damaged pack's status");
                same("bytes", refused.field(), "a damaged pack's field");
                IntlLoaded loaded = sky.intl().loadPack(pack);
                same(1L, loaded.entries(), "one record");
                same(0L, loaded.replaced(), "nothing thrown away");
                same(1L, loaded.merged(), "the record kept what the pack lacked");
                same("en-Latn", loaded.locale(), "the pack's locale");
                same(64, loaded.sha256().length(), "a SHA-256 in hex");
                same(name, sky.intl().entity("graha.SUN").name(), "the name the pack did not carry stands");
            }
        });

        tests.put("a closed context refuses, and closing twice does nothing", () -> {
            Context sky = context(teistro);
            sky.close();
            sky.close();
            try {
                sky.profile();
                throw new AssertionError("a closed context answered");
            } catch (IllegalStateException expected) {
                check(expected.getMessage().contains("closed"), "says why");
            }
        });

        tests.put("a date converts between calendars and back to the same fixed day", () -> {
            try (Context sky = context(teistro)) {
                CalendarArea calendar = sky.calendar();
                CalendarDate first = calendar.dateOf(Calendar.GREGORIAN, 1);
                same(1, first.year(), "fixed day 1 is the year 1");
                same(1, first.month(), "in January");
                same(1, first.day(), "on its first");
                same(1, calendar.weekdayOf(first), "a Monday");
                CalendarDate today = new CalendarDate(Calendar.GREGORIAN, null, 2026, 0, 10, 8,
                        Resolution.DEFINED, 0, 0, null);
                long fixed = calendar.fixedOf(today);
                CalendarDate bs = calendar.convert(today, Calendar.BIKRAM_SAMBAT);
                same(Calendar.BIKRAM_SAMBAT, bs.calendar(), "the calendar asked for");
                same(2083, bs.year(), "Bikram Sambat runs 56 or 57 years ahead");
                same(fixed, calendar.fixedOf(bs), "the same day");
                same(today.day(), calendar.convert(bs, Calendar.GREGORIAN).day(), "and back");
                CalendarDate independence = new CalendarDate(Calendar.GREGORIAN, null, 1947, 0, 8, 15,
                        Resolution.DEFINED, 0, 0, null);
                CalendarDate saka = calendar.convert(independence, Calendar.INDIAN_NATIONAL);
                same(1869, saka.year(), "Shravana 24, 1869 (Saka)");
                same(5, saka.month(), "Shravana");
                same(24, saka.day(), "the 24th");
                CalendarDate ekusheyDay = new CalendarDate(Calendar.GREGORIAN, null, 2025, 0, 2, 21,
                        Resolution.DEFINED, 0, 0, null);
                CalendarDate ekushey = calendar.convert(ekusheyDay, Calendar.BANGLADESHI);
                same(1431, ekushey.year(), "8 Falgun 1431 (Bangabda)");
                same(11, ekushey.month(), "Falgun");
                same(8, ekushey.day(), "the 8th");
                CalendarDate chingamDay = new CalendarDate(Calendar.GREGORIAN, null, 2025, 0, 8, 17,
                        Resolution.DEFINED, 0, 0, null);
                CalendarDate chingam = calendar.convert(chingamDay, Calendar.MALAYALAM_SOLAR);
                same(1201, chingam.year(), "1 Chingam 1201 (Kollam)");
                same(1, chingam.month(), "Chingam");
                same(1, chingam.day(), "the 1st");
                CalendarDate march = new CalendarDate(Calendar.GREGORIAN, null, 2025, 0, 3, 1,
                        Resolution.DEFINED, 0, 0, null);
                CalendarDate ramadan = calendar.convert(march, Calendar.HIJRI_TABULAR);
                same(1446, ramadan.year(), "1 Ramadan 1446 AH");
                same(9, ramadan.month(), "Ramadan");
                same(1, ramadan.day(), "its first day");
                CalendarDate sixth = new CalendarDate(Calendar.GREGORIAN, null, 2000, 0, 2, 6,
                        Resolution.DEFINED, 0, 0, null);
                CalendarDate losar = calendar.convert(sixth, Calendar.TIBETAN_PHUGPA);
                same(2000, losar.year(), "the Tibetan year 2000");
                same(1, losar.day(), "began on day 1");
                same(Leap.MONTH, losar.leap(), "of a leap month 1");
                same(6, calendar.convert(losar, Calendar.GREGORIAN).day(), "and back");
                check(calendar.isLeap(Calendar.GREGORIAN, 2024), "2024 is a leap year");
                check(!calendar.isLeap(Calendar.GREGORIAN, 2100), "2100 is not");
                same(28, calendar.monthLength(Calendar.GREGORIAN, 2026, 2), "February 2026");
                // Bikram Sambat arithmetic (calendar-bikram-sambat.md §11): a 32nd a
                // month on under each rule, and an age counted from a 32nd.
                CalendarDate jestha = Civil.date(Calendar.BIKRAM_SAMBAT, 2081, 2, 32);
                same(31, calendar.monthLength(Calendar.BIKRAM_SAMBAT, 2081, 3), "a 31-day Ashadh");
                CalendarDate constrained = calendar.add(jestha, 0, 1, 0, Overflow.CONSTRAIN);
                same(List.of(3, 31), List.of(constrained.month(), constrained.day()), "its last day");
                CalendarDate carried = calendar.add(jestha, 0, 1, 0, Overflow.CARRY);
                same(List.of(4, 1), List.of(carried.month(), carried.day()), "the next month's first");
                same("day", refusal(() -> calendar.add(jestha, 0, 1, 0, Overflow.REJECT)).field(), "refused");
                DateSpan age = calendar.between(Civil.date(Calendar.BIKRAM_SAMBAT, 2050, 2, 32),
                        Civil.date(Calendar.BIKRAM_SAMBAT, 2082, 2, 31), Overflow.CONSTRAIN);
                same(List.of(32, 0, 0), List.of(age.years(), age.months(), age.days()), "32 years old");
                DateSpan back = calendar.between(Civil.date(Calendar.BIKRAM_SAMBAT, 2081, 7, 10),
                        Civil.date(Calendar.BIKRAM_SAMBAT, 2050, 1, 15), Overflow.CONSTRAIN);
                same(List.of(-31, -5, -26), List.of(back.years(), back.months(), back.days()), "backwards");
                // The Kirat Yele Sambat (SR-96): 15 January 2026 was Magh 1,
                // 2082 BS, the first day of Kirati Sambat 5086 (Kantipur); the
                // day before closed 5085; calendars.kirat_yele chooses Regmi's
                // epoch from Yalambar; an era the Bikram Sambat cannot give is
                // refused by its field.
                CalendarDate magh = calendar.convert(Civil.date(Calendar.GREGORIAN, 2026, 1, 15), Calendar.BIKRAM_SAMBAT);
                same(List.of(2082, 10, 1), List.of(magh.year(), magh.month(), magh.day()), "Magh 1, 2082");
                CalendarDate yele = calendar.inEra(magh, Era.KIRAT_YELE);
                same(Era.KIRAT_YELE, yele.era(), "the era asked");
                same(5086, yele.eraYear(), "Kirati Sambat 5086 began");
                same(List.of(2082, 10, 1), List.of(yele.year(), yele.month(), yele.day()), "the same day");
                CalendarDate eve = calendar.convert(Civil.date(Calendar.GREGORIAN, 2026, 1, 14), Calendar.BIKRAM_SAMBAT);
                same(5085, calendar.inEra(eve, Era.KIRAT_YELE).eraYear(), "the day before closed 5085");
                same(2082, calendar.inEra(magh, Era.VIKRAMA).eraYear(), "its own era");
                try (Context regmi = sky.withSettings(Map.of("calendars", Map.of("kirat_yele", "YALAMBAR")))) {
                    same(3805, regmi.calendar().inEra(magh, Era.KIRAT_YELE).eraYear(), "Regmi's epoch");
                }
                same("era", refusal(() -> calendar.inEra(magh, Era.HIJRI)).field(), "no Hijri year");
            }
        });

        // festivals.observer (festival-traditions.md, SR-116): the text's S8
        // row on Bhadrapada's bright 11th of 2023 at Delhi gives the Smarta
        // fast the 25th and the Vaishnava's the 26th; each observer keeps its
        // own by the setting alone, and an observer no tradition is refused by
        // its field.
        tests.put("the festivals observer keeps one tradition's ekadashi", () -> {
            Observer delhi = new Observer(new Longitude(77.209), new Latitude(28.6139), new Altitude(216));
            FestivalRequest dharmasindhu = FestivalRequest.of(Map.of("rules", "DHARMASINDHU"));
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                java.util.function.Function<Context, List<String>> fasts = (observed) -> {
                    List<String> kept = new ArrayList<>();
                    for (EkadashiFast fast : observed.almanac().festivals(Civil.date(Calendar.GREGORIAN, 2023, 9, 20),
                            Civil.date(Calendar.GREGORIAN, 2023, 9, 30), delhi, 19_800, dharmasindhu).ekadashis()) {
                        kept.add(fast.rule() + " " + fast.day().day());
                    }
                    return kept;
                };
                same(List.of("EKADASHI_VAISHNAVA 26", "EKADASHI_SMARTA 25", "EKADASHI_SMARTA_RENUNCIANT 26"),
                        fasts.apply(sky), "every observer's");
                try (Context smarta = sky.withSettings(Map.of("festivals", Map.of("observer", "SMARTA")))) {
                    same(List.of("EKADASHI_SMARTA 25"), fasts.apply(smarta), "the Smarta's");
                }
                try (Context vaishnava = sky.withSettings(Map.of("festivals", Map.of("observer", "VAISHNAVA")))) {
                    same(List.of("EKADASHI_VAISHNAVA 26"), fasts.apply(vaishnava), "the Vaishnava's");
                }
                same("settings.festivals.observer",
                        refusal(() -> sky.withSettings(Map.of("festivals", Map.of("observer", "SHAIVA")))).field(),
                        "no tradition");
            }
        });

        // A day in sentences (day-in-sentences.md): English and Nepali say
        // one day, and Hindi is refused on locale.
        tests.put("a day is said in sentences and Hindi is refused", () -> {
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            CalendarDate day = Civil.date(Calendar.GREGORIAN, 2026, 3, 18);
            try (Context committee = teistro.context(ContextOptions.builder().profile("nepali-committee")
                    .ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                DaySentences en = committee.almanac().sentences(day, kathmandu, 20_700, "en-Latn");
                same("The day is Wednesday.", en.sentences().get(0).text(), "the vara");
                same(false, en.draft(), "English is not a draft");
                DaySentences ne = committee.almanac().sentences(day, kathmandu, 20_700, "ne-Deva-NP");
                same("यो दिन बुधबार हो।", ne.sentences().get(0).text(), "the vara in Nepali");
                same(false, ne.draft(), "Nepali is final");
                DaySentences hi = committee.almanac().sentences(day, kathmandu, 20_700, "hi-Deva-IN");
                same("यह दिन बुधवार है।", hi.sentences().get(0).text(), "the vara in Hindi");
                same(false, hi.draft(), "Hindi is final");
                same("locale", refusal(() -> committee.almanac().sentences(day, kathmandu, 20_700, "xx-Latn"))
                        .field(), "a locale not loaded");
                same(en, committee.almanac().sentences(day, kathmandu, Civil.ianaZone("Asia/Kathmandu"), "en-Latn"),
                        "the day on Nepal's zone");
            }
        });

        // The next occurrence (next-occurrence.md): Maghe sankranti from
        // 1 January 2026 in the first window, Vijaya Dashami within the
        // default limit, and a search too short refused on limitDays.
        tests.put("the next sankranti and a pack's festival are found", () -> {
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context committee = teistro.context(ContextOptions.builder().profile("nepali-committee")
                    .ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                NextOccurrence sankranti = committee.almanac().next(2_461_042.0, kathmandu, 20_700, "SANKRANTI",
                        null, null, null, null);
                same(List.of("MAKARA_SANKRANTI"), sankranti.keys(), "Maghe sankranti");
                same(List.of(1, 15), List.of(sankranti.day().month(), sankranti.day().day()), "on 15 January");
                same(List.of(32, 400), List.of(sankranti.searchedDays(), sankranti.limitDays()), "the first window");
                same(1, sankranti.festivals().dated().size(), "one dated day");
                var panchanga = new com.teispace.teistro.request.FestivalRequest(
                        com.teispace.teistro.request.FestivalRules.NEPAL_PANCHANGA);
                NextOccurrence dashami = committee.almanac().next(2_461_042.0, kathmandu, 20_700, null,
                        "VIJAYA_DASHAMI", panchanga, null, null);
                same(List.of("VIJAYA_DASHAMI"), dashami.keys(), "Vijaya Dashami");
                same("VIJAYA_DASHAMI", dashami.festivals().observances().get(0).rule(), "its observance");
                same("limitDays", refusal(() -> committee.almanac().next(2_461_042.0, kathmandu, 20_700, null,
                        "VIJAYA_DASHAMI", panchanga, null, 20)).field(), "a search too short");
            }
        });

        // Holidays (nepal-gazette-holidays.md §7): BS 2083's Dashain as
        // its notice prints it, Asoj 31 to Kartik 6, and BS 2085's Tihar,
        // which no notice lists, parted by the leap Kartik.
        tests.put("a festival answer carries the holidays it was asked for", () -> {
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context committee = teistro.context(ContextOptions.builder().profile("nepali-committee")
                    .ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                java.util.function.BiFunction<Integer, String, KeptHoliday> held = (year, group) -> {
                    CalendarDate day = Civil.date(Calendar.BIKRAM_SAMBAT, year, 7, 1);
                    return committee.almanac().festivals(day, day, kathmandu, 20_700,
                            new com.teispace.teistro.request.FestivalRequest(null, null,
                                    com.teispace.teistro.request.HolidaySet.NEPAL_GAZETTE, null, null, null, null,
                                    com.teispace.teistro.request.FestivalRules.NEPAL_PANCHANGA))
                            .holidays().stream().filter(k -> group.equals(k.holiday().group())).findFirst()
                            .orElseThrow();
                };
                java.util.function.Function<KeptHoliday, List<List<Integer>>> days = kept -> kept.runs().stream()
                        .map(r -> List.of(r.first().month(), r.first().day(), r.last().month(), r.last().day()))
                        .toList();
                KeptHoliday dashain = held.apply(2083, "DASHAIN");
                same(KeptHoliday.Basis.PUBLISHED, dashain.basis(), "the year's own notice");
                same(true, dashain.follows() == null, "no other year's notice followed");
                same(List.of(List.of(6, 31, 7, 6)), days.apply(dashain), "Dashain's printed days");
                same(HolidayScope.NATIONAL, dashain.holiday().scope(), "for everyone");
                same(31, dashain.holiday().first().day(), "the first day printed");
                KeptHoliday tihar = held.apply(2085, "TIHAR");
                same(KeptHoliday.Basis.EXPECTED, tihar.basis(), "no notice of its own");
                same(2083, tihar.follows(), "the latest notice followed");
                same(true, tihar.parted(), "a leap month parts it");
                same(List.of(List.of(7, 1, 7, 1), List.of(8, 2, 8, 4)), days.apply(tihar), "two runs");
                same(true, tihar.holiday().first() == null, "no printed day");
            }
        });

        // Festival groups (festival-groups.md): Kartik 23, 2083 alone
        // answers Tihar's whole span, the 9th the cows' worship (C2301);
        // the next Dashain from 1 January 2026 runs 11 to 25 October with
        // the 19th a gap; and a key no group of the request has is refused
        // on group.
        tests.put("a festival group spans its members and marks a gap day", () -> {
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context committee = teistro.context(ContextOptions.builder().profile("nepali-committee")
                    .ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                var panchanga = new com.teispace.teistro.request.FestivalRequest(
                        com.teispace.teistro.request.FestivalRules.NEPAL_PANCHANGA);
                CalendarDate ninth = Civil.date(Calendar.GREGORIAN, 2026, 11, 9);
                FestivalAnswer answer = committee.almanac().festivals(ninth, ninth, kathmandu, 20_700, panchanga);
                GroupSpan tihar = answer.groups().stream().filter(s -> s.group().equals("TIHAR")).findFirst()
                        .orElseThrow();
                same("LAKSHMI_PUJA", tihar.main(), "Lakshmi puja its main day");
                same(List.of("7:KAG_TIHAR", "8:LAKSHMI_PUJA+KUKUR_TIHAR+NARAK_CHATURDASHI+SUKHRATRI",
                        "9:GAI_PUJA", "10:GORU_PUJA+GOVARDHAN_PUJA+MHA_PUJA+HALI_TIHAR", "11:YAMA_DWITIYA+KIJA_PUJA"),
                        tihar.days().stream()
                                .map(d -> d.day().day() + ":" + (d.gap() ? "-" : String.join("+", d.members())))
                                .toList(),
                        "the five days");
                NextOccurrence dashain = committee.almanac().nextGroup(2_461_041.76, kathmandu, 20_700, "DASHAIN",
                        panchanga, null, null);
                same(List.of(10, 11, 10, 25), List.of(dashain.day().month(), dashain.day().day(),
                        dashain.group().last().month(), dashain.group().last().day()), "Dashain's span");
                var gap = dashain.group().days().get(8);
                same(List.of(19, true), List.of(gap.day().day(), gap.gap()), "Dashain's gap day");
                same("group", refusal(() -> committee.almanac().nextGroup(2_461_041.76, kathmandu, 20_700, "HOLI",
                        panchanga, null, null)).field(), "a group the request has not");
            }
        });

        // A kshaya lunation (festival-malamasa.md, SR-93): in 1983 the
        // lunation from 14 January is Pausha and Magha both, and
        // Shivaratri keeps its tithi in it, naming the clause and its texts.
        tests.put("a kshaya lunation keeps both months' festivals and says why", () -> {
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context official = teistro.context(ContextOptions.builder().nepalOfficial().build())) {
                var panchanga = new com.teispace.teistro.request.FestivalRequest(
                        com.teispace.teistro.request.FestivalRules.NEPAL_PANCHANGA);
                FestivalAnswer answer = official.almanac().festivals(Civil.date(Calendar.GREGORIAN, 1983, 2, 9),
                        Civil.date(Calendar.GREGORIAN, 1983, 2, 13), kathmandu, 20_700, panchanga);
                FestivalObservance shivaratri = answer.observances().stream()
                        .filter(o -> o.rule().equals("SHIVARATRI")).findFirst().orElseThrow();
                same(List.of(2, 11), List.of(shivaratri.day().month(), shivaratri.day().day()), "on 11 February");
                same(MalamasaClause.KSHAYA_SECOND, shivaratri.malamasa().clause(), "under the second name");
                check(shivaratri.malamasa().source().contains("Dharmasindhu"), "the texts that placed it");
            }
        });

        // Anniversaries over a span (anniversary-span.md): a barkhi and an
        // event, each day naming the rule that chose it, a span too long
        // refused on years.
        tests.put("anniversaries over a span name the rule of each day", () -> {
            Map<String, Object> origin = Map.of("by", "LUNAR", "month", "KARTIKA", "tithi", "SHUKLA_DASHAMI");
            java.util.function.IntFunction<com.teispace.teistro.request.AnniversariesRequest> asked = years ->
                    com.teispace.teistro.request.AnniversariesRequest.of(Map.of("fromYear", 2026, "years", years,
                            "latitudeDeg", 27.7172, "longitudeDeg", 85.324, "altitudeM", 1400.0,
                            "utcOffsetSeconds", 20_700, "anniversaries", List.of(
                                    Map.of("key", "BARKHI", "origin", origin),
                                    Map.of("key", "WEDDING", "origin", origin, "kind", "EVENT"))));
            try (Context committee = teistro.context(ContextOptions.builder().profile("nepali-committee")
                    .ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                FestivalAnswer span = committee.almanac().anniversaries(asked.apply(2));
                same(4, span.anniversaries().size(), "two people over two years");
                AnniversaryDay barkhi = span.anniversaries().stream().filter(d -> d.key().equals("BARKHI"))
                        .findFirst().orElseThrow();
                same("EKODDISHTA", barkhi.kind(), "a barkhi's kind");
                same("DAY_MUHURTA", barkhi.dayRule().at().window(), "a barkhi's window");
                check(barkhi.dayRule().source().contains("Dharmasindhu"), "its source");
                AnniversaryDay wedding = span.anniversaries().stream().filter(d -> d.key().equals("WEDDING"))
                        .findFirst().orElseThrow();
                same("SUNRISE", wedding.dayRule().at().window(), "an event's window");
                check(wedding.dayRule().source().contains("convention"), "an event's convention");
                same("anniversaries.years", refusal(() -> committee.almanac().anniversaries(asked.apply(101))).field(), "a span too long");
            }
        });

        // A rule's days year by year (rule-years.md): Pausha's bright
        // Ekadashi falls twice in 2025 and on no day of 2026, and a span
        // too long is refused on years.
        tests.put("a rule's days are answered year by year", () -> {
            java.util.function.IntFunction<com.teispace.teistro.request.OccurrencesRequest> asked = years ->
                    com.teispace.teistro.request.OccurrencesRequest.of(Map.of("fromYear", 2025, "years", years,
                            "latitudeDeg", 27.7172, "longitudeDeg", 85.324, "altitudeM", 1400.0,
                            "utcOffsetSeconds", 20_700, "rule", "PAUSHA_PUTRADA_EKADASHI",
                            "festivals", Map.of("rules", "NEPAL_PANCHANGA")));
            try (Context committee = teistro.context(ContextOptions.builder().profile("nepali-committee")
                    .ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                Occurrences span = committee.almanac().occurrences(asked.apply(2));
                same(List.of("PAUSHA_PUTRADA_EKADASHI"), span.keys(), "the key looked for");
                same(2, span.years().size(), "two years");
                List<OccurrenceDay> twice = span.years().get(0).days();
                same(2, twice.size(), "twice in 2025");
                same(10, twice.get(0).day().day(), "10 January");
                same(30, twice.get(1).day().day(), "30 December");
                same(List.of("PAUSHA_PUTRADA_EKADASHI"), twice.get(1).keys(), "the day's keys");
                same(0, span.years().get(1).days().size(), "none in 2026");
                same(2026, span.years().get(1).year(), "the second year");
                same("occurrences.years", refusal(() -> committee.almanac().occurrences(asked.apply(51))).field(), "a span too long");
            }
        });

        // The shared validator corpus (docs/03-design/validator-corpus.md):
        // what idl/validators.json lists as valid makes a quantity and what
        // it lists as invalid is refused, as the Rust newtypes and every
        // other binding agree. Found by walking up from the directory the
        // suite runs in.
        tests.put("every branded constructor agrees with the shared corpus", () -> {
            java.nio.file.Path dir = java.nio.file.Path.of("").toAbsolutePath();
            while (dir != null && !java.nio.file.Files.isRegularFile(dir.resolve("idl/validators.json"))) {
                dir = dir.getParent();
            }
            check(dir != null, "no idl/validators.json above the suite's directory");
            Map<String, Object> corpus = JsonRead.object(
                    Json.read(java.nio.file.Files.readString(dir.resolve("idl/validators.json"))));
            same("teistro-validators/1", JsonRead.text(corpus.get("schema")), "the corpus's schema");
            Map<String, java.util.function.DoubleConsumer> constructors = Map.of(
                    "latitude", Latitude::new,
                    "longitude", Longitude::new,
                    "altitude", Altitude::new);
            List<?> brands = JsonRead.list(corpus.get("brands"));
            check(!brands.isEmpty(), "the corpus names no brand");
            for (Object found : brands) {
                Map<String, Object> entry = JsonRead.object(found);
                String brand = JsonRead.text(entry.get("brand"));
                java.util.function.DoubleConsumer make = constructors.get(brand);
                check(make != null, brand + " is branded in the description and has no constructor here");
                for (Object text : JsonRead.list(entry.get("valid"))) {
                    double value = Double.parseDouble(JsonRead.text(text));
                    make.accept(value);
                }
                for (Object text : JsonRead.list(entry.get("invalid"))) {
                    double value = Double.parseDouble(JsonRead.text(text));
                    try {
                        make.accept(value);
                        throw new AssertionError(brand + "(" + JsonRead.text(text) + ") was made");
                    } catch (IllegalArgumentException expected) {
                        // refused, as the corpus says
                    }
                }
            }
        });

        tests.put("a value C cannot hold is refused by the name the caller wrote", () -> {
            try (Context sky = context(teistro)) {
                CalendarDate bad = new CalendarDate(Calendar.GREGORIAN, null, 2026, 0, 300, 8,
                        Resolution.DEFINED, 0, 0, null);
                try {
                    sky.calendar().fixedOf(bad);
                    throw new AssertionError("a month of 300 was sent");
                } catch (IllegalArgumentException expected) {
                    check(expected.getMessage().contains("`month`"), expected.getMessage());
                }
                CalendarDate unknown = new CalendarDate(Calendar.UNKNOWN, null, 2026, 0, 1, 1,
                        Resolution.DEFINED, 0, 0, null);
                try {
                    sky.calendar().fixedOf(unknown);
                    throw new AssertionError("an unknown calendar was sent");
                } catch (IllegalArgumentException expected) {
                    check(expected.getMessage().contains("UNKNOWN"), expected.getMessage());
                }
                try {
                    new Latitude(91);
                    throw new AssertionError("a latitude of 91 was made");
                } catch (IllegalArgumentException expected) {
                    check(expected.getMessage().contains("[-90,90]"), expected.getMessage());
                }
            }
        });

        tests.put("the library's own calls need no context", () -> {
            Frame canonical = teistro.canonicalFrame();
            same(canonical, teistro.unpackFrame(teistro.packFrame(canonical)), "a frame packs and unpacks");
            // A wither replaces one component and keeps the rest.
            Frame lahiri = canonical.withSidereal(true).withAyanamsha(Ayanamsha.LAHIRI);
            same(new Frame(Ayanamsha.LAHIRI, canonical.centre(), canonical.equinox(), canonical.coordinates(),
                    true, canonical.lightTime(), canonical.aberration(), canonical.deflection(),
                    canonical.nutation()), lahiri, "withSidereal and withAyanamsha");
            same(canonical, lahiri.withSidereal(false).withAyanamsha(null), "and back");
            double jd = teistro.julianDayOfFixed(739_000);
            same(739_000 + 1_721_424.5, jd, "fixed + 1721424.5");
            CalendarFixedOfJdResult back = teistro.fixedOfJulianDay(jd + 0.25);
            same(739_000L, back.value(), "the fixed day");
            same(0.25, back.fraction(), "a quarter of it elapsed");
        });

        tests.put("an instant converts between scales and back", () -> {
            try (Context sky = context(teistro)) {
                double jd = 2_461_322.5;
                TimeConversion tt = sky.time().convert(jd, Scale.UTC, Scale.TT);
                same(Scale.TT, tt.to(), "the scale asked for");
                check(tt.jd() > jd, "TT runs ahead of UTC");
                TimeConversion utc = sky.time().convert(tt.jd(), Scale.TT, Scale.UTC);
                check(Math.abs(utc.jd() - jd) < 1e-9, "and back: " + (utc.jd() - jd));
                DeltaT delta = sky.time().deltaT(jd);
                check(delta.seconds() > 60 && delta.seconds() < 80, "delta T near 69 s: " + delta.seconds());
            }
        });

        tests.put("the intl area reads and sets the locale", () -> {
            try (Context sky = context(teistro)) {
                check(!sky.intl().locale().isEmpty(), "a locale");
                sky.intl().setLocale("en-Latn");
                same("en-Latn", sky.intl().locale(), "the locale set");
                TeistroException bad = refusal(() -> sky.intl().setLocale("xx-NOPE"));
                check(bad.status() != Status.OK, "an unknown locale is refused");
            }
        });

        tests.put("a positions grid decodes instants outermost", () -> {
            try (Context sky = context(teistro)) {
                PositionGrid read = sky.positions(new double[] {2_451_545.0, 2_451_546.0},
                        List.of(Body.SUN, Body.MOON, Body.MARS));
                same(read.at(1, 1).longitude(), read.decoded().cells().lon(4), "a cell is read instants outermost");
                Positions grid = read.decoded();
                same(2L, grid.jdCount(), "two instants");
                same(3L, grid.bodyCount(), "three bodies");
                same((long) TimeScale.UT1.id(), grid.scale(), "the scale asked for");
                same(2_451_546.0, grid.instants().jd(1), "the instants in order");
                same(Body.MOON, Body.of(grid.bodies().body(1)), "the bodies in order");
                Positions.Cells cells = grid.cells();
                same(6, cells.length(), "a cell per instant and body");
                for (int row = 0; row < cells.length(); row += 1) {
                    same(0, cells.status(row), "cell " + row + " has a value");
                    check(0 <= cells.lon(row) && cells.lon(row) <= 360, "a longitude");
                }
                check(Math.abs(cells.lonSpeed(1)) > Math.abs(cells.lonSpeed(0)), "the Moon outruns the Sun");
                check(Json.read(grid.steps()) instanceof List<?>, "the steps are a JSON list");
                check(Json.object(grid.provenanceJson()).containsKey("settings_hash"), "provenance");
                Provenance provenance = Provenance.of(Json.read(grid.provenanceJson()));
                same(sky.settingsHash(), provenance.settingsHash(), "the provenance is the context's settings");
                List<Step> steps = ((List<?>) Json.read(grid.steps())).stream().map(Step::of).toList();
                check(!steps.isEmpty() && !steps.get(0).name().isEmpty(), "the steps decode as records");
                try {
                    cells.lon(6);
                    throw new AssertionError("a seventh cell was read");
                } catch (IndexOutOfBoundsException expected) {
                    // the section holds six
                }
            }
        });

        tests.put("bytes that are not a blob are refused, never misread", () -> {
            try (Context sky = context(teistro)) {
                PositionRequest request = new PositionRequest(TimeScale.UT1,
                        teistro.packFrame(teistro.canonicalFrame()), true, false, null,
                        new double[] {2_451_545.0}, List.of(Body.SUN), Context.STANDARD_CONVENTIONS);
                byte[] raw = sky.locked((lib, handle) -> Calls.positions(lib, handle, request));
                Positions.decode(raw);
                java.util.function.Function<byte[], String> refused = bytes -> {
                    try {
                        Positions.decode(bytes);
                    } catch (BlobFormatException e) {
                        return e.getMessage();
                    }
                    throw new AssertionError("decoded");
                };
                check(refused.apply(java.util.Arrays.copyOf(raw, 16)).contains("header"), "too short");
                byte[] magic = raw.clone();
                magic[0] = 'N';
                check(refused.apply(magic).contains("not a Teistro"), "the magic");
                byte[] version = raw.clone();
                version[4] = 99;
                check(refused.apply(version).contains("version 99"), "the version");
                check(refused.apply(java.util.Arrays.copyOf(raw, raw.length + 8)).contains("bytes"), "the length");
                try {
                    IntlRender.decode(raw);
                    throw new AssertionError("another schema decoded");
                } catch (BlobFormatException expected) {
                    check(expected.getMessage().contains("schema"), expected.getMessage());
                }
            }
        });

        // Every blob of every schema, corrupted the same way in every binding's
        // test: a seeded xorshift32 stream picks, two thousand times a blob,
        // one of four mutations: a few bytes flipped past the header, one
        // aligned word set to an edge value (0, 1, 3, 4, 8, 2^31 - 1, 2^31,
        // 2^32 - 1 or the blob's length), the blob cut short, or the blob
        // grown with zeros, the last two with the header's length mended so
        // the table of contents is read. Each mutant is decoded or refused as
        // a BlobFormatException; anything else thrown is a fault in the decoder.
        tests.put("a corrupted blob of every schema is decoded or refused, never anything else", () -> {
            String dir = System.getenv("TEISTRO_FIXTURES");
            check(dir != null, "TEISTRO_FIXTURES names the blobs `cargo xtask check-java` writes");
            Map<String, java.util.function.Consumer<byte[]>> schemas = new java.util.LinkedHashMap<>();
            schemas.put("positions.tsrb", Positions::decode);
            schemas.put("intl_render.tsrb", IntlRender::decode);
            schemas.put("charts.tsrb", com.teispace.teistro.blob.Charts::decode);
            schemas.put("panchanga.tsrb", com.teispace.teistro.blob.Panchanga::decode);
            schemas.put("digest.tsrb", com.teispace.teistro.blob.Digest::decode);
            schemas.put("naam.tsrb", com.teispace.teistro.blob.Naam::decode);
            long[] edges = {0, 1, 3, 4, 8, 0x7fffffffL, 0x80000000L, 0xffffffffL, -1};
            for (Map.Entry<String, java.util.function.Consumer<byte[]>> schema : schemas.entrySet()) {
                byte[] good;
                try {
                    good = java.nio.file.Files.readAllBytes(java.nio.file.Path.of(dir, schema.getKey()));
                } catch (java.io.IOException e) {
                    throw new AssertionError("the fixture " + schema.getKey(), e);
                }
                int[] x = {0x9e3779b9};
                java.util.function.IntSupplier next = () -> {
                    x[0] ^= x[0] << 13;
                    x[0] ^= x[0] >>> 17;
                    x[0] ^= x[0] << 5;
                    return x[0];
                };
                // The stream's words as the unsigned numbers every binding reads.
                java.util.function.LongSupplier word = () -> Integer.toUnsignedLong(next.getAsInt());
                int decoded = 0;
                int refused = 0;
                for (int i = 0; i < 2000; i += 1) {
                    byte[] bytes = good.clone();
                    int kind = (int) (word.getAsLong() % 4);
                    if (kind == 0) {
                        for (long n = 1 + word.getAsLong() % 4; n > 0; n -= 1) {
                            int at = (int) (20 + word.getAsLong() % (bytes.length - 20));
                            bytes[at] ^= (byte) (1 + word.getAsLong() % 255);
                        }
                    } else if (kind == 1) {
                        int at = (int) (word.getAsLong() % (bytes.length >>> 2)) * 4;
                        long edge = edges[(int) (word.getAsLong() % edges.length)];
                        // The magic, the version and the schema stay, or nothing past them is read.
                        if (at < 8 || (at >= 12 && at < 20)) {
                            continue;
                        }
                        java.nio.ByteBuffer.wrap(bytes).order(java.nio.ByteOrder.LITTLE_ENDIAN)
                                .putInt(at, (int) (edge == -1 ? bytes.length : edge));
                    } else {
                        int length = kind == 2
                                ? (int) (32 + word.getAsLong() % (bytes.length - 32))
                                : (int) (bytes.length + 8 * (1 + word.getAsLong() % 8));
                        bytes = java.util.Arrays.copyOf(bytes, length);
                        java.nio.ByteBuffer.wrap(bytes).order(java.nio.ByteOrder.LITTLE_ENDIAN)
                                .putInt(12, bytes.length);
                    }
                    try {
                        schema.getValue().accept(bytes);
                        decoded += 1;
                    } catch (BlobFormatException expected) {
                        refused += 1;
                    } catch (RuntimeException e) {
                        throw new AssertionError(schema.getKey() + ", mutant " + i + " (mutation " + kind + ")", e);
                    }
                }
                // Both ways out were taken, so the mutants reach past the header.
                check(decoded > 0 && refused > 0, schema.getKey() + ": " + decoded + ", " + refused);
            }
        });

        tests.put("a pack asked with about describes its festivals (SR-153)", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .locale("en-Latn").testProvider(true).build())) {
                check(!sky.almanac().festivalPack("NEPAL_PANCHANGA").containsKey("about"), "not unasked");
                Map<?, ?> nepal = sky.almanac().festivalPack("NEPAL_PANCHANGA", true);
                Map<?, ?> tihar = ((List<?>) nepal.get("about")).stream()
                        .map(said -> (Map<?, ?>) said)
                        .filter(said -> "TIHAR".equals(said.get("key")))
                        .findFirst().orElseThrow();
                List<Object> items = new java.util.ArrayList<>();
                items.add(tihar.get("about"));
                items.addAll((List<?>) tihar.get("observance"));
                items.add(tihar.get("who"));
                for (Object raw : items) {
                    Map<?, ?> item = (Map<?, ?>) raw;
                    @SuppressWarnings("unchecked")
                    Map<String, Object> params = (Map<String, Object>) item.get("params");
                    IntlRender said = sky.intl().render((String) item.get("key"), params);
                    same(0, said.isFallback(), (String) item.get("key"));
                    check(!said.text().startsWith("{"), said.text());
                }
                check(!((List<?>) nepal.get("unwritten")).contains("TIHAR"), "Tihar is described");
            }
        });

        tests.put("a message renders in the context's locale", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .locale("en-Latn").testProvider(true).build())) {
                IntlRender said = sky.intl().render("sdk.reason.grahaInBhava",
                        Map.of("graha", Map.of("$entity", "graha.JUPITER"), "bhava", 7));
                check(!said.text().isEmpty(), "some text");
                same(0, said.isFallback(), "the locale carries it");
                same("{\"a\":[1,\"x\\n\",null,\"graha.SUN\"]}",
                        Json.write(new java.util.LinkedHashMap<>(Map.of("a",
                                java.util.Arrays.asList(1, "x\n", null, Graha.SUN)))), "JSON written");
            }
        });

        tests.put("a chart is founded at an instant and a place", () -> {
            try (Context sky = context(teistro)) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                ChartBatch batch = sky.chart().foundMany(new double[] {2_460_000.0, 2_460_001.0}, kathmandu, 20_700,
                        ChartOptions.builder().state(true).dashas(DashaSystem.VIMSHOTTARI).build());
                same(2, batch.size(), "a chart per instant");
                same(ChartKind.NATAL, batch.kind(), "natal by default");
                same(27.7172, batch.place().latitudeDeg().value(), "the place");
                Chart chart = batch.get(1);
                same(2_460_001.0, chart.instant(), "the instant asked for");
                check(0 <= chart.lagnaDeg() && chart.lagnaDeg() < 360, "a lagna");
                check(chart.ayanamsha().isPresent(), "the Nepali profile reads a catalogued ayanamsha");
                same(64, chart.provenance().contentHash().length(), "the chart's own hash");
                check(!chart.provenance().contentHash().equals(batch.provenance().contentHash()),
                        "a chart's hash is its own, not the batch's");
                same(sky.settingsHash(), chart.provenance().settingsHash(), "under the context's settings");
                int seen = 0;
                for (Chart each : batch) {
                    same(seen, each.index(), "in order");
                    seen += 1;
                }
                IllegalArgumentException typo = refused(() -> ChartOptions.builder().reading("kpp", Map.of()).build(),
                        sky, kathmandu);
                check(typo.getMessage().contains("`kpp`"), typo.getMessage());
            }
        });

        tests.put("a hit list carries varga ingresses, lunar phases and eclipses", () -> {
            // The birth is an hour after the solar eclipse of 29 March 2025,
            // so 2025 holds an eclipse on its luminaries.
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                List<HitKind> kinds = List.of(HitKind.VARGA_INGRESS, HitKind.LUNAR_PHASE, HitKind.PHASE_RETURN,
                        HitKind.SOLAR_ECLIPSE, HitKind.LUNAR_ECLIPSE);
                HitRequest.Builder asked = HitRequest.builder().from(2_460_676.5).to(2_461_041.5)
                        .grahas(List.of(Graha.SUN, Graha.MARS)).kinds(kinds).vargas(List.of(Varga.D9, Varga.D30))
                        .eclipseOrbDeg(3);
                List<Hit> hits = sky.chart().found(2_460_764.0, kathmandu, 0,
                        ChartOptions.builder().hits(asked.build()).build()).hits();
                same(java.util.Set.copyOf(kinds),
                        hits.stream().map(hit -> hit.event().kind()).collect(java.util.stream.Collectors.toSet()),
                        "every kind asked for");
                int phases = 0;
                for (Hit hit : hits) {
                    switch (hit.event()) {
                        case VargaIngress ingress -> check(ingress.varga() == Varga.D9 || ingress.varga() == Varga.D30,
                                "a varga asked for: " + ingress.varga());
                        case LunarPhase phase -> {
                            same(Graha.MOON, hit.graha(), "a phase is the Moon's");
                            phases += 1;
                        }
                        case SolarEclipseHit eclipse -> same(Graha.SUN, hit.graha(), "a solar eclipse is the Sun's hit");
                        case LunarEclipseHit eclipse -> same(Graha.MOON, hit.graha(), "an eclipse is the Moon's hit");
                        case PhaseReturn back -> same(Graha.MOON, hit.graha(), "a phase return is the Moon's");
                        default -> throw new AssertionError("a kind not asked for: " + hit.event());
                    }
                }
                check(48 <= phases && phases <= 50, "a year's phases: " + phases);
                TeistroException d1 = refusal(() -> sky.chart().found(2_460_764.0, kathmandu, 0,
                        ChartOptions.builder().hits(asked.vargas(List.of(Varga.D1)).build()).build()));
                same("hits.vargas", d1.field(), "the rashi chart refused by name");
            }
        });

        tests.put("a chart's day is the almanac's, and its date converts", () -> {
            try (Context sky = context(teistro)) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                LocalDay day = sky.chart().found(2_451_545.0, kathmandu, 20_700, ChartOptions.builder().build()).day();
                same(day, sky.almanac().day(day.date(), kathmandu, 20_700).day(), "one day, two areas");
                same(Calendar.BIKRAM_SAMBAT, day.date().calendar(), "the profile's calendar");
                same(List.of(2056, 9, 17), List.of(day.date().year(), day.date().month(), day.date().day()),
                        "the Bikram Sambat date");
                same(Vara.SHANIVARA, day.vara(), "a Saturday");
                check(day.sunrise() < day.sunset() && day.sunset() < 2_451_545.0 && 2_451_545.0 < day.nextSunrise(),
                        "the instant is in the day's night");
                same(Sunrise.CENTRE_REFRACTION, day.convention(), "the profile's sunrise");
            }
        });

        tests.put("a chart carries its dispositors", () -> {
            // Each chain the sign lords followed from the planet's own sign until
            // one repeats, its end one of the chart's ends, and the final
            // dispositor exactly when every chain stops at one planet in its own
            // sign (03-design/essential-dignities.md §Dispositors).
            try (Context sky = teistro.context(ContextOptions.builder().profile("conformance-baseline")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(0));
                // The traditional lords, Aries to Pisces.
                List<Graha> lords = List.of(Graha.MARS, Graha.VENUS, Graha.MERCURY, Graha.MOON, Graha.SUN,
                        Graha.MERCURY, Graha.VENUS, Graha.MARS, Graha.JUPITER, Graha.SATURN, Graha.SATURN,
                        Graha.JUPITER);
                java.util.Set<Boolean> finals = new java.util.HashSet<>();
                for (int step = 0; step < 30; step += 1) {
                    Dignities read = sky.chart().found(2_460_676.5 + step * 23.7, kathmandu, 20_700,
                            ChartOptions.builder().dignities(DignityRequest.of(Map.of())).build())
                            .dignities().orElseThrow();
                    Map<Graha, Graha> lordOf = new java.util.HashMap<>();
                    for (PlanetDignity p : read.planets()) {
                        lordOf.put(p.planet(), lords.get((int) Math.floor(p.longitudeDeg() / 30)));
                    }
                    Dispositions disposed = read.dispositions();
                    same("TRADITIONAL", disposed.rulers(), "the traditional rulers");
                    same(read.planets().stream().map(PlanetDignity::planet).toList(),
                            disposed.chains().stream().map(DispositorChain::planet).toList(), "the planets' order");
                    for (DispositorChain chain : disposed.chains()) {
                        List<Graha> walked = new ArrayList<>();
                        for (Graha at = lordOf.get(chain.planet()); at != chain.planet() && !walked.contains(at);
                                at = lordOf.get(at)) {
                            walked.add(at);
                        }
                        same(walked, chain.dispositors(), chain.planet() + "'s chain");
                        check(disposed.ends().contains(chain.end()), "one of the chart's ends");
                        Graha last = walked.isEmpty() ? chain.planet() : walked.get(walked.size() - 1);
                        if (chain.end().kind() == ChainEnd.OWN_SIGN) {
                            same(List.of(last), chain.end().planets(), "the planet in its own sign");
                            same(last, lordOf.get(last), last + " in its own sign");
                        } else {
                            same(ChainEnd.CYCLE, chain.end().kind(), "a cycle");
                            check(chain.end().planets().size() >= 2 && chain.end().planets().contains(last),
                                    "a cycle holding the chain's last");
                        }
                    }
                    boolean one = disposed.ends().size() == 1 && disposed.ends().get(0).kind() == ChainEnd.OWN_SIGN;
                    check(java.util.Objects.equals(one ? disposed.ends().get(0).planets().get(0) : null,
                            disposed.finalDispositor()), "the final dispositor");
                    finals.add(disposed.finalDispositor() == null);
                }
                same(java.util.Set.of(true, false), finals, "both a final dispositor and none");
            }
        });

        tests.put("a chart carries its essential dignities in the Chaldean order", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("conformance-baseline")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(0));
                Chart bare = sky.chart().found(2_460_676.5, kathmandu, 20_700, ChartOptions.builder().build());
                check(bare.dignities().isEmpty(), "not asked, not read");
                Dignities read = sky.chart().found(2_460_676.5, kathmandu, 20_700,
                        ChartOptions.builder().dignities(DignityRequest.of(Map.of())).build()).dignities().orElseThrow();
                same(SectRule.HORIZON, read.sectRule(), "the horizon decides the sect");
                same(List.of(Graha.SATURN, Graha.JUPITER, Graha.MARS, Graha.SUN, Graha.VENUS, Graha.MERCURY,
                        Graha.MOON), read.planets().stream().map(PlanetDignity::planet).toList(), "the Chaldean order");
                same(5, read.scores().house(), "Lilly's house score");
            }
        });

        tests.put("an almanac reads a native's bird over its days", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer madras = new Observer(new Longitude(80.2707), new Latitude(13.0827), new Altitude(6));
                CalendarDate tuesday = new CalendarDate(Calendar.GREGORIAN, null, 1984, 0, 10, 30, Resolution.DEFINED, 0, 0, null);
                CalendarDate wednesday = new CalendarDate(Calendar.GREGORIAN, null, 1984, 0, 10, 31, Resolution.DEFINED, 0, 0, null);
                PakshiDays sealed = sky.almanac().pakshi(tuesday, wednesday, madras, 19_800,
                        PakshiNative.star(Nakshatra.UTTARA_ASHADHA, Paksha.SHUKLA));
                check(!sealed.provenance().inputHash().isEmpty(), "the request is sealed");
                // India's zone kept +05:30 in 1984, so its days are the offset's, the zone sealed.
                PakshiDays zoned = sky.almanac().pakshi(tuesday, wednesday, madras, Civil.ianaZone("Asia/Kolkata"),
                        PakshiNative.star(Nakshatra.UTTARA_ASHADHA, Paksha.SHUKLA));
                same(sealed.value(), zoned.value(), "the days on the zone");
                check(!sealed.provenance().inputHash().equals(zoned.provenance().inputHash()), "the zone is sealed");
                List<PakshiDay> days = sealed.value();
                same(2, days.size(), "two days");
                PakshiDay.Reading first = days.get(0).reading();
                PakshiDay.Reading second = days.get(1).reading();
                same(first.day().nextSunrise(), second.day().sunrise(), "one day runs into the next");
                same(Vara.BUDHAVARA, second.day().vara(), "a Wednesday");
                same(Paksha.SHUKLA, second.day().paksha(), "in the bright half");
                same("COCK", second.bird(), "Uttara Ashadha's bird");
                // PUL p. vii: the cock sleeps in the day's second yama and dies from the third.
                same(List.of("SLEEPING", "DYING"),
                        List.of(second.yamas().get(1).activity(), second.yamas().get(2).activity()), "the activities");
                same("OWN", second.yamas().get(0).subs().get(0).ownerIs(), "the native's own sub-period");
                try {
                    PakshiRules.of(Map.of("clock", "SUNDIAL"));
                    throw new AssertionError("a clock the SDK does not read was read");
                } catch (IllegalArgumentException e) {
                    check(e.getMessage().contains("PakshiRules.clock"), e.getMessage());
                }
                // A map built in Java may hold the member itself, as a builder's would.
                same(PakshiSubLengths.PULIPPANI, PakshiRules.of(Map.of("subs", PakshiSubLengths.PULIPPANI)).subs(),
                        "a request member reads as itself");
                same(PakshiSubLengths.AGASTYA, PakshiSubLengths.of(PakshiSubLengths.AGASTYA), "and on its own");
                check(sky.almanac().pakshi(wednesday, null, madras, 19_800, PakshiNative.bird("OWL"),
                        PakshiRules.builder().subs(PakshiSubLengths.PULIPPANI).build()) != null,
                        "a typed rule reaches the SDK");
            }
            try (Context polar = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN)
                    .settingsJson("{\"day\": {\"polar_day_policy\": \"NEAREST_EVENT\"}}").build())) {
                Observer tromso = new Observer(new Longitude(18.9553), new Latitude(69.6492), new Altitude(0));
                CalendarDate midsummer = new CalendarDate(Calendar.GREGORIAN, null, 2024, 0, 6, 21, Resolution.DEFINED, 0, 0, null);
                List<PakshiDay> days = polar.almanac().pakshi(midsummer, null, tromso, 7_200, PakshiNative.bird("OWL"))
                        .value();
                check(days.get(0).reading() == null, "no sunset, no yamas");
            }
        });

        tests.put("a study counts and tests its rules over a batch of births", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(0));
                List<ResearchBirth> births = new java.util.ArrayList<>();
                for (int i = 0; i < 6; i += 1) {
                    births.add(new ResearchBirth(2447000.25 + 977.3 * i, kathmandu, 20_700));
                }
                com.teispace.teistro.request.RuleRequest yogas = com.teispace.teistro.request.RuleRequest.builder()
                        .shipped(List.of(com.teispace.teistro.request.ShippedRules.YOGAS)).build();
                com.teispace.teistro.request.ResearchDesign design = com.teispace.teistro.request.ResearchDesign.of(
                        Map.of("groups", List.of(0, 1, 0, 1, 0, 1)));
                ResearchCounts table = sky.research().counts(births, yogas, design, null);
                check(!table.rows().isEmpty(), "a row per rule");
                for (ResearchCounts.Row row : table.rows()) {
                    for (ResearchCounts.Group group : row.counts()) {
                        same(3, group.present() + group.absent() + group.unreadable() + group.unstable(),
                                row.predicate());
                    }
                }
                // A seed past Long.MAX_VALUE is a BigInteger, and the same seed in every binding.
                java.math.BigInteger widest = java.math.BigInteger.TWO.pow(64).subtract(java.math.BigInteger.ONE);
                ResearchTested tested = sky.research().compare(births, yogas, design,
                        ResearchGroupTest.builder(widest, 199, ResearchContrast.caseVsRest(1)).alpha(0.05).build(),
                        null);
                // Six births, three cases: 20 labellings, fewer than the 199 asked, each read once.
                check(tested.enumerated(), "a set this small is walked whole");
                same(20, tested.permutations(), "every labelling");
                same(1.0 / 20, tested.resolution(), "the resolution they give");
                for (ResearchTested.Row row : tested.rows()) {
                    check(row.p().value() >= tested.resolution(), "never under the resolution");
                    check(row.adjusted().maxT() >= row.p().value(), "an adjustment never lowers a p-value");
                    check(row.underAlpha() != null, "alpha was given");
                }
                check(!tested.provenance().inputHash().equals(table.provenance().inputHash()), "another study");
                TeistroException refused = refusal(() -> sky.research().timed(List.of(), yogas,
                        DashaSystem.VIMSHOTTARI, ResearchEventShuffle.AGES_AT_EVENT,
                        ResearchEventTest.builder(1, 19).build(), null));
                same("research.subjects", refused.field(), "named by its record");
                // Self-matched, each person is read against their own year.
                List<ResearchSubject> lives = new java.util.ArrayList<>();
                for (ResearchBirth birth : births) {
                    lives.add(new ResearchSubject(birth, birth.instant() + 9000.5));
                }
                ResearchTested matched = sky.research().timed(lives, yogas, DashaSystem.VIMSHOTTARI,
                        new ResearchReferents(365.25, 30), ResearchEventTest.builder(1, 19).build(), null);
                same(tested.rows().size(), matched.rows().size(), "a row per rule");
                TeistroException unreferred = refusal(() -> sky.research().timed(lives, yogas,
                        DashaSystem.VIMSHOTTARI, ResearchEventShuffle.SELF_MATCHED,
                        ResearchEventTest.builder(1, 19).build(), null));
                same("referents", unreferred.field(), "a self-matched study needs its referents");
                TeistroException tight = refusal(() -> sky.research().timed(lives, yogas, DashaSystem.VIMSHOTTARI,
                        new ResearchReferents(365.25, 0.25), ResearchEventTest.builder(1, 19).build(), null));
                same("referents.stepDays", tight.field(), "a window holds at most a thousand instants");
                // A transit rule is read at each pairing's instant, the sky's cost chosen with maxPairs:
                // six lives under the age shuffle need the sky at up to 36 instants.
                com.teispace.teistro.request.RuleRequest saturnReturn = com.teispace.teistro.request.RuleRequest
                        .builder()
                        .rules(List.of(com.teispace.teistro.request.RuleDefinition.builder()
                                .key("SATURN_RETURN")
                                .category("transit")
                                .source(com.teispace.teistro.request.RuleSource.builder().text("a test").build())
                                .conditions(List.of(new com.teispace.teistro.request.ConditionTransitInHouse(
                                        "SATURN", List.of(1), Graha.SATURN)))
                                .build()))
                        .build();
                ResearchTested transit = sky.research().timed(lives, saturnReturn, DashaSystem.VIMSHOTTARI,
                        ResearchEventShuffle.AGES_AT_EVENT, ResearchEventTest.builder(1, 19).build(), null);
                same("SATURN_RETURN", transit.rows().get(0).predicate(), "the transit rule's row");
                TeistroException capped = refusal(() -> sky.research().timed(lives, saturnReturn,
                        DashaSystem.VIMSHOTTARI, ResearchEventShuffle.AGES_AT_EVENT,
                        ResearchEventTest.builder(1, 19).maxPairs(2).build(), null));
                same("test.maxPairs", capped.field(), "the sky's cost is chosen");
                // A test the call needs is refused by name before anything crosses.
                TeistroException untested = refusal(() -> sky.research().compare(births, yogas, design, null, null));
                same("test", untested.field(), "no test, no study");
                // An uncertain birth's window is read every step, and the step is part of the study.
                List<ResearchBirth> uncertain = new java.util.ArrayList<>();
                for (ResearchBirth birth : births) {
                    uncertain.add(new ResearchBirth(birth.instant(), birth.place(), birth.utcOffsetSeconds(), 30));
                }
                String fine = sky.research().counts(uncertain, yogas, design,
                        ResearchOptions.builder().uncertaintyStepMinutes(10).build())
                        .provenance().inputHash();
                check(!fine.equals(sky.research().counts(uncertain, yogas, design, null).provenance().inputHash()),
                        "the step is sealed with the study");
                TeistroException still = refusal(() -> sky.research().counts(uncertain, yogas, design,
                        ResearchOptions.builder().uncertaintyStepMinutes(0).build()));
                // A field the study does not read is refused by name, not dropped.
                TeistroException stray = refusal(() -> sky.research().counts(births, yogas, design,
                        ResearchOptions.builder().depth(3).build()));
                same("research.depth", stray.field(), "a counts study reads no depth");
                same("uncertaintyStepMinutes", still.field(), "a step is above zero");
                // Every birth is after Nepal's change, so on its zone each is read on +05:45.
                List<ResearchBirth> zoned = new java.util.ArrayList<>();
                for (ResearchBirth birth : births) {
                    zoned.add(ResearchBirth.inZone(birth.instant(), birth.place(), Civil.ianaZone("Asia/Kathmandu"), 0));
                }
                same(table.rows(), sky.research().counts(zoned, yogas, design, null).rows(), "the births on the zone");
            }
        });

        tests.put("a seen eclipse carries its sutak", () -> {
            // September 2025's total lunar eclipse, seen whole from Kathmandu: the vedha opens
            // praharas before the umbra is seen and closes as it ends (Dharmasindhu p. 28);
            // the solar eclipse Nepal does not see has none.
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                Eclipses eclipses = sky.almanac().of(Civil.date(Calendar.GREGORIAN, 2025, 9, 1),
                        Civil.date(Calendar.GREGORIAN, 2025, 9, 30), kathmandu, 20_700, null, null, false, true,
                        false).eclipses().orElseThrow();
                LunarEclipseHere lunar = eclipses.value().lunar().get(0);
                EclipseSeen umbral = lunar.here().umbralSeen();
                check(lunar.vedha().from() < umbral.from(), "the sutak opens before the umbra is seen");
                same(umbral.to(), lunar.vedha().to(), "and closes as it ends");
                check(eclipses.value().solar().get(0).vedha() == null, "an unseen eclipse has none");
                // Seen whole, the greatest eclipse is the largest phase seen; unseen, nothing is.
                LunarSeenMaximum largest = lunar.here().seenMaximum();
                same(SeenAt.MAXIMUM, largest.why(), "the greatest eclipse is seen");
                same(lunar.here().greatest(), largest.moment(), "at its own moment");
                same(lunar.eclipse().umbralMagnitude(), largest.umbralMagnitude(), "and magnitude");
                SolarEclipseView unseen = eclipses.value().solar().get(0).here();
                if (unseen != null) {
                    same(new SolarSeenMaximum(SeenAt.NOT_SEEN, null, null, null), unseen.seenMaximum(),
                            "nothing seen is a state, not a zero");
                }
            }
        });
        tests.put("an eclipse below the horizon at its maximum answers the largest phase seen", () -> {
            // October and November 2022 at Kathmandu (SR-106): the partial solar eclipse of 25
            // October is greatest 5.7 degrees below the horizon, so its largest phase seen is at
            // sunset; the total lunar eclipse of 8 November rises in totality, so its largest
            // phase seen is at moonrise.
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                Eclipses eclipses = sky.almanac().of(Civil.date(Calendar.GREGORIAN, 2022, 10, 20),
                        Civil.date(Calendar.GREGORIAN, 2022, 11, 10), kathmandu, 20_700, null, null, false, true,
                        false).eclipses().orElseThrow();
                SolarEclipseView solar = eclipses.value().solar().get(0).here();
                check(solar.maximum().altitudeDeg() < -5, "the maximum is below the horizon");
                check(Math.abs(solar.magnitude() - 0.49) < 0.001, "at its geometric magnitude");
                SolarSeenMaximum sunset = solar.seenMaximum();
                same(SeenAt.SETTING, sunset.why(), "the largest phase seen is at sunset");
                same(solar.seen().to(), sunset.moment().at(), "the last instant seen");
                check(Math.abs(sunset.magnitude() - 0.376) < 0.002, "magnitude " + sunset.magnitude());
                check(sunset.obscuration() < solar.obscuration(), "less than the maximum's");
                LunarEclipseHere lunar = eclipses.value().lunar().get(0);
                LunarSeenMaximum risen = lunar.here().seenMaximum();
                same(SeenAt.RISING, risen.why(), "the largest phase seen is at moonrise");
                same(lunar.here().seen().from(), risen.moment().at(), "the first instant seen");
                check(1 < risen.umbralMagnitude() && risen.umbralMagnitude() < lunar.eclipse().umbralMagnitude(),
                        "in totality, short of the greatest");
            }
        });
        tests.put("a chart carries its moment, the eclipse its place sees", () -> {
            // The rising sign's edges bound the instant, and the lunar eclipse of 2025 March 14,
            // seen from New York, is the instant's and not a day later's (C378).
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer newYork = new Observer(new Longitude(-74.0), new Latitude(40.71), new Altitude(0));
                double eclipse = 2_460_748.790_8;
                check(sky.chart().found(eclipse, newYork, 0, ChartOptions.builder().build()).moment().isEmpty(),
                        "none unless asked");
                double[] instants = {eclipse, eclipse + 1};
                ChartBatch batch = sky.chart().foundMany(instants, newYork, 0,
                        ChartOptions.builder().moment(true).build());
                for (int k = 0; k < instants.length; k += 1) {
                    RisingSign rising = batch.get(k).moment().orElseThrow().rising();
                    check(rising.rose() <= instants[k] && instants[k] < rising.sets(),
                            "the rising sign's edges bound the instant");
                }
                Moment during = batch.get(0).moment().orElseThrow();
                Moment after = batch.get(1).moment().orElseThrow();
                same(BirthEclipse.LUNAR, during.eclipse().kind(), "the eclipse New York sees");
                check(Math.abs(during.eclipse().greatest() - eclipse) < 0.1, "its greatest moment");
                same(new MomentEclipse(BirthEclipse.NONE, null), after.eclipse(), "a day later");
            }
        });

        tests.put("a chart reads the Sarvatobhadra chakra", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                double instant = 2_447_995.489_583_333_5;
                List<Double> instants = List.of(2_460_676.5, 2_460_776.5, 2_460_876.5);
                check(sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder().build()).sarvatobhadra()
                        .isEmpty(), "none unless asked");
                Chart natal = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .sarvatobhadra(SarvatobhadraRequest.of(Map.of("instants", instants))).build());
                List<Sarvatobhadra> read = natal.sarvatobhadra().orElseThrow();
                same(instants.size(), read.size(), "a reading an instant");
                double moon = natal.grahas().stream().filter(g -> g.graha() == Graha.MOON).findFirst().orElseThrow()
                        .longitudeDeg();
                List<Graha> five = List.of(Graha.MARS, Graha.MERCURY, Graha.JUPITER, Graha.VENUS, Graha.SATURN);
                List<String> five28 = List.of("NAKSHATRA", "LETTER", "VOWEL", "TITHI", "RASHI");
                for (int k = 0; k < read.size(); k++) {
                    Sarvatobhadra one = read.get(k);
                    same(Nakshatra.of((int) (moon * 27 / 360)), one.nativePoints().nakshatra(), "the natal Moon's star");
                    List<PlacedGraha> placed = sky.chart().found(instants.get(k), kathmandu, 0,
                            ChartOptions.builder().build()).grahas();
                    for (int n = 0; n < one.grahas().size(); n++) {
                        Sarvatobhadra.GrahaVedha vedha = one.grahas().get(n);
                        same(placed.get(n).graha(), vedha.graha(), "the nine in order");
                        same(Nakshatra.of((int) (placed.get(n).longitudeDeg() * 27 / 360)), vedha.place().nakshatra(),
                                "each transit's star");
                        if (five.contains(vedha.graha())) {
                            same(placed.get(n).speedDegPerDay() < 0, "RETROGRADE".equals(vedha.motion()),
                                    "the sky's motion");
                        }
                        for (Sarvatobhadra.Reach reach : vedha.cells()) {
                            same("STANDS".equals(reach.by()), reach.cell() == null, "a cell unless standing");
                        }
                    }
                    same("FAST", one.grahas().get(0).motion(), "the Sun fast");
                    same("RETROGRADE", one.grahas().get(8).motion(), "Ketu retrograde");
                    same((int) one.points().stream()
                            .filter(p -> five28.contains(p.point()) && !p.malefics().isEmpty()).count(),
                            one.maleficPoints(), "v. 28's five a malefic strikes");
                }
                List<String> given = List.of("RETROGRADE", "MEAN", "FAST", "MEAN", "RETROGRADE");
                Sarvatobhadra asked = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .sarvatobhadra(SarvatobhadraRequest.of(Map.of("instants", instants,
                                "motion", Map.of("GIVEN", given),
                                "name", Map.of("letter", "र", "vowel", "A"),
                                "rules", Map.of("sight", "ALL_THREE"))))
                        .build()).sarvatobhadra().orElseThrow().get(0);
                List<String> motions = new ArrayList<>();
                for (Graha graha : five) {
                    motions.add(asked.grahas().stream().filter(g -> g.graha() == graha).findFirst().orElseThrow()
                            .motion());
                }
                same(given, motions, "the caller's five");
                check(asked.grahas().stream().allMatch(g -> g.lines().size() == 3), "all three lines");
                same(new Sarvatobhadra.Name("र", "A"), asked.nativePoints().name(), "the name");
                same("ALL_THREE", asked.rules().sight(), "the rules read back");
                TeistroException refused = refusal(() -> sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().sarvatobhadra(SarvatobhadraRequest.of(Map.of("instants", List.of())))
                                .build()));
                same("sarvatobhadra.instants", refused.field(), "a refusal names its field");
            }
        });

        tests.put("a chart reads its tithi praveshas", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                double instant = 2_447_995.489_583_333_5;
                check(sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder().build()).tithiPravesha()
                        .isEmpty(), "none unless asked");
                java.util.function.ToDoubleFunction<Chart> elongation = chart -> {
                    double sun = 0;
                    double moon = 0;
                    for (PlacedGraha g : chart.grahas()) {
                        if (g.graha() == Graha.SUN) {
                            sun = g.longitudeDeg();
                        } else if (g.graha() == Graha.MOON) {
                            moon = g.longitudeDeg();
                        }
                    }
                    return ((moon - sun) % 360 + 360) % 360;
                };
                Chart natal = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .tithiPravesha(TithiPraveshaRequest.builder().through(3).build()).build());
                List<TithiPravesha> years = natal.tithiPravesha().orElseThrow();
                same(List.of(1, 2, 3), years.stream().map(TithiPravesha::year).toList(), "a year a row, 1 up");
                double born = elongation.applyAsDouble(natal);
                for (TithiPravesha year : years) {
                    same(TithiRule.NATAL_SIGN, year.rule(), "the default rule");
                    same(year.rule() != year.picked(), year.fellBack(), "fell back when the rules differ");
                    check(Math.abs(year.elongationDeg() - born) < 1e-9, "the birth's elongation");
                    check(Math.abs(year.at() - year.solarReturn()) < 33, "inside the window");
                    check(year.inSign() >= 0 && year.inSign() <= 2, "at most two in the sign");
                    double then = elongation.applyAsDouble(
                            sky.chart().found(year.at(), kathmandu, 20_700, ChartOptions.builder().build()));
                    check(Math.abs(then - born) < 1e-3, "year " + year.year() + " reads back");
                }
                List<TithiPravesha> nearest = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .tithiPravesha(TithiPraveshaRequest.builder().through(3).rule(TithiRule.NEAREST_RETURN)
                                .build())
                        .build()).tithiPravesha().orElseThrow();
                for (TithiPravesha year : nearest) {
                    same(TithiRule.NEAREST_RETURN, year.picked(), "the rival picks itself");
                    check(!year.fellBack(), "the rival never falls back");
                    check(Math.abs(year.at() - year.solarReturn()) < 16, "within a half month");
                }
                TeistroException refused = refusal(() -> sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().tithiPravesha(TithiPraveshaRequest.builder().through(0).build())
                                .build()));
                same("tithiPravesha.through", refused.field(), "a refusal names its field");
            }
        });

        tests.put("a chart reads its month and day charts", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                double instant = 2_447_995.489_583_333_5;
                check(sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder().build()).masaPravesha()
                        .isEmpty(), "none unless asked");
                java.util.function.DoubleUnaryOperator sun = at -> sky.chart()
                        .found(at, kathmandu, 20_700, ChartOptions.builder().build()).grahas().stream()
                        .filter(g -> g.graha() == Graha.SUN).findFirst().orElseThrow().longitudeDeg();
                java.util.function.DoubleBinaryOperator apart = (a, b) -> {
                    double d = ((a - b) % 360 + 360) % 360;
                    return Math.min(d, 360 - d);
                };
                double born = sun.applyAsDouble(instant);
                List<MasaPravesha> months = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .masaPravesha(MasaPraveshaRequest.builder().year(3).build()).build()).masaPravesha()
                        .orElseThrow();
                same(12, months.size(), "twelve months");
                for (MasaPravesha month : months) {
                    same(1, month.day(), "a month as its first day");
                    check(apart.applyAsDouble(month.sunDeg(), born + 30 * (month.month() - 1)) < 1e-9,
                            "month " + month.month() + " a sign on");
                }
                MasaPravesha fifth = months.get(4);
                check(apart.applyAsDouble(sun.applyAsDouble(fifth.at()), fifth.sunDeg()) < 1e-4, "reads back");
                List<MasaPravesha> days = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .masaPravesha(MasaPraveshaRequest.builder().year(3).month(5).build()).build())
                        .masaPravesha().orElseThrow();
                same(30, days.size(), "thirty days");
                same(fifth.at(), days.get(0).at(), "the first day is the month");
                check(apart.applyAsDouble(sun.applyAsDouble(days.get(9).at()), fifth.sunDeg() + 9) < 1e-4,
                        "the tenth day nine degrees on");
                TeistroException refused = refusal(() -> sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().masaPravesha(MasaPraveshaRequest.builder().year(3).month(13).build())
                                .build()));
                same("masaPravesha.month", refused.field(), "a refusal names its field");

                // A place founds each month and reads its lord; the first month's is the year's.
                check(months.get(0).masesha() == null, "no lord without a place");
                YearLord third = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .varsha(VarshaRequest.builder().through(3).place(AnnualPlace.BIRTH).build()).build())
                        .praveshas().get(2).annual().yearLord();
                List<MasaPravesha> lords = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .masaPravesha(MasaPraveshaRequest.builder().year(3).place(AnnualPlace.BIRTH).build()).build())
                        .masaPravesha().orElseThrow();
                same(12, lords.size(), "twelve months");
                same(third.graha(), lords.get(0).masesha().graha(), "the first month's lord is the year's");
                for (MasaPravesha row : lords) {
                    Masesha lord = row.masesha();
                    same(MaseshaReading.CHAIN, lord.reading(), "the verse's own reading");
                    same(lord.chain().graha(), lord.graha(), "the chain's lord");
                    check(lord.chain().claims().stream().allMatch(c -> c.vishwa().total() > 0), "every claim weighed");
                }
                List<MasaPravesha> others = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .masaPravesha(MasaPraveshaRequest.builder().year(3).place(AnnualPlace.BIRTH)
                                .masesha(MaseshaRules.builder().reading(MaseshaReading.LAGNA_LORD).build()).build())
                        .build()).masaPravesha().orElseThrow();
                for (MasaPravesha row : others) {
                    same(row.masesha().bearers().masaLagna(), row.masesha().graha(), "the others' reading");
                }
                // Each month's dasha: the five Huddas of the stronger lord's sign, end to end from the
                // month's opening to the next's.
                check(months.get(0).dasha() == null, "no dasha without a place");
                for (int index = 0; index < lords.size(); index++) {
                    MasaPravesha row = lords.get(index);
                    MasaDasha dasha = row.dasha();
                    MonthBearers bearers = row.masesha().bearers();
                    same(dasha.office() == MonthOffice.MUNTHA ? bearers.muntha() : bearers.masaLagna(),
                            dasha.graha(), "the stronger lord's");
                    same(30, dasha.periods().stream().mapToInt(MasaDashaPeriod::degrees).sum(), "thirty degrees");
                    same(row.at(), dasha.periods().get(0).starts(), "from the month's opening");
                    if (index < 11) {
                        check(Math.abs(dasha.periods().get(4).ends() - lords.get(index + 1).at()) < 1e-6,
                                "ends as the next opens");
                    }
                }
                MasaDasha civil = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .masaPravesha(MasaPraveshaRequest.builder().year(3).place(AnnualPlace.BIRTH)
                                .dasha(MasaDashaRules.builder().clock(MonthClock.DAYS).build()).build())
                        .build()).masaPravesha().orElseThrow().get(0).dasha();
                same(MonthClock.DAYS, civil.rules().clock(), "the clock asked for");
                same(MasaDashaSign.OCCUPIED, civil.rules().sign(), "the default sign named");
                check(Math.abs(civil.periods().get(4).ends() - civil.periods().get(0).starts() - 30) < 1e-9,
                        "thirty civil days");
                // Beside a month, a place founds each day and reads its lord; the first day's is the month's.
                List<MasaPravesha> daily = sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().masaPravesha(MasaPraveshaRequest.builder().year(3).month(2)
                                .place(AnnualPlace.BIRTH).build()).build()).masaPravesha().orElseThrow();
                same(30, daily.size(), "thirty days");
                same(lords.get(1).masesha().graha(), daily.get(0).dinesha().graha(), "the first day's lord is the month's");
                for (MasaPravesha row : daily) {
                    check(row.masesha() == null, "a day carries no month's lord");
                    same(row.dinesha().chain().graha(), row.dinesha().graha(), "the chain's lord");
                    same(lords.get(1).masesha().bearers().masaLagna(), row.dinesha().bearers().masaLagna(),
                            "the month lagna's lord");
                    // Each day's results beside its lord: the four lords the day's, the year's,
                    // the month's and the Muntha's.
                    DinaPhala results = row.dayResults();
                    same(12, results.houses().size(), "twelve houses of the day");
                    same(List.of(row.dinesha().graha(), third.graha(), lords.get(1).masesha().graha(),
                            row.dinesha().bearers().muntha()),
                            results.lords().stream().map(DayLordPlace::graha).toList(), "the day's four lords");
                }
                check(daily.stream().map(row -> row.dayResults().moonState()).distinct().count() > 1,
                        "the Moon moves through her states");
                same(30, sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().masaPravesha(MasaPraveshaRequest.builder().year(3).month(2)
                                .place(AnnualPlace.BIRTH)
                                .results(MasaPhalaRules.builder().kshina(KshinaRule.DARK_ELEVENTH_TO_NEW_MOON).build())
                                .build()).build()).masaPravesha().orElseThrow().size(), "the waning Moon read otherwise");

                // Each month's results beside its lord: twelve houses, five lords.
                check(months.get(0).results() == null, "no results without a place");
                for (MasaPravesha row : lords) {
                    MasaPhala results = row.results();
                    same(12, results.houses().size(), "twelve houses");
                    same(List.of(MonthLord.values()), results.lords().stream().map(MonthLordPlace::office).toList(),
                            "the five lords in order");
                    same(row.masesha().graha(), results.lords().get(1).graha(), "the Masesha");
                    same(third.graha(), results.lords().get(2).graha(), "the year lord read on the year chart");
                    same(row.masesha().bearers().masaLagna(), results.lords().get(3).graha(), "the month lagna's lord");
                }
                TeistroException floors = refusal(() -> sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().masaPravesha(MasaPraveshaRequest.builder().year(3)
                                .place(AnnualPlace.BIRTH)
                                .results(MasaPhalaRules.builder().weakBelow(9 * 3600).strongFrom(3600).build())
                                .build()).build()));
                same("masaPravesha.results.strongFrom", floors.field(), "floors refused by their wire name");
            }
        });

        tests.put("a chart carries its aspect configurations", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("western-tropical-default")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer palace = new Observer(new Longitude(-0.142), new Latitude(51.501), new Altitude(0));
                double birth = 2_393_783.95;
                check(sky.chart().found(birth, palace, 0, ChartOptions.builder().build()).westernConfigurations()
                        .isEmpty(), "none unless asked");
                Chart chart = sky.chart().found(birth, palace, 0, ChartOptions.builder().outerPlanets(true)
                        .westernAspects(WesternAspectRequest.of(Map.of()))
                        .westernConfigurations(ConfigurationRequest.builder().build()).build());
                List<WesternConfiguration> shapes = chart.westernConfigurations().orElseThrow();
                // Edward VII's two T-squares, as the SDK's own test pins them.
                same(List.of(
                        new WesternConfiguration(WesternConfigurationKind.T_SQUARE,
                                List.of(Graha.MOON, Graha.JUPITER, Graha.URANUS), Graha.JUPITER, null,
                                shapes.get(0).widestFromExactDeg(), List.of()),
                        new WesternConfiguration(WesternConfigurationKind.T_SQUARE,
                                List.of(Graha.MARS, Graha.VENUS, Graha.PLUTO), Graha.MARS, null,
                                shapes.get(1).widestFromExactDeg(), List.of())), shapes, "his two T-squares");
                List<WesternAspectRow> rows = chart.westernAspects().orElseThrow();
                java.util.function.BiPredicate<Graha, Graha> square = (a, b) -> rows.stream().anyMatch(row ->
                        row.aspect() == WesternAspect.SQUARE && java.util.Set.of(row.first(), row.second()).equals(java.util.Set.of(a, b)));
                for (WesternConfiguration shape : shapes) {
                    List<Graha> ends = shape.bodies().stream().filter(g -> g != shape.apex()).toList();
                    check(square.test(shape.apex(), ends.get(0)) && square.test(shape.apex(), ends.get(1)),
                            "the apex square to both ends");
                    check(shape.widestFromExactDeg() > 0 && shape.widestFromExactDeg() <= 10, "inside the orbs");
                }
                TeistroException refused = refusal(() -> sky.chart().found(birth, palace, 0, ChartOptions.builder()
                        .westernConfigurations(ConfigurationRequest.builder().stelliumLeast(2).build()).build()));
                same("westernConfigurations.stelliumLeast", refused.field(), "a refusal names its field");
            }
        });

        tests.put("a chart writes its dossier", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                double instant = 2_447_995.489_583_333_5;
                check(sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder().build()).dossier()
                        .isEmpty(), "none unless asked");
                DossierRequest asked = DossierRequest.builder().sections(List.of("CHART", "GRAHAS", "SHADBALA"))
                        .build();
                String text = sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().dossier(asked).build()).dossier().orElseThrow();
                check(text.matches("(?s)# teistro dossier \\d+\n== LEGEND ==\n.*"), "the format line, then the legend");
                List<String> banners = text.lines().filter(line -> line.startsWith("== "))
                        .map(line -> line.substring(3, line.length() - 3)).toList();
                same(List.of("LEGEND", "CHART", "GRAHAS", "SHADBALA"), banners, "the record widened the request");
                check(text.contains("+05:45"), "the request's clock");
                same(text, sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().dossier(asked).build()).dossier().orElseThrow(), "the same bytes");
                TeistroException refused = refusal(() -> sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().dossier(DossierRequest.builder().sections(List.of("DASHAS")).build())
                                .build()));
                same("dossier.sections[0]", refused.field(), "a refusal names its index");
            }
        });

        tests.put("a chart carries its Lal Kitab", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                double instant = 2_447_995.489_583_333_5;
                check(sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder().build()).lalkitab()
                        .isEmpty(), "none unless asked");
                LalKitab plain = sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().lalkitab(LalKitabRequest.of(Map.of())).build()).lalkitab().orElseThrow();
                same(new LalKitab.Cycle(Graha.SATURN, 1), plain.cycle(), "the book's general table");
                check(plain.year() == null, "no year unless asked");
                same(9, plain.reading().planets().size(), "nine planets");
                same(1, plain.periods().get(0).from(), "the cycle from the first year");
                same(120, plain.periods().get(plain.periods().size() - 1).to(), "to the 120th");
                List<List<Integer>> rows = new ArrayList<>();
                for (int y = 0; y < 120; y++) {
                    List<Integer> row = new ArrayList<>();
                    for (int h = 0; h < 12; h++) {
                        row.add((h + y) % 12 + 1);
                    }
                    rows.add(row);
                }
                LalKitab read = sky.chart().found(instant, kathmandu, 20_700, ChartOptions.builder()
                        .lalkitab(LalKitabRequest.of(Map.of("cycle", Map.of("planet", Graha.VENUS, "year", 17), "year", 43,
                                "varshphal", Map.of("rows", rows))))
                        .build()).lalkitab().orElseThrow();
                same(Graha.JUPITER, read.year().ruler(), "the year's ruler");
                same(List.of(Graha.KETU, Graha.JUPITER, Graha.SUN), read.year().thirds(), "its thirds");
                List<LalKitab.Planet> natal = read.reading().planets();
                List<LalKitab.Planet> moved = read.year().annual().planets();
                for (int n = 0; n < natal.size(); n++) {
                    same((natal.get(n).house() + 41) % 12 + 1, moved.get(n).house(), "the annual teva's house");
                }
                TeistroException refused = refusal(() -> sky.chart().found(instant, kathmandu, 20_700,
                        ChartOptions.builder().lalkitab(LalKitabRequest.of(Map.of("year", 121))).build()));
                same("lalkitab.year", refused.field(), "named by its record");
            }
        });

        tests.put("a chart carries its sthira karakas and karaka bhavas", () -> {
            // BPHS ch. 32 vv. 18 to 24 as 03-design/jaimini-significators.md §7
            // tabulates them: the table's order, the verse's candidates, a
            // pair's stronger chosen and saying how, each house from its graha.
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                List<Signification> significations = List.of(Signification.FATHER, Signification.MOTHER,
                        Signification.SISTER, Signification.WIFES_BROTHER, Signification.YOUNGER_BROTHER,
                        Signification.MATERNAL_RELATIVES, Signification.MATERNAL_UNCLE,
                        Signification.PATERNAL_GRANDFATHER, Signification.HUSBAND, Signification.SON);
                List<List<Graha>> candidates = List.of(List.of(Graha.SUN, Graha.VENUS),
                        List.of(Graha.MOON, Graha.MARS), List.of(Graha.MARS), List.of(Graha.MARS),
                        List.of(Graha.MARS), List.of(Graha.MERCURY), List.of(Graha.MERCURY), List.of(Graha.JUPITER),
                        List.of(Graha.VENUS), List.of(Graha.SATURN));
                List<Graha> from = List.of(Graha.SUN, Graha.MOON, Graha.MARS, Graha.MERCURY, Graha.JUPITER,
                        Graha.VENUS, Graha.SATURN);
                List<Integer> houses = List.of(9, 4, 3, 6, 5, 7, 8);
                List<Signification> shown = List.of(Signification.FATHER, Signification.MOTHER, Signification.BROTHER,
                        Signification.MATERNAL_UNCLE, Signification.SON, Signification.WIFE, Signification.DEATH);
                java.util.Set<ChosenBy> chosen = new java.util.HashSet<>();
                for (int step = 0; step < 40; step += 1) {
                    Chart chart = sky.chart().found(2_451_545.0 + step * 2.9, kathmandu, 20700,
                            ChartOptions.builder().jaimini(true).build());
                    JaiminiReading reading = chart.jaimini().orElseThrow();
                    same(significations, reading.sthiraKarakas().stream().map(SthiraKaraka::signification).toList(),
                            "the table's order");
                    same(candidates, reading.sthiraKarakas().stream().map(SthiraKaraka::candidates).toList(),
                            "the verse's candidates");
                    for (SthiraKaraka k : reading.sthiraKarakas()) {
                        check(k.candidates().contains(k.graha()), k.signification() + ": one of its candidates");
                        check((k.chosenBy() == ChosenBy.ALONE) == (k.candidates().size() == 1),
                                k.signification() + ": alone exactly when the verse names one");
                        if (k.candidates().size() == 2) {
                            chosen.add(k.chosenBy());
                        }
                    }
                    same(from, reading.karakaBhavas().stream().map(KarakaBhava::graha).toList(), "counted from");
                    same(houses, reading.karakaBhavas().stream().map(KarakaBhava::house).toList(), "the houses");
                    same(shown, reading.karakaBhavas().stream().map(KarakaBhava::signification).toList(), "shown");
                    for (KarakaBhava b : reading.karakaBhavas()) {
                        int own = (int) Math.floor(chart.grahas().get(b.graha().id()).longitudeDeg() / 30);
                        same((own + b.house() - 1) % 12, b.sign().id(), b.graha() + "'s house " + b.house());
                    }
                }
                check(chosen.contains(ChosenBy.SIGN) && chosen.size() > 1, "a pair parted more ways than one: " + chosen);
            }
        });

        tests.put("every reading a chart was asked for reads back", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                ChartOptions everything = ChartOptions.builder().state(true).aspects(true).points(true).houses(true)
                        .ashtakavarga(true).vimshopaka(true).vaiseshikamsa(true).dashaPhala(true).jaimini(true)
                        .avakahada(true).moment(true).outerPlanets(true).shadbala(true).bhavaBala(true)
                        .vargas(Varga.D9).dashas(DashaSystem.VIMSHOTTARI).remedies(RemedyRequest.of(Map.of()))
                        .fortitudes(FortitudeRequest.of(Map.of())).lots(LotRequest.of(Map.of())).westernAspects(WesternAspectRequest.of(Map.of()))
                        .westernHouses(HouseRequest.of(Map.of())).antiscia(AntisciaRequest.of(Map.of())).midpoints(MidpointRequest.of(Map.of())).parallels(ParallelRequest.of(Map.of()))
                        .build();
                ChartBatch batch = sky.chart().foundMany(new double[] {2_447_995.489_583_333_5, 2_451_545.0},
                        kathmandu, 20_700, everything);
                for (Chart chart : batch) {
                    same(9, chart.grahas().size(), "nine grahas");
                    same(12, chart.houses().size(), "twelve bhavas");
                    same(12, chart.chalit().size(), "twelve chalit bhavas");
                    same(9, chart.states().size(), "a state per graha");
                    for (GrahaState state : chart.states()) {
                        // The nine have pushkara answers; Ketu alone of them no marana karaka sthana.
                        check(state.pushkaraNavamsha() != null && state.pushkaraBhaga() != null,
                                state.graha() + "'s pushkara answers");
                        same(state.graha() == Graha.KETU, state.maranaKarakaSthana() == null,
                                state.graha() + "'s marana karaka sthana");
                    }
                    check(!chart.points().isEmpty(), "the derived points");
                    check(!chart.aspects().isEmpty(), "the drishti");
                    same(7 * 8, chart.sphutaDrishti().size(), "the seven's sphuta drishti on the eight others");
                    check(chart.sphutaDrishti().stream().allMatch(g -> g.virupas() >= 0 && g.virupas() < 90),
                            "a sphuta drishti in virupas");
                    same(9, chart.rashiDrishti().size(), "each body's rashi drishti");
                    check(chart.rashiDrishti().stream().allMatch(r -> r.signs().size() == 3), "three signs a body");
                    check(!chart.bhavas().isEmpty(), "the served houses");
                    check(!chart.outer().isEmpty(), "the outer planets");
                    same(1, chart.vargas().size(), "the navamsha asked for");
                    same(1, chart.dashas().size(), "the Vimshottari asked for");
                    check(chart.ashtakavarga().isPresent(), "the ashtakavarga");
                    check(chart.vimshopaka().isPresent(), "the vimshopaka");
                    check(chart.vaiseshikamsa().isPresent(), "the vaiseshikamsa");
                    check(chart.dashaPhala().isPresent(), "the dasha phala");
                    check(chart.jaimini().isPresent(), "the jaimini reading");
                    check(chart.avakahada().isPresent(), "the avakahada");
                    Avakahada birth = chart.avakahada().orElseThrow();
                    int[] counts = {1, 5, 9, 2, 6, 10, 3, 7, 4, 8, 11, 12};
                    int at = birth.rashi().id();
                    same(Rashi.of((at + counts[at] - 1) % 12), birth.ghata().chandra(),
                            "the ghata Moon, Muhurta Chintamani's count from the Moon's sign (C758)");
                    int star = birth.nakshatra().id();
                    Paya byStar = star >= 5 && star <= 16 ? Paya.RAJATA
                            : star >= 17 && star <= 23 ? Paya.SUVARNA
                            : star >= 2 && star <= 4 ? Paya.LOHA : Paya.TAMRA;
                    same(byStar, birth.payaByNakshatra(), "the paya by star, the panchang's four runs (C1106)");
                    check(birth.payaByHouse() != Paya.UNKNOWN, "the paya by house, read from the lagna (C1105)");
                    check(chart.moment().isPresent(), "the moment");
                    check(chart.shadbala().isPresent(), "the shadbala");
                    check(chart.bhavaBala().isPresent(), "the bhava bala");
                    check(chart.kp().isEmpty(), "KP needs its own ayanamsha, and was not asked");
                    check(chart.remedies().isPresent(), "the remedies");
                    check(chart.fortitudes().isPresent(), "the fortitudes");
                    check(chart.lots().isPresent(), "the lots");
                    check(chart.westernAspects().isPresent(), "the western aspects");
                    check(chart.westernHouses().isPresent(), "the western houses");
                    check(chart.antiscia().isPresent(), "the antiscia");
                    check(chart.midpoints().isPresent(), "the midpoints");
                    check(chart.parallels().isPresent(), "the parallels");
                    check(chart.prashna().isEmpty() && chart.matching().isEmpty() && chart.synastry().isEmpty()
                            && chart.rectification().isEmpty(), "what was not asked is empty");
                    check(chart.hits().isEmpty() && chart.gochar().isEmpty() && chart.drawings().isEmpty(),
                            "and every list not asked for is empty");
                    same(chart.states(), chart.states(), "read twice, the same");
                    check(chart.timing() != null && chart.day() != null, "the timing and the day");
                }
                same(Graha.SUN, batch.get(0).grahas().get(0).graha(), "the Sun first");
            }
        });

        tests.put("a chart places the Black Moon Lilith its request names", () -> {
            try (Context western = teistro.context(ContextOptions.builder().profile("western-tropical-default")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer london = new Observer(new Longitude(0), new Latitude(51.5), new Altitude(0));
                Chart plain = western.chart().found(2_451_545.0, london, 0, ChartOptions.none());
                check(plain.lilith().isEmpty(), "none unless the request names one");
                Chart founded = western.chart().found(2_451_545.0, london, 0,
                        ChartOptions.builder().lilith(Lilith.MEAN).build());
                LilithPosition mean = founded.lilith().orElseThrow();
                // ELP2000-82B's mean perigee at J2000 is 83.3532°, so the apogee
                // stands half a circle on, in Sagittarius (Meeus, ch. 47).
                same(Lilith.MEAN, mean.apogee(), "the mean apogee");
                check(mean.longitudeDeg() > 263 && mean.longitudeDeg() < 264, "in Sagittarius: " + mean.longitudeDeg());
                // The latitude is the frame's rounding, a ten-billionth of a degree.
                check(Math.abs(mean.latitudeDeg()) < 1e-6 && mean.distanceAu() == 0, "on the ecliptic, no distance");
                check(!mean.retrograde(), "direct");
                check(mean.house().bhava() >= 1 && mean.house().bhava() <= 12, "in a bhava");
                same(plain.grahas(), founded.grahas(), "the nine as they were, to the bit");
                LilithPosition osculating = western.chart().found(2_451_545.0, london, 0,
                        ChartOptions.builder().lilith(Lilith.OSCULATING).build()).lilith().orElseThrow();
                same(Lilith.OSCULATING, osculating.apogee(), "the osculating apogee");
                check(osculating.distanceAu() > 0.0026, "the far end of the ellipse");
                // The two apogees part by no more than about thirty degrees.
                double apart = Math.abs((osculating.longitudeDeg() - mean.longitudeDeg() + 540) % 360 - 180);
                check(apart < 31, "within a month of the mean: " + apart);
                check(refused(() -> ChartOptions.builder().lilith(Lilith.NONE).build(), western, london).getMessage()
                        .contains("lilith"), "NONE is refused naming lilith");
            }
        });

        tests.put("a chart's progressions carry their parallels when the window asks them", () -> {
            try (Context leo = teistro.context(ContextOptions.builder().profile("western-tropical-default")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer london = new Observer(new Longitude(0), new Latitude(51.5), new Altitude(0));
                double birth = 2_400_629.742_361_111;
                // Jupiter "has moved to the parallel of the radical Sun" (p. 33):
                // within Leo's degree as his year opens, and separating.
                Map<String, Object> window = new java.util.HashMap<>(Map.of("from", 2_417_523.5, "to", 2_417_888.5,
                        "grahas", List.of("JUPITER"), "points", List.of(Map.of("point", "GRAHA", "graha", "SUN"))));
                Progressions plain = leo.chart().found(birth, london, 0, ChartOptions.builder()
                        .progressions(ProgressionsRequest.of(Map.of("contacts", window))).build())
                        .progressions().orElseThrow();
                check(plain.parallels() == null, "no parallels unless the window asks them");
                window.put("parallels", Map.of());
                Progressions read = leo.chart().found(birth, london, 0, ChartOptions.builder()
                        .progressions(ProgressionsRequest.of(Map.of("contacts", window))).build())
                        .progressions().orElseThrow();
                same(1, read.parallels().size(), "one parallel");
                ProgressedParallel parallel = read.parallels().get(0);
                same(Graha.JUPITER, parallel.graha(), "the progressed planet");
                same(new NatalPoint("GRAHA", Graha.SUN), parallel.to(), "the radical Sun");
                check(parallel.enters() == null, "in force as the window opens");
                same(2_417_523.5, parallel.closest(), "closest as the window opens");
                check(!parallel.contrary() && parallel.closestDeg() < 1, "within the degree, the same side");
                check(read.mutual() == null, "no mutual contacts unless asked");
                // The progressed Moon quincunx the progressed Venus (p. 41,
                // "P. to P."), July 1907 by Leo's month for each degree.
                Progressions pp = leo.chart().found(birth, london, 0, ChartOptions.builder()
                        .progressions(ProgressionsRequest.of(Map.of("contacts", Map.of("from", 2_417_484.5,
                                "to", 2_417_941.5, "grahas", List.of("MOON", "VENUS"), "aspects", List.of(150),
                                "mutual", true)))).build())
                        .progressions().orElseThrow();
                same(1, pp.mutual().size(), "one mutual contact");
                MutualContact venus = pp.mutual().get(0);
                same(Graha.MOON, venus.first(), "the Moon first");
                same(Graha.VENUS, venus.second(), "Venus second");
                same(150, venus.angle(), "the quincunx");
                check(venus.life() >= 2_417_712.5 && venus.life() < 2_417_773.5, "in Leo's July");
            }
        });

        tests.put("a chart founded under KP's ayanamsha carries its KP reading", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("kp-default")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                Chart chart = sky.chart().found(2_447_995.489_583_333_5, kathmandu, 20_700,
                        ChartOptions.builder().kp(KpRequest.of(Map.of())).build());
                check(chart.kp().isPresent(), "the KP reading");
            }
        });

        tests.put("a chart read as a birth time to rectify carries each reading asked, and only those", () -> {
            try (Context sky = context(teistro)) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                Map<String, Object> asked = Map.of(
                        "purify", Map.of("minutes", 20),
                        "conception", Map.of(),
                        "circumstance", Map.of("facts", Map.of("fatherPresent", false)),
                        "baseline", Map.of("uncertaintyMinutes", 30, "sex", "MALE", "events", List.of(
                                Map.of("kind", "MARRIAGE", "on", 2_469_000.5),
                                Map.of("kind", "ACCIDENT", "on", 2_471_000.5, "heldOut", true))),
                        "svarodaya", Map.of("minutes", 20));
                Rectification read = sky.chart().found(2_460_482.5, kathmandu, 20_700,
                        ChartOptions.builder().rectification(RectificationRequest.of(asked)).build()).rectification().orElseThrow();
                Purified purified = read.purified().orElseThrow();
                check(!purified.intervals().isEmpty(), "the purifier leaves a run standing");
                Purified.Clause clause = purified.intervals().get(0).verdict().clauses().get(0);
                same("PRANAPADA", clause.purifier(), "the pranapada judged first");
                check(clause.sign().fullKey().startsWith("rashi."), "a clause's sign is a rashi");
                Conception conception = read.conception().orElseThrow();
                check(conception.moon().moonSign().fullKey().startsWith("rashi."), "the Moon's sign is a rashi");
                check(conception.moon().predicted().nakshatra().isPresent(),
                        "the default count predicts a nakshatra");
                Circumstance circumstance = read.circumstance().orElseThrow();
                same(7, circumstance.sky().grahasDeg().size(), "the seven grahas' longitudes");
                check(circumstance.presentation().lord().fullKey().startsWith("graha."), "the lagna's lord");
                same("FATHER", circumstance.weights().get(0).indication(), "the one fact given, weighed");
                BaselineRectification baseline = read.baseline().orElseThrow();
                check(baseline.candidates().get(0).lagnaNakshatra().fullKey().startsWith("nakshatra."),
                        "a candidate's nakshatra");
                same(1, baseline.holdOut().size(), "the held-out event, tested");
                List<String> kinds = new ArrayList<>();
                for (BaselineRectification.Stage stage : baseline.stages()) {
                    for (BaselineNote note : stage.notes()) {
                        switch (note) {
                            case BaselineNote.TattvaSex sex -> same("MALE", sex.sex(), "the sex asked");
                            case BaselineNote.ReportedTime time ->
                                    same(30.0, time.uncertaintyMinutes(), "the uncertainty asked");
                            case BaselineNote.EventFit fit -> {
                                check(fit.id().isEmpty(), "an event given no name has none");
                                check(fit.lords().stream().allMatch(g -> g.fullKey().startsWith("graha.")),
                                        "the period lords are grahas");
                            }
                        }
                        kinds.add(note.kind());
                    }
                }
                same(List.of("TATTVA_SEX", "REPORTED_TIME", "EVENT_FIT"), kinds, "a note of each kind");
                SvarodayaAround svarodaya = read.svarodaya().orElseThrow();
                List<SvarodayaAround.Run> runs = svarodaya.runs();
                check(!runs.isEmpty(), "the window's runs");
                check(Math.abs(runs.get(0).from() - (2_460_482.5 - 20.0 / 1440.0)) < 1e-9,
                        "the runs start at the window's start");
                check(Math.abs(runs.get(runs.size() - 1).to() - (2_460_482.5 + 20.0 / 1440.0)) < 1e-9,
                        "and end at its end");
                for (int k = 1; k < runs.size(); k += 1) {
                    same(runs.get(k - 1).to(), runs.get(k).from(), "each run starts where the last ended");
                }
                SvarodayaAround.Run now = svarodaya.at().run();
                check(now.from() <= 2_460_482.5 && 2_460_482.5 < now.to(), "the chart's instant falls in its run");
                check(svarodaya.at().tithi().fullKey().startsWith("tithi."), "the sunrise's tithi is a tithi");
                same(now.nadi().equals("MOON") ? Sex.FEMALE : Sex.MALE, now.sex(), "the nadi gives the sex");
                same(2, svarodaya.at().junctions().size(), "the turn's two junctions");

                Rectification moved = sky.chart().found(2_460_482.5, kathmandu, 20_700,
                        ChartOptions.builder().rectification(RectificationRequest.of(Map.of("sensitivity",
                                Map.of("minutes", 90, "dasha", Map.of("at", 2_470_482.5))))).build())
                        .rectification().orElseThrow();
                Sensitivity se = moved.sensitivity().orElseThrow();
                same(2_460_482.5, se.birth(), "the chart's instant");
                same(Varga.D9, se.vargas().get(0).varga(), "the D9 first");
                same(Varga.D10, se.vargas().get(1).varga(), "then the D10");
                check(se.cusps().isEmpty() || se.cusps().size() == 12, "twelve middles or none");
                same(DashaSystem.VIMSHOTTARI, se.dasha().orElseThrow().system(), "the default system");
                check(se.moonPada().value().pada() >= 1 && se.moonPada().value().pada() <= 4, "a pada is 1 to 4");
                double second = 1.0 / 86_400.0;
                java.util.function.DoubleFunction<Rashi> signAt = at -> Rashi.of((int) Math.floor(
                        sky.chart().found(at, kathmandu, 20_700, ChartOptions.none()).lagnaDeg() / 30));
                Sensitivity.Fact<Rashi> lagna = se.lagnaSign();
                check(lagna.earlier().isPresent() || lagna.later().isPresent(), "the lagna changes within the span");
                lagna.earlier().ifPresent(change -> {
                    same(lagna.value(), signAt.apply(change.at() + second), "a second inside, the birth's sign");
                    same(change.to(), signAt.apply(change.at() - second), "a second past, what it becomes");
                });
                lagna.later().ifPresent(change -> {
                    same(lagna.value(), signAt.apply(change.at() - second), "a second inside, the birth's sign");
                    same(change.to(), signAt.apply(change.at() + second), "a second past, what it becomes");
                });

                Rectification alone = sky.chart().found(2_460_482.5, kathmandu, 20_700,
                        ChartOptions.builder().rectification(RectificationRequest.of(Map.of("purify", Map.of("minutes", 20)))).build())
                        .rectification().orElseThrow();
                check(alone.purified().isPresent(), "the purifier asked");
                check(alone.conception().isEmpty() && alone.circumstance().isEmpty() && alone.baseline().isEmpty()
                        && alone.svarodaya().isEmpty(),
                        "what was not asked is empty");
            }
        });

        tests.put("a child is named by the cakra, and a name book suggested from", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                List<PadaSyllable> makara = sky.naming().syllables(
                        SyllablesOf.of(Map.of("of", "RASHI", "rashi", "CAPRICORN")), null);
                same(13, makara.size(), "Makara's nine padas and Abhijit's four");
                same(4L, makara.stream().filter(one -> one.pada() == null).count(), "Abhijit's rows are no pada");
                Birth ardra = Birth.of(Map.of("nakshatra", "ARDRA", "pada", 3));
                List<NameRead> read = sky.naming().read(List.of("राम", "ऐश्वर्य"), null);
                check(read.get(0).refused() == null && read.get(0).reading().readings().size() == 1, "राम is read");
                same("naming.names[1]", read.get(1).refused().field(), "ऐ is refused on its own row");
                List<NameChecked> checked = sky.naming().check(List.of("चूडामणि"), ardra, null);
                same(false, checked.get(0).check().samePada(), "चू is Ashwini's, not Ardra's");
                same(Deity.AGNI, sky.naming().of(Birth.of(Map.of("nakshatra", "KRITTIKA", "pada", 1)), null).deity(),
                        "Krittika's deity");
                Book book = Book.of(Map.of("names", List.of(Map.of("devanagari", "गणेश", "sex", "MALE"),
                        Map.of("devanagari", "गीता", "sex", "FEMALE"))));
                LoadedBook loaded = sky.naming().load(book);
                check(loaded.book().matches("[0-9a-f]{64}") && loaded.names() == 2 && loaded.refused().isEmpty(),
                        "a book loaded");
                SuggestFilter girls = SuggestFilter.of(Map.of("sex", "FEMALE"));
                Suggestions byId = sky.naming().suggest(loaded.book(), ardra, girls, null);
                same(List.of(1), byId.names().stream().map(Suggested::index).toList(), "गीता alone, by the substitute");
                same(InitialBy.SUBSTITUTE, byId.names().get(0).by(), "ग stands in for ङ");
                same(byId, sky.naming().suggest(book, ardra, girls, null), "a book carried whole answers alike");
                same("naming.bookId", refusal(() -> sky.naming().suggest("0".repeat(64), ardra, null, null)).field(),
                        "a book this context never loaded");
                same("naming.birth.pada", refusal(() -> sky.naming().of(
                        Birth.of(Map.of("nakshatra", "KRITTIKA", "pada", 5)), null)).field(), "a fifth pada");
                same("naming.book.names[0].devanagari", refusal(() -> sky.naming().load(
                        Book.of(Map.of("names", List.of(Map.of("devanagari", "Ram")))))).field(),
                        "a name with no Devanagari refuses the book");
            }
        });

        tests.put("any record is answered by its name, brief, full or masked (C1260)", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                SankalpaRequest sankalpa = SankalpaRequest.of(Json.read("{\"at\": 2461055.59375, "
                        + "\"latitudeDeg\": 27.7172, \"longitudeDeg\": 85.324, \"altitudeM\": 1400, "
                        + "\"utcOffsetSeconds\": 20700, \"ayana\": \"TROPICAL\"}"));
                Map<?, ?> full = (Map<?, ?>) sky.record(Requests.ALMANAC_SANKALPA, sankalpa);
                Map<?, ?> provenance = (Map<?, ?>) full.get("provenance");
                check(provenance.containsKey("input_hash") && !full.containsKey("detail"), "the full answer");
                Map<?, ?> brief = (Map<?, ?>) sky.record(Requests.ALMANAC_SANKALPA, sankalpa, Detail.BRIEF);
                Map<?, ?> briefProvenance = (Map<?, ?>) brief.get("provenance");
                same("brief", brief.get("detail"), "a brief answer says so");
                same(provenance.get("answer_key"), briefProvenance.get("answer_key"), "one answer key");
                check(!briefProvenance.containsKey("input_hash"), "no hash a brief reader cannot check");
                Map<?, ?> masked = (Map<?, ?>) sky.record(Requests.ALMANAC_SANKALPA, sankalpa, List.of("tithi"));
                same(Map.of("tithi", ((Map<?, ?>) full.get("value")).get("tithi")), masked.get("value"),
                        "the field named, the full answer's own");
                same(List.of("tithi"), masked.get("fields"), "the mask, echoed");
                CalendarAsked convert = CalendarAsked.of(Json.read(
                        "{\"date\": {\"year\": 2026, \"month\": 10, \"day\": 10}, \"into\": \"calendar.BIKRAM_SAMBAT\"}"));
                same(Map.of("weekday", "SATURDAY"),
                        sky.record(Requests.CALENDAR_CONVERT, convert, List.of("weekday")),
                        "a record that seals nothing answers its value alone");
                TeistroException unknown = refusal(
                        () -> sky.record(Requests.ALMANAC_SANKALPA, sankalpa, List.of("tithi", "tithii")));
                same(Status.INVALID_ARG, unknown.status(), "an unknown path is refused");
                same("fields[1]", unknown.field(), "by its place in the mask");
            }
        });

        tests.put("a stored baseline settings snapshot translates into the contexts it opens", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.NONE).build())) {
                Map<?, ?> translated = (Map<?, ?>) sky.recordedSettings(
                        Map.of("ayanamsaId", 3, "houseSystem", "placidus", "engineVersion", "1.8.0"));
                Map<?, ?> natal = (Map<?, ?>) translated.get("natal");
                same("conformance-baseline", natal.get("profile"), "the natal profile");
                same("kp-default", ((Map<?, ?>) translated.get("kp")).get("profile"), "the KP profile");
                Map<?, ?> settings = (Map<?, ?>) natal.get("settings");
                same("PLACIDUS", ((Map<?, ?>) settings.get("houses")).get("placement_system"), "the house system");
                check(translated.get("ephemeris") == null && translated.get("locale") == null,
                        "no ephemeris and no locale asked");
                same("engineVersion", ((Map<?, ?>) ((List<?>) translated.get("notes")).get(0)).get("field"),
                        "the version, set aside");
                same("SURYA_SIDDHANTA", ((Map<?, ?>) sky.recordedSettings(Map.of("siddhanta", "surya")))
                        .get("ephemeris"), "the text's ephemeris");
                TeistroException bija = refusal(() -> sky.recordedSettings(Map.of("suryaBija", true)));
                same(Status.UNSUPPORTED, bija.status(), "a decision is unsupported");
                same("snapshot.suryaBija", bija.field(), "naming its field");
                same("C777", bija.hint(), "and its crux");
                same("snapshot.nodeType", refusal(() -> sky.recordedSettings(Map.of("nodeType", "osculating")))
                        .field(), "a value the table lacks names its field");
            }
        });

        tests.put("a birth star reads into its navatara chakra without a sky", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                List<NavataraRow> chakra = sky.almanac().navatara(Nakshatra.ASHWINI);
                same(27, chakra.size(), "every star once");
                // Raman, Muhurtha ch. III: from Ashwini, Shravana is the 22nd, Kshema.
                same(new NavataraRow(Nakshatra.SHRAVANA, 22, com.teispace.teistro.request.Tara.KSHEMA, 3, null),
                        chakra.get(21), "Raman's example");
                // Muhurta Chintamani, Nakshatra-prakarana v. 43: the special stars.
                List<String> special = new ArrayList<>();
                for (NavataraRow row : chakra) {
                    if (row.special() != null) {
                        special.add(row.count() + " " + row.nakshatra().key() + " " + row.special().key());
                    }
                }
                same(List.of("1 ASHWINI JANMA", "10 MAGHA KARMA", "16 VISHAKHA SANGHATIKA", "18 JYESHTHA SAMUDAYA",
                        "23 DHANISHTHA VAINASHIKA", "25 PURVA_BHADRAPADA MANASA"), special, "the verse's counts");
                same("birth", refusal(() -> sky.almanac().navatara(null)).field(), "a null star is refused");
            }
        });

        tests.put("a month of cells is its days' own", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                // October 2026 at Kathmandu (03-design/month-cells.md).
                DayCells month = sky.almanac().cells(com.teispace.teistro.request.CellsRequest.builder()
                        .first(new com.teispace.teistro.request.DayAsked(1, 10, 2026))
                        .last(new com.teispace.teistro.request.DayAsked(31, 10, 2026))
                        .latitudeDeg(27.7172).longitudeDeg(85.324).altitudeM(1400)
                        .utcOffsetSeconds(20_700).build());
                same(31, month.cells().size(), "a cell a date");
                check(month.observances().isEmpty(), "no festivals unless asked");
                for (int i = 1; i < month.cells().size(); i++) {
                    same(month.cells().get(i - 1).nextSunrise(), month.cells().get(i).sunrise(),
                            "each cell ends where the next begins");
                }
                check(month.cells().stream().allMatch(cell -> cell.ends().stream()
                        .allMatch(end -> end.at() <= cell.nextSunrise())), "the tithis end inside their cells");
            }
        });

        tests.put("a measure reads into its aayadi without a sky", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                // Muhurta Chintamani XII v. 3 with Mahidhara's gloss: Anuradha's owner,
                // Rohini and the lion give 203, 29 by 7 hastas.
                Aayadi reading = sky.almanac().aayadi(com.teispace.teistro.request.AayadiSystem.CHINTAMANI, 29, 7,
                        Nakshatra.ANURADHA, null);
                same(List.of(3, 7, 3, 4, 1, 4, 4, 2, 64, 4),
                        reading.quantities().stream().map(AayadiReckoned::count).toList(), "v. 11's ten counts");
                AayadiReckoned aaya = reading.get(AayadiQuantity.AAYA);
                same(203L, aaya.value(), "the area");
                same(VastuYoni.SIMHA, aaya.yoni(), "the lion");
                same(Nakshatra.ROHINI, reading.get(AayadiQuantity.NAKSHATRA).nakshatra(), "Rohini");
                same(Vara.SHANIVARA, reading.get(AayadiQuantity.VARA).vara(), "Saturday");
                check(reading.get(AayadiQuantity.YONI) == null, "no yoni of its own");
                same(com.teispace.teistro.request.Tara.SADHANA, reading.tara(), "Anuradha to Rohini");
                same(Boolean.TRUE, reading.holds(AayadiClauseKey.AAYA_ODD), "an odd aaya");
                check(reading.holds(AayadiClauseKey.YONI_GOOD) == null, "a clause it does not judge");
                Aayadi samarangana = sky.almanac().aayadi(com.teispace.teistro.request.AayadiSystem.SAMARANGANA, 29, 7,
                        null, null);
                same(VyayaKind.RAKSHASA, samarangana.vyaya(), "a greater vyaya");
                check(samarangana.unjudged().contains(AayadiUnjudged.AMSHA), "the amsha unjudged");
                same("aayadi.length", refusal(() -> sky.almanac().aayadi(
                        com.teispace.teistro.request.AayadiSystem.MAYAMATA, 0, 7, null, null)).field(), "a zero side");
                same("aayadi.measure", refusal(() -> sky.almanac().aayadi(
                        com.teispace.teistro.request.AayadiSystem.MAYAMATA, 7, 7, null,
                        com.teispace.teistro.request.ManasaraMeasure.SUM)).field(), "a measure Mayamata does not take");
                same("system", refusal(() -> sky.almanac().aayadi(null, 7, 7, null, null)).field(), "a null system");
            }
        });

        tests.put("the areas beside the chart answer", () -> {
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                NumerologyProfile profile = sky.numerology().profile("Ram Bahadur", java.time.LocalDate.of(1990, 4, 14));
                check(profile != null, "a numerology profile");
                check(sky.matching().naam("सीता", "राम") != null, "a naam milan");
                // The typed rules reach the SDK: each turns a refusal into an answer.
                same("numerology.name", refusal(() -> sky.numerology().profile("Ram राम",
                        java.time.LocalDate.of(1990, 4, 14), (NumerologyRules) null)).field(),
                        "a non-Latin letter is refused");
                // A rule set the SDK ships whole, by its name, answers as spelt out.
                java.time.LocalDate elder = java.time.LocalDate.of(1872, 1, 17);
                NumerologyProfile named = sky.numerology().profile("Henry Elder", elder, NumerologyRequestRules.BASELINE);
                same(sky.numerology().profile("Henry Elder", elder, NumerologyRules.builder()
                        .masters(Masters.ELEVEN_TWENTY_TWO_THIRTY_THREE).nameReduction(NameReduction.WHOLE)
                        .chaldeanCompound(ChaldeanCompound.LETTER_TOTAL).birthReduction(BirthReduction.DIGIT_SUM)
                        .nonLatin(NonLatin.SKIP).build()), named, "BASELINE is the baseline's rules spelt out");
                check(named.baseline() != null, "and carries the baseline engine's own numbers");
                Prashna byName = sky.chart().found(2_447_995.489_583_333_5, kathmandu, 20_700, ChartOptions.builder()
                        .prashna(new PrashnaRequest(new PrashnaQuestion(7, null, null), PrashnaRequestRules.BASELINE))
                        .build()).prashna().orElseThrow();
                same("BASELINE", byName.rules().get("timing"), "the baseline engine's timing");
                Prashna spelled = sky.chart().found(2_447_995.489_583_333_5, kathmandu, 20_700, ChartOptions.builder()
                        .prashna(PrashnaRequest.of(Map.of("question", Map.of("house", 7), "rules", byName.rules())))
                        .build()).prashna().orElseThrow();
                same(spelled, byName, "the prashna's BASELINE answers as the rules it echoes, asked back");
                // The key a stored answer is reused under crosses on the provenance.
                Chart keyed = sky.chart().found(2_451_545.0, kathmandu, 20_700, ChartOptions.builder().build());
                check(keyed.provenance().answerKey().matches("[0-9a-f]{64}"), "an answer key");
                same(keyed.provenance().answerKey(), sky.chart().found(2_451_545.0, kathmandu, 20_700,
                        ChartOptions.builder().build()).provenance().answerKey(), "the same answer, the same key");
                check(sky.numerology().profile("Ram राम", java.time.LocalDate.of(1990, 4, 14),
                        NumerologyRules.builder().nonLatin(NonLatin.SKIP).build()) != null,
                        "NumerologyRules.nonLatin reaches the SDK");
                check(refusal(() -> sky.matching().naam("Sita", "Rama", null)).field().startsWith("naam."),
                        "a Latin name is refused by default");
                check(sky.matching().naam("Sita", "Rama", NaamRules.builder()
                        .name(NameRules.builder().latin(LatinName.IAST).build()).build()) != null,
                        "NaamRules.name.latin reaches the SDK");
                CalendarDate first = sky.chart().found(2_460_000.0, kathmandu, 20_700, ChartOptions.builder().build())
                        .day().date();
                Almanac week = sky.almanac().of(first,
                        sky.calendar().dateOf(first.calendar(), sky.calendar().fixedOf(first) + 6), kathmandu, 20_700);
                same(7, week.size(), "a day per date");
                // A festival list without the days: founded as only what the
                // rules read, and the almanac's own answer to the bit, stamp
                // and all.
                CalendarDate autumn = Civil.date(Calendar.GREGORIAN, 2026, 10, 15);
                CalendarDate winter = Civil.date(Calendar.GREGORIAN, 2026, 11, 10);
                var pack = new com.teispace.teistro.request.FestivalRequest(com.teispace.teistro.request.FestivalRules.DHARMASINDHU);
                FestivalAnswer withDays = sky.almanac().of(autumn, winter, kathmandu, 20_700, null, pack,
                        false, false, false).festivals().orElseThrow();
                FestivalAnswer lean = sky.almanac().festivals(autumn, winter, kathmandu, 20_700, pack);
                same(withDays, lean, "the festivals without the days are the ones with them");
                check(!lean.observances().isEmpty()
                        && lean.observances().stream().allMatch(o -> o.marginSeconds() >= 0),
                        "each observance says how far the place can move");
                check(!lean.ekadashis().isEmpty()
                        && lean.ekadashis().stream().allMatch(f -> f.marginSeconds() > 0),
                        "each Ekadashi fast says how far the place can move");
                check(lean.ekadashis().stream().allMatch(f -> f.parana() != null
                        && f.parana().kept() != null
                        && f.parana().kept().span().fromJd() < f.parana().kept().span().toJd()
                        && f.parana().kept().at().window().equals("PART")),
                        "each Ekadashi fast says when it is broken");
                // A vrata kept at moonrise says when and where the Moon rose
                // (SR-60): the window it was kept in opens there.
                check(lean.observances().stream().anyMatch(o -> o.rule().equals("SANKASHTA_CHATURTHI")),
                        "the window holds a Sankashta");
                check(lean.observances().stream().filter(o -> o.rule().equals("SANKASHTA_CHATURTHI"))
                        .allMatch(o -> o.moonrise() != null
                                && o.moonrise().place().latitudeDeg().equals(kathmandu.latitudeDeg())
                                && o.extents().stream().anyMatch(e -> e.window().fromJd() == o.moonrise().at())),
                        "a Sankashta carries the moonrise it was kept at");
                check(lean.observances().stream().filter(o -> !o.rule().equals("SANKASHTA_CHATURTHI")
                        && !o.rule().equals("KARAKA_CHATURTHI") && !o.rule().equals("ASHUNYA_SHAYANA"))
                        .allMatch(o -> o.moonrise() == null),
                        "an observance not kept at moonrise carries none");
                // A signed pack, with the vector the Rust suite pins
                // (crates/sdk/tests/signed_pack.rs).
                {
                    byte[] signedPack = ("{\"format\":\"teistro.published/1\",\"publisher\":\"a patro printed in Nepal\","
                            + "\"id\":\"np-2083\",\"version\":3,\"entries\":[{\"action\":\"SET\",\"rule\":\"GHATASTHAPANA\","
                            + "\"day\":{\"calendar\":\"GREGORIAN\",\"year\":2026,\"month\":10,\"day\":11},"
                            + "\"source\":\"p. 41\"}]}").getBytes(java.nio.charset.StandardCharsets.UTF_8);
                    java.util.HexFormat hex = java.util.HexFormat.of();
                    byte[] publisherKey = hex.parseHex("ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c");
                    byte[] packSignature = hex.parseHex("cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e213"
                            + "32fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e");
                    var verified = sky.almanac().publishedFromSigned(signedPack, packSignature, publisherKey, 3);
                    same("np-2083", verified.id(), "the set the signature covers");
                    same(3L, verified.version(), "at its version");
                    byte[] tampered = signedPack.clone();
                    tampered[tampered.length - 20] ^= 1;
                    same("signature", refusal(() -> sky.almanac().publishedFromSigned(tampered, packSignature,
                            publisherKey, 0)).field(), "a tampered byte");
                    same("version", refusal(() -> sky.almanac().publishedFromSigned(signedPack, packSignature,
                            publisherKey, 4)).field(), "a replayed version");
                    same("key", refusal(() -> sky.almanac().publishedFromSigned(signedPack, packSignature,
                            java.util.Arrays.copyOf(publisherKey, 31), 0)).field(), "a short key");
                }
                // A festival's sait (festival-sait.md): the NEPAL pack elects
                // Ghatasthapana's in 2025 at the committee's printed 09:13, a
                // Pisces navamsa in a Libra lagna.
                {
                    CalendarDate on = Civil.date(Calendar.GREGORIAN, 2025, 9, 22);
                    FestivalAnswer nepal = sky.almanac().festivals(on, on, kathmandu, 20_700,
                            new com.teispace.teistro.request.FestivalRequest(com.teispace.teistro.request.FestivalRules.NEPAL));
                    FestivalSait sait = nepal.observances().stream()
                            .filter(o -> o.rule().equals("NAVARATRA_ARAMBHA")).findFirst().orElseThrow().sait();
                    FestivalSait.Candidate chosen = sait.candidates().get(sait.chosen());
                    same(List.of(Rashi.LIBRA, Rashi.PISCES, true, 0),
                            List.of(chosen.lagna(), chosen.navamsa(), chosen.whole(), sait.window()),
                            "a Pisces navamsa in a Libra lagna, in the first window");
                    double minutes = ((sait.at() + 0.5 + 5.75 / 24) % 1) * 1440;
                    check(Math.abs(minutes - (9 * 60 + 13)) < 2, "at the printed 09:13, not " + minutes);
                    check(nepal.observances().stream()
                            .filter(o -> !o.rule().equals("NAVARATRA_ARAMBHA")).allMatch(o -> o.sait() == null),
                            "a rule with no sait carries none");
                }
                // A published set over the rules (published-overrides.md): a
                // SET moves an occurrence and keeps the rule's day, a
                // WITHDRAW marks one, an ADD keeps a day no rule computes, an
                // entry no occurrence takes is reported, and the answer
                // names the set.
                {
                    CalendarDate navamiFrom = Civil.date(Calendar.GREGORIAN, 2025, 9, 26);
                    CalendarDate navamiTo = Civil.date(Calendar.GREGORIAN, 2025, 10, 6);
                    FestivalAnswer plain = sky.almanac().festivals(navamiFrom, navamiTo, kathmandu, 20_700, pack);
                    check(plain.added().isEmpty() && plain.unplaced().isEmpty() && plain.applied().isEmpty()
                            && plain.observances().stream().allMatch(o -> o.published() == null),
                            "no set, nothing published");
                    FestivalObservance navami = plain.observances().stream()
                            .filter(o -> o.rule().equals("MAHA_NAVAMI")).findFirst().orElseThrow();
                    FestivalObservance visarjana = plain.observances().stream()
                            .filter(o -> o.rule().equals("DEVI_VISARJAN")).findFirst().orElseThrow();
                    java.util.function.BiFunction<CalendarDate, Integer, com.teispace.teistro.request.CalendarDay> on =
                            (of, by) -> new com.teispace.teistro.request.CalendarDay(
                                    Calendar.GREGORIAN, of.day() + by, of.month(), of.year());
                    var entries = List.<com.teispace.teistro.request.PublishedEntry>of(
                            new com.teispace.teistro.request.PublishedEntrySet(on.apply(navami.day(), 1), "MAHA_NAVAMI", "p. 1"),
                            new com.teispace.teistro.request.PublishedEntryWithdraw(on.apply(visarjana.day(), 0), "DEVI_VISARJAN", "p. 2"),
                            com.teispace.teistro.request.PublishedEntryAdd.builder().day(on.apply(navami.day(), 0))
                                    .key("MINE").names(Map.of("en-Latn", "Mine")).source("p. 3").build(),
                            new com.teispace.teistro.request.PublishedEntrySet(on.apply(navami.day(), 2), "HOLIKA", "p. 4"));
                    var set = new com.teispace.teistro.request.PublishedSet(entries, "teistro.published/1", "np-2082",
                            "a patro printed in Nepal", 2);
                    FestivalAnswer answer = sky.almanac().festivals(navamiFrom, navamiTo, kathmandu, 20_700,
                            new com.teispace.teistro.request.FestivalRequest(null, null, null, null, null, null, List.of(set), com.teispace.teistro.request.FestivalRules.DHARMASINDHU));
                    FestivalObservance moved = answer.observances().stream()
                            .filter(o -> o.rule().equals("MAHA_NAVAMI")).findFirst().orElseThrow();
                    same(new Published("PUBLISHED", "a patro printed in Nepal", "np-2082", 2, "p. 1", navami.day(), null),
                            moved.published(), "the SET keeps the rule's day");
                    same(navami.day().day() + 1, moved.day().day(), "the published day");
                    check(moved.parana().isEmpty(), "a moved day keeps no computed parana");
                    FestivalObservance withdrawn = answer.observances().stream()
                            .filter(o -> o.rule().equals("DEVI_VISARJAN")).findFirst().orElseThrow();
                    same("WITHDRAWN", withdrawn.published().status(), "the WITHDRAW marks it");
                    same(visarjana.day(), withdrawn.day(), "and keeps its day");
                    same(1, answer.added().size(), "one day added");
                    same("MINE", answer.added().get(0).key(), "under its key");
                    same(navami.day(), answer.added().get(0).day(), "on its day");
                    same(Map.of("en-Latn", "Mine"), answer.added().get(0).names(), "with its names");
                    same(List.of(new Published.Unplaced("np-2082", 3, "HOLIKA", answer.unplaced().get(0).day())),
                            answer.unplaced(), "the entry no occurrence took");
                    same(1, answer.applied().size(), "one set applied");
                    same(64, answer.applied().get(0).hash().length(), "with its SHA-256");
                    check(!answer.provenance().inputHash().equals(plain.provenance().inputHash()), "another input");
                    var stray = new com.teispace.teistro.request.PublishedSet(
                            List.of(new com.teispace.teistro.request.PublishedEntrySet(on.apply(navami.day(), 1),
                                    "NO_SUCH_RULE", "p. 1")),
                            "teistro.published/1", "np-2082", "a patro printed in Nepal", 2);
                    TeistroException strayed = refusal(() -> sky.almanac().festivals(navamiFrom, navamiTo, kathmandu,
                            20_700, new com.teispace.teistro.request.FestivalRequest(null, null, null, null, null, null, List.of(stray), com.teispace.teistro.request.FestivalRules.DHARMASINDHU)));
                    same("festivals.published[0].entries[0].rule", strayed.field(), "a SET naming no carried rule");
                }
                // Why a published day differs (published-overrides.md §4): the
                // committee's day published over the modern sky is the
                // committee's sky, and a day no change gives is the publisher's.
                try (Context committee = teistro.context(ContextOptions.builder().profile("nepali-committee")
                        .ephemeris(Ephemeris.SURYA_SIDDHANTA).build())) {
                    CalendarDate reasonsFrom = Civil.date(Calendar.GREGORIAN, 2027, 9, 1);
                    CalendarDate reasonsTo = Civil.date(Calendar.GREGORIAN, 2027, 11, 30);
                    var nepal = new com.teispace.teistro.request.FestivalRequest(com.teispace.teistro.request.FestivalRules.NEPAL);
                    List<FestivalObservance> theirs = committee.almanac()
                            .festivals(reasonsFrom, reasonsTo, kathmandu, 20_700, nepal).observances();
                    java.util.function.ToLongFunction<CalendarDate> fixed = d -> sky.calendar().fixedOf(d);
                    FestivalObservance[] parted = sky.almanac().festivals(reasonsFrom, reasonsTo, kathmandu, 20_700, nepal)
                            .observances().stream()
                            .flatMap(o -> theirs.stream().map(t -> new FestivalObservance[] {o, t}))
                            .filter(p -> p[0].rule().equals(p[1].rule())
                                    && fixed.applyAsLong(p[0].day()) != fixed.applyAsLong(p[1].day())
                                    && Math.abs(fixed.applyAsLong(p[0].day()) - fixed.applyAsLong(p[1].day())) <= 3)
                            .findFirst().orElseThrow();
                    java.util.function.Function<CalendarDate, com.teispace.teistro.request.FestivalRequest> published =
                            d -> new com.teispace.teistro.request.FestivalRequest(null, null, null, null, null, null, List.of(
                                    new com.teispace.teistro.request.PublishedSet(List.of(
                                            new com.teispace.teistro.request.PublishedEntrySet(
                                                    new com.teispace.teistro.request.CalendarDay(Calendar.GREGORIAN,
                                                            d.day(), d.month(), d.year()),
                                                    parted[0].rule(), "p. 1")),
                                            "teistro.published/1", "np", "a patro printed in Nepal", 1)),
                                    com.teispace.teistro.request.FestivalRules.NEPAL);
                    PublishedReasons found = sky.almanac().publishedReasons(reasonsFrom, reasonsTo, kathmandu, 20_700,
                            published.apply(parted[1].day()), List.of(), committee);
                    same(1, found.reasons().size(), "one published day");
                    PublishedReasons.Reason reason = found.reasons().get(0);
                    same(List.of(parted[0].rule(), fixed.applyAsLong(parted[1].day()),
                            fixed.applyAsLong(parted[0].day())),
                            List.of(reason.rule(), fixed.applyAsLong(reason.day()),
                                    fixed.applyAsLong(reason.computed())),
                            "the published day and the rule's");
                    same(List.of("SKY", "nepali-committee"),
                            List.of(reason.reason().by(), reason.reason().profile()), "the committee's sky");
                    CalendarDate far = sky.calendar().dateOf(Calendar.GREGORIAN,
                            fixed.applyAsLong(parted[0].day()) + 5);
                    var delhi = new PublishedReasons.Place("Delhi",
                            new Observer(new Longitude(77.209), new Latitude(28.6139), new Altitude(216)), 19_800);
                    PublishedReasons.Reason own = sky.almanac().publishedReasons(reasonsFrom, reasonsTo, kathmandu, 20_700,
                            published.apply(far), List.of(delhi), null).reasons().get(0);
                    same("PUBLISHER", own.reason().by(), "no change gives it");
                    same(new PublishedReasons.Cause("PLACE", "Delhi", null, null, null), own.tried().get(0).change(),
                            "the place tried reasonsFrom");
                    check(own.tried().stream().noneMatch(PublishedReasons.Tried::reproduces), "none reproduces");
                }
                // A vrata's parana (§8.7): Shivaratri 2026, inside the 14th
                // within three yamas, then at its end.
                FestivalObservance shivaratri = sky.almanac().festivals(
                        Civil.date(Calendar.GREGORIAN, 2026, 2, 10), Civil.date(Calendar.GREGORIAN, 2026, 2, 20),
                        kathmandu, 20_700, pack).observances().stream()
                        .filter(o -> o.rule().equals("SHIVARATRI")).findFirst().orElseThrow();
                same(2, shivaratri.parana().size(), "two readings");
                VrataParanaTime within = shivaratri.parana().get(0);
                VrataParanaTime atEnd = shivaratri.parana().get(1);
                same(java.util.List.of("WITHIN", 3), java.util.List.of(within.reading().kind(), within.reading().yamas()),
                        "inside the 14th within three yamas");
                same(shivaratri.day().day() + 1, within.day().day(), "the day after");
                check(within.toJd() != null && within.fromJd() < within.toJd(), "a window");
                same(java.util.Arrays.asList("SUNRISE", "TITHI_END", null),
                        java.util.Arrays.asList(within.fromBy(), atEnd.reading().kind(), atEnd.toJd()),
                        "then at the 14th's end");
                // The Navaratri's close (§8.7): October 2025, the meal after
                // the Devi's visarjana by the text, at the 10th's first
                // daylight by the Nirnayasindhu.
                java.util.List<FestivalObservance> october = sky.almanac().festivals(
                        Civil.date(Calendar.GREGORIAN, 2025, 9, 26), Civil.date(Calendar.GREGORIAN, 2025, 10, 6),
                        kathmandu, 20_700, pack).observances();
                FestivalObservance navami = october.stream()
                        .filter(o -> o.rule().equals("MAHA_NAVAMI")).findFirst().orElseThrow();
                FestivalObservance visarjana = october.stream()
                        .filter(o -> o.rule().equals("DEVI_VISARJAN")).findFirst().orElseThrow();
                VrataReading afterRite = navami.parana().get(0).reading();
                same(java.util.Arrays.asList("AFTER_RITE", "DEVI_VISARJAN", 0, "NEXT_TITHI"),
                        java.util.Arrays.asList(afterRite.kind(), afterRite.rite(), afterRite.remnant(),
                                navami.parana().get(1).reading().kind()),
                        "after the visarjana, then on the 10th");
                same(java.util.Arrays.asList(visarjana.day(), "RITE"),
                        java.util.Arrays.asList(navami.parana().get(0).day(), navami.parana().get(0).fromBy()),
                        "on the visarjana's day, after it");
                // The parana's nakshatra bar (C700): Kathmandu, 7 July 2025,
                // the meal held past Anuradha's first quarter, which ends at
                // 05:36.
                java.util.Map<String, Object> kinds = java.util.Map.of(
                        "eleventh", "EARLIER", "twelfth", "EARLIER", "both", "LATER", "neither", "EARLIER");
                java.util.Map<String, Object> pierced = java.util.Map.of(
                        "eleventh", "EARLIER", "twelfth", "LATER", "both", "LATER", "neither", "EARLIER");
                java.util.Map<String, Object> smarta = java.util.Map.of(
                        "key", "EKADASHI_SMARTA",
                        "source", "",
                        "vedha", "SUNRISE",
                        "table", java.util.Map.of("pure", kinds, "pierced", pierced),
                        "parana", java.util.Map.of(
                                "at", java.util.List.of(java.util.Map.of("window", "PART", "part", "PRATAH")),
                                "hariVasara", true,
                                "bars", java.util.List.of(java.util.Map.of(
                                        "tithi", "SHUKLA_EKADASHI",
                                        "month", "ASHADHA",
                                        "nakshatra", "ANURADHA",
                                        "portion", java.util.Map.of("parts", 4, "which", 1)))));
                Parana shayani = sky.almanac().festivals(
                        Civil.date(Calendar.GREGORIAN, 2025, 7, 1), Civil.date(Calendar.GREGORIAN, 2025, 7, 10),
                        kathmandu, 20_700,
                        new com.teispace.teistro.request.FestivalRequest(com.teispace.teistro.request.FestivalRules.of(java.util.List.of(smarta))))
                        .ekadashis().get(0).parana();
                ParanaBarred barred = shayani.barred();
                same(new NakshatraBar(Tithi.SHUKLA_EKADASHI, Masa.ASHADHA, Nakshatra.ANURADHA, 4, 1), barred.bar(),
                        "Anuradha's first quarter");
                check(!barred.setAside(), "the bar stands");
                same(java.util.List.of("NAKSHATRA", barred.span().toJd()),
                        java.util.List.of(shayani.kept().fromBy(), shayani.kept().span().fromJd()),
                        "the meal opens where the share ends");
                // An anniversary kept by the tithi (03-design/shraddha.md): a
                // parvana of Bhadrapada's dark 1st falls on 2 September 2020.
                FestivalAnswer sora = sky.almanac().festivals(
                        Civil.date(Calendar.GREGORIAN, 2020, 8, 25), Civil.date(Calendar.GREGORIAN, 2020, 9, 20),
                        kathmandu, 20_700,
                        new com.teispace.teistro.request.FestivalRequest(com.teispace.teistro.request.FestivalRules.of(java.util.List.of(java.util.Map.of(
                                "key", "PRATIPADA",
                                "origin", java.util.Map.of("by", "LUNAR", "month", "BHADRAPADA",
                                        "tithi", "KRISHNA_PRATIPADA"),
                                "kind", "PARVANA")))));
                same(1, sora.anniversaries().size(), "one anniversary");
                AnniversaryDay pratipada = sora.anniversaries().get(0);
                same(java.util.List.of("PRATIPADA", "PARVANA", "NIJA"),
                        java.util.List.of(pratipada.key(), pratipada.kind(), pratipada.monthBy()), "a parvana");
                same(Tithi.KRISHNA_PRATIPADA, pratipada.origin().tithi(), "its tithi");
                check(pratipada.count() == null && pratipada.origin().candidates().isEmpty(), "no moment");
                same(java.util.List.of(9, 2), java.util.List.of(pratipada.observance().day().month(),
                        pratipada.observance().day().day()), "2 September");
                check(!week.get(0).tithi().isEmpty(), "the tithis");
                int varjyam = 0;
                for (AlmanacDay day : week) {
                    for (Span<Nakshatra> window : day.varjyam()) {
                        Span<Nakshatra> star = day.nakshatra().stream()
                                .filter(span -> span.member() == window.member()).findFirst().orElseThrow();
                        double length = window.whole().toJd() - window.whole().fromJd();
                        check(Math.abs(length * 15 - (star.whole().toJd() - star.whole().fromJd())) < 1e-6,
                                "a varjyam is four sixtieths of its star");
                        varjyam += 1;
                    }
                }
                check(varjyam >= 5 && varjyam <= 9, "about a varjyam a day: " + varjyam);
                // The amrita kalam is the varjyam's arithmetic on the table
                // the published panchangas print (C677).
                int amrita = 0;
                for (AlmanacDay day : week) {
                    for (Span<Nakshatra> window : day.amritKalam()) {
                        Span<Nakshatra> star = day.nakshatra().stream()
                                .filter(span -> span.member() == window.member()).findFirst().orElseThrow();
                        double length = window.whole().toJd() - window.whole().fromJd();
                        check(Math.abs(length * 15 - (star.whole().toJd() - star.whole().fromJd())) < 1e-6,
                                "an amrita kalam is four sixtieths of its star");
                        amrita += 1;
                    }
                }
                check(amrita >= 5 && amrita <= 9, "about an amrita kalam a day: " + amrita);
                // The lagna table, asked for: the signs rising from sunrise to
                // the next, each starting where the one before it set (C680,
                // C681); a day not asked carries none.
                AlmanacDay asked = sky.almanac().day(first, kathmandu, 20_700, true);
                List<Span<Rashi>> table = asked.lagnas();
                check(table.size() >= 13 && table.size() <= 14, "a sign rising at each end: " + table.size());
                same(asked.day().sunrise(), table.get(0).inside().fromJd(), "the table opens at sunrise");
                same(asked.day().nextSunrise(), table.get(table.size() - 1).inside().toJd(),
                        "and closes at the next");
                for (int j = 1; j < table.size(); j += 1) {
                    same(table.get(j - 1).whole().toJd(), table.get(j).whole().fromJd(), "no gap");
                }
                check(week.get(0).lagnas().isEmpty(), "a day not asked carries none");
                // The homa ahuti, asked for: a graha for each stretch the
                // Moon's star and the Sun's both held, tiling the day (Muhurta
                // Chintamani, Nakshatra-prakarana v. 35; C751).
                AlmanacDay homa = sky.almanac().day(first, kathmandu, 20_700, false, true);
                List<Span<Graha>> shares = homa.homaAhuti();
                check(shares.size() >= homa.nakshatra().size(), "a share for each star: " + shares.size());
                same(homa.window().fromJd(), shares.get(0).inside().fromJd(), "the shares open the day");
                same(homa.window().toJd(), shares.get(shares.size() - 1).inside().toJd(), "and close it");
                for (int j = 1; j < shares.size(); j += 1) {
                    same(shares.get(j - 1).whole().toJd(), shares.get(j).whole().fromJd(), "no gap");
                }
                check(week.get(0).homaAhuti().isEmpty(), "a day not asked carries none");
                // Every vara censures one muhurta or two (crux C398); the Moon's
                // signs carry where she dwells and whose chandrashtama it is, the
                // eighth sign from the natal one (C403, C404); and a shool is a
                // nakshatra's own run (C402).
                int shools = 0;
                for (AlmanacDay day : week) {
                    long censured = day.muhurtas().stream().filter(Muhurta::durmuhurta).count();
                    check(censured >= 1 && censured <= 2, "a durmuhurta or two a day: " + censured);
                    List<Span<Rashi>> signs = day.moonSigns();
                    same(signs.size(), day.chandraVasa().size(), "a dwelling a sign");
                    same(signs.size(), day.chandrashtama().size(), "a chandrashtama a sign");
                    for (int k = 0; k < signs.size(); k += 1) {
                        same(signs.get(k).whole(), day.chandraVasa().get(k).whole(), "the vasa is the sign's run");
                        Span<Rashi> ashtama = day.chandrashtama().get(k);
                        same(signs.get(k).whole(), ashtama.whole(), "the chandrashtama is the sign's run");
                        same(signs.get(k).member().id(), (ashtama.member().id() + 7) % 12, "the eighth from the natal sign");
                    }
                    for (Span<Direction> shool : day.nakshatraShool()) {
                        check(day.nakshatra().stream().anyMatch(star -> star.whole().equals(shool.whole())),
                                "a shool is a nakshatra's own run");
                        shools += 1;
                    }
                }
                check(shools >= 1 && shools <= 3, "a shool or two a week: " + shools);
                // Fire follows each tithi with the vara (Muhurta Chintamani,
                // Nakshatra-prakarana v. 36, C748), and Rahu walks the daylight
                // from the east (Jyotirnibandha p. 337, C749).
                List<Direction> walk = List.of(Direction.EAST, Direction.NORTHWEST, Direction.SOUTH,
                        Direction.NORTHEAST, Direction.WEST, Direction.SOUTHEAST, Direction.NORTH, Direction.SOUTHWEST);
                for (AlmanacDay day : week) {
                    List<Span<Tithi>> tithis = day.tithi();
                    List<Span<AgniVasa>> fire = day.agniVasa();
                    same(tithis.size(), fire.size(), "a place a tithi");
                    for (int k = 0; k < tithis.size(); k += 1) {
                        same(tithis.get(k).whole(), fire.get(k).whole(), "the place is the tithi's run");
                        int remainder = (tithis.get(k).member().id() + 1 + 1 + day.day().vara().id() + 1) % 4;
                        AgniVasa expected = remainder == 1 ? AgniVasa.SVARGA
                                : remainder == 2 ? AgniVasa.PATALA : AgniVasa.PRITHVI;
                        same(expected, fire.get(k).member(), "v. 36's remainder");
                    }
                    same(walk, day.rahuVasa().stream().map(Span::member).toList(), "the eight from the east");
                    same(day.day().sunrise(), day.rahuVasa().get(0).whole().fromJd(), "Rahu sets out at sunrise");
                    check(Math.abs(day.rahuVasa().get(7).whole().toJd() - day.day().sunset()) < 1e-9,
                            "and is home at sunset");
                }
                // Muhurta Chintamani, Shubhashubha-prakarana vv. 8-9 (C760): the dagdha, visha and hutashana
                // tithis by number in either paksha, Sunday first, and the Yamaghanta nakshatra; each yoga runs
                // as its limb does.
                int[][] rows = {{12, 4, 12}, {11, 6, 6}, {5, 7, 7}, {3, 2, 8}, {6, 8, 9}, {8, 9, 10}, {9, 7, 11}};
                List<AshubhaYoga> yogas = List.of(AshubhaYoga.DAGDHA, AshubhaYoga.VISHA, AshubhaYoga.HUTASHANA);
                List<Nakshatra> stars = List.of(Nakshatra.MAGHA, Nakshatra.VISHAKHA, Nakshatra.ARDRA, Nakshatra.MULA,
                        Nakshatra.KRITTIKA, Nakshatra.ROHINI, Nakshatra.HASTA);
                int shunned = 0;
                for (AlmanacDay day : week) {
                    int vara = day.day().vara().id();
                    List<Map.Entry<AshubhaYoga, Double>> expected = new ArrayList<>();
                    for (Span<Tithi> tithi : day.tithi()) {
                        for (int k = 0; k < 3; k += 1) {
                            if (rows[vara][k] == tithi.member().id() % 15 + 1) {
                                expected.add(Map.entry(yogas.get(k), tithi.whole().fromJd()));
                            }
                        }
                    }
                    for (Span<Nakshatra> star : day.nakshatra()) {
                        if (star.member() == stars.get(vara)) {
                            expected.add(Map.entry(AshubhaYoga.YAMAGHANTA, star.whole().fromJd()));
                        }
                    }
                    expected.sort(Map.Entry.comparingByValue());
                    same(expected, day.ashubhaYogas().stream()
                            .map(span -> Map.entry(span.member(), span.whole().fromJd())).toList(), "vv. 8-9's yogas");
                    shunned += expected.size();
                }
                check(shunned > 0, "a week holds an inauspicious yoga");
                // Muhurta Chintamani, Shubhashubha-prakarana v. 45 (C820): Bhadra dwells by the Moon's sign, Aries
                // first, inside a Vishti; and the Surya Panchanga's Shiva vasa, (2t + 5) mod 7 over the tithi t
                // from 1 (C750).
                List<BhadraVasa> loka = List.of(BhadraVasa.SVARGA, BhadraVasa.SVARGA, BhadraVasa.SVARGA,
                        BhadraVasa.MARTYA, BhadraVasa.MARTYA, BhadraVasa.PATALA, BhadraVasa.PATALA, BhadraVasa.SVARGA,
                        BhadraVasa.PATALA, BhadraVasa.PATALA, BhadraVasa.MARTYA, BhadraVasa.MARTYA);
                List<ShivaVasa> shiva = List.of(ShivaVasa.SHMASHANA, ShivaVasa.KAILASA, ShivaVasa.GAURI,
                        ShivaVasa.VRISHABHA, ShivaVasa.SABHA, ShivaVasa.BHOJANA, ShivaVasa.KRIDA);
                int dwelt = 0;
                for (AlmanacDay day : week) {
                    for (Span<BhadraVasa> span : day.bhadraVasa()) {
                        check(day.karana().stream().filter(k -> k.member() == Karana.VISHTI
                                && k.whole().fromJd() <= span.whole().fromJd()
                                && span.whole().toJd() <= k.whole().toJd()).count() == 1, "Bhadra dwells in a Vishti");
                        Span<Rashi> sign = day.moonSigns().stream().filter(s -> s.whole().fromJd() <= span.whole().fromJd()
                                && span.whole().fromJd() < s.whole().toJd()).findFirst().orElseThrow();
                        same(loka.get(sign.member().id()), span.member(), "v. 45's loka");
                        dwelt += 1;
                    }
                    List<Map.Entry<ShivaVasa, Double>> held = new ArrayList<>();
                    for (Span<Tithi> tithi : day.tithi()) {
                        held.add(Map.entry(shiva.get((2 * (tithi.member().id() + 1) + 5) % 7), tithi.whole().fromJd()));
                    }
                    same(held, day.shivaVasa().stream()
                            .map(span -> Map.entry(span.member(), span.whole().fromJd())).toList(), "the printed Shiva vasa");
                    check(day.namedPanchaka().size() <= (day.panchaka().isEmpty() ? 0 : 1), "a name only for a panchaka");
                }
                check(dwelt > 0, "a week holds a Vishti");
                // A sankranti's punya kala falls in one daylight (Dharmasindhu
                // p. 2, C752): no more than one in a week, inside its day.
                int kalas = 0;
                for (AlmanacDay day : week) {
                    for (Span<Rashi> kala : day.punyaKala()) {
                        check(kala.inside().fromJd() >= day.day().sunrise()
                                && kala.inside().toJd() <= day.day().sunset(), "a punya kala by day");
                        kalas += 1;
                        // Its maha punya kala lies inside it (C2421).
                        Span<Rashi> maha = day.mahaPunyaKala().get(0);
                        check(maha.member() == kala.member()
                                && maha.inside().fromJd() >= kala.inside().fromJd()
                                && maha.inside().toJd() <= kala.inside().toJd()
                                && maha.inside().fromJd() < maha.inside().toJd(), "a maha punya kala inside it");
                    }
                    check(day.mahaPunyaKala().size() == day.punyaKala().size(), "a maha punya kala a window");
                }
                check(kalas <= 1, "a sankranti a month: " + kalas);
                RashifalSealed read = sky.chart().rashifal(RashifalRequest.of(first, kathmandu, 20_700));
                check(read.period() != null, "a rashifal period");
                // A score counts every graha's events but the Moon's (C2331),
                // read over the week the other bindings read: one day may hold
                // the Moon's events alone, and then nothing is scored.
                RashifalPeriod weekly = sky.chart().rashifal(RashifalRequest.of(
                        Civil.date(Calendar.GREGORIAN, 2026, 10, 4), kathmandu, 20_700)
                        .withLast(Civil.date(Calendar.GREGORIAN, 2026, 10, 10))).period();
                check(!weekly.scored().isEmpty()
                        && weekly.scored().stream().noneMatch(e -> e.hit().graha() == Graha.MOON)
                        && read.period().scored().stream().noneMatch(e -> e.hit().graha() == Graha.MOON),
                        "a score counts every graha's events but the Moon's (C2331)");
                check(sky.chart().rashifal(RashifalRequest.of(first, kathmandu, 20_700)
                        .withSnapshot(new SnapshotClock(6, 0))).period() != null, "a rashifal at six");
                check(!read.provenance().inputHash().isEmpty(), "the request is sealed");
                RashifalSealed zoned = sky.chart().rashifal(
                        RashifalRequest.of(first, kathmandu, Civil.ianaZone("Asia/Kathmandu")));
                same(read.answer(), zoned.answer(), "the period on Nepal's zone");
                same(zoned.provenance().inputHash(), sky.chart().rashifal(RashifalRequest.of(first, kathmandu, 20_700)
                        .withZone(Civil.ianaZone("Asia/Kathmandu"))).provenance().inputHash(),
                        "a zone in place of the offset sends the zone alone");
                same(read.provenance().inputHash(),
                        sky.chart().rashifalMany(List.of(RashifalRequest.of(first, kathmandu, 20_700)), null)
                                .provenance().inputHash(),
                        "a batch of one seals as the one does");
                check(read.plans() == null, "words only when asked for");
                RashifalSealed said = sky.chart().rashifal(RashifalRequest.of(first, kathmandu, 20_700), null, true);
                same(12, said.plans().size(), "a plan a sign (SR-37)");
                for (List<Map<String, Object>> plan : said.plans()) {
                    same("sdk.reason.gochar.from", plan.get(0).get("key"), "the transits first");
                    Map<String, Object> saturn = plan.stream()
                            .filter(item -> "sdk.rashifal.saturn".equals(item.get("key"))).findFirst().orElseThrow();
                    IntlRender rendered = sky.intl().render("sdk.rashifal.saturn",
                            JsonRead.object(saturn.get("params")));
                    check(!rendered.text().isEmpty(), "Saturn's standing said");
                    same(0, rendered.isFallback(), "the locale carries it");
                }
                check(read.readings() == null, "the reading voice only when asked for");
                RashifalSealed voiced = sky.chart().rashifal(RashifalRequest.of(
                        Civil.date(Calendar.GREGORIAN, 2026, 10, 4), kathmandu, 20_700)
                        .withLast(Civil.date(Calendar.GREGORIAN, 2026, 10, 10)), "WEEKLY", false, true);
                same(12, voiced.readings().size(), "a reading a sign (SR-152)");
                for (int k = 0; k < 12; k++) {
                    ReadingPlan plan = voiced.readings().get(k);
                    same(voiced.period().readings().get(k).rashi(), plan.rashi(), "Aries to Pisces");
                    same("WEEKLY", plan.period(), "the period's kind");
                    same(List.of(ReadingPlan.Frame.START, ReadingPlan.Frame.MIDDLE, ReadingPlan.Frame.END),
                            plan.parts().stream().map(ReadingPlan.Part::frame).limit(3).toList(),
                            "a week's start, middle and end");
                    same(List.of(ReadingPlan.Area.values()),
                            plan.areas().stream().map(ReadingPlan.AreaReading::area).toList(), "the four areas");
                    same(9, plan.syllables().size(), "the sign's nine padas");
                    List<ReadingPlan.Item> spoken = new java.util.ArrayList<>(plan.why());
                    spoken.add(plan.headline());
                    plan.parts().forEach(part -> spoken.addAll(part.items()));
                    plan.areas().forEach(area -> spoken.add(area.note()));
                    for (ReadingPlan.Item item : spoken) {
                        check(!item.restsOn().isEmpty(), item.intent() + " rests on its facts");
                        IntlRender heard = sky.intl().render(item.intent(), item.params());
                        same(0, heard.isFallback(), item.intent() + " is in the pack");
                        same(0L, heard.warningCount(), item.intent() + " renders without a warning");
                        check(!heard.text().contains("{"), item.intent() + ": " + heard.text());
                    }
                }
                same("rashifal.readings", refusal(() -> sky.chart().rashifal(
                        RashifalRequest.of(first, kathmandu, 20_700), null, false, true)).field(),
                        "readings need a baseline");
                same(Status.UNSUPPORTED, refusal(() -> sky.engine().names()).status(),
                        "the built-in engine describes no operations of its own");
            }
        });

        tests.put("a consumer's dasha system reads back by its key, as the row it copies", () -> {
            String shashti = "[{\"kernel\":\"UDU\",\"key\":\"ACME_SHASHTI\",\"lords\":["
                    + "{\"graha\":\"JUPITER\",\"years\":10},{\"graha\":\"SUN\",\"years\":10},"
                    + "{\"graha\":\"MARS\",\"years\":10},{\"graha\":\"MOON\",\"years\":6},"
                    + "{\"graha\":\"MERCURY\",\"years\":6},{\"graha\":\"VENUS\",\"years\":6},"
                    + "{\"graha\":\"SATURN\",\"years\":6},{\"graha\":\"RAHU\",\"years\":6}],"
                    + "\"reference\":\"ASHWINI\",\"groups\":[3,4,3,4,3,4,3,4],"
                    + "\"wheel\":\"WITH_ABHIJIT\",\"repeats\":false}]";
            try (Context sky = teistro.context(ContextOptions.builder().testProvider(true).dashasJson(shashti).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
                List<Dasha> read = sky.chart().found(2_451_545.0, kathmandu, 20_700, ChartOptions.builder()
                        .dashas("dasha_system.ACME_SHASHTI", DashaSystem.SHASHTIHAYANI).build()).dashas();
                same("dasha_system.ACME_SHASHTI", read.get(0).system(), "the consumer's key, not UNKNOWN");
                same(DashaSystem.SHASHTIHAYANI, read.get(1).system(), "the catalogue's member");
                same(read.get(1).periods(), read.get(0).periods(), "period for period as the text's row");
            }
        });

        tests.put("an event study reads a dasha system the context registered", () -> {
            String twin = "[{\"kernel\":\"UDU\",\"key\":\"ACME_VIMSHOTTARI\",\"lords\":["
                    + "{\"graha\":\"KETU\",\"years\":7},{\"graha\":\"VENUS\",\"years\":20},"
                    + "{\"graha\":\"SUN\",\"years\":6},{\"graha\":\"MOON\",\"years\":10},"
                    + "{\"graha\":\"MARS\",\"years\":7},{\"graha\":\"RAHU\",\"years\":18},"
                    + "{\"graha\":\"JUPITER\",\"years\":16},{\"graha\":\"SATURN\",\"years\":19},"
                    + "{\"graha\":\"MERCURY\",\"years\":17}],\"reference\":\"ASHWINI\"}]";
            try (Context sky = teistro.context(
                    ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).dashasJson(twin).build())) {
                Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(0));
                List<ResearchSubject> lives = new java.util.ArrayList<>();
                for (int i = 0; i < 6; i += 1) {
                    double born = 2447000.25 + 977.3 * i;
                    lives.add(new ResearchSubject(new ResearchBirth(born, kathmandu, 20_700), born + 9000.5));
                }
                com.teispace.teistro.request.RuleRequest yogas = com.teispace.teistro.request.RuleRequest.builder()
                        .shipped(List.of(com.teispace.teistro.request.ShippedRules.YOGAS)).build();
                ResearchTested own = sky.research().timed(lives, yogas, "dasha_system.ACME_VIMSHOTTARI",
                        ResearchEventShuffle.AGES_AT_EVENT, ResearchEventTest.builder(1, 19).build(), null);
                ResearchTested shipped = sky.research().timed(lives, yogas, DashaSystem.VIMSHOTTARI,
                        ResearchEventShuffle.AGES_AT_EVENT, ResearchEventTest.builder(1, 19).build(), null);
                same(shipped.rows(), own.rows(), "delivered as the twin's periods deliver");
                check(!own.provenance().inputHash().equals(shipped.provenance().inputHash()),
                        "another registration sealed");
                TeistroException unknown = refusal(() -> sky.research().timed(lives, yogas,
                        "dasha_system.ACME_OTHER", ResearchEventShuffle.AGES_AT_EVENT,
                        ResearchEventTest.builder(1, 19).build(), null));
                same("dasha", unknown.field(), "a key the context did not register");
            }
        });

        tests.put("a closed enum refuses an id that is no member", () -> {
            try {
                Status.of(12345);
                throw new AssertionError("an unknown status read");
            } catch (IllegalArgumentException expected) {
                check(expected.getMessage().contains("12345"), "names the id");
            }
        });

        tests.put("a provider written in Java answers a chart, and a throw reaches the caller as itself", () -> {
            Line line = new Line(null, List.of(Body.values()));
            Observer place = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = teistro.context(ContextOptions.builder().profile("parashari-classical")
                    .provider(line).build())) {
                same(java.util.Optional.of(line), sky.provider().map(p -> (Line) p), "the context names its provider");
                Chart chart = sky.chart().found(2_451_545.0, place, 20700, ChartOptions.none());
                check(line.calls > 0, "founding a chart asked the provider");
                check(chart.lagnaDeg() >= 0 && chart.lagnaDeg() < 360, "a lagna");
            }
            IllegalStateException thrown = new IllegalStateException("the index is corrupt");
            try (Context sky = teistro.context(ContextOptions.builder().profile("parashari-classical")
                    .provider(new Line(thrown)).build())) {
                try {
                    sky.positions(new double[] {2_451_545.0}, List.of(Body.SUN));
                    throw new AssertionError("the provider's throw was swallowed");
                } catch (IllegalStateException found) {
                    check(found == thrown, "the provider's own exception, not a copy");
                    check(found.getSuppressed().length == 1 && found.getSuppressed()[0] instanceof TeistroException,
                            "the library's refusal is kept beside it");
                }
                // The next call starts clean: a throw is never read from an
                // earlier call (`error-carries-its-record`).
                TeistroException refusal = refusal(() -> sky.positions(new double[] {2_451_545.0}, List.of(Body.SATURN)));
                check(refusal.getMessage().contains("SATURN"), "a later refusal is the library's own");
            }
        });

        tests.put("a provider's column of the wrong length is refused, never padded", () -> {
            EphemerisProvider short_ = new Line(null) {
                @Override
                public java.util.Optional<PositionAnswer> positions(PositionQuery query) {
                    double[] one = new double[1];
                    return java.util.Optional.of(PositionAnswer.of(one, one, one));
                }
            };
            try (Context sky = teistro.context(ContextOptions.builder().profile("parashari-classical")
                    .provider(short_).build())) {
                IllegalStateException found = null;
                try {
                    sky.positions(new double[] {2_451_545.0, 2_451_546.0}, List.of(Body.SUN));
                } catch (IllegalStateException e) {
                    found = e;
                }
                check(found != null && found.getMessage().contains("1 values in `lon` for 2 cells"),
                        "the length named: " + found);
            }
        });

        tests.put("a provider's binding is released with its context, every time", () -> {
            for (int round = 0; round < 200; round += 1) {
                Line line = new Line(null);
                Context sky = teistro.context(ContextOptions.builder().profile("parashari-classical")
                        .provider(line).build());
                sky.positions(new double[] {2_451_545.0 + round}, List.of(Body.SUN, Body.MOON));
                sky.close();
                sky.close();
                same(1, line.calls, "round " + round + " asked once");
            }
            check(refusedProvider(() -> new Line(null) {
                @Override
                public String name() {
                    return "";
                }
            }).getMessage().contains("must have a name"), "a nameless provider is refused before it is bound");
        });

        tests.put("an ephemeris chain is tried in order and refuses naming each", () -> {
            // An adapter that is not there, then the built-in: the fallback
            // the caller wrote down.
            try (Context fell = teistro.context(ContextOptions.builder().profile("parashari-classical")
                    .ephemeris(Plugin.of("/nowhere/adapter.so"), EphemerisChoice.of(Ephemeris.BUILTIN)).build())) {
                double sun = fell.positions(new double[] {2_451_545.0}, List.of(Body.SUN)).at(0, 0).longitude();
                check(Math.abs(sun - 280.37) < 0.5, "the built-in answered: " + sun);
            }
            IllegalArgumentException none = null;
            try {
                teistro.context(ContextOptions.builder().ephemeris(Plugin.of("/a.so"), Plugin.of("/b.so")).build());
            } catch (IllegalArgumentException e) {
                none = e;
            }
            check(none != null && none.getMessage().contains("/a.so") && none.getMessage().contains("/b.so"),
                    "one refusal names each entry: " + none);
            IllegalArgumentException empty = null;
            try {
                ContextOptions.builder().ephemeris(new EphemerisChoice[0]);
            } catch (IllegalArgumentException e) {
                empty = e;
            }
            check(empty != null && empty.getMessage().contains("names nothing"), "a chain of none is a mistake");
            IllegalArgumentException both = null;
            try {
                ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).provider(new Line(null)).build();
            } catch (IllegalArgumentException e) {
                both = e;
            }
            check(both != null && both.getMessage().contains("give one of them"), "a provider and an ephemeris");
        });

        tests.put("the Surya Siddhanta takes its sunrise from the adapter after it", () -> {
            // Nepal's official days: the text takes the adapters after it, as
            // the façade's chain does. Before this, each entry opened alone
            // and the adapter after the text was never asked.
            java.util.function.Function<ContextOptions, String> stamp = options -> {
                try (Context sky = teistro.context(options)) {
                    return sky.positions(new double[] {2_451_545.0}, List.of(Body.SUN)).provenance().provider()
                            .dataVersion();
                }
            };
            // An adapter that is not there is passed over, as the façade
            // passes over it, and the text keeps the built-in's sunrise.
            String fellBack = stamp.apply(
                    ContextOptions.builder().nepalOfficial(Plugin.of("/nowhere/adapter.so")).build());
            check(fellBack.contains("sunrise from teistro-builtin"), "the built-in's sunrise: " + fellBack);
            String adapter = System.getenv("TEISTRO_ADAPTER_LIBRARY");
            if (adapter == null || adapter.isEmpty()) {
                System.out.println("      (no TEISTRO_ADAPTER_LIBRARY: the plugin itself was not loaded)");
                return;
            }
            String official = stamp.apply(
                    ContextOptions.builder().nepalOfficial(Plugin.of(adapter)).locale("en-Latn").build());
            check(official.contains("sunrise from " + expectedEngine()), "the engine's sunrise: " + official);
            same(ContextOptions.NEPAL_OFFICIAL_PROFILE,
                    ContextOptions.builder().nepalOfficial().build().profile(), "the committee's profile");
        });

        tests.put("two reckonings say where they disagree and why", () -> {
            // November 2025 at Kathmandu, the committee's reckoning over the
            // Surya Siddhanta against the modern one: each tithi difference
            // names both members and the instant they meet under each sky,
            // on opposite sides of its sunrise, and Haribodhini Ekadashi is
            // fasted on the 1st by the text and the 2nd by the modern sky.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            CalendarDate first = Civil.date(Calendar.GREGORIAN, 2025, 11, 1);
            CalendarDate last = Civil.date(Calendar.GREGORIAN, 2025, 11, 30);
            var nepal = new com.teispace.teistro.request.FestivalRequest(com.teispace.teistro.request.FestivalRules.NEPAL);
            try (Context official = teistro.context(ContextOptions.builder().nepalOfficial().build());
                    Context modern = teistro.context(ContextOptions.builder().profile("nepali-drik")
                            .ephemeris(Ephemeris.BUILTIN).build())) {
                Disagreements found = official.almanac().disagreements(modern, first, last, kathmandu, 20_700,
                        true, nepal);
                Disagreements.Days days = found.days();
                same(30, days.compared(), "every day compared");
                same("nepali-drik", days.otherProfile(), "the other's profile");
                same(modern.settingsHash(), days.otherSettingsHash(), "the other's settings hash");
                same(List.of(1, 2, 9, 10, 11),
                        days.days().stream().filter(d -> d.tithi() != null).map(d -> d.date().day()).toList(),
                        "the tithi disagreements");
                Disagreements.Limb<Tithi> tithi = days.days().get(0).tithi();
                same(Tithi.SHUKLA_EKADASHI, tithi.official().member(), "the text's 11th");
                same(Tithi.SHUKLA_DASHAMI, tithi.other().member(), "the modern 10th");
                check(tithi.official().change().minutesFromSunrise() < 0
                        && tithi.other().change().minutesFromSunrise() > 0, "opposite sides of sunrise");
                Disagreements.Ekadashi haribodhini = found.festivals().ekadashis().stream()
                        .filter(f -> f.tithi() == Tithi.SHUKLA_EKADASHI).findFirst().orElseThrow();
                same(List.of(1, 2), List.of(haribodhini.official().day().day(), haribodhini.other().day().day()),
                        "Haribodhini Ekadashi moves a day");
                // Every row says why, from the closed set, and the minutes it
                // turned on; the fast's reason is the 1st's tithi row's.
                check(tithi.reason() == DisagreementReason.LIMB_AT_SUNRISE
                        || tithi.reason() == DisagreementReason.SUNRISE, "a reason an instant names");
                same(tithi.reason(), haribodhini.reason(), "the fast's reason is its day's");
                same(tithi.marginMinutes(), haribodhini.marginMinutes(), "and its margin");
                check(days.months().isEmpty(), "BS 2082 decides no month apart");
                same(Optional.of(DisagreementReason.RULE), DisagreementReason.byKey("RULE"), "a reason by its key");
                same(Optional.empty(), DisagreementReason.byKey("WEATHER"), "and no other");
                String label = official.intl().render("sdk.settings.reason.limbAtSunrise.label", Map.of()).text();
                check(!label.isEmpty() && !label.contains("sdk."), "a reason's label: " + label);

                Disagreements lean = official.almanac().disagreements(modern, first, last, kathmandu, 20_700,
                        false, nepal);
                check(lean.days() == null, "the days not asked");
                same(found.festivals().ekadashis(), lean.festivals().ekadashis(), "the festivals alike");
                same("disagreements.days", refusal(() -> official.almanac().disagreements(modern, first, last,
                        kathmandu, 20_700, false, null)).field(), "a comparison of nothing is refused by name");
                // The other way round, each holding the other's lock: the same
                // days differ, which also proves the two locks are taken whatever
                // the order the caller names them in.
                same(found.days().days().size(), modern.almanac().disagreements(official, first, last, kathmandu,
                        20_700, true, null).days().days().size(), "the other way round, the same days");
            }
        });

        tests.put("two charts say where they disagree", () -> {
            // Two births twelve hours apart under one setting, and one birth
            // under two: half a day turns the lagna half the circle and moves
            // the Moon a pada at least, and one context compared with itself
            // disagrees on nothing (`03-design/chart-disagreements.md`).
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            ComparedBirth birth = new ComparedBirth(2_447_000.25, kathmandu, 20_700);
            try (Context classical = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build());
                    Context kp = teistro.context(ContextOptions.builder().profile("kp-default")
                            .ephemeris(Ephemeris.BUILTIN).build())) {
                ChartDisagreements twins = classical.chart().disagreements(classical, birth,
                        new ComparedBirth(2_447_000.75, kathmandu, 20_700), null);
                check(twins.lagna() != null && twins.lagna().first().sign() != twins.lagna().second().sign(),
                        "half a day turns the lagna");
                check(twins.nakshatra() != null, "the Moon moves a pada at least");
                check(twins.compared() >= 12, "compared " + twins.compared());
                same(classical.settingsHash(), twins.otherSettingsHash(), "the other's settings hash");

                ChartDisagreements alike = classical.chart().disagreements(classical, birth);
                check(alike.lagna() == null && alike.nakshatra() == null && alike.grahas().isEmpty()
                        && alike.dashas().isEmpty() && alike.yogas().isEmpty(), "one context agrees with itself");
                ChartDisagreements settings = classical.chart().disagreements(kp, birth, null, 2_461_000.5);
                same("kp-default", settings.otherProfile(), "the other's profile");
                same(2_461_000.5, settings.at(), "the instant compared at");
                check(refusal(() -> classical.chart().disagreements(kp,
                        new ComparedBirth(2_447_000.25, kathmandu, 999_999))).field().startsWith("disagreements.first"),
                        "a birth's refusal is named under its side");
                same("other", refusal(() -> classical.chart().disagreements(null, birth)).field(), "no other context");
            }
        });

        tests.put("a Tibetan year says its names", () -> {
            // 2026 is the 40th year of the 17th rabjung, Parabhava,
            // Fire–male–Horse (Janson, appendix B); a year before the first
            // rabjung is refused by name.
            try (Context sky = teistro.context(ContextOptions.builder().ephemeris(Ephemeris.BUILTIN).build())) {
                same(new TibetanYear(2026, 17, 40, Samvatsara.PARABHAVA, TibetanElement.FIRE, Gender.MALE,
                        TibetanAnimal.HORSE), sky.calendar().tibetanYear(2026), "2026's names");
                same("year", refusal(() -> sky.calendar().tibetanYear(1026)).field(), "before the first rabjung");
            }
        });

        tests.put("a guna total is graded into bands and said in words", () -> {
            // A total graded by Muhurta Martanda's floor, by the bands Nepal's
            // almanacs print and by a consumer's own table, and said in English
            // and Nepali (03-design/matching.md, SR-39).
            try (Context sky = teistro.context(ContextOptions.builder().build())) {
                var good = com.teispace.teistro.request.GunaBand.GOOD;
                BandWords said = sky.matching().band(com.teispace.teistro.request.BandRequest.builder()
                        .total(28).shipped("NEPALI_ALMANAC").locale("en-Latn").build());
                same(List.of(good, "NEPALI_ALMANAC", "a good match", "28 of 36 gunas: a good match"),
                        List.of(said.band(), said.bands(), said.words(), said.text()), "the almanacs' good band");
                same(com.teispace.teistro.request.GunaBand.FIT,
                        sky.matching().band(new com.teispace.teistro.request.BandRequest(28)).band(),
                        "Muhurta Martanda's floor is the default");
                same(com.teispace.teistro.request.GunaBand.UNFIT,
                        sky.matching().band(com.teispace.teistro.request.BandRequest.builder()
                                .total(17).dushkuta(true).shipped("NEPALI_ALMANAC").build()).band(),
                        "a dushkuta match joins at 18");
                same(com.teispace.teistro.request.GunaBand.MIDDLING,
                        sky.matching().band(com.teispace.teistro.request.BandRequest.builder()
                                .total(17).shipped("NEPALI_ALMANAC").build()).band(),
                        "a satkuta one above 16");
                same("३६ मध्ये २८ गुण: उत्तम",
                        sky.matching().band(com.teispace.teistro.request.BandRequest.builder()
                                .total(28).shipped("NEPALI_ALMANAC").locale("ne-Deva-NP").build()).text(),
                        "said in Nepali");
                var mine = new com.teispace.teistro.request.GunaBands("MINE", List.of(
                        new com.teispace.teistro.request.BandRow(com.teispace.teistro.request.GunaBand.UNFIT, 0),
                        new com.teispace.teistro.request.BandRow(com.teispace.teistro.request.GunaBand.EXCELLENT, 22)),
                        "a consumer");
                BandWords own = sky.matching().band(com.teispace.teistro.request.BandRequest.builder()
                        .total(22).bands(mine).build());
                same(List.of(com.teispace.teistro.request.GunaBand.EXCELLENT, "MINE", 1),
                        List.of(own.band(), own.bands(), own.row()), "a consumer's own table");
                same("band.total", refusal(() -> sky.matching().band(
                        new com.teispace.teistro.request.BandRequest(37))).field(), "a total above 36");
                same("band.shipped", refusal(() -> sky.matching().band(com.teispace.teistro.request.BandRequest
                        .builder().total(20).shipped("LAHIRI").build())).field(), "an unknown table");
                same("band.locale", refusal(() -> sky.matching().band(com.teispace.teistro.request.BandRequest
                        .builder().total(20).locale("xx-Latn").build())).field(), "a locale not loaded");
            }
        });

        tests.put("a sankalpa is said in words by its tradition's template", () -> {
            // The Himavatkhande template filled with the time at Kathmandu on 15
            // January 2026 and a performer's slots, in Sanskrit and in IAST
            // (03-design/sankalpa.md §5, SR-29).
            java.util.function.BiFunction<String, String, com.teispace.teistro.request.SankalpaWordsRequest.Builder>
                    asked = (locale, gotra) -> com.teispace.teistro.request.SankalpaWordsRequest.builder()
                            .at(2_461_055.593_75).latitudeDeg(27.7172).longitudeDeg(85.324).altitudeM(1400)
                            .utcOffsetSeconds(20_700).locale(locale)
                            .slots(com.teispace.teistro.request.SankalpaFor.builder().performer("हरिनाथशर्मा")
                                    .gotra(gotra).purpose("वाग्मतीस्नानम्").river("वाग्मती").kshetra("पाशुपत")
                                    .build());
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                SankalpaWordsAnswer said = sky.almanac().sankalpaWords(asked.apply("sa-Deva", "कौण्डिन्य").build());
                check(!said.provenance().inputHash().isEmpty(), "the request is sealed");
                same(List.of("sdk.sankalpa.himavatkhande", "sa-Deva"),
                        List.of(said.value().tradition(), said.value().locale()), "the default tradition");
                String text = said.value().text();
                check(text.startsWith("हरिः ॐ तत्सत्"), text);
                for (String piece : List.of("वाग्मतीनद्याः समीपे पाशुपतक्षेत्रे पुण्यभूमौ", "२०८२ वैक्रमाब्दे",
                        "गुरुवासरान्वितायां", "कौण्डिन्यगोत्रोत्पन्नः हरिनाथशर्मा अहं वाग्मतीस्नानम् करिष्ये ।")) {
                    check(text.contains(piece), piece);
                }
                same(Map.of("$entity", "vara.GURUVARA"), said.value().params().get("vara"), "the vara's entity");
                check(sky.almanac().sankalpaWords(asked.apply("en-Latn", "कौण्डिन्य").build()).value().text()
                        .startsWith("hariḥ oṃ tatsat"), "said in IAST");
                same("sankalpaWords.slots.gotra",
                        refusal(() -> sky.almanac().sankalpaWords(asked.apply("sa-Deva", " ").build())).field(),
                        "a blank gotra");
                same("sankalpaWords.tradition", refusal(() -> sky.almanac().sankalpaWords(
                        asked.apply("sa-Deva", "कौण्डिन्य").tradition("sdk.sankalpa.nowhere").build())).field(),
                        "an unknown tradition");
            }
        });

        tests.put("an almanac says the time a sankalpa recites", () -> {
            // 08:00 on 15 January 2026 in Kathmandu, the morning after Makara
            // sankranti: Siddharthi's year, Magha (purnimanta) and Shishira at
            // sunrise, Krishna Dwadashi in Jyeshtha at the rite, the Sun in
            // Capricorn and Jupiter in Gemini; at 04:00 it is still the 14th's,
            // and the tropical ayana turned at the solstice.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            var sidereal = com.teispace.teistro.request.AyanaReckoning.SIDEREAL;
            var tropical = com.teispace.teistro.request.AyanaReckoning.TROPICAL;
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                SankalpaAnswer found = sky.almanac().sankalpa(2_461_055.593_75, kathmandu, 20_700, null);
                Sankalpa value = found.value();
                check(!found.provenance().inputHash().isEmpty(), "the request is sealed");
                same(List.of(2026, 1, 15), List.of(value.date().year(), value.date().month(), value.date().day()),
                        "the civil day");
                same(Vara.GURUVARA, value.vara(), "a Thursday");
                same(Samvatsara.SIDDHARTHI, value.year().samvatsara(), "the year's name");
                same(2082, value.year().vikrama(), "the Vikrama year");
                same(5126, value.year().kali(), "the Kali year");
                same(2552, value.year().viraNirvana(), "the Vira Nirvana year");
                same(Masa.MAGHA, value.month().month(), "the purnimanta month");
                same(Masa.PAUSHA, value.month().amanta(), "the amanta month");
                same(Ritu.SHISHIRA, value.ritu(), "the season");
                same(Ayana.UTTARAYANA, value.ayana(), "past Makara sankranti");
                same("SIDEREAL", value.ayanaReckoning(), "the default reckoning");
                same(Tithi.KRISHNA_DWADASHI, value.tithi(), "the tithi at the rite");
                same(Nakshatra.JYESHTHA, value.nakshatra(), "the nakshatra at the rite");
                same(List.of(Rashi.CAPRICORN, Rashi.SCORPIO, Rashi.GEMINI),
                        List.of(value.sun(), value.moon(), value.jupiter()), "the three signs");
                check(value.sunrise() < value.at() && value.at() < value.nextSunrise(), "inside its day");

                same(14, sky.almanac().sankalpa(2_461_055.593_75 - 4.0 / 24, kathmandu, 20_700, sidereal)
                        .value().date().day(), "a rite before dawn is the day before's");
                double between = 2_461_045.6;
                same(Ayana.DAKSHINAYANA, sky.almanac().sankalpa(between, kathmandu, 20_700, sidereal).value().ayana(),
                        "not yet in Makara");
                same(Ayana.UTTARAYANA, sky.almanac().sankalpa(between, kathmandu, 20_700, tropical).value().ayana(),
                        "past the solstice");
                same("sankalpa.utcOffsetSeconds",
                        refusal(() -> sky.almanac().sankalpa(between, kathmandu, 999_999, null)).field(),
                        "a clock out of range is refused by name");
            }
        });

        tests.put("a festival pack lists its rules with their values", () -> {
            // The central holidays' pack says what each rule is, and marks a
            // day the moon decides (03-design/india-central-holidays.md).
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                Map<?, ?> listing = sky.almanac().festivalPack("INDIA_CENTRAL");
                check("INDIA_CENTRAL".equals(listing.get("pack")), "the pack is named");
                boolean marked = false;
                for (Object row : (List<?>) listing.get("rules")) {
                    Map<?, ?> rule = (Map<?, ?>) row;
                    marked |= "EID_AL_FITR".equals(rule.get("key")) && "MOON_SIGHTING".equals(rule.get("subjectTo"));
                }
                check(marked, "a day the moon decides is marked");
                // The fast a text gives (SR-62): Shivaratri's.
                boolean fasted = false;
                for (Object row : (List<?>) sky.almanac().festivalPack("DHARMASINDHU").get("rules")) {
                    Map<?, ?> rule = (Map<?, ?>) row;
                    if ("SHIVARATRI".equals(rule.get("key"))) {
                        Map<?, ?> fast = (Map<?, ?>) ((List<?>) ((Map<?, ?>) rule.get("meta")).get("fast")).get(0);
                        fasted = "UPAVASA".equals(fast.get("kind")) && "PARANA".equals(fast.get("end"));
                    }
                }
                check(fasted, "a vrata says the fast its text gives");
                // The Jain pack names each rule's sect (SR-59).
                boolean digambara = false;
                for (Object row : (List<?>) sky.almanac().festivalPack("JAIN").get("rules")) {
                    Map<?, ?> rule = (Map<?, ?>) row;
                    if ("DASA_LAKSHANA".equals(rule.get("key"))) {
                        digambara = List.of("DIGAMBARA").equals(((Map<?, ?>) rule.get("meta")).get("communities"));
                    }
                }
                check(digambara, "Das Lakshana is the Digambaras'");
                TeistroException unknown = refusal(() -> sky.almanac().festivalPack("NO_SUCH_PACK"));
                check("pack.pack".equals(unknown.field()), "the refusal names the field");
            }
        });

        tests.put("an almanac says the period of impurity after a death", () -> {
            // A sapinda's death at 10:00 on 11 January 2026 in Kathmandu: ten
            // days by the relation's row, from the 11th; heard fifty days on,
            // three days by the late table's row within ninety; a second death
            // three days later, during the first, ends with it.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1337));
            double at = 2_461_051.677_083;
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                AshauchRequest.Builder died = AshauchRequest.builder()
                        .relation(AshauchRelation.SAPINDA)
                        .event(AshauchEventDeath.builder().at(at).build());
                AshauchAnswer found = sky.almanac().ashauch(died.key("grandfather").build(), kathmandu, 20_700);
                Ashauch value = found.value();
                check(!found.provenance().inputHash().isEmpty(), "the request is sealed");
                same("grandfather", value.key(), "the request's key");
                same(AshauchKind.DEATH, value.kind(), "a death's");
                same("RELATION", value.clause().clause(), "the relation's row");
                check(!value.clause().said().isEmpty(), "the row's text");
                same(10, value.days(), "ten days");
                same(new AshauchLengthFull(), value.length(), "the full period");
                same(List.of(2026, 1, 11),
                        List.of(value.dayOne().year(), value.dayOne().month(), value.dayOne().day()),
                        "the first day");
                same("DAYLIGHT", value.dayOneBy().by(), "a death by day");
                check(value.end() > value.start(), "it ends after it begins");
                check(value.overlap() == null, "nothing was running");
                same("DHARMASINDHU", value.table(), "the default table");

                Ashauch heard = sky.almanac().ashauch(died.key("heard").heardAt(at + 50).build(), kathmandu,
                        20_700).value();
                same("LATE", heard.clause().clause(), "heard past the period");
                same(90, heard.clause().withinDays(), "the late table's row");
                same(false, heard.clause().abroad(), "not abroad");
                same(new AshauchLengthDays(3), heard.length(), "three days");

                Ashauch second = sky.almanac().ashauch(AshauchRequest.builder()
                        .key("second").relation(AshauchRelation.SAPINDA)
                        .event(AshauchEventDeath.builder().at(at + 3).build())
                        .during(List.of(value.running())).build(), kathmandu, 20_700).value();
                same("ENDS_WITH_EARLIER", second.overlap().overlap(), "a death during the first");
                same("grandfather", second.overlap().earlier(), "the earlier period's key");
                same(value.end(), second.end(), "it ends with the earlier");

                Ashauch mitakshara = sky.almanac().ashauch(AshauchRequest.builder()
                        .key("mitakshara").relation(AshauchRelation.SAPINDA)
                        .event(AshauchEventDeath.builder().at(at).build()).build(), kathmandu, 20_700,
                        AshauchTradition.MITAKSHARA).value();
                same("MITAKSHARA", mitakshara.table(), "the table its tradition names");
                same(10, mitakshara.days(), "a sapinda's ten days");
            }
        });

        tests.put("an almanac says a household, a relation, a rite and the death time", () -> {
            // A father dies at 10:00 on 11 January 2026 in Kathmandu and the
            // mother at 14:00 on 15 January: the son keeps the father's end and
            // a pakshini, a sapinda's second period ends with the first. The
            // relation resolver and the rite answer without a sky; the
            // death-time check reads the Moon.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1337));
            double father = 2_461_051.677_083;
            double mother = 2_461_055.843_75;
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                HouseholdTie.Builder child = HouseholdTie.builder().relation(AshauchRelation.CHILD);
                HouseholdTie.Builder sapinda = HouseholdTie.builder().relation(AshauchRelation.SAPINDA);
                Household household = new Household(
                        List.of(
                                new HouseholdEvent(AshauchEventDeath.builder().at(father)
                                        .deceased(Deceased.builder().sex(AshauchSex.MALE).build()).build(), "father"),
                                new HouseholdEvent(AshauchEventDeath.builder().at(mother)
                                        .deceased(Deceased.builder().sex(AshauchSex.FEMALE).build()).build(), "mother")),
                        List.of(
                                new HouseholdObserver("son", List.of(
                                        child.event("father").build(), child.event("mother").build())),
                                new HouseholdObserver("nephew", List.of(
                                        sapinda.event("father").build(), sapinda.event("mother").build()))));
                HouseholdAnswer found = sky.almanac().household(household, kathmandu, 20_700, null);
                check(!found.provenance().inputHash().isEmpty(), "the request is sealed");
                HouseholdPeriods son = found.value().observers().get(0);
                HouseholdPeriods nephew = found.value().observers().get(1);
                same("MOTHER_AFTER_FATHER", son.periods().get(1).overlap().overlap(), "the father's end and more");
                same(son.periods().get(1).end(), son.pureAt(), "pure when the last ends");
                same("ENDS_WITH_EARLIER", nephew.periods().get(1).overlap().overlap(), "a sapinda's second");
                same(nephew.periods().get(0).end(), nephew.pureAt(), "pure with the first");
                TeistroException unknown = refusal(() -> sky.almanac().household(new Household(List.of(),
                        List.of(new HouseholdObserver("son", List.of(child.event("uncle").build())))), kathmandu, 20_700, null));
                same("household.household.observers[0].ties[0].event", unknown.field(), "the tie's event");

                Ashauch first = sky.almanac().ashauch(AshauchRequest.builder()
                        .key("first").relation(AshauchRelation.SAPINDA)
                        .event(AshauchEventDeath.builder().at(father).build()).build(), kathmandu, 20_700).value();
                Ashauch second = sky.almanac().ashauch(AshauchRequest.builder()
                        .key("second").relation(AshauchRelation.SAPINDA)
                        .event(AshauchEventDeath.builder().at(father + 9.55).build())
                        .during(List.of(first.running())).build(), kathmandu, 20_700).value();
                same("LAST_NIGHT", second.overlap().overlap(), "known in the last night");
                same(first.end(), second.overlap().from(), "its days added from the first's end");
                same(first.end(), second.running().extendedFrom(), "a running period carries them");
                same(second.overlap().days(), second.running().extendedDays(), "and how many");

                Kin kin = sky.almanac().ashauchKin(KinQuery.builder().kin(KinAsked.builder()
                        .path(List.of(KinStep.FATHER, KinStep.FATHER, KinStep.SON, KinStep.SON))
                        .observer(KinObserver.builder().sex(AshauchSex.MALE).build()).build()).build());
                same(AshauchRelation.SAPINDA, kin.relation(), "a first cousin is a sapinda");
                same(KinKeeps.PERIOD, kin.keeps(), "who keeps the period");
                same(3, kin.degree().observer(), "the third from the common forebear");
                TeistroException back = refusal(() -> sky.almanac().ashauchKin(KinQuery.builder().kin(KinAsked.builder()
                        .path(List.of(KinStep.SON, KinStep.FATHER))
                        .observer(KinObserver.builder().sex(AshauchSex.MALE).build()).build()).build()));
                same("kin.kin.path[1]", back.field(), "the step that leads back");
                AshauchRiteAnswer rite = sky.almanac().ashauchRite(RiteQuery.builder().rite(AshauchRiteAsked.builder()
                        .rite(AshauchRite.MARRIAGE).begun(true).noOtherWay(true).build()).build());
                same(RiteVerdict.GOES_ON, rite.verdict(), "a marriage past its nandishraddha");

                DeathTimeAnswer death = sky.almanac().deathTime(father, null, kathmandu, 20_700, null);
                same("DHARMASINDHU", death.value().table(), "the default lists");
                same(death.value().death().moon() == Rashi.AQUARIUS || death.value().death().moon() == Rashi.PISCES,
                        death.value().death().panchaka(), "the panchaka is the Moon's sign");
                check(death.value().cremation() == null, "no burning given");
                TeistroException early = refusal(() -> sky.almanac().deathTime(father, father - 1, kathmandu, 20_700,
                        null));
                same("deathTime.crematedAt", early.field(), "a burning before the death");
            }
        });

        tests.put("an almanac draws the sky at a place and an instant", () -> {
            // Kathmandu at 18:00 UTC on 31 October 2026 over the built-in sky
            // (03-design/sky-view.md): the nine grahas, the twenty-seven
            // yogataras with Spica Chitra's, the ecliptic at every fifth degree
            // with its two crossings and the horizon at every fifth degree.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                SkyViewAnswer found = sky.almanac().skyView(2_461_345.25, kathmandu, null, null, null, null, null,
                        null);
                SkyView view = found.value();
                check(!found.provenance().contentHash().isEmpty(), "the sky is sealed");
                same(9, view.grahas().size(), "the nine grahas");
                same(Graha.MOON, view.graha(Graha.MOON).orElseThrow().graha(), "the Moon by its member");
                same(27, view.stars().size(), "the twenty-seven yogataras");
                same(Star.SPICA, view.stars().get(13).star(), "Chitra's yogatara");
                same(Nakshatra.CHITRA, view.stars().get(13).nakshatra(), "Spica's nakshatra");
                same(74, view.ecliptic().size(), "every fifth degree and the two crossings");
                same(72, view.horizon().size(), "every fifth degree of azimuth");
                same(1L, view.ecliptic().stream().filter(point -> "ASCENDANT".equals(point.kind())).count(),
                        "one ascendant");
                SkyView few = sky.almanac().skyView(2_461_345.25, kathmandu, List.of(Graha.MOON), List.of(), 30.0,
                        null, 0.0, null).value();
                same(14, few.ecliptic().size(), "every thirtieth degree and the two crossings");
                same(few.grahas().get(0).altitudeDeg(), few.grahas().get(0).refractedAltitudeDeg(),
                        "no air, no refraction");
                TeistroException coarse = refusal(() -> sky.almanac().skyView(2_461_345.25, kathmandu, null, null,
                        0.0, null, null, null));
                same("skyView.eclipticStepDeg", coarse.field(), "a step below the least");
            }
        });

        tests.put("an almanac reads the panchanga's own longitudes", () -> {
            // The Sun's and the Moon's sidereal longitudes as the day's limbs
            // read them (03-design/panchanga-reach.md §3): one answer for each
            // instant in its order, the elongation and the sum consistent with
            // the two, the limbs read off them, and no instant refused by name.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                LimbAnglesAnswer found = sky.almanac().limbAngles(kathmandu, List.of(2_461_345.25, 2_461_360.5));
                check(!found.provenance().contentHash().isEmpty(), "the angles are sealed");
                same(List.of(2_461_345.25, 2_461_360.5), found.value().stream().map(LimbAngles::at).toList(),
                        "one answer for each instant, in its order");
                LimbAngles first = found.value().get(0);
                double apart = ((first.moonDeg() - first.sunDeg()) % 360 + 360) % 360;
                check(Math.abs(first.elongationDeg() - apart) < 1e-9, "the elongation is the Moon less the Sun");
                check(Math.abs(first.yogaDeg() - (first.moonDeg() + first.sunDeg()) % 360) < 1e-9,
                        "the sum is the Moon plus the Sun");
                same(Tithi.KRISHNA_SAPTAMI, first.tithi(), "the tithi off the elongation");
                same(Nakshatra.PUNARVASU, first.nakshatra(), "the nakshatra off the Moon");
                same(Tithi.SHUKLA_SAPTAMI, found.value().get(1).tithi(), "the second instant's tithi");
                TeistroException none = refusal(() -> sky.almanac().limbAngles(kathmandu, List.of()));
                same("limbAngles.instants", none.field(), "no instant");
            }
        });

        tests.put("an almanac reads the season's blackouts", () -> {
            // Chaturmas, the malmas and Kharmas over 2026 by nepali-drik
            // (03-design/panchanga-reach.md §2): five stretches in order, the
            // malmas in May and June, and asta refused by name.
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                CalendarDate first = Civil.date(Calendar.GREGORIAN, 2026, 1, 1);
                BlackoutsAnswer found = sky.almanac().blackouts(first, Civil.date(Calendar.GREGORIAN, 2026, 12, 31),
                        20_700, List.of(BlackoutKind.CHATURMAS, BlackoutKind.ADHIKA_MASA, BlackoutKind.KHARMAS));
                same(List.of(BlackoutKind.KHARMAS, BlackoutKind.KHARMAS, BlackoutKind.ADHIKA_MASA,
                        BlackoutKind.CHATURMAS, BlackoutKind.KHARMAS),
                        found.value().stream().map(Blackout::kind).toList(), "five stretches in order");
                Interval malmas = found.value().get(2).at();
                check(2_461_177 < malmas.fromJd() && malmas.toJd() < 2_461_207, "the malmas in May and June");
                TeistroException asta = refusal(() -> sky.almanac().blackouts(first, first, 20_700,
                        List.of(BlackoutKind.GURU_ASTA)));
                same("blackouts.kinds", asta.field(), "asta is the muhurta search's");
            }
        });

        tests.put("an almanac places the sky in a camera picture", () -> {
            // The same sky through a camera (03-design/sky-pose.md): the sky
            // is the sky view's, one placement for each of its points, the
            // Moon in the middle of a camera pointed at it, and a field of a
            // half-sky refused by name.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                SkyView view = sky.almanac().skyView(2_461_345.25, kathmandu, null, null, null, null, null, null)
                        .value();
                GrahaSky moon = view.graha(Graha.MOON).orElseThrow();
                com.teispace.teistro.request.DevicePose pose = new com.teispace.teistro.request.DevicePose(
                        moon.refractedAltitudeDeg(), 0.75, moon.azimuthDeg(), 50.0, 30.0);
                SkyPoseAnswer found = sky.almanac().skyPose(2_461_345.25, kathmandu, pose, null, null, null, null,
                        null, null);
                SkyPose seen = found.value();
                check(!found.provenance().contentHash().isEmpty(), "the pose is sealed");
                same(view, seen.sky(), "the sky is the sky view's");
                same(9, seen.screen().grahas().size(), "a placement for each graha");
                same(27, seen.screen().stars().size(), "a placement for each yogatara");
                ScreenPlacement centre = seen.screen().grahas().get(1);
                check(centre.inView() && Math.abs(centre.x() - 0.5) < 1e-9 && Math.abs(centre.y() - 0.5) < 1e-9,
                        "the Moon in the middle");
                check(seen.ascendant().isPresent(), "a rising point");
                TeistroException wide = refusal(() -> sky.almanac().skyPose(2_461_345.25, kathmandu,
                        new com.teispace.teistro.request.DevicePose(0.0, 1.0, 0.0, 180.0, 0.0), null, null, null,
                        null, null, null));
                same("skyPose.pose.horizontalFovDeg", wide.field(), "a field of a half-sky");
            }
        });

        tests.put("an almanac says the rites of a death's first year", () -> {
            // A death in Kathmandu at Julian day 2461333.677083: the sixteen
            // each in its place, fifteen of them first done on the
            // sapindana's day; under Nepal's readings the first abdika is
            // kept on the eleventh day and the anniversary is the second.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1337));
            try (Context sky = teistro.context(ContextOptions.builder().profile("nepali-drik")
                    .ephemeris(Ephemeris.BUILTIN).build())) {
                FirstYearRequest.Builder died = FirstYearRequest.builder().key("GRANDFATHER").at(2_461_333.677_083);
                FirstYearAnswer found = sky.almanac().firstYear(died.build(), kathmandu, 20_700);
                FirstYearSchedule value = found.value();
                check(!found.provenance().inputHash().isEmpty(), "the request is sealed");
                same("GRANDFATHER", value.key(), "the request's key");
                same(16L, value.rites().stream().filter(r -> r.place() != null).count(), "the sixteen");
                same(15L, value.rites().stream().filter(r -> r.drawnTo() != null).count(),
                        "drawn to the sapindana");
                same("ADYA_MASIKA", value.rites().get(0).rite(), "the first monthly first");
                FirstYearRite sapindana = value.rites().stream().filter(r -> r.rite().equals("SAPINDANA"))
                        .findFirst().orElseThrow();
                same(value.sapindana(), sapindana.day(), "the sapindana on its day");

                FirstYearSchedule nepal = sky.almanac().firstYear(died.firstAbdika(FirstAbdika.ELEVENTH_DAY)
                        .firstYearAdhika(FirstYearAdhika.NIJA).build(), kathmandu, 20_700).value();
                FirstYearRite first = nepal.rites().stream()
                        .filter(r -> r.rite().equals("ABDIKA") && Integer.valueOf(1).equals(r.year()))
                        .findFirst().orElseThrow();
                same(nepal.eleventhDay(), first.day(), "the first abdika on the eleventh day");
                check(nepal.rites().stream()
                        .anyMatch(r -> r.rite().equals("ABDIKA") && Integer.valueOf(2).equals(r.year())),
                        "the anniversary is the second");
            }
        });

        tests.put("an almanac writes its festivals as an iCalendar feed", () -> {
            // Dashain 2025 at Kathmandu: one event for each observance and fast
            // the festival answer gives, Vijaya Dashami on 2 October, every
            // line CRLF and at most 75 octets, the same request the same bytes.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            CalendarDate first = Civil.date(Calendar.GREGORIAN, 2025, 9, 20);
            CalendarDate last = Civil.date(Calendar.GREGORIAN, 2025, 11, 10);
            var panchanga = new com.teispace.teistro.request.FestivalRequest(com.teispace.teistro.request.FestivalRules.NEPAL_PANCHANGA);
            try (Context sky = teistro.context(ContextOptions.builder().nepalOfficial().build())) {
                FeedOptions options = FeedOptions.defaults().withName("Dashain").withStampUnixSeconds(1_767_225_600L);
                String ics = sky.almanac().festivalCalendar(first, last, kathmandu, 20_700, panchanga, options);
                check(ics.startsWith("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n"), "a calendar");
                check(ics.contains("X-WR-CALNAME:Dashain\r\n"), "its name");
                FestivalAnswer answer = sky.almanac().festivals(first, last, kathmandu, 20_700, panchanga);
                same(answer.observances().size() + answer.ekadashis().size() + answer.dated().size(),
                        ics.split("DTSTART;VALUE=DATE:", -1).length - 1, "one whole-day event an occurrence");
                long parana = answer.ekadashis().stream()
                        .filter(fast -> fast.parana() != null && fast.parana().kept() != null).count();
                check(parana > 0, "a fast keeps a parana");
                same((int) parana, ics.split("\r\nDTSTART:", -1).length - 1, "one timed event a parana");
                DatedObservance tula = answer.dated().stream()
                        .filter(day -> day.rule().equals("TULA_SANKRANTI")).findFirst().orElseThrow();
                same("TULA_SANKRANTI", tula.rule(), "Kartik's sankranti");
                same(java.util.List.of(10, 18), java.util.List.of(tula.day().month(), tula.day().day()), "on 18 October");
                same(java.util.List.of(Calendar.BIKRAM_SAMBAT, 7, 1),
                        java.util.List.of(tula.on().calendar(), tula.on().month(), tula.on().day()), "Kartik 1");
                check(ics.replace("\r\n ", "").contains(
                        "DTSTART;VALUE=DATE:20251002\r\nDTEND;VALUE=DATE:20251003\r\nSUMMARY:Vijaya Dashami\r\n"),
                        "Vijaya Dashami on 2 October");
                for (String line : ics.split("\r\n")) {
                    check(line.getBytes(java.nio.charset.StandardCharsets.UTF_8).length <= 75, "folded: " + line);
                }
                same(ics, sky.almanac().festivalCalendar(first, last, kathmandu, 20_700, panchanga, options),
                        "the same bytes");
                check(!sky.almanac().festivalCalendar(first, last, kathmandu, 20_700, panchanga,
                        options.withoutRefresh()).contains("REFRESH-INTERVAL"), "no refresh when asked for none");
                check(sky.almanac().festivalCalendar(first, last, kathmandu, 20_700, panchanga).contains("DTSTAMP:"),
                        "stamped now when left out");
                var day = new com.teispace.teistro.request.DayAsked(20, 9, 2025);
                String hinted = sky.almanac().festivalCalendar(com.teispace.teistro.request.FestivalCalendarRequest.builder()
                        .first(day).latitudeDeg(27.7172).longitudeDeg(85.324).altitudeM(1400).utcOffsetSeconds(20_700)
                        .festivals(panchanga).stampUnixSeconds(1_767_225_600L).color("gold").build());
                check(hinted.contains("COLOR:gold\r\n"), "the colour reaches the feed");
                byte[] digest = sky.almanac().digest(com.teispace.teistro.request.DigestRequest.builder()
                        .first(day).days(3).latitudeDeg(27.7172).longitudeDeg(85.324).altitudeM(1400)
                        .utcOffsetSeconds(20_700).festivals(panchanga).build());
                check(com.teispace.teistro.blob.Digest.decode(digest).dayCount() == 3, "a digest of three days");
            }
        });

        tests.put("a provider written in Java stands behind the Surya Siddhanta", () -> {
            // A chain entry too, so the text takes its modern sunrise from
            // it under the committee's profile, and what it throws there
            // reaches the caller as itself.
            Observer kathmandu = new Observer(new Longitude(85.324), new Latitude(27.7172), new Altitude(1400));
            Line line = new Line(null);
            try (Context sky = teistro.context(ContextOptions.builder()
                    .nepalOfficial(EphemerisChoice.of(line)).build())) {
                String stamp = sky.positions(new double[] {2_451_545.0}, List.of(Body.SUN)).provenance().provider()
                        .dataVersion();
                check(stamp.contains("sunrise from line"), "the provider's sunrise: " + stamp);
                line.calls = 0;
                try {
                    sky.chart().found(2_451_545.0, kathmandu, 20_700, ChartOptions.none());
                } catch (TeistroException noSky) {
                    // A straight line is no sky; what is held is that it was asked.
                }
                check(line.calls > 0, "the provider behind the text was asked");
            }
            IllegalStateException thrown = new IllegalStateException("the engine is not ready");
            try (Context failing = teistro.context(ContextOptions.builder()
                    .nepalOfficial(EphemerisChoice.of(new Line(thrown))).build())) {
                try {
                    failing.chart().found(2_451_545.0, kathmandu, 20_700, ChartOptions.none());
                    throw new AssertionError("the provider's exception did not reach the caller");
                } catch (IllegalStateException found) {
                    check(found == thrown, "the provider's own exception, not a copy");
                }
            }
        });

        tests.put("an ephemeris is plugged in by naming its platform binary", () -> {
            // Runs only where the adapter is built, as every binding's plugin
            // test does: a checkout has neither the adapter nor its data.
            String adapter = System.getenv("TEISTRO_ADAPTER_LIBRARY");
            if (adapter == null || adapter.isEmpty()) {
                System.out.println("      (no TEISTRO_ADAPTER_LIBRARY: the plugin itself was not loaded)");
                return;
            }
            try (Context sky = teistro.context(ContextOptions.builder().profile("parashari-classical")
                    .ephemeris(Plugin.of(adapter)).build())) {
                double sun = sky.positions(new double[] {2_451_545.0}, List.of(Body.SUN)).at(0, 0).longitude();
                check(Math.abs(sun - 280.37) < 0.5, "a real engine answered: " + sun);
                // And its own functions came with it, which no SDK operation
                // offers: the engine names itself and describes each of them.
                same(expectedEngine(), ((Map<?, ?>) sky.engine().manifest()).get("engine"), "the engine's manifest");
                check(!sky.engine().names().isEmpty(), "the engine brought none of its own operations");
                for (String name : sky.engine().names()) {
                    check(sky.engine().signature(name).isPresent(), name + " came without its signature");
                }
            }
        });

        tests.put("JSON is read strictly", () -> {
            same(List.of(1L, 2.5, "x", true), Json.read("[1, 2.5, \"x\", true]"), "values");
            for (String bad : List.of("{\"a\": 1, \"a\": 2}", "[1,]", "01", "[1] [2]", "\"\\q\"")) {
                try {
                    Json.read(bad);
                    throw new AssertionError("read " + bad);
                } catch (IllegalArgumentException expected) {
                    // refused, as it should be
                }
            }
        });

        tests.put("every record's example request reads into its type and writes back as itself", () -> {
            // The fixture the agent server's tests send too: one request a
            // record, so a request type that reads it wrong fails here.
            List<?> examples = (List<?>) Json.read(java.nio.file.Files.readString(
                    java.nio.file.Path.of("crates/sdk/tests/requests.json")));
            java.util.Set<String> untyped = java.util.Set.of("engine.call", "engine.manifest");
            java.util.Set<String> read = new java.util.TreeSet<>();
            for (Object example : examples) {
                Map<?, ?> one = (Map<?, ?>) example;
                String record = (String) one.get("record");
                if (untyped.contains(record)) {
                    continue;
                }
                read.add(record);
                RequestJson request = Requests.read(record, one.get("request"));
                same(request, Requests.read(record, Json.read(Json.write(request))), record + " written and read again");
            }
            same(new java.util.TreeSet<>(Requests.records()), read, "the records with a typed request");
        });

        tests.put("every record's deep example writes back as the JSON it was read from", () -> {
            // Generated by `cargo xtask gen ffi`: every field written and a
            // catalogue member wherever one stands, so a member nested
            // anywhere that the generated records write otherwise than as
            // its key fails here.
            List<?> examples = (List<?>) Json.read(java.nio.file.Files.readString(
                    java.nio.file.Path.of("crates/sdk/tests/deep-requests.json")));
            java.util.Set<String> read = new java.util.TreeSet<>();
            for (Object example : examples) {
                Map<?, ?> one = (Map<?, ?>) example;
                String record = (String) one.get("record");
                read.add(record);
                RequestJson request = Requests.read(record, one.get("request"));
                same(one.get("request"), Json.read(Json.write(request)), record + "'s deep example written back");
            }
            same(new java.util.TreeSet<>(Requests.records()), read, "the records with a deep example");
        });

        tests.put("every reading a chart's options name takes the request type the SDK reads", () -> {
            // `ChartOptions` is written by hand and `ChartFoundRequest` is
            // generated from the SDK's schema of the same request, so each
            // setter named after a field of the one takes the other's type:
            // a setter left on `Object`, or on the wrong type, fails here.
            Map<String, java.lang.reflect.Type> fields = new java.util.HashMap<>();
            for (java.lang.reflect.RecordComponent field : ChartFoundRequest.class.getRecordComponents()) {
                fields.put(field.getName(), field.getGenericType());
            }
            int checked = 0;
            for (java.lang.reflect.Method setter : ChartOptions.Builder.class.getMethods()) {
                java.lang.reflect.Type field = fields.get(setter.getName());
                if (setter.getParameterCount() != 1 || field == null
                        || !(field instanceof Class<?> type && RequestJson.class.isAssignableFrom(type))) {
                    continue;
                }
                same(field, setter.getGenericParameterTypes()[0], "ChartOptions.Builder." + setter.getName());
                checked += 1;
            }
            check(checked >= 20, "the readings were found: " + checked);
        });

        tests.put("a request type refuses what the SDK would, naming the field", () -> {
            try {
                Requests.read("time.convert", Json.read("{\"jd\": 2451545.0, \"from\": \"UTX\", \"to\": \"TT\"}"));
                throw new AssertionError("a scale the SDK does not read was read");
            } catch (IllegalArgumentException e) {
                check(e.getMessage().contains("ScaleRequest.from"), e.getMessage());
            }
            try {
                VarshaRequest.builder().through(70_000).build();
                throw new AssertionError("a year past a u16 was taken");
            } catch (IllegalArgumentException e) {
                check(e.getMessage().contains("VarshaRequest.through"), e.getMessage());
            }
            try {
                VarshaRequest.builder().build();
                throw new AssertionError("a request without its required year was built");
            } catch (NullPointerException e) {
                check(e.getMessage().contains("VarshaRequest.through"), e.getMessage());
            }
        });

        List<String> failed = new ArrayList<>();
        tests.put("every release platform is named from what its JVM reports", () -> {
            // One row per platform the release builds; `check-lints` holds
            // this list to `xtask/src/platform.rs`.
            String[][] hosts = {
                {"Linux", "amd64", "false", "linux-x64"},
                {"Linux", "aarch64", "false", "linux-arm64"},
                {"Linux", "amd64", "true", "linux-x64-musl"},
                {"Linux", "aarch64", "true", "linux-arm64-musl"},
                {"Mac OS X", "aarch64", "false", "darwin-arm64"},
                {"Mac OS X", "x86_64", "false", "darwin-x64"},
                {"Windows 11", "amd64", "false", "win32-x64"},
                {"Windows Server 2025", "aarch64", "false", "win32-arm64"},
            };
            for (String[] host : hosts) {
                same(host[3], Host.platform(host[0], host[1], Boolean.parseBoolean(host[2])), host[0] + " " + host[1]);
            }
            // musl is a Linux question only, and an architecture no release
            // builds is named as itself, so the refusal can say it.
            same("darwin-arm64", Host.platform("Mac OS X", "aarch64", true), "no musl off Linux");
            same("linux-riscv64", Host.platform("Linux", "riscv64", false), "an unbuilt architecture");
            same("teistro_ffi.dll", Host.fileName("Windows 11"), "Windows");
            same("libteistro_ffi.dylib", Host.fileName("Mac OS X"), "macOS");
            same("libteistro_ffi.so", Host.fileName("Linux"), "Linux");
        });

        tests.put("a packaged library is written once, hashed, and refused when it is not the one staged", () -> {
            java.nio.file.Path root = java.nio.file.Files.createTempDirectory("teistro-cache-test");
            byte[] bytes = "a library's bytes".getBytes(java.nio.charset.StandardCharsets.UTF_8);
            String digest = java.util.HexFormat.of().formatHex(
                    java.security.MessageDigest.getInstance("SHA-256").digest(bytes));
            java.util.function.Supplier<java.io.InputStream> stream = () -> new java.io.ByteArrayInputStream(bytes);
            java.nio.file.Path written = NativeCache.extract(stream.get(), digest, root, "9.9.9", "lib.so");
            same(digest, NativeCache.sha256(written), "written whole");
            same(written, NativeCache.extract(stream.get(), digest, root, "9.9.9", "lib.so"), "found again");
            // Bytes that do not hash to the staged digest leave nothing behind.
            String other = "0".repeat(64);
            try {
                NativeCache.extract(stream.get(), other, root, "9.9.9", "lib.so");
                throw new AssertionError("a mismatched library was written");
            } catch (java.io.IOException expected) {
                check(expected.getMessage().contains(other), "names the digest: " + expected.getMessage());
            }
            try (var left = java.nio.file.Files.list(root.resolve("teistro-9.9.9-" + other))) {
                same(0L, left.filter(path -> !path.getFileName().toString().equals(NativeCache.LOCK_FILE)).count(),
                        "no library or part file left behind");
            }
            // A cached file someone changed is refused, not replaced.
            if (root.getFileSystem().supportedFileAttributeViews().contains("posix")) {
                java.nio.file.Files.setPosixFilePermissions(written,
                        java.nio.file.attribute.PosixFilePermissions.fromString("rw-------"));
            }
            java.nio.file.Files.write(written, "tampered".getBytes(java.nio.charset.StandardCharsets.UTF_8));
            try {
                NativeCache.extract(stream.get(), digest, root, "9.9.9", "lib.so");
                throw new AssertionError("a tampered library was used");
            } catch (java.io.IOException expected) {
                check(expected.getMessage().contains("delete it"), "says what to do: " + expected.getMessage());
            }
        });

        tests.put("threads extracting at once converge on one file", () -> {
            java.nio.file.Path root = java.nio.file.Files.createTempDirectory("teistro-cache-race");
            byte[] bytes = new byte[1 << 20];
            new java.util.Random(7).nextBytes(bytes);
            String digest = java.util.HexFormat.of().formatHex(
                    java.security.MessageDigest.getInstance("SHA-256").digest(bytes));
            List<java.util.concurrent.Future<java.nio.file.Path>> found = new ArrayList<>();
            try (var pool = java.util.concurrent.Executors.newFixedThreadPool(8)) {
                for (int i = 0; i < 8; i++) {
                    found.add(pool.submit(() -> NativeCache.extract(new java.io.ByteArrayInputStream(bytes), digest,
                            root, "9.9.9", "lib.so")));
                }
            }
            java.nio.file.Path first = found.get(0).get();
            for (var one : found) {
                same(first, one.get(), "one file");
            }
            try (var left = java.nio.file.Files.list(first.getParent())) {
                same(List.of("lib.so"), left.map(path -> path.getFileName().toString())
                        .filter(name -> !name.equals(NativeCache.LOCK_FILE)).sorted().toList(),
                        "and no part files");
            }
        });

        tests.put("a cache directory another may write to is refused", () -> {
            java.nio.file.Path root = java.nio.file.Files.createTempDirectory("teistro-cache-shared");
            if (!root.getFileSystem().supportedFileAttributeViews().contains("posix")) {
                return;
            }
            java.nio.file.Path dir = java.nio.file.Files.createDirectory(root.resolve("teistro-9.9.9-" + "1".repeat(64)));
            java.nio.file.Files.setPosixFilePermissions(dir,
                    java.nio.file.attribute.PosixFilePermissions.fromString("rwxrwxrwx"));
            try {
                NativeCache.extract(new java.io.ByteArrayInputStream(new byte[0]), "1".repeat(64), root, "9.9.9",
                        "lib.so");
                throw new AssertionError("a shared directory was used");
            } catch (java.io.IOException expected) {
                check(expected.getMessage().contains(NativeCache.CACHE_PROPERTY), "says how: " + expected.getMessage());
            }
            java.nio.file.Path fresh = NativeCache.extract(new java.io.ByteArrayInputStream(new byte[0]),
                    "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", root, "9.9.9", "lib.so");
            same("rwx------", java.nio.file.attribute.PosixFilePermissions.toString(
                    java.nio.file.Files.getPosixFilePermissions(fresh.getParent())), "a new directory is private");
        });

        SweepTest.add(tests, teistro);
        WesternTest.add(tests, teistro);
        UnitsTest.add(tests, teistro);
        VedicTest.add(tests, teistro);

        for (Map.Entry<String, Test> test : tests.entrySet()) {
            try {
                test.getValue().run();
                System.out.println("ok    " + test.getKey());
            } catch (Exception | AssertionError e) {
                failed.add(test.getKey());
                System.out.println("FAIL  " + test.getKey() + ": " + e);
            }
        }
        System.out.println(tests.size() - failed.size() + " passed, " + failed.size() + " failed, against "
                + teistro.path());
        if (!failed.isEmpty()) {
            System.exit(1);
        }
    }
}
