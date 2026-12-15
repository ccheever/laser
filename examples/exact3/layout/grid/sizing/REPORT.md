# Grid sizing results

| Highest rung | Rust files | Lines by wc -l | Status |
|---|---:|---:|---|
| 3 | 1 | 1,015 | sizing.rs complete |
| 3 | 1 | 57 | fractional_tracks.rs replayed |

Both assigned files are at native rung 3, 1,072 lines in total. No file
stops at a lower rung. A new independent review is pending.

Sizing now reads coverage through the lead's published Placement.coverage
seam. The adapter borrows the K placement owner and no Rust coverage map
remains ([the seam section](AUDIT-RESPONSE.md#placementcoverage-seam-compiler-3214567e)).
[The audit response](AUDIT-RESPONSE.md) also answers the third audit (G1',
G7 and G8) and the earlier G1 to G6. [The evidence](evidence.json) records
the commands, pins, source hashes and results. They come from an
unmodified `./check.sh` run from a clean clone of the branch at
`520cbcbe0c` on Linux x86-64, which exited 0 and left the clone unchanged.
The run used compiler 3214567e, Rust fa6a2bcc and rustc 1.100.1. The branch
includes a merge of `origin/port/exact3` taken after the lead published
the seam.

## Checks (clean run, compiler 3214567e)

* Lean: the optimized owner had 393 approvals and 154 residual checks.
  The extended layout join had 636 approvals and 192 residual checks.
* K tests: native-o3, ASan/UBSan and Pilot each passed 104 tests. They
  cover 8 width vectors from both original tests, 64 axes with 3,885
  progress calls and 32 private state and boundary tests. Both the
  arena and the fixed-array Wasm modules passed the 64 axes in Node.
* Owner: 96 lifecycle rounds, invalid input and allocation refusal
  probes, 64 reference traces and 25 exported sweep cases, all replayed
  against the generated K session with no Rust sizing present.
* Adapter: matched Rust on 91 edge output rows in each build profile.
  The check refused a stock Rust fallback for each of the ten
  operations, a finalizer-only bypass and A1 (K called, result
  discarded). The adapter returned the altered owner's answers.
* Sweep: 1,000,000 generated finalizer inputs (4,499,086 tracks,
  1,060,820 `i128::MAX` weights) and 1,000,000 generated axes (3,790,288
  collects, 881,671 completed, 226,291 with saturated factors) agreed
  with Rust release. They also agreed with Rust debug, including 563,327
  overflow panics. The same sweep linked to the altered owner failed as
  required.
* Mutation: all 105 seeded mutations failed their named K test on all
  three arms. The exhaustive kmutate run tried all 1,727 faults across
  the six files. 1,623 were refused. Of 142 position-exact survivor edits,
  76 are now refused by K tests, the owner word test or the exported
  cases. The other 66 are equivalent, each with a reason in
  [mutation-survivors.tsv](mutation-survivors.tsv).
* Integration: the overlay runs sizing with the place group's K
  placement and the lead's coverage-enabled cells owner (220 Lean
  approvals, 117 residual). Grid passed 65 tests, including the ignored
  ones. The default block suite passed 181 with 4 ignored. The test
  sources were unchanged.
* Coverage seam (R9): the grid suite failed when the adapter skipped
  the coverage lookup (2 tests), returned `Some(1)` after calling it (3
  tests) and read the next line (1 test).

## Measurements and limits

Eleven paired rounds of 2,000 jobs, with sizing and placement both in K,
measured K at a median +43.03% (p25 +22.74%, p75 +106.01%) against stock
Rust. The repeated Rust control measured +18.28% (−38.45%, +46.57%), so
the host was noisy. The previous run, with only sizing in K and a quiet
control (−3.48%), gave +25.92% (+23.12%, +31.05%). K is slower on this
workload. The two runs cannot separate the cost of placement from noise.

K owns every sizing.rs operation and the placement owner answers
coverage. Rust supplies style and track resolution from sibling modules;
the place group's adapters supply repeat. These are the known limits:

* An absent coverage line becomes zero in the adapter
  (`unwrap_or_default`). Sizing cannot borrow the placement arenas from
  its own owner; NOTES.md asks the lead for a form that would allow it.

* K refuses an empty or reversed contribution span, which Rust accepts.
  The grid never sends one.
* The native arena accepts up to 2,147,483,646 tracks with a prefix row,
  or 2,147,483,647 in simple layout. Rust's usize can describe larger
  axes.
* Checked overflow follows `debug_assertions` in the adapter. Custom
  profiles that set overflow checks independently were not tested.
* macOS arm64 was unavailable.

The parent grid mutation sample has obsolete sizing locations.
[NOTES.md](NOTES.md) asks the lead to refresh them and the parent
evidence on integration.

## Supplemental failure

The extra ignored block run gave the same failure on the reference and
on the overlay. The tree dumps are identical
(`02dd653b6d47f69036308b46e6ecb43d84a9a0cbff1f68cd2c48bf314460cead`).

```text
test bounded_runs_and_cancelled_restart ... ok
test insertion_reuse_without_origin_and_incremental_equals_fresh ... FAILED
assertion `left == right` failed: uncached seed 1
```

## Blockers

No hard blocker. The lead must drop `seams.sizing()` from its combined
install, which now fails on the updated adapter (see NOTES.md). The
lane's BLOCKERS.md records friction. Under Update 6,
LSR1005 rejects an `Arena` declared inside a loop body, and `laser build`
reports no source line for it. The workaround is a helper function.
