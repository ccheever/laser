# Block port findings

## Alignment ownership on 3214567e

The previous ledger counted both src/lib.rs and src/flow.rs as complete,
yet the adapter installed a Rust Alignment table. It used a pointer
for block, positioned and offset callbacks on each measured frame. The
two files share 2,434 lines of existing coverage. The separate partial
test in products still needs a GNU linker.

The [K registration](shared/alignment.lsrk) selects all three operations
from a factory and edits a registration in place. The frame carries
only the numeric tag. The [flow entry](flow/align.lsrk) matches the
stored mode, checks the request and invokes a named K operation. A
missing table yields no alignment or an unchanged starting offset.
An unknown tag or slot returns 0xffffffff. Rust continues to provide
the borrowed styles and fragment graph, convert public results and
link the requested solver, text and lookahead services. The stock
recorder retains the Rust table.

Two independent controls in [flow](flow/oracle/integrate.py) suppress
the K call or replace its reply. Each changes a registered child from
aligned to unaligned. The same child remains aligned on both runs
of the unmodified reference. A native three-arm sibling test and
two Wasm builds check registrations, edits and lookup. On Wasm the
constructor and edit calls reject factory 7 and u32::MAX with status
4 and preserve the sentinel in the caller's output slot.

The first shared sweep left three surviving edits. One changed a
write overwritten before use, two relaxed the public preconditions.
I removed the redundant write and passed the factory from the Wasm
caller. On compiler 335a4d45 the [final sweep](shared/mutations-335a4d45.tsv)
refused 36/36 shared, 40/40 frame and 38/40 flow edits. The two
[equivalences](flow/mutation-survivors.tsv) involve a safe flag with
no edge and an offset with zero spare width. The implementation,
vectors and test cases were unchanged across the next compiler switch.

The position-only replay originally omitted shared/alignment.lsrk
and failed to resolve lb_alignment_slot. Adding the declaration to
its own source list fixed the standalone replay. A subsequent run
straddled the update from 335a4d45 to 3214567e and failed the pin
assertion. Each Laser test invocation now requests a single file
and checks the version 2 entry, path, completion, status of each case,
counts, exit status and ok flag. Negative runs must contain a failed
case. A timeout or rejected file cannot count as a detected mutation.

The combined source hash stayed fixed across the two empty-tree builds.
Lean approvals rose from 11,979 to 11,991 of 21,135. The nine base
dependencies are byte-identical across snapshots 006 and 007. The
API dependency remains pinned to b6a8643bd as recorded in its vendor
directory. No foreign type is pending in [NEEDS.md](NEEDS.md).

The [band samples](oracle/baseline-3214567e.csv) measure the index,
which is separate from the alignment change. Across nine pairs, K took
median 37.282 ms and 3,260,416 bytes peak RSS. Rust took 23.005 ms
and 2,998,272 bytes. The paired changes varied from −8.1% to +614.7%
with median +146.1% on the shared machine. The earlier
[335a4d45 samples](oracle/baseline-335a4d45.csv) gave +77.3% median.
All 24 measurements on each pin agreed on checksum 3911494085880835045.

At 25a52a3618 all twelve group checks passed. The 11 focused flow
tests made 1,754 native dispatch calls. The combined check passed 192
block, 17 columns, 66 flex and 161 parity cases with 67 ignored. It
passed 8,202 checks per K mode and detected 582 named mutations, 14
root and 50 group bypasses and six disabled product registrations.
[Root evidence](evidence.json) records 9,144 residual sites and 9,141
emitted checks. The separate instruction suite passed 14 of 17 in
both builds and the full corpus had the same two assertion failures.
The measurements and earlier failures below retain their original pins.

## Results at compiler 91ed8193

The ledger covers 66 files and 26,519 lines in 12 groups. All 20 source
files and seven examples have K implementations. The ordinary integration
runs the original 192 block, 17 columns, 66 flex and 161 parity cases.
The release linkage, mixed-tree insertion, instruction and corpus results
are separate. See [products](products/README.md),
[reuse](reuse/README.md), [bounds](bounds/observed-failures.txt) and
[corpus output](oracle/corpus-failure.txt). The section history below
includes failures and workarounds from earlier compiler pins.

The assignment labels src/overflow_seed.rs and src/place_seed.rs as
source. Both module declarations in src/lib.rs require
`cfg(all(test, debug_assertions))`. I counted these two files as
replayed tests. All 66 paths and line counts match the assignment.

The [whole check](evidence.json) passed 436 enabled tests, with 67
ignored. All 8,201 checks passed on each of native O3, native ASan
and UBSan, and Pilot. The check caught 578 named mutations, 62
adapter bypasses and six disabled example registrations. The combined
library had 11,802 of 20,987 sites approved by Lean, 9,185 residual
sites and 9,093 emitted checks. A separate build with an empty Rust
source directory passed on native and Wasm.

The additional corpus comparison returned failure on both builds
with 320 passes, 130 ignored and the same two paragraph-edge failures.
The assertion output agreed byte for byte. The saved earlier transcript
also includes a Rust backtrace hint. The ignored insertion test stopped
at uncached seed 1 on both builds, leaving 127 seeds untested. The
million-line test passed on both with 132,090 clamped polls and raw
height 3,075. The three instruction failures on each build are recorded
in the bounds section. The GNU map test remains the sole partial row.

The [paired sweep](oracle/baseline-91ed8193.csv) covers only the band
index. Each process ran 64 iterations of the 11 sessions. All 24
measurements gave checksum 3911494085880835045. The nine Rust and K
pairs gave medians of 13.133 ms and 39.525 ms respectively, with peak
RSS medians of 2,932,736 and 3,047,424 bytes. The paired time changes
range from +36.1% to +508.7% with median +104.8%. The shared host
also gave a wide spread on the three Rust against Rust controls.

The first rerun crossed the update from 9d7587d8 to 91ed8193. The
combined build reported failed Lean cutpoints in base_cbrt,
lb_resolve_justify, lb_abspos_alignment_shift and lb_product_pixels,
and a pin assertion failed. I discarded the run. The new compiler
and its matching checker built the same functions with no edits.
The vendored layout API includes the three list implementations
from 0b618a2e6. All nine base files match snapshot 006.

Update 4 resolves the old Wasm arena failure. The original LbBands owner
now runs inside each Wasm batch on the same source as the native owner.
The replay exports a byte-slice entry and keeps all handles local.
Release and forced checks both match the two traces, reject an invalid
tag after each batch and preserve the input. Lean approved 146 of 211
sites. The bounded variant remains useful for exact capacity, refusal
and atomic promotion tests.

## Free interval projection

The private index in layout/block/src/bands.rs cannot be called directly
from an external Rust harness. The harness links exact-layout-block, compiles
the pinned module alongside it with the two parent aliases, and shadows the
fixture's receiver with a recorder. All fixture assertions still run. The
oracle calls the original implementation for the answers. See
[the vectors](oracle/vectors.txt) and [evidence](evidence.json).
The six stock sequences contribute 315 queries. Five additional sequences
include invalid areas, saturation, duplicate bottoms, reversed intervals,
two directions and random signed words from seed 0x36781234.

The initial projection consumed Rust edges. All 865 results matched on three
arms and all four point mutations failed. Native64 and wasm32 builds each
approved 69/70 sites including the vendored unit implementation. This tested
no index allocation, promotion or query work. K allocates no memory for the
scalar projection. The benchmark below covers the complete index.

Direct dependencies are the frozen La and Te schemas, available API core
and the current unit types and arithmetic. Only unit is needed in this slice.
No local stand-in. The stock full workspace command failed offline with
`can't checkout from 'https://github.com/expo/ibex3': you are in the offline mode (--offline)`.
The workspace projection follows layout/shapes, preserving the release
profile and registry versions, checksums and paths in the selected closure.
The system ar rejected deterministic mode with `ar rcsD failed (exit status: 1)`.
The runner selects the installed llvm-ar inside scratch.

## Measurement rule

Use the named workload **band-index sweep** for the section baseline.
Parse the 11 sessions in oracle/vectors.txt once. Start the timer after
input decoding. Repeat all sessions 64 times, creating fresh indexes,
adding every rectangle, calling edges, free and next_bottom, checking all
answers and releasing each index. Include the generated owner binding
and the return vector on the K side. Run optimized native builds on the
same machine, one warmup per implementation, nine alternating pairs and
three Rust/Rust control pairs. Keep raw elapsed nanoseconds, peak process
RSS and the validated result checksum. Report medians and the range of
paired changes. This is a baseline only. No shipping or parity decision.

## Rectangle index and ownership

The native LbBands owner keeps up to 16 valid projections in a K arena.
At 17 it populates an unpublished sparse segment tree and switches only
after success. Each insertion reserves space for at most one root and
four nodes per split for 32 splits. An explicit 33-entry stack replaces
recursion. At a split only nodes containing a boundary need further
subdivision. The min_bottom and ends_here fields index strict successors
in the same nodes, using (start, end] for bottoms and [start, end) for
coverage. This replaces the Rust BTreeSet. The original layout_graph
and directory examples informed reservation and rollback. No graph,
directory or dependency body was transcribed into the crate.

A band instance owns its two arenas. The generated native session supplies
their lifetime. The adapter converts signed endpoints to options and packs
the free answer in a one-element Rust Vec. It mirrors the promotion flag
only for the untouched Rust unit test. The graph and frame stack are still
Rust. No block scheduling or text claim follows from a passing integration.
The tests simulate storage refusal through small arenas. They check failed
promotion, retry, prior contents after failed growth, invalid tags and owner
isolation. Native and Pilot growth thresholds can differ. The tests require
the same retained answers, without imposing a common allocator threshold.

## Evidence and limits

The recorder wraps the stock private type in a separate workspace. It saves
ordered operations at drop, with empty indexes that performed no operations
omitted. The [binary trace](oracle/stock.bin.xz) is a sequence of little-endian
u32 lengths and sessions. A one-byte operation tag precedes signed 32-bit
fields in [recorder](oracle/trace.rs) order. Regeneration requires identical
bytes. All 10,090 sessions ran, including repeats. The 73,992 operations
comprise 17,215 adds, 44,932 free, 4,837 edges and 7,008 next-bottom calls.
The [extended trace](oracle/vectors.txt) adds the independently harvested
fixture and seeded cases, 250 adds and 865 combined queries. No unique-case
count is inferred by summing these overlapping suites.

All 42 K tests passed under optimized native, forced ASan/UBSan and Pilot.
The 11 fixture and extended sessions, five private tests and 26 batches
of stock traces ran on each arm. All 26 seeded K mutants compiled and
failed tests. A mutation of the last rollback initially survived because
a duplicate consumed the last reservation before the new entry. Padding
with duplicates first forces the new insertion itself to fail. The revised
case rejects the mutation on all three arms. Native owner Lean approved
106/127 sites, leaving 21 checked at runtime. Two native consumers imported
LbBandEdges from the same schema. The separate three-module build approved
67/68 sites. Native record-valued calls, owner export and Wasm still need
a join. See [LLP 0040.001.000](../../../../llp/0040.001.000-native-record-imports.rfc.md#schema-only-revision).

The direct Wasm arena build failed with `use of undeclared identifier 'LaserArena'`.
An editable i64 slice failed with `read-only variable is not assignable`.
The portable build lends unsigned word buffers, including 8,192 node slots,
to the same K traversal. [Storage specialization](oracle/wasm.py) replaces
the arena operations and passes state explicitly. K handles capacity,
slot assignment and refusal. Binding the loop limit to a local resolved
`portable.function 49 failed Lean cutpoint check`. The first specialization
also rewrote its own capacity check and the first add failed. Now the
rewrite applies only to the native traversal. Release and forced Wasm
each replayed both traces, refused short buffers and accepted exact fits
at five small words and 1,620 tree words for the repeated unit interval.
All three Wasm capacity mutants failed assertions. Lean approved 173/270
sites on that harness. No growable Wasm owner is claimed.

The integrated adapter replaced the whole bands implementation in scratch.
An early Rust link failed with `E0463: can't find crate for exact_layout_block`
until the generated binding was also on the dependency search path. A first
parity workspace omitted kernel/tables/scale-measured.md. The current copy
includes those tables. Separated target directories avoid artifact reuse.
The default unfiltered native suites passed 192 block, 161 parity, 17 columns
and 66 flex tests, with 21, 39, 5 and 2 ignored respectively. Block made
56,777 query calls, parity 2,883. Neither columns nor flex exercised a
query, so parity supplies the dependent evidence. These are debug Rust
tests linked to the optimized K library. The block and parity suites also
made 17,215 and 1,619 insert calls respectively. The block count for each operation
matches the recorder. The isolated unmodified block suite also passed
192 cases with 21 ignored. Ignored cases have no credit.

## Assembly and coverage

The [assignment list](GROUPS.tsv) agrees with PLAN.md and aggregate.csv on
all 66 paths. The [assembly check](oracle/groups.py) imports all 34 frozen
records into a fresh native sibling, constructs and reads every field and
checks the schema digest. The combined native build includes the vendored
unit arithmetic and distribution, API core, snapshot 002 base text,
Unicode grapheme tables, text work and grapheme helpers, all three schemas
and the bands owner. It approved 407/541 Lean sites. It built with RUST_TREE
set to a missing directory. Only unit operations are needed by bands.
At that checkpoint the other 13 groups had no integrated K bodies.
The 315 lines of bands.rs reached rung 3. The other 26,204 lines were at
rung 0, including every standalone test and example. Line totals follow
the pinned inventory, including the empty line after a final newline.

A one-byte budget on a four-word record reproduced the allocator mismatch
in the compiler workarounds. Both native builds admitted the row. Pilot refused
it. The lane blocker report includes the full `laser test tiny.lsrk` output.
That compiler probe is outside the product suite. For a deterministic
check we exercise exact buffer limits in the Wasm storage specialization.
Native and Pilot discover the first refused growth independently.

The initial repository check reported
`ERROR examples/exact3/plan/schema/digest.lsrk:1: malformed LLP target: 'LLP 1248 D4 (Exact3)'`.
After merging the coordinator branch at 4c2a6677 the check passed. No
out-of-scope file was edited by this lane.

## Additional failure

The extra layout-corpus run reported `320 passed; 2 failed; 128 ignored`
plus two ignored removal tests, with 546,747 adapter queries. The first
comparison build reused the recording workspace's Rust index and produced
the same counts. A clean, isolated rerun of the paragraph module confirmed
the same two failures and identical eight-row diffs with stock Rust and with
the K adapter. Neither failing case called the band index. They are
`paragraph_edges_match_the_browser` and `seeded_block_rule_paragraph_edges`
in controls::paragraph_edges. See [failure output](oracle/corpus-failure.txt).
The expectations are unchanged. This suite provides no passing rung.

## Baseline result

The initial samples on Apple arm64 gave median 8.247 ms in Rust
and 13.823 ms through K. K took 72.0% longer by the median paired ratio
(range +60.4% to +79.3%). The three Rust control changes ranged from
+0.9% to +14.8%. Median process peak RSS was 2,834,432 bytes for Rust
and 2,818,048 for K. Process RSS includes the driver and allocator. It
cannot isolate arena capacity or establish a memory advantage. Every
answer was checked. An initial XOR checksum cancelled over 64 repetitions,
so the retained run uses a multiplicative accumulator as a second check.
The timing includes boundary conversion, storage and cleanup. The shared
host and small sample preclude attributing the difference to one operation.
There is no integrated performance claim. Keep shipping Rust.

## Geometry and joins at a4758abd

The coordinator now has twelve groups. The lead took geometry and merged
bands and trim into it. Each group owns 1,083 to 3,534 Rust lines. There
were no block requests in this merge. The sibling graph imported all 34
unchanged layouts, constructed and read every field and called a sibling
consumer on all three test arms. The small argument, result, edit, arena,
nested field, owner and Wasm probes in the lane report still failed on
dc92ac9b. Native tests alone do not force a join. The full assembly includes
published API core, lengths, text, lists, tree, graph and text engine work,
grapheme and line breaking. No shared schema was forked.

The geometry overlay bypasses the 21 pure Rust functions in its operation
list during integration. All 192 block and 161 parity tests passed, plus
17 columns and 66 flex, with the same ignore counts. The recorder ran those
block tests and one extra boundary test (seed 0xa1561f37). Its first
in-process deduplication table triggered the stock assertion
`no_process_state_and_interleaved_sessions` at line 545, which named
`layout/block/src/geo.rs`. Moving deduplication to the external collector
removed this process state. No test was edited. The recorder now emits
about 1.5 GiB before deduplication. This is test overhead only.

[Geometry evidence](geometry/evidence.json) records 190,830 distinct
pure input and answer rows. Of those, 165,300 are point construction.
The 83 dense point batches and 160 general batches passed on three arms.
All 26 geometry mutations failed. Both Wasm builds agreed and approved
213/267 Lean sites. The joined native adapter approved 1,204/1,888.
The two partial rows conservatively retain rung 2 pending the rest of
their bodies.

On Rust 1.100.1 the old hardcoded deps path caused
`error[E0463]: can't find crate for exact_layout`. Cargo now reports
the artifact directories to the oracle and benchmark. [Pinned samples](oracle/baseline.csv)
on the same band-index workload give Rust 6.227 ms and K 10.191 ms.
The median paired increase was 63.1%, range 49.7% to 80.6%. Rust control
pairs ranged from -0.9% to +13.4%. Median process RSS was 2,768,896
bytes for Rust and 2,736,128 for K. These supersede the initial baseline.

The lead added a local length resolver in geometry/resolution.lsrk for
the missing API resolve_length, stretch, calc and signed sides. It uses
the API percentage and aspect ratio code and Lu arithmetic unchanged.
A bounded iterative stack evaluates the reference's 64-node prefix trees.
The scratch API exposes authored percentage words, aspect components and
a borrowed calc table. No private state is inferred from Rust memory.
The initial Wasm check matched 10,249 distinct sizing cases, including
seed 0x9e5124. This alone does not raise coverage.

The expanded sizing fixture holds 10,289 distinct calls, 10,280 successes
and nine diagnostics. All 233 batches passed on three arms. Both Wasm
builds also matched. Lean approved 548/688 sites. The first mutation sample
missed a changed grow flag and a changed min comparison. Keeping rare
automatic minima and adding all comparison forms caught both mutations.
The final check rejects all 26. An isolated stock run supplied 192 block
tests and the sizing driver added one test. The native joined adapter
passed the same 436 tests with Metrics::new now delegated to K. The
remaining frame methods on geometry.rs still execute in Rust.

## Margin trimming

The native shim replaces the entire Rust traversal, including collect.
K decides visit order, skip and stop conditions, collapse groups and the
first fixed-height cutoff. It requests and allocates logical slots in two
caller-backed buffers, clearing the draft length on terminal failure.
The host supplies named tree reads, physical capacity and the returned Vec.
The caller can cancel by dropping the private buffers. This arrangement
keeps the same algorithm on Wasm and native. K tests include a stale child,
a crossed traversal and a retry at short capacity.

The two unmodified feature tests and the extra driver (seed 0xd39f12a7)
yielded 914 resolutions with 5,215 visits and 5,870 edges. Of these,
553 succeeded. There were 75 container, 111 flow, 172 layout and three
length refusals. All 103 tests passed on three arms and all 29 mutations
were caught. Lean approved 634/779 sites in the replay. Each Wasm build
made 230 midwalk growth requests. Every short request preserved state
and the entire drafted edge buffer byte for byte. The block and parity
suites passed with the native shim. The resumed feature test also runs
unported Rust control flow. Its replay credit covers the trim calls only.

## API adoption at e1c90be60

All 93 vendored K files match their sources byte for byte. The standalone
base text copy used by API text and tree is snapshot 002. The full link
uses text 003 once for the API and text engine, plus table 002 for API
core. The layout/api, layout/unit, text/engine and text/tables SNAPSHOT
files identify the upstream revision. There was no group request or
landed block group other than the lead at this merge.

The temporary resolver and comparison evaluator are gone. The public
byte loan feeds layout/api/lengths through rebased seven-word rows.
A CSS expression has at most 64 contiguous terms. Each of four sides
has its own window. Missing IDs stay invalid. This preserves the public
loan without bounding the session table. The mutation checks now target
the joined API code, including comparison, decimal, clamp and signed
edge semantics. Additional mutations alter the window start, length and
comparison permission. No vendored source is changed on disk.

All five layout/block scan results were classified as false alarms in the
compiler team's report. With 378c10b8 the signed i64 store built for Wasm,
the one-byte refusal passed all three arms and system ar produced a native
archive. The sibling record tests still passed and all four record or arena
signature probes were rejected with LSR0102. The nested record, owner and
Wasm imports are still unsupported. The portable band index still needs
bounded storage because the growable Wasm Arena probe fails in clang.

The updated compiler and Rust 1.100.1 reran the [band sweep](oracle/baseline.csv).
Median elapsed time was 14.627 ms in Rust and 21.495 ms in K. K's paired
median increase was 62.7%, with pairs from -25.9% to +442.9%. Rust against
itself ranged from -39.4% to +47.5%. Peak process RSS medians were
2,883,584 and 3,047,424 bytes respectively. These are noisy shared-machine
measurements of a single component. The same checksum appears in every row.

## Vertical finalization

The dedicated Rust driver (seed 0x849ebb5f) is the vertical coverage.
The unmodified block and parity suites made zero calls to these functions.
There are 500 flow snapshots and 504 overflow snapshots. A mutation that
included zero-area rectangles survived the random data. Adding one zero
and one positive unit on each axis outside the parent rectangle caught it.
All 20 mutations are now refused and 18 test batches passed on three arms.
The Wasm drivers check short input, short output and exact output, with
945/1,298 Lean sites approved for the production test link.

The first comparison of native replies failed to parse a binary record.
The runner had combined stderr counts and buffered stdout records in one
stream. An explicit flush after each complete packet fixed the ordering.
The 1,004 integrated replies then matched all the stock bytes. The two
passes retain caller-owned lists, asking for output capacity before any
placement change. The API graph, scroll and out-of-flow K services handle
child clipping, scroll reachability and forwarding.

## Intrinsic and empty-frame replay

At ff3c572c6 the 93 vendored K files matched their sources byte for byte.
The new tree manifest omits a redundant base text entry. No sibling block
group or request had arrived. Rust reference recording used seed 0x463a95ed.
The 15,113 distinct calls split into 1,548 clear operations, 1,186 floats,
1,436 contributions, 937 child updates and 10,006 empty queries. There are
546 NanInput diagnostics. All 454 batches and the private graph test passed
on three arms. Both Wasm builds matched, with Lean approving 1,188 of
1,672 sites on each target. The adapter writes the five K run fields back
to the parent, which still owns its scheduling. It inserts a successful
answer in the caller's Rust arena. The production K publisher independently
uses the La graph. The private test checks keys, proof, offsets, overflow,
padding, release, short rows, full slots and refusal before publication.

The first Rust probe panicked at layout/api/src/space.rs:411:52 with
`unknown interned value`. A synthetic break ID used to decline a request
cannot also serve as an internable key. Intern a real default key and
keep the synthetic input local to the refused request. Another failure was
`immutable_store_visits_are_linear_across_nested_layout_questions` at
tree_stores.rs:106:5 with `[(16, 152, 171), (64, 618, 699), (256, 2482, 2812)]`.
Reading child and text fields unconditionally in a recorder changed the
count. Record the stock decision as it happens. In the integrated path K
requests only those fields the active decision needs. Text remains unread
when children already disqualify the shortcut.

The first mutation sample missed the keyword fast path. Combining an
intrinsic maximum with a fixed minimum or bad padding exposed the skipped
work. SimpleTree normalizes mixed overflow, so a private check supplies a
raw one-axis pair. Comparing the unread text marker with 1 distinguishes
it from a true text result and catches deletion of the children guard.
An untyped zero offset failed compilation. An i32 mutation survived the
small sample until it included successful nonzero strut and BFC offsets.

## Joined runner and mutation audit

The runner uses an isolated copy for each sibling check, collects failures
in assignment order and still attempts the production link. In a temporary
two-group probe, the first check returned 27. Both original evidence files
were unchanged, the second check emitted its report and the joined archive
was built before the runner reported the first failure. The ledger counted
only the three assigned paths in a simulated claim over all 66 rows. This
probe used no sibling code and earns no coverage.

The first kmutate sweep tested the native index and its private tests.
Starting promotion at one active node escaped the native traces because
reserve initializes all arena rows. The same change skips root installation
in a dirty Wasm table. The committed Wasm comparison rejected it with
`AssertionError [ERR_ASSERTION]: Expected values to be strictly equal`.
The runner now uses both storage models for shared index sources.

The first joined check with all four geometry source files passed 436
tests with 67 ignored. The combined native library approved 6,032 of
10,370 Lean sites. The portable band harness approved 176 of 273. The
nine feature cases were rerun separately after the full integration with
per-call markers in the adapter. Each ratio case reached Metrics, each
length-math case reached dimension resolution and each trim case reached
the K traversal. No case or threshold in the Rust tests was changed.

The remaining local projection of scroll-container behavior had duplicated
the API's mixed-axis predicate, nonnegative gutter, padding-edge inset and
specified border-size logic. The lead now passes a LaScrollStyle directly
to views/scroll.lsrk for those operations. The block ratio rules still
follow geometry.rs, which subtracts the gutter from the transfer edges.
Before replacing the old helpers, a scratch assembly passed the committed
geometry, sizing, dimension, frame, vertical and trim vectors on Wasm.
The revised gutter and growth mutations were refused. The exact vendor
sources on disk remain untouched.

## Integration at 95645d51d

The separate API jobs, observation and transaction code and the text engine
flow implementation now link after their prerequisites. All 111 vendor K
files matched the source checkout. The three sibling record probes, the
joined library and the portable band build passed. No sibling block group
had landed. To follow R6 the complete inventory moved to aggregate.csv.
The lead ledger contains only its assigned seven rows. The runner takes
the toolchain commit from K_PIN or LASER_PIN, verifies it against the
coordinator pin where present, and records rustc --version for both the
group and root evidence. The checked-in fallback pin is gone.

A fault replacing a right-edge minimum by an unconditional write escaped
the initial tree sweep. Insert the same interval twice with right edges 3
and 4. Both the partial query and the private cover row must keep 3. Moving
the reservation guard into a pure predicate lets the check distinguish
4,294,967,166 from its successor without allocating the arena. The six
private tests passed and each targeted fault failed on the three-arm run.
Some fully contained subtrees can be visited in full without changing the
answer. The surviving mutations table identifies these performance-only
changes and assignments that merely write an equal value.

`npm run check` hit `LLP references and metadata: spawnSync python3
ETIMEDOUT` and `Gate exceeded its 60-second budget.` after the merge.
I reran the four commands in COMPILER.md individually. The seven cap
categories passed, caps.test passed 22/22, issue format passed and
ref-check reported 271 LLP docs, 1,497 refs, 0 errors and 0 unchecked.

## Checking inactive and default fields

The orthogonal-space adapter previously sent only changed fields back
to Rust. Six edits to defaults survived. The Rust encoder now checks the
other fields against the full stock default. K sets an error bit on an
unexpected constraint or stale payload. The adapter rejects that bit.
All 1,729 recorded child spaces passed eleven batches. Mutating clearance,
IDs, fixed dimensions, definiteness, the layout-root bit, BFC offset or
fragmentainer was caught. The predicate that checks a columns container
also has direct tests for FlowRoot and InlineBlock. Their earlier return
from separate hid the effect of the predicate in the original sample.

A shift of one byte in the authored percentage's high coefficient and
one in the box-sizing tag survived. A private wire check puts distinct
bytes on each side of the field boundary. Both changes now fail. A second
private check exercises calculation window lengths of 7, 8, 39 and 40
bytes, a 65-node table with a 64-node loan, distinct rebasing for the four
sides and a missing ID. This verifies the private conversion to the API
layout, including zero, negative zero and the smallest nonzero pixel bits.

## Size and allocation boundaries

A disabled diagnostic in lb_measure_axis survived the first sample.
The extra Rust driver now sets each axis's size, minimum and maximum to
NaN and positive infinity in separate calls. The new calls produced six
length errors and six valid answers. The altered size branch now fails.
The 10,301 distinct cases passed 233 batches on all three arms and both
Wasm runs in a separate assembly with the 125 K dependencies at d45a2a5d3.
Its sizing link approved 730 of 976 sites on both targets.

Of eleven surviving edits to the resolver, the private calculation check
caught nine. A header with zero terms already rejects all IDs, and setting
the term count to its current value changes nothing. The trim protocol
now checks a fresh state with a stale depth or a stale draft, the largest
legal depth and draft and the two attainable capacities adjacent to the
doubling cutoff. Five more edits failed. The exact cutoff is unreachable
because each candidate word count is a multiple of three.

Three malformed vertical frames reached untested count guards. An
individual count may wrap the offset, consume the next placement or
contradict the declared total in horizontal writing. The private K check
and both the Rust-vector and malformed Wasm checks now exercise these
paths. Each changed guard failed on the three-arm test and the forced
Wasm build. The two other vertical survivors affect an unused ratio flag
and an extra call to the API that returns an absent result.

## Percentage bases and height proof

Seven mutations of the intrinsic child's percentage basis escaped when
the child's inline size was independent of its block size. The recording
overlay now also measures a 2:1 child with auto width and 50 percent height.
The column content case has raw width 2,048. The ordinary column and
unfragmented cases have width 864 for a definite parent. With an indefinite
parent they keep the 179 to 1,320 content range. Another mutation incorrectly
marked a fixed offer as definite. A new empty block request gives that offer
a false definite bit. The Rust trace grew from 15,113 to 15,120 distinct
inputs with every prior row unchanged. Each of the eight edits failed one
of the 35 targeted K batches.

At d45a2a5d3 all 125 vendored K files matched the original sources. The
separate native library approved 7,414 of 12,671 Lean sites. The pinned
corpus rerun against the preceding dependency snapshot again had identical
paragraph failures. For the full suite each version passed 320 cases,
failed two and ignored 130. The native overlay recorded 142,467 insertions,
34,931 edge queries, 45,104 successor queries and 466,712 free-space
queries. The filtered paragraph run made no band calls. All expected data
and tests stayed unchanged. Both commands exited 1 with
`Two paragraph-edge failures on both stock Rust and K adapter`.

## Shared math and API session at 57ddbe47c

The upstream length manifest retired its private power helper. The block
join and sizing driver now use the five libm sources from snapshot 005
in the order listed by layout/api. The license accompanies the files.
After txn the join includes the API's session projection and boundary.
All 134 vendored K files matched the upstream bytes. The native build
approved 7,826 out of 13,302 Lean sites, and rustc built its generated
bindings. The separate sizing run matched all 10,301 committed calls
in 233 three-arm batches and on both Wasm builds. Lean approved 813
out of 1,064 sizing sites on native64 and wasm32.

The prior combined run exercised the earlier dependency snapshot and
passed 436 enabled tests with 67 ignored. The full check can outlast a
coordinator merge. It now hashes the source files and fixture inputs
before checking, then verifies the digest again before publishing.
I tested that changing source changes the digest and writing evidence
does not. The latest full rerun uses a separate copy under scratch.

## Independent fault sweep

I ran kmutate once on each of the 14 implementation files with up to
40 edits per file. The first sweep, made during development, rejected
448 out of 504 with zero timeouts. I repeated the 56 survivors against
the revised fixtures on the d45a2a5d3 dependency snapshot. The original
reports give the line and token but no column. I tried each candidate
position on ambiguous lines. The reservation overflow guard had moved
to its own predicate, so I changed that predicate. All 14 clean control
runs passed. Of 63 follow-up edits, 44 failed and 19 preserved the answers.
The two inclusive tests for containment share one explanation. The
18 reasons are in [mutation-survivors.tsv](mutation-survivors.tsv).
The second run targeted survivors only.

| K file | Initial edits | Initially rejected | Follow-up edits | Follow-up rejected |
|---|---:|---:|---:|---:|
| bands/edges | 4 | 4 | 0 | 0 |
| bands/index | 40 | 39 | 1 | 1 |
| bands/project | 20 | 17 | 4 | 1 |
| bands/tree | 40 | 29 | 12 | 2 |
| bands/wasm | 40 | 40 | 0 | 0 |
| geometry/empty | 40 | 39 | 2 | 2 |
| geometry/geometry | 40 | 38 | 3 | 2 |
| geometry/intrinsics | 40 | 33 | 7 | 7 |
| geometry/logical | 40 | 34 | 8 | 8 |
| geometry/metrics | 40 | 39 | 1 | 1 |
| geometry/resolution | 40 | 29 | 11 | 9 |
| geometry/style_input | 40 | 38 | 2 | 2 |
| geometry/trim | 40 | 34 | 7 | 6 |
| geometry/vertical | 40 | 35 | 5 | 3 |

## Measurement after refreshing layout/unit

The [new samples](oracle/baseline-57ddbe47c.csv) have the same checksum
as the original baseline. Nine paired sweeps gave median Rust 10.146 ms
and K 19.770 ms. Median paired change was +135.7%, with changes from
+48.3% to +341.8%. Three Rust-to-Rust control pairs ranged from -54.4%
to +73.9%. Median process peak RSS was 2,850,816 bytes for Rust and
3,047,424 bytes for K. The machine was shared and compilation continued
during measurement. K was slower in all nine pairs. This measures the
index in isolation, including the bridge. It gives no whole-layout result.

On the same merge npm run check passed in 35.48 s including 22/22 tests,
issue format and 1,538 references in 271 documents.

## Adapter negative controls

R9 of WORKAROUNDS.md asks whether bypassing an adapter entry can leave a
passing answer. The final stage of the root check creates fresh copies of
the stock and integrated crates after the unmodified suites. It appends
the same extra unit test to each. A thread-local selector affects only
the scratch adapter. Each route runs with its call enabled and then with
that single call suppressed. Both Rust answers and the normal integrated
answer must agree, and the bypass answer must differ. The first targeted
run rejected all 14 skips, including owner creation, promotion, individual
band queries, margin edges, metric and frame calls, placement and overflow.
These are additional fault probes and do not increase the Rust suite counts.
The adapter uses no serde derives. The private byte loans carry typed
in-process layout fields. There is no text parser in the geometry group.

## Compiler 2f0700f0

The compiler changed while two reruns were in flight. The first finished
its suites and then refused to write evidence at
`assert pin==(Path(os.environ["KPORT"])/"compiler-pin").read_text().strip()`
with `AssertionError`. I interrupted the second stale run during the
geometry check. Neither report was used. On the old pin, separate
paragraph and corpus comparisons at 57ddbe47c gave the same eight
differences as before. Each full comparison had 320 passes, 2 failures,
130 ignored and the integrated run made 689,214 index calls.

On the new compiler the schema-only limitation has narrowed. All 34
frozen records went to another module and back by value. The test sets
a distinct value in each field and compares every returned field. It
passes on native O3, ASan/UBSan, Pilot and the exported Wasm test. Both
consumer and producer must import the type even when the caller infers
the return type. Edited record and arena arguments, nested public
records and a multi-module owner export still fail. The current errors
and earlier reproducer files are in the lane's BLOCKERS.md.

The band packer now takes an LbBandEdges record directly on both targets.
The Wasm build imports both real siblings. The original and revised
single-file versions each approved 183/280 Lean sites on this compiler.
The module build reports 180/277. The difference follows the module
split. All three builds kept 97 runtime checks and matched the same
stock and extended traces. Both release and forced builds with imports
matched. The three seeded capacity changes still failed.

The [new compiler measurement](oracle/baseline-2f0700f0.csv) produced
the original checksum in every sample. Rust had a median 17.620 ms and
K 28.275 ms. Median paired change was +103.5%, ranging from -48.3%
to +242.4%. Median RSS was 2,949,120 bytes and 3,047,424 bytes,
respectively. The wide spread again limits any timing inference.

## Dependency snapshot at 9a723f226

The joined library now includes session observation after the API boundary
and the text engine's bidi, itemize and prepare manifests after flow.
These are real dependency implementations. They add no claimed block
paths. All 146 K sources under vendor matched their upstream bytes.
The native link approved 8,332 out of 14,216 Lean sites. The schema
module graph used the original 34 named records and passed on both
targets. In a fresh kmutate sweep of the three changed bands files, all
four edge edits and 40 index edits failed. The 20 projection edits had
the same three equivalent survivors at lines 14 and 16 as before.
There were no timeouts.

## Combined evidence on 2f0700f0

Full runs passed on the dependency snapshots from 57ddbe47c and
9a723f226. The latter produced the committed evidence. I verified its
input digest, joined source digest, group report digest, each fixture
digest and the regenerated coverage table against the checkout. The
geometry run passed 1,770 three-arm batches plus two private checks
and refused all 186 seeded faults. The band run passed 43 tests and
rejected 28 K mutations and three Wasm changes. The schema round trip
passed separately. The unmodified suites passed 192 block, 161 parity,
17 columns and 66 flex cases, with zero failures and 67 ignored.
The additional vertical trace matched all 1,004 answers. Each of the
14 adapter bypasses produced an answer different from stock Rust.

On this pin the separate corpus comparison on the 57ddbe47c dependency
snapshot again had 320 passes, 130 ignored and two failures in each
implementation. Both the filtered and full commands exited 1 with
`Two paragraph-edge failures on both stock Rust and K adapter`. The
filtered run had no band operations. The full run made 689,214 native
index calls. See [the diff](oracle/corpus-failure.txt). This suite is
excluded from the passing count.

## Flow

The child has two different probe paths. A normal band step advances the
index by at most sixteen. A height correction in Receive first finishes
the index and checks the new edges. In the latter path the next-bottom
lookup is skipped if the edges changed. Returning a request from K lets
the bridge reproduce both the edge results and the sequence of index
calls. The repeated input projection is a performance cost of keeping
the borrowed frame in Rust during integration.

An initial trace sink used a thread-local set in flow.rs. The stock
no_process_state_and_interleaved_sessions test rejected the scratch
source at end_to_end_reuse_and_receipts.rs:545. The recorder now links
an external test-only deduplicator. The production bridge and the Rust
crate have no additional process state. The scan and interleaving test
passed on the new recordings and on the combined adapter.

The regular tests do not cover the child solver's vertical modes. The
extra Rust cases supply vertical and sideways parents, auto sides, wide
cursor limits, intrinsic keywords, fractional offsets, NaN refusals,
16/17 exclusion boundaries and self-collapsing children. The invariant
cases recover the two Rust debug panics, record the state after unwinding
and require the corresponding K result. The adapter maps these to the
same messages. The actual exclusion storage comes from the frame and
the layout arena. The relative-offset entry calls the vendored lengths
solver with the same calc projection as block sizing.

The independent kmutate sweep used 40 seeds each on align, answer, child
and turn, and all 28 seeds on relative. The first passes accepted 25.
Adding vertical, clamp, debug, short-buffer and calc vectors caught 19
on replay. The six equivalent changes are in flow/mutation-survivors.tsv.
The 1,791-word mutation of the inset buffer failed when all 64 calc rows
were projected for the fourth side. The default gate also runs 19 named
mutations and three native bypass probes. During development the first
integrated check rejected a change to the number of supplemental Rust
tests while running. Its evidence was discarded and the check restarted
from the new Rust fixture.

## Dependency snapshot at aa1a78cb3

The solo flow merge brought the layout API work loan and text selection,
paint, walk and edit implementations. Their published manifests now join
the production library. Selection calls base_rem_euclid. The first link
failed with `AssertionError: ['base_rem_euclid']`. Copying the text
engine's unchanged snapshot 005 libm/remainder.lsrk resolved it.

## Position

The layout API already supplies static-offer, static-offset, forwarded
out-of-flow and scroll completion operations. The new solver calls them
with the fragment's physical writing and margin data. The position
exchange holds the active box state and requests outstanding work from
the frame. Bounds, holds and release order stay observable. Projecting
the intrinsic key into the layout API normalization routine avoided
duplicating the caller's fixed-width firewall.

In the assigned suites 33 cases reached the positioned solver or
publication. Two cases took a cold path through the block and flex
solvers. Their original calls must be checked through geometry instead.
A separate supplemental driver exercises vertical out-of-flow forwarding,
which the first 19,173 distinct records missed. A second driver supplies
nonzero clearance on both inherited and local containers, omitted RTL
overflow handling and exact end-collapse boundaries.

The first mutation pass tried 40 seeds in each of three K files. Nine
survived. The expanded cases caught five. The four equivalent changes
are in position/mutation-survivors.tsv. The fixed input array used by
the three-arm replay is sized to the largest actual record in the
fixture. Production calls receive the caller's slice directly.

## Shaping and prepared cores

The immutable core crosses the adapter as a retained handle. K owns
the index, dense swap removals, link repair, recency, byte budget and
the sequence of releases. The native test checks pointer identity after
ten thousand hot hits. Histories repeat the actual operations, including
duplicate reads, while encoding repetitions once. The cache trace
compares an event digest and the final instruction count. A digest
collision would be a miss. The native suite also observes payloads
directly. Counting every word in the loan as a separate retirement
would change how much work a release requires. The adapter limits index
retirement to the resident slot count and zips the request index with
its handles when retiring the ready directory.

Batch lookup uses a dense directory with 257 buckets and a byte equality
callback on paragraph hash matches. A long chain can cost a linear scan.
The original ready store used an ordered map. Each poll compares at
most 65,536 bytes, handles up to 32 incoming answers, or advances up to
4,096 glyphs or fallback bytes. The count pass and two directions
of UTF-8 reconstruction call the vendored layout and base text code.
The native failed-run test directly compares every glyph and flag. The
portable test compares the digest for each poll, with raw advance bits.

The first fault sweep on four source files tried 160 edits, refused 119
and timed out on one. Forcing the cache chain search to skip a bucket
walk left a cyclic chain and the mutated Wasm run exceeded 90 seconds.
The 40 survivors prompted short-store, saturation, default budget,
zero-width, malformed reply, field collision and growth cases. In the
second run the malformed-link case still missed a link to a newer
resident slot. The new chain-order check exercises that specific
case. Six equivalent changes are in shaping/mutation-survivors.tsv.

## Dependency refresh f871cbfb9

The vendor scan missed the block directory. Byte comparison nevertheless
found stale 002 table and 002 and 003 text copies. A single 006 directory
now supplies the latest table, text, six math sources and the license.
The layout API length manifest still lists 005. Its math sources compare
equal to 006, so the loader resolves their basenames in the newest
snapshot while keeping the upstream manifest byte for byte. The root
gate prints all matching versions and requires a match to the newest
one, including for otherwise unused copies. The combined link includes
the API journal, roots, shaping service and observation index. The K
layout API inputs are copied unchanged. The text engine and tables
production sources had no newer changes at this merge.

## Lines

The scheduler owns the order and limits for scanning relative boxes,
visiting cells, painting glyphs and ranges, publishing pieces and placing
atomics. Node keys include the generation. K links the rows of a loan
and sets growth requests. Rust lends typed fragments, tree styles,
shaper metrics and text payloads. Geometry resolves sides and flow
supplies relative positioning over the integrated K link. The arena
retains its role as the external line store.

K separately plans the 256-part hash window, moves the coordinate
cursor, charges for a second hash pass and directs gathering at most
one 256-line chunk before returning to the caller. The adapter reads
only the six endpoints K supplies for hashing. The stream uses the
vendored layout API hash functions with part offsets relative to that
window. The API overlay exposes its prehashed constructor, preserving
the original debug assertion against the whole Rust list. The Rust
counterpart of the computed hash is never supplied to K.

Supplemental recorder cases re-use the stock static-position, piece
geometry and overflow blocks with explicit tree and arena answers.
They include absent extents, both hanging edges, RTL precedence and
inverted extents. The seven publication sizes include zero, one, both
sides of a chunk boundary and a three-chunk gather. Nine assigned
non-text cases have no line requests. The group also checks the real
Metrics calls of those tests against the geometry recording.

The line mutation pass seeded 40 faults in each of placement, columns,
output, pending and wire. The first run refused 166 of 200. Replaying
survivors after adding probes for stale loans, unboxed and boxed bidi
levels, unequal glyph and range lengths, invisible point effects,
relocation and publication phases left three equivalent changes
documented in lines/mutation-survivors.tsv. The six native skips
exercise the record selector, partial and final hashes, node insert
and find, and suppression of a piece in the original inline test.

## Inline

The walk inside a display-contents element has two stacks. The frame's
walk is borrowed. A paragraph scan owns its inner stack, list of passed
places and cursor into that list. Matching consumes a prefix, comparing
both parts of the parent key and the child index. A text service can
suspend the scan. The Rust seed that reads the entire run in one call,
rescans a run or rereads positions remains in place in debug tests.

K selects the next child and directs collection, configuration, delivery,
preparation, float indexing, breaking and output. It computes the two
intrinsic passes and when to replay a committed prefix after a float.
The adapter exposes borrowed trees, text engine operations, line jobs,
budgets, frame services and arena holds. The text is a Rust str loan.
K rounds each 1,024-byte cut using at most three continuation bytes.
Node and style indexes share the generation-aware table in lines.
The adapter holds the typed values at the offsets in that table.
A plain paragraph can reuse a prepared core only after the K eligibility
and style, direction and empty-box checks. The stock unit module
place_seed.rs is compiled only under cfg(all(test, debug_assertions)).
Its two cases are replayed as tests.

The recorder includes 2,048 reproducible generated margins and offers,
byte cuts around multi-byte characters and charge attempts including
saturated spent counters. The non-inline cases in block_and_ifc and
inline_repairs also exercise the separate geometry trace path.

The first inline sweep ran 40 seeds on each of four files. Of the
160 changes, 138 failed immediately. New private scan, margin, replay,
band, membership and boundary probes rejected 21 of the remaining
changes. See inline/mutation-survivors.tsv for the equal-capacity
case. The integration controls separately remove classification, index
insertion, lookup, sibling interpretation and passed-place matching.
The first three break the original scene commit test. The other two
break the original bounded read test.

## Content alignment

The K alignment state chooses a safe divisor, clips negative free space,
then advances one child, pending static position (including its containing
block) or line coordinate per job step. A line request is serviced by the
pending-lines implementation. When it reports exhaustion, K translates
the baselines and overflow exactly once and requests the scroll shift.
The native harness replaces the layout API scroll shift and finish bodies
with a loan of the four wide bounds to the vendored K scroll library.
That path also covers scroll geometry returned to non-block solver tests.
The debug-only duplicate-fold and duplicate-translation controls are
unchanged. Both original test modules remain Rust.

The recorder exercises all twelve alignment modes, free space around
zero, the unit extrema and 256 seeded offers per mode. Additional frames
pair a containing block and an uncontained static box with a line and
range, including a zero shift. The regular suite alone supplied only
child and completion transitions.

Of 5,855 observed records, 5,166 were distinct. All passed three-arm
replay and both Wasm configurations. The native block and parity runs
passed 192 and 161 tests. Both bypasses failed as required and the 23
named changes were rejected. The separate mutation sweep rejected 115 of
120 seeds. At zero free space the alternative branch divides zero by
one or two. The other four mutations change visits, ratio basis, writing
mode or sizing. Neither shift nor finish reads those fields, as the
caller already supplies the physical axes, size and four bounds.

## Compiler update 4 and dependency refresh

The compiler pin changed during the inline and alignment root runs.
Their pin guards stopped the checks in shaping and geometry respectively.
The new compiler accepts the existing loan and module protocols. No new
Arena export, slice equality or experimental scalar sum is required.
The integration merge at 3b5476346 has the pinned crates. Graph drain
and records, child-list operations, transactions and work dispatch were
refreshed from that tree. The API product helper defines the same symbol
as the vendored layout unit library. The join uses the unit implementation
once. The unit inputs are unchanged.

## Reuse

A retained fragment list stays in the API arena. K decides which child
to visit, whether its strut and position match, whether to ask, replace,
append, slide, or leave the remaining tail in place. Narrow coordinates
saturate at the point of placement. The cursor uses signed wide sums.
The patch controls include the full epoch, key generation, dirty extent,
free credit, last matching offset, and whether the next action must
release or retain the child. The Rust integration borrows native API
objects to carry out the requested operations. See reuse/README.md.

A first bypass returned an empty answer on every reuse request and the
Wave 8 test still passed. The ordinary frame path could recover the final
geometry. The revised control observes the return of the fast path at
the caller, compares every resume decision, cold hit and budget reading
against the pinned version and refuses the empty answer. The frame-size
test also exercises both factory choices through K.

The untouched Rust hourly insertion test fails at
tests/end_to_end_reuse_and_receipts.rs line 146 on the first seed. Node
5 has SpaceId(11) in the incremental tree and SpaceId(0) in the uncached
tree. Both the unmodified checkout and instrumented copy emitted the
same two canonical trees. The assertion stops the Rust loop at seed 1.
Keep the ordinary suites separate from this extra comparison. Reproduce
by running the following command in the Rust checkout with the lane
environment set.

```sh
cargo test --locked --offline -p exact-layout-block --test end_to_end_reuse_and_receipts -- --ignored --test-threads=1
```

The first end-collapse mutation survived because the cases with a
nonzero pending margin never combined all three relevant flags.
Crossing those flags with both unit extrema and wide extrema exposed it.
The first absolute-position sweep also lacked a Clip boundary on each
physical axis. The admission matrix now covers all five overflow tags
on both axes. A separate whole-epoch edit uncovered an accidental
comparison of the wrong fields in the parent check. The isolated
padding, border, epoch and proof cases caught that error before integration.

The [band sweep on compiler update 4](oracle/baseline-9d7587d8.csv)
returned the same checksum on every sample. For the nine paired trials
the medians were 8,992,250 ns and 2,932,736 bytes RSS for Rust and
14,027,250 ns and 3,080,192 bytes RSS for K. The median paired change
was +67.4%. These are whole-process samples on a shared machine. The
sweep measures only the band index.

The first independent sweep seeded 40 mutations in each of five files.
It rejected 194, timed out on the container test and left five survivors.
Replaying the timed-out mutation and every matching location for each
survivor with the expanded fixture rejected them all. The 48 named
changes are enforced by the group check. The new trace matches both
trees in the extra mixed-tree failure and the cancellation case passes.

## Block frame integration

The frame directory owns the transitions of the measured solver and its
text-capable wrapper. The adapter borrows the host tree and arena, preserves
the identity of typed callbacks and handles, and executes returned actions.
The text wrapper can retain a scanner between calls. The measured version
does not add that field. K chooses a factory and decides whether a previous
spare child, shaping service or policy survives recycling. The release
phase gives back one reference per turn and transfers an unfinished drain
to the arena if the frame is cancelled.

The first instrumented immutable tree exceeded its visit bound. The
recorder had looked up the parent and child span again for a trace row.
Taking the values already returned to the solver brought the stock trace
back within the original bound. The three tree-store cases include one
that starts directly at a measured leaf and refuses a content keyword
before constructing any frame. That case needs the API's actual returned
metrics and keyword decision. For that check, the layout API overlay calls
the vendored fixed measurement and tree admission functions through
operations 34 and 35. Both have independent skip controls. Test helpers
for uncached recursion are reached by block_and_ifc as well as the
separately reported ignored mixed-tree run.

The oracle harvested 254,527 records including four supplemental tests.
It deduplicates within a test before emission and across tests for the
236,188-row fixture. Test attribution stays in the evidence. The extra
inputs exercise the admission, margin, signed-unit, exclusion, placement,
phase, registry, question, disposal and poll boundaries. The replay checks
all 16 words, including cleared inactive payloads. The frame contract
also feeds stale slots into the private transition functions.

Forty independent edits per production file left five initial survivors.
New cases distinguished unused intrinsic slots, the non-column basis,
invalid configuration operations, missing extras on drop and adjoining
margins on static placement. Rerunning each edit then failed the Wasm
comparison. The group check additionally injects 42 named changes.

The first complete run on 9d7587d8 passed 658 replay tests on each arm
and 192 block and 161 parity tests natively. All 19 assigned cases had
both recorded inputs and observed K calls. The five native skip probes
failed the selected tests, while both executions of the stock code and
the intact adapter passed. The full block run logged 34,181,534 calls
to the frame adapter, apart from the two API hooks.

## Buttons and line clamps

A button's first question depends on both the fit predicate and the
offer. K chooses between passing it through and requesting a max-content
layout. Only an oversized result at max-content calls for the min-content
pass. If the final fragment supplies neither baseline, the K replacement
uses the end of the content box. The first baseline stays absent.
The ancestor pass carries a pending baseline owner and records the
nearest enclosing button. The descendant pass works on a borrowed stack
and returns the compound and fragmentation flags to install at each push.

For a legacy clamp, K tracks a signed 64-bit remaining count so an exact
last line can be distinguished from overflow. Reaching zero records an end.
Passing zero makes a cut possible. A separately charged descent can yield
after exhausting a batch, before another block is entered. Each completed
child reports whether to install its border-box extent in the job table,
return a named refusal or keep searching. The typed adapter retains the
natural fragment across a shape request. Completion and cancellation
have different release actions.

The job table uses base_map64 and full generation/index keys. A growth
request keeps the old table live until a successful rehash. A test uses
513 inserts, overwrites and removals with indices shared across seven
generations. The direct K checks include invalid views, an incorrect
live count, tombstones and failed lookup after removal.

The test module for line clamping is gated on debug assertions. A release
filter selected no tests. Rebuilding with the test profile, opt-level 3
and debug assertions ran the ignored million-line case unchanged.
Both executions finished in 65,915 polls for the first offer, 66,053
for the second and 132,090 for the clamped layout. Heights were
1,025,000,000, 1,025,000,000 and 3,075 raw units. The slowest clamped
poll took 226.54 ms in stock Rust and 245.53 ms in the adapter run. The
test compares each with its own unclamped passes. Timing does not enter
the cross-build equality check. See controls/million.json.

A second run after separating the table capacity result preserved those
poll counts and heights. The slowest clamped polls took 193.91 ms and
191.79 ms respectively. The group gate includes the ignored case.

The initial removal test checked the count after removing the same key
twice. Moving the decrement to a missing key passed that test. Checking
the count immediately after the first removal caught it. The independent
mutation pass tried 40 edits per production file. There were 28 survivors
and one timeout across the five files. The expanded probes reject each
of these edits individually. They include relative inset labels,
baseline and column exclusions, all initial clamp pass choices, a read
at the growth threshold, an equal-sized table rebuild and duplicate
keys. Testing the capacity response separately exercises overflow
without requiring a 16 GiB slice.

The final table passed another 40 independently seeded edits. Controls
recorded 47,660 calls and 47,498 distinct pairs in the 192 ordinary
cases and four probes. All 529 replay tests passed on each of three
arms. Both Wasm builds matched every pair, with 621 Lean approvals and
483 residual checks. All 46 named mutations and five bypasses failed
as intended. Native integration passed 192 block and 161 parity tests.

## Product composition and release linkage

The first adapter printed the same values as the six Rust examples.
It nevertheless linked 172 text symbols, 49 text table symbols and two
lookahead symbols into the registration without inline formatting.
The text-only example linked both lookahead symbols too. A shared
factory constructed function pointers behind branches driven by a
runtime result. The native linker had to retain the targets. The frame
bridge now specializes the available callback slots when it is compiled.
It still asks K for each registration, and an unavailable callback
request fails. The text-free executable dropped all three sets of
symbols. The text-only one dropped lookahead and kept both text crates.

The ignored Rust test drives Cargo again from its test executable.
The check supplies that build with a Cargo path that also passes the
offline and locked flags. The unmodified test cannot use the Apple
linker. Its first link fails with `ld: unknown options: -Map=...`.
The separate Mach-O comparison sums sizes for live object symbols in
__text, __const and __cstring. The read-only sections have different
boundaries from the GNU map. No GNU section counts are inferred from
the Mach-O sizes. A map can contain binary string bytes, so the reader
uses a byte-preserving encoding for the ASCII headings and addresses.

The recorder ran 199 cases including six instrumented originals and
one boundary generator. The 12 assigned ordinary tests all have stock
packets and native K calls. These and the seven added cases emitted
3,606 observations, 3,076 distinct. Decimal probes include both signed
extremes, exact integers, 1/64 increments and 2,560 seeded pairs. The
K formatter emits a signed decimal and the UTF-8 multiplication sign.
All 36 tests passed in each of the three modes. All 31 named changes
and 80 independent mutations failed. Both Wasm comparisons matched.
The four native bypasses cover the two named refusals, a grid track
cap and a non-stretched wrapping item.

After the release callback fix, the full extra corpus again returned
320 passed, 2 failed and 130 ignored for stock and integrated builds.
Both failure blocks matched byte for byte. The controls paragraph
line-edge and kept-space-prefix-level files were left unchanged.

## Checkpoint order and cost calibration

The bounded-runs group consists of test files. The counters, test
construction, thresholds and verdict fixtures stay in the pinned Rust
workspace. In the recorded copy, each sample set from the fixture
constructor or verdict carries the retired instructions, system time
and largest allocation for each reading. The original methods give the
expected masks, quiet quorum, cheapest undisturbed reading, most expensive
adjusted reading, selected allowance and raw resolution. Time in the
kernel that occurs on every pass belongs to the call. Only the excess
can reduce its own instruction count. K checks for overflow in the
allowance product, including the exact last representable multiplier.

A separate observer captures one trace of each tree. It preserves
session and generation, shape ticket and run index, the box passed to
each solver and the distinction between a yield and an accepted poll.
The two readouts are compared in order, including the transaction after
the second layout, cancellation, retirement and destruction. Costs are
excluded from this equality. Measurements use a fresh workspace without
observers or the band logging used to count calls.

Of 40 independently seeded edits, two only stored the current minimum
again on a tie. See bounds/mutation-survivors.tsv. A third changed the
adjusted threshold for a raw crossing. The probe now gives the second
sample 1,000,909 instructions and one more unit of kernel time than
the first. It has raw excess, adjusted cost exactly 1,000,000, and
one unread crossing. The distinction disappears if only raw equality
or only adjusted values strictly below the bound are exercised.

The recorder passed 193 tests, including the added cost generator.
Across the ten assigned ordinary cases and generator, 8,679 observations
gave 8,631 distinct pairs. All 97 tests passed in each of the three
K modes. Both Wasm builds matched all 8,631 pairs, with 973 approvals
and 1,311 residual checks. The 27 named mutations failed. The third
independent survivor failed when presented with the exact equality
probe. The native audit made 5,773 cost checks. The ordinary block
and parity suites passed 192 and 161 tests, and disabling metrics, frame
or cost computation was detected in all three probes.

The 15 release sequences matched byte for byte across 11,599,245 calls,
including 132,059 shaping replies, 3,398 single releases, 33,062
retirement steps, one cancellation, 21 rollback steps and 15 commits.
See bounds/evidence.json for per-tree digests and event counts.

The original release instruction suite ran alone, one test thread at
a time. Each build passed 14 and failed 3 of 17. Both found the same
33 unlisted checkpoint crossings, both exceeded the wide-grid cleanup
bound, and both stopped the uninterrupted comparison at Removal.
The readings differ numerically. The original output for each assertion
is in bounds/observed-failures.txt. The measurements were made against
the combined library recorded in bounds/readings.json.

The extra release drive retains both budgets on both builds. It ran
50 jobs on 13 trees and compared 100 accepted layouts, 100 receipts
and 50 charge counts. All matched across implementations. Only the
second Removal receipt differs across budgets, at both pairs of offers.
The changed bytes at zero-based offsets 5 and 6 are in new_root,
after the present tag and four-byte base_root. The stepped root is
10,001 and the uninterrupted root is 20,000. The operations and layout
bytes agree. The port preserves the reference behavior.
