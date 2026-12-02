package com.teispace.teistro;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.Arena;
import java.lang.foreign.ValueLayout;
import java.lang.ref.Cleaner;
import java.util.HashMap;
import java.util.HexFormat;
import java.util.List;
import java.util.Map;
import java.util.function.Supplier;
import java.util.concurrent.locks.ReentrantLock;

import com.teispace.teistro.blob.Positions;
import com.teispace.teistro.ffi.Native;
import com.teispace.teistro.request.RecordOf;
import com.teispace.teistro.request.RequestJson;

/**
 * A context: a profile, its settings and a locale, over an ephemeris. Every
 * computation is a method of one.
 *
 * <p>Close it, with {@code try}-with-resources: a {@link Cleaner} frees a
 * context nobody closed, but only when the collector happens to run.
 *
 * <p>A context is used by one thread at a time and may move between
 * threads; each call holds the context's lock, so two threads that share
 * one wait for each other rather than race on the library's state.
 */
public final class Context implements AutoCloseable {
    private static final Cleaner CLEANER = Cleaner.create();
    /**
     * The standard conventions, zeroed as they cross. A consumer's positions
     * request carries them only to fill the port's struct: the context states
     * its own settings' conventions over them.
     */
    static final Conventions STANDARD_CONVENTIONS = new Conventions(0, 0L, 0.0);
    private static final java.util.concurrent.atomic.AtomicLong ORDINALS = new java.util.concurrent.atomic.AtomicLong();

    private final Native lib;
    private final State state;
    private final Cleaner.Cleanable cleanable;
    private final ReentrantLock lock = new ReentrantLock();
    /** This context's place in the one order two contexts' locks are taken in. */
    private final long ordinal = ORDINALS.getAndIncrement();
    private final CalendarArea calendar = new CalendarArea(this);
    private final TimeArea time = new TimeArea(this);
    private final IntlArea intl = new IntlArea(this);
    private final KeysArea keys = new KeysArea(this);
    private final GeoArea geo = new GeoArea(this);
    private final ChartArea chart = new ChartArea(this);
    private final AlmanacArea almanac = new AlmanacArea(this);
    private final MatchingArea matching = new MatchingArea(this);
    private final NumerologyArea numerology = new NumerologyArea(this);
    private final NamingArea naming = new NamingArea(this);
    private final VerifyArea verify = new VerifyArea(this);
    private final ResearchArea research = new ResearchArea(this);
    private final Engine engine = new Engine(this);
    private final FrameArea frame;

    /** The handle, apart from the context, so the cleaner can free it. */
    private static final class State implements Runnable {
        private final Native lib;
        private MemorySegment handle;
        /** The provider written in Java, released after the handle. */
        private final HostProvider host;

        State(Native lib, MemorySegment handle, HostProvider host) {
            this.lib = lib;
            this.handle = handle;
            this.host = host;
        }

        @Override
        public void run() {
            if (handle != null) {
                MemorySegment freed = handle;
                handle = null;
                try {
                    Boundary.call(() -> {
                        lib.ts_context_free.invokeExact(freed);
                        return null;
                    });
                } finally {
                    // Only once the library holds no pointer into it.
                    if (host != null) {
                        host.close();
                    }
                }
            }
        }
    }

    private final Supplier<Map<Integer, String>> dashaNames;
    /** The library and the dasha systems registered, which a derived context shares. */
    private final Teistro teistro;
    private final String dashasJson;

    private Context(Teistro teistro, MemorySegment handle, String dashasJson, HostProvider host) {
        this.teistro = teistro;
        this.dashasJson = dashasJson;
        this.lib = teistro.lib();
        this.dashaNames = Lazy.of(() -> registered(dashasJson, "dasha_system."));
        this.frame = new FrameArea(teistro);
        this.state = new State(this.lib, handle, host);
        this.cleanable = CLEANER.register(this, state);
    }

    /** The keys of the dasha systems this context registered, by the id a batch carries. */
    Map<Integer, String> dashaNames() {
        return dashaNames.get();
    }

    /**
     * What a context registered of one kind, turned round so a batch names a
     * registered id by its full key: each row's {@code key} under the kind's
     * prefix, resolved by this context.
     */
    private Map<Integer, String> registered(String json, String prefix) {
        if (json == null) {
            return Map.of();
        }
        Map<Integer, String> names = new HashMap<>();
        if (Json.read(json) instanceof List<?> rows) {
            for (Object row : rows) {
                if (row instanceof Map<?, ?> fields && fields.get("key") instanceof String key) {
                    String full = prefix + key;
                    names.put((int) (keys().id(full) & 0xFFFF), full);
                }
            }
        }
        return Map.copyOf(names);
    }

    static Context open(Teistro teistro, ContextOptions options) {
        // A provider is a chain of one; with an ephemeris beside it the
        // options have already been refused.
        List<EphemerisChoice> chain = options.provider() == null
                ? options.ephemeris()
                : List.of(EphemerisChoice.of(options.provider()));
        if (chain.size() <= 1) {
            return open(teistro, options, chain.isEmpty() ? null : chain.get(0));
        }
        // With more than one, every refusal is kept and reported together:
        // a chain that said only why its last entry failed would hide the
        // one the caller wanted.
        List<String> refusals = new java.util.ArrayList<>();
        for (int index = 0; index < chain.size(); index++) {
            EphemerisChoice entry = chain.get(index);
            if (entry instanceof EphemerisChoice.Own own && own.ephemeris() == Ephemeris.SURYA_SIDDHANTA) {
                // The text takes every entry after it, so it is the last one
                // tried, and with nothing tried before it its refusal is the
                // refusal: the façade's chain, entry for entry.
                try {
                    return text(teistro, options, chain.subList(index + 1, chain.size()));
                } catch (TeistroException refusal) {
                    if (refusals.isEmpty()) {
                        throw refusal;
                    }
                    refusals.add(entry.named() + ": " + refusal.getMessage());
                    break;
                }
            }
            try {
                return open(teistro, options, entry);
            } catch (TeistroException refusal) {
                refusals.add(entry.named() + ": " + refusal.getMessage());
            }
        }
        throw new IllegalArgumentException(
                "no ephemeris in the chain could be opened:\n  " + String.join("\n  ", refusals));
    }

    /**
     * The Surya Siddhanta in front of the entries after it, as the façade
     * opens it: the text reckons the limbs, and an adapter after it gives the
     * day's modern sunrise and the outer planets, the Nepali committee's
     * setup over a real engine. The adapters are tried in order and one that
     * does not open is passed over, as the façade passes over it; with none,
     * the text stands alone, its modern sunrise the built-in's.
     */
    private static Context text(Teistro teistro, ContextOptions options, List<EphemerisChoice> rest) {
        for (EphemerisChoice entry : rest) {
            if (!(entry instanceof EphemerisChoice.Own)) {
                try {
                    return open(teistro, options, entry, Ephemeris.SURYA_SIDDHANTA);
                } catch (TeistroException passedOver) {
                    // The text alone is the answer below.
                }
            }
        }
        return open(teistro, options, EphemerisChoice.of(Ephemeris.SURYA_SIDDHANTA));
    }

    /** Opens on one entry of the chain: none, one of the SDK's own, a plugin or a provider. */
    private static Context open(Teistro teistro, ContextOptions options, EphemerisChoice entry) {
        return open(teistro, options, entry, Ephemeris.NONE);
    }

    /**
     * Opens on one entry of the chain, a plugin or a provider behind
     * {@code before}: the library puts a provider of the caller's own behind
     * the Surya Siddhanta when the selector names the text, and alone
     * otherwise.
     */
    private static Context open(Teistro teistro, ContextOptions options, EphemerisChoice entry, Ephemeris before) {
        Native lib = teistro.lib();
        HostProvider host = entry instanceof EphemerisChoice.Provided provided
                ? new HostProvider(lib, provided.provider())
                : null;
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment raw = arena.allocate(Native.TsContextOptions.LAYOUT);
            Native.TsContextOptions.STRUCT_SIZE.set(raw, 0L, (int) Native.TsContextOptions.SIZE);
            Native.TsContextOptions.FLAGS.set(raw, 0L, options.testProvider() ? Native.TS_CONTEXT_TEST_PROVIDER : 0);
            Native.TsContextOptions.PROFILE.set(raw, 0L, Boundary.cString(arena, options.profile()));
            Native.TsContextOptions.SETTINGS_JSON.set(raw, 0L, Boundary.cString(arena, options.settingsJson()));
            Native.TsContextOptions.LOCALE.set(raw, 0L, Boundary.cString(arena, options.locale()));
            Native.TsContextOptions.LAYOUTS_JSON.set(raw, 0L, Boundary.cString(arena, options.layoutsJson()));
            Native.TsContextOptions.DASHAS_JSON.set(raw, 0L, Boundary.cString(arena, options.dashasJson()));
            Native.TsContextOptions.PROFILES_JSON.set(raw, 0L, Boundary.cString(arena, options.profilesJson()));
            Ephemeris named = entry instanceof EphemerisChoice.Own own ? own.ephemeris() : before;
            Native.TsContextOptions.EPHEMERIS.set(raw, 0L, (byte) named.id());
            MemorySegment out = arena.allocate(ValueLayout.ADDRESS);
            MemorySegment error = Boundary.errorRecord(arena);
            int status;
            if (entry instanceof Plugin plugin) {
                status = withPlugin(lib, arena, plugin, raw, out, error);
            } else {
                // A typed local: `invokeExact` reads a conditional as `Object`.
                MemorySegment vtable = host == null ? MemorySegment.NULL : host.vtable();
                status = Boundary.call(() -> (int) lib.ts_context_new.invokeExact(
                        raw, vtable, MemorySegment.NULL, out, error));
            }
            if (status != Status.OK.id()) {
                if (host != null) {
                    host.close();
                }
                throw refused(lib, status, error);
            }
            return new Context(teistro, out.get(ValueLayout.ADDRESS, 0), options.dashasJson(), host);
        }
    }

    /**
     * Loads an adapter and opens the context on it. The context takes its own
     * reference to the adapter, so the handle loaded here is freed at once:
     * what keeps the library loaded is the context.
     */
    private static int withPlugin(Native lib, Arena arena, Plugin plugin, MemorySegment raw, MemorySegment out,
            MemorySegment error) {
        MemorySegment loaded = arena.allocate(ValueLayout.ADDRESS);
        MemorySegment path = Boundary.cString(arena, plugin.path());
        MemorySegment config = Boundary.cString(arena, Json.write(plugin.config()));
        int status = Boundary.call(() -> (int) lib.ts_provider_load.invokeExact(path, config, loaded, error));
        if (status != Status.OK.id()) {
            return status;
        }
        MemorySegment provider = loaded.get(ValueLayout.ADDRESS, 0);
        try {
            return Boundary.call(() -> (int) lib.ts_context_new_with_provider.invokeExact(raw, provider, out, error));
        } finally {
            Boundary.call(() -> {
                lib.ts_provider_free.invokeExact(provider);
                return null;
            });
        }
    }

    /**
     * A constructor's refusal: its record crosses whole and owns its strings,
     * so it is read before it is freed (`owned-error-record`).
     */
    private static TeistroException refused(Native lib, int status, MemorySegment error) {
        TeistroException refusal = Boundary.refusal(status, error);
        Boundary.call(() -> {
            lib.ts_error_free.invokeExact(error);
            return null;
        });
        return refusal;
    }

    private MemorySegment handle() {
        if (state.handle == null) {
            throw new IllegalStateException("the context is closed");
        }
        return state.handle;
    }

    /** A call on the live handle, under the context's lock. */
    @FunctionalInterface
    interface Call<T> {
        T run(Native lib, MemorySegment context);
    }

    /**
     * Runs a call on the live handle while holding the lock, so a refusal is
     * read from the record of this call and not a later one.
     */
    <T> T locked(Call<T> call) {
        lock.lock();
        try {
            HostProvider host = state.host;
            if (host == null) {
                return call.run(lib, handle());
            }
            host.clear();
            try {
                return call.run(lib, handle());
            } catch (TeistroException refusal) {
                throw thrown(host.raised(), refusal);
            }
        } finally {
            lock.unlock();
        }
    }

    /** A call on this context's handle that reads another context's too. */
    interface Pair<T> {
        T run(Native lib, MemorySegment context, MemorySegment other);
    }

    /**
     * Runs a call holding this context's lock and {@code other}'s, each provider's failure put back as
     * {@link #locked} puts it back. The two locks are taken in one order whatever the caller's, so two
     * threads comparing the same pair either way round cannot deadlock.
     */
    <T> T lockedWith(Context other, Pair<T> call) {
        if (other == this) {
            return locked((lib, raw) -> call.run(lib, raw, raw));
        }
        Context first = ordinal < other.ordinal ? this : other;
        Context second = first == this ? other : this;
        return first.locked((lib, a) -> second.locked((unused, b) ->
                first == this ? call.run(lib, a, b) : call.run(lib, b, a)));
    }

    /**
     * What a provider written in Java threw, thrown on the caller's side,
     * with the library's refusal kept beside it; the refusal itself when the
     * provider threw nothing. Only a code crosses the C boundary, so without
     * this a provider's own message would be lost.
     */
    private static RuntimeException thrown(Throwable raised, TeistroException refusal) {
        if (raised == null) {
            return refusal;
        }
        raised.addSuppressed(refusal);
        if (raised instanceof RuntimeException unchecked) {
            return unchecked;
        }
        if (raised instanceof Error error) {
            throw error;
        }
        return new ProviderException((Exception) raised);
    }

    /**
     * The profile the context was made with.
     *
     * @return the profile's id
     */
    public String profile() {
        return locked(Calls::profile);
    }

    /**
     * The context's settings, parsed: every group and knob, as
     * {@link Json#read} reads them.
     *
     * @return the settings
     */
    public Object settings() {
        return Json.read(settingsJson());
    }

    /**
     * The context's settings as canonical JSON: every group and knob, the
     * profile's values with the patch applied.
     *
     * @return the settings
     */
    public String settingsJson() {
        return locked(Calls::settingsJson);
    }

    /**
     * The settings' hash: SHA-256 of the canonical settings, as lower-case
     * hexadecimal, the same in every binding.
     *
     * @return the hash
     */
    public String settingsHash() {
        return HexFormat.of().formatHex(locked(Calls::settingsHash).bytes());
    }

    /**
     * <b>This context with a settings patch over its settings</b>: the
     * per-call override, without opening a context again.
     *
     * <p>The patch names only the knobs it changes, as
     * {@link ContextOptions#settingsJson()} does, and is laid over this
     * context's resolved settings (not over its profile). The new context
     * keeps this one's profile id and locale and shares its ephemeris and
     * that ephemeris's cache, its registrations, its packs and its own
     * provider, so nothing is opened or read again. This context is
     * unchanged, and either may be closed first.
     *
     * <pre>{@code
     * try (Context mean = ctx.withSettings(Map.of("frame", Map.of("node", "MEAN")))) { ... }
     * }</pre>
     *
     * @param patch the settings patch, as {@link Json#write} writes it
     * @return the derived context, which the caller closes
     * @throws TeistroException naming the knob under {@code settings}
     *     ({@code settings.frame.nod}) for a knob that does not exist or a
     *     merge that breaks a coherence rule
     */
    public Context withSettings(Map<String, ?> patch) {
        return withSettings(patch, null);
    }

    /**
     * {@link #withSettings(Map)}, the new context rendering in {@code locale}.
     *
     * @param patch the settings patch
     * @param locale the locale the new context renders in, or null for this one's
     * @return the derived context, which the caller closes
     * @throws TeistroException as {@link #withSettings(Map)} does, and
     *     {@code UNSUPPORTED} at {@code locale} for a locale not loaded
     */
    public Context withSettings(Map<String, ?> patch, String locale) {
        String json = Json.write(java.util.Objects.requireNonNull(patch, "patch"));
        return locked((lib, raw) -> {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment patchJson = Boundary.cString(arena, json);
                MemorySegment tag = Boundary.cString(arena, locale);
                MemorySegment out = arena.allocate(ValueLayout.ADDRESS);
                MemorySegment error = Boundary.errorRecord(arena);
                int status = Boundary.call(() -> (int) lib.ts_context_derive.invokeExact(
                        raw, patchJson, tag, out, error));
                if (status != Status.OK.id()) {
                    throw refused(lib, status, error);
                }
                HostProvider host = state.host == null ? null : state.host.retain();
                return new Context(teistro, out.get(ValueLayout.ADDRESS, 0), dashasJson, host);
            }
        });
    }

    /**
     * <b>Why each knob has its value</b> ({@code settings.explain}): each
     * knob with its value, the layer that set it ({@code ROOT},
     * {@code PROFILE}, {@code CONSUMER} for one of the options'
     * {@code profilesJson}, {@code CONTEXT} for the context's settings patch,
     * {@code REQUEST} for a {@link #withSettings(Map)} patch), the source the
     * root or the profile cites for it, what a difference in it moves and
     * its effect note in this context's locale.
     *
     * @return every knob explained
     */
    public SettingsExplained explainSettings() {
        return explainSettings(null);
    }

    /**
     * {@link #explainSettings()} for the knobs {@code knobs} names.
     *
     * @param knobs groups ({@code frame}) or knobs ({@code frame.ayanamsha}); every knob when null
     * @return the knobs asked, explained
     * @throws TeistroException {@code INVALID_ARG} at {@code knobs[i]} for an entry that names no group or knob
     */
    public SettingsExplained explainSettings(List<String> knobs) {
        String json = SettingsExplained.query(knobs);
        return SettingsExplained.read(locked((lib, raw) -> Calls.explainSettings(lib, raw, json)));
    }

    /**
     * <b>A consumer profile's document checked</b> over this context's
     * {@code profilesJson}, which it may extend, without building: its id,
     * version, hash, canonical text and the settings hash it resolves to. A
     * document with the id of one of the context's replaces it, so a new
     * version is checked against the rest.
     *
     * @param documentJson the document, as JSON
     * @return the document checked
     * @throws TeistroException {@code INVALID_ARG} named under {@code profile}
     *     ({@code profile.patch.frame.node} for a value a lock under it holds)
     */
    public ProfileChecked checkProfile(String documentJson) {
        return ProfileChecked.read(locked((lib, raw) -> Calls.checkProfile(lib, raw, documentJson)));
    }

    /**
     * <b>What this context answers over</b> (SR-136): the first and last
     * instants its ephemeris covers under its profile, with their Gregorian
     * dates, the Bikram Sambat years the shipped table holds and those the
     * government published, and each holiday set's years.
     *
     * @return the range, as data
     */
    public Coverage coverage() {
        return Coverage.read(locked(Calls::coverage));
    }

    /**
     * <b>Where two contexts' settings part</b> ({@code settings.diff}):
     * each knob on which this context's settings and {@code other}'s
     * differ, both values beside what it moves and its effect note in this
     * context's locale.
     *
     * @param other the context compared with
     * @return the knobs that differ
     */
    public SettingsDiff diffSettings(Context other) {
        return diffSettings(other, null);
    }

    /**
     * {@link #diffSettings(Context)} over the knobs {@code knobs} names.
     *
     * @param other the context compared with
     * @param knobs groups or knobs; every knob when null
     * @return the knobs asked that differ
     * @throws TeistroException {@code INVALID_ARG} at {@code knobs[i]} for an entry that names no group or knob
     */
    public SettingsDiff diffSettings(Context other, List<String> knobs) {
        java.util.Objects.requireNonNull(other, "other");
        String json = SettingsExplained.query(knobs);
        return SettingsDiff.read(lockedWith(other, (lib, ours, theirs) -> Calls.diffSettings(lib, ours, theirs, json)));
    }

    /**
     * Any record entry point answered in full by its name, as the agent
     * server answers it ({@code 03-design/result-detail.md}): the envelope
     * {@code {value, provenance}}, or the value alone where the record
     * seals no provenance.
     *
     * @param <R> the request the record takes
     * @param record the record, a constant of {@code Requests}
     *     ({@code Requests.CALENDAR_CONVERT})
     * @param request its request
     * @return the answer as {@code Json.read} reads it
     * @throws TeistroException whatever the record's reader and its area
     *     refuse
     */
    public <R extends RequestJson> Object record(RecordOf<R> record, R request) {
        return record(record, request, Detail.FULL);
    }

    /**
     * Any record entry point answered by its name at {@code detail}:
     * {@code FULL}, the whole answer, or {@code BRIEF}, the fields a reader
     * needs with the provenance's answer key and none of its hashes.
     *
     * @param <R> the request the record takes
     * @param record the record, a constant of {@code Requests}
     * @param request its request
     * @param detail how much of the answer to keep
     * @return the answer as {@code Json.read} reads it
     * @throws TeistroException whatever the record's reader and its area
     *     refuse
     */
    public <R extends RequestJson> Object record(RecordOf<R> record, R request, Detail detail) {
        return answered(record, request, detail, null);
    }

    /**
     * Any record entry point by its name, its full answer kept to the
     * fields a caller names: each a path of the answer's properties
     * ({@code date.year}), checked against its schema. A mask selects from
     * the full answer, so it takes no detail (C1260).
     *
     * @param <R> the request the record takes
     * @param record the record, a constant of {@code Requests}
     * @param request its request
     * @param fields the paths of the full answer to keep
     * @return the answer as {@code Json.read} reads it, with {@code fields}
     * @throws TeistroException {@code INVALID_ARG} on {@code fields[i]} for
     *     a path the answer does not have, and whatever the record refuses
     */
    public <R extends RequestJson> Object record(RecordOf<R> record, R request, List<String> fields) {
        return answered(record, request, Detail.FULL, Json.write(List.copyOf(fields)));
    }

    private Object answered(RecordOf<?> record, RequestJson request, Detail detail, String fields) {
        String json = Json.write(request.toJson());
        return Json.read(locked((lib, raw) -> Calls.recordAnswer(lib, raw, record.name(), json, detail, fields)));
    }

    /**
     * A stored baseline settings snapshot translated into what a context
     * opens with ({@code 03-design/compat-shim.md} §4): {@code natal},
     * {@code kp} and {@code muhurta} (the natal one from the Earth's centre
     * with the true node, which a muhurta is searched on), each a
     * {@code {profile, settings}} to open a context with, the {@code ephemeris} the natal chain needs at its front
     * ({@code SURYA_SIDDHANTA} or {@code null}), the {@code locale}, and
     * the {@code notes} on every field read and set aside, as
     * {@link Json#read} reads them. It reads none of this context's
     * settings.
     *
     * @param snapshot the baseline engine's own fields, as {@link Json#write} writes them
     * @return the translation
     * @throws TeistroException {@code INVALID_ARG} on {@code snapshot.<field>} for a field or
     *     value the translation does not know; {@code UNSUPPORTED}, with the crux as its hint,
     *     for one the SDK decided not to carry, such as the Surya bija
     */
    public Object recordedSettings(Map<String, ?> snapshot) {
        String json = Json.write(snapshot);
        return Json.read(locked((lib, raw) -> Calls.recordedSettings(lib, raw, json)));
    }

    /**
     * The calendars: dates by fixed day, conversion, month lengths, leap
     * years and weekdays.
     *
     * @return the calendar area of this context
     */
    public CalendarArea calendar() {
        return calendar;
    }

    /**
     * The time scales and zones.
     *
     * @return the time area of this context
     */
    public TimeArea time() {
        return time;
    }

    /**
     * The locale, its messages and the scripts they are in.
     *
     * @return the intl area of this context
     */
    public IntlArea intl() {
        return intl;
    }

    /**
     * Catalogue keys and their packed ids.
     *
     * @return the keys area of this context
     */
    public KeysArea keys() {
        return keys;
    }

    /**
     * A place's IANA zone, ground height and ISO 3166 admin codes, from the
     * context's geo provider, which the SDK never consults on its own.
     *
     * @return the geo area of this context
     */
    public GeoArea geo() {
        return geo;
    }

    /**
     * Charts founded at an instant and a place.
     *
     * @return the chart area of this context
     */
    public ChartArea chart() {
        return chart;
    }

    /**
     * The almanac: a span of days at a place, with its muhurtas, festivals,
     * years and eclipses on request.
     *
     * @return the almanac area of this context
     */
    public AlmanacArea almanac() {
        return almanac;
    }

    /**
     * Two births compared: the naam milan from names alone.
     *
     * @return the matching area of this context
     */
    public MatchingArea matching() {
        return matching;
    }

    /**
     * A name and a civil date read under the numerology tables.
     *
     * @return the numerology area of this context
     */
    public NumerologyArea numerology() {
        return numerology;
    }

    /**
     * The naming of a child: syllables, names read and checked, and a name
     * book.
     *
     * @return the naming area of this context
     */
    public NamingArea naming() {
        return naming;
    }

    /**
     * What a text claims of the time, checked against the almanac.
     *
     * @return the verify area of this context
     */
    public VerifyArea verify() {
        return verify;
    }

    /**
     * Counts and permutation tests over a batch of births.
     *
     * @return the research area of this context
     */
    public ResearchArea research() {
        return research;
    }

    /**
     * The plugged-in engine's own functions, reached through the SDK.
     *
     * @return the engine of this context
     */
    public Engine engine() {
        return engine;
    }

    /**
     * The coordinate conventions a request is expressed in.
     *
     * @return the frame area
     */
    public FrameArea frame() {
        return frame;
    }

    /**
     * The positions of a grid of bodies at a grid of instants. The cells run
     * instants outermost: cell {@code i * bodies + j} is instant {@code i},
     * body {@code j}.
     *
     * @param request the instants, bodies, scale, frame and observer
     * @return the grid, read cell by cell with {@link PositionGrid#at}
     */
    public PositionGrid positions(PositionRequest request) {
        return new PositionGrid(Positions.decode(locked((lib, raw) -> Calls.positions(lib, raw, request))));
    }

    /**
     * The positions of bodies at instants on UT1, in the canonical frame,
     * with speeds, seen from the Earth's centre.
     *
     * @param instants the instants as Julian days, at least one
     * @param bodies the bodies, at least one
     * @return the grid, read cell by cell with {@link PositionGrid#at}
     */
    public PositionGrid positions(double[] instants, java.util.List<Body> bodies) {
        return positions(instants, bodies, Calls.frameCanonical(lib));
    }

    /**
     * The positions of bodies at instants on UT1, in {@code frame}, with
     * speeds, seen from the Earth's centre: the canonical frame with its
     * zodiac changed is {@code teistro.canonicalFrame().withSidereal(true)
     * .withAyanamsha(Ayanamsha.LAHIRI)}.
     *
     * @param instants the instants as Julian days, at least one
     * @param bodies the bodies, at least one
     * @param frame the frame the positions are in
     * @return the grid, read cell by cell with {@link PositionGrid#at}
     */
    public PositionGrid positions(double[] instants, java.util.List<Body> bodies, Frame frame) {
        if (instants.length == 0) {
            throw new IllegalArgumentException("a request needs at least one instant");
        }
        if (bodies.isEmpty()) {
            throw new IllegalArgumentException("a request needs at least one body");
        }
        java.util.Objects.requireNonNull(frame, "frame");
        long bits = Calls.framePack(lib, frame);
        return positions(new PositionRequest(TimeScale.UT1, bits, true, false, null, instants, bodies, STANDARD_CONVENTIONS));
    }

    /**
     * The provider written in Java this context asks, if it was made with one.
     *
     * @return the provider
     */
    public java.util.Optional<EphemerisProvider> provider() {
        return java.util.Optional.ofNullable(state.host).map(HostProvider::provider);
    }

    /** Frees the context. Closing twice does nothing. */
    @Override
    public void close() {
        lock.lock();
        try {
            cleanable.clean();
        } finally {
            lock.unlock();
        }
    }
}
