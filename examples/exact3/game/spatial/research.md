# Spatial findings

## Shared Aabb and typed view lookup

Physics 3D needs a value it can pass between tree, source and path
visitors. The public corners preserve Rust's min then max order. Each
contains x, y and z in f32. Arena slots belong to the consumer. The
spatial index keeps its private row layout, resolves a live handle
before copying the six fields and exposes no internal slot to visitors.

A first Wasm experiment exported arena arguments from a root module.
The compiler rejected that host boundary. Importing the shared file as
a sibling keeps the borrow inside a single call. The private view helper
uses that same import. Both the direct consumer and the view ran on
Wasm. Native Lean approved 5 of 5 and 207 of 287 sites respectively.
The Wasm builds approved 6 of 7 and 208 of 289. Other sites retain
runtime checks.

The oracle asks the unmodified Rust view before and after motion,
extent removal and restoration, despawn and reuse. K receives the edits
independently of the expected answers. Six successful lookups matched
by bits and three misses left the previous box intact. The arena and
view checks refused all 13 and 14 seeded changes respectively.
Rust still supplies the authoritative world events. The trace does
not exercise rollback, a general Reader or the full physics simulation.

## Round 3 on compiler update 7

The packed graph's first limit was a row, membership or edge word
offset, depending on the input. Status 5 now transfers live envelopes
and ordered adjacency into separate loans. K splits the public ID into
page and slot and emits a bounded hit list per page, in order. The
fallback trades the packed directory's lookup speed for a scan over
allocated page prefixes. A very sparse high slot can still require a
full page. A page covers at most 65,536 rows.

The normal test forces a migration on a small resize and compares all
of the graph trace with the original Rust. For an additional comparison,
`bash oracle/page_stress.sh` sets the packed edge high-water mark to
u32::MAX minus three in a scratch owner. The next overlapping insertion
requests migration through the ordinary status-5 path. The test allocates
no inaccessible tail and checks that only the selected owner migrated.
Across 2,000 deterministic updates and removals, the packed and paged
owners agreed on 262,000 ordered neighbor lists and 2,000 queries.
This comparison is between two K representations. It is separate from
the Rust oracle and does not claim a full-scale memory measurement.

The live projected-row adapter supplies the pose, optional matrix, half
extents, offset, layer presence and handle to K. Native validation now
selects the extent or placement error before the host formats its typed
diagnostic. The ECS still supplies marks and typed borrows. A release
layout assertion fails in the original and the integrated builds at
different fields. The ordinary debug spatial suite and steering suite
remain the integration comparison.

The placement microbenchmark produced checksum 1083172401384368 for
100,000 offset boxes in each alternating run. K took 3.440, 2.380 and
2.359 ms. Rust took 4.744, 1.408 and 1.412 ms. Combined peak RSS was
1,966,080 bytes. The median K placement was slower. These shared-host
timings do not measure paged scans or a running ECS.

## Compiler update 5 and closed audit

The original numeric entity bound disappeared when the overlap graph
switched to a sparse slot table. The two-entity churn measurement held
848 bytes through the measured 10,000 cycles. Stock Rust held 2,240.
After 16 warm-up iterations neither made another Rust allocation on
that thread and neither retained bytes after drop. The extra 24 bytes
over the previous adapter pay for the key and two links in each slot.
Actual loan lengths retain the u32 ABI limit.

The warm selection driver allocates all 64,000 boxes before any request.
The regular lattice lets it recover a cell's run directly. The grouped
pass sorts home keys and advances each ring once across open fronts.
For sixteen entries per cell at the large size, the same 3,106 exact
computations required 1,800 cell reads individually and 396 in a batch.
Forcing every offer to take the exact path raised the first count to
8,768, above the bound of 6,800. Disabling the injected fault failed the
three-arm test. The baseline answers come from a debug capture after
the upstream brute scan checked each request.

The seed 3 sample used all 34 implementation inputs. Of 96 edits, the
initial join refused 57, including four invalid loop operators. Another
36 failed focused checks. These include two failures under injected
storage refusals. The three equivalences in shape and roots are in the
ledger. The earlier seed totals below belong to their own runs.

Three alternating rounds for 100,000 offset boxes on Darwin arm64 took
2.424–3.996 ms in K and 1.442–4.780 ms in Rust. Both checksums were
1083172401384368 in each round. Peak combined RSS was 1,966,080 bytes.
This is a shared-host microbenchmark of the placement function.

## Compiler update 4 and the second review

On Darwin arm64 the queue of spatial jobs and the nearest home groups
now share the same K predicate for equality. The live index still owns
the debug counter storage. The [audit response](AUDIT-RESPONSE.md)
records the distinction between passing a Cargo test and demonstrating
that the test calls K. The package totals include doctests under their
own package. The separate graph, meter, exact-distance and script drivers
remain outside that count.

The arena build now succeeds on Wasm. Node also ran a captured request
batch against the growing K index. The isolated 200 × 64,000 exact offers
passed with 200,000,000 Pilot fuel. The full selection bound still needs
persistent index counters and a warm workload. The packed probes for
two shared requests, two writes in a tick, pre-projection faults and free
generations still return 12, 13, 1 and 2 respectively. Earlier compiler
and timing results below refer to their original runs.


### Storage probe

After the full check, `bash oracle/churn.sh` builds a private copy of the
upstream spatial test tree with a thread-local counting allocator. Both
runs enable debug assertions. Two live entities alternate between contact,
separation and erasure. Every iteration checks both neighbor lists. After
16 warm-up cycles the next 10,000 cycles made zero Rust allocation calls
in either run. The graph held 2,240 requested bytes in stock Rust and
824 in the adapter. Dropping it returned both measurements to their
pre-construction values. This measures Rust allocator layouts on the test
thread. It excludes allocator metadata, other threads and unrelated native
allocations. The K graph entry points themselves operate on caller slices.

### Seed 3

The 34 inputs to kmutate include the active declarations selected from
the base and data snapshots. The sample produced 96 edits. The initial
runs rejected 74. Seventeen more failed the new boundary cases. Two
failure branches required a scratch build with the storage refusal
injected at the callee or credit boundary. Both failed their named
runtime checks. The other three edits skip an exact root shortcut or
two pure private checks. [The ledger](mutation-survivors.tsv) explains
why each gives the same answer. The final result is 93 rejected changes
and three equivalent changes.

The sample uses complete captures for the selected groups and three
edits per executable source at most. It overlaps the permanent mutants.
The sweep is reproducible with `MUTATION_SEED=3 python3 oracle/sweep.py`
after the full check. With the added tests present, some changes now fail
during the initial pass.

### Compiler update 4 timing

The offset-box driver alternated implementations across three rounds of
100,000 placements. The rows give the workload, round, implementation,
elapsed nanoseconds and checksum. Peak RSS covers the combined process.
The shared machine showed substantial variation on the first round.

```text
offset-box,0,Rust,4282459,1083172401384368
offset-box,0,K,4283125,1083172401384368
offset-box,1,K,2427625,1083172401384368
offset-box,1,Rust,1443833,1083172401384368
offset-box,2,Rust,1447167,1083172401384368
offset-box,2,K,2421708,1083172401384368
1966080  maximum resident set size bytes
```

## Ownership and scope

A batch is a complete native K owner. The caller lends rows, commands
and output. There is no Rust callback during traversal. Generation-aware
lookup uses a compact directory so an isolated high u32 handle does not
allocate a huge gap. Insertions create chained memberships. Removing a
row rewires the affected cell links and recycles the link indices.
Refitting an envelope removes its incident edges and derives new neighbors
from the grid. Moving inside the retained envelope leaves the graph alone.

The local core projection in components.lsrk and world.lsrk covers handles,
poses, shear matrices, extents, optional offsets and layers. The caller
must supply changes. Only the actual engine knows its revision stream,
registration, store identity, save schema and rollback semantics.
The merged core World has roll methods and a specialization for empty
bundles and Transform. Its registry resolves slots. This still leaves
the typed spatial columns, propagation, EngineKey and Sim lifecycle
outside this implementation.
vendor/data holds the unchanged text and SipHash modules from game/data.
The snapshot file names the source tree by its Git object ID. The
simulation supplies world rolls, propagation and the final world hash.
The portable digest entry point receives the recorded word stream. Independently,
the script replay checks every hunter and survey result including order
and floating-point bits in K.

The index uses a chained hash and a dense table under the original
volume rule. It rebuilds the window after structural changes. Vacated
cells remain allocated until batch exit. It sorts bounded selections and
uses an occupied-cell fallback for unbounded queries. The reference
shares frontiers, traverses rays in stretches and skips whole runs of
excluded masks. The different traversal can do more work. The aggregate
work counters do not demonstrate its work laws. A successful native
answer replay of a large lattice does not certify allocation counts,
amortized bounds, save bytes or the engine's seeded misuse behavior.

## Evidence

The first 106 worlds matched all 11440 requests. Widening to the caller's
200-query candidate world produced 115/116 passes. Pilot reported
`Trap(FuelExhausted)` with both compiled arms returning zero. Four
50-query shards reuse the same immutable world. The completed sweep
covers 16583 requests across 146 snapshots plus an incremental graph
trace. The script adds 4560 requests with 1872 edits across 60 ticks.
The answer digest matches 0xb69420f927aa4289. Further captures cover
2005 exact placements, offset changes, dense and sparse changes, same-tick
writes, component removal, generation reuse and 17 rejected inputs.
The refusal oracle checks the original Rust diagnostic messages. K
compares refusal and progress and distinguishes extent and box errors.

The portable checks retain all 200000 integer-root inputs with their
original state, exponent and absolute index, 6000 corner placements and
two wide scan laws. The root loop needed 200 fuel budgets. Wasm could
not link a saturating multiply through __multi3. Splitting the product
into 32-bit halves works. Dynamic arenas still fail on Wasm. Update 1's
integer record imports cannot transport these nested floating point
values or record-valued calls. The generated Rust Arena parameter is a
pointer to u64 where C needs the full descriptor. See BLOCKERS.md.
K owns one batch and the adapter passes only ordinary value records
and slices. A typed heterogeneous reader and persistent owner binding
are the next integration dependencies.

The original debug geometry integration passed 123 spatial and 65 steer
checks, with the two upstream steering measurements ignored. Native
geometry matched 300000 placements and 100000 numeric and grid inputs.
The tied exit sign mask was 0xee with zero sign differences. The
unmodified release reference failed its own layout assertion.

```
thread 'index::release_index_has_no_work_counter_storage' panicked at spatial/src/index.rs:550:5:
assertion `left == right` failed
  left: 624
 right: 672
```

## One timing smoke run

offset-box computed 100000 placements in each arm. Raw nanoseconds in
order were Rust 1355583, K 2262375, K 2278542, Rust 1359500, Rust 1362792,
K 2278292. Every checksum was 1083172401384368. K was slower in all
three pairs. Maximum RSS was 1949696 bytes and peak footprint was
1262000 bytes for the combined process. This measures the placement call
through the generated ABI. It says nothing about the cost of a complete
world. The full benchmark campaigns in the Rust examples were not run.

## Storage, scaling and proof limits

A separate packed directory owns a list of active masks and reusable
buffers. It charges 32 bytes per relocated member and per relocated
directory record on this target. A scalar native replay checks the
original sequence. Grouped replay preserves every item, ordinal, moved
identity, comparison count, occupancy change, growth cost and resulting
layer union. A change in any of these fields ends the group. It never
groups across a capacity increase. The original tests produced 128000
normal operations, 507 from the seeded linear allocator and six changes
in the occupancy test. The linear allocator crosses the original bound
on exactly the same edit.

Two full-size jobs were stopped after sustained interpreter copying.
The scalar membership test was still in Pilot after 4m45s of CPU.
The first nearest request from the 64000-row lattice was still running
after 8m04s of CPU. Both had empty diagnostic logs. The grouped member
path finished in seconds. A large grid cannot be split into independent
small grids without changing the operation. The native-only large
capture compared 15424 requests from 34 snapshots and the oversized
fallback test added 10420 requests from four snapshots. Only answer
equality is established. The test's work-sharing assertion applies to
the Rust oracle.

The initial native build had 314 approved and 151 residual sites. The
initial portable geometry build had 411 approved and 5 residual, the digest
78 approved and 15 residual, and the example helpers 65 approved and
38 residual. The checks retain runtime guards for residual sites.
The updated workaround list confirms the edit Arena binding problem.
No exported function takes an arena. The root and candidate sharding
keeps the original case counts.

A fourth membership trace interleaved 19 masks over four rounds and
matched 152 edits. The directory, item buffer and spare capacity charges
match the observed Rust allocation counts. Three mutations of the
occupancy, linear growth and spare policies failed. Lean approved
51 of 148 sites for these helpers and retained 97 runtime checks.

The nearest and ray extreme cases added 17 calls including three panics
for outputs beyond f32. Each refusal preserved the output credit,
published no words and returned code 8. The diagnostic strings remain
in the Rust caller. Suppressing code 8 failed the captured nearest and
ray cases. An earlier harness build reported the following.

```
K: invalid lowered Beam [LSR0002] expected binding name; found `out`
```

Renaming that local to sink passed all 17 checks. The aggregate checks
are 150 world and graph tests, 226 portable tests, 60 script ticks, one
digest, 40 additional tests, 17 narrowing calls, two example tests and
four membership traces. The mutation controls repeat a subset.

## Persistent overlap grid

Each node carries an offset, length and capacity. A capacity check
precedes deletion of any old edge. Reusing segments and asking the
caller to resize on demand makes the graph persist across calls without
exporting an Arena. Queries scan the live rows in index order. This
costs more on sparse grids and can retain abandoned segments until
drop. The caller supplies zeroed backing and invokes the visitor.

The separate-call trace matched the batch oracle and the public Rust
adapter reproduced the complete captured file. The two graph tests
also exercised short loans, invalid bounds, overflow, generation changes,
cloning and removal. The removal and exact-credit mutations both failed.
The full spatial and steer suites passed. A supplementary physics-2d
run failed in earlier_rows.rs:48. Stock Rust failed the same case with
the same first difference. The rest of this optional suite is reported
in the lane report. Set CHECK_PHYSICS=1 to include it.

```
raw_worlds_continue_as_the_earlier_tree_stepped_them
left:  resting reserved [0, 1] Invalid("reserved_body_flags") ...
right: resting reserved [0, 1] 857c737db5c9ef56 ...
```

## Member protocol

The reader requires a real borrow of each run. The caller retains its
Vec backing. K requests masks by position, chooses insertion offsets,
spare reuse and capacities, plans all movement callbacks and computes
the accounting record. A K heap permutation orders the diagnostic
listing. The standalone packed version retains all storage inside K.
The unchanged private tests and public suites passed through the live
adapter. The reference has direct access to capacity in these tests.

A reversal of the directory comparison survived the first four controls
(`4/4 passed`). Searching and inserting in consistently reversed order
preserved layer unions. The new private invariant checks both insertion
positions beside one existing mask. It rejects the reversal with
`FAIL test_space_member_callbacks: pilot=Ok(10)`. Suppressing the shift
source increment fails at step 1. The protocol now passes five tests and
rejects five membership mutations.

## Live cell directory

The persistent path uses two u64 words per sparse slot and one per
dense slot. It reuses addresses of retired cells. The caller supplies
the key and a possible free place. K chooses placement, closes probe
gaps, computes the dense bounds with hysteresis, masks slots and
advances a row cursor. A separate oracle built with the source cells
and members modules recorded 80 additions and removals across growth
thresholds, reuse, tile order, dense layout and a final sorted walk.
Changing the growth test by one slot failed at step 108 in the trace.
The unmodified debug spatial and steering suites passed. The registry
of Rust Members remains borrowed through the adapter. The maximum
size of one flattened buffer is u32 words.

## Updated audit and integration

The second compiler update is 378c10b84def2dd2baa2c8a5c6f9fd7d15c7f5fe.
Rust reports 1.100.1. Neither crate appeared in the shared silent-findings
list. A local check still rejects unresolved calls and duplicate names in
the actual joined sources. It also checks for the previously unsafe needle,
arena and slice patterns. The benchmark point arithmetic now binds the
binary32 scalar before multiplication. Inputs at 999, 63999 and both ends
of a small lattice supplement the first 512. Portable builds set an 8 MiB
stack. Both standalone libraries built with no path to the Rust reference
and with the system archiver.

The current native library has 889 approved sites and 617 residual sites.
The portable geometry module now has 411 of 417 approved, the Wasm digest
85 of 102, the example helpers 118 of 217 and the member trace 112 of
248. Residual sites retain runtime checks. The record import restriction
still requires joining these fields and value-returning calls in one unit.

### Search and nearest selection

K advances inclusive ranges, skips the interior of a shell, orders jobs
by signed coordinates and unsigned request index, dispatches each
lookup, and carries forward the previous ray stretch. The oracle extracts
the private Rust ring and walk code and records keys and spans in order.
All 96 shells and 48 ray walks agreed. Mutations to the inner radius,
speed and exact budget were detected.

The live front uses two u64 words per pick, a max heap of candidate
distances and a value record per request. The host lends backing slices.
Insufficient credit returns the unchanged logical state plus a grow
request. The private replay checked exact work, bounds, tie counts and
the widened binary32 cutoff after each of 768 offers across all 32
combinations of flags. The retries and four source mutations were also
checked. Factoring the insertion loop out of the finish operation
resolved this verifier diagnostic without changing the cut or sort.

```
Lean certify gate failed on spatial (580 residual site(s)): function 206 failed Lean cutpoint check
```

The live revision plan chooses clean, rebuild, marked or changed-only.
The engine provides its actual revision equality and typed marks. K
sorts and deduplicates those marks and selects the row edit. In-place
heapsort also replaces the caller's result grouping and per-group sorts.
It can cost more comparisons on wide batches. Filter, update and order
mutations each failed the new replay. The separate packed API remains a
different implementation. Its counts on the same requests may differ.

### Fixtures and tests

The timing fixture is embedded as K bytes. Integer significand scaling
and round-to-even formatting matched 72 complete lines, including the
header, unknown UTF-8 cells, specials, negative zero and exact halfway
values. Every line was retried after a one-byte shortage. The ratio
checks still use 183 observations. The independent integer distance
oracle now uses twenty 32-bit words. Multiplication needs only a 64-bit
accumulator. The native adapter reran the nine original extreme cases
after the stock suite, with the integer reference operations in K.

The swarm uses the math snapshot named in vendor/math/SNAPSHOT for
sine and cosine. The engine supplies addressed rolls and implements the
Game callbacks, Sim and propagation. K computes spawn values, movement,
parent and replacement choices, survey requests, answer hashes and the
terminal line. The two runs captured 830 spawns, 1200 hunter updates
and 2400 moves. Both host-bound K runs reproduced the original digests,
0xb69420f927aa4289 normally and 0x6ee0e6856dc113b2 under AxisBox.
The native example reproduced stdout byte for byte. Wasm still needs
the stream and cannot run the whole simulation by itself.

The layer and batch harness reads the actual engine mark stream after
the removal and two edits to a surviving row. It records the ordered
operands of the original answer and lookup-count comparisons, including
the debug failures. The edge harness also records fallback use. The
empty-bound seed raises the original panic before the comparison, so
a private K check inspects the refused status. In the additional driver,
13 debug cases repeat with generated K comparison bindings. They use
the original spatial engine and are separate from the primary run
through the K spatial adapter. No synthesized failure counts substitute
for the reference test outcomes.

The earlier parse errors for reserved local names also occurred while
adding the new routines. The source audit caught a duplicate ordinal
helper, so both users now call the original. A first script used an empty
array under Bash 3 nounset and stopped with `flags[@]: unbound variable`.
The common overflow-check flag now initializes the array in both modes.

## Independent mutation sample and root comparison

The audit used kmutate with seed 1 and up to three faults on each of
29 top-level modules including the root test driver. The declaration
file has no applicable changes. The initial sample selected 84 changes.
The 25 that passed the selected captured traces all failed after the
private boundary checks were added. This is a sample. It excludes the
unchanged dependency snapshots. The normal gate now checks the new
17 cases and repeats the root scheduling mutation explicitly. The
kmutate figures overlap the deliberate mutations and are reported
separately. The first pass used focused cases. The supplied rerun
script runs the boundary suite first and retains the full sample
of captured queries for modules without a dedicated trace.

The first launch without the clang shim failed its unchanged-copy
control. No result from that launch counts. One mutated unlink omitted
the next member's back link. The long traversal stopped making progress
and I stopped its two compiled processes. A new two-member test inspects
the surviving link, head and occupancy before another traversal. On a
fresh sweep all three edits to members.lsrk were refused, including that
one. Other direct checks include dense layout and tie order, generation
mismatch, mask changes that preserve a cell span, truncated lengths on
only one side, equality at the upper squared neighbour, and a zero-radius
ball that must round outward.

The private edge schedule now compares all five expected bit patterns.
The first formula for the powers of two caused the following diagnostic.

```
error: wasm32 Lean certify gate failed (411/418 sites Lean-certified)
```

Writing the five binary64 reference words directly fixed the gate.
All 226 portable tests passed again on Wasm and on the three native
arms. The extra calibration compares the corrected K root with libm
0.2.16 for 200000 positive normal inputs and their 200000 rescaled
significands. Rust's platform sqrt on Darwin arm64 differed from libm
on zero inputs, with maximum distance zero ULP. The estimate uses the
same f64_sqrt intrinsic as the shared libm implementation for these
positive finite inputs. The integer correction determines the result.

## Clean archive audit

The complete check on a clean archive passed 665 three-arm cases,
52 deliberate runtime mutations, 227 Wasm checks and 201 integration
tests. Steering ignored two measurement cases. The 13 comparison
repeats are recorded separately. The native library also built with
RUST_TREE unset. The SHA-256 manifests of the archived crate matched
before and after the runs. Cargo reported artifact locations in JSON.
The linker workaround is Darwin-only. The available host was Darwin
arm64, so Linux x86-64 has no local result.

The expanded boundary suite passed 22 cases on another clean archive,
bringing the three-arm total to 668. This adds three tests beyond the
full run. They exercise quotient rounding and carry in the turn helper,
UTF-8 validation and exact copy capacity, and a partial digest word
followed by a string. The earlier two new cases exercise invalid query
precedence, malformed frame lengths and the first unpublishable answer.
The root schedule fault still failed after the extension. The main and
updated archives have identical K implementations.

The capture harness now checks widths before conversion. An initial
bracket error in capture.rs caused an unexpected closing delimiter at
line 35. After correction, the main, extra, large, fallback, table,
round, meter and layer comparison inputs matched the clean run byte
for byte. Removing two obsolete patch sections also left the resulting
adapter sources byte-identical. Geometry results distinguish signed
zeros and compare NaNs by class.

The final kmutate sample used seed 1 with a maximum of three mutations
per file on all 29 local modules and four dependency files. The two
type-only files offered no mutations. All 93 seeded faults were refused,
with zero timeouts. Eight initial survivors in the dependency snapshots
were refused after the new turn, text and digest cases. No snapshot
implementation changed. This sample is separate from the 52 deliberate
runtime mutations and does not exhaust all possible edits.

## Independent review and compiler update 3

The reviewer saw exit +0 in the Rust slab calculation and −0 in the K
adapter on Linux x86-64. The new regression first produced the following
diagnostic with the old target selection.

```
FAIL test_space_slab_signed_zero: pilot=Ok(1) arm1=`test_space_slab_signed_zero 0 1` arm2=`test_space_slab_signed_zero 0 1`
```

The target selection now covers x86-64 as well as Wasm. Arm64 keeps the
negative sign. The Darwin comparison observed tie mask 0xee and zero
sign differences. The integrated run matched 300,000 placements and
100,000 geometry and grid inputs. The supplemental test compares each
policy on the audit example without changing the host. Linux still
needs independent confirmation.

The original persistent graph discarded the supplied grid parameters
and retained abandoned adjacency segments. The implementation now
hashes fine memberships, chains oversized rows, filters hash collisions
and orders hits in K. Rehashing occurs when the directory grows.
Refitting an existing leaf unlinks its old memberships, and growing
an edge list returns its old segment for reuse. A preflight simulates
each grant in the same order as publication. The neighbor trace still
matches the pinned Rust capture byte for byte.

The first version appended a coarse pass to a u32 range of fine cells.
For a request covering 65,535 by 65,537 cells this raised
`integer overflow: 4294967296 outside Scalar(U32) [0, 4294967295]`.
Scanning when a query has more cells than the directory plus the
entire row table fixes the bound. The graph suite checks the high-water
mark, reuse, remote misses, coarse rows, duplicate suppression, short
loans, generation replacement and this largest span.

The script uses the same math code as music and the current data tree.
The shared helper definitions selected by `oracle/base.py` come from
the committed K snapshots. The seed 2 sweep included all 33 first-party,
math and data implementation or type files, with three attempts where
possible. Two contain only declarations. The first 93 edits left 18
survivors. Sixteen were rejected on targeted replay after adding tests.
Two are equivalent, as explained in `mutation-survivors.tsv`. A separate
three edits to the active shared definitions were all rejected.

One membership mutation made a traversal loop. I stopped the two
executables of that mutant and excluded that interruption as evidence.
The direct test for removing a non-head link now catches it on all three
arms. Another test proves that coarse links do not count as occupied
fine cells. I repeated all nine sampled edits in the changed persistent
graph, nearest and query files and all three in the selected base sources.
All twelve failed without a timeout. Some exploratory launches with
pre-update replay files stopped at `Run check.sh again with this source`.
Only the rebuilt, matching joins count. A draft regression also used
the reserved binding name `out`. It was renamed before running the suite.

The current Rust ABI generator labels the arena probe C-only. This
supersedes the old mismatched pointer declaration. The borrowed-field
restriction, missing freestanding Arena, open generic reader and full
selection fuel limit reproduced. Live engine dependencies remain in
the partial rows. See [the response](AUDIT-RESPONSE.md) for check details
and [the evidence](evidence.json) for the measured counts.

## Shared records and live calls on compiler update 7

The reference run used the merged tree at e8e8008207 and compiler
3214567e49a7c269f30b969994aa3e2fde1541a2. It gained two Lean approvals
on both targets before any code change. All the old test commands name
one file each. Each one runs a generated entry with actual tests.
The additional contact test uses a real import and validates the version
2 report, including the path, completion and status of every test.
The whole module join repeats those tests. Evidence counts them once.

### Changes by source file

* query.rs now uses a generated SpaceContact row in its reusable hit
  buffer. K orders the row loan in place with a heap and a total ordering
  on raw distance bits, breaking ties by entity index. The first-hit
  operation clips a box and reduces the hit in one call. It deliberately
  uses numeric distance equality to reproduce Rust's handling of opposite
  signs of zero. The next stretch is skipped only past the winner. Both
  packed and live requests use the same point, normal and narrowing code.
  Axis-aligned negative normals carry negative zero on the other axes.
  Rust still iterates shared rounds, supplies borrowed member runs and
  appends to caller-owned result lists.
* index.rs replaces three Rust KeyMaps with three sorted loans of
  SpaceBin. K searches, inserts, increments, decrements, removes, compares
  and reads the occupied extremes. It requests a new slot before moving
  any row on exhaustion. A shifted member now writes its reverse position
  through K. The ordinal is computed in u64 and checked against the live
  loan before narrowing. The engine still supplies typed marks, entries
  and per-cell storage. A separate native comparison replayed the pinned
  Axis, occupy and bounds routines for 100,000 generated transitions.
  All 300,000 per-axis comparisons and all bounds matched.
* lib.rs delegates tick gating, fault bit insertion, checkpoint selection,
  restore precedence, invalidation and save actions to K. The test
  driver keeps the engine key, type registration, downcasts, checkpoint
  objects and World access. See NOTES.md for the precise core dependency.
* tests/spatial/candidates.rs now replays all four cases. The original
  test supplies pre-projection components for 270 indexed entities. K computes
  shape distances from those rows and repeats all 200 candidate and full
  scans. The debug crate reproduces the release trace on the two normal
  cases. K also reaches the same first mismatch as each injected Rust
  fault. Repeating a faulted trace without the fault fails as expected.

The generated impact comparison exercised 100,000 combinations including
both infinities, NaN, signed zeros and subnormals in each floating input.
Computed NaNs compare by class. Contact order preserves the input bits.
A single-binding default for each of contact order, first offer, impact,
axis edit and capability selection failed the unmodified brute-scan test.
The supplementary release layout assertion still fails. Stock Rust sees
624 bytes after subtracting its axes against 672 expected. The new
adapter first encounters the 24-byte backing vector against 112 expected
for the former map. The debug suite exercises index behavior. No size
assertion was removed or overridden.

### Mutation results

Run `MUTATION_SEED=3 python3 oracle/sweep.py contacts axis capability query oracle/caller`
after the full check. The sample on those five files has 15 edits.
Thirteen were rejected by behavior, including one distance overflow edit
that initially survived the small sample. A hit point that stays finite
when its distance overflows distinguishes that edit. A second witness
isolates overflow of the point. One extra equals sign broke an exclusive
range at parse time. The remaining edit has the same result on all
reachable keys, as explained in mutation-survivors.tsv. No sample timed
out. The previous seed 3 results for unchanged implementations stay at
91ed8193ec878057442a32463ff2c33e4a7b57be.

The paired offset-box smoke run on a loaded Darwin arm64 host produced
the following raw nanosecond samples and checksum. Peak RSS for the
combined process was 1,966,080 bytes. These timings include scheduling
noise. The separate churn run used 848 retained bytes in the adapter
and 2,240 in stock Rust, with zero warm allocations across 10,000 cycles
and no remaining bytes after release on the measured thread.

```
offset-box,0,Rust,1444583,1083172401384368
offset-box,0,K,7071458,1083172401384368
offset-box,1,K,17039959,1083172401384368
offset-box,1,Rust,1502333,1083172401384368
offset-box,2,Rust,1499709,1083172401384368
offset-box,2,K,2493125,1083172401384368
```
