# Spatial physics lead

Rotation has rung 2 evidence for its five files. The whole crate is
blocked at integration. The lead branch is lane/game-physics-3d-lead.
The files are under laser/examples/exact3/game/physics/3d.

| Highest evidence in this checkout | Files | Rust lines |
|---|---:|---:|
| 2, complete source | 2 | 367 |
| 2, replayed tests | 3 | 555 |
| 1, partial mesh and convex source | 4 | 2,186 |
| 3 or 4 | 0 | 0 |
| 1, replayed mesh seal and face preference tests | 2 | 327 |
| Mesh tests under evaluation | 5 | 2,626 |
| Other convex tests and unclaimed groups | 95 | 29,425 |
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
  elapsed times were 8.71 ms Rust and 8.78 ms K. Median process peak
  memory was 20,979,712 bytes each. The shared host produced wide
  spreads. This is a baseline for one operation.
* The repository gate passed, including 22 policy tests. The latest full rotation
  run used compiler 2f0700f0 throughout. The complete check returns failure when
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
3. Whole-crate K ownership needs the convex, mesh, geometry, bodies,
   broad, terrain, rows, packs, search, drift, solver, commit and step
   groups. The 288 vendored K files include ten physics-sources files.
   Neither rotation nor mesh uses a provider stand-in.

For both assertions the pin's compact_save on the original fixture
produces exactly the actual bytes. The stock test requires identical
storage tags and bytes. Upstream must reconcile the fixture contract
and compressor before rung 3 can pass. The fixtures were left untouched.
See rotation/evidence.json for failed outputs and commands, research.md for the
limits of the samples and BLOCKERS.md in the lane root for reproducers.

## Current group status

The revised steer assigns open groups to this lane in dependency order.
Rotation is done at group scope. Mesh and convex are lead. Eleven groups
remain open. No additional group directory was present at the last merge.

The joined rotation and mesh build on native and Wasm has 682 approved
sites and 431 residual checks on each. The [mesh evidence](mesh/evidence.json)
has 100 native and Wasm tables, 84 sets of feature probes and 303
three-arm tests including 210 codec checks. All 57 targeted edits and
the adapter bypass were refused. The generator agreed on 1,000,000
streams, including 332,864 valid meshes. The seal adapter passed 29
selected unit tests and 10 integration cases with four ignored. The
broader query mutation audit found four survivors and six timeouts.
Additional boundary probes and a bounded walk are in progress.

Convex sealing, saves, clipping, contact reduction, segment queries,
SAT, simplex distance and fallback have 618 cases, 56 refused mutations
and thirteen detected native adapter bypasses. A million generated hull
streams agreed with Rust. The preceding adapter build passed eight
face-preference tests, 22 geometry and authoring tests, five corpus
tests and four dependent tests. The latter two suites respectively
ignored 36 and one. The source material and mesh clipping adapters are
being expanded. No whole-group convex or mesh pass is claimed.
