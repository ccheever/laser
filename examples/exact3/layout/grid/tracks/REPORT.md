# Grid tracks handoff

One assigned source, `layout/grid/src/tracks.rs`, is complete at native
rung 3. The pin contains 679 lines. The brief listed 680. No Rust test
files were assigned.

| Highest rung | 0 | 1 | 2 | 3 | 4 |
|---|---:|---:|---:|---:|---:|
| Source files | 0 | 0 | 0 | 1 | 0 |

K owns fractional arithmetic, track selection and resolution, intrinsic
stages, plan growth and rollback, generation stamps and resumable span
distribution. It now uses the shared layout API length resolver. Rust
retains the surrounding solver and the transport described in the
group README.

## Checks

* Lean release builds approved 576 sites with 155 residual in the
  library and 588 with 180 residual in the session.
* The harvest ran 65 stock and three supplemental tests. All 7,543
  vectors replayed in 222 batches plus eight private tests across
  native O3, forced ASan/UBSan and Pilot. Six ABI checks and 124 owner
  traces passed, including separate capacity and cancellation checks.
* All 70 hand mutations were rejected. The eight-file kmutate audit
  rejected 278 of 288 faults. The other ten preserve behavior under
  the documented protocol. See mutation-survivors.tsv.
* The tracks adapter passed 65 grid and 192 block tests. Block ignored
  21 by default. The joined scratch overlay passed the same suites.
  The lead's tracks probes passed 232 replay tests and 124 owner traces.
* Eleven paired samples of 524,288 fractional expansions gave 17.13 ms
  median K time and 3.57 ms Rust time. Both median peak RSS values were
  2,032 KiB. Keep shipping Rust.
* Repository checks passed, including 22 caps tests, issue formatting
  and LLP references. Rustfmt passed for all nine Rust harness and
  adapter sources.

## Open issues

* The normal Wasm build fails with `error: unknown type name 'LaserArena'`.
  The fixed-storage Wasm build ran 229 tests. It excludes the native
  arena budget case.
* Of the two ignored block tests rerun separately, cancellation passed.
  Incremental reuse failed with `uncached seed 1` on both reference and
  overlay. Their tree dumps match byte for byte. The other 19 ignored
  tests were not run.
* The lead's shared runner omitted tracks math and stages when building
  the separate sizing owner. Its production archive succeeded, then
  the sizing scan failed with `unresolved calls in grid join`. The
  corrected scratch build and combined tests passed. NOTES.md records
  the edit for the lead. The shared files are unchanged by this lane.

Evidence, vectors, timing samples, mutation results and the full tree
dumps are in examples/exact3/layout/grid/tracks. The lane root also holds
BLOCKERS.md with the compiler reproduction and integration diagnostic.
