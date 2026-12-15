# Spatial physics lead

Rotation, convex geometry, volume moments, scalar rows and pack execution have rung 2 evidence. The whole crate is
blocked at integration. The lead branch is lane/game-physics-3d-lead.
The files are under laser/examples/exact3/game/physics/3d.

| Highest evidence in this checkout | Files | Rust lines |
|---|---:|---:|
| 2, complete source | 9 | 3,173 |
| 2, replayed tests | 3 | 555 |
| 1, partial source | 13 | 4,944 |
| 3 or 4 | 0 | 0 |
| 1, replayed test files | 10 | 2,522 |
| 0, remaining and unclaimed | 76 | 24,292 |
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
  elapsed times were 6.11 ms Rust and 5.33 ms K. Median process peak
  memory was 21,045,248 bytes each. The shared host produced wide
  spreads. This is a baseline for one operation.
* The repository gate passed, including 22 policy tests. The five-group check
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
   groups. The 301 vendored K files include ten physics-sources files.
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
packs are partial. Terrain is in progress. Five groups remain open. No additional group directory was present at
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
detected. The native replay of this extension is pending. The normal
group check still builds each mutation independently.
