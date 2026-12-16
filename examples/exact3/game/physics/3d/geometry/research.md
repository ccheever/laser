# Placed geometry experiment

## Differential

The inherited observer covers table sealing and decoding, placed frames,
mass, support, convex and mesh contacts, and ordered sweep callbacks.
The new negative-zero input uses the same Rust constructor. In the pin,
game/physics/core/src/math.rs check_vec3 calls check_finite and norm_zero
on each offset component. Copying the original offset preserved the sign
bit. shape.lsrk now calls pc_norm_zero before publishing the frame.
The measure rows include an empty part whose placement is arbitrary.
An absent collider instead produces zero and identity axes.

## Timing rule

Measure the mixed primitive mass workload in oracle/bench.rs. Use a
single optimized driver, alternate execution order and retain raw wall
nanoseconds and a repeated Rust control. Compare all ten output words
before timing, then compare the accumulated digest for every sample.
Each measurement uses a preconstructed box and capsule and cycles
power-of-two scales. Report the sizes of both input frames, live return
values and whole-process peak RSS. The loop has no scratch or heap
allocation. It includes generated native ABI cost on the K side.
A busy shared host and one process cannot establish performance parity.

The first 11 pairs of 200,000 calls had median Rust 6,730,822 ns,
K 8,540,436 ns and Rust control 6,102,008 ns. Digest
4507890536971976335 agreed in every run. The Rust input was 64 bytes
and the ABI frame 68 bytes. Optional results occupied 44 bytes each.
The process peak was 12,521,472 bytes including startup. These are
observations of this host and build only.

## Native projection

The separate integration build reaches bodies for rigid pose validation,
broad for p3_tree_node_batch, and terrain for source sealing and contact.
The Rust visitor consumes the cursor one part at a time. Triangle corners
come from the same K node as the next cursor. The two-sided triangle
connectivity is constant. The first integration used the original
physics-core Convex constructors. The extended integration installs
pc_convex from the existing vendor tree in a private copy of that
crate. The bridge translates the packed result into its private
fields. The typed World, reference-counted shape mirrors and
cross-version Reader remain Rust. No external crate or copied base
snapshot was added. The existing parent vendor tree supplies game/math,
game/physics/core, game/data and game/spatial.

The unmodified native tests passed the 15 selected library cases,
including all matrix and rest cases, and all four cases in the queries
target. Physics-hulls passed five with ignored cases enabled. The
independent free-flight and contact witnesses stay in the Rust test
oracle. The test rows only claim rung 1 because the full scenes run
through native K, while the three-arm differential exercises smaller
geometry operations.

## Comparison and controls

The 1,696 committed rows passed native optimized, native ASan/UBSan
and Pilot in one complete v2 test entry. The Wasm and native projections
matched those rows, including 152 shape requests and 144 convex queries.
Lean approved 2,537 sites and left 978 residual on each target. The
one-million-input stream produced 387,038 accepted tables, 237,244
short reads, 240,590 invalid counts and 135,128 invalid topologies.
The first uncached run rejected 215 seeded changes. A second run
matched the seed hashes. The independent native faults changed output
in 33 out of 33 cases. Six separate query bypasses each failed at
least one original test. The query_core method occurs in both sets.

The first full integration passed 459 tests, failed two, and ignored
165. Running only the two affected targets on untouched Rust passed
four, failed two and ignored six. Thread IDs are the only normalization
in the captured failure text. The assertions match in full.

| Assertion | Actual bytes | Expected bytes | First unequal offset | Actual and expected byte |
|---|---:|---:|---:|---|
| durable_save.rs line 132, this build writes the earlier bytes | 5,318 | 5,733 | 1,788 | 2 and 0 |
| observe.rs line 553, generated-4 loaded boundary | 5,143 | 5,544 | 882 | 2 and 0 |

The first query fault driver failed to build with E0425 (missing
QueryWork) and E0609 (missing Work.counts). Its debug assertions
were enabled while its linked physics-core used the release layout.
The independent fault driver now uses the corresponding release
configuration. The Cargo test runs use their original debug settings.

## Shared records and costs

The geometry closure omits body, proxy, geometry, shape_spans,
mesh_view and regions. The separate exchange test joins the published
records directly and passes all 1,696 rows. It follows child to root,
reconstructs the accepted pose, moves the retained geometry and
compares centre and basis bits. It also checks the part count, rejects
a mismatched key, reads a hull through its span, validates mesh roots,
takes capsule travel from a body row and compares region offers with
the original ranking calculation. This probe makes no claim about
whole-world retention between steps.

The five public integer records qualify for the lead's separate import
test. Our frame and query calls need floats, nested values and arena
loans. The frozen exchange therefore still uses one source join.
The K query cursor makes the resume position explicit. It permits the
Rust closure to stop owning a triangle before the next request. Typed
storage and borrowing across the game query interface remain work
for the combined port.

A second timed run of the same workload through check.sh bench gave
medians of 3,886,842 ns in Rust, 5,518,951 ns through K and 3,903,313 ns
for the repeated Rust control. Peak RSS was 12,533,760 bytes. The
different wall times with unchanged answers illustrate the shared
machine noise. Both runs include the same ten-word digest check.

## Bounded sweep

I interrupted an initial shape sweep started with the earlier budget.
It reported 124 possible faults and a passing control before termination
(exit by signal 15, then an assertion on the missing result). It has
no credited results. After the shared machine guidance changed, the
replacement run used two scratch workers. It sampled ten changes each
in shape and dispatch, plus two in each of the other sixteen files.
All 52 were refused, with no timeouts and no survivors. This is a
sample. The older equivalence notes in mutation-survivors.tsv describe
previous wider sweeps. The per-file log, source, compiler, script,
vector and joined replay hashes are in sweep.json.

## Extended constructor and combined gate

The rerun using the K convex constructor had identical test status
hashes, totals and normalized assertions to the initial run for each
of the four suites. All 202 test and fixture files checked against the
pin were unchanged. The copied core module reconstructs private Vec
fields from the K-packed convex. K computes the segment edge, polygon
normals and the second winding of a two-sided triangle. Only the
extended Cargo build uses that projection. The independent query
bypass control still links the stock optimized physics-core crate.

The lead's check.sh build-joined in a scratch copy passed all 14 groups.
I compared the recorded source digest with the live joined sources.
It was eeabd3934dc6c04f60d3b52ff98386e98eb8a22f9d59325a2570647b327286e7.
Lean reported 4,395 approved and 1,786 residual sites each on native64
and wasm32. Five import tests and 71 tests in 23 shared modules passed.
The shared modules also refused 84 invalid preconditions. The contact
limits test ran 104 calls, rejected 15 seeded faults and recorded four
equivalent changes. These counts describe the lead's shared gate.
They are separate from the geometry sweep and the 215 seeded edits.

The final check.sh bench linked an identical generated source, binding
and object to the extended integration run. Over 11 pairs of 200,000
calls the medians were 3,463,505 ns for Rust, 5,175,376 ns through K
and 3,505,925 ns for the Rust control. Process peak RSS was 12,492,800
bytes. The K median was about 1.49 times the Rust median on this run.
The raw samples, compiler and toolchain are in bench.json.

## Repository validation

The combined npm gate exceeded its 60-second limit three times. The
first run timed out checking budgets and the later runs reached the
budget tests. Running each component directly returned zero for all
four. repository-checks.txt preserves the output with the executable
path replaced by $NODE. The original timeout remains in force.

## Update 7 follow-up on mod.rs

The unchanged gate passed after the merge at 3214567e49a7c269f30b969994aa3e2fde1541a2.
Its evidence matched the previous file byte for byte. No local base
snapshot is present. The provider closure hashes include the selected
vendored definitions. The 215 targeted refusals and 52 sweep refusals
were retained for the unchanged executable join, probes and vectors.

P3ShapeBank owns three arenas. A failed load leaves live false, and
a retry clears all private prefixes. A successful load freezes the
table until the last snapshot handle is dropped. K resolves each u64
ordinal before copying any output. An insufficient destination returns
the exact length without a partial publication. The Rust projection
uses the single selected hull or mesh for the typed consumer. Data
encoding still requests all the words. The schema adapter restores
static names. A versioned game/data Reader supplies its own Cursor.
There is no second retained list of hulls or meshes in Shapes3D.

The native owner builder refused to import a file of public functions
with “owner dependencies must contain only public records and imports”.
The harness tests the directory with real imports and joins those
exact provider bodies once for the owner. The first reduced run
compared 4,096 streams, including 1,580 accepted tables. The full
run compares every accepted table through both the native session
and the original encoder. A tiny arena tests refused allocation.

An initial sweep refused 16 of 20. A width wider than u32, a zero
stride contract and a one-byte owner budget separate three survivors.
The tiny-budget harness initially copied a file over itself and raised
SameFileError. It now builds into a separate output directory. The
second sweep refused 19 of 20. Changing next < least to next <= least
only changes the branch when both answers have identical bits.
The command, compiler, tests, vectors, shared provider content and
result are pinned in retained-sweep.json. Only the two new files ran.

The first route instrumentation produced “expected expression, found
as” in rustc. Parenthesizing the injected block fixed the cast. Three
helpers had no direct callers in the projected probe. Both observers
now also check a permuted frame. The manifest pins 42 direct call
sites, one per selected adapter method. The clean observer must equal
stock. Poisoning a selected K result after the call must change those
bytes or trip an assertion. Restoring stock output in that path fails
the gate. Separate early-return controls still exercise the original
queries and the 33 observer bypasses. The 42 exclude optional profiling
and the independent full-suite query projection.

The native bit probe places both signs of zero, subnormals, infinities
and NaN in individual dimensions, offsets and scale. It compares all
ten mass words for 144 inputs, 144 shape decisions, 93 slop outputs
and 21 binary64 finite decisions. It runs the pinned methods through
a private observer with overflow checks enabled. A valid rounded or
box limit is positive. Empty and mesh limits repeat the slop operand.
No opposite-signed zero tie can select a different valid primitive
limit. This run makes no claim about other architectures, unchecked
integer behavior or exhaustive special inputs for contacts. Chunked
reads and writes beyond one ABI slice remain unresolved.

The complete retained-owner check exited 0. The 1,696 vector counts,
Lean counts, million-stream partition, all 15 library, four query and
five dependent passes and the 459/2/165 versus 4/2/6 stock comparison
agree with the unchanged run. Ten of the 42 poisoned returns triggered
assertions and the rest changed observations. All 33 bypasses and six
query controls were detected. The four directory tests passed on all
three arms, with 40 approved sites and one residual on each target.
The native owner reported 29 approved of 99. The 111-file partition
passed. The 14-group source still hashes to
eeabd3934dc6c04f60d3b52ff98386e98eb8a22f9d59325a2570647b327286e7.

## Update 7 follow-up on query_shapes.rs

The extended check copies only the pinned workspace under scratch.
The query projection keeps the typed physics-core recipient. It now
asks K for one complete packed result. This removes the Rust xyz and
index vectors, polygon gather loop, edge gather loop, sheet constructor
and the round trip through a second constructor from this path.
The independent observer still links the stock core with no access
to private Convex fields. Its staging loans and bypass controls remain
as an additional check.

Numeric Arena.as_slice gave LSR0107. Passing an Arena to a Slice
parameter gave LSR0105. The integrated join specializes the existing
pc_convex body mechanically, changing the two read-only inputs to
Arena and their indexing to at(). It removes the no_gc claim in the
specialization. The independent constructor still consumes slices
built from the original Rust case data. The packed words must agree
including outward normals, indices, reversed winding and radius.
The packet cursor remains stationary on a short buffer. The controls
also exercise completion, an oversize slot count, oversize vertices,
invalid cast coordinates, refused allocation and an invalid edge.

The first packet sweep refused seven of ten. Two changes returned
success after a failed topology push. One ignored the constructor's
zero result. Added six-word and seven-word arena tests and an edge
pointing beyond a one-vertex store. The changed source and replay
were swept again. All ten sampled edits were refused by the fast
stage. The sample positions change with the source. The second
run is pinned separately from the owner and four-group results.

The first 4,096-frame experiment found a reach difference at input
25. The mesh absolute value helper compares with zero, leaving the
sign on negative zero and negative NaN. The integrated extent entry
now masks the sign. Input 33 then yielded different NaN signs from
an infinite sum. The emitted laser_rt.h returns 0x7ff8000000000000
for every NaN in laser_f64_to_bits. Following the R4 NaN exception
the observer counts each differing word and requires both sides
to be NaNs. The reduced run delivered 3,466 packets and refused 630
nonfinite casts. It found 3,802 different NaN encodings. All other
words matched. No signed zero exception is used. The narrow provider
entry p3_query_reach is still subject to the pc_abs64 limitation
recorded in NOTES.md. This is additional reason to keep the row partial.

The full query-frame generator uses a fixed xorshift seed. It injects
both signs of zero, both infinities, both signs of the smallest
subnormal and a quiet NaN into each scalar field and cycles the
primitive kind and cast flag. It directly compares the original
Frame origin, axes, place, reach, radius, vertex sequence and the
finite cast decision. The million cases produced 849,934 deliveries
and 150,066 bounds errors. Every non-NaN word matched. The raw
comparison reported 921,483 unequal words with NaN on both sides.
These are word counts, not a count of distinct inputs. The packet
replay passed 1,696 Wasm rows and 654 three-arm cases selected from
query, mesh_contact, shadow and sweep.

The integrated delivery run also passed the full stock comparison.
The selected library, query and dependent passes were 15, 4 and 5.
Cargo's full 3D result remained 459 passes, two failures and 165
ignored. The original Rust control had four passes, two failures
and six ignored. The normalized assertions for durable_save and
observe matched exactly. The clean delivery control passed all four
queries. The read, cast_shape, query_leaves, next_packet, query_checked
and query_parts faults caused 3, 2, 2, 3, 2 and 3 failures, respectively.
The six independent stock-core controls also remained effective.
The exact source from the integrated library was verified by digest
and checked on native64 and wasm32, both with 3,701 Lean approvals
and 1,617 residual sites. The owner has its own native build report.

The repository command timed out on reference validation at 60.04
seconds. The four components passed separately, including 22 budget
tests and 2,371 references without errors or unchecked entries.
The raw output is in repository-checks.txt.

## Shared mod.rs operations

The narrow replay still hashes the original four-provider inputs. The
new mesh access exports and broad dependencies changed that manifest.
An initial replay failed its script digest. oracle/isolated.py now
checks the old manifest in scratch and leaves every provider intact.
The live join links the seven groups plus the mesh exchange functions
and resolves imports against shared declarations. Arena parameters stay
private to this unit. The final three mesh clip callers use the same
mechanical arena specialization as the lead's convex contact functions.

The first accepted-row sweep refused six of eight. A single body could
hide a skipped store because the call had an equivalent direct fallback.
A second generation now has to survive the first lookup. The other
survivor changed the guard for an empty ranking. A separate check now
supplies no offers, axes or output. The rerun rejected all eight.
The new replay ran 1,696 Wasm observations and 1,372 three-arm tests.
It omits schema, table and footprint inputs from the extra three-arm
run. Those run in the original three-arm suite. Eight live result
overrides in the observer each changed the answer or stopped execution.
The search caller still computes per-axis grants and owns trajectory
state. The rank and bound records alone cannot supply that operation.

## Query delivery with the common visitor

The integrated path imports the visitor, body, proxy, geometry, shape,
mesh and tree modules. The broad provider supplies p3_hit_id. Each
leaf call loads a snapshot and lends one id per physical slot, so
draining the id list needs no Rust traversal cursor. This adds an
O(nodes) result loan. The empty tree, free slots and live parent links
remain the broad provider's responsibility. The private check exercises
a left child at a larger physical index than the right child, a short
loan, a truncated snapshot and the exact visit count.

The test compares batches of one through four parts with the individual
packets already checked against Rust. It observes every word, including
both windings, repeated triangles, the terminal cursor, mismatched root
generations and short-buffer retries. Two of the first eight mutations
survived. Filling one packet while multiple end slots are available
distinguishes a partial delivery from a retry. An infinite translation
distinguishes a visit from a cast. The second run refused all eight.
The original stock-core observer remains independent of the packed
constructor. Only the Cargo workspace exposes the private projection.

The 32-slot delivery array is a batch size. An exclusive next position
resumes a long mesh query, and a large hull requests its exact packed
capacity. The u32 span boundary on a single immutable store or packed
convex remains unproved for larger native inputs. No claim covers
arbitrary captures across the native ABI or an evolving World lookup.

The integrated placement build had 3,880 Lean approvals and 1,752
residual sites per target. With the visitor path the counts were
3,928 and 1,781. The query check ran in an isolated copy of the group
while the placement check finished. The assembled K input matched the
live checkout byte for byte. All 202 test file hashes and 46 adapter
input hashes matched at publication. Both runs had the same two
failures as the original pin. All four query tests passed cleanly.
The final six delivery faults caused 3, 2, 2, 2, 2 and 3 failures in
entry order. The cast still exercises next_packet. The visitor now
reads an ordered batch directly. The two controls reach separate calls.
