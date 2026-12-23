"""The whole surface, end to end, against the real library.

Everything a consumer touches goes through the hand-written layer, which
is thin: what is really being tested is that the generated marshalling
puts a value into the C struct the library expects and reads the answer
back out of the one it filled.
"""

from __future__ import annotations

import dataclasses
import hashlib
import json
import os
import unittest
from typing import Any, Callable, Dict, List, Optional, Tuple, Union

from teistro import (
    ConsumerProfile,
    CellsRequest,
    SolarSeenMaximum,
    DevicePose,
    Detail,
    SankalpaRequest,
    BandRequest,
    BandWords,
    GunaBands,
    SankalpaWordsAnswer,
    SankalpaWordsRequest,
    decode_digest,
    ActivityRules,
    EkadashiRule,
    FestivalRule,
    FollowingRule,
    refuse_build,
    RuleDefinition,
    TermEntry,
    Air,
    CalendarDate,
    Context,
    nepal_official,
    Altitude,
    ComparedBirth,
    AshauchRequest,
    FirstYearRequest,
    decode_provenance,
    AvasthaSayanadi,
    DashaDefinition,
    RashiDashaDefinition,
    TajikaDrishti,
    TajikaYoga,
    UduDashaDefinition,
    VarsheshaChosen,
    YearYoga,
    Saham,
    SahamStrong,
    SahamWeak,
    DashaPhase,
    Nature,
    Balance,
    Body,
    Calendar,
    ChartFrame,
    ChartLayout,
    DashaSystem,
    Drawing,
    DrawnCell,
    Ekadhipatya,
    LayoutRow,
    Ephemeris,
    EphemerisProvider,
    Latitude,
    Leap,
    Lilith,
    Nakshatra,
    NakshatraBar,
    Observer,
    Plugin,
    Paya,
    Rashi,
    TithiClass,
    Samvatsara,
    AgniVasa,
    AshubhaYoga,
    Direction,
    Scale,
    Shodhana,
    Status,
    Teistro,
    PolarDay,
    TeistroError,
    MundaneEvent,
    Overflow,
    TimeScale,
    PlanRequest,
    Plans,
    AyurdayaRules,
    RasmiRules,
    ChakrayusRules,
    AshtakavargaAyusRules,
    RuleRequest,
    RulesReading,
    Theme,
    Varga,
    VimshopakaScoring,
    at,
    date,
    fixed_zone,
    iana_zone,
    tithi_month_number,
    intl,
    local_mean_zone,
    message_parts,
    message_warnings,
    when_unknown,
)
from teistro._ffi import Longitude
from teistro.catalogue import (
    Ayana,
    Gender,
    TibetanAnimal,
    TibetanElement,
    Ayanamsha,
    BrahmaOutcome,
    BrahmaRule,
    DayPart,
    Ephemeris,
    Era,
    Graha,
    LunarEclipseKind,
    Masa,
    MundaneKind,
    HouseSystem,
    ChartKind,
    MonthKind,
    PolarDayPolicy,
    PolarKind,
    Ritu,
    RulerDayRule,
    SolarEclipseKind,
    Star,
    Sunrise,
    Sunrises,
    Tithi,
    Vara,
    YearOffice,
)
from tests.support import LOCALE, PROFILE, WithLibrary, fixture


def _expected_engine() -> str:
    """The engine a plugged-in adapter should report.

    `TEISTRO_ADAPTER_ENGINE`, which `cargo xtask check-adapter` sets from
    the adapter's own manifest.
    """
    engine = os.environ.get("TEISTRO_ADAPTER_ENGINE")
    if not engine:
        raise AssertionError("set TEISTRO_ADAPTER_ENGINE to the engine the adapter reports")
    return engine


class TheLibrary(WithLibrary):
    def test_it_says_what_it_is(self) -> None:
        self.assertEqual(self.teistro.abi, 6)
        self.assertTrue(self.teistro.version)
        self.assertGreaterEqual(self.teistro.catalogue, 1)
        self.assertEqual(self.teistro.default_profile_id, "parashari-classical")

    def test_the_build_it_describes_is_the_one_it_is(self) -> None:
        build = self.teistro.build
        self.assertEqual(build.abi, self.teistro.abi)
        self.assertEqual(build.sdk, self.teistro.version)
        # A sanitizer gate runs this suite on its own build, and says so.
        self.assertEqual(build.sanitizer, os.environ.get("TEISTRO_SANITIZER", ""))
        self.assertTrue(build.target)
        self.assertTrue(build.commit)

    def test_a_sanitizer_build_is_loaded_only_when_acknowledged(self) -> None:
        asan = dataclasses.replace(self.teistro.build, sanitizer="address")
        for named in (True, False):
            refused = refuse_build(asan, named=named)
            self.assertIsNotNone(refused)
            self.assertIn("an address sanitizer build", refused or "")
        self.assertIsNone(refuse_build(asan, named=True, sanitizer="address"))
        self.assertIsNotNone(refuse_build(asan, named=True, sanitizer="thread"))
        thread = dataclasses.replace(asan, sanitizer="thread")
        self.assertIn("a thread sanitizer build", refuse_build(thread, named=True) or "")

    def test_a_library_of_another_build_is_not_loaded(self) -> None:
        build = dataclasses.replace(self.teistro.build, sanitizer="", optimised=True)
        self.assertIsNone(refuse_build(build, named=False))
        newer = dataclasses.replace(build, abi=build.abi + 1)
        self.assertIn(f"implements ABI {build.abi + 1}", refuse_build(newer, named=True) or "")
        other = dataclasses.replace(build, sdk="0.0.1")
        self.assertIn("the library is SDK 0.0.1", refuse_build(other, named=True) or "")
        # An unoptimised build is refused where it was only found.
        slow = dataclasses.replace(build, optimised=False)
        self.assertIn("an unoptimised build", refuse_build(slow, named=False) or "")
        self.assertIsNone(refuse_build(slow, named=True))

    def test_a_library_that_is_not_there_names_where_it_looked(self) -> None:
        with self.assertRaises(OSError):
            Teistro.open(path="/no/such/library.so")

    def test_the_canonical_frame_packs_and_unpacks(self) -> None:
        frame = self.teistro.canonical_frame
        bits = self.teistro.pack_frame(frame)
        again = self.teistro.unpack_frame(bits)
        self.assertEqual(again.centre, frame.centre)
        self.assertEqual(again.coordinates, frame.coordinates)
        self.assertEqual(self.teistro.pack_frame(again), bits)

    def test_the_frame_area_answers_as_the_free_functions_do(self) -> None:
        # The same three answers through the area a consumer with a
        # context reaches for, which is a different path to them.
        ctx = self.teistro.context(test_provider=True)
        try:
            frame = ctx.frame.canonical
            self.assertEqual(frame.centre, self.teistro.canonical_frame.centre)
            bits = ctx.frame.pack(frame)
            self.assertEqual(bits, self.teistro.pack_frame(frame))
            self.assertEqual(ctx.frame.unpack(bits).coordinates, frame.coordinates)
        finally:
            ctx.close()

    def test_a_fixed_day_and_a_julian_day_convert_both_ways(self) -> None:
        jd = self.teistro.julian_day_of_fixed(735702)
        self.assertGreater(jd, 2_400_000)
        fixed, fraction = self.teistro.fixed_of_julian_day(2457126.75)
        self.assertIsInstance(fixed, int)
        self.assertGreaterEqual(fraction, 0.0)
        self.assertLess(fraction, 1.0)


class AContext(WithLibrary):
    def setUp(self) -> None:
        self.ctx = self.teistro.context(
            profile=PROFILE, locale=LOCALE, test_provider=True
        )

    def tearDown(self) -> None:
        self.ctx.close()

    def test_the_almanac_entries_answer_and_refuse_by_their_own_names(self) -> None:
        # `record` reaches these through `record_answer`; each also has an
        # entry of its own, answered and refused here.
        inner = self.ctx.inner
        place = {"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400.0, "utcOffsetSeconds": 20700}
        day = {"year": 2026, "month": 12, "day": 1}
        calls: Dict[str, Tuple[Callable[[str], str], Dict[str, Any]]] = {
            "sun crossings": (inner.almanac_sun_crossings, {"first": day, "altitudesDeg": [-6.0], **place}),
            "limb details": (inner.almanac_limb_details, {"first": day, **place}),
            "range spans": (inner.almanac_range_spans, {"first": day, "kinds": ["RIKTA"], **place}),
            "sky state": (inner.almanac_sky_state, {"instants": [2461375.5], **place}),
            "day series": (inner.almanac_day_series, {"date": day, **place}),
        }
        for name, (call, request) in calls.items():
            with self.subTest(name):
                self.assertIn("value", json.loads(call(json.dumps(request))))
                with self.assertRaises(TeistroError):
                    call(json.dumps({**request, "latitudeDeg": 91.0}))

    def test_a_short_tag_finds_the_locale_it_means(self) -> None:
        with self.teistro.context(locale="ne", test_provider=True) as ctx:
            self.assertEqual(ctx.intl.locale, "ne-Deva-NP")
            self.assertEqual(ctx.intl.lookup_locale("sa"), "sa-Deva")
            self.assertEqual(ctx.intl.locale, "ne-Deva-NP")
            ctx.intl.locale = "hi"
            self.assertEqual(ctx.intl.locale, "hi-Deva-IN")
            for tag in ("de", "hi-Latn"):
                with self.assertRaises(TeistroError):
                    ctx.intl.lookup_locale(tag)
                with self.assertRaises(TeistroError):
                    ctx.intl.locale = tag
            self.assertEqual(ctx.intl.locale, "hi-Deva-IN")

    def test_a_tithi_says_its_number_in_the_month(self) -> None:
        self.assertEqual(tithi_month_number(Tithi.SHUKLA_PRATIPADA), 1)
        self.assertEqual(tithi_month_number(Tithi.PURNIMA), 15)
        self.assertEqual(tithi_month_number(Tithi.KRISHNA_PRATIPADA), 16)
        self.assertEqual(tithi_month_number(Tithi.AMAVASYA), 30)

    def test_a_day_says_the_clock_it_was_read_on(self) -> None:
        place = Observer(latitude_deg=Latitude(40.7128), longitude_deg=Longitude(-74.006), altitude_m=Altitude(10))
        first = date(Calendar.GREGORIAN, 2026, 10, 31)
        zone = iana_zone("America/New_York")
        zoned = self.ctx.almanac.in_zone(from_date=first, to_date=date(Calendar.GREGORIAN, 2026, 11, 2), place=place, zone=zone)
        self.assertEqual([day.utc_offset_seconds for day in zoned], [-14400, -18000, -18000])
        stated = self.ctx.almanac.of(from_date=first, to_date=first, place=place, utc_offset_seconds=20700)
        self.assertEqual([day.utc_offset_seconds for day in stated], [20700])
        digest = decode_digest(self.ctx.almanac.digest(first=first, place=place, zone=zone, days=3))
        self.assertEqual(list(digest.clock.utc_offset_seconds), [-14400, -18000, -18000])
        with self.assertRaises(TeistroError):
            self.ctx.almanac.digest(first=first, place=place, zone=zone, utc_offset_seconds=0, days=3)
        with self.assertRaises(TeistroError):
            self.ctx.almanac.digest(first=first, place=place, days=3)

    def test_an_older_profile_name_answers_as_the_profile_it_names(self) -> None:
        with self.teistro.context(profile="nepali-default", test_provider=True) as ctx:
            self.assertEqual(ctx.profile, "nepali-drik")
            self.assertEqual(ctx.settings_hash, self.ctx.settings_hash)

    def test_coverage_is_the_range_as_data(self) -> None:
        # SR-136: the dates every call answers, read rather than hard-coded.
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            coverage = ctx.coverage()
        with self.teistro.context(profile="nepali-committee") as bare:
            self.assertNotIn("ephemeris", bare.coverage())
        span = coverage["ephemeris"]
        self.assertEqual((span["first"]["year"], span["first"]["month"], span["first"]["day"]), (1800, 1, 1))
        self.assertEqual((span["last"]["year"], span["last"]["month"], span["last"]["day"]), (2399, 12, 31))
        self.assertLess(span["fromJd"], span["toJd"])
        self.assertLessEqual(coverage["bikramSambat"]["officialFirstYear"], 2083)
        self.assertEqual(coverage["holidays"][0], {"set": "NEPAL_GAZETTE", "years": list(range(2076, 2084))})

    def test_a_consumer_profile_is_named_explained_locked_and_checked(self) -> None:
        # SR-109: a profile of the caller's own, named like a shipped one.
        house: ConsumerProfile = {
            "schema": 1, "id": "house", "version": 2, "extends": "nepali-drik", "mark": "VERIFIED",
            "patch": {"frame": {"node": "TRUE"}},
            "citations": {"frame.node": {"text": "our editors", "reference": "style guide §2"}},
            "locks": ["frame.node"],
        }
        with self.teistro.context(profile="house", profiles=[house]) as ctx:
            self.assertEqual(ctx.profile, "house")
            node = ctx.explain_settings(["frame.node"])["knobs"][0]
            self.assertEqual((node["layer"], node["profile"], node["value"]), ("CONSUMER", "house", "TRUE"))
            self.assertEqual(node["citation"], {"text": "our editors", "reference": "style guide §2"})
            with self.assertRaises(TeistroError) as moved:
                ctx.with_settings({"frame": {"node": "MEAN"}})
            self.assertEqual(moved.exception.field, "settings.frame.node")
            checked = ctx.check_profile({**house, "id": "house.daily", "extends": "house", "patch": {}, "locks": []})
            self.assertEqual((checked["id"], checked["version"]), ("house.daily", 2))
            self.assertEqual(hashlib.sha256(checked["canonical"].encode()).hexdigest(), checked["hash"])
            with self.assertRaises(TeistroError) as breaks:
                ctx.check_profile({**house, "id": "house.daily", "extends": "house", "patch": {"frame": {"node": "MEAN"}}})
            self.assertEqual(breaks.exception.field, "profile.patch.frame.node")
        with self.assertRaises(TeistroError) as unknown:
            self.teistro.context(profiles=[{**house, "extends": "nowhere"}])
        self.assertEqual(unknown.exception.field, "options.profiles_json[0].extends")

    def test_explain_settings_names_each_layer_and_diff_settings_where_two_part(self) -> None:
        # The context's own patch is its layer, a per-call patch the request's.
        with self.teistro.context(
            profile=PROFILE, locale=LOCALE, test_provider=True, settings={"frame": {"node": "TRUE"}}
        ) as ctx, ctx.with_settings({"day": {"ghati_reckoning": "PROPORTIONAL"}}) as derived:
            explained = derived.explain_settings()
            knob = {one["knob"]: one for one in explained["knobs"]}
            self.assertEqual(explained["settingsHash"], derived.settings_hash)
            self.assertEqual(
                [knob[name]["layer"] for name in ("frame.node", "day.ghati_reckoning", "frame.centre", "output.precision")],
                ["CONTEXT", "REQUEST", "PROFILE", "ROOT"],
            )
            self.assertIsNone(knob["frame.node"]["citation"])
            self.assertEqual(knob["frame.centre"]["profile"], "nepali-drik")
            self.assertEqual(knob["frame.siddhanta"]["moves"], "SKY")
            self.assertIn("राहु", knob["frame.node"]["effect"])
            # SR-117: where a settings screen shows it, its values named, its rules and its measured size.
            node = knob["frame.node"]
            self.assertEqual((knob["frame.zodiac"]["tier"], knob["frame.precession"]["tier"]), ("BASIC", "EXPERT"))
            self.assertEqual(node["values"]["kind"], "CLOSED")
            self.assertEqual([one["key"] for one in node["values"]["choices"]], ["MEAN", "TRUE"])
            self.assertTrue(all(one["label"] and one["label"] != one["key"] for one in node["values"]["choices"]))
            self.assertIn("siddhanta-topocentric", knob["frame.centre"]["incompatible"])
            size = node["size"]
            assert size is not None
            self.assertEqual((size["unit"], size["value"]), ("ARCMIN", "TRUE"))
            self.assertGreater(size["largest"], size["typical"])
            self.assertIsNone(knob["output.precision"]["size"])
        # A shipped profile cites every knob, and a selection keeps the document's order.
        self.assertTrue(all(one["citation"] is not None for one in self.ctx.explain_settings()["knobs"]))
        chosen = self.ctx.explain_settings(["day.sunrise", "frame"])["knobs"]
        self.assertEqual([one["knob"] for one in chosen[:2]], ["frame.zodiac", "frame.ayanamsha"])
        with self.assertRaises(TeistroError) as refused:
            self.ctx.explain_settings(["frame.nod"])
        self.assertEqual(refused.exception.field, "knobs[0]")
        with self.assertRaises(TypeError):
            self.ctx.explain_settings("frame")

        with self.teistro.context(profile="nepali-committee") as committee, self.teistro.context(
            profile="nepali-drik"
        ) as drik:
            diff = committee.diff_settings(drik)
            self.assertEqual(diff["otherProfile"], "nepali-drik")
            self.assertEqual(
                [one["knob"] for one in diff["knobs"]],
                ["frame.ayanamsha", "frame.centre", "frame.siddhanta", "panchanga.lagna_table"],
            )
            self.assertEqual(committee.diff_settings(committee)["knobs"], [])

    def test_with_settings_derives_a_context_and_leaves_its_parent_as_it_was(self) -> None:
        place = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))

        def moon(ctx: Any) -> float:
            chart = ctx.chart.found(instant=2451545.0, place=place, utc_offset_seconds=20700)
            return float(next(g.longitude_deg for g in chart.grahas if g.graha == Graha.MOON))

        hash_before = self.ctx.settings_hash
        sidereal = moon(self.ctx)
        with self.ctx.with_settings({"frame": {"zodiac": "TROPICAL"}}, "en-Latn") as tropical:
            self.assertEqual(tropical.settings["frame"]["zodiac"], "TROPICAL")
            self.assertEqual(tropical.profile, PROFILE, "the parent's profile id is kept")
            self.assertEqual(tropical.intl.locale, "en-Latn")
            # A tropical Moon is the sidereal one plus the ayanamsha.
            self.assertGreater(abs(moon(tropical) - sidereal), 20.0)
            with self.teistro.context(
                profile=PROFILE, settings={"frame": {"zodiac": "TROPICAL"}}, test_provider=True
            ) as built:
                self.assertEqual(tropical.settings_hash, built.settings_hash)
            # A patch over a derived context is laid over its settings.
            with tropical.with_settings({"frame": {"node": "MEAN"}}) as mean:
                self.assertEqual(
                    (mean.settings["frame"]["zodiac"], mean.settings["frame"]["node"]),
                    ("TROPICAL", "MEAN"),
                )
        # The parent is unchanged.
        self.assertEqual(self.ctx.settings["frame"]["zodiac"], "SIDEREAL")
        self.assertEqual(self.ctx.settings_hash, hash_before)
        self.assertEqual(self.ctx.intl.locale, LOCALE)
        self.assertEqual(moon(self.ctx), sidereal)
        # A refusal names the knob under `settings`.
        with self.assertRaises(TeistroError) as refused:
            self.ctx.with_settings({"frame": {"nod": "MEAN"}})
        self.assertEqual(refused.exception.field, "settings.frame.nod")
        with self.assertRaises(TypeError):
            self.ctx.with_settings("frame")  # type: ignore[arg-type]

    def test_a_varga_scheme_the_settings_choose_places_the_chart(self) -> None:
        """Kashinatha's hora (Narasimha Rao 2003) chosen for the D2 puts
        each graha by its table, and a consumer's broken row is refused
        with its field in the message (`03-design/varga-schemes.md`)."""
        kashinatha = [(7, 0), (1, 6), (5, 2), (3, 4), (4, 3), (2, 5), (6, 1), (0, 7), (11, 8), (9, 10), (10, 9), (8, 11)]
        place = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.ctx.with_settings({"vargas": {"schemes": {"D2": {"kind": "NAMED", "which": "KASHINATHA"}}}}) as ctx:
            (hora,) = ctx.chart.found(instant=2451545.0, place=place, utc_offset_seconds=20700, vargas=[Varga.D2]).vargas
            self.assertEqual(hora.varga, Varga.D2)
            for placed in hora.grahas:
                self.assertEqual(placed.at.sign, Rashi(kashinatha[int(placed.at.rashi)][placed.at.part]))
        broken = {
            "kind": "CUSTOM",
            "classifier": "ALL",
            "groups": [{"spans": {"spans": "EQUAL"}, "map": {"map": "LISTED", "signs": [0]}}],
        }
        with self.assertRaises(TeistroError) as refused:
            self.ctx.with_settings({"vargas": {"schemes": {"D9": broken}}})
        self.assertIn("vargas.schemes.D9.groups[0].map.signs", refused.exception.message)

    def test_a_derived_context_outlives_its_parent(self) -> None:
        parent = self.teistro.context(profile=PROFILE, test_provider=True)
        derived = parent.with_settings({"frame": {"node": "MEAN"}})
        parent.close()
        self.assertEqual(derived.settings["frame"]["node"], "MEAN")
        derived.close()

    def test_it_carries_the_settings_it_was_asked_for(self) -> None:
        self.assertEqual(self.ctx.profile, PROFILE)
        self.assertEqual(self.ctx.intl.locale, LOCALE)
        self.assertEqual(len(self.ctx.settings_hash), 64)
        settings = self.ctx.settings
        self.assertIsInstance(settings, dict)
        self.assertIn("frame", settings)
        # The document round-trips as its own canonical JSON.
        self.assertEqual(json.loads(self.ctx.settings_json), settings)

    def test_a_pack_loads_and_lays_its_record_over_the_one_standing(self) -> None:
        # The fixture pack is the base locale's, so this context reads that
        # one: a record is a locale's, and loading into `en-Latn` does not
        # touch what `ne-Deva-NP` says of the same key.
        ctx = self.teistro.context(
            profile=PROFILE, locale="en-Latn", test_provider=True
        )
        try:
            before = ctx.intl.entity("graha.SUN")
            self.assertTrue(before.name, "the engine names the Sun")
            self.assertIsNone(before.forms.get("phala"))

            loaded = ctx.intl.load_pack(fixture("overlay.tpack"))
            self.assertEqual(loaded.entries, 1)
            self.assertEqual(loaded.replaced, 0, "nothing was thrown away")
            self.assertEqual(loaded.merged, 1, "the record kept what the pack lacked")
            self.assertEqual(loaded.locale, "en-Latn")
            self.assertEqual(len(loaded.sha256), 64)

            # A record's forms are an open set, so a form no locale of
            # `i18n/` carries is reached through `forms`.
            after = ctx.intl.entity("graha.SUN")
            self.assertEqual(after.forms["phala"], "a reading of the Sun")
            self.assertEqual(after.name, before.name)
            self.assertEqual(after.forms["name"], before.name)
        finally:
            ctx.close()

    def test_a_closed_context_refuses_rather_than_crashes(self) -> None:
        ctx = self.teistro.context(test_provider=True)
        ctx.close()
        with self.assertRaises(TeistroError) as caught:
            _ = ctx.profile
        self.assertEqual(caught.exception.status, Status.INVALID_ARG)
        ctx.close()  # closing twice is allowed

    def test_a_with_block_closes_it(self) -> None:
        with self.teistro.context(test_provider=True) as ctx:
            self.assertTrue(ctx.profile)
        with self.assertRaises(TeistroError):
            _ = ctx.profile


class TheCalendars(WithLibrary):
    def setUp(self) -> None:
        self.ctx = self.teistro.context(profile=PROFILE, locale=LOCALE)

    def tearDown(self) -> None:
        self.ctx.close()

    def test_independence_is_shravana_24_1869_in_the_indian_national_calendar(self) -> None:
        saka = self.ctx.calendar.convert(date(Calendar.GREGORIAN, 1947, 8, 15), Calendar.INDIAN_NATIONAL)
        self.assertEqual((saka.year, saka.month, saka.day), (1869, 5, 24))
        assert saka.era is not None
        self.assertEqual(saka.era.key, "SHAKA")

    def test_ekushey_is_8_falgun_1431_in_the_bangladeshi_calendar(self) -> None:
        ekushey = self.ctx.calendar.convert(date(Calendar.GREGORIAN, 2025, 2, 21), Calendar.BANGLADESHI)
        self.assertEqual((ekushey.year, ekushey.month, ekushey.day), (1431, 11, 8))
        assert ekushey.era is not None
        self.assertEqual(ekushey.era.key, "BENGALI")

    def test_17_august_2025_is_1_chingam_1201_in_the_malayalam_solar_calendar(self) -> None:
        chingam = self.ctx.calendar.convert(date(Calendar.GREGORIAN, 2025, 8, 17), Calendar.MALAYALAM_SOLAR)
        self.assertEqual((chingam.year, chingam.month, chingam.day), (1201, 1, 1))
        assert chingam.era is not None
        self.assertEqual(chingam.era.key, "KOLLAM")

    def test_18_october_2021_opens_aippasi_in_the_vakya_calendar_only(self) -> None:
        day = date(Calendar.GREGORIAN, 2021, 10, 18)
        vakya = self.ctx.calendar.convert(day, Calendar.TAMIL_VAKYA)
        self.assertEqual((vakya.calendar, vakya.year, vakya.month, vakya.day), (Calendar.TAMIL_VAKYA, 1943, 7, 1))
        drik = self.ctx.calendar.convert(day, Calendar.TAMIL_SOLAR)
        self.assertEqual((drik.year, drik.month, drik.day), (1943, 7, 2))

    def test_15_april_2025_opens_bhaskarabda_1432_in_the_assamese_calendar(self) -> None:
        bohag = self.ctx.calendar.convert(date(Calendar.GREGORIAN, 2025, 4, 15), Calendar.ASSAM_SOLAR)
        self.assertEqual((bohag.calendar, bohag.year, bohag.month, bohag.day), (Calendar.ASSAM_SOLAR, 1432, 1, 1))
        assert bohag.era is not None
        self.assertEqual(bohag.era.key, "BHASKARABDA")

    def test_the_first_of_ramadan_1446_is_1_march_2025_in_the_tabular_hijri_calendar(self) -> None:
        ramadan = self.ctx.calendar.convert(date(Calendar.GREGORIAN, 2025, 3, 1), Calendar.HIJRI_TABULAR)
        self.assertEqual((ramadan.year, ramadan.month, ramadan.day), (1446, 9, 1))
        assert ramadan.era is not None
        self.assertEqual(ramadan.era.key, "HIJRI")

    def test_the_tibetan_year_2000_began_with_a_leap_month_on_6_february(self) -> None:
        losar = self.ctx.calendar.convert(date(Calendar.GREGORIAN, 2000, 2, 6), Calendar.TIBETAN_PHUGPA)
        self.assertEqual((losar.year, losar.month, losar.day, losar.leap), (2000, 1, 1, Leap.MONTH))
        back = self.ctx.calendar.convert(date(Calendar.TIBETAN_PHUGPA, 2000, 1, 1, Leap.MONTH), Calendar.GREGORIAN)
        self.assertEqual((back.year, back.month, back.day), (2000, 2, 6))
        # A Gregorian date has no leap month to name.
        with self.assertRaises(TeistroError):
            self.ctx.calendar.convert(date(Calendar.GREGORIAN, 2000, 2, 6, Leap.MONTH), Calendar.JULIAN)

    def test_the_new_year_of_2072_bs_is_14_april_2015(self) -> None:
        bs = self.ctx.calendar.convert(date(Calendar.GREGORIAN, 2015, 4, 14), Calendar.BIKRAM_SAMBAT)
        self.assertEqual((bs.year, bs.month, bs.day), (2072, 1, 1))
        self.assertIsNotNone(bs.era)
        assert bs.era is not None
        self.assertEqual(bs.era.key, "VIKRAMA")
        self.assertEqual(bs.era_year, 2072)

    def test_a_date_round_trips_through_its_fixed_day(self) -> None:
        day = date(Calendar.GREGORIAN, 2015, 4, 14)
        fixed = self.ctx.calendar.fixed_of(day)
        again = self.ctx.calendar.date_of(Calendar.GREGORIAN, fixed)
        self.assertEqual((again.year, again.month, again.day), (2015, 4, 14))
        self.assertEqual(self.ctx.calendar.weekday_of(day), 2, "a Tuesday")

    def test_a_leap_year_and_a_month_length(self) -> None:
        self.assertTrue(self.ctx.calendar.is_leap(Calendar.GREGORIAN, 2024))
        self.assertFalse(self.ctx.calendar.is_leap(Calendar.GREGORIAN, 2023))
        self.assertEqual(self.ctx.calendar.month_length(Calendar.GREGORIAN, 2024, 2), 29)
        self.assertEqual(self.ctx.calendar.month_length(Calendar.GREGORIAN, 2023, 2), 28)

    def test_a_bikram_sambat_date_adds_and_an_age_is_counted(self) -> None:
        """A 32nd of Jestha a month on: a 31-day Ashadh's last day by
        default, the next month's first when carried, refused when rejected
        (`03-design/calendar-bikram-sambat.md` §11)."""
        jestha = date(Calendar.BIKRAM_SAMBAT, 2081, 2, 32)
        constrained = self.ctx.calendar.add(jestha, months=1)
        ashadh = self.ctx.calendar.month_length(Calendar.BIKRAM_SAMBAT, 2081, 3)
        self.assertEqual((constrained.month, constrained.day), (3, min(32, ashadh)))
        carried = self.ctx.calendar.add(jestha, months=1, overflow=Overflow.CARRY)
        self.assertEqual((carried.month, carried.day), (4, 32 - ashadh))
        with self.assertRaises(TeistroError) as refused:
            self.ctx.calendar.add(jestha, months=1, overflow=Overflow.REJECT)
        self.assertEqual(refused.exception.field, "day")
        born = date(Calendar.BIKRAM_SAMBAT, 2050, 2, 32)
        birthday = date(Calendar.BIKRAM_SAMBAT, 2082, 2, 31)
        age = self.ctx.calendar.between(born, birthday)
        self.assertEqual((age.years, age.months, age.days), (32, 0, 0))
        back = self.ctx.calendar.between(
            date(Calendar.BIKRAM_SAMBAT, 2081, 7, 10), date(Calendar.BIKRAM_SAMBAT, 2050, 1, 15)
        )
        self.assertEqual((back.years, back.months, back.days), (-31, -5, -26))

    def test_a_bikram_sambat_date_is_viewed_in_the_kirat_yele_sambat(self) -> None:
        """SR-96: 15 January 2026 was Magh 1, 2082 BS, the first day of
        Kirati Sambat 5086 (Kantipur); the day before closed 5085;
        `calendars.kirat_yele` chooses Regmi's epoch from Yalambar; an era
        the Bikram Sambat cannot give is refused by its field."""

        def bs(ctx: Context, year: int, month: int, day: int) -> CalendarDate:
            return ctx.calendar.convert(date(Calendar.GREGORIAN, year, month, day), Calendar.BIKRAM_SAMBAT)

        magh = bs(self.ctx, 2026, 1, 15)
        self.assertEqual((magh.year, magh.month, magh.day), (2082, 10, 1))
        yele = self.ctx.calendar.in_era(magh, Era.KIRAT_YELE)
        self.assertEqual(
            (yele.era, yele.era_year, yele.year, yele.month, yele.day),
            (Era.KIRAT_YELE, 5086, 2082, 10, 1),
        )
        self.assertEqual(self.ctx.calendar.in_era(bs(self.ctx, 2026, 1, 14), Era.KIRAT_YELE).era_year, 5085)
        self.assertEqual(self.ctx.calendar.in_era(magh, Era.VIKRAMA).era_year, 2082)
        regmi = self.teistro.context(profile=PROFILE, settings={"calendars": {"kirat_yele": "YALAMBAR"}})
        try:
            self.assertEqual(regmi.calendar.in_era(magh, Era.KIRAT_YELE).era_year, 3805)
        finally:
            regmi.close()
        with self.assertRaises(TeistroError) as refused:
            self.ctx.calendar.in_era(magh, Era.HIJRI)
        self.assertEqual(refused.exception.field, "era")

    def test_a_month_the_calendar_does_not_have_is_refused_by_field(self) -> None:
        with self.assertRaises(TeistroError) as caught:
            self.ctx.calendar.fixed_of(date(Calendar.GREGORIAN, 2015, 13, 1))
        self.assertNotEqual(caught.exception.status, Status.OK)
        self.assertTrue(str(caught.exception))


class Time(WithLibrary):
    def setUp(self) -> None:
        self.ctx = self.teistro.context(profile=PROFILE, locale=LOCALE)

    def tearDown(self) -> None:
        self.ctx.close()

    def test_a_kathmandu_birth_time_resolves_with_its_metadata(self) -> None:
        civil = at(date(Calendar.GREGORIAN, 1986, 1, 1), hour=0, minute=20)
        resolved = self.ctx.time.resolve(civil, iana_zone("Asia/Kathmandu"))
        self.assertEqual(resolved.offset_seconds, 20700, "+05:45")
        self.assertGreater(resolved.instant_jd_utc, 2_446_000)
        self.assertTrue(resolved.time_known)
        self.assertTrue(resolved.tzdb_version)

    def test_an_unknown_time_is_refused_rather_than_guessed(self) -> None:
        # Under this profile an instant with no time of day has no
        # answer, and the boundary says so with the field and the choices
        # rather than picking one.
        with self.assertRaises(TeistroError) as caught:
            self.ctx.time.resolve(
                when_unknown(date(Calendar.GREGORIAN, 1986, 1, 1)),
                iana_zone("Asia/Kathmandu"),
            )
        error = caught.exception
        self.assertEqual(error.field, "time")
        self.assertIn("NOON", error.hint)

    def test_an_instant_reads_back_as_the_civil_time_it_was(self) -> None:
        zone = iana_zone("Asia/Kathmandu")
        civil = at(date(Calendar.GREGORIAN, 1986, 1, 1), hour=0, minute=20)
        resolved = self.ctx.time.resolve(civil, zone)
        back, resolution = self.ctx.time.civil_of(
            resolved.instant_jd_utc, zone, Calendar.GREGORIAN
        )
        self.assertEqual(back.date.year, 1986)
        self.assertEqual(back.time.minute, 20)
        self.assertEqual(resolution.offset_seconds, resolved.offset_seconds)

    def test_the_other_two_kinds_of_zone(self) -> None:
        civil = at(date(Calendar.GREGORIAN, 2000, 1, 1), hour=12)
        self.assertEqual(self.ctx.time.resolve(civil, fixed_zone(3600)).offset_seconds, 3600)
        mean = self.ctx.time.resolve(civil, local_mean_zone(Longitude(85.324)))
        self.assertNotEqual(mean.offset_seconds, 0)

    def test_utc_to_tt_reads_the_leap_seconds(self) -> None:
        # `Scale` and not `TimeScale`: the time layer knows UTC and the
        # port does not, and the two enums agree on the ids they share, so
        # the wrong one would convert from the wrong scale in silence.
        converted = self.ctx.time.convert(2451544.5, Scale.UTC, Scale.TT)
        self.assertGreater(converted.jd, 2451544.5, "TT runs ahead of UTC")
        self.assertEqual(converted.delta_t_source.key, "LEAP_SECONDS")
        self.assertAlmostEqual(converted.delta_t_seconds, 64.184, places=3)

    def test_ut1_to_tt_is_the_delta_t_the_model_gives(self) -> None:
        # `delta_t` takes a UT1 instant, so the conversion it must agree
        # with is the one that starts on UT1 as well.
        converted = self.ctx.time.convert(2451544.5, Scale.UT1, Scale.TT)
        delta = self.ctx.time.delta_t(2451544.5)
        self.assertAlmostEqual(delta.seconds, converted.delta_t_seconds, places=6)
        self.assertEqual(delta.source, converted.delta_t_source)
        self.assertTrue(delta.source.key)


class Keys(WithLibrary):
    def setUp(self) -> None:
        self.ctx = self.teistro.context(profile=PROFILE, locale=LOCALE)

    def tearDown(self) -> None:
        self.ctx.close()

    def test_a_key_and_its_id_are_each_other(self) -> None:
        identifier = self.ctx.keys.id("graha.SUN")
        self.assertEqual(self.ctx.keys.name(identifier), "graha.SUN")

    def test_a_key_that_is_not_one_is_refused_with_a_suggestion(self) -> None:
        with self.assertRaises(TeistroError) as caught:
            self.ctx.keys.id("graha.SUNN")
        error = caught.exception
        self.assertNotEqual(error.status, Status.OK)
        self.assertIn("SUN", error.hint or error.message)

    def test_a_context_that_cannot_be_built_says_which_field_and_why(self) -> None:
        # No context exists to keep this refusal, so the record crosses
        # whole from the call that failed (ffi-abi-and-api-description.md
        # §6.1) — the same field and hint a context's refusal carries.
        with self.assertRaises(TeistroError) as caught:
            self.teistro.context(profile="vedic-classic")
        error = caught.exception
        self.assertEqual(error.status, Status.UNSUPPORTED)
        self.assertIn("no shipped profile `vedic-classic`", error.message)
        self.assertEqual(error.field, "profile")
        self.assertIn("parashari-classical", error.hint)
        with self.assertRaises(TeistroError) as caught:
            self.teistro.context(locale="xx-Latn")
        self.assertEqual(caught.exception.field, "locale")
        self.assertIn("ne-Deva-NP", caught.exception.hint)


class TheLocaleEngine(WithLibrary):
    def setUp(self) -> None:
        self.ctx = self.teistro.context(profile=PROFILE, locale=LOCALE)

    def tearDown(self) -> None:
        self.ctx.close()

    def test_a_message_renders_in_the_contexts_locale(self) -> None:
        rendered = self.ctx.intl.render(
            "sdk.reason.grahaInBhava",
            {"graha": {"$entity": "graha.JUPITER"}, "bhava": 7},
        )
        self.assertTrue(rendered.text)
        self.assertFalse(rendered.is_fallback, "the locale carries it")

    def test_the_typed_accessor_renders_the_same_message(self) -> None:
        typed = self.ctx.intl.messages.sdk.reason.graha_in_bhava(
            graha=intl.GrahaKey.JUPITER, bhava=7
        )
        loose = self.ctx.intl.render(
            "sdk.reason.grahaInBhava",
            {"graha": {"$entity": "graha.JUPITER"}, "bhava": 7},
        ).text
        self.assertEqual(typed, loose)

    def test_every_generated_accessor_reaches_a_named_entity_in_the_pack(self) -> None:
        # The generated tree under `messages`, walked to its leaves: every
        # group a property opens and every catalogued member's forms. A
        # member the en-Latn pack does not name fails here by its path,
        # rather than in a reader's hands.
        self.ctx.intl.locale = "en-Latn"
        groups: List[Tuple[str, object]] = [("messages", self.ctx.intl.messages)]
        reached = 0
        while groups:
            path, group = groups.pop()
            for name, member in vars(type(group)).items():
                if not isinstance(member, property):
                    continue
                got = getattr(group, name)
                if isinstance(got, intl.EntityForms):
                    self.assertTrue(got.name, f"{path}.{name}")
                    reached += 1
                else:
                    groups.append((f"{path}.{name}", got))
        # Every catalogue kind's members, not a sample.
        self.assertGreater(reached, 1500)

    def test_a_lunar_month_is_said_with_its_kind_an_adhika_one_the_nepali_way(self) -> None:
        self.ctx.intl.locale = "ne-Deva-NP"
        said = self.ctx.intl.messages.sdk.calendar.lunar_month
        self.assertEqual(said(kind=MonthKind.ADHIKA.key, masa=intl.MasaKey.JYESHTHA), "अधिक ज्येष्ठ")
        self.assertEqual(said(kind=MonthKind.NIJA.key, masa=intl.MasaKey.JYESHTHA), "ज्येष्ठ")

    def test_an_instant_reads_in_the_zone_a_message_is_given(self) -> None:
        self.ctx.intl.locale = "en-Latn"
        in_zone = self.ctx.intl.messages.sdk.calendar.datetime.in_zone
        # Noon at Greenwich on 24 February 2023, and noon on 1 July.
        self.assertEqual(in_zone(at=2460000.0, zone="Asia/Kathmandu"), "2023-02-24, 17:45")
        self.assertEqual(in_zone(at=2460127.0, zone="America/New_York"), "2023-07-01, 08:00")
        self.assertEqual(in_zone(at=2460000.0, zone="-03:00"), "2023-02-24, 09:00")
        unknown = self.ctx.intl.render(
            "sdk.calendar.datetime.inZone",
            {"at": {"$instant": 2460000.0}, "zone": "Asia/Kathmandoo"},
        )
        self.assertTrue(any("Asia/Kathmandu" in w for w in message_warnings(unknown)))

    def test_a_rendered_message_carries_its_markup_in_parts(self) -> None:
        self.ctx.intl.locale = "en-Latn"
        # `sdk.reason.lordship` is one of the two shipped messages that
        # use MF2 markup. Without the parts a renderer can only ever
        # print the text, which is why the message may as well not have
        # had the tag.
        rich = self.ctx.intl.render(
            "sdk.reason.lordship",
            {"graha": {"$entity": "graha.JUPITER"}, "bhava": 5},
        )
        self.assertEqual(rich.text, "Jupiter rules house 5")
        parts = message_parts(rich)
        self.assertEqual(
            [str(part) for part in parts],
            ["<open b>", "Jupiter", "<close b>", " rules house 5"],
        )
        self.assertEqual(dict(parts[0].options), {})
        # A renderer that knows no tag joins the text parts and loses
        # nothing.
        self.assertEqual(
            "".join(part.value for part in parts if part.is_text), rich.text
        )

    def test_a_message_without_markup_is_the_one_text_part(self) -> None:
        plain = self.ctx.intl.render(
            "sdk.reason.grahaInBhava",
            {"graha": {"$entity": "graha.JUPITER"}, "bhava": 7},
        )
        # The boundary sends nothing for it; the part is made here rather
        # than carried, so the text is never written twice.
        self.assertEqual(plain.parts, "[]")
        made = message_parts(plain)
        self.assertEqual([part.value for part in made], [plain.text])
        self.assertTrue(made[0].is_text)

    def test_a_message_the_locale_lacks_is_reported_rather_than_invented(self) -> None:
        self.assertTrue(self.ctx.intl.has("sdk.reason.grahaInBhava"))
        self.assertFalse(self.ctx.intl.has("sdk.nope.missing"))

    def test_an_entity_carries_its_forms(self) -> None:
        sun = self.ctx.intl.entity("graha.SUN")
        self.assertTrue(sun.name)
        self.assertTrue(sun.iast)

    def test_a_number_and_an_amount_in_words_by_cldr(self) -> None:
        """1,234.56 rupees as a cheque in Nepal writes it, and the
        refusals by field (`03-design/amounts-in-words.md`)."""
        from teistro import InWords, InWordsRequest

        asked: InWordsRequest = {
            "amount": {"currency": "NPR", "value": {"minor": 123456}, "only": True},
            "locale": "ne-Deva-NP",
        }
        words: InWords = self.ctx.intl.in_words(asked)
        self.assertEqual(words.text, "एक हजार दुई सय चौँतिस रुपैयाँ र छपन्न पैसा मात्र")
        self.assertEqual(words.figure, "१,२३४.५६")
        assert words.amount is not None
        self.assertEqual((words.amount.major, words.amount.minor, words.amount.rounded), (1234, 56, False))
        lakh = self.ctx.intl.in_words({"number": 150000, "locale": "en-Latn", "grouping": "INDIAN"})
        self.assertEqual((lakh.text, lakh.amount, lakh.is_draft), ("one lakh fifty thousand", None, False))
        # Sanskrit by the SDK's own rules (Kale §161's 1892).
        sanskrit = self.ctx.intl.in_words({"number": 1892, "locale": "sa-Deva"})
        self.assertEqual(
            (sanskrit.text, sanskrit.rules, sanskrit.is_draft),
            ("द्वानवत्यधिकाष्टशताधिकसहस्रम्", "teistro/sa/spellout-cardinal", False),
        )
        cases: List[Tuple[InWordsRequest, str]] = [
            ({"number": 1, "locale": "sa-Deva", "grouping": "INTERNATIONAL"}, "inWords.grouping"),
            ({"number": 1, "locale": "ne-Deva-NP", "grouping": "INTERNATIONAL"}, "inWords.grouping"),
            ({"amount": {"currency": "USD", "value": {"minor": 1}}, "locale": "en-Latn"}, "inWords.amount.currency"),
        ]
        for request, field in cases:
            with self.assertRaises(TeistroError) as refused:
                self.ctx.intl.in_words(request)
            self.assertEqual(refused.exception.field, field)

    def test_a_date_and_a_time_as_text_and_parts(self) -> None:
        from teistro import CivilText, DateTextRequest, TimeTextRequest

        asked: TimeTextRequest = {"at": {"hour": 6, "minute": 5}, "hour12": True, "locale": "hi-Deva-IN"}
        dawn: CivilText = self.ctx.intl.time(asked)
        self.assertEqual(dawn.text, "सुबह ६:०५")
        self.assertEqual((dawn.parts[0].kind, dawn.parts[0].text), ("DAY_PERIOD", "सुबह"))
        self.assertEqual("".join(part.text for part in dawn.parts), dawn.text)
        self.assertFalse(dawn.is_draft)
        self.assertFalse(dawn.is_fallback)
        day: DateTextRequest = {
            "at": {"calendar": "calendar.GREGORIAN", "year": 2026, "month": 10, "day": 31},
            "style": "FULL",
            "locale": "en-Latn",
        }
        self.assertEqual(self.ctx.intl.date(day).text, "Saturday, 31 October 2026")
        with self.assertRaises(TeistroError) as refused:
            self.ctx.intl.time({"at": {"hour": 24, "minute": 0}})
        self.assertEqual(refused.exception.field, "time.at.hour")

    def test_a_locales_names_and_the_members_a_text_may_name(self) -> None:
        from teistro import Lexicon, LexiconRequest, Lookup, LookupRequest

        asked: LexiconRequest = {"locale": "ne", "kinds": ["masa"]}
        months: Lexicon = self.ctx.intl.lexicon(asked)
        self.assertEqual(months.locale, "ne-Deva-NP")
        self.assertEqual(len(months.entries), 12)
        self.assertEqual((months.entries[0].forms[0].form, months.entries[0].forms[0].text), ("name", "चैत्र"))
        text: LookupRequest = {"text": "आज एकादशी हो", "kinds": ["tithi"]}
        found: Lookup = self.ctx.intl.lookup(text)
        first = found.matches[0]
        self.assertEqual((first.start, first.end, first.text), (3, 9, "एकादशी"))
        self.assertEqual(
            [candidate.key for candidate in first.candidates],
            ["tithi.KRISHNA_EKADASHI", "tithi.SHUKLA_EKADASHI"],
        )
        # Another name it goes by, and a name that is an everyday word too.
        both: LookupRequest = {"text": "बृहस्पति, गुरु", "locale": "ne", "kinds": ["graha"]}
        named = [match.candidates[0] for match in self.ctx.intl.lookup(both).matches]
        self.assertEqual(
            [(one.key, one.via[0].form, one.via[0].everyday) for one in named],
            [("graha.JUPITER", "also", False), ("graha.JUPITER", "name", True)],
        )
        with self.assertRaises(TeistroError) as refused:
            self.ctx.intl.lookup({"text": "x", "kinds": ["planet"]})
        self.assertEqual(refused.exception.field, "lookup.kinds")

    def test_the_dates_a_text_names(self) -> None:
        from teistro import DatesRequest, FoundDates

        asked: DatesRequest = {"text": "आज २०८२ कात्तिक १५ गते हो"}
        found: FoundDates = self.ctx.intl.dates(asked)
        date = found.dates[0]
        self.assertEqual((date.start, date.text), (3, "२०८२ कात्तिक १५ गते"))
        reading = date.readings[0]
        self.assertEqual(
            (reading.date["calendar"], reading.date["year"], reading.date["month"], reading.date["day"]),
            ("calendar.BIKRAM_SAMBAT", 2082, 7, 15),
        )
        self.assertEqual(reading.order, "YMD")
        assert reading.gregorian is not None
        self.assertEqual((reading.gregorian["year"], reading.gregorian["month"], reading.gregorian["day"]), (2025, 11, 1))
        both = self.ctx.intl.dates({"text": "2025/11/01"})
        self.assertEqual(
            [r.date["calendar"] for r in both.dates[0].readings],
            ["calendar.BIKRAM_SAMBAT", "calendar.GREGORIAN"],
        )
        with self.assertRaises(TeistroError) as refused:
            self.ctx.intl.dates({"text": "x", "calendars": ["calendar.JULIAN"]})
        self.assertEqual(refused.exception.field, "dates.calendars")

    def test_the_finders_answer(self) -> None:
        from teistro import ElectRequest, FinderAnswer, ObservanceRequest, PeopleRequest

        sky = self.teistro.context(ephemeris=Ephemeris.BUILTIN)
        self.addCleanup(sky.close)
        official = self.teistro.context(**nepal_official())
        self.addCleanup(official.close)
        elect: ElectRequest = {
            "first": {"year": 2026, "month": 11, "day": 25},
            "last": {"year": 2026, "month": 11, "day": 27},
            "muhurta": {"rules": "RAMAN_MARRIAGE", "most": 3},
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700,
        }
        elected: FinderAnswer = sky.almanac.elect(elect)
        self.assertEqual([w["rank"] for w in elected.value["windows"]], list(range(1, len(elected.value["windows"]) + 1)))
        far: ElectRequest = {**elect, "latitudeDeg": 97.0}
        with self.assertRaises(TeistroError) as refused:
            sky.almanac.elect(far)
        self.assertEqual(refused.exception.field, "elect.latitudeDeg")

        asked: ObservanceRequest = {
            "first": {"year": 2025, "month": 10, "day": 25},
            "last": {"year": 2025, "month": 11, "day": 10},
            "traditions": [
                {"name": "modern", "festivals": {"rules": "DHARMASINDHU"}, "rule": "EKADASHI_SMARTA"},
                {"name": "official", "festivals": {"rules": "DHARMASINDHU"}, "rule": "EKADASHI_SMARTA", "reckoning": "OTHER"},
            ],
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700,
        }
        found = sky.almanac.observance(asked, official)
        self.assertEqual([t["reckoning"] for t in found.value["traditions"]], ["THIS", "OTHER"])
        self.assertTrue(found.value["occurrences"])
        self.assertEqual(found.value["parted"], sum(1 for o in found.value["occurrences"] if not o["agree"]))
        with self.assertRaises(TeistroError) as refused:
            sky.almanac.observance(asked)
        self.assertEqual(refused.exception.field, "observance.traditions[1].reckoning")

        people: PeopleRequest = {
            "day": {"year": 2026, "month": 11, "day": 1},
            "people": [{"name": "Asha", "instant": 2447000.25, "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700}],
            "latitudeDeg": 27.7172, "longitudeDeg": 85.324, "altitudeM": 1400, "utcOffsetSeconds": 20700,
        }
        digest = sky.almanac.people(people)
        asha = digest.value["people"][0]
        self.assertEqual((asha["name"], len(asha["dasha"]), len(asha["transits"])), ("Asha", 3, 9))
        self.assertLess(digest.value["sunrise"], digest.value["nextSunrise"])

    def test_what_a_text_claims_is_checked(self) -> None:
        from teistro import ClaimsAnswer, ClaimsRequest

        sky = self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN)
        self.addCleanup(sky.close)
        asked: ClaimsRequest = {
            "text": "आज एकादशी हो। The Sun is in Capricorn. Is the Moon in Rohini?",
            "at": 2461055.59375,
            "latitudeDeg": 27.7172,
            "longitudeDeg": 85.324,
            "altitudeM": 1400,
            "utcOffsetSeconds": 20700,
        }
        checked: ClaimsAnswer = sky.verify.claims(asked)
        claims = checked.value.claims
        self.assertEqual([c.kind for c in claims], ["tithi", "rashi", "nakshatra"])
        self.assertNotEqual(claims[0].verdict, "UNREAD")
        self.assertEqual(claims[1].graha, "graha.SUN")
        self.assertIn(claims[1].verdict, ("HELD", "CONTRADICTED"))
        self.assertEqual((claims[2].verdict, claims[2].reason), ("UNREAD", "QUESTION"))
        far = asked.copy()
        far["latitudeDeg"] = 97.0
        with self.assertRaises(TeistroError) as refused:
            sky.verify.claims(far)
        self.assertEqual(refused.exception.field, "claims.latitudeDeg")

    def test_a_receipt_is_checked_again(self) -> None:
        from teistro import IssueRequest, Issued, ReceiptCheck

        sky = self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN)
        self.addCleanup(sky.close)
        asked: IssueRequest = {
            "record": "calendar.convert",
            "request": {"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"},
        }
        issued: Issued = sky.verify.issue(asked)
        self.assertEqual(issued.receipt["format"], "teistro.receipt/1")
        self.assertEqual(issued.receipt["record"], "calendar.convert")
        held: ReceiptCheck = sky.verify.receipt(issued.receipt)
        self.assertEqual((held.verdict, held.moved, held.broken, held.reason), ("HELD", (), (), None))
        self.assertEqual(sky.verify.receipt(json.dumps(issued.receipt)).verdict, "HELD")
        edited = dict(issued.receipt)
        edited["locale"] = "de-Latn-DE"
        broken = sky.verify.receipt(edited)
        self.assertEqual((broken.verdict, broken.broken), ("BROKEN", ("digest",)))
        with self.assertRaises(TeistroError) as refused:
            sky.verify.issue({"record": "almanac.nothing", "request": {}})
        self.assertEqual(refused.exception.field, "issue.record")

    def test_a_place_resolved_through_a_geo_table_replays_without_one(self) -> None:
        from pathlib import Path

        from teistro import ResolvedPlace

        # The SDK's test table, the same the Rust suite loads.
        table = (Path(__file__).resolve().parents[3] / "crates" / "sdk" / "tests" / "geo-table.json").read_text()
        bare = self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN)
        self.addCleanup(bare.close)
        # No provider unless one is given.
        with self.assertRaises(TeistroError) as refused:
            bare.geo.resolve({"latitudeDeg": 27.7172, "longitudeDeg": 85.324})
        self.assertEqual((refused.exception.status, refused.exception.field), (Status.CAPABILITY, "geo"))
        sky = self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN)
        self.addCleanup(sky.close)
        self.assertEqual(sky.geo.load(table)["dataVersion"], "2026.11.0")
        place: ResolvedPlace = sky.geo.resolve({"latitudeDeg": 27.7172, "longitudeDeg": 85.324})
        # Each question, and who answered from which data.
        self.assertEqual(place["zone"], "Asia/Kathmandu")
        self.assertEqual(
            place["height"], {"metres": 1337, "source": "the test table", "resolutionM": 30, "datum": "EGM2008"}
        )
        self.assertEqual([unit["code"] for unit in place["admin"]], ["NP", "NP-P3", None])
        self.assertEqual(
            (place["source"]["name"], place["source"]["dataVersion"], place["source"]["tzdb"]),
            ("teistro-test-places", "2026.11.0", "2026c"),
        )
        bay = sky.geo.resolve({"latitudeDeg": 15.0, "longitudeDeg": 88.0})
        self.assertEqual((bay["zone"], bay["height"], bay["admin"]), ("Asia/Kolkata", None, []))
        with self.assertRaises(TeistroError) as far:
            sky.geo.resolve({"latitudeDeg": 91.0, "longitudeDeg": 0.0})
        self.assertEqual(far.exception.field, "latitudeDeg")
        # A chart on the place keeps it in its receipt and replays on a
        # context with no provider.
        issued = sky.verify.issue(
            {"record": "chart.found", "request": {"instant": 2461192.760417, "place": place, "state": True}}
        )
        kept = issued.receipt["request"]["place"]
        self.assertEqual((kept["zone"], kept["height"]["metres"]), ("Asia/Kathmandu", 1337))
        self.assertEqual(kept["source"]["dataVersion"], "2026.11.0")
        self.assertEqual(bare.verify.receipt(issued.receipt).verdict, "HELD")

    def test_the_place_catalogue_answers_from_a_geo_table(self) -> None:
        from pathlib import Path

        table = (Path(__file__).resolve().parents[3] / "crates" / "sdk" / "tests" / "geo-table.json").read_text()
        bare = self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN)
        self.addCleanup(bare.close)
        with self.assertRaises(TeistroError) as refused:
            bare.geo.search({"query": "x"})
        self.assertEqual((refused.exception.status, refused.exception.field), (Status.CAPABILITY, "geo"))
        sky = self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN)
        self.addCleanup(sky.close)
        sky.geo.load(table)
        found = sky.geo.search({"query": "काठमाडौं", "lang": "en"})
        first = found[0]["place"]
        self.assertEqual(
            (first["id"], first["name"], first["label"], first["kind"]),
            ("np-ktm", "Kathmandu", "Kathmandu, Bagmati, Nepal", "SETTLEMENT"),
        )
        nearby = sky.geo.reverse({"latitudeDeg": 27.7172, "longitudeDeg": 85.324, "limit": 1, "lang": "ne"})
        self.assertEqual(nearby["near"][0]["place"]["name"], "काठमाडौं")
        self.assertEqual(nearby["admin"][1]["code"], "NP-P3")
        names = sky.geo.names({"id": "np-ktm", "langs": ["ne", "sa"]})
        self.assertEqual(names["best"][0]["name"]["text"], "काठमाडौं")
        self.assertEqual(names["best"][1]["asked"], "sa")
        read = sky.geo.place({"id": "np-ktm", "lang": "ne"})
        self.assertEqual((read["place"]["name"], read["moved"]), ("काठमाडौं", False))
        listed = sky.geo.list({"within": "NP", "depth": None, "kinds": ["SETTLEMENT"]})
        self.assertEqual([place["id"] for place in listed], ["np-ktm", "np-ltp", "np-pkr"])
        self.assertEqual(listed[1]["population"]["kind"], "MODELLED")
        with self.assertRaises(TeistroError) as empty:
            sky.geo.search({"query": ""})
        self.assertEqual((empty.exception.status, empty.exception.field), (Status.INVALID_ARG, "query"))

    def test_transliteration_changes_the_script(self) -> None:
        latin = self.ctx.intl.transliterate("सूर्य")
        self.assertTrue(latin)
        self.assertNotEqual(latin, "सूर्य")


class Positions(WithLibrary):
    def setUp(self) -> None:
        self.ctx = self.teistro.context(profile=PROFILE, locale=LOCALE, test_provider=True)

    def tearDown(self) -> None:
        self.ctx.close()

    def test_a_grid_comes_back_instants_outermost(self) -> None:
        sky = self.ctx.positions(
            instants=[2451545.0, 2451546.0],
            bodies=[Body.SUN, Body.MOON, Body.MARS],
        )
        self.assertEqual((sky.jd_count, sky.body_count), (2, 3))
        self.assertEqual(sky.cell_count, 6)
        self.assertEqual(sky.time_scale, TimeScale.UT1)
        self.assertEqual(sky.body_keys, [Body.SUN, Body.MOON, Body.MARS])
        for instant in range(2):
            for body in range(3):
                cell = sky.at(instant, body)
                self.assertEqual(cell.status, 0, "every cell has a value")
                self.assertGreaterEqual(cell.longitude, 0.0)
                self.assertLess(cell.longitude, 360.0)
        # The Moon moves faster than the Sun, whatever the ephemeris.
        self.assertGreater(
            abs(sky.at(0, 1).longitude_speed), abs(sky.at(0, 0).longitude_speed)
        )

    def test_the_grid_refuses_a_cell_outside_it(self) -> None:
        sky = self.ctx.positions(instants=[2451545.0], bodies=[Body.SUN])
        with self.assertRaises(IndexError):
            sky.at(1, 0)
        with self.assertRaises(IndexError):
            sky.at(0, 1)

    def test_an_empty_request_is_refused_before_the_boundary(self) -> None:
        with self.assertRaises(ValueError):
            self.ctx.positions(instants=[], bodies=[Body.SUN])
        with self.assertRaises(ValueError):
            self.ctx.positions(instants=[2451545.0], bodies=[])

    def test_the_provenance_says_what_computed_it(self) -> None:
        sky = self.ctx.positions(instants=[2451545.0], bodies=[Body.SUN])
        provenance = sky.provenance
        self.assertEqual(provenance.profile, PROFILE)
        self.assertEqual(provenance.settings_hash, self.ctx.settings_hash)
        self.assertIsInstance(sky.steps_applied, list)
        self.assertEqual(
            sky.frame(self.teistro).centre, self.teistro.canonical_frame.centre
        )

    def test_a_context_with_no_ephemeris_refuses_by_capability(self) -> None:
        with self.teistro.context(profile=PROFILE) as bare:
            with self.assertRaises(TeistroError) as caught:
                bare.positions(instants=[2451545.0], bodies=[Body.SUN])
            self.assertEqual(caught.exception.status, Status.CAPABILITY)
            # The field and the hint name the option this binding sets,
            # not the C entry point it has no access to -- the same pair
            # Node, Dart and C are held to.
            self.assertEqual(caught.exception.field, "ephemeris")
            self.assertIn("BUILTIN", caught.exception.hint or "")

    def test_a_birth_with_no_time_is_refused_or_reported_never_guessed(self) -> None:
        day = date(Calendar.BIKRAM_SAMBAT, 2042, 9, 17)
        zone = iana_zone("Asia/Kathmandu")

        # No policy: refused by name, with the hint naming the choices.
        with self.teistro.context(profile=PROFILE, test_provider=True) as strict:
            with self.assertRaises(TeistroError) as caught:
                strict.time.resolve(when_unknown(day), zone)
            self.assertIn("has no time of day", caught.exception.message)
            self.assertIn("NOON, MIDNIGHT or SUNRISE", caught.exception.hint or "")
            self.assertEqual(caught.exception.field, "time")

            # A known time on the same date resolves with the time known
            # and no warning: this record sits on the day Nepal moved to
            # +05:45.
            exact = strict.time.resolve(at(day, hour=0, minute=20), zone)
            self.assertTrue(exact.time_known)
            self.assertEqual(exact.offset_seconds, 5 * 3600 + 45 * 60)
            self.assertEqual(list(exact.warnings), [])

        # NOON: answered, and said twice — the resolution reports the time
        # as unknown *and* warns, so a stored chart cannot claim a time it
        # never had. `settings` as a mapping is the shape the Node and
        # Dart bindings take.
        with self.teistro.context(
            profile=PROFILE,
            test_provider=True,
            settings={"time": {"unknown_time": "NOON"}},
        ) as noon:
            resolved = noon.time.resolve(when_unknown(day), zone)
            self.assertFalse(resolved.time_known)
            self.assertIn(
                "TIME_UNKNOWN_FALLBACK", [w.key for w in resolved.warnings]
            )

    def test_settings_given_twice_is_refused(self) -> None:
        with self.assertRaises(ValueError):
            self.teistro.context(profile=PROFILE, settings={}, settings_json="{}")

    def test_a_closed_context_says_so_and_closing_twice_is_allowed(self) -> None:
        ctx = self.teistro.context(profile=PROFILE, test_provider=True)
        self.assertTrue(ctx.profile)
        ctx.close()
        # Idempotent: a `with` block and an explicit call both run it.
        ctx.close()
        # Named here rather than at the boundary, which would only say
        # `invalid argument` and not which argument. The Node and Dart
        # bindings answer the same way.
        for call in (
            lambda: ctx.profile,
            lambda: ctx.positions(instants=[2451545.0], bodies=[Body.SUN]),
        ):
            with self.assertRaises(TeistroError) as caught:
                call()
            self.assertIn("closed", str(caught.exception))


if __name__ == "__main__":
    unittest.main()


class AnEngine(WithLibrary):
    """The engine's own operations, through the proxy.

    The test provider ships a two-function manifest, so this runs with no
    real engine present and still exercises the whole route: the manifest
    crosses, a call crosses, and the names come from the engine rather
    than from this package.
    """

    def setUp(self) -> None:
        self.ctx = self.teistro.context(
            profile=PROFILE, locale=LOCALE, test_provider=True
        )

    def tearDown(self) -> None:
        self.ctx.close()

    def test_the_engine_names_its_own_operations(self) -> None:
        engine = self.ctx.engine
        self.assertIn("tp_echo", engine.names)
        self.assertIn("tp_echo", engine)
        self.assertEqual(len(engine), len(engine.names))
        self.assertEqual(engine.manifest["engine"], "test-provider")

    def test_an_operation_is_called_by_the_name_the_engine_gives_it(self) -> None:
        engine = self.ctx.engine
        self.assertEqual(engine.tp_echo(value=6.0), {"value": 6.0})
        self.assertEqual(engine.call("tp_echo", value=6.0), {"value": 6.0})
        summed = engine.tp_sum(values=[1.0, 2.0, 3.5])
        self.assertEqual(summed["total"], 6.5)

    def test_the_names_come_from_the_engine_and_not_from_this_package(self) -> None:
        engine = self.ctx.engine
        # `dir` lists what the engine offers, so a REPL completes them
        # without this package ever holding a list.
        self.assertIn("tp_sum", dir(engine))
        # And a name it does not have is an AttributeError that says so.
        with self.assertRaises(AttributeError) as caught:
            engine.tm_eclipse_when  # noqa: B018
        self.assertIn("tm_eclipse_when", str(caught.exception))

    def test_the_manifest_carries_the_role_of_every_parameter(self) -> None:
        engine = self.ctx.engine
        signature = engine.signature("tp_sum")
        assert signature is not None
        roles = [param["role"] for param in signature["params"]]
        self.assertEqual(roles, ["array_in", "array_len", "scalar_out"])
        self.assertIsNone(engine.signature("tm_no_such_thing"))

    def test_the_engines_own_refusal_comes_back(self) -> None:
        engine = self.ctx.engine
        with self.assertRaises(TeistroError) as caught:
            engine.call("tm_eclipse_when")
        self.assertIn("tm_eclipse_when", str(caught.exception))

    def test_an_ephemeris_is_plugged_in_by_naming_its_platform_binary(self) -> None:
        """**An engine, plugged in** (ADR-0029): the 98% path.

        A consumer names an adapter's platform binary and never sees a
        vtable. It runs only where the adapter has been built and its
        data is present, because a checkout has neither and a test that
        failed for that would fail for everyone.
        `TEISTRO_ADAPTER_LIBRARY` names the library -- the same variable
        `crates/ffi/tests/abi.rs` reads for the same reason -- and
        `TEISTRO_ADAPTER_ENGINE` the engine it should report, both set by
        `cargo xtask check-adapter`.
        """
        plugin = os.environ.get("TEISTRO_ADAPTER_LIBRARY")
        if not plugin:
            self.skipTest(
                "the adapter is built separately; "
                "set TEISTRO_ADAPTER_LIBRARY to its library"
            )
        with self.teistro.context(profile=PROFILE, ephemeris=Plugin(plugin)) as ctx:
            sky = ctx.positions(instants=[2451545.0], bodies=[Body.SUN])
            # The Sun at J2000 is near 280.4 degrees, which is astronomy
            # rather than this package: what is tested is that a real
            # engine answered.
            self.assertAlmostEqual(sky.at(0, 0).longitude, 280.37, delta=0.5)
            # And its own functions came with it, which no SDK operation
            # offers: the engine names itself and describes each of them.
            self.assertEqual(ctx.engine.manifest["engine"], _expected_engine())
            self.assertTrue(ctx.engine.names, "the engine brought none of its own operations")
            for name in ctx.engine.names:
                self.assertIsNotNone(ctx.engine.signature(name), name)

    def test_an_ephemeris_chain_is_tried_in_order_and_refuses_naming_each(
        self,
    ) -> None:
        """A chain is **ordered and explicit** (ADR-0029).

        Tried in order, and a refusal names every entry that failed
        rather than only the last, which would hide the one the caller
        actually wanted. Needs no adapter.
        """
        # An adapter that is not there, then the built-in: the fallback
        # the caller wrote down.
        with self.teistro.context(
            profile=PROFILE,
            ephemeris=[Plugin("/nowhere/adapter.so"), Ephemeris.BUILTIN],
        ) as fell_back:
            sky = fell_back.positions(instants=[2451545.0], bodies=[Body.SUN])
            self.assertAlmostEqual(sky.at(0, 0).longitude, 280.37, delta=0.5)

        # Nothing in the chain opening is one refusal that names each.
        with self.assertRaises(ValueError) as caught:
            self.teistro.context(ephemeris=[Plugin("/a.so"), Plugin("/b.so")])
        self.assertIn("/a.so", str(caught.exception))
        self.assertIn("/b.so", str(caught.exception))

        # A chain of none names nothing, which is a mistake rather than a
        # default.
        with self.assertRaises(ValueError) as empty:
            self.teistro.context(ephemeris=[])
        self.assertIn("names nothing", str(empty.exception))

    def test_the_surya_siddhanta_takes_its_sunrise_from_the_adapter_after_it(
        self,
    ) -> None:
        """**Nepal's official days**: the text takes the adapters after it.

        As the façade's chain does, so the committee's limbs are the
        text's and its sunrise the engine's. Before this, each entry
        opened alone and the adapter after the text was never asked.
        """
        self.assertEqual(
            nepal_official(),
            {"profile": "nepali-committee", "ephemeris": [Ephemeris.SURYA_SIDDHANTA]},
        )

        def stamp(ctx: Context) -> str:
            sky = ctx.positions(instants=[2451545.0], bodies=[Body.SUN])
            return sky.provenance.provider.data_version

        # An adapter that is not there is passed over, as the façade
        # passes over it, and the text keeps the built-in's sunrise.
        with self.teistro.context(**nepal_official(Plugin("/nowhere/adapter.so"))) as fell_back:
            self.assertIn("sunrise from teistro-builtin", stamp(fell_back))
        plugin = os.environ.get("TEISTRO_ADAPTER_LIBRARY")
        if not plugin:
            self.skipTest("set TEISTRO_ADAPTER_LIBRARY to the adapter's library")
        with self.teistro.context(**nepal_official(Plugin(plugin)), locale="en-Latn") as official:
            self.assertIn(f"sunrise from {_expected_engine()}", stamp(official))

    def test_two_reckonings_say_where_they_disagree_and_why(self) -> None:
        """November 2025 at Kathmandu, the committee's reckoning over the
        Surya Siddhanta against the modern one: each tithi difference names
        both members and the instant they meet under each sky, on opposite
        sides of its sunrise, and Haribodhini Ekadashi is fasted on the 1st
        by the text and the 2nd by the modern sky
        (`03-design/setup-disagreements.md`)."""
        month: Dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2025, 11, 1),
            "to_date": date(Calendar.GREGORIAN, 2025, 11, 30),
            "place": Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)),
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(**nepal_official()) as official, self.teistro.context(
            profile="nepali-drik", ephemeris=Ephemeris.BUILTIN
        ) as modern:
            found = official.almanac.disagreements(modern, **month, festivals={"rules": "NEPAL"})
            days = found.days
            assert days is not None
            self.assertEqual((days.compared, days.other_profile), (30, "nepali-drik"))
            self.assertEqual(days.other_settings_hash, modern.settings_hash)
            self.assertEqual([d.date.day for d in days.days if d.tithi is not None], [1, 2, 9, 10, 11])
            first = days.days[0].tithi
            assert first is not None
            self.assertEqual((first.official.member, first.other.member), (Tithi.SHUKLA_EKADASHI, Tithi.SHUKLA_DASHAMI))
            assert first.official.change is not None and first.other.change is not None
            self.assertLess(first.official.change.minutes_from_sunrise, 0)
            self.assertGreater(first.other.change.minutes_from_sunrise, 0)
            festivals = found.festivals
            assert festivals is not None
            haribodhini = next(f for f in festivals.ekadashis if f.tithi == Tithi.SHUKLA_EKADASHI)
            assert haribodhini.official is not None and haribodhini.other is not None
            self.assertEqual((haribodhini.official.day.day, haribodhini.other.day.day), (1, 2))
            # Every row says why, from the closed set, and the minutes it
            # turned on; the fast's reason is the 1st's tithi row's.
            self.assertIn(first.reason, ("LIMB_AT_SUNRISE", "SUNRISE"))
            self.assertEqual((haribodhini.reason, haribodhini.margin_minutes), (first.reason, first.margin_minutes))
            self.assertEqual(days.months, (), "BS 2082 decides no month apart")
            label = official.intl.render("sdk.settings.reason.limbAtSunrise.label")
            self.assertTrue(label.text and "sdk." not in label.text, label.text)

            lean = official.almanac.disagreements(modern, **month, days=False, festivals={"rules": "NEPAL"})
            self.assertIsNone(lean.days)
            self.assertEqual(lean.festivals, festivals)
            with self.assertRaises(TeistroError) as nothing:
                official.almanac.disagreements(modern, **month, days=False)
            self.assertEqual(nothing.exception.field, "disagreements.days")
        with self.assertRaises(TeistroError) as closed:
            with self.teistro.context(**nepal_official()) as official:
                official.almanac.disagreements(modern, **month)
        self.assertIn("closed", str(closed.exception))

    def test_two_charts_say_where_they_disagree(self) -> None:
        """Two births twelve hours apart under one setting, and one birth
        under two (`03-design/chart-disagreements.md`): half a day turns the
        lagna half the circle and moves the Moon a pada at least, and one
        context compared with itself disagrees on nothing."""
        place = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        birth = ComparedBirth(instant=2447000.25, place=place, utc_offset_seconds=20700)
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as classical, self.teistro.context(
            profile="kp-default", ephemeris=Ephemeris.BUILTIN
        ) as kp:
            twins = classical.chart.disagreements(
                classical, first=birth, second=dataclasses.replace(birth, instant=2447000.75)
            )
            assert twins.lagna is not None and twins.nakshatra is not None
            self.assertNotEqual(twins.lagna.first.sign, twins.lagna.second.sign)
            self.assertTrue(0 <= twins.lagna.first.degrees_in_sign < 30)
            self.assertGreaterEqual(twins.compared, 12)
            self.assertEqual(twins.other_settings_hash, classical.settings_hash)
            self.assertIsInstance(twins.provenance.input_hash, str)

            same = classical.chart.disagreements(classical, first=birth)
            self.assertEqual((same.lagna, same.grahas, same.nakshatra, same.dashas, same.yogas), (None, (), None, (), ()))
            settings = classical.chart.disagreements(kp, first=birth, at=2461000.5)
            self.assertEqual((settings.other_profile, settings.at), ("kp-default", 2461000.5))
            with self.assertRaises(TeistroError) as offset:
                classical.chart.disagreements(kp, first=dataclasses.replace(birth, utc_offset_seconds=999999))
            self.assertTrue((offset.exception.field or "").startswith("disagreements.first"))

    def test_a_tibetan_year_says_its_names(self) -> None:
        """2026 is the 40th year of the 17th rabjung, Parabhava,
        Fire–male–Horse (Janson, appendix B); a year before the first
        rabjung is refused by name (`calendars/tibetan.md`)."""
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            year = ctx.calendar.tibetan_year(2026)
            self.assertEqual((year.year, year.rabjung, year.year_in_rabjung), (2026, 17, 40))
            self.assertEqual(
                (year.samvatsara, year.element, year.gender, year.animal),
                (Samvatsara.PARABHAVA, TibetanElement.FIRE, Gender.MALE, TibetanAnimal.HORSE),
            )
            with self.assertRaises(TeistroError) as early:
                ctx.calendar.tibetan_year(1026)
            self.assertEqual(early.exception.field, "year")

    def test_a_guna_total_is_graded_into_bands_and_said_in_words(self) -> None:
        """A total graded by Muhurta Martanda's floor, by the bands Nepal's
        almanacs print and by a consumer's own table, and said in English
        and Nepali (`03-design/matching.md`, SR-39)."""
        with self.teistro.context() as ctx:
            said: BandWords = ctx.matching.band({"total": 28, "shipped": "NEPALI_ALMANAC", "locale": "en-Latn"})
            self.assertEqual(
                (said.band, said.bands, said.words, said.text),
                ("GOOD", "NEPALI_ALMANAC", "a good match", "28 of 36 gunas: a good match"),
            )
            self.assertEqual(ctx.matching.band({"total": 28, "locale": "en-Latn"}).band, "FIT")
            self.assertEqual(ctx.matching.band({"total": 17, "dushkuta": True, "shipped": "NEPALI_ALMANAC"}).band, "UNFIT")
            self.assertEqual(ctx.matching.band({"total": 17, "shipped": "NEPALI_ALMANAC"}).band, "MIDDLING")
            ne = ctx.matching.band({"total": 28, "shipped": "NEPALI_ALMANAC", "locale": "ne-Deva-NP"})
            self.assertEqual(ne.text, "३६ मध्ये २८ गुण: उत्तम")
            mine: GunaBands = {
                "name": "MINE",
                "source": "a consumer",
                "rows": [{"band": "UNFIT", "from": 0}, {"band": "EXCELLENT", "from": 22}],
            }
            own = ctx.matching.band({"total": 22, "bands": mine})
            self.assertEqual((own.band, own.bands, own.row), ("EXCELLENT", "MINE", 1))
            refused: List[Tuple[BandRequest, str]] = [
                ({"total": 37}, "band.total"),
                ({"total": 20, "shipped": "LAHIRI"}, "band.shipped"),
                ({"total": 20, "locale": "xx-Latn"}, "band.locale"),
            ]
            for request, field in refused:
                with self.assertRaises(TeistroError) as refusal:
                    ctx.matching.band(request)
                self.assertEqual(refusal.exception.field, field)

    def test_a_sankalpa_is_said_in_words_by_its_traditions_template(self) -> None:
        """The Himavatkhande template filled with the time at Kathmandu on
        15 January 2026 and a performer's slots, in Sanskrit and in IAST
        (`03-design/sankalpa.md` §5, SR-29)."""
        def asked(locale: str, gotra: str = "कौण्डिन्य", tradition: str = "sdk.sankalpa.himavatkhande") -> SankalpaWordsRequest:
            return {
                "at": 2461055.59375,
                "latitudeDeg": 27.7172,
                "longitudeDeg": 85.324,
                "altitudeM": 1400,
                "utcOffsetSeconds": 20700,
                "slots": {
                    "performer": "हरिनाथशर्मा",
                    "gotra": gotra,
                    "purpose": "वाग्मतीस्नानम्",
                    "river": "वाग्मती",
                    "kshetra": "पाशुपत",
                },
                "tradition": tradition,
                "locale": locale,
            }

        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            said: SankalpaWordsAnswer = ctx.almanac.sankalpa_words(asked("sa-Deva"))
            self.assertTrue(said.provenance.input_hash)
            self.assertEqual((said.value.tradition, said.value.locale), ("sdk.sankalpa.himavatkhande", "sa-Deva"))
            self.assertTrue(said.value.text.startswith("हरिः ॐ तत्सत्"))
            for piece in (
                "वाग्मतीनद्याः समीपे पाशुपतक्षेत्रे पुण्यभूमौ",
                "२०८२ वैक्रमाब्दे",
                "गुरुवासरान्वितायां",
                "कौण्डिन्यगोत्रोत्पन्नः हरिनाथशर्मा अहं वाग्मतीस्नानम् करिष्ये ।",
            ):
                self.assertIn(piece, said.value.text)
            self.assertEqual(said.value.params["vara"], {"$entity": "vara.GURUVARA"})
            latin = ctx.almanac.sankalpa_words(asked("en-Latn"))
            self.assertTrue(latin.value.text.startswith("hariḥ oṃ tatsat"))
            with self.assertRaises(TeistroError) as blank:
                ctx.almanac.sankalpa_words(asked("sa-Deva", gotra=" "))
            self.assertEqual(blank.exception.field, "sankalpaWords.slots.gotra")
            with self.assertRaises(TeistroError) as unknown:
                ctx.almanac.sankalpa_words(asked("sa-Deva", tradition="sdk.sankalpa.nowhere"))
            self.assertEqual(unknown.exception.field, "sankalpaWords.tradition")

    def test_an_almanac_says_the_time_a_sankalpa_recites(self) -> None:
        """08:00 on 15 January 2026 in Kathmandu, the morning after Makara
        sankranti: Siddharthi's year, Magha (purnimanta) and Shishira at
        sunrise, Krishna Dwadashi in Jyeshtha at the rite, the Sun in
        Capricorn and Jupiter in Gemini; at 04:00 it is still the 14th's,
        and the tropical ayana turned at the solstice
        (`03-design/sankalpa.md`)."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            found = ctx.almanac.sankalpa(at=2461055.59375, place=kathmandu, utc_offset_seconds=20700)
            value = found.value
            self.assertTrue(found.provenance.input_hash)
            self.assertEqual((value.date.year, value.date.month, value.date.day), (2026, 1, 15))
            self.assertEqual(value.vara, Vara.GURUVARA)
            self.assertEqual((value.year.samvatsara, value.year.vikrama), (Samvatsara.SIDDHARTHI, 2082))
            self.assertEqual(value.year.kali, 5126)
            self.assertEqual(value.year.vira_nirvana, 2552)
            self.assertEqual((value.month.month, value.month.amanta), (Masa.MAGHA, Masa.PAUSHA))
            self.assertEqual(value.month.kind, MonthKind.NIJA)
            self.assertEqual((value.ritu, value.ayana, value.ayana_reckoning), (Ritu.SHISHIRA, Ayana.UTTARAYANA, "SIDEREAL"))
            self.assertEqual((value.tithi, value.nakshatra), (Tithi.KRISHNA_DWADASHI, Nakshatra.JYESHTHA))
            self.assertEqual((value.sun, value.moon, value.jupiter), (Rashi.CAPRICORN, Rashi.SCORPIO, Rashi.GEMINI))
            self.assertLess(value.sunrise, value.at)
            self.assertLess(value.at, value.next_sunrise)

            dawn = ctx.almanac.sankalpa(at=2461055.59375 - 4 / 24, place=kathmandu, utc_offset_seconds=20700)
            self.assertEqual(dawn.value.date.day, 14)
            between = 2461045.6
            sidereal = ctx.almanac.sankalpa(at=between, place=kathmandu, utc_offset_seconds=20700)
            tropical = ctx.almanac.sankalpa(at=between, place=kathmandu, utc_offset_seconds=20700, ayana="TROPICAL")
            self.assertEqual((sidereal.value.ayana, tropical.value.ayana), (Ayana.DAKSHINAYANA, Ayana.UTTARAYANA))
            with self.assertRaises(TeistroError) as clock:
                ctx.almanac.sankalpa(at=between, place=kathmandu, utc_offset_seconds=999_999)
            self.assertEqual(clock.exception.field, "sankalpa.utcOffsetSeconds")

    def test_a_festival_pack_lists_its_rules_with_their_values(self) -> None:
        """The central holidays' pack says what each rule is, and marks a
        day the moon decides (`03-design/india-central-holidays.md`)."""
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            listing = ctx.almanac.festival_pack("INDIA_CENTRAL")
            self.assertEqual(listing["pack"], "INDIA_CENTRAL")
            rows = {row["key"]: row for row in listing["rules"]}
            self.assertEqual(rows["EID_AL_FITR"]["subjectTo"], "MOON_SIGHTING")
            self.assertEqual(rows["HOLI"]["meta"]["kind"], "GAZETTED")
            # The fast a text gives (SR-62): Janmashtami's, and the lighter
            # one beside it for one unable.
            text = {row["key"]: row for row in ctx.almanac.festival_pack("DHARMASINDHU")["rules"]}
            fasts = text["JANMASHTAMI"]["meta"]["fast"]
            self.assertEqual([fast["kind"] for fast in fasts], ["UPAVASA", "PHALAHARA"])
            self.assertTrue(fasts[1]["ifUnable"])
            jain = {row["key"]: row for row in ctx.almanac.festival_pack("JAIN")["rules"]}
            self.assertEqual(jain["DASA_LAKSHANA"]["meta"]["communities"], ["DIGAMBARA"])
            # Asked with about, each described festival renders whole (SR-153).
            self.assertNotIn("about", listing)
            nepal = ctx.almanac.festival_pack("NEPAL_PANCHANGA", about=True)
            tihar = next(said for said in nepal["about"] if said["key"] == "TIHAR")
            self.assertTrue(tihar["sources"])
            for item in [tihar["about"], *tihar["observance"], tihar["who"]]:
                rendered = ctx.intl.render(item["key"], item["params"])
                self.assertFalse(rendered.is_fallback, item["key"])
                self.assertEqual(rendered.warning_count, 0, item["key"])
            self.assertNotIn("TIHAR", nepal["unwritten"])
            with self.assertRaises(TeistroError) as unread:
                ctx.almanac.festival_pack("NO_SUCH_PACK")
            self.assertEqual(unread.exception.field, "pack.pack")

    def test_an_almanac_says_the_period_of_impurity_after_a_death(self) -> None:
        """A sapinda's death at 10:00 on 11 January 2026 in Kathmandu: the
        *Dharmasindhu*'s ten days by the relation's row, the 11th the
        first; heard 50 days on, three days from the hearing by the late
        table's first row (within 90 days); and a second sapinda's death
        three days in ends with the first (Manu V.79,
        `03-design/ashauch.md`)."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1337))
        died = 2461051.677083
        grandfather: AshauchRequest = {"key": "grandfather", "relation": "SAPINDA", "event": {"event": "DEATH", "at": died}}
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            found = ctx.almanac.ashauch(place=kathmandu, utc_offset_seconds=20700, request=grandfather)
            value = found.value
            self.assertTrue(found.provenance.input_hash)
            self.assertEqual((value.key, value.kind, value.relation), ("grandfather", "DEATH", "SAPINDA"))
            self.assertEqual(value.clause["clause"], "RELATION")
            self.assertEqual(value.days, 10)
            self.assertEqual(value.length, {"length": "FULL"})
            self.assertEqual((value.day_one.year, value.day_one.month, value.day_one.day), (2026, 1, 11))
            self.assertEqual(value.day_one_by["by"], "DAYLIGHT")
            self.assertLess(value.start, value.end)
            self.assertEqual(value.table, "DHARMASINDHU")

            heard: AshauchRequest = {**grandfather, "heardAt": died + 50}
            late = ctx.almanac.ashauch(place=kathmandu, utc_offset_seconds=20700, request=heard).value
            self.assertEqual(late.clause["clause"], "LATE")
            self.assertEqual(late.clause.get("within_days"), 90)
            self.assertEqual(late.length, {"length": "DAYS", "days": 3})

            uncle: AshauchRequest = {
                "key": "uncle",
                "relation": "SAPINDA",
                "event": {"event": "DEATH", "at": died + 3},
                "during": [value.running()],
            }
            during = ctx.almanac.ashauch(place=kathmandu, utc_offset_seconds=20700, request=uncle).value
            assert during.overlap is not None
            self.assertEqual((during.overlap["overlap"], during.overlap["earlier"]), ("ENDS_WITH_EARLIER", "grandfather"))
            self.assertAlmostEqual(during.end, value.end, places=9)

            caste: Any = {**grandfather, "caste": "any"}
            with self.assertRaises(TeistroError) as unread:
                ctx.almanac.ashauch(place=kathmandu, utc_offset_seconds=20700, request=caste)
            self.assertEqual(unread.exception.field, "ashauch.request.caste")

            named = ctx.almanac.ashauch(place=kathmandu, utc_offset_seconds=20700, request=grandfather, tradition="MITAKSHARA")
            self.assertEqual(named.value.table, "MITAKSHARA")

    def test_an_almanac_says_a_household_a_relation_a_rite_and_the_death_time(self) -> None:
        """A household at Kathmandu (`03-design/ashauch.md` §11): a father
        dies at 10:00 on 11 January 2026 and the mother at 14:00 on 15
        January; the son keeps the father's end and a pakshini, a
        sapinda's second period ends with the first. The relation resolver
        and the rite answer without a sky (§§10, 12); the death-time check
        reads the Moon (`03-design/death-time.md`)."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1337))
        father, mother = 2461051.677083, 2461055.84375
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            found = ctx.almanac.household(
                place=kathmandu,
                utc_offset_seconds=20700,
                household={
                    "events": [
                        {"key": "father", "event": {"event": "DEATH", "at": father, "deceased": {"sex": "MALE"}}},
                        {"key": "mother", "event": {"event": "DEATH", "at": mother, "deceased": {"sex": "FEMALE"}}},
                    ],
                    "observers": [
                        {"key": "son", "ties": [{"event": "father", "relation": "CHILD"}, {"event": "mother", "relation": "CHILD"}]},
                        {"key": "nephew", "ties": [{"event": "father", "relation": "SAPINDA"}, {"event": "mother", "relation": "SAPINDA"}]},
                    ],
                },
            )
            self.assertTrue(found.provenance.input_hash)
            son, nephew = found.value.observers
            assert son.periods[1].overlap is not None and nephew.periods[1].overlap is not None
            self.assertEqual(son.periods[1].overlap["overlap"], "MOTHER_AFTER_FATHER")
            self.assertEqual(son.pure_at, son.periods[1].end)
            self.assertEqual(nephew.periods[1].overlap["overlap"], "ENDS_WITH_EARLIER")
            self.assertEqual(nephew.pure_at, nephew.periods[0].end)
            self.assertEqual(nephew.periods[0].day_one.year, 2026)
            with self.assertRaises(TeistroError) as unknown:
                ctx.almanac.household(
                    place=kathmandu,
                    utc_offset_seconds=20700,
                    household={"events": [], "observers": [{"key": "son", "ties": [{"event": "uncle", "relation": "CHILD"}]}]},
                )
            self.assertEqual(unknown.exception.field, "household.household.observers[0].ties[0].event")

            first = ctx.almanac.ashauch(
                place=kathmandu,
                utc_offset_seconds=20700,
                request={"key": "first", "relation": "SAPINDA", "event": {"event": "DEATH", "at": father}},
            ).value
            second = ctx.almanac.ashauch(
                place=kathmandu,
                utc_offset_seconds=20700,
                request={
                    "key": "second",
                    "relation": "SAPINDA",
                    "event": {"event": "DEATH", "at": father + 9.55},
                    "during": [first.running()],
                },
            ).value
            assert second.overlap is not None
            self.assertEqual((second.overlap["overlap"], second.overlap.get("from")), ("LAST_NIGHT", first.end))
            running = second.running()
            self.assertEqual((running.get("extendedFrom"), running.get("extendedDays")), (first.end, second.overlap.get("days")))

            kin = ctx.almanac.ashauch_kin(kin={"path": ["FATHER", "FATHER", "SON", "SON"], "observer": {"sex": "MALE"}})
            self.assertEqual((kin.relation, kin.keeps), ("SAPINDA", "PERIOD"))
            assert kin.degree is not None
            self.assertEqual(kin.degree.observer, 3)
            with self.assertRaises(TeistroError) as back:
                ctx.almanac.ashauch_kin(kin={"path": ["SON", "FATHER"], "observer": {"sex": "MALE"}})
            self.assertEqual(back.exception.field, "kin.kin.path[1]")
            rite = ctx.almanac.ashauch_rite(rite={"rite": "MARRIAGE", "begun": True, "noOtherWay": True})
            self.assertEqual(rite.verdict, "GOES_ON")
            self.assertEqual(ctx.almanac.ashauch_rite(rite={"rite": "MARRIAGE"}).verdict, "BARRED")

            death = ctx.almanac.death_time(place=kathmandu, utc_offset_seconds=20700, at=father).value
            self.assertEqual(death.table, "DHARMASINDHU")
            self.assertEqual(death.death.panchaka, death.death.moon in (Rashi.AQUARIUS, Rashi.PISCES))
            self.assertIsNone(death.cremation)
            with self.assertRaises(TeistroError) as early:
                ctx.almanac.death_time(place=kathmandu, utc_offset_seconds=20700, at=father, cremated_at=father - 1)
            self.assertEqual(early.exception.field, "deathTime.crematedAt")

    def test_an_almanac_draws_the_sky_at_a_place_and_an_instant(self) -> None:
        """The sky at Kathmandu at 18:00 UTC on 31 October 2026 over the
        built-in sky (`03-design/sky-view.md`): the nine grahas, the
        twenty-seven yogataras with Spica Chitra's, the ecliptic at every
        fifth degree with its two crossings and the horizon at every fifth
        degree of azimuth."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            found = ctx.almanac.sky_view(place=kathmandu, at=2461345.25)
            view = found.value
            self.assertTrue(found.provenance.content_hash)
            self.assertEqual(len(view.grahas), 9)
            moon = view.graha(Graha.MOON)
            assert moon is not None
            self.assertEqual(moon.graha, Graha.MOON)
            self.assertEqual(len(view.stars), 27)
            self.assertEqual(view.stars[13].star, Star.SPICA)
            self.assertEqual(view.stars[13].nakshatra, Nakshatra.CHITRA)
            self.assertEqual((len(view.ecliptic), len(view.horizon)), (74, 72))
            self.assertEqual(sum(1 for point in view.ecliptic if point.kind == "ASCENDANT"), 1)
            few = ctx.almanac.sky_view(
                place=kathmandu, at=2461345.25, grahas=[Graha.MOON], stars=[], ecliptic_step_deg=30, pressure_hpa=0
            ).value
            self.assertEqual((len(few.grahas), len(few.stars), len(few.ecliptic)), (1, 0, 14))
            self.assertEqual(few.grahas[0].refracted_altitude_deg, few.grahas[0].altitude_deg)
            with self.assertRaises(TeistroError) as coarse:
                ctx.almanac.sky_view(place=kathmandu, at=2461345.25, ecliptic_step_deg=0)
            self.assertEqual(coarse.exception.field, "skyView.eclipticStepDeg")

    def test_an_almanac_places_the_sky_in_a_camera_picture(self) -> None:
        """The same sky through a camera pointed at the Moon
        (`03-design/sky-pose.md`): the sky is the sky view's, the Moon is
        the picture's centre whatever the roll, and a field of view of 180
        degrees is refused by name."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            view = ctx.almanac.sky_view(place=kathmandu, at=2461345.25).value
            moon = view.graha(Graha.MOON)
            assert moon is not None
            pose = DevicePose(
                azimuthDeg=moon.azimuth_deg,
                altitudeDeg=moon.refracted_altitude_deg,
                rollDeg=30,
                horizontalFovDeg=40,
                aspectRatio=1.5,
            )
            seen = ctx.almanac.sky_pose(place=kathmandu, at=2461345.25, pose=pose).value
            self.assertEqual(seen.sky, view)
            self.assertEqual(len(seen.screen.grahas), len(view.grahas))
            self.assertEqual(len(seen.screen.horizon), len(view.horizon))
            centre = seen.screen.grahas[[one.graha for one in view.grahas].index(Graha.MOON)]
            self.assertTrue(centre.in_view)
            assert centre.x is not None and centre.y is not None
            self.assertAlmostEqual(centre.x, 0.5, places=9)
            self.assertAlmostEqual(centre.y, 0.5, places=9)
            self.assertAlmostEqual(centre.off_axis_deg, 0.0, places=6)
            self.assertIsNotNone(seen.ascendant())
            wide = DevicePose(azimuthDeg=0, altitudeDeg=0, rollDeg=0, horizontalFovDeg=180, aspectRatio=1)
            with self.assertRaises(TeistroError) as refused:
                ctx.almanac.sky_pose(place=kathmandu, at=2461345.25, pose=wide)
            self.assertEqual(refused.exception.field, "skyPose.pose.horizontalFovDeg")

    def test_an_almanac_reads_the_panchangas_own_longitudes(self) -> None:
        """The Sun's and the Moon's sidereal longitudes as the day's limbs
        read them (`03-design/panchanga-reach.md` §3): one answer for each
        instant in its order, the elongation and the sum consistent with
        the two, the limbs read off them, and no instant refused by name."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            found = ctx.almanac.limb_angles(place=kathmandu, instants=[2461345.25, 2461360.5])
            self.assertEqual([one.at for one in found.value], [2461345.25, 2461360.5])
            first = found.value[0]
            self.assertAlmostEqual(first.elongation_deg, (first.moon_deg - first.sun_deg) % 360, places=9)
            self.assertAlmostEqual(first.yoga_deg, (first.moon_deg + first.sun_deg) % 360, places=9)
            self.assertEqual(first.tithi(), Tithi.KRISHNA_SAPTAMI)
            self.assertEqual(first.nakshatra(), Nakshatra.PUNARVASU)
            self.assertEqual(found.value[1].tithi(), Tithi.SHUKLA_SAPTAMI)
            with self.assertRaises(TeistroError) as none:
                ctx.almanac.limb_angles(place=kathmandu, instants=[])
            self.assertEqual(none.exception.field, "limbAngles.instants")

    def test_an_almanac_reads_the_seasons_blackouts(self) -> None:
        """Chaturmas, the malmas and Kharmas over 2026 by `nepali-drik`
        (`03-design/panchanga-reach.md` §2): five stretches in order, the
        malmas in May and June, and asta refused by name since it is the
        muhurta search's own."""
        from teistro import BlackoutKind

        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            found = ctx.almanac.blackouts(
                from_date=date(Calendar.GREGORIAN, 2026, 1, 1),
                to_date=date(Calendar.GREGORIAN, 2026, 12, 31),
                utc_offset_seconds=20700,
                kinds=[BlackoutKind.CHATURMAS, BlackoutKind.ADHIKA_MASA, BlackoutKind.KHARMAS],
            )
            self.assertEqual(
                [one.kind for one in found.value],
                [
                    BlackoutKind.KHARMAS,
                    BlackoutKind.KHARMAS,
                    BlackoutKind.ADHIKA_MASA,
                    BlackoutKind.CHATURMAS,
                    BlackoutKind.KHARMAS,
                ],
            )
            malmas = found.value[2].at
            self.assertTrue(2461177 < malmas.from_jd < malmas.to_jd < 2461207)
            with self.assertRaises(TeistroError) as asta:
                ctx.almanac.blackouts(
                    from_date=date(Calendar.GREGORIAN, 2026, 1, 1), utc_offset_seconds=20700, kinds=[BlackoutKind.GURU_ASTA]
                )
            self.assertEqual(asta.exception.field, "blackouts.kinds")

    def test_an_almanac_schedules_the_first_year_after_a_death(self) -> None:
        """A death at 10:00 on 20 October 2026 in Kathmandu: the
        *Dharmasindhu*'s sixteen shraddhas each with its place, the first
        monthly first, fifteen drawn to the sapindana's day, and the
        sapindana on its own; under Dhakal's readings for Nepal the first
        abdika lies on the eleventh day and the second follows
        (`03-design/shraddha.md` §3.3)."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1337))
        grandfather: FirstYearRequest = {"key": "GRANDFATHER", "at": 2461333.677083}
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            found = ctx.almanac.first_year(place=kathmandu, utc_offset_seconds=20700, request=grandfather)
            value = found.value
            self.assertTrue(found.provenance.input_hash)
            self.assertEqual(value.key, "GRANDFATHER")
            self.assertEqual(sum(1 for rite in value.rites if rite.place is not None), 16)
            self.assertEqual(sum(1 for rite in value.rites if rite.drawn_to is not None), 15)
            self.assertEqual(value.rites[0].rite, "ADYA_MASIKA")
            sapindana = [rite for rite in value.rites if rite.rite == "SAPINDANA"]
            self.assertEqual(len(sapindana), 1)
            self.assertEqual(sapindana[0].day, value.sapindana)

            nepal: FirstYearRequest = {**grandfather, "firstAbdika": "ELEVENTH_DAY", "firstYearAdhika": "NIJA"}
            barkhi = ctx.almanac.first_year(place=kathmandu, utc_offset_seconds=20700, request=nepal).value
            abdikas = {rite.year: rite.day for rite in barkhi.rites if rite.rite == "ABDIKA"}
            self.assertEqual(abdikas.get(1), barkhi.eleventh_day)
            self.assertIn(2, abdikas)

            unkeyed: FirstYearRequest = {**grandfather, "key": ""}
            with self.assertRaises(TeistroError) as empty:
                ctx.almanac.first_year(place=kathmandu, utc_offset_seconds=20700, request=unkeyed)
            self.assertEqual(empty.exception.field, "firstYear.request.key")

    def test_a_day_is_said_in_sentences(self) -> None:
        """English and Nepali say one day, and Hindi is refused on `locale`
        (`03-design/day-in-sentences.md`)."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        day = date(Calendar.GREGORIAN, 2026, 3, 18)
        with self.teistro.context(**nepal_official()) as sky:
            en = sky.almanac.sentences(date=day, place=kathmandu, utc_offset_seconds=20700, locale="en-Latn")
            self.assertEqual(en.sentences[0].text, "The day is Wednesday.")
            self.assertFalse(en.draft)
            ne = sky.almanac.sentences(date=day, place=kathmandu, utc_offset_seconds=20700, locale="ne-Deva-NP")
            self.assertEqual(ne.sentences[0].text, "यो दिन बुधबार हो।")
            self.assertFalse(ne.draft)
            hi = sky.almanac.sentences(date=day, place=kathmandu, utc_offset_seconds=20700, locale="hi-Deva-IN")
            self.assertEqual(hi.sentences[0].text, "यह दिन बुधवार है।")
            self.assertFalse(hi.draft)
            with self.assertRaises(TeistroError) as refused:
                sky.almanac.sentences(date=day, place=kathmandu, utc_offset_seconds=20700, locale="xx-Latn")
            self.assertEqual(refused.exception.field, "locale")
            # The same day asked on Nepal's zone is the day on +05:45; both
            # clocks together are refused naming `zone`.
            zone = iana_zone("Asia/Kathmandu")
            self.assertEqual(sky.almanac.sentences(date=day, place=kathmandu, zone=zone, locale="en-Latn"), en)
            with self.assertRaises(TeistroError) as both:
                sky.almanac.sentences(date=day, place=kathmandu, utc_offset_seconds=20700, zone=zone)
            self.assertEqual(both.exception.field, "sentences.zone")

    def test_the_festivals_observer_keeps_one_traditions_ekadashi(self) -> None:
        """`festivals.observer` (`03-design/festival-traditions.md`, SR-116):
        the text's S8 row on Bhadrapada's bright 11th of 2023 at Delhi gives
        the Smarta fast the 25th and the Vaishnava's the 26th; each observer
        keeps its own by the setting alone, the next Ekadashi included, and
        an observer no tradition is refused by its field."""
        delhi = Observer(latitude_deg=Latitude(28.6139), longitude_deg=Longitude(77.209), altitude_m=Altitude(216))

        def fasts(observer: Optional[str]) -> List[str]:
            settings = {"festivals": {"observer": observer}} if observer else None
            with self.teistro.context(ephemeris=Ephemeris.BUILTIN, settings=settings) as sky:
                answer = sky.almanac.festivals(
                    from_date=date(Calendar.GREGORIAN, 2023, 9, 20),
                    to_date=date(Calendar.GREGORIAN, 2023, 9, 30),
                    place=delhi,
                    utc_offset_seconds=19800,
                    festivals={"rules": "DHARMASINDHU"},
                )
                return [f"{fast.rule} {fast.day.day}" for fast in answer.ekadashis]

        self.assertEqual(fasts(None), ["EKADASHI_VAISHNAVA 26", "EKADASHI_SMARTA 25", "EKADASHI_SMARTA_RENUNCIANT 26"])
        self.assertEqual(fasts("SMARTA"), ["EKADASHI_SMARTA 25"])
        self.assertEqual(fasts("VAISHNAVA"), ["EKADASHI_VAISHNAVA 26"])
        with self.teistro.context(
            ephemeris=Ephemeris.BUILTIN, settings={"festivals": {"observer": "VAISHNAVA"}}
        ) as sky:
            # Midnight of 20 September 2023 at Delhi, in UTC.
            found = sky.almanac.next(after=2460207.2708333335, place=delhi, utc_offset_seconds=19800, kind="EKADASHI")
            self.assertEqual((found.keys, found.day.day), (("EKADASHI_VAISHNAVA",), 26))
        with self.assertRaises(TeistroError) as refused:
            self.teistro.context(settings={"festivals": {"observer": "SHAIVA"}})
        self.assertEqual(refused.exception.field, "settings.festivals.observer")

    def test_the_next_sankranti_and_a_packs_festival_are_found(self) -> None:
        """From noon on 1 January 2026 at Kathmandu, Maghe sankranti on the
        15th, found in the first window, and Vijaya Dashami found within
        the default 400 days; a search too short is refused on `limitDays`
        (`03-design/next-occurrence.md`)."""
        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.teistro.context(**nepal_official()) as sky:
            sankranti = sky.almanac.next(after=2461042.0, place=kathmandu, utc_offset_seconds=20700, kind="SANKRANTI")
            self.assertEqual(sankranti.keys, ("MAKARA_SANKRANTI",))
            self.assertEqual((sankranti.day.month, sankranti.day.day), (1, 15))
            self.assertEqual((sankranti.searched_days, sankranti.limit_days), (32, 400))
            self.assertEqual(len(sankranti.festivals.dated), 1)
            dashami = sky.almanac.next(
                after=2461042.0,
                place=kathmandu,
                utc_offset_seconds=20700,
                rule="VIJAYA_DASHAMI",
                festivals={"rules": "NEPAL_PANCHANGA"},
            )
            self.assertEqual(dashami.keys, ("VIJAYA_DASHAMI",))
            self.assertEqual(dashami.festivals.observances[0].rule, "VIJAYA_DASHAMI")
            with self.assertRaises(TeistroError) as short:
                sky.almanac.next(
                    after=2461042.0,
                    place=kathmandu,
                    utc_offset_seconds=20700,
                    rule="VIJAYA_DASHAMI",
                    festivals={"rules": "NEPAL_PANCHANGA"},
                    limit_days=20,
                )
            self.assertEqual(short.exception.field, "limitDays")

    def test_a_festival_answer_carries_the_holidays_it_was_asked_for(self) -> None:
        """BS 2083's Dashain as its notice prints it, Asoj 31 to Kartik 6,
        and BS 2085's Tihar, which no notice lists, parted by the leap
        Kartik (`03-design/nepal-gazette-holidays.md` §7)."""
        from teistro import FestivalRequest, KeptHoliday, date
        from teistro.catalogue import Calendar, HolidayScope

        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        asked: FestivalRequest = {"rules": "NEPAL_PANCHANGA", "holidays": "NEPAL_GAZETTE"}

        def days(kept: KeptHoliday) -> "list[tuple[int, int, int, int]]":
            return [(r.first.month, r.first.day, r.last.month, r.last.day) for r in kept.runs]

        with self.teistro.context(**nepal_official()) as sky:

            def held(year: int, group: str, festivals: FestivalRequest) -> "list[KeptHoliday]":
                day = date(Calendar.BIKRAM_SAMBAT, year, 7, 1)
                answer = sky.almanac.festivals(
                    from_date=day, to_date=day, place=kathmandu, utc_offset_seconds=20700, festivals=festivals
                )
                return [kept for kept in answer.holidays if kept.holiday.group == group]

            (dashain,) = held(2083, "DASHAIN", asked)
            self.assertEqual((dashain.basis, dashain.follows, dashain.parted), ("PUBLISHED", None, False))
            self.assertEqual(days(dashain), [(6, 31, 7, 6)])
            self.assertIs(dashain.holiday.scope, HolidayScope.NATIONAL)
            assert dashain.holiday.first is not None
            self.assertEqual((dashain.holiday.first["month"], dashain.holiday.first["day"]), (6, 31))
            self.assertEqual(dashain.holiday.changes, ())
            (tihar,) = held(2085, "TIHAR", asked)
            self.assertEqual((tihar.basis, tihar.follows, tihar.parted), ("EXPECTED", 2083, True))
            self.assertEqual(days(tihar), [(7, 1, 7, 1), (8, 2, 8, 4)])
            self.assertIsNone(tihar.holiday.first)
            self.assertEqual(held(2083, "DASHAIN", {"rules": "NEPAL_PANCHANGA"}), [])

    def test_a_festival_group_spans_its_members_and_marks_a_gap_day(self) -> None:
        """BS 2083's Tihar, 7 to 11 November 2026, asked of Kartik 23 alone:
        the span is whole and the 9th is the cows' worship (C2301); and the
        next Dashain from 1 January 2026 is its span of 11 to 25 October,
        the 19th a gap between the Mahashtami and the Mahanavami
        (`03-design/festival-groups.md`, SR-125)."""
        from teistro import date
        from teistro.catalogue import Calendar

        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.teistro.context(**nepal_official()) as sky:
            answer = sky.almanac.festivals(
                from_date=date(Calendar.GREGORIAN, 2026, 11, 9),
                to_date=date(Calendar.GREGORIAN, 2026, 11, 9),
                place=kathmandu,
                utc_offset_seconds=20700,
                festivals={"rules": "NEPAL_PANCHANGA"},
            )
            (tihar,) = answer.groups
            self.assertEqual((tihar.group, tihar.main), ("TIHAR", "LAKSHMI_PUJA"))
            self.assertEqual(
                [f"{d.day.day}:{'-' if d.gap else '+'.join(d.members)}" for d in tihar.days],
                [
                    "7:KAG_TIHAR",
                    "8:LAKSHMI_PUJA+KUKUR_TIHAR+NARAK_CHATURDASHI+SUKHRATRI",
                    "9:GAI_PUJA",
                    "10:GORU_PUJA+GOVARDHAN_PUJA+MHA_PUJA+HALI_TIHAR",
                    "11:YAMA_DWITIYA+KIJA_PUJA",
                ],
            )
            self.assertTrue(all(m.day is not None for m in tihar.members))
            dashain = sky.almanac.next(
                after=2461041.76,
                place=kathmandu,
                utc_offset_seconds=20700,
                group="DASHAIN",
                festivals={"rules": "NEPAL_PANCHANGA"},
            )
            assert dashain.group is not None
            self.assertEqual((dashain.day.month, dashain.day.day), (10, 11))
            self.assertEqual((dashain.group.last.month, dashain.group.last.day), (10, 25))
            gap = dashain.group.days[8]
            self.assertEqual((gap.day.day, gap.gap), (19, True))
            self.assertEqual(len(dashain.keys), 8)
            with self.assertRaises(TeistroError) as unknown:
                sky.almanac.next(
                    after=2461041.76,
                    place=kathmandu,
                    utc_offset_seconds=20700,
                    group="HOLI",
                    festivals={"rules": "NEPAL_PANCHANGA"},
                )
            self.assertEqual(unknown.exception.field, "group")

    def test_a_kshaya_lunation_keeps_both_months_festivals_and_says_why(self) -> None:
        """In 1983 the lunation from 14 January is Pausha and Magha both:
        Shivaratri keeps its tithi in it and names the clause and the texts
        that placed it (SR-93, `03-design/festival-malamasa.md`)."""
        from teistro import Malamasa, date
        from teistro.catalogue import Calendar

        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.teistro.context(**nepal_official()) as sky:
            answer = sky.almanac.of(
                from_date=date(Calendar.GREGORIAN, 1983, 2, 9),
                to_date=date(Calendar.GREGORIAN, 1983, 2, 13),
                place=kathmandu,
                utc_offset_seconds=20700,
                festivals={"rules": "NEPAL_PANCHANGA"},
            ).festivals
            assert answer is not None
            shivaratri = next(o for o in answer.observances if o.rule == "SHIVARATRI")
            self.assertEqual((shivaratri.day.month, shivaratri.day.day), (2, 11))
            assert shivaratri.malamasa is not None
            self.assertIsInstance(shivaratri.malamasa, Malamasa)
            self.assertEqual(shivaratri.malamasa.clause, "KSHAYA_SECOND")
            self.assertIn("Dharmasindhu", shivaratri.malamasa.source)

    def test_anniversaries_over_a_span_name_the_rule_of_each_day(self) -> None:
        """A barkhi and an event over two years at Kathmandu, each day naming
        the rule that chose it, and a span too long refused on `years`
        (`03-design/anniversary-span.md`)."""
        origin: Any = {"by": "LUNAR", "month": "KARTIKA", "tithi": "SHUKLA_DASHAMI"}
        def asked(years: int) -> Any:
            return {
                "fromYear": 2026,
                "years": years,
                "latitudeDeg": 27.7172,
                "longitudeDeg": 85.324,
                "altitudeM": 1400.0,
                "utcOffsetSeconds": 20700,
                "anniversaries": [
                    {"key": "BARKHI", "origin": origin},
                    {"key": "WEDDING", "origin": origin, "kind": "EVENT"},
                ],
            }

        with self.teistro.context(**nepal_official()) as sky:
            span = sky.almanac.anniversaries(asked(2))
            self.assertEqual(len(span.anniversaries), 4)
            barkhi = next(day for day in span.anniversaries if day.key == "BARKHI")
            self.assertEqual(barkhi.kind, "EKODDISHTA")
            self.assertEqual(barkhi.day_rule.at.window, "DAY_MUHURTA")
            self.assertIn(barkhi.day_rule.tithi, ("ORDINARY", "KSHAYA", "VRIDDHI"))
            self.assertIn("Dharmasindhu", barkhi.day_rule.source)
            wedding = next(day for day in span.anniversaries if day.key == "WEDDING")
            self.assertEqual(wedding.kind, "EVENT")
            self.assertEqual(wedding.day_rule.at.window, "SUNRISE")
            self.assertIn("convention", wedding.day_rule.source)
            with self.assertRaises(TeistroError) as long_span:
                sky.almanac.anniversaries(asked(101))
            self.assertEqual(long_span.exception.field, "anniversaries.years")

    def test_a_rules_days_are_answered_year_by_year(self) -> None:
        """Pausha's bright Ekadashi at Kathmandu falls twice in 2025 and on
        no day of 2026, each year listing what its dates hold, and a span
        too long is refused on `years` (`03-design/rule-years.md`)."""

        def asked(years: int) -> Any:
            return {
                "fromYear": 2025,
                "years": years,
                "latitudeDeg": 27.7172,
                "longitudeDeg": 85.324,
                "altitudeM": 1400.0,
                "utcOffsetSeconds": 20700,
                "rule": "PAUSHA_PUTRADA_EKADASHI",
                "festivals": {"rules": "NEPAL_PANCHANGA"},
            }

        with self.teistro.context(**nepal_official()) as sky:
            span = sky.almanac.occurrences(asked(2))
            self.assertEqual(span.keys, ("PAUSHA_PUTRADA_EKADASHI",))
            self.assertEqual(tuple(year.year for year in span.years), (2025, 2026))
            self.assertEqual(
                tuple((d.day.month, d.day.day, d.keys) for d in span.years[0].days),
                ((1, 10, ("PAUSHA_PUTRADA_EKADASHI",)), (12, 30, ("PAUSHA_PUTRADA_EKADASHI",))),
            )
            self.assertEqual(span.years[1].days, ())
            self.assertEqual((span.years[0].first.month, span.years[0].first.day), (1, 1))
            self.assertTrue(any(c.knob == "festival.years" for c in span.provenance.applied_conventions))
            with self.assertRaises(TeistroError) as long_span:
                sky.almanac.occurrences(asked(51))
            self.assertEqual(long_span.exception.field, "occurrences.years")

    def test_an_almanac_writes_its_festivals_as_an_icalendar_feed(self) -> None:
        """Dashain 2025 at Kathmandu: one event for each observance and fast
        the festival answer gives, Vijaya Dashami on 2 October, every line
        CRLF and at most 75 octets, and the same request the same bytes
        (`03-design/icalendar.md`)."""
        season: Dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2025, 9, 20),
            "to_date": date(Calendar.GREGORIAN, 2025, 11, 10),
            "place": Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)),
            "utc_offset_seconds": 20700,
            "festivals": {"rules": "NEPAL_PANCHANGA"},
        }
        with self.teistro.context(**nepal_official()) as sky:
            ics = sky.almanac.festival_calendar(**season, stamp_unix_seconds=1767225600, name="Dashain")
            hinted = sky.almanac.festival_calendar(
                **season,
                stamp_unix_seconds=1767225600,
                color="gold",
                categories=["Nepal"],
                alarm={"triggerMinutes": -60},
                events=[{"uid": "mine@app", "summary": "Mine", "day": {"year": 2025, "month": 10, "day": 5}}],
            )
            self.assertIn("COLOR:gold\r\n", hinted)
            self.assertIn("UID:mine@app\r\n", hinted)
            self.assertIn("BEGIN:VALARM\r\n", hinted)
            digest = sky.almanac.digest(
                first=season["from_date"],
                place=season["place"],
                utc_offset_seconds=20700,
                days=3,
                festivals=season["festivals"],
            )
            self.assertEqual(decode_digest(digest).day_count, 3)
            with self.assertRaises(TeistroError):
                sky.almanac.digest(first=season["from_date"], place=season["place"], utc_offset_seconds=20700, days=0)
            self.assertTrue(ics.startswith("BEGIN:VCALENDAR\r\nVERSION:2.0\r\n"))
            self.assertIn("X-WR-CALNAME:Dashain\r\n", ics)
            answer = sky.almanac.festivals(**season)
            self.assertEqual(
                ics.count("DTSTART;VALUE=DATE:"), len(answer.observances) + len(answer.ekadashis) + len(answer.dated)
            )
            # And a timed event for each fast's parana.
            parana = sum(1 for fast in answer.ekadashis if fast.parana is not None and fast.parana.kept is not None)
            self.assertGreater(parana, 0)
            self.assertEqual(ics.count("\r\nDTSTART:"), parana)
            # Kartik's sankranti on the first of the Bikram Sambat month.
            tula = next(day for day in answer.dated if day.rule == "TULA_SANKRANTI")
            self.assertEqual((tula.rule, tula.day.month, tula.day.day), ("TULA_SANKRANTI", 10, 18))
            self.assertEqual((tula.on.calendar, tula.on.month, tula.on.day), (Calendar.BIKRAM_SAMBAT, 7, 1))
            self.assertIn(
                "DTSTART;VALUE=DATE:20251002\r\nDTEND;VALUE=DATE:20251003\r\nSUMMARY:Vijaya Dashami\r\n",
                ics.replace("\r\n ", ""),
            )
            for line in ics.split("\r\n"):
                self.assertLessEqual(len(line.encode()), 75, line)
            self.assertEqual(sky.almanac.festival_calendar(**season, stamp_unix_seconds=1767225600, name="Dashain"), ics)
            self.assertNotIn("REFRESH-INTERVAL", sky.almanac.festival_calendar(**season, refresh_minutes=None))
            with self.assertRaises(TeistroError) as refused:
                sky.almanac.festival_calendar(**{**season, "utc_offset_seconds": 10**6})
            self.assertEqual(refused.exception.field, "festivalCalendar.utcOffsetSeconds")

    def test_a_provider_and_a_named_ephemeris_together_are_refused(self) -> None:
        """Each answers one question, so both together is a refusal."""
        # The refusal happens before anything touches the provider, so
        # the base class as it stands is provider enough: `name`,
        # `bodies` and `positions` are attributes with defaults.
        with self.assertRaises(ValueError) as caught:
            self.teistro.context(
                ephemeris=Ephemeris.BUILTIN, provider=EphemerisProvider()
            )
        self.assertIn("give one of them", str(caught.exception))

    def test_a_context_without_an_ephemeris_says_so(self) -> None:
        with self.teistro.context(profile=PROFILE) as bare:
            with self.assertRaises(TeistroError):
                bare.engine  # noqa: B018

    def test_an_area_is_a_value_that_can_be_held_and_passed(self) -> None:
        """An area is built once with the context and kept.

        That is what makes the grouping worth having rather than merely
        tidy: a consumer may hold one and pass it to something that needs
        only that much of the SDK (`03-design/surface-areas.md`).
        """
        calendar = self.ctx.calendar
        self.assertIs(calendar, self.ctx.calendar, "the same object every read")
        self.assertTrue(calendar.is_leap(Calendar.GREGORIAN, 2024))
        self.assertGreater(self.ctx.time.delta_t(2451545.0).seconds, 60)
        self.assertEqual(self.ctx.keys.name(self.ctx.keys.id("graha.SUN")), "graha.SUN")

    def test_a_drawing_names_a_layout_and_a_varga_or_is_refused(self) -> None:
        """A drawing is a `(ChartLayout, Varga)` pair; anything else is
        refused naming its place in the list, before the boundary is
        crossed (`03-design/chart-geometry.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(0)
        )
        for wrong in ((Varga.D1, ChartLayout.NORTH_INDIAN), (ChartLayout.NORTH_INDIAN,), "north_indian"):
            with self.subTest(wrong=wrong), self.assertRaises(TeistroError) as caught:
                self.ctx.chart.found(
                    instant=2451545.0,
                    place=observer,
                    utc_offset_seconds=0,
                    drawings=[(ChartLayout.SOUTH_INDIAN, Varga.D9), wrong],  # type: ignore[list-item]
                )
            self.assertEqual(caught.exception.field, "drawings[1]")

    def test_a_chart_handed_out_alone_carries_its_own_hash(self) -> None:
        """A batch's provenance hashes the list; a chart of it carries the
        hash of its own value, which is what a stored chart is checked
        against (STATUS 2h). The provenance is typed, and a key the SDK does
        not write is refused rather than passed through."""
        place = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        batch = self.ctx.chart.found_many(
            instants=[2451545.0, 2451546.0], place=place, utc_offset_seconds=20700
        )
        first, second = batch.at(0).provenance, batch.at(1).provenance
        whole = batch.provenance
        self.assertEqual(len({first.content_hash, second.content_hash, whole.content_hash}), 3)
        self.assertEqual(first.settings_hash, whole.settings_hash)
        self.assertEqual(first.sdk_version, whole.sdk_version)
        stored = decode_provenance(json.loads(batch.provenance_json))
        self.assertEqual(stored, whole)
        with self.assertRaises(ValueError):
            decode_provenance({**json.loads(batch.provenance_json), "confidence": "MAYBE"})

    def test_the_surya_siddhanta_opens_by_name_and_its_chart_says_so(self) -> None:
        """A classical astronomy's chart is the text's throughout
        (docs/03-design/classical-chart.md), and the envelope says which
        parts; a modern chart's says nothing."""
        place = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        at: dict[str, Any] = {
            "instant": 2447995.4895833335,
            "place": place,
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(
            profile="surya-siddhanta",
            ephemeris=Ephemeris.SURYA_SIDDHANTA,
        ) as text:
            deviation = text.chart.found(**at).provenance.deviation
        assert deviation is not None
        self.assertEqual(deviation.model, "SURYA_SIDDHANTA")
        self.assertEqual(
            deviation.detail,
            "the zodiac, the places, the angles and the day are the provider's own",
        )
        self.assertIsNone(self.ctx.chart.found(**at).provenance.deviation)

    def test_a_charts_day_is_the_almanacs_and_its_date_converts(self) -> None:
        """A chart's day and an almanac's are one record, and its date is the
        one `calendar.convert` takes. Before, Python flattened the weekday
        and the sunrise onto the chart and left the rest out."""
        place = Observer(
            latitude_deg=Latitude(27.7172),
            longitude_deg=Longitude(85.324),
            altitude_m=Altitude(1400),
        )
        day = self.ctx.chart.found(
            instant=2451545.0, place=place, utc_offset_seconds=20700
        ).day
        self.assertEqual(
            self.ctx.almanac.day(date=day.date, place=place, utc_offset_seconds=20700).day,
            day,
        )
        self.assertEqual(
            (day.date.calendar, day.date.era, day.date.year, day.date.month, day.date.day),
            (Calendar.BIKRAM_SAMBAT, Era.VIKRAMA, 2056, 9, 17),
        )
        gregorian = self.ctx.calendar.convert(day.date, Calendar.GREGORIAN)
        self.assertEqual((gregorian.year, gregorian.month, gregorian.day), (2000, 1, 1))
        self.assertEqual(day.vara, Vara.SHANIVARA)
        self.assertTrue(day.sunrise < day.sunset < 2451545.0 < day.next_sunrise)
        self.assertIsNone(day.polar)
        self.assertEqual(day.convention, Sunrise.CENTRE_REFRACTION)
        self.assertIsNone(day.custom_altitude_deg)

        # A custom altitude is a number and no named convention.
        custom = {"day": {"sunrise": {"kind": "CUSTOM", "altitude_deg": -0.5}}}
        with self.teistro.context(
            profile=PROFILE, settings=custom, test_provider=True
        ) as ctx:
            own = ctx.chart.found(instant=2451545.0, place=place, utc_offset_seconds=20700).day
            self.assertEqual((own.convention, own.custom_altitude_deg, own.air), (None, -0.5, None))

        # An air named for a refracted convention: what was left out comes
        # back resolved at the place, 856 hPa at 1400 m, and the thinner
        # air lifts the Sun less, so it clears the horizon later than under
        # the fixed 34 arcminutes.
        def refracted(sunrise: dict[str, Any]) -> Any:
            with self.teistro.context(
                profile=PROFILE, settings={"day": {"sunrise": sunrise}}, test_provider=True
            ) as each:
                return each.chart.found(
                    instant=2451545.0, place=place, utc_offset_seconds=20700
                ).day

        almanac = refracted({"kind": "NAMED", "which": "UPPER_LIMB_REFRACTION"})
        standard = refracted(
            {"kind": "ATMOSPHERIC", "which": "UPPER_LIMB_REFRACTION", "air": {}}
        )
        self.assertIsNone(almanac.air)
        self.assertEqual(standard.convention, Sunrise.UPPER_LIMB_REFRACTION)
        self.assertAlmostEqual(standard.air.pressure_hpa, 855.99, delta=0.01)
        self.assertEqual(standard.air.temperature_c, 15.0)
        later = (standard.sunrise - almanac.sunrise) * 86400.0
        self.assertTrue(20.0 < later < 35.0, later)
        weather = refracted(
            {
                "kind": "ATMOSPHERIC",
                "which": "LOWER_LIMB_REFRACTION",
                "air": {"pressure_hpa": 870.0, "temperature_c": -4.5},
            }
        )
        self.assertEqual(weather.air, Air(pressure_hpa=870.0, temperature_c=-4.5))
        with self.assertRaisesRegex(TeistroError, "does not refract"):
            refracted({"kind": "ATMOSPHERIC", "which": "CENTRE_NO_REFRACTION", "air": {}})

        # SR-102 and SR-113: the Moon rises by `day.moonrise`, the almanacs'
        # upper limb with refraction, not by the day's sunrise; the dip of
        # `day.horizon` lowers both bodies' horizons.
        def almanac_day(settings: dict[str, Any]) -> tuple[float, Any, float]:
            """(sunrise, convention, first moonrise) over the built-in sky,
            whose Moon has her real distance, read before the context
            closes."""
            with self.teistro.context(
                profile="nepali-drik", settings=settings, ephemeris=Ephemeris.BUILTIN
            ) as each:
                one = each.almanac.of(
                    from_date=date(Calendar.GREGORIAN, 2026, 1, 5),
                    to_date=date(Calendar.GREGORIAN, 2026, 1, 5),
                    place=place,
                    utc_offset_seconds=20700,
                )[0]
                rise = next(event.instant for event in one.moon_events if event.rise)
                return (one.day.sunrise, one.day.convention, rise)

        level = almanac_day({})
        centred = almanac_day({"day": {"moonrise": {"kind": "NAMED", "which": "CENTRE_REFRACTION"}}})
        self.assertEqual(level[0], centred[0])
        later = (centred[2] - level[2]) * 86400.0
        self.assertTrue(55.0 < later < 110.0, later)
        dipped = almanac_day({"day": {"horizon": {"dip": "REFRACTED"}}})
        self.assertEqual(dipped[1], Sunrise.CENTRE_REFRACTION)
        self.assertLess(dipped[0], level[0])
        self.assertLess(dipped[2], level[2])
        with self.assertRaises(TeistroError) as refused:
            almanac_day({"day": {"moonrise": {"kind": "CUSTOM", "altitude_deg": 91}}})
        self.assertTrue(refused.exception.field.endswith("day.moonrise"), refused.exception.field)

        # Tromsø at midsummer: civil midnight holds the instant and says so,
        # and so does the nearest event's synthesised day.
        tromso = Observer(
            latitude_deg=Latitude(69.65), longitude_deg=Longitude(18.96), altitude_m=Altitude(0)
        )
        def policy(name: str) -> dict[str, object]:
            return {"day": {"polar_day_policy": name}}

        with self.teistro.context(
            profile=PROFILE, settings=policy("CIVIL_MIDNIGHT"), test_provider=True
        ) as ctx:
            polar = ctx.chart.found(
                instant=2451716.5, place=tromso, utc_offset_seconds=7200
            ).day.polar
            self.assertEqual(polar, PolarDay(kind=PolarKind.DAY, policy=PolarDayPolicy.CIVIL_MIDNIGHT))
        with self.teistro.context(
            profile=PROFILE, settings=policy("NEAREST_EVENT"), test_provider=True
        ) as ctx:
            # Each polar date is a day of its own (C1900).
            polar = ctx.chart.found(
                instant=2451716.5, place=tromso, utc_offset_seconds=7200
            ).day.polar
            self.assertEqual(polar, PolarDay(kind=PolarKind.DAY, policy=PolarDayPolicy.NEAREST_EVENT))

    def test_a_chart_carries_the_day_it_belongs_to_and_both_house_readings(self) -> None:
        """A founded chart knows more than where the grahas are: which arc
        of its day it fell in and how far through, the lagna at the sunrise
        that opened it, the ayanamsha applied, and the twelve bhavas under
        the chalit beside the ones under the placement system. None of it
        had been read from Python
        (`03-design/binding-exercise-measured.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172),
            longitude_deg=Longitude(85.324),
            altitude_m=Altitude(1400),
        )
        chart = self.ctx.chart.found(
            instant=2451545.0, place=observer, utc_offset_seconds=20700, houses=True
        )

        self.assertIn(chart.day_part, (DayPart.DAYLIGHT, DayPart.NIGHT))
        self.assertGreaterEqual(chart.day_elapsed, 0.0)
        self.assertLessEqual(chart.day_elapsed, 1.0)
        self.assertGreaterEqual(chart.day_lagna_deg, 0.0)
        self.assertLess(chart.day_lagna_deg, 360.0)
        # The context is sidereal, so an ayanamsha was applied -- and it is
        # named, where the blob had carried it and nothing had read it.
        self.assertNotEqual(chart.ayanamsha_offset_deg, 0.0)
        self.assertEqual(chart.ayanamsha, Ayanamsha.LAHIRI)
        self.assertFalse(chart.ayanamsha_custom)
        # A tropical chart has none, which is not an ayanamsha of nought.
        with self.teistro.context(
            profile=PROFILE,
            settings={"frame": {"zodiac": "TROPICAL"}},
            test_provider=True,
        ) as tropical:
            western = tropical.chart.found(
                instant=2451545.0, place=observer, utc_offset_seconds=20700
            )
            self.assertIsNone(western.ayanamsha)
            self.assertFalse(western.ayanamsha_custom)

        # A custom ayanamsha a settings document names (SR-112): Spica held
        # at 180° founds the chart where True Chitra does, and the chart says
        # the zodiac is the settings' own; a value carried by a named
        # precession is accepted too.
        def under(ayanamsha: dict[str, object]) -> float:
            with self.teistro.context(
                profile=PROFILE,
                settings={"frame": {"ayanamsha": ayanamsha}},
                test_provider=True,
            ) as custom:
                found = custom.chart.found(
                    instant=2451545.0, place=observer, utc_offset_seconds=20700
                )
                self.assertEqual(found.ayanamsha_custom, ayanamsha["kind"] != "CATALOGUED")
                return found.ayanamsha_offset_deg

        held = under({"kind": "ANCHORED", "star": "SPICA", "longitude_deg": 180.0})
        self.assertAlmostEqual(held, under({"kind": "CATALOGUED", "id": "TRUE_CHITRA"}), delta=1e-9)
        precessed = under(
            {
                "kind": "PRECESSED",
                "epoch_jd_tt": 2435553.5,
                "value_deg": 23.245560954594648,
                "basis": "MEAN",
                "precession": "IAU_2006",
            }
        )
        lahiri = under({"kind": "CATALOGUED", "id": "LAHIRI"})
        self.assertLess(abs(precessed - lahiri) * 3600, 0.01)

        # Both house readings are kept; the chalit is the other twelve,
        # each with its own centre and opening cusp.
        chalit = chart.chalit
        self.assertEqual(len(chalit), 12)
        for bhava in chalit:
            self.assertGreaterEqual(bhava.madhya_deg, 0.0)
            self.assertLess(bhava.madhya_deg, 360.0)
            self.assertGreaterEqual(bhava.sandhi_deg, 0.0)
            self.assertLess(bhava.sandhi_deg, 360.0)

    def test_a_divisional_chart_says_where_a_body_moved_and_where_it_stayed(self) -> None:
        """A varga placement knows the sign the division put a body in and
        whether that is the sign it was already in — the D1 leaves every
        body where it was, and a D9 rarely does."""
        observer = Observer(
            latitude_deg=Latitude(27.7172),
            longitude_deg=Longitude(85.324),
            altitude_m=Altitude(1400),
        )
        chart = self.ctx.chart.found(
            instant=2451545.0,
            place=observer,
            utc_offset_seconds=20700,
            vargas=[Varga.D1, Varga.D9],
        )
        first, ninth = chart.vargas
        self.assertEqual(first.varga, Varga.D1)
        self.assertTrue(
            all(placed.at.keeps_its_sign for placed in first.grahas),
            "the D1 is the rashi chart and moves nothing",
        )
        self.assertEqual(ninth.varga, Varga.D9)
        moved = [p for p in ninth.grahas if not p.at.keeps_its_sign]
        self.assertTrue(moved, "a navamsha moves most bodies")
        for placed in moved:
            self.assertNotEqual(placed.at.sign, placed.at.rashi)

    def test_the_last_error_is_the_failing_call_s_own(self) -> None:
        """A refusal crosses whole, and the context keeps the last one: a
        consumer that caught the exception can still read what the library
        said about it."""
        with self.assertRaises(TeistroError):
            self.ctx.intl.entity("graha.SUNN")
        last = self.ctx.last_error
        self.assertEqual(last.status, Status.UNSUPPORTED)
        self.assertIn("SUNN", last.message)

    def test_a_moon_chart_and_a_bhava_chalit_count_their_houses_from_what_they_name(self) -> None:
        """The Moon's chart keeps each sign's grahas and puts the Moon in
        house 1; the bhava chalit keeps the houses and moves the grahas
        (`03-design/chart-geometry.md` §7h)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(0)
        )
        lagna, moon, bhava = self.ctx.chart.found(
            instant=2451545.0,
            place=observer,
            utc_offset_seconds=20700,
            drawings=[
                (ChartLayout.NORTH_INDIAN, Varga.D1),
                (ChartLayout.NORTH_INDIAN, Varga.D1, ChartFrame.MOON),
                (ChartLayout.NORTH_INDIAN, Varga.D1, ChartFrame.BHAVA),
            ],
        ).drawings
        self.assertEqual(
            [d.counts_from for d in (lagna, moon, bhava)], [ChartFrame.LAGNA, ChartFrame.MOON, ChartFrame.BHAVA]
        )

        def by_sign(drawing: Drawing) -> dict[Rashi, list[str]]:
            return {cell.sign: list(cell.bodies) for cell in drawing.cells}

        def first(drawing: Drawing) -> DrawnCell:
            return next(cell for cell in drawing.cells if cell.house == 1)

        self.assertEqual(by_sign(moon), by_sign(lagna), "every sign holds the same grahas")
        self.assertIn("graha.MOON", first(moon).bodies, "the Moon stands in house 1")
        self.assertEqual([c.sign for c in moon.cells if c.lagna], [first(lagna).sign])
        self.assertEqual(
            [(c.house, c.sign) for c in bhava.cells], [(c.house, c.sign) for c in lagna.cells]
        )
        self.assertEqual(
            sorted(b for c in bhava.cells for b in c.bodies), sorted(b for c in lagna.cells for b in c.bodies)
        )

    def test_a_theme_writes_each_drawing_as_svg_and_a_wrong_one_is_refused(self) -> None:
        """A theme writes every drawing as SVG in the context's locale, and
        a wrong one is refused by its path (`03-design/render-svg.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        drawings = [(ChartLayout.NORTH_INDIAN, Varga.D1), (ChartLayout.WESTERN_WHEEL, Varga.D1)]

        def found(theme: Optional[Theme]) -> list[Drawing]:
            return self.ctx.chart.found(
                instant=2451545.0, place=observer, utc_offset_seconds=20700, drawings=drawings, theme=theme
            ).drawings

        self.assertIsNone(found(None)[0].svg, "no theme, no SVG")
        north, wheel = found("DARK")
        assert north.svg is not None and wheel.svg is not None
        self.assertTrue(north.svg.startswith('<svg xmlns="http://www.w3.org/2000/svg"'))
        self.assertIn('data-body="graha.SUN">सू', north.svg)
        self.assertIn('fill="#121212"', north.svg)
        self.assertIn("<line ", wheel.svg)

        glyphs = found({"extends": "LIGHT", "style": {"size": 600}, "content": {"body_form": "GLYPH"}})[0].svg
        assert glyphs is not None
        self.assertIn('viewBox="0 0 600 600"', glyphs)
        self.assertIn('data-body="graha.SUN">☉', glyphs)

        with self.assertRaises(TeistroError) as wrong:
            found({"style": {"ink": "black"}})
        self.assertEqual(wrong.exception.field, "theme.style.ink")
        # A theme is named by its key, as every other word is; the lowercase
        # name is refused with the keys it could have been.
        for name in ("sepia", "dark"):
            with self.assertRaises(TeistroError) as unknown:
                found(name)  # type: ignore[arg-type]
            self.assertEqual(unknown.exception.field, "theme.extends")
            self.assertIn('"DARK"', unknown.exception.hint or "")

    def test_rules_are_answered_in_the_same_crossing_and_a_wrong_one_is_refused(self) -> None:
        """A request's rules come back as each chart's `rules`, a consumer's own
        rule naming a shipped one by key, with the longevity readings; a rule
        that does not read is refused by its place
        (`03-design/rules-at-the-boundary.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )

        def found(rules: Optional[RuleRequest]) -> Optional[RulesReading]:
            return self.ctx.chart.found(
                instant=2451545.0, place=observer, utc_offset_seconds=20700, rules=rules
            ).rules

        self.assertIsNone(found(None), "no rules, no answers")
        answered = found({"shipped": ["NABHASAS"], "longevity": True})
        assert answered is not None
        present = answered["present"]
        self.assertTrue(present)
        for held in present:
            self.assertIsInstance(held["rule"], str)
            self.assertIs(held["result"]["present"], True)
        self.assertIsInstance(answered["longevity"]["ayurdaya"]["pindayu"]["years"], float)
        # Jeevasarman's span, worked as Pindayu (Jataka Parijata ch. 5 v. 17).
        self.assertEqual(answered["longevity"]["ayurdaya"]["jeevasarman"]["method"], "jeevasarman")
        self.assertEqual(answered["longevity"]["ayurdaya"]["rules"]["enmity"], "natural")
        # The spans read as *Jataka Parijata* reads them, and a choice
        # nothing reads refused.
        parijata: AyurdayaRules = {"enemy_exempt": "mars", "enmity": "compound", "rising": "every"}
        chosen = found({"longevity": True, "ayurdaya": parijata, "threePairs": {"saturn": "raises"}})
        assert chosen is not None
        rules = chosen["longevity"]["ayurdaya"]["rules"]
        self.assertEqual(
            (rules["enemy_exempt"], rules["enmity"], rules["rising"], rules["combine"]),
            ("mars", "compound", "every", "largest"),
        )
        with self.assertRaises(TeistroError) as unread:
            found({"ayurdaya": parijata})
        self.assertEqual(unread.exception.field, "rules.ayurdaya")
        # The rays, the note's by default, and as the verses read them.
        rays = answered["longevity"]["rasmi"]
        self.assertEqual(len(rays["grahas"]), 7)
        self.assertEqual(rays["rules"], {"place": "dwadasamsa"})
        self.assertIn(rays["class"], ("short", "medium", "long"))
        self.assertGreaterEqual(rays["grahas"][0]["basic_years"], rays["grahas"][0]["basic"])
        verse_rules: RasmiRules = {"place": "sign"}
        verse = found({"longevity": True, "rasmi": verse_rules})
        assert verse is not None
        self.assertEqual(verse["longevity"]["rasmi"]["rules"], {"place": "sign"})
        # v. 33: eight candidates, the lagna weighed by its Bhava bala.
        choice = answered["longevity"]["choice"]
        self.assertEqual(len(choice["candidates"]), 8)
        self.assertIs(choice["all_weighed"], True)
        # v. 34: each span in solar years too, 360 days a year to 365.
        pinda = next(c for c in choice["candidates"] if c["ayus"] == "pinda")
        self.assertAlmostEqual(pinda["solar_years"] * 365, pinda["years"] * 360)
        # v. 27: the dashas' span, a cycle of 120 years less what had run.
        self.assertTrue(100.0 <= answered["longevity"]["dasayus"]["years"] <= 120.0)
        # v. 26: the wheel of time's span, the note's figure's portion by default.
        self.assertEqual(answered["longevity"]["chakrayus"]["rules"], {"portion": "star"})
        by_pada: ChakrayusRules = {"portion": "pada"}
        pada = found({"longevity": True, "chakrayus": by_pada})
        assert pada is not None
        self.assertEqual(pada["longevity"]["chakrayus"]["rules"], {"portion": "pada"})
        # ch. 10: the ashtakavarga spans, the seven's years summed, and the
        # candidate Mars names carries their sum.
        spans = answered["longevity"]["ashtakavarga"]
        self.assertEqual(
            spans["rules"],
            {"measures": "parijata", "divisor": "thirty", "reductions": "verse", "occupied": "reduced"},
        )
        # v. 48: the lagna's own ashtakavarga holds 49 bindus.
        self.assertEqual(sum(spans["lagna"]["bindus"]), 49)
        self.assertAlmostEqual(sum(giver["years"] for giver in spans["grahas"]), spans["bhinna"])
        mars = next(c for c in choice["candidates"] if c["ayus"] == "bhinnashtakavarga")
        self.assertEqual(mars["years"], spans["bhinna"])
        balabhadra: AshtakavargaAyusRules = {
            "measures": "bphs",
            "divisor": "seven-over-twenty-seven",
            "reductions": "balabhadra",
            "occupied": "raw",
        }
        by_balabhadra = found({"longevity": True, "ashtakavarga": balabhadra})
        assert by_balabhadra is not None
        self.assertEqual(by_balabhadra["longevity"]["ashtakavarga"]["rules"], balabhadra)
        with self.assertRaises(TeistroError) as unread:
            found({"rasmi": verse_rules})
        self.assertEqual(unread.exception.field, "rules.rasmi")

        mine: RuleDefinition = {"key": "MINE", "category": "raja", "source": {"text": "BPHS"},
                "conditions": [{"type": "rule", "key": present[0]["rule"]}]}
        with_mine = found({"shipped": ["NABHASAS"], "rules": [mine]})
        assert with_mine is not None
        self.assertTrue(any(held["rule"] == "MINE" for held in with_mine["present"]))

        with self.assertRaises(TeistroError) as wrong:
            found({"rules": [{"key": "X", "category": "raja"}]})  # type: ignore[arg-type]
        self.assertEqual(wrong.exception.field, "rules.rules[0]")

    def test_plans_compose_in_the_same_crossing_and_render_with_nothing_in_between(self) -> None:
        """A request's plans come back as each chart's `plans`, holding no
        words — and this says them, by handing each item's `params` straight
        to `intl.render`. That is the property the crossing exists for: no
        step between the plan and the renderer
        (`03-design/plans-at-the-boundary.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )

        def found(interpret: Optional[PlanRequest], rules: Optional[RuleRequest] = None) -> Optional[Plans]:
            return self.ctx.chart.found(
                instant=2451545.0,
                place=observer,
                utc_offset_seconds=20700,
                rules=rules,
                interpret=interpret,
            ).plans

        self.assertIsNone(found(None), "no composer, no plans")
        plans = found(
            {
                "placements": True,
                "readings": True,
                "strength": True,
                "houses": True,
                "positions": True,
                "aspects": True,
                "conditions": True,
                "karakas": True,
                "chalit": True,
                "states": True,
                "bhavaBala": True,
                "vimshopaka": True,
                "panchanga": True,
                "dashaPhala": True,
                "ashtakavarga": True,
            },
            {"shipped": ["NABHASAS"]},
        )
        assert plans is not None
        self.assertTrue(plans["placements"], "every chart places its grahas")
        self.assertIsInstance(plans["readings"], list)
        # The strengths read the Shadbala, which this request never asked
        # for: a composer's own section is computed for it.
        self.assertEqual(
            len(plans["strength"]), 7 * 2, "a score and a sufficiency each"
        )
        # And the houses read the bhavas, which it never asked for either.
        self.assertEqual(len(plans["houses"]), 12 * 2, "a sign and a lord each")
        # And the positions read the same states the placements do.
        self.assertEqual(len(plans["positions"]), 10, "the lagna, then the nine")
        # The chalit needs no section: both readings are on the grahas.
        self.assertLessEqual(len(plans["chalit"]), 9, "at most one a graha")
        # The drishtis read the aspects section, never asked for either.
        self.assertTrue(plans["aspects"], "every chart holds a drishti")
        # The conditions and the karakas read the same states the
        # placements do, so one section serves four composers.
        self.assertGreaterEqual(
            len(plans["conditions"]), 18, "a dignity and a navamsha each"
        )
        self.assertEqual(len(plans["karakas"]), 15, "seven and eight")
        # The dasha phala reads its own section, computed for it like the
        # rest: three items a graha always, and a fourth only where the
        # placement tilts the dasha one way or the other.
        self.assertGreaterEqual(len(plans["dashaPhala"]), 9 * 3, "three each")
        self.assertLessEqual(len(plans["dashaPhala"]), 9 * 4, "four at most")
        # The states say the half of that section a placement never carried.
        self.assertGreaterEqual(len(plans["states"]), 9 * 3, "three a graha")
        # The almanac says the five limbs and the Moon's pada.
        self.assertEqual(len(plans["bhavaBala"]), 12, "one a bhava")
        self.assertEqual(len(plans["vimshopaka"]), 7 * 4, "seven by four")
        self.assertGreaterEqual(len(plans["panchanga"]), 6, "limbs and pada")
        self.assertLessEqual(len(plans["panchanga"]), 7, "and the day")
        # The Ashtakavarga reads its own section *and* the placements: a
        # graha's bindus are the ones of the sign it stands in.
        self.assertEqual(
            len(plans["ashtakavarga"]), 7 + 12, "a graha each, then a sign each"
        )

        said = 0
        for item in [
            *plans["placements"],
            *plans["readings"],
            *plans["strength"],
            *plans["houses"],
            *plans["positions"],
            *plans["aspects"],
            *plans["conditions"],
            *plans["karakas"],
            *plans["dashaPhala"],
            *plans["states"],
            *plans["panchanga"],
            *plans["bhavaBala"],
            *plans["vimshopaka"],
            *plans["ashtakavarga"],
        ]:
            self.assertTrue(item["key"].startswith("sdk."))
            rendered = self.ctx.intl.render(item["key"], item["params"])
            self.assertTrue(rendered.text, f"{item['key']} said nothing")
            self.assertEqual(rendered.is_fallback, 0, f"{item['key']} fell back")
            self.assertEqual(rendered.warning_count, 0, f"{item['key']} warned")
            said += 1
        self.assertGreater(said, 20, f"only {said} items said")

        # A reading says what the rules answered, so it needs rules beside it.
        with self.assertRaises(TeistroError) as alone:
            found({"readings": True})
        self.assertEqual(alone.exception.field, "interpret.readings")
        # The Sade Sati plan says what a window found, so it needs one beside
        # it; with one and no pack loaded it is present and empty, which is
        # an answer.
        with self.assertRaises(TeistroError) as unsearched:
            found({"sadeSati": True})
        self.assertEqual(unsearched.exception.field, "interpret.sadeSati")
        periods = self.ctx.chart.found(
            instant=2451545.0,
            place=observer,
            utc_offset_seconds=20700,
            sade_sati={"from": 2451545.0, "to": 2462502.5},
            interpret={"sadeSati": True},
        )
        assert periods.plans is not None and periods.sade_sati is not None
        self.assertEqual(periods.plans["sadeSati"], [], "no pack, no words")
        self.assertTrue(periods.sade_sati.sade_sati, "the report is on the chart beside the plan")
        # The transits are said one plan an instant, from the readings beside
        # them, and need no corpus; asked without a gochar request, refused.
        with self.assertRaises(TeistroError) as untransited:
            found({"gochar": True})
        self.assertEqual(untransited.exception.field, "interpret.gochar")
        transits = self.ctx.chart.found(
            instant=2451545.0,
            place=observer,
            utc_offset_seconds=20700,
            gochar={"instants": [2461000.5, 2461365.5], "ashtakavarga": True},
            interpret={"gochar": True},
        )
        assert transits.plans is not None
        transit_plans = transits.plans["gochar"]
        self.assertEqual(len(transit_plans), 2, "one plan an instant")
        for plan in transit_plans:
            self.assertEqual(plan[0]["key"], "sdk.reason.gochar.from")
            self.assertEqual(sum(item["key"] == "sdk.reason.gochar.transit" for item in plan), 9)
        # And a composer that is not one is refused beside the ones that are.
        with self.assertRaises(TeistroError) as typo:
            found({"readigns": True})  # type: ignore[arg-type]
        self.assertEqual(typo.exception.field, "interpret")

    def test_a_chart_carries_its_ashtakavarga_and_each_graha_s_reductions(self) -> None:
        """A chart's Ashtakavarga crosses whole: each graha's bindus holding the
        classical totals, the sum, and each graha's reductions under the default
        reading; None unless asked."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        chart = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700, ashtakavarga=True)
        self.assertIsNone(self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700).ashtakavarga)
        av = chart.ashtakavarga
        assert av is not None
        self.assertEqual((av.shodhana, av.ekadhipatya), (Shodhana.EACH_GRAHA, Ekadhipatya.BPHS))
        self.assertEqual([sum(g.bindus) for g in av.grahas], [48, 49, 39, 54, 56, 52, 39])
        self.assertEqual(sum(av.sarva), 337)
        reduced = [g.reduced for g in av.grahas]
        assert all(r is not None for r in reduced)
        self.assertEqual(
            av.reduced,
            tuple(sum(r[sign] for r in reduced if r is not None) for sign in range(12)),
        )
        self.assertTrue(all(g.yoga_pinda == g.rashi_pinda + g.graha_pinda for g in av.grahas))

    def test_a_chart_carries_the_sphuta_and_rashi_drishti(self) -> None:
        """The seven's sphuta drishti on the eight others by degree, zeros
        included, and each body's three signs by rashi drishti; neither
        unless the aspects were asked."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        chart = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700, aspects=True)
        gazes = chart.sphuta_drishti
        self.assertEqual(len(gazes), 7 * 8)
        self.assertTrue(all(g.from_graha not in (Graha.RAHU, Graha.KETU) and g.from_graha != g.to for g in gazes))
        self.assertTrue(all(0 <= g.virupas < 90 for g in gazes))
        self.assertEqual(len(chart.rashi_drishti), 9)
        self.assertTrue(all(len(r.signs) == 3 for r in chart.rashi_drishti))
        bare = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700)
        self.assertEqual((bare.sphuta_drishti, bare.rashi_drishti), ([], []))

    def test_a_chart_carries_its_bhava_bala_each_bhava_s_strength(self) -> None:
        """A chart's Bhava bala crosses whole: every bhava's components under the
        default reading, the verses', whose totals are their parts'; None unless
        asked."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        chart = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700, bhava_bala=True)
        self.assertIsNone(self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700).bhava_bala)
        bb = chart.bhava_bala
        assert bb is not None
        self.assertEqual([b.bhava for b in bb.bhavas], list(range(1, 13)))
        for b in bb.bhavas:
            self.assertAlmostEqual(b.adhipati + b.dig + b.drishti + b.special, b.virupas, places=9)
            self.assertTrue(0.0 <= b.dig <= 60.0)

    def test_a_chart_carries_its_shadbala_each_graha_s_six_strengths(self) -> None:
        """A chart's Shadbala crosses whole: every graha's six strengths under
        the default reading, the chapter's, whose natural strengths are 28
        sevenths of a rupa and whose totals are their components'; None unless
        asked."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        chart = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700, shadbala=True)
        self.assertIsNone(self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700).shadbala)
        sb = chart.shadbala
        assert sb is not None
        self.assertEqual(len(sb.grahas), 7)
        self.assertAlmostEqual(sum(g.naisargika for g in sb.grahas), 240.0, places=9)
        for g in sb.grahas:
            six = g.sthana.total + g.dig + g.kaala.total + g.cheshta + g.naisargika + g.drik
            self.assertAlmostEqual(six, g.virupas, places=9)
            self.assertEqual(g.strong, g.rupas >= g.required_rupas)

    def test_a_chart_carries_its_hit_list_the_sky_once_for_the_batch(self) -> None:
        """The transit hit list crosses whole: empty unless asked; the sky's
        events every chart's alike and the aspects each chart's own; sorted;
        each event its own class; an aspect's `to` taken back as a point; and
        a bad request refused by the field the caller wrote. On the built-in
        ephemeris, whose Mercury turns retrograde in the window."""
        from teistro import AspectHit, Hit, HitKind, HitRequest, NakshatraIngress, NatalPoint, SignIngress, Station

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertEqual(ctx.chart.found(instant=2451545, place=observer, utc_offset_seconds=20700).hits, [])
            asked: HitRequest = {
                "from": 2460676.5,
                "to": 2460866.5,
                "grahas": [Graha.SUN, "graha.MERCURY", "SATURN"],
                "aspects": [0, 90, 180],
                "orbDeg": 2,
            }
            batch = ctx.chart.found_many(
                instants=[2447995.4895833335, 2451545], place=observer, utc_offset_seconds=20700, hits=asked
            )
            first, second = batch.at(0).hits, batch.at(1).hits

            def sky(hits: list[Hit]) -> list[Hit]:
                return [hit for hit in hits if not isinstance(hit.event, AspectHit)]

            self.assertEqual(sky(first), sky(second))
            self.assertNotEqual(first, second)
            self.assertEqual(first, sorted(first, key=lambda hit: hit.instant))
            kinds = {hit.event.kind for hit in first}
            self.assertEqual(
                kinds, {HitKind.SIGN_INGRESS, HitKind.NAKSHATRA_INGRESS, HitKind.STATION, HitKind.ASPECT}
            )
            for hit in first:
                self.assertIn(hit.graha, (Graha.SUN, Graha.MERCURY, Graha.SATURN))
                if isinstance(hit.event, (SignIngress, NakshatraIngress)):
                    self.assertIsNotNone(hit.event.into)
                elif isinstance(hit.event, Station):
                    self.assertIn(hit.event.turns.key, ("DIRECT", "RETROGRADE"))
                else:
                    assert isinstance(hit.event, AspectHit), hit.event
                    self.assertIn(hit.event.angle, (0, 90, 180))
            aspect = next(hit.event for hit in first if isinstance(hit.event, AspectHit))
            to_it: HitRequest = {**asked, "kinds": ["ASPECT"], "points": [aspect.to]}
            again = ctx.chart.found(
                instant=2447995.4895833335, place=observer, utc_offset_seconds=20700, hits=to_it
            ).hits
            self.assertTrue(again)
            self.assertTrue(all(isinstance(hit.event, AspectHit) and hit.event.to == aspect.to for hit in again))
            self.assertIsInstance(aspect.to, NatalPoint)
            refusals: list[tuple[HitRequest, str]] = [
                ({"from": 2460676.5, "to": 2460600.5}, "hits.to"),
                ({**asked, "orbDeg": 20}, "hits.orbDeg"),
                ({**asked, "grahas": ["PLUTO", "PLUTO"]}, "hits.grahas"),
            ]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.chart.found(instant=2451545, place=observer, utc_offset_seconds=20700, hits=bad)
                self.assertEqual(refused.exception.field, field)

    def test_a_hit_list_carries_varga_ingresses_lunar_phases_and_eclipses(self) -> None:
        """The five kinds past the default four cross with their own fields:
        a varga ingress's chart and sign, a lunar phase, a phase return, and
        an eclipse's kind and natal point. The birth is an hour after the
        solar eclipse of 29 March 2025, so 2025 holds an eclipse on its
        luminaries."""
        from teistro import (
            HitKind,
            HitRequest,
            LunarEclipseHit,
            LunarPhase,
            MoonPhase,
            PhaseReturn,
            SolarEclipseHit,
            Varga,
            VargaIngress,
        )

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        kinds = [
            HitKind.VARGA_INGRESS,
            HitKind.LUNAR_PHASE,
            HitKind.PHASE_RETURN,
            HitKind.SOLAR_ECLIPSE,
            HitKind.LUNAR_ECLIPSE,
        ]
        asked: HitRequest = {
            "from": 2460676.5,
            "to": 2461041.5,
            "grahas": [Graha.SUN, "MARS"],
            "kinds": kinds,
            "vargas": [Varga.D9, "D30"],
            "eclipseOrbDeg": 3,
        }
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            hits = ctx.chart.found(instant=2460764, place=observer, utc_offset_seconds=0, hits=asked).hits
            self.assertEqual({hit.event.kind for hit in hits}, set(kinds))
            for hit in hits:
                event = hit.event
                if isinstance(event, VargaIngress):
                    self.assertIn(event.varga, (Varga.D9, Varga.D30))
                    self.assertIsInstance(event.into, Rashi)
                    continue
                luminary = Graha.SUN if isinstance(event, SolarEclipseHit) else Graha.MOON
                self.assertIs(hit.graha, luminary, "a phase is the Moon's hit and an eclipse its luminary's")
                if isinstance(event, LunarPhase):
                    self.assertIsInstance(event.phase, MoonPhase)
                elif isinstance(event, (SolarEclipseHit, LunarEclipseHit)):
                    self.assertIn(event.to.point, ("GRAHA", "LAGNA", "MIDHEAVEN"))
                else:
                    self.assertIsInstance(event, PhaseReturn)
            phases = [hit for hit in hits if isinstance(hit.event, LunarPhase)]
            self.assertTrue(48 <= len(phases) <= 50, len(phases))
            refusals: list[tuple[HitRequest, str]] = [
                ({**asked, "vargas": ["D1"]}, "hits.vargas"),
                ({**asked, "eclipseOrbDeg": 20}, "hits.eclipseOrbDeg"),
            ]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.chart.found(instant=2460764, place=observer, utc_offset_seconds=0, hits=bad)
                self.assertEqual(refused.exception.field, field)

    def test_a_lunar_return_is_the_moon_back_on_her_own_natal_place(self) -> None:
        """A body's returns are the hit list asked for its conjunction with
        its own natal place: the Moon's thirteen a year, a sidereal month
        apart, each a chart whose Moon stands on the radical one."""
        from teistro import AspectHit, HitKind, NatalPoint, returns_request

        paris = Observer(latitude_deg=Latitude(48.8534), longitude_deg=Longitude(2.3488), altitude_m=Altitude(0))
        asked = returns_request(2451546, 2451911.25)
        self.assertEqual(
            (asked["grahas"], asked["kinds"], asked["points"], asked["aspects"]),
            ([Graha.MOON], [HitKind.ASPECT], [Graha.MOON], [0]),
        )
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            lunar = ctx.chart.found(instant=2451545, place=paris, utc_offset_seconds=0, hits=asked).hits
            self.assertEqual(len(lunar), 13)
            for k, hit in enumerate(lunar):
                self.assertEqual(hit.graha, Graha.MOON)
                self.assertIsInstance(hit.event, AspectHit)
                assert isinstance(hit.event, AspectHit)
                self.assertEqual((hit.event.to, hit.event.angle), (NatalPoint("GRAHA", Graha.MOON), 0))
                if k > 0:
                    self.assertTrue(27 < hit.instant - lunar[k - 1].instant < 27.7)

            def moon(instant: float) -> float:
                chart = ctx.chart.found(instant=instant, place=paris, utc_offset_seconds=0)
                return next(g.longitude_deg for g in chart.grahas if g.graha == Graha.MOON)

            self.assertAlmostEqual(moon(lunar[0].instant), moon(2451545), delta=1 / 3600)

    def test_a_rashifal_period_is_read_for_each_of_the_twelve_signs(self) -> None:
        """A rashifal period crosses whole: twelve readings, Aries first,
        each counting houses from its own sign; the baseline's scores only
        when asked; a clock snapshot at the period's own offset; a batch each
        period alone; and a bad request refused by the field written."""
        from teistro import RashifalRequest, Tithi, Vara, Yoga, date

        place = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        week: RashifalRequest = {
            "first": date(Calendar.GREGORIAN, 2026, 10, 4),
            "last": date(Calendar.GREGORIAN, 2026, 10, 10),
            "place": place,
            "utcOffsetSeconds": 20700,
        }
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            read = ctx.chart.rashifal(week, "WEEKLY")
            self.assertIsInstance(read.provenance.input_hash, str, "the request is sealed")
            period = read.period
            self.assertEqual((period.reference.calendar, period.reference.day), (Calendar.GREGORIAN, 7))
            self.assertEqual((len(period.transits), len(period.retrograde)), (9, 9))
            # A score counts every graha's events but the Moon's, whatever is reported (C2331).
            self.assertTrue(period.scored)
            self.assertNotIn(Graha.MOON, {event.hit.graha for event in period.scored})
            self.assertTrue(all(isinstance(event.sign, Rashi) for event in period.scored))
            self.assertIsInstance(period.panchanga.tithi, Tithi)
            self.assertIsInstance(period.panchanga.yoga, Yoga)
            signs = [rashi for rashi in Rashi if rashi.value >= 0]
            self.assertEqual([r.rashi for r in period.readings], signs)
            sun = period.transits[0].sign
            for index, reading in enumerate(period.readings):
                self.assertEqual(reading.gochar.grahas[0].graha, Graha.SUN)
                self.assertEqual(reading.gochar.grahas[0].house, (signs.index(sun) - index) % 12 + 1)
                self.assertEqual(reading.gochar.instant, period.instant)
            assert read.baseline is not None
            self.assertEqual(len(read.baseline), 12)
            from teistro import Colour, GocharVerdict, LifeArea, ScoreBand

            def banded(overall: int, bands: List[int]) -> ScoreBand:
                excellent, good, mixed = bands
                if overall >= excellent:
                    return ScoreBand.EXCELLENT
                if overall >= good:
                    return ScoreBand.GOOD
                return ScoreBand.MIXED if overall >= mixed else ScoreBand.CARE

            # Tithipatra's bands by default (SR-124), and every word a score
            # carries a catalogue member a locale names.
            self.assertEqual(ctx.settings["rashifal"]["score_bands"], [75, 50, 30])
            for score in read.baseline:
                self.assertTrue(0 <= score.overall <= 100)
                self.assertEqual(len(score.areas), 8)
                self.assertIsInstance(score.lucky.day, Vara)
                self.assertEqual(score.areas[0][0], LifeArea.OVERALL)
                self.assertIsInstance(score.lucky.colour, Colour)
                self.assertTrue(all(isinstance(k.verdict, GocharVerdict) for k in score.key_influences))
                self.assertIs(score.band, banded(score.overall, [75, 50, 30]))
                self.assertTrue(ctx.intl.entity(score.band.full_key).name)
            # A call's own thresholds band the same scores otherwise.
            with ctx.with_settings({"rashifal": {"score_bands": [99, 98, 97]}}) as strict:
                rebanded = strict.chart.rashifal(week, "WEEKLY").baseline
                assert rebanded is not None
                for score, before in zip(rebanded, read.baseline):
                    self.assertEqual(score.overall, before.overall, "the score does not move")
                    self.assertIs(score.band, banded(score.overall, [99, 98, 97]))
            for bands, field in (
                ([101, 50, 30], "settings.rashifal.score_bands[0]"),
                ([75, 75, 30], "settings.rashifal.score_bands[1]"),
                ([75, 50, 60], "settings.rashifal.score_bands[2]"),
            ):
                with self.assertRaises(TeistroError) as banding:
                    ctx.with_settings({"rashifal": {"score_bands": bands}})
                self.assertEqual(banding.exception.field, field)
            self.assertIsNone(ctx.chart.rashifal(week).baseline)
            self.assertIsNone(read.plans, "words only when asked for")

            # Each sign's reading in words (SR-37), rendered by the context.
            said = ctx.chart.rashifal(week, plans=True)
            self.assertIsNone(said.baseline)
            assert said.plans is not None
            self.assertEqual(len(said.plans), 12)
            for plan in said.plans:
                self.assertEqual(plan[0]["key"], "sdk.reason.gochar.from")
                saturn = next(item for item in plan if item["key"] == "sdk.rashifal.saturn")
                rendered = ctx.intl.render(saturn["key"], saturn["params"])
                self.assertTrue(rendered.text)
                self.assertFalse(rendered.is_fallback)

            # Each sign in the reading voice (SR-152): intents with their facts.
            voiced = ctx.chart.rashifal(week, "WEEKLY", readings=True)
            assert voiced.readings is not None
            self.assertEqual([voice.rashi for voice in voiced.readings], [one.rashi for one in voiced.period.readings])
            for voice in voiced.readings:
                self.assertEqual(voice.period, "WEEKLY")
                self.assertEqual([area.area for area in voice.areas], ["WORK", "MONEY", "LOVE_FAMILY", "HEALTH"])
                self.assertEqual(len(voice.syllables), 9)
                said_items = [voice.headline, *voice.why, *(i for part in voice.parts for i in part.items)]
                self.assertTrue(all(item.rests_on for item in said_items))
                self.assertTrue(all(item.intent.startswith("sdk.voice.rashifal.") for item in said_items))
                for item in said_items:
                    rendered = ctx.intl.render(item.intent, item.params)
                    self.assertFalse(rendered.is_fallback, item.intent)
                    self.assertEqual(rendered.warning_count, 0, item.intent)
                    self.assertNotIn("{", rendered.text, item.intent)
                if voice.best_day is not None:
                    self.assertLess(voice.best_day, 7)
            self.assertIsNone(read.readings, "the reading voice only when asked for")

            # 06:00 at +05:45 is 00:15 UTC on the reference day.
            six = ctx.chart.rashifal({**week, "snapshot": {"at": "CLOCK", "hour": 6, "minute": 0}})
            self.assertAlmostEqual(six.period.instant, 2461320.5 + 15 / 1440, delta=1e-9)
            many = ctx.chart.rashifal_many([week])
            alone = ctx.chart.rashifal(week)
            self.assertEqual((many.value[0].period, many.value[0].baseline), (alone.period, alone.baseline))
            self.assertEqual(many.provenance, alone.provenance)
            only_mars = ctx.chart.rashifal({**week, "events": [Graha.MARS]})
            self.assertTrue(all(e.hit.graha is Graha.MARS for r in only_mars.period.readings for e in r.events))

            refused: list[tuple[Any, str]] = [
                ({**week, "last": date(Calendar.GREGORIAN, 2026, 10, 3)}, "rashifal.periods[0].last"),
                ({**week, "events": [Graha.MARS, "graha.MARS"]}, "rashifal.periods[0].events"),
                ({**week, "spell": [4]}, "rashifal.periods[0].spell"),
            ]
            for request, field in refused:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.rashifal(request)
                self.assertEqual(caught.exception.field, field)
            with self.assertRaises(TeistroError) as caught:
                ctx.chart.rashifal(week, "HOURLY")
            self.assertEqual(caught.exception.field, "rashifal.baseline")
            with self.assertRaises(TeistroError):
                ctx.chart.rashifal_many(week)  # type: ignore[arg-type]

    def test_a_chart_carries_its_sade_sati_each_period_whole(self) -> None:
        """Sade Sati crosses whole: `None` unless asked; each Sade Sati its
        three phases in order; a period asked about at one instant inside it
        the one a decade's window finds; a batch each chart alone; what a
        report names taken back by a request; and a bad request refused by
        the field the caller wrote."""
        from teistro import GocharFrom, Reckoning, SadeSatiRequest

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        births = [2447995.4895833335, 2451545.2]
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=births[0], **at).sade_sati)
            for reckoning in Reckoning:
                asked: SadeSatiRequest = {"from": 2460676.5, "to": 2464329.0, "reckoning": reckoning, "spells": (4, 7, 8)}
                batch = ctx.chart.found_many(instants=births, sade_sati=asked, **at)
                for k, instant in enumerate(births):
                    report = batch.at(k).sade_sati
                    assert report is not None
                    self.assertEqual(report, ctx.chart.found(instant=instant, sade_sati=asked, **at).sade_sati)
                    self.assertIs(report.reckoning, reckoning)
                    self.assertIs(report.reference.from_, GocharFrom.MOON)
                    self.assertTrue(report.sade_sati or report.spells, "a decade holds a period")
                    for one in report.sade_sati:
                        self.assertEqual([spell.house for spell in one.phases], [12, 1, 2])
                        visits = sorted((v for spell in one.phases for v in spell.visits), key=lambda v: v.from_ or 0)
                        for before, after in zip(visits, visits[1:]):
                            assert before.to is not None and after.from_ is not None
                            self.assertLessEqual(before.to, after.from_)
                        peak = one.phases[1].visits[0]
                        assert peak.from_ is not None and peak.to is not None
                        # Asked at one instant inside its peak, from what the
                        # report named: the same Sade Sati, whole.
                        now: SadeSatiRequest = {
                            "from": (peak.from_ + peak.to) / 2,
                            "countedFrom": report.reference.from_,
                            "reckoning": report.reckoning,
                        }
                        found = ctx.chart.found(instant=instant, sade_sati=now, **at).sade_sati
                        assert found is not None
                        self.assertEqual(found.sade_sati, (one,))
                    for spell in report.spells:
                        self.assertIn(spell.house, (4, 7, 8))
            refusals: list[tuple[SadeSatiRequest, str]] = [
                ({"from": 2460676.5, "to": 2460600.5}, "sadeSati.to"),
                ({"from": 2460676.5, "spells": [2]}, "sadeSati.spells"),
            ]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.chart.found(instant=births[0], sade_sati=bad, **at)
                self.assertEqual(refused.exception.field, field)

    def test_a_chart_carries_its_prashna(self) -> None:
        """A prashna crosses whole, its keys made members and its links a
        year's matter, Shadbala asked for on the caller's behalf, and a bad
        house refused by its record's name (`03-design/prashna.md`)."""
        from teistro import PrashnaLinks, Rashi, TeistroError

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instant, **at).prashna)
            plain = ctx.chart.found(instant=instant, prashna={}, **at).prashna
            assert plain is not None
            self.assertIsNone(plain.links)
            self.assertIsNone(plain.score)
            self.assertIsNone(plain.graded)
            self.assertEqual(plain.rules["mook"], "SHATPANCHASHIKA")
            self.assertIn(plain.verdict.outcome, ("SUCCEEDS", "WITH_DIFFICULTY", "FAILS"))
            read = ctx.chart.found(
                instant=instant,
                prashna={"question": {"house": 7, "number": 14}, "rules": {"score": "BASELINE", "mook": "BASELINE", "graded": "PARASHARI", "risingVarga": "SHADVARGA"}},
                **at,
            ).prashna
            assert read is not None and read.links is not None and read.score is not None
            self.assertIsInstance(read.timing.graha, Graha)
            self.assertIsInstance(read.mook.graha, Graha)
            self.assertEqual(read.number_sign, Rashi.TAURUS)
            self.assertIsInstance(read.links, PrashnaLinks)
            self.assertEqual(read.links.house, 7)
            self.assertIsInstance(read.links.holds(YearYoga.ITHASALA), bool)
            self.assertEqual(sum(factor.points for factor in read.score.factors), read.score.points)
            self.assertIsNone(plain.link)
            kinds = [clause.kind for clause in read.verdict.clauses]
            self.assertIn("RISING_SHADVARGA", kinds)
            self.assertNotIn("RISING_NAVAMSHA", kinds)
            self.assertIn("RISING_NAVAMSHA", [clause.kind for clause in plain.verdict.clauses])
            assert read.link is not None
            self.assertIn(read.link.meaning, ("PROMISED", "FAILS", "PAST", "FAILS_OR_PAST", "UNREAD"))
            self.assertIsInstance(read.tri_kala.lagnesha, Graha)
            graded = read.graded
            assert graded is not None
            self.assertEqual(graded.rule, "PARASHARI")
            self.assertLessEqual(set(graded.grades), {"PARIPURNA", "PADA", "ARDHA", "PADONA", "TRIBHAGONA", "PURNA"})
            self.assertTrue(all(isinstance(g, Graha) for g in graded.on_lagna + graded.on_lagnesha + graded.ill))
            self.assertEqual(read.rules["offices"], {"order": "GLOSS", "drekkana": "TAJIKA", "enemy": "TAJIKA", "hudda": "NILAKANTHI"})
            with self.assertRaises(TeistroError) as tense:
                ctx.chart.found(instant=instant, prashna={"question": {"house": 7, "tense": "SOON"}}, **at)  # type: ignore[arg-type]
            self.assertEqual(tense.exception.field, "prashna.question.tense")
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, prashna={"question": {"house": 13}}, **at)
            self.assertEqual(refused.exception.field, "prashna.question.house")

    def test_an_almanac_reads_a_natives_bird_over_its_days(self) -> None:
        """Pancha Pakshi crosses as days, each its yamas over the almanac's
        own sunrise, the weekday and paksha made members and the birds as
        the library spells them; a polar day has none, and a native that is
        both a bird and a star is refused by name (`03-design/pakshi.md`)."""
        from teistro import Nakshatra, Paksha, TeistroError, Vara, date

        madras = Observer(latitude_deg=Latitude(13.0827), longitude_deg=Longitude(80.2707), altitude_m=Altitude(6))
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            days = ctx.almanac.pakshi(
                from_date=date(Calendar.GREGORIAN, 1984, 10, 30),
                to_date=date(Calendar.GREGORIAN, 1984, 10, 31),
                place=madras,
                utc_offset_seconds=19800,
                native={"nakshatra": Nakshatra.UTTARA_ASHADHA, "paksha": Paksha.SHUKLA},
            )
            self.assertIsInstance(days.provenance.input_hash, str, "the request is sealed")
            self.assertEqual(len(days.value), 2)
            tuesday, wednesday = (day.reading for day in days.value)
            assert tuesday is not None and wednesday is not None
            self.assertEqual(tuesday.day.next_sunrise, wednesday.day.sunrise)
            self.assertEqual((wednesday.day.vara, wednesday.day.paksha), (Vara.BUDHAVARA, Paksha.SHUKLA))
            self.assertEqual(wednesday.bird, "COCK")
            # PUL p. vii: the cock sleeps in the day's second yama and dies from the third.
            self.assertEqual([y.activity for y in wednesday.yamas[1:3]], ["SLEEPING", "DYING"])
            self.assertEqual(wednesday.yamas[0].subs[0].owner_is, "OWN")
            self.assertEqual(days.value[1].date.day, 31)
            with self.assertRaises(TeistroError) as refused:
                ctx.almanac.pakshi(
                    from_date=date(Calendar.GREGORIAN, 1984, 10, 31),
                    place=madras,
                    utc_offset_seconds=19800,
                    native={"bird": "OWL", "nakshatra": "nakshatra.BHARANI", "paksha": "paksha.SHUKLA"},  # type: ignore[arg-type]
                )
            self.assertEqual(refused.exception.field, "pakshi.native.bird")
        tromso = Observer(latitude_deg=Latitude(69.6492), longitude_deg=Longitude(18.9553), altitude_m=Altitude(0))
        with self.teistro.context(
            profile=PROFILE, ephemeris=Ephemeris.BUILTIN, settings={"day": {"polar_day_policy": "NEAREST_EVENT"}}
        ) as polar:
            (midsummer,) = polar.almanac.pakshi(
                from_date=date(Calendar.GREGORIAN, 2024, 6, 21),
                place=tromso,
                utc_offset_seconds=7200,
                native={"bird": "OWL"},
            ).value
            self.assertIsNone(midsummer.reading)

    def test_a_study_counts_and_tests_its_rules_over_a_batch_of_births(self) -> None:
        """A study crosses with its provenance, whose input hash is its
        pre-registration; a seed past what a JavaScript number holds is the
        same seed here, and a field the study does not read is refused by
        name (`03-design/research.md`)."""
        from teistro import DashaSystem, ResearchBirth, ResearchCountRow, ResearchDesign, ResearchRow, TeistroError

        kathmandu = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(0))
        births = [ResearchBirth(instant=2447000.25 + 977.3 * i, place=kathmandu, utc_offset_seconds=20700) for i in range(6)]
        design: ResearchDesign = {"groups": [0, 1, 0, 1, 0, 1]}
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            counted = ctx.research.counts(births=births, rules={"shipped": ["YOGAS"]}, design=design)
            self.assertGreater(len(counted.rows), 0)
            for row in counted.rows:
                self.assertIsInstance(row, ResearchCountRow)
                for group in row.counts:
                    self.assertEqual(group.present + group.absent + group.unreadable + group.unstable, 3, row.predicate)
            contrast = {"kind": "CASE_VS_REST", "case": 1}
            tested = ctx.research.compare(
                births=births,
                rules={"shipped": ["YOGAS"]},
                design=design,
                test={"seed": 2**64 - 1, "permutations": 199, "contrast": contrast, "alpha": 0.05},
            )
            # Six births, three cases: 20 labellings, fewer than the 199
            # asked, so each is read once and the p-values are exact.
            self.assertTrue(tested.enumerated)
            self.assertEqual(tested.permutations, 20)
            self.assertEqual(tested.resolution, 1 / 20)
            for one in tested.rows:
                self.assertIsInstance(one, ResearchRow)
                self.assertGreaterEqual(one.p.value, tested.resolution)
                self.assertGreaterEqual(one.adjusted.max_t, one.p.value)
                self.assertIsNotNone(one.under_alpha)
            self.assertNotEqual(tested.provenance.input_hash, counted.provenance.input_hash)
            with self.assertRaises(TeistroError) as refused:
                ctx.research.compare(
                    births=births,
                    rules={"shipped": ["YOGAS"]},
                    design=design,
                    test={"seed": 1, "permutations": 19},
                )
            self.assertEqual(refused.exception.field, "research.test")
            with self.assertRaises(TeistroError) as refused:
                ctx.research.timed(
                    subjects=[],
                    rules={"shipped": ["YOGAS"]},
                    dasha=DashaSystem.VIMSHOTTARI,
                    shuffle="AGES_AT_EVENT",
                    test={"seed": 1, "permutations": 19},
                )
            self.assertEqual(refused.exception.field, "research.subjects")
            # Self-matched, each person is read against their own year.
            from teistro import ResearchSubject

            lives = [ResearchSubject(birth=one, event=one.instant + 9000.5) for one in births]
            matched = ctx.research.timed(
                subjects=lives,
                rules={"shipped": ["YOGAS"]},
                dasha=DashaSystem.VIMSHOTTARI,
                shuffle="SELF_MATCHED",
                referents={"windowDays": 365.25, "stepDays": 30},
                test={"seed": 1, "permutations": 19},
            )
            self.assertEqual(len(matched.rows), len(counted.rows))
            with self.assertRaises(TeistroError) as refused:
                ctx.research.timed(
                    subjects=lives,
                    rules={"shipped": ["YOGAS"]},
                    dasha=DashaSystem.VIMSHOTTARI,
                    shuffle="SELF_MATCHED",
                    test={"seed": 1, "permutations": 19},
                )
            self.assertEqual(refused.exception.field, "referents")
            # A transit rule is read at each pairing's instant, the sky's
            # cost chosen with maxPairs: six lives under the age shuffle
            # need the sky at up to 36 instants.
            saturn_return: RuleDefinition = {
                "key": "SATURN_RETURN",
                "category": "transit",
                "source": {"text": "a test"},
                "conditions": [{"type": "transit-in-house", "planet": "SATURN", "houses": [1], "from": "SATURN"}],
            }
            transit = ctx.research.timed(
                subjects=lives,
                rules={"rules": [saturn_return]},
                dasha=DashaSystem.VIMSHOTTARI,
                shuffle="AGES_AT_EVENT",
                test={"seed": 1, "permutations": 19},
            )
            self.assertEqual([row.predicate for row in transit.rows], ["SATURN_RETURN"])
            with self.assertRaises(TeistroError) as refused:
                ctx.research.timed(
                    subjects=lives,
                    rules={"rules": [saturn_return]},
                    dasha=DashaSystem.VIMSHOTTARI,
                    shuffle="AGES_AT_EVENT",
                    test={"seed": 1, "permutations": 19, "maxPairs": 2},
                )
            self.assertEqual(refused.exception.field, "test.maxPairs")
            # An uncertain birth's window is read every step, and the step
            # is part of the study it pre-registers.
            uncertain = [dataclasses.replace(one, uncertainty_minutes=30.0) for one in births]

            def stepped(step: Optional[float]) -> str:
                return ctx.research.counts(
                    births=uncertain, rules={"shipped": ["YOGAS"]}, design=design, uncertainty_step_minutes=step
                ).provenance.input_hash

            self.assertNotEqual(stepped(10.0), stepped(None))
            with self.assertRaises(TeistroError) as refused:
                stepped(0.0)
            self.assertEqual(refused.exception.field, "uncertaintyStepMinutes")

    def test_a_chart_reads_the_sarvatobhadra_chakra(self) -> None:
        """The Sarvatobhadra chakra crosses whole (`03-design/gochar.md`
        §8): every transit read back from a chart founded at its instant,
        the sky's motion from that chart's speed, the native's points from
        the natal Moon, and a request refused by its record's name."""
        from teistro import SarvatobhadraRequest, TeistroError, VedhaMotion

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335
        instants = [2460676.5, 2460776.5, 2460876.5]
        five = (Graha.MARS, Graha.MERCURY, Graha.JUPITER, Graha.VENUS, Graha.SATURN)

        def star(longitude: float) -> object:
            return list(Nakshatra)[int(longitude * 27 // 360)]

        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instant, **at).sarvatobhadra)
            natal = ctx.chart.found(instant=instant, sarvatobhadra={"instants": instants}, **at)
            read = natal.sarvatobhadra
            assert read is not None
            self.assertEqual(len(read), len(instants))
            moon = next(g for g in natal.grahas if g.graha is Graha.MOON).longitude_deg
            for one, when in zip(read, instants):
                self.assertEqual(one.native.nakshatra, star(moon))
                self.assertEqual(one.native.rashi, list(Rashi)[int(moon // 30)])
                sky = ctx.chart.found(instant=when, place=observer, utc_offset_seconds=0).grahas
                self.assertEqual([g.graha for g in one.grahas], [g.graha for g in sky])
                for vedha, placed in zip(one.grahas, sky):
                    self.assertEqual(vedha.place.nakshatra, star(placed.longitude_deg))
                    if vedha.graha in five:
                        self.assertEqual(vedha.motion == "RETROGRADE", placed.retrograde, vedha.graha)
                self.assertEqual((one.grahas[0].motion, one.grahas[8].motion), ("FAST", "RETROGRADE"))
                five28 = ("NAKSHATRA", "LETTER", "VOWEL", "TITHI", "RASHI")
                self.assertEqual(one.malefic_points, sum(1 for p in one.points if p.point in five28 and p.malefics))
                for vedha in one.grahas:
                    for reach in vedha.cells:
                        self.assertEqual(reach.cell is None, reach.by == "STANDS")
            given: list[VedhaMotion] = ["RETROGRADE", "MEAN", "FAST", "MEAN", "RETROGRADE"]
            request: SarvatobhadraRequest = {
                "instants": instants,
                "motion": {"GIVEN": given},
                "name": {"letter": "र", "vowel": "A"},
                "rules": {"sight": "ALL_THREE"},
            }
            asked = ctx.chart.found(instant=instant, sarvatobhadra=request, **at).sarvatobhadra
            assert asked is not None
            first = asked[0]
            self.assertEqual([next(g.motion for g in first.grahas if g.graha is graha) for graha in five], given)
            self.assertTrue(all(len(g.lines) == 3 for g in first.grahas))
            self.assertEqual(first.native.name, {"letter": "र", "vowel": "A"})
            self.assertEqual(
                [p.point for p in first.points], ["NAKSHATRA", "LETTER", "VOWEL", "TITHI", "RASHI", "VARA"]
            )
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, sarvatobhadra={"instants": []}, **at)
            self.assertEqual(refused.exception.field, "sarvatobhadra.instants")

    def test_a_chart_reads_its_tithi_praveshas(self) -> None:
        """The tithi praveshas cross whole (`03-design/tithi-pravesha.md`):
        a year a row, `1` up, each instant read back from a chart founded
        at it, the rival rule within a half month of the solar return, and
        a request refused by its record's name."""
        from teistro import TeistroError, TithiPraveshaRequest

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335

        def elongation(chart: Any) -> float:
            place = {g.graha: g.longitude_deg for g in chart.grahas}
            return float((place[Graha.MOON] - place[Graha.SUN]) % 360)

        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instant, **at).tithi_pravesha)
            natal = ctx.chart.found(instant=instant, tithi_pravesha={"through": 3}, **at)
            years = natal.tithi_pravesha
            assert years is not None
            self.assertEqual([y.year for y in years], [1, 2, 3])
            born = elongation(natal)
            for year in years:
                self.assertEqual(year.rule, "NATAL_SIGN")
                self.assertEqual(year.fell_back, year.rule != year.picked)
                self.assertAlmostEqual(year.elongation_deg, born, places=9)
                self.assertLess(abs(year.at - year.solar_return), 33)
                self.assertIn(year.in_sign, (0, 1, 2))
                then = elongation(ctx.chart.found(instant=year.at, **at))
                self.assertAlmostEqual(then, born, delta=1e-3)
            request: TithiPraveshaRequest = {"through": 3, "rule": "NEAREST_RETURN"}
            nearest = ctx.chart.found(instant=instant, tithi_pravesha=request, **at).tithi_pravesha
            assert nearest is not None
            for year in nearest:
                self.assertEqual(year.picked, "NEAREST_RETURN")
                self.assertFalse(year.fell_back)
                self.assertLess(abs(year.at - year.solar_return), 16)
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, tithi_pravesha={"through": 0}, **at)
            self.assertEqual(refused.exception.field, "tithiPravesha.through")

    def test_a_chart_reads_its_month_and_day_charts(self) -> None:
        """The Maasa and Dina Pravesha cross whole
        (`03-design/annual-chart.md`): the year's months each as its first
        day, a month's thirty days, the Sun read back from a chart founded
        at one of each, and a request refused by its record's name."""
        from teistro import MasaPraveshaRequest, TeistroError

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335

        def apart(a: float, b: float) -> float:
            d = (a - b) % 360
            return float(min(d, 360 - d))

        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:

            def sun(when: float) -> float:
                chart = ctx.chart.found(instant=when, **at)
                return float(next(g.longitude_deg for g in chart.grahas if g.graha == Graha.SUN))

            self.assertIsNone(ctx.chart.found(instant=instant, **at).masa_pravesha)
            born = sun(instant)
            months = ctx.chart.found(instant=instant, masa_pravesha={"year": 3}, **at).masa_pravesha
            assert months is not None
            self.assertEqual([(m.year, m.month, m.day) for m in months], [(3, m, 1) for m in range(1, 13)])
            for month in months:
                self.assertLess(apart(month.sun_deg, born + 30 * (month.month - 1)), 1e-9)
            self.assertLess(apart(sun(months[4].at), months[4].sun_deg), 1e-4)
            request: MasaPraveshaRequest = {"year": 3, "month": 5}
            days = ctx.chart.found(instant=instant, masa_pravesha=request, **at).masa_pravesha
            assert days is not None
            self.assertEqual(len(days), 30)
            self.assertEqual(days[0].at, months[4].at)
            self.assertLess(apart(sun(days[9].at), months[4].sun_deg + 9), 1e-4)
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, masa_pravesha={"year": 3, "month": 13}, **at)
            self.assertEqual(refused.exception.field, "masaPravesha.month")

            # A place founds each month and reads its lord; the first month's
            # is the year's.
            self.assertIsNone(months[0].masesha)
            years = ctx.chart.found(instant=instant, varsha={"through": 3, "place": "birth"}, **at).praveshas
            third = years[2].annual
            assert third is not None
            lords = ctx.chart.found(instant=instant, masa_pravesha={"year": 3, "place": "birth"}, **at).masa_pravesha
            assert lords is not None and lords[0].masesha is not None
            self.assertEqual(len(lords), 12)
            self.assertEqual(lords[0].masesha.graha, third.year_lord.graha)
            for row in lords:
                assert row.masesha is not None
                self.assertEqual(row.masesha.reading, "CHAIN")
                self.assertEqual(row.masesha.graha, row.masesha.chain.graha)
                self.assertTrue(all(claim.vishwa.total > 0 for claim in row.masesha.chain.claims))
            others: MasaPraveshaRequest = {"year": 3, "place": "birth", "masesha": {"reading": "LAGNA_LORD"}}
            for row in ctx.chart.found(instant=instant, masa_pravesha=others, **at).masa_pravesha or ():
                assert row.masesha is not None
                self.assertEqual(row.masesha.graha, row.masesha.bearers.masa_lagna)
            self.assertIsNone(months[0].results)
            for row in lords:
                assert row.masesha is not None and row.results is not None
                self.assertEqual(len(row.results.houses), 12)
                self.assertEqual(
                    [one.office for one in row.results.lords],
                    ["VARSHA_LAGNA", "MASESHA", "VARSHESHA", "MASA_LAGNA", "MUNTHA"],
                )
                self.assertEqual(row.results.lords[1].graha, row.masesha.graha)
                self.assertEqual(row.results.lords[2].graha, third.year_lord.graha)
                self.assertEqual(row.results.lords[3].graha, row.masesha.bearers.masa_lagna)
                self.assertIsInstance(row.results.houses[0].amsha_lord, Graha)
            # Each month's dasha: the five Huddas of the stronger lord's sign,
            # end to end from the month's opening to the next's.
            self.assertIsNone(months[0].dasha)
            for index, row in enumerate(lords):
                assert row.masesha is not None and row.dasha is not None
                bearers = row.masesha.bearers
                lord = bearers.muntha if row.dasha.office == "MUNTHA" else bearers.masa_lagna
                self.assertEqual(row.dasha.graha, lord)
                self.assertIsInstance(row.dasha.sign, Rashi)
                self.assertEqual(sum(one.degrees for one in row.dasha.periods), 30)
                self.assertEqual(row.dasha.periods[0].starts, row.at)
                if index < 11:
                    self.assertAlmostEqual(row.dasha.periods[4].ends, lords[index + 1].at, delta=1e-6)
            civil: MasaPraveshaRequest = {"year": 3, "place": "birth", "dasha": {"clock": "DAYS"}}
            first = (ctx.chart.found(instant=instant, masa_pravesha=civil, **at).masa_pravesha or ())[0]
            assert first.dasha is not None
            self.assertEqual(first.dasha.rules, {"sign": "OCCUPIED", "clock": "DAYS", "table": "NILAKANTHI"})
            self.assertAlmostEqual(first.dasha.periods[4].ends - first.at, 30.0, delta=1e-9)
            floors: MasaPraveshaRequest = {
                "year": 3, "place": "birth", "results": {"weak_below": 9 * 3600, "strong_from": 3600},
            }
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, masa_pravesha=floors, **at)
            self.assertEqual(refused.exception.field, "masaPravesha.results.strongFrom")
            # Beside a month, a place founds each day and reads its lord; the
            # first day's is the month's.
            daily = ctx.chart.found(instant=instant, masa_pravesha={"year": 3, "month": 2, "place": "birth"}, **at)
            assert daily.masa_pravesha is not None and lords[1].masesha is not None
            self.assertEqual(len(daily.masa_pravesha), 30)
            first_day = daily.masa_pravesha[0].dinesha
            assert first_day is not None
            self.assertEqual(first_day.graha, lords[1].masesha.graha)
            for row in daily.masa_pravesha:
                assert row.dinesha is not None
                self.assertIsNone(row.masesha)
                self.assertEqual(row.dinesha.graha, row.dinesha.chain.graha)
                self.assertEqual(row.dinesha.bearers.masa_lagna, lords[1].masesha.bearers.masa_lagna)
                self.assertIsInstance(row.dinesha.bearers.dina_lagna, Graha)
                # Each day's results beside its lord: the four lords the
                # day's, the year's, the month's and the Muntha's.
                assert row.day_results is not None
                self.assertEqual(len(row.day_results.houses), 12)
                self.assertEqual(
                    [one.graha for one in row.day_results.lords],
                    [row.dinesha.graha, third.year_lord.graha, lords[1].masesha.graha, row.dinesha.bearers.muntha],
                )
                self.assertIsInstance(row.day_results.houses[0].amsha_lord, Graha)
            self.assertGreater(len({row.day_results.moon_state for row in daily.masa_pravesha if row.day_results}), 1)
            waning: MasaPraveshaRequest = {
                "year": 3, "month": 2, "place": "birth", "results": {"kshina": "DARK_ELEVENTH_TO_NEW_MOON"},
            }
            self.assertEqual(len(ctx.chart.found(instant=instant, masa_pravesha=waning, **at).masa_pravesha or ()), 30)

    def test_a_chart_writes_its_dossier(self) -> None:
        """The dossier crosses as text (`03-design/dossier.md`): the record
        widens the request with the sections it names, writes on the
        request's clock, is the same bytes twice, and a section the chart
        cannot carry is refused by its index."""
        from teistro import DossierRequest, TeistroError

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335
        asked: DossierRequest = {"sections": ["CHART", "GRAHAS", "SHADBALA"]}
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instant, **at).dossier)
            text = ctx.chart.found(instant=instant, dossier=asked, **at).dossier
            assert text is not None
            self.assertRegex(text, r"\A# teistro dossier \d+\n== LEGEND ==\n")
            banners = [line[3:-3] for line in text.split("\n") if line.startswith("== ")]
            self.assertEqual(banners, ["LEGEND", "CHART", "GRAHAS", "SHADBALA"])
            self.assertIn("+05:45", text)
            self.assertEqual(ctx.chart.found(instant=instant, dossier=asked, **at).dossier, text)
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, dossier={"sections": ["DASHAS"]}, **at)
            self.assertEqual(refused.exception.field, "dossier.sections[0]")

    def test_a_chart_carries_its_lalkitab(self) -> None:
        """Lal Kitab crosses whole, its grahas made members, the cycle from
        the book's general start unless asked, the year and its annual teva
        only when asked, and a bad year refused by its record's name
        (`03-design/lalkitab.md`)."""
        from teistro import TeistroError

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instant, **at).lalkitab)
            plain = ctx.chart.found(instant=instant, lalkitab={}, **at).lalkitab
            assert plain is not None
            self.assertEqual((plain.cycle.planet, plain.cycle.year), (Graha.SATURN, 1))
            self.assertIsNone(plain.year)
            self.assertEqual(len(plain.reading.planets), 9)
            self.assertTrue(all(isinstance(p.graha, Graha) and 1 <= p.house <= 12 for p in plain.reading.planets))
            self.assertEqual((plain.periods[0].from_year, plain.periods[-1].to_year), (1, 120))
            rows = [[(h + y) % 12 + 1 for h in range(12)] for y in range(120)]
            read = ctx.chart.found(
                instant=instant,
                lalkitab={"cycle": {"planet": Graha.VENUS, "year": 17}, "year": 43, "varshphal": {"rows": rows}},
                **at,
            ).lalkitab
            assert read is not None and read.year is not None and read.year.annual is not None
            self.assertEqual(read.year.ruler, Graha.JUPITER)
            self.assertEqual(read.year.thirds, (Graha.KETU, Graha.JUPITER, Graha.SUN))
            for natal, moved in zip(read.reading.planets, read.year.annual.planets):
                self.assertEqual(moved.house, (natal.house + 41) % 12 + 1)
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, lalkitab={"year": 121}, **at)
            self.assertEqual(refused.exception.field, "lalkitab.year")

    def test_a_chart_carries_its_remedies(self) -> None:
        """Remedies cross whole, their keys made members, the antardaśā's
        śānti only once `at` asks for the running periods (the request asks
        for the Vimśottarī daśā itself), and a bad rule refused by its
        record's name (`03-design/remedies.md`)."""
        from teistro import Direction, Rashi, TeistroError

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instant, **at).remedies)
            plain = ctx.chart.found(instant=instant, remedies={}, **at).remedies
            assert plain is not None
            self.assertIsNone(plain.subjects.antardasha)
            self.assertEqual(
                plain.rules,
                {"functional": {"scheme": "LAGHU_PARASHARI"}, "shanti": {"rik": "BPHS"}, "devata": {"sunWithKetu": "SHIVA"}},
            )
            self.assertEqual(len(plain.functional.rows), 7)
            read = ctx.chart.found(
                instant=instant,
                remedies={"at": instant + 20 * 365.25, "rules": {"shanti": {"rik": "YAJNAVALKYA"}}},
                **at,
            ).remedies
            assert read is not None and read.subjects.antardasha is not None
            self.assertIsInstance(read.functional.lagna, Rashi)
            self.assertTrue(all(isinstance(row.graha, Graha) for row in read.functional.rows))
            self.assertIsInstance(read.functional.badhaka.lord, Graha)
            self.assertTrue(all(one.reasons for one in read.subjects.subjects))
            self.assertEqual([one.graha for one in read.shantis], [one.graha for one in read.subjects.subjects])
            self.assertTrue(all(one.direction is None or isinstance(one.direction, Direction) for one in read.shantis))
            running = read.subjects.antardasha
            self.assertIsInstance(running.shanti.mahadasha, Graha)
            self.assertEqual(len(running.holds), len(running.shanti.conditions))
            devata = read.ishta_devata
            self.assertIsInstance(devata.atmakaraka, Graha)
            self.assertIsInstance(devata.karakamsha, Rashi)
            for one in (devata.in_rasi, devata.in_navamsha):
                self.assertIsInstance(one.sign, Rashi)
                self.assertTrue(all(isinstance(d.graha, Graha) and d.deities for d in one.devotions))
            amatya = devata.amatya
            self.assertIsInstance(amatya.graha, Graha)
            self.assertNotEqual(amatya.graha, devata.atmakaraka)
            for reading in (amatya.in_rasi, amatya.in_navamsha):
                self.assertIsInstance(reading.twelfth.sign, Rashi)
                self.assertIn(reading.house, range(1, 13))
                self.assertTrue(all(d.graha is not amatya.graha for d in reading.joined))
                self.assertTrue(all(isinstance(g, Graha) for g in reading.twelfth.minor))
            self.assertEqual(amatya.in_navamsha.sign, amatya.amsha)
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, remedies={"rules": {"devatas": {}}}, **at)  # type: ignore[arg-type]
            self.assertEqual(refused.exception.field, "remedies.rules.devatas")

    def test_a_chart_carries_its_rectification(self) -> None:
        """A rectification crosses whole, its catalogue keys made members, each
        reading only when asked, every stage note narrowed by its class, and
        a window of no minutes refused by its record's name
        (`03-design/rectification.md`)."""
        from teistro import EventFitNote, ReportedTimeNote, TattvaSexNote

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instant, **at).rectification)
            purified = ctx.chart.found(instant=instant, rectification={"purify": {"minutes": 20}}, **at).rectification
            assert purified is not None and purified.purified is not None
            self.assertIsNone(purified.conception)
            self.assertIsNone(purified.circumstance)
            self.assertIsNone(purified.baseline)
            self.assertIsNone(purified.svarodaya)
            runs = purified.purified.intervals + purified.purified.removed
            self.assertTrue(runs)
            self.assertGreater(purified.purified.grid.cells, 0)
            clauses = [c for run in runs for c in run.verdict.clauses]
            self.assertTrue(all(isinstance(c.sign, Rashi) and isinstance(c.lagna, Rashi) for c in clauses))
            read = ctx.chart.found(
                instant=instant,
                rectification={
                    "purify": {"minutes": 20},
                    "conception": {},
                    "circumstance": {"facts": {"fatherPresent": False}},
                    "baseline": {
                        "uncertaintyMinutes": 30,
                        "sex": "MALE",
                        "events": [
                            {"kind": "MARRIAGE", "on": instant + 25 * 365.25},
                            {"kind": "ACCIDENT", "on": instant + 30 * 365.25, "heldOut": True},
                        ],
                    },
                },
                **at,
            ).rectification
            assert read is not None and read.purified is not None and read.conception is not None
            assert read.circumstance is not None and read.baseline is not None
            moon = read.conception.moon
            self.assertIsInstance(moon.moon_sign, Rashi)
            self.assertIsInstance(moon.rising, Rashi)
            self.assertIsInstance(moon.predicted.sign, Rashi)
            self.assertTrue(moon.moon_nakshatra is None or isinstance(moon.moon_nakshatra, Nakshatra))
            self.assertIn(read.conception.pranapada_house.house, range(1, 13))
            circumstance = read.circumstance
            self.assertEqual(len(circumstance.sky.grahas_deg), 7)
            self.assertIsInstance(circumstance.presentation.lord, Graha)
            self.assertIn(circumstance.presentation.rising, ("SIRSHODAYA", "PRISHTODAYA", "UBHAYODAYA"))
            self.assertTrue(all(isinstance(g, Graha) for g in circumstance.attending.between))
            self.assertEqual([w.indication for w in circumstance.weights], ["FATHER"])
            baseline = read.baseline
            self.assertTrue(baseline.candidates)
            self.assertIsInstance(baseline.candidates[0].lagna, Rashi)
            self.assertIsInstance(baseline.candidates[0].lagna_nakshatra, Nakshatra)
            self.assertLess(baseline.window.from_jd, baseline.window.to_jd)
            self.assertEqual((baseline.events_used, baseline.events_held_out, len(baseline.hold_out)), (1, 1, 1))
            notes = [note for stage in baseline.stages for note in stage.notes]
            sexed = [note for note in notes if isinstance(note, TattvaSexNote)]
            self.assertEqual([(note.kind, note.sex) for note in sexed], [("TATTVA_SEX", "MALE")])
            reported = [note for note in notes if isinstance(note, ReportedTimeNote)]
            self.assertEqual([note.uncertainty_minutes for note in reported], [30])
            fits = [note for note in notes if isinstance(note, EventFitNote)]
            self.assertEqual([(note.event, note.id, note.event_kind) for note in fits], [(0, None, "MARRIAGE")])
            self.assertTrue(all(isinstance(g, Graha) for g in fits[0].lords))
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, rectification={"purify": {"minutes": 0}}, **at)
            self.assertEqual(refused.exception.field, "rectification.purify.minutes")
            told = ctx.chart.found(instant=instant, rectification={"svarodaya": {"minutes": 20}}, **at).rectification
            assert told is not None and told.svarodaya is not None
            self.assertIsNone(told.purified)
            sv = told.svarodaya
            self.assertIsInstance(sv.at.tithi, Tithi)
            self.assertTrue(sv.runs)
            self.assertAlmostEqual(sv.runs[0].from_jd, instant - 20 / 1440, delta=1e-6)
            self.assertAlmostEqual(sv.runs[-1].to_jd, instant + 20 / 1440, delta=1e-6)
            for one, after in zip(sv.runs, sv.runs[1:]):
                self.assertEqual(one.to_jd, after.from_jd, "the runs tile the window")
            self.assertLessEqual(sv.at.run.from_jd, instant)
            self.assertLess(instant, sv.at.run.to_jd)
            self.assertEqual(sv.at.run.sex, "FEMALE" if sv.at.run.nadi == "MOON" else "MALE")
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, rectification={"svarodaya": {"minutes": 0}}, **at)
            self.assertEqual(refused.exception.field, "rectification.svarodaya.minutes")
            moved = ctx.chart.found(
                instant=instant, rectification={"sensitivity": {"minutes": 90, "dasha": {"at": instant + 10_000}}}, **at
            ).rectification
            assert moved is not None and moved.sensitivity is not None
            se = moved.sensitivity
            self.assertEqual(se.birth, instant)
            self.assertAlmostEqual(se.precision_seconds, 0.00864, delta=1e-9)
            self.assertEqual([v.varga for v in se.vargas[:2]], [Varga.D9, Varga.D10])
            self.assertEqual([c.house for c in se.cusps], list(range(1, 13)))
            assert se.dasha is not None
            self.assertEqual(se.dasha.system, DashaSystem.VIMSHOTTARI)
            self.assertTrue(all(isinstance(g, Graha) for g in se.dasha.lords.value))
            self.assertIsInstance(se.moon_pada.value.nakshatra, Nakshatra)
            changes = [c for c in (se.lagna_sign.earlier, se.lagna_sign.later) if c is not None]
            self.assertTrue(changes, "the lagna changes sign within an hour and a half either side")
            second = 1 / 86_400
            for c, earlier in [(se.lagna_sign.earlier, True), (se.lagna_sign.later, False)]:
                if c is None:
                    continue
                self.assertTrue(0 < c.minutes <= 90)
                inside, past = (c.at + second, c.at - second) if earlier else (c.at - second, c.at + second)
                held = Rashi(int(ctx.chart.found(instant=inside, **at).lagna_deg // 30))
                became = Rashi(int(ctx.chart.found(instant=past, **at).lagna_deg // 30))
                self.assertEqual((held, became), (se.lagna_sign.value, c.to))
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=instant, rectification={"sensitivity": {"minutes": 90, "seedMinutes": 90}}, **at)
            self.assertEqual(refused.exception.field, "rectification.sensitivity.seedMinutes")

    def test_a_chart_carries_its_kp_reading(self) -> None:
        """KP crosses whole, its keys made members: the lords bracket each
        planet, a horary number's lagna is the exact start of its sub while
        the ruling planets stay the moment's, a batch is each chart alone,
        and a chart in another zodiac is refused by name unless the request
        takes any (`03-design/kp.md`)."""
        from teistro import HouseSystem, KpReason, KpRequest

        observer = Observer(latitude_deg=Latitude(13.08), longitude_deg=Longitude(80.27), altitude_m=Altitude(6))
        births = [2447995.4895833335, 2451545.2]
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 19800}
        with self.teistro.context(profile="kp-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=births[0], **at).kp)
            reading = ctx.chart.found(instant=births[0], kp={}, **at).kp
            assert reading is not None
            self.assertEqual(reading.chart.system, HouseSystem.PLACIDUS)
            self.assertEqual(len(reading.chart.cusps), 12)
            self.assertEqual(len(reading.significators.houses), 12)
            for planet in reading.chart.planets:
                self.assertIsInstance(planet.graha, Graha)
                span = planet.lords.sub_sub.span
                self.assertTrue(span.start <= planet.longitude < span.end, planet.graha)
            self.assertEqual(reading.ruling.rules.count, "FIVE")
            self.assertTrue(all(ruler.reasons for ruler in reading.ruling.rulers))
            self.assertTrue(all(isinstance(why, KpReason) for ruler in reading.ruling.rulers for why in ruler.reasons))
            self.assertLessEqual(len(reading.ruling.accepted), len(reading.ruling.rulers))

            asked: KpRequest = {"number": 74}
            horary = ctx.chart.found(instant=births[0], kp=asked, **at).kp
            assert horary is not None
            lagna = horary.chart.cusps[0]
            self.assertEqual(lagna.longitude, lagna.lords.sub.span.start, "the number opens its sub")
            self.assertEqual(horary.ruling, reading.ruling)

            batch = ctx.chart.found_many(instants=births, kp=asked, **at)
            for k, instant in enumerate(births):
                self.assertEqual(batch.at(k).kp, ctx.chart.found(instant=instant, kp=asked, **at).kp)

            refusals: list[tuple[KpRequest, str]] = [({"number": 250}, "kp.number"), ({"clock": 90000}, "kp.clock")]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.chart.found(instant=births[0], kp=bad, **at)
                self.assertEqual(refused.exception.field, field)
            with self.assertRaises(TeistroError) as refused:
                ctx.chart.found(instant=births[0], kp=74, **at)  # type: ignore[arg-type]
            self.assertEqual(refused.exception.field, "kp")
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as lahiri:
            with self.assertRaises(TeistroError) as refused:
                lahiri.chart.found(instant=births[0], kp={}, **at)
            self.assertEqual(refused.exception.field, "frame.ayanamsha")
            taken = lahiri.chart.found(instant=births[0], kp={"anyAyanamsha": True}, **at).kp
            assert taken is not None
            self.assertEqual(len(taken.chart.cusps), 12)

    def test_a_chart_carries_its_dispositors(self) -> None:
        """The dispositors cross whole: each chain the sign lords followed
        from the planet's own sign until one repeats, its end one of the
        chart's ends, and the final dispositor exactly when every chain
        stops at one planet in its own sign
        (`03-design/essential-dignities.md` §Dispositors)."""
        from teistro import ChainEnd

        kathmandu: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(0)),
            "utc_offset_seconds": 20700,
        }
        g = Graha
        # The traditional lords, Aries to Pisces.
        lords = (g.MARS, g.VENUS, g.MERCURY, g.MOON, g.SUN, g.MERCURY, g.VENUS, g.MARS, g.JUPITER, g.SATURN, g.SATURN, g.JUPITER)
        finals = set()
        with self.teistro.context(profile="conformance-baseline", ephemeris=Ephemeris.BUILTIN) as ctx:
            for step in range(30):
                read = ctx.chart.found(instant=2460676.5 + step * 23.7, dignities={}, **kathmandu).dignities
                assert read is not None
                lord_of = {p.planet: lords[int(p.longitude_deg // 30)] for p in read.planets}
                disposed = read.dispositions
                self.assertEqual(disposed.rulers, "TRADITIONAL")
                self.assertEqual([c.planet for c in disposed.chains], [p.planet for p in read.planets])
                for chain in disposed.chains:
                    walked: list[Graha] = []
                    at = lord_of[chain.planet]
                    while at is not chain.planet and at not in walked:
                        walked.append(at)
                        at = lord_of[at]
                    self.assertEqual(list(chain.dispositors), walked, chain.planet)
                    self.assertIn(chain.end, disposed.ends)
                    last = walked[-1] if walked else chain.planet
                    if chain.end.kind is ChainEnd.OWN_SIGN:
                        self.assertEqual(chain.end.planets, (last,))
                        self.assertIs(lord_of[last], last)
                    else:
                        self.assertIs(chain.end.kind, ChainEnd.CYCLE)
                        self.assertGreaterEqual(len(chain.end.planets), 2)
                        self.assertIn(last, chain.end.planets)
                one = len(disposed.ends) == 1 and disposed.ends[0].kind is ChainEnd.OWN_SIGN
                self.assertEqual(disposed.final_dispositor, disposed.ends[0].planets[0] if one else None)
                finals.add(disposed.final_dispositor is None)
        self.assertEqual(finals, {True, False}, "both a final dispositor and none")

    def test_a_chart_carries_its_essential_dignities(self) -> None:
        """The essential dignities cross whole, members resolved: the sect and
        every rule applied reported back, the seven in the Chaldean order with
        the score their flags give, a polar-night noon a night chart, a table
        of the caller's own obeyed, and a refusal named in the record
        (`03-design/essential-dignities.md`)."""
        from teistro import DignityRequest, Sect, SectRule, Terms, Triplicities

        kathmandu: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(0)),
            "utc_offset_seconds": 20700,
        }
        instants = [2460676.5, 2460676.75]
        lilly = {
            "house": 5,
            "exaltation": 4,
            "triplicity": 3,
            "term": 2,
            "face": 1,
            "detriment": -5,
            "fall": -4,
            "peregrine": -5,
        }
        flags = ("house", "exaltation", "triplicity", "term", "face", "detriment", "fall")
        with self.teistro.context(profile="conformance-baseline", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instants[0], **kathmandu).dignities)
            read = ctx.chart.found(instant=instants[0], dignities={}, **kathmandu).dignities
            assert read is not None
            self.assertIs(read.sect_rule, SectRule.HORIZON)
            self.assertEqual((read.rules.terms, read.rules.triplicities), (Terms.PTOLEMAIC_LILLY, Triplicities.LILLY))
            self.assertEqual(vars(read.scores), lilly)
            self.assertEqual(
                [at.planet for at in read.planets],
                [Graha.SATURN, Graha.JUPITER, Graha.MARS, Graha.SUN, Graha.VENUS, Graha.MERCURY, Graha.MOON],
            )
            for at in read.planets:
                held = [flag for flag in flags if getattr(at.dignity, flag)]
                self.assertEqual(at.peregrine, not any(flag in flags[:5] for flag in held), at.planet)
                score = sum(lilly[flag] for flag in held) + (lilly["peregrine"] if at.peregrine else 0)
                self.assertEqual(at.score, score, at.planet)
            # Each reception whole both ways, in the Chaldean order, and
            # scored only when mutual by house or by exaltation.
            order = [at.planet for at in read.planets]
            self.assertTrue(read.receptions)
            for one in read.receptions:
                first, second = one.planets
                self.assertLess(order.index(first), order.index(second))
                for side in (one.first_in, one.second_in):
                    self.assertTrue(any(getattr(side, flag) for flag in flags[:5]), one)
                self.assertEqual(
                    one.mutual, tuple(f for f in flags[:5] if getattr(one.first_in, f) and getattr(one.second_in, f))
                )
            for at in read.planets:

                def by(kind: str, planet: Graha = at.planet) -> bool:
                    return any(planet in one.planets and kind in one.mutual for one in read.receptions)

                points = (lilly["house"] if by("house") else 0) + (lilly["exaltation"] if by("exaltation") else 0)
                self.assertEqual(at.reception, points, at.planet)

            asked: DignityRequest = {
                "sectRule": SectRule.NIGHT,
                "rules": {"triplicities": Triplicities.PTOLEMY},
                "scores": {"peregrine": 0},
            }
            night = ctx.chart.found(instant=instants[0], dignities=asked, **kathmandu).dignities
            assert night is not None
            self.assertIs(night.sect, Sect.NIGHT)
            self.assertIs(night.rules.triplicities, Triplicities.PTOLEMY)
            self.assertEqual(vars(night.scores), {**lilly, "peregrine": 0})

            # 21 December 1988 at Tromsø: the Sun culminates under the horizon.
            tromso = Observer(latitude_deg=Latitude(69.6492), longitude_deg=Longitude(18.9553), altitude_m=Altitude(0))
            polar = ctx.chart.found(instant=2447516.9583333335, place=tromso, utc_offset_seconds=3600, dignities={})
            assert polar.dignities is not None
            self.assertIs(polar.dignities.sect, Sect.NIGHT)

            # A table of the caller's own: Aries' Egyptian terms in every sign,
            # the lords as members and as keys.
            row: list[tuple[Any, int]] = [
                (Graha.JUPITER, 6),
                ("VENUS", 12),
                ("graha.MERCURY", 20),
                (Graha.MARS, 25),
                (Graha.SATURN, 30),
            ]
            table: list[list[TermEntry]] = [[{"lord": lord, "end": end} for lord, end in row] for _ in range(12)]
            own = ctx.chart.found(instant=instants[0], dignities={"rules": {"terms": {"TABLE": table}}}, **kathmandu)
            assert own.dignities is not None
            self.assertIs(own.dignities.rules.terms, Terms.TABLE)
            lords = [Graha.JUPITER, Graha.VENUS, Graha.MERCURY, Graha.MARS, Graha.SATURN]
            for at in own.dignities.planets:
                degree = at.longitude_deg % 30
                lord = next(lord for lord, (_, end) in zip(lords, row) if degree < end)
                self.assertEqual(at.dignity.term, lord is at.planet, at.planet)

            batch = ctx.chart.found_many(instants=instants, dignities={}, **kathmandu)
            for k, instant in enumerate(instants):
                alone = ctx.chart.found(instant=instant, dignities={}, **kathmandu).dignities
                self.assertEqual(batch.at(k).dignities, alone)

            refusals: list[tuple[Any, str]] = [
                ({"sectRule": "DUSK"}, "dignities.sectRule"),
                ({"scores": {"peregrin": 0}}, "dignities.scores.peregrin"),
                ({"rules": {"terms": {"TABLE": table[1:]}}}, "dignities.rules.terms.TABLE"),
                ("LILLY", "dignities"),
            ]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.chart.found(instant=instants[0], dignities=bad, **kathmandu)
                self.assertEqual(refused.exception.field, field)

    def test_a_chart_carries_its_accidental_fortitudes(self) -> None:
        """The accidental fortitudes cross whole, members resolved: the sky
        and every rule and score applied reported back, the seven with their
        lines, each line's points and Lilly's net, the essential half the
        chart's own dignities, an answer's rules and scores handed back as a
        request, and a refusal named in the record
        (`03-design/essential-dignities.md` §Accidental fortitudes)."""
        from teistro import (
            Accident,
            AlmutenRules,
            FortitudeRequest,
            FortuneRule,
            HouseSystem,
            Partile,
            PlaceReading,
            Siege,
        )

        kathmandu: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(0)),
            "utc_offset_seconds": 20700,
        }
        instants = [2460676.5, 2460676.75]
        solar = {Accident.CAZIMI, Accident.COMBUST, Accident.UNDER_BEAMS, Accident.FREE_FROM_COMBUSTION}
        with self.teistro.context(profile="conformance-baseline", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instants[0], **kathmandu).fortitudes)
            chart = ctx.chart.found(instant=instants[0], fortitudes={}, **kathmandu)
            read = chart.fortitudes
            assert read is not None
            self.assertEqual(read.dignities, chart.dignities)
            self.assertIs(read.sky.houses, HouseSystem.REGIOMONTANUS)
            self.assertEqual((len(read.sky.cusps_deg), len(read.sky.speeds_deg_per_day)), (12, 7))
            rules = read.rules
            self.assertEqual(
                (rules.combustion_deg, rules.combustion_in_sign, rules.beams_deg, rules.cusp_orb_deg),
                (8.5, True, 17.0, 5.0),
            )
            self.assertIs(rules.partile, Partile.SAME_DEGREE)
            self.assertIs(rules.siege, Siege.SAME_SIGN)
            self.assertEqual(read.scores.houses, (5, 3, 1, 4, 3, -2, 4, -2, 2, 5, 4, -5))
            self.assertEqual(read.scores.regulus, 6)
            self.assertEqual([at.planet for at in read.planets], [at.planet for at in read.dignities.planets])
            for own, at in zip(read.dignities.planets, read.planets):
                points = [read.scores.houses[at.house - 1], *(line.points for line in at.accidents)]
                self.assertEqual(at.fortitude, sum(n for n in points if n > 0), at.planet)
                self.assertEqual(at.debility, -sum(n for n in points if n < 0), at.planet)
                self.assertEqual(at.net, own.score + own.reception + at.fortitude - at.debility, at.planet)
                held = [line.accident for line in at.accidents if line.accident in solar]
                self.assertEqual(len(held), 0 if at.planet is Graha.SUN else 1, at.planet)

            # The almutens: Lilly's of the figure is the greatest net, Fortune
            # the ascendant plus the Moon less the Sun, and every house has one.
            almutens = read.almutens
            self.assertEqual(almutens.rules, AlmutenRules())
            self.assertEqual([at.total for at in almutens.figure.totals], [at.net for at in read.planets])
            greatest = max(at.net for at in read.planets)
            self.assertEqual(almutens.figure.almutens, tuple(at.planet for at in read.planets if at.net == greatest))
            longitude = {at.planet: at.longitude_deg for at in read.dignities.planets}
            fortune = (read.sky.ascendant_deg + longitude[Graha.MOON] - longitude[Graha.SUN]) % 360
            self.assertAlmostEqual(almutens.fortune_deg, fortune, places=9)
            self.assertEqual(len(almutens.houses), 12)
            for almuten in (almutens.figure, almutens.places, *almutens.houses):
                self.assertTrue(almuten.almutens)
                self.assertFalse(set(almuten.partakers) & set(almuten.almutens))

            # The answer's rules and scores are a request as they stand, and
            # one changed is obeyed.
            fed_back = ctx.chart.found(
                instant=instants[0],
                fortitudes={"rules": read.rules, "scores": read.scores, "almuten": almutens.rules},
                **kathmandu,
            )
            self.assertEqual(fed_back.fortitudes, read)
            asked: FortitudeRequest = {
                "rules": {"beamsDeg": 15, "partile": {"WITHIN": {"orbDeg": 1}}, "siege": {"WITHIN": {"spanDeg": 30}}},
                "scores": {"regulus": 5},
                "almuten": AlmutenRules(place=PlaceReading.SIGN, fortune=FortuneRule.REVERSED_BY_NIGHT),
            }
            other = ctx.chart.found(instant=instants[0], fortitudes=asked, **kathmandu).fortitudes
            assert other is not None
            self.assertEqual(other.almutens.rules, AlmutenRules(PlaceReading.SIGN, FortuneRule.REVERSED_BY_NIGHT))
            self.assertEqual(other.rules.beams_deg, 15.0)
            self.assertEqual((other.rules.partile, other.rules.partile_orb_deg), (Partile.WITHIN, 1.0))
            self.assertEqual((other.rules.siege, other.rules.siege_span_deg), (Siege.WITHIN, 30.0))
            self.assertEqual(other.scores.regulus, 5)

            batch = ctx.chart.found_many(instants=instants, fortitudes={}, **kathmandu)
            for k, instant in enumerate(instants):
                alone = ctx.chart.found(instant=instant, fortitudes={}, **kathmandu).fortitudes
                self.assertEqual(batch.at(k).fortitudes, alone)

            refusals: list[tuple[dict[str, Any], str]] = [
                ({"fortitudes": {"rules": {"beamDeg": 15}}}, "fortitudes.rules.beamDeg"),
                ({"fortitudes": {"rules": {"beamsDeg": -1}}}, "fortitudes.rules.beamsDeg"),
                ({"fortitudes": {"almuten": {"place": "CUSP"}}}, "fortitudes.almuten.place"),
                ({"fortitudes": {}, "dignities": {}}, "dignities"),
            ]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.chart.found(instant=instants[0], **bad, **kathmandu)
                self.assertEqual(refused.exception.field, field)

    def test_a_chart_carries_its_considerations(self) -> None:
        """Lilly's considerations cross whole, members resolved: each clause
        read from the chart's own fortitudes, the Moon's two readings of her
        course, the rules read back and handed back as a request, a batch
        the charts one at a time, and a refusal named in the record
        (`03-design/hellenistic-considerations.md`)."""
        from teistro import ConsiderationRequest, ConsiderationRules, RadicalGround

        london: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5), longitude_deg=Longitude(-0.12), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        instants = [2451545 + k / 8 for k in range(16)]
        with self.teistro.context(profile="conformance-baseline", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instants[0], **london).considerations)
            voids = 0
            for instant in instants:
                chart = ctx.chart.found(instant=instant, considerations={}, fortitudes={}, **london)
                read = chart.considerations
                assert read is not None and chart.fortitudes is not None
                self.assertEqual(read.rules, ConsiderationRules(27.0, (10.0, 12.0, 7.5, 17.0, 8.0, 7.0, 12.5)))
                sky = chart.fortitudes.sky
                self.assertEqual(read.ascendant.sign.id, int(sky.ascendant_deg // 30))
                self.assertEqual(read.seventh.cusp_deg, sky.cusps_deg[6])
                self.assertEqual(read.ascendant.early, read.ascendant.degree < 3)
                course = read.moon.course
                if course.next is None:
                    self.assertIsNone(course.within_orb)
                if course.next is None or course.within_orb is None:
                    voids += 1
                self.assertEqual(
                    RadicalGround.ONE_LORD in read.radicality.grounds,
                    read.radicality.hour_lord is read.radicality.ascendant_lord,
                )
                # The answer's rules are a request as they stand.
                fed_back = ctx.chart.found(instant=instant, considerations=read.rules, fortitudes={}, **london)
                self.assertEqual(fed_back.considerations, read)
            self.assertGreater(voids, 0, "a void Moon in the batch")

            asked: ConsiderationRequest = {"moonLateFromDeg": 25, "orbsDeg": [9, 9, 7, 15, 7, 7, 12]}
            other = ctx.chart.found(instant=instants[0], considerations=asked, **london).considerations
            assert other is not None
            self.assertEqual(other.rules, ConsiderationRules(25.0, (9.0, 9.0, 7.0, 15.0, 7.0, 7.0, 12.0)))

            batch = ctx.chart.found_many(instants=instants, considerations={}, **london)
            for k, instant in enumerate(instants):
                self.assertEqual(
                    batch.at(k).considerations, ctx.chart.found(instant=instant, considerations={}, **london).considerations
                )
            refusals: list[tuple[dict[str, Any], str]] = [
                ({"moonLateFromDeg": 31}, "considerations.moonLateFromDeg"),
                ({"moonLate": 25}, "considerations.moonLate"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=instants[0], considerations=request, **london)  # type: ignore[arg-type]
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_its_perfection(self) -> None:
        """Lilly's perfection crosses whole, members resolved: the
        significators the asked house names, where each stands on the
        chart's own fortitudes, the ways held agreeing with the application
        they rest on, the rules read back and handed back, a batch the
        charts one at a time, and refusals named in the record
        (`03-design/hellenistic-perfection.md`)."""
        from teistro import ImpedimentKind, PerfectionRequest, PerfectionRules, Way

        london: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5), longitude_deg=Longitude(-0.12), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        instants = [2451545 + 23 * k + k / 7 for k in range(12)]
        lilly = (10.0, 12.0, 7.5, 17.0, 8.0, 7.0, 12.5)
        with self.teistro.context(profile="conformance-baseline", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instants[0], **london).perfection)
            applying = hindered = 0
            for instant in instants:
                chart = ctx.chart.found(instant=instant, perfection={"house": 7}, fortitudes={}, **london)
                read = chart.perfection
                assert read is not None and chart.fortitudes is not None
                self.assertEqual(read.rules, PerfectionRules(lilly, None, True))
                self.assertIsNot(read.querent, read.quesited)
                houses = {at.planet: at.house for at in chart.fortitudes.planets}
                self.assertEqual(read.ways.querent.house, houses[read.querent])
                self.assertEqual(read.ways.quesited.house, houses[read.quesited])
                if read.application is not None:
                    applying += 1
                    self.assertTrue(0 <= read.application.days <= read.horizon_days)
                    self.assertIn(read.application.applying, (read.querent, read.quesited))
                for way in (Way.CONJUNCTION, Way.SEXTILE_OR_TRINE, Way.SQUARE, Way.OPPOSITION):
                    if way in read.ways.held:
                        self.assertIsNotNone(read.application, way)
                for impediment in read.impediments:
                    hindered += 1
                    self.assertEqual(impediment.third is None, impediment.kind is ImpedimentKind.REFRANATION)
                for translation in read.translations:
                    self.assertEqual({translation.from_, translation.to}, {read.querent, read.quesited})
                # The answer's rules are a request as they stand.
                fed_back = ctx.chart.found(
                    instant=instant, perfection={"house": 7, "rules": read.rules}, fortitudes={}, **london
                )
                self.assertEqual(fed_back.perfection, read)
            self.assertTrue(applying > 0 and hindered > 0, "the sweep applies and is hindered")

            named: PerfectionRequest = {"querent": "VENUS", "quesited": "graha.MARS", "rules": {"horizonDays": 30}}
            other = ctx.chart.found(instant=instants[0], perfection=named, **london).perfection
            assert other is not None
            self.assertEqual(
                (other.querent, other.quesited, other.rules.horizon_days, other.horizon_days),
                (Graha.VENUS, Graha.MARS, 30.0, 30.0),
            )
            every = ctx.chart.found(
                instant=instants[0], perfection={**named, "rules": {"withinSign": False}}, **london
            ).perfection
            assert every is not None
            self.assertFalse(every.rules.within_sign)

            batch = ctx.chart.found_many(instants=instants, perfection={"house": 7}, **london)
            for k, instant in enumerate(instants):
                self.assertEqual(
                    batch.at(k).perfection, ctx.chart.found(instant=instant, perfection={"house": 7}, **london).perfection
                )
            refusals: list[tuple[dict[str, Any], str]] = [
                ({}, "perfection.quesited"),
                ({"house": 7, "quesited": "MARS"}, "perfection.house"),
                ({"house": 7, "rules": {"horizonDays": -1}}, "perfection.rules.horizonDays"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=instants[0], perfection=request, **london)  # type: ignore[arg-type]
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_its_progressions(self) -> None:
        """Progressions cross whole on Leo's own birth: his progressed map's
        sidereal time, his Appendix V contact on the day each year measure
        gives, the planets and the direction a row a graha, a batch the
        charts one at a time, and refusals named in the record
        (`03-design/western-progressions.md`)."""
        from teistro import Motion, NatalPoint, ProgressionContacts, ProgressionsRequest

        london: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5), longitude_deg=Longitude(0), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2400629.742361111
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **london).progressions)

            # His forty-seventh year: the map at sidereal time 5h 54m 16s (p. 35).
            at = birth + 46 * 365.242189
            read = ctx.chart.found(instant=birth, progressions={"at": at}, **london).progressions
            assert read is not None and read.progressed is not None and read.directed is not None
            self.assertAlmostEqual(read.progressed.sky, birth + 46, delta=1e-9)
            self.assertAlmostEqual(read.progressed.armc_deg / 15, 5 + 54 / 60 + 16 / 3600, delta=2 / 3600)
            self.assertEqual(len(read.progressed.grahas), len(read.directed.planets))
            self.assertIsNone(read.contacts)
            sun = next(g for g in read.progressed.grahas if g.graha is Graha.SUN)
            directed_sun = next(g for g in read.directed.planets if g.graha is Graha.SUN)
            self.assertAlmostEqual(sun.longitude_deg, directed_sun.longitude_deg, delta=1e-9)

            # The Moon sesquiquadrate Mercury (p. 305): the 21st by a year, the 22nd by his rule.
            october: ProgressionContacts = {
                "from": 2417484.5,
                "to": 2417515.5,
                "grahas": ["MOON"],
                "points": [Graha.MERCURY],
                "aspects": [135],
            }
            for year, day in (("TROPICAL", 21), ("NOON_SIDEREAL_TIME", 22)):
                asked: ProgressionsRequest = {"year": year, "contacts": october}  # type: ignore[typeddict-item]
                found = ctx.chart.found(instant=birth, progressions=asked, **london).progressions
                assert found is not None and found.contacts is not None
                self.assertIsNone(found.progressed)
                (contact,) = found.contacts
                self.assertEqual(
                    (contact.graha, contact.to, contact.angle, contact.motion),
                    (Graha.MOON, NatalPoint("GRAHA", Graha.MERCURY), 135, Motion.DIRECT),
                )
                self.assertEqual(int(contact.life - 2417484.5) + 1, day, year)
            none = ctx.chart.found(
                instant=birth, progressions={"contacts": {**october, "aspects": [90]}}, **london
            ).progressions
            assert none is not None
            self.assertEqual(none.contacts, (), "a window asked holding none is empty, not None")
            self.assertIsNone(none.parallels, "no parallels unless the window asks them")

            # Jupiter "has moved to the parallel of the radical Sun" (p. 33):
            # within Leo's degree as his year opens, and separating.
            forty_seventh: ProgressionContacts = {
                "from": 2417523.5,
                "to": 2417888.5,
                "grahas": ["JUPITER"],
                "points": [Graha.SUN],
                "parallels": {},
            }
            leo = ctx.chart.found(instant=birth, progressions={"contacts": forty_seventh}, **london).progressions
            assert leo is not None and leo.parallels is not None
            (parallel,) = leo.parallels
            self.assertEqual(
                (parallel.graha, parallel.to, parallel.enters, parallel.closest, parallel.contrary),
                (Graha.JUPITER, NatalPoint("GRAHA", Graha.SUN), None, 2417523.5, False),
            )
            self.assertLess(parallel.closest_deg, 1)
            self.assertIsNone(leo.mutual, "no mutual contacts unless asked")

            # The progressed Moon quincunx the progressed Venus (p. 41,
            # "P. to P."), July 1907 by Leo's month for each degree.
            mutual: ProgressionContacts = {
                "from": 2417484.5,
                "to": 2417941.5,
                "grahas": ["MOON", "VENUS"],
                "aspects": [150],
                "mutual": True,
            }
            pp = ctx.chart.found(instant=birth, progressions={"contacts": mutual}, **london).progressions
            assert pp is not None and pp.mutual is not None
            (venus,) = pp.mutual
            self.assertEqual((venus.first, venus.second, venus.angle), (Graha.MOON, Graha.VENUS, 150))
            self.assertTrue(2417712.5 <= venus.life < 2417773.5, venus.life)

            instants = [birth, birth + 3000.25, birth + 9000.5]
            many: ProgressionsRequest = {"at": 2430000.5, "angles": "SOLAR_ARC_LONGITUDE", "direction": "NAIBOD"}
            batch = ctx.chart.found_many(instants=instants, progressions=many, **london)
            for k, instant in enumerate(instants):
                self.assertEqual(
                    batch.at(k).progressions, ctx.chart.found(instant=instant, progressions=many, **london).progressions
                )
            refusals: list[tuple[dict[str, Any], str]] = [
                ({}, "progressions.at"),
                ({"at": at, "year": "SIDEREAL"}, "progressions.year"),
                ({"at": at, "direction": {"PER_YEAR": 0}}, "progressions.direction"),
                ({"contacts": {"from": 2, "to": 1}}, "progressions.contacts.to"),
                (
                    {"contacts": {"from": 1, "to": 2, "parallels": {"orbDeg": 11}}},
                    "progressions.contacts.parallels.orbDeg",
                ),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, progressions=request, **london)  # type: ignore[arg-type]
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_places_the_black_moon_lilith_its_request_names(self) -> None:
        """The request's `lilith` places the apogee it names beside the
        nine, and leaves the nine as they were (`03-design/lilith.md`)."""
        london: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5), longitude_deg=Longitude(0), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            plain = ctx.chart.found(instant=2451545.0, **london)
            self.assertIsNone(plain.lilith)

            founded = ctx.chart.found(instant=2451545.0, lilith=Lilith.MEAN, **london)
            mean = founded.lilith
            assert mean is not None
            # ELP2000-82B's mean perigee at J2000 is 83.3532°, so the apogee
            # stands half a circle on, in Sagittarius (Meeus, ch. 47).
            self.assertIs(mean.apogee, Lilith.MEAN)
            self.assertTrue(263 < mean.longitude_deg < 264, mean.longitude_deg)
            # A direction on the ecliptic of date, with no distance: the
            # latitude is the frame's rounding, a ten-billionth of a degree.
            self.assertLess(abs(mean.latitude_deg), 1e-6)
            self.assertEqual(mean.distance_au, 0)
            self.assertFalse(mean.retrograde)
            self.assertTrue(1 <= mean.house.bhava <= 12)
            # Asking for it leaves the nine as they were, to the bit.
            self.assertEqual(founded.grahas, plain.grahas)

            osculating = ctx.chart.found(instant=2451545.0, lilith=Lilith.OSCULATING, **london).lilith
            assert osculating is not None
            self.assertIs(osculating.apogee, Lilith.OSCULATING)
            self.assertGreater(osculating.distance_au, 0.0026, "the far end of the ellipse")
            # The two apogees part by no more than about thirty degrees.
            apart = abs((osculating.longitude_deg - mean.longitude_deg + 540) % 360 - 180)
            self.assertLess(apart, 31)

            with self.assertRaisesRegex(ValueError, "lilith"):
                ctx.chart.found(instant=2451545.0, lilith=Lilith.NONE, **london)

    def test_a_chart_carries_its_western_aspects(self) -> None:
        """The Western aspects cross whole on King Edward VII's nativity:
        Leo's four (*How to Judge a Nativity*, pp. 295–296) under his orbs,
        Lilly's moieties refusing the outer three they give no orb, a batch
        the charts one at a time, and refusals named in the record
        (`03-design/western-aspects.md`)."""
        from teistro import WesternAspect, WesternAspectRequest

        palace: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.501), longitude_deg=Longitude(-0.142), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2393783.95
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **palace).western_aspects)

            rows = ctx.chart.found(instant=birth, outer_planets=True, western_aspects={}, **palace).western_aspects
            assert rows is not None
            held = {(frozenset((row.first, row.second)), row.aspect) for row in rows}
            for a, aspect, b in (
                (Graha.SUN, WesternAspect.TRINE, Graha.URANUS),
                (Graha.SUN, WesternAspect.SEXTILE, Graha.MARS),
                (Graha.SUN, WesternAspect.SQUARE, Graha.NEPTUNE),
                (Graha.MOON, WesternAspect.SQUARE, Graha.SATURN),
            ):
                self.assertIn((frozenset((a, b)), aspect), held)
            self.assertTrue(all(row.from_exact_deg <= row.orb_deg for row in rows))

            # Lilly's moieties over the seven: the Moon (12½) and Saturn (10) square within 11¼.
            moieties = (("SUN", 17), (Graha.MOON, 12.5), ("MERCURY", 7), ("VENUS", 8), ("MARS", 7.5), ("JUPITER", 12), ("SATURN", 10))
            lilly: WesternAspectRequest = {
                "aspects": [WesternAspect.CONJUNCTION, "SEXTILE", "SQUARE", "TRINE", "OPPOSITION"],
                "orbs": {"model": "MOIETIES", "orbs": [{"graha": graha, "orbDeg": orb} for graha, orb in moieties]},
            }
            seven = ctx.chart.found(instant=birth, western_aspects=lilly, **palace).western_aspects
            assert seven is not None
            square = next(row for row in seven if (row.first, row.second) == (Graha.MOON, Graha.SATURN))
            self.assertEqual((square.aspect, square.orb_deg), (WesternAspect.SQUARE, 11.25))

            instants = [birth, birth + 3000.25, birth + 9000.5]
            two: WesternAspectRequest = {"aspects": ["TRINE", "SQUARE"]}
            batch = ctx.chart.found_many(instants=instants, western_aspects=two, **palace)
            for k, instant in enumerate(instants):
                self.assertEqual(
                    batch.at(k).western_aspects,
                    ctx.chart.found(instant=instant, western_aspects=two, **palace).western_aspects,
                )
            refusals: list[tuple[Any, str, bool]] = [
                ({"aspects": []}, "westernAspects.aspects", False),
                ({"aspects": ["TRINE", "TRINE"]}, "westernAspects.aspects", False),
                ({"aspects": ["QUINTILE"]}, "westernAspects.aspects[0]", False),
                (lilly, "westernAspects.orbs.orbs", True),
                ([], "westernAspects", False),
            ]
            for request, field, outer in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, outer_planets=outer, western_aspects=request, **palace)
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_its_aspect_configurations(self) -> None:
        """The aspect configurations cross whole on King Edward VII's
        nativity: his two T-squares as the SDK pins them, each read back
        from the chart's own aspect table, and refusals named in the record
        (`03-design/western-configurations.md`)."""
        from teistro import WesternAspect, WesternConfigurationRequest

        palace: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.501), longitude_deg=Longitude(-0.142), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2393783.95
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **palace).western_configurations)

            chart = ctx.chart.found(
                instant=birth, outer_planets=True, western_aspects={}, western_configurations={}, **palace
            )
            shapes, rows = chart.western_configurations, chart.western_aspects
            assert shapes is not None and rows is not None
            self.assertEqual(
                [(shape.kind, shape.bodies, shape.apex, shape.sign, shape.inside) for shape in shapes],
                [
                    ("T_SQUARE", (Graha.MOON, Graha.JUPITER, Graha.URANUS), Graha.JUPITER, None, ()),
                    ("T_SQUARE", (Graha.MARS, Graha.VENUS, Graha.PLUTO), Graha.MARS, None, ()),
                ],
            )
            held = {(frozenset((row.first, row.second)), row.aspect) for row in rows}
            for shape in shapes:
                assert shape.apex is not None and shape.widest_from_exact_deg is not None
                x, y = (body for body in shape.bodies if body != shape.apex)
                self.assertIn((frozenset((x, y)), WesternAspect.OPPOSITION), held)
                for end in (x, y):
                    self.assertIn((frozenset((shape.apex, end)), WesternAspect.SQUARE), held)
                self.assertTrue(0 < shape.widest_from_exact_deg <= 10)

            refusals: list[tuple[Any, str]] = [
                ({"stelliumLeast": 2}, "westernConfigurations.stelliumLeast"),
                ({"aspects": []}, "westernConfigurations.aspects"),
                ({"stellium": 3}, "westernConfigurations.stellium"),
            ]
            trines: WesternConfigurationRequest = {"aspects": [WesternAspect.TRINE]}
            only = ctx.chart.found(instant=birth, outer_planets=True, western_configurations=trines, **palace)
            self.assertTrue(all(shape.kind != "T_SQUARE" for shape in only.western_configurations or ()))
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, western_configurations=request, **palace)
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_its_declinations_and_parallels(self) -> None:
        """The declinations and parallels cross whole on King George V (Leo,
        *How to Judge a Nativity*, p. 130): the recast's declinations, his
        four parallels, a batch the charts one at a time, and refusals named
        in the record (`03-design/western-declinations.md`)."""
        from teistro import ParallelRequest

        george: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5045), longitude_deg=Longitude(-0.1366), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2402390.554166667
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            bare = ctx.chart.found(instant=birth, **george)
            self.assertIsNone(bare.declinations)
            self.assertIsNone(bare.parallels)

            chart = ctx.chart.found(instant=birth, outer_planets=True, parallels={}, **george)
            read = chart.declinations
            assert read is not None
            self.assertEqual(len(read.grahas), 10, "the nodes are not read")
            self.assertAlmostEqual(read.graha(Graha.SUN) or 0.0, 22.2997, delta=0.01)
            self.assertAlmostEqual(read.lagna_deg, 0.8366, delta=0.01)
            self.assertAlmostEqual(read.midheaven_deg, -23.452, delta=0.01)
            rows = chart.parallels
            assert rows is not None
            self.assertEqual(
                [(row.first, row.second, row.contrary) for row in rows],
                [
                    (Graha.MOON, Graha.NEPTUNE, True),
                    (Graha.SUN, Graha.JUPITER, True),
                    (Graha.JUPITER, Graha.URANUS, True),
                    (Graha.MERCURY, Graha.VENUS, False),
                ],
            )

            instants = [birth, birth - 3000.25]
            asked: ParallelRequest = {"orbDeg": 1.5}
            batch = ctx.chart.found_many(instants=instants, parallels=asked, **george)
            for k, instant in enumerate(instants):
                one = ctx.chart.found(instant=instant, parallels=asked, **george)
                self.assertEqual(batch.at(k).parallels, one.parallels)
                self.assertEqual(batch.at(k).declinations, one.declinations)
            refusals: list[tuple[Any, str]] = [
                ({"orbDeg": 0}, "parallels.orbDeg"),
                ({"orbDeg": 11}, "parallels.orbDeg"),
                ({"orb": 1}, "parallels.orb"),
                ([], "parallels"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, parallels=request, **george)
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_its_equal_distances(self) -> None:
        """The equal distances cross whole on King George V (Leo, *How to
        Judge a Nativity*, p. 130): his recast's one under the default,
        Pluto on the far point of the Moon and Jupiter, eight at 1.5°, a
        batch the charts one at a time, and refusals named in the record
        (`03-design/western-midpoints.md`)."""
        from teistro import MidpointRequest

        george: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5045), longitude_deg=Longitude(-0.1366), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2402390.554166667
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **george).midpoints)
            rows = ctx.chart.found(instant=birth, outer_planets=True, midpoints={}, **george).midpoints
            assert rows is not None
            self.assertEqual(len(rows), 1)
            row = rows[0]
            self.assertEqual((row.first, row.second, row.middle, row.far), (Graha.MOON, Graha.JUPITER, Graha.PLUTO, True))
            self.assertAlmostEqual(row.from_axis_deg, 0.052, delta=0.01)
            self.assertAlmostEqual(row.distance_deg, 137.69, delta=0.01)
            self.assertEqual(row.orb_deg, 0.5)

            wide: MidpointRequest = {"orbDeg": 1.5}
            eight = ctx.chart.found(instant=birth, outer_planets=True, midpoints=wide, **george).midpoints
            assert eight is not None
            self.assertEqual(len(eight), 8)
            self.assertEqual([at.from_axis_deg for at in eight], sorted(at.from_axis_deg for at in eight))
            instants = [birth, birth - 3000.25]
            batch = ctx.chart.found_many(instants=instants, midpoints=wide, **george)
            for k, instant in enumerate(instants):
                self.assertEqual(batch.at(k).midpoints, ctx.chart.found(instant=instant, midpoints=wide, **george).midpoints)
            refusals: list[tuple[Any, str]] = [
                ({"orbDeg": 11}, "midpoints.orbDeg"),
                ({"orb": 1}, "midpoints.orb"),
                ([], "midpoints"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, midpoints=request, **george)
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_its_antiscia(self) -> None:
        """The antiscia cross whole on King George V (Leo, *How to Judge a
        Nativity*, p. 130): his recast's one pair under Lilly's moieties,
        the outer three unpaired, Leo's orbs pairing them, a batch the
        charts one at a time, and refusals named in the record
        (`03-design/western-antiscia.md`)."""
        from teistro import AntisciaRequest, HouseSystem

        george: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5045), longitude_deg=Longitude(-0.1366), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2402390.554166667
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **george).antiscia)
            read = ctx.chart.found(instant=birth, outer_planets=True, antiscia={}, **george).antiscia
            assert read is not None
            sun = next(at for at in read.points if at.graha == Graha.SUN)
            self.assertAlmostEqual(sun.antiscion_deg, 107.5685, delta=0.01)
            self.assertAlmostEqual((sun.contrantiscion_deg - sun.antiscion_deg) % 360.0, 180.0, delta=1e-9)
            self.assertEqual(len(read.pairs), 1)
            pair = read.pairs[0]
            self.assertEqual((pair.first, pair.second, pair.contrary), (Graha.MARS, Graha.MERCURY, False))
            self.assertAlmostEqual(pair.apart_deg, 5.935, delta=0.02)
            self.assertEqual(read.unpaired, (Graha.URANUS, Graha.NEPTUNE, Graha.PLUTO))
            self.assertEqual((read.on_cusps, read.cusp_system), ((), None), "no cusps unless asked")

            # On the cusps, Lilly's Regiomontanus unless named: his Uranus
            # reflects 0.63° past the fourth cusp, into the next degree.
            on = ctx.chart.found(instant=birth, outer_planets=True, antiscia={"cusps": {}}, **george).antiscia
            assert on is not None
            self.assertEqual((on.on_cusps, on.cusp_system), ((), HouseSystem.REGIOMONTANUS))
            placidus: AntisciaRequest = {"cusps": {"system": HouseSystem.PLACIDUS}}
            named = ctx.chart.found(instant=birth, antiscia=placidus, **george).antiscia
            assert named is not None
            self.assertEqual(named.cusp_system, HouseSystem.PLACIDUS)

            leo: AntisciaRequest = {"orbs": {"model": "LEO"}}
            wide = ctx.chart.found(instant=birth, outer_planets=True, antiscia=leo, **george).antiscia
            assert wide is not None
            self.assertEqual(wide.unpaired, ())
            instants = [birth, birth - 3000.25]
            batch = ctx.chart.found_many(instants=instants, antiscia=leo, **george)
            for k, instant in enumerate(instants):
                self.assertEqual(batch.at(k).antiscia, ctx.chart.found(instant=instant, antiscia=leo, **george).antiscia)
            refusals: list[tuple[Any, str]] = [
                ({"orbs": {"model": "BY_ASPECT", "orbs": [{"aspect": "TRINE", "orbDeg": 3}]}}, "antiscia.orbs.orbs"),
                ({"orb": 1}, "antiscia.orb"),
                ({"cusps": {"system": "NOWHERE"}}, "antiscia.cusps.system"),
                ([], "antiscia"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, antiscia=request, **george)
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_its_western_houses(self) -> None:
        """Leo's own illustration (*How to Judge a Nativity*, p. 150), "a
        female born at 2.42 A.M. 13th December, 1835, London", against the
        SDK test's Moshier recast: Placidus, Saturn rising; another
        division by name, a batch the charts one at a time, and a refusal
        named by its field (`03-design/western-houses.md`)."""
        from teistro import HouseSystem, WesternHouseRequest, WesternHouses

        london: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5), longitude_deg=Longitude(-0.1), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2391625.6125

        def near(a: float, b: float) -> bool:
            return abs((a - b + 540.0) % 360.0 - 180.0) < 0.01

        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **london).western_houses)
            houses = ctx.chart.found(instant=birth, outer_planets=True, western_houses={}, **london).western_houses
            assert isinstance(houses, WesternHouses)
            self.assertEqual(houses.system, HouseSystem.PLACIDUS)
            self.assertEqual(len(houses.cusps_deg), 12)
            self.assertTrue(near(houses.cusps_deg[0], 202.1436) and near(houses.cusps_deg[9], 119.3147), houses.cusps_deg)
            self.assertTrue(near(houses.reach_deg, 191.6089), houses.reach_deg)
            placed = {one.graha: (one.house, one.with_ascendant) for one in houses.planets}
            self.assertEqual(placed[Graha.SATURN], (1, True))
            self.assertEqual(placed[Graha.SUN], (2, False))
            self.assertEqual(placed[Graha.MARS][0], 3)

            for system in (HouseSystem.KOCH, "house_system.KOCH", "KOCH"):
                koch: WesternHouseRequest = {"system": system}
                named = ctx.chart.found(instant=birth, western_houses=koch, **london).western_houses
                assert named is not None
                self.assertEqual(named.system, HouseSystem.KOCH)
            instants = [birth, birth + 100.5]
            batch = ctx.chart.found_many(instants=instants, western_houses={}, **london)
            for k, instant in enumerate(instants):
                self.assertEqual(
                    batch.at(k).western_houses, ctx.chart.found(instant=instant, western_houses={}, **london).western_houses
                )
            refusals: list[tuple[Any, str]] = [
                ({"system": "NOWHERE"}, "westernHouses.system"),
                ({"sistem": "KOCH"}, "westernHouses.sistem"),
                ([], "western_houses"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, western_houses=request, **london)
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_its_match(self) -> None:
        """A birth matched with itself: one sign and one nakshatra, so every
        koota but Nadi takes its whole points and the shared nadi none, 28,
        whatever the Moon (*Muhurta Chintamani* VI.21–34); a batch the
        charts one at a time, the sides swapping Varna's reading, and
        refusals named by field (`03-design/matching.md`)."""
        from teistro import (
            AshtaKoota,
            BhakootKoota,
            DhinamPorutham,
            GanaKoota,
            Koota,
            DoshaSystem,
            Kuja,
            MarriageDosha,
            MatchRole,
            MaitriKoota,
            MaitriRelation,
            MatchingRequest,
            NadiKoota,
            Porutham,
            RajjuPorutham,
            SynastryPartner,
            TaraKoota,
            VarnaKoota,
            VashyaKoota,
            VashyaRelation,
        )

        kathmandu: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)),
            "utc_offset_seconds": 20700,
        }
        birth = 2451545.0
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **kathmandu).matching)
            partner: SynastryPartner = {"instant": birth, "observer": kathmandu["place"], "utc_offset_seconds": 20700}
            itself: MatchingRequest = {"partner": partner, "partnerRole": "BRIDE"}
            matched = ctx.chart.found(instant=birth, matching=itself, **kathmandu).matching
            assert isinstance(matched, AshtaKoota)
            self.assertEqual(matched.total, 28)
            self.assertEqual(
                [row.reading.koota for row in matched.kootas],
                [Koota.VARNA, Koota.VASHYA, Koota.TARA, Koota.YONI, Koota.GRAHA_MAITRI, Koota.GANA, Koota.BHAKOOT, Koota.NADI],
            )
            self.assertEqual([row.max_points for row in matched.kootas], [1, 2, 3, 4, 5, 6, 7, 8])
            vashya, tara, maitri = (matched.kootas[n].reading for n in (1, 2, 4))
            assert isinstance(vashya, VashyaKoota) and isinstance(tara, TaraKoota)
            self.assertEqual((vashya.relation, tara.bride_to_groom, tara.groom_to_bride), (VashyaRelation.MUTUAL, 1, 1))
            self.assertEqual(getattr(maitri, "relation"), MaitriRelation.ONE_LORD)
            bhakoot, nadi = matched.kootas[6].reading, matched.kootas[7].reading
            assert isinstance(bhakoot, BhakootKoota) and isinstance(nadi, NadiKoota)
            self.assertEqual((bhakoot.apart, bhakoot.dosha, bhakoot.lifted, bhakoot.exceptions.one_lord), (1, None, False, True))
            self.assertTrue(nadi.dosha and nadi.bride == nadi.groom)
            # One star in one pada is the nadi dosha VI.36 does not lift; one
            # gana and one lord leave nothing to lift.
            gana = matched.kootas[5].reading
            assert isinstance(gana, GanaKoota) and isinstance(maitri, MaitriKoota)
            self.assertEqual((nadi.lifted, gana.dosha, gana.lifted, maitri.lifted), (False, False, False, False))

            # The ten considerations ride on the same request: one star in
            # one sign shares its Rajju, which the one lord lifts.
            ten = ctx.chart.found(instant=birth, matching=itself, **kathmandu).porutham
            assert isinstance(ten, Porutham)
            self.assertEqual(
                [row.reading.koota for row in ten.considerations],
                [
                    Koota.TARA,
                    Koota.GANA,
                    Koota.MAHENDRA,
                    Koota.STREE_DEERGHA,
                    Koota.YONI,
                    Koota.BHAKOOT,
                    Koota.GRAHA_MAITRI,
                    Koota.VASHYA,
                    Koota.RAJJU,
                    Koota.VEDHA,
                ],
            )
            dhinam, rajju = ten.considerations[0], ten.considerations[8]
            assert isinstance(dhinam.reading, DhinamPorutham) and isinstance(rajju.reading, RajjuPorutham)
            self.assertEqual(dhinam.reading.count, 1)
            self.assertTrue(dhinam.reading.rule.key.startswith("COMMON_"))
            self.assertEqual((rajju.reading.bride == rajju.reading.groom, rajju.agrees, rajju.lifted), (True, True, True))
            self.assertEqual((ten.exception.one_lord, ten.exception.opposite), (True, False))
            self.assertEqual(ten.agreeing, sum(row.agrees for row in ten.considerations))
            self.assertIsNone(ctx.chart.found(instant=birth, **kathmandu).porutham)

            # The Kuja dosha rides on it too (Manasagari): one birth on both
            # sides reads Mars alike, so both carry it or neither does.
            everywhere: MatchingRequest = {**itself, "kuja": {"from": "LAGNA_MOON_VENUS"}}
            mars = ctx.chart.found(instant=birth, matching=everywhere, **kathmandu).kuja
            assert isinstance(mars, Kuja)
            self.assertEqual(mars.bride, mars.groom)
            self.assertEqual([r.reference for r in mars.bride.readings], ["LAGNA", "MOON", "VENUS"])
            for reading in mars.bride.readings:
                self.assertEqual(reading.in_houses, reading.house in (1, 4, 7, 8, 12))
            self.assertEqual(mars.bride.dosha, any(r.in_houses for r in mars.bride.readings))
            self.assertEqual(mars.both, mars.bride.dosha)
            self.assertIsNone(ctx.chart.found(instant=birth, **kathmandu).kuja)

            # The marriage doshas gather the three (C289): the shared nadi in
            # one pada first, then each consideration that disagrees or was
            # lifted, then the Kuja sides.
            paired = ctx.chart.found(instant=birth, matching=itself, **kathmandu)
            doshas, ten, mine = paired.marriage_doshas, paired.porutham, paired.kuja
            assert doshas is not None and ten is not None and mine is not None
            self.assertEqual(doshas[0], MarriageDosha(DoshaSystem.ASHTA_KOOTA, Koota.NADI, None, False))
            self.assertEqual(
                [(d.koota, d.lifted) for d in doshas if d.system is DoshaSystem.PORUTHAM],
                [(row.reading.koota, row.lifted) for row in ten.considerations if not row.agrees or row.lifted],
            )
            self.assertEqual(
                [d.side for d in doshas if d.system is DoshaSystem.KUJA],
                [MatchRole.BRIDE, MatchRole.GROOM] if mine.bride.dosha else [],
            )
            self.assertIsNone(ctx.chart.found(instant=birth, **kathmandu).marriage_doshas)

            asked: MatchingRequest = {
                "partner": {"instant": 2447892.5, "observer": kathmandu["place"], "utc_offset_seconds": 20700},
                "partnerRole": "GROOM",
                "rules": {"nadiDosha": "MIDDLE_ONLY"},
            }
            instants = [birth, birth + 9.5, birth + 17.25]
            batch = ctx.chart.found_many(instants=instants, matching=asked, **kathmandu)
            for k, instant in enumerate(instants):
                one = ctx.chart.found(instant=instant, matching=asked, **kathmandu)
                alone = one.matching
                self.assertEqual(batch.at(k).matching, alone)
                self.assertEqual(batch.at(k).porutham, one.porutham)
                self.assertEqual(batch.at(k).kuja, one.kuja)
                self.assertEqual(batch.at(k).marriage_doshas, one.marriage_doshas)
                swapped = ctx.chart.found(instant=instant, matching={**asked, "partnerRole": "BRIDE"}, **kathmandu).matching
                assert alone is not None and swapped is not None
                ours, theirs = alone.kootas[0].reading, swapped.kootas[0].reading
                assert isinstance(ours, VarnaKoota) and isinstance(theirs, VarnaKoota)
                self.assertEqual((theirs.bride, theirs.groom), (ours.groom, ours.bride))
            # The Nepal knobs reach the koota: Muhurta Martanda's gana
            # (C761), bride row by groom column.
            martanda = ((6, 5, 1), (6, 6, 0), (0, 0, 6))
            nepal: MatchingRequest = {**asked, "rules": {"gana": "MUHURTA_MARTANDA", "vashya": "PRINTED_IN_NEPAL"}}
            for instant in instants:
                read = ctx.chart.found(instant=instant, matching=nepal, **kathmandu).matching
                assert read is not None
                row = read.kootas[5]
                assert isinstance(row.reading, GanaKoota)
                self.assertEqual(row.points, martanda[row.reading.bride][row.reading.groom])
            refusals: list[tuple[Any, str]] = [
                ({**asked, "partnerRole": "UNCLE"}, "matching.partnerRole"),
                ({**asked, "rules": {"nadi": "ANY"}}, "matching.rules.nadi"),
                ({**asked, "rules": {"vashya": "NEPAL"}}, "matching.rules.vashya"),
                ({**asked, "porutham": {"deergha": "SEVENTH"}}, "matching.porutham.deergha"),
                ({**asked, "kuja": {"house": "WITH_SECOND"}}, "matching.kuja.house"),
                ({"partner": asked["partner"]}, "matching"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, matching=request, **kathmandu)
                self.assertEqual(caught.exception.field, field)
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as western:
            with self.assertRaises(TeistroError) as caught:
                western.chart.found(instant=birth, matching=asked, **kathmandu)
            self.assertEqual(caught.exception.field, "matching.partner")

    def test_a_chart_carries_its_harmonic(self) -> None:
        """Churchill's 9th harmonic as Addey reads it (*Harmonics in
        Astrology*, pp. 97–98): the Moon on Saturn in the third, Venus
        rising, Pluto in the tenth; a batch the charts one at a time, and
        refusals named by field (`03-design/western-harmonics.md`)."""
        from teistro import HarmonicChart, HarmonicPoint, HarmonicRequest

        blenheim: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.8414), longitude_deg=Longitude(-1.3611), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2405857.564892
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **blenheim).harmonic)
            ninth = ctx.chart.found(instant=birth, outer_planets=True, harmonic={"number": 9}, **blenheim).harmonic
            assert isinstance(ninth, HarmonicChart)
            self.assertEqual((ninth.harmonic, len(ninth.points)), (9, 12))
            house = {one.point: one.house for one in ninth.points}

            def planet(graha: Graha) -> HarmonicPoint:
                return HarmonicPoint("GRAHA", graha)

            self.assertEqual(
                [house[planet(g)] for g in (Graha.MOON, Graha.SATURN, Graha.VENUS, Graha.PLUTO)], [3, 3, 1, 10]
            )
            self.assertEqual(house[HarmonicPoint("ASCENDANT")], 1)
            self.assertEqual(ninth.points[-1].point, HarmonicPoint("MIDHEAVEN"))
            row = next(one for one in ninth.rows if (one.first, one.second) == (planet(Graha.MOON), planet(Graha.SATURN)))
            self.assertLess(row.apart_deg, 0.6)
            self.assertEqual((row.multiple, row.orb_deg), (4, 12.0))

            fifth: HarmonicRequest = {"number": 5, "orbDeg": 3}
            instants = [birth, birth + 100.5]
            batch = ctx.chart.found_many(instants=instants, harmonic=fifth, **blenheim)
            for k, instant in enumerate(instants):
                self.assertEqual(batch.at(k).harmonic, ctx.chart.found(instant=instant, harmonic=fifth, **blenheim).harmonic)
            refusals: list[tuple[Any, str]] = [
                ({"number": 0}, "harmonic.number"),
                ({"number": 9, "orbDeg": 31}, "harmonic.orbDeg"),
                ({}, "harmonic"),
                ([], "harmonic"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, harmonic=request, **blenheim)
                self.assertEqual(caught.exception.field, field)

    def test_two_names_match_star_to_star_without_a_chart(self) -> None:
        """प्रि is Uttara Phalguni's 4th syllable and कृ Mrigashira's 4th
        (*Svarodaya* vv. 3-8, the first consonant taking the cluster's
        vowel), and pa and ka stand 4 vargas apart, eater and eaten (VI.35);
        IAST read when declared, Abhijit placed when asked, and refusals
        named by field (`03-design/matching.md`)."""
        from teistro import DhinamPorutham, NaamMilan, NaamRules, NameVarga, Nakshatra, VargaRelation

        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            read: NaamMilan = ctx.matching.naam("प्रिया", "कृष्ण")
            self.assertEqual(
                (read.bride.nakshatra, read.bride.quarter, read.bride.varga),
                (Nakshatra.UTTARA_PHALGUNI, 4, NameVarga.RAT),
            )
            self.assertEqual(
                (read.groom.nakshatra, read.groom.quarter, read.groom.varga),
                (Nakshatra.MRIGASHIRA, 4, NameVarga.CAT),
            )
            self.assertIs(read.varga.relation, VargaRelation.ENEMY)
            self.assertEqual(len(read.ashta.kootas), 8)
            self.assertEqual(read.ashta.total, sum(row.points for row in read.ashta.kootas))
            self.assertEqual(len(read.porutham.considerations), 10)
            # The ten considerations count the groom's star from the bride's.
            dhinam = read.porutham.considerations[0].reading
            assert isinstance(dhinam, DhinamPorutham)
            self.assertEqual(dhinam.count, 21)

            iast: NaamRules = {"name": {"latin": "IAST"}}
            self.assertEqual(ctx.matching.naam("priyā", "kṛṣṇa", iast), read)

            placed = ctx.matching.naam("सीता", "ज़ोया", {"name": {"abhijit": "SHRAVANA"}})
            self.assertEqual((placed.groom.nakshatra, placed.groom.quarter), (None, 3))
            refusals: list[tuple[tuple[str, str, Any], str]] = [
                (("सीता", "ज़ोया", None), "naam.groom.abhijit"),
                (("Sita", "राम", None), "naam.bride.name"),
                (("सीता", "राम", {"nam": {}}), "naam.rules.nam"),
                (("सीता", "राम", {"name": {"latin": "ENGLISH"}}), "naam.rules.name.latin"),
                (("सीता", "राम", "IAST"), "rules"),
            ]
            for (bride, groom, rules), field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.matching.naam(bride, groom, rules)
                self.assertEqual(caught.exception.field, field)

    def test_a_birth_star_reads_into_its_navatara_chakra_without_a_sky(self) -> None:
        """Raman, *Muhurtha* ch. III: from Ashwini, Shravana is the 22nd,
        Kshema; *Muhurta Chintamani*, Nakshatra-prakarana v. 43: the
        special stars' counts (`03-design/navatara-chakra.md`)."""
        from teistro import NavataraRow
        from teistro.catalogue import Nakshatra

        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            chakra = ctx.almanac.navatara(Nakshatra.ASHWINI)
            self.assertEqual(len(chakra), 27)
            self.assertEqual(ctx.almanac.navatara("ASHWINI"), chakra, "a key reads as its member")
            shravana = next(row for row in chakra if row.nakshatra == Nakshatra.SHRAVANA)
            self.assertEqual(shravana, NavataraRow(Nakshatra.SHRAVANA, 22, "KSHEMA", 3, None))
            self.assertEqual(
                [(row.count, row.nakshatra.key, row.special) for row in chakra if row.special is not None],
                [
                    (1, "ASHWINI", "JANMA"),
                    (10, "MAGHA", "KARMA"),
                    (16, "VISHAKHA", "SANGHATIKA"),
                    (18, "JYESHTHA", "SAMUDAYA"),
                    (23, "DHANISHTHA", "VAINASHIKA"),
                    (25, "PURVA_BHADRAPADA", "MANASA"),
                ],
            )
            with self.assertRaises(TeistroError) as refused:
                ctx.almanac.navatara("ABHIJIT")
            self.assertEqual(refused.exception.field, "navatara.birth")

    def test_a_month_of_cells_is_the_full_days_own(self) -> None:
        """Each cell's sunrise and sunrise tithi are its full day's, the
        tithis ending in the day are listed, and festivals are keyed onto
        their dates only when asked (`03-design/month-cells.md`)."""
        from teistro.catalogue import Tithi

        record: CellsRequest = {
            "first": {"year": 2026, "month": 10, "day": 1},
            "last": {"year": 2026, "month": 10, "day": 31},
            "latitudeDeg": 27.7172,
            "longitudeDeg": 85.324,
            "altitudeM": 1400,
            "utcOffsetSeconds": 20700,
        }
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            month = ctx.almanac.cells(record)
            self.assertEqual(len(month.cells), 31)
            self.assertIsNone(month.observances)
            self.assertTrue(all(isinstance(cell.tithi, Tithi) for cell in month.cells))
            self.assertTrue(all(cell.ends[-1].at <= cell.next_sunrise for cell in month.cells if cell.ends))
            self.assertTrue(all(cell.kind in ("PLAIN", "KSHAYA", "VRIDDHI", "VRIDDHI_AND_KSHAYA") for cell in month.cells))
            days = ctx.almanac.of(
                from_date=month.cells[0].date,
                to_date=month.cells[1].date,
                place=Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)),
                utc_offset_seconds=20700,
            )
            self.assertEqual(days[0].day.sunrise, month.cells[0].sunrise)
            kept = ctx.almanac.cells({**record, "festivals": {"rules": "NEPAL"}})
            assert kept.observances is not None
            self.assertTrue(any(cell.festivals for cell in kept.cells))
            self.assertEqual([cell.sunrise for cell in kept.cells], [cell.sunrise for cell in month.cells])
            with self.assertRaises(TeistroError) as refused:
                # A field the record does not have, refused by its name.
                unknown: Any = {**record, "kinds": []}
                ctx.almanac.cells(unknown)
            self.assertEqual(refused.exception.field, "cells.kinds")

    def test_a_measure_reads_into_its_aayadi_without_a_sky(self) -> None:
        """*Muhurta Chintamani* XII v. 3 with Mahidhara's gloss: Anuradha's
        owner, Rohini and the lion give 203, 29 by 7 hastas; v. 11's ten
        reckonings and v. 7's vyaya (`03-design/aayadi.md`)."""
        from teistro.catalogue import Nakshatra, Vara, VastuYoni, VyayaKind

        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            reading = ctx.almanac.aayadi("CHINTAMANI", 29, 7, owner=Nakshatra.ANURADHA)
            self.assertEqual(reading.system, "CHINTAMANI")
            self.assertEqual([reckoned.count for reckoned in reading.quantities], [3, 7, 3, 4, 1, 4, 4, 2, 64, 4])
            aaya = reading.get("AAYA")
            assert aaya is not None
            self.assertEqual((aaya.value, aaya.multiplier, aaya.divisor, aaya.yoni), (203, 9, 8, VastuYoni.SIMHA))
            nakshatra = reading.get("NAKSHATRA")
            assert nakshatra is not None
            self.assertEqual(nakshatra.nakshatra, Nakshatra.ROHINI)
            vara = reading.get("VARA")
            assert vara is not None
            self.assertEqual(vara.vara, Vara.SHANIVARA)
            self.assertIsNone(reading.get("YONI"))
            self.assertEqual(reading.tara, "SADHANA")
            self.assertEqual((reading.holds("AAYA_ODD"), reading.holds("YONI_GOOD")), (True, None))
            self.assertIsNone(reading.vyaya)
            self.assertEqual(ctx.almanac.aayadi("CHINTAMANI", 29, 7, owner="ANURADHA"), reading, "a key reads as its member")
            samarangana = ctx.almanac.aayadi("SAMARANGANA", 29, 7)
            self.assertEqual((samarangana.vyaya, samarangana.tara), (VyayaKind.RAKSHASA, None))
            self.assertIn("AMSHA", samarangana.unjudged)
            whole = ctx.almanac.aayadi("MANASARA", 29, 7, measure="SUM")
            self.assertEqual({reckoned.measure for reckoned in whole.quantities}, {"SUM"})
            with self.assertRaises(TeistroError) as zero:
                ctx.almanac.aayadi("MAYAMATA", 0, 7)
            self.assertEqual(zero.exception.field, "aayadi.length")
            with self.assertRaises(TeistroError) as measured:
                ctx.almanac.aayadi("MAYAMATA", 7, 7, measure="SUM")
            self.assertEqual(measured.exception.field, "aayadi.measure")

    def test_a_name_and_a_birth_date_read_under_numerology_without_a_chart(self) -> None:
        """Balliett pp. 18-19: Henry 34/7, Elder 26/8, the name 15/6, born
        17 January 1872 1 + 8 + 9 = 18 = 9; Cheiro p. 70: Henry 18/9 and
        Elder 19/1, their singles 10; Balliett p. 90: 11 July 1838 is
        "9, 11"; refusals named by field (`03-design/numerology.md`)."""
        from datetime import date

        from teistro import NumerologyLetter, NumerologyProfile, NumerologyRules, Reduction

        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            read: NumerologyProfile = ctx.numerology.profile("Henry Elder", date(1872, 1, 17))
            name = read.pythagorean_name
            self.assertEqual(
                [(word.text, word.total, word.reduction.number) for word in name.words],
                [("Henry", 34, 7), ("Elder", 26, 8)],
            )
            self.assertEqual(name.words[0].letters[0], NumerologyLetter("H", 8))
            self.assertEqual((name.system, name.compound, name.reduction), ("PYTHAGOREAN", None, Reduction((15, 6), 6)))
            self.assertEqual(read.pythagorean_birth.sum, Reduction((18, 9), 9))
            self.assertEqual(read.pythagorean_birth.apart, ())
            self.assertEqual((read.chaldean_name.system, read.chaldean_name.compound), ("CHALDEAN", 10))
            self.assertEqual(read.chaldean_birth.birth.number, 8)
            self.assertIsNone(read.baseline)

            kept: NumerologyRules = {"masters": "ELEVEN_TWENTY_TWO"}
            wanamaker = ctx.numerology.profile("John Wanamaker", date(1838, 7, 11), kept).pythagorean_birth
            self.assertEqual((wanamaker.sum and wanamaker.sum.number, wanamaker.apart), (9, (11,)))

            refusals: list[tuple[tuple[str, Any, Any], str]] = [
                (("Kṛṣṇa", date(1990, 1, 1), None), "numerology.name"),
                (("Rama", date(1990, 1, 1), {"master": "NONE"}), "numerology.rules.master"),
                # A string is a preset's name, and the SDK names one it does not have.
                (("Rama", date(1990, 1, 1), "NONE"), "numerology.rules"),
                (("Rama", date(1990, 1, 1), 7), "rules"),
                (("Rama", "1990-01-01", None), "date"),
            ]
            for (asked, born, rules), field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.numerology.profile(asked, born, rules)
                self.assertEqual(caught.exception.field, field)

    def test_a_child_named_by_the_cakra_and_a_name_book_suggested_from(self) -> None:
        """Ashvini's padas are cū ce co la; Dharmasindhu's Cūḍāmaṇi meets an
        Ashvini first-pada birth and Āgniśarman a Krittika one; a book is
        loaded once and suggested from, Ardra's third pada reaching ग by the
        patro's gloss; every refusal named under `naming`
        (`03-design/namakarana.md`)."""
        from teistro import Book, LoadedBook, NameRead, Nakshatra, PadaSyllable, Rashi

        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            ashvini: tuple[PadaSyllable, ...] = ctx.naming.syllables({"of": "NAKSHATRA", "nakshatra": "ASHWINI"})
            self.assertEqual([one.devanagari for one in ashvini], ["चू", "चे", "चो", "ला"])
            self.assertEqual((ashvini[0].nakshatra, ashvini[0].rashi, ashvini[0].pada), (Nakshatra.ASHWINI, Rashi.ARIES, 1))
            makara = ctx.naming.syllables({"of": "RASHI", "rashi": "CAPRICORN"})
            self.assertEqual(sum(1 for one in makara if one.pada is None), 4)

            read: tuple[NameRead, ...] = ctx.naming.read(["राम", "ऐश्वर्य"])
            ram = read[0].reading
            assert ram is not None
            self.assertEqual((ram.readings[0].clauses.syllables, ram.readings[0].rashi), (2, Rashi.LIBRA))
            refused = read[1].refused
            assert refused is not None
            self.assertEqual(refused.field, "naming.names[1]")
            shiva = ctx.naming.read(["Shiva"], {"name": {"latin": "CASUAL"}})[0].reading
            assert shiva is not None
            self.assertTrue(shiva.ambiguous)

            checked = ctx.naming.check(["चूडामणि"], {"nakshatra": "ASHWINI", "pada": 1})[0].check
            assert checked is not None
            self.assertEqual((checked.same_pada, checked.prescribed.devanagari), (True, "चू"))
            self.assertEqual(ctx.naming.of({"nakshatra": "KRITTIKA", "pada": 1}).deity.key, "AGNI")

            book: Book = {
                "names": [
                    {"devanagari": "गणेश", "sex": "MALE"},
                    {"devanagari": "गीता", "sex": "FEMALE"},
                    {"devanagari": "औषधि"},
                ]
            }
            loaded: LoadedBook = ctx.naming.load(book)
            self.assertEqual((loaded.names, loaded.refused[0].index), (3, 2))
            self.assertEqual(ctx.naming.load(book).book, loaded.book)
            found = ctx.naming.suggest(loaded.book, {"nakshatra": "ARDRA", "pada": 3}, {"sex": "FEMALE"})
            self.assertEqual([(one.index, one.by, one.same_pada) for one in found.names], [(1, "SUBSTITUTE", False)])
            self.assertEqual(ctx.naming.suggest(book, {"nakshatra": "ARDRA", "pada": 3}, {"sex": "FEMALE"}), found)

            refusals: list[tuple[Callable[[], object], str]] = [
                (lambda: ctx.naming.of({"nakshatra": "KRITTIKA", "pada": 5}), "naming.birth.pada"),
                (lambda: ctx.naming.load({"names": [{"devanagari": "राम", "sex": "BOY"}]}), "naming.book.names[0].sex"),
                (lambda: ctx.naming.suggest("0" * 64, {"nakshatra": "ASHWINI", "pada": 1}), "naming.bookId"),
                (lambda: ctx.naming.of(7), "birth"),  # type: ignore[arg-type]
            ]
            for run, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    run()
                self.assertEqual(caught.exception.field, field)

    def test_a_stored_baseline_settings_snapshot_translates_into_the_contexts_it_opens(self) -> None:
        """The baseline engine's own fields read into a profile and a patch
        a context opens with; a decision refused with its crux
        (`03-design/compat-shim.md` §4)."""
        with self.teistro.context(test_provider=True) as ctx:
            snapshot = {"ayanamsaId": 3, "houseSystem": "placidus", "engineVersion": "1.8.0"}
            translated = ctx.recorded_settings(snapshot)
            self.assertEqual((translated["natal"]["profile"], translated["kp"]["profile"]), ("conformance-baseline", "kp-default"))
            self.assertEqual(translated["natal"]["settings"]["houses"]["placement_system"], "PLACIDUS")
            self.assertEqual((translated["ephemeris"], translated["locale"]), (None, None))
            self.assertEqual([note["field"] for note in translated["notes"]], ["engineVersion"])
            # The same snapshot as its JSON reads the same.
            self.assertEqual(ctx.recorded_settings(json.dumps(snapshot)), translated)
            self.assertEqual(ctx.recorded_settings({"siddhanta": "surya"})["ephemeris"], "SURYA_SIDDHANTA")
            # The translation opens a context as it is.
            natal = translated["natal"]
            with self.teistro.context(test_provider=True, profile=natal["profile"], settings=natal["settings"]) as opened:
                self.assertEqual(opened.profile, "conformance-baseline")
            with self.assertRaises(TeistroError) as caught:
                ctx.recorded_settings({"suryaBija": True})
            refused = caught.exception
            self.assertEqual((refused.status, refused.field, refused.hint), (Status.UNSUPPORTED, "snapshot.suryaBija", "C777"))
            with self.assertRaises(TeistroError) as caught:
                ctx.recorded_settings({"nodeType": "osculating"})
            self.assertEqual(caught.exception.field, "snapshot.nodeType")
            with self.assertRaises(TypeError):
                ctx.recorded_settings([1])  # type: ignore[arg-type]

    def test_any_record_is_answered_by_name_brief_full_or_masked(self) -> None:
        """`record` answers any record entry point as the agent server does:
        in full by default, brief on asking, or the fields a caller names,
        each path checked against the answer's schema
        (`03-design/result-detail.md`, C1260)."""
        sankalpa: SankalpaRequest = {
            "at": 2461055.59375,
            "latitudeDeg": 27.7172,
            "longitudeDeg": 85.324,
            "altitudeM": 1400,
            "utcOffsetSeconds": 20700,
            "ayana": "TROPICAL",
        }
        with self.teistro.context(test_provider=True) as ctx:
            full = ctx.record("almanac.sankalpa", sankalpa)
            self.assertIn("input_hash", full["provenance"])
            self.assertNotIn("detail", full)
            brief = ctx.record("almanac.sankalpa", sankalpa, detail=Detail.BRIEF)
            self.assertEqual(brief["detail"], "brief")
            self.assertEqual(brief["provenance"]["answer_key"], full["provenance"]["answer_key"])
            self.assertNotIn("input_hash", brief["provenance"])
            masked = ctx.record("almanac.sankalpa", sankalpa, fields=["tithi"])
            self.assertEqual(masked["value"], {"tithi": full["value"]["tithi"]})
            self.assertEqual(masked["fields"], ["tithi"])
            # A record that seals nothing answers its value alone.
            converted = ctx.record(
                "calendar.convert",
                {"date": {"year": 2026, "month": 10, "day": 10}, "into": "calendar.BIKRAM_SAMBAT"},
                fields=["weekday"],
            )
            self.assertEqual(converted, {"weekday": "SATURDAY"})
            for name, fields, detail, field in [
                ("almanac.sankalpa", ["tithi", "tithii"], Detail.FULL, "fields[1]"),
                ("almanac.sankalpa", ["tithi"], Detail.BRIEF, "fields_json"),
                ("calendar.nothing", None, Detail.FULL, "name"),
            ]:
                with self.assertRaises(TeistroError) as caught:
                    ctx.record(name, sankalpa, detail=detail, fields=fields)  # type: ignore[call-overload]
                self.assertEqual(
                    (caught.exception.status, caught.exception.field), (Status.INVALID_ARG, field)
                )
            with self.assertRaises(TypeError):
                ctx.record("almanac.sankalpa", sankalpa, fields="tithi")

    def test_a_rule_set_the_sdk_ships_whole_is_asked_by_its_name(self) -> None:
        """`"BASELINE"` names every reading the baseline engine takes, and
        answers as the record it stands for spelt out: numerology's by its
        values, the prashna's by the rules its answer echoes, asked back."""
        from datetime import date

        from teistro import NumerologyRules, PrashnaRequest, TeistroError

        observer = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        at: dict[str, Any] = {"place": observer, "utc_offset_seconds": 20700}
        instant = 2447995.4895833335
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            spelt: NumerologyRules = {
                "masters": "ELEVEN_TWENTY_TWO_THIRTY_THREE",
                "nameReduction": "WHOLE",
                "chaldeanCompound": "LETTER_TOTAL",
                "birthReduction": "DIGIT_SUM",
                "nonLatin": "SKIP",
            }
            named = ctx.numerology.profile("Henry Elder", date(1872, 1, 17), "BASELINE")
            self.assertEqual(named, ctx.numerology.profile("Henry Elder", date(1872, 1, 17), spelt))
            self.assertIsNotNone(named.baseline)

            asked: PrashnaRequest = {"question": {"house": 7}, "rules": "BASELINE"}
            by_name = ctx.chart.found(instant=instant, prashna=asked, **at).prashna
            assert by_name is not None
            self.assertEqual(by_name.rules["timing"], "BASELINE")
            self.assertIsNotNone(by_name.score)
            spelled = ctx.chart.found(
                instant=instant, prashna={"question": {"house": 7}, "rules": by_name.rules}, **at
            ).prashna
            self.assertEqual(by_name, spelled)
            wrong: Any = {"rules": "BASE"}
            with self.assertRaises(TeistroError) as caught:
                ctx.chart.found(instant=instant, prashna=wrong, **at)
            self.assertEqual(caught.exception.field, "prashna.rules")

    def test_a_provenance_carries_its_answer_key(self) -> None:
        """The key a stored answer is reused under crosses on the
        provenance, and is the SHA-256 of the canonical JSON of the fields
        `serial-and-the-envelope.md` §3 names."""
        import hashlib

        place = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        chart = self.ctx.chart.found_many(instants=[2451545.0, 2451546.0], place=place, utc_offset_seconds=20700)
        key = chart.provenance.answer_key
        self.assertRegex(key, r"^[0-9a-f]{64}$")
        again = self.ctx.chart.found_many(instants=[2451545.0, 2451546.0], place=place, utc_offset_seconds=20700)
        self.assertEqual(again.provenance.answer_key, key)
        self.assertEqual(chart.at(1).provenance.answer_key, key, "a member keeps the batch's key")
        raw = json.loads(chart.provenance_json)
        provider = raw["provider"]
        fields = {
            "sdk_version": raw["sdk_version"],
            "calculation_version": raw["calculation_version"],
            "catalogue_version": raw["catalogue_version"],
            "settings_hash": raw["settings_hash"],
            "input_hash": raw["input_hash"],
            "provider": {k: provider[k] for k in ("name", "version", "data_version", "data_hashes", "tier")},
            "packs": raw["packs"],
        }
        canonical = json.dumps(fields, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
        self.assertEqual(hashlib.sha256(canonical.encode()).hexdigest(), key)
        self.assertEqual(raw["answer_key"], key)

    def test_a_chart_carries_its_avakahada_whose_syllable_names_the_birth_pada(self) -> None:
        """The avakahada crosses whole, and its syllable names the child
        back to the Moon's own star and pada (C297): read as a name, in
        either script, the birth syllable is the birth pada. `None` unless
        asked; a tropical chart refuses it by name (`03-design/matching.md`)."""
        from teistro import Avakahada

        kathmandu: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)),
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=2451545.0, **kathmandu).avakahada)
            padas = set()
            for step in range(28):
                read = ctx.chart.found(instant=2451545.0 + step * 0.83, avakahada=True, **kathmandu).avakahada
                assert isinstance(read, Avakahada)
                named = ctx.matching.naam(read.syllable.devanagari, read.syllable.devanagari).bride
                self.assertEqual(
                    (named.cell, named.nakshatra, named.quarter, named.varga),
                    (read.syllable.cell, read.nakshatra, read.pada, read.syllable.varga),
                    read.syllable.devanagari,
                )
                latin = ctx.matching.naam(read.syllable.iast, read.syllable.iast, {"name": {"latin": "IAST"}})
                self.assertEqual(latin.bride, named, read.syllable.iast)
                padas.add((read.nakshatra, read.pada))
                # The ghata Moon is Muhurta Chintamani's count from the
                # Moon's own sign (C758).
                counts = (1, 5, 9, 2, 6, 10, 3, 7, 4, 8, 11, 12)
                self.assertEqual(read.ghata.chandra, Rashi((read.rashi + counts[read.rashi] - 1) % 12))
                self.assertIsInstance(read.ghata.tithi, TithiClass)
                # The paya by star is the Vishwavidyalaya Panchang's four
                # runs (C1106); by house it is read from the lagna (C1105).
                star = int(read.nakshatra)
                by_star = "RAJATA" if 5 <= star <= 16 else "SUVARNA" if 17 <= star <= 23 else "LOHA" if 2 <= star <= 4 else "TAMRA"
                self.assertEqual(read.paya_by_nakshatra.full_key, f"paya.{by_star}")
                self.assertIsInstance(read.paya_by_house, Paya)
            self.assertGreater(len(padas), 20)
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN, profile="western-tropical-default") as western:
            with self.assertRaises(TeistroError) as caught:
                western.chart.found(instant=2451545.0, avakahada=True, **kathmandu)
            self.assertEqual(caught.exception.field, "avakahada")

    def test_a_chart_carries_its_moment_the_eclipse_its_place_sees(self) -> None:
        """The moment crosses whole: the rising sign's edges bound the
        instant, and the lunar eclipse of 2025 March 14, seen from New York,
        is the instant's and not a day later's (C378). `None` unless asked."""
        from teistro import BirthEclipse, Moment, MomentEclipse

        new_york: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(40.71), longitude_deg=Longitude(-74.0), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        eclipse = 2460748.7908
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=eclipse, **new_york).moment)
            batch = ctx.chart.found_many(instants=[eclipse, eclipse + 1], moment=True, **new_york)
            during, after = batch.at(0).moment, batch.at(1).moment
            for moment, instant in ((during, eclipse), (after, eclipse + 1)):
                assert isinstance(moment, Moment)
                rose, sets = moment.rising.rose, moment.rising.sets
                assert rose is not None and sets is not None
                self.assertTrue(rose <= instant < sets)
            assert during is not None and after is not None
            self.assertIs(during.eclipse.kind, BirthEclipse.LUNAR)
            assert during.eclipse.greatest is not None
            self.assertLess(abs(during.eclipse.greatest - eclipse), 0.1)
            self.assertEqual(after.eclipse, MomentEclipse(kind=BirthEclipse.NONE, greatest=None))

    def test_a_chart_carries_its_synastry_with_a_partner(self) -> None:
        """A synastry crosses whole on King George V and Queen Mary (Leo,
        *How to Judge a Nativity*, p. 130): the recast's closest contacts,
        the lagna left out on request, a batch the charts one at a time,
        and refusals named in the record (`03-design/western-synastry.md`)."""
        from teistro import NatalPoint, SynastryPartner, SynastryRequest, WesternAspect

        george: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5045), longitude_deg=Longitude(-0.1366), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2402390.554166667
        mary: SynastryPartner = {
            "instant": 2403113.499305556,
            "observer": Observer(latitude_deg=Latitude(51.5058), longitude_deg=Longitude(-0.1878), altitude_m=Altitude(0)),
        }
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=birth, **george).synastry)

            rows = ctx.chart.found(instant=birth, outer_planets=True, synastry={"partner": mary}, **george).synastry
            assert rows is not None
            mars = NatalPoint("GRAHA", Graha.MARS)
            for first, aspect, second, from_exact_deg in (
                (mars, WesternAspect.OPPOSITION, NatalPoint("LAGNA"), 0.32),
                (mars, WesternAspect.SEXTILE, NatalPoint("GRAHA", Graha.SUN), 0.39),
                (NatalPoint("GRAHA", Graha.PLUTO), WesternAspect.CONJUNCTION, NatalPoint("GRAHA", Graha.PLUTO), 1.69),
            ):
                row = next(row for row in rows if (row.first, row.aspect, row.second) == (first, aspect, second))
                self.assertAlmostEqual(row.from_exact_deg, from_exact_deg, delta=0.01)
            self.assertTrue(all(row.from_exact_deg <= row.orb_deg for row in rows))
            self.assertEqual([row.from_exact_deg for row in rows], sorted(row.from_exact_deg for row in rows))

            without = ctx.chart.found(instant=birth, synastry={"partner": mary, "lagna": False}, **george).synastry
            assert without is not None
            self.assertTrue(all(row.first.graha is not None and row.second.graha is not None for row in without))

            instants = [birth, birth - 3000.25]
            asked: SynastryRequest = {"partner": mary, "aspects": [WesternAspect.SEXTILE, "OPPOSITION"]}
            batch = ctx.chart.found_many(instants=instants, synastry=asked, **george)
            for k, instant in enumerate(instants):
                self.assertEqual(
                    batch.at(k).synastry,
                    ctx.chart.found(instant=instant, synastry=asked, **george).synastry,
                )

            # The parallels across: none unless asked, then the recast's
            # closest (Uranus with Uranus, 0.05°) and a contrary pair.
            self.assertIsNone(ctx.chart.found(instant=birth, synastry={"partner": mary}, **george).synastry_parallels)
            level: SynastryRequest = {"partner": mary, "parallels": {}}
            parallels = ctx.chart.found(instant=birth, outer_planets=True, synastry=level, **george).synastry_parallels
            assert parallels is not None
            uranus = NatalPoint("GRAHA", Graha.URANUS)
            self.assertEqual((parallels[0].first, parallels[0].second), (uranus, uranus))
            self.assertAlmostEqual(parallels[0].apart_deg, 0.049, delta=0.005)
            self.assertTrue(any(row.contrary and row.apart_deg < 0.95 for row in parallels))
            self.assertTrue(all(row.apart_deg <= row.orb_deg == 1 for row in parallels))
            self.assertEqual([row.apart_deg for row in parallels], sorted(row.apart_deg for row in parallels))
            narrow: SynastryRequest = {"partner": mary, "parallels": {"orbDeg": 0.000001}}
            self.assertEqual(ctx.chart.found(instant=birth, synastry=narrow, **george).synastry_parallels, ())

            # The antiscia across: none unless asked, then the recast's
            # seven under Lilly's moieties, closest first (Saturn's
            # antiscion on Jupiter, 0.09°).
            self.assertIsNone(ctx.chart.found(instant=birth, synastry={"partner": mary}, **george).synastry_antiscia)
            mirrored: SynastryRequest = {"partner": mary, "antiscia": {}}
            reflected = ctx.chart.found(instant=birth, synastry=mirrored, **george).synastry_antiscia
            assert reflected is not None
            self.assertEqual(
                [(row.first, row.second, row.contrary) for row in reflected],
                [
                    (Graha.SATURN, Graha.JUPITER, False),
                    (Graha.SATURN, Graha.MOON, False),
                    (Graha.MERCURY, Graha.MARS, False),
                    (Graha.MARS, Graha.SATURN, True),
                    (Graha.VENUS, Graha.MARS, False),
                    (Graha.MARS, Graha.MERCURY, False),
                    (Graha.MARS, Graha.SUN, False),
                ],
            )
            self.assertAlmostEqual(reflected[0].apart_deg, 0.089, delta=0.005)
            refusals: list[tuple[Any, str]] = [
                ({"partner": {**mary, "born": "London"}}, "synastry.partner.born"),
                ({"partner": mary, "zodiac": "SIDEREAL"}, "synastry.zodiac"),
                ({"partner": mary, "orbs": {"model": "MOIETIES", "orbs": [{"graha": Graha.SUN, "orbDeg": 17}]}}, "synastry.lagna"),
                ({"lagna": False}, "synastry.partner"),
                ({"partner": mary, "parallels": {"orbDeg": 11}}, "synastry.parallels.orbDeg"),
                (
                    {"partner": mary, "antiscia": {"orbs": {"model": "BY_ASPECT", "orbs": [{"aspect": WesternAspect.TRINE, "orbDeg": 3}]}}},
                    "synastry.antiscia.orbs.orbs",
                ),
                ([], "synastry"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, synastry=request, **george)
                self.assertEqual(caught.exception.field, field)

    def test_a_synastry_reads_the_equal_distances_and_makes_the_composite_and_davison(self) -> None:
        """The composite and the Davison birth cross on King George V and
        Queen Mary against the SDK test's Moshier recast; the Davison birth
        founds a chart as a birth does (`03-design/western-composites.md`)."""
        from teistro import Composite, DavisonBirth, SynastryPartner, SynastryRequest

        george: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5045), longitude_deg=Longitude(-0.1366), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2402390.554166667
        mary: SynastryPartner = {
            "instant": 2403113.499305556,
            "observer": Observer(latitude_deg=Latitude(51.5058), longitude_deg=Longitude(-0.1878), altitude_m=Altitude(0)),
        }

        def near(a: float, b: float) -> bool:
            return abs((a - b + 540.0) % 360.0 - 180.0) < 0.01

        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            plain = ctx.chart.found(instant=birth, outer_planets=True, synastry={"partner": mary}, **george)
            self.assertIsNone(plain.synastry_composite)
            self.assertIsNone(plain.synastry_davison)

            asked: SynastryRequest = {"partner": mary, "composite": True, "davison": True}
            chart = ctx.chart.found(instant=birth, outer_planets=True, synastry=asked, **george)
            composite = chart.synastry_composite
            assert isinstance(composite, Composite)
            self.assertEqual(len(composite.planets), 10)
            for graha, longitude in [(Graha.SUN, 68.8193), (Graha.MOON, 259.7289), (Graha.MARS, 130.5171), (Graha.PLUTO, 44.2555)]:
                at = next(one for one in composite.planets if one.graha == graha)
                self.assertTrue(near(at.longitude_deg, longitude), f"{graha} {at.longitude_deg}")
            self.assertTrue(near(composite.midheaven_deg, 258.1797), composite.midheaven_deg)
            self.assertTrue(near(composite.lagna_deg, 334.007), composite.lagna_deg)
            self.assertFalse(composite.lagna_turned)
            # Its Placidus cusps, the near midpoints of the two charts', the
            # first and tenth its lagna and midheaven.
            assert composite.cusps_deg is not None
            self.assertEqual(len(composite.cusps_deg), 12)
            self.assertTrue(near(composite.cusps_deg[2], 57.8601), composite.cusps_deg[2])
            self.assertEqual((composite.cusps_deg[0], composite.cusps_deg[9]), (composite.lagna_deg, composite.midheaven_deg))
            # Cusps are one chart's, so a synastry's antiscia refuses them.
            with self.assertRaises(TeistroError) as caught:
                ctx.chart.found(instant=birth, synastry={"partner": mary, "antiscia": {"cusps": {}}}, **george)
            self.assertEqual(caught.exception.field, "synastry.antiscia.cusps")

            davison = chart.synastry_davison
            assert isinstance(davison, DavisonBirth)
            self.assertAlmostEqual(davison.instant, 2402752.026736111, delta=1e-8)
            self.assertAlmostEqual(float(davison.place.longitude_deg), -0.1622, delta=1e-9)
            self.assertEqual(davison.utc_offset_seconds, 0)
            between = ctx.chart.found(
                instant=davison.instant, place=davison.place, utc_offset_seconds=davison.utc_offset_seconds
            )
            mars = next(one for one in between.grahas if one.graha == Graha.MARS)
            self.assertTrue(near(mars.tropical_deg, 20.1267), mars.tropical_deg)

            # The equal distances across: none unless asked, then the SDK
            # test's recast within 1°, her Venus on his Sun and Neptune the
            # closest.
            self.assertIsNone(plain.synastry_midpoints)
            level: SynastryRequest = {"partner": mary, "midpoints": {"orbDeg": 1}}
            equal = ctx.chart.found(instant=birth, outer_planets=True, synastry=level, **george).synastry_midpoints
            assert equal is not None
            self.assertEqual(len(equal), 10)
            self.assertEqual(
                (equal[0].first, equal[0].second, equal[0].middle, equal[0].partners_pair, equal[0].far),
                (Graha.SUN, Graha.NEPTUNE, Graha.VENUS, True, False),
            )
            self.assertAlmostEqual(equal[0].from_axis_deg, 0.14, delta=0.01)

            refusals: list[tuple[Any, str]] = [
                ({"partner": mary, "midpoints": {"orbDeg": 11}}, "synastry.midpoints.orbDeg"),
                ({"partner": mary, "composite": "yes"}, "synastry.composite"),
                ({"partner": mary, "davison": 1}, "synastry.davison"),
            ]
            for request, field in refusals:
                with self.assertRaises(TeistroError) as caught:
                    ctx.chart.found(instant=birth, synastry=request, **george)
                self.assertEqual(caught.exception.field, field)

    def test_a_chart_carries_the_outer_planets_when_asked(self) -> None:
        """The outer planets cross when asked: none unless `outer_planets`,
        then Uranus, Neptune and Pluto in the grahas' shape with the nine
        unmoved, a progression's later charts carrying them, and Leo's
        progressed Moon quincunx Uranus in April 1907 (p. 41)
        (`03-design/western-outer-planets.md`)."""
        from teistro import NatalPoint, ProgressionContacts

        london: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(51.5), longitude_deg=Longitude(0), altitude_m=Altitude(0)),
            "utc_offset_seconds": 0,
        }
        birth = 2400629.742361111
        with self.teistro.context(profile="western-tropical-default", ephemeris=Ephemeris.BUILTIN) as ctx:
            bare = ctx.chart.found(instant=birth, **london)
            self.assertEqual(bare.outer, [])
            asked = ctx.chart.found(instant=birth, outer_planets=True, **london)
            self.assertEqual([at.graha for at in asked.outer], [Graha.URANUS, Graha.NEPTUNE, Graha.PLUTO])
            self.assertEqual(asked.grahas, bare.grahas, "the nine are unmoved")
            for placed in asked.outer:
                self.assertGreater(placed.distance_au, 15)
                self.assertIn(placed.house.bhava, range(1, 13))

            at = birth + 46 * 365.242189
            later = ctx.chart.found(instant=birth, outer_planets=True, progressions={"at": at}, **london).progressions
            assert later is not None and later.progressed is not None and later.directed is not None
            self.assertEqual(len(later.progressed.grahas), 12)
            self.assertEqual(len(later.directed.planets), 12)
            self.assertIs(later.progressed.grahas[11].graha, Graha.PLUTO)

            contacts: ProgressionContacts = {
                "from": 2417484.5,
                "to": 2417941.5,
                "grahas": ["MOON"],
                "points": [Graha.URANUS],
            }
            found = ctx.chart.found(
                instant=birth, outer_planets=True, progressions={"contacts": contacts}, **london
            ).progressions
            assert found is not None and found.contacts is not None
            (contact,) = found.contacts
            self.assertEqual((contact.to, contact.angle), (NatalPoint("GRAHA", Graha.URANUS), 150))
            self.assertTrue(2417635.5 <= contact.life < 2417696.5, f"{contact.life}: March or April 1907")
            with self.assertRaises(TeistroError):
                ctx.chart.found(instant=birth, progressions={"contacts": contacts}, **london)

    def test_a_chart_carries_its_lots(self) -> None:
        """Valens's lots cross whole, members resolved: the sect and the rules
        read back and handed back as a request, all fourteen in the
        catalogue's order, Fortune where its formula puts it and Daimon its
        mirror in the ascendant, a batch the charts one at a time, and a
        refusal named in the record (`03-design/hellenistic-lots.md`)."""
        from teistro import FortuneRule, Lot, LotRequest, LotRules, Sect, SectRule

        kathmandu: dict[str, Any] = {
            "place": Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(0)),
            "utc_offset_seconds": 20700,
        }
        instants = [2460676.5, 2460676.75]

        def apart(one: float, other: float) -> float:
            return min((one - other) % 360, (other - one) % 360)

        with self.teistro.context(profile="conformance-baseline", ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.chart.found(instant=instants[0], **kathmandu).lots)
            for instant in instants:
                chart = ctx.chart.found(instant=instant, lots={}, fortitudes={}, **kathmandu)
                read = chart.lots
                assert read is not None and chart.fortitudes is not None
                self.assertEqual(read.request, LotRules(SectRule.HORIZON, FortuneRule.REVERSED_BY_NIGHT))
                self.assertEqual(read.fortune_reversed, read.sect is Sect.NIGHT)
                self.assertEqual([placed.lot for placed in read.lots], list(Lot))
                at = {placed.lot: placed.place.longitude_deg for placed in read.lots}
                longitude = {own.planet: own.longitude_deg for own in chart.fortitudes.dignities.planets}
                ascendant = chart.fortitudes.sky.ascendant_deg
                start, end = (Graha.MOON, Graha.SUN) if read.fortune_reversed else (Graha.SUN, Graha.MOON)
                fortune = (ascendant + longitude[end] - longitude[start]) % 360
                self.assertLess(apart(at[Lot.FORTUNE], fortune), 1e-9)
                self.assertLess(apart(at[Lot.DAIMON], 2 * ascendant - fortune), 1e-9, "Daimon mirrors Fortune")
                for placed in read.lots:
                    self.assertTrue(0 <= placed.place.longitude_deg < 360)
                    self.assertIn(placed.place.house, range(1, 13))

                # The answer's rules are a request as they stand.
                fed_back = ctx.chart.found(instant=instant, lots=read.request, **kathmandu)
                self.assertEqual(fed_back.lots, read)

            asked: LotRequest = {"sectRule": SectRule.DAYLIGHT, "fortune": FortuneRule.REVERSED_WHILE_MOON_UP}
            other = ctx.chart.found(instant=instants[0], lots=asked, **kathmandu).lots
            assert other is not None
            self.assertEqual(other.request, LotRules(SectRule.DAYLIGHT, FortuneRule.REVERSED_WHILE_MOON_UP))

            batch = ctx.chart.found_many(instants=instants, lots={}, **kathmandu)
            for k, instant in enumerate(instants):
                self.assertEqual(batch.at(k).lots, ctx.chart.found(instant=instant, lots={}, **kathmandu).lots)

            refusals: list[tuple[dict[str, Any], str]] = [
                ({"lots": {"fortuna": "DAY_AND_NIGHT"}}, "lots.fortuna"),
                ({"lots": {"fortune": "REVERSED"}}, "lots.fortune"),
            ]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.chart.found(instant=instants[0], **bad, **kathmandu)
                self.assertEqual(refused.exception.field, field)

    def test_an_almanac_carries_the_muhurta_search_it_was_asked_for(self) -> None:
        """A muhurta search crosses beside the days it judged
        (`03-design/muhurta-at-the-boundary.md`): its clauses a class a kind,
        members resolved, its days the almanac's own, and a clause it gives
        handed straight back as a bar (§2.5)."""
        from teistro import (
            ChoghadiyaClause,
            MuhurtaAnswer,
            MuhurtaRequest,
            NakshatraClause,
            TarabalaClause,
            date,
        )
        from teistro.catalogue import BlackoutKind, Calendar, Choghadiya, Nakshatra, Rashi

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        days: dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2026, 11, 25),
            "to_date": date(Calendar.GREGORIAN, 2026, 12, 3),
            "place": observer,
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            plain = ctx.almanac.of(**days)
            self.assertIsNone(plain.muhurta)
            asked: MuhurtaRequest = {
                "rules": "RAMAN_MARRIAGE",
                "native": {"star": Nakshatra.ROHINI, "moonSign": "rashi.TAURUS", "lagna": Rashi.LEO},
                "daysWithWindows": 9,
                "most": 1000,
            }
            almanac = ctx.almanac.of(**days, muhurta=asked)
            answer = almanac.muhurta
            assert answer is not None
            self.assertIsInstance(answer, MuhurtaAnswer)
            self.assertTrue(answer.windows)
            self.assertEqual(answer.ranking, "TEXTS")
            # The days are the ones asked without a search.
            for k in range(len(plain)):
                self.assertEqual(almanac.at(k).provenance.content_hash, plain.at(k).provenance.content_hash)
            kinds = [clause.kind for window in answer.windows for clause in window.clauses]
            self.assertTrue(all(isinstance(k.nakshatra, Nakshatra) for k in kinds if isinstance(k, NakshatraClause)))
            self.assertTrue(any(isinstance(k, TarabalaClause) for k in kinds), "the native is read")
            knobs = {c.knob for c in answer.provenance.applied_conventions}
            self.assertLessEqual({"muhurta.asta", "muhurta.zodiacAt"}, knobs)

            # Asked, each window says why it is good (SR-154), and every item
            # renders from the pack with no warning; not asked, none.
            self.assertEqual(answer.reasons, ())
            why = ctx.almanac.of(**days, muhurta={**asked, "reasons": True}).muhurta
            assert why is not None
            self.assertEqual(len(why.reasons), len(why.windows))
            for window, said in zip(why.windows, why.reasons):
                self.assertEqual(said.line.intent, "sdk.voice.muhurta.line")
                for reason in said.reasons:
                    self.assertEqual(reason.clause is None, reason.side == "AVOIDED", reason.intent)
                    if reason.clause is not None:
                        self.assertLess(reason.clause, len(window.clauses))
                for intent, params in [(said.line.intent, said.line.params), *((r.intent, r.params) for r in said.reasons)]:
                    rendered = ctx.intl.render(intent, params)
                    self.assertFalse(rendered.is_fallback, intent)
                    self.assertEqual(rendered.warning_count, 0, intent)
                    self.assertNotIn("{", rendered.text, intent)

            # A clause answered is a bar a request may name, as it was read.
            amrit = next(k for k in kinds if isinstance(k, ChoghadiyaClause) and k.choghadiya == Choghadiya.AMRIT)
            rules: ActivityRules = {
                "day": {
                    "tithis": {"best": [], "middling": [], "rejected": [], "otherwise": "MIDDLING"},
                    "nakshatras": {"best": [], "middling": [], "rejected": [], "otherwise": "MIDDLING"},
                    "yogas": {"best": [], "middling": [], "rejected": [], "otherwise": "MIDDLING"},
                    "karanas": {"best": [], "middling": [], "rejected": [], "otherwise": "MIDDLING"},
                    "varas": {"best": [], "middling": [], "rejected": [], "otherwise": "MIDDLING"},
                    "chandrabala": {"avoid": []},
                },
                "months": {"reckoning": "ANY"},
                "lagnas": {"best": [], "middling": [], "rejected": [], "otherwise": "MIDDLING"},
                "padas": [],
                "heeds": [],
                "bars": [amrit],
                "unjudged": [],
                "baseline": None,
            }
            one_day = {**days, "to_date": days["from_date"]}
            barred = ctx.almanac.of(**one_day, muhurta={"rules": rules, "daysWithWindows": 1, "most": 100000}).muhurta
            assert barred is not None
            struck = [window for window in barred.windows if window.barred_by]
            self.assertTrue(struck, "the bar read back strikes the windows it names")
            self.assertTrue(all(window.barred_by == (amrit,) for window in struck))

            # A closed day names its blackouts as members, and a request
            # takes one in either spelling: 1 June 2026 is in Jyeshtha's
            # adhika month.
            june = date(Calendar.GREGORIAN, 2026, 6, 1)

            def closed_by(muhurta: MuhurtaRequest) -> tuple[BlackoutKind, ...]:
                found = ctx.almanac.of(**{**days, "from_date": june, "to_date": june}, muhurta=muhurta).muhurta
                assert found is not None
                return found.closed[0].by

            self.assertIn(BlackoutKind.ADHIKA_MASA, closed_by({"rules": "RAMAN_MARRIAGE"}))
            for heed in (BlackoutKind.ADHIKA_MASA, "ADHIKA_MASA"):
                heeding: ActivityRules = {**rules, "bars": [], "heeds": [heed]}
                self.assertEqual(closed_by({"rules": heeding}), (BlackoutKind.ADHIKA_MASA,))

            refusals: list[tuple[MuhurtaRequest, str]] = [
                ({"rules": "RAMAN"}, "muhurta.rules"),  # type: ignore[typeddict-item]
                ({"rules": "RAMAN_MARRIAGE", "most": 0}, "muhurta.most"),
            ]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.almanac.of(**days, muhurta=bad)
                self.assertEqual(refused.exception.field, field)
            with self.assertRaises(TeistroError) as refused:
                ctx.almanac.of(**days, muhurta="RAMAN_MARRIAGE")  # type: ignore[arg-type]
            self.assertEqual(refused.exception.field, "muhurta")

            # A rite beyond marriage, by name: its unwanted placements come
            # back typed, with their house and grahas as members, and the
            # 8th the thread ceremony says must be empty bars as itself.
            from teistro import UnwantedPlacementClause
            from teistro.catalogue import Graha

            thread = ctx.almanac.of(
                **days, muhurta={"rules": "RAMAN_UPANAYANA", "daysWithWindows": 9, "most": 1000}
            ).muhurta
            assert thread is not None
            placed = [c.kind for w in thread.windows for c in w.clauses if isinstance(c.kind, UnwantedPlacementClause)]
            self.assertTrue(placed)
            self.assertTrue(all(1 <= p.house <= 12 and all(isinstance(g, Graha) for g in p.by) for p in placed))
            barring = [b for w in thread.windows for b in w.barred_by if isinstance(b, UnwantedPlacementClause)]
            self.assertTrue(all(b.house == 8 for b in barring))
            nowhere: ActivityRules = {**rules, "unwanted": [{"grahas": ["MARS"], "houses": [13]}]}
            with self.assertRaises(TeistroError) as refused:
                ctx.almanac.of(**days, muhurta={"rules": nowhere})
            self.assertEqual(refused.exception.field, "muhurta.rules.unwanted[0].houses")

    def test_an_almanac_carries_the_lunar_years_it_was_asked_for(self) -> None:
        """The lunar years cross beside the days they hold
        (`03-design/calendar-indian-lunisolar.md` §10): members as members,
        abutting, frozen, and the days the almanac's own."""
        import dataclasses

        from teistro import LunarYears, date
        from teistro.catalogue import Calendar, Samvatsara

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        # Across Chaitra Shukla Pratipada of VS 2083, 19 March 2026.
        days: dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2026, 3, 10),
            "to_date": date(Calendar.GREGORIAN, 2026, 4, 10),
            "place": observer,
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            plain = ctx.almanac.of(**days)
            self.assertIsNone(plain.years)
            almanac = ctx.almanac.of(**days, years=True)
            answer = almanac.years
            assert answer is not None
            self.assertIsInstance(answer, LunarYears)
            years = answer.value
            self.assertEqual([y.samvatsara for y in years], [Samvatsara.SIDDHARTHI, Samvatsara.RAUDRA])
            self.assertEqual([y.vikrama for y in years], [2082, 2083])
            self.assertEqual([y.count for y in years], ["BARHASPATYA", "BARHASPATYA"])
            self.assertEqual(years[0].ended, years[1].began)
            self.assertLess(years[1].opened, years[1].began)
            self.assertIsInstance(years[1].jovian[0].member, Samvatsara)
            # Thursday 19 March 2026 opened VS 2083: Jupiter is raja
            # (`03-design/year-rulers.md`).
            raja = years[1].rulers[0]
            self.assertEqual(
                (raja.office, raja.readings[0].rule, raja.lord),
                (YearOffice.RAJA, RulerDayRule.SUNRISE, Graha.JUPITER),
            )
            with self.assertRaises(dataclasses.FrozenInstanceError):
                years[0].vikrama = 0  # type: ignore[misc]
            self.assertTrue(answer.provenance.content_hash)
            for k in range(len(plain)):
                self.assertEqual(almanac.at(k).provenance.content_hash, plain.at(k).provenance.content_hash)

    def test_an_almanac_carries_the_eclipses_it_was_asked_for(self) -> None:
        """The eclipses cross beside the days they fall in
        (`03-design/eclipses.md` §5): frozen, their kinds bare keys, each
        with how the almanac's place sees it, and the shadow knob moving
        the umbra."""
        import dataclasses

        from teistro import Eclipses, date
        from teistro.catalogue import Calendar

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        # September 2025 at Kathmandu: the total lunar eclipse of the 7th,
        # seen whole near midnight, and the partial solar eclipse of the
        # 21st over the South Pacific, which Nepal does not see.
        days: dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2025, 9, 1),
            "to_date": date(Calendar.GREGORIAN, 2025, 9, 30),
            "place": observer,
            "utc_offset_seconds": 20700,
        }

        def asked(settings: Optional[dict[str, Any]] = None) -> tuple[Eclipses, Optional[Eclipses]]:
            with self.teistro.context(ephemeris=Ephemeris.BUILTIN, settings=settings) as ctx:
                found = ctx.almanac.of(**days, eclipses=True).eclipses
                assert found is not None
                return found, ctx.almanac.of(**days).eclipses

        answer, plain = asked()
        self.assertIsNone(plain)
        self.assertIsInstance(answer, Eclipses)
        self.assertEqual([e.eclipse.kind for e in answer.value.lunar], [LunarEclipseKind.TOTAL])
        self.assertEqual([e.eclipse.kind for e in answer.value.solar], [SolarEclipseKind.PARTIAL])
        lunar = answer.value.lunar[0]
        self.assertEqual(lunar.eclipse.shadow, "DANJON")
        u2 = lunar.eclipse.contacts.u2
        assert u2 is not None
        self.assertLess(u2, lunar.eclipse.greatest)
        self.assertGreater(lunar.here.greatest.altitude_deg, 40)
        seen = lunar.here.seen
        assert seen is not None
        self.assertEqual((seen.from_, seen.to), (lunar.here.p1.at, lunar.here.p4.at))
        umbral, u1, u4 = lunar.here.umbral_seen, lunar.here.u1, lunar.here.u4
        assert umbral is not None and u1 is not None and u4 is not None
        self.assertEqual((umbral.from_, umbral.to), (u1.at, u4.at))
        with self.assertRaises(dataclasses.FrozenInstanceError):
            seen.to = 0  # type: ignore[misc]
        # The sutak opens praharas before the umbra is seen and closes as
        # it ends (Dharmasindhu p. 28); the unseen solar eclipse has none.
        vedha = lunar.vedha
        assert vedha is not None
        self.assertLess(vedha.from_, umbral.from_)
        self.assertEqual(vedha.to, umbral.to)
        solar = answer.value.solar[0]
        self.assertTrue(solar.here is None or solar.here.seen is None)
        self.assertIsNone(solar.vedha)
        self.assertIn("eclipse.window", [c.knob for c in answer.provenance.applied_conventions])
        # Seen whole, the greatest eclipse is the largest phase seen; unseen,
        # nothing is, which is a state and not a zero.
        largest = lunar.here.seen_maximum
        self.assertEqual(largest.why, "MAXIMUM")
        self.assertEqual(largest.moment, lunar.here.greatest)
        self.assertEqual(largest.umbral_magnitude, lunar.eclipse.umbral_magnitude)
        if solar.here is not None:
            self.assertEqual(solar.here.seen_maximum, SolarSeenMaximum("NOT_SEEN", None, None, None))

        chauvenet, _ = asked({"panchanga": {"eclipse_shadow": "CHAUVENET"}})
        self.assertEqual(chauvenet.value.lunar[0].eclipse.shadow, "CHAUVENET")
        self.assertGreater(
            chauvenet.value.lunar[0].eclipse.umbral_magnitude, lunar.eclipse.umbral_magnitude
        )
        self.assertNotEqual(chauvenet.provenance.settings_hash, answer.provenance.settings_hash)

    def test_an_eclipse_below_the_horizon_at_its_maximum_answers_the_largest_phase_seen(self) -> None:
        """October and November 2022 at Kathmandu (SR-106): the partial
        solar eclipse of 25 October is greatest 5.7° below the horizon, so
        its largest phase seen is at sunset; the total lunar eclipse of 8
        November rises in totality, so its largest phase seen is at
        moonrise."""
        from teistro import date
        from teistro.catalogue import Calendar

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            found = ctx.almanac.of(
                from_date=date(Calendar.GREGORIAN, 2022, 10, 20),
                to_date=date(Calendar.GREGORIAN, 2022, 11, 10),
                place=observer,
                utc_offset_seconds=20700,
                eclipses=True,
            ).eclipses
        assert found is not None
        solar = found.value.solar[0].here
        assert solar is not None and solar.seen is not None
        self.assertLess(solar.maximum.altitude_deg, -5)
        self.assertAlmostEqual(solar.magnitude, 0.49, delta=0.001)
        sunset = solar.seen_maximum
        assert sunset.moment is not None and sunset.magnitude is not None and sunset.obscuration is not None
        self.assertEqual(sunset.why, "SETTING")
        self.assertEqual(sunset.moment.at, solar.seen.to)
        self.assertAlmostEqual(sunset.magnitude, 0.376, delta=0.002)
        self.assertLess(sunset.obscuration, solar.obscuration)
        lunar = found.value.lunar[0]
        risen = lunar.here.seen_maximum
        assert risen.moment is not None and risen.umbral_magnitude is not None and lunar.here.seen is not None
        self.assertEqual(risen.why, "RISING")
        self.assertEqual(risen.moment.at, lunar.here.seen.from_)
        self.assertTrue(1 < risen.umbral_magnitude < lunar.eclipse.umbral_magnitude)

    def test_an_almanac_carries_each_days_band_from_delta_t(self) -> None:
        """SR-104: asked, a day carries Delta T and the one-sigma band its
        limbs' ends (all of Delta T's) and its rises (a 365th for the Sun)
        take on; far beyond the IERS table the band is Huber's walk."""
        from teistro import date
        from teistro.catalogue import Calendar, DeltaTBand

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )

        def on(year: int) -> dict[str, Any]:
            return {
                "from_date": date(Calendar.GREGORIAN, year, 6, 1),
                "to_date": date(Calendar.GREGORIAN, year, 6, 1),
                "place": observer,
                "utc_offset_seconds": 20700,
            }

        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            self.assertIsNone(ctx.almanac.of(**on(2025)).at(0).uncertainty)
            now = ctx.almanac.of(**on(2025), uncertainty=True).at(0).uncertainty
            assert now is not None
            self.assertEqual(now.band, DeltaTBand.MEASURED)
            self.assertAlmostEqual(now.delta_t_seconds, 69.2, delta=0.2)
            assert now.limbs_seconds is not None
            self.assertLess(now.limbs_seconds, 0.01)
            far = ctx.almanac.of(**on(2100), uncertainty=True).at(0).uncertainty
            assert far is not None and far.limbs_seconds is not None
            assert far.sunrise_seconds is not None and far.moonrise_seconds is not None
            self.assertEqual(far.band, DeltaTBand.HUBER_2000)
            self.assertGreater(far.limbs_seconds, 20.0)
            self.assertLess(far.sunrise_seconds, far.limbs_seconds / 300)
            self.assertLess(far.sunrise_seconds, far.moonrise_seconds)

    def test_an_almanac_carries_each_days_nepal_sambat_date(self) -> None:
        """Each day's Nepal Sambat date crosses beside the days
        (`03-design/calendar-indian-lunisolar.md` §11): one a day, frozen,
        the year turning at Kachhala's first day, and said as the
        committee's page header prints it."""
        import dataclasses

        from teistro import NepalSambatDates, date
        from teistro.catalogue import Calendar, MonthKind, Paksha

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        days: dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2025, 10, 20),
            "to_date": date(Calendar.GREGORIAN, 2025, 10, 23),
            "place": observer,
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(
            profile=PROFILE, locale="ne-Deva-NP", ephemeris=Ephemeris.BUILTIN
        ) as ctx:
            self.assertIsNone(ctx.almanac.of(**days).nepal_sambat)
            almanac = ctx.almanac.of(**days, nepal_sambat=True)
            answer = almanac.nepal_sambat
            assert answer is not None
            self.assertIsInstance(answer, NepalSambatDates)
            # Beside the days, as a flag with its step.
            self.assertIsNone(ctx.almanac.of(**days).sky)
            sky = ctx.almanac.of(**days, sky=True, sky_step_minutes=60).sky
            assert sky is not None
            self.assertEqual(len(sky.value), len(almanac))
            today = sky.value[0]
            self.assertEqual((today.step_minutes, today.sun.state), (60, "CROSSES"))
            noon = [point for point in today.sun.track if point.kind == "TRANSIT"]
            self.assertEqual(len(noon), 1)
            self.assertTrue(40 < noon[0].altitude_deg < 70)
            self.assertTrue(all(point.moon is not None for point in today.moon.track))
            self.assertTrue(all(point.moon is None for point in today.sun.track))
            self.assertEqual(len(answer.value), len(almanac))
            self.assertEqual(
                [(d.year, d.month, d.kind, d.paksha, d.day) for d in answer.value],
                [
                    (1145, 12, MonthKind.NIJA, Paksha.KRISHNA, 14),
                    (1145, 12, MonthKind.NIJA, Paksha.KRISHNA, 15),
                    (1146, 1, MonthKind.NIJA, Paksha.SHUKLA, 1),
                    (1146, 1, MonthKind.NIJA, Paksha.SHUKLA, 2),
                ],
            )
            self.assertEqual(answer.provenance.input_hash, almanac.provenance.input_hash)
            with self.assertRaises(dataclasses.FrozenInstanceError):
                answer.value[0].year = 0  # type: ignore[misc]
            first = answer.value[2]
            said = ctx.intl.messages.sdk.calendar.nepal_sambat_date(
                year=first.year,
                month=first.month,
                kind=first.kind.key,
                paksha=first.paksha.key,
                day=first.day,
            )
            self.assertEqual(said, "ने.सं. ११४६ कछलाथ्व १")

    def test_an_almanac_carries_the_festivals_it_was_asked_for(self) -> None:
        """Festival rules cross beside the days they fall on
        (`03-design/festival-rules.md` §7): dates in this binding's shape,
        the days the almanac's own, a shipped rule replaced by its key with
        members given as members, a day counted from another rule's, and a
        refusal named by the item and field that was wrong."""
        from teistro import EkadashiFast, FestivalAnswer, FestivalDecided, FestivalRequest, date
        from teistro.catalogue import Calendar, Masa, Tithi

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        days: dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2026, 10, 15),
            "to_date": date(Calendar.GREGORIAN, 2026, 11, 10),
            "place": observer,
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            plain = ctx.almanac.of(**days)
            self.assertIsNone(plain.festivals)
            almanac = ctx.almanac.of(**days, festivals={"rules": "DHARMASINDHU"})
            answer = almanac.festivals
            assert answer is not None
            self.assertIsInstance(answer, FestivalAnswer)
            self.assertEqual(
                [o.rule for o in answer.observances],
                [
                    "MAHA_NAVAMI",
                    "VIJAYA_DASHAMI",
                    "DEVI_VISARJAN",
                    "SANKASHTA_CHATURTHI",
                    "KARAKA_CHATURTHI",
                    "LAKSHMI_PUJA",
                    "BALI_PRATIPADA",
                ],
            )
            # A rite at moonrise carries the moonrise and its place (SR-60);
            # a rite of the daylight carries none.
            sankashta = answer.observances[3]
            assert sankashta.moonrise is not None
            self.assertEqual(sankashta.moonrise.place.latitude_deg, 27.7172)
            risen = sankashta.extents[0 if sankashta.choice == "EARLIER" else 1]
            self.assertEqual(sankashta.moonrise.at, risen.window.from_jd)
            self.assertIsNone(answer.observances[1].moonrise)
            dashami = answer.observances[1]
            self.assertEqual((dashami.day.calendar, dashami.day.month), (Calendar.GREGORIAN, 10))
            self.assertEqual(dashami.extents[0].day.calendar, Calendar.GREGORIAN)
            self.assertIn(dashami.decided_by.by, ("GUARD", "OTHERWISE"))
            self.assertEqual(answer.unjudged, ())
            observers = ["EKADASHI_VAISHNAVA", "EKADASHI_SMARTA", "EKADASHI_SMARTA_RENUNCIANT"]
            self.assertEqual([f.rule for f in answer.ekadashis], observers * 2)
            fast = answer.ekadashis[0]
            self.assertIsInstance(fast, EkadashiFast)
            self.assertEqual((fast.tithi, fast.month), (Tithi.SHUKLA_EKADASHI, Masa.ASHWINA))
            self.assertEqual(fast.days[0].calendar, Calendar.GREGORIAN)
            self.assertIn(fast.choice, ("EARLIER", "LATER"))
            self.assertEqual(fast.day, fast.days[0 if fast.choice == "EARLIER" else 1])
            for k in range(len(plain)):
                self.assertEqual(almanac.at(k).provenance.content_hash, plain.at(k).provenance.content_hash)
            self.assertIn("festival.days", {c.knob for c in answer.provenance.applied_conventions})

            # Without the days: founded as only what the rules read, and the
            # same answer to the bit, stamp and all; the blob holds no day.
            self.assertEqual(ctx.almanac.festivals(**days, festivals={"rules": "DHARMASINDHU"}), answer)
            bare = ctx.almanac.of(**days, festivals={"rules": "DHARMASINDHU"}, days=False)
            self.assertEqual((len(bare), bare.festivals), (0, answer))
            self.assertTrue(all(o.margin_seconds >= 0 for o in answer.observances))
            self.assertTrue(answer.ekadashis)
            self.assertTrue(all(f.margin_seconds > 0 for f in answer.ekadashis))
            # Each fast's parana: the day after it, a window kept inside it.
            for fast in answer.ekadashis:
                parana = fast.parana
                assert parana is not None and parana.kept is not None
                self.assertIn(parana.kept.at.part, ("PRATAH", "APARAHNA"))
                self.assertLess(parana.kept.span.from_jd, parana.kept.span.to_jd)
                self.assertIn(parana.kept.from_by, ("WINDOW", "HARI_VASARA", "TITHI_START"))
            # A vrata's parana (§8.7): Shivaratri 2026, inside the 14th
            # within three yamas, then at its end.
            night = ctx.almanac.festivals(
                **{
                    **days,
                    "from_date": date(Calendar.GREGORIAN, 2026, 2, 10),
                    "to_date": date(Calendar.GREGORIAN, 2026, 2, 20),
                },
                festivals={"rules": "DHARMASINDHU"},
            )
            shivaratri = next(o for o in night.observances if o.rule == "SHIVARATRI")
            within, at_end = shivaratri.parana
            self.assertEqual((within.reading.kind, within.reading.yamas), ("WITHIN", 3))
            self.assertEqual(within.day.day, shivaratri.day.day + 1)
            assert within.to_jd is not None
            self.assertLess(within.from_jd, within.to_jd)
            self.assertEqual((within.from_by, at_end.reading.kind, at_end.to_jd), ("SUNRISE", "TITHI_END", None))
            # The Navaratri's close (§8.7): October 2025, the meal after the
            # Devi's visarjana by the text, at the 10th's first daylight by
            # the Nirnayasindhu.
            october = ctx.almanac.festivals(
                **{
                    **days,
                    "from_date": date(Calendar.GREGORIAN, 2025, 9, 26),
                    "to_date": date(Calendar.GREGORIAN, 2025, 10, 6),
                },
                festivals={"rules": "DHARMASINDHU"},
            )
            navami = next(o for o in october.observances if o.rule == "MAHA_NAVAMI")
            visarjana = next(o for o in october.observances if o.rule == "DEVI_VISARJAN")
            after_rite, on_the_tenth = navami.parana
            self.assertEqual(
                (after_rite.reading.kind, after_rite.reading.rite, after_rite.reading.remnant, on_the_tenth.reading.kind),
                ("AFTER_RITE", "DEVI_VISARJAN", 0, "NEXT_TITHI"),
            )
            self.assertEqual((after_rite.day, after_rite.from_by), (visarjana.day, "RITE"))
            # The parana's nakshatra bar (C700): Kathmandu, 7 July 2025, the
            # meal held past Anuradha's first quarter, which ends at 05:36.
            smarta: EkadashiRule = {
                "key": "EKADASHI_SMARTA",
                "source": "",
                "vedha": "SUNRISE",
                "table": {
                    "pure": {"eleventh": "EARLIER", "twelfth": "EARLIER", "both": "LATER", "neither": "EARLIER"},
                    "pierced": {"eleventh": "EARLIER", "twelfth": "LATER", "both": "LATER", "neither": "EARLIER"},
                },
                "parana": {"at": [{"window": "PART", "part": "PRATAH"}], "hariVasara": True,
                    "bars": [
                        {"tithi": "SHUKLA_EKADASHI", "month": "ASHADHA", "nakshatra": "ANURADHA", "portion": {"parts": 4, "which": 1}}
                    ],
                },
            }
            july = ctx.almanac.festivals(
                **{
                    **days,
                    "from_date": date(Calendar.GREGORIAN, 2025, 7, 1),
                    "to_date": date(Calendar.GREGORIAN, 2025, 7, 10),
                },
                festivals={"rules": [smarta]},
            )
            shayani = july.ekadashis[0].parana
            assert shayani is not None and shayani.barred is not None and shayani.kept is not None
            self.assertEqual(shayani.barred.bar, NakshatraBar(Tithi.SHUKLA_EKADASHI, Masa.ASHADHA, Nakshatra.ANURADHA, 4, 1))
            self.assertFalse(shayani.barred.set_aside)
            self.assertEqual((shayani.kept.from_by, shayani.kept.span.from_jd), ("NAKSHATRA", shayani.barred.span.to_jd))

            # An anniversary kept by the tithi (`03-design/shraddha.md`): a
            # parvana of the dark 1st falls on 2 September 2020, the day the
            # committee announced for its Sora Shraddha.
            sora = ctx.almanac.festivals(
                **{
                    **days,
                    "from_date": date(Calendar.GREGORIAN, 2020, 8, 25),
                    "to_date": date(Calendar.GREGORIAN, 2020, 9, 20),
                },
                festivals={
                    "rules": [
                        {
                            "key": "PRATIPADA",
                            "origin": {"by": "LUNAR", "month": "BHADRAPADA", "tithi": "KRISHNA_PRATIPADA"},
                            "kind": "PARVANA",
                        }
                    ]
                },
            )
            (pratipada,) = sora.anniversaries
            self.assertEqual((pratipada.key, pratipada.kind, pratipada.month_by), ("PRATIPADA", "PARVANA", "NIJA"))
            self.assertEqual(pratipada.origin.tithi, Tithi.KRISHNA_PRATIPADA)
            self.assertIsNone(pratipada.count)
            self.assertEqual(pratipada.observance.month, Masa.BHADRAPADA)
            self.assertEqual((pratipada.observance.day.month, pratipada.observance.day.day), (9, 2))

            sunrise: FestivalRule = {
                "key": "LAKSHMI_PUJA",
                "source": "the tithi at sunrise",
                "month": Masa.ASHWINA,
                "tithi": Tithi.AMAVASYA,
                "at": {"window": "SUNRISE"},
                "decide": [],
                "otherwise": "LATER",
            }
            moved = ctx.almanac.of(**days, festivals={"rules": ["DHARMASINDHU", sunrise]}).festivals
            assert moved is not None
            (lakshmi,) = (o for o in moved.observances if o.rule == "LAKSHMI_PUJA")
            self.assertEqual(lakshmi.decided_by.by, "OTHERWISE")
            self.assertIsNone(lakshmi.decided_by.index)
            self.assertNotEqual(moved.provenance.input_hash, answer.provenance.input_hash)

            # Nepal's pack, and a day of the consumer's own counted two days
            # from Lakshmi puja's: it names the rule it counts from and the count.
            following: FollowingRule = {"key": "TWO_AFTER", "source": "mine", "after": "LAKSHMI_PUJA", "days": 2}
            counted = ctx.almanac.of(**days, festivals={"rules": ["NEPAL", following]}).festivals
            assert counted is not None
            by_rule = {o.rule: o for o in counted.observances}
            two, lakshmi = by_rule["TWO_AFTER"], by_rule["LAKSHMI_PUJA"]
            self.assertEqual(two.decided_by, FestivalDecided(by="AFTER", index=None, rule="LAKSHMI_PUJA", days=2))
            self.assertEqual(two.day.day, lakshmi.day.day + 2)
            self.assertEqual(two.tithi, lakshmi.tithi)

            # Every observance says its month; Nepal's monthly full-moon fast
            # is judged at the instant of sunset, and a rule of one's own kept
            # every month leaves its month out.
            self.assertEqual((dashami.month, dashami.adhika), (Masa.ASHWINA, False))
            vrata = by_rule["PURNIMA_VRATA"]
            self.assertEqual(vrata.month, Masa.ASHWINA)
            self.assertEqual(vrata.extents[0].window.from_jd, vrata.extents[0].window.to_jd)
            every_month: FestivalRule = {
                "key": "EVERY_FULL_MOON",
                "source": "mine",
                "tithi": "tithi.PURNIMA",
                "inAdhika": True,
                "at": {"window": "SUNSET"},
                "decide": [],
                "otherwise": "LATER",
            }
            mine = ctx.almanac.of(**days, festivals={"rules": [every_month]}).festivals
            assert mine is not None
            self.assertEqual([(o.rule, o.month) for o in mine.observances], [("EVERY_FULL_MOON", Masa.ASHWINA)])
            hasta: FestivalRule = {
                "key": "DARK_HASTA",
                "source": "mine",
                "nakshatra": "nakshatra.HASTA",
                "paksha": "paksha.KRISHNA",
                "inAdhika": True,
                "at": {"window": "SUNSET"},
                "decide": [],
                "otherwise": "LATER",
            }
            kept = ctx.almanac.of(**days, festivals={"rules": [hasta]}).festivals
            assert kept is not None
            self.assertEqual([(o.rule, o.month) for o in kept.observances], [("DARK_HASTA", Masa.ASHWINA)])

            refusals: list[tuple[FestivalRequest, str]] = [
                ({"rules": "DHARMA"}, "festivals.rules"),  # type: ignore[typeddict-item]
                ({"rules": ["DHARMASINDHU", {**sunrise, "key": ""}]}, "festivals.rules[1].key"),
                ({"rules": [{**sunrise, "at": {"window": "DUSK"}}]}, "festivals.rules[0].at.window"),  # type: ignore[list-item]
                ({"rules": [{**sunrise, "nakshatra": "HASTA", "paksha": "SHUKLA"}]}, "festivals.rules[0]"),
                (
                    {"rules": [{**sunrise, "at": {"window": "NIGHT_MUHURTA", "muhurta": 16}}]},
                    "festivals.rules[0].at.muhurta",
                ),
                (
                    {"rules": [{**sunrise, "at": {"window": "DAY_MUHURTA", "from": 7, "to": 6}}]},
                    "festivals.rules[0].at.to",
                ),
                (
                    {"rules": ["DHARMASINDHU", {"key": "MINE", "source": "", "vedha": "DUSK", "table": {}}]},  # type: ignore[list-item]
                    "festivals.rules[1].vedha",
                ),
                (
                    {"rules": ["DHARMASINDHU", {"key": "MINE", "source": "", "after": "HOLIKA", "days": 16}]},
                    "festivals.rules[1].days",
                ),
                (
                    {"rules": ["DHARMASINDHU", {"key": "MINE", "source": "", "after": "NOBODY", "days": 1}]},
                    "festivals.following[0].after",
                ),
            ]
            for bad, field in refusals:
                with self.assertRaises(TeistroError) as refused:
                    ctx.almanac.of(**days, festivals=bad)
                self.assertEqual(refused.exception.field, field)

    def test_a_festival_day_carries_its_elected_sait(self) -> None:
        """A festival's sait (`03-design/festival-sait.md`): the NEPAL pack
        elects Ghatasthapana's in 2025 at the committee's printed 09:13, a
        Pisces navamsa in a Libra lagna inside the first ten ghatis."""
        from teistro import FestivalSait, date
        from teistro.catalogue import Calendar, Rashi

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        day = date(Calendar.GREGORIAN, 2025, 9, 22)
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as ctx:
            answer = ctx.almanac.festivals(
                from_date=day, to_date=day, place=observer, utc_offset_seconds=20700, festivals={"rules": "NEPAL"}
            )
            ghatasthapana = next(o for o in answer.observances if o.rule == "NAVARATRA_ARAMBHA")
            sait = ghatasthapana.sait
            self.assertIsInstance(sait, FestivalSait)
            assert sait is not None and sait.chosen is not None and sait.at is not None
            chosen = sait.candidates[sait.chosen]
            self.assertEqual((chosen.lagna, chosen.navamsa, chosen.whole), (Rashi.LIBRA, Rashi.PISCES, True))
            self.assertEqual(sait.window, 0)
            # Minutes after midnight on Nepal's clock: the printed 09:13.
            minutes = ((sait.at + 0.5 + 5.75 / 24) % 1) * 1440
            self.assertLess(abs(minutes - (9 * 60 + 13)), 2)
            # A rule with no sait carries none.
            self.assertTrue(all(o.sait is None for o in answer.observances if o.rule != "NAVARATRA_ARAMBHA"))

    def test_a_published_set_lays_its_days_over_the_rules(self) -> None:
        """A published set over the rules' answer
        (`03-design/published-overrides.md`): a `SET` moves an occurrence
        and keeps the rule's day, a `WITHDRAW` marks one, an `ADD` keeps a
        day no rule computes, an entry no occurrence takes is reported,
        and the answer names the set it applied."""
        from teistro import Published, PublishedAdded, CalendarDay, PublishedSet, date
        from teistro.catalogue import Calendar

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        days: dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2025, 9, 26),
            "to_date": date(Calendar.GREGORIAN, 2025, 10, 6),
            "place": observer,
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            plain = ctx.almanac.festivals(**days, festivals={"rules": "DHARMASINDHU"})
            self.assertEqual((plain.added, plain.unplaced, plain.applied), ((), (), ()))
            self.assertTrue(all(o.published is None for o in plain.observances))
            navami = next(o for o in plain.observances if o.rule == "MAHA_NAVAMI")
            visarjana = next(o for o in plain.observances if o.rule == "DEVI_VISARJAN")

            def day(of: Any, by: int = 0) -> CalendarDay:
                moved = ctx.calendar.convert(of, Calendar.GREGORIAN)
                return {"calendar": "GREGORIAN", "year": moved.year, "month": moved.month, "day": moved.day + by}

            published: PublishedSet = {
                "format": "teistro.published/1",
                "publisher": "a patro printed in Nepal",
                "id": "np-2082",
                "version": 2,
                "entries": [
                    {"action": "SET", "rule": "MAHA_NAVAMI", "day": day(navami.day, 1), "source": "p. 1"},
                    {"action": "WITHDRAW", "rule": "DEVI_VISARJAN", "day": day(visarjana.day), "source": "p. 2"},
                    {"action": "ADD", "key": "MINE", "day": day(navami.day), "names": {"en-Latn": "Mine"}, "source": "p. 3"},
                    {"action": "SET", "rule": "HOLIKA", "day": day(navami.day, 2), "source": "p. 4"},
                ],
            }
            answer = ctx.almanac.festivals(**days, festivals={"rules": "DHARMASINDHU", "published": [published]})
            moved = next(o for o in answer.observances if o.rule == "MAHA_NAVAMI")
            self.assertEqual(
                moved.published,
                Published("PUBLISHED", "a patro printed in Nepal", "np-2082", 2, "p. 1", navami.day, None),
            )
            self.assertEqual(moved.day.day, navami.day.day + 1)
            self.assertEqual(moved.parana, ())
            withdrawn = next(o for o in answer.observances if o.rule == "DEVI_VISARJAN")
            assert withdrawn.published is not None
            self.assertEqual((withdrawn.published.status, withdrawn.day), ("WITHDRAWN", visarjana.day))
            (added,) = answer.added
            self.assertIsInstance(added, PublishedAdded)
            self.assertEqual((added.key, added.day, dict(added.names)), ("MINE", navami.day, {"en-Latn": "Mine"}))
            (unplaced,) = answer.unplaced
            self.assertEqual((unplaced.set, unplaced.entry, unplaced.rule), ("np-2082", 3, "HOLIKA"))
            (applied,) = answer.applied
            self.assertEqual((applied.id, applied.version, len(applied.hash)), ("np-2082", 2, 64))
            self.assertNotEqual(answer.provenance.input_hash, plain.provenance.input_hash)

            # A SET naming a rule the request does not carry is refused by
            # where it stands.
            stray: PublishedSet = {
                **published,
                "entries": [{"action": "SET", "rule": "NO_SUCH_RULE", "day": day(navami.day, 1), "source": "p. 1"}],
            }
            with self.assertRaises(TeistroError) as refused:
                ctx.almanac.festivals(**days, festivals={"rules": "DHARMASINDHU", "published": [stray]})
            self.assertEqual(refused.exception.field, "festivals.published[0].entries[0].rule")

    def test_a_published_day_is_explained_by_the_change_that_gives_it(self) -> None:
        """`almanac.published_reasons` (`03-design/published-overrides.md`
        §4): the committee's day published over the modern sky is the
        committee's sky, and a day no change gives is the publisher's
        own, every change tried listed."""
        from teistro import FestivalRequest, PublishedReasons, ReckonedPlace, date
        from teistro.catalogue import Calendar

        kathmandu = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        days: dict[str, Any] = {
            "from_date": date(Calendar.GREGORIAN, 2027, 9, 1),
            "to_date": date(Calendar.GREGORIAN, 2027, 11, 30),
            "place": kathmandu,
            "utc_offset_seconds": 20700,
        }
        with self.teistro.context(profile="nepali-drik", ephemeris=Ephemeris.BUILTIN) as modern, self.teistro.context(
            profile="nepali-committee", ephemeris=Ephemeris.SURYA_SIDDHANTA
        ) as committee:
            ours = modern.almanac.festivals(**days, festivals={"rules": "NEPAL"})
            theirs = committee.almanac.festivals(**days, festivals={"rules": "NEPAL"})
            parted = next(
                (o, t)
                for o in ours.observances
                for t in theirs.observances
                if o.rule == t.rule
                and 0 < abs(modern.calendar.fixed_of(o.day) - modern.calendar.fixed_of(t.day)) <= 3
            )
            observance, committees = parted

            def published(day: Any) -> FestivalRequest:
                return {
                    "rules": "NEPAL",
                    "published": [
                        {
                            "format": "teistro.published/1",
                            "publisher": "a patro printed in Nepal",
                            "id": "np",
                            "version": 1,
                            "entries": [
                                {
                                    "action": "SET",
                                    "rule": observance.rule,
                                    "source": "p. 1",
                                    "day": {"calendar": "GREGORIAN", "year": day.year, "month": day.month, "day": day.day},
                                }
                            ],
                        }
                    ],
                }

            found = modern.almanac.published_reasons(**days, festivals=published(committees.day), sky=committee)
            self.assertIsInstance(found, PublishedReasons)
            (reason,) = found.reasons
            self.assertEqual((reason.rule, reason.day, reason.computed), (observance.rule, committees.day, observance.day))
            self.assertEqual((reason.reason.by, reason.reason.profile), ("SKY", "nepali-committee"))

            delhi = ReckonedPlace(
                "Delhi",
                Observer(latitude_deg=Latitude(28.6139), longitude_deg=Longitude(77.209), altitude_m=Altitude(216)),
                19800,
            )
            far = modern.calendar.date_of(Calendar.GREGORIAN, modern.calendar.fixed_of(observance.day) + 5)
            (own,) = modern.almanac.published_reasons(**days, festivals=published(far), places=[delhi]).reasons
            self.assertEqual(own.reason.by, "PUBLISHER")
            self.assertEqual(own.tried[0].change.by, "PLACE")
            self.assertTrue(all(not t.reproduces for t in own.tried))

    def test_a_signed_pack_answers_its_set_or_is_refused_by_name(self) -> None:
        """A signed pack verified against the publisher's key
        (`03-design/published-overrides.md` §5), with the vector the Rust
        suite pins (`crates/sdk/tests/signed_pack.rs`): the set it covers,
        and a refusal for a tampered byte, a replayed version and a short
        key."""
        pack = (
            b'{"format":"teistro.published/1","publisher":"a patro printed in Nepal","id":"np-2083","version":3,'
            b'"entries":[{"action":"SET","rule":"GHATASTHAPANA","day":{"calendar":"GREGORIAN","year":2026,'
            b'"month":10,"day":11},"source":"p. 41"}]}'
        )
        key = bytes.fromhex("ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c")
        signature = bytes.fromhex(
            "cae87f1a99d4869d5ba41086cd6ceba8cdb035fd11225f53e09882e98423e213"
            "32fb40c9ad564380fb9abcdf4c21cb2726f80fb692511b9593f0f9e60fbe320e"
        )
        with self.teistro.context(ephemeris=Ephemeris.BUILTIN) as ctx:
            published = ctx.almanac.published_from_signed(pack, signature, key, at_least=3)
            self.assertEqual((published["id"], published["version"]), ("np-2083", 3))
            entry = published["entries"][0]
            if entry["action"] != "SET":
                self.fail(f"the pack's entry is a SET, not {entry['action']}")
            self.assertEqual(entry["rule"], "GHATASTHAPANA")
            for bad, field in [
                ((pack.replace(b'"day":11', b'"day":12'), signature, key, 0), "signature"),
                ((pack, signature, key, 4), "version"),
                ((pack, signature, key[:31], 0), "key"),
            ]:
                with self.assertRaises(TeistroError) as refused:
                    ctx.almanac.published_from_signed(*bad)
                self.assertEqual(refused.exception.field, field)

    def test_a_chart_carries_its_transits_each_verdict_its_own_house_and_vedha(self) -> None:
        """A chart's transits cross whole: a reading an instant in the order
        asked, counted from what was asked, nine grahas each whose verdict
        agrees with its own house, vedha and obstructors; the nodes always
        opposite; empty unless asked; and no instant refused by the field."""
        from teistro import Fruition, GocharFrom, GocharVerdict, NodeObstruction, NodeVedha

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        birth = 2447995.4895833335
        self.assertEqual(self.ctx.chart.found(instant=birth, place=observer, utc_offset_seconds=20700).gochar, ())
        instants = [2460676.5 + 30 * k for k in range(24)]
        verdicts = set()
        for from_ in (GocharFrom.MOON, GocharFrom.LAGNA):
            readings = self.ctx.chart.found(
                instant=birth,
                place=observer,
                utc_offset_seconds=20700,
                gochar={"instants": instants, "from": "MOON" if from_ is GocharFrom.MOON else "LAGNA"},
            ).gochar
            self.assertEqual(len(readings), len(instants))
            for reading, instant in zip(readings, instants):
                self.assertEqual(reading.instant, instant)
                self.assertIs(reading.reference.from_, from_)
                self.assertIs(reading.rules.node_vedha, NodeVedha.LIKE_THE_SUN)
                self.assertIs(reading.rules.node_obstruction, NodeObstruction.NOT_EACH_OTHER)
                self.assertEqual(len(reading.grahas), 9)
                for g in reading.grahas:
                    self.assertTrue(1 <= g.house <= 12, g.house)
                    self.assertTrue(0 <= g.transit.degrees < 30, g.transit.degrees)
                    expected = (
                        GocharVerdict.NOT_GOOD
                        if not g.good_house
                        else GocharVerdict.OBSTRUCTED
                        if g.obstructed_by
                        else GocharVerdict.GOOD
                    )
                    self.assertIs(g.verdict, expected, f"{g.graha} in {g.house}")
                    self.assertIsInstance(g.fruition, Fruition)
                    if not g.good_house:
                        self.assertIsNone(g.vedha_house)
                    verdicts.add(g.verdict)
                rahu, ketu = reading.grahas[7], reading.grahas[8]
                self.assertEqual((ketu.house - rahu.house) % 12, 6, "the nodes stand opposite")
                self.assertNotIn(Graha.KETU, rahu.obstructed_by, "C140: the nodes spare each other")
        # Every verdict but the open kind's UNKNOWN, which no reading carries.
        self.assertEqual(verdicts, set(GocharVerdict) - {GocharVerdict.UNKNOWN})
        judged = self.ctx.chart.found(
            instant=birth, place=observer, utc_offset_seconds=20700, gochar={"instants": instants, "ashtakavarga": True}
        ).gochar
        for reading in judged:
            assert reading.ashtakavarga is not None
            self.assertEqual(len(reading.ashtakavarga), 7)
            for one, moving in zip(reading.ashtakavarga, reading.grahas):
                self.assertIs(one.graha, moving.graha)
                self.assertEqual(one.good, one.bindus >= 5)
                self.assertEqual(one.kakshya.index, int(moving.transit.degrees // 3.75) + 1)
        self.assertIsNone(
            self.ctx.chart.found(
                instant=birth, place=observer, utc_offset_seconds=20700, gochar={"instants": instants}
            ).gochar[0].ashtakavarga
        )
        with self.assertRaises(TeistroError) as refused:
            self.ctx.chart.found(instant=birth, place=observer, utc_offset_seconds=20700, gochar={"instants": []})
        self.assertEqual(refused.exception.field, "gochar.instants")

    def test_a_chart_carries_its_karakamsha_and_its_brahma_or_why_not(self) -> None:
        """A chart's Jaimini significators cross whole: the karakamsha with
        nine houses in each chart, the Atmakaraka's own navamsha the first
        from it, and the Brahma graha found or its absence named -- never
        both, never neither; None unless asked."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        self.assertIsNone(self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700).jaimini)
        outcomes = set()
        for step in range(40):
            chart = self.ctx.chart.found(
                instant=2451545.0 + step * 0.37, place=observer, utc_offset_seconds=20700, jaimini=True
            )
            reading = chart.jaimini
            assert reading is not None
            k, b = reading.karakamsha, reading.brahma
            for houses in (k.in_rasi, k.in_navamsha):
                self.assertEqual(len(houses), 9)
                self.assertTrue(all(1 <= house <= 12 for house in houses), houses)
            self.assertEqual(k.in_navamsha[int(k.atmakaraka)], 1, "the Atmakaraka stands in the karakamsha")
            self.assertIs(b.rule, BrahmaRule.VERSES)
            self.assertEqual(b.graha is None, b.none is not None)
            self.assertIsNot(b.none, BrahmaOutcome.FOUND)
            if b.graha is not None:
                self.assertIn(b.passed_from or b.graha, b.qualified)
            outcomes.add(b.none or BrahmaOutcome.FOUND)
            self.assertEqual(len(reading.graha_arudhas), 9)
            self.assertTrue(all(isinstance(sign, Rashi) for sign in reading.graha_arudhas[:7]))
            # The default co-lordship gives the nodes no own sign, so no arudha.
            self.assertEqual(reading.graha_arudhas[7:], (None, None))
        self.assertIn(BrahmaOutcome.FOUND, outcomes)
        self.assertGreater(len(outcomes), 1, outcomes)

    def test_a_chart_carries_its_sthira_karakas_and_karaka_bhavas(self) -> None:
        """BPHS ch. 32 vv. 18 to 24 as `03-design/jaimini-significators.md`
        §7 tabulates them: the table's order, the verse's candidates, a
        pair's stronger chosen and saying how, and each house counted from
        its graha."""
        from teistro import ChosenBy, Signification

        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        g = Graha
        sthira = [
            (Signification.FATHER, (g.SUN, g.VENUS)),
            (Signification.MOTHER, (g.MOON, g.MARS)),
            (Signification.SISTER, (g.MARS,)),
            (Signification.WIFES_BROTHER, (g.MARS,)),
            (Signification.YOUNGER_BROTHER, (g.MARS,)),
            (Signification.MATERNAL_RELATIVES, (g.MERCURY,)),
            (Signification.MATERNAL_UNCLE, (g.MERCURY,)),
            (Signification.PATERNAL_GRANDFATHER, (g.JUPITER,)),
            (Signification.HUSBAND, (g.VENUS,)),
            (Signification.SON, (g.SATURN,)),
        ]
        bhavas = [
            (g.SUN, 9, Signification.FATHER),
            (g.MOON, 4, Signification.MOTHER),
            (g.MARS, 3, Signification.BROTHER),
            (g.MERCURY, 6, Signification.MATERNAL_UNCLE),
            (g.JUPITER, 5, Signification.SON),
            (g.VENUS, 7, Signification.WIFE),
            (g.SATURN, 8, Signification.DEATH),
        ]
        chosen = set()
        for step in range(40):
            chart = self.ctx.chart.found(
                instant=2451545.0 + step * 2.9, place=observer, utc_offset_seconds=20700, jaimini=True
            )
            reading = chart.jaimini
            assert reading is not None
            self.assertEqual([(k.signification, k.candidates) for k in reading.sthira_karakas], sthira)
            for k in reading.sthira_karakas:
                self.assertIn(k.graha, k.candidates)
                self.assertEqual(k.chosen_by is ChosenBy.ALONE, len(k.candidates) == 1, k)
                if len(k.candidates) == 2:
                    chosen.add(k.chosen_by)
            self.assertEqual([(b.graha, b.house, b.signification) for b in reading.karaka_bhavas], bhavas)
            for b in reading.karaka_bhavas:
                own = int(chart.grahas[int(b.graha)].longitude_deg // 30)
                self.assertEqual(int(b.sign), (own + b.house - 1) % 12, b)
        self.assertIn(ChosenBy.SIGN, chosen)
        self.assertGreater(len(chosen), 1, chosen)

    def test_a_chart_carries_its_dasha_phala_and_the_shadbala_its_rays(self) -> None:
        """A chart's dasha phala crosses whole: the nine grahas' Subhankas within
        each varga's share and complementary in total, a nature and a phase
        each; None unless asked, and the Shadbala's rays beside the phalas."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        chart = self.ctx.chart.found(
            instant=2451545.0, place=observer, utc_offset_seconds=20700, dasha_phala=True, shadbala=True
        )
        self.assertIsNone(self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700).dasha_phala)
        reading = chart.dasha_phala
        assert reading is not None
        self.assertEqual([g.graha.name for g in reading.grahas][-2:], ["RAHU", "KETU"])
        for g in reading.grahas:
            self.assertEqual(len(g.subhankas), 7)
            for k, points in enumerate(g.subhankas):
                self.assertTrue(0 <= points <= (60 if k == 0 else 30))
            self.assertAlmostEqual(g.subhanka + g.asubhanka, 240.0, places=9)
            self.assertIsInstance(g.nature, Nature)
            self.assertIsInstance(g.phase, DashaPhase)
        shadbala = chart.shadbala
        assert shadbala is not None
        for s in shadbala.grahas:
            self.assertTrue(1 <= s.subha_rashmi <= 7)
            self.assertAlmostEqual(s.subha_rashmi + s.ashubha_rashmi, 8.0, places=9)

    def test_a_graha_s_state_carries_its_sayanadi_and_a_sub_state_for_every_anka(self) -> None:
        """Every graha's state carries its Sayanadi: the nine grahas a state and
        a sub-state under each of the five ankas, the outer planets none."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        states = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700, state=True).states
        nine = {"SUN", "MOON", "MARS", "MERCURY", "JUPITER", "VENUS", "SATURN", "RAHU", "KETU"}
        for state in states:
            if state.graha.name not in nine:
                self.assertIsNone(state.sayanadi)
                continue
            sayanadi = state.sayanadi
            assert sayanadi is not None
            self.assertIsInstance(sayanadi.avastha, AvasthaSayanadi)
            self.assertEqual(len(sayanadi.cheshtas), 5)
            self.assertEqual(sayanadi.cheshta(3), sayanadi.cheshtas[2])
            with self.assertRaises(ValueError):
                sayanadi.cheshta(6)

    def test_a_graha_s_state_carries_its_pushkara_and_marana_karaka_sthana_answers(self) -> None:
        """The three states the verses define cross as booleans, and as None
        where the verses give the body no answer: Ketu and the outer planets
        have no marana karaka sthana, the outer planets no pushkara."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        states = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700, state=True).states
        named = {"SUN", "MOON", "MARS", "MERCURY", "JUPITER", "VENUS", "SATURN", "RAHU"}
        for state in states:
            classical = state.graha.name in named or state.graha.name == "KETU"
            self.assertEqual(state.pushkara_navamsha is None, not classical, state.graha)
            self.assertEqual(state.pushkara_bhaga is None, not classical, state.graha)
            self.assertEqual(state.marana_karaka_sthana is None, state.graha.name not in named, state.graha)
        self.assertEqual(sum(s.marana_karaka_sthana is not None for s in states), 8)

    def test_a_chart_carries_its_vaiseshikamsa_each_scheme_s_count_and_name(self) -> None:
        """A chart's Vaiseshikamsa crosses whole: each scheme's count within its
        vargas, a name for every count from two; None unless asked."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        chart = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700, vaiseshikamsa=True)
        self.assertIsNone(self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700).vaiseshikamsa)
        reading = chart.vaiseshikamsa
        assert reading is not None
        self.assertEqual(len(reading.grahas), 7)
        for g in reading.grahas:
            for standing, vargas in (
                (g.shadvarga, 6),
                (g.saptavarga, 7),
                (g.dashavarga, 10),
                (g.shodashavarga, 16),
            ):
                self.assertLessEqual(standing.good_vargas, vargas)
                self.assertEqual(standing.name is None, standing.good_vargas < 2)

    def test_a_chart_carries_its_vimshopaka_each_graha_s_four_scores(self) -> None:
        """A chart's Vimshopaka crosses whole: every graha's four scores out of
        20 under the default reading, the text's, whose least in any varga is
        5; None unless asked."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        chart = self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700, vimshopaka=True)
        self.assertIsNone(self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700).vimshopaka)
        vs = chart.vimshopaka
        assert vs is not None
        self.assertIs(vs.scoring, VimshopakaScoring.BPHS)
        self.assertEqual([g.graha.name for g in vs.grahas], ["SUN", "MOON", "MARS", "MERCURY", "JUPITER", "VENUS", "SATURN"])
        for g in vs.grahas:
            for score in (g.shadvarga, g.saptavarga, g.dashavarga, g.shodashavarga):
                self.assertTrue(5.0 <= score <= 20.0, f"{g.graha}: {score}")

    def test_a_consumer_system_counted_with_abhijit_reads_as_the_text_row(self) -> None:
        """A consumer's system may count over the twenty-eight nakshatras
        with Abhijit in groups of its own: Shashtihayani stated as BPHS
        states it reads as the catalogued one (crux C1)."""
        years = (("JUPITER", 10), ("SUN", 10), ("MARS", 10), ("MOON", 6), ("MERCURY", 6),
                 ("VENUS", 6), ("SATURN", 6), ("RAHU", 6))
        shashti: UduDashaDefinition = {
            "kernel": "UDU",
            "key": "ACME_SHASHTI",
            "lords": [{"graha": graha, "years": count} for graha, count in years],
            "reference": "ASHWINI",
            "groups": [3, 4, 3, 4, 3, 4, 3, 4],
            "wheel": "WITH_ABHIJIT",
            "repeats": False,
        }
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        with self.teistro.context(test_provider=True, dasha_systems=[shashti]) as ctx:
            consumer, shipped = ctx.chart.found(
                instant=2451545.0,
                place=observer,
                utc_offset_seconds=20700,
                dashas=["dasha_system.ACME_SHASHTI", DashaSystem.SHASHTIHAYANI],
            ).dashas
            self.assertEqual(consumer.periods, shipped.periods)
            self.assertEqual(consumer.balance, shipped.balance)
        short: UduDashaDefinition = {**shashti, "groups": [3, 4]}
        with self.assertRaises(TeistroError) as refused:
            self.teistro.context(test_provider=True, dasha_systems=[short])
        self.assertEqual(refused.exception.field, "options.dashas_json[0].groups")

    def test_a_consumer_dasha_system_registers_is_asked_for_by_key_and_reads_as_its_twin(self) -> None:
        """A consumer's own dasha system crosses: registered on the context,
        asked for by its key, named by it in the answer, and every period its
        catalogued twin's; a definition the checks refuse is named by its place
        and field (`03-design/dasha-kernels.md`)."""
        years = (("KETU", 7), ("VENUS", 20), ("SUN", 6), ("MOON", 10), ("MARS", 7),
                 ("RAHU", 18), ("JUPITER", 16), ("SATURN", 19), ("MERCURY", 17))
        twin: DashaDefinition = {
            "kernel": "UDU",
            "key": "ACME_VIMSHOTTARI",
            "lords": [{"graha": graha, "years": count} for graha, count in years],
            "reference": "ASHWINI",
        }
        sign_twin: DashaDefinition = {"kernel": "RASHI", "key": "ACME_CHARA"}
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        with self.teistro.context(test_provider=True, dasha_systems=[twin, sign_twin]) as ctx:
            chart = ctx.chart.found(
                instant=2451545.0,
                place=observer,
                utc_offset_seconds=20700,
                dashas=["dasha_system.ACME_VIMSHOTTARI", DashaSystem.VIMSHOTTARI],
            )
            consumer, shipped = chart.dashas
            self.assertEqual(consumer.system, "dasha_system.ACME_VIMSHOTTARI")
            self.assertIs(shipped.system, DashaSystem.VIMSHOTTARI)
            self.assertEqual(consumer.periods, shipped.periods)
            self.assertEqual(consumer.balance, shipped.balance)
            # The other kernel, the same way: a sign-based system of one's
            # own answers as the catalogued row it copies
            # (`03-design/dasha-coverage-measured.md`).
            signs = ctx.chart.found(
                instant=2451545.0,
                place=observer,
                utc_offset_seconds=20700,
                dashas=["dasha_system.ACME_CHARA", DashaSystem.CHARA],
            )
            own, chara = signs.dashas
            self.assertEqual(own.system, "dasha_system.ACME_CHARA")
            self.assertIs(chara.system, DashaSystem.CHARA)
            self.assertEqual(own.periods, chara.periods)
            self.assertIsNone(own.seed)
            with self.assertRaises(TeistroError) as stray:
                ctx.chart.found(
                    instant=2451545.0, place=observer, utc_offset_seconds=20700, dashas=["dasha_system.ACME_OTHER"]
                )
            self.assertEqual(stray.exception.field, "dashas[0]")
        # A study's dasha may be the consumer's too, and its periods deliver
        # as the twin's do; only the registration the hash seals differs.
        from teistro import ResearchBirth, ResearchSubject

        lives = [
            ResearchSubject(
                birth=ResearchBirth(instant=2447000.25 + 977.3 * i, place=observer, utc_offset_seconds=20700),
                event=2447000.25 + 977.3 * i + 9000.5,
            )
            for i in range(6)
        ]
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN, dasha_systems=[twin]) as ctx:

            def timed(dasha: Union[DashaSystem, str]) -> Any:
                return ctx.research.timed(
                    subjects=lives,
                    rules={"shipped": ["YOGAS"]},
                    dasha=dasha,
                    shuffle="AGES_AT_EVENT",
                    test={"seed": 1, "permutations": 19},
                )

            own_study, shipped_study = timed("dasha_system.ACME_VIMSHOTTARI"), timed(DashaSystem.VIMSHOTTARI)
            self.assertEqual(own_study.rows, shipped_study.rows)
            self.assertNotEqual(own_study.provenance.input_hash, shipped_study.provenance.input_hash)
            with self.assertRaises(TeistroError) as unknown:
                timed("dasha_system.ACME_OTHER")
            self.assertEqual(unknown.exception.field, "dasha")
        too_narrow: UduDashaDefinition = {
            "kernel": "UDU",
            "key": "ACME_VIMSHOTTARI",
            "lords": [{"graha": graha, "years": count} for graha, count in years],
            "reference": "ASHWINI",
            "span": 0,
        }
        with self.assertRaises(TeistroError) as narrow:
            self.teistro.context(test_provider=True, dasha_systems=[too_narrow])
        self.assertEqual(narrow.exception.field, "options.dashas_json[0].span")
        thirteenth: RashiDashaDefinition = {
            "kernel": "RASHI",
            "key": "ACME_THIRTEEN",
            "stronger_of": [1, 13],
        }
        with self.assertRaises(TeistroError) as houses:
            self.teistro.context(test_provider=True, dasha_systems=[thirteenth])
        self.assertEqual(houses.exception.field, "options.dashas_json[0].stronger_of[1]")
        # A field in another spelling is refused by name, not read as its
        # default.
        camel = {"kernel": "RASHI", "key": "ACME_CAMEL", "namedLord": "FIRST"}
        with self.assertRaises(TeistroError) as misspelt:
            self.teistro.context(test_provider=True, dasha_systems=[camel])  # type: ignore[list-item]
        self.assertEqual(misspelt.exception.field, "options.dashas_json[0].namedLord")

    def test_a_chart_carries_the_annual_charts_its_birth_opens(self) -> None:
        """The annual charts cross: a request's `varsha=` answers each chart's
        returns in year order, ragged per chart, and the instant founds as a
        chart of its own (`03-design/annual-chart.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        birth = 2447995.4895833335
        chart = self.ctx.chart.found(
            instant=birth,
            place=observer,
            utc_offset_seconds=20700,
            varsha={"reading": "SIDEREAL", "through": 12},
        )
        years = chart.praveshas
        self.assertEqual([one.year for one in years], list(range(1, 13)))
        self.assertGreater(years[0].instant, birth)
        # Eleven sidereal years between the first and the twelfth, to a day.
        span = years[11].instant - years[0].instant
        self.assertLess(abs(span - 11 * 365.2564), 1)

        # The Muntha advances one sign a year from the birth lagna and comes
        # home after twelve, which is the whole of its rule.
        natal = self.ctx.chart.found(
            instant=birth, place=observer, utc_offset_seconds=20700
        )
        lagna = int(natal.lagna_deg // 30)
        self.assertEqual(
            [one.muntha.sign for one in years],
            [Rashi((lagna + one.year) % 12) for one in years],
        )
        self.assertEqual(years[11].muntha.sign, Rashi(lagna % 12))
        self.assertTrue(all(one.muntha.lord is not None for one in years))

        # Both readings of the degree give the same sign and part inside it.
        carried = self.ctx.chart.found(
            instant=birth,
            place=observer,
            utc_offset_seconds=20700,
            varsha={"through": 12, "muntha": "NATAL_DEGREE"},
        ).praveshas
        self.assertEqual(
            [one.muntha.sign for one in carried], [one.muntha.sign for one in years]
        )
        for carried_year, opened in zip(carried, years):
            self.assertGreaterEqual(
                carried_year.muntha.longitude_deg, opened.muntha.longitude_deg
            )

        # No place, no chart founded: the instants alone, as before.
        self.assertTrue(all(one.annual is None for one in years))

        # At the birthplace each year's chart comes back with its five
        # office-bearers; the birth lagna's lord is shared by every year and
        # the Muntha's lord is the one already on the return.
        cast = self.ctx.chart.found(
            instant=birth,
            place=observer,
            utc_offset_seconds=20700,
            varsha={"through": 12, "place": "birth"},
        ).praveshas
        charts = [one.annual for one in cast]
        self.assertTrue(all(chart is not None for chart in charts))
        first = charts[0]
        assert first is not None
        for one in cast:
            assert one.annual is not None
            self.assertEqual(
                one.annual.office_bearers.janma_lagna, first.office_bearers.janma_lagna
            )
            self.assertEqual(one.annual.office_bearers.muntha, one.muntha.lord)
        again = self.ctx.chart.found(
            instant=cast[3].instant, place=observer, utc_offset_seconds=20700
        )
        third = cast[3].annual
        assert third is not None
        self.assertEqual(again.lagna_deg, third.lagna_deg)

        # Each year names a lord, chosen among its own claimants.
        for one in cast:
            assert one.annual is not None
            lord = one.annual.year_lord
            self.assertTrue(1 <= len(lord.claims) <= 5)
            # Among its own claimants, unless it succeeds the Moon, whose
            # Ithasala may be with any planet.
            succeeds_the_moon = lord.chosen in (VarsheshaChosen.MOONS_ITHASALA, VarsheshaChosen.MOONS_SIGN_LORD)
            if succeeds_the_moon:
                self.assertTrue(lord.moon_passed_over)
            else:
                self.assertIn(lord.graha, [claim.graha for claim in lord.claims])
            ranked = [claim.vishwa.total for claim in lord.claims]
            self.assertEqual(ranked, sorted(ranked, reverse=True))
            self.assertRegex(str(lord.vishwa), r"^\d\d:\d\d:\d\d$")
            self.assertEqual(lord.vishwa.units, lord.vishwa.total // 3600)
            self.assertIsInstance(lord.moon_passed_over, bool)

        # The pairs that make a yoga: never a neutral aspect, and each of
        # Table X-3's four kinds standing where its own degrees put it.
        kinds = set()
        for one in cast:
            assert one.annual is not None
            for pair in one.annual.yogas:
                self.assertNotEqual(pair.drishti, TajikaDrishti.NONE)
                self.assertGreater(pair.orb_deg, 0)
                kinds.add(pair.yoga)
                if pair.yoga == TajikaYoga.ITHASALA_VARTAMANA:
                    self.assertGreaterEqual(pair.apart_deg, 1)
                if pair.yoga == TajikaYoga.ITHASALA_POORNA:
                    self.assertLess(abs(pair.apart_deg), 1)
                if pair.yoga == TajikaYoga.ISHRAFA:
                    self.assertLessEqual(pair.apart_deg, -1)
        # The corpus's own years reach every kind the boundary can say,
        # so a variant that stopped crossing would be caught here and not
        # only in the enum's member count.
        self.assertEqual(kinds, set(TajikaYoga))

        # At a residence, in the parts `found` takes, the lagnas move.
        delhi = self.ctx.chart.found(
            instant=birth,
            place=observer,
            utc_offset_seconds=20700,
            varsha={
                "through": 12,
                "place": {
                    "observer": Observer(
                        latitude_deg=Latitude(28.6139),
                        longitude_deg=Longitude(77.209),
                        altitude_m=Altitude(216),
                    ),
                    "utc_offset_seconds": 19800,
                },
            },
        ).praveshas
        for there, here in zip(delhi, cast):
            assert there.annual is not None and here.annual is not None
            self.assertGreater(abs(there.annual.lagna_deg - here.annual.lagna_deg), 0.1)
        with self.assertRaises(TeistroError) as wrong:
            self.ctx.chart.found(
                instant=birth,
                place=observer,
                utc_offset_seconds=20700,
                varsha={"through": 12, "place": "home"},  # type: ignore[arg-type]
            )
        self.assertEqual(wrong.exception.field, "varsha.place")

        # The instant founds as a chart of its own; the place is the caller's.
        annual = self.ctx.chart.found(
            instant=years[11].instant, place=observer, utc_offset_seconds=20700
        )
        self.assertEqual(annual.instant, years[11].instant)

        # Not asked for is empty, not zeroes.
        self.assertEqual(
            self.ctx.chart.found(
                instant=birth, place=observer, utc_offset_seconds=20700
            ).praveshas,
            [],
        )

        # The rivals are asked for by name and are not the same instant.
        tropical = self.ctx.chart.found(
            instant=birth,
            place=observer,
            utc_offset_seconds=20700,
            varsha={"reading": "TROPICAL", "through": 12},
        ).praveshas
        self.assertNotEqual(tropical[11].instant, years[11].instant)

        with self.assertRaises(TeistroError) as wide:
            self.ctx.chart.found(
                instant=birth,
                place=observer,
                utc_offset_seconds=20700,
                varsha={"reading": "SIDEREAL", "through": 0},
            )
        self.assertEqual(wide.exception.field, "varsha.through")

    def test_a_years_chart_answers_the_tajika_yogas_for_the_matters_asked(self) -> None:
        """The sixteen Tajika yogas cross for the matters `varsha=` names, in
        its order, each carrying its question, the lords' pair and what it
        could not answer (`03-design/tajika-yogas.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )

        def years(varsha: Any) -> Any:
            return self.ctx.chart.found(
                instant=2447995.4895833335,
                place=observer,
                utc_offset_seconds=20700,
                varsha=varsha,
            ).praveshas

        for one in years({"through": 6, "place": "birth", "matters": [7, 1]}):
            annual = one.annual
            assert annual is not None
            self.assertEqual([matter.house for matter in annual.matters], [7, 1])
            self.assertTrue(all(isinstance(graha, Graha) for graha in annual.retrograde + annual.combust))
            for matter in annual.matters:
                # All sixteen are built and the façade reads the states, so
                # every one answers True or False.
                self.assertEqual(matter.unanswered, [])
                self.assertIsInstance(matter.holds(YearYoga.KUTTHA), bool)
                self.assertIsInstance(matter.holds(YearYoga.ITHASALA), bool)
                self.assertEqual(matter.karyesha != matter.lagnesha, not matter.same_lord)
                for held in matter.held:
                    if held.between is not None:
                        self.assertEqual(held.between, matter.between)
                    self.assertEqual(
                        held.afflictions is not None,
                        held.yoga in (YearYoga.RUDDA, YearYoga.DURAPHA),
                    )
                pair_yoga = matter.between.yoga if matter.between else None
                self.assertEqual(
                    matter.holds(YearYoga.ITHASALA),
                    pair_yoga is not None and pair_yoga != TajikaYoga.ISHRAFA,
                )
            first = annual.matters[1]
            self.assertTrue(first.same_lord)
            self.assertIsNone(first.between)
            self.assertTrue(
                all(held.yoga in (YearYoga.IKABALA, YearYoga.INDUVARA) for held in first.held)
            )

        every = years({"through": 2, "place": "birth", "matters": "all"})
        assert every[0].annual is not None
        self.assertEqual([m.house for m in every[0].annual.matters], list(range(1, 13)))
        unasked = years({"through": 2, "place": "birth"})
        assert unasked[0].annual is not None
        self.assertEqual(unasked[0].annual.matters, [])

        # The rule records are written in Python's own keys.
        years({"through": 2, "place": "birth", "varshesha": {"none_aspects": "ANNUAL_LAGNA_LORD"}})
        years({
            "through": 2,
            "place": "birth",
            "varshesha": {
                "none_aspects": "STRONGEST",
                "moon": "ITHASALA",
                "moon_partner": "OFFICE_BEARER",
                "drishti": {"sub_degree": "ISHRAFA"},
            },
        })
        years({
            "through": 2,
            "place": "birth",
            "matters": [10],
            "yogas": {"weak_below": 4 * 3600, "strong_from": 12 * 3600, "drishti": {"sub_degree": "ISHRAFA"}},
        })

        # The commentary's full Moon can only take a Kuttha away.
        def kutthas(found: Any) -> int:
            return sum(
                bool(matter.holds(YearYoga.KUTTHA))
                for one in found
                for matter in one.annual.matters
            )

        every = years({"through": 2, "place": "birth", "matters": "all"})
        waxing = years({"through": 2, "place": "birth", "matters": "all", "yogas": {"moon_benefic": "WAXING"}})
        self.assertLessEqual(kutthas(waxing), kutthas(every))

        for varsha, field in [
            ({"through": 2, "matters": [7]}, "varsha.matters"),
            ({"through": 2, "place": "birth", "matters": [7, 7]}, "varsha.matters"),
            ({"through": 2, "place": "birth", "matters": [13]}, "varsha.matters"),
            (
                {"through": 2, "place": "birth", "matters": [7],
                 "yogas": {"weak_below": 12 * 3600, "strong_from": 4 * 3600}},
                "varsha.yogas.strongFrom",
            ),
        ]:
            with self.subTest(field=field, varsha=varsha):
                with self.assertRaises(TeistroError) as refused:
                    years(varsha)
                self.assertEqual(refused.exception.field, field)

    def test_a_years_chart_answers_the_sahams_asked_for(self) -> None:
        """The sahams cross for the ones `varsha=` names, in its order, each
        where it fell and what it fell in (`03-design/tajika-sahams.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )

        def years(varsha: Any) -> Any:
            return self.ctx.chart.found(
                instant=2447995.4895833335,
                place=observer,
                utc_offset_seconds=20700,
                varsha=varsha,
            ).praveshas

        # A member or its key, as the caller has it.
        asked = years({"through": 4, "place": "birth", "sahams": [Saham.KARYA_SIDDHI, "PUNYA"]})
        for one in asked:
            annual = one.annual
            assert annual is not None
            self.assertEqual([p.saham for p in annual.sahams], [Saham.KARYA_SIDDHI, Saham.PUNYA])
            lagna = int(annual.lagna_deg // 30)
            for point in annual.sahams:
                self.assertTrue(0 <= point.longitude_deg < 360)
                sign = int(point.longitude_deg // 30)
                self.assertEqual(point.sign, Rashi(sign))
                self.assertEqual(point.house, (sign - lagna) % 12 + 1)
                self.assertIsInstance(point.lord, Graha)
                self.assertIsInstance(point.added_sign, bool)

        # "all" is the forty-one in the source's order; unasked is none.
        every = years({"through": 1, "place": "birth", "sahams": "all"})[0].annual
        assert every is not None
        self.assertEqual([p.saham for p in every.sahams], list(Saham))
        # A key read back names the saham again.
        again = years({"through": 1, "place": "birth", "sahams": [p.saham.key for p in every.sahams]})
        self.assertEqual(again[0].annual, every)
        unasked = years({"through": 1, "place": "birth"})[0].annual
        assert unasked is not None
        self.assertEqual(unasked.sahams, [])

        # The rules are written in Python's own keys.
        never = years({"through": 2, "place": "birth", "sahams": "all", "saham_rules": {"add_sign": "NEVER"}})
        self.assertTrue(all(not p.added_sign for one in never for p in one.annual.sahams))
        years({"through": 1, "place": "birth", "sahams": ["MRITYU"], "saham_rules": {"houses": "EQUAL", "roga": "SATURN"}})

        for varsha, field in [
            ({"through": 2, "place": "birth", "sahams": ["PUNYA", Saham.PUNYA]}, "varsha.sahams"),
            ({"through": 2, "place": "birth", "sahams": ["pnya"]}, "varsha.sahams[0]"),
            (
                {"through": 2, "place": "birth", "sahams": ["PUNYA"], "saham_rules": {"add_sgn": "NEVER"}},
                "varsha.sahamRules.addSgn",
            ),
            (
                {"through": 1, "sahams": ["PUNYA"], "saham_strength": {"natures": "vedic"}},
                "varsha.sahamStrength.natures",
            ),
            (
                {"through": 1, "place": "birth", "harsha_rules": {"venus": "sixth"}},
                "varsha.harshaRules.venus",
            ),
        ]:
            with self.subTest(field=field, varsha=varsha):
                with self.assertRaises(TeistroError) as refused:
                    years(varsha)
                self.assertEqual(refused.exception.field, field)

    def test_a_years_chart_answers_the_annual_dashas_asked_for(self) -> None:
        """The annual dashas cross for the ones `varsha=` names, in its
        order: each opens on its return and closes on the next, and its
        periods run end to end (`03-design/annual-dashas.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )

        def years(varsha: Any) -> Any:
            return self.ctx.chart.found(
                instant=2447995.4895833335,
                place=observer,
                utc_offset_seconds=20700,
                varsha=varsha,
            ).praveshas

        # A member or its key, bare or full, as the caller has it.
        asked = years({"through": 3, "place": "birth", "dashas": [DashaSystem.MUDDA, "dasha_system.PATYAYINI"]})
        for k, one in enumerate(asked):
            annual = one.annual
            assert annual is not None
            self.assertEqual([d.system for d in annual.dashas], [DashaSystem.MUDDA, DashaSystem.PATYAYINI])
            for dasha in annual.dashas:
                self.assertEqual(dasha.year.from_jd, one.instant)
                if k + 1 < len(asked):
                    self.assertLess(abs(dasha.year.to_jd - asked[k + 1].instant), 2e-7)
                self.assertEqual(dasha.first_lord, dasha.ring.shares[dasha.ring.first].lord)
                # The mahadashas run end to end across the year.
                mahas = [p for p in dasha.periods if p.level == 1]
                self.assertEqual(mahas[0].span.from_jd, dasha.year.from_jd)
                self.assertEqual(mahas[-1].span.to_jd, dasha.year.to_jd)
                for before, after in zip(mahas, mahas[1:]):
                    self.assertEqual(after.span.from_jd, before.span.to_jd)
                # Mid-year a mahadasha runs, and one of its own under it.
                chain = dasha.at((dasha.year.from_jd + dasha.year.to_jd) / 2)
                self.assertEqual(len(chain), 2)
                self.assertTrue(chain[1].path.startswith(chain[0].path + "/"))
                self.assertEqual(dasha.at(dasha.year.to_jd), [])
            mudda, patyayini = annual.dashas
            self.assertIsInstance(mudda.seed, Nakshatra)
            self.assertEqual(len(mudda.ring.shares), 9)
            assert mudda.ring.remaining is not None
            self.assertTrue(0 < mudda.ring.remaining <= 1)
            self.assertIsNone(patyayini.seed)
            self.assertIsNone(patyayini.ring.remaining)
            self.assertEqual(sum(share.sign is not None for share in patyayini.ring.shares), 1)
            self.assertTrue(any(p.sign is not None for p in patyayini.periods))
        firsts = [one.annual.dashas[0].ring.first for one in asked]
        self.assertEqual(firsts[1:], [(first + 1) % 9 for first in firsts[:-1]])

        # "all" is the three in the catalogue's order; unasked is none.
        every = years({"through": 1, "place": "birth", "dashas": "all"})[0].annual
        assert every is not None
        self.assertEqual(
            [d.system for d in every.dashas],
            [DashaSystem.PATYAYINI, DashaSystem.MUDDA, DashaSystem.VARSHA_YOGINI],
        )
        # A system read back names it again.
        again = years({"through": 1, "place": "birth", "dashas": [d.system for d in every.dashas]})
        self.assertEqual(again[0].annual.dashas, every.dashas)
        unasked = years({"through": 1, "place": "birth"})[0].annual
        assert unasked is not None
        self.assertEqual(unasked.dashas, [])

        # The rules are written in Python's own keys.
        days = years({
            "through": 1,
            "place": "birth",
            "dashas": ["MUDDA"],
            "dasha_rules": {"clock": {"DAYS": 360}, "depth": 1, "birth_period": "ELAPSED", "measure": "TEMPORAL"},
        })[0].annual.dashas[0]
        self.assertEqual(days.year.to_jd - days.year.from_jd, 360)
        self.assertTrue(all(p.level == 1 for p in days.periods))

        for varsha, field in [
            ({"through": 2, "dashas": [DashaSystem.MUDDA]}, "varsha.dashas"),
            ({"through": 2, "place": "birth", "dashas": [DashaSystem.VIMSHOTTARI]}, "varsha.dashas"),
            ({"through": 2, "place": "birth", "dashas": ["MUDDA", DashaSystem.MUDDA]}, "varsha.dashas"),
            (
                {"through": 2, "place": "birth", "dashas": "all", "dasha_rules": {"clock": {"DAYS": 0}}},
                "varsha.dashaRules.clock",
            ),
            (
                {"through": 2, "place": "birth", "dashas": "all", "dasha_rules": {"birth_perod": "ELAPSED"}},
                "varsha.dashaRules.birthPerod",
            ),
        ]:
            with self.subTest(field=field, varsha=varsha):
                with self.assertRaises(TeistroError) as refused:
                    years(varsha)
                self.assertEqual(refused.exception.field, field)

    def test_a_sahams_strength_the_harsha_bala_and_the_births_sahams_cross(self) -> None:
        """Each saham carries its strength clause by clause, every founded
        year its Harsha bala, and every birth its own sahams, which need no
        place (`03-design/tajika-saham-strength.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )

        def found(varsha: Any) -> Any:
            return self.ctx.chart.found(
                instant=2447995.4895833335,
                place=observer,
                utc_offset_seconds=20700,
                varsha=varsha,
            )

        chart = found({
            "through": 2,
            "place": "birth",
            "sahams": "all",
            "saham_strength": {"natures": "CHAPTER", "friendship": "POSITIONAL", "weak_below": 5 * 3600},
            "harsha_rules": {"venus": "TWELFTH"},
        })
        for one in chart.praveshas:
            annual = one.annual
            assert annual is not None
            for saham in annual.sahams:
                near = SahamStrong.LORD_CONJOINS in saham.strong or SahamStrong.LORD_ASPECTS_SAHAM in saham.strong
                # The two (c) clauses negate each other: exactly one holds.
                self.assertNotEqual(near, SahamWeak.LORD_APART in saham.weak)
                self.assertEqual(len(saham.seven), 7)
                lord = next(s for s in saham.seven if s.graha == saham.lord)
                self.assertEqual(lord.company, SahamStrong.LORD_CONJOINS in saham.strong)
                self.assertIsInstance(saham.in_node_axis, bool)
                self.assertEqual(saham.handicapped, saham.house in (6, 8, 12))
            self.assertEqual(len(annual.harsha), 7)
            for h in annual.harsha:
                parts = sum([h.sthana, h.uchcha_swakshetra, h.stri_purusha, h.dina_ratri])
                self.assertEqual(h.total, 5 * parts)
        self.assertEqual(len(chart.sahams), 41)
        self.assertTrue(all(SahamStrong.WITH_YEAR_LORD not in one.strong for one in chart.sahams))
        # Without a place, the birth's sahams are what is answered.
        natal = found({"through": 1, "sahams": [Saham.PUNYA]})
        self.assertEqual([one.saham for one in natal.sahams], [Saham.PUNYA])
        self.assertIsNone(natal.praveshas[0].annual)

    def test_a_chart_carries_its_dashas_their_periods_and_the_chain_at_an_instant(self) -> None:
        """A chart's dashas cross whole: the balance, the periods to the
        settings' depth with their paths, and the chain at an instant read
        off them (`03-design/dasha-kernels.md`)."""
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        chart = self.ctx.chart.found(
            instant=2451545.0,
            place=observer,
            utc_offset_seconds=20700,
            dashas=[DashaSystem.VIMSHOTTARI, DashaSystem.CHARA],
        )
        self.assertEqual(
            self.ctx.chart.found(instant=2451545.0, place=observer, utc_offset_seconds=20700).dashas, []
        )
        dasha, chara = chart.dashas
        self.assertIs(dasha.system, DashaSystem.VIMSHOTTARI)
        assert dasha.balance is not None
        self.assertIs(dasha.balance.method, Balance.SPATIAL)
        self.assertTrue(0 < dasha.balance.remaining <= 1)
        self.assertIsNone(dasha.moon_span)
        self.assertEqual(dasha.depth, 3)
        self.assertEqual(len(dasha.periods), 9 + 81 + 729)
        first, second = dasha.periods[:2]
        self.assertEqual((first.path, first.level, first.span.from_jd), ("0", 1, 2451545.0))
        self.assertIs(first.lord, dasha.first_lord)
        self.assertEqual((second.path, second.level, second.lord), ("0/0", 2, dasha.first_lord))
        self.assertEqual(dasha.periods[-1].path, "8/8/8")
        self.assertIsNone(first.sign, "a nakshatra-seeded period is its lord's")

        # A sign-based dasha: no seed, no balance, twelve signs each divided
        # in twelve from its own sign.
        self.assertIs(chara.system, DashaSystem.CHARA)
        self.assertEqual((chara.seed, chara.balance), (None, None))
        self.assertEqual(len(chara.periods), 12 + 144 + 1728)
        maha, own = chara.periods[:2]
        self.assertEqual((maha.path, own.path, own.sign, maha.span.from_jd), ("0", "0/0", maha.sign, 2451545.0))
        self.assertIsInstance(maha.sign, Rashi)
        self.assertIs(chara.first_lord, maha.lord)
        self.assertEqual(len({p.sign for p in chara.periods if p.level == 1}), 12, "every sign once")
        self.assertEqual(len(chara.at(2451545.0 + 5000)), 3)

        instant = 2451545.0 + 5000
        chain = dasha.at(instant)
        self.assertEqual([period.level for period in chain], [1, 2, 3])
        self.assertTrue(all(p.span.from_jd <= instant < p.span.to_jd for p in chain))
        self.assertEqual(dasha.at(2451544.0), [], "before birth")

        with self.assertRaises(TeistroError) as caught:
            self.ctx.chart.found(
                instant=2451545.0,
                place=observer,
                utc_offset_seconds=0,
                dashas=[DashaSystem.VIMSHOTTARI, DashaSystem.PANCHASWARA],
            )
        self.assertEqual(caught.exception.field, "dashas[1]")

    def test_a_layout_of_your_own_is_registered_drawn_by_its_key_and_refused_by_its_field(self) -> None:
        """A shipped row copied, renamed and registered, drawn by its key,
        and a wrong row refused by its place and field
        (`03-design/chart-geometry.md` §7f)."""
        row = self.ctx.chart.layout("SOUTH_INDIAN")
        self.assertEqual(self.ctx.chart.layout(ChartLayout.SOUTH_INDIAN), row, "bare or full")
        self.assertEqual((row["shape"]["kind"], row["shape"]["direction"]), ("GRID", "CLOCKWISE"))
        with self.assertRaises(TeistroError) as unknown:
            self.ctx.chart.layout("ACME_KERALA")
        self.assertEqual(unknown.exception.field, "key")

        kerala: LayoutRow = {**row, "key": "ACME_KERALA"}
        observer = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        with self.teistro.context(profile=PROFILE, test_provider=True, layouts=[kerala]) as ctx:
            self.assertEqual(ctx.chart.layout("chart_layout.ACME_KERALA"), kerala)
            self.assertEqual(ctx.keys.name(ctx.keys.id("chart_layout.ACME_KERALA")), "chart_layout.ACME_KERALA")
            south, own = ctx.chart.found(
                instant=2451545.0,
                place=observer,
                utc_offset_seconds=20700,
                drawings=[(ChartLayout.SOUTH_INDIAN, Varga.D1), ("chart_layout.ACME_KERALA", Varga.D1)],
            ).drawings
            self.assertEqual(own.layout, "chart_layout.ACME_KERALA")
            self.assertEqual(south.layout, ChartLayout.SOUTH_INDIAN)
            self.assertEqual(own.cells, south.cells, "the same row draws the same chart")
            with self.assertRaises(TeistroError) as unregistered:
                ctx.chart.found(
                    instant=2451545.0,
                    place=observer,
                    utc_offset_seconds=0,
                    drawings=[("chart_layout.ACME_ODIA", Varga.D1)],
                )
            self.assertEqual(unregistered.exception.field, "drawings[0]")

        def refused(layouts: list[LayoutRow]) -> Optional[str]:
            with self.assertRaises(TeistroError) as caught:
                self.teistro.context(test_provider=True, layouts=layouts)
            return caught.exception.field

        self.assertEqual(refused([kerala, row]), "options.layouts_json[1].key")
        misspelt = {**kerala, "shape": {**kerala["shape"], "heading": "CLOCKWISE"}}
        self.assertEqual(refused([misspelt]), "options.layouts_json[0].shape.heading")  # type: ignore[list-item]


class ASpansTurns(WithLibrary):
    """A limb's member naming two days or none, and its end in ghatis
    (`03-design/nepal-day-measured.md`): Nepal's print, under the
    committee's Surya Siddhanta."""

    def tithis(self, y: int, m: int, d: int) -> list[Any]:
        """The day's tithi spans, read while the context is open."""
        with self.teistro.context(
            profile="nepali-committee", ephemeris=Ephemeris.SURYA_SIDDHANTA
        ) as ctx:
            days = ctx.almanac.of(
                from_date=date(Calendar.GREGORIAN, y, m, d),
                to_date=date(Calendar.GREGORIAN, y, m, d),
                place=Observer(
                    latitude_deg=Latitude(27.7172),
                    longitude_deg=Longitude(85.324),
                    altitude_m=Altitude(1400),
                ),
                utc_offset_seconds=20_700,
            )
            return list(days[0].tithi)

    def test_a_tithi_printed_day_and_night_holds_both_sunrises(self) -> None:
        tithis = self.tithis(2025, 4, 13)
        self.assertEqual(
            [span.member for span in tithis if span.sunrises is Sunrises.BOTH],
            [Tithi.KRISHNA_PRATIPADA],
        )

    def test_a_tithi_between_two_sunrises_holds_neither(self) -> None:
        tithis = self.tithis(2025, 4, 26)
        self.assertEqual(
            [span.sunrises for span in tithis],
            [Sunrises.OPENING, Sunrises.NEITHER, Sunrises.NEXT],
        )
        self.assertEqual(tithis[1].member, Tithi.KRISHNA_CHATURDASHI)

    def test_an_end_reads_in_ghatis_from_sunrise(self) -> None:
        # Chaturdashi ended at 22:16, sunrise 05:54: past 40 ghatis.
        ends = self.tithis(2026, 9, 25)[0].ends
        self.assertIn(ends.ghati, (40, 41))
        self.assertLess(max(ends.pala, ends.vipala), 60)


class ADaysSeason(WithLibrary):
    """A day's season is its solar month's, and a month begins on the day
    Nepal's calendar begins it (`03-design/ritu-measured.md`)."""

    def seasons(self, settings: Optional[dict[str, object]] = None) -> list[Ritu]:
        with self.teistro.context(
            profile=PROFILE, ephemeris=Ephemeris.BUILTIN, settings=settings
        ) as ctx:
            days = ctx.almanac.of(
                from_date=date(Calendar.GREGORIAN, 2026, 3, 13),
                to_date=date(Calendar.GREGORIAN, 2026, 3, 16),
                place=Observer(
                    latitude_deg=Latitude(27.7172),
                    longitude_deg=Longitude(85.324),
                    altitude_m=Altitude(1400),
                ),
                utc_offset_seconds=20_700,
            )
            return [day.ritu for day in days]

    def test_the_season_turns_on_the_first_of_chaitra(self) -> None:
        # 15 March 2026 is 1 Chaitra 2082: Vasanta from that day.
        self.assertEqual(
            self.seasons(),
            [Ritu.SHISHIRA, Ritu.SHISHIRA, Ritu.VASANTA, Ritu.VASANTA],
        )

    def test_the_lunar_month_names_its_own_season(self) -> None:
        # Amanta Phalguna runs to the new moon of 19 March: Shishira.
        self.assertEqual(
            self.seasons({"panchanga": {"ritu": "LUNAR"}}),
            [Ritu.SHISHIRA] * 4,
        )


class AJuneWeek(WithLibrary):
    """15 to 21 June 2024 at Kathmandu, Saturday first, under the settings
    a test names: the week the day's span lists are held over."""

    def days(
        self,
        settings: Optional[dict[str, object]] = None,
        lagnas: bool = False,
        homa_ahuti: bool = False,
    ) -> list[Any]:
        with self.teistro.context(
            profile=PROFILE, ephemeris=Ephemeris.BUILTIN, settings=settings
        ) as ctx:
            return list(
                ctx.almanac.of(
                    from_date=date(Calendar.GREGORIAN, 2024, 6, 15),
                    to_date=date(Calendar.GREGORIAN, 2024, 6, 21),
                    place=Observer(
                        latitude_deg=Latitude(27.7172),
                        longitude_deg=Longitude(85.324),
                        altitude_m=Altitude(1400),
                    ),
                    utc_offset_seconds=20_700,
                    lagnas=lagnas,
                    homa_ahuti=homa_ahuti,
                )
            )


class ADaysVarjyam(AJuneWeek):
    """Each star's four ghatis of poison, placed by Muhurta Chintamani's
    table unless `panchanga.varjyam` names another (C165)."""

    def test_a_varjyam_is_four_sixtieths_of_its_own_star(self) -> None:
        seen = 0
        for day in self.days():
            for window in day.varjyam:
                star = next(s for s in day.nakshatra if s.member is window.member)
                whole = window.whole.to_jd - window.whole.from_jd
                self.assertAlmostEqual(
                    whole * 15, star.whole.to_jd - star.whole.from_jd, places=6
                )
                self.assertGreaterEqual(window.whole.from_jd, star.whole.from_jd)
                self.assertLessEqual(window.inside.to_jd, day.window.to_jd)
                seen += 1
        self.assertIn(seen, range(5, 10))

    def test_none_leaves_the_day_without_one(self) -> None:
        days = self.days({"panchanga": {"varjyam": "NONE"}})
        self.assertEqual([len(day.varjyam) for day in days], [0] * len(days))


class ADaysAmritKalam(AJuneWeek):
    """Each star's four auspicious ghatis, placed by the table the
    published panchangas print unless `panchanga.amrit_kalam` names
    another (C677)."""

    def test_an_amrit_kalam_is_four_sixtieths_of_its_own_star(self) -> None:
        seen = 0
        for day in self.days():
            for window in day.amrit_kalam:
                star = next(s for s in day.nakshatra if s.member is window.member)
                whole = window.whole.to_jd - window.whole.from_jd
                self.assertAlmostEqual(
                    whole * 15, star.whole.to_jd - star.whole.from_jd, places=6
                )
                self.assertGreaterEqual(window.whole.from_jd, star.whole.from_jd)
                seen += 1
        self.assertIn(seen, range(5, 10))

    def test_the_commentarys_reading_follows_the_varjyam(self) -> None:
        days = self.days({"panchanga": {"amrit_kalam": "PRASNA_MARGA"}})
        paired = 0
        for day in days:
            for window in day.amrit_kalam:
                # The star's varjyam may have closed before the day began.
                for visha in (v for v in day.varjyam if v.member is window.member):
                    self.assertAlmostEqual(
                        window.whole.from_jd, visha.whole.to_jd, places=6
                    )
                    paired += 1
        self.assertGreater(paired, 0)

    def test_none_leaves_the_day_without_one(self) -> None:
        days = self.days({"panchanga": {"amrit_kalam": "NONE"}})
        self.assertEqual([len(day.amrit_kalam) for day in days], [0] * len(days))


class ADaysHomaAhuti(AJuneWeek):
    """The graha whose mouth an oblation falls in, asked for by
    `homa_ahuti=True`: the Moon's star counted from the Sun's in threes
    (Muhurta Chintamani, Nakshatra-prakarana v. 35; C751)."""

    def test_the_shares_tile_the_day(self) -> None:
        for day in self.days(homa_ahuti=True):
            shares = day.homa_ahuti
            self.assertGreaterEqual(len(shares), len(day.nakshatra))
            self.assertEqual(shares[0].inside.from_jd, day.window.from_jd)
            self.assertEqual(shares[-1].inside.to_jd, day.window.to_jd)
            for before, after in zip(shares, shares[1:]):
                self.assertEqual(before.whole.to_jd, after.whole.from_jd)
            for share in shares:
                self.assertTrue(share.member.full_key.startswith("graha."))

    def test_a_day_not_asked_carries_none(self) -> None:
        self.assertEqual([len(day.homa_ahuti) for day in self.days()], [0] * 7)


class ADaysLagnas(AJuneWeek):
    """Each sign rising from sunrise to the next sunrise, asked for by
    `lagnas=True`, from the ascendant `panchanga.lagna_table` names
    (C680, C681)."""

    def test_a_table_tiles_its_day(self) -> None:
        for day in self.days(lagnas=True):
            table = day.lagnas
            self.assertIn(len(table), range(13, 15))
            self.assertEqual(table[0].inside.from_jd, day.day.sunrise)
            self.assertEqual(table[-1].inside.to_jd, day.day.next_sunrise)
            self.assertLess(table[0].whole.from_jd, day.day.sunrise)
            for before, after in zip(table, table[1:]):
                self.assertEqual(before.whole.to_jd, after.whole.from_jd)
                self.assertEqual(after.member.id, (before.member.id + 1) % 12)

    def test_a_day_not_asked_carries_none(self) -> None:
        self.assertEqual([len(day.lagnas) for day in self.days()], [0] * 7)

    def test_the_sphere_reads_the_ayanamsha_it_names(self) -> None:
        lahiri = self.days(lagnas=True)[0].lagnas
        raman = self.days(
            {
                "panchanga": {
                    "lagna_table": {
                        "kind": "SPHERE",
                        "ayanamsha": {"kind": "CATALOGUED", "id": "RAMAN"},
                    }
                }
            },
            lagnas=True,
        )[0].lagnas
        # Raman's ayanamsha is some 1.4° short of Lahiri's, so the
        # sidereal lagna stands further on and each sign enters some five
        # minutes sooner. A sign entered just after sunrise under Lahiri
        # may have entered before it under Raman's, and the sign at sunrise
        # rises again before the next, so each entry past the day's first,
        # which sunrise cuts, is paired with Raman's entry of its sign within
        # the hour.
        paired = [
            (one, other)
            for one in lahiri[1:]
            for other in raman[1:]
            if other.member is one.member and abs(one.whole.from_jd - other.whole.from_jd) * 1440 < 60
        ]
        self.assertTrue(len(paired) >= 10, len(paired))
        for one, other in paired:
            sooner = (one.whole.from_jd - other.whole.from_jd) * 1440
            self.assertTrue(3 < sooner < 9, sooner)


class ADaysOmens(AJuneWeek):
    """The durmuhurtas marked on their muhurtas (C398), and the shool, the
    chandra vasa and the chandrashtama read off the day's spans (C402 to
    C404)."""

    @staticmethod
    def censured(day: Any) -> list[str]:
        daylight = sum(1 for muhurta in day.muhurtas if muhurta.daylight)
        return [
            f"D{k + 1}" if muhurta.daylight else f"N{k + 1 - daylight}"
            for k, muhurta in enumerate(day.muhurtas)
            if muhurta.durmuhurta
        ]

    def test_the_texts_censure_by_deity_and_raman_by_number(self) -> None:
        # Muhurta Chintamani's Tuesday names Agni, who presides over no
        # muhurta of the daylight, so its second is the night's seventh.
        self.assertEqual(
            [self.censured(day) for day in self.days()],
            [
                ["D1", "D2"],
                ["D14"],
                ["D9", "D12"],
                ["D4", "N7"],
                ["D8"],
                ["D6", "D12"],
                ["D4", "D9"],
            ],
        )
        tuesday = self.days({"panchanga": {"durmuhurta": "RAMAN"}})[3]
        self.assertEqual(self.censured(tuesday), ["D4", "D11"])

    def test_the_moon_s_signs_carry_her_dwelling_and_the_chandrashtama(self) -> None:
        shools = 0
        for day in self.days():
            self.assertEqual(len(day.chandra_vasa), len(day.moon_signs))
            self.assertEqual(len(day.chandrashtama), len(day.moon_signs))
            for sign, vasa, ashtama in zip(day.moon_signs, day.chandra_vasa, day.chandrashtama):
                self.assertEqual(vasa.whole, sign.whole)
                self.assertEqual(ashtama.whole, sign.whole)
                # The Moon stands in the eighth sign from the natal one.
                self.assertEqual((int(ashtama.member) + 7) % 12, int(sign.member))
            for shool in day.nakshatra_shool:
                self.assertIn(shool.whole, [star.whole for star in day.nakshatra])
                self.assertIsInstance(shool.member, Direction)
                shools += 1
        self.assertIn(shools, range(1, 4))

    def test_fire_follows_each_tithi_and_rahu_walks_the_daylight(self) -> None:
        # Muhurta Chintamani, Nakshatra-prakarana v. 36: the tithi from
        # Shukla Pratipada as 1, one more, the vara from Sunday as 1, by
        # four (C748); Jyotirnibandha p. 337's eight from the east (C749).
        place = {1: AgniVasa.SVARGA, 2: AgniVasa.PATALA}
        walk = [
            Direction.EAST,
            Direction.NORTHWEST,
            Direction.SOUTH,
            Direction.NORTHEAST,
            Direction.WEST,
            Direction.SOUTHEAST,
            Direction.NORTH,
            Direction.SOUTHWEST,
        ]
        for day in self.days():
            self.assertEqual([v.whole for v in day.agni_vasa], [t.whole for t in day.tithi])
            for tithi, vasa in zip(day.tithi, day.agni_vasa):
                remainder = (int(tithi.member) + 1 + 1 + int(day.day.vara) + 1) % 4
                self.assertEqual(vasa.member, place.get(remainder, AgniVasa.PRITHVI))
            self.assertEqual([span.member for span in day.rahu_vasa], walk)
            self.assertEqual(day.rahu_vasa[0].whole.from_jd, day.day.sunrise)
            self.assertAlmostEqual(day.rahu_vasa[-1].whole.to_jd, day.day.sunset, delta=1e-9)

    def test_the_inauspicious_yogas_follow_the_verse(self) -> None:
        # Muhurta Chintamani, Shubhashubha-prakarana vv. 8-9 (C760): the
        # dagdha, visha and hutashana tithis by number in either paksha,
        # Sunday first, and the Yamaghanta nakshatra; each yoga runs as its
        # limb does.
        rows = [(12, 4, 12), (11, 6, 6), (5, 7, 7), (3, 2, 8), (6, 8, 9), (8, 9, 10), (9, 7, 11)]
        yogas = (AshubhaYoga.DAGDHA, AshubhaYoga.VISHA, AshubhaYoga.HUTASHANA)
        stars = (
            Nakshatra.MAGHA,
            Nakshatra.VISHAKHA,
            Nakshatra.ARDRA,
            Nakshatra.MULA,
            Nakshatra.KRITTIKA,
            Nakshatra.ROHINI,
            Nakshatra.HASTA,
        )
        shunned = 0
        for day in self.days():
            vara = int(day.day.vara)
            expected = [
                (yoga, tithi.whole)
                for tithi in day.tithi
                for yoga, number in zip(yogas, rows[vara])
                if int(tithi.member) % 15 + 1 == number
            ] + [(AshubhaYoga.YAMAGHANTA, star.whole) for star in day.nakshatra if star.member is stars[vara]]
            expected.sort(key=lambda found: found[1].from_jd)
            self.assertEqual([(span.member, span.whole) for span in day.ashubha_yogas], expected)
            shunned += len(expected)
        self.assertGreater(shunned, 0)

    def test_bhadra_and_shiva_dwell_where_their_sources_put_them(self) -> None:
        # Muhurta Chintamani, Shubhashubha-prakarana v. 45 (C820): Bhadra
        # dwells by the Moon's sign, Aries first, inside a Vishti; and the
        # Surya Panchanga's Shiva vasa, (2t + 5) mod 7 over the tithi t
        # from 1 (C750).
        loka = "SSSMMPPSPPMM"
        lokas = {"S": "SVARGA", "M": "MARTYA", "P": "PATALA"}
        shiva = ("SHMASHANA", "KAILASA", "GAURI", "VRISHABHA", "SABHA", "BHOJANA", "KRIDA")
        dwelt = 0
        for day in self.days():
            for span in day.bhadra_vasa:
                vishti = [
                    k
                    for k in day.karana
                    if k.member.name == "VISHTI" and k.whole.from_jd <= span.whole.from_jd and span.whole.to_jd <= k.whole.to_jd
                ]
                self.assertEqual(len(vishti), 1)
                (sign,) = [s for s in day.moon_signs if s.whole.from_jd <= span.whole.from_jd < s.whole.to_jd]
                self.assertEqual(span.member.name, lokas[loka[int(sign.member)]])
                dwelt += 1
            self.assertEqual(
                [(span.member.name, span.whole) for span in day.shiva_vasa],
                [(shiva[(2 * (int(tithi.member) + 1) + 5) % 7], tithi.whole) for tithi in day.tithi],
            )
            self.assertLessEqual(len(day.named_panchaka), 1 if day.panchaka else 0)
        self.assertGreater(dwelt, 0)

    def test_mithuna_s_punya_kala_falls_in_one_daylight(self) -> None:
        # The Sun entered Mithuna on 15 June 2024: one day of the week holds
        # its punya kala, inside that day's daylight (Dharmasindhu p. 2, C752).
        held = [(day, kala) for day in self.days() for kala in day.punya_kala]
        self.assertEqual(len(held), 1)
        day, kala = held[0]
        self.assertIs(kala.member, Rashi.GEMINI)
        self.assertGreaterEqual(kala.inside.from_jd, day.day.sunrise)
        self.assertLessEqual(kala.inside.to_jd, day.day.sunset)
        self.assertLess(kala.inside.from_jd, kala.inside.to_jd)
        # Its maha punya kala lies inside the window (C2421).
        [maha] = day.maha_punya_kala
        self.assertIs(maha.member, Rashi.GEMINI)
        self.assertGreaterEqual(maha.inside.from_jd, kala.inside.from_jd)
        self.assertLessEqual(maha.inside.to_jd, kala.inside.to_jd)
        self.assertLess(maha.inside.from_jd, maha.inside.to_jd)


class AnAlmanacDay(WithLibrary):
    """The day's own columns, read through the accessors that decode them.

    Every one of these had never run from Python: the Node and Dart
    bindings exercise their own decoders and this one's examples print
    the limbs and the periods, leaving the rest of a day — its ayana, its
    Brahma muhurta, the arcs and the signs the luminaries stood in —
    decoded by nothing (`03-design/binding-exercise-measured.md`).
    """

    def setUp(self) -> None:
        self.ctx = self.teistro.context(
            profile=PROFILE, locale=LOCALE, test_provider=True
        )
        self.week = self.ctx.almanac.of(
            from_date=date(Calendar.GREGORIAN, 2024, 6, 17),
            to_date=date(Calendar.GREGORIAN, 2024, 6, 19),
            place=Observer(
                latitude_deg=Latitude(27.7172),
                longitude_deg=Longitude(85.324),
                altitude_m=Altitude(1400),
            ),
            utc_offset_seconds=20_700,
        )

    def tearDown(self) -> None:
        self.ctx.close()

    def test_a_batch_carries_the_place_and_each_day_its_window(self) -> None:
        self.assertAlmostEqual(float(self.week.place.latitude_deg), 27.7172, places=4)
        # The window is the day's, not the batch's: it is what that day's
        # spans are clipped to.
        window = self.week.at(0).window
        self.assertLess(window.from_jd, window.to_jd)
        # A per-day list's rows are found by the range the batch keeps.
        start, end = self.week.range("kaalas", 0)
        self.assertLessEqual(start, end)

    def test_every_day_decodes_the_columns_nothing_else_reads(self) -> None:
        for day in self.week:
            # Which half of the year, and where not to travel.
            self.assertTrue(day.ayana.full_key.startswith("ayana."))
            # Mid-June: the Sun in Gemini, Grishma by every reading.
            self.assertEqual(day.ritu, Ritu.GRISHMA)
            self.assertTrue(day.disha_shool.full_key.startswith("direction."))
            # The signs the luminaries stood in: two only on a sankranti.
            self.assertGreaterEqual(len(day.moon_signs), 1)
            self.assertGreaterEqual(len(day.sun_signs), 1)
            # Lists that are empty on most days and must still decode.
            self.assertIsInstance(day.panchaka, list)
            self.assertIsInstance(day.muhurta_yogas, list)
            # Brahma muhurta is absent only when the night before is not
            # known, which is the polar case and not this one.
            brahma = day.brahma
            self.assertIsNotNone(brahma)
            assert brahma is not None
            self.assertLess(brahma.from_jd, brahma.to_jd)


class AMundaneChart(WithLibrary):
    """`chart.mundane`, `chart.relocated` and `chart.astrocartography`
    (`03-design/mundane-charts.md`, `03-design/astrocartography.md`)."""

    def test_the_moment_is_found_and_the_chart_cast_there(self) -> None:
        # The Aries ingress of 2024 (USNO, 20 March 03:06 UTC).
        place = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            aries = ctx.chart.mundane(kind=MundaneKind.ARIES_INGRESS, year=2024, place=place)
            self.assertEqual(aries.kind, MundaneKind.ARIES_INGRESS)
            self.assertLess(abs(aries.instant - (2460389.5 + (3 + 6 / 60) / 24)), 2 / 1440)
            self.assertEqual(aries.chart.kind, ChartKind.MUNDANE)
            self.assertTrue(aries.provenance.input_hash)
            new_moon = ctx.chart.mundane(
                kind="NEW_MOON_BEFORE_INGRESS", year=2024, ingress="mundane_kind.ARIES_INGRESS", place=place
            )
            assert new_moon.ingress is not None
            self.assertEqual(new_moon.ingress.kind, MundaneKind.ARIES_INGRESS)
            self.assertLess(new_moon.instant, new_moon.ingress.instant)
            event = ctx.chart.mundane(
                kind=MundaneKind.EVENT,
                event=MundaneEvent(name="A founding", instant=2451545.0, source="a record"),
                place=place,
                utc_offset_seconds=20700,
            )
            self.assertEqual(event.chart.kind, ChartKind.EVENT)
            self.assertEqual((event.name, event.source, event.instant), ("A founding", "a record", 2451545.0))
            with self.assertRaises(TeistroError) as caught:
                ctx.chart.mundane(kind=MundaneKind.EVENT, year=2024, place=place)
            self.assertTrue((caught.exception.field or "").startswith("mundane."))

    def test_a_relocation_and_the_lines_answer_their_places(self) -> None:
        london = Observer(latitude_deg=Latitude(51.5), longitude_deg=Longitude(-0.12), altitude_m=Altitude(0))
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            moved = ctx.chart.relocated(instant=2447000.25, places=[london], house_system=HouseSystem.PLACIDUS)
            self.assertEqual(len(moved.places), 1)
            here = moved.places[0]
            self.assertEqual((len(here.cusps_deg), here.house_system), (12, HouseSystem.PLACIDUS))
            self.assertLess(abs(here.cusps_deg[0] - here.ascendant_deg), 1e-9)
            with self.assertRaises(TeistroError) as caught:
                ctx.chart.relocated(instant=2447000.25, places=[])
            self.assertEqual(caught.exception.field, "relocated.places")
            lines = ctx.chart.astrocartography(instant=2447000.25, bodies=[Graha.SUN, "MOON"], step_deg=5)
            self.assertEqual([line.angle for line in lines.lines], ["MC", "IC", "ASC", "DSC"] * 2)
            self.assertEqual(lines.lines[0].body, Graha.SUN)
            self.assertTrue(all(line.points for line in lines.lines))
            with self.assertRaises(TeistroError) as caught:
                ctx.chart.astrocartography(instant=2447000.25, step_deg=0)
            self.assertEqual(caught.exception.field, "astrocartography.stepDeg")

