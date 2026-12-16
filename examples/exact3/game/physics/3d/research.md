# Rotation in the 3D solver

## Ownership

K implements the five public spatial math functions, axis classification,
constrained normal spin, speed bound, midpoint solve, fallback and finish.
The body owner keeps the returned spin and the optional wide momentum.
It can drop the momentum when an impulse invalidates it. These operations
use values only. Refusal of an invalid rotation publishes no quaternion.
No temporary collection, heap owner or host math service is involved.

The adapter maps a quaternion refusal to `Invalid("quaternion")` and
projects fields. It keeps no alternative solver. The wide components
stay in binary64 across a turn. The private native boundary uses the
discriminant of P3Axes because a nested enum in a generated mirror gives
`[LSR0105] nested outcome has no checked foreign mirror`. K does the
classification. A span and a result import successfully from a separate
declaration module. The nested float records still need the join in
[oracle/join.py](oracle/join.py). Defining the convergence predicate
before its caller removed the one forward-call residual in Lean.

The vendor tree at aa1a78cb3 contains 274 unchanged K files from math,
data, core, collide, spatial, physics/core and physics/sources, plus the
math license. Only the math and physics/core dependencies reached by
rotation and mesh are linked. Neither needs a provider stand-in. The
physics-sources snapshot includes terrain, selection, slots, transactions,
windows and types. Joining the full step still needs the terrain group.

## Differential evidence

The thin slice started with 122 friction pairs. Six original calls,
52 boundary inputs and 64 seeded inputs exercised coupled and singular
systems. Division of each numerator avoids overflow in the reciprocal
of a tiny determinant. Equal diagonals choose x. A zero result is
canonicalized. The matrix tests also need the positive zero that starts
a dot product and the equality branch before averaging two equal
least-subnormal entries.

The six Rust spatial tests plus two harness tests now yield 357 vectors,
including six checks of directly used physics-core functions. The private
oracle compiles the original tumble.rs against its five borrowed fields
and links the original quaternion function. Its 246 vectors include
held and stale momentum, a locked axis, diagonal and oblique inverse
tensors, and large turns. The body with diagonal inverse (2, 3, 5)
and spin (2, 3, 7) distinguishes accepting at the fifth iteration
from taking a sixth. Steps of 0.68 and 0.70 straddle the cutoff.
A sphere with spin (2³⁰, 1, −2³⁰) loses the middle addend in binary32.
A wider general tensor projection gives a different normal spin.

The recorder collected 31 more turns from the eight original tests in
tests/tumble.rs, including architecture/free.rs. It wraps the two callers
in a scratch build and leaves the original functions and tests intact.
Each sample also probes a projection onto X. The three arms check sampled ticks from each test. The native integration
run covers the complete scenarios. A separate internal test checks
last-on-tie selection, equality at the Newton cutoff and stale payload
bytes in an absent option. Such bytes cannot be supplied by Rust None.

The 634 vectors cover exact result bits, including signed zeros. NaNs are
compared by class. The explicit mutations exercise comparisons, equations,
convergence, lock tolerance, projection precision and momentum ownership.
The forwarding probe compares 628 inputs through the actual adapter.
Returning early from any of its 11 K entry points causes a mismatch.

## Checks that exposed gaps

In the initial 40-fault tumble sample, four edits survived. In the first
full sweep, ten survived out of 115. Inputs for the yz plane, private
state tests and the two step sizes above reduced this to two. The sphere
cancellation then refused the missing fast path at vector 603. The
remaining zero guard returns the same result after an otherwise invalid
division. See [mutation-survivors.tsv](mutation-survivors.tsv) for this
and the two zero-diagonal edits. An unchanged base must pass before
kmutate can run. A timeout or an unexplained survivor fails the check.

The last sweep refused 23 of 25 friction edits, 22 of 22 spatial edits
and 114 of 115 tumble edits. No edit timed out. When the final sphere
case was added the friction sweep already had its copy of 633 vectors.
That change affects only rotation. Both subsequent sweeps used 634.
There were no unexplained survivors.

The first Wasm build failed when clang requested wasm-ld-21. The check
now links the pinned Rust toolchain's rust-lld in scratch when needed.
Rustdoc originally lacked the external bridge paths. Setting its flags
to the same values as rustc fixed both documentation targets. Rustc
also needs the Cargo package name for the capture library. One run
during vector expansion stopped at `assert rows==recorded.read_text().splitlines()`
because the committed inputs changed during the run. The check requires
a fresh harvest to match. No fixture is generated during validation.

## Integration

The tests keep all unported bodies in Rust. The two rotation modules
alone use the native K object. Across the 3D crate, both runs gave 459
passed, 2 failed and 165 ignored. All 16 rotation cases passed. The
physics-hulls dependent gave 4 passed, 0 failed and 1 ignored on both.
The test names, targets, statuses and failure text match after removing
thread IDs. The [evidence](rotation/evidence.json) retains the failed assertions
and commands from a continuous rotation run on compiler 2f0700f0. This
run built the K object and binding before starting Cargo. It reproduced
the same two failures seen in the earlier separate runs.

| Failed stock and adapted comparison | Actual bytes | Fixture bytes | First differing offset |
|---|---:|---:|---:|
| the_earlier_builds_hull_save_continues_each_tick, shared/durable_save.rs:132 | 5318 | 5733 | 1788 |
| saved_worlds_continue_with_the_pinned_observations, observe.rs:553, generated-4 | 5143 | 5544 | 882 |

At both offsets the actual tag is COMPACT (2) and the fixture tag is PACKED (0). The pinned
`exact_game_core::compact_save` on each fixture yields exactly the
actual bytes. The tests require byte equality and still fail. No
reference, fixture or assertion was changed. No rung 3 is claimed.

## Baseline

The [nine paired samples](bench.json) each include 1,000,012 optimized
friction solves after warmup. Checksums agree. The medians were 8.71 ms
for Rust and 8.78 ms for K. Median process peak memory was 20,979,712
bytes each, including startup. Rust samples ranged from 4.94 to 24.47 ms
and K samples from 4.90 to 19.53 ms. The spread on the shared host is
much larger than the median difference. This is a local baseline only.

## Cross-file experiment

The frozen file has 40 records and five sums. Probing each declaration
by name in a second module makes five records available. A second probe
changes visibility in scratch one type at a time. All 35 remaining records
still fail the fixed-width integer rule and none of the sums import.
The [raw diagnostics](imports.json) distinguish the two cases.

The successful build extracts the five public declarations directly
from the frozen file. A separate relay module accepts and returns each
record. A third module checks every field. All five calls passed native
optimized, forced sanitizer, Pilot and Wasm. The two target verifications
approved all five sites. The release join is still needed for nested
bodies, geometry, solver tables, flags and noninteger arithmetic.

## Resynchronization after mesh

The complete two-group run was made on a scratch snapshot so later
convex edits could not change its inputs. Rotation returned 1 and mesh
returned 0. Both stock and adapted 3D retained the two pinned byte
failures. Root evidence lists the exact groups in each build. Paths in
nested Cargo transcripts are relative to CARGO_TARGET_DIR even when
P3_BUILD is several levels deeper.

The merge of f871cbfb9 brought 56 added or changed vendor files.
The vendored set now has 288 unchanged K files across seven providers.
The three production source digests (rotation, mesh and convex) were
unchanged after replacing the providers.

## Convex boundary review

The convex survey on the original 618 cases tried 371 edits in ten files.
There were no timeouts. After adding direct probes and checking each
surviving change again, 71 more edits had distinguishing inputs. The
other ten are in convex/mutation-survivors.tsv. Each line refers to the
original source location. Two comparisons now select the new intersection
parameter on equality. The Rust oracle returned the sign bit of the new
zero in both lower and upper clips. An input with an existing endpoint
of the opposite sign exposed the difference.

The pin's SAT edge score, axis order and squared-length cutoff, GJK
repeated-support predicate and fallback threshold occur inside larger
loops. The scratch observer reads those exact expressions from the pin.
K shares each predicate between the production loop and the observer.
This tests decisions even when the eventual contact is unchanged.
The fixed set now has 901 cases. The generated set had 172,815 valid
hulls, 159,027 short reads, 163,621 rejected counts and 504,537 topology
errors. The adapter also checks the Data trait on nonzero starting offsets.
A skip of shape, encode or decode changed 1, 8 or 166 rows respectively.

## Update 4

The convex replay at 9d7587d8 approved 944 sites and left 398 checked
on both targets. Before the new view functions, the same compiler approved
926 with the same 398 residual checks. The fixed corpus, native adapter,
generated streams and all 127 negative builds succeeded. The earlier
whole-crate run started under update 3 and stays separate. All check
entry points disable release LTO so bare rustc can link Cargo artifacts
on both supported hosts. The five public declarations stay frozen.

The joined five-group update 4 build approved 1,903 sites on each
target and retained 764 runtime checks, unchanged from the previous
five-group residual count. All five published records passed their
relay tests. The individual visibility experiment now also accepts
P3Sym when promoted in scratch. The nested geometry records and sums
still need the join. No change was made to the frozen shared types.

## Placed geometry

Projection and contact must agree on the frame convention. The
binary32 centre belongs to the body until attachment and placement.
The query frame converts each accepted body pose to binary64 before
applying the local axes. In the contact frame, the local plane for the
support bound has to undo both body and relative rotations.

The compiler accepted the complete topology table decoder with a
single reusable scratch range and a changing mutable tail. Each entry
seals directly into the unused tail and the decoder advances by the
provider's checked store length. A count is bounded by remaining bytes
before any size-dependent operation. The replay tests the published
table at exact capacity and refuses a loan one word too small. The
native stream corpus yielded 387,038 accepted, 237,244 short reads,
240,590 invalid counts and 135,128 invalid sealed items. The observer
also checks the complete wire shape. The generic game/data Cursor
still drives reordering of fields from older wire plans.

Two geometry mutations escaped the first cluster corpus. A capsule
whose projection reaches beyond the node bounds distinguishes a
sphere-expanded footprint from a point test. For a closest-feature
tie, put the two capsule endpoints one binary32 step apart in distance
from the left boundary of a square. Adding instead of subtracting the
radius rounds the two values to the same number. The frame now
distinguishes the witness at each end. A second triangle on that square
also exposes the difference between a canonical face and an internal
edge ordinal.

At compiler 9d7587d8 a further nine benchmark pairs of 1,000,012
friction solves each returned checksum 9023018492475661485. The median
time was 6,112,607 ns for Rust and 5,331,228 ns for K, with a median
peak of 21,045,248 bytes in each process. The same workload has moved
substantially between samples on the shared host. The baseline is local
to that operation and is insufficient to infer step throughput.

## Body assembly

The mass observer found a signed-zero difference in the initial native
projection. Writing inertia or centre components through a helper for
canonical world rows erased a negative zero. The mass adapter now
copies the components directly. For the motion projection, a target
that is equal after rigid pose validation is absent. A differing endpoint
may still have zero instantaneous angular rate. This is why the
endpoint-movement flag stays separate from the spin in the frame.

Two mistakes in the first body corpus survived targeted changes.
Replacing the component mask for diagonal locks with a normalized
cross product still worked for unit axes. A diagonal of two values
near 1e-30 makes the product disappear. The component mask still
keeps both axes. Conversely, in the matrix with diagonal (1,1,1)
and yz equal to one, the xy minor is nonsingular but the full matrix
is singular. The z coordinate is coupled to y. Solving just the xy
block would silently release that oblique lock. The new cases cover
all three permutations and a negative determinant.

The initial triangle shadow survey timed out after 600 seconds when a
mutant visited the node after the cluster end. The test now lends the
exact sealed node store. That change makes the read past its end fail
immediately. Additional near-corner fixtures and a rotated-frame search
target the other surviving branches. To find the rounding cases, compare
the original query with an extra projected segment axis and then with
the node screen removed. Start from an orthogonal frame rotated around
all three axes, and move a small box far along its normal. The stored
binary32 components, re-observed by Rust, capture the resulting error in
the projection even though the exact arithmetic tests are redundant.

## Broad phase

Tracking the cache by a boolean and a count is insufficient for a
suspended walk. A full output batch can leave unvisited children on
the stack. If the retained listing has already overflowed, all the
remaining hits still have to reach the caller, even though no more
pairs can be retained. The state now distinguishes replay of a
retained list, descent, completion, and refusal before any mutation.
The observer hashes parent and child links even on freed nodes and
includes the order of the free stack. A later insertion exposes the
difference between two free stacks containing the same nodes.

A dense tree reserves two node positions per entity index. The
movement log initially shared this backing. Separating it allows
small worlds which never request an overlap batch to reserve no
movement space. The cache limit stays independent of the temporary
output buffer. The original ignored test at 16,000 masked boxes passed
through the projection with a 1,024-pair transfer buffer.

## Projecting a transient source

For an ordinary mesh, incident rows and normals cover the entire
topology. A transient source has no normals for ghost triangles and
no lists for ghost vertices. Its lower and upper corners refer only
to the visible patch. A common store can serve both if the source
builder limits the tree to visible ordinals and repeats the final
incident offset for unused vertices. The observer compares padding
as well as live entries. The closest direction test tries the request,
then each circle projection followed by both signs of intersections
with earlier circles. Updating on a tie would change the selected
direction at a ridge.

The first capsule requests all had axes perpendicular to the plane
normal. Replacing the high interval endpoint with the low one could
therefore pass all 579 rows. Tilting the capsule toward its far end
distinguishes the two clipped gaps. This also provides examples where
the witness on the receiving plane differs from the projection of
either core endpoint. A separate observer seeds two keys at adjacent
generations and a known sweep. The same path must grow the selected
set only on the first pass, and only for a previously unseen key.

The first 363-row projection passed nine native bypass checks. The
669-row version used thirteen. Skipping the source constructor originally
caused the observer itself to panic on an expected successful fixture.
The observer now records the refusal as a different row, preserving the
remaining observations in the same run.

## Continuous collision search

The K trajectory samples a body from an absolute clock, including
a prescribed parent with an independent drift clock. Its clearance
table has 64 wrapping nonzero versions and 128 paired stamps. The
oracle touches a body 65,535 times and reads the cache both before
and after a global invalidation. Turning replay supplies the two
endpoint poses only after K requests the matching time. A test-only
copy of the same function enables the Rust work counter. An initial
version comparing only requested times missed elimination of the
two rotating support frames. Counting support evaluations caught it.

Directional grants use the unchanged physics/core drift error and
straight advance. The standalone observer extracts the original
reserve and grant closures from src/ccd/search.rs. Zero elapsed time
exercises the reduced closing-speed retry at zero budget. A reset
to the stamp 1 is invisible since both 16-bit halves of a valid tag
are nonzero. The replacement fault 65537 is the initial live tag.
For a centred symmetric box, reversing the support direction on the
first body leaves the support value unchanged. Zeroing the direction
makes that mutation observable.

Search still depends on Ground borrowing the live Derived table,
the terrain source interface and the physics/core path callbacks
target_snap, prescribed_end and turning_cells. The native projection
keeps the outer event decisions and future-plane search in Rust.
No ownership is claimed for those decisions. The 304 files in
vendor are byte copies of the current providers.

## Drift

The replay generator takes the impact and scheduling expressions
from the original ccd.rs in the same order as the event loop. It
uses the existing PhysicsConfig, bodies, Flight and Support variants.
The fixture supplies two velocities sampled at the event time.
The original strike runs before the normal impulse is checked.
The result includes the updated support even on nonfinite refusal.
The K operation returns the impulse and the classification together.
The second operation resolves the friction disk in the two tangents.
K applies the impulse to each non-clamped endpoint with the original
sign. Separate checks cover the remaining budget, the first strictly
earlier event, the terminal clock and the next-up recheck floor.
The Rust adapter supplies live trajectory and terrain loans and still
stages changed paths and publishes the event. No end-to-end K drift
claim follows from those local comparisons.

An earlier development mutation sample against 236 body vectors
refused 34 of 40 validation edits, 34 of 40 motion edits and 31 of
34 bridge edits with no timeouts. Survivors included principal-minor
checks, stationary prescriptions, quaternion failure checks and
unused bridge states. The sample predates the 590-row replay. Its
survivors remain separate from the targeted production campaign.

## Solver schedules

The row index is the last of twelve unsigned comparison words. K
selects the dynamic endpoint's island, orders the contact flag before
the signed gravity bucket and flips the sign bit of the bucket for
unsigned comparison. Six words preserve both generation-bearing
endpoints and both subshape keys. Two more preserve the optional
joint identity. The fallback calls physics/core's stable merge with
all twelve words, giving the same total order as the original heap
sort. When the last row is a contact, the gathered keys are already
ordered. K can use the provider's counting pass on bucket alone, or
on bucket followed by island, if the portable byte charge fits.

The group builder calls pc_colour with the original row IDs in solve
order. A joint consumes one scalar slot immediately without closing
the open contact group. Contact packs and lone scalar rows are
numbered separately across batches. The observer checks row order,
group membership, indices, charge and the decision to set up batches.
The native adapter stages flattened rows and scratch arrays. Its
extra transport storage precludes a retained-allocation claim.
The original solver still runs the enclosing passes and the sleep
and held-support paths. The projection composes the scalar and
packed row adapters, renaming the packed copies of two Row methods
that would otherwise conflict.

## Publication

The receipt layout has three four-word impulse columns, followed by the
constraint width, point count, manifold count and both support counts.
Only the active prefix is finite-checked. A negative zero accepted on
input becomes a positive zero, while a stored negative zero still
distinguishes a hot write. The removal list uses physics/core's stable
merge on six-word keys. A duplicate is consumed before copying the next
distinct key down over earlier entries. The ordered scan needs a single
cursor over the live rows. The observer extracts these operations from
the pinned finalize function. The adapter retains the World, its map
readers, sorted insert hints, staging arrays and the ground callback.

## Step

The initial two scratch charges count pairs and gathered bodies. The
final two count scheduled sweeps and scalar rows. In both phases K calls
the provider twice, stopping at the first refusal, and returns the exact
required size on capacity failure. Epoch wrap clears old stamps and
slots, and changes the retry and reopen state even at equal capacity.
An active nonsensor endpoint transfers wakefulness once per newly
tested pair, in input order. Refreshed impulses are accumulated in the
old frame, finite-checked and canonicalised before projection into the
new basis and clipping by the friction disk. The observer takes the
decision expressions from attempt before adapting the scratch copy.
The control checks enumerate every combination of nine booleans.

The projection still receives borrowed slices allocated and resized by
the Rust buffers. The generic World dispatch, ground walk and transaction
are not supplied by the K join. Neither this projection nor the example
establishes a K-owned simulation. The example and architecture tests
need the registered tier, and each uncredited test stays at zero until
all of its cases run against the corresponding implementation.

## End of the group pass

The seven provider directories at the final merge supply 304 unchanged
K files. The joined module reaches the provider's scratch admission
and stable row merge directly. There are no edits to the shared schema,
external compiler, provider files or pinned tests.

The inventory checks each group's production closure against a digest
computed from the current join, and each fixture against the reported
input digest. Older full mutation reports are retained where a later
compiler verification covers the same group. The fourteen current
closures and their fixtures matched on 91ed8193. The sum of 9,053
three-arm tests counts test entry points, including grouped vector
tests. The million generated mesh inputs are separate.

The ignored publication test arms EveryResponse. Its sweep digest
differs at the first of three values, while both added-shape values
match. The result, including the assertion text with the thread ID
removed, agrees with the stock run. See commit/integration.json.
The two default save failures persist independently of this seed.
The release allocation control also shows why the extra debug failure
should be reported with its build profile. See solver/allocation.json.

## Shared body ownership on update 6

A numeric row preserves entity generation, the working axes tag and
binary64 momentum without exposing the frozen private sum or declaring
another provider's pose. The direct three-arm module test and wasm32
both accept a borrowed arena. The public functions edit an existing
row by checked slot or append a new id. Flattening the release library
exposes every public function to Wasm. Hide the arena operations only
at that boundary. The original sibling modules keep their visibility.

The initial kmutate pass refused 76 of 79 edits in shared/body.lsrk.
Calling with 32 columns, mode 3 and slot equal to length distinguished
all three widened preconditions. The typed export returns status 4 on
each unmodified call. Returning an out-of-bounds status after entering
the function also fails the test. The conversion pass initially refused
11 of 24 edits. Reading the shared row before translating back and
checking the translated flags against motion snapshots rejected eleven
more. Two equivalent changes are explained in bodies/mutation-survivors.tsv.

## Placed frames and the ordinary pair walk

The mesh store stays borrowed just long enough to read its cluster count.
The cursor holds only a width, next ordinal and exclusive end, so freeing
the loan cannot invalidate later iterator calls. Two maximum u32 counts
fit in a u64 product. Direct checks cover that final pair, zero columns,
a stopped cursor and all combinations of the plan flags. A named predicate
implements each plan and a stored tag selects it. The indexed fields
implementation still uses its external Index reader in mesh_windows.rs.

Of 74 automatic edits across geometry, part_walk and ordinary, 66 were
caught immediately. Reading the placed ordinal and probing non-mesh
placement with an empty store reject two further edits. The other six
are documented in shared/mutation-survivors.tsv and
terrain/mutation-survivors.tsv. No trial timed out.

## Provider refresh after the Geometry join

At 549c1a092f the seven providers supply 324 K files. The refresh changed
or added 47. The closure selects the physics-core PC_IEEE_ZERO declaration
with pc_contact_bias and keeps its upstream value. The batch guard and
level clearing come from the same provider. The new game/data GDReader
carries a u64 absolute offset. The mesh and geometry decoders start with
the provider's gd_reader, so neither exporter needs a duplicate layout.
These changes invalidate earlier source digests wherever the selected
reader, contact bias or batching code appears.

## Temporary storage for contacts

An Arena on update 6 accepts element reads and writes but has no
as_mut_slice method for borrowing its initialized prefix. The minimal
reproducer is recorded in the lane blockers. The release join
specializes the existing K contact functions for arena arguments,
replaces two prefix lengths explicitly and preserves the slice versions
for direct comparison. The adapter neither allocates nor grows the
three buffers in the owned entries. The side, travel and test controls
still cross the boundary. A future persistent tick owner can reuse
capacity within one call.

The first two mutation runs on the retry loop were interrupted. Replacing
the entire growth test with false also removed the call and a refusal
looped indefinitely. Those runs contribute no rejections. The revised
loop has at most 32 attempts. Eight records, successive doublings up to
2^28 and a final clamp fit in 27 growths. The shape that exposed the
problem is still in the replay. An arena growth can also replace the
Wasm memory buffer. The module check reloads the result view after the
call. This fixed a detached view that previously returned undefined.

The first geometry adapter fault run stopped when a substituted front
normal broke the selection of a folded fixture. The observer now takes
the cluster of the first saved input triangle from the topology.
Unchanged vectors and the full fault list passed after that correction.

## Contact capacity guard checks

Run `./check.sh contact-limits` to reproduce 84 Wasm calls on a
sealed unit triangle. Four entries test zero, the exact scratch limit
and both neighbors. Two more modes change just one frame kind. A
nonexistent ordinal on the second frame must return status 7 and the
unchanged positive-zero normal. An unconditional reversal would expose
negative zero. Fourteen of sixteen changes are detected. Widening the
ordinary or part limit is equivalent because the next call checks the
original bound again. Rejected calls leave the sentinel unchanged.

## Compiler update 7

The 3214567e merge supplied 355 provider files. The 42 changes are
in core, data and math. The shared core additions cover look values,
argument and resource bytes and staging. They do not yet supply the
typed World transaction, marks and registry operations in NEEDS.md.

Each test invocation in this crate names one file. The check requires
the v2 report for that path and rejects incomplete entries, an empty
case list, omitted cases and invalidations. Individual native executables
may take up to 3,600,000 milliseconds on the shared machine. Mutated
K still needs an actual failed case. Native builds of projected
adapters keep their own independent bypass challenges.

A Wasm function with local arenas can grow memory and detach a saved
JavaScript typed array. Reload both the input and return views from
the current memory buffer for every vector. This affects the observer
only and leaves the K ABI unchanged.

At upstream `03cc742837`, 393 dependency files match the seven
provider trees byte for byte. This includes the Owed codec and the
new schema and call records. The projection's selected dependencies
did not change in this merge. Three generated data files retain
the provider's trailing blank line.

The incidence harness initially used the reserved word `out` for
an output slice. After renaming it, the combined nested replay loops
failed the Lean cutpoint check. A separate replay function consumes
one edit and returns the next cursor. This preserved every check
and all 24 new streams passed. The shared record importer also
rejected a guard comparing shifted u64 keys. The private checked
constructor now enforces the same endpoint condition. The overlap
visitor checks pair capacity in a private function for the same
reason.

## Broad refresh and overlap work

A retained overlap is two physical indices. The first version wrote
the pair directly to two places. The current implementation invokes
the same K visitor for both retained and fresh pairs. A fresh batch
stays in a local arena until the backing extent is known. The
original bounded listing laws include a 16,000-leaf pile. They
passed under the current projection. The per-query node snapshot
still copies the full high-water node range before each batch. A
direct loan of typed nodes would remove that copy and avoid encoding
the directory and free stack at fixed offsets in one u32 slice.

Two counterexamples reduced boundary tests to small inputs.
A single proxy with key zero can name a body at physical index
0xfffffffe. The slot scan checks both keys. An empty child list
can also name that root, and tests the header condition before
the shared append helper gets a chance to reject the same key.
The automatic mutation log distinguishes genuine refusals,
timeouts and accepted variants. An interrupted variant never counts
as a refusal.

A callback replay needs a progress check as well as equality of
values. One edit advanced the cached cursor by two after every
emitted pair. When the last advance overshot the length there
were no more callbacks and the replay kept polling. Comparing
the cursor delta to the emitted count checks the contract before
the next call.

The provider order in GROUPS.tsv serves a different purpose from
the actual K closure. The inventory derives each digest using
the group's own oracle/providers, its join file, the linked shared
operations and the selected vendor functions. A provider edit
can invalidate three downstream checks without changing the
downstream groups. The lead replays those checks in scratch and
keeps the records in shared/verification. Group-local evidence
continues to take precedence when its digest matches.

The merge at aa4e82d684 added or changed 78 vendor files. There
are now 459 matching K files across seven dependencies. Core's
GsColumnPage, GsColumnValue, GsRowLoan and fetch functions describe
generic versioned storage. GcChangeBatch handles render notices.
I still need the engine's marks since a revision, typed Physics3D
component reads and the World hierarchy during refresh. Physics
core did not change in this merge. The existing projection closure
still matches all 14 reports on the update 7 compiler.

## Rereading a compound

K keeps separate cursors for the sorted initial roots and the
live descendants in depth-first order. The pending stack contains
physical indices. A single immutable World loan spans expansion,
so resolving an index uses the same revision throughout. Pruning
a nested rigid body prevents accidentally loading its children as
part of the outer compound. Roots and edited children overlap.
Deduplicating the names before walking any family is necessary
for the linear capacity law. Each source row is resolved once and
K remembers the position of the first failed pose. Five family
sizes have traces in which the input order reverses two different
pose failures.

## Reading only the nodes a query visits

The immutable word loan already lasts across descent and suspension.
Loading every node into an arena on each batch made a sparse query
linear in tree size before it had visited the root. A check of the
node count against twice the complete slot count suffices for the
loan. The cursor can then load a typed row as it reaches each node.
On the seven paired native measurements the median time for 512
queries fell from 18,609,056 to 397,708 ns. All runs visited 25,088
nodes and returned the same ordered results. Both median process
peaks were 20,135,936 bytes. These are two K versions on one host,
with a disjoint tree and one hit per query. They do not measure
broad refresh, allocation under sustained churn or the full step.

The initial predictor bypass in the expanded observer stopped with
an unwrapped nonfinite-scalar refusal. A fault can also omit a proxy
during setup. Each planned case now emits its own refusal row in
either situation. Neither change alters the stock successful results.

## Cold candidates and the source key

The high index is a lower bound in the retained list. A changed
high or upper index alone cannot invalidate that list. The cursor
must remember the low generation even though its entries carry
only indices. A refused low access cannot clear the prior source.
A removed high still has a successor from the retained list. The
observer exercises all of these during a single trace, comparing
work counts as well as pairs and dimensions. The adapter keeps a
Vec as backing storage between calls. The K page determines which
cells have been committed and when they are valid. The two core
primitives come from the vendored cold module. The local page
fills in the callback and storage behavior of ColdNeighbors.

## JointRead application

The vendored physics core supplies pc_pair_new and the capacity
comparison. The missing generic JointRead::apply is represented
locally by broad/joints.lsrk. K handles unread, full and marked
reads and orders incidence callbacks. An invalid pair wins over
a slot limit error on the same incoming row. An earlier capacity
error wins over an invalid pair later in the read. Known rows
are deliberately stored without the live validation pass. This
uses the shared sorted links and known modules. The World provider
still supplies the opaque Joint3D rows and the adapter stores
their values in Rust vectors while the directory uses ordinals.
The persistent provider maps remain open.

## Edited joint and transform names

Broad uses P3JointSample in marked.lsrk until the joint provider can
lend the full published row. The comparison checks each endpoint,
anchor and scalar in order and uses IEEE equality. A matching row
with a new generation still counts as edited. The K directory must
supply both endpoints from the previous sample before adding either
endpoint of its replacement. The same physical slot may appear
more than once in the input. Growing the list cannot change which
rows are examined for owed endpoints.

The dirty traversal in dirty.lsrk receives link and pose names
separately. It preserves the stack order of children. The ancestor
test still gets its live children and components from World. The
adapter retains the stack of intermediate ancestor visits. Rust
also owns the saved revision and the joint loans between refreshes.

## Retiring a proxy

The old proxy stops contributing to the counts before reading a
replacement. A failed read can leave that debit in place. The
collider key remains available while the replacement is examined.
K compares both physical slot and generation, including replacements
that reuse the same slot. The projected PagedMap still applies
the resulting delete and insert. The population uses 64-bit counts
so capacity checks can report a requirement of 4,294,967,296.

## Replacing Indexed::same

The current provider has the three concrete comparison procedures
in tier_inputs.lsrk. Broad now calls those procedures directly and
imports the row codes and scalar layouts from schema.lsrk. The
adapter preserves the distinct storage order for quiet_ticks and
flags, each reserved body byte and the six inverse inertia terms.
A body column on a part always counts as changed. Comparing the
transform requires the actual raw row, the placed pose and the new
row. The raw row can hold the opposite quaternion sign. The mask
and primitive shape fields use the provider's PcCollider projection.

The 138 direct comparisons use the original nine implementations
of Indexed::same. Another 32 marked World probes exercise the
revision, entity and generation checks in Derived::unchanged. The
adapter still retains inputs::Inputs and asks the World for the
row. It no longer runs the equality check in Rust. Input acquisition
and persistent storage remain a separate provider dependency.

## Selecting the query rows

A query can be stale even when the index remembers a revision.
In that case expansion must use the empty directory. A rebuilding
refresh still needs the retry set and its prior family information.
The provider digest is required only for a current query of an
accepted index. The K merge consumes the two main loans and, on
request, a shape or retry loan. The native layer still owns the
World iterators and lends the old and current rows.

## Borrowing saved roots

The local SavedView in broad/oracle/adapter/saved.rs retains the
three provider PagedMap snapshots. It uses the provider's iter and
changes methods and looks up changed keys in the current snapshot.
It supplies numeric rows to broad/saved.lsrk. K chooses the passes,
validates the rows using pc_check_saved_pair and stages all edits
before any incidence callback. The live World and its reference
counts remain in Rust pending the shared root loans in NEEDS.md.

## Native tree lifetime on Update 7

The portable storage routines take mutable typed arenas. An owner
keeps them between native requests. A clone uses 25 u64 words of
scratch space per call to transfer a complete slot including both
link halves and the original binary32 bits. A query carries three
u64 words for the current node, previous node and visit count. The
listing stack belongs to the session. These changes remove the
Rust vectors for nodes, moves and pairs from the projection.

In the initial layout a slot and a 17-pair block each used 136 bytes. A movement
uses four bytes. A one-row byte budget lets the replay exercise
allocation failure on the second insertion in each arena. It checks
that the first insertion was undone and that the full remaining
budget can still be used. Arena.len only accounts for initialized
storage. That observer omitted unused capacity. The later page layout
checks heap accounting against the actual native arenas. Earlier measurements of the borrowed
word-array projection describe that revision only.

The driver in broad/oracle/tree_bench.py accepts two native build
directories. With a resident library the driver goes through the
owner binding. The prior packed array driver still builds against
its original ABI. In broad/resident-bench.json the owner took 1.59
times the former median query time on the shared machine. Peak RSS
was unchanged at the resolution of the per-process measurement.
This comparison changes both representation and binding. The query
loop excludes initial construction and checks every returned id.

## Preparing root and attached shapes

K computes reach in the original frame, attaches a child with its
relative transform and places the result using the body pose. A
nonfinite radius takes precedence over a swept-domain error. The
physics-core check receives the largest coordinate, support and
linear or angular rate and returns the failing bound and exact
binary64 value. The bridge copies the resulting geometry frame and
maps the status to a StepError. The 56 new rows exercise both
placements and the domain refusals.

## Accepted and classified revisions

K uses separate presence bits for accepted and classified revisions.
Both zero and the largest unsigned revision are legal. A rebuild
keeps the old retry lists. Classification checks both lengths before
copying either list, including when expansion has already reported
a refusal. Acceptance clears both lists and publishes the new
revision. World still supplies revision values and mark streams.

## Collider directory

K now uses the Game Core numeric paged set. The production join
uses the provider files unchanged on disk and keeps their entry
points private. K creates and forks roots, selects capacity, changes
membership, seeks by index then generation, and releases each root.
The bridge lends zeroed words shared by the related roots. After a
miss at a page end the search cursor may already point into the next
subtree. The range reader takes a step on that path before reporting
exhaustion. Twelve traces cover growth, cloning, independent edits,
adjacent generations and removal of absent keys.

## Wide tree storage and native capacity

K packs three physical slots or cache blocks into a page. Page zero
holds the first entry and the exact number published. All later
pages hold three entries each. The normal maximum of 4,042,322,164
cache blocks needs 1,347,440,722 pages and a directory of 4,294,967,295
slots needs 1,431,655,766 pages. Both fit the signed arena limit.
The move log already fits at 536,870,912 entries. These are checked
index calculations. The largest actual allocation depends on the
host and the target address space.

K reports retained heap capacity from each high-water mark,
including a cleared pair list. This is specific to the pinned
native allocator. A separate test compiles the emitted C in scratch
and compares K to the actual arena counters at 12,295 points during
growth, retirement, reuse and overflow. The probe never links into
the production library. Fixed inline owner space is excluded from
the variable heap total.

The proxy installation guard at broadphase.rs lines 751–755 checks
one plus the larger slot against the u32 limit in physics-core.
Consequently the maximum installed id is 4,294,967,294. The K
reservation explicitly rejects 4,294,967,296 slots. The tests check
the last valid mapping and the first invalid reservation.

For the same 512 queries over 4,096 entries, paged-bench.json
records medians of 450,057 ns with individual rows and 455,807 ns
with pages. Both had a median peak of 19,648,512 process bytes,
25,088 visits and checksum 17095096060162228480. The samples
alternate between two builds and include setup in peak memory.

## Persistent child lists

P3ResidentFamilies stores head, tail, count, parent and the two
sibling links per entity. A cell may be a parent in its own right
while its membership changes. K reserves the whole directory
extension before linking a node. Removal preserves peer order.
Cloning transfers only live lists to a fresh owner. The projection
returns an owned vector for a read to avoid borrowing the session
across a second request. The internal commit loop reads the list
once before updating the body and each child. No test changed.

The native fault run caught all 54 bypasses. Skipping proxy
retirement changed 107 answers and skipping child removal changed
59. The owner reports a duplicate separately from allocation
failure. The normal adapter requires every update to succeed.
The Wasm guard probes cover rollback after partial growth, invalid
links, short reads, duplicate insertion and removal while a child
has descendants.
