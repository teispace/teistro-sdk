package com.teispace.teistro;

import java.util.List;
import java.util.Map;

import com.teispace.teistro.record.Provenance;
import com.teispace.teistro.request.AshauchKind;
import com.teispace.teistro.request.AshauchLength;
import com.teispace.teistro.request.AshauchRelation;
import com.teispace.teistro.request.AshauchRite;
import com.teispace.teistro.request.AshauchSex;
import com.teispace.teistro.request.DevicePose;
import com.teispace.teistro.request.KinKeeps;
import com.teispace.teistro.request.NightRule;
import com.teispace.teistro.request.RiteBeginning;
import com.teispace.teistro.request.RiteVerdict;

/**
 * The almanac's JSON sections, each an envelope of a value and its
 * provenance, read into this binding's records with their keys made members.
 */
final class AlmanacReads {
    private AlmanacReads() {}

    private static Provenance provenance(Map<?, ?> envelope) {
        return Provenance.of(Reads.field(envelope, "provenance"));
    }

    private static <E extends Member> E member(Map<?, ?> object, String key, String kind,
            java.util.function.Function<String, java.util.Optional<E>> byKey) {
        String text = Reads.string(object, key);
        return Reads.member(byKey.apply(text), kind, text);
    }

    /** The {@code muhurta} section: the envelope's value, its members resolved, with the provenance beside it. */
    static MuhurtaAnswer muhurtaAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> value = Reads.object(envelope, "value");
        return new MuhurtaAnswer(
                Reads.each(value, "windows", AlmanacReads::window),
                Reads.each(value, "closed", raw -> {
                    Map<?, ?> d = Reads.object(raw);
                    return new ClosedDay(Reads.serdeDate(Reads.field(d, "date")), Reads.each(d, "by",
                            k -> Reads.member(BlackoutKind.byKey(Reads.string(k)), "BlackoutKind", k)));
                }),
                Reads.integer(value, "daysJudged"),
                Reads.integer(value, "daysCut"),
                Reads.integer(value, "windowsBlackedOut"),
                Reads.string(value, "ranking"),
                Reads.each(value, "unjudged", raw -> {
                    Map<?, ?> u = Reads.object(raw);
                    return new MuhurtaUnjudged(Reads.string(u, "what"), Reads.string(u, "why"));
                }),
                value.get("reasons") == null ? List.of() : Reads.each(value, "reasons", MuhurtaReasons::read),
                provenance(envelope));
    }

    private static MuhurtaWindow window(Object raw) {
        Map<?, ?> w = Reads.object(raw);
        Object scored = Reads.field(w, "score");
        MuhurtaScore score = null;
        if (scored != null) {
            Map<?, ?> s = Reads.object(scored);
            score = new MuhurtaScore(
                    Reads.integer(s, "value"),
                    Reads.each(s, "factors", one -> {
                        Map<?, ?> f = Reads.object(one);
                        Object graha = Reads.field(f, "graha");
                        return new MuhurtaFactor(Reads.string(f, "dimension"), Reads.integer(f, "weight"),
                                graha == null ? null : Reads.member(Graha.byKey(Reads.string(graha)), "Graha", graha));
                    }),
                    Reads.optionalInteger(s, "cappedAt"));
        }
        return new MuhurtaWindow(
                Reads.interval(Reads.field(w, "at")),
                Reads.each(w, "clauses", c -> new MuhurtaClause(MuhurtaClauseKind.read(c),
                        Reads.interval(Reads.field(Reads.object(c), "at")))),
                Reads.each(w, "barredBy", MuhurtaBar::read),
                score);
    }

    /** The {@code festivals} section: the envelope's value, its dates in this binding's shape. */
    static FestivalAnswer festivalsAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> value = Reads.object(envelope, "value");
        return new FestivalAnswer(
                Reads.each(value, "observances", AlmanacReads::observance),
                Reads.each(value, "ekadashis", AlmanacReads::fast),
                Reads.each(value, "unjudged", raw -> {
                    Map<?, ?> u = Reads.object(raw);
                    return new FestivalUnjudged(Reads.string(u, "rule"), Reads.interval(Reads.field(u, "tithi")),
                            Reads.string(u, "why"));
                }),
                // Left out of the answer when no dated rule gave a day.
                value.containsKey("dated")
                        ? Reads.each(value, "dated", raw -> {
                            Map<?, ?> d = Reads.object(raw);
                            return new DatedObservance(Reads.string(d, "rule"),
                                    Reads.serdeDate(Reads.field(d, "day")), Reads.serdeDate(Reads.field(d, "on")),
                                    published(d));
                        })
                        : java.util.List.of(),
                // Left out of the answer when none was asked.
                value.containsKey("anniversaries")
                        ? Reads.each(value, "anniversaries", AlmanacReads::anniversary)
                        : java.util.List.of(),
                // Each left out when no published set was laid over the answer.
                value.containsKey("added")
                        ? Reads.each(value, "added", raw -> {
                            Map<?, ?> a = Reads.object(raw);
                            Map<String, String> names = new java.util.TreeMap<>();
                            if (a.get("names") != null) {
                                Reads.object(a, "names").forEach((k, v) -> names.put(Reads.string(k), Reads.string(v)));
                            }
                            return new Published.Added(Reads.string(a, "key"), Reads.serdeDate(Reads.field(a, "day")),
                                    names, published(a));
                        })
                        : java.util.List.of(),
                value.containsKey("unplaced")
                        ? Reads.each(value, "unplaced", raw -> {
                            Map<?, ?> u = Reads.object(raw);
                            return new Published.Unplaced(Reads.string(u, "set"), Reads.integer(u, "entry"),
                                    Reads.string(u, "rule"), Reads.serdeDate(Reads.field(u, "day")));
                        })
                        : java.util.List.of(),
                value.containsKey("applied")
                        ? Reads.each(value, "applied", raw -> {
                            Map<?, ?> a = Reads.object(raw);
                            return new Published.Applied(Reads.string(a, "id"), Reads.integer(a, "version"),
                                    Reads.string(a, "publisher"), Reads.string(a, "hash"));
                        })
                        : java.util.List.of(),
                // Left out of the answer when the request names no group.
                value.containsKey("groups")
                        ? Reads.each(value, "groups", AlmanacReads::groupSpan)
                        : java.util.List.of(),
                // Left out of the answer when the request names no set of holidays.
                each(value, "holidays", AlmanacReads::keptHoliday),
                provenance(envelope));
    }

    /** A list an answer leaves out when it is empty. */
    private static <T> List<T> each(Map<?, ?> object, String key, java.util.function.Function<Object, T> read) {
        return object.containsKey(key) ? Reads.each(object, key, read) : List.of();
    }

    /** A holiday on its days, as a festival answer writes it. */
    private static KeptHoliday keptHoliday(Object raw) {
        Map<?, ?> kept = Reads.object(raw);
        Map<?, ?> h = Reads.object(kept, "holiday");
        Map<?, ?> notice = Reads.object(h, "notice");
        return new KeptHoliday(
                KeptHoliday.Basis.valueOf(Reads.string(kept, "basis")),
                Reads.optionalInteger(kept, "follows"),
                new Holiday(
                        Reads.string(h, "set"),
                        Reads.integer(h, "year"),
                        new Holiday.Notice(Reads.string(notice, "ne"), Reads.string(notice, "en")),
                        Reads.optionalString(h, "clause"),
                        Reads.each(h, "festivals", Reads::string),
                        Reads.optionalString(h, "group"),
                        member(h, "scope", "HolidayScope", HolidayScope::byKey),
                        each(h, "regions", Reads::string),
                        each(h, "districts", Reads::string),
                        each(h, "communities", Reads::string),
                        calendarDay(h, "first"),
                        calendarDay(h, "last"),
                        Reads.string(h, "source"),
                        each(h, "changes", AlmanacReads::holidayChange)),
                Reads.each(kept, "runs", r -> {
                    Map<?, ?> run = Reads.object(r);
                    return new KeptHoliday.Run(Reads.serdeDate(Reads.field(run, "first")),
                            Reads.serdeDate(Reads.field(run, "last")));
                }),
                kept.containsKey("parted") && Reads.flag(kept, "parted"));
    }

    private static Holiday.Change holidayChange(Object raw) {
        Map<?, ?> c = Reads.object(raw);
        Map<?, ?> d = Reads.object(c, "document");
        return new Holiday.Change(
                Holiday.ChangeKind.valueOf(Reads.string(c, "kind")),
                new Holiday.Document(Reads.string(d, "citation"), Reads.optionalString(d, "url"),
                        Reads.optionalString(d, "sha256"), Reads.optionalString(d, "retrieved"),
                        calendarDay(d, "decided")),
                c.get("scopeBefore") == null ? null
                        : member(c, "scopeBefore", "HolidayScope", HolidayScope::byKey));
    }

    /** A day as a notice prints it, or null where it prints none. */
    private static com.teispace.teistro.request.CalendarDay calendarDay(Map<?, ?> holder, String key) {
        if (holder.get(key) == null) {
            return null;
        }
        Map<?, ?> day = Reads.object(holder, key);
        Map<?, ?> era = day.get("era") == null ? null : Reads.object(day, "era");
        return new com.teispace.teistro.request.CalendarDay(
                member(day, "calendar", "Calendar", Calendar::byKey),
                Reads.integer(day, "day"),
                era == null ? null : new com.teispace.teistro.request.EraNumber(
                        member(era, "era", "Era", Era::byKey), Reads.integer(era, "year")),
                day.get("leap") == null ? null : Leap.valueOf(Reads.string(day, "leap")),
                Reads.integer(day, "month"),
                Reads.integer(day, "year"));
    }

    /** A festival group's span, as a festival answer writes it. */
    static GroupSpan groupSpan(Object raw) {
        Map<?, ?> g = Reads.object(raw);
        return new GroupSpan(
                Reads.string(g, "group"),
                Reads.string(g, "main"),
                Reads.serdeDate(Reads.field(g, "first")),
                Reads.serdeDate(Reads.field(g, "last")),
                Reads.each(g, "members", m -> {
                    Map<?, ?> member = Reads.object(m);
                    Object day = member.get("day");
                    return new GroupSpan.Member(Reads.string(member, "rule"),
                            day == null ? null : Reads.serdeDate(day));
                }),
                Reads.each(g, "days", d -> {
                    Map<?, ?> day = Reads.object(d);
                    return new GroupSpan.Day(Reads.serdeDate(Reads.field(day, "day")),
                            Reads.each(day, "members", Reads::string), Reads.flag(day, "gap"));
                }));
    }

    /** What a published entry did to a day, or null when none touched it. */
    private static Published published(Map<?, ?> holder) {
        Object raw = holder.get("published");
        if (raw == null) {
            return null;
        }
        Map<?, ?> p = Reads.object(raw);
        return new Published(Reads.string(p, "status"), Reads.string(p, "publisher"), Reads.string(p, "set"),
                Reads.integer(p, "version"), Reads.string(p, "source"),
                p.get("computed") == null ? null : Reads.serdeDate(Reads.field(p, "computed")),
                p.get("window") == null ? null : Reads.interval(Reads.field(p, "window")));
    }

    private static AnniversaryDay anniversary(Object raw) {
        Map<?, ?> a = Reads.object(raw);
        Map<?, ?> o = Reads.object(a, "origin");
        return new AnniversaryDay(
                Reads.string(a, "key"),
                Reads.optionalInteger(a, "count"),
                Reads.string(a, "kind"),
                origin(o),
                Reads.string(a, "monthBy"),
                dayRule(Reads.object(a, "dayRule")),
                observance(Reads.field(a, "observance")));
    }

    /** The rule that chose an anniversary's day. */
    private static AnniversaryDay.DayRule dayRule(Map<?, ?> r) {
        return new AnniversaryDay.DayRule(
                Reads.string(r, "tithi"),
                festivalWindow(Reads.object(r, "at")),
                Reads.string(r, "clause"),
                Reads.string(r, "source"));
    }

    /** An anniversary's origin as found, as an anniversary and a first year write it. */
    private static AnniversaryDay.Origin origin(Map<?, ?> o) {
        return new AnniversaryDay.Origin(
                member(o, "tithi", "Tithi", Tithi::byKey),
                member(o, "month", "Masa", Masa::byKey),
                Reads.string(o, "kind"),
                Reads.string(o, "half"),
                o.get("nakshatra") == null ? null : member(o, "nakshatra", "Nakshatra", Nakshatra::byKey),
                Reads.optionalNumber(o, "at"),
                Reads.flag(o, "assumedSunrise"),
                o.containsKey("candidates")
                        ? Reads.each(o, "candidates", t -> {
                            String text = String.valueOf(t);
                            return Reads.member(Tithi.byKey(text), "Tithi", text);
                        })
                        : List.of());
    }

    /** {@code ts_almanac_published_reasons}'s answer, with the provenance beside it. */
    static PublishedReasons publishedReasons(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> value = Reads.object(envelope, "value");
        return new PublishedReasons(Reads.each(value, "reasons", raw -> {
            Map<?, ?> r = Reads.object(raw);
            return new PublishedReasons.Reason(Reads.string(r, "rule"), Reads.string(r, "set"),
                    Reads.serdeDate(Reads.field(r, "day")), Reads.serdeDate(Reads.field(r, "computed")),
                    cause(Reads.object(r, "reason")),
                    Reads.each(r, "tried", t -> {
                        Map<?, ?> tried = Reads.object(t);
                        // Absent when the change gives no day within seven.
                        Object day = tried.get("day");
                        return new PublishedReasons.Tried(cause(Reads.object(tried, "change")),
                                day == null ? null : Reads.serdeDate(day), Reads.flag(tried, "reproduces"));
                    }));
        }), provenance(envelope));
    }

    private static PublishedReasons.Cause cause(Map<?, ?> raw) {
        return new PublishedReasons.Cause(Reads.string(raw, "by"), Reads.optionalString(raw, "name"),
                Reads.optionalString(raw, "profile"), Reads.optionalString(raw, "settingsHash"),
                Reads.optionalString(raw, "pack"));
    }

    /** {@code ts_almanac_disagreements}'s answer: each comparison asked, its members resolved, or null. */
    static Disagreements disagreements(String text) {
        Map<?, ?> answer = Reads.object(Json.read(text));
        Object days = Reads.field(answer, "days");
        Object festivals = Reads.field(answer, "festivals");
        return new Disagreements(days == null ? null : dayDisagreements(Reads.object(days)),
                festivals == null ? null : festivalDisagreements(Reads.object(festivals)));
    }

    private static Disagreements.Days dayDisagreements(Map<?, ?> envelope) {
        Map<?, ?> value = Reads.object(envelope, "value");
        return new Disagreements.Days(Reads.string(value, "otherProfile"), Reads.string(value, "otherSettingsHash"),
                Reads.integer(value, "compared"),
                Reads.each(value, "months", raw -> {
                    Map<?, ?> m = Reads.object(raw);
                    return new Disagreements.Lunation(Reads.serdeDate(Reads.field(m, "first")),
                            Reads.serdeDate(Reads.field(m, "last")), reckonedMonth(Reads.object(m, "official")),
                            reckonedMonth(Reads.object(m, "other")), reason(m), Reads.number(m, "marginMinutes"));
                }),
                Reads.each(value, "days", raw -> {
                    Map<?, ?> d = Reads.object(raw);
                    return new Disagreements.Day(Reads.serdeDate(Reads.field(d, "date")),
                            limb(d, "tithi", "Tithi", Tithi::byKey),
                            limb(d, "nakshatra", "Nakshatra", Nakshatra::byKey),
                            limb(d, "yoga", "Yoga", Yoga::byKey),
                            limb(d, "karana", "Karana", Karana::byKey));
                }),
                provenance(envelope));
    }

    private static <E extends Member> Disagreements.Limb<E> limb(Map<?, ?> day, String key, String kind,
            java.util.function.Function<String, java.util.Optional<E>> byKey) {
        Object raw = Reads.field(day, key);
        if (raw == null) {
            return null;
        }
        Map<?, ?> both = Reads.object(raw);
        return new Disagreements.Limb<>(side(Reads.object(both, "official"), kind, byKey),
                side(Reads.object(both, "other"), kind, byKey), reason(both), Reads.number(both, "marginMinutes"));
    }

    /** A row's {@code reason}, refused when it is not one this build knows. */
    private static DisagreementReason reason(Map<?, ?> row) {
        String key = Reads.string(row, "reason");
        return DisagreementReason.byKey(key).orElseThrow(
                () -> Reads.internal("the library gave a disagreement reason this build does not know: " + key));
    }

    /** One side of a month row: its name, its kind and its decision's margin. */
    private static Disagreements.ReckonedMonth reckonedMonth(Map<?, ?> raw) {
        Map<?, ?> margin = Reads.object(raw, "margin");
        java.util.function.Function<String, NewMoonMargin> moon = which -> {
            Map<?, ?> at = Reads.object(margin, which);
            return new NewMoonMargin(Reads.number(at, "new_moon"), Reads.number(at, "degrees"),
                    Reads.number(at, "minutes"));
        };
        return new Disagreements.ReckonedMonth(member(raw, "amanta", "Masa", Masa::byKey),
                member(raw, "kind", "MonthKind", MonthKind::byKey),
                new MonthMargin(moon.apply("opening"), moon.apply("closing"), Reads.flag(margin, "marginal")));
    }

    private static <E extends Member> Disagreements.Side<E> side(Map<?, ?> raw, String kind,
            java.util.function.Function<String, java.util.Optional<E>> byKey) {
        Object change = Reads.field(raw, "change");
        Disagreements.Change at = null;
        if (change != null) {
            Map<?, ?> c = Reads.object(change);
            at = new Disagreements.Change(Reads.number(c, "at"), Reads.number(c, "minutesFromSunrise"));
        }
        return new Disagreements.Side<>(member(raw, "member", kind, byKey), Reads.interval(Reads.field(raw, "span")),
                Reads.number(raw, "sunrise"), at);
    }

    private static Disagreements.Festivals festivalDisagreements(Map<?, ?> envelope) {
        Map<?, ?> value = Reads.object(envelope, "value");
        return new Disagreements.Festivals(Reads.string(value, "otherProfile"),
                Reads.string(value, "otherSettingsHash"), Reads.integer(value, "compared"),
                Reads.each(value, "observances", raw -> {
                    Map<?, ?> o = Reads.object(raw);
                    Object official = Reads.field(o, "official");
                    Object other = Reads.field(o, "other");
                    return new Disagreements.Festival(Reads.string(o, "rule"), member(o, "month", "Masa", Masa::byKey),
                            Reads.flag(o, "adhika"), official == null ? null : observance(official),
                            other == null ? null : observance(other), reason(o), Reads.number(o, "marginMinutes"));
                }),
                Reads.each(value, "ekadashis", raw -> {
                    Map<?, ?> f = Reads.object(raw);
                    Object official = Reads.field(f, "official");
                    Object other = Reads.field(f, "other");
                    return new Disagreements.Ekadashi(Reads.string(f, "rule"), member(f, "tithi", "Tithi", Tithi::byKey),
                            member(f, "month", "Masa", Masa::byKey), Reads.flag(f, "adhika"),
                            official == null ? null : fast(official), other == null ? null : fast(other), reason(f),
                            Reads.number(f, "marginMinutes"));
                }),
                provenance(envelope));
    }

    private static FestivalExtent extent(Object raw) {
        Map<?, ?> e = Reads.object(raw);
        return new FestivalExtent(Reads.serdeDate(Reads.field(e, "day")), Reads.interval(Reads.field(e, "window")),
                Reads.number(e, "held"));
    }

    private static FestivalObservance observance(Object raw) {
        Map<?, ?> o = Reads.object(raw);
        List<FestivalExtent> extents = Reads.each(o, "extents", AlmanacReads::extent);
        if (extents.size() != 2) {
            throw Reads.internal("an observance has two extents, and the library wrote " + extents.size());
        }
        Map<?, ?> decided = Reads.object(o, "decidedBy");
        return new FestivalObservance(
                Reads.string(o, "rule"),
                Reads.serdeDate(Reads.field(o, "day")),
                Reads.interval(Reads.field(o, "tithi")),
                member(o, "month", "Masa", Masa::byKey),
                Reads.flag(o, "adhika"),
                Reads.string(o, "case"),
                extents,
                new FestivalDecided(Reads.string(decided, "by"), Reads.optionalInteger(decided, "index"),
                        Reads.optionalString(decided, "rule"), Reads.optionalInteger(decided, "days"),
                        decided.get("pierced") == null ? null : Reads.flag(decided, "pierced"),
                        Reads.optionalString(decided, "excess")),
                Reads.string(o, "choice"),
                Reads.number(o, "marginSeconds"),
                o.get("parana") == null ? List.of() : Reads.each(o, "parana", AlmanacReads::vrataParana),
                published(o),
                o.get("sait") == null ? null : sait(Reads.object(o, "sait")),
                o.get("moonrise") == null ? null : moonrise(Reads.object(o, "moonrise")),
                o.get("malamasa") == null ? null : malamasa(Reads.object(o, "malamasa")),
                o.get("beginsAfterSunrise") != null && Reads.flag(o, "beginsAfterSunrise"));
    }

    /** The month rule an observance carries, as a festival answer writes it. */
    private static Malamasa malamasa(Map<?, ?> m) {
        return new Malamasa(MalamasaClause.read(m.get("clause")), Reads.string(m, "source"));
    }

    /** An observance's moonrise as a festival answer writes it. */
    private static FestivalMoonrise moonrise(Map<?, ?> m) {
        Map<?, ?> place = Reads.object(m, "place");
        return new FestivalMoonrise(
                Reads.number(m, "at"),
                new Observer(new Longitude(Reads.number(place, "longitude")),
                        new Latitude(Reads.number(place, "latitude")),
                        new Altitude(Reads.number(place, "altitude"))));
    }

    /** A sait as a festival answer writes it. */
    private static FestivalSait sait(Map<?, ?> s) {
        return new FestivalSait(
                Reads.integer(s, "window"),
                Reads.interval(Reads.field(s, "within")),
                Reads.each(s, "candidates", raw -> {
                    Map<?, ?> c = Reads.object(raw);
                    return new FestivalSait.Candidate(
                            Reads.interval(Reads.field(c, "span")),
                            Reads.flag(c, "whole"),
                            c.get("lagna") == null ? null : member(c, "lagna", "Rashi", Rashi::byKey),
                            c.get("navamsa") == null ? null : member(c, "navamsa", "Rashi", Rashi::byKey));
                }),
                Reads.optionalInteger(s, "chosen"),
                s.get("at") == null ? null : Reads.number(s, "at"));
    }

    /** A vrata's parana under one reading, as a festival answer writes it. */
    private static VrataParanaTime vrataParana(Object raw) {
        Map<?, ?> p = Reads.object(raw);
        Map<?, ?> reading = Reads.object(p, "reading");
        return new VrataParanaTime(
                new VrataReading(
                        Reads.string(reading, "kind"),
                        reading.get("nakshatra") == null ? null
                                : member(reading, "nakshatra", "Nakshatra", Nakshatra::byKey),
                        Reads.optionalInteger(reading, "yamas"),
                        reading.get("at") == null ? null : festivalWindow(Reads.object(reading, "at")),
                        Reads.optionalString(reading, "rite"),
                        Reads.optionalInteger(reading, "remnant")),
                Reads.serdeDate(Reads.field(p, "day")),
                Reads.number(p, "from"),
                Reads.string(p, "fromBy"),
                Reads.optionalNumber(p, "to"),
                Reads.optionalString(p, "toBy"));
    }

    /** A rite's window as a rule writes it. */
    private static FestivalWindow festivalWindow(Map<?, ?> at) {
        return new FestivalWindow(
                Reads.string(at, "window"),
                Reads.optionalString(at, "part"),
                Reads.optionalInteger(at, "muhurta"),
                Reads.optionalInteger(at, "from"),
                Reads.optionalInteger(at, "to"));
    }

    private static EkadashiFast fast(Object raw) {
        Map<?, ?> f = Reads.object(raw);
        List<Interval> tithis = Reads.each(f, "tithis", Reads::interval);
        List<CalendarDate> days = Reads.each(f, "days", Reads::serdeDate);
        if (tithis.size() != 3 || days.size() != 2) {
            throw Reads.internal("an Ekadashi fast has three tithis and two days, and the library wrote "
                    + tithis.size() + " and " + days.size());
        }
        return new EkadashiFast(
                Reads.string(f, "rule"),
                member(f, "tithi", "Tithi", Tithi::byKey),
                member(f, "month", "Masa", Masa::byKey),
                Reads.flag(f, "adhika"),
                tithis,
                days,
                Reads.optionalString(f, "piercedAt"),
                Reads.flag(f, "pierced"),
                Reads.string(f, "excess"),
                Reads.string(f, "choice"),
                Reads.serdeDate(Reads.field(f, "day")),
                Reads.number(f, "marginSeconds"),
                f.get("parana") == null ? null : parana(Reads.object(f, "parana")),
                f.get("mahadvadashi") == null ? null : mahadvadashi(Reads.object(f, "mahadvadashi")),
                published(f));
    }

    /** A fast's mahadvadashi as a festival answer writes it. */
    private static Mahadvadashi mahadvadashi(Map<?, ?> m) {
        Map<?, ?> joined = m.get("joined") == null ? null : Reads.object(m, "joined");
        return new Mahadvadashi(
                Reads.string(m, "kind"),
                Reads.each(m, "held", Reads::string),
                Reads.string(m, "clause"),
                joined == null ? null : member(joined, "nakshatra", "Nakshatra", Nakshatra::byKey),
                joined == null ? null : Reads.interval(Reads.field(joined, "span")));
    }

    /** A fast's parana as a festival answer writes it. */
    private static Parana parana(Map<?, ?> p) {
        Map<?, ?> kept = p.get("kept") == null ? null : Reads.object(p, "kept");
        return new Parana(
                Reads.serdeDate(Reads.field(p, "day")),
                member(p, "tithi", "Tithi", Tithi::byKey),
                Reads.optionalNumber(p, "hariVasaraEnds"),
                kept == null ? null : new ParanaKept(
                        Reads.interval(Reads.field(kept, "span")),
                        paranaWindow(Reads.object(kept, "at")),
                        Reads.string(kept, "fromBy"),
                        Reads.string(kept, "toBy")),
                p.get("barred") == null ? null : paranaBarred(Reads.object(p, "barred")));
    }

    /** A parana's barred share as a festival answer writes it. */
    private static ParanaBarred paranaBarred(Map<?, ?> b) {
        Map<?, ?> bar = Reads.object(b, "bar");
        Map<?, ?> portion = bar.get("portion") == null ? null : Reads.object(bar, "portion");
        return new ParanaBarred(
                new NakshatraBar(
                        member(bar, "tithi", "Tithi", Tithi::byKey),
                        member(bar, "month", "Masa", Masa::byKey),
                        member(bar, "nakshatra", "Nakshatra", Nakshatra::byKey),
                        portion == null ? 1 : Reads.integer(portion, "parts"),
                        portion == null ? 1 : Reads.integer(portion, "which")),
                Reads.interval(Reads.field(b, "span")),
                Reads.flag(b, "setAside"));
    }

    private static ParanaWindow paranaWindow(Map<?, ?> at) {
        return new ParanaWindow(
                Reads.string(at, "window"),
                Reads.optionalString(at, "part"),
                Reads.optionalInteger(at, "from"),
                Reads.optionalInteger(at, "to"));
    }

    /** The {@code years} section: the envelope's years, with the provenance beside them. */
    static LunarYears yearsAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        return new LunarYears(Reads.each(envelope, "value", AlmanacReads::lunarYear), provenance(envelope));
    }

    /** One lunar year as a JSON answer writes it. */
    private static LunarYear lunarYear(Object raw) {
        Map<?, ?> y = Reads.object(raw);
        Object lupta = Reads.field(y, "lupta");
        return new LunarYear(
                member(y, "samvatsara", "Samvatsara", Samvatsara::byKey),
                Reads.string(y, "count"),
                Reads.integer(y, "vikrama"),
                Reads.integer(y, "shaka"),
                Reads.integer(y, "kali"),
                Reads.integer(y, "viraNirvana"),
                Reads.number(y, "opened"),
                Reads.number(y, "began"),
                Reads.number(y, "ended"),
                Reads.each(y, "jovian", one -> {
                    Map<?, ?> j = Reads.object(one);
                    return new JovianYear(member(j, "member", "Samvatsara", Samvatsara::byKey),
                            Reads.integer(j, "count"), Reads.number(j, "from"), Reads.number(j, "to"));
                }),
                lupta == null ? null : Reads.member(Samvatsara.byKey(Reads.string(lupta)), "Samvatsara", lupta),
                Reads.each(y, "rulers", AlmanacReads::yearRuler),
                y.get("clipped") == null ? null : Reads.string(y.get("clipped")));
    }

    /** One office of a year as a JSON answer writes it. */
    private static YearRuler yearRuler(Object raw) {
        Map<?, ?> r = Reads.object(raw);
        return new YearRuler(
                member(r, "office", "YearOffice", YearOffice::byKey),
                Reads.number(r, "event"),
                Reads.each(r, "texts", t -> Reads.member(RulerText.byKey(Reads.string(t)), "RulerText", t)),
                Reads.each(r, "readings", one -> {
                    Map<?, ?> d = Reads.object(one);
                    return new RulerReading(member(d, "rule", "RulerDayRule", RulerDayRule::byKey),
                            member(d, "vara", "Vara", Vara::byKey),
                            member(d, "lord", "Graha", Graha::byKey), Reads.number(d, "day"));
                }));
    }

    /**
     * A day's lunar month as the Rust types serialise it, members resolved;
     * a month the coverage cuts carries no margin and reads as zeros, as the
     * days blob writes it (SR-136).
     */
    private static Month lunarMonth(Map<?, ?> m) {
        Object held = m.get("margin");
        Map<?, ?> margin = held == null ? null : Reads.object(held);
        java.util.function.Function<String, NewMoonMargin> side = which -> {
            if (margin == null) {
                return new NewMoonMargin(0, 0, 0);
            }
            Map<?, ?> raw = Reads.object(margin, which);
            return new NewMoonMargin(Reads.number(raw, "new_moon"), Reads.number(raw, "degrees"),
                    Reads.number(raw, "minutes"));
        };
        return new Month(
                member(m, "month", "Masa", Masa::byKey),
                member(m, "amanta", "Masa", Masa::byKey),
                member(m, "purnimanta", "Masa", Masa::byKey),
                member(m, "paksha", "Paksha", Paksha::byKey),
                member(m, "convention", "LunarMonth", LunarMonth::byKey),
                member(m, "kind", "MonthKind", MonthKind::byKey),
                new MonthMargin(side.apply("opening"), side.apply("closing"),
                        margin != null && Reads.flag(margin, "marginal")));
    }

    /** {@code ts_almanac_sankalpa}'s answer: the time recited, its members resolved, with the provenance beside it. */
    static SankalpaAnswer sankalpaAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> v = Reads.object(envelope, "value");
        Map<?, ?> m = Reads.object(v, "month");
        return new SankalpaAnswer(new Sankalpa(
                Reads.number(v, "at"),
                Reads.serdeDate(Reads.field(v, "date")),
                member(v, "vara", "Vara", Vara::byKey),
                Reads.number(v, "sunrise"),
                Reads.number(v, "nextSunrise"),
                lunarYear(Reads.field(v, "year")),
                member(v, "ayana", "Ayana", Ayana::byKey),
                Reads.string(v, "ayanaReckoning"),
                member(v, "ritu", "Ritu", Ritu::byKey),
                Reads.string(v, "rituReckoning"),
                lunarMonth(m),
                member(v, "paksha", "Paksha", Paksha::byKey),
                member(v, "tithi", "Tithi", Tithi::byKey),
                member(v, "nakshatra", "Nakshatra", Nakshatra::byKey),
                member(v, "yoga", "Yoga", Yoga::byKey),
                member(v, "karana", "Karana", Karana::byKey),
                member(v, "sun", "Rashi", Rashi::byKey),
                member(v, "moon", "Rashi", Rashi::byKey),
                member(v, "jupiter", "Rashi", Rashi::byKey)), provenance(envelope));
    }

    /** {@code ts_almanac_cells}'s answer: each cell, its members resolved, and the observances when asked. */
    static DayCells cellsAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> v = Reads.object(envelope, "value");
        List<DayCells.Cell> cells = Reads.each(v, "cells", raw -> {
            Map<?, ?> c = Reads.object(raw);
            Map<?, ?> m = Reads.object(c, "month");
            return new DayCells.Cell(
                    Reads.serdeDate(Reads.field(c, "date")),
                    member(c, "vara", "Vara", Vara::byKey),
                    Reads.number(c, "sunrise"),
                    Reads.number(c, "nextSunrise"),
                    Reads.flag(c, "normal"),
                    member(c, "tithi", "Tithi", Tithi::byKey),
                    member(c, "paksha", "Paksha", Paksha::byKey),
                    lunarMonth(m),
                    Reads.each(c, "ends", end -> {
                        Map<?, ?> e = Reads.object(end);
                        return new DayCells.TithiEnd(member(e, "tithi", "Tithi", Tithi::byKey),
                                Reads.number(e, "at"), Reads.flag(e, "kshaya"));
                    }),
                    DayCells.Kind.of(Reads.string(c, "kind")),
                    c.containsKey("festivals") ? Reads.each(c, "festivals", Reads::string) : List.of());
        });
        java.util.Optional<FestivalAnswer> observances = java.util.Optional.empty();
        if (v.get("observances") != null) {
            Map<String, Object> section = new java.util.LinkedHashMap<>();
            section.put("value", v.get("observances"));
            section.put("provenance", envelope.get("provenance"));
            observances = java.util.Optional.of(festivalsAnswer(Json.write(section)));
        }
        return new DayCells(cells, observances, provenance(envelope));
    }

    /** {@code ts_almanac_ashauch}'s answer: the period, its members resolved, with the provenance beside it. */
    static AshauchAnswer ashauchAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        return new AshauchAnswer(ashauch(Reads.object(envelope, "value")), provenance(envelope));
    }

    /** {@code ts_almanac_household}'s answer: each observer's periods, with the provenance beside them. */
    static HouseholdAnswer householdAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> v = Reads.object(envelope, "value");
        return new HouseholdAnswer(new HouseholdAshauch(Reads.each(v, "observers", raw -> {
            Map<?, ?> o = Reads.object(raw);
            return new HouseholdPeriods(Reads.string(o, "key"),
                    Reads.each(o, "periods", period -> ashauch(Reads.object(period))), Reads.number(o, "pureAt"));
        })), provenance(envelope));
    }

    /** {@code ts_almanac_ashauch_kin}'s answer. */
    static Kin kin(String text) {
        Map<?, ?> v = Reads.object(Json.read(text));
        Object relation = v.get("relation");
        Object degree = v.get("degree");
        Map<?, ?> d = degree == null ? null : Reads.object(degree);
        return new Kin(
                relation == null ? null : AshauchRelation.of(relation),
                KinKeeps.of(Reads.field(v, "keeps")),
                d == null ? null : new KinDegree(
                        Reads.integer(d, "observer"), Reads.integer(d, "person"), Reads.integer(d, "reach")),
                v.get("withinGirlsReach") == null ? null : Reads.flag(v, "withinGirlsReach"),
                Reads.string(v, "clause"),
                Reads.string(v, "table"));
    }

    /** {@code ts_almanac_ashauch_rite}'s answer. */
    static AshauchRiteAnswer ashauchRite(String text) {
        Map<?, ?> v = Reads.object(Json.read(text));
        Object beginning = v.get("beginning");
        return new AshauchRiteAnswer(
                AshauchRite.of(Reads.field(v, "rite")),
                RiteVerdict.of(Reads.field(v, "verdict")),
                beginning == null ? null : RiteBeginning.of(beginning),
                Reads.integer(v, "row"),
                Reads.string(v, "clause"),
                Reads.string(v, "table"));
    }

    /** {@code ts_almanac_death_time}'s answer: the readings, their members resolved, with the provenance beside them. */
    static DeathTimeAnswer deathTimeAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> v = Reads.object(envelope, "value");
        Object cremation = v.get("cremation");
        return new DeathTimeAnswer(new DeathTime(
                deathInstant(Reads.object(v, "death")),
                cremation == null ? null : deathInstant(Reads.object(cremation)),
                Reads.each(v, "rites", raw -> {
                    Map<?, ?> r = Reads.object(raw);
                    return new DeathRite(Reads.string(r, "rite"), Reads.string(r, "clause"));
                }),
                Reads.string(v, "table")), provenance(envelope));
    }

    /** {@code ts_almanac_sky_view}'s answer, its members resolved, with the provenance beside it. */
    static SkyViewAnswer skyViewAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        return new SkyViewAnswer(skyView(Reads.object(envelope, "value")), provenance(envelope));
    }

    /**
     * {@code ts_almanac_sky_pose}'s answer: the sky as {@link #skyViewAnswer} reads it, the pose, and one placement
     * for each of the sky's points, with the provenance beside it.
     */
    static SkyPoseAnswer skyPoseAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> v = Reads.object(envelope, "value");
        Map<?, ?> pose = Reads.object(v, "pose");
        Map<?, ?> screen = Reads.object(v, "screen");
        java.util.function.Function<String, List<ScreenPlacement>> placements = list -> Reads.each(screen, list,
                raw -> {
                    Map<?, ?> r = Reads.object(raw);
                    return new ScreenPlacement(Reads.flag(r, "inView"), Reads.optionalNumber(r, "x"),
                            Reads.optionalNumber(r, "y"), Reads.number(r, "offAxisDeg"));
                });
        return new SkyPoseAnswer(new SkyPose(
                skyView(Reads.object(v, "sky")),
                new DevicePose(Reads.number(pose, "altitudeDeg"), Reads.number(pose, "aspectRatio"),
                        Reads.number(pose, "azimuthDeg"), Reads.number(pose, "horizontalFovDeg"),
                        Reads.number(pose, "rollDeg")),
                Reads.number(v, "verticalFovDeg"),
                new SkyScreen(placements.apply("grahas"), placements.apply("stars"), placements.apply("ecliptic"),
                        placements.apply("horizon"))), provenance(envelope));
    }

    /** {@code ts_almanac_limb_angles}'s answer, with the provenance beside it. */
    static LimbAnglesAnswer limbAnglesAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        return new LimbAnglesAnswer(Reads.each(envelope, "value", raw -> {
            Map<?, ?> r = Reads.object(raw);
            return new LimbAngles(Reads.number(r, "at"), Reads.number(r, "sunDeg"), Reads.number(r, "moonDeg"),
                    Reads.number(r, "elongationDeg"), Reads.number(r, "yogaDeg"));
        }), provenance(envelope));
    }

    /** {@code ts_almanac_blackouts}'s answer, each kind resolved, with the provenance beside it. */
    static BlackoutsAnswer blackoutsAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        return new BlackoutsAnswer(Reads.each(envelope, "value", raw -> {
            Map<?, ?> r = Reads.object(raw);
            Map<?, ?> at = Reads.object(r, "at");
            return new Blackout(member(r, "kind", "BlackoutKind", BlackoutKind::byKey),
                    new Interval(Reads.number(at, "from"), Reads.number(at, "to")));
        }), provenance(envelope));
    }

    /** A sky view's value, its members resolved. */
    private static SkyView skyView(Map<?, ?> v) {
        Map<?, ?> air = Reads.object(v, "atmosphere");
        return new SkyView(
                Reads.number(v, "at"),
                Reads.number(v, "siderealTimeDeg"),
                Reads.number(v, "obliquityDeg"),
                Reads.number(air, "pressureHpa"),
                Reads.number(air, "temperatureC"),
                Reads.number(v, "eclipticStepDeg"),
                Reads.number(v, "horizonStepDeg"),
                Reads.each(v, "grahas", raw -> {
                    Map<?, ?> r = Reads.object(raw);
                    return new GrahaSky(member(r, "graha", "Graha", Graha::byKey), Reads.number(r, "raDeg"),
                            Reads.number(r, "decDeg"), Reads.number(r, "altitudeDeg"),
                            Reads.number(r, "refractedAltitudeDeg"), Reads.number(r, "azimuthDeg"));
                }),
                Reads.each(v, "stars", raw -> {
                    Map<?, ?> r = Reads.object(raw);
                    return new StarSky(member(r, "star", "Star", Star::byKey),
                            r.get("nakshatra") == null ? null : member(r, "nakshatra", "Nakshatra", Nakshatra::byKey),
                            Reads.optionalNumber(r, "magnitude"), Reads.number(r, "raDeg"),
                            Reads.number(r, "decDeg"), Reads.number(r, "altitudeDeg"),
                            Reads.number(r, "refractedAltitudeDeg"), Reads.number(r, "azimuthDeg"));
                }),
                Reads.each(v, "ecliptic", raw -> {
                    Map<?, ?> r = Reads.object(raw);
                    return new EclipticPoint(Reads.string(r, "kind"), Reads.number(r, "longitudeDeg"),
                            Reads.number(r, "altitudeDeg"), Reads.number(r, "refractedAltitudeDeg"),
                            Reads.number(r, "azimuthDeg"));
                }),
                Reads.each(v, "horizon", raw -> {
                    Map<?, ?> r = Reads.object(raw);
                    return new HorizonPoint(Reads.number(r, "azimuthDeg"), Reads.number(r, "raDeg"),
                            Reads.number(r, "decDeg"), Reads.number(r, "longitudeDeg"),
                            Reads.number(r, "latitudeDeg"));
                }));
    }

    /** One reading of the death-time check. */
    private static DeathInstant deathInstant(Map<?, ?> r) {
        return new DeathInstant(
                Reads.number(r, "at"),
                member(r, "nakshatra", "Nakshatra", Nakshatra::byKey),
                member(r, "tithi", "Tithi", Tithi::byKey),
                member(r, "vara", "Vara", Vara::byKey),
                member(r, "moon", "Rashi", Rashi::byKey),
                Reads.flag(r, "panchaka"),
                Reads.optionalString(r, "feet"),
                Reads.optionalString(r, "pushkara"));
    }

    /** One period as the SDK writes it. */
    private static Ashauch ashauch(Map<?, ?> v) {
        // The clause's fields are spelt as Rust names them: no rename reaches
        // inside a variant, so `within_days` keeps its underscore.
        Map<?, ?> c = Reads.object(v, "clause");
        Object sex = v.get("sex");
        Object lastDay = v.get("lastDay");
        Object overlap = v.get("overlap");
        Map<?, ?> o = overlap == null ? null : Reads.object(overlap);
        return new Ashauch(
                Reads.string(v, "key"),
                AshauchKind.of(Reads.field(v, "kind")),
                AshauchRelation.of(Reads.field(v, "relation")),
                sex == null ? null : AshauchSex.of(sex),
                Reads.number(v, "start"),
                Reads.serdeDate(Reads.field(v, "dayOne")),
                dayOneBy(Reads.object(v, "dayOneBy")),
                Reads.number(v, "end"),
                lastDay == null ? null : Reads.serdeDate(lastDay),
                AshauchLength.of(Reads.field(v, "length")),
                Reads.optionalInteger(v, "days"),
                new AshauchClause(
                        Reads.string(c, "clause"),
                        Reads.optionalInteger(c, "row"),
                        Reads.optionalString(c, "said"),
                        Reads.optionalInteger(c, "within_days"),
                        c.get("abroad") == null ? null : Reads.flag(c, "abroad")),
                o == null ? null : new AshauchOverlapped(
                        Reads.string(o, "overlap"), Reads.string(o, "earlier"), Reads.optionalInteger(o, "days"),
                        Reads.optionalNumber(o, "from")),
                Reads.optionalNumber(v, "ritesFrom"),
                Reads.string(v, "table"));
    }

    /** Why a count's first day is the day it is, as an ashauch and a first year write it. */
    private static AshauchDayOneBy dayOneBy(Map<?, ?> by) {
        Object rule = by.get("rule");
        return new AshauchDayOneBy(Reads.string(by, "by"), rule == null ? null : NightRule.of(rule));
    }

    /** {@code ts_almanac_first_year}'s answer: the schedule, its members resolved, with the provenance beside it. */
    static FirstYearAnswer firstYearAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> v = Reads.object(envelope, "value");
        return new FirstYearAnswer(new FirstYearSchedule(
                Reads.string(v, "key"),
                origin(Reads.object(v, "origin")),
                Reads.serdeDate(Reads.field(v, "dayOne")),
                dayOneBy(Reads.object(v, "dayOneBy")),
                Reads.serdeDate(Reads.field(v, "eleventhDay")),
                Reads.serdeDate(Reads.field(v, "sapindana")),
                Reads.each(v, "rites", AlmanacReads::firstYearRite)), provenance(envelope));
    }

    /** One rite of a first year: each member the answer leaves out when it has none read as null. */
    private static FirstYearRite firstYearRite(Object raw) {
        Map<?, ?> r = Reads.object(raw);
        Object drawnTo = r.get("drawnTo");
        Object observance = r.get("observance");
        return new FirstYearRite(
                Reads.string(r, "rite"),
                Reads.optionalInteger(r, "place"),
                Reads.optionalInteger(r, "month"),
                Reads.optionalInteger(r, "year"),
                Reads.flag(r, "adhika"),
                Reads.serdeDate(Reads.field(r, "day")),
                Reads.optionalString(r, "form"),
                drawnTo == null ? null : Reads.serdeDate(drawnTo),
                // Left out of the answer when empty.
                r.get("bars") == null ? List.of() : Reads.each(r, "bars", Reads::string),
                observance == null ? null : observance(observance),
                Reads.string(r, "clause"));
    }

    /** The {@code nepal_sambat} section: one date a day, with the provenance beside them. */
    static NepalSambatDates nepalSambatAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        return new NepalSambatDates(Reads.each(envelope, "value", raw -> {
            Map<?, ?> d = Reads.object(raw);
            return new NepalSambatDate(Reads.integer(d, "year"), Reads.integer(d, "month"),
                    member(d, "kind", "MonthKind", MonthKind::byKey), member(d, "paksha", "Paksha", Paksha::byKey),
                    Reads.integer(d, "day"));
        }), provenance(envelope));
    }

    /** The {@code sky} section: one record a day, with the provenance beside them. */
    static DaySkies skyAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        return new DaySkies(Reads.each(envelope, "value", raw -> {
            Map<?, ?> d = Reads.object(raw);
            return new DaySky(Reads.number(d, "from"), Reads.number(d, "to"), Reads.integer(d, "stepMinutes"),
                    bodySky(Reads.object(d, "sun")), bodySky(Reads.object(d, "moon")));
        }), provenance(envelope));
    }

    private static BodySky bodySky(Map<?, ?> body) {
        return new BodySky(Reads.string(body, "state"), Reads.each(body, "track", raw -> {
            Map<?, ?> p = Reads.object(raw);
            return new SkyPoint(Reads.number(p, "at"), Reads.string(p, "kind"), Reads.number(p, "altitudeDeg"),
                    Reads.number(p, "refractedAltitudeDeg"), Reads.number(p, "azimuthDeg"),
                    p.get("moon") == null ? null : moonShape(Reads.object(p, "moon")));
        }));
    }

    private static MoonShape moonShape(Map<?, ?> m) {
        return new MoonShape(Reads.number(m, "illuminatedFraction"), Reads.number(m, "phaseAngleDeg"),
                Reads.flag(m, "waxing"), Reads.number(m, "brightLimbDeg"), Reads.number(m, "parallacticAngleDeg"));
    }

    private static EclipseMoment moment(Object raw) {
        Map<?, ?> m = Reads.object(raw);
        return new EclipseMoment(Reads.number(m, "at"), Reads.number(m, "altitudeDeg"));
    }

    private static EclipseMoment reached(Map<?, ?> object, String key) {
        Object raw = Reads.field(object, key);
        return raw == null ? null : moment(raw);
    }

    private static EclipseSeen seen(Map<?, ?> object, String key) {
        Object raw = Reads.field(object, key);
        if (raw == null) {
            return null;
        }
        Map<?, ?> s = Reads.object(raw);
        return new EclipseSeen(Reads.number(s, "from"), Reads.number(s, "to"));
    }

    private static SolarSeenMaximum solarSeenMaximum(Map<?, ?> m) {
        return new SolarSeenMaximum(SeenAt.read(Reads.field(m, "why")), reached(m, "moment"),
                Reads.optionalNumber(m, "magnitude"), Reads.optionalNumber(m, "obscuration"));
    }

    private static LunarSeenMaximum lunarSeenMaximum(Map<?, ?> m) {
        return new LunarSeenMaximum(SeenAt.read(Reads.field(m, "why")), reached(m, "moment"),
                Reads.optionalNumber(m, "umbralMagnitude"), Reads.optionalNumber(m, "penumbralMagnitude"));
    }

    /** The {@code eclipses} section: the envelope's eclipses, with the provenance beside them. */
    static Eclipses eclipsesAnswer(String text) {
        Map<?, ?> envelope = Reads.object(Json.read(text));
        Map<?, ?> value = Reads.object(envelope, "value");
        return new Eclipses(new EclipsesFound(
                Reads.each(value, "lunar", AlmanacReads::lunar),
                Reads.each(value, "solar", AlmanacReads::solar)), provenance(envelope));
    }

    private static LunarEclipseHere lunar(Object raw) {
        Map<?, ?> both = Reads.object(raw);
        Map<?, ?> e = Reads.object(both, "eclipse");
        Map<?, ?> h = Reads.object(both, "here");
        Map<?, ?> c = Reads.object(e, "contacts");
        return new LunarEclipseHere(
                new LunarEclipse(
                        Reads.number(e, "greatest"),
                        member(e, "kind", "LunarEclipseKind", LunarEclipseKind::byKey),
                        Reads.number(e, "gamma"),
                        Reads.number(e, "umbralMagnitude"),
                        Reads.number(e, "penumbralMagnitude"),
                        new LunarContacts(Reads.number(c, "p1"), Reads.optionalNumber(c, "u1"),
                                Reads.optionalNumber(c, "u2"), Reads.optionalNumber(c, "u3"),
                                Reads.optionalNumber(c, "u4"), Reads.number(c, "p4")),
                        Reads.string(e, "shadow")),
                new LunarEclipseView(
                        moment(Reads.field(h, "p1")),
                        reached(h, "u1"),
                        reached(h, "u2"),
                        moment(Reads.field(h, "greatest")),
                        reached(h, "u3"),
                        reached(h, "u4"),
                        moment(Reads.field(h, "p4")),
                        seen(h, "seen"),
                        seen(h, "umbralSeen"),
                        lunarSeenMaximum(Reads.object(h, "seenMaximum"))),
                seen(both, "vedha"));
    }

    private static SolarEclipseHere solar(Object raw) {
        Map<?, ?> both = Reads.object(raw);
        Map<?, ?> e = Reads.object(both, "eclipse");
        Map<?, ?> point = Reads.object(e, "point");
        Object here = Reads.field(both, "here");
        SolarEclipseView view = null;
        if (here != null) {
            Map<?, ?> h = Reads.object(here);
            view = new SolarEclipseView(
                    member(h, "kind", "SolarEclipseKind", SolarEclipseKind::byKey),
                    Reads.number(h, "magnitude"),
                    Reads.number(h, "obscuration"),
                    moment(Reads.field(h, "first")),
                    reached(h, "second"),
                    reached(h, "third"),
                    moment(Reads.field(h, "fourth")),
                    moment(Reads.field(h, "maximum")),
                    seen(h, "seen"),
                    solarSeenMaximum(Reads.object(h, "seenMaximum")));
        }
        return new SolarEclipseHere(
                new SolarEclipse(
                        Reads.number(e, "greatest"),
                        member(e, "kind", "SolarEclipseKind", SolarEclipseKind::byKey),
                        Reads.number(e, "gamma"),
                        Reads.number(e, "magnitude"),
                        new EclipsePoint(Reads.number(point, "latitude"), Reads.number(point, "longitude"))),
                view,
                seen(both, "vedha"));
    }
}
