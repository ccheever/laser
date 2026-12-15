# Grid sizing results

| Highest rung | Rust files | Lines by wc -l | Status |
|---|---:|---:|---|
| 3 | 1 | 1,015 | sizing.rs complete |
| 3 | 1 | 57 | fractional_tracks.rs replayed |

Both assigned files are at native rung 3, 1,072 lines in total. No file
stops at a lower rung. A new independent review is pending.

[The audit response](AUDIT-RESPONSE.md) answers the third audit (G1', G7
and G8) and the earlier G1 to G6. [The evidence](evidence.json) records
the commands, pins, source hashes and results. They come from an
unmodified `./check.sh` run from a clean clone of the branch at
`1fcef788af` on Linux x86-64. The clone ran with compiler 335a4d45
(Update 6), Rust fa6a2bcc and rustc 1.100.1, and exited 0. The branch
includes a merge of `origin/port/exact3`.

## Checks (clean run, compiler 335a4d45)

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
* Integration: grid passed 65 tests, including the ignored ones. The
  default block suite passed 181 with 4 ignored. The test sources were
  unchanged.

## Measurements and limits

Eleven paired rounds of 2,000 jobs under Update 6 measured K at a median
+25.92% (p25 +23.12%, p75 +31.05%) against stock Rust. The repeated Rust
control measured −3.48% (−8.44%, +0.41%). Every sample reported 2,359,296
bytes peak RSS. K is slower on this workload. The earlier, noisier
measurement (+17.84% against a +17.37% control) could not show that.

K owns every sizing.rs operation. Rust supplies style, repeat, coverage
and track resolution from sibling modules. These are the known limits:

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

No hard blocker. The lane's BLOCKERS.md records friction. Under Update 6,
LSR1005 rejects an `Arena` declared inside a loop body, and `laser build`
reports no source line for it. The workaround is a helper function.
