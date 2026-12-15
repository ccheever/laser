# Grid lead handoff

The shared schema and all 22 assignments are frozen in the grid
[plan](PLAN.md) and [assignment list](GROUPS.tsv). The first group is
complete for native named lines. The full solver remains open at the
last local integration merge, 4c2a6677. Retain shipping Rust.

| Highest evidence | Source files | Test files |
|---|---|---|
| Rung 3 | 1 complete, named_lines.rs, 717 lines | 0 |
| Rung 2 | 0 | 1 partial, repeated_lines.rs, 70 lines |
| Rung 1 | 0 | 0 |
| No rung | 15 untouched, 11,970 lines | 5 untouched, 2,969 lines |

The native owner build has 255 approved and 171 residual Lean sites.
The standalone join with the unchanged layout API core and units has
422 approved and 203 residual. The 42 K checks passed on optimized native,
sanitizers with forced checks and Pilot. They cover 594 recorded operations
and two private refusal cases. All 14 mutations failed the designated
tests. One native import test, 64 lifecycle sequences, 21 adapter probes
and 23,800 additional native comparisons passed. Wasm passed 127 identifiers.

The grid suite passed 65 tests including the ignored checkpoint. The
dependent block suite passed 192 with 21 ignored, including a passing
named placement edit. Only named_lines.rs was replaced. The timing
comparison has 15 pairs each for repeat parsing and a block edit.
Both ranges cross zero. See [evidence](evidence.json) and [research](research.md).

## Remaining work and blockers

* The other groups have no implementations in this checkout yet.
  Geometry, tracks and place must provide repeat counts. Sizing, position,
  lanes, support, lane_updates, patch, simple and frame need their own
  solver bodies and tests before whole-grid integration. Width inputs in
  repeated_lines.rs still exercise Rust auto_repeat_count. No test file
  is claimed fully replayed.
* Wasm lacks LaserArena. A freestanding build fails even for one push.
  Native code and Pilot disagree on a two-byte arena budget. K now
  enforces key capacity independently. The failure cases are preserved
  in oracle/wasm-arena.lsrk and oracle/arena-limit.lsrk.
* The adapter is synchronous. The generated owner handle does not retain
  the original map's Send and Sync traits. Its slice lengths are bounded.
  Record calls and owner builds still require a source join. These limits
  and the noisy timing results preclude adoption.

No panel or independent review ran under the lane's reviewer exclusion.

## Repository check

The first checkout passed. After merging 8aaef0b2, npm run check reported
`ERROR examples/exact3/plan/schema/digest.lsrk:1: malformed LLP target: 'LLP 1248 D4 (Exact3)'`.
The coordinator's next update corrected the reference. The rerun at
4c2a6677 passed all 22 cap tests, issue format and 1,052 reference checks.
