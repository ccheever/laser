# Plan values handoff

The assigned group in examples/exact3/plan/values is on lane/plan-values.
The last lead merge was 4ee27804. All four source rows reached rung 3
for the implemented portions. Shipping Rust stays in place.

| Highest rung | Files | Rust lines in those files |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 4 | 1688 |
| 4 | 0 | 0 |

The complete rows are page.rs and mismatch.rs, 310 source lines.
The partial rows are shared.rs and value.rs, 1378 source lines. These
are file sizes. Only the claimed subset runs through the K adapter.
The K store has its own direct ownership and differential checks. No
separate Rust test files are assigned. No independent review was run
under the lane's reviewer restriction.

## Blockers and disposition

* Persistent Rust loans into K cannot be expressed through the pinned
  arena and owner ABI. The public enum, ArcStr, ThinArc, Rc, borrowed
  projections and lifetime management remain Rust for Rust callers.
  The K session owns its own storage and cleanup. Allocation identities
  can change shallow hash collisions. See BLOCKERS.md for reproducers.
* Freestanding Wasm lacks LaserArena. Only the page and scalar module
  was built and run there. The full native store requires allocation.
* The wider join has eight texts cutpoint failures, reproduced without
  values. The join without texts passes this check. The lead has the
  diagnostic names in values/BLOCKERS.md. No layout change requested.
* The native record provider imports 27 records into the consumer.
  Record operations, sums and nonflat declarations still require a
  source join. No compiler or frozen file edits.
* Performance parity remains open. Median K / Rust for page, wire and
  mismatch was 1.63, 2.61 and 2.49 across 15 pairs each. See research.md
  for ranges, controls, logical memory and costs excluded. Profile the
  integrated consumer separately before considering any replacement.

## Verification

The final ./check.sh passed with both pins in evidence.json. The
native joined and imported builds each have 960 Lean-approved sites
of 1325 and 365 residuals. The wire build has 473 of 636 and 163
residuals. The native and Wasm page builds each have 158 of 213
and 55 residuals. Residual checks stay enabled.

* All 4654 Rust vectors matched across 50 tests per build on native
  optimized, ASan/UBSan and Pilot. All 32 seeded mutations failed
  the intended checks. Wasm matched 290 page cases with packing,
  unpacking, background and five queries each.
* Offline locked release Cargo passed 164 unchanged exact-plan tests,
  3 unchanged exact-plan-observe tests and 3 bridge tests. Three
  upstream tests were ignored, two requiring unstripped binaries
  and one covering contiguous collection body allocation.
* All three workloads in ./check.sh bench completed. The ten vendored
  exact-num files match the merged originals byte for byte.
* npm run check passed, including 22 repository tests, budgets, issue
  format and LLP references. The separate aggregate Lean failure above
  remains outside the group gate.

See README.md for ownership, adapters and commands. See coverage.csv,
evidence.json, research.md and BLOCKERS.md in the values group for
the boundaries, observations and diagnostic output.
