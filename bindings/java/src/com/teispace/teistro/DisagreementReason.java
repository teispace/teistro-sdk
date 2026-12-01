package com.teispace.teistro;

import java.util.Optional;

/**
 * Why two reckonings disagree on a row of {@link Disagreements}, from a closed set
 * ({@code 03-design/setup-disagreements.md} §7). Each has a label and a note in the settings messages,
 * {@code sdk.settings.reason.<reason>.label} and {@code .note}.
 */
public enum DisagreementReason {
    /** The two decide a lunar month otherwise: one keeps an adhika or a kshaya month the other does not. */
    MONTH_DECISION,
    /** A limb's end moved across the sunrise both share. */
    LIMB_AT_SUNRISE,
    /** The sunrise moved across a limb's end. */
    SUNRISE,
    /**
     * The two skies differ in a way no single instant at sunrise names: a member one sky skips, or a
     * festival's own window the sky moved.
     */
    MODEL,
    /** The same sky and sunrise, read by another rule. */
    RULE;

    /**
     * The key the wire spells it with.
     *
     * @return the key, such as {@code "LIMB_AT_SUNRISE"}
     */
    public String key() {
        return name();
    }

    /**
     * The reason a key names, if any does.
     *
     * @param key the key
     * @return the reason
     */
    public static Optional<DisagreementReason> byKey(String key) {
        for (DisagreementReason reason : values()) {
            if (reason.name().equals(key)) {
                return Optional.of(reason);
            }
        }
        return Optional.empty();
    }
}
