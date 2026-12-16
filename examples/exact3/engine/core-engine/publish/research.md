# Publication experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] Scope is the publish group of LLP 0042. LLP 0041 §What the
ports taught us motivates keeping a refused candidate separate from
the published prefix. LLP 0041.004 §Why reopen this keeps sequences
u64 and table indices u32. The engine plan fixes the ownership boundary.

[inferred] First workload is a repeating acknowledgement cycle with
current, duplicate, wrong-session and out-of-order receipts. Compare
optimized direct Rust with the release K ABI, same trace and checksum.
Alternate order, retain raw times, control repeats and state bytes.
Use paired median elapsed ratios and their bootstrap interval. A lower
time is evidence for adoption only if the entire interval favors K and
integrated time and ownership also pass. Keep shipping Rust in place.
Astra, Fable and Neon seats remain open under the lane's no-review rule.

[observed] The publisher test starts with one acknowledged whole and
applies groups of three, two, one and two deltas. Acknowledging a
previous nonzero base can succeed again during a later flight. Looking
only at the most recent publication would lose this behavior. The
development stamp is independent of the presentation verdict.

[inferred] Keep a fixed-size loan for this state. The private arena
examples in directory.lsrk and layout_graph.lsrk demonstrate checked
reservation before mutation. Here the receipt itself needs no growth.
A lexical slice gives a simple lifetime across native and Wasm calls.
No syntax or compiler change is warranted for these fixed words.

[observed] The first timing experiment (receipt-status-only.txt)
gave a median elapsed ratio of 0.1993. It charged allocation and
formatting of refusal messages only to Rust. Reject this as a comparison.
The corrected benchmark returns and inspects the same error text on both
paths. The storage measurement covers 40 bytes of live Rust fields
including Option<u64>, and a 48-byte loan that also includes the sequence
and stamp. Both allocate error strings on failure. No snapshot, reader,
projection, session, or caller allocation is included.

[observed] The corrected first run, 15 alternating pairs after warmup,
had median K/Rust 2.2614 with paired 95% percentile bootstrap limits
[1.0996, 3.8318]. The repeat Rust/Rust limits [0.7147, 1.8436] show
substantial noise. This is a regression signal. Do not adopt. The
raw matched samples are in receipt-matched.txt. Regenerating bench
updates baseline.txt. Recheck after integration on an isolated host.

## Revision state and row selection

[observed] K now prepares a five-word candidate before encoding, checks
the identity and sequence at commit, and keeps the base and outstanding
receipt separate. The layout pass handles the saturated table bit,
ordered offsets and the two distinct u32 errors. A keyed fold inserts
events into sorted rows, emitting either a payload index or the held
generation to remove, sometimes both. A node uses its low key word,
whereas an entry uses all 64 bits. The fold skips transient removals.
The gate checks an output buffer one word short and the 63/64 delta
boundary. The original adapter retained Rust snapshots, typed equality, the
row payload pool and text conversion. The sorted insertion and linear
lookup paths are quadratic in the worst case. Keep this gap open.

[observed] The projection directory was still absent after the local
integration refresh. The adapter uses the Rust sites and session.
Native scene producer calls remain on the native platform path.
The lead already supplies the row collector and the scene matching
dependency. There is no local replacement for those packages.
The separate receipt timing rerun in baseline.txt also had a median
ratio above one. Neither measurement covers the combined path.

[inferred] No proposed language change. A stored callback must survive
the call that configures it. PLAN.md's handles work for this interface.
A private function parameter alone cannot retain a Rust closure.
Keep the callback in the engine and return an explicit invocation request.

## Integrated measurement plan

[inferred] Measure a 128-child projection with four sequential changes to
the same child. Publish and acknowledge the whole, diff and acknowledge
each changed projection, then read the shown snapshot once. Construct the
five input tables before timing. Include destruction of each publisher,
snapshot and revision, and require equal checksums and final tables. Run
optimized Rust and release K in alternating order alongside a Rust
repeat. Collect wall time ratios with the same median bootstrap rule as
the receipt benchmark. Count Rust allocator requests and bytes separately
from timed runs. The measurement includes concrete Rust row transport
and scene application. It excludes the engine's contract compiler and
layout. Check the full suite before drawing adoption conclusions.

## Native decisions and additional failure probes

[observed] The K header merge uses generation-high keys but orders on
slot first, like SlotId::Ord. Equal slot with changed generation
therefore yields a leave and an enter. Empty, equal, short and
replaced loans are covered. The controller requests a menu stage only
for direct installation with dialogs. The stamp logic now rejects
mismatched identities and invalid candidate and state lengths as
ordinary failures. Those tests guard the gaps found by kmutate.
The initial sweep passed eight bad edits. The next publish sweep
found one short covered-header loan. Added a dedicated guard probe.

[inferred] Retain explicit status returns for invalid loans. No change to
the language. The stored collector probe is documented in the lane
blockers. Its intended public interface can use an opaque registry
grant. No independent review has taken place.

## Separate integrated performance pass

[observed] In publication-before.txt, the 128-child workload used
290 allocations and 177024 cumulative Rust bytes per Rust cycle versus
140 and 145956 on the adapted path. Median time ratio 1.9024
[1.7467, 2.5960]. Counts exclude native runtime bookkeeping.
With a fixed preorder, the original K index examines 8385 key
positions for each comparison. It also scans both 128-edge lists for
128 equal items. Those 32768 edge reads per comparison do no useful
work when all child lists are unchanged. These are operation counts
from the loops on the benchmark input, not a sampling profiler.

[inferred] Test the same position before scanning, preserving the
general fallback for reordered items. Compute equality of the two
edge lists once. A match means both parents of every item agree. Avoid
materializing all snapshot tables to retrieve a few held generations.
Rerun the same paired measurement and all affected checks.

[observed] The fast path took a median 0.4648 times optimized Rust
[0.4537, 0.4667] on those same 128-child inputs. The Rust repeat was
0.9954 [0.6025, 1.0030]. The layout with stable preorders avoids most
lookup work. Reordered siblings and reverse insertions still permit
quadratic behavior. See publication-fast.txt. This result cannot
establish a win on reordered or text-heavy workloads.

## Before the queue migration

[observed] The production join takes base/snapshot/007/text.lsrk
and scene/revision.lsrk unchanged. They supply base_validate and
scene_table_bit. The former matches the lead's 006 copy byte for
byte. No new shared helper is needed. A bounds-checked child list or
UTF-8 entry now copies only after complete span validation. Tests cover
an empty tail, invalid continuation, truncated scalar and a short
destination. K consumes slot-generation keys and returns removal
handles. The revision pool and Rust Snapshot still have to outlive
the merge. Scene's K packet does not support the complete navigation
entry path. The column selection for the default collector stays with
the engine owner. See BLOCKERS.md for the missing providers.

[observed] On the pre-migration code the same publication benchmark took
0.4612 [0.4578, 0.4634] times Rust, with Rust repeat 0.9929
[0.8183, 1.0067]. One cycle requested 290 allocations and 177024
cumulative bytes on Rust, 128 and 133636 on the bridge. Both checksums
were 158. The meter counts allocation and reallocation requests in
the Rust allocator on the calling thread. It excludes peak live memory,
the K stack, engine setup and any direct runtime allocations. The
isolated acknowledgement cycle still cost 1.1227 [1.1146, 1.2485]
times Rust. Its repeat was 1.0002 [0.9984, 1.0083]. The live fields
of the reduced Rust receiver use 40 bytes, the K loan 48 bytes.
Both benchmarks discard one warmup triplet and bootstrap the median
of 15 paired ratios with replacement 5000 times, seed 73. The
comparison uses the pin's actual publisher.rs with optimized rustc
and the same exact-scene release library for both programs. It does
not measure a shipping engine executable. Keep Rust in place.

[inferred] A callback held between calls can remain a typed host
handle under PLAN.md. No language or syntax change proposed. The
compiler and storage boundaries, the remaining time regression and
the failing stock contract target preclude adoption. The lane brief
prohibits independent review, so the three seats remain open.

## Pre-migration differential and integration evidence

[observed] 105 receipt vectors, 32 configuration rows, eight captured
headers, 16 private probes and two tests from the original scene
dependency passed in optimized native, checked native with sanitizers,
Pilot and Wasm. Lean approved 216 of 308 sites on each target. The
92 residual checks per target remain. The test pass includes all 46
selected faults being refused in a separate negative run. After the
extra maximum-offset, short-loan and generation probes, kmutate refused
two final samples of 40 with no timeouts. See oracle/mutation for the
earlier holes. The native bridge traces only successful K returns. With
the Rust originals in every adapter position, the same 17 cases passed
on their assertions alone. The trace rejected each missing invocation.

[observed] Stock and adapted Cargo captures both passed three cases
and matched all eight committed header rows. The 89 library tests
include seven kept schedules and refusal tests, four generated cases
and two internal publisher tests. The seed module supplies test-only
helpers and has no standalone case. Each named test called K. The
actual tests keep their original assertions. Their Rust reference
data, projection, solver, session and fully typed scene application
are outside the differential claim. The entire engine cannot be
reconstructed from these vectors alone.

[observed] The unchanged contract fixture prevented the aggregate
Cargo run from reaching its tests. The bridge also still performs
part of the publication work. Both prevent rung 3. See REPORT.md for
the separate target results and the failure output.

[observed] On exact_native with exact_typography, six kept tests and
all four row-pair cases ran through the bridge. A native kept case
uses the scene producer in place of the hostless Publisher. The traces
include the K base, walk, stage, direct installation and covered-header
decisions. The ten native cases are configuration repeats. The Cargo
dependent passed 21 cases. The 15:05 Pacific local integration refresh
brought no additional projection source or shared declarations.

## Update 6, retained publisher

[observed] The pre-edit rerun on 335a4d45 reproduced 163 checks, 46
seeded refusals, 249 default engine cases, 21 dependent and ten native
cases. The stock and adapted contract builds still failed on clipboard.
The queue now owns a K word arena, part descriptors and two ordered
event indexes. It copies spans and validates UTF-8 before publishing
a part. It rolls back a failed append and seals the index while the
scene supplies requested held keys. A read emits a single merged packet
or a part for the scene owner. The Rust adapter holds the generated
session rather than Vec<Revision> and an Events<T> payload pool.
The original debug check compares the merge against applying each
part to a clone. The seeded missing generation removal still fails.

[observed] The new 96 comparisons exercise each Node geometry coordinate
against the unmodified Rust Publisher::compared. Inputs include negative
zero, both infinities, two subnormals, NaN and generated bit patterns.
K compares geometry with Rust equality and preserves the exact payload
of each emitted field. A retained owner made Wasm memory grow. The
lead's test driver reported "Cannot perform DataView.prototype.getUint8
on a detached ArrayBuffer". The local copy refreshes the view for every
read and write, with the same import, status, count and result checks.

## Controller and projection after Update 6

[observed] The Update 6 check used the 3214567e compiler. The production
join has one definition per symbol across 185 inputs. For standalone
checks the byte-identical engine/pairs, scene/types and scene/row_pairs
sources provide the default matcher. K selects the pair source,
sorts and merges covered headers and combines receipt effects with
hold release and visit charges. The state group's typed set is still
shared with input_scroll and the engine reset path. Constructing that
set from K output remains Rust work. A direct operation parameter is
sufficient for a known matcher. It cannot store the application's
arbitrary function pointer in RowPairConfig across later calls.

[observed] Each of native64 and wasm32 approved 448 checks and kept
349. The 221 tests include 105 receipts, 32 configuration vectors,
eight headers, twelve groups of eight bit comparisons, 24 private
probes, 36 matcher traces, a matcher storage check and three vendor
tests. All passed on the optimized and sanitized native builds, Pilot
and Wasm. All 55 negative checks failed as intended. The new sweeps
found one live-prefix error in test coverage. The exact mutant now
fails on all three native test arms. See oracle/mutation/README.md.

[observed] The unmodified and adapted Cargo captures passed four
cases each. Their emitted headers and geometry records matched.
Replacing all bridge entries with the Rust originals gave correct
answers for 17 cases and no trace. The gate rejected all 17. Deleting
each required operation in turn from the positive traces produced
387 rejected omissions across those cases. This traces successful
returns per operation and case, without proving the call count or
that every result was consumed.

[observed] A second scratch archive used the projection group's own
sources and adapter. In default configuration LayoutOutput has no
pinned_bottom method. Restoring the original exact_native guard at
the loan boundary allowed all 17 cases to run. Fifteen reached
ce_projection_flags. The two direct publisher tests do not walk a
projection. This experiment leaves the reference and sibling files
unchanged. Typed projection storage and installation remain open.

## Timings and memory after the migration

[observed] Same inputs and statistical method as the earlier pass.
publication-pre-owner.txt and receipt-pre-owner.txt preserve the prior
observations. For publication, the new K/Rust median was 0.5240 with
95% interval [0.2100, 0.7059]. Rust repeat was 0.9867 [0.9032, 1.0070].
For acknowledgement, K/Rust was 1.0955 [0.9076, 1.5417]. Rust repeat
was 1.0037 [0.4711, 1.2667]. The loan still uses 48 bytes against
40 Rust bytes. The machine was shared. Do not infer a speedup from
the difference between runs. The receipt interval permits regression.

[observed] memory.txt counts 290 requests totaling 177024 bytes
on stock Rust and 124 totaling 136388 on the bridge for checksum
158. A separate copy of the native archive redirects only its malloc
and realloc references to wrappers charging the same thread-local
meter. There were zero additional requests in this cycle. Retaining
4096 words in a fresh queue after setup triggered six runtime requests
totaling 129024 bytes. This verifies the spill counter independently.
Cumulative requests omit stack use, allocator overhead, peak live
memory and work before the measured cycle.

[inferred] Keep Rust. Sorting headers by insertion can be quadratic,
and the stable-order benchmark gives no bound on reorders, large
text packets or whole-engine latency. A typed provider for scene and
a registered callback loan are prerequisites to a shipping comparison.
No adoption, compiler edit or language proposal is part of this run.

## Shared publication services

[observed] At 03cc742837 the lead's types and five shared modules
supply all 18 listed publication interfaces. The standalone owner
build checks every imported name before flattening the providers.
The combined assembler resolves the imports normally. The 128-input
publication dependency graph type checked. The all-group assembly
failed on the duplicate CeProjection described in BLOCKERS.md.

[observed] CeShown moved the snapshot handle, fold selection, part
order and detach operation into K. A failed application still releases
the whole detached batch. ce_children_append and ce_children_at bound
child ranges. K compares roots. The actual Snapshot, typed Side
comparison, unpacking and application require Rust. The adapter still
uses temporary buffers and the host retains the six receipt words.

[observed] CePublishView has separate sessions for independent object
lifetimes. K now selects collector registrations, admits or discards
projection candidates, keeps the coverage cache and refusal history
and tracks pending, resolved and in-flight command counts. It grants
dialog receipts independently of host commands. An acknowledged flight
can still be undelivered when a new nonempty batch arrives. Binding
that batch initially refused. The fixed controller first discards the
matching old prefix and returns its count with the grant. The
displacement probe also checks an intervening empty batch.

[observed] The route provider orders visits and marks pushed entries.
K binds a loan over the occupied prefix, checks URL spans and returns
the Entry source and push status. Rust still builds typed maps and
executes the registered application collector. CeProjectionLoan,
CeStaged and CeBuilt identify the projection by slot. They do not
contain the installed objects. The structural and in-place paths
borrow the old projection when acquiring a token. Its optional native
fields can differ from those of the candidate. Typed installation is
still external, and the tokens alone cannot prove that the installed
payloads match. The arena grows per offer. See NOTES.md for the
missing ownership and retirement operations.

[observed] On 3214567e both targets approved 678 sites and kept 461
dynamic checks. All 231 cases passed on optimized native, sanitized
native, Pilot and Wasm. All 57 directed faults were refused. Three
samples of 40 mutations exposed nine gaps in the probes. Each exact
edit failed on replay after the additions in oracle/mutation/README.md.
The final two private observations were rerun with the same production
source digest in the unit command.

[observed] Two actual substitutions used a separate projection build.
A real queue settlement of 1 or 2 was replaced by 3 and a successful
projection finish of 2 by 1. Both unmodified Rust tests passed before
the replacement and failed after it. A second trace marker proved the
substitution ran. The two observed failures were "internal error:
entered unreachable code" and "invalid publication loan". Restoring
the binding is unconditional. These experiments demonstrate consumption
of two results. The operation omission checks separately test whether
each required return was recorded for the case.

[observed] The two byte readers each saw 1,000,000 seeded inputs
including all single bytes, mixed valid and malformed sequences,
control characters, line breaks, zero lengths, offsets near 2^32,
and 4096-byte runs. The copy accepted 309559 and refused 690441.
The queue accepted 316907 and refused 683093. Some output loans
were too short for copying. The queue had no such output constraint.
Every accepted packet was read back and every refusal left the queue
empty. The oracle takes range from scene/src/sides.rs and uses Rust's
String::from_utf8 as in that file. These observations cover the
adapter's byte spans. Complete scene error text, huge allocations,
deep application state and every host guard remain open.

## Measurements with shared services

[observed] For the same 128-child publication cycle, the paired
bridge/Rust median was 0.5973 with bootstrap interval [0.5960, 0.6057].
The Rust repeat/Rust control was 1.2185 [0.9886, 2.6448]. For receipts
the median was 1.1017 [0.8958, 1.1130] and the control was 0.9981
[0.2247, 1.1093]. The receipt state still uses 48 bytes against 40.
The shared machine produced large control variation. The publication
benchmark exercises the publisher and its Rust bridge. It excludes
full engine projection, installation and arbitrary application callbacks.

[observed] The metered cycle produced checksum 158. Rust made 290
requests totaling 177024 bytes. The bridge made 148 totaling 162100
including eight K runtime requests for 16384 bytes. The 4096-word
control produced six requests for 129024 bytes. Cumulative bridge
requests rose by 24 and bytes by 25712 since the previous owner
measurement. Peak memory and the projection arena are unmeasured.

[inferred] Keep shipping Rust. Receipt parity remains unresolved,
the publication control is noisy and no integrated engine speedup
has been established. Neither production row qualifies for adoption.

[observed] The separate commands probe runs a fresh Host in each of
five histories, first on stock Rust and then on the same source with
the bridge. It uses the original opening, button press and revision
APIs. Refusing the first scene dropped Blur. An empty second batch
left Blur for the earlier receipt. A newer nonempty batch delivered
FocusWindow and HideWindow in order and displaced Blur. Refusing that
batch released neither command. A mismatched receipt drained a later
ExitFullscreen and left Blur for its own receipt. Repeated drains
were empty. All five histories matched. The adapted trace included
add, resolve, available, freeze, matches and take. This is an extra
probe outside the counts of unmodified Rust tests.

## Audit follow-up on 3214567e

[observed] The earlier retention result was too strict. A private
Revision can name a span that is absent, or hold bytes that are
invalid UTF-8. Behind takes the part and defers validation. Retaining
the original offsets and bytes when packing fails reproduces both
the ordered Snapshot errors and the error from Folded::fold.
The default typed path continues to use the compact representation.
All one million generated typed loans were retained, read back and
then compared at two-part fold preparation. Of those, 683093 were
refused at fold time. The separate copy helper refused 690441.

[observed] Checking the trace alone missed an answer that Rust
recomputed after a successful K call. The three audited substitutions
still pass a boolean truth table. A manifest of the consuming
statements and their enclosing functions detects the change. The
binding generator is checked by removing only the observation and
early-return hooks, then comparing the result with compiler output.
The stock application remains the oracle for behavior. A source
digest alone establishes no behavioral equivalence.

[inferred] The owner abstraction kept the deferred bytes alive until
the read and supported rollback without borrowing a scratch buffer
across calls. The two formats share one storage arena. A typed record
for the retained part would be clearer with a distinct variant for
raw data. The private representation uses equality of two offsets
because a valid packed part always consumes at least ten header words.
No new language feature is needed to distinguish those cases.

[observed] Rust's overflow behavior follows overflow-checks. Two
builds with checks enabled caught 415 panics each. The other two
wrapped with zero panics. The charge order and visible fields after
each attempt agreed across all 2400 pairs. The Rust bridge still
executes the overflowing operations. The K function supplies their
operands and selects the base.

## Isolated covered-header cost

[observed] The audit identified quadratic movement in sorted
insertion. The [baseline](header-before.json) isolates the installed
Rust and K-backed bodies after slot resolution. The benchmark takes
the SlotId declaration from exact-core. Every eighth slot is recycled.
Each path must return identical ordered sets and entering and leaving
lists. Timing includes the adapter buffers and reconstruction of the
Rust set. It excludes session effects and the subsequent walk.

The heap arrays contain Rust allocator requests and cumulative bytes,
first for stock, then for the bridge. Each timing row gives repetitions
and elapsed nanoseconds for Rust, the bridge and repeated Rust. Sixteen
paired measurements alternate order. The summaries give median ratios
and percentile intervals from 5000 paired bootstrap samples.

[observed] On 2048 reverse-ordered slots the old bridge took 38.3797
times optimized Rust, interval 31.0303 to 39.2390. With sorted slots
the ratio was 2.3138, interval 2.2413 to 2.3209. The old insertion
loop can move 2096128 words on this descending input. The session
could reach this path with distinct keys ordered by projection node
instead of slot.

[inferred] Reuse the existing entering-index loan for an unordered
permutation until the difference consumes that space. Rotate the
generation-high key by 32 bits to implement SlotId ordering, then
invoke the shared base_sort64 on that projection. Copy original keys
through the resulting permutation and deduplicate consecutive keys.
Monotone input can be read forward or backward without sorting.
The algorithm uses the same loans and needs no new callback,
allocator, lifetime rule or language syntax.

## Header optimization and affected comparisons

[observed] The [second insertion run](header-insertion.json) added a
permutation with odd stride 61. It used the same powers of two and
one replacement per eight slots. The [ordered version](header-transient.json)
used the same harness, including the original set reconstruction
and the allocator meter. A ratio below one favors the bridge.

| 2048 keys | Insertion / Rust | Ordered / Rust | Ordered 95% interval | Rust repeat / Rust |
| --- | ---: | ---: | ---: | ---: |
| Ascending | 2.1416 | 0.7110 | 0.6996 to 0.7646 | 0.9958 |
| Descending | 43.2695 | 0.7141 | 0.4290 to 1.4735 | 0.9989 |
| Mixed | 11.8224 | 1.8643 | 0.8115 to 3.3007 | 0.9953 |

[observed] The ordered version used 207 Rust allocation requests
and 140136 cumulative bytes at 2048 slots, unchanged from insertion.
The direct Rust version used 214 and 78632. The permutation reuses
an existing buffer. Small sets also matter. At 16 slots the sorted
ratio was 1.2494 and mixed was 1.3125. The Rust repeat control for
16 sorted slots was 1.0778. At 2048 the repeat intervals for reverse
and mixed reached 1.4176 and 1.4180. Neither order establishes parity.

[observed] On the same optimized production join
with providers from aa4e82d684 the receipt ratio was 1.0787
[1.0702, 1.0884] and its control was 1.0002 [0.9884, 1.0031].
The whole-and-four-deltas cycle was 0.6083 [0.6070, 0.6121],
control 1.0005 [0.9925, 1.0017]. The meter still observed
148 requests for 162100 cumulative bytes including eight K requests
for 16384 bytes, versus 290 for 177024 on Rust. This cycle exercises
the publisher without projection or covered-header effects.

[inferred] Keep Rust in place. The next experiment needs a shared
ordered header owner so the engine can lend the installed set directly
to input and reset. That would avoid reconstructing the Rust set each
time. A separate integrated engine measurement must include the real
distribution of resolved header counts, key order, session effects
and follow-up walks. No new language syntax is proposed.

## Shared covered headers at 9103dc16d5

[observed] One CePublishView session per publication header store now
keeps the ordered prefix in an Arena[u64] and uses the published
CeCoveredSlots. Publication uses ce_headers_replace after normalizing
resolved keys. A change of generation on the same slot produces both
a leaving and an entering key. The bridge converts only those keys
to typed SlotIds. Input calls ce_headers_contains and ce_headers_edit
on the same store. Reset invalidates the live count with ce_headers_clear.
The Rust field holds one generated session. It retains no BTreeSet,
ordered vector or count.

[observed] The two seeds in [edges.json](edges.json) each drive one
million publications, geometry comparisons and membership checks.
The driver checks both the aggregate's index grants and the live
owner's packed results against ordered Rust set differences. It
also removes a key every fourth trial and clears the store every
113th trial. The two histories include 319577 successful removals
and 17700 resets. The independent host guard checks zero, duplicates,
recycling, removal of absent keys and republishing after reset.
Returning unchanged after a real change failed that Rust guard.

[observed] The compiler rejected the initialized u64 arena slice
in [the minimal probe](repro/arena_header.lsrk) with LSR0107.
The current owner copies the live prefix for shared operations.
A binary search over the borrowed keys therefore still costs
linear time end to end. An edit also copies the surviving prefix
back. The backing arena grows as needed before a replacement and
retains its high-water capacity across reset. Refusal leaves the
logical prefix and both difference grants unchanged. The generated
native ABI limits each slice to i32::MAX elements. No unbounded
or allocation-failure parity claim follows.

[inferred] A scoped mutable loan of initialized Arena[u64] elements
or a sibling operation taking that arena would remove the copies.
A loan may neither escape the method nor coexist with growth of
the same arena. The isolated timing uses the original Rust
walk_native expression and the installed adapter after identical
slot resolution. Each starts with generation one, alternates one
replacement per eight slots and retains its new state. The old
[transient comparison](header-transient.json) returned a fresh
Rust set and did not retain the new state across timed calls.
Use the new Rust arm as the baseline for the persistent owner.

[observed] On 3214567e the [persistent comparison](header-cost.json)
used 16 alternating paired samples per cell and two orders of execution.
Ratios use the paired median and a 95% bootstrap interval.

| Keys and order | K bridge / Rust | 95% interval | Rust repeat / Rust |
| --- | ---: | ---: | ---: |
| 16 sorted | 0.8930 | 0.8703 to 1.0261 | 1.0290 |
| 16 reverse | 0.6317 | 0.5840 to 0.6332 | 0.9892 |
| 16 mixed | 1.0940 | 1.0912 to 1.0971 | 0.9934 |
| 256 sorted | 0.5820 | 0.5491 to 0.5884 | 0.9989 |
| 256 reverse | 0.5374 | 0.5355 to 0.5393 | 1.0021 |
| 256 mixed | 1.3622 | 1.3485 to 1.3738 | 0.9974 |
| 2048 sorted | 0.5582 | 0.1505 to 0.5637 | 0.9996 |
| 2048 reverse | 0.5669 | 0.5643 to 0.5688 | 1.0027 |
| 2048 mixed | 1.7687 | 1.7612 to 1.7848 | 1.0020 |

[observed] At 2048 slots initialization used 20 allocation requests
for 144816 cumulative bytes on the bridge and 201 for 86888 on Rust.
Replacement used 17 for 110560 versus 214 for 78632. The Darwin
meter included the K runtime. The [publisher cycle](publication.txt)
without header or projection work measured 0.6097 [0.6038, 1.0512],
control 1.0026 [0.9941, 1.4333]. [Receipts](baseline.txt) measured
1.0948 [0.2997, 1.2128], control 0.9991 [0.2653, 1.0027].
The [publisher memory counts](memory.txt) did not change.

[inferred] The mixed-order regression and higher cumulative allocation
volume preclude adoption. Several repeat intervals were wide enough
to obscure the sign of a difference. Keep shipping Rust. The next
integrated comparison should include scroll frequency and ancestor
depth, where the copy per membership test may dominate.
