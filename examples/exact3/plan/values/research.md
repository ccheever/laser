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
reader and writer for record arguments. The initial lead driver embedded
another lane path and GNU find flags. Maintaining a portable group harness was an extra setup
step. The merged lead driver runs writers in a scratch copy. The Exact3
workspace uses thin LTO. Rust LLVM bitcode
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

[observed] The initial two-file experiment imported PlanValuesSlot.
After the lead merge, the native build extracts 48 eligible frozen
declarations to fields.lsrk and adds PlanValuesSlot. Its consumer imports
27 names including PlanPage and PlanValue. See evidence.json for the
list. No shared type is edited. The driver omits --target=native64 on
that graph. The lead checks page.lsrk separately, which required splitting
page from its field operations. Record-valued functions, the remaining
83 declarations, four sums, local frames and writer helpers still join
by concatenation. Three-arm tests and Wasm need the standalone layout.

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

## Results and limitations

[observed] The last paired runs are in oracle/{page,wire,path}_final.csv.
Each cell gives the median time ratio followed by the observed range.
These are alternating pairs on a shared host. The range measures scatter
and gives no statistical guarantee.

| Workload | K / Rust | Rust control / Rust |
| --- | --- | --- |
| Background bit | 1.63 (0.91–3.45) | 1.00 (0.65–2.10) |
| Decode, encode, copy and drop | 2.61 (2.06–3.61) | 1.00 (0.71–1.30) |
| First mismatch via adapter | 2.49 (0.92–3.63) | 1.00 (0.65–1.81) |

The previous repeat medians were 1.62, 2.27 and 2.10. All 15 final wire
samples were slower. The other ranges cross one with substantial control
noise. The path input occupies 59 bytes, schema 110 and answer 55 of a
256-byte destination. K holds four slots including the sentinel and six
cells, 224 logical bytes. Rust already has three item headers and six
cells, 144 logical bytes. This excludes the path stack, schema rows,
text scratch, capacity slack and allocator metadata. These are layout
estimates, not measured peaks. The wire fixture stays below both cache
thresholds. Longer jobs can add 4096 and 8192 16-byte cache entries.

[decision] Retain shipping Rust for all three workloads. To separate the
algorithm from integration cost, compare persistent stores with an
equivalent Rust arena, match call boundaries, then profile the merged
consumer. A batched page query, reusing validated name projections and
reserving a known output size are candidates. Check the same refusal
prefix, byte accounting, cancellation and last-hold release before timing
any change. End-to-end parity and peak memory remain open.

## What coordinating the group cost

[observed] I had to map the frozen descriptors to tags and session-local
holds, and build typed row projections for checking shapes without a
published schema owner. The group uses the plan's names, types, fields
and maxima. The oracle projects the pinned Plan separately. That adapter
and its allocation cost disappear only when the surrounding consumer
can lend those rows directly. The Rust enum has public variants and
layout tests. This prevented a simple handle substitution at the Rust
boundary.

The lead's change to base snapshot 002 required inserting vendor/base/text
before reader and repeating the differential and native runs. I discarded
a separate Unicode debug table in favor of the lead's debug and pool
helpers. I copied all ten exact-num modules unchanged. The aggregate
collector selects top-level files, so five relative links and an order
file expose the needed modules without forking them. The numeric names
keep their upstream prefix. No separate local dependency port remains.
Local code replaces ArcStr, ThinArc and Rc for the K session, including
the free list, generation checks, cache, inline packing, explicit stack
and writer rollback. UTF-8 validation comes through the lead reader.

The native record graph required a second build and per-record inspection.
A trial aggregate join exposed eight unproved cutpoints in texts. Removing
values reproduced them. Removing texts eliminated them. See BLOCKERS.md
for exact diagnostics and for the smaller compiler probes. This group
cannot change those sources. Only the assigned rows are claimed here.

## Draft sub-RFC for owner projections

[proposal] A typed, immutable projection of a live owner range would
let joined K clients lend contiguous items and UTF-8 without a copy.
The signature must tie one range to one live root. Reject a second
mutable loan, relocation, reuse, release or suspension while the range
is live. A Rust binding would need to carry that lifetime, validate
bounds and representation and refuse invalid UTF-8 before exposure.
Chunked K text would still need a contiguous representation. A PlanValue
word is not a Rust enum layout contract. This capability alone would
not make the public Rust API interchangeable.

[alternative] Keep offsets and explicit synchronous copies. This works
with the pinned compiler and bounds the surface of the generated ABI.
Evaluate any proposal with stale-generation, cross-owner, alias and
cancellation tests and matched Rust and K borrowing costs. No language
change has been adopted. The current lane prohibits external review.

## Evidence at handoff

[observed] Native joined and imported builds each certified 960 of
1325 sites with 365 residual checks. All 4654 Rust vectors matched
across the three test builds. The 50 tests per build include lifetime,
overflow, generation retirement, cancellation, output sentinels and
capacity refusal followed by retry. All 32 mutations failed an intended
test. Wasm checked all 290 page cases. The native Rust runs passed 167
unchanged tests and three additional integration tests with three
upstream ignores. REPORT.md records the breakdown. The differential
tests sample allocation and malformed-input boundaries. They cannot
establish every possible collision, allocator failure or input size.
