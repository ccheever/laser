# Spatial physics lead

Rotation has rung 2 evidence for its five files. The whole crate is
blocked at integration. The lead branch is lane/game-physics-3d-lead.
The files are under laser/examples/exact3/game/physics/3d.

| Highest evidence in this checkout | Files | Rust lines |
|---|---:|---:|
| 2, complete source | 2 | 367 |
| 2, replayed tests | 3 | 555 |
| 1 only | 0 | 0 |
| 3 or 4 | 0 | 0 |
| No evidence here, assigned to other groups | 106 | 34,564 |
| Total | 111 | 35,486 |

The 14 groups in GROUPS.tsv are in dependency order. The partition check
confirmed every Rust path once and the frozen types.lsrk digest. Only
rotation belongs to the lead coverage.csv. The other 13 groups retain
their own files and ledgers. No stand-in or Rust algorithm fills a
rotation entry. The generated mirror uses a numeric axis tag. K decides
the tag, owns the solve and carries unrounded momentum across the step.

## Evidence

* Both targets passed Lean, 241 of 241 sites approved on each. One
  separate integer-record import test passed.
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
* The repository gate passed, including 22 policy tests. The suite
  stages were run separately. The complete check returns failure when
  either Cargo suite fails, even for matching failures.

## Remaining blockers

The original and adapted 3D suites both passed 459, failed 2 and ignored
165. All 16 rotation tests passed, including all eight integration
scenarios. Physics-hulls passed 4 and ignored 1 in both runs. Names,
statuses and assertion text matched after removing thread IDs. The
native object used for integration is byte-identical to the final one.
Only the proof count comment differs in the generated bindings.

1. the_earlier_builds_hull_save_continues_each_tick failed at
   shared/durable_save.rs:132 with “this build writes the earlier bytes”.
   Actual length 5318, expected 5733. Byte 1788 is 2 versus 0.
2. saved_worlds_continue_with_the_pinned_observations failed at
   observe.rs:553 with “generated-4: loaded boundary”. Actual length
   5143, expected 5544. Byte 882 is 2 versus 0.
3. Whole-crate K ownership needs the convex, mesh, geometry, bodies,
   broad, terrain, rows, packs, search, drift, solver, commit and step
   groups. Terrain still needs provider hooks and bindings. The current
   sources window implementation and schema are vendored unchanged.

For both assertions the pin's compact_save on the original fixture
produces exactly the actual bytes. The stock test requires identical
storage tags and bytes. Upstream must reconcile the fixture contract
and compressor before rung 3 can pass. The fixtures were left untouched.
See evidence.json for failed outputs and commands, research.md for the
limits of the samples and BLOCKERS.md in the lane root for reproducers.
