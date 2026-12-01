package com.teispace.teistro;

/**
 * What a context is made with. Every part is optional: an empty options
 * object is the library's default profile over no ephemeris.
 *
 * @param profile the shipped profile's id ({@code parashari-classical},
 *     {@code nepali-drik} …), or null for the library's default
 * @param settingsJson a JSON settings patch over the profile, or null
 * @param locale the locale every render resolves from, or null
 * @param layoutsJson chart layouts of the caller's own, as JSON, or null
 * @param dashasJson dasha systems of the caller's own, as JSON, or null
 * @param profilesJson profiles of the caller's own, as a JSON array of
 *     documents, or null; {@code profile} may then name one by its id
 * @param ephemeris the ephemeris chain, tried in order: the SDK's own by
 *     name, an adapter's {@link Plugin} or a provider written in Java;
 *     empty for none
 * @param testProvider whether the context runs on the library's test provider
 * @param provider an ephemeris written in Java, or null; the context owns
 *     its binding and releases it when closed
 */
public record ContextOptions(
        String profile,
        String settingsJson,
        String locale,
        String layoutsJson,
        String dashasJson,
        String profilesJson,
        java.util.List<EphemerisChoice> ephemeris,
        boolean testProvider,
        EphemerisProvider provider) {

    /**
     * The options, checked: a provider and a named ephemeris each answer the
     * one question of what computes positions, so both together are refused.
     */
    public ContextOptions {
        ephemeris = ephemeris == null ? java.util.List.of() : java.util.List.copyOf(ephemeris);
        if (provider != null && !ephemeris.isEmpty()) {
            throw new IllegalArgumentException(
                    "a provider and an ephemeris each say what computes positions: give one of them");
        }
    }

    /**
     * The options without profiles of the caller's own: the shape before
     * {@code profilesJson} joined, kept so a caller who built options
     * directly still compiles.
     *
     * @param profile the shipped profile's id, or null
     * @param settingsJson a JSON settings patch, or null
     * @param locale the locale, or null
     * @param layoutsJson chart layouts as JSON, or null
     * @param dashasJson dasha systems as JSON, or null
     * @param ephemeris the ephemeris chain; empty for none
     * @param testProvider whether the context runs on the test provider
     * @param provider an ephemeris written in Java, or null
     */
    public ContextOptions(String profile, String settingsJson, String locale, String layoutsJson,
            String dashasJson, java.util.List<EphemerisChoice> ephemeris, boolean testProvider,
            EphemerisProvider provider) {
        this(profile, settingsJson, locale, layoutsJson, dashasJson, null, ephemeris, testProvider, provider);
    }

    /** The profile {@link Builder#nepalOfficial} opens: the Nepali committee's. */
    public static final String NEPAL_OFFICIAL_PROFILE = "nepali-committee";

    /**
     * A builder over the defaults.
     *
     * @return the builder
     */
    public static Builder builder() {
        return new Builder();
    }

    /** Builds {@link ContextOptions} one part at a time. */
    public static final class Builder {
        private String profile;
        private String settingsJson;
        private String locale;
        private String layoutsJson;
        private String dashasJson;
        private String profilesJson;
        private java.util.List<EphemerisChoice> ephemeris = java.util.List.of();
        private boolean testProvider;
        private EphemerisProvider provider;

        private Builder() {}

        /**
         * The shipped profile.
         *
         * @param profile its id
         * @return this builder
         */
        public Builder profile(String profile) {
            this.profile = profile;
            return this;
        }

        /**
         * A settings patch over the profile.
         *
         * @param settingsJson the patch as JSON
         * @return this builder
         */
        public Builder settingsJson(String settingsJson) {
            this.settingsJson = settingsJson;
            return this;
        }

        /**
         * The locale renders resolve from.
         *
         * @param locale its tag ({@code ne-Deva-NP})
         * @return this builder
         */
        public Builder locale(String locale) {
            this.locale = locale;
            return this;
        }

        /**
         * Chart layouts of the caller's own.
         *
         * @param layoutsJson the layouts as JSON
         * @return this builder
         */
        public Builder layoutsJson(String layoutsJson) {
            this.layoutsJson = layoutsJson;
            return this;
        }

        /**
         * Dasha systems of the caller's own.
         *
         * @param dashasJson the definitions as JSON
         * @return this builder
         */
        public Builder dashasJson(String dashasJson) {
            this.dashasJson = dashasJson;
            return this;
        }

        /**
         * Profiles of the caller's own, as documents: each extends a shipped
         * profile or another of these, at most three deep, and
         * {@link #profile} then names one by its id
         * ({@code 03-design/settings-and-profiles.md} §3.2).
         *
         * @param profilesJson the documents as a JSON array
         * @return this builder
         */
        public Builder profilesJson(String profilesJson) {
            this.profilesJson = profilesJson;
            return this;
        }

        /**
         * Which of the SDK's own ephemerides to use.
         *
         * @param ephemeris the ephemeris
         * @return this builder
         */
        public Builder ephemeris(Ephemeris ephemeris) {
            this.ephemeris = java.util.List.of(EphemerisChoice.of(ephemeris));
            return this;
        }

        /**
         * An ephemeris chain, tried in order: the context opens on the first
         * entry that opens, and when none does, one refusal names each.
         *
         * @param chain the entries, at least one
         * @return this builder
         * @throws IllegalArgumentException for a chain of none, which is a
         *     mistake rather than a default
         */
        public Builder ephemeris(EphemerisChoice... chain) {
            if (chain.length == 0) {
                throw new IllegalArgumentException("an ephemeris chain that names nothing opens nothing");
            }
            this.ephemeris = java.util.List.of(chain);
            return this;
        }

        /**
         * <b>Nepal's official days</b>: the Nepali committee's reckoning, the
         * setup the committee's own panchanga is computed by. The tithi,
         * nakshatra and yoga come from the Surya Siddhanta with the
         * committee's bija; the day's sunrise and the outer planets come from
         * {@code modern}, the adapters (or providers written in Java, by
         * {@link EphemerisChoice#of(EphemerisProvider)}) tried in order after
         * the text. With none, the sunrise is the built-in ephemeris's.
         *
         * <pre>{@code
         * Plugin engine = Plugin.of("/path/to/your-engine-adapter.so"); // your engine's adapter
         * ContextOptions official = ContextOptions.builder()
         *         .nepalOfficial(engine)
         *         .locale("ne-Deva-NP")
         *         .build();
         * }</pre>
         *
         * @param modern the engines that give the sunrise, in order
         * @return this builder
         */
        public Builder nepalOfficial(EphemerisChoice... modern) {
            java.util.List<EphemerisChoice> chain = new java.util.ArrayList<>();
            chain.add(EphemerisChoice.of(Ephemeris.SURYA_SIDDHANTA));
            chain.addAll(java.util.List.of(modern));
            this.profile = NEPAL_OFFICIAL_PROFILE;
            this.ephemeris = java.util.List.copyOf(chain);
            return this;
        }

        /**
         * Whether the context runs on the library's test provider.
         *
         * @param testProvider true for the test provider
         * @return this builder
         */
        public Builder testProvider(boolean testProvider) {
            this.testProvider = testProvider;
            return this;
        }

        /**
         * An ephemeris written in Java, which the SDK asks for every
         * position: the port's contract, as {@link EphemerisProvider} says.
         *
         * @param provider the provider
         * @return this builder
         */
        public Builder provider(EphemerisProvider provider) {
            this.provider = provider;
            return this;
        }

        /**
         * The options.
         *
         * @return the options
         */
        public ContextOptions build() {
            return new ContextOptions(profile, settingsJson, locale, layoutsJson, dashasJson, profilesJson,
                    ephemeris, testProvider, provider);
        }
    }
}
