package com.teispace.teistro;

import java.util.List;
import java.util.Map;

/**
 * Why each settings knob has its value ({@code settings.explain}): what
 * {@link Context#explainSettings} answers.
 *
 * <pre>{@code
 * SettingsExplained explained = ctx.explainSettings(List.of("frame", "day.sunrise"));
 * String source = explained.knobs().get(0).citation().reference();
 * }</pre>
 *
 * @param profile the profile the settings were resolved from
 * @param settingsHash their hash, as every result computed under them carries
 * @param knobs the knobs asked, in the settings document's order
 */
public record SettingsExplained(String profile, String settingsHash, List<Knob> knobs) {
    /**
     * A source cited for a knob's value.
     *
     * @param text what the source says
     * @param reference where it says it
     */
    public record Source(String text, String reference) {}

    /**
     * One knob explained.
     *
     * @param knob {@code group.knob}
     * @param value its value, as {@link Json#read} reads the canonical settings document's
     * @param layer {@code ROOT}, {@code PROFILE}, {@code CONSUMER}, {@code CONTEXT}, {@code REQUEST} or {@code DOCUMENT}
     * @param profile the profile that set it, where a profile did; null otherwise
     * @param citation the root's or the profile's citation; null where a patch set it
     * @param moves {@code SKY}, {@code SUNRISE}, {@code RULE}, {@code TIME} or {@code FORM}
     * @param effect what it changes, in one line, in the context's locale
     * @param label its name on a settings screen, in the context's locale
     * @param tier where a settings screen shows it: {@code BASIC}, {@code ADVANCED} or {@code EXPERT}
     * @param values what values it takes
     * @param incompatible the ids of the coherence rules it takes part in
     * @param size its effect measured, where it is one number with a unit; null where the note alone says it
     */
    public record Knob(String knob, Object value, String layer, String profile, Source citation, String moves,
            String effect, String label, String tier, Values values, List<String> incompatible, Size size) {}

    /**
     * One value of a closed knob.
     *
     * @param key the key, as the settings document writes it
     * @param label its name on a settings screen, in the context's locale
     */
    public record Choice(String key, String label) {}

    /**
     * What values a knob takes.
     *
     * @param kind {@code CLOSED}, {@code CATALOGUE}, {@code SET}, {@code MAP}, {@code STRUCTURED},
     *     {@code NUMBER} or {@code TEXT}
     * @param choices a {@code CLOSED} knob's values, in declaration order; empty otherwise
     * @param catalogue a {@code CATALOGUE} or {@code SET} knob's catalogue kind ({@code house_system}); null
     *     otherwise
     */
    public record Values(String kind, List<Choice> choices, String catalogue) {}

    /**
     * A knob's effect measured, one value against the root's.
     *
     * @param against the value measured against, the root's
     * @param value the value measured
     * @param unit {@code ARCSEC}, {@code ARCMIN}, {@code DEG}, {@code SECONDS}, {@code MINUTES} or {@code DAYS}
     * @param typical the median difference over the span
     * @param largest the largest difference over the span
     * @param measured how it was measured
     */
    public record Size(String against, String value, String unit, double typical, double largest,
            String measured) {}

    static SettingsExplained read(String text) {
        Map<?, ?> value = Reads.object(Json.read(text));
        return new SettingsExplained(Reads.string(value, "profile"), Reads.string(value, "settingsHash"),
                Reads.each(value, "knobs", raw -> {
                    Map<?, ?> k = Reads.object(raw);
                    Object cited = Reads.field(k, "citation");
                    Source citation = null;
                    if (cited != null) {
                        Map<?, ?> c = Reads.object(cited);
                        citation = new Source(Reads.string(c, "text"), Reads.string(c, "reference"));
                    }
                    return new Knob(Reads.string(k, "knob"), Reads.field(k, "value"), Reads.string(k, "layer"),
                            Reads.optionalString(k, "profile"), citation, Reads.string(k, "moves"),
                            Reads.string(k, "effect"), Reads.string(k, "label"), Reads.string(k, "tier"),
                            values(Reads.object(k, "values")), Reads.each(k, "incompatible", Reads::string),
                            size(Reads.field(k, "size")));
                }));
    }

    private static Values values(Map<?, ?> v) {
        List<Choice> choices = !v.containsKey("choices") ? List.of()
                : Reads.each(v, "choices", raw -> {
                    Map<?, ?> c = Reads.object(raw);
                    return new Choice(Reads.string(c, "key"), Reads.string(c, "label"));
                });
        return new Values(Reads.string(v, "kind"), choices, Reads.optionalString(v, "catalogue"));
    }

    private static Size size(Object raw) {
        if (raw == null) {
            return null;
        }
        Map<?, ?> s = Reads.object(raw);
        return new Size(Reads.string(s, "against"), Reads.string(s, "value"), Reads.string(s, "unit"),
                Reads.number(s, "typical"), Reads.number(s, "largest"), Reads.string(s, "measured"));
    }

    /** A settings query as its JSON; the library names an unknown knob ({@code knobs[0]}). */
    static String query(List<String> knobs) {
        return knobs == null ? "{}" : Json.write(Map.of("knobs", List.copyOf(knobs)));
    }
}
