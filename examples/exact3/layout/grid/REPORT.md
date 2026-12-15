# Grid integration report

Keep shipping Rust. The native overlay replaces six complete modules
and seventeen helpers in geometry. The [first published assignments](GROUPS.tsv)
still cover 22 distinct paths under twelve groups. The lead owns geometry
and place. Tracks and sizing are staffed. No shared grid type changed.

| Highest rung | Source files | Test files |
|---|---|---|
| 3 | 6 complete, 3,206 lines | 2 replayed, 126 lines |
| 2 | 1 partial, 992 lines | 0 |
| 1 | 0 | 0 |
| 0 | 9 untouched, 8,473 lines | 4 untouched, 2,907 lines |

[Coverage](coverage.csv) uses newline counts at the Rust pin. Each of
the brief's line counts was one higher. See [the study](research.md)
for the measurements, failure output and ownership boundaries.

## Checks

The adapter installs named lines, style, repeat, placement, tracks and
sizing together. The original 65 grid tests passed, including the normally
ignored case. Block passed 192 and ignored 21. An additional ignored
cancellation test passed. The ignored incremental reuse test failed on
uncached seed 1 with identical Rust and adapter tree dumps.

* All 30 shared records and 198 fields imported correctly. The joined
  archive had 1,674 sites approved by Lean and 700 residual. The native
  build passed without a Rust source checkout.
* Names passed 45 tests with 594 recorded operations, 14 fixed mutations,
  64 owner cycles, 21 adapter probes, 23,800 additional native comparisons,
  127 Wasm identifiers and a three-arm arena refusal regression.
* Geometry passed 10,372 comparisons on optimized native, forced
  sanitizers, Pilot and Wasm. The 449 retained style cases are rechecked
  against pinned Rust. The native adapter reproduced all 3,046 rows
  byte for byte. All 45 fixed mutations were rejected.
* Placement passed 472 tests, including 69 traces covering 5,492 steps
  and two allocation refusals. The native owner passed 243 sequences.
  The portable subset covers 227 Wasm cases. All 36 fixed mutations
  were rejected. In a [separate comparison](place/oracle/stress.json),
  both implementations agreed through 478,914 calls on 4,096 trees.
* Tracks covers 7,543 vectors in 225 tests and 63 fixed mutations.
  Sizing covers 76 tests including 64 axes with 3,885 steps, 8 width
  sequences and 48 fixed mutations.
* Extended checks passed 229 tracks and 91 sizing tests, 124 spread
  transactions and 96 sizing owner sequences. [Lead samples](oracle/mutation-sample.tsv)
  and [provider samples](oracle/provider-mutation-sample.tsv) rejected
  141 of 144 changes. Three were [equivalent](mutation-survivors.tsv).

The clean combined run used 737ee4492. After adding the geometry
adapter calls and one track precision case, I reran the geometry
check, both extended suites and the joined grid and block tests.
The [evidence](evidence.json) records the separate runs. Repository
checks passed all 22 cap tests, issue formatting and 1,522 references
across 271 LLP documents.

## Next integration and blockers

* Geometry constructors and the natural-height walk still require
  the frame's API projections. The Rust ratio fields are private.
  The fixture tree copy does more work than a live step permits.
  The Rust frame calls its own versions.
  Position, lanes, support, lane_updates, patch, simple and frame remain
  open. The crate has not reached rung 3 as a whole.
* Both staffed lanes now include the split unit declarations. The lead
  stages core_power before percentage in both checks, adds thin LTO for
  the tracks harvest on macOS and gives each run a separate Cargo target.
  The tracks handoff added 63 cases before its vector refresh. The root
  runner stages the missing rows by digest and compares them against
  the pinned Rust harness.
  The latest sizing owner links the shared track math and stages.
  [Lead notes](LEAD-NOTES.md) give the exact requests and decisions.
* The Wasm runtime lacks LaserArena. Names storage and placement remain
  native. Tracks and sizing use bounded storage in their Wasm harnesses.
  Cross-file record calls and owners still require joining sources.
* Owner handles lack the original cross-thread traits. The adapter has
  bounded slice lengths and cannot propagate every private allocation
  failure. It copies results into the types required by the Rust frame.
* Placement took 71.08% longer and the joined solve took 35.52% longer
  at the median of 15 pairs. Joined ranks 4 and 12 were +33.51% and
  +36.12%. Median peak process RSS was 3,866,624 bytes for Rust and
  3,948,544 for K. These measurements do not establish parity.

The lane brief excludes reviewers and remote commands. No panel ran.
