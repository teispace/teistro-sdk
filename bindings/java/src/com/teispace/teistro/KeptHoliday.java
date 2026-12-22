package com.teispace.teistro;

import java.util.List;

/**
 * A government's holiday on its days in one year ({@code 03-design/nepal-gazette-holidays.md} §7).
 *
 * @param basis what its days rest on
 * @param follows the Bikram Sambat year whose notice's clause it follows, for one no notice of its
 *     own year lists; null otherwise
 * @param holiday the holiday: of an expected one, the followed clause with {@code year} the year
 *     asked and no printed days
 * @param runs its days, in order: one run, or two where a leap month parts a break
 * @param parted whether a leap month parts it; no notice read lists such a year, so how the days
 *     between are granted is not known
 */
public record KeptHoliday(Basis basis, Integer follows, Holiday holiday, List<Run> runs, boolean parted) {
    /** Keeps the runs unmodifiable. */
    public KeptHoliday {
        runs = List.copyOf(runs);
    }

    /** What a holiday's days in a year rest on. */
    public enum Basis {
        /** The year's own notice lists it. */
        PUBLISHED,
        /** The year has no notice read; the nearest notice's clause, on the year's own days. */
        EXPECTED,
        /** As expected, in a year before the notices for which no source read says whether it was yet kept. */
        UNATTESTED
    }

    /**
     * Days in a row of one holiday.
     *
     * @param first the first day
     * @param last the last, {@code first} for a single day
     */
    public record Run(CalendarDate first, CalendarDate last) {}
}
