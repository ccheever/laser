# Core layout port study

**Type:** Research
**Status:** Partial, blocked
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Plan

Compare 100,000 resolutions of the two generated columns at 16 points per
round, 17 alternating pairs after warmup, plus a second Rust observation
each round. Include encoding, allocation, ABI and materialization of both
typed results. Report medians and paired quartiles. Keep Rust unless
every primary workload shows parity or better with uncertainty, including
the integrated driver. This small workload alone cannot justify adoption.

## Grid templates

[observed] At 2f0700f0, 34 resolution and 48 installation and query vectors
passed all three native arms and wasm32. The recipe comes directly
from tests/generated/mod.rs. The oracle adds an access function to a
scratch copy of the private Rust module and leaves its implementation
intact. The K core makes two passes, validates before writing and needs no
heap. It owns the partition and breadth resolution, including the first
repeat's position and mode. K validates the full directory before rewriting lengths to offsets,
binary searches template IDs and resolves a new rem per call. The adapter
lends storage and materializes the typed results. A one-word count,
two directory words per ID and five words per track stay live.
ABI words for authored percents use the original basis points. Frozen layout/api tags are joined unchanged.

[observed] oracle/bench.csv gives 18.36 ns Rust and 42.97 ns K per call.
The paired median overhead was 133.92% with middle half 131.93–139.38%.
Rust against itself gave −4.92% with middle half −5.46–−4.67%.
The K adapter allocates another 40 bytes of input and 68 of output per
call beyond typed storage. These are payload sizes, excluding allocator
rounding and stack. This benchmark isolates raw resolution. It does
not measure a driver workload or establish allocation parity.

[inferred] Measure whether retaining the plan in the new installed path
amortizes the per-call input cost of the raw resolver benchmark.
Joining shared.lsrk avoids duplicating tags.
Native record imports cannot represent its nested and floating fields or
serve the Wasm build. No new language change proposed. The lane forbids
reviewers, so Astra, Fable and Neon seats remain open.

## Sparse table formation

[observed] K walks a linked list of downward spans per row group and
writes placements without expanding column spans. The first overflow
mutation survived when the overflowing cell came last. A third cell
exposed the incorrect x on the next placement. The 201-row regression
uses 601 input, 401 output and 201 scratch u32s, 4,812 bytes excluding
typed DOM and result rows. One link per input cell is reserved.
After a row adds spans, K drops contained spans and links the head of
each equal-expiry run to its last cell. This leaves the high bit of an
ID available as a tag because the input has three words per cell.
The row cursor skips spans just added. A row cannot block itself.

[inferred] The merged list can save repeated scans on tall groups.
The scratch loan still scales with the input cell count. The two-column benchmark measures a different operation.
No table speed claim. The grid cap of 4096 is a local stand-in for
layout/grid placement, absent from the snapshot. Rust owns DOM traversal,
group ordering, solver jobs, allocation and style application. No new
syntax proposal. The first adapter replaces only group placement, line
conversion and template resolution. All Rust tests remain intact.

## Terminal geometry and leaf policy

[observed] The oracle enumerates all 35 layout kinds. Dedicated vectors
exercise half ties in both directions, signed zero, subnormals, infinities,
NaN payloads, length saturation, per-side border painting, font-family
boundaries, reversed vertical travel and scroll overflow. Snap keeps
nonfinite payloads as integers. The terminal call borrows 120 bytes on
the stack, scroll conversion uses 92 bytes and the leaf and font decisions
take scalars. No K heap. The terminal ABI still borrows the Rust core's
resolution of the uniform border and the clone of unrelated style fields.
Layout kind classification and FontId packing stand in for missing
core/layout helpers. Measurer, shaper, solver and job ownership remain
in Rust. The shared templates workload gives no timing for these paths.

[inferred] Keep raw payloads at the boundary. Typed K records would still
need packing for these cross-language calls. No language change proposed.

## CSS font operations

[observed] K owns scalar font traversal including all 28 MathOp variants,
viewport fallback, clamp operand order, signed-zero selection, saturation,
undefined results and read flags. Each five-word input operation uses
four stack words at worst. The ABI needs another five header and three
result words. The Rust implementation borrows typed operations and uses
recursive frames. No integrated speed or peak stack comparison is available.
An axis tie between opposite zeros can affect a later reciprocal.
The adapter records the target rule in bit 16 above the root index.
The ARM observations and the alternate x86 rule from the audit have
separate vectors. Only the native group is harvested on each machine.
K rejects a cycle once the descent exceeds the operation count. A requested
result with no definition is distinct from insufficient workspace.

[observed] Removing the checked u16 range end survived when an invalid
index subsequently produced the same missing result. A direct 65535/65536
end check now distinguishes these conditions. The general length evaluator,
calculation interning, mutable environments and dynamic resolver remain Rust.

[inferred] The explicit evaluation stack avoids recursion and preserves
the order of observable reads. Keep it pending evidence for a verified
recursive operation. No new language change proposed.

## Incremental text

[observed] K compares up to 4,096 bytes per poll, floors the copy end
to a character boundary, validates non-ASCII with base snapshot 003,
and owns the sorted (line length, count) histogram, collapsed word
spacing and 128-entry compact cursor. Inputs include a Japanese CRLF
boundary, the 512-row caption, 175 distinct line lengths, nonbreaking
space, equal repeated text and edits on both sides of byte 4,096.
The current adapter lends identity comparisons, storage and typed
publication. K now directs short copies, yields after a mismatching
comparison, dispatches release of pending storage, checks grid eligibility
and sequences checkpoint charges and publication. Grid measurement
itself belongs to exact-core. A host refusal to allocate clears the
unpublished cursor in the adapter. A new copy takes 24 cursor bytes, a 4 KiB transfer buffer and,
for n bytes of grid input, eight bytes per possible distinct length
including zero. At 1 MiB the histogram loan is 11,592 bytes, before final
typed pairs. Rust grows a BTreeMap. Sorted insertion can be quadratic in
the number of distinct lengths. No measurement establishes parity.

[observed] An initial UTF-8 mutant deleted invalid-byte handling. It
stalled on the same invalid byte. Both native test processes were
stopped. The retained mutant changes the error class instead. A failed
loan and invalid UTF-8 must leave the cursor and destination unchanged
before retry. The scratch test suite also compares every copied byte.

[inferred] A checked cursor and direct block loan work across yields.
Keep host strings until a shared K session can retain them. Do not add
syntax for a borrowed view that could survive the loan.

## Turn progress and publication

[observed] With no credit, a nonempty undo log remains pending. A unit
releases up to 32 records and spent saturates. The oracle opens a real
turn and isolates this portion after the job finishes. A separate trace
pushes 131 records and pops through empty. Three words are sufficient
for either the drain or cursor. K stores tags and payloads in
2,048-byte chunks and returns indices for metadata transfers. Each chunk
with metadata holds another 64 pointer slots (512 bytes on this host).
The adapter rents storage and performs drops. Pop and retirement
invalidate a record before transfer. The Rust probe covers all nine
tags, LIFO order and the forward walk used for retirement. Logical sizes beyond u32 are
refused by the K cursor. The adapter assumes ordinary representable
job sizes. It cannot serve as a general 64-bit storage replacement.

[observed] Native, sanitizer, Pilot and Wasm agree on promotion through
150 children. Replay uses the original orphan operation and declarations
from the vendored tree. A 64-slot window fits on the Wasm stack and
the trace checks the cleared parent fields. Rust additionally checks
ordered roots and rollback. Neither the K test nor the quota function
owns the job journal. Root packing costs four words. Delta normalization
uses six. Commit and rollback share the drain calculation and differ in
how the adapter disposes of the returned prefix.

[observed] Style probes cover all 35 kinds before optional button
configuration, both position cases and invalid overflow. The flush
probe supplies duplicate leaf notifications, negative and excessive
baselines, and withdrawal. Only the frame normalization moved to K.
The keyboard probes vary the owner's gap and expansion policy. The
reservation probes exercise stale and absent keys, unchanged strings,
caption handling and ordinary leaves. Conditional select width uses
the actual measured widest option. The standalone guard covers linked
popup action. The select-enabled adapter library builds. The default
Cargo suite does not select that configuration.

[observed] The first implementation rewrote a packed map on every
change. The live index now uses a compressed binary radix tree ordered
by slot and generation. At most 64 branch decisions lead to a leaf.
Each triple uses 12 bytes. A nonempty map has n leaves and n−1 branch
nodes. The adapter lends a parallel Option<Rc<str>> array, grows both
loans geometrically and captures one snapshot on K's first request per
turn. Reads clone the existing Rc. A million operations starting with
65,536 sorted inserts and continuing with random deletion and reuse
matched BTreeMap. Index storage reached 1,572,864 bytes, excluding Rc
holds, string storage and the optional snapshot. Capacity stays at the
high-water mark. The standalone packed operation still copies bytes
on serialization. Live changes never call that operation.

[observed] Select builds a stream
of 12-byte caption descriptors plus UTF-8 strings. K decides the fallback,
match and suffix, issues refresh and parent requests, and handles cached
and failed replies. Two passes check capacity before publishing.

[inferred] The next meaningful interface is a job that can be resumed,
retired or rolled back under the same accounting contract. Keep the
host's typed holds until that boundary exists. Per-field ABI calls
may cost more than the predicates they replace. A single persistent
session would let the study measure repeated access without packing
each field. No syntax change is proposed for these decisions.

## Evidence and limits

[observed] At compiler 2f0700f0 the production join builds without the
Rust workspace. The harness requires LSR0102 for a deliberate missing
call and rejects duplicate joined symbols. The first audit of existing
code found no dynamic eq_at, arena budget or Slice[i64] dependence.
Terminal zero now has an explicit f32 binding. The new code uses dynamic
needles after length checks. Same-length mismatches in options,
reservations and short text distinguish a false positive. WebAssembly
uses a 1 MiB stack for the largest validation fixtures.

[observed] Lean certified 337 of 713 sites per target. The other 376
retain runtime checks. Native optimized, ASan/UBSan, Pilot and Wasm
agree on 755 vectors and 24 guards. Of the vectors, 743 came from this
host's Rust recorder and 12 exercise the alternate signed-zero rule.
Only typed floating NaN results ignore sign and payload. A second Rust
recorder substituted the adapter, matched all native answers, then
failed when each of 33 adapter bindings and the standalone track
resolver was individually skipped. The normal integrated build uses
the original generated bindings.

[observed] Seed d05f134c27a89eb1 generated a million comparisons each
for copy, compare, poll, labels, packed reservation lookup and write,
and the live change decision. The four UTF-8 validators also received
716,928 malformed strings. Byte comparison accepts arbitrary buffers.
Rust's text edit and label APIs require valid strings. The generator
checks invalid raw bytes against Rust UTF-8 validation before the
typed boundary. The comparison cursor uses a Rust slice oracle. The
full poll trace uses the original private method.

The independent per-file mutation command runs the relevant committed
rows and guards on Wasm, including an extra check for malformed
continuation runs and writes to unused histogram storage. An equivalent
program can still have a different cost. For example, removing the
ASCII fast path makes base_scalar handle those bytes.

[observed] Both sparse-grid cases pass through the mixed adapter.
Final positions still use Rust solvers. The adapter and stock runs agree
on failing test names in core-layout, core-plan and core-http. All
nonignored core-cost tests pass. These observations do not establish
whole-driver ownership, full case replay, or adoption readiness.

[observed] The ff3c572c6 refresh includes the shared declarations,
budget, tree orphan operation and base snapshot 003 UTF-8 validation.
Local encodings still cover kind tags, font identifiers, style words,
the grid maximum, tracks, cursor words and scalar calculation tags.
The other vendor files are snapshots. BLOCKERS.md gives missing job
and session operations with their source sites. No new language change
or adoption proposal. The lane disallows reviewers and remote commands.

## Updated release measurements

[observed] `./check.sh paired` after integration built two release
binaries with the pinned Rust toolchain. Both append the same benchmark
to a scratch copy. One uses the stock driver, the other the measured
K adapter, including packing and typed allocations. Both include the
select module so it can be called directly. The Rust control is a second
stock process. For each row, 17 pairs alternate execution order after
a 10% warmup per process. The loop consumes results and checksums must
match. These checksums detect gross divergence. Correctness evidence
comes from the separate differential tests.

Times are median ns per call. Changes are paired mixed/stock minus one,
with the middle half in parentheses. The control column uses the
median paired control/stock change. RSS is median process high water
in KiB from Darwin time -l, stock then mixed. It includes startup and
libraries, so a small difference cannot establish allocation parity.
The machine was shared and the final mutation sweep overlapped timing.
Raw samples are in oracle/paired.csv.

| Workload | Calls per batch | Stock ns | Mixed ns | Paired change | Control | RSS KiB |
|---|---:|---:|---:|---:|---:|---:|
| undo | 2,000 | 506.1 | 2,679.4 | +430.9% (+381.8 to +471.1) | +1.1% | 2,720 / 2,688 |
| grid | 400 | 16,129.5 | 14,765.4 | -8.5% (-11.4 to +4.1) | -2.2% | 2,688 / 2,704 |
| reserve | 20,000 | 20.5 | 52.3 | +153.6% (+107.1 to +157.2) | -2.8% | 2,960 / 2,976 |
| select | 20,000 | 117.6 | 449.1 | +276.3% (+265.4 to +296.2) | +2.0% | 3,024 / 3,136 |
| rollback | 1,000 | 1,351.8 | 1,437.9 | +11.2% (-27.4 to +27.3) | -0.8% | 3,200 / 3,184 |

One undo call pushes and pops 129 root records across three chunks
then settles. Grid copies and summarizes 8,193 bytes of three-byte lines.
Reserve alternates two different strings on a caption with four other
entries. Select collects four captions. Rollback begins a turn, mounts
a text node, changes its reservation and polls rollback to completion.
For the two caption microbenchmarks, the harness mounts text nodes
and installs a synthetic caption list. It calls the real select label
method directly. The reservation checksum consumes the input length,
with the map itself passed to black_box. The paired checksums alone
would miss a bad map update. Differential traces compare live contents.
Rollback is the integrated sample. It does not run a full document flush.

[inferred] The mixed path regressed on undo, reservation updates and
select. Grid's apparent improvement and the integrated turn's overhead
both have a middle half crossing zero. Neither establishes parity.
Keep shipping Rust. In a separate integrated profiling pass, measure
how much time goes to per-record ABI transfers and repeated packing.
Try lending chunks for batch drains and retaining caption buffers,
then repeat all affected comparisons and drop checks. Those are
hypotheses, with no adoption decision based on them.
