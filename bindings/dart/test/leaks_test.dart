// The binding gives back the native memory it takes
// (`docs/05-testing/01-quality-bar.md`, "leak checks per binding"), read as
// the Python binding's `tests/test_leaks.py` reads it: the C allocator's own
// count of the bytes in use, `malloc_zone_statistics` on macOS and glibc's
// `mallinfo2` on Linux. The resident set will not do, since macOS compresses
// idle pages and a process keeping its contexts shrinks. Where the process
// carries gperftools' tcmalloc, which can take `malloc` from glibc, its own
// count of the bytes allocated is read instead. Whichever counter is read must
// see a mebibyte this file allocates before it is trusted, or the file skips:
// a counter that cannot see the process's `malloc` passes every leak (on Linux
// the control's leak went unseen in verify, 2026-12-03).
//
// Each family runs its cycles once to settle, then `runs` times measured, and
// at least one measured run must leave the bytes in use within `budget` of
// where it began: a leak grows them in every run, while what the VM allocates
// for itself moves them a little, and now and then once. Where the allocator
// also counts its blocks (macOS), a run leaving fewer than one new block in
// `blocksPer` cycles passes as well: a leak leaves at least one block every
// cycle, while the VM warming up leaves a few large ones. A control cycle
// that allocates and frees nothing must fail. Unread on Windows,
// on musl, and on Intel macOS, whose zones' `size_in_use` is not the bytes
// live (the Python test says why).
//
// A context dropped undisposed is freed by its `NativeFinalizer` when the VM
// collects it. A test cannot ask the VM to collect directly, so the file
// starts the VM's own service and asks it for an allocation profile taken
// after a full collection, as the `leak_tracker` package does.
//
// Tagged `leaks`, so it runs alone (`dart_test.yaml`): another file run
// beside it allocates from the same allocator.
@Tags(['leaks'])
library;

import 'dart:developer';
import 'dart:ffi';
import 'dart:isolate';

import 'package:ffi/ffi.dart';
import 'package:teistro/teistro.dart';
import 'package:test/test.dart';
import 'package:vm_service/vm_service_io.dart';

/// How far the bytes in use may move over a measured run.
const budget = 64 * 1024;

/// The cycles of one run.
const cycles = 500;

/// The measured runs of each family.
const runs = 3;

/// The cycles a run may spend per new block, where blocks are counted.
const blocksPer = 4;

/// The allocator's bytes in use, and its blocks where it counts them.
typedef Counts = ({int bytes, int? blocks});

/// macOS's `malloc_statistics_t`.
final class _ZoneStatistics extends Struct {
  @UnsignedInt()
  external int blocksInUse;
  @Size()
  external int sizeInUse;
  @Size()
  external int maxSizeInUse;
  @Size()
  external int sizeAllocated;
}

/// glibc's `struct mallinfo2`.
final class _Mallinfo2 extends Struct {
  @Size()
  external int arena;
  @Size()
  external int ordblks;
  @Size()
  external int smblks;
  @Size()
  external int hblks;
  @Size()
  external int hblkhd;
  @Size()
  external int usmblks;
  @Size()
  external int fsmblks;
  @Size()
  external int uordblks;
  @Size()
  external int fordblks;
  @Size()
  external int keepcost;
}

/// How to read the allocator, where it says.
Counts Function()? _reader() {
  final process = DynamicLibrary.process();
  switch (Abi.current()) {
    case Abi.macosArm64:
      final statistics = process.lookupFunction<
        Void Function(Pointer<Void>, Pointer<_ZoneStatistics>),
        void Function(Pointer<Void>, Pointer<_ZoneStatistics>)
      >('malloc_zone_statistics');
      // Allocated once, so reading allocates nothing it then counts.
      final stats = calloc<_ZoneStatistics>();
      return () {
        statistics(nullptr, stats);
        return (bytes: stats.ref.sizeInUse, blocks: stats.ref.blocksInUse);
      };
    case Abi.linuxX64 || Abi.linuxArm64:
      if (process.providesSymbol(_tcmallocProperty)) {
        print('leaks: reading tcmalloc');
        final property = process.lookupFunction<
          Int Function(Pointer<Utf8>, Pointer<Size>),
          int Function(Pointer<Utf8>, Pointer<Size>)
        >(_tcmallocProperty);
        // Allocated once, so reading allocates nothing it then counts.
        final name = 'generic.current_allocated_bytes'.toNativeUtf8();
        final value = calloc<Size>();
        return () {
          if (property(name, value) == 0) {
            throw StateError('tcmalloc has no $name');
          }
          return (bytes: value.value, blocks: null);
        };
      }
      if (!process.providesSymbol('mallinfo2')) {
        return null;
      }
      print('leaks: reading mallinfo2');
      final mallinfo2 = process
          .lookupFunction<_Mallinfo2 Function(), _Mallinfo2 Function()>(
            'mallinfo2',
          );
      return () {
        final info = mallinfo2();
        // The small blocks in use and the large ones mapped on their own;
        // glibc counts the free chunks, not the blocks in use. Of the main
        // arena only, so the gate runs this file with MALLOC_ARENA_MAX=1
        // (xtask/src/dart_binding.rs).
        return (bytes: info.uordblks + info.hblkhd, blocks: null);
      };
    default:
      return null;
  }
}

/// gperftools' C entry to its counters, where the process carries tcmalloc.
const _tcmallocProperty = 'MallocExtension_GetNumericProperty';

/// [read] when it sees a mebibyte allocated through `malloc`, in blocks as
/// small as the binding's, and null when it does not.
Counts Function()? _seeing(Counts Function()? read) {
  if (read == null) {
    return null;
  }
  const blocks = 1024;
  final before = read().bytes;
  final held = [for (var at = 0; at < blocks; at += 1) malloc<Uint8>(1024)];
  final grown = read().bytes - before;
  held.forEach(malloc.free);
  return grown >= blocks * 1024 ~/ 2 ? read : null;
}

final Counts Function()? inUse = _seeing(_reader());

/// A full collection through the VM's service, or null when the service
/// will not start.
Future<Future<void> Function()?> _collector() async {
  final info = await Service.controlWebServer(
    enable: true,
    silenceOutput: true,
  );
  final uri = info.serverWebSocketUri;
  final isolate = Service.getIsolateId(Isolate.current);
  if (uri == null || isolate == null) {
    return null;
  }
  final service = await vmServiceConnectUri(uri.toString());
  return () async {
    await service.getAllocationProfile(isolate, gc: true);
  };
}

/// At least one of [runs] runs of [cycle] grows the bytes in use within
/// [budget], or, where blocks are counted, leaves fewer than one new block
/// in [blocksPer] cycles, or the lesser of two runs of four times the cycles grows under
/// three times the least of them. A failure names every run's growth: a
/// leak grows with the cycles, and what the allocator
/// keeps for itself does not. With [collect], each run is read after a
/// full collection once the bytes in use stop moving, so what finalisers
/// free is counted as freed.
Future<void> givesBack(
  void Function() cycle, {
  Future<void> Function()? collect,
}) async {
  final read = inUse!;
  // A finaliser runs on its own schedule, so a read after one collection
  // is a guess about the machine: collect until two reads agree.
  Future<Counts> settled() async {
    final collector = collect;
    if (collector == null) {
      return read();
    }
    Counts? last;
    for (var pass = 0; pass < 100; pass += 1) {
      await collector();
      await Future<void>.delayed(const Duration(milliseconds: 10));
      final now = read();
      if (last != null && (now.bytes - last.bytes).abs() <= 4096) {
        return now;
      }
      last = now;
    }
    return last!;
  }

  Future<Counts> run(int count) async {
    final before = await settled();
    for (var at = 0; at < count; at += 1) {
      cycle();
    }
    final after = await settled();
    final (was, now) = (before.blocks, after.blocks);
    return (
      bytes: after.bytes - before.bytes,
      blocks: was == null || now == null ? null : now - was,
    );
  }

  String counted(Counts one) =>
      one.blocks == null
          ? '${one.bytes}'
          : '${one.bytes} (${one.blocks} blocks)';

  await run(cycles);
  final grown = [for (var at = 0; at < runs; at += 1) await run(cycles)];
  // Said whether it passes or not: a control that passes explains nothing.
  print('leaks: a run grew ${grown.map(counted).join(', ')}');
  final least = grown.map((one) => one.bytes).reduce((a, b) => a < b ? a : b);
  if (least <= budget) {
    return;
  }
  final blocks = [for (final one in grown) one.blocks];
  final fewest =
      blocks.contains(null)
          ? null
          : blocks.whereType<int>().reduce((a, b) => a < b ? a : b);
  if (fewest != null && fewest * blocksPer < cycles) {
    return;
  }
  // A leak grows four times over four times the cycles; what the allocator
  // reserves for itself does not, so a longer run under three times the
  // least is the allocator's (CI read 4 MiB a run and 262 KB over four
  // runs). The
  // least of two longer runs is read, as the shorter runs' least is: a leak
  // grows every run, and the allocator's noise only some (CI read
  // [910416, 12172592, 100736] and then 1277728 over one longer run).
  //
  // A leak costs the same every cycle, so four times the cycles grow four
  // times the bytes; the allocator's reserve grows less with each run, so
  // the bytes a cycle fall as the run lengthens (CI read 279 a cycle over
  // 500 and 188 over 2000, 2.7 times the bytes, with the disposed twin of
  // the same run flat). Under three times is the allocator's.
  final longer = [for (var at = 0; at < 2; at += 1) await run(4 * cycles)];
  final leastLonger = longer
      .map((one) => one.bytes)
      .reduce((a, b) => a < b ? a : b);
  print('leaks: a longer run grew ${longer.map(counted).join(', ')}');
  if (leastLonger < 3 * least) {
    return;
  }
  fail(
    'the bytes in use grew ${grown.map(counted).join(', ')} over $runs runs '
    'of $cycles cycles (${least ~/ cycles} a cycle at least), and '
    '${longer.map(counted).join(', ')} over two runs of ${4 * cycles}; the '
    'budget is $budget'
    '${fewest == null ? '' : ', or fewer than one new block in $blocksPer cycles'}',
  );
}

void main() {
  final teistro = Teistro.open();
  final skip =
      inUse == null
          ? "the allocator's bytes in use cannot be read faithfully here, "
              "or the counter read does not see this process's malloc"
          : null;

  test('a cycle that frees nothing is a leak', skip: skip, () async {
    // The control: a leak the gate must refuse, so it has to stand clear of
    // the VM's own noise. Where blocks are counted, 4 KiB a cycle does: it
    // leaves a block a cycle. Where only bytes are, a run's noise has read
    // 4 MiB and once 12 MiB, and 4 KiB a cycle is 2 MiB a run, so the noise
    // could hide it (linux-arm64, 2026-12-04 at 256 bytes and 2026-12-22 at
    // 4 KiB); 64 KiB a cycle is 32 MiB a run. A smaller leak may pass there
    // by the same noise, and macOS is what refuses it.
    final leaked = inUse!().blocks == null ? 64 * 1024 : 4096;
    final kept = <Pointer<Uint8>>[];
    try {
      await expectLater(
        givesBack(() => kept.add(malloc<Uint8>(leaked))),
        throwsA(
          isA<TestFailure>().having(
            (TestFailure failure) => failure.message,
            'message',
            contains('the bytes in use grew'),
          ),
        ),
      );
    } finally {
      kept.forEach(malloc.free);
    }
  });

  test('a context disposed gives back its native memory', skip: skip, () async {
    await givesBack(() {
      final ctx = teistro.context(profile: 'nepali-drik', testProvider: true);
      expect(ctx.profile, isNotEmpty);
      ctx.dispose();
    });
  });

  test(
    'a context dropped undisposed is given back by its finaliser',
    skip: skip,
    // Up to 5,500 contexts, each run read once collections settle: past
    // the default 30 seconds with an engine loaded on a busy machine.
    timeout: const Timeout(Duration(minutes: 3)),
    () async {
      final collect = await _collector();
      if (collect == null) {
        fail("the VM's service did not start, so nothing can collect");
      }
      await givesBack(collect: collect, () {
        final ctx = teistro.context(profile: 'nepali-drik', testProvider: true);
        expect(ctx.profile, isNotEmpty);
      });
    },
  );

  test('charts and positions give back their answers', skip: skip, () async {
    final ctx = teistro.context(
      profile: 'nepali-drik',
      locale: 'en-Latn',
      ephemeris: const [NamedEphemeris(Ephemeris.builtin)],
    );
    final kathmandu = Observer(
      latitudeDeg: Latitude(27.7172),
      longitudeDeg: Longitude(85.324),
      altitudeM: Altitude(1400),
    );
    try {
      await givesBack(() {
        ctx.chart.found(
          instant: 2451545.0,
          place: kathmandu,
          utcOffsetSeconds: 20700,
        );
        ctx.positions(
          instants: [2451545.0, 2451546.0],
          bodies: [Body.sun, Body.moon],
        );
      });
    } finally {
      ctx.dispose();
    }
  });
}
