# Grid integration report

Keep shipping Rust. The five native module replacements work together
with the geometry helpers and placement owner. The rest of the solver
still runs in Rust. The [assignment list](GROUPS.tsv) retains all twelve
published groups and 22 distinct paths. Geometry and place are lead-owned.
Tracks and sizing are staffed. No shared grid type changed.

| Highest rung | Source files | Test files |
|---|---|---|
| 3 | 5 complete, 2,635 lines | 2 replayed, 128 lines |
| 2 | 2 partial, 1,570 lines | 0 |
| 1 | 0 | 0 |
| 0 | 9 untouched, 8,482 lines | 4 untouched, 2,911 lines |

See [coverage](coverage.csv) for the source paths and [the study](research.md)
for raw pairs, memory, error output and ownership boundaries.

## Checks

The combined adapter installs named lines, style, repeat, tracks, sizing,
fourteen geometry helpers and the placement line, extent, occupancy and
bounded scan operations. The original 65 grid tests passed including
the normally ignored case. Block passed 192 and ignored 21. A separate
ignored cancellation case passed. The ignored incremental reuse test
failed on uncached seed 1 with identical Rust and adapter tree dumps.

* The production build passed the direct imports of all 30 shared records
  and 198 fields. The joined archive had 1,558 approved and 652 residual
  sites. The frozen schema hash is checked by every build.
* Names covers 594 recorded operations, 64 owner cycles, 21 adapter
  probes, 23,800 additional native comparisons and 127 Wasm identifiers.
* Geometry passed 10,360 comparisons on optimized native, forced
  sanitizers, Pilot and Wasm. The 449 retained style cases are rechecked
  against the pinned Rust source. All 45 fixed mutations failed.
* Placement passed 401 comparisons, 174 native owner sequences, 227
  portable Wasm comparisons and 25 fixed mutation checks.
* The staged tracks check passed 7,480 vectors in 219 tests with 63
  rejected changes. Sizing passed 76 tests including 64 axes with
  3,885 steps and 8 width sequences. It rejected 48 changes.
* [Supplemental mutations](oracle/mutation-sample.tsv) found 75 rejected
  faults and one [equivalent change](mutation-survivors.tsv).
* [Staffed file samples](oracle/provider-mutation-sample.tsv) rejected
  all 60 changes. Extended replays passed 222 tracks and 90 sizing tests,
  plus 124 spread transactions and 96 sizing owner sequences.
* The repository check passed 22 cap tests, issue format and 1,364
  references after e1c90be60.

## Next integration

Continue with placement ordering and coverage, then integrate the geometry
constructors with the frame and API projections. Recheck the joined
workload when that boundary changes. The handoffs are documented in
[LEAD-NOTES.md](LEAD-NOTES.md). The first published assignments remain
fixed.

## Outstanding work

* Placement still needs ordering, child collection, group selection,
  cursor state and coverage. Geometry constructors and tree traversal
  use borrowed inputs in replay. The frame still calls Rust for those
  bodies. Position, lanes, support, lane_updates, patch, simple and frame
  have open assignments. Whole-crate rung 3 remains open.
* The Wasm runtime lacks LaserArena. The names table and placement
  storage remain native. Tracks and sizing use bounded storage in their
  Wasm harnesses. Update 2 fixed the tiny-arena bug. The regression check
  now requires refusal on all three arms.
* Both standalone group joins missed LuResult and LuWide. On macOS
  the tracks harvest needed thin LTO. Sizing reused an earlier generated
  library and reported missing GdSizing symbols. Isolating that exact
  sizing overlay restored 65 grid and 192 block passes with 21 ignored.
  See the staged fixes
  and exact requests in [LEAD-NOTES.md](LEAD-NOTES.md).
* The generated owner handle lacks the original map's cross-thread
  traits. The adapter has bounded slice lengths and cannot transport
  every private allocation failure. Record calls and owners still
  require a source join.
* The joined solve took 26.29% longer at the median of 15 matched pairs.
  Ranks 4 and 12 were +15.75% and +33.77%. Median peak process RSS was
  3,817,472 bytes for Rust and 3,833,856 for K. No parity claim.

The lane brief excludes reviewers and remote commands. No panel ran.
