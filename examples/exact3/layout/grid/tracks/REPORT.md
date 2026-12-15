# Grid tracks handoff after the independent audit

One assigned source, `layout/grid/src/tracks.rs`, reached native rung 3.
Its pinned source has 679 lines. No test files were assigned. The
coordinator owns the independent recheck and rung 4.

| Highest rung | 0 | 1 | 2 | 3 | 4 |
|---|---:|---:|---:|---:|---:|
| Source files | 0 | 0 | 0 | 1 | 0 |

K owns track resolution, fractional arithmetic, intrinsic stages, plan
storage and rollback, generation stamps and resumable span distribution.
Rust supplies the solver around tracks, the active placement limit and
binding transport. The grid exchange format uses u32 indices. Native
groups and explicit counts now retain all 64 bits. The adapter covers
both direct insertion methods.

## Verification

* An isolated export built the ordinary and session libraries without
  RUST_TREE. On compiler 2f0700f0, Lean approved 581 sites with 154
  residual in the library and 595 with 180 residual in the session.
* The stock and supplemental Rust harvest produced 7,546 vectors.
  All 237 tests passed on native O3, ASan/UBSan and Pilot. Ten ABI
  guards, 124 owner traces and ten additional cases passed. The latter
  include the 4,097-row grid, a 32,767-cell plan and signed flex pairs.
  The 29 individual skipped calls all caused the expected failures.
* All 76 hand mutations were refused. The eight-file kmutate sweep
  rejected 278 of 288 changes. The ledger explains the ten equivalent
  changes and the reviewer's separate scale mutation.
* The unmodified grid suite passed 65 tests. The dependent block suite
  passed 192 with 21 ignored. The lead's joined archive and sizing
  provider built. Its tracks probes passed 239 tests and 124 traces.
* Eleven paired samples of 524,288 fractional expansions gave median
  times of 8.32 ms for K and 2.86 ms for Rust. Both median peak RSS
  values were 2,032 KiB. Keep shipping Rust.
* Repository checks and Rust formatting passed. See AUDIT-RESPONSE.md,
  evidence.json and research.md in examples/exact3/layout/grid/tracks.

## Remaining limitations

* Direct Wasm still fails with `error: unknown type name 'LaserArena'`.
  All 235 fixed-storage tests passed. The arena rollback and HTML-sized
  allocation tests run only in the native replay.
* Of the two normally ignored block tests checked separately,
  cancellation passed and incremental reuse failed at `uncached seed 1`
  on both Rust and K. The two tree dumps match byte for byte. The other
  19 ignored tests were not run.
* The lead still lists tracks.rs in its coverage table. BLOCKERS.md and
  NOTES.md request removal of that duplicate and a union check over the
  split inventory. This group owns the sole tracks row under R6.
