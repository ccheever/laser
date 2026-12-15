# Core layout lane report

Experimental partial port on lane/engine-core-layout. Keep shipping Rust.
The Exact3 pin is fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The lane compiler is dc92ac9bdf9c69cb80b57c2959c232341494323a.
The dependency refresh came from e1c90be60. No push or review.

| Highest rung | Files | Detail |
|---|---:|---|
| 0 | 32 | Rust tests without complete input replay |
| 1 | 0 | No verification-only claims |
| 2 | 18 | 17 partial source files and tests/table_sparse_grid.rs replayed |
| 3 | 0 | Integrated gate fails |
| 4 | 0 | Coordinator only |

The ledger covers 50 Rust files and 27,053 lines. No source file is
complete. There are 639 local implementation lines, 25 K exports and
eight vendored dependencies. The adapter bypasses the covered Rust
decisions. Rust still owns the live driver and job, solver graph,
typed allocations, callbacks, holds, most conversions and publication.
See BLOCKERS.md for the owner of each remaining file and compiler repros.

## Checks

* Lean approved 219 of 395 sites on each of native64 and wasm32.
  Runtime checks remain at 176 sites on each.
* All 402 Rust vectors and eight guard tests passed native O3, native
  ASan/UBSan, Pilot and Wasm. All 144 hand-seeded mutations were refused.
  The separate kmutate sweep refused 204 of 222 and the remaining 18
  are explained in mutation-survivors.tsv.
* npm run check passed all four groups including 22 caps tests.
* The full command exits nonzero on integration. The receipt combines
  runs against the same production digest. The final replay, mutation
  sweeps and cost package were also run separately as the harness grew.

| Unchanged Rust tests through adapter | Passed | Failed | Ignored |
|---|---:|---:|---:|
| exact-core-layout | 146 | 3 | 34 |
| exact-core-cost | 35 | 0 | 17 |
| exact-core-plan | 457 | 1 | 0 |
| exact-core-http | 6 | 1 | 0 |

Stock Rust also fails the growth source-line check, the long ASCII
allocation count and the public call census in core-layout. The plan
census and HTTP row-work assertion also fail on stock. A stock core-link
example failed to build with a missing clipboard field. Failure output
and resolved harness issues are in BLOCKERS.md.

The 17-pair two-column baseline took median 18.62 ns Rust and 42.98 ns K
including the adapter. Median paired overhead was 130.94%, with the
middle half at 115.13–132.00%. K borrowed or allocated an additional
40 input and 68 output bytes per call. No integrated parity evidence.

## To resume

The coordinator needs a consistent oracle pin for the failing assertions.
The job and core owners need resumable calls, cancellation and retirement
that can carry typed holds between requests. Replace the Rust session
owners, replay the remaining fixtures and rerun ./check.sh. Keep the
performance comparison open. No Rust source or tests were edited in the
reference tree.
