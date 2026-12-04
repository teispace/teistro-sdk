"""The binding gives back the native memory it takes
(`docs/05-testing/01-quality-bar.md`, "leak checks per binding").

A context, a chart and a positions answer each hold memory the library
allocated, which only the binding's frees give back: `close`, the
finaliser of a context dropped unclosed, and the free after a blob is
copied out. The measure is the C allocator's own count of the bytes in
use, which the library's allocations go through: `malloc_zone_statistics`
on macOS and glibc's `mallinfo2` on Linux. The resident set will not do:
on macOS a process keeping thousands of contexts was seen to *shrink*
from 2.3 GB to 1.0 GB as the system compressed the idle pages.

Each family runs its cycles once to settle, then `RUNS` times measured,
and at least one measured run must leave the bytes in use within
`BUDGET` of where it began: a leak grows them in every run, while what
the interpreter allocates for itself moves them a little, and now and
then once. A context is about two megabytes, so one kept a cycle
overruns the budget at once; a leak of 150 bytes a cycle overruns it
over the cycles of one run. Where the allocator also counts its blocks
(macOS), a run leaving fewer than one new block in `BLOCKS_PER` cycles
passes as well: a leak leaves at least one block every cycle, while the
interpreter and the allocator warming up leave a few large ones (Node's
test read 79 to 103 KB a run on a CI runner in 80 blocks at most). A
control cycle that allocates and frees nothing must fail. Where the
allocator cannot be read (Windows, musl), the test is skipped.

It is skipped on Intel macOS too, where the zones' `size_in_use` is not
the bytes live. There it climbed about 1.5 MB every 2000 positions calls
with the nano zone on or off and the memo off, while `heap(1)` counted
the same 34 241 blocks after 500 calls and after 4500, and the library's
own counting-allocator test (`crates/ffi/tests/leaks.rs`) got every byte
back on the same runner. The same build reads flat on Apple silicon.

And under a sanitizer gate (`$TEISTRO_SANITIZER`), whose runtime owns
`malloc` and holds freed blocks back on purpose, so they never read as
given back.
"""

from __future__ import annotations

import ctypes
import gc
import os
import platform
import sys
import unittest
from typing import Callable, List, NamedTuple, Optional

from teistro import Altitude, Body, Ephemeris, Latitude, Longitude, Observer
from tests.support import LOCALE, PROFILE, WithLibrary

#: How far the bytes in use may move over a measured run.
BUDGET = 64 * 1024

#: The cycles of one run.
CYCLES = 500

#: The measured runs of each family.
RUNS = 3

#: The cycles a run may spend per new block, where blocks are counted.
BLOCKS_PER = 4


class _ZoneStatistics(ctypes.Structure):
    """macOS's `malloc_statistics_t`."""

    _fields_ = [
        ("blocks_in_use", ctypes.c_uint),
        ("size_in_use", ctypes.c_size_t),
        ("max_size_in_use", ctypes.c_size_t),
        ("size_allocated", ctypes.c_size_t),
    ]


class _Mallinfo2(ctypes.Structure):
    """glibc's `struct mallinfo2`."""

    _fields_ = [
        (name, ctypes.c_size_t)
        for name in (
            "arena",
            "ordblks",
            "smblks",
            "hblks",
            "hblkhd",
            "usmblks",
            "fsmblks",
            "uordblks",
            "fordblks",
            "keepcost",
        )
    ]


class Counts(NamedTuple):
    """The allocator's bytes in use, and its blocks where it counts them."""

    bytes: int
    blocks: Optional[int]


#: The C library, whose `malloc` and `free` the control cycle calls.
LIBC = None if sys.platform == "win32" else ctypes.CDLL(None)


def _reader() -> Optional[Callable[[], Counts]]:
    """How to read the allocator, where it says."""
    libc = LIBC
    if libc is None:
        return None
    if sys.platform == "darwin":
        if platform.machine() == "x86_64":
            return None
        statistics = libc.malloc_zone_statistics
        statistics.argtypes = [ctypes.c_void_p, ctypes.POINTER(_ZoneStatistics)]
        statistics.restype = None

        def zones() -> Counts:
            stats = _ZoneStatistics()
            statistics(None, ctypes.byref(stats))
            return Counts(int(stats.size_in_use), int(stats.blocks_in_use))

        return zones
    mallinfo2 = getattr(libc, "mallinfo2", None)
    if mallinfo2 is None:
        return None
    mallinfo2.argtypes = []
    mallinfo2.restype = _Mallinfo2

    def arenas() -> Counts:
        info = mallinfo2()
        # The small blocks in use and the large ones mapped on their own;
        # glibc counts the free chunks, not the blocks in use.
        return Counts(int(info.uordblks + info.hblkhd), None)

    return arenas


IN_USE = _reader()


@unittest.skipIf(IN_USE is None, "the allocator's bytes in use cannot be read faithfully here")
@unittest.skipIf(
    bool(os.environ.get("TEISTRO_SANITIZER")),
    "a sanitizer's runtime holds freed blocks back",
)
class NothingIsKept(WithLibrary):
    def assert_gives_back(self, cycle: Callable[[], None]) -> None:
        """At least one of `RUNS` runs grows the bytes in use within `BUDGET`.

        Or, where blocks are counted, leaves fewer than one new block in
        `BLOCKS_PER` cycles. A failure names every run's growth and one
        run's over four times the cycles: a leak grows with the cycles, and
        what the allocator keeps for itself does not.
        """
        assert IN_USE is not None
        read = IN_USE

        def run(cycles: int) -> Counts:
            gc.collect()
            before = read()
            for _ in range(cycles):
                cycle()
            gc.collect()
            after = read()
            blocks = None if before.blocks is None or after.blocks is None else after.blocks - before.blocks
            return Counts(after.bytes - before.bytes, blocks)

        def counted(one: Counts) -> str:
            return f"{one.bytes}" if one.blocks is None else f"{one.bytes} ({one.blocks} blocks)"

        run(CYCLES)
        grown = [run(CYCLES) for _ in range(RUNS)]
        least = min(one.bytes for one in grown)
        if least <= BUDGET:
            return
        blocks = [one.blocks for one in grown]
        fewest = None if None in blocks else min(b for b in blocks if b is not None)
        if fewest is not None and fewest * BLOCKS_PER < CYCLES:
            return
        longer = run(4 * CYCLES)
        self.fail(
            f"the bytes in use grew {', '.join(counted(one) for one in grown)} over {RUNS} runs "
            f"of {CYCLES} cycles ({least / CYCLES:.0f} a cycle at least), and {counted(longer)} "
            f"over {4 * CYCLES}; the budget is {BUDGET}"
            + ("" if fewest is None else f", or fewer than one new block in {BLOCKS_PER} cycles")
        )

    def test_a_cycle_that_frees_nothing_is_a_leak(self) -> None:
        # The control: 4 KiB a cycle grows every run 32 times past the budget
        # and leaves a block a cycle, so the gate must refuse it; at 256 bytes
        # (twice the budget a run) a runtime freeing its own memory can hide it.
        assert LIBC is not None
        malloc = LIBC.malloc
        malloc.argtypes = [ctypes.c_size_t]
        malloc.restype = ctypes.c_void_p
        free = LIBC.free
        free.argtypes = [ctypes.c_void_p]
        free.restype = None
        kept: List[Optional[int]] = []
        try:
            with self.assertRaisesRegex(AssertionError, "the bytes in use grew"):
                self.assert_gives_back(lambda: kept.append(malloc(4096)))
        finally:
            for block in kept:
                free(block)

    def test_a_context_closed_or_dropped_gives_back_its_memory(self) -> None:
        def closed() -> None:
            with self.teistro.context(test_provider=True) as ctx:
                self.assertTrue(ctx.profile)

        def dropped() -> None:
            ctx = self.teistro.context(test_provider=True)
            self.assertTrue(ctx.profile)

        for cycle in (closed, dropped):
            with self.subTest(cycle=cycle.__name__):
                self.assert_gives_back(cycle)

    def test_charts_and_positions_give_back_their_answers(self) -> None:
        place = Observer(
            latitude_deg=Latitude(27.7172), longitude_deg=Longitude(85.324), altitude_m=Altitude(1400)
        )
        with self.teistro.context(profile=PROFILE, locale=LOCALE, ephemeris=Ephemeris.BUILTIN) as ctx:

            def answered() -> None:
                ctx.chart.found(instant=2451545.0, place=place, utc_offset_seconds=20700)
                ctx.positions(instants=[2451545.0, 2451546.0], bodies=[Body.SUN, Body.MOON])

            self.assert_gives_back(answered)


if __name__ == "__main__":
    unittest.main()
