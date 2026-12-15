# LLP 0042 working notes for plan values

**Type** Research  
**Status** Draft  
**Author** Codex  
**Date** 2026-12-15  
**Systems** Exact3, Language, Compiler, Interop

[observed] This group extends the parallel study locally under the lane
write fence. The shared owner contract follows LLP 0041, Parallel handoff.
Use u64 credit and u32 indices per LLP 0041.004, Conversions. Keep exact
sentinel and output checks separate from the effect verdict as in LLP 0037,
Results and decisions. No change to the compiler or shipping selection.
The lane forbids reviewers. Astra 6.3, Fable and Neon seats remain open.

## Page

[observed] See oracle/page.csv for 15 alternating pairs of 262144 queries
over a 4096-byte array. Both paths use scalar locals with no heap.
The K call crosses a checked generated ABI per word. Rust can inline
Page::from_bits and in_background. This measures call cost as well as
selection. It gives no evidence for adopting K. Try batching at a real
consumer before changing the language. The wire's optional background bit
must be cleared on re-encode when absent. Lookup handles the name exception
separately from the list of declared fields. Splitting an inner comparison
from a nested for loop restored Lean without weakening bounds checks.

## Parallel authoring

[observed] No source changes to the frozen types. Its functions, sums and
private declarations prevent importing the whole file. Joined the lead
reader and writer for record arguments. The lead check driver embeds a
different lane path and GNU find flags, so this group needs its own
portable harness. The Exact3 workspace uses thin LTO. Rust LLVM bitcode
required Rust-side LTO here. Apple ar rejected rcsD, so check.sh selects
the already installed llvm-ar in scratch. The Cargo adapter needs both
an extern binding and a dependency search path for transitive consumers.

[observed] The median paired K/Rust ratio was 1.99 (1.51 to 2.71),
with Rust/Rust 0.98 (0.70 to 1.29). Retain Rust. The merged subsystem
and equivalent non-inlined Rust boundary remain unmeasured.

## Shared and wire baseline rule

Compare 2048 complete decode, encode, copy and release calls over the
same list of 32 records per sample. Both write to a reusable byte buffer.
Keep 15 alternating pairs, a Rust repeat and min, median and max ratios.
Compare bytes outside the clock. Record the live payload, header and
writer footprint separately from allocator slack and transient stacks.

[observed] The 32-record round trip (oracle/wire.csv) measured median
2.30 times Rust, range 1.09 to 2.96. The Rust repeat ranged from 0.42
to 1.59 with median 1.00. K held 66 headers of 32 logical bytes and
160 cells of 16 bytes (4672 bytes), plus 1189 output bytes before copy.
The Rust layout in shared.rs implies 96 item cells, 33 item headers
and 32 text blocks of 16 header plus 18 data bytes (3152 bytes before
rounding), plus the same output length. Both exclude allocation slack,
scratch and the common input/output. This is an allocation-heavy end to
end call against the shipping implementation. There is no tuned Rust
arena comparison. Retain Rust. Profile staging, extra copies and arena
growth together after integration.

[observed] All 3264 UTF-8 cases included the declared boundary. Of 625
text pairs across four representation combinations, the first replay
failed for empty forced shared text. Rust uses a static singleton. K now
uses an immortal zero payload and excludes it from the free list.
The decoder uses a direct mapped, per-job weak cache. Its slot and
generation identities replace addresses, so allocation-dependent hash
collisions may differ. Each cache hit takes a hold before dropping the
candidate. Release links retired headers into an allocation-free work list.
A test exercises stale handles and rollback after retaining a prefix.

[observed] The new fixed-integer import shares PlanValuesSlot from
slots.lsrk. The driver omits --target=native64 on that graph. Private
PlanValue, PlanPage and row projections remain joined by concatenation.
The first cutpoint failure in the value traversal took several reductions
to isolate. Reading the current frame in a helper before popping it
verified. The same technique separated advancing and pushing a path.

## Presentation baseline rule

Measure 8192 queries for the first bad field of a Station list, returning
its complete UTF-8 explanation. Use the same alternating 15-pair rule and
Rust repeat. Input marshalling, schema copying, result allocation and UTF-8
validation belong in the K timing. Rust receives its native Plan and Value.
Record input/output sizes and live minimum store bytes. This measures the
integrated adapter cost. It cannot isolate the cost of K's path walk.
