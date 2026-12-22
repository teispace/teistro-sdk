package com.teispace.teistro;

import java.util.List;

import com.teispace.teistro.request.CalendarDay;

/**
 * One holiday of a government's notice ({@code 03-design/nepal-gazette-holidays.md}).
 *
 * @param set the set it is of, as {@code NEPAL_GAZETTE}
 * @param year the Bikram Sambat year whose notice lists it
 * @param notice its clause's words
 * @param clause the notice's clause; null for a holiday a later decision added
 * @param festivals the festivals the clause names, by key, in its order
 * @param group the festival group a holiday of several days is the break of, as {@code DASHAIN};
 *     null for any other
 * @param scope whom it is for
 * @param regions where it is kept, for one limited to a part of the country no ISO code names
 * @param districts the districts the clause names, as {@code NP_JHAPA}
 * @param communities the community the clause names, as {@code NEWAR}
 * @param first the first day the notice prints; null when it gives the day as the festival's own
 * @param last the last day printed, for a holiday of several days; null otherwise
 * @param source the notice and its clause, and the later notice that dated or added it
 * @param changes what later decisions did to it, in their order
 */
public record Holiday(String set, int year, Notice notice, String clause, List<String> festivals, String group,
        HolidayScope scope, List<String> regions, List<String> districts, List<String> communities,
        CalendarDay first, CalendarDay last, String source, List<Change> changes) {
    /** Keeps the lists unmodifiable. */
    public Holiday {
        festivals = List.copyOf(festivals);
        regions = List.copyOf(regions);
        districts = List.copyOf(districts);
        communities = List.copyOf(communities);
        changes = List.copyOf(changes);
    }

    /**
     * A clause's words.
     *
     * @param ne as the notice prints it, in Nepali
     * @param en in English
     */
    public record Notice(String ne, String en) {}

    /** What a later decision did to a holiday. */
    public enum ChangeKind {
        /** A holiday the notice did not list. */
        ADDED,
        /** The day of a clause that gave it as the festival's own. */
        DATED,
        /** The clause withdrawn. */
        CANCELLED,
        /** Whom it is for. */
        RESCOPED
    }

    /**
     * A later decision's change to one holiday, with the decision.
     *
     * @param kind what it did
     * @param document the decision
     * @param scopeBefore for a holiday rescoped, the scope its clause gave; null otherwise
     */
    public record Change(ChangeKind kind, Document document, HolidayScope scopeBefore) {}

    /**
     * A notice or a decision as it was read: where, when, and the file.
     *
     * @param citation its citation, as a holiday's source writes it
     * @param url the address it was read at, or null
     * @param sha256 the SHA-256 of the file read, lowercase hex; null for a page
     * @param retrieved the civil day it was retrieved, ISO 8601, or null
     * @param decided the Bikram Sambat day it was decided or published, or null
     */
    public record Document(String citation, String url, String sha256, String retrieved, CalendarDay decided) {}
}
