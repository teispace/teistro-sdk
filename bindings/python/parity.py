"""One scenario through the Python binding, printed as the parity report.

`key<TAB>value` lines, sorted by key. `cargo xtask check-parity` runs
this, `bindings/node/parity.mjs` and `bindings/dart/bin/parity.dart` and
compares what they print, so a difference between the bindings' layers is
a failed gate rather than something a reader has to notice.

Every value is what this binding's own surface gives: an enum as the key
it spells, a number formatted to nine decimals, a JSON section as its
length and its FNV-1a hash, because the point is that the bindings agree,
not that they agree with a literal written here.
"""

from __future__ import annotations

import datetime
import sys
from dataclasses import fields as dataclass_fields
from typing import Any, Iterable, Optional, Sequence, cast

import json
import os
import pathlib

from teistro import (
    Detail,
    DevicePose,
    ScreenPlacement,
    SankalpaRequest,
    AayadiSystem,
    decode_digest,
    DatedRule,
    FestivalRule,
    FollowingRule,
    AshauchRequest,
    AshtaKoota,
    Parana,
    ResearchBirth,
    ResearchCountRow,
    ResearchCounts,
    ResearchRow,
    ResearchSubject,
    ResearchTested,
    RuleRequest,
    Context,
    NaamRules,
    NumerologyRules,
    Reduction,
    Porutham,
    BhakootKoota,
    DhinamPorutham,
    GanamPorutham,
    KootaReading,
    PoruthamReading,
    RajjuPorutham,
    RasiPorutham,
    RasyadhipathiPorutham,
    VasyamPorutham,
    VedhaiPorutham,
    YoniPorutham,
    GanaKoota,
    MaitriKoota,
    NadiKoota,
    TaraKoota,
    VashyaKoota,
    YoniKoota,
    Almuten,
    HarmonicPoint,
    AntiscionRow,
    EclipseMoment,
    EclipseSeen,
    KpLevel,
    KpLords,
    KpRejection,
    AspectHit,
    NakshatraIngress,
    SignIngress,
    Station,
    LocalDay,
    FestivalAnswer,
    FestivalRequest,
    FirstYearRequest,
    CalendarDay,
    PublishedSet,
    MuhurtaAnswer,
    MuhurtaNative,
    MuhurtaRequest,
    UnwantedPlacementClause,
    VarshaRequest,
    DashaDefinition,
    Altitude,
    MessagePart,
    Body,
    Calendar,
    CalendarDate,
    Era,
    Graha,
    RashifalRequest,
    Ephemeris,
    ChartLayout,
    ChartKind,
    DashaSystem,
    LayoutRow,
    Latitude,
    LilithPosition,
    Lilith,
    Longitude,
    NatalPoint,
    Observer,
    EssentialDignity,
    Perfection,
    PlanItem,
    PurifierVerdict,
    ReckonedPlace,
    Rectification,
    RectificationRequest,
    ReportedTimeNote,
    StageNote,
    SvarodayaRun,
    SignFact,
    PadaFact,
    LordsFact,
    TattvaSexNote,
    Scale,
    Teistro,
    TeistroError,
    Varga,
    at,
    date,
    ZoneDatabase,
    iana_zone,
    intl,
    message_parts,
)

report: dict[str, str] = {}



def gregorian_day(month: int, day: int) -> CalendarDay:
    """A day of 2024 as a published entry spells it."""
    return {"calendar": "GREGORIAN", "year": 2024, "month": month, "day": day}


# One published set with each action, as every runner asks it: a SET
# moving Lakshmi puja, a WITHDRAW, an ADD and a SET no occurrence takes.
PUBLISHED_SET: PublishedSet = {
    "format": "teistro.published/1",
    "publisher": "a patro printed in Nepal",
    "id": "np-2081",
    "version": 3,
    "entries": [
        {"action": "SET", "rule": "LAKSHMI_PUJA", "day": gregorian_day(11, 2), "source": "p. 1"},
        {"action": "WITHDRAW", "rule": "VIJAYA_DASHAMI", "day": gregorian_day(10, 12), "source": "p. 2"},
        {"action": "ADD", "key": "MINE", "day": gregorian_day(10, 20), "names": {"en-Latn": "Mine"}, "source": "p. 3"},
        {"action": "SET", "rule": "HOLIKA", "day": gregorian_day(10, 25), "source": "p. 4"},
    ],
}


def lilith_line(lilith: Optional[LilithPosition]) -> str:
    """A chart's Black Moon Lilith as the report prints it, or `none`."""
    if lilith is None:
        return "none"
    return (
        f"{lilith.apogee.key} {number(lilith.longitude_deg)} {number(lilith.latitude_deg)} "
        f"{number(lilith.distance_au)} {number(lilith.speed_deg_per_day)} "
        f"{lilith.house.bhava} {lilith.placement.bhava}"
    )

def natal_key(point: NatalPoint) -> str:
    """A natal point as every runner prints it: `LAGNA`, `MIDHEAVEN`, or the
    graha's full key."""
    return point.point if point.graha is None else point.graha.full_key


def harmonic_key(point: HarmonicPoint) -> str:
    """A harmonic point as every runner prints it: a graha's full key, or
    the angle's name."""
    return point.point if point.graha is None else point.graha.full_key


def reading_text(reading: KootaReading) -> str:
    """A koota's reading as every runner prints it: its fields in serde's
    order, a member by its full key, a flag as 0 or 1 and no dosha as
    `NONE`."""
    if isinstance(reading, VashyaKoota):
        return reading.relation.key
    if isinstance(reading, TaraKoota):
        return f"{reading.bride_to_groom} {reading.groom_to_bride}"
    if isinstance(reading, YoniKoota):
        return f"{reading.bride.full_key} {reading.groom.full_key} {reading.relation.key}"
    if isinstance(reading, MaitriKoota):
        sides = f"{reading.bride.full_key} {reading.groom.full_key}"
        return f"{sides} {reading.relation.key} {int(reading.lifted)}"
    if isinstance(reading, GanaKoota):
        return f"{reading.bride.full_key} {reading.groom.full_key} {int(reading.dosha)} {int(reading.lifted)}"
    if isinstance(reading, BhakootKoota):
        e = reading.exceptions
        flags = (e.one_lord, e.lords_friends, e.navamsha_lords_friends, e.tara_pure, e.vashya, reading.lifted)
        dosha = "NONE" if reading.dosha is None else reading.dosha.key
        return " ".join([str(reading.apart), dosha, *(str(int(flag)) for flag in flags)])
    if isinstance(reading, NadiKoota):
        return f"{reading.bride.full_key} {reading.groom.full_key} {int(reading.dosha)} {int(reading.lifted)}"
    return f"{reading.bride.full_key} {reading.groom.full_key}"


def porutham_text(reading: PoruthamReading) -> str:
    """A consideration's reading as every runner prints it: its fields in
    serde's order, a member by its full key (a boundary enum by its key)
    and a flag as 0 or 1."""
    if isinstance(reading, DhinamPorutham):
        return f"{reading.count} {reading.rule.key}"
    if isinstance(reading, GanamPorutham):
        return f"{reading.bride.full_key} {reading.groom.full_key} {int(reading.diminished)}"
    if isinstance(reading, YoniPorutham):
        return f"{reading.bride.full_key} {reading.groom.full_key} {int(reading.hostile)}"
    if isinstance(reading, RasiPorutham):
        return str(reading.apart)
    if isinstance(reading, RasyadhipathiPorutham):
        return (
            f"{reading.bride.full_key} {reading.groom.full_key} "
            f"{int(reading.bride_calls_friend)} {int(reading.groom_calls_friend)}"
        )
    if isinstance(reading, VasyamPorutham):
        return f"{int(reading.bride_to_groom)} {int(reading.groom_to_bride)}"
    if isinstance(reading, RajjuPorutham):
        return f"{reading.bride.key} {reading.groom.key}"
    if isinstance(reading, VedhaiPorutham):
        return str(int(reading.pierced))
    return str(reading.count)


def number(value: float | int) -> str:
    """A number as every binding spells it: nine decimals, never an
    exponent, and an integer value written plainly."""
    if isinstance(value, int):
        return str(value)
    if value == int(value) and abs(value) < 1e15:
        return str(int(value))
    return f"{value:.9f}"


def number_or_dash(value: float | None) -> str:
    """[`number`], or `-` for a value that is absent."""
    return "-" if value is None else number(value)


def fnv(text: str) -> str:
    """FNV-1a over UTF-8 bytes, so a JSON section can be compared without
    a parser."""
    digest = 0x811C9DC5
    for byte in text.encode("utf-8"):
        digest = ((digest ^ byte) * 0x01000193) & 0xFFFFFFFF
    return f"{digest:08x}"


def put(key: str, value: Any) -> None:
    if isinstance(value, bool):
        report[key] = "true" if value else "false"
    elif isinstance(value, (int, float)):
        report[key] = number(value)
    elif value is None:
        report[key] = "null"
    else:
        report[key] = str(value)


def pair_said(p: Any) -> str:
    """A pair as every runner writes it, the degrees rounded alike."""
    yoga = p.yoga.key if p.yoga is not None else "-"
    return f"{p.faster.full_key}>{p.slower.full_key}:{p.drishti.key}:{yoga}:{p.apart_deg:.6f}"


def clauses_said(clauses: Any) -> str:
    return "+".join(c.key for c in clauses) if clauses else "none"


def held_said(h: Any) -> str:
    """A yoga that held, and what made it; `-` wherever there is none."""
    return ":".join([
        h.yoga.key,
        h.through.full_key if h.through is not None else "-",
        h.entering.full_key if h.entering is not None else "-",
        "pair" if h.between is not None else "-",
        "/".join(pair_said(leg) for leg in h.legs) if h.legs is not None else "-",
        (
            f"{clauses_said(h.afflictions.lagnesha)}/{clauses_said(h.afflictions.karyesha)}"
            if h.afflictions is not None
            else "-"
        ),
    ])


def listed_or_dash(items: Iterable[str]) -> str:
    """Items joined by commas, `-` for none, as every runner writes them."""
    return ",".join(items) or "-"


def put_sarvatobhadra(at: str, readings: Any) -> None:
    """A chart's Sarvatobhadra chakra, an instant's rows under `at`."""

    def keys(grahas: Iterable[Any]) -> str:
        return listed_or_dash(g.full_key for g in grahas)

    for k, one in enumerate(readings):
        key = f"{at}-{k}"
        n = one.native
        put(
            key,
            f"{one.malefic_points} {n.nakshatra.full_key} {n.rashi.full_key} {n.tithi.full_key} {n.vara.full_key} "
            + listed_or_dash(f"{p.point}:{keys(p.malefics)}/{keys(p.benefics)}" for p in one.points),
        )
        for v in one.grahas:
            star = "ABHIJIT" if v.place.star.abhijit else v.place.star.nakshatra.full_key
            put(
                f"{key}-{v.graha.full_key}",
                f"{star}:{v.place.pada} {v.motion} {v.nature} {listed_or_dash(v.lines)} {keys(v.joined_by)}"
                f" {len(v.cells)} {listed_or_dash(s.point for s in v.points)}",
            )


def put_lalkitab(at: str, lk: Any) -> None:
    """A chart's Lal Kitab, each row under `at`."""

    def keys(grahas: Iterable[Any]) -> str:
        return listed_or_dash(g.full_key for g in grahas)

    def piped(grahas: Iterable[Any]) -> str:
        return "|".join(g.full_key for g in grahas)

    flags = lk.reading.flags
    year = lk.year
    assert year is not None and year.annual is not None
    put(
        at,
        f"{lk.cycle.planet.full_key}:{lk.cycle.year} {year.year}:{year.ruler.full_key} {keys(year.thirds)}"
        f" {str(flags.ratandha).lower()} {str(flags.nabalig).lower()} {keys(flags.dharmi)}"
        f" {listed_or_dash(piped(pair) for pair in flags.sathi)}",
    )
    for p in lk.reading.planets:
        put(
            f"{at}-planet-{p.graha.full_key}",
            f"{p.house} {listed_or_dash(p.dignities)} {listed_or_dash(f'{o.owner.full_key}:{o.regard}' for o in p.owners)}"
            f" {str(p.awake).lower()} {str(p.kayam).lower()}"
            f" {listed_or_dash(f'{c.to}:{c.strength}:{piped(c.onto)}' for c in p.casts)}",
        )
    for h in lk.reading.houses:
        put(
            f"{at}-house-{h.house}",
            f"{keys(h.occupants)} {listed_or_dash(f'{look.from_house}:{look.strength}' for look in h.looked_at_by)}"
            f" {str(h.awake).lower()} {h.waker.full_key}",
        )
    masnui = listed_or_dash(f"{piped(m.pair)}:{m.house}:{m.counts_as}" for m in lk.reading.masnui)
    rinas = listed_or_dash(
        f"{d.rin}:{d.of.full_key}:{'|'.join(f'{e.enemy.full_key}@{e.house}' for e in d.seated)}" for d in lk.reading.rinas
    )
    pitri = listed_or_dash(f"{q.ninth.full_key}:{q.mercury}" for q in lk.reading.pitri)
    put(f"{at}-debts", f"{masnui} {rinas} {pitri}")
    put(f"{at}-periods", listed_or_dash(f"{p.planet.full_key}:{p.from_year}-{p.to_year}" for p in lk.periods))
    put(f"{at}-annual", listed_or_dash(f"{p.graha.full_key}:{p.house}" for p in year.annual.planets))


def put_remedies(at: str, rm: Any) -> None:
    """A chart's remedies, each row under `at`."""

    def keys(grahas: Iterable[Any]) -> str:
        return listed_or_dash(g.full_key for g in grahas)

    fn = rm.functional
    put(
        at,
        f"{rm.rules['functional']['scheme']} {rm.rules['shanti']['rik']} {rm.rules['devata']['sunWithKetu']}"
        f" {fn.lagna.full_key} {keys(fn.yogakarakas)} {keys(fn.marakas)} {fn.badhaka.house}:{fn.badhaka.lord.full_key}",
    )
    for row in fn.rows:
        put(
            f"{at}-nature-{row.graha.full_key}",
            f"{listed_or_dash(str(h) for h in row.houses)} {listed_or_dash(f'{c.kind}:{c.house}' for c in row.clauses)} {row.nature}",
        )
    for one in rm.subjects.subjects:
        put(f"{at}-subject-{one.graha.full_key}", listed_or_dash(one.reasons))
    running = rm.subjects.antardasha
    if running is not None:
        ds = running.shanti
        holds = listed_or_dash("-" if h is None else str(h).lower() for h in running.holds)
        put(
            f"{at}-antardasha",
            f"{ds.mahadasha.full_key} {ds.antardasha.full_key} {ds.chapter} {ds.verses} {ds.page}"
            f" {listed_or_dash(ds.conditions)} {listed_or_dash(ds.remedies)} {holds}",
        )
    for sh in rm.shantis:
        put(
            f"{at}-shanti-{sh.graha.full_key}",
            f"{sh.image} {sh.japa_thousands} {sh.samidh} {sh.food} {sh.dakshina} {sh.gem} {sh.substance or '-'}"
            f" {sh.direction.full_key if sh.direction is not None else '-'} {sh.mandala} {sh.rik}",
        )
    dv = rm.ishta_devata
    put(f"{at}-devata", f"{dv.atmakaraka.full_key} {dv.karakamsha.full_key}")
    for name, one in (("rasi", dv.in_rasi), ("navamsha", dv.in_navamsha)):
        put(
            f"{at}-devata-{name}",
            f"{one.rules['sunWithKetu']} {one.sign.full_key} {devotions_said(one.devotions)} {keys(one.minor)}",
        )
    am = dv.amatya
    put(f"{at}-amatya", f"{am.graha.full_key} {am.amsha.full_key}")
    for name, reading in (("rasi", am.in_rasi), ("navamsha", am.in_navamsha)):
        put(
            f"{at}-amatya-{name}",
            f"{reading.twelfth.sign.full_key} {devotions_said(reading.twelfth.devotions)}"
            f" {keys(reading.twelfth.minor)} {reading.sign.full_key} {reading.house}"
            f" {devotions_said(reading.joined)}",
        )


def lower(flag: bool) -> str:
    """A flag as every runner writes it."""
    return "true" if flag else "false"


RECTIFICATION: RectificationRequest = {
    "purify": {"minutes": 20},
    "conception": {},
    "circumstance": {"facts": {"fatherPresent": False}},
    "baseline": {
        "uncertaintyMinutes": 30,
        "sex": "MALE",
        "events": [{"kind": "MARRIAGE", "on": 2469000.5}, {"kind": "ACCIDENT", "on": 2471000.5, "heldOut": True}],
    },
    "svarodaya": {"minutes": 20},
    "sensitivity": {"minutes": 20, "dasha": {"at": 2469000.5}},
}
"""The rectification every runner asks of each chart."""


def verdict_said(verdict: PurifierVerdict) -> str:
    """A purifier's verdict and each clause it judged, colon-joined."""
    clauses = listed_or_dash(
        f"{c.purifier}:{c.reference}:{c.sign.full_key}:{c.lagna.full_key}:{c.house}"
        f":{lower(c.held)}:{lower(c.counted)}"
        for c in verdict.clauses
    )
    return f"{lower(verdict.pure)} {clauses}"


def note_said(note: StageNote) -> str:
    """One stage note as every runner spells it: its kind, then its fields
    in declaration order, colon-joined."""
    if isinstance(note, TattvaSexNote):
        return f"{note.kind}:{note.sex}:{number(note.admitted_minutes)}:{note.penalised}:{note.of}"
    if isinstance(note, ReportedTimeNote):
        return f"{note.kind}:{note.accuracy}:{number(note.uncertainty_minutes)}"
    named = "-" if note.id is None else note.id
    lords = listed_or_dash(g.full_key for g in note.lords)
    return f"{note.kind}:{note.event}:{named}:{note.event_kind}:{lords}:{number(note.contribution)}"


def put_rectification(at: str, rc: Rectification) -> None:
    """A chart read as a birth time to rectify, each row under `at`: the
    purifier's runs and the clauses each held, the conception's answers,
    the circumstances and their weights, and the baseline's interval,
    stages and best candidate."""

    def keys(grahas: Iterable[Graha]) -> str:
        return listed_or_dash(g.full_key for g in grahas)

    pu, co, ci, bl = rc.purified, rc.conception, rc.circumstance, rc.baseline
    assert pu is not None and co is not None and ci is not None and bl is not None
    put(
        f"{at}-purified",
        f"{pu.grid.cells} {number(pu.grid.step_days)} {len(pu.intervals)} {len(pu.removed)}"
        f" {listed_or_dash(number(edge) for edge in pu.edges)}",
    )
    for k, run in enumerate(pu.intervals + pu.removed):
        put(f"{at}-purified-{k}", f"{number(run.from_jd)} {number(run.to_jd)} {verdict_said(run.verdict)}")
    pp, ns = co.pranapada_house, co.nisheka
    wr = ns.count.span.written
    put(
        f"{at}-conception",
        f"{number(co.birth)} {pp.house} {lower(pp.auspicious)} {number(ns.count.instant)}"
        f" {wr.months}:{wr.days}:{wr.ghatis}:{wr.palas} {number(ns.lagna_deg)} {verdict_said(ns.verdict)}",
    )
    mo = co.moon
    agrees = "-" if mo.nakshatra_agrees is None else lower(mo.nakshatra_agrees)
    put(
        f"{at}-conception-moon",
        f"{mo.predicted.dvadashamsha} {mo.predicted.sign.full_key}"
        f" {mo.predicted.nakshatra.full_key if mo.predicted.nakshatra is not None else '-'}"
        f" {mo.moon_sign.full_key} {mo.moon_nakshatra.full_key if mo.moon_nakshatra is not None else '-'}"
        f" {lower(mo.sign_agrees)} {agrees} {mo.rising.full_key} {mo.predicted_part} {lower(mo.born_by_day)}"
        f" {lower(mo.part_agrees)} {number(mo.risen_fraction)} {number(mo.elapsed_fraction)}"
        f" {number(pp.pranapada_deg)}",
    )
    fa, pr, lp, ad = ci.father, ci.presentation, ci.lamp, ci.attending
    put(
        f"{at}-circumstance",
        f"{fa.moon_aspect} {lower(fa.unseen)} {lower(fa.saturn_rising)} {lower(fa.mars_setting)}"
        f" {lower(fa.moon_hemmed)} {lower(fa.away)} {fa.whereabouts or '-'} {fa.sun_house}"
        f" {lower(ci.sky.lord_retrograde)}",
    )
    put(
        f"{at}-circumstance-birth",
        f"{pr.by} {pr.rising} {pr.lord.full_key} {lower(pr.lord_retrograde)} {pr.foretold}"
        f" {number(lp.oil)}:{lp.oil_level} {number(lp.wick)}:{lp.wick_level}"
        f" {keys(ad.between)} {keys(ad.visible)} {ad.inside} {ad.outside}",
    )
    put(f"{at}-circumstance-weights", listed_or_dash(f"{w.indication}:{lower(w.agrees)}" for w in ci.weights))
    put(
        f"{at}-baseline",
        f"{number(bl.window.from_jd)} {number(bl.window.to_jd)} {number(bl.sunrise)}"
        f" {listed_or_dash(f'{number(iv.from_jd)}:{number(iv.to_jd)}' for iv in bl.intervals)}"
        f" {number(bl.interval_width_minutes)} {number(bl.resolution_minutes)} {number(bl.suggested)}"
        f" {number(bl.concentration)} {len(bl.candidates)} {bl.events_used} {bl.events_held_out}",
    )
    for k, stage in enumerate(bl.stages):
        put(
            f"{at}-baseline-stage-{k}",
            f"{stage.stage} {lower(stage.applied)} {lower(stage.flat)} {number(stage.resolution_minutes)}"
            f" {listed_or_dash(note_said(note) for note in stage.notes)}",
        )
    if bl.candidates:
        best = bl.candidates[0]
        put(
            f"{at}-baseline-best",
            f"{number(best.at)} {number(best.probability)} {number(best.log_posterior)}"
            f" {best.lagna.full_key} {best.lagna_nakshatra.full_key}",
        )
    for k, held in enumerate(bl.hold_out):
        put(
            f"{at}-baseline-held-{k}",
            f"{held.event} {held.kind} {number(held.score_at_fit)} {number(held.baseline)} {lower(held.supported)}",
        )
    sv = rc.svarodaya
    assert sv is not None
    sa = sv.at
    put(
        f"{at}-svarodaya",
        f"{number(sa.sunrise)} {number(sa.next_sunrise)} {sa.tithi.full_key} {sa.sunrise_nadi}"
        f" {number(sa.junctions[0])}:{number(sa.junctions[1])} {len(sv.runs)}",
    )
    put(f"{at}-svarodaya-at", run_said(sa.run))
    for k, one in enumerate(sv.runs):
        put(f"{at}-svarodaya-{k}", run_said(one))
    se = rc.sensitivity
    assert se is not None
    put(
        f"{at}-sensitivity",
        f"{number(se.birth)} {number(se.span[0])} {number(se.span[1])} {number(se.precision_seconds)}"
        f" {se.grid.cells} {number(se.grid.step_days)}",
    )
    put(f"{at}-sensitivity-lagna-sign", sign_fact_said(se.lagna_sign))
    put(f"{at}-sensitivity-lagna-pada", pada_fact_said(se.lagna_pada))
    put(f"{at}-sensitivity-moon-pada", pada_fact_said(se.moon_pada))
    for varga in se.vargas:
        put(f"{at}-sensitivity-{varga.varga.full_key}", sign_fact_said(varga.lagna))
    if se.dasha is not None:
        put(
            f"{at}-sensitivity-dasha",
            f"{number(se.dasha.at)} {se.dasha.system.full_key} {lords_fact_said(se.dasha.lords)}",
        )
    for cusp in se.cusps:
        put(f"{at}-sensitivity-cusp-{cusp.house}", sign_fact_said(cusp.sign))


def sign_fact_said(fact: SignFact) -> str:
    """A sign and its nearest change either side, as every runner spells them."""
    sides = [
        "-" if c is None else f"{number(c.at)}:{number(c.minutes)}:{c.to.full_key}" for c in (fact.earlier, fact.later)
    ]
    return f"{fact.value.full_key} {sides[0]} {sides[1]}"


def pada_fact_said(fact: PadaFact) -> str:
    """A nakshatra pada and its nearest change either side, as every runner spells them."""
    sides = [
        "-" if c is None else f"{number(c.at)}:{number(c.minutes)}:{c.to.nakshatra.full_key}/{c.to.pada}"
        for c in (fact.earlier, fact.later)
    ]
    return f"{fact.value.nakshatra.full_key}/{fact.value.pada} {sides[0]} {sides[1]}"


def lords_fact_said(fact: LordsFact) -> str:
    """The lords running and their nearest change either side, as every runner spells them."""
    sides = [
        "-" if c is None else f"{number(c.at)}:{number(c.minutes)}:{listed_or_dash(g.full_key for g in c.to)}"
        for c in (fact.earlier, fact.later)
    ]
    return f"{listed_or_dash(g.full_key for g in fact.value)} {sides[0]} {sides[1]}"


def run_said(run: SvarodayaRun) -> str:
    """A Svarodaya run as every runner spells it."""
    return f"{number(run.from_jd)} {number(run.to_jd)} {run.nadi} {run.turn} {run.tattva} {run.sex}"


def devotions_said(devotions: Any) -> str:
    """Devotions as `graha:deity|deity:verse:withKetu`, joined by commas."""
    return listed_or_dash(
        f"{d.graha.full_key}:{'|'.join(d.deities)}:{d.verse}:{str(d.with_ketu).lower()}" for d in devotions
    )


def put_matter(at: str, matter: Any) -> None:
    """One matter's Tajika yogas, each row under `at`."""
    put(
        at,
        f"{matter.sign.full_key} {matter.lagnesha.full_key}>"
        f"{matter.karyesha.full_key} {str(matter.same_lord).lower()}",
    )
    put(f"{at}-pair", pair_said(matter.between) if matter.between is not None else "-")
    put(f"{at}-unanswered", ",".join(y.key for y in matter.unanswered))
    put(f"{at}-held", " ".join(held_said(h) for h in matter.held))


def listed(items: Iterable[str]) -> str:
    """The items joined by spaces, or `none`."""
    return " ".join(items) or "none"


def put_antiscion_rows(key: str, rows: Sequence[AntiscionRow]) -> None:
    """Pairs in antiscion as every runner prints them, a chart's own or
    across a synastry: their count, then each pair's planets, side, gap
    and orb."""
    put(f"{key}-count", str(len(rows)))
    for n, row in enumerate(rows):
        put(
            f"{key}-{n}",
            f"{row.first.full_key} {row.second.full_key} {int(row.contrary)} {number(row.apart_deg)} {number(row.orb_deg)}",
        )


def put_muhurta(prefix: str, answer: MuhurtaAnswer) -> None:
    """A muhurta answer's counts, hash and every window, as every runner
    prints them."""
    put(
        f"{prefix}-counts",
        " ".join(
            str(n)
            for n in (
                len(answer.windows),
                len(answer.closed),
                answer.days_judged,
                answer.days_cut,
                answer.windows_blacked_out,
                answer.ranking,
            )
        ),
    )
    put(f"{prefix}-hash", answer.provenance.content_hash)
    for k, window in enumerate(answer.windows):
        put(f"{prefix}-{k}", f"{number(window.at.from_jd)} {number(window.at.to_jd)}")
        put(f"{prefix}-{k}-clauses", " ".join(clause.kind.CLAUSE for clause in window.clauses))
        put(
            f"{prefix}-{k}-bars",
            listed(bar if isinstance(bar, str) else bar.CLAUSE for bar in window.barred_by),
        )
        put(
            f"{prefix}-{k}-placed",
            listed(
                f"{c.kind.house}:{','.join(g.full_key for g in c.kind.by)}"
                for c in window.clauses
                if isinstance(c.kind, UnwantedPlacementClause)
            ),
        )
        score = window.score
        put(
            f"{prefix}-{k}-score",
            "none"
            if score is None
            else " ".join(
                (
                    str(score.value),
                    "none" if score.capped_at is None else str(score.capped_at),
                    listed(
                        f"{f.dimension}:{f.weight}:{'none' if f.graha is None else f.graha.full_key}"
                        for f in score.factors
                    ),
                )
            ),
        )
    for j, day in enumerate(answer.closed):
        put(f"{prefix}-closed-{j}", f"{day.date.month}-{day.date.day} {listed(k.full_key for k in day.by)}")


def put_festivals(prefix: str, answer: FestivalAnswer) -> None:
    """A festival answer's counts, hash, every observance and every
    Ekadashi fast, as every runner prints them."""
    put(f"{prefix}-counts", f"{len(answer.observances)} {len(answer.unjudged)}")
    put(f"{prefix}-hash", answer.provenance.content_hash)
    for k, observance in enumerate(answer.observances):
        decided = observance.decided_by
        if decided.by == "GUARD":
            by = f"guard:{decided.index}"
        elif decided.by == "AFTER":
            by = f"after:{decided.rule}:{decided.days}"
        elif decided.by == "EKADASHI":
            by = f"ekadashi:{'pierced' if decided.pierced else 'pure'}:{decided.excess}"
        else:
            by = "otherwise"
        earlier, later = observance.extents
        put(
            f"{prefix}-{k}",
            " ".join(
                (
                    observance.rule,
                    observance.month.full_key,
                    str(observance.adhika).lower(),
                    f"{observance.day.month}-{observance.day.day}",
                    observance.case,
                    by,
                    observance.choice,
                    number(observance.tithi.from_jd),
                    number(earlier.held),
                    number(later.held),
                    observance.malamasa.clause if observance.malamasa is not None else "-",
                )
            ),
        )
    def parana(p: Optional[Parana]) -> str:
        if p is None:
            return "-"
        kept = p.kept
        tail = (
            "-"
            if kept is None
            else f"{number(kept.span.from_jd)} {number(kept.span.to_jd)} {kept.from_by} {kept.to_by}"
        )
        return f"{p.day.month}-{p.day.day} {p.tithi.full_key} {tail}"

    for k, fast in enumerate(answer.ekadashis):
        put(
            f"{prefix}-ekadashi-{k}",
            " ".join(
                (
                    fast.rule,
                    fast.tithi.full_key,
                    fast.month.full_key,
                    str(fast.adhika).lower(),
                    f"{fast.day.month}-{fast.day.day}",
                    fast.pierced_at or "-",
                    str(fast.pierced).lower(),
                    fast.excess,
                    fast.choice,
                    number(fast.tithis[1].from_jd),
                    parana(fast.parana),
                )
            ),
        )
    for k, kept in enumerate(answer.dated):
        put(
            f"{prefix}-dated-{k}",
            f"{kept.rule} {kept.day.month}-{kept.day.day} {kept.on.calendar.full_key} {kept.on.month}-{kept.on.day}",
        )
    # What published sets did, printed only where they did it, so an answer
    # asked without sets prints as it did.
    for k, observance in enumerate(answer.observances):
        if observance.published is not None:
            p = observance.published
            computed = "-" if p.computed is None else f"{p.computed.month}-{p.computed.day}"
            put(f"{prefix}-published-{k}", f"{observance.rule} {p.status} {p.set} {p.version} {computed}")
    for k, added in enumerate(answer.added):
        put(f"{prefix}-added-{k}", f"{added.key} {added.day.month}-{added.day.day} {added.published.set}")
    for k, unplaced in enumerate(answer.unplaced):
        put(
            f"{prefix}-unplaced-{k}",
            f"{unplaced.set} {unplaced.entry} {unplaced.rule} {unplaced.day.month}-{unplaced.day.day}",
        )
    for k, applied in enumerate(answer.applied):
        put(f"{prefix}-applied-{k}", f"{applied.id} {applied.version} {applied.hash}")

    # Each group's span, printed only where there are some.
    def on(day: CalendarDate) -> str:
        return f"{day.month}-{day.day}"

    for k, span in enumerate(answer.groups):
        put(f"{prefix}-group-{k}", f"{span.group} {span.main} {on(span.first)} {on(span.last)}")
        put(
            f"{prefix}-group-{k}-members",
            " ".join(f"{m.rule}:{'-' if m.day is None else on(m.day)}" for m in span.members),
        )
        put(
            f"{prefix}-group-{k}-days",
            " ".join(f"{on(d.day)}:{'-' if d.gap else '+'.join(d.members)}" for d in span.days),
        )


def put_ashta(prefix: str, matched: AshtaKoota) -> None:
    """An Ashta Koota as every runner prints it, under `prefix`."""
    put(f"{prefix}-matching", number(matched.total))
    for koota in matched.kootas:
        put(
            f"{prefix}-matching-{koota.reading.koota.full_key}",
            f"{number(koota.points)} {number(koota.max_points)} {reading_text(koota.reading)}",
        )


def put_porutham(prefix: str, ten: Porutham) -> None:
    """Ten considerations as every runner prints them, under `prefix`."""
    clauses = ten.exception
    put(
        f"{prefix}-porutham",
        f"{ten.agreeing} {ten.chief_agreeing} {int(clauses.one_lord)} "
        f"{int(clauses.lords_friendly)} {int(clauses.opposite)}",
    )
    for consideration in ten.considerations:
        put(
            f"{prefix}-porutham-{consideration.reading.koota.full_key}",
            f"{int(consideration.agrees)} {int(consideration.lifted)} {porutham_text(consideration.reading)}",
        )


def put_naming(ctx: Context) -> None:
    """A child named by the cakra, as every runner asks it: Makara's
    syllables, three names read under CASUAL and checked against Ardra's
    third pada, a Krittika birth's names, and a book loaded and suggested
    from, with one refusal."""

    def star(member: Any) -> str:
        return "NONE" if member is None else str(member.full_key)

    def rows(clauses: Any) -> str:
        return ",".join(f"{row.clause}:{int(row.holds)}:{row.source}" for row in clauses.rows)

    for i, one in enumerate(ctx.naming.syllables({"of": "RASHI", "rashi": "CAPRICORN"})):
        initials = ",".join(f"{initial.devanagari}:{initial.by}" for initial in one.initials)
        pada = "NONE" if one.pada is None else str(one.pada)
        put(
            f"naming-syllables-{i}",
            f"{one.cell} {star(one.nakshatra)} {pada} {one.rashi.full_key} {one.devanagari} {one.iast} {one.varga.key} {initials}",
        )
    for i, read in enumerate(ctx.naming.read(["राम", "Shiva", "ऐश्वर्य"], {"name": {"latin": "CASUAL"}})):
        if read.refused is not None:
            put(f"naming-read-{i}", f"refused {read.refused.field}")
            continue
        assert read.reading is not None
        put(f"naming-read-{i}", f"{int(read.reading.ambiguous)} {len(read.reading.readings)}")
        for j, reading in enumerate(read.reading.readings):
            s = reading.syllable
            put(
                f"naming-read-{i}-{j}",
                f"{reading.spelled} {s.cell} {star(s.nakshatra)} {s.quarter} {s.varga.key} {reading.rashi.full_key} "
                f"{reading.clauses.syllables} {reading.clauses.counted} {rows(reading.clauses)}",
            )
    for i, checked in enumerate(ctx.naming.check(["चूडामणि", "गणेश", "ऐश्वर्य"], {"nakshatra": "ARDRA", "pada": 3})):
        c = checked.check
        if c is None:
            assert checked.refused is not None
            put(f"naming-check-{i}", f"refused {checked.refused.field}")
        else:
            put(
                f"naming-check-{i}",
                f"{c.read.cell} {c.prescribed.cell} {int(c.same_star)} {int(c.same_pada)} {int(c.by_substitute)} {c.clauses.syllables}",
            )
    names = ctx.naming.of({"nakshatra": "KRITTIKA", "pada": 1})
    put("naming-of", f"{names.syllable.cell} {names.syllable.devanagari} {names.deity.full_key}")
    loaded = ctx.naming.load(
        {
            "names": [
                {"devanagari": "गणेश", "sex": "MALE"},
                {"devanagari": "गीता", "sex": "FEMALE"},
                {"devanagari": "गोपाल"},
                {"devanagari": "औषधि"},
            ]
        }
    )
    refused = ",".join(f"{one.index}:{one.error.field}" for one in loaded.refused)
    put("naming-load", f"{loaded.book} {loaded.names} {refused}")
    found = ctx.naming.suggest(loaded.book, {"nakshatra": "ARDRA", "pada": 3}, {}, {"finalA": "SILENT"})
    put("naming-suggest-prescribed", f"{found.prescribed.cell} {found.prescribed.devanagari}")
    for k, suggested in enumerate(found.names):
        put(
            f"naming-suggest-{k}",
            f"{suggested.index} {suggested.by} {int(suggested.same_pada)} {suggested.reading.spelled} {suggested.reading.clauses.syllables}",
        )
    try:
        ctx.naming.of({"nakshatra": "KRITTIKA", "pada": 5})
        put("naming-refusal", "none")
    except TeistroError as error:
        put("naming-refusal", f"{error.status.key} {error.field}")


def put_numerology(ctx: Context) -> None:
    """Two numerology requests, as every runner asks them: Balliett's own
    example under the sources' readings, and her John Wanamaker under every
    baseline reading."""

    def steps(reduction: Reduction) -> str:
        return "/".join(str(step) for step in reduction.steps)

    baseline: NumerologyRules = {
        "masters": "ELEVEN_TWENTY_TWO_THIRTY_THREE",
        "nameReduction": "WHOLE",
        "chaldeanCompound": "LETTER_TOTAL",
        "birthReduction": "DIGIT_SUM",
        "nonLatin": "SKIP",
    }
    asked: list[tuple[str, datetime.date, Optional[NumerologyRules]]] = [
        ("Henry Elder", datetime.date(1872, 1, 17), None),
        ("John Wanamaker", datetime.date(1838, 7, 11), baseline),
    ]
    for n, (name, born, rules) in enumerate(asked):
        read = ctx.numerology.profile(name, born, rules)
        for system, named in (("pythagorean", read.pythagorean_name), ("chaldean", read.chaldean_name)):
            compound = "NONE" if named.compound is None else str(named.compound)
            put(f"numerology-{n}-{system}", f"{named.total} {compound} {steps(named.reduction)}")
            for at, word in enumerate(named.words):
                letters = ",".join(f"{letter.letter}{letter.value}" for letter in word.letters)
                put(f"numerology-{n}-{system}-word-{at}", f"{word.text} {letters} {word.total} {steps(word.reduction)}")
        birth = read.pythagorean_birth
        summed = "NONE" if birth.sum is None else steps(birth.sum)
        apart = ",".join(str(part) for part in birth.apart) or "-"
        put(
            f"numerology-{n}-birth",
            f"{steps(birth.month)} {steps(birth.day)} {steps(birth.year)} {summed} {apart}",
        )
        put(f"numerology-{n}-chaldean-birth", f"{steps(read.chaldean_birth.birth)} {steps(read.chaldean_birth.year)}")
        own = read.baseline
        put(
            f"numerology-{n}-baseline",
            "NONE" if own is None else f"{steps(own.soul)} {steps(own.personality)} {steps(own.chaldean_destiny)}",
        )


def put_plan(ctx: Context, key: str, items: Sequence[PlanItem]) -> None:
    """One plan as the report prints it under `key`: its count, then each
    item as its key and what the locale engine says for it."""
    put(f"{key}-count", len(items))
    for n, item in enumerate(items):
        said = ctx.intl.render(item["key"], item["params"]).text
        put(f"{key}-{n}", f"{item['key']}: {said}")


def put_rashifal(geo: Context, place: Observer) -> None:
    """The rashifal batch every runner sends: a week read at sunrise with
    the baseline's weekly scores, and a day read at 06:00 reporting only
    Mars's and Saturn's events; both with each sign's plan."""
    week: RashifalRequest = {
        "first": date(Calendar.GREGORIAN, 2024, 6, 17),
        "last": date(Calendar.GREGORIAN, 2024, 6, 23),
        "place": place,
        "utcOffsetSeconds": 20700,
    }
    one_day: RashifalRequest = {
        "first": date(Calendar.GREGORIAN, 2024, 6, 17),
        "place": place,
        "utcOffsetSeconds": 20700,
        "snapshot": {"at": "CLOCK", "hour": 6, "minute": 0},
        "events": [Graha.MARS, Graha.SATURN],
    }

    def ymd(day: CalendarDate) -> str:
        return f"{day.year}-{day.month}-{day.day}"

    sealed = geo.chart.rashifal_many([week, one_day], "WEEKLY", plans=True)
    put("rashifal-hash", sealed.provenance.input_hash)
    for n, answer in enumerate(sealed.value):
        period = answer.period
        put(
            f"rashifal-{n}-period",
            f"{ymd(period.first)} {ymd(period.last)} {ymd(period.reference)} {number(period.instant)}",
        )
        limbs = period.panchanga
        put(f"rashifal-{n}-panchanga", f"{limbs.tithi.full_key} {limbs.yoga.full_key} {limbs.muhurta_yogas}")
        for g, (transit, backwards) in enumerate(zip(period.transits, period.retrograde)):
            put(f"rashifal-{n}-transit-{g}", f"{transit.sign.full_key} {number(transit.degrees)} {int(backwards)}")
        for r, reading in enumerate(period.readings):
            saturn = reading.saturn
            verdicts = ",".join(g.verdict.key for g in reading.gochar.grahas)
            put(
                f"rashifal-{n}-{r}",
                f"{reading.rashi.full_key} {saturn.house} {saturn.sade_sati or '-'} {int(saturn.spell)} {verdicts} {len(reading.events)}",
            )
            for k, event in enumerate(reading.events):
                hit = event.hit
                put(
                    f"rashifal-{n}-{r}-event-{k}",
                    f"{number(hit.instant)} {hit.graha.full_key} {hit.event.kind.key} {event.sign.full_key} {event.house} {int(event.good_house)}",
                )
            if answer.baseline is not None:
                score = answer.baseline[r]
                named = ",".join(f"{k.graha.full_key}:{k.house}:{k.verdict.key}" for k in score.key_influences)
                lucky = score.lucky
                put(
                    f"rashifal-{n}-{r}-baseline",
                    f"{score.overall} {','.join(str(value) for _, value in score.areas)} {named or 'none'} {lucky.colour.key} {lucky.number} {lucky.day.full_key} {lucky.direction.full_key} {score.band.full_key}",
                )
            if answer.plans is not None:
                put_plan(geo, f"rashifal-{n}-{r}-plan", answer.plans[r])


def put_pakshi(geo: Context) -> None:
    """The Pancha Pakshi requests every runner sends, at Madras: a native by
    birth star in the dark half under Pulippani's lengths and relations
    over two days, and a bird named outright under the defaults for one."""
    madras = Observer(latitude_deg=Latitude(13.0827), longitude_deg=Longitude(80.2707), altitude_m=Altitude(6))
    asked: list[dict[str, Any]] = [
        {
            "from_date": date(Calendar.GREGORIAN, 1984, 10, 30),
            "to_date": date(Calendar.GREGORIAN, 1984, 10, 31),
            "native": {"nakshatra": "nakshatra.UTTARA_ASHADHA", "paksha": "paksha.KRISHNA", "rule": "BY_PAKSHA"},
            "rules": {"subs": "PULIPPANI", "relations": "PULIPPANI"},
        },
        {"from_date": date(Calendar.GREGORIAN, 1991, 5, 21), "native": {"bird": "OWL"}},
    ]
    for r, request in enumerate(asked):
        days = geo.almanac.pakshi(place=madras, utc_offset_seconds=19800, **request)
        put(f"pakshi-{r}-hash", days.provenance.input_hash)
        for n, one in enumerate(days.value):
            key = f"pakshi-{r}-{n}"
            civil = f"{one.date.year}-{one.date.month}-{one.date.day}"
            read = one.reading
            if read is None:
                put(key, f"{civil} none")
                continue
            day = read.day
            put(
                key,
                f"{civil} {day.vara.full_key} {day.paksha.full_key} {number(day.sunrise)} {number(day.sunset)} "
                f"{number(day.next_sunrise)} {read.bird} {read.death_bird} {str(read.dead_today).lower()} {','.join(read.eaters)}",
            )
            for k, yama in enumerate(read.yamas):
                subs = ",".join(
                    f"{s.activity}:{s.owner}:{s.share}:{s.owner_is}:{number(s.span.to)}" for s in yama.subs
                )
                put(
                    f"{key}-yama-{k}",
                    f"{yama.half} {yama.yama} {number(yama.span.from_)} {number(yama.span.to)} {yama.activity} {yama.quality} {subs}",
                )


def put_research(geo: Context) -> None:
    """The studies every runner sends (`03-design/research.md`): eight
    births at Kathmandu a few years apart, the shipped yogas as the
    predicates, compared by alternate labels, read against their own
    recombined population, each delivered by the Vimshottari at an event
    of its life under the age shuffle, and compared again inside two strata
    of four."""
    kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(0))
    births = [ResearchBirth(instant=2447000.25 + 977.3 * i, place=kathmandu, utc_offset_seconds=20700) for i in range(8)]
    rules: RuleRequest = {"shipped": ["YOGAS"]}
    groups = [i % 2 for i in range(8)]

    def optional(value: float | None) -> str:
        return "none" if value is None else number(value)

    def row(r: ResearchCountRow | ResearchRow) -> str:
        counts = ",".join(f"{c.present}:{c.absent}:{c.unreadable}:{c.unstable}" for c in r.counts)
        if isinstance(r, ResearchCountRow):
            return f"{r.predicate} {counts}"
        pooled = None if r.effect is None else r.effect.pooled
        return (
            f"{r.predicate} {counts} {optional(r.observed)} {r.p.exceed} {number(r.p.value)} {number(r.adjusted.max_t)} "
            f"{number(r.adjusted.holm)} {number(r.adjusted.bh)} {optional(r.exact)} "
            f"{optional(None if r.effect is None else r.effect.risk_difference.estimate)} "
            f"{optional(None if r.expected is None else r.expected.expected)} "
            f"{optional(None if pooled is None or pooled.risk_ratio is None else pooled.risk_ratio.estimate)} "
            f"{optional(None if pooled is None or pooled.odds_ratio is None else pooled.odds_ratio.estimate)} "
            f"{optional(None if pooled is None else pooled.homogeneity_p)}"
        )

    def put_study(name: str, answer: ResearchCounts | ResearchTested) -> None:
        put(f"research-{name}-hash", answer.provenance.input_hash)
        if isinstance(answer, ResearchTested):
            put(
                f"research-{name}-test",
                f"{answer.permutations} {number(answer.resolution)} {lower(answer.enumerated)} {answer.shuffle}",
            )
        rows: Sequence[ResearchCountRow | ResearchRow] = answer.rows
        for k, one in enumerate(rows):
            put(f"research-{name}-row-{k}", row(one))

    put_study("counts", geo.research.counts(births=births, rules=rules, holds="FORMED", design={"groups": groups}))
    put_study(
        "compare",
        geo.research.compare(
            births=births,
            rules=rules,
            design={"groups": groups},
            test={"seed": 5, "permutations": 199, "contrast": {"kind": "CASE_VS_REST", "case": 1}, "alpha": 0.05},
        ),
    )
    put_study("expected", geo.research.expected(births=births, rules=rules, control={"seed": 4, "replicates": 3}))
    put_study(
        "timed",
        geo.research.timed(
            subjects=[ResearchSubject(birth=b, event=b.instant + 9000.5 + 211 * i) for i, b in enumerate(births)],
            rules=rules,
            dasha="dasha_system.VIMSHOTTARI",
            shuffle="AGES_AT_EVENT",
            test={"seed": 3, "permutations": 49},
        ),
    )
    put_study(
        "matched",
        geo.research.timed(
            subjects=[ResearchSubject(birth=b, event=b.instant + 9000.5 + 211 * i) for i, b in enumerate(births)],
            rules=rules,
            dasha="dasha_system.VIMSHOTTARI",
            shuffle="SELF_MATCHED",
            referents={"windowDays": 365.25, "stepDays": 30},
            test={"seed": 7, "permutations": 99},
        ),
    )
    put_study(
        "strata",
        geo.research.compare(
            births=births,
            rules=rules,
            design={"groups": groups, "strata": [i // 4 for i in range(8)]},
            test={"seed": 6, "permutations": 199, "contrast": {"kind": "CASE_VS_REST", "case": 1}},
        ),
    )


def civil(day: CalendarDate) -> str:
    """A day as the rites print it."""
    return f"{day.year}-{day.month}-{day.day}"


def put_rites(geo: Context) -> None:
    """The almanac's rites and the Tibetan year, as every runner asks them:
    a sankalpa, a period of impurity and the first year after a death at
    Kathmandu, the reasons a published day differs at Pokhara with
    Kathmandu beside it, and a signed pack under the vector the bindings'
    tests pin (`crates/sdk/tests/signed_pack.rs`). Each answer's content
    hash proves the same request reached the same answer, and a line of its
    fields proves this binding read it."""
    kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
    # The rites' own altitude, as the requests every runner sends spell it.
    mourners = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1337))
    died = 2461051.677083

    digest = geo.almanac.digest(
        first=date(Calendar.GREGORIAN, 2025, 10, 1),
        place=kathmandu,
        utc_offset_seconds=20700,
        days=7,
        festivals={"rules": "NEPAL"},
    )
    put("rites-digest-seal", decode_digest(digest).seal)
    sankalpa = geo.almanac.sankalpa(at=2461055.59375, place=kathmandu, utc_offset_seconds=20700, ayana="TROPICAL")
    put("rites-sankalpa-hash", sankalpa.provenance.content_hash)
    # The same request by name: its brief keeps the answer key. A mask is
    # each binding's own test, since the wasm module carries no schema to
    # check one against.
    asked: SankalpaRequest = {
        "at": 2461055.59375,
        "latitudeDeg": 27.7172,
        "longitudeDeg": 85.324,
        "altitudeM": 1400,
        "utcOffsetSeconds": 20700,
        "ayana": "TROPICAL",
    }
    put("rites-record-brief-key", geo.record("almanac.sankalpa", asked, detail=Detail.BRIEF)["provenance"]["answer_key"])
    said = sankalpa.value
    put(
        "rites-sankalpa",
        f"{civil(said.date)} {said.vara.full_key} {said.paksha.full_key} {said.tithi.full_key} {said.nakshatra.full_key}",
    )
    # The same rite asked on Kathmandu's zone in 1985 and in 2026: each
    # instant read at the offset the zone had then.
    zoned_offsets = []
    for at in (2446217.770833, 2461055.59375):
        clock = geo.almanac.sankalpa(at=at, place=kathmandu, zone=iana_zone("Asia/Kathmandu")).provenance.time.clock
        assert clock is not None
        zoned_offsets.append(str(clock.offset))
    put("requests-in-zone", " ".join(zoned_offsets))

    asked_ashauch: AshauchRequest = {
        "key": "grandfather",
        "relation": "SAPINDA",
        "event": {"event": "DEATH", "at": died},
    }
    ashauch = geo.almanac.ashauch(place=mourners, utc_offset_seconds=20700, request=asked_ashauch)
    put("rites-ashauch-hash", ashauch.provenance.content_hash)
    period = ashauch.value
    days = "none" if period.days is None else str(period.days)
    put("rites-ashauch", f"{number(period.start)} {number(period.end)} {days}")

    asked_year: FirstYearRequest = {
        "key": "grandfather",
        "at": died,
        "firstAbdika": "ELEVENTH_DAY",
        "firstYearAdhika": "NIJA",
    }
    year = geo.almanac.first_year(place=mourners, utc_offset_seconds=20700, request=asked_year)
    put("rites-first-year-hash", year.provenance.content_hash)
    schedule = year.value
    put(
        "rites-first-year",
        f"{civil(schedule.day_one)} {civil(schedule.eleventh_day)} {civil(schedule.sapindana)} {len(schedule.rites)}",
    )

    # One SET of Navaratra's start, asked at Pokhara with Kathmandu as the
    # place the publisher may have reckoned at; no second sky.
    navaratra: PublishedSet = {
        "format": "teistro.published/1",
        "publisher": "a patro printed in Nepal",
        "id": "np-2083",
        "version": 3,
        "entries": [
            {
                "action": "SET",
                "rule": "NAVARATRA_ARAMBHA",
                "day": {"calendar": "GREGORIAN", "year": 2026, "month": 10, "day": 11},
                "source": "p. 41",
            }
        ],
    }
    pokhara = Observer(latitude_deg=Latitude(28.2096), longitude_deg=Longitude(83.9856), altitude_m=Altitude(827))
    reasons = geo.almanac.published_reasons(
        from_date=date(Calendar.GREGORIAN, 2026, 10, 10),
        to_date=date(Calendar.GREGORIAN, 2026, 10, 12),
        place=pokhara,
        utc_offset_seconds=20700,
        festivals={"rules": "NEPAL", "published": [navaratra]},
        places=[ReckonedPlace(name="Kathmandu", place=kathmandu, utc_offset_seconds=20700)],
    )
    put("rites-published-reasons-hash", reasons.provenance.content_hash)
    put("rites-published-reasons", len(reasons.reasons))

    pack = (
        b'{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2083","version":3,'
        b'"entries":[{"action":"SET","rule":"GHATASTHAPANA","day":{"calendar":"GREGORIAN","year":2026,'
        b'"month":10,"day":11},"source":"p. 41"}]}'
    )
    signature = bytes.fromhex(
        "cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e213"
        "32fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e"
    )
    key = bytes.fromhex("ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c")
    signed = geo.almanac.published_from_signed(pack, signature, key, at_least=3)
    put(
        "rites-published-signed",
        f"{signed['id']} {signed['version']} {len(signed['entries'])} {signed['publisher']}",
    )

    tibetan = geo.calendar.tibetan_year(2026)
    put(
        "calendar-tibetan-year",
        f"{tibetan.year} {tibetan.rabjung} {tibetan.year_in_rabjung} {tibetan.samvatsara.full_key} "
        f"{tibetan.element.full_key} {tibetan.gender.full_key} {tibetan.animal.full_key}",
    )


def put_naam(ctx: Context) -> None:
    """Two pairs of names, as every runner asks them: a Devanagari pair
    whose groom's syllable is Abhijit's, placed in Shravana, and an IAST
    pair."""
    pairs: list[tuple[str, str, NaamRules]] = [
        ("प्रिया", "ज़ोया", {"name": {"abhijit": "SHRAVANA"}, "koota": {"nadiDosha": "MIDDLE_ONLY"}}),
        ("kṛṣṇā", "śyāma", {"name": {"latin": "IAST"}, "porutham": {"deerghaBeyond": "SEVENTH"}}),
    ]
    for n, (bride, groom, rules) in enumerate(pairs):
        read = ctx.matching.naam(bride, groom, rules)
        for who, name in (("bride", read.bride), ("groom", read.groom)):
            star = "NONE" if name.nakshatra is None else name.nakshatra.full_key
            put(f"naam-{n}-{who}", f"{name.cell} {star} {name.quarter} {name.varga.key}")
        varga = read.varga
        put(f"naam-{n}-varga", f"{varga.bride.key} {varga.groom.key} {varga.relation.key}")
        put_ashta(f"naam-{n}", read.ashta)
        put_porutham(f"naam-{n}", read.porutham)


def put_day(prefix: str, day: LocalDay) -> None:
    """A local day's every field, under the same keys for a chart's day and
    an almanac's, because the two layers hand back one record."""
    put(f"{prefix}-vara", day.vara.full_key)
    put(f"{prefix}-sunrise", day.sunrise)
    put(f"{prefix}-sunset", day.sunset)
    put(f"{prefix}-next-sunrise", day.next_sunrise)
    put(f"{prefix}-date", f"{day.date.year}-{day.date.month}-{day.date.day}")
    put(f"{prefix}-calendar", day.date.calendar.full_key)
    put(f"{prefix}-era", "none" if day.date.era is None else day.date.era.full_key)
    put(f"{prefix}-era-year", day.date.era_year)
    put(f"{prefix}-resolution", day.date.resolution.key)
    put(
        f"{prefix}-polar",
        "none" if day.polar is None else f"{day.polar.kind.key}/{day.polar.policy.key}",
    )
    if day.air is not None and day.convention is not None:
        convention = (
            f"{day.convention.key} {number(day.air.pressure_hpa)} hPa"
            f" {number(day.air.temperature_c)} C"
        )
    elif day.convention is not None:
        convention = day.convention.key
    else:
        convention = f"custom {number(day.custom_altitude_deg or 0.0)}"
    put(f"{prefix}-convention", convention)


def main() -> None:
    teistro = Teistro.open()

    # ── The library itself ────────────────────────────────────────────
    put("abi", teistro.abi)
    put("sdk", teistro.version)
    put("catalogue-version", teistro.catalogue)
    put("default-profile", teistro.default_profile_id)
    put("build-sdk", teistro.build.sdk)
    put("build-abi", teistro.build.abi)
    put("build-catalogue", teistro.build.catalogue)
    put("build-commit", teistro.build.commit)
    put("build-dirty", teistro.build.dirty)
    put("build-target", teistro.build.target)

    # ── A context ─────────────────────────────────────────────────────
    ctx = teistro.context(
        profile="nepali-drik", locale="ne-Deva-NP", test_provider=True
    )
    put("profile", ctx.profile)
    put("locale", ctx.intl.locale)
    put("settings-hash", ctx.settings_hash)
    put("settings-fnv", fnv(ctx.settings_json))
    put_naam(ctx)
    put_naming(ctx)
    put_numerology(ctx)

    # ── The calendars ─────────────────────────────────────────────────
    day = date(Calendar.GREGORIAN, 2015, 4, 14)
    bs = ctx.calendar.convert(day, Calendar.BIKRAM_SAMBAT)
    put("bs-year", bs.year)
    put("bs-month", bs.month)
    put("bs-day", bs.day)
    put("bs-era", None if bs.era is None else bs.era.full_key)
    put("bs-era-year", bs.era_year)
    put("bs-resolution", bs.resolution.key)
    fixed = ctx.calendar.fixed_of(day)
    put("fixed", fixed)
    put("weekday", ctx.calendar.weekday_of(day))
    put("month-length", ctx.calendar.month_length(Calendar.GREGORIAN, 2024, 2))
    put("is-leap", ctx.calendar.is_leap(Calendar.GREGORIAN, 2024))
    jestha = date(Calendar.BIKRAM_SAMBAT, 2050, 2, 32)
    added = ctx.calendar.add(jestha, years=32)
    put("bs-add", f"{added.year}-{added.month}-{added.day}")
    age = ctx.calendar.between(jestha, added)
    put("bs-between", f"{age.years} {age.months} {age.days}")
    # The Kirat Yele Sambat (SR-96): Magh 1, 2082 BS opened 5086 and the
    # day before closed 5085.
    def yele(year: int, month: int, day: int) -> CalendarDate:
        bs = ctx.calendar.convert(date(Calendar.GREGORIAN, year, month, day), Calendar.BIKRAM_SAMBAT)
        return ctx.calendar.in_era(bs, Era.KIRAT_YELE)

    magh = yele(2026, 1, 15)
    put("bs-kirat-yele", f"{None if magh.era is None else magh.era.full_key} {magh.era_year} {yele(2026, 1, 14).era_year}")
    pack = ctx.almanac.festival_pack("INDIA_CENTRAL")
    put("india-pack", f"{len(pack['rules'])} {pack['rules'][0]['key']}")
    put("jd-of-fixed", teistro.julian_day_of_fixed(fixed))
    back, fraction = teistro.fixed_of_julian_day(2457126.75)
    put("fixed-of-jd", back)
    put("fraction-of-jd", fraction)

    # ── Time ──────────────────────────────────────────────────────────
    civil = at(date(Calendar.GREGORIAN, 1986, 1, 1), hour=0, minute=20)
    zone = iana_zone("Asia/Kathmandu")
    resolved = ctx.time.resolve(civil, zone)
    put("resolve-jd", resolved.instant_jd_utc)
    put("resolve-offset", resolved.offset_seconds)
    put("resolve-era", resolved.era.key)
    put("resolve-source", resolved.source.key)
    put("resolve-time-known", resolved.time_known)
    put("resolve-tzdb", resolved.tzdb_version)
    put("resolve-warnings", len(resolved.warnings))
    civil_back, resolution = ctx.time.civil_of(
        resolved.instant_jd_utc, zone, Calendar.GREGORIAN
    )
    put("civil-year", civil_back.date.year)
    put("civil-minute", civil_back.time.minute)
    put("civil-offset", resolution.offset_seconds)
    tt = ctx.time.convert(2451544.5, Scale.UTC, Scale.TT)
    put("tt-jd", tt.jd)
    put("tt-delta-t", tt.delta_t_seconds)
    put("tt-delta-t-source", tt.delta_t_source.key)
    put("tt-delta-t-model", tt.delta_t_model)
    delta = ctx.time.delta_t(2451544.5)
    put("delta-t-seconds", delta.seconds)
    put("delta-t-source", delta.source.key)

    # ── Keys ──────────────────────────────────────────────────────────
    identifier = ctx.keys.id("graha.SUN")
    put("key-id", identifier)
    put("key-name", ctx.keys.name(identifier))
    try:
        ctx.keys.id("graha.SUNN")
        put("refusal", "none")
    except TeistroError as error:
        put("refusal-status", error.status.key)
        put("refusal-detail", error.detail)
        put("refusal-hint-names-sun", "SUN" in error.hint)

    # ── The locale engine ─────────────────────────────────────────────
    rendered = ctx.intl.render(
        "sdk.reason.grahaInBhava",
        {"graha": {"$entity": "graha.JUPITER"}, "bhava": 7},
    )
    put("render-fnv", fnv(rendered.text))
    put("render-length", len(rendered.text))
    put("render-resolved-from", rendered.resolved_from)
    put("render-fallback", bool(rendered.is_fallback))
    # A rendered message's parts, which is what a rich renderer walks.
    # `sdk.reason.lordship` is one of the two shipped messages carrying
    # `{#b}`; the plain one beside it holds every binding to the rule that
    # no markup means the one text part, made rather than carried.

    def part_shape(parts: "list[MessagePart]") -> str:
        return "|".join(
            f"text:{part.value}"
            if part.is_text
            else f"{part.kind}:{part.name}("
            + ",".join(f"{name}={value}" for name, value in sorted(part.options.items()))
            + ")"
            for part in parts
        )

    rich = ctx.intl.render(
        "sdk.reason.lordship",
        {"graha": {"$entity": "graha.JUPITER"}, "bhava": 5},
    )
    put("render-rich-parts", part_shape(message_parts(rich)))
    put("render-plain-parts", part_shape(message_parts(rendered)))
    put("has-message", ctx.intl.has("sdk.reason.grahaInBhava"))
    put("has-missing-message", ctx.intl.has("sdk.nope.missing"))
    put("transliterated", ctx.intl.transliterate("सूर्य बृहस्पति"))
    sun = ctx.intl.entity("graha.SUN")
    put("entity-sun-name", sun.name)
    put("entity-sun-iast", sun.iast)
    put("entity-sun-glyph", sun.glyph)
    put("entity-sun-gender", None if sun.gender is None else sun.gender.value)
    put(
        "message-graha-in-bhava",
        ctx.intl.messages.sdk.reason.graha_in_bhava(graha=intl.GrahaKey.JUPITER, bhava=7),
    )
    put(
        "message-bs-date",
        ctx.intl.messages.sdk.calendar.bikram_sambat.date.long(
            day=1, month_name="बैशाख", year=2072
        ),
    )

    # ── Positions ─────────────────────────────────────────────────────
    frame = teistro.canonical_frame
    put("frame-centre", frame.centre.key)
    put("frame-coordinates", frame.coordinates.key)
    put("frame-bits", teistro.pack_frame(frame))
    put(
        "frame-round-trip",
        teistro.unpack_frame(teistro.pack_frame(frame)).centre == frame.centre,
    )
    sky = ctx.positions(
        instants=[2451545.0, 2451546.0],
        bodies=[Body.SUN, Body.MOON, Body.MARS],
    )
    put("cells", sky.cell_count)
    put("positions-scale", sky.time_scale.key)
    put("positions-bodies", ",".join(body.key for body in sky.body_keys))
    for index in range(sky.cell_count):
        cell = sky.at(index // sky.body_count, index % sky.body_count)
        put(f"cell-{index}-lon", cell.longitude)
        put(f"cell-{index}-lat", cell.latitude)
        put(f"cell-{index}-dist", cell.distance)
        put(f"cell-{index}-lon-speed", cell.longitude_speed)
        put(f"cell-{index}-status", cell.status)
    put(
        "steps",
        ",".join(f"{step.name}:{step.implementation}" for step in sky.steps_applied),
    )
    put("provenance-fnv", fnv(sky.provenance_json))
    put("provenance-profile", sky.provenance.profile)
    put("provenance-settings-hash", sky.provenance.settings_hash)
    put("provenance-provider-frame", sky.provenance.provider.frame)

    # ── The chart the topocentric profile founds ──────────────────────
    # The scenario above runs under `nepali-drik`, whose frame is
    # **topocentric** — inherited from the baseline engine, and what
    # every recorded chart in the corpus is. Until the completion's
    # centre step this could not found a chart at all, and the refusal
    # was what the three bindings compared. Now the chart itself is,
    # which is the stronger comparison: the step runs per body, per
    # instant, inside the library, so three bindings agreeing on its
    # output is three bindings agreeing on the whole of it.
    place = Observer(
        latitude_deg=Latitude(27.7172),
        longitude_deg=Longitude(85.324),
        altitude_m=Altitude(1400),
    )
    placed = ctx.chart.found(instant=2451545, place=place, utc_offset_seconds=20700)
    put("chart-under-topocentric", "founded")
    put("topocentric-steps", ",".join(placed.batch.steps_applied))
    put("topocentric-lagna", placed.lagna_deg)
    for j, graha in enumerate(placed.grahas):
        put(f"topocentric-graha-{j}", graha.graha.full_key)
        put(f"topocentric-graha-{j}-lon", graha.longitude_deg)
        put(f"topocentric-graha-{j}-lat", graha.latitude_deg)
        put(f"topocentric-graha-{j}-speed", graha.speed_deg_per_day)

    # ── A chart founded on a classical astronomy ──────────────────────
    # The Surya Siddhanta by name: the text's zodiac, places, Lagna and
    # day (docs/03-design/classical-chart.md), which every binding reaches
    # through the selector and must read back alike, deviation and all.
    with teistro.context(
        profile="surya-siddhanta",
        ephemeris=Ephemeris.SURYA_SIDDHANTA,
    ) as classical:
        text = classical.chart.found(instant=2447995.4895833335, place=place, utc_offset_seconds=20700)
        put("classical-steps", ",".join(text.batch.steps_applied))
        put("classical-lagna", text.lagna_deg)
        put("classical-sunrise", text.day.sunrise)
        deviation = text.provenance.deviation
        assert deviation is not None
        put("classical-deviation", f"{deviation.model}: {deviation.detail}")
        for j, graha in enumerate(text.grahas):
            put(f"classical-graha-{j}-lon", graha.longitude_deg)

    # ── A chart and an almanac, under a geocentric profile ────────────
    # Everything after this runs on the SDK's own default profile, which
    # is geocentric, so that the two centres are both exercised.

    # A layout of the consumer's own, registered on the context the charts
    # are drawn under: the South Indian row renamed, as every runner
    # registers it (`03-design/chart-geometry.md` §7f).
    with teistro.context(test_provider=True) as shipped:
        kerala: LayoutRow = {**shipped.chart.layout("SOUTH_INDIAN"), "key": "ACME_KERALA"}
    # A dasha system of the consumer's own, the same definition every runner
    # registers (`03-design/dasha-kernels.md`).
    parity_dasha: DashaDefinition = json.loads('{"kernel":"UDU","key":"ACME_PARITY","sources":["the parity scenario"],"lords":[{"graha":"SUN","years":5},{"graha":"MOON","years":10},{"graha":"MARS","years":7},{"graha":"MERCURY","years":12}],"reference":"MULA","count":"TO_REFERENCE","span":2,"offset":1,"repeats":true,"year_length":"SAVANA_360","depth":2}')
    with teistro.context(
        profile="parashari-classical",
        locale="ne-Deva-NP",
        test_provider=True,
        layouts=[kerala],
        dasha_systems=[parity_dasha],
    ) as geo:
        put("geo-profile", geo.profile)
        put("geo-settings-hash", geo.settings_hash)

        # ── Charts ────────────────────────────────────────────────────
        # Two instants, so a per-chart section that ran charts-outermost
        # the wrong way round shows up as the second chart's values in
        # the first's place rather than as nothing at all.
        # Two divisional charts asked for, and two rather than one
        # because the layout is charts outermost then charts asked for:
        # only two of each can catch a transposed stride.
        charts = geo.chart.found_many(
            instants=[2460482.5, 2460600.25],
            place=place,
            utc_offset_seconds=20700,
            vargas=[Varga.D9, Varga.D10],
            dashas=[
                DashaSystem.VIMSHOTTARI,
                DashaSystem.CHARA,
                DashaSystem.KALACHAKRA,
                DashaSystem.RELEASING_FORTUNE,
                DashaSystem.PROFECTION,
                DashaSystem.FIRDARIA,
                DashaSystem.DECENNIALS,
                "dasha_system.ACME_PARITY",
            ],
            drawings=[
                (ChartLayout.NORTH_INDIAN, Varga.D1),
                (ChartLayout.SOUTH_INDIAN, Varga.D9),
                (ChartLayout.WESTERN_WHEEL, Varga.D1),
                ("chart_layout.ACME_KERALA", Varga.D9),
            ],
            theme="DARK",
            rules={
                "shipped": ["NABHASAS"],
                "longevity": True,
                "ayurdaya": {"enemy_exempt": "mars", "enmity": "compound", "rising": "every"},
            },
            # Every composer, so the four agree on what every chart *says*
            # and not only on what it computes
            # (`03-design/plans-at-the-boundary.md`).
            interpret={
                "placements": True,
                "readings": True,
                "strength": True,
                "houses": True,
                "positions": True,
                "aspects": True,
                "conditions": True,
                "karakas": True,
            },
            aspects=True,
            points=True,
            houses=True,
            ashtakavarga=True,
            vimshopaka=True,
            vaiseshikamsa=True,
            dasha_phala=True,
            jaimini=True,
            avakahada=True,
            moment=True,
            outer_planets=True,
            gochar={"instants": [2460676.5, 2460736.5], "ashtakavarga": True},
            hits={
                "from": 2460676.5,
                "to": 2460736.5,
                "grahas": ["SUN", "MERCURY", "SATURN"],
                "aspects": [0, 90, 180],
                "orbDeg": 2,
            },
            sade_sati={"from": 2460676.5, "to": 2464329.0, "reckoning": "DEGREE", "spells": [4, 7, 8]},
            kp={"number": 74, "anyAyanamsha": True},
            fortitudes={
                "dignities": {
                    "sectRule": "DAYLIGHT",
                    "rules": {"terms": "EGYPTIAN", "triplicities": "PTOLEMY"},
                    "scores": {"peregrine": 0},
                },
                "rules": {
                    "beamsDeg": 15,
                    "combustionInSign": False,
                    "partile": {"WITHIN": {"orbDeg": 1}},
                    "siege": {"WITHIN": {"spanDeg": 30}},
                },
                "scores": {"regulus": 5},
                "almuten": {"fortune": "REVERSED_BY_NIGHT"},
            },
            lots={"fortune": "REVERSED_WHILE_MOON_UP"},
            considerations={"moonLateFromDeg": 25},
            perfection={"house": 7, "rules": {"horizonDays": 120}},
            prashna={"question": {"house": 7, "number": 14, "tense": "FUTURE"}, "rules": {"score": "BASELINE", "graded": "TAJIKA"}},
            remedies={"at": 2460676.5, "rules": {"shanti": {"rik": "YAJNAVALKYA"}}},
            # Two instants, the verses' own motion, a name and every cell the
            # front passes.
            sarvatobhadra={
                "instants": [2460676.5, 2460776.5],
                "motion": "SUN",
                "name": {"letter": "र", "vowel": "A"},
                "rules": {"front": "EVERY_CELL"},
            },
            # Three years under the practice's rule.
            tithi_pravesha={"through": 3},
            # The second year's third month, a row a day.
            masa_pravesha={"year": 2, "place": "birth"},
            dossier={
                "sections": ["CHART", "NOW", "GRAHAS", "VARGAS", "DASHAS", "RULES", "GOCHAR"],
                "at": 2460676.5,
                "dashaDepth": 2,
                "utcOffsetSeconds": 20700,
            },
            # A varshphal list with the book's structure and none of its
            # numbers: year y sends natal house h to h + y - 1, round the twelve.
            lalkitab={
                "cycle": {"planet": "graha.VENUS", "year": 17},
                "year": 43,
                "varshphal": {"rows": [[(h + y) % 12 + 1 for h in range(12)] for y in range(120)]},
            },
            rectification=RECTIFICATION,
            # Leo's nine under his orbs, a stellium of three.
            western_configurations={},
            western_aspects={
                "aspects": ["CONJUNCTION", "SEXTILE", "SQUARE", "TRINE", "QUINCUNX", "OPPOSITION"],
                "orbs": {
                    "model": "MOIETIES",
                    "orbs": [
                        {"graha": graha, "orbDeg": orb}
                        for graha, orb in (
                            ("SUN", 17),
                            ("MOON", 12.5),
                            ("MERCURY", 7),
                            ("VENUS", 8),
                            ("MARS", 7.5),
                            ("JUPITER", 12),
                            ("SATURN", 10),
                            ("URANUS", 5),
                            ("NEPTUNE", 5),
                            ("PLUTO", 5),
                        )
                    ],
                },
            },
            parallels={"orbDeg": 1.5},
            antiscia={"cusps": {}},
            midpoints={"orbDeg": 1.5},
            western_houses={},
            harmonic={"number": 5},
            matching={
                "partner": {
                    "instant": 2451545.25,
                    "observer": Observer(latitude_deg=Latitude(-33.87), longitude_deg=Longitude(151.21), altitude_m=Altitude(0)),
                    "utc_offset_seconds": 36000,
                },
                "partnerRole": "BRIDE",
                "rules": {"bhakootLift": "GARGA"},
                "porutham": {"lordsFriendship": "ONE_WAY"},
                "kuja": {"houses": "WITH_SECOND", "from": "LAGNA_MOON_VENUS"},
            },
            synastry={
                "partner": {
                    "instant": 2451545.25,
                    "observer": Observer(latitude_deg=Latitude(-33.87), longitude_deg=Longitude(151.21), altitude_m=Altitude(0)),
                    "utc_offset_seconds": 36000,
                },
                "aspects": ["CONJUNCTION", "SQUARE", "TRINE", "OPPOSITION"],
                "zodiac": "CHARTS",
                "parallels": {"orbDeg": 1.5},
                "antiscia": {"orbs": {"model": "LEO"}},
                "midpoints": {"orbDeg": 1.5},
                "composite": True,
                "davison": True,
            },
            progressions={
                "at": 2470000.5,
                "year": "NOON_SIDEREAL_TIME",
                "angles": "SOLAR_ARC_LONGITUDE",
                "direction": "NAIBOD",
                "contacts": {
                    "from": 2462000.5,
                    "to": 2465652.5,
                    "grahas": ["MOON", "SUN"],
                    "points": ["LAGNA", "MIDHEAVEN", "MARS", "VENUS"],
                    "aspects": [0, 45, 90, 135, 180],
                    "parallels": {"orbDeg": 1.5},
                    "mutual": True,
                },
            },
            shadbala=True,
            bhava_bala=True,
            state=True,
        )
        put("chart-varga-count", charts.decoded.varga_count)
        put("chart-drishti-table", charts.decoded.drishti_table)
        put("chart-count", len(charts))
        put("chart-kind", charts.kind.full_key)
        put("chart-place-lat", charts.place.latitude_deg)
        put("chart-place-lon", charts.place.longitude_deg)
        put("chart-model-fnv", fnv(charts.model))
        put("chart-steps", ",".join(charts.steps_applied))
        put("chart-provenance-fnv", fnv(charts.provenance_json))
        put("chart-provenance-profile", charts.provenance.profile)
        put("chart-graha-count", charts.decoded.graha_count)

        for chart in charts:
            i = chart.index
            put(f"chart-{i}-content-hash", chart.provenance.content_hash)
            put(f"chart-{i}-instant", chart.instant)
            put(f"chart-{i}-lagna", chart.lagna_deg)
            put(f"chart-{i}-day-lagna", chart.day_lagna_deg)
            put(f"chart-{i}-ayanamsha", chart.ayanamsha_offset_deg)
            put(f"chart-{i}-day-part", chart.day_part.key)
            put(f"chart-{i}-day-elapsed", chart.day_elapsed)
            put_day(f"chart-{i}", chart.day)
            timing = chart.timing
            put(f"chart-{i}-ghati", timing.ghati)
            put(f"chart-{i}-pala", timing.pala)
            put(f"chart-{i}-vipala", timing.vipala)
            put(f"chart-{i}-hora-number", timing.hora_number)
            put(f"chart-{i}-hora-lord", timing.hora_lord.full_key)
            for j, state in enumerate(chart.states):
                key = f"chart-{i}-state-{j}"
                put(key, state.graha.full_key)
                put(f"{key}-sign", state.sign.full_key)
                put(f"{key}-house", state.house)
                put(f"{key}-dignity", state.dignity.full_key)
                put(f"{key}-natural", state.friendship.natural.full_key)
                put(f"{key}-compound", state.friendship.compound.full_key)
                put(
                    f"{key}-dispositor",
                    state.friendship.dispositor.full_key
                    if state.friendship.dispositor
                    else "none",
                )
                put(f"{key}-burning", state.combustion.burning.key)
                put(
                    f"{key}-from-sun",
                    state.combustion.from_sun_deg
                    if state.combustion.from_sun_deg is not None
                    else "none",
                )
                put(
                    f"{key}-orb",
                    state.combustion.orb_deg
                    if state.combustion.orb_deg is not None
                    else "none",
                )
                put(f"{key}-age", state.age.full_key)
                put(f"{key}-wakefulness", state.wakefulness.full_key)
                put(f"{key}-deeptadi", state.deeptadi.full_key if state.deeptadi else "none")
                put(
                    f"{key}-sayanadi",
                    f"{state.sayanadi.avastha.full_key} "
                    + ",".join(c.full_key for c in state.sayanadi.cheshtas)
                    if state.sayanadi
                    else "none",
                )
                put(
                    f"{key}-holding",
                    ",".join(m.full_key for m in state.lajjitadi.holding) or "none",
                )
                put(
                    f"{key}-undecided",
                    ",".join(m.full_key for m in state.lajjitadi.undecided) or "none",
                )
                put(
                    f"{key}-war",
                    f"{state.war.opponent.full_key}:{str(state.war.is_winner).lower()}"
                    if state.war
                    else "none",
                )
                for name, verse_answer in (
                    ("pushkara-navamsha", state.pushkara_navamsha),
                    ("pushkara-bhaga", state.pushkara_bhaga),
                    ("marana-karaka-sthana", state.marana_karaka_sthana),
                ):
                    put(f"{key}-{name}", "none" if verse_answer is None else str(verse_answer).lower())
                put(f"{key}-sign-edge", state.boundaries.sign_deg)
            for read in chart.bhavas:
                put(f"chart-{i}-bhava-{read.number}-sign", read.sign.full_key)
                put(f"chart-{i}-bhava-{read.number}-lord", read.lord.full_key)
                put(f"chart-{i}-bhava-{read.number}-quadrant", read.quadrant.key)
            found = chart.points
            put(f"chart-{i}-point-count", len(found))
            for k, derived in enumerate(found):
                put(f"chart-{i}-point-{k}", derived.point.full_key)
                put(f"chart-{i}-point-{k}-lon", derived.longitude_deg)
                put(f"chart-{i}-point-{k}-sign", derived.sign.full_key)
                put(f"chart-{i}-point-{k}-sign-edge", derived.boundaries.sign_deg)
            # Every drishti, because the count differs from chart to
            # chart -- which is why the section is ragged.
            drishti = chart.aspects
            put(f"chart-{i}-aspect-count", len(drishti))
            for k, one in enumerate(drishti):
                put(f"chart-{i}-aspect-{k}", f"{one.from_graha.full_key}>{one.to.full_key}")
                put(f"chart-{i}-aspect-{k}-houses", one.houses)
                put(f"chart-{i}-aspect-{k}-strength", one.strength.key)
                put(f"chart-{i}-aspect-{k}-from-sign", one.from_edge.sign_deg)
                put(f"chart-{i}-aspect-{k}-to-sign", one.to_edge.sign_deg)
            for k, gaze in enumerate(chart.sphuta_drishti):
                put(f"chart-{i}-sphuta-{k}", f"{gaze.from_graha.full_key}>{gaze.to.full_key}")
                put(f"chart-{i}-sphuta-{k}-virupas", gaze.virupas)
            for j, reach in enumerate(chart.rashi_drishti):
                signs = ",".join(sign.full_key for sign in reach.signs)
                put(f"chart-{i}-rashi-{j}", f"{reach.graha.full_key}:{signs}")
            answered = chart.rules
            assert answered is not None
            put(f"chart-{i}-rules-present", ",".join(held["rule"] for held in answered["present"]))
            put(f"chart-{i}-rules-pindayu", answered["longevity"]["ayurdaya"]["pindayu"]["years"])
            put(f"chart-{i}-rules-jeevasarman", answered["longevity"]["ayurdaya"]["jeevasarman"]["years"])
            put(f"chart-{i}-rules-rays", answered["longevity"]["rasmi"]["total"])
            put(f"chart-{i}-rules-span", answered["longevity"]["choice"]["ayus"] or "")
            dasayus = answered["longevity"]["dasayus"]
            put(f"chart-{i}-rules-dasayus", dasayus["years"] if dasayus else 0.0)
            put(f"chart-{i}-rules-chakrayus", answered["longevity"]["chakrayus"]["years"])
            spans = answered["longevity"]["ashtakavarga"]
            put(f"chart-{i}-rules-bhinna", spans["bhinna"] if spans else 0.0)
            put(f"chart-{i}-rules-samudaya", spans["samudaya"] if spans else 0.0)
            put(f"chart-{i}-rules-occupied", spans["occupied"] if spans else 0.0)
            # **Every item said**, not merely counted: the only place the
            # four bindings are compared on text, which exercises the
            # composers, the params shape and the locale engine at once.
            plans = chart.plans
            assert plans is not None
            # Over whatever the request asked for, not a list written
            # here: a composer added is a key in `plans`, and a runner
            # naming them itself goes quietly out of step with the other
            # three — which is what this one did when `houses` landed.
            # `Plans` is a TypedDict, so `.items()` hands back `object`
            # and the runtime shape is restored here rather than guessed.
            composed: list[tuple[str, list[PlanItem]]] = [
                (composer, cast("list[PlanItem]", items))
                for composer, items in plans.items()
            ]
            for composer, items in composed:
                put_plan(ctx, f"chart-{i}-plan-{composer}", items)
            for d, drawing in enumerate(chart.drawings):
                key = f"chart-{i}-drawing-{d}"
                put(key, drawing.layout_key)
                put(f"{key}-varga", drawing.varga.full_key)
                put(f"{key}-cells", len(drawing.cells))
                put(f"{key}-frames", len(drawing.frame))
                put(f"{key}-marks", len(drawing.marks))
                put(f"{key}-svg", drawing.svg)
                for c, drawn in enumerate(drawing.cells):
                    where = f"{key}-cell-{c}"
                    put(f"{where}-sign", drawn.sign.full_key)
                    put(f"{where}-house", drawn.house)
                    put(f"{where}-lagna", drawn.lagna)
                    put(f"{where}-ring", drawn.ring)
                    put(f"{where}-bodies", ",".join(drawn.bodies) or "none")
                    put(f"{where}-label", f"{number(drawn.label.x)},{number(drawn.label.y)}")
                    put(f"{where}-anchor", f"{number(drawn.anchor.x)},{number(drawn.anchor.y)}")
                    put(f"{where}-start", f"{number(drawn.outline.start.x)},{number(drawn.outline.start.y)}")
                    put(
                        f"{where}-steps",
                        ",".join(type(step).__name__.removesuffix("Segment").upper() for step in drawn.outline.segments),
                    )
                for m, mark in enumerate(drawing.marks):
                    where = f"{key}-mark-{m}"
                    put(where, mark.body)
                    put(f"{where}-at", f"{number(mark.at.x)},{number(mark.at.y)}")
                    put(f"{where}-lon", mark.longitude_deg)
            put(f"chart-{i}-dasha-count", len(chart.dashas))
            av = chart.ashtakavarga
            assert av is not None
            put(f"chart-{i}-ashtakavarga", f"{av.shodhana.key} {av.ekadhipatya.key}")
            for g in av.grahas:
                key = f"chart-{i}-ashtakavarga-{g.graha.full_key}"
                put(key, ",".join(str(b) for b in g.bindus))
                put(f"{key}-reduced", ",".join(str(b) for b in g.reduced) if g.reduced else None)
                put(f"{key}-pindas", f"{g.rashi_pinda},{g.graha_pinda},{g.yoga_pinda}")
            put(
                f"chart-{i}-sarvashtakavarga",
                ";".join(",".join(str(b) for b in row) for row in (av.sarva, av.trikona, av.reduced)),
            )
            sb = chart.shadbala
            assert sb is not None
            for strength in sb.grahas:
                key = f"chart-{i}-shadbala-{strength.graha.full_key}"
                st, ka = strength.sthana, strength.kaala
                parts: list[float] = [st.uchcha, st.saptavargaja, st.ojayugma, st.kendradi, st.drekkana, strength.dig]
                parts += [ka.nathonnatha, ka.paksha, ka.tribhaga, ka.abda, ka.masa, ka.vara, ka.hora, ka.ayana, ka.yuddha]
                parts += [strength.cheshta, strength.naisargika, strength.drik]
                put(key, ",".join(number(value) for value in parts))
                put(
                    f"{key}-total",
                    f"{number(strength.virupas)},{number(strength.rupas)},{number(strength.required_rupas)},{str(strength.strong).lower()},{number(strength.ishta)},{number(strength.kashta)},{number(strength.subha_rashmi)},{number(strength.ashubha_rashmi)}",
                )
            bb = chart.bhava_bala
            assert bb is not None
            for house in bb.bhavas:
                values = (house.adhipati, house.dig, house.drishti, house.special, house.virupas)
                put(
                    f"chart-{i}-bhava-bala-{house.bhava}",
                    f"{house.lord.full_key} " + ",".join(number(value) for value in values),
                )
            vk = chart.vaiseshikamsa
            assert vk is not None
            for named_graha in vk.grahas:
                standings = (
                    named_graha.shadvarga,
                    named_graha.saptavarga,
                    named_graha.dashavarga,
                    named_graha.shodashavarga,
                )
                named = ",".join(
                    f"{st.good_vargas}:{st.name.full_key if st.name is not None else 'null'}" for st in standings
                )
                put(
                    f"chart-{i}-vaiseshikamsa-{named_graha.graha.full_key}",
                    f"{named} {str(named_graha.impaired).lower()}",
                )
            dp = chart.dasha_phala
            assert dp is not None
            for phala in dp.grahas:
                put(
                    f"chart-{i}-dasha-phala-{phala.graha.full_key}",
                    ",".join(number(value) for value in phala.subhankas)
                    + f" {phala.nature.full_key} {phala.phase.key}"
                    + f" {str(phala.favourable).lower()} {str(phala.unfavourable).lower()}",
                )
            jr = chart.jaimini
            assert jr is not None
            karakamsha, brahma_graha = jr.karakamsha, jr.brahma
            put(
                f"chart-{i}-jaimini",
                f"{karakamsha.atmakaraka.full_key} {karakamsha.sign.full_key} "
                + ",".join(str(h) for h in karakamsha.in_rasi)
                + " "
                + ",".join(str(h) for h in karakamsha.in_navamsha),
            )
            put(
                f"chart-{i}-graha-arudhas",
                ",".join(sign.full_key if sign else "-" for sign in jr.graha_arudhas),
            )
            # The sthira karakas and karaka bhavas (BPHS ch. 32 vv. 18 to 24).
            for sthira_at, karaka in enumerate(jr.sthira_karakas):
                put(
                    f"chart-{i}-sthira-{sthira_at}",
                    f"{karaka.signification.key} {','.join(g.full_key for g in karaka.candidates)} "
                    f"{karaka.graha.full_key} {karaka.chosen_by.key}",
                )
            for bhava_at, karaka_bhava in enumerate(jr.karaka_bhavas):
                put(
                    f"chart-{i}-karaka-bhava-{bhava_at}",
                    f"{karaka_bhava.graha.full_key} {karaka_bhava.house} {karaka_bhava.signification.key} "
                    f"{karaka_bhava.sign.full_key}",
                )
            birth = chart.avakahada
            assert birth is not None
            put(
                f"chart-{i}-avakahada",
                f"{birth.nakshatra.full_key} {birth.pada} {birth.rashi.full_key} {birth.nakshatra_lord.full_key} "
                + f"{birth.rashi_lord.full_key} {birth.varna.full_key} {birth.yoni.full_key} {birth.gana.full_key} {birth.nadi.full_key}",
            )
            syllable = birth.syllable
            put(
                f"chart-{i}-avakahada-syllable",
                f"{syllable.cell} {syllable.devanagari} {syllable.iast} {syllable.varga.key}",
            )
            ghata = birth.ghata
            put(
                f"chart-{i}-avakahada-ghata",
                f"{ghata.chandra.full_key} {ghata.tithi.full_key} {ghata.vara.full_key} {ghata.nakshatra.full_key}",
            )
            put(
                f"chart-{i}-avakahada-paya",
                f"{birth.paya_by_nakshatra.full_key} {birth.paya_by_house.full_key}",
            )
            fell = chart.moment
            assert fell is not None
            put(
                f"chart-{i}-moment",
                f"{fell.rising.sign.full_key} {number_or_dash(fell.rising.rose)} {number_or_dash(fell.rising.sets)} "
                + f"{fell.eclipse.kind.key} {number_or_dash(fell.eclipse.greatest)}",
            )
            stay = fell.nakshatra
            put(
                f"chart-{i}-moon-stay",
                "-"
                if stay is None
                else f"{number(stay.entered)} {number(stay.leaves)} "
                + "-".join(str(n) for n in (stay.bhayat.ghati, stay.bhayat.pala, stay.bhayat.vipala))
                + " "
                + "-".join(str(n) for n in (stay.bhabhoga.ghati, stay.bhabhoga.pala, stay.bhabhoga.vipala)),
            )
            put(
                f"chart-{i}-brahma",
                f"{brahma_graha.rule.key} {brahma_graha.counted_from.full_key} "
                + (",".join(g.full_key for g in brahma_graha.qualified) or "-")
                + f" {brahma_graha.graha.full_key if brahma_graha.graha else '-'}"
                + f" {brahma_graha.passed_from.full_key if brahma_graha.passed_from else '-'}"
                + f" {brahma_graha.none.key if brahma_graha.none else '-'}",
            )
            for slot, transit in enumerate(chart.gochar):
                ref, rules = transit.reference, transit.rules
                put(
                    f"chart-{i}-gochar-{slot}",
                    f"{number(transit.instant)} {ref.from_.key} {ref.sign.full_key}"
                    + f" {rules.node_vedha.key} {rules.node_obstruction.key} {rules.ashtakavarga_good_from.key}",
                )
                for k, judged in enumerate(transit.ashtakavarga or ()):
                    put(
                        f"chart-{i}-gochar-{slot}-av-{k}",
                        f"{judged.graha.full_key} {judged.bindus} {str(judged.good).lower()} {judged.kakshya.index}"
                        + f" {judged.kakshya.lord.key} {str(judged.kakshya_bindu).lower()} {judged.sarva}"
                        + f" {judged.sarva_standing.key}",
                    )
                for k, moving in enumerate(transit.grahas):
                    put(
                        f"chart-{i}-gochar-{slot}-{k}",
                        f"{moving.graha.full_key} {moving.transit.sign.full_key} {number(moving.transit.degrees)} {moving.house}"
                        + f" {str(moving.good_house).lower()} {moving.vedha_house if moving.vedha_house is not None else '-'}"
                        + f" {','.join(o.full_key for o in moving.obstructed_by) or '-'}"
                        + f" {moving.verdict.key} {moving.fruition.key} {str(moving.fruitful_now).lower()}",
                    )
            for k, hit in enumerate(chart.hits):
                e = hit.event
                into = e.into.full_key if isinstance(e, (SignIngress, NakshatraIngress)) else "-"
                if isinstance(e, Station):
                    motion = e.turns.key
                elif isinstance(e, (SignIngress, NakshatraIngress, AspectHit)):
                    motion = e.motion.key
                else:
                    motion = "-"
                if isinstance(e, AspectHit):
                    to = natal_key(e.to)
                    angle, phase = str(e.angle), e.phase.key
                else:
                    to, angle, phase = "-", "-", "-"
                put(
                    f"chart-{i}-hit-{k}",
                    f"{number(hit.instant)} {hit.graha.full_key} {e.kind.key} {into} {motion} {to} {angle} {phase}",
                )
            ss = chart.sade_sati
            assert ss is not None
            put(f"chart-{i}-sade-sati", f"{ss.reference.from_.key} {ss.reference.sign.full_key} {ss.reckoning.key}")

            periods = [one.phases for one in ss.sade_sati] + [(spell,) for spell in ss.spells]
            lines = [
                f"{period} {spell.house} {number_or_dash(v.from_)} {number_or_dash(v.to)}"
                for period, spells in enumerate(periods)
                for spell in spells
                for v in spell.visits
            ]
            for k, line in enumerate(lines):
                put(f"chart-{i}-sade-sati-{k}", line)
            kp = chart.kp
            assert kp is not None

            def keys(members: Sequence[Any]) -> str:
                return ",".join(member.full_key for member in members) or "-"

            def level(at: KpLevel) -> str:
                return f"{at.lord.full_key} {at.span.start} {at.span.end}"

            def lords(of: KpLords) -> str:
                return f"{of.sign.full_key} {level(of.star)} {level(of.sub)} {level(of.sub_sub)}"

            def rejection(by: Optional[KpRejection]) -> str:
                return "-" if by is None else f"{by.retrograde.full_key}:{str(by.by_star).lower()}"

            kp_rules = kp.ruling.rules
            put(
                f"chart-{i}-kp",
                f"{kp.chart.system.full_key} {kp_rules.count} {kp_rules.node_rulers} {kp_rules.retrograde_rejection}",
            )
            for cusp in kp.chart.cusps:
                put(f"chart-{i}-kp-cusp-{cusp.house}", f"{cusp.longitude} {lords(cusp.lords)}")
            for p in kp.chart.planets:
                put(
                    f"chart-{i}-kp-planet-{p.graha.full_key}",
                    f"{p.longitude} {str(p.retrograde).lower()} {p.house} {lords(p.lords)}",
                )
            for h in kp.significators.houses:
                put(
                    f"chart-{i}-kp-house-{h.house}",
                    f"{keys(h.in_occupants_stars)} {keys(h.occupants)} {keys(h.in_lords_star)} {h.lord.full_key} "
                    f"{keys(h.conjoined)} {keys(h.aspected)} {keys(h.intercepted)}",
                )
            for agency in kp.significators.nodes:
                put(
                    f"chart-{i}-kp-node-{agency.node.full_key}",
                    f"{keys(agency.conjoined)} {agency.star_lord.full_key} {keys(agency.aspecting)} "
                    f"{agency.sign_lord.full_key}",
                )
            for k, r in enumerate(kp.ruling.rulers):
                reasons = ",".join(
                    f"AGENT:{why.of.full_key}:{why.by}" if why.of is not None else why.kind for why in r.reasons
                )
                put(
                    f"chart-{i}-kp-ruler-{k}",
                    f"{r.graha.full_key} {reasons} {str(r.retrograde).lower()} "
                    f"{rejection(r.rejected_by)} {rejection(r.rejected_by_sub)}",
                )
            dg = chart.dignities
            assert dg is not None
            sc = dg.scores
            worth = [sc.house, sc.exaltation, sc.triplicity, sc.term, sc.face, sc.detriment, sc.fall, sc.peregrine]
            put(
                f"chart-{i}-dignities",
                f"{dg.sect.key} {dg.sect_rule.key} {dg.rules.terms.key} {dg.rules.triplicities.key} "
                + ",".join(str(one) for one in worth),
            )
            dignity_flags = ("house", "exaltation", "triplicity", "term", "face", "detriment", "fall")
            for planet_dignity in dg.planets:
                flags_held = [flag for flag in dignity_flags if getattr(planet_dignity.dignity, flag)]
                flags_held += ["peregrine"] if planet_dignity.peregrine else []
                put(
                    f"chart-{i}-dignity-{planet_dignity.planet.full_key}",
                    f"{number(planet_dignity.longitude_deg)} {','.join(flags_held) or '-'} "
                    f"{planet_dignity.score} {planet_dignity.reception}",
                )
            for k, reception in enumerate(dg.receptions):
                sides = [
                    ",".join(flag for flag in dignity_flags if getattr(side, flag))
                    for side in (reception.first_in, reception.second_in)
                ]
                put(
                    f"chart-{i}-reception-{k}",
                    f"{reception.planets[0].full_key} {reception.planets[1].full_key} {sides[0]} {sides[1]} "
                    f"{','.join(reception.mutual) or '-'}",
                )
            # The dispositors: each chain, where it stops, and the final one.
            disposed = dg.dispositions
            put(
                f"chart-{i}-final-dispositor",
                disposed.final_dispositor.full_key if disposed.final_dispositor is not None else "-",
            )
            for k, chain in enumerate(disposed.chains):
                put(
                    f"chart-{i}-disposition-{k}",
                    f"{chain.planet.full_key} {','.join(g.full_key for g in chain.dispositors) or '-'} "
                    f"{chain.end.kind.key}:{','.join(g.full_key for g in chain.end.planets)}",
                )
            ft = chart.fortitudes
            assert ft is not None
            put(
                f"chart-{i}-fortitudes",
                f"{ft.sky.houses.full_key} "
                + " ".join(number(v) for v in (ft.sky.north_node_deg, ft.sky.regulus_deg, ft.sky.spica_deg, ft.sky.algol_deg)),
            )
            fr = ft.rules
            partile = f"WITHIN:{number(fr.partile_orb_deg)}" if fr.partile.key == "WITHIN" else fr.partile.key
            siege = f"WITHIN:{number(fr.siege_span_deg)}" if fr.siege.key == "WITHIN" else fr.siege.key
            put(
                f"chart-{i}-fortitude-rules",
                f"{number(fr.combustion_deg)} {int(fr.combustion_in_sign)} "
                + " ".join(number(v) for v in (fr.beams_deg, fr.cazimi_deg, fr.cusp_orb_deg, fr.star_orb_deg))
                + f" {partile} {siege} "
                + ",".join(number(v) for v in fr.mean_motion_deg),
            )
            lines_scored = [getattr(ft.scores, f.name) for f in dataclass_fields(ft.scores) if f.name != "houses"]
            put(
                f"chart-{i}-fortitude-scores",
                ",".join(str(v) for v in ft.scores.houses) + " " + ",".join(str(v) for v in lines_scored),
            )
            put(f"chart-{i}-fortitude-houses", ",".join(number(v) for v in ft.sky.cusps_deg))
            for k, planet_accidents in enumerate(ft.planets):
                met = ",".join(f"{line.accident.key}:{line.points}" for line in planet_accidents.accidents)
                put(
                    f"chart-{i}-fortitude-{planet_accidents.planet.full_key}",
                    f"{number(ft.sky.speeds_deg_per_day[k])} {planet_accidents.house} {met or '-'} "
                    f"{planet_accidents.fortitude} {planet_accidents.debility} {planet_accidents.net}",
                )
            al = ft.almutens
            put(
                f"chart-{i}-almuten-rules",
                f"{al.rules.place.key} {al.rules.fortune.key} "
                + " ".join(number(v) for v in (al.fortune_deg, ft.sky.ascendant_deg, ft.sky.midheaven_deg)),
            )

            def ranked(almuten: Almuten) -> str:
                totals = ",".join(str(at.total) for at in almuten.totals)
                tops = ",".join(planet.full_key for planet in almuten.almutens) or "-"
                partakers = ",".join(planet.full_key for planet in almuten.partakers) or "-"
                return f"{totals} {tops} {partakers}"

            put(f"chart-{i}-almuten-figure", ranked(al.figure))
            put(f"chart-{i}-almuten-places", ranked(al.places))
            for house_number, almuten in enumerate(al.houses, start=1):
                put(f"chart-{i}-almuten-house-{house_number}", ranked(almuten))
            lt = chart.lots
            assert lt is not None
            put(
                f"chart-{i}-lots",
                f"{lt.sect.key} {lt.request.sect_rule.key} {lt.request.fortune.key} {int(lt.fortune_reversed)}",
            )
            for placed_lot in lt.lots:
                lot_at = placed_lot.place
                put(
                    f"chart-{i}-lot-{placed_lot.lot.key}",
                    f"{number(lot_at.longitude_deg)} {lot_at.sign.full_key} {lot_at.lord.full_key} {lot_at.house}",
                )
            cs = chart.considerations
            assert cs is not None

            def commas(values: Iterable[str]) -> str:
                return ",".join(values) or "-"

            def perfection(found: Optional[Perfection]) -> str:
                if found is None:
                    return "-"
                return f"{found.planet.full_key} {found.aspect.key} {number(found.days)} {number(found.gap_deg)}"

            rd, asc, mn, sv = cs.radicality, cs.ascendant, cs.moon, cs.seventh
            put(
                f"chart-{i}-considerations",
                f"{rd.hour_lord.full_key} {rd.ascendant_lord.full_key} {commas([g.key for g in rd.grounds])}"
                f" {asc.sign.full_key} {number(asc.degree)} {int(asc.early)} {int(asc.late)} {int(asc.short_ascension)}",
            )
            put(
                f"chart-{i}-considerations-moon",
                f"{mn.sign.full_key} {number(mn.degree)} {int(mn.late)} {int(mn.late_sign)} {int(mn.via_combusta)}"
                f" {number(mn.course.days_in_sign)} {int(mn.course.eased)}",
            )
            put(f"chart-{i}-considerations-next", perfection(mn.course.next))
            put(f"chart-{i}-considerations-within", perfection(mn.course.within_orb))
            put(
                f"chart-{i}-considerations-seventh",
                f"{number(sv.cusp_deg)} {sv.lord.full_key} {commas([g.full_key for g in sv.infortunes_in_house])}"
                f" {int(sv.lord_retrograde)} {int(sv.lord_combust)} {int(sv.lord_in_fall)}"
                f" {int(sv.lord_in_infortune_term)} {sv.lord_net}",
            )
            put(
                f"chart-{i}-considerations-saturn",
                f"{cs.saturn_house} {int(cs.saturn_retrograde)} {int(cs.ascendant_lord_combust)}",
            )
            put(
                f"chart-{i}-considerations-rules",
                f"{number(cs.rules.moon_late_from_deg)} {','.join(number(orb) for orb in cs.rules.orbs_deg)}",
            )
            pf = chart.perfection
            assert pf is not None

            def dignities_held(dignity: EssentialDignity) -> str:
                return commas(f.name for f in dataclass_fields(dignity) if getattr(dignity, f.name))

            put(
                f"chart-{i}-perfection",
                f"{pf.querent.full_key} {pf.quesited.full_key} {number(pf.horizon_days)}"
                f" {len(pf.impediments)} {len(pf.translations)} {len(pf.collections)}",
            )
            ap = pf.application
            put(
                f"chart-{i}-perfection-application",
                "-"
                if ap is None
                else f"{ap.aspect.key} {number(ap.days)} {ap.applying.full_key} {ap.kind.key}"
                f" {number(ap.gap_deg)} {int(ap.within_moieties)}",
            )
            sp = pf.separation
            put(f"chart-{i}-perfection-separation", "-" if sp is None else f"{sp.aspect.key} {number(sp.past_deg)}")
            wy = pf.ways
            put(
                f"chart-{i}-perfection-ways",
                f"{wy.querent.house} {dignities_held(wy.querent.dignity)} {wy.quesited.house} {dignities_held(wy.quesited.dignity)}"
                f" {int(wy.mutual_by_house)} {commas(g.full_key for g in wy.infortunes_between)}"
                f" {int(wy.moon_relays)} {int(wy.quesited_in_ascendant)} {commas(w.key for w in wy.held)}",
            )
            for n, im in enumerate(pf.impediments):
                put(
                    f"chart-{i}-perfection-impediment-{n}",
                    f"{im.kind.key} {im.significator.full_key} {im.third.full_key if im.third else '-'}"
                    f" {im.aspect.key} {number(im.days)}",
                )
            for n, tr in enumerate(pf.translations):
                put(
                    f"chart-{i}-perfection-translation-{n}",
                    f"{tr.translator.full_key} {tr.from_.full_key} {tr.to.full_key} {tr.separating.aspect.key}"
                    f" {number(tr.separating.past_deg)} {tr.aspect.key} {number(tr.days)} {dignities_held(tr.received)}",
                )
            for n, co in enumerate(pf.collections):
                put(
                    f"chart-{i}-perfection-collection-{n}",
                    f"{co.collector.full_key} {co.from_querent.aspect.key} {number(co.from_querent.days)}"
                    f" {co.from_quesited.aspect.key} {number(co.from_quesited.days)}"
                    f" {dignities_held(co.collector_in_querent)} {dignities_held(co.collector_in_quesited)}"
                    f" {dignities_held(co.querent_in_collector)} {dignities_held(co.quesited_in_collector)}",
                )
            put(
                f"chart-{i}-perfection-rules",
                f"{','.join(number(orb) for orb in pf.rules.orbs_deg)} {int(pf.rules.within_sign)}",
            )
            pq = chart.prashna
            assert pq is not None and pq.links is not None and pq.score is not None

            def joined(items: Iterable[str]) -> str:
                return ",".join(items) or "-"

            rq = pq.rules
            put(
                f"chart-{i}-prashna",
                f"{rq['pisces']} {rq['timing']} {rq['mook']} {rq['moon']['kshina']} {rq['score']}"
                f" {pq.verdict.outcome} {pq.change} {pq.number_sign.full_key if pq.number_sign else '-'}",
            )
            for n, clause in enumerate(pq.verdict.clauses):
                about = clause.graha.full_key if clause.graha is not None else "-"
                put(f"chart-{i}-prashna-clause-{n}", f"{clause.kind} {about} {clause.favour}")
            tm = pq.timing
            put(
                f"chart-{i}-prashna-timing",
                f"{tm.rule} {tm.graha.full_key} {lower(tm.tie)} {tm.count} {tm.multiplier}"
                f" {'-' if tm.amount is None else tm.amount} {tm.unit} {joined(g.full_key for g in tm.between)}",
            )
            mk = pq.mook
            put(
                f"chart-{i}-prashna-mook",
                f"{mk.rule} {mk.graha.full_key} {lower(mk.tie)} {mk.house} {mk.person or '-'} {mk.thought}",
            )
            put(f"chart-{i}-prashna-moon", joined(pq.moon.clauses))
            ps = pq.score
            put(
                f"chart-{i}-prashna-score",
                f"{ps.points} {ps.answer} {lower(ps.void)}"
                f" {ps.applying_to.full_key if ps.applying_to is not None else '-'}"
                f" {joined(f'{f.kind}:{f.points}' for f in ps.factors)}",
            )
            put_matter(f"chart-{i}-prashna-links", pq.links)
            states = pq.links.states
            assert states is not None
            put(f"chart-{i}-prashna-links-states", f"R:{joined(g.full_key for g in states.retrograde)} C:{joined(g.full_key for g in states.combust)}")
            ro = rq["offices"]
            put(f"chart-{i}-prashna-offices", f"{ro['order']} {ro['drekkana']} {ro['enemy']} {ro['hudda']}")
            ln = pq.link
            assert ln is not None
            put(
                f"chart-{i}-prashna-link",
                f"{ln.kind} {ln.meaning} {ln.yoga.key if ln.yoga is not None else '-'}"
                f" {ln.through.full_key if ln.through is not None else '-'}"
                f" {'-' if ln.moonless is None else lower(ln.moonless)} {joined(ln.samarasimha)}",
            )
            put(
                f"chart-{i}-prashna-weak",
                f"{rq['weakness']['setting']} {rq['moonScope']} "
                + " ".join(f"{w.graha.full_key}:{joined(w.clauses)}" for w in pq.weak),
            )
            kg = ln.kamboola
            if kg is not None:
                put(
                    f"chart-{i}-prashna-kamboola",
                    f"{kg.pair or '-'} "
                    + " ".join(f"{o.graha.full_key}:{joined(o.held)}:{o.adhikara}" for o in (kg.moon, kg.lagnesha, kg.karyesha)),
                )
            tk = pq.tri_kala
            put(
                f"chart-{i}-prashna-trikala",
                f"{tk.lagnesha.full_key} P:{joined(g.full_key for g in tk.past)}"
                f" N:{joined(g.full_key for g in tk.present)} F:{joined(g.full_key for g in tk.future)}",
            )
            gd = pq.graded
            if gd is not None:
                put(
                    f"chart-{i}-prashna-graded",
                    f"{gd.rule} {joined(gd.grades)} L:{joined(gd.lords)}"
                    f" B:{joined(g.full_key for g in gd.on_lagna)} N:{joined(g.full_key for g in gd.on_lagnesha)}"
                    f" I:{joined(g.full_key for g in gd.ill)}"
                    f" {lower(gd.moon_sees_lagna)} {lower(gd.lagnesha_sees_lagna)} {lower(gd.moon_free)}",
                )
            rm = chart.remedies
            assert rm is not None
            put_remedies(f"chart-{i}-remedies", rm)
            lk = chart.lalkitab
            assert lk is not None
            put_lalkitab(f"chart-{i}-lalkitab", lk)
            chakra = chart.sarvatobhadra
            assert chakra is not None
            put_sarvatobhadra(f"chart-{i}-sarvatobhadra", chakra)
            praveshas = chart.tithi_pravesha
            assert praveshas is not None
            put(f"chart-{i}-tithi-pravesha-count", str(len(praveshas)))
            for tp in praveshas:
                put(
                    f"chart-{i}-tithi-pravesha-{tp.year}",
                    f"{number(tp.at)} {number(tp.solar_return)} {number(tp.elongation_deg)}"
                    f" {tp.rule} {tp.picked} {tp.in_sign}",
                )
            masa = chart.masa_pravesha
            assert masa is not None
            put(f"chart-{i}-masa-pravesha-count", str(len(masa)))
            for mp in masa:
                key = f"chart-{i}-masa-pravesha-{mp.year}-{mp.month}-{mp.day}"
                put(key, f"{number(mp.at)} {number(mp.sun_deg)}")
                if mp.masesha is not None:
                    lord, six = mp.masesha, mp.masesha.bearers
                    bearers = (
                        six.masa_lagna, six.muntha, six.janma_lagna, six.tri_rashi, six.dina_ratri, six.varsha_lagna
                    )
                    put(
                        f"{key}-masesha",
                        f"{lord.graha.full_key} {lord.reading} {lord.chain.chosen.key} {lord.chain.vishwa} "
                        f"{','.join(g.full_key for g in bearers)} {int(six.by_day)}",
                    )
                if mp.results is not None:
                    put(
                        f"{key}-results-houses",
                        " ".join(
                            f"{h.amsha_lord.full_key}/{h.lord_amsha_lord.full_key}/{'+'.join(h.clauses) or '-'}"
                            f"/{'+'.join(h.seen_by_amsha_lord) or '-'}/{'+'.join(h.seen_by_moon) or '-'}"
                            for h in mp.results.houses
                        ),
                    )
                    put(
                        f"{key}-results-lords",
                        " ".join(
                            f"{lp.office}/{lp.graha.full_key}/{lp.house}/{'+'.join(lp.clauses) or '-'}"
                            for lp in mp.results.lords
                        ),
                    )
            dossier = chart.dossier
            assert dossier is not None
            put(f"chart-{i}-dossier", f"{len(dossier.encode('utf-8'))} {fnv(dossier)}")
            rc = chart.rectification
            assert rc is not None
            put_rectification(f"chart-{i}-rectification", rc)
            pr = chart.progressions
            assert pr is not None and pr.progressed is not None and pr.directed is not None
            assert pr.contacts is not None
            pg, dr = pr.progressed, pr.directed
            put(
                f"chart-{i}-progressed",
                f"{number(pg.life)} {number(pg.sky)} {number(pg.armc_deg)}"
                f" {number(pg.angles.ascendant_deg)} {number(pg.angles.midheaven_deg)}",
            )
            for n, gr in enumerate(pg.grahas):
                put(
                    f"chart-{i}-progressed-graha-{n}",
                    f"{gr.graha.full_key} {number(gr.longitude_deg)} {number(gr.tropical_deg)}"
                    f" {number(gr.speed_deg_per_day)}",
                )
            put(
                f"chart-{i}-directed",
                f"{number(dr.arc_deg)} {number(dr.ascendant_deg)} {number(dr.midheaven_deg)}",
            )
            for n, directed in enumerate(dr.planets):
                put(f"chart-{i}-directed-graha-{n}", f"{directed.graha.full_key} {number(directed.longitude_deg)}")
            put(f"chart-{i}-progressed-contact-count", str(len(pr.contacts)))
            for n, ct in enumerate(pr.contacts):
                put(
                    f"chart-{i}-progressed-contact-{n}",
                    f"{number(ct.life)} {number(ct.sky)} {ct.graha.full_key} {natal_key(ct.to)} {ct.angle} {ct.motion.key}",
                )
            assert pr.parallels is not None
            put(f"chart-{i}-progressed-parallel-count", str(len(pr.parallels)))
            for n, pl in enumerate(pr.parallels):
                put(
                    f"chart-{i}-progressed-parallel-{n}",
                    f"{number(pl.closest)} {number_or_dash(pl.enters)} {number_or_dash(pl.leaves)} "
                    f"{pl.graha.full_key} {natal_key(pl.to)} {number(pl.closest_deg)} {int(pl.contrary)}",
                )
            assert pr.mutual is not None
            put(f"chart-{i}-progressed-mutual-count", str(len(pr.mutual)))
            for n, mc in enumerate(pr.mutual):
                put(
                    f"chart-{i}-progressed-mutual-{n}",
                    f"{number(mc.life)} {number(mc.sky)} {mc.first.full_key} {mc.second.full_key} {mc.angle}",
                )
            western = chart.western_aspects
            assert western is not None
            put(f"chart-{i}-western-aspect-count", str(len(western)))
            for n, row in enumerate(western):
                put(
                    f"chart-{i}-western-aspect-{n}",
                    f"{row.first.full_key} {row.second.full_key} {row.aspect.key} {number(row.apart_deg)} "
                    f"{number(row.from_exact_deg)} {number(row.orb_deg)} {int(row.applying)}",
                )
            shapes = chart.western_configurations
            assert shapes is not None
            put(f"chart-{i}-western-configuration-count", str(len(shapes)))
            for n, shape in enumerate(shapes):
                widest = "-" if shape.widest_from_exact_deg is None else number(shape.widest_from_exact_deg)
                put(
                    f"chart-{i}-western-configuration-{n}",
                    f"{shape.kind} {','.join(body.full_key for body in shape.bodies)} "
                    f"{'-' if shape.apex is None else shape.apex.full_key} "
                    f"{'-' if shape.sign is None else shape.sign.full_key} {widest} "
                    f"{','.join(str(at) for at in shape.inside) or '-'}",
                )
            declined = chart.declinations
            assert declined is not None
            put(
                f"chart-{i}-declinations",
                f"{number(declined.obliquity_deg)} {number(declined.lagna_deg)} {number(declined.midheaven_deg)}",
            )
            for declined_at in declined.grahas:
                put(f"chart-{i}-declination-{declined_at.graha.full_key}", number(declined_at.declination_deg))
            parallels = chart.parallels
            assert parallels is not None
            put(f"chart-{i}-parallel-count", str(len(parallels)))
            for n, pair in enumerate(parallels):
                put(
                    f"chart-{i}-parallel-{n}",
                    f"{pair.first.full_key} {pair.second.full_key} {int(pair.contrary)} "
                    f"{number(pair.apart_deg)} {number(pair.orb_deg)}",
                )
            reflected = chart.antiscia
            assert reflected is not None
            for reflection in reflected.points:
                put(
                    f"chart-{i}-antiscion-{reflection.graha.full_key}",
                    f"{number(reflection.antiscion_deg)} {number(reflection.contrantiscion_deg)}",
                )
            put(
                f"chart-{i}-antiscia-unpaired",
                ",".join(one.full_key for one in reflected.unpaired) or "-",
            )
            put_antiscion_rows(f"chart-{i}-antiscia", reflected.pairs)
            assert reflected.cusp_system is not None
            put(f"chart-{i}-antiscia-cusps", f"{reflected.cusp_system.full_key} {len(reflected.on_cusps)}")
            for n, upon in enumerate(reflected.on_cusps):
                put(f"chart-{i}-antiscia-cusp-{n}", f"{upon.graha.full_key} {upon.house} {int(upon.contrary)}")
            houses = chart.western_houses
            assert houses is not None
            put(
                f"chart-{i}-western-houses",
                f"{houses.system.full_key} {number(houses.ascendant_deg)} {number(houses.reach_deg)} {len(houses.planets)}",
            )
            for n, western_cusp in enumerate(houses.cusps_deg, start=1):
                put(f"chart-{i}-western-cusp-{n}", number(western_cusp))
            for counted in houses.planets:
                put(f"chart-{i}-western-house-{counted.graha.full_key}", f"{counted.house} {int(counted.with_ascendant)}")
            matched = chart.matching
            assert matched is not None
            put_ashta(f"chart-{i}", matched)
            ten = chart.porutham
            assert ten is not None
            put_porutham(f"chart-{i}", ten)
            mars = chart.kuja
            assert mars is not None
            for who, side in (("bride", mars.bride), ("groom", mars.groom)):
                readings = " ".join(f"{r.reference} {r.house} {int(r.in_houses)}" for r in side.readings)
                lifts = "none" if side.held is None else "".join(str(int(getattr(side.held, f.name))) for f in dataclass_fields(side.held))
                put(f"chart-{i}-kuja-{who}", f"{readings} {int(side.dosha)} {lifts} {int(side.lifted)}")
            put(f"chart-{i}-kuja", str(int(mars.both)))
            doshas = chart.marriage_doshas
            assert doshas is not None
            put(f"chart-{i}-doshas", str(len(doshas)))
            for n, dosha in enumerate(doshas):
                named = "NONE" if dosha.koota is None else dosha.koota.full_key
                carrier = "NONE" if dosha.side is None else dosha.side.key
                put(f"chart-{i}-dosha-{n}", f"{dosha.system.key} {named} {carrier} {int(dosha.lifted)}")
            fifth = chart.harmonic
            assert fifth is not None
            put(f"chart-{i}-harmonic", f"{fifth.harmonic} {len(fifth.points)} {len(fifth.rows)}")
            for raised in fifth.points:
                put(f"chart-{i}-harmonic-{harmonic_key(raised.point)}", f"{number(raised.longitude_deg)} {raised.house}")
            for n, meeting in enumerate(fifth.rows):
                put(
                    f"chart-{i}-harmonic-row-{n}",
                    f"{harmonic_key(meeting.first)} {harmonic_key(meeting.second)} {number(meeting.apart_deg)} "
                    f"{meeting.multiple} {number(meeting.orb_deg)}",
                )
            between = chart.midpoints
            assert between is not None
            put(f"chart-{i}-midpoint-count", str(len(between)))
            for n, equal in enumerate(between):
                put(
                    f"chart-{i}-midpoint-{n}",
                    f"{equal.first.full_key} {equal.second.full_key} {equal.middle.full_key} {int(equal.far)} "
                    f"{number(equal.distance_deg)} {number(equal.from_axis_deg)} {number(equal.orb_deg)}",
                )
            synastry = chart.synastry
            assert synastry is not None
            put(f"chart-{i}-synastry-count", str(len(synastry)))
            for n, across in enumerate(synastry):
                put(
                    f"chart-{i}-synastry-{n}",
                    f"{natal_key(across.first)} {natal_key(across.second)} {across.aspect.key} "
                    f"{number(across.apart_deg)} {number(across.from_exact_deg)} {number(across.orb_deg)}",
                )
            levelled = chart.synastry_parallels
            assert levelled is not None
            put(f"chart-{i}-synastry-parallel-count", str(len(levelled)))
            for n, across_level in enumerate(levelled):
                put(
                    f"chart-{i}-synastry-parallel-{n}",
                    f"{natal_key(across_level.first)} {natal_key(across_level.second)} {int(across_level.contrary)} "
                    f"{number(across_level.apart_deg)} {number(across_level.orb_deg)}",
                )
            across_reflected = chart.synastry_antiscia
            assert across_reflected is not None
            put_antiscion_rows(f"chart-{i}-synastry-antiscia", across_reflected)
            across_equal = chart.synastry_midpoints
            assert across_equal is not None
            put(f"chart-{i}-synastry-midpoint-count", str(len(across_equal)))
            for n, between_pair in enumerate(across_equal):
                put(
                    f"chart-{i}-synastry-midpoint-{n}",
                    f"{between_pair.first.full_key} {between_pair.second.full_key} {between_pair.middle.full_key} "
                    f"{int(between_pair.partners_pair)} {int(between_pair.far)} {number(between_pair.distance_deg)} "
                    f"{number(between_pair.from_axis_deg)} {number(between_pair.orb_deg)}",
                )
            composite = chart.synastry_composite
            assert composite is not None
            put(
                f"chart-{i}-composite",
                f"{number(composite.lagna_deg)} {number(composite.midheaven_deg)} "
                f"{int(composite.lagna_turned)} {len(composite.planets)}",
            )
            for n, middle in enumerate(composite.planets):
                put(
                    f"chart-{i}-composite-{n}",
                    f"{middle.graha.full_key} {number(middle.longitude_deg)} {number(middle.speed_deg_per_day)}",
                )
            put(
                f"chart-{i}-composite-cusps",
                "-" if composite.cusps_deg is None else " ".join(number(degree) for degree in composite.cusps_deg),
            )
            davison = chart.synastry_davison
            assert davison is not None
            put(
                f"chart-{i}-davison",
                f"{number(davison.instant)} {number(davison.place.latitude_deg)} {number(davison.place.longitude_deg)} "
                f"{number(davison.place.altitude_m)} {davison.utc_offset_seconds}",
            )
            vs = chart.vimshopaka
            assert vs is not None
            put(f"chart-{i}-vimshopaka", vs.scoring.key)
            for scored in vs.grahas:
                put(
                    f"chart-{i}-vimshopaka-{scored.graha.full_key}",
                    ",".join(
                        number(score)
                        for score in (scored.shadvarga, scored.saptavarga, scored.dashavarga, scored.shodashavarga)
                    ),
                )
            for j, dasha in enumerate(chart.dashas):
                key = f"chart-{i}-dasha-{j}"
                balance = dasha.balance
                put(key, dasha.system if isinstance(dasha.system, str) else dasha.system.full_key)
                put(f"{key}-seed", dasha.seed.full_key if dasha.seed else None)
                put(f"{key}-first-lord", dasha.first_lord.full_key)
                put(f"{key}-overflow", dasha.overflow)
                put(f"{key}-balance", balance.method.key if balance else None)
                put(f"{key}-remaining", balance.remaining if balance else None)
                put(f"{key}-balance-days", balance.days if balance else None)
                written = balance.written if balance else None
                put(
                    f"{key}-balance-written",
                    f"{written.years},{written.months},{written.days},{written.hours},{written.minutes}"
                    if written
                    else None,
                )
                put(f"{key}-moon-span-from", dasha.moon_span.from_jd if dasha.moon_span else None)
                put(f"{key}-moon-span-to", dasha.moon_span.to_jd if dasha.moon_span else None)
                put(f"{key}-depth", dasha.depth)
                put(f"{key}-periods", len(dasha.periods))
                for k, period in enumerate(dasha.periods):
                    if period.level > 2:
                        continue
                    sign = f" {period.sign.full_key}" if period.sign else ""
                    put(f"{key}-period-{k}", f"{period.path}{sign} {period.lord.full_key}")
                    put(f"{key}-period-{k}-from", period.span.from_jd)
                    put(f"{key}-period-{k}-to", period.span.to_jd)
                put(f"{key}-at", ",".join(period.path for period in dasha.at(chart.instant + 5000)))
            for v, varga in enumerate(chart.vargas):
                put(f"chart-{i}-varga-{v}", varga.varga.full_key)
                put(f"chart-{i}-varga-{v}-lagna-rashi", varga.lagna.rashi.full_key)
                put(f"chart-{i}-varga-{v}-lagna-part", varga.lagna.part)
                put(f"chart-{i}-varga-{v}-lagna-sign", varga.lagna.sign.full_key)
                for j, in_varga in enumerate(varga.grahas):
                    put(f"chart-{i}-varga-{v}-graha-{j}", in_varga.graha.full_key)
                    put(f"chart-{i}-varga-{v}-graha-{j}-rashi", in_varga.at.rashi.full_key)
                    put(f"chart-{i}-varga-{v}-graha-{j}-part", in_varga.at.part)
                    put(f"chart-{i}-varga-{v}-graha-{j}-sign", in_varga.at.sign.full_key)
            for j, graha in enumerate(chart.grahas):
                put(f"chart-{i}-graha-{j}", graha.graha.full_key)
                put(f"chart-{i}-graha-{j}-lon", graha.longitude_deg)
                put(f"chart-{i}-graha-{j}-lat", graha.latitude_deg)
                put(f"chart-{i}-graha-{j}-speed", graha.speed_deg_per_day)
                put(f"chart-{i}-graha-{j}-retro", graha.retrograde)
                put(f"chart-{i}-graha-{j}-house", graha.house.bhava)
                put(f"chart-{i}-graha-{j}-house-method", graha.house.method.full_key)
                put(f"chart-{i}-graha-{j}-placement", graha.placement.bhava)
            # Uranus, Neptune and Pluto, which the request asks beside the nine.
            for j, outer in enumerate(chart.outer):
                put(
                    f"chart-{i}-outer-{j}",
                    f"{outer.graha.full_key} {number(outer.longitude_deg)} {number(outer.latitude_deg)} "
                    f"{number(outer.speed_deg_per_day)} {outer.house.bhava} {outer.placement.bhava}",
                )
            # No Lilith, since the test provider places no apogee.
            put(f"chart-{i}-lilith", lilith_line(chart.lilith))
            for k, bhava in enumerate(chart.houses):
                put(f"chart-{i}-house-{k}-madhya", bhava.madhya_deg)
                put(f"chart-{i}-house-{k}-sandhi", bhava.sandhi_deg)
            for k, bhava in enumerate(chart.chalit):
                put(f"chart-{i}-chalit-{k}-madhya", bhava.madhya_deg)

        # `found` is the batch of one unwrapped, and must agree with it.
        # **The annual charts, under all three readings.** One crossing
        # each, because `varsha_json` names one reading per request — and
        # all three, because a reading that crossed as another would be
        # invisible in a report that only printed the default.
        # Each reading also asks the sixteen yogas a different way, so all
        # three ways cross: every matter under the source's readings, every
        # matter under Tambira's "some authorities", and no matter at all.
        def saham_said(p: Any) -> str:
            """One saham as every runner prints it."""
            axis = "null" if p.in_node_axis is None else str(p.in_node_axis).lower()
            seven = " ".join(f"{s.drishti.key}/{s.relation.key}/{int(s.company)}" for s in p.seven)
            return " | ".join([
                f"{p.longitude_deg:.6f} {p.sign.full_key} {p.lord.full_key} {p.house} {str(p.added_sign).lower()}",
                f"S:{','.join(c.key for c in p.strong)} W:{','.join(c.key for c in p.weak)}",
                f"{p.lord_vishwa} {p.lord_harsha.key} {axis}",
                seven,
            ])

        for reading in ("SIDEREAL", "TROPICAL", "MEAN"):
            varsha: VarshaRequest = {"reading": reading, "through": 12, "place": "birth"}
            # The sahams likewise: every one under the source's rules,
            # every one under each rival rule, and none.
            # And the annual dashas: every one under the sources' readings,
            # every one under a rival clock, balance and birth period three
            # levels deep, and none.
            if reading != "MEAN":
                varsha["matters"] = "all"
                varsha["sahams"] = "all"
                varsha["dashas"] = "all"
            if reading == "TROPICAL":
                varsha["yogas"] = {"tambira": "EITHER_LORD"}
                varsha["saham_rules"] = {"add_sign": "SIGNS", "houses": "EQUAL", "roga": "SATURN"}
                varsha["dasha_rules"] = {
                    "clock": "EVEN",
                    "balance": "ENTRY_MOON",
                    "birth_period": "ELAPSED",
                    "depth": 3,
                }
            years = geo.chart.found_many(
                instants=[2460482.5, 2460600.25],
                place=place,
                utc_offset_seconds=20700,
                varsha=varsha,
            )
            for i, chart in enumerate(years):
                returns = chart.praveshas
                put(f"chart-{i}-varsha-{reading}-count", len(returns))
                for point in chart.sahams:
                    put(f"chart-{i}-varsha-{reading}-natal-saham-{point.saham.key}", saham_said(point))
                for pravesha in returns:
                    stem = f"chart-{i}-varsha-{reading}-{pravesha.year}"
                    put(stem, pravesha.instant)
                    put(f"{stem}-muntha", pravesha.muntha.sign.full_key)
                    put(f"{stem}-muntha-lord", pravesha.muntha.lord.full_key)
                    put(f"{stem}-muntha-deg", pravesha.muntha.longitude_deg)
                    annual = pravesha.annual
                    assert annual is not None
                    put(f"{stem}-annual-lagna", annual.lagna_deg)
                    put(f"{stem}-annual-by-day", annual.by_day)
                    b = annual.office_bearers
                    put(
                        f"{stem}-annual-bearers",
                        " ".join(
                            lord.full_key
                            for lord in (b.muntha, b.janma_lagna, b.varsha_lagna, b.tri_rashi, b.dina_ratri)
                        ),
                    )
                    year_lord = annual.year_lord
                    put(f"{stem}-year-lord", year_lord.graha.full_key)
                    put(f"{stem}-year-lord-chosen", year_lord.chosen.key)
                    put(f"{stem}-year-lord-bala", str(year_lord.vishwa))
                    put(
                        f"{stem}-yogas",
                        " ".join(
                            f"{p.faster.full_key}>{p.slower.full_key}:"
                            f"{p.drishti.key}:{p.yoga.key}:{p.apart_deg:.6f}"
                            for p in annual.yogas
                        ),
                    )
                    put(
                        f"{stem}-states",
                        f"R:{','.join(g.full_key for g in annual.retrograde)} "
                        f"C:{','.join(g.full_key for g in annual.combust)}",
                    )
                    for matter in annual.matters:
                        put_matter(f"{stem}-matter-{matter.house}", matter)
                    for point in annual.sahams:
                        put(f"{stem}-saham-{point.saham.key}", saham_said(point))
                    for year_dasha in annual.dashas:
                        said = f"{stem}-dasha-{year_dasha.system.full_key}"
                        ring = year_dasha.ring
                        left = "null" if ring.remaining is None else f"{ring.remaining:.9f}"
                        put(
                            said,
                            f"{year_dasha.seed.full_key if year_dasha.seed is not None else '-'} {ring.first} {left} "
                            f"{year_dasha.year.from_jd:.9f} {year_dasha.year.to_jd:.9f} | "
                            + " ".join(
                                f"{s.lord.full_key}/{s.sign.full_key if s.sign is not None else '-'}/{s.weight:.3f}"
                                for s in ring.shares
                            ),
                        )
                        put(
                            f"{said}-periods",
                            " ".join(
                                f"{p.path}:{p.lord.full_key}:{p.sign.full_key if p.sign is not None else '-'}:"
                                f"{p.span.from_jd:.9f}:{p.span.to_jd:.9f}"
                                for p in year_dasha.periods
                            ),
                        )
                    put(
                        f"{stem}-harsha",
                        " ".join(
                            f"{h.graha.full_key}:{h.house}:{int(h.sthana)}{int(h.uchcha_swakshetra)}"
                            f"{int(h.stri_purusha)}{int(h.dina_ratri)}:{h.total}:{h.grade.key}"
                            for h in annual.harsha
                        ),
                    )
                    put(
                        f"{stem}-year-claims",
                        " ".join(
                            f"{c.graha.full_key}:{c.vishwa}:{c.portfolios}:{str(c.aspects_lagna).lower()}"
                            for c in year_lord.claims
                        ),
                    )

        single = geo.chart.found(
            instant=2460482.5, place=place, utc_offset_seconds=20700
        )
        put("chart-single-lagna", single.lagna_deg)
        put("chart-single-agrees", single.lagna_deg == charts.at(0).lagna_deg)

        # ── An almanac ────────────────────────────────────────────────
        # Three days, because a day's lists are ragged and two
        # consecutive days with the same counts would not exercise the
        # offsets.
        week = geo.almanac.of(
            from_date=date(Calendar.GREGORIAN, 2024, 6, 17),
            to_date=date(Calendar.GREGORIAN, 2024, 6, 19),
            place=place,
            utc_offset_seconds=20700,
        )
        put("almanac-days", len(week))
        put("almanac-calendar", week.calendar.full_key)
        put("almanac-place-lat", week.decoded.latitude_deg)
        put("almanac-model-fnv", fnv(week.model))
        put("almanac-provenance-fnv", fnv(week.provenance_json))

        for almanac_day in week:
            i = almanac_day.index
            put(f"day-{i}-content-hash", almanac_day.provenance.content_hash)
            put_day(f"day-{i}", almanac_day.day)
            put(f"day-{i}-window-from", almanac_day.window.from_jd)
            put(f"day-{i}-window-to", almanac_day.window.to_jd)
            put(f"day-{i}-month", almanac_day.month.month.full_key)
            put(f"day-{i}-amanta", almanac_day.month.amanta.full_key)
            put(f"day-{i}-purnimanta", almanac_day.month.purnimanta.full_key)
            put(f"day-{i}-paksha", almanac_day.month.paksha.full_key)
            put(f"day-{i}-convention", almanac_day.month.convention.key)
            put(f"day-{i}-month-kind", almanac_day.month.kind.key)
            put(f"day-{i}-ayana", almanac_day.ayana.full_key)
            put(f"day-{i}-ritu", almanac_day.ritu.full_key)
            put(f"day-{i}-disha-shool", almanac_day.disha_shool.full_key)
            # An absent value must be absent in all three, not nought in
            # one.
            put(
                f"day-{i}-sankranti",
                "none" if almanac_day.sankranti is None else number(almanac_day.sankranti),
            )
            abhijit = almanac_day.abhijit
            put(
                f"day-{i}-abhijit",
                "none" if abhijit is None else number(abhijit.at.from_jd),
            )
            put(
                f"day-{i}-abhijit-effective",
                "none" if abhijit is None else ("true" if abhijit.effective else "false"),
            )
            brahma = almanac_day.brahma
            put(
                f"day-{i}-brahma",
                "none" if brahma is None else number(brahma.from_jd),
            )
            # The counts are what the ragged layout turns on: if a
            # binding's prefix sum were off by a day, these would still
            # agree and the spans below would not.
            put(f"day-{i}-tithi-count", len(almanac_day.tithi))
            put(f"day-{i}-nakshatra-count", len(almanac_day.nakshatra))
            put(f"day-{i}-yoga-count", len(almanac_day.yoga))
            put(f"day-{i}-karana-count", len(almanac_day.karana))
            put(f"day-{i}-kaala-count", len(almanac_day.kaalas))
            put(f"day-{i}-choghadiya-count", len(almanac_day.choghadiya))
            put(f"day-{i}-hora-count", len(almanac_day.horas))
            put(f"day-{i}-muhurta-count", len(almanac_day.muhurtas))
            put(f"day-{i}-moon-event-count", len(almanac_day.moon_events))
            put(f"day-{i}-panchaka-count", len(almanac_day.panchaka))
            put(f"day-{i}-moon-sign-count", len(almanac_day.moon_signs))
            put(f"day-{i}-sun-sign-count", len(almanac_day.sun_signs))
            put(f"day-{i}-muhurta-yoga-count", len(almanac_day.muhurta_yogas))
            put(f"day-{i}-varjyam-count", len(almanac_day.varjyam))
            put(f"day-{i}-nakshatra-shool-count", len(almanac_day.nakshatra_shool))
            put(f"day-{i}-chandra-vasa-count", len(almanac_day.chandra_vasa))
            put(f"day-{i}-chandrashtama-count", len(almanac_day.chandrashtama))
            put(f"day-{i}-amrit-kalam-count", len(almanac_day.amrit_kalam))
            put(f"day-{i}-agni-vasa-count", len(almanac_day.agni_vasa))
            put(f"day-{i}-ashubha-yoga-count", len(almanac_day.ashubha_yogas))
            put(f"day-{i}-bhadra-vasa-count", len(almanac_day.bhadra_vasa))
            put(f"day-{i}-shiva-vasa-count", len(almanac_day.shiva_vasa))
            put(f"day-{i}-named-panchaka-count", len(almanac_day.named_panchaka))
            put(f"day-{i}-rahu-vasa-count", len(almanac_day.rahu_vasa))
            put(f"day-{i}-punya-kala-count", len(almanac_day.punya_kala))
            put(f"day-{i}-maha-punya-kala-count", len(almanac_day.maha_punya_kala))
            limbs: list[tuple[str, list[Any]]] = [
                ("tithi", list(almanac_day.tithi)),
                ("nakshatra", list(almanac_day.nakshatra)),
                ("yoga", list(almanac_day.yoga)),
                ("karana", list(almanac_day.karana)),
                ("varjyam", list(almanac_day.varjyam)),
                ("nakshatra-shool", list(almanac_day.nakshatra_shool)),
                ("chandra-vasa", list(almanac_day.chandra_vasa)),
                ("chandrashtama", list(almanac_day.chandrashtama)),
                ("amrit-kalam", list(almanac_day.amrit_kalam)),
                ("agni-vasa", list(almanac_day.agni_vasa)),
                ("ashubha-yoga", list(almanac_day.ashubha_yogas)),
                ("bhadra-vasa", list(almanac_day.bhadra_vasa)),
                ("shiva-vasa", list(almanac_day.shiva_vasa)),
                ("named-panchaka", list(almanac_day.named_panchaka)),
                ("rahu-vasa", list(almanac_day.rahu_vasa)),
                ("punya-kala", list(almanac_day.punya_kala)),
                ("maha-punya-kala", list(almanac_day.maha_punya_kala)),
            ]
            for name, spans in limbs:
                for j, span in enumerate(spans):
                    put(f"day-{i}-{name}-{j}", span.member.full_key)
                    put(f"day-{i}-{name}-{j}-whole-from", span.whole.from_jd)
                    put(f"day-{i}-{name}-{j}-inside-to", span.inside.to_jd)
                    put(f"day-{i}-{name}-{j}-sunrises", span.sunrises.key)
                    put(
                        f"day-{i}-{name}-{j}-ends",
                        f"{span.ends.ghati}-{span.ends.pala}-{span.ends.vipala}",
                    )
            for j, kaala in enumerate(almanac_day.kaalas):
                put(f"day-{i}-kaala-{j}", kaala.kaala.full_key)
                put(f"day-{i}-kaala-{j}-from", kaala.at.from_jd)
            horas = almanac_day.horas
            put(f"day-{i}-hora-0-lord", horas[0].lord.full_key)
            put(f"day-{i}-hora-0-start", horas[0].start)
            put(f"day-{i}-hora-23-lord", horas[-1].lord.full_key)
            choghadiya = almanac_day.choghadiya
            put(f"day-{i}-choghadiya-0", choghadiya[0].choghadiya.full_key)
            put(f"day-{i}-choghadiya-0-daytime", choghadiya[0].daytime)
            muhurtas = almanac_day.muhurtas
            put(f"day-{i}-muhurta-0-from", muhurtas[0].at.from_jd)
            put(f"day-{i}-muhurta-last-daylight", muhurtas[-1].daylight)
            daylight = sum(1 for muhurta in muhurtas if muhurta.daylight)
            put(
                f"day-{i}-durmuhurtas",
                " ".join(
                    f"D{k + 1}" if muhurta.daylight else f"N{k + 1 - daylight}"
                    for k, muhurta in enumerate(muhurtas)
                    if muhurta.durmuhurta
                ),
            )
            for j, event in enumerate(almanac_day.moon_events):
                put(f"day-{i}-moon-{j}-kind", "RISE" if event.rise else "SET")
                put(f"day-{i}-moon-{j}-instant", event.instant)
            for j, held in enumerate(almanac_day.muhurta_yogas):
                put(f"day-{i}-yoga-held-{j}", held.yoga.full_key)
                put(
                    f"day-{i}-yoga-held-{j}-cause",
                    "VARA_NAKSHATRA"
                    if held.tithi is None
                    else "VARA_TITHI_NAKSHATRA",
                )
                put(
                    f"day-{i}-yoga-held-{j}-tithi",
                    "none" if held.tithi is None else held.tithi.full_key,
                )

        # `almanac_day` is the range of one unwrapped, and must agree.
        one_day = geo.almanac.day(
            date=date(Calendar.GREGORIAN, 2024, 6, 17),
            place=place,
            utc_offset_seconds=20700,
        )
        put("almanac-single-agrees", one_day.day.sunrise == week.at(0).day.sunrise)

        # ── A muhurta search ──────────────────────────────────────────
        # Both rankings over 2024-11-25..27: the texts bar the windows
        # for different reasons and the baseline scores them; and a
        # thread ceremony, whose rules want grahas out of houses.
        native: MuhurtaNative = {"star": "ROHINI", "moonSign": "TAURUS", "lagna": "LEO"}
        searches: tuple[tuple[str, MuhurtaRequest], ...] = (
            ("raman", {"rules": "RAMAN_MARRIAGE", "ranking": "TEXTS"}),
            ("baseline", {"rules": "BASELINE_MARRIAGE", "ranking": "BASELINE"}),
            ("upanayana", {"rules": "RAMAN_UPANAYANA", "ranking": "TEXTS"}),
            ("griharambha", {"rules": "CHINTAMANI_GRIHARAMBHA", "ranking": "TEXTS"}),
            ("bratabandha", {"rules": "CHINTAMANI_UPANAYANA", "ranking": "TEXTS"}),
        )
        for name, search in searches:
            muhurta = geo.almanac.of(
                from_date=date(Calendar.GREGORIAN, 2024, 11, 25),
                to_date=date(Calendar.GREGORIAN, 2024, 11, 27),
                place=place,
                utc_offset_seconds=20700,
                muhurta={**search, "native": native, "daysWithWindows": 3, "most": 12},
            ).muhurta
            assert muhurta is not None
            put_muhurta(f"muhurta-{name}", muhurta)

        # ── Festivals ─────────────────────────────────────────────────
        # The shipped pack, the pack amended by a rule of the consumer's
        # own (Lakshmi puja on whichever day holds the new moon at
        # sunrise), and the Nepal pack with a following rule of the
        # consumer's own (two days after Lakshmi puja), over
        # 2024-10-10..11-03.
        own_rule: FestivalRule = {
            "key": "LAKSHMI_PUJA",
            "source": "the tithi at sunrise",
            "month": "masa.ASHWINA",
            "tithi": "tithi.AMAVASYA",
            "at": {"window": "SUNRISE"},
            "decide": [],
            "otherwise": "LATER",
        }
        # Two dated rules: the first of Kartik, and October's last Sunday.
        own_dated: tuple[DatedRule, ...] = (
            {
                "key": "KARTIK_FIRST",
                "source": "the first of Kartik",
                "civilDate": {"calendar": "calendar.BIKRAM_SAMBAT", "month": 7, "day": 1},
            },
            {
                "key": "LAST_SUNDAY",
                "source": "October's last Sunday",
                "civilWeekday": {"calendar": "calendar.GREGORIAN", "month": 10, "weekday": "vara.RAVIVARA", "nth": -1},
            },
        )
        # A rule kept on the tenth of Rabi II by the tabular Hijri
        # calendar, asked with the calendar moved a day toward a sighting.
        own_hijri: DatedRule = {
            "key": "RABI_II_TENTH",
            "source": "the tenth of Rabi II",
            "civilDate": {"calendar": "calendar.HIJRI_TABULAR", "month": 4, "day": 10},
        }
        own_following: FollowingRule = {
            "key": "TWO_AFTER",
            "source": "two days after Lakshmi puja",
            "after": "LAKSHMI_PUJA",
            "days": 2,
        }
        packs: tuple[tuple[str, FestivalRequest], ...] = (
            ("shipped", {"rules": "DHARMASINDHU"}),
            ("amended", {"rules": ["DHARMASINDHU", own_rule]}),
            ("nepal", {"rules": ["NEPAL", own_following]}),
            ("dated", {"rules": ["NEPAL", *own_dated]}),
            ("hijri", {"rules": [own_hijri], "hijriOffset": 1}),
            ("published", {"rules": "DHARMASINDHU", "published": [PUBLISHED_SET]}),
            # Two festival groups: the Navaratra, whose span crosses the
            # range's first day, and Deepavali's three days.
            (
                "grouped",
                {
                    "rules": "DHARMASINDHU",
                    "groups": [
                        {
                            "key": "NAVARATRA",
                            "members": ["NAVARATRA_ARAMBHA", "MAHA_NAVAMI", "VIJAYA_DASHAMI"],
                            "main": "VIJAYA_DASHAMI",
                            "source": "a test",
                        },
                        {
                            "key": "DEEPAVALI",
                            "members": ["LAKSHMI_PUJA", "BALI_PRATIPADA", "YAMA_DWITIYA"],
                            "main": "LAKSHMI_PUJA",
                            "source": "a test",
                        },
                    ],
                },
            ),
        )
        # The shipped pack is asked of the lean call, the others of the
        # almanac's: the two answer alike, so the report cannot tell.
        for name, pack in packs:
            if name == "shipped":
                festivals = geo.almanac.festivals(
                    from_date=date(Calendar.GREGORIAN, 2024, 10, 10),
                    to_date=date(Calendar.GREGORIAN, 2024, 11, 3),
                    place=place,
                    utc_offset_seconds=20700,
                    festivals=pack,
                )
            else:
                asked = geo.almanac.of(
                    from_date=date(Calendar.GREGORIAN, 2024, 10, 10),
                    to_date=date(Calendar.GREGORIAN, 2024, 11, 3),
                    place=place,
                    utc_offset_seconds=20700,
                    festivals=pack,
                ).festivals
                assert asked is not None
                festivals = asked
            put_festivals(f"festivals-{name}", festivals)
        # A month the test provider's 2023 doubles: a monthly rule kept in
        # its adhika month says which month rule placed it (SR-93).
        doubled = geo.almanac.festivals(
            from_date=date(Calendar.GREGORIAN, 2023, 8, 20),
            to_date=date(Calendar.GREGORIAN, 2023, 9, 10),
            place=place,
            utc_offset_seconds=20700,
            festivals={"rules": "DHARMASINDHU"},
        )
        put_festivals("festivals-malamasa", doubled)
        # `festivals.observer` (festival-traditions.md): the Vaishnava's
        # Ekadashi alone of Dharmasindhu's three, by the setting alone.
        with teistro.context(
            profile="parashari-classical",
            test_provider=True,
            settings={"festivals": {"observer": "VAISHNAVA"}},
        ) as vaishnava:
            kept = vaishnava.almanac.festivals(
                from_date=date(Calendar.GREGORIAN, 2024, 10, 10),
                to_date=date(Calendar.GREGORIAN, 2024, 11, 3),
                place=place,
                utc_offset_seconds=20700,
                festivals={"rules": "DHARMASINDHU"},
            )
            put(
                "festivals-observer",
                ",".join(f"{f.rule} {f.day.month}-{f.day.day}" for f in kept.ekadashis),
            )

        # The lunar years over 2024-03-20..04-20, which holds a Chaitra
        # Shukla Pratipada: two years, their bounds and their Jovian years.
        lunar = geo.almanac.of(
            from_date=date(Calendar.GREGORIAN, 2024, 3, 20),
            to_date=date(Calendar.GREGORIAN, 2024, 4, 20),
            place=place,
            utc_offset_seconds=20700,
            years=True,
        ).years
        assert lunar is not None
        put("years-count", len(lunar.value))
        put("years-hash", lunar.provenance.content_hash)
        for k, year in enumerate(lunar.value):
            put(
                f"years-{k}",
                " ".join(
                    (
                        year.samvatsara.full_key,
                        year.count,
                        str(year.vikrama),
                        str(year.shaka),
                        str(year.kali),
                        str(year.vira_nirvana),
                        number(year.opened),
                        number(year.began),
                        number(year.ended),
                        "-" if year.lupta is None else year.lupta.full_key,
                    )
                ),
            )
            put(
                f"years-{k}-jovian",
                listed(f"{j.member.full_key}:{j.count}:{number(j.from_)}" for j in year.jovian),
            )
            put(
                f"years-{k}-rulers",
                listed(
                    f"{r.office.full_key}:{number(r.event)}:"
                    + ",".join(f"{d.rule.full_key}={d.lord.full_key}" for d in r.readings)
                    for r in year.rulers
                ),
            )

        # The Nepal Sambat dates over 2024-10-30..11-03, which holds
        # Kartika's new moon, where the year turns.
        nepal_sambat = geo.almanac.of(
            from_date=date(Calendar.GREGORIAN, 2024, 10, 30),
            to_date=date(Calendar.GREGORIAN, 2024, 11, 3),
            place=place,
            utc_offset_seconds=20700,
            nepal_sambat=True,
        ).nepal_sambat
        assert nepal_sambat is not None
        put("nepal-sambat-hash", nepal_sambat.provenance.content_hash)
        put(
            "nepal-sambat",
            listed(f"{d.year}:{d.month}:{d.kind.key}:{d.paksha.full_key}:{d.day}" for d in nepal_sambat.value),
        )

        # The day's sky over two days, at an hour's step.
        day_skies = geo.almanac.of(
            from_date=date(Calendar.GREGORIAN, 2024, 10, 30),
            to_date=date(Calendar.GREGORIAN, 2024, 10, 31),
            place=place,
            utc_offset_seconds=20700,
            sky=True,
            sky_step_minutes=60,
        ).sky
        assert day_skies is not None
        put("day-sky-hash", day_skies.provenance.content_hash)
        put(
            "day-sky",
            listed(
                f"{d.sun.state}:{len(d.sun.track)}:{d.moon.state}:{len(d.moon.track)}"
                for d in day_skies.value
            ),
        )

        put_rashifal(geo, place)
        put_pakshi(geo)
        put_research(geo)
        put_rites(geo)

    # ── The Black Moon Lilith ─────────────────────────────────────────
    # The osculating apogee of two charts over the built-in sky, which the
    # test provider cannot place: every column moves, and a wrong stride
    # shows (`03-design/lilith.md`).
    with teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as builtin:
        lilith_charts = builtin.chart.found_many(
            instants=[2451545.0, 2460676.5],
            place=place,
            utc_offset_seconds=20700,
            lilith=Lilith.OSCULATING,
        )
        for k, chart in enumerate(lilith_charts):
            put(f"lilith-{k}", lilith_line(chart.lilith))

    # ── The zones ───────────────────────────────────────────────────
    # A signed one-zone pack of an imagined release, so a provenance naming
    # it can only have come from the pack (`03-design/zone-packs.md`).
    def zones_line(zones: ZoneDatabase) -> str:
        return f"{zones.source} {zones.version} {zones.zones} {zones.bundled}"

    # Both packs, signed by the gate over this build's sky
    # (`03-design/change-packs.md`): each loaded and named, and a day read
    # from them the day computed.
    packs_at = pathlib.Path(os.environ["TEISTRO_PARITY_PACKS"])
    publisher = (packs_at / "publisher.key").read_bytes()

    def signed_pack(pack: str, signature: str) -> tuple[bytes, bytes, bytes]:
        return (packs_at / f"{pack}.pack").read_bytes(), (packs_at / f"{signature}.sig").read_bytes(), publisher

    def pack_day(sky: Context) -> str:
        day = sky.almanac.day(date=date(Calendar.GREGORIAN, 2026, 11, 1), place=place, utc_offset_seconds=20700)
        return day.provenance.content_hash

    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as computed, teistro.context(
        profile="nepali-drik", ephemeris=Ephemeris.BUILTIN
    ) as packed:
        try:
            put("packs-swapped", packed.almanac.load_change_pack(*signed_pack("change", "sunrise")).hash)
        except TeistroError as error:
            put("packs-swapped", f"refused {error.field}")
        change = packed.almanac.load_change_pack(*signed_pack("change", "change"))
        put("packs-change", f"{change.run.from_jd} {change.run.to_jd} {change.sky} {change.hash}")
        suns = packed.almanac.load_sunrise_pack(*signed_pack("sunrise", "sunrise"))
        put("packs-sunrise", f"{suns.run.from_jd} {suns.run.to_jd} {suns.places} {suns.sky} {suns.hash}")
        put("packs-day", "as computed" if pack_day(packed) == pack_day(computed) else "another day")

    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as zoned:
        put("time-zone-database", zones_line(zoned.time.zone_database()))
        # Two Kathmandu noons on its zone, before the pack replaces the
        # database: 1985 on +05:30 and 2026 on +05:45, each chart its own.
        zoned_charts = zoned.chart.found_many(
            instants=[2446217.770833, 2461192.760417],
            place=place,
            zone=iana_zone("Asia/Kathmandu"),
        )
        stated = zoned_charts.provenance.time.clock
        assert stated is not None
        offsets = " ".join(str(zoned_charts.at(k).utc_offset_seconds) for k in range(len(zoned_charts)))
        put("chart-in-zone", f"{offsets} {stated.offset} {stated.tzdb_version}")
        held_packs = (zoned.almanac.change_pack(), zoned.almanac.sunrise_pack())
        put("almanac-packs-held", " ".join("none" if held is None else held.hash for held in held_packs))
        loaded = zoned.time.load_zones(
            '{"format":"teistro.zones/1","version":"2099a","zones":{"Asia/Kathmandu":"VFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAQAAAAEAAAAAAAAAVFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAAAAAwAAABD/////ofJ9hAAAAAAeGDCoAQIAAE/8AAAAAE1YAAQAAFDcAApMTVQAKzA1MzAAKzA1NDUACjwrMDU0NT4tNTo0NQo="},"links":{"Asia/Katmandu":"Asia/Kathmandu"}}'.encode(),
            bytes.fromhex("73a4a729d2d30fdf174da7411bf20d8ff297231d816d0004b7435b6e7b70449d2e128616f7fb7cdcb2d6d0aecab2e1a287f806da782520c99bfe770dd0b9b406"),
            bytes.fromhex("ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c"),
            at_least="2099a",
        )
        put("time-zone-pack", zones_line(loaded))
        first_of_november = date(Calendar.GREGORIAN, 2026, 11, 1)
        clock = zoned.almanac.in_zone(
            from_date=first_of_november,
            to_date=first_of_november,
            place=place,
            zone=iana_zone("Asia/Kathmandu"),
        ).provenance.time.clock
        assert clock is not None
        put("almanac-in-zone", f"{clock.offset} {clock.abbreviation} {clock.tzdb_version}")
        changes = zoned.almanac.changes(
            {
                "first": {"year": 2026, "month": 11, "day": 1},
                "last": {"year": 2026, "month": 11, "day": 2},
                "latitudeDeg": place.latitude_deg,
                "longitudeDeg": place.longitude_deg,
                "altitudeM": place.altitude_m,
                "utcOffsetSeconds": 20700,
            }
        )
        first_change = changes.points[0]
        put(
            "almanac-changes",
            f"{len(changes.points)} {first_change.kind} {first_change.from_key} {first_change.to_key}",
        )
        # November 2026's calendar cells (`03-design/month-cells.md`).
        cells = zoned.almanac.cells(
            {
                "first": {"year": 2026, "month": 11, "day": 1},
                "last": {"year": 2026, "month": 11, "day": 30},
                "latitudeDeg": place.latitude_deg,
                "longitudeDeg": place.longitude_deg,
                "altitudeM": place.altitude_m,
                "utcOffsetSeconds": 20700,
            }
        ).cells
        put(
            "almanac-cells",
            " ".join(
                [
                    str(len(cells)),
                    cells[0].tithi.full_key,
                    cells[0].kind,
                    str(sum(1 for cell in cells if cell.kind == "KSHAYA")),
                    str(sum(1 for cell in cells if cell.kind == "VRIDDHI")),
                    str(sum(len(cell.ends) for cell in cells)),
                ]
            ),
        )

    # ── The eclipses ──────────────────────────────────────────────────
    # September 2025 at Kathmandu over the built-in sky, which the test
    # provider cannot complete: a total lunar eclipse seen whole and a
    # partial solar one the place does not see (`03-design/eclipses.md`).
    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as builtin:
        eclipses = builtin.almanac.of(
            from_date=date(Calendar.GREGORIAN, 2025, 9, 1),
            to_date=date(Calendar.GREGORIAN, 2025, 9, 30),
            place=place,
            utc_offset_seconds=20700,
            eclipses=True,
        ).eclipses
    assert eclipses is not None

    # ── The moonrise convention ───────────────────────────────────────
    # Kathmandu on 5 January 2026 over the built-in sky under nepali-drik
    # (SR-102, SR-113): the day opens at the disc's centre with refraction
    # while the Moon rises by the upper limb; then the Moon asked for the
    # centre too, and both under the horizon model's refracted dip.
    for name, moon_settings in (
        ("own", {}),
        ("centre", {"day": {"moonrise": {"kind": "NAMED", "which": "CENTRE_REFRACTION"}}}),
        ("dipped", {"day": {"horizon": {"dip": "REFRACTED"}}}),
    ):
        with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN, settings=moon_settings) as builtin:
            moon_day = next(iter(builtin.almanac.of(
                from_date=date(Calendar.GREGORIAN, 2026, 1, 5),
                to_date=date(Calendar.GREGORIAN, 2026, 1, 5),
                place=place,
                utc_offset_seconds=20700,
            )))
            first_rise = next((event.instant for event in moon_day.moon_events if event.rise), 0.0)
            put(f"moonrise-{name}", f"{number(moon_day.day.sunrise)} {number(first_rise)}")

    # ── The sky view ──────────────────────────────────────────────────
    # Kathmandu at 18:00 UTC on 31 October 2026 over the built-in sky
    # (`03-design/sky-view.md`): the hash, each list's length, the Moon and
    # the ascendant.
    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as builtin:
        sky_view = builtin.almanac.sky_view(place=place, at=2461345.25)
    put("sky-view-hash", sky_view.provenance.content_hash)
    put(
        "sky-view-count",
        f"{len(sky_view.value.grahas)} {len(sky_view.value.stars)} {len(sky_view.value.ecliptic)} {len(sky_view.value.horizon)}",
    )
    sky_moon = sky_view.value.graha(Graha.MOON)
    assert sky_moon is not None
    put(
        "sky-view-moon",
        f"{number(sky_moon.altitude_deg)} {number(sky_moon.refracted_altitude_deg)} {number(sky_moon.azimuth_deg)}",
    )
    sky_ascendant = next(point for point in sky_view.value.ecliptic if point.kind == "ASCENDANT")
    put("sky-view-ascendant", f"{number(sky_ascendant.longitude_deg)} {number(sky_ascendant.azimuth_deg)}")

    # ── The sky pose ──────────────────────────────────────────────────
    # The same sky through a phone's camera facing east-south-east, tipped
    # up and turned (`03-design/sky-pose.md`): the hash, the vertical
    # field, how many of each list are in view, the Moon's placement and
    # the ascendant's.
    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as builtin:
        sky_pose = builtin.almanac.sky_pose(
            place=place,
            at=2461345.25,
            pose=DevicePose(azimuthDeg=100, altitudeDeg=25, rollDeg=-12, horizontalFovDeg=66, aspectRatio=0.5625),
        )
    put("sky-pose-hash", sky_pose.provenance.content_hash)
    put("sky-pose-vertical", number(sky_pose.value.vertical_fov_deg))
    pose_screen = sky_pose.value.screen

    def in_view(placements: Sequence[ScreenPlacement]) -> int:
        return sum(1 for one in placements if one.in_view)

    def placement(one: ScreenPlacement) -> str:
        x = "null" if one.x is None else number(one.x)
        y = "null" if one.y is None else number(one.y)
        return f"{str(one.in_view).lower()} {x} {y} {number(one.off_axis_deg)}"

    put(
        "sky-pose-in-view",
        f"{in_view(pose_screen.grahas)} {in_view(pose_screen.stars)} "
        f"{in_view(pose_screen.ecliptic)} {in_view(pose_screen.horizon)}",
    )
    moon_at = next(i for i, one in enumerate(sky_pose.value.sky.grahas) if one.graha == Graha.MOON)
    put("sky-pose-moon", placement(pose_screen.grahas[moon_at]))
    rising = sky_pose.value.ascendant()
    assert rising is not None
    put("sky-pose-ascendant", placement(rising[1]))

    # ── The panchanga's own longitudes ────────────────────────────────
    # Two instants in Kathmandu over the built-in sky
    # (`03-design/panchanga-reach.md` §3): the hash, then each instant's
    # Sun, Moon, elongation and yoga sum, and its tithi, nakshatra and yoga.
    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as builtin:
        limb_angles = builtin.almanac.limb_angles(place=place, instants=[2461345.25, 2461360.5])
    put("limb-angles-hash", limb_angles.provenance.content_hash)
    put("limb-angles-count", str(len(limb_angles.value)))
    for n, angles in enumerate(limb_angles.value):
        put(
            f"limb-angles-{n}",
            f"{number(angles.sun_deg)} {number(angles.moon_deg)} {number(angles.elongation_deg)} "
            f"{number(angles.yoga_deg)} {angles.tithi().key} {angles.nakshatra().key} {angles.yoga().key}",
        )

    # ── The season's blackouts ────────────────────────────────────────
    # Chaturmas, the malmas and Kharmas over 2026 by `nepali-drik`, days
    # read at +05:45 (`03-design/panchanga-reach.md` §2): the hash, then
    # each blackout's kind and bounds.
    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as builtin:
        season = builtin.almanac.blackouts(
            from_date=date(Calendar.GREGORIAN, 2026, 1, 1),
            to_date=date(Calendar.GREGORIAN, 2026, 12, 31),
            utc_offset_seconds=20700,
            kinds=["CHATURMAS", "ADHIKA_MASA", "KHARMAS"],
        )
    put("blackouts-hash", season.provenance.content_hash)
    put("blackouts-count", str(len(season.value)))
    for n, closed in enumerate(season.value):
        put(f"blackouts-{n}", f"{closed.kind.key} {number(closed.at.from_jd)} {number(closed.at.to_jd)}")

    # ── The settings explained and compared ───────────────────────────
    # `nepali-drik` with the node patched per call, every knob explained,
    # and the knobs on which the committee's profile and `nepali-drik`
    # part (`03-design/settings-and-profiles.md` §3.5).
    with teistro.context(profile="nepali-drik") as drik:
        with drik.with_settings({"frame": {"node": "MEAN"}}) as mean:
            explained = mean.explain_settings()
        by_name = {one["knob"]: one for one in explained["knobs"]}
        settings_node, settings_centre = by_name["frame.node"], by_name["frame.centre"]
        cited = sum(1 for one in explained["knobs"] if one["citation"] is not None)
        put(
            "settings-explain",
            f"{len(explained['knobs'])} {cited} {settings_node['layer']} {settings_centre['layer']} "
            f"{settings_centre['profile'] or '-'}",
        )
        put("settings-explain-hash", explained["settingsHash"])
        put("settings-explain-effect", settings_node["effect"])
        with teistro.context(profile="nepali-committee") as committee:
            parted = committee.diff_settings(drik)
        put("settings-diff", ",".join(f"{one['knob']}:{one['moves']}" for one in parted["knobs"]))

    # The range as data (SR-136).
    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as range_sky:
        range_answer = range_sky.coverage()
    range_span, range_table = range_answer["ephemeris"], range_answer["bikramSambat"]

    def range_day(day: Any) -> str:
        return f"{day['year']}-{day['month']:02d}-{day['day']:02d}"

    put(
        "coverage",
        f"{range_day(range_span['first'])} {range_day(range_span['last'])} "
        f"{range_table['firstYear']} {range_table['lastYear']} "
        f"{range_table['officialFirstYear']} {range_table['officialLastYear']} "
        + ",".join(f"{one['set']}:{'+'.join(str(y) for y in one['years'])}" for one in range_answer["holidays"]),
    )

    # ── The lagna table and the homa ahuti ────────────────────────────
    # 15 June 2025 at Kathmandu over the built-in sky, each sign's span
    # (`03-design/amrit-kalam-and-lagnas.md` §2) and each graha's share
    # (crux C751).
    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as builtin:
        lagna_day = builtin.almanac.day(
            date=date(Calendar.GREGORIAN, 2025, 6, 15),
            place=place,
            utc_offset_seconds=20700,
            lagnas=True,
            homa_ahuti=True,
        )
        rows: dict[str, list[tuple[str, Any]]] = {
            "lagnas": [(s.member.full_key, s) for s in lagna_day.lagnas],
            "homa-ahuti": [(s.member.full_key, s) for s in lagna_day.homa_ahuti],
        }
    put("lagnas-count", len(rows["lagnas"]))
    put("homa-ahuti-count", len(rows["homa-ahuti"]))
    for table_name, table in rows.items():
        for j, (table_member, span) in enumerate(table):
            put(
                f"{table_name}-{j}",
                " ".join(
                    (
                        table_member,
                        number(span.whole.from_jd),
                        number(span.whole.to_jd),
                        number(span.inside.from_jd),
                        number(span.inside.to_jd),
                    )
                ),
            )

    # ── The day's markers ─────────────────────────────────────────────
    # 11 June 2025 at Kathmandu over the built-in sky, the full Moon
    # passing from Jyeshtha in Scorpio to Mula
    # (`03-design/day-markers.md` §3): the members only.
    with teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as builtin:
        marked_day = builtin.almanac.of(
            from_date=date(Calendar.GREGORIAN, 2025, 6, 11),
            to_date=date(Calendar.GREGORIAN, 2025, 6, 11),
            place=place,
            utc_offset_seconds=20700,
            markers=True,
            gowri=True,
            velas=True,
            uncertainty=True,
        ).at(0)
        put("markers", " ".join(s.member.full_key for s in marked_day.markers))
        put("gowri", " ".join(p.gowri.full_key for p in marked_day.gowri))
        put("velas", " ".join(p.vela.full_key for p in marked_day.velas))
        band = marked_day.uncertainty
        assert band is not None
        put(
            "uncertainty.band",
            band.band.key,
        )
        # Each number its own line, so it is compared as a number.
        put("uncertainty.delta-t", number(band.delta_t_seconds))
        put("uncertainty.limbs", number_or_dash(band.limbs_seconds))
        put("uncertainty.sunrise", number_or_dash(band.sunrise_seconds))
        put("uncertainty.moonrise", number_or_dash(band.moonrise_seconds))

    # Ashwini's navatara chakra, every row `star:tara:round:special`
    # (`03-design/navatara-chakra.md`).
    put(
        "navatara",
        " ".join(
            f"{row.nakshatra.full_key}:{row.tara}:{row.cycle}:{row.special or '-'}"
            for row in ctx.almanac.navatara("ASHWINI")
        ),
    )

    # The gloss's 29 by 7 hastas under Muhurta Chintamani and Samarangana:
    # each quantity `QUANTITY:count`, the vyaya's kind, the tara, then each
    # clause `CLAUSE:holds` (`03-design/aayadi.md`).
    def aayadi(system: AayadiSystem, owner: str) -> str:
        reading = ctx.almanac.aayadi(system, 29, 7, owner=owner)
        return " ".join(
            [f"{reckoned.quantity}:{reckoned.count}" for reckoned in reading.quantities]
            + [f"vyaya:{'-' if reading.vyaya is None else reading.vyaya.full_key}", f"tara:{reading.tara or '-'}"]
            + [f"{judged.clause}:{str(judged.holds).lower()}" for judged in reading.clauses]
        )

    put("aayadi_chintamani", aayadi("CHINTAMANI", "ANURADHA"))
    put("aayadi_samarangana", aayadi("SAMARANGANA", "BHARANI"))

    def eclipse_moment(m: Optional[EclipseMoment]) -> str:
        return "-" if m is None else f"{number(m.at)}@{number(m.altitude_deg)}"

    def eclipse_seen(stretch: Optional[EclipseSeen]) -> str:
        return "-" if stretch is None else f"{number(stretch.from_)}..{number(stretch.to)}"

    put("eclipses-hash", eclipses.provenance.content_hash)
    put("eclipses-count", f"{len(eclipses.value.lunar)} {len(eclipses.value.solar)}")
    for k, lunar_eclipse in enumerate(eclipses.value.lunar):
        lunar_found, lunar_view = lunar_eclipse.eclipse, lunar_eclipse.here
        contacts = lunar_found.contacts
        put(
            f"eclipses-lunar-{k}",
            " ".join(
                (
                    lunar_found.kind.full_key,
                    lunar_found.shadow,
                    number(lunar_found.greatest),
                    number(lunar_found.gamma),
                    number(lunar_found.umbral_magnitude),
                    number(lunar_found.penumbral_magnitude),
                )
            ),
        )
        put(f"eclipses-lunar-{k}-contacts", " ".join(number_or_dash(at) for at in (contacts.p1, contacts.u1, contacts.u2, contacts.u3, contacts.u4, contacts.p4)))
        put(
            f"eclipses-lunar-{k}-here",
            " ".join([eclipse_moment(m) for m in (lunar_view.p1, lunar_view.u1, lunar_view.u2, lunar_view.greatest, lunar_view.u3, lunar_view.u4, lunar_view.p4)] + [eclipse_seen(lunar_view.seen), eclipse_seen(lunar_view.umbral_seen)]),
        )
        lunar_largest = lunar_view.seen_maximum
        put(
            f"eclipses-lunar-{k}-seen-maximum",
            " ".join(
                (
                    lunar_largest.why,
                    eclipse_moment(lunar_largest.moment),
                    number_or_dash(lunar_largest.umbral_magnitude),
                    number_or_dash(lunar_largest.penumbral_magnitude),
                )
            ),
        )
        put(f"eclipses-lunar-{k}-vedha", eclipse_seen(lunar_eclipse.vedha))
    for k, solar_eclipse in enumerate(eclipses.value.solar):
        solar_found, solar_view = solar_eclipse.eclipse, solar_eclipse.here
        put(
            f"eclipses-solar-{k}",
            " ".join(
                (
                    solar_found.kind.full_key,
                    number(solar_found.greatest),
                    number(solar_found.gamma),
                    number(solar_found.magnitude),
                    number(solar_found.point.latitude),
                    number(solar_found.point.longitude),
                )
            ),
        )
        put(
            f"eclipses-solar-{k}-here",
            "-"
            if solar_view is None
            else " ".join(
                [solar_view.kind.full_key, number(solar_view.magnitude), number(solar_view.obscuration)]
                + [eclipse_moment(m) for m in (solar_view.first, solar_view.second, solar_view.third, solar_view.fourth, solar_view.maximum)]
                + [eclipse_seen(solar_view.seen)]
            ),
        )
        solar_largest = None if solar_view is None else solar_view.seen_maximum
        put(
            f"eclipses-solar-{k}-seen-maximum",
            "-"
            if solar_largest is None
            else " ".join(
                (
                    solar_largest.why,
                    eclipse_moment(solar_largest.moment),
                    number_or_dash(solar_largest.magnitude),
                    number_or_dash(solar_largest.obscuration),
                )
            ),
        )
        put(f"eclipses-solar-{k}-vedha", eclipse_seen(solar_eclipse.vedha))

    # ── The surface's shape ───────────────────────────────────────────
    #
    # The lines above compare what the bindings ANSWER. These compare
    # where an operation LIVES: every key is the canonical
    # `area.operation` path, and the member each binding references
    # beside it is its own spelling of it. A binding that moved an
    # operation to another area, or renamed one, prints a key the others
    # do not and the gate fails -- which is what
    # `03-design/surface-areas.md` asks of this runner, and what
    # `check-parity` could not see before.
    #
    # Referenced rather than called, and referenced by attribute rather
    # than by `getattr`, so the strict type check reads them too.
    for path, member in (
        ("calendar.date_of", ctx.calendar.date_of),
        ("calendar.fixed_of", ctx.calendar.fixed_of),
        ("calendar.convert", ctx.calendar.convert),
        ("calendar.in_era", ctx.calendar.in_era),
        ("calendar.weekday_of", ctx.calendar.weekday_of),
        ("calendar.month_length", ctx.calendar.month_length),
        ("calendar.is_leap", ctx.calendar.is_leap),
        ("calendar.add", ctx.calendar.add),
        ("calendar.between", ctx.calendar.between),
        ("calendar.tibetan_year", ctx.calendar.tibetan_year),
        ("time.resolve", ctx.time.resolve),
        ("time.civil_of", ctx.time.civil_of),
        ("time.convert", ctx.time.convert),
        ("time.delta_t", ctx.time.delta_t),
        ("intl.locale", ctx.intl.locale),
        ("intl.render", ctx.intl.render),
        ("intl.has", ctx.intl.has),
        ("intl.transliterate", ctx.intl.transliterate),
        ("intl.entity", ctx.intl.entity),
        ("intl.messages", ctx.intl.messages),
        ("intl.load_pack", ctx.intl.load_pack),
        ("keys.id", ctx.keys.id),
        ("keys.name", ctx.keys.name),
        ("matching.naam", ctx.matching.naam),
        ("matching.band", ctx.matching.band),
        ("numerology.profile", ctx.numerology.profile),
        ("naming.syllables", ctx.naming.syllables),
        ("naming.read", ctx.naming.read),
        ("naming.check", ctx.naming.check),
        ("naming.of", ctx.naming.of),
        ("naming.load", ctx.naming.load),
        ("naming.suggest", ctx.naming.suggest),
        ("frame.canonical", ctx.frame.canonical),
        ("frame.pack", ctx.frame.pack),
        ("frame.unpack", ctx.frame.unpack),
        ("geo.load", ctx.geo.load),
        ("geo.resolve", ctx.geo.resolve),
        ("geo.search", ctx.geo.search),
        ("geo.reverse", ctx.geo.reverse),
        ("geo.names", ctx.geo.names),
        ("geo.place", ctx.geo.place),
        ("geo.list", ctx.geo.list),
        ("chart.layout", ctx.chart.layout),
        ("chart.found", ctx.chart.found),
        ("chart.found_many", ctx.chart.found_many),
        ("chart.rashifal", ctx.chart.rashifal),
        ("chart.rashifal_many", ctx.chart.rashifal_many),
        ("chart.disagreements", ctx.chart.disagreements),
        ("chart.mundane", ctx.chart.mundane),
        ("chart.relocated", ctx.chart.relocated),
        ("chart.astrocartography", ctx.chart.astrocartography),
        ("almanac.of", ctx.almanac.of),
        ("almanac.festivals", ctx.almanac.festivals),
        ("almanac.disagreements", ctx.almanac.disagreements),
        ("almanac.digest", ctx.almanac.digest),
        ("almanac.festival_calendar", ctx.almanac.festival_calendar),
        ("almanac.next", ctx.almanac.next),
        ("almanac.sentences", ctx.almanac.sentences),
        ("almanac.anniversaries", ctx.almanac.anniversaries),
        ("almanac.occurrences", ctx.almanac.occurrences),
        ("almanac.festivalPack", ctx.almanac.festival_pack),
        ("almanac.day", ctx.almanac.day),
        ("almanac.pakshi", ctx.almanac.pakshi),
        ("almanac.sankalpa", ctx.almanac.sankalpa),
        ("almanac.sankalpa_words", ctx.almanac.sankalpa_words),
        ("almanac.ashauch", ctx.almanac.ashauch),
        ("almanac.first_year", ctx.almanac.first_year),
        ("almanac.navatara", ctx.almanac.navatara),
        ("almanac.aayadi", ctx.almanac.aayadi),
        ("almanac.published_reasons", ctx.almanac.published_reasons),
        ("almanac.published_from_signed", ctx.almanac.published_from_signed),
        ("almanac.change_pack", ctx.almanac.change_pack),
        ("almanac.load_change_pack", ctx.almanac.load_change_pack),
        ("almanac.sunrise_pack", ctx.almanac.sunrise_pack),
        ("almanac.load_sunrise_pack", ctx.almanac.load_sunrise_pack),
        ("almanac.changes", ctx.almanac.changes),
        ("almanac.cells", ctx.almanac.cells),
        ("almanac.in_zone", ctx.almanac.in_zone),
        ("time.load_zones", ctx.time.load_zones),
        ("time.zone_database", ctx.time.zone_database),
        ("research.counts", ctx.research.counts),
        ("research.compare", ctx.research.compare),
        ("research.expected", ctx.research.expected),
        ("research.timed", ctx.research.timed),
        ("engine.names", ctx.engine.names),
        ("engine.signature", ctx.engine.signature),
        ("engine.call", ctx.engine.call),
        ("engine.call_json", ctx.engine.call_json),
        ("engine.manifest", ctx.engine.manifest),
        ("engine.manifest_json", ctx.engine.manifest_json),
        ("(root).engine", ctx.engine),
        ("(root).positions", ctx.positions),
        ("(root).profile", ctx.profile),
        ("(root).settings", ctx.settings),
        ("(root).settings_json", ctx.settings_json),
        ("(root).settings_hash", ctx.settings_hash),
        ("(root).dispose", ctx.close),
    ):
        put(f"surface.{path}", "missing" if member is None else "present")

    # A varga scheme the settings choose (`03-design/varga-schemes.md`):
    # Kashinatha's hora for the D2, and a consumer's broken row refused with
    # its field in the message.
    kashinatha = {"vargas": {"schemes": {"D2": {"kind": "NAMED", "which": "KASHINATHA"}}}}
    with teistro.context(test_provider=True, settings=kashinatha) as hora:
        hora_place = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        (hora_chart,) = hora.chart.found(
            instant=2451545.0, place=hora_place, utc_offset_seconds=20700, vargas=[Varga.D2]
        ).vargas
        for j, in_hora in enumerate(hora_chart.grahas):
            put(f"varga-scheme-kashinatha-graha-{j}", f"{in_hora.graha.full_key} {in_hora.at.sign.full_key}")
    broken = {
        "kind": "CUSTOM",
        "classifier": "ALL",
        "groups": [{"spans": {"spans": "EQUAL"}, "map": {"map": "LISTED", "signs": [0]}}],
    }
    try:
        teistro.context(test_provider=True, settings={"vargas": {"schemes": {"D9": broken}}}).close()
        put("varga-scheme-refused", False)
    except TeistroError as error:
        put("varga-scheme-refused", "vargas.schemes.D9.groups[0].map.signs" in error.message)

    for key in sorted(report):
        sys.stdout.write(f"{key}\t{report[key]}\n")
    ctx.close()


if __name__ == "__main__":
    main()
