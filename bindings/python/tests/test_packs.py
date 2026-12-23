"""Signed packs and zones through the Python layer: a zone pack, a change pack and a
sunrise pack (`03-design/zone-packs.md`, `03-design/change-packs.md`,
`03-design/sunrise-packs.md`).

A change or sunrise pack is of one library's sky, so none can be kept here
to load: the parity gate signs a pair over the build it checks and loads
them in every binding. What is held here is what a context answers before
one, and every refusal, each leaving the context as it was.
"""

from __future__ import annotations

from typing import Any, Callable, Dict

from teistro import (
    Altitude,
    Calendar,
    Context,
    Ephemeris,
    Latitude,
    Longitude,
    Observer,
    Status,
    TeistroError,
    date,
    fixed_zone,
    iana_zone,
    local_mean_zone,
)

from .support import PROFILE, WithLibrary

#: One zone of an imagined release, with its publisher's signature and
#: key: the pack the parity gate loads.
ZONES = (
    b'{"format":"teistro.zones/1","version":"2099a","zones":{"Asia/Kathmandu":"VFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA'
    b'AAAAAAAAAAAAAAQAAAAEAAAAAAAAAVFppZjIAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAACAAAAAwAAABD/////ofJ9hAAAAAAeGDCoAQI'
    b'AAE/8AAAAAE1YAAQAAFDcAApMTVQAKzA1MzAAKzA1NDUACjwrMDU0NT4tNTo0NQo="},"links":{"Asia/Katmandu":"Asia/Kathmandu"}}'
)
SIGNATURE = bytes.fromhex(
    "73a4a729d2d30fdf174da7411bf20d8ff297231d816d0004b7435b6e7b70449d"
    "2e128616f7fb7cdcb2d6d0aecab2e1a287f806da782520c99bfe770dd0b9b406"
)
KEY = bytes.fromhex("ea4a6c63e29c520abef5507b132ec5f9954776aebebe7b92421eea691446d22c")

Load = Callable[[bytes, bytes, bytes], object]


class SignedPacks(WithLibrary):
    """What each loader answers and refuses."""

    def context(self) -> Context:
        ctx = self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN)
        self.addCleanup(ctx.close)
        return ctx

    def refused(self, load: Load, pack: bytes, signature: bytes, key: bytes) -> str:
        """The field a refusal names."""
        with self.assertRaises(TeistroError) as caught:
            load(pack, signature, key)
        self.assertEqual(caught.exception.status, Status.INVALID_ARG, str(caught.exception))
        return str(caught.exception.field)

    def test_a_signed_zone_pack_replaces_the_database(self) -> None:
        ctx = self.context()
        before = ctx.time.zone_database()
        self.assertEqual((before.source, before.version), ("EMBEDDED", before.bundled))
        loaded = ctx.time.load_zones(ZONES, SIGNATURE, KEY, at_least="2099a")
        self.assertEqual((loaded.source, loaded.version, loaded.zones), ("PACK", "2099a", 2))
        self.assertEqual(loaded.bundled, before.bundled)
        self.assertEqual(ctx.time.zone_database(), loaded)

    def test_a_refused_zone_pack_leaves_the_database(self) -> None:
        ctx = self.context()
        before = ctx.time.zone_database()
        zones = ctx.time.load_zones
        self.assertEqual(self.refused(zones, ZONES + b" ", SIGNATURE, KEY), "signature")
        self.assertEqual(self.refused(zones, ZONES, SIGNATURE[:-1], KEY), "signature")
        with self.assertRaises(TeistroError) as older:
            zones(ZONES, SIGNATURE, KEY, at_least="2099b")
        self.assertEqual(older.exception.status, Status.INVALID_ARG)
        self.assertEqual(ctx.time.zone_database(), before)

    def test_a_refused_almanac_pack_leaves_the_context_with_none(self) -> None:
        ctx = self.context()
        almanac = ctx.almanac
        for load in (almanac.load_change_pack, almanac.load_sunrise_pack):
            with self.subTest(load=load.__name__):
                self.assertEqual(self.refused(load, b"", SIGNATURE, KEY), "signature")
                self.assertEqual(self.refused(load, ZONES, SIGNATURE[:-1], KEY), "signature")
                self.assertEqual(self.refused(load, ZONES, SIGNATURE, KEY[:-1]), "key")
                # Signed by its publisher, and no almanac pack at all.
                self.assertEqual(self.refused(load, ZONES, SIGNATURE, KEY), "format")
        self.assertIsNone(almanac.change_pack())
        self.assertIsNone(almanac.sunrise_pack())


class ClocksAndZones(WithLibrary):
    """A chart's clock and a range's: an offset, or each kind of zone."""

    PLACE = Observer(latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400))

    def test_a_chart_is_on_an_offset_or_a_zone_and_never_both(self) -> None:
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            birth: Dict[str, Any] = {"instants": [2461192.760417], "place": self.PLACE}
            zone = iana_zone("Asia/Kathmandu")
            self.assertEqual(ctx.chart.found_many(**birth, zone=zone).at(0).utc_offset_seconds, 20700)
            with self.assertRaisesRegex(TypeError, "utc_offset_seconds: a chart names its clock"):
                ctx.chart.found_many(**birth)
            with self.assertRaisesRegex(TypeError, "zone: a chart is on utc_offset_seconds or a zone, not both"):
                ctx.chart.found_many(**birth, utc_offset_seconds=20700, zone=zone)

    def test_a_sunrise_is_one_instant_on_every_kind_of_zone(self) -> None:
        """Nepal's zone, the fixed offset it is on, and the place's own mean
        time each name their clock, and the sun rises once."""
        day = date(Calendar.GREGORIAN, 2026, 11, 1)
        with self.teistro.context(profile=PROFILE, ephemeris=Ephemeris.BUILTIN) as ctx:
            asked: Dict[str, Any] = {"from_date": day, "to_date": day, "place": self.PLACE}
            zones = (iana_zone("Asia/Kathmandu"), fixed_zone(20700), local_mean_zone(Longitude(85.324)))
            read = []
            for zone in zones:
                month = ctx.almanac.in_zone(**asked, zone=zone)
                clock = month.provenance.time.clock
                assert clock is not None
                read.append((clock.source, clock.offset, month.at(0).day.sunrise))
        # The place's own mean time: 85.324 degrees at 240 seconds each.
        self.assertEqual([row[:2] for row in read], [("IANA", 20700), ("MANUAL", 20700), ("LOCAL_MEAN", 20478)])
        for _, _, sunrise in read:
            self.assertAlmostEqual(sunrise, read[0][2], places=7)
