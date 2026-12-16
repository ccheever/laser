# Spatial physics lead

Rotation, convex geometry, volume moments, body motion, scalar rows and pack execution have rung 2 evidence. The whole crate is
blocked at integration. The lead branch is lane/game-physics-3d-lead.
The files are under laser/examples/exact3/game/physics/3d.

| Highest evidence in this checkout | Files | Rust lines |
|---|---:|---:|
| 2, complete source | 11 | 3,489 |
| 2, replayed tests | 3 | 555 |
| 2, partial source | 1 | 1,155 |
| 1, partial source | 17 | 8,189 |
| 3 or 4 | 0 | 0 |
| 1, replayed test files | 44 | 11,956 |
| 0, no replay or port | 35 | 10,142 |
| Total | 111 | 35,486 |

The 14 groups in GROUPS.tsv are in dependency order. The partition check
confirmed every Rust path once and the frozen types.lsrk digest. Each group owns
its files, check and coverage table. No stand-in or Rust algorithm fills a
rotation entry. The generated mirror uses a numeric axis tag. K decides
the tag, owns the solve and carries unrounded momentum across the step.

## Evidence

* Both targets passed Lean, 241 of 241 sites approved on each. The separate
  three-module experiment imported five of the 40 records and no sums.
  It passed five relay tests each on the three arms and Wasm.
* Six spatial tests and two harness tests recorded 357 vectors. The
  private Rust oracle produced 246 more. The original eight tumble
  scenarios supplied 31 turns including calls in the free-flight family.
* 45 optimized, sanitized and Pilot tests passed, including one private
  state check. All 634 vectors passed Wasm. The native adapter matched
  628 applicable vectors. Six others go directly to provider functions.
  The harness rejected 11 targeted K edits and 11 adapter bypasses.
* kmutate tried 162 faults and refused 159 with zero timeouts. Two
  comparisons in the friction fallback and one redundant zero check
  in projection gave the same observable results. The ledger explains
  all three. The first sweep used 633 vectors for friction, including
  the full set of 122 friction cases. Both later modules used 634.
* All nine pairs of 1,000,012 friction solves matched checksums. Median
  elapsed times were 13.47 ms Rust and 10.58 ms K. Median process peak
  memory was 20,856,832 bytes each. The shared host produced wide
  spreads. This is a baseline for one operation.
* The earlier repository gate passed, including 22 policy tests. The five-group check
  used compiler 9d7587d8 throughout. Both targets certified the join
  with 1,903 approved and 764 residual sites. Convex, mesh and packs
  passed. Rotation and rows reproduced the failures below. The complete check returns failure when
  either Cargo suite fails, even for matching failures.

## Remaining blockers

The original and adapted 3D suites both passed 459, failed 2 and ignored
165. All 16 rotation tests passed, including all eight integration
scenarios. Physics-hulls passed 4 and ignored 1 in both runs. Names,
statuses and assertion text matched after removing thread IDs.

1. the_earlier_builds_hull_save_continues_each_tick failed at
   shared/durable_save.rs:132 with “this build writes the earlier bytes”.
   Actual length 5318, expected 5733. Byte 1788 is 2 versus 0.
2. saved_worlds_continue_with_the_pinned_observations failed at
   observe.rs:553 with “generated-4: loaded boundary”. Actual length
   5143, expected 5544. Byte 882 is 2 versus 0.
3. Whole-crate K ownership needs the mesh, geometry, bodies,
   broad, terrain, packs, search, drift, solver, commit and step
   groups. The 304 vendored K files include ten physics-sources files.
   Neither rotation nor mesh uses a provider stand-in.

For both assertions the pin's compact_save on the original fixture
produces exactly the actual bytes. The stock test requires identical
storage tags and bytes. Upstream must reconcile the fixture contract
and compressor before rung 3 can pass. The fixtures were left untouched.
See rotation/evidence.json for failed outputs and commands, research.md for the
limits of the samples and BLOCKERS.md in the lane root for reproducers.

## Current group status

The revised steer assigns open groups to this lane in dependency order.
Rotation, convex and scalar rows have K providers. Mesh, geometry, bodies, broad and
packs are partial. Terrain, search, drift and solver are partial. Commit and step are partial. All fourteen groups have owners. No additional group directory was present at
the last merge.

The mesh check
replayed 103 tables, including 87 accepted and 16 rejected, and passed
309 three-arm tests including 213 codec checks. All 89 targeted edits
were refused. The generator agreed on 1,000,000 streams, including
332,864 valid meshes. The seal adapter passed 29 selected unit
tests and 10 integration cases with four ignored.

Convex sealing, saves, clipping, contact reduction, segment queries,
SAT, simplex distance and fallback have 901 cases, 127 refused mutations
and 25 detected native adapter bypasses. A million generated hull
streams agreed with Rust. The adapter passed eight face-preference tests,
22 geometry and authoring tests, five corpus tests and four dependent
tests. The latter two suites respectively ignored 36 and one. The
broader convex mutation survey found 81 survivors in 371 trials. New
cases refused 71. The ledger explains the remaining ten. The native
hull projection calls K for Data and standalone vertex and support queries.

Scalar contact, joint and rolling operations matched 513 cases on all
three arms, Wasm and native. Lean approved 470 sites with 11 residual
on each target. All 53 targeted edits and 18 independent native adapter
bypasses changed results. A separate 120-edit sweep on 503 vectors
refused 100, with no timeout. Added probes now refuse 14 of the other
20. The ledger explains the six equivalent changes.

The scalar projection passed all four held and four relaxation
cases, 12 constraints and stacks cases and four active dependent cases.
The extended unit suite passed 60 and failed one. The ignored
drawn_resting_stacks case expects seed 16 to miss the sleep law and
reports no miss. Unmodified Rust reproduced the failure in isolation.
The full 61-case stock run also passed 60 and failed on seed 16.
The latest comparison matched test names and status. The parallel test
printed seed 7 before seed 12 on stock and after it on the adapter.
The strict text comparison failed. Both logs contained the same lines.
This third stock failure is separate from the two default-suite failures.

Pack execution matched 250 differential cases on the three arms, Wasm
and native. Lean approved 625 sites with 48 residual on each target.
All 51 targeted mutations and 16 projection bypasses changed answers.
The sweep refused 140 of 160 with no timeout. New cases now refuse
17 more. The other three are equivalent. The native suite passed 19
lane tests including the ignored 1,500-group sweep and the trace.
Physics-hulls passed four and ignored one. The remaining Rust shadow
dispatch needs body acceleration and held support relaxation from
bodies and drift. The private word and reach comparisons run in K.

Geometry matched 1,276 fixed observations through Wasm, three-arm tests
and native projection. Both targets approved 2,286 sites and retained
896 checks. The suite rejected 117 K edits and detected 33 native
bypasses. A million shape-table streams agreed including cursor position,
refusal reason and the exact re-encoded bytes of the 387,038 valid inputs.
The projection passed 47 query and authoring cases, seven edge and
through tests, 32 mesh cases, ten surface cases and four sweep cases. Four surface
cases and three sweeps were ignored. Physics-hulls passed four and ignored one. The full-crate
check still fails on the pinned save rows. The world and source
dependencies are recorded in the lane's BLOCKERS.md.

The body checkpoint passed 590 observations on the three arms and
Wasm. Both targets approved 2,622 sites and retained 928 checks.
The first 558 matched the
native adapter, with differences on all 24 bypasses. Its initial mutation
run printed `SURVIVED locked` and `SURVIVED free_three`. The twenty added
body captures and twelve mass observations reject those edits in separate
replays. The coverage rows stay partial because the client still reads
components and resources. A full integrated rerun on the new vectors
is pending. The body merge found no upstream changes.

The joined seven-group build passed with 3,005 sites approved and
976 residual checks on both targets. The new tree replay passes 85
histories on the three arms and WebAssembly. Lean approved 2,789
sites and retained 1,160 checks on each target. Native replay also
matched. Skipping removal changed 79 histories. Skipping insertion,
query or overlap enumeration changed all 85 in each run. The full
checks were still in progress at this checkpoint.

The tree projection at ef4499e35 passed 11 original overlap tests, six
refresh tests and ten topology tests. Physics-hulls passed four and
ignored one. The 16,000-box case enumerates 127,992,000 masked pairs.
The projection is archived in broad/tree-integration.json. The current
projection also uses K body motion and placement. World mark recovery
and index publication remain with the client.

After adding prediction, filtering and motion limits, the combined
broad-phase replay matched 349 Rust observations on all three arms,
WebAssembly and the native adapter. This includes 85 tree histories,
132 predicted bounds and 132 candidate, held and cold-bound checks.
Lean approved 2,856 sites with 1,160 residual checks on each target.
All eleven native bypasses changed observations. The checked-in
evidence records the verification stage. Full mutation and Cargo
replays of this combined projection remain pending.

The eight-group build including broad verified on both targets with
3,239 approved sites and 1,208 residual checks. The terrain observer
matched 363 cases on the three arms and WebAssembly. These include
163 direction requests, 64 source patches, 64 retry histories and
72 indexed walks. Lean approved 3,008 sites and retained 1,299 on
each target. The native comparison matched with all nine bypasses detected.

With source contact and retry discovery installed the terrain comparison
matched 669 cases through all three arms, WebAssembly and native. The
306 new rows include 216 contacts with both pair orientations and
90 two-attempt rediscovery histories. Lean approved 3,137 sites and
retained 1,372 on each target. The first native bypass run exposed
a panic in the observer when the source builder refused a contact
fixture. It now records the refusal. The rerun observed differences
in 279 rows with the source builder disabled.

A development sweep of 69 edits used separate copies of the K call
paths in a shared Wasm module. Only the clipped capsule interval edit
survived the first 579 cases. The full per-edit production checks,
including eight extra edits of the key searches, remain pending.

The earlier six-group root run finished the 1,198-case geometry check.
It rejected all 99 targeted edits and passed 96 projected crate cases
and four dependent cases, with four and one ignored respectively.
That snapshot predates the ordinary mesh sweep and terrain additions.

The 96 tilted capsule rows brought the WebAssembly and three-arm
totals to 765. The new rows rejected the surviving interval edit in
a development build and all eight edits of retry discovery were
detected. Native replay also passed all 765 cases and caught all 13 bypasses. The normal
group check still builds each mutation independently.

## Update 5 and search

The merged crates match 91ed8193. The nine-group join approved 3,529
sites and retained 1,411 checks on each target. The import probe passed
five tests over 40 shared records. The earlier root runs numbered 8
through 10 were interrupted at the compiler change. In run 9 a convex
mutation failed Lean during the change. Rebuilding that exact mutation
on 91ed8193 approved 1,171 sites and retained 1,757. Its Wasm run failed
at axis result 867 as intended. The later root run is described below.

For groups with older full mutation evidence, verification.json records
the new compiler's verification separately. Geometry now has 1,695
three-arm and Wasm cases on the current compiler, with 2,293 approved
and 889 residual sites. The historical independent run covers 1,276
cases. The new traversal probes include an off-face capsule moving
towards an exposed edge. See geometry/mutation-survivors.tsv for two
extra visits that the result comparisons could not distinguish.

Terrain passed six unit cases, 46 integration cases, and four hulls
tests with one ignored on the object produced by update 4. Its Cargo
driver ran after the pin changed. I excluded that mixed run's JSON
from update 5 evidence. The new terrain verifier approved 3,146 and
retained 1,363 sites. The bodies, broad and terrain verifications
agree on 590, 349 and 765 vectors respectively across the three
arms and Wasm.

Search now covers 1,228 vectors. Both targets approved 3,342 and
retained 1,378 sites. The first native bypass run failed its row count
because the fixture changed during compilation. Repeating on one
snapshot matched 712 rows and rejected nine bypasses. With directional
grants enabled, 1,032 rows matched and all 11 bypasses were detected.
The last extension checks support probe counts and zero elapsed time.
It caught both remaining changes in the development mutation run.
The complete 43-edit independent run is pending.

The initial projected unit run passed 51 and failed six with
NotPresent because SWEEP_CASES was unset. On the same projected
binary the rerun passed all 57 with seeds 0 through 7. Separate runs
passed all six product families with the ranges in families.csv
(47,215 draws). The hulls suite passed four with one ignored.
Both projected and unchanged sweep suites passed 39 and failed one.
The ignored the_pinned_swept_trace_shows_every_event at sweep.rs:296
got 16307371035968687395 and expected 9729907823132185094 in each.
The harness retains this failure. The sweep-family tests keep rung 0
until the remaining generated families run through K.

The full 1,228 search cases matched the native projection with 11
bypasses detected, including 366 changed grants and 330 changed
reserves. The Cargo rerun passed all 57 unit tests with SWEEP_CASES
set, then separately exercised the six full generated families. Both
sweep runs reproduced the same one trace failure. The ten-group
join approved 3,725 sites with 1,426 residual checks per target.

## Drift

All 480 impact and scheduler cases passed three-arm and WebAssembly
replay. Each target approved 3,616 sites with 1,390 residual checks.
The development run detected 30 edits. The initial Rust bridge failed
E0308 on references to the velocity, inertia and endpoint values.
After fixing the calls to match the generated ABI, all seven spin
and clamp tests passed. The event loop and path staging retain the
host's Ground and physics/core callbacks as detailed in BLOCKERS.md.

All 480 native drift vectors matched. The six bypasses changed
181, 134, 129, 240, 162 and 240 rows respectively. The projected
sweep tests reproduced the one stock failure with 39 passes. The
dependent hulls tests passed four with one ignored. The eleven-group
join approved 3,771 sites with 1,427 residual checks per target.

## Solver schedules

The row-order observer ran 256 cases on all three arms and Wasm.
Both targets verified 710 approved and 172 residual sites. The
initial replay hit a Lean cutpoint limit with all loops in one test.
Splitting input, order and group checks resolved it. The first
combined Rust adapter failed E0592 on duplicate header and input
methods. I stopped the redundant Cargo run waiting for the package
cache, renamed the packed helpers and restarted the projection.

A later test build caught three unrenamed calls in the packed
checker (E0624). The projection now renames both the definitions and
the checker calls. The first 256 native schedules matched the oracle
before a bypass of wide_bytes exposed an underflow in its observer.
The fixture now sets the budget using the pinned storage constants.
The first development run caught 26 of 27 edits. To test equality
at the counting budget I added 16 cases. All 272 passed Wasm and
the three arms with unchanged production verification totals.

All 272 native schedules matched. The five bypasses changed 272, 254,
212, 126 and 126 vectors. The counting-budget edit and the six group
edits were caught in the repeat development run. The projected solver
passed 28 unit tests, five cost laws, six retained-allocation tests
and four hulls tests with one ignored. The debug run including ignored
fixtures failed a_window_of_scattered_impulses_retains_its_eight_hot_pages_an_input
with 10,882,264 bytes against a 10,485,760 byte bar. This is a release
fixture. The twelve-group build approved 3,856 and retained 1,551 checks
on each target.

## Publication

All 508 cases passed WebAssembly and the three arms. Both targets
approved 26 sites with 37 residual checks. The initial harness used
the reserved word out (LSR0002). The first native adapter borrowed
the solver while its removal list was live (E0502). The projection
passes only the two diagnostic increments now.

The native adapter matched the 508 initial cases. A shortened key
comparison survived the first development sweep. The added cases
reverse four subshape keys with identical entity fields. All 524 cases
passed three-arm, WebAssembly and native replay. Each of the six
bypasses changed results and all 26 edits were detected in development.
The thirteen-group production build approved 3,880 sites with 1,582
residual checks on both targets. The full rotation check on 91ed8193
again produced the two save failures above, with identical stock and
projected results. The stock debug allocation fixture also measured
10,882,264 bytes at shared/heap.rs line 278.

## Step

All 1,132 step cases passed Wasm and the three arms. Both targets
approved 509 sites with 26 checks retained. The cases cover the
two scratch admission phases, epoch wrap, wake propagation, contact
impulse transfer, inverse rotation and retry conditions. The root
partition now checks all 111 paths and 35,486 source and test lines,
including the example, with no duplicate or missing coverage rows.
The step projection leaves live world traversal and the transaction
in Rust. The example and the remaining tests depend on those callers
and the partial groups listed in BLOCKERS.md.

## All-group build on 91ed8193

The production join for all fourteen groups verified and built on
native64 and wasm32. Both reported 3,916 approved sites and 1,597
residual checks. The stamp bypass initially crashed the observer by
iterating to the requested size after skipping a resize. Iterating the
actual length preserves the normal vectors. All 1,132 matched on the
native projection and all ten bypasses changed the results. The
development mutation run detected all 38 edits. Individual native
builds and the independent mutation runs remain separate checks.

The projected tick suites passed 31 tests with seven ignored and the
pinned save assertion failed. The release Rust allocation fixture
passed for spreads one and eight, each retaining 9,789,880 bytes.
The debug failure remains recorded separately.

## Final verification and limits

All 14 groups have a directory, check, coverage table and evidence.
The inventory checked all production and fixture hashes on 91ed8193
and counted 9,053 passing three-arm test entries. Mesh passed 103
WebAssembly and native table comparisons, 309 three-arm tests and
1,000,000 generated inputs. Both targets approved 452 sites with
428 checks retained for that group. The 304 vendored K files matched
their respective providers.

The first publication Cargo run used a pre-fix call in its copied
module and failed E0061. Reinstalling the projection from the original
source resolved that error. Both unit runs passed 12 and failed one.
The ignored every_swept_response_has_a_distinct_publication_trace at
publication.rs line 30 got 17723435898714071341 for the first digest
and expected 5522444302239977989. Both save runs passed 51 and failed
the same durable save test. The projection passed four hulls tests
with one ignored. The step tick results matched stock including the
failure text. Four dependent tests passed with one ignored.

The release allocation test also passed on the solver projection.
Both spreads retained 9,789,880 bytes on each side. In debug both
exceeded the limit, as recorded above. Coverage counts all cases run
through the selected callers, including failures. Layout-only and
fixture generation work in Rust and suites with ignored cases are
not credited as full replays.

The final root run built all 14 groups and passed five shared-type
relay tests. I stopped the duplicate rotation audit after confirming
its K input, vectors, mutation list, adapters and comparison code
matched the completed rotation run, which failed the two stock save
assertions. I retired the older overlapping root runs as well. The
all-group audit did not finish. Root evidence records passed=false
and pending checks. No group earns rung 3. The earlier group results
and later verification-only runs are distinguished in inventory.json.
The historical results above describe individual checkpoints.

All four repository components passed individually, including 22 policy
tests, the issue check and 2,089 references across 310 LLP documents.
The final four combined npm runs timed out during the policy tests,
then reported timeouts on the issue and reference commands. The last
run exceeded the 60-second gate at 60.09 seconds.

The remaining work requires the World, saved resource, terrain and
solver ownership boundaries detailed in the lane's BLOCKERS.md and
the pinned Rust fixture failures to be resolved. The stored scratch
arrays, callback state and public tick still depend on Rust.

## Update 6 and the first adopted seam

The Body seam initially affected 13 partial rows holding 7,374 lines.
The native body projection now borrows components and returns K's result.
This frees body.rs, 258 source lines at rung 2. The five presence bits
are exercised in all combinations. The 654 Rust vectors matched native,
all three test arms and wasm32. All 89 targeted edits were rejected.
The 26 adapter challenges include 309 differences when skipping the read,
320 when replacing its result and 20 for the generic component selection.
The selected suites passed 35 authoring, kinematic and tumble tests,
30 unit tests and four dependent tests with one ignored.

The 14-group release join on 335a4d45 certified 3,945 sites and retained
1,596 on both targets. Direct shared-body checks passed three tests
and three invalid calls. Both rotation Cargo suites reproduced the
459/2/165 result and both dependent runs had 4/0/1. A matching failure
keeps the full check red. The two edited implementation files received
103 kmutate trials with no timeouts. Follow-up probes rejected 14 of
the 16 initial survivors. The other two are documented as equivalent.

## Geometry adoption on 335a4d45

The Geometry seam touched 7,072 lines at inventory time. The ordinary
implementation in part_walk.rs now runs in K, freeing 58 lines at rung 2.
The shared Walk plan is published. The indexed path is still partial.
The 837 terrain observations match stock Rust on native, all three arms
and wasm32. All 17 adapter challenges changed results. Replacing active,
cold, next and rediscovery changed 16, 72, 133 and 72 observations,
respectively. The original source and terrain suites passed 6 and 46
cases. Four dependent tests passed with one ignored.

The first 85 seeded edits and the two in terrain/walk-extra.json were
rejected. Follow-up probes bring the automatic results to 68 of 74,
with six equivalent edits recorded. The two-target release join in
shared/geometry-joined.json certified 3,958 sites and retained 1,603
per target. The body and geometry graphs each passed three tests and
three precondition checks. The combined check remains red on rotation.

## Contact workspace publication

The GeoScratch object initially affected eight partial rows with 6,116
lines. The three contact entries now run with K arenas. The first
joined release with the refreshed providers approved 4,245 sites and
retained 1,699 per target. The three shared modules passed three direct
tests apiece and eleven precondition probes. The geometry and terrain
replays matched 1,695 and 837 Wasm vectors. The workspace change alone
does not complete another file. The enclosing transactions and the
remaining sweep and shape state still have Rust clients. The initial
two interrupted mutation runs and the geometry fixture failure are
described in research.md.

The direct scratch check then grew to four tests. Separate one-byte
budgets force the polygon, alternate and witness fills to fail. All
three edits that reported success on refusal were rejected. This gives
82 of 86 automatic scratch mutations caught, four equivalent threshold
changes and zero timeouts. The direct graph now approves 22 sites and
retains 13 per target. The refreshed terrain replay also passed all
837 three-arm checks.

## Proxy publication

The Proxy seam touched 5,604 lines at inventory time. The joined native
and wasm32 libraries now approve 4,259 sites and retain 1,702 each.
The proxy module passed three tests and three invalid calls. Its 56 new
material and rolling observations distinguish 24 skipped material checks
and nine skipped rolling checks. The first 405-row replay missed a
reversal of admission order for two moved leaves. The expanded 420-row
replay passed on Wasm and all three test arms. The full broadphase.rs
row still depends on the retained Derived slots and change observations.

The bounded geometry workspace sweep completed 46 trials with 34 immediate
refusals. The contact-limit checks distinguished five further edits.
Seven equivalent changes are listed in geometry/owned-survivors.tsv.
All 61 targeted broad-phase edits were rejected. The additional sparse
traces caught the reversed pair order on the 420-vector projection.

The integrated broad projection passed 11 tree, ten refresh and ten
topology cases. Four dependent tests passed with one ignored. The run
used the proxy rows and the K-owned contact workspace in its geometry
provider. GeoScratch and Proxy now have checked consumers. Adoption
marks the first working consumer, while the respective file statuses
continue to reflect the remaining storage and transaction boundaries.
The refreshed body projection again passed 35 authoring and motion
tests, 30 unit tests and four dependent tests with one ignored.

## Verified inventory with proxies

Inventory matched the production and vector digests of all 14 groups
on 335a4d45 with 9,260 three-arm cases. Rung 0 holds 48 untouched files
and 14,195 lines. Rung 1 holds 18 partial source files with 9,344 lines
and 31 replayed files with 7,903 lines. Rung 2 holds 11 complete source
files with 3,489 lines and three replayed files with 555 lines. Nothing
is claimed at rungs 3 or 4. Inventory is a check of separate results.
The combined Cargo run retains its independent failure verdict.

## Part adoption

The Part seam initially touched seven files with 4,918 lines. The native
projection now returns K's oriented contact directly. The 1,695 geometry
vectors passed on Wasm, all three arms and the native adapter. Replacing
mesh results changed 293 rows and skipping contact changed 455. All six
part-specific edits were rejected. Both orientations, ordinal overflow
and deliberately incorrect request clusters were exercised. The direct
module passed three cases and four precondition checks. The joined build
approved 4,265 sites per target and retained 1,713. No extra file became
complete solely through this change.

## Patch adoption

The Patch seam also spans seven source files with 4,918 lines. K owns
the ordered witness snapshot and nearest-point selection. The previous
private calculation remains in the differential check. All 1,695 cases
passed on the native adapter, all three test arms and Wasm. Replacing
the nearest result changed 358 cases. The seven Patch mutations and
all 33 native bypasses were detected. The direct module passed three
tests and eight precondition checks. The joined release on 3214567e
approved 4,277 sites and retained 1,720 on each target. The limit check
also passed 48 calls. No additional file moved to complete.

## Update 7 and Proxy checks

The compiler moved to 3214567e during the previous combined run.
The new test runner checks the single requested entry in each report,
its completion status, every case and the totals. The first post-Patch
verification of bodies, broad, terrain, search and drift matched 654,
420, 837, 1,228 and 480 cases respectively on Wasm and three arms.

The concurrent Cargo run reached Terrain with pre-Patch bindings and a
newer adapter. Rust reported E0425 for both `p3_patch_capture` and
`p3_patch_nearest`. That run failed. Its log is in
`$CARGO_TARGET_DIR/physics3d/terrain.log`. A fresh run needs the
adapter and bindings from the same snapshot.

The Proxy sweep rejected 66 of 68 edits and timed out on none.
Both remaining edits preserve the result. The additional runtime NaN
probe accepted the mask mutation too. The K observer maps every NaN
to the same even bit pattern. The input cases include both signs,
payload bit zero set, positive infinity and the largest finite value.
See `shared/mutation-survivors.tsv` for both arguments.

## Solver body storage

Published the gathered body arena API for seven files with 4,756
lines. Three direct tests passed on native optimized, sanitized,
pilot and Wasm builds. Both targets approved 12 sites and retained
one. The module refused five bad calls. The tests keep both gathers
after dropping one duplicate and cover a one-byte arena and u64
counter exhaustion. These checks cover the storage API only.

For solver replay the record-slice prefix first failed with LSR0107
on `take` and LSR1003 on the next edit. An explicit count now bounds
that loan. Wasm memory grew during the second case, so the old runner
read `undefined` at `order result 1`. The runner now obtains each
view from the current memory buffer. All 272 original vectors passed,
then the extended corpus passed 304 cases in Wasm and on three arms.

Terrain workspace mutation testing refused 22 of 28 edits on the
main vectors. The direct limit check in the Patch build refused all
three changes to the bound on the source contact. The other three
preserve the behavior. The growth limit rules out 31 consecutive
retries and the only nonzero kernel status returns before charging.
The sweep queue started on 335a4d45 and spanned the compiler change.

## Solver motion snapshot

The solver's island and ordering adapters now convert complete bodies
to borrowed numeric rows. K admits a private copy in gather order,
checks each motion kind and publishes the motion column after the
whole input succeeds. All 304 cases matched native, Wasm and the
three test arms. Replacing the column changed 282 outputs. All six
adapter bypasses changed results and all 34 targeted edits were
rejected. The solver build approved 731 sites and retained 178 per
target. The joined release approved 4,284 and retained
1,723 per target. The arena lasts through the projection.
Rust still keeps the mutable buffer between solver passes, so this
adoption does not promote the 1,198-line solver source.

## Derived slots

Published the sparse proxy table for seven waiting source files with
4,551 lines. Direct tests cover generation replacement, absent
colliders, holes, exact capacity, refusal, iteration and trimming.
Three cases passed on all three arms and Wasm. Three invalid calls
were rejected. Verification approved 10 sites and retained two per
target. The initial Rust observer could not infer a type in
`data.extend` for the added sparse cases. The counts now specify u32.

The broadphase Proxy projection rejected 11 of 17 mutations. The
remaining six weaken entry guards that both mask constructors enforce
again before any side effect. No run timed out. The exact sites are
in `broad/mutation-survivors.tsv`.

## Terrain rerun and Part checks

The rebuilt Terrain projection on 3214567e used matching bindings and
adapter source. All 837 vectors matched. The six source, 46 terrain
and four hull tests passed. One dependent test remained ignored.
This repairs the earlier E0425 failure in the standalone projection.
The combined run keeps its original verdict.

In the same combined run the Rows unit suites each passed 60 tests
and failed `support_tests::resting_stacks::drawn_resting_stacks`.
The pinned law output at seed 16 was identical. Both failure reports
contain the same lines in different orders, so the strict transcript
comparison returned false. The additional 12 integration tests and
four hull tests passed and one hull test was ignored.

The shared Part sweep rejected 56 of 58 changes. The two weaker kind
guards are duplicated by the called functions. The geometry Part sweep
rejected 33 of 45. Boundary, invalid-tag and signed-zero checks caught
six more, leaving six equivalent changes. The extended limits suite
ran 84 calls and exposed 14 of 16 mutations. Both equivalent limit
changes are documented. The shared Patch sweep rejected all 85 edits.
No sweep in this paragraph timed out.

## Packs and Rows on 3214567e

Packs passed 250 vectors across the three arms and Wasm, 51 seeded
fault checks, 19 unit tests and four dependent tests. One dependent
test stayed ignored. Rows passed 513 vectors and recorded 53 fault
checks with the earlier Wasm reader. Its seed key predates the view
refresh in `492af4b7ed` and requires a rerun. The Rows unit failure
above is preserved with both outputs in `rows/integration.json`.

## Derived.slots adoption

The broad projection passed 460 vectors on native, Wasm and three
arms. All 70 targeted edits were rejected. Replacing the new
`slots` result changed 35
cases. Both targets approved 3,153 sites and retained
1,246 in this group. The joined build approved
4,296 sites and retained 1,732 per target.
Rust still holds the enclosing transaction between calls. No additional
file was marked complete.

## Drift.sweeps publication

`shared/sweeps.lsrk` serves 7 paths (4,362 overlapping lines).
The direct module passed 3 tests on all three arms. Both
release targets approved 11 sites and retained 4.
Wasm refused 4 invalid inputs. Coverage stays unchanged.

## Patch input checks

The geometry Patch sweep rejected 23 of 26 changes without a timeout.
The new five-point probe caught the relaxed capture guard. With that
guard weakened, the call silently published a four-point result. The
nearest-point guard is repeated by the first read. One extra unused
key slot has no observable effect. See `geometry/owned-survivors.tsv`.

The expanded Wasm boundary check made 104 calls and distinguished 15
of 19 changes, including the capture guard. It also checked that
rejected inputs left the result unchanged.

## Drift.sweeps adoption

The solver projection passed 304 vectors on native, Wasm and three
arms. All 41 targeted edits were rejected. Replacing the new
`solver_sweep_pairs` result changed 73
cases. Both targets approved 740 sites and retained
184 in this group. The joined build approved
4,305 sites and retained 1,738 per target.
Rust still holds the enclosing transaction between calls. No additional
file was marked complete.

## Tree.nodes publication

`shared/tree_nodes.lsrk` serves 7 paths (3,847 overlapping lines).
The direct module passed 3 tests on all three arms. Both
release targets approved 14 sites and retained 13.
Wasm refused 4 invalid inputs. Coverage stays unchanged.

## Shapes3D.meshes publication

`shared/shape_spans.lsrk` serves 7 paths (3,653 overlapping lines).
The direct module passed 3 tests on all three arms. Both
release targets approved 24 sites and retained 7.
Wasm refused 4 invalid inputs. Coverage stays unchanged.

## Tree.query.hit publication

`shared/tree_hits.lsrk` serves 6 paths (3,494 overlapping lines).
The direct module passed 3 tests on all three arms. Both
release targets approved 16 sites and retained 0.
Wasm refused 2 invalid inputs. Coverage stays unchanged.

## Derived.adjacent publication

`shared/adjacent.lsrk` serves 4 paths (3,248 overlapping lines).
The direct module passed 3 tests on all three arms. Both
release targets approved 12 sites and retained 0.
Wasm refused 2 invalid inputs. Coverage stays unchanged.

## Drift.changed_paths publication

`shared/changed_paths.lsrk` serves 4 paths (3,230 overlapping lines).
The direct module passed 3 tests on all three arms. Both
release targets approved 19 sites and retained 2.
Wasm refused 3 invalid inputs. Coverage stays unchanged.

## SolverScratch.rows publication

`shared/solver_rows.lsrk` serves 4 paths (2,942 overlapping lines).
The direct module passed 3 tests on all three arms. Both
release targets approved 12 sites and retained 1.
Wasm refused 5 invalid inputs. Coverage stays unchanged.

## Narrow.narrow publication

`shared/narrow.lsrk` covers Narrow.narrow (2,672 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 3 sites and retained 0.
Wasm rejected 2 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## sweep_regions.f, sweep_regions.rank publication

`shared/regions.lsrk` covers sweep_regions.f (2,648 lines), sweep_regions.rank (2,648 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 3 sites and retained 0.
Wasm rejected 2 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## SolverScratch.maps, SolverScratch.observations, SolverScratch.previous publication

`shared/ledger.lsrk` covers SolverScratch.maps (2,614 lines), SolverScratch.observations (2,614 lines), SolverScratch.previous (2,614 lines).
The direct module passed 4 tests on all three arms and the Wasm replay.
Both targets approved 26 sites and retained 4.
Wasm rejected 7 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## TriMesh3D publication

`shared/mesh_view.lsrk` covers TriMesh3D (2,576 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 22 sites and retained 7.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Tree.overlapping.hit, Tree.overlaps publication

`shared/overlaps.lsrk` covers Tree.overlapping.hit (2,514 lines), Tree.overlaps (2,514 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 12 sites and retained 0.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Derived.children, Derived.joints publication

`shared/links.lsrk` covers Derived.children (2,508 lines), Derived.joints (2,508 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 8 sites and retained 3.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Group handoff and Broad checks

The lead retained Broad. Ten other unfinished groups are ready for
staffing in `GROUPS.tsv`. Rotation, Convex and Rows have complete
source rows and retain their done status. The earlier combined
runs were interrupted during Search and Rotation respectively.
The new Search run reached 57 passing unit tests. Both its stock
and projected sweep runs passed 39 and failed the pinned trace
with 16307371035968687395 against 9729907823132185094. The second
Rotation run repeated the two stock save failures above. Neither
interrupted run supplies a combined pass.

Broad now runs 484 vectors on Wasm, native and the three test arms.
All 99 targeted changes were rejected. All 15 adapter bypasses
changed results, including 85 for query, 100 for overlap and 24 for
incidence. Each target approved 3,229 sites and retained 1,292.
The release build of all groups approved 4,381 and retained 1,784
per target. The shared checks and full projected suites are separate
gates. Both source rows remain partial.

## SolverScratch.rolls, SolverScratch.solve.paths publication

`shared/feedback.lsrk` covers SolverScratch.rolls (2,261 lines), SolverScratch.solve.paths (2,261 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 16 sites and retained 4.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Reuse of the shape and mesh directories

Shapes3D.hulls (2,229 lines) and TriMesh3D.nodes (2,176 lines)
use the published shape spans and sealed mesh views. The hashes
of the implementations and direct clients match the recorded
three-arm, Wasm and verification results. No new layout or
coverage promotion was needed.

## Slot, gather and sweep mutations

The automatic Derived slot sweep rejected 76 of 79 changes. An odd
index lookup and an invalid presence tag on a capacity refusal now
reject two more. The remaining relaxed guard is repeated by
`p3_proxy_create`. All three updated direct slot tests passed on all
arms. Each target approved 11 sites with two residuals. The shared
solver body sweep rejected 32 of 33 changes. The remaining bound is
repeated by `p3_body_edit`. The two solver projection files rejected
all 23 gather and 36 sweep changes. No timeouts occurred.

## Derived.holds, Derived.movers, Derived.neighbors.include, Derived.reread, Derived.retry publication

`shared/worklists.lsrk` covers Derived.holds (2,155 lines), Derived.movers (2,155 lines), Derived.neighbors.include (2,155 lines), Derived.reread (2,155 lines), Derived.retry (2,155 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 5 sites and retained 2.
Wasm rejected 2 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Broad adoption and mesh incidence

The joined production build and direct checks passed at the Broad
adoption revision. Both targets approved 4,381 sites with 1,784
residuals. The joined record includes the modules through solver
rows. Later publications carry independent direct records. Broad
now uses Tree.nodes, Tree.query.hit and Derived.adjacent. Its
projected tests are a separate gate. The automatic sweep of the
shared sweep list refused all 28 changes. TriMesh3D.incident
(2,067 lines waiting) uses the checked mesh view. The client
covers bad offsets, bad triangles and the end of a vertex row.

## Drift.flight publication

`shared/flights.lsrk` covers Drift.flight (1,814 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 15 sites and retained 2.
Wasm rejected 5 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Drift.discovered publication

`shared/discovery.lsrk` covers Drift.discovered (1,803 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 11 sites and retained 0.
Wasm rejected 2 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Physics3D.kernel publication

`shared/kernel.lsrk` covers Physics3D.kernel (1,580 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 3 sites and retained 0.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Native Broad projection on Update 7

All 31 selected original tests passed, including the ignored
overlap and restore cases. The ten refresh cases include one
in the Broad source, two expansion cases, three fallback cases
and four restore cases. The other suites contribute eleven
overlap cases and ten topology cases. Hulls passed four with one
ignored. The adapter and production hashes match the 484-vector
build. Four more test files now have replay evidence. In particular
the expansion cases run K on the proxy inputs during refresh while
Rust still owns the child expansion.

The incomplete combined output from the old pin is archived in
`shared/interrupted-335a4d45.json`. It records the Rotation, Terrain
and Rows failures and five pending groups. The older complete files
remain separate from current per-group results.

## Group, Op publication

`shared/batch_groups.lsrk` covers Group (1,526 lines), Op (1,526 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 24 sites and retained 0.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Shadow.group.scalar, SolverScratch.packs, SolverScratch.scalar_points, SolverScratch.shadow publication

`shared/pack_store.lsrk` covers Shadow.group.scalar (1,526 lines), SolverScratch.packs (1,526 lines), SolverScratch.scalar_points (1,526 lines), SolverScratch.shadow (1,526 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 729 sites and retained 134.
Wasm rejected 2 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Event publication

`shared/events.lsrk` covers Event (1,478 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 14 sites and retained 0.
Wasm rejected 4 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Buffers, Physics3D.state, Buffers.frontier, Buffers.slot publication

`shared/workspace.lsrk` covers Buffers (1,351 lines), Physics3D.state (1,351 lines), Buffers.frontier (1,063 lines), Buffers.slot (1,063 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 21 sites and retained 14.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Fields.cold_parts, Fields.extra, Buffers.cold_keys, Drift.uncertified publication

`shared/feature_keys.lsrk` covers Fields.cold_parts (1,292 lines), Fields.extra (1,292 lines), Buffers.cold_keys (1,063 lines), Drift.uncertified (740 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 7 sites and retained 0.
Wasm rejected 1 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## TriMesh3D.query_triangles.visit, shadow_axes.visit, query_parts.visit publication

`shared/visitors.lsrk` covers TriMesh3D.query_triangles.visit (1,264 lines), shadow_axes.visit (1,155 lines), query_parts.visit (109 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 25 sites and retained 0.
Wasm rejected 4 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## SolverScratch.batches, SolverScratch.order, SolverScratch.poses, SolverScratch.vels publication

`shared/solver_tables.lsrk` covers SolverScratch.batches (1,198 lines), SolverScratch.order (1,198 lines), SolverScratch.poses (1,198 lines), SolverScratch.vels (1,198 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 32 sites and retained 5.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Drift.impacts, Drift.retained_faces publication

`shared/publication.lsrk` covers Drift.impacts (1,093 lines), Drift.retained_faces (1,093 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 12 sites and retained 2.
Wasm rejected 1 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Derived.known publication

`shared/known.lsrk` covers Derived.known (1,092 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 15 sites and retained 0.
Wasm rejected 1 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## SweepCache, turning_advance.end_at, plane_time.error publication

`shared/search_calls.lsrk` covers SweepCache (1,074 lines), turning_advance.end_at (1,074 lines), plane_time.error (738 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 44 sites and retained 18.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Index.read, Fields, Index.clusters, Names publication

`shared/fields.lsrk` covers Index.read (269 lines), Fields (229 lines), Index.clusters (229 lines), Names (131 lines).
The direct module passed 3 tests on all three arms and the Wasm replay.
Both targets approved 14 sites and retained 1.
Wasm rejected 3 invalid calls. Waiting counts overlap.
No row was promoted by publication alone.

## Shared interfaces after handoff

All 72 names in SEAMS.tsv have K interfaces. At this revision 12
are adopted and 60 have direct evidence pending adoption. The
direct clients exercise arena ownership, ordered callbacks, short
output and invalid input. The first pack-store Wasm join exposed
a private arena helper as a host entry. That build refused
`p3_batch_append` with "Wasm Arena, Pool and Handle values must
stay inside a call". The corrected test keeps the helper inside
the joined invocation, as in the production join. Both targets
then approved 729 sites with 134 residuals.

Automatic mutation checks rejected all 43 Narrow and 61 region
edits. The two tree modules rejected 77 of 78 node edits and 37
of 40 hit edits. The four equivalent edits are described in
`shared/mutation-survivors.tsv`. There were no timeouts.

## Verification after handoff

The first inventory run stopped with
`AssertionError: No matching group verification for rotation`.
The saved rotation run under 3214567e matches the current K closure
and vector digest. It contains 45 three-arm checks, 634 vectors and
241 approved sites with zero residuals per target. Inventory now
also checks `shared/verification/GROUP.json` for isolated lead runs.
The compiler pin, Exact3 revision, production digest, parity of site
counts and all vector digests still have to match. This lets group
owners keep their own evidence while a changed provider is checked.

The first Broad overlap sweep stopped at `pair_skip` with
`subprocess.TimeoutExpired` after 120 seconds in
`node oracle/group.mjs mutant.wasm broad/oracle/vectors.txt p3_fault_4_probe_broad`.
Advancing the cursor twice could skip the end of a retained list.
The replay now compares progress with the number of delivered pairs
and rejects a cursor past the end. The timeout earned no credit.

## Shared span and map sweeps

Shape spans rejected 89 of 94 edits in the automatic sweep. The
new lookup at ordinal four in a four-entry table refused both
remaining guard changes in separate Wasm runs (`1 !== 0`).
Three equivalent range checks are in shared/mutation-survivors.tsv.
The new direct check passed on three arms and Wasm. Each target
approved 24 sites with seven residuals.

The automatic map sweeps timed out after 600 seconds at ledger
line 50 and adjacent line 63. I also stopped two zero-increment
Wasm loops at ledger line 123 and adjacent line 33 after more
than 120 seconds. The sweep driver reported these two as refused.
I count all four as timeouts. The initial summary writer stopped on
the timeout records with `AssertionError`.

## Overlap projection and boundary controls

Broad accepted 484 vectors on Wasm, on all three test arms and
through the native projection. Both Lean targets approved 3,242
sites with 1,296 residuals. All 117 targeted edits were refused
including `pair_skip`, and all 15 adapter bypasses changed the output.

Automatic checks initially refused 46 of 51 slot edits and 39 of
47 node edits. The targeted rerun refused four slot edits and five
node edits. Three equivalent node guards are documented in
broad/mutation-survivors.tsv. The remaining slot edit changes
the highest valid root index. A one-slot test can reach that root
without a large allocation.

The first compound-body observer stopped on
`Capacity { field: "max_entity_slots", required: 1, limit: 0 }`.
The observer now sets the same entity limit as tests/common/mod.rs.
Stock Rust recorded 496 vectors including the twelve new families.
Their Wasm replay passed. The prior integration file covers the
earlier projection until its replacement finishes.

The replacement Broad integration matches the new production and
adapter digests. The original tree tests passed 11 of 11, refresh
10 of 10 and topology 10 of 10, including ignored cases. Hulls
passed four tests with one ignored. The pair callback and retained
overlap interfaces are adopted. This brings the total to 14 adopted
and 58 published. The two Broad source rows remain partial.

## Inventory at the overlap revision

The isolated checks for convex, mesh, commit, step, terrain,
search and drift completed on the current pin. Together with
rotation and six matching group reports, `./check.sh inventory`
now verifies all 14 production closures and 9,356 three-arm cases.
The overlap revision has 484 Broad cases. The inventory checks
saved results, production digests and vector inputs. It does not
run the Rust integration suites. Coverage remains 14 files and
4,044 lines on rung 2, 53 and 18,197 on rung 1, 44 and 13,245
on rung 0.

## Broad follow-up runs

The first family mutation sweep accepted `family_root` and printed
`p3_fault_10_probe_broad 496` before the checker raised
`RuntimeError: unexpected exit status`. Calling the shared append
helper also rejected the invalid root. The new empty-list controls
separate that case from the highest valid root. The repeated run
refused all 133 edits, including `slot_root_limit`.

The owner observer first received “Transform is the hierarchy's”
when it tried to write the component after spawn. Spawning with
the transform supplied fixed the observer. All 550 vectors matched
on Wasm, all three test arms and the native comparison. I stopped
that intermediate mutation pass with `KeyboardInterrupt` because
its snapshot predated the new family guard test. The expansion
observer then received E0277, “the trait GameBundle is not
implemented” for a Transform and RigidBody3D tuple. It now spawns
with the transform and installs the body through the crate setter.
Rust recorded 605 vectors and their Wasm and three-arm replays
passed.

Provider merge aa4e82d684 left the compiler unchanged. The 459
vendored files match their providers byte for byte. The inventory
still passed at 9,356 checks on the overlap projection.

## Child lists and movers

The family projection matched 496 vectors on all three arms, Wasm
and the native adapter. Lean approved 3,286 sites on each target
and kept 1,314 checked at runtime. The 133 seeded changes and
all 19 bypasses were detected. Disabling family enumeration
changed 12 vectors, child addition 11, child removal 11 and
mover filtering 12. The original Rust suites passed all 11 tree,
10 refresh and 10 topology cases. Hulls passed four with one
ignored. Children and movers bring adoption to 16 of the 72
interfaces. The Rust coverage totals did not change.

Terrain, Search and Drift passed their separate verification runs
against the family closure. The new inventory validates 9,368
three-arm cases across all 14 groups.

## Compound expansion

The projection matched 605 vectors on Wasm, all three arms and
the native adapter. This adds 54 owner chains and 55 expansion
traces. Both targets approved 3,311 sites with 1,328 residuals.
All 158 targeted edits were refused. All 21 adapter bypasses
changed results, including 115 changes for owner resolution and
45 for expansion. The unmodified suites passed all 11 tree,
10 refresh and 10 topology cases. Hulls passed four with one
ignored. Rust still supplies the World, marks, backing storage
and the transaction. Coverage remains partial.

A separate automatic query mutation changed `i=i-1` to `i=i-0`
in heap construction. I stopped that nonprogressing Wasm replay
after more than 220 seconds. This is a timeout even though the
sweep driver treats process termination as refusal. The first
retry observer also used the wrong width for KinematicTarget.active
and Rust reported E0308, “expected u32, found u8”. With u32,
637 vectors were recorded. The first two retry replays failed
the Lean cutpoint check in p3_tb_retry at 3735/5364 and 3736/5366
certified sites. Neither build counted as passed.

The historical overlap-only joined build completed after the
family projection. Its production matches b69ef48663. Its direct
clients predate the additional span equality case. The pinned record in shared/overlaps-joined.json
covers all 14 groups, 4,394 approved and 1,788 residual sites
per target, 113 tests in 37 shared modules and 104 contact-limit
calls. Of 19 contact edits, 15 were rejected and four equivalent
edits were documented. Five of 40 records were imported in the
separate module experiment.

A second automatic query change stalled heap extraction at
`end=end-0`. I stopped the Wasm process after more than 180 seconds
and count it as a timeout. Both heap phases now have counted-loop
candidates in the retry projection. Extracting each scan in the
retry replay into a helper with its own slice allowed verification
to proceed. All 637 vectors passed Wasm and the three test arms.

The isolated Terrain, Search and Drift checks passed on the
expansion projection. Its inventory validates 9,477 three-arm
cases across all 14 groups.

## Ledger mutation review

The previous ledger sweep rejected 140 of 150 edits, timed out
twice and accepted eight. Three equivalent changes refer to that
revision in shared/mutation-survivors.tsv. The new client inserts
descending subshape keys and checks prior insertion in ascending
order. The implementation bounds the binary searches by 32 probes
for u32 indices, and the scan by the remaining rows. Five tests
passed on all arms and on Wasm. Both targets approved 33 sites
with five residuals. All seven separate rechecks failed as intended,
including both zero increments. The results are in
shared/ledger.sweep.json.

## Automatic sweeps and retry runs

The changed-path suite refused 34 of 35 edits. The remaining
guard already checks the length available for a full path.
All 38 solver-row edits were refused.

The previous query sweep at 4643e13fa4 tried 150 edits. I count
135 refusals, 12 survivors and three timeouts, including the
two interrupted heap loops and a 600 second timeout at line
75 for the inclusive binary-search guard. Six equivalent changes
are explained in broad/mutation-survivors.tsv. The other six
motivated direct cursor, heap, pair limit and short relist tests.

The first 637-case mutation run accepted `heap_member` and printed
`p3_fault_9_probe_broad 637` followed by `RuntimeError: unexpected
exit status`. It replaces the new bounded search's `lo=mid+1`
with `lo=mid+0`. The first right step still excludes every possible
match through mid, because mid was strictly smaller. After that
step the remaining candidates occupy (lo,hi), with the lower of
the two central positions probed for even sizes. Each comparison
at least halves the number of untested candidates. The largest
u32 length therefore still needs at most 32 probes for a hit.
A miss can repeat, but the loop returns false after 32 probes.
The new skip-by-two control can actually omit a match. I stopped
a second intermediate mutation run containing the original edit
with `KeyboardInterrupt` after the native comparison. Neither run
is counted as a complete mutation pass.

The kernel check refused 40 of 41 automated edits, with no timeouts.
The remaining edit changes an initializer overwritten on both branches
before it can be read. The ordinary, window and explicit source clients
check registration state, a recursive call and release after an error.

## Broad retry, neighbor and query results

The local mirror still pointed at aa4e82d684 on December 16 at
03:43 UTC. The 459 provider sources and update 7 were unchanged.
Inventory checks 9,545 three-arm tests across 14 group reports.
This includes fresh downstream checks of Terrain (837), Search
(1,228) and Drift (480) with the bounded adjacency search.

Broad matched all 673 vectors on native, Wasm and all three test
builds. Both targets passed Lean with 3,341 approved sites and
1,339 residual. All 26 adapter bypasses changed outputs. All 198
targeted edits were refused, including the six query controls added
after the earlier sweep. The first bypass run failed at probe.rs
536:47 with `called Result::unwrap() on an Err value:
Invalid("nonfinite scalar")`. The observer now records setup failures
for the affected rows. The full rerun used identical stock vectors.

The earlier adjacent sweep refused 66 of 75 edits with two timeouts.
The bounded search and removal tests rejected seven follow-up edits
including the stalled loops, both key shifts at each endpoint and
the reversed copy index. Four equivalent edits are in the ledger.
The direct adjacent suite passed four tests and both Lean checks.

The query measurement in broad/query-bench.json compares two native
K implementations. Across seven alternating pairs the median for
512 queries fell from 18,609,056 to 397,708 ns with the same visits
and checksum. Both process peak medians were 20,135,936 bytes.
I reproduced both production digests in a scratch copy. An earlier
attempt to reverse the join by text substitution hit AssertionError
because the join changes arena visibility. The reproduction uses
the original files and the ordinary join instead.

The same native library passed all 11 overlap tests, 10 refresh
tests and 10 topology tests including the originally ignored cases
selected by the Broad projection. The Hulls dependent passed four
with one ignored. The projection still uses Rust for the transaction
surrounding the K calls. This run leaves the coverage rungs unchanged.

The first shared mesh view sweep refused 106 of 143 edits. A new
directory fixture distinguishes counts, a displaced cluster, the
last incidence offset and an incomplete loan. It also verifies all
fields of an invalid view and the one-word preconditions. The
expanded follow-up refused 38 of 39 edits, including alternate
operator positions on the original lines. At equal first and end
positions the incident list is empty, so the remaining change from
greater to greater-or-equal is equivalent. The ledger also covers
six redundant header and extent checks in the original run. All
five tests and all three guard checks passed, with 49 approved and
nine residual sites for each target.

The first batch group sweep refused 131 of 132 edits. The remaining
change treated five words as a complete six-word entry. Reading a
second group from eleven words now catches it. The three direct
tests and three guard checks passed with 25 approved and zero
residual sites on each target. Neither sweep timed out.

## Cold cursor

The observer added 24 traces with 23 operations each. Broad matched
697 vectors on Wasm, optimized native, sanitized native, Pilot and
the Rust projection. On both targets Lean approved 3,348 sites and
left 1,347 residual checks. All 229 targeted changes were refused.
All 28 projection bypasses changed outputs. Suppressing either the
cold lookup or its reset changed each of the 24 new traces.

The first inventory run after installing this source stopped with
`AssertionError: No matching group verification for terrain`.
The provider closure now includes the K cold cursor. Reports for
the previous production digest do not certify this change.

The fresh Terrain, Search and Drift runs passed 837, 1,228 and
480 vectors respectively on Wasm and the three test configurations.
Both targets verified. The inventory accepted 9,569 cases across
the 14 groups. All 31 selected original Broad tests and four
Hulls tests passed, with one ignored in Hulls.

The neighbor sweep refused 27 of 28 automatic edits. The extra
scratch slot is unused. The earlier incidence sweep refused 138
of 145, with no timeouts. Four equivalent changes are in the
ledger. The subtraction changed to addition can overflow for a
very large loan, even though all ordinary call sites have six
words available. Two other survivors change the sentinel on
allocation failure. These three remain open for direct tests.

The shared overlap sweep refused 40 of 43 edits. An exact lookup
must reject a match on only one endpoint. The new one-sided cases
reject the changed conjunction. Two unused mark values on the
all-pairs callback are equivalent. All three tests passed, with
12 approved and no residual sites on both targets.

The shared pack store sweep refused 55 of 67 edits. The new
four-lane test refuses all twelve remaining changes. It checks
both orientations of a missing endpoint, refresh on prepare,
retained slop on the other passes and four independent normal
visits. The four direct tests passed on all arms and Wasm. Both
Lean checks approved 738 sites with 143 residual. The shared events
sweep refused all 41 edits. None of the three sweeps timed out.

A replay of joint marks with four loops in one function failed
the Wasm Lean gate (4,003 of 5,776 sites certified). The diagnostic
was `replay.p3_tb_marked (function 735), declared on K line 10104:
Lean cutpoint check failed. Function not proved. See loops on K
lines 10116, 10120, 10134, 10136.` Loading a sample array and
checking a returned prefix in separate helpers resolved this.
The 833-case replay passed Wasm and all three test builds.

The workspace sweep refused 76 of 77 edits. With no change in length,
the reserve and shrink branches both leave the slots unchanged
and return zero. No edit timed out.

The first joint directory mutation run accepted `joint_changes`
on all 793 vectors. The log ended with `p3_fault_8_probe_broad
793` and `RuntimeError: unexpected exit status`. Permitting a
repeated marked index spent three events in a two-event loan and
still returned refusal. A new check submits the same repeated
index to the known directory, where no event is requested.

The December 16 sync at 04:24 UTC found the upstream port still
at aa4e82d684 with unchanged compiler notes and vendor files.
Shared links refused all 65 edits. Feature keys refused 65 of 67.
One changed the pivot and kept a shrinking half-open interval. I
interrupted a stalled Wasm process after the other changed the
lower-bound advance from i+1 to i+0 (164 seconds in the sweep log).
The harness counted the interruption as a refusal. The evidence
records it as a timeout. The new 32-probe bound covers a u32
length. The same zero advance now exits and fails the replay.
All three direct tests passed with seven approved sites and no
residual on both targets.

The first 833-vector joint run reached the same masked duplicate
as the 793-vector run (`p3_fault_8_probe_broad 833`, unexpected
exit status). The first 989-vector native build reported E0308 at
broadphase.rs 351 and 358, expected P3DirtyWalk, found &P3DirtyWalk.
The generated binding accepts the 12-byte record by value. Both
corrections are in the next projection.

The joint directory pass matched 793 Rust, native, three-arm and
Wasm cases. Lean approved 3,390 sites on each target with 1,361
residual. All 257 targeted edits were refused. All 30 bypasses
changed answers, including 31 differences each for known and live
reads. The original Broad suites passed 11 tree, 10 refresh and
10 topology tests. Hulls passed four with one ignored. Terrain,
Search and Drift verified their vectors again. Inventory counted
9,665 tests and the coverage rungs stayed unchanged.

The first repair audit reported [LSR0002] expected parameter name,
found `out` at K line 9024. Renaming the output parameter to
result allowed all 1,149 Wasm cases to run and pass.

The expanded Broad run matched 989 vectors on all three arms, Wasm
and the native projection. Both Lean targets approved 3,412 sites
with 1,385 residual. All 314 targeted edits were rejected. All 34
adapter bypasses changed output. The 11 tree, 10 refresh and 10
topology tests passed, along with four Hulls tests and one ignored.
Terrain, Search and Drift verified their vectors. Inventory passed
with 9,861 tests.

Of seven survivors in the earlier incidence sweep, four preserve
the answer as recorded in broad/mutation-survivors.tsv. Two returned
the wrong status after an allocation failure. A changed subtraction
could overflow on a large loan. New allocation and extent checks
rejected incidence_push, incidence_commit and incidence_span.
The old sweep remains a record of its original source.

The first full repair test build printed [LSR0107] unknown method
`take` for this receiver twice for the record slice. The fixture
now lends an array of exactly two shape records. All 1,149 cases
matched natively and on the three test arms and Wasm.

The first standalone support fixture failed at probe.rs 1000 with
`Capacity { field: "max_entity_slots", required: 1, limit: 0 }`.
Its test World had no configured slots. The fixture now sets a
64-slot limit before the first refresh.

The shared feedback sweep rejected 33 of 37 edits with no timeouts.
Changing one component at a time, copying six whole paths and
using a 12-word destination for a two-path prefix now reject the
four survivors. Both constants on the prefix check line were
retested. All five follow-up edits failed the replay. The three
control tests passed on all arms and Wasm. Both Lean checks
approved 18 sites with four residual.

With population and slot admission in K, 1,085 Broad cases passed
on all three arms, Wasm and native. Both Lean checks approved 3,420
sites and left 1,387 residual. All 339 targeted changes were refused.
All 36 native bypasses changed results. Bypassing retirement changed
107 vectors and bypassing installation changed 181. The 11 tree,
10 refresh and 10 topology cases passed. Hulls passed four with one
ignored. Terrain, Search and Drift verified again and inventory
counted 9,957 tests.

The first 1,213-case support audit failed with LSR0109 (expected
constructor field root), LSR0105 (expected u64, found u32) and
LSR1003 (P3SupportRow.indexed needs a fixed-width numeric type or
ordinary numeric record). I put the fields in declaration order
and passed flags in u32 cells at the slice boundary.

All 56 shared visitor mutations were refused without timeouts.
The work-list sweep reported 79 refusals and one surviving pivot.
The recorded counts correct this to 78 refusals, one timeout
and one equivalent edit. I interrupted the stalled Wasm instance
after its lower-bound mutation advanced by zero. The log records
170 seconds. A 32-probe version in scratch rejected the same
mutation with `1 !== 0` and passed three direct tests on all arms
and Wasm, with five approved and two residual sites per target.
The bounded version still needs verification in the full Broad join.

The 1,149-case mutation run accepted repair_owner. The log ended
with `p3_fault_9_probe_broad 1149` and an unexpected exit status.
The present child had root zero, the same value as the placeholder
for the absent row. The added guard pairs root 42 with an absent
row containing 77. Only 42 may join the two shape indices.

The first support bypass run printed `P3_FAULT=owner` followed by
`broadphase.rs:887:42: index out of bounds: the len is 0 but the
index is 0`. The observer had requested a wake for a root that the
bypass kept out of the index. The observer now schedules only
installed roots and records missing slots explicitly. The stock
1,213 answers were unchanged. The next 1,213-case build passed
all three arms, Wasm, native and all 40 bypass checks. I interrupted
the mutation phase because its staged replay predated the repair
guard. The expanded 1,383-case replay with the guard matched the
native projection. An independent pass rejected all 66 new repair,
support and indexed-column mutations.

Publication rejected 79 of 79 edits and the shared solver tables
rejected 96 of 97. Neither timed out. The remaining edit counted
eleven words per row. With 22 words there is only one complete
twelve-word row. The new case rejects a source reference to row
one in this loan and caught the mutation. Three direct tests passed
on all arms and Wasm. Lean approved 35 sites with five residual
on each target.

The combined repair, support, work-list and input projection passed
1,383 Rust vectors on all three arms, Wasm and native. Lean approved
3,503 sites with 1,440 residual per target. All 405 targeted edits
were refused. All 42 adapter bypasses changed results. Bypassing
the column value comparison changed 41 answers and bypassing
unchanged changed two. This build includes the 32-probe work-list
search. All 46 shared discovery edits were refused with no timeout.

The original suites passed 11 tree, 10 refresh and 10 topology
tests. Hulls passed four tests with one ignored. Terrain, Search
and Drift verified with the new source. Inventory counted 10,255
tests with no rung changes.

At 05:04 UTC on December 16 the mirror remained at aa4e82d684.
The compiler notes were unchanged. All 459 vendored files matched
their sources. The shared search callback refused all 28 edits.
Flights refused 93 of 101. Five survivors read unused plane
references. The new test stores invalid references in each unused
slot and now rejects all five. The remaining three edits at equal
flight limits are equivalent. Neither sweep timed out. The four
flight tests passed on the three arms and Wasm, with 19 approved
and two residual sites per Lean target.

A known-directory mutation changed the binary search advance to
zero. I interrupted the stalled Wasm instance. The runner reported
71 refusals out of 73. The corrected sweep counts 70 refusals and
one timeout of 161 seconds. A pivot change is equivalent on this
original unbounded loop. The other survivor shifted an insertion
at n+j instead of n-j. A scratch rebuild bounded the search to 32
probes and inserted a fourth row before all three existing rows.
Both the stalled and incorrectly shifting edits now fail replay
with `1 !== 0`. Three direct tests passed on all arms and Wasm with
19 approved and no residual sites on either target.

The 1,415-case query and rebuild run passed native, Wasm and all
three arms. Both Lean targets approved 3,509 sites with 1,445
residual. All 420 targeted edits were refused and all 44 native
bypasses changed answers. The original 11 tree, 10 refresh and
10 topology tests passed. Hulls passed four with one ignored.
Terrain, Search and Drift verified again. Inventory passed with
10,287 tests. The rungs are unchanged.

The first typed tree check reported LSR0105 at line 8005,
`argument s of p3_tree_branch: expected SlabView[P3TreeSlot],
found Slice[P3TreeSlot]`. I passed the individual slot where
only one row was needed and kept the edit loan for operations
on several rows. The release build and binding generation passed.
I interrupted the first Wasm audit after finding a nonadvancing
cursor in p3_tree_relist. That loop still compared a 64-bit end
marker with 0xffffffff. The log ended with `RuntimeError: unexpected
exit status`. Changing the comparison to the full sentinel allowed
all 1,511 vectors to pass the Wasm audit.

One of the 85 Fields mutations survived. Publishing a revised
grid directory incorrectly left the previous pair marked cold.
The revised test visits a pair, publishes again, observes the
cleared flag and repeats the same pair before beginning another
revision. The survivor now fails with exit 1. Three Fields tests
passed on all three arms and Wasm. All three invalid inputs were
refused. Both Lean targets approved 14 sites with one residual.

## Saved pairs and tree boundaries

All 1,511 Broad vectors passed on the three arms, Wasm and
native bindings. The 96 new cases exercise saved pair refresh.
All 442 targeted mutations were rejected and 46 native bypasses
changed results. Both Lean targets approved 3,520 sites with
1,446 residual. The original suites passed all 11 tree, 10 refresh
and 10 topology tests. Hulls passed four with one ignored.
Terrain, Search and Drift verified again. Inventory passed with
10,383 tests. Retaining live roots still requires provider support.

The separate tree mutation run stopped after 60 refusals at
`[LSR0105] integer literal 18446744073709551615 does not fit u32`.
The replacement for the parent link needed an explicit u64 type.
The next focused check showed that node_stop survived (`1511`).
I added a check for 0xfffffffffffffffe, a malformed cursor that
must be refused even though it differs from the sentinel by one.

The first direct wide-link run cycled while testing a slot index
divided by three and then while testing the replacement of a leaf
link with zero. Both scratch runs were interrupted, the first at 54
seconds. These interruptions do not count as rejections. I moved
direct link checks ahead of traversal. The next focused run rejected
22 node and link edits. The complete rerun rejected all 449 edits.
All 1,511 vectors passed on native bindings, optimized K, sanitized K,
Pilot and Wasm. Each of 46 native bypasses changed results. The two
Lean targets each approved 3,485 sites with 1,369 residual. The old
packed representation had 112 more checked sites overall. The tree,
refresh and topology suites passed 11, 10 and 10 tests respectively.
Hulls passed four with one ignored. Terrain, Search and Drift verified
again. The new tree still borrows its persistent backing arrays.

An isolated rerun of the shared graph stopped during pack_store
with `FileNotFoundError: rotation/join` because my scratch copy
lacked the rotation source link. No aggregate pass from that run.
The initial prediction sweep rejected 66 of 86, with no timeouts.
It missed edits in the point reduction, endpoint comparisons, finite
guards and angular trace. This remains a partial source file.

## Sync with 9103dc16d5

These totals include the Geometry and Mesh lane tables merged on
December 16. Mesh now has partial rung 2 evidence. Nine more test
files have rung 1 replays. Inventory from before this merge is
historical until the provider closures are checked again. The
compiler remains 3214567e. The 517 vendored files include 83 changes.
The upstream blank line at the end of core/shared/fields.lsrk was
preserved. The updated min and max refer to GM_RIGHT_TIE. The
first joined verification and Broad audit both failed with LSR0102
`unknown identifier GM_RIGHT_TIE`. Including the provider constant
from math/shared/lerp.lsrk fixed the omission.

With the pre-merge dependencies the 64-bit cache passed 1,511
vectors on all three arms, native and Wasm. It rejected 461
targeted edits. The native checks detected all 46 bypasses. Both
Lean targets approved 3,499 sites with 1,359 residual. The tree,
refresh and topology suites passed 11, 10 and 10 respectively.
Hulls passed four with one ignored. These are staging results.

The first persistent owner failed with `unsupported persistent
local __ko14_P3ResidentTree_state_walk`. I separated the cursor
fields. The first replay used the reserved name out and got
LSR0002. After renaming it the native owner matched all 1,511
rows and the portable replay passed all arms and Wasm. I stopped
the superseded sweep after 168 targeted refusals. Terrain, Search
and Drift had each reported `LSR0102 unknown K function
p3_tree_store`. Terrain's path writer needs this exported helper.
Restoring it allowed all three to pass on the earlier closure.

The new scratch join includes the three Mesh exchange modules,
the Geometry and Mesh groups and the staged persistent tree. It
passed Lean for native64 and wasm32, with 4,791 approved and 1,950
residual on each. Native C and release Wasm built. The first
rotation recheck failed at the scratch partition assertion
`rotation/friction.lsrk` because that group was a symlink.

The new source patch, segment and batch checks passed three direct
tests on the three arms and Wasm. Lean approved 30 sites and left 13
residual on both targets. The shared rerun started before the new math
constant had been imported. Its pack_store test entry was rejected
with LSR0102 `unknown identifier GM_RIGHT_TIE`. That run stopped at
the pack client. The isolated group recheck has since passed Packs.

## Persistent tree and merged group inventory

The new tree passed 1,511 vectors against Rust, the native projection,
all three test arms and release Wasm. The checks refused 482 targeted
edits and detected all 46 projection bypasses. Both Lean targets
approved 3,623 sites and left 1,437 residual. The original tree,
refresh and topology suites passed 11, 10 and 10 cases respectively.
Hulls passed four with one ignored. The native owner holds three
typed arenas between calls. Test accounting measures initialized
capacity only. The earlier word-array timing and mutation reports
belong to their original source digests.

The new inventory checks 10,392 three-arm tests across 14 groups.
It checks the native tree source separately from the portable join.
The rotation recheck passed 634 vectors and 11 targeted edits in
its isolated workspace. The direct Shared rerun is separate.

In seven alternating samples of 512 single-hit queries over 4,096
leaves, the native owner median was 355,558 ns versus 223,150 ns
with the earlier packed array. Both made 25,088 visits and returned
the same checksum. Both median process peaks were 19,927,040 bytes.
The owner is slower on this host. The measurement includes changes
to indices, layout and providers. It cannot isolate dispatch cost.

The first expanded prediction sample failed the ordered-subsequence
assertion. A torque input had replaced an old vector. I kept the
original and added a new input. The first attempt to repeat two
stride faults changed the digit in the identifier instead. The
compiler reported LSR0102 for p4_mesh_vec and p2_mesh_vec. I
corrected the edits to change the multiplication. The focused replay
refused 21 prediction edits covering all 20 initial survivors and
both signs of the two additions in the trace. It also refused ten
edits in the staged wake and bound operation.

## Shared rerun and next Broad probes

After the math import fix, the isolated shared rerun passed 122
tests across 38 modules on optimized native, sanitized native,
Pilot and release Wasm. The test clients rejected 122 precondition
violations and three changes to allocation failure handling. The sum
of Lean counts over these separate clients was 1,377 approved and
276 residual on each target. This sum counts reused providers more
than once. The recorded file digests, pack join and search join all
match this checkout. Geometry also compiled its native integration
library with P3ResidentTree linked in.

The first cold cursor sweep rejected 113 of 114 edits with no timeout.
The comparison at cold.lsrk line 65 missed a buffer filled exactly to
its end. The staged replay now passes a one-element view containing
one live id. The proxy shape sample recorded 52 additional rows,
including 14 successes, two nonfinite reaches and 36 sweep refusals
with the bound and binary64 value. Wasm replay passed all 1,712
rows in the staged build.

## Bound changes

The expanded replay passed 1,660 Rust, native, three-arm and Wasm
comparisons. Coverage includes 133 bound changes, six point lists
and eight isolated endpoint comparisons. It rejected all 513 seeded
edits including the prediction retries. Native comparisons detected
all 48 bypasses. Each Lean target approved 3,624 sites with 1,437
residual. Tree, refresh and topology passed 11, 10 and 10 tests.
Hulls passed four with one ignored. Terrain, Search and Drift passed
837, 1,228 and 480 replays on this closure. Inventory passed 10,541
three-arm checks across 14 groups.

The initial prepare_origin edit went undetected in staging. Without
a target, the fallback coordinate duplicated the current pose. New
cases give the target a smaller coordinate than the current pose.
The updated sample passed 1,716 comparisons on the three test arms
and Wasm. The focused tests detected all 25 shape edits and the
cold cursor comparison that the previous sweep missed.

## Upstream 31a620780c and mutation controls

The local mirror added no physics files. All 517 vendored K files
match, and COMPILER.md still matches the Update 7 copy. The first
native shape build reported Rust E0659, ambiguous publish in
commit.rs. A uniquely named geometry binding fixed that collision
in the disposable adapter. The native build matched all 1,716 rows.
The classification probe passed 1,780 rows on the three test arms
and Wasm and rejected its 22 focused edits.

The sweep scripts still requested up to 150 edits despite the new
40-edit limit in WORKAROUNDS.md. I terminated the unfinished family
and source_views passes. The family driver exited 143. No completed
source_views table was written, so its old recorder reported
FileNotFoundError for changes.tsv. Neither interruption is a passing
sweep. The earlier prediction and cold counts came from larger
passes. Their findings are retained. Future passes use at most 40
generated faults, start with fixed Wasm answers and stop each edit
on its first failure.

The seeded cache now checks the compiler, the replay, the scripts
that select, compile and execute mutations, the production code,
and a digest of the paths and bytes of every vendored K file. The
cache control reran when the compiler pin, a provider, the runner
or the vectors changed. The unchanged control reused its result.
Older receipts lack the new keys and will run fresh.

## Revision replay and page boundary diagnosis

The 1,780-case classification replay now also matched the native
projection. The revised Terrain, Search and Drift groups passed
837, 1,228 and 480 respectively on Wasm and the three test arms
and passed verification for both targets. Seeded and integrated
checks of the new Broad revisions are still in progress.

The first game-core directory replay failed at collider_keys vector
64 with code 408. At operation 112 the removal of (6,10) left
(6,u32::MAX) as the inclusive successor on another page. The
provider's search had advanced the path and returned a local miss.
Continuing iteration at that path fixed it. Wasm then matched
1,792 rows, and all 17 focused directory edits were detected.

The native runtime imposes a limit of 2,147,483,647 elements per
contiguous arena. The earlier 4,042,322,164 block calculation
establishes the arithmetic width alone. This limits the present
tree at very large slot counts even on a machine with sufficient
memory. A three-row layout is in development.

## Shared source view boundaries

The first bounded source_views pass on 3214567e refused 34 of 40,
with six survivors and no timeout. The receipt is in
shared/source_views-before.sweep.json. Three edits leave the
result unchanged at equality. Their reasons are in
shared/mutation-survivors.tsv. Added tests for a shortened extent
inside a valid slice, a three-vertex two-face patch with an
otherwise consistent 90-word layout, and a destination one view
too short with two valid meshes. The second pass refused 37 of 40.
Only the three equivalent changes remained. No edit timed out.
The direct runner returned 1 and replayed the same nonzero result
using shared/source_views.sweep.json after matching all input hashes.

The native Broad projection matched 1,792 rows with the new
collider-key directory. The first page-accounting mutation
selector matched both 2 and 256. Including the trailing delimiter
identified the intended guard. The 605 planned edits each resolve
to a single occurrence. Execution of this layout is pending.

## Preparing root and attached shapes

Broad matched 1,716 Rust vectors through the native adapter,
all three test arms and release Wasm. Lean approved 3,650
sites with 1,441 residual per target. The runner refused
all 539 targeted edits and detected all 49 native bypasses.
The tree, refresh and topology suites passed 11, 10 and 10 with
ignored cases enabled. Physics-hulls passed four and ignored one.
Terrain, Search and Drift passed 837, 1,228 and 480 with the
updated dependency. Inventory covers 10,597 three-arm cases
across 14 groups.

## Native page probe and family sweep

The native page accounting matched all 12,295 allocation readings,
including retirement, recreation and a cleared list with retained
heap space. The first focused Wasm run printed
`p3_fault_0_probe_broad 1792` and failed the rejection check.
Changing the page formula from (index+2)/3 to (index+1)/3 moved
a row to unused space in the preceding page. A write followed by
a read could still round trip. The test now checks the first
five physical page indices as well as their contents.

On the earlier 1,660-vector snapshot the bounded family pass
refused 39 of 40 edits with zero timeouts. The survivor removes
an unreachable early stop. Every link is inserted with the
requested root and the loop runs once per link. See
broad/family-1660.sweep.json and broad/mutation-survivors.tsv.
The changed Broad join and inputs prevent reuse of that result.

## Accepted and classified revisions

Broad matched 1,780 Rust vectors through the native adapter,
all three test arms and release Wasm. Lean approved 3,654
sites with 1,441 residual per target. The runner refused
all 561 targeted edits and detected all 51 native bypasses.
The tree, refresh and topology suites passed 11, 10 and 10 with
ignored cases enabled. Physics-hulls passed four and ignored one.
Terrain, Search and Drift passed 837, 1,228 and 480 with the
updated dependency. Inventory covers 10,661 three-arm cases
across 14 groups.

## Directory changes and child ownership

The new three-row layout refused all 27 focused edits after the
page-number test was added. Its 1,792 vectors passed release Wasm
and all three test arms. The first child-list prototype also passed
those checks and refused 24 focused edits, including a short arena
with a partly allocated directory.

The native adapter matched the unmodified Rust vectors before the
child-list bypass run failed. In that run `P3_FAULT=retire_proxy`
left an existing child installed. The second installation was
refused and the observer stopped at
`assertion failed: ok || std::env::var("P3_FAULT").as_deref() == Ok("drop_child")`.
No refusal credit was taken. The owner now returns a distinct
duplicate status. The fault harness recognizes it only when
retirement or removal was deliberately bypassed, and still requires
different vector answers. The normal adapter requires success.
The rerun detected all 54 bypasses, including both retirement and
child removal. See the persistent child list results below.

## Collider directory

Broad matched 1,792 Rust vectors through the native adapter,
all three test arms and release Wasm. Lean approved 3,883
sites with 1,853 residual per target. The runner refused
all 578 targeted edits and detected all 54 native bypasses.
The tree, refresh and topology suites passed 11, 10 and 10 with
ignored cases enabled. Physics-hulls passed four and ignored one.
Terrain, Search and Drift passed 837, 1,228 and 480 with the
updated dependency. Inventory covers 10,673 three-arm cases
across 14 groups.

## Bounded tree checks

The fast sweep command on the paged tree passed the unmodified
control with 100 tree vectors, including order, private state and
allocation checks. The release command keeps the full Broad vector
set for each survivor. The first tree pass is still running.

## Wide tree storage and native capacity

Broad matched 1,792 Rust vectors through the native adapter,
all three test arms and release Wasm. Lean approved 3,950
sites with 1,834 residual per target. The runner refused
all 605 targeted edits and detected all 54 native bypasses.
The tree, refresh and topology suites passed 11, 10 and 10 with
ignored cases enabled. Physics-hulls passed four and ignored one.
Terrain, Search and Drift passed 837, 1,228 and 480 with the
updated dependency. Inventory covers 10,673 three-arm cases
across 14 groups.

The native allocator probe matched 12,295 observations.
For 512 queries of the same 4,096 leaves, the median rose from
450,057 ns to 455,807 ns. Peak process memory was 19,648,512
bytes in both runs. Visit counts and output checksums matched.

The first target guard check accepted targets_key. Its output
was `p3_fault_3_probe_broad 1808` followed by
`RuntimeError: unexpected exit status`. A second capacity
refusal masked the missing index check. The changed fixture now
fits both buffers with that check disabled. All 23 focused
mutations were refused on the rerun.

## Persistent child lists

Broad matched 1,792 Rust vectors through the native adapter,
all three test arms and release Wasm. Lean approved 3,978
sites with 1,840 residual per target. The runner refused
all 629 targeted edits and detected all 54 native bypasses.
The tree, refresh and topology suites passed 11, 10 and 10 with
ignored cases enabled. Physics-hulls passed four and ignored one.
Terrain, Search and Drift passed 837, 1,228 and 480 with the
updated dependency. Inventory covers 10,673 three-arm cases
across 14 groups.

The local integration mirror remained at 31a620780c on the
08:23 UTC December 16 merge. All 517 provider files were byte
identical and Update 7 was unchanged. The inventory check passed.

The additional tree sweep on the earlier layout reached the time
limit with the sibling comparison inverted during removal. The
next projection has a separate two-leaf test which refused the
same edit before reusing either free node. A second change forced
both even and odd writes to the even half. A new test inspects
the backing fields before the first traversal. Neither stalled
run counts as a refusal.

## Incidence replay bring-up

Rust recorded 1,860 cases including the previous 1,848 unchanged.
The first Wasm build of the new observer failed at replay.lsrk
line 12484 with `[LSR0002] expected binding name` for `out`.
The next reported `[LSR0105] integer literal 18446744073709551615
does not fit u32` and the same diagnostic for 12884901889.
Both observer constants now specify u64. These failed builds
supply no differential evidence.

After the observer fixes, the incidence check matched 1,860
release Wasm and three-arm rows, checked 12,295 allocator
observations and refused 35 focused edits. The last edit forced
both node writes to the even half. It was rejected at the field
check before traversal.

The native observer then stopped at contact_world.rs lines
397–399. The diagnostic was `error[E0271]: expected Filter
to be an iterator that yields &_, but it yields ManifoldKey`.
The source client also compiles for 2D. The 3D projection now
takes a scratch copy, retains the same filter and consumes
owned keys directly. The provider file and tests are untouched.
