package com.teispace.teistro;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SegmentAllocator;
import java.lang.foreign.StructLayout;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.util.Arrays;
import java.util.Locale;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.OptionalLong;
import java.util.function.Supplier;

/**
 * The C allocator's own count of the bytes in use, which the library's
 * allocations go through, read as the Python binding's
 * {@code tests/test_leaks.py} reads it ({@code docs/05-testing/01-quality-bar.md},
 * "leak checks per binding"): {@code malloc_zone_statistics} on macOS and
 * glibc's {@code mallinfo2} on Linux. The resident set will not do, since
 * macOS compresses idle pages and a process keeping its contexts shrinks.
 *
 * <p>Each family runs its cycles {@link #WARMING} times to settle, then
 * {@link #RUNS} times measured, and at least one measured run must leave the
 * bytes in use within {@link #BUDGET} of where it began: a leak grows them in
 * every run, while what the JVM allocates for itself moves them a little, and
 * now and then a lot. On a loaded macOS runner the JIT was still compiling
 * after one run to settle: three measured runs grew 35 MB, 92 KB and 2.1 MB,
 * with the library freeing every blob in the call that made it. Where the
 * allocator also counts its blocks (macOS), a run leaving fewer than one new
 * block in {@link #BLOCKS_PER} cycles passes as well: a leak leaves at least
 * one block every cycle, while the JVM warming up leaves a few large ones. A
 * control cycle that allocates and frees nothing must fail
 * ({@link #refusesAKeptBlock}). Unread on Windows, on musl, and on Intel macOS, whose zones'
 * {@code size_in_use} is not the bytes live (the Python test says why).
 */
final class BytesInUse {
    /** How far the bytes in use may move over a measured run. */
    static final long BUDGET = 64 * 1024;
    /** The cycles of one run. */
    static final int CYCLES = 500;
    /** The runs of each family that settle the JVM before any is measured. */
    static final int WARMING = 2;
    /** The measured runs of each family. */
    static final int RUNS = 6;
    /** The cycles a run may spend per new block, where blocks are counted. */
    static final int BLOCKS_PER = 4;

    /**
     * The allocator's bytes in use, and its blocks where it counts them.
     *
     * @param bytes the bytes in use
     * @param blocks the blocks in use, where the allocator counts them
     */
    record Counts(long bytes, OptionalLong blocks) {
        /** The change from {@code before} to this read. */
        Counts since(Counts before) {
            return new Counts(bytes - before.bytes, blocks.isPresent() && before.blocks.isPresent()
                    ? OptionalLong.of(blocks.getAsLong() - before.blocks.getAsLong())
                    : OptionalLong.empty());
        }

        @Override
        public String toString() {
            return blocks.isPresent() ? bytes + " (" + blocks.getAsLong() + " blocks)" : Long.toString(bytes);
        }
    }

    private BytesInUse() {}

    /** macOS's {@code malloc_statistics_t}. */
    private static final StructLayout ZONE_STATISTICS = MemoryLayout.structLayout(
            ValueLayout.JAVA_INT.withName("blocks_in_use"),
            MemoryLayout.paddingLayout(4),
            ValueLayout.JAVA_LONG.withName("size_in_use"),
            ValueLayout.JAVA_LONG.withName("max_size_in_use"),
            ValueLayout.JAVA_LONG.withName("size_allocated"));

    /** glibc's {@code struct mallinfo2}: ten {@code size_t}s. */
    private static final StructLayout MALLINFO2 = MemoryLayout.structLayout(
            Arrays.stream(new String[] {"arena", "ordblks", "smblks", "hblks", "hblkhd", "usmblks", "fsmblks",
                    "uordblks", "fordblks", "keepcost"}).map(ValueLayout.JAVA_LONG::withName)
                    .toArray(MemoryLayout[]::new));

    /** How to read the allocator, where it says: two downcalls into libc. */
    @SuppressWarnings("restricted")
    static Optional<Supplier<Counts>> reader() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        Linker linker = Linker.nativeLinker();
        if (os.contains("mac")) {
            if (arch.equals("x86_64") || arch.equals("amd64")) {
                return Optional.empty();
            }
            return linker.defaultLookup().find("malloc_zone_statistics").map(symbol -> {
                MethodHandle statistics = linker.downcallHandle(symbol,
                        FunctionDescriptor.ofVoid(ValueLayout.ADDRESS, ValueLayout.ADDRESS));
                return () -> {
                    try (Arena arena = Arena.ofConfined()) {
                        MemorySegment stats = arena.allocate(ZONE_STATISTICS);
                        statistics.invokeExact(MemorySegment.NULL, stats);
                        long bytes = stats.get(ValueLayout.JAVA_LONG,
                                ZONE_STATISTICS.byteOffset(MemoryLayout.PathElement.groupElement("size_in_use")));
                        int blocks = stats.get(ValueLayout.JAVA_INT,
                                ZONE_STATISTICS.byteOffset(MemoryLayout.PathElement.groupElement("blocks_in_use")));
                        return new Counts(bytes, OptionalLong.of(Integer.toUnsignedLong(blocks)));
                    } catch (Throwable e) {
                        throw new AssertionError("malloc_zone_statistics", e);
                    }
                };
            });
        }
        if (os.contains("linux")) {
            return linker.defaultLookup().find("mallinfo2").map(symbol -> {
                MethodHandle mallinfo2 = linker.downcallHandle(symbol, FunctionDescriptor.of(MALLINFO2));
                long small = MALLINFO2.byteOffset(MemoryLayout.PathElement.groupElement("uordblks"));
                long mapped = MALLINFO2.byteOffset(MemoryLayout.PathElement.groupElement("hblkhd"));
                return () -> {
                    try (Arena arena = Arena.ofConfined()) {
                        MemorySegment info = (MemorySegment) mallinfo2.invokeExact((SegmentAllocator) arena);
                        // The small blocks in use and the large ones mapped on their own;
                        // glibc counts the free chunks, not the blocks in use.
                        return new Counts(info.get(ValueLayout.JAVA_LONG, small)
                                + info.get(ValueLayout.JAVA_LONG, mapped), OptionalLong.empty());
                    } catch (Throwable e) {
                        throw new AssertionError("mallinfo2", e);
                    }
                };
            });
        }
        return Optional.empty();
    }

    /** How little the bytes in use may move between two reads to count as settled. */
    private static final long QUIET = 4 * 1024;
    /** The most collections one settling waits through. */
    private static final int SETTLE_PASSES = 100;

    /**
     * Collects what is unreachable and waits until the cleaner has freed what
     * it held: until two reads a collection apart agree to {@link #QUIET}.
     *
     * <p><b>Not a fixed wait.</b> The cleaner is a thread of its own, and three
     * collections 20 ms apart were too short on a loaded macOS runner: one
     * run read 35 MB still held, the next 90 KB, the next 2.1 MB, with the
     * library giving back every byte.
     */
    private static void settle(Supplier<Counts> inUse) throws InterruptedException {
        long last = inUse.get().bytes();
        int quiet = 0;
        for (int pass = 0; pass < SETTLE_PASSES && quiet < 2; pass += 1) {
            System.gc();
            Thread.sleep(20);
            long now = inUse.get().bytes();
            quiet = Math.abs(now - last) <= QUIET ? quiet + 1 : 0;
            last = now;
        }
    }

    /**
     * At least one of {@link #RUNS} runs of {@code cycle} grows the bytes in
     * use within {@link #BUDGET}, or, where blocks are counted, leaves fewer
     * than one new block in {@link #BLOCKS_PER} cycles. A failure names every
     * run's growth and one run's over four times the cycles: a leak grows with
     * the cycles, and what the allocator keeps for itself does not.
     *
     * @return every measured run's growth, for a caller that expected a refusal
     */
    static List<Counts> givesBack(Supplier<Counts> inUse, Runnable cycle) {
        java.util.function.IntFunction<Counts> run = count -> {
            try {
                settle(inUse);
                Counts before = inUse.get();
                for (int at = 0; at < count; at += 1) {
                    cycle.run();
                }
                settle(inUse);
                return inUse.get().since(before);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
                throw new AssertionError("interrupted", e);
            }
        };
        for (int at = 0; at < WARMING; at += 1) {
            run.apply(CYCLES);
        }
        List<Counts> grown = new ArrayList<>();
        for (int at = 0; at < RUNS; at += 1) {
            grown.add(run.apply(CYCLES));
        }
        long least = grown.stream().mapToLong(Counts::bytes).min().orElseThrow();
        if (least <= BUDGET) {
            return grown;
        }
        boolean counted = grown.stream().allMatch(one -> one.blocks().isPresent());
        long fewest = counted ? grown.stream().mapToLong(one -> one.blocks().getAsLong()).min().orElseThrow() : 0;
        if (counted && fewest * BLOCKS_PER < CYCLES) {
            return grown;
        }
        Counts longer = run.apply(4 * CYCLES);
        throw new AssertionError("the bytes in use grew " + grown + " over " + RUNS + " runs of " + CYCLES
                + " cycles (" + least / CYCLES + " a cycle at least), and " + longer + " over " + 4 * CYCLES
                + "; the budget is " + BUDGET
                + (counted ? ", or fewer than one new block in " + BLOCKS_PER + " cycles" : ""));
    }

    /** The blocks a cycle of the control keeps. */
    private static final int KEPT_BLOCKS = 4;
    /** The bytes of each block the control keeps. */
    private static final long KEPT_BYTES = 16 * 1024;

    /**
     * The control: a cycle that allocates and frees nothing grows every run
     * past the budget and leaves its blocks, so {@link #givesBack} must refuse
     * it. The blocks are freed afterwards.
     *
     * <p>One run that reads small passes a cycle, so the control has to stand
     * clear of what the JVM gives back of its own in a run. At 256 bytes and
     * one block a cycle a run grew by 128 KB, twice the budget, and one
     * passed on a macOS runner (verify 51362196757). It now keeps 32 MiB and
     * 2,000 blocks a run.
     */
    @SuppressWarnings("restricted")
    static void refusesAKeptBlock(Supplier<Counts> inUse) {
        Linker linker = Linker.nativeLinker();
        MethodHandle malloc = linker.downcallHandle(linker.defaultLookup().find("malloc").orElseThrow(),
                FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_LONG));
        MethodHandle free = linker.downcallHandle(linker.defaultLookup().find("free").orElseThrow(),
                FunctionDescriptor.ofVoid(ValueLayout.ADDRESS));
        List<MemorySegment> kept = new ArrayList<>();
        List<Counts> passed;
        try {
            passed = givesBack(inUse, () -> {
                try {
                    for (int at = 0; at < KEPT_BLOCKS; at += 1) {
                        kept.add((MemorySegment) malloc.invokeExact(KEPT_BYTES));
                    }
                } catch (Throwable e) {
                    throw new AssertionError("malloc", e);
                }
            });
        } catch (AssertionError refused) {
            if (refused.getMessage() != null && refused.getMessage().startsWith("the bytes in use grew")) {
                return;
            }
            throw refused;
        } finally {
            for (MemorySegment block : kept) {
                try {
                    free.invokeExact(block);
                } catch (Throwable e) {
                    throw new AssertionError("free", e);
                }
            }
        }
        throw new AssertionError("a cycle that frees nothing passed the leak check: its runs grew " + passed);
    }
}
