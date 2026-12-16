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

[observed] At 9d7587d8, 34 resolution and 48 installation and query vectors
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

[observed] On 335a4d45, the earlier run gave 18.03 ns Rust and
41.80 ns K per call. The paired median change was +130.0% with middle
half +128.7% to +132.3%. Rust against itself gave −5.0% with middle
half −6.7% to −3.9%.
The K adapter allocates another 40 bytes of input and 68 of output per
call beyond typed storage. These are payload sizes, excluding allocator
rounding and stack. This benchmark isolates raw resolution. It does
not measure a driver workload or establish allocation parity.

[inferred] Measure whether retaining the plan in the new installed path
amortizes the per-call input cost of the raw resolver benchmark.
Joining shared.lsrk avoids duplicating tags.
Update 6 accepts nested and floating public records. The frozen layout
join still declares private records, so the existing resolver uses its
unchanged declarations. No new language change proposed. The lane forbids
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

## Box interiors

[observed] K selects field insets for four native kinds, saturates
padding plus border, suppresses four zero edges and supplies scroll
padding for the other cases. The adapter lends eight raw u32 values
and four output words, a 48-byte payload before scroll bounds.
The default Rust build has exact_native disabled. Operation 26 records
140 cases in that configuration. K-only guards cover the native branch,
including both saturation endpoints, cancellation and precedence over
a present scroll container. A live native build remains unverified.

[inferred] A four-word output and a tag keep allocation outside this
kernel. The extra crossing for scroll bounds may dominate the additions.
The paired scroll workload below includes both calls. A shared Geometry representation could avoid
packing fields if the job becomes resident in K. No syntax change is
required for the arithmetic.

## Incremental text

[observed] K compares up to 4,096 bytes per poll, floors the copy end
to a character boundary, validates non-ASCII with base snapshot 006,
and owns the sorted (line length, count) histogram, collapsed word
spacing and 128-entry compact cursor. Inputs include a Japanese CRLF
boundary, the 512-row caption, 175 distinct line lengths, nonbreaking
space, equal repeated text and edits on both sides of byte 4,096.
The current adapter lends identity comparisons, storage and typed
publication. K now directs short copies, yields after a mismatching
comparison, dispatches release of pending storage, checks grid eligibility
and sequences checkpoint charges and publication. Grid measurement
itself belongs to exact-core. A host refusal to allocate clears the
unpublished cursor in the adapter. The new copy needs 48 bytes of persistent cursor state and a 4 KiB
transfer buffer. Up to 4 KiB the compact histogram costs eight bytes
per slot. For longer strings each slot takes two u64s. If there are
d positive lengths, the input needs at least d(d+1)/2 scalars and
d-1 separators. One extra slot covers zero. At 1 MiB this reserves
1,447 slots or 23,152 bytes before the final typed pairs. The window
passes one lookahead byte so K can back up to the start of a scalar.
A second pass counts the validated leading bytes. Tests resume across
2^32 at both a scalar and a separator without allocating the full input. Rust grows a BTreeMap. Sorted insertion can be quadratic in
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
pushes 131 records and pops through empty. Three u64 words are sufficient
for either the drain or cursor. K stores tags and payloads in
2,048-byte chunks and returns indices for metadata transfers. Each chunk
with metadata holds another 64 pointer slots (512 bytes on this host).
The adapter rents storage and performs drops. Pop and retirement
invalidate a record before transfer. The Rust probe covers all nine
tags, LIFO order and the forward walk used for retirement. A full-chunk
count of 2^26 is legal. The cursor and quota checks include the last
representable counts and the first push beyond 2^32 records. The live
adapter still requires addressable storage for every retained record.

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

## Update 6 storage and section ordering

[observed] The pre-edit check on 335a4d45 certified 410 of 826 sites
on each target, up from 408. The combined native and Wasm suites
still passed 924 tests. The 18 original implementation files retained
the 9d7587d8 receipts. The first mixed cost run missed one instruction
bound. Three isolated reruns and a full cost rerun passed. This is
unexplained variation, recorded in BLOCKERS.md.

[observed] The native library builds two owner modules, each with an
imported public record. ClLines keeps one 12-byte row per live paragraph.
ClSizes keeps a 16-byte key and size pair per slot. Both use sorted arenas
and take a second copy on first effective transactional change. These
are row payload costs before spare capacity, allocation metadata and
session handles. A cleared arena can retain its peak capacity. There is
one binary search per edit, followed by linear movement for an insertion
or removal. A transaction that writes once can copy every live row.
The Rust controls use BTreeMap and also clone on the first effective
write. The controls retain their original allocation strategy.

[observed] The inline recorder captures 312 decisions and 202 transitions
from all 12 original tests. Harness probes compare another million line
operations, including full-width IDs, two generations at one slot,
owner destruction and independent sessions. Another million calls compare
sizes against stock driver methods. Both width and height cover the two
zero signs, infinities, NaN, a positive subnormal and the largest finite
value. The test compares exact stored bits, errors, counts and snapshot
presence. The live driver also exercises both commits and rollbacks.
Rust retains the job, shaped runs, measurement replies and diagnostic
formatter. The K owner method limit still requires executable helpers
to live in the owner module. The generated Rust session supplies the
native lifetime. Standalone Wasm replay exercises local owners.

[observed] ClSection replaces the header, footer and row-run decisions
with a counted operation on imported record rows. The ABI generator
writes the Rust definition and checks its layout. Each record uses
16 bytes and the output loan reserves 12 bytes per row plus 16 bytes.
The 4,096 new generated DOMs compare ordered slot IDs, starting rows
and row counts with form_grid. These are separate from the earlier
4,096 sparse span cases. The first fault sweep missed an extra iteration
over zeroed storage and a mistaken use of grandchildren to skip siblings.
Adding a real body after the counted prefix and a sibling following a
nested count distinguishes both results.

[inferred] An index by slot could reduce movement at high occupancy.
An undo log could reduce first-write copying for sparse edits, at the
cost of remembering which entries were changed. Instrument shifted rows,
snapshot length and retained capacity before choosing either approach.
The current record and owner features suffice for these algorithms.
No language change or adoption is proposed. The brief prohibits a panel,
so Astra, Fable and Neon seats remain open.

## Update 7 review

[observed] The repeated branch fault passed all 36 reservation tests
before adding the corrupt path. The new case uses bits 4, 5 and 6 under
bit 5. Lookups and removals on both invalid trees refuse without
unlinking the leaf. The neighbouring split comparison is equivalent
for K-built trees. The reached key agrees on every tested bit. A
differing branch at the split is impossible.

[observed] The old bridge accepted a Rust width calculation after
calling K. Perturbing the success word on the cache-store arm alone
changes all eight measurement rows. Switching the adapter back to
Rust still calls K but loses that difference. The revised test fails
on this variant. Private field observations include actual loan sizes,
the byte string after materialization, and chronological and LIFO undo
payloads. The control compares typed values and never credits an
invalid return status for a successful-data challenge.

[observed] The live reservation map no longer has one global u32
index. K returns a sparse page address. High bits partition the keys
into pages that can each hold at most 2^28 distinct keys. Each page
has at most 2^29 three-word nodes including the header. A snapshot
still clones the loan directory, tree words and typed holds on K's
request. Rust lends pages through four 9-bit indexes. The reference
sample includes both sides of the first boundary and the maximum key.

[observed] A matching prefix at the end of a caption needs one byte of
lookahead to rule out a longer current option. The generator uses
seven-byte windows for labels and five-byte windows for reservations.
The driver uses 4,096 bytes, including a fixture split inside a
three-byte character. K owns the decision to retain a mismatch,
append a newline, select a title, or emit the unmatched current
value. The byte loans come from valid strings. An isolated fragment
may be invalid UTF-8.

[observed] The table context protocol borrows a node's flags and can
request its parent's context. K decides which nodes need that request
and whether the result is table, block, items or absent. A replay
checks all eight flag combinations at each of five parent states for
nine kinds. The Rust traversal and job remain outside this decision.

[inferred] Four sparse directory levels remove a binding ceiling but
add physical lookups and allocations for short maps. Measure that
cost with reserve and all three insert workloads. A future integrated
profile should compare owner-backed pages with caller-supplied pages.
The new decisions are expressible with the existing owner, slice and
scalar syntax. No language change is proposed. The lane excludes
reviewers and the original Rust implementation remains in use.

## Evidence and limits

[observed] At compiler 3214567e the production join builds without the
Rust workspace. The harness requires LSR0102 for a deliberate missing
call and rejects duplicate joined symbols. Production uses typed arenas in both owner modules.
Terminal zero now has an explicit f32 binding. The new code uses dynamic
needles after length checks. Same-length mismatches in options,
reservations and short text distinguish a false positive. WebAssembly
uses a 1 MiB stack for the largest validation fixtures.

[observed] Lean certified 481 of 946 sites per target. The other 465
retain runtime checks. Native optimized, ASan/UBSan, Pilot and Wasm
agree on 895 vectors and 71 guard and ownership tests. Of the vectors, 883 came from this
host's Rust recorder and 12 exercise the alternate signed-zero rule.
Only typed floating NaN results ignore sign and payload. A second Rust
recorder substituted the adapter, matched all native answers, then
failed when each of 46 adapter bindings and the standalone track
resolver was individually skipped. A changed data result must alter an observed value while still exiting successfully. The normal integrated build uses
the original generated bindings.

[observed] Seed d05f134c27a89eb1 generated a million comparisons each
for copy, compare, poll, labels, packed reservation lookup and write,
the live change decision, chunked reservation and label handling and the three text window entries. The generator also checks the page split on a million keys. The five UTF-8 validators also received
716,928 malformed strings. Byte comparison accepts arbitrary buffers.
Rust's text edit and label APIs require valid strings. The generator
checks invalid raw bytes against Rust UTF-8 validation before the
typed boundary. The comparison cursor uses a Rust slice oracle. The
full poll trace uses the original private method. Another 4,096
generated row groups check sparse overlap, zero spans and saturated
endpoints against form_grid. Every invalid presence and operation
tag in the one-byte range is rejected.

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

[observed] The 49a000de2 snapshot includes the shared declarations,
budget, orphan operation and its new 64-child limit helper. The UTF-8
validator also matches base snapshot 007. All 11 job call sites in repro now
type-check with the published layout/api join. None of these probes
runs a live session. The core flush_sync call is still unavailable.
Local encodings still cover kind tags, font identifiers, style words,
the grid maximum, tracks, cursor words and scalar calculation tags.
The other vendor files are snapshots. BLOCKERS.md lists the missing
session transfers at each source site. No new language change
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
The machine was shared. The driver measurements ran after the
sweep. The template sample overlapped a previous integration check.
Raw samples are in oracle/paired.csv and oracle/bench.csv. The template
row uses the separate same-process protocol described above. Quartiles
are the fifth and thirteenth sorted ratios of 17. They describe spread
and are not confidence intervals.

| Workload | Calls per batch | Stock ns | Mixed ns | Paired change | Control | RSS KiB |
|---|---:|---:|---:|---:|---:|---:|
| templates | 100,000 | 18.50 | 43.17 | +133.1% (+130.8 to +134.3) | -4.5% | same process |
| sections | 250 | 11,166.00 | 11,932.67 | +7.4% (-4.2 to +20.0) | -1.2% | 3,632 / 3,696 |
| sizes | 1,000 | 8,869.00 | 9,351.00 | +4.5% (+2.5 to +6.8) | -1.1% | 3,232 / 3,216 |
| lines | 200,000 | 55.04 | 57.40 | +6.7% (+2.0 to +12.8) | -0.7% | 2,944 / 2,880 |
| undo | 2,000 | 477.27 | 2,586.52 | +447.4% (+394.8 to +481.4) | +4.6% | 2,736 / 2,704 |
| grid | 400 | 16,464.38 | 15,564.79 | -0.5% (-12.7 to +5.0) | +0.3% | 2,720 / 2,752 |
| interior | 200,000 | 2.41 | 8.91 | +293.5% (+232.0 to +347.2) | -1.3% | 2,560 / 2,624 |
| reserve | 20,000 | 22.01 | 56.16 | +153.2% (+107.1 to +168.8) | -12.6% | 2,992 / 3,008 |
| select | 20,000 | 116.40 | 419.29 | +257.8% (+227.9 to +284.2) | -0.2% | 3,072 / 3,136 |
| rollback | 1,000 | 1,226.38 | 1,542.04 | +19.6% (+12.6 to +48.1) | -0.4% | 3,184 / 3,248 |
| insert128 | 640 | 7,614.84 | 11,592.25 | +48.4% (+24.3 to +59.7) | -1.0% | 3,360 / 3,584 |
| insert2048 | 40 | 266,965.62 | 228,332.30 | -13.8% (-29.6 to -1.7) | -1.0% | 7,760 / 8,240 |
| insert8192 | 10 | 1,240,004.20 | 1,004,970.80 | -17.6% (-27.8 to -14.5) | +1.5% | 21,696 / 22,944 |

A sections call constructs a table with repeated header and footer
groups, direct rows and a caption, observes the private formation result
and rolls the turn back. It includes mounting and teardown. A sizes call
updates 32 mounted image leaves and alternates commit with rollback.
A lines call performs a read, insertion, removal or settlement through
the same driver interface and reads the affected slot. These checks
include Rust argument conversion, driver methods and K ownership.
Neither the size call nor the line call includes shaping or publication.

One undo call pushes and pops 129 root records across three chunks
then settles. Grid copies and summarizes 8,193 bytes of three-byte lines.
Interior reads a scroll container with a varying bottom padding
and consumes the returned padding. The default build has native field
insets disabled. Reserve alternates two different strings on a caption with four other
entries. Select collects four captions. Rollback begins a turn, mounts
a text node, changes its reservation and polls rollback to completion.
For the two caption microbenchmarks, the harness mounts text nodes
and installs a synthetic caption list. It calls the real select label
method directly. The reservation checksum now consumes the
length retrieved from the live map. Rollback is the integrated sample.
It omits full document flush.

Each insert call starts a turn with N mounted captions, sets and reads
each reservation once and rolls back to the empty map. Mounting occurs
before timing. Each batch handles 81,920 reservations. The mixed driver used
1,248 KiB more peak RSS on the largest batch. It keeps a parallel
sparse hold table and a word buffer. These timings include lookup and
rollback and cannot isolate the cost of a tree operation.

[inferred] At 2,048 and 8,192 captions, the paired medians favor the
mixed driver by 13.8% and 17.6%. The corresponding Rust control shifts
were −1.0% and +1.5%. The direction reverses for 128 captions and for
single-caption updates. The middle halves for table sections and grid
text cross zero. These results leave parity unresolved for both.

[inferred] Integrated rollback took 19.6% longer at the paired median
with a 64 KiB higher median peak RSS. The undo workload had the largest
slowdown at 447.4%. It measures repeated transfers across the ABI as
well as the underlying data structure. Time spent in the ABI, snapshot
copying, arena shifts and typed allocation still needs a separate
integrated profile. A useful first experiment would batch transfers
across a whole undo chunk while checking the existing settlement order
and rollback results. Rerun the affected comparisons after profiling.
Keep shipping Rust. The adoption threshold is unmet.
