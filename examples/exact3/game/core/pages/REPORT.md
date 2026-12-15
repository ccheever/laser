# Game core pages

The 13 assigned files reached differential evidence on macOS arm64 with
Laser 378c10b8, Exact3 fa6a2bcc and rustc 1.100.1. The lane last merged
port/exact3 at d45a2a5d3. The full integration check exits 1. Rung 3
remains blocked. The Rust reference and original tests are unchanged.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 13 | 3,101 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The ledger counts whole files. Two sources are complete (537 lines),
src/paged.rs is partial (555 lines) and all ten test files ran against
K (2,009 lines). Handwritten adapter and harness lines are excluded.

K owns the directory, allocation, retained paths, comparisons by key
or ordering request, copy work, release and stream decisions. K also
owns a numeric map with dense rows, canonical encodings, pruning and
change detection. Paired walks now skip shared pages across unequal
heights. The 65th distinct candidate switches to an ordered merge.
For typed game maps K drives edit, poison, callback, shape and wire
requests. Rust lends typed keys and rows and executes user effects.

## Verification

Run ./check.sh from examples/exact3/game/core/pages with the environment
in README.md. Use ./check.sh build for K and ./check.sh bench for the
paired measurement. See evidence.json for commands, pins and outcomes,
coverage.csv for individual rows and research.md for the methods and
failed experiments.

* The Pages join passed Lean verification and release builds on both
  native64 and wasm32 with 577 approved and 686 residual sites each.
  The ordered core join through Pages built on both targets with 1,079
  approved and 1,105 residual. The store fixture had 73 approved and
  28 residual sites.
* All 54 public stock cases passed. The linked development run passed
  all 56 paging cases including both internal registration tests. All
  24 paging cases compiled for release passed in that profile.
* Optimized native, ASan/UBSan and Pilot agreed on 46 Pages tests and
  10 store fixture tests. The replay used 672 index edits, eight map
  histories and 685 ordered comparisons. Wasm matched 672 edits. The
  native numeric comparison matched 34,815 edits and a signed boundary
  round trip. The final expanded tests were rerun with the same builds
  and harvested vectors after adding private boundary observations.
* All 36 focused Pages mutations and two fixture mutations triggered
  test failures. Of 534 sampled production mutations, 494 initially
  returned nonzero, including three cursor timeouts. On replay 26 of
  the 40 survivors failed after test additions. The other 14 have
  equivalence explanations in mutation-survivors.tsv. The separate
  store fixture sweep refused 40 of 40 after adding its boundary test.
* npm run check passed 22 budget tests and verified 1,522 references
  in 271 LLP documents.
* Seven alternating pairs on 65,536 ascending keys gave first-run
  medians of 5.96 ms Rust and 43.83 ms K. Median peak process memory
  was 3,888 KiB Rust and 4,688 KiB K. K lost six pairs. This measures
  an index including ABI traffic on a busy machine. See bench.csv.

## Integration and blockers

The scratch build replaces all three assigned modules and uses the K
store projection for the relevant comparisons and supported text.
Cargo ran offline and locked with the unmodified test sources.

| Package | Profile | Passed | Failed | Ignored |
|---|---|---:|---:|---:|
| exact-game-core | development | 886 | 1 | 19 |
| exact-game-core | release | 473 | 1 | 16 |
| exact-game-physics-kinematic | development | 116 | 0 | 0 |
| exact-game-physics-kinematic | release | 59 | 0 | 0 |

1. The host lacks the required Bun. Installation is outside this lane.
   Repeat the original registration test on a host with the project pin.

```
test every_test_file_is_registered ... FAILED
error: Bun 1.4.2 is older than the pinned Bun 1.4.5; fix: install it from game/GUIDE.md under “Pinned Bun”, then run this command again
```

2. The unassigned World column audit fails in release. The stock
   reproduction with bash oracle/reference.sh exited 101 with one pass
   and the same failure. The owning group needs to resolve the release
   work counter before this suite can pass.

```
test cow_paging_020::column_copy_stats_and_audit ... FAILED
core/tests/cow_paging_020.rs:101:5:
assertion `left == right` failed
  left: 0
 right: 16
```

3. The full 110-source core join failed outside Pages. Tree consumes
   the old return type in batch.lsrk:114 and frames.lsrk:57. NOTES.md
   gives the lead the two sites and the proposed field handling.

```
LSR0105 line 11235:4 (374565..374663)
type mismatch: expected `u64`, found `GcPoseCount`
```

4. The generic map still needs typed storage, open game Ord, Data and
   FnMut calls, shape construction and panic propagation. On this pin
   separate probes still reject callable parameters, generic records
   and try blocks. The adapter can copy its whole opaque key buffer on
   the first structural edit after a fork, beyond the K page counter.
   Typed specialization and explicit abort handling remain necessary.
5. Store supplies directory and cursor helpers but lacks a joined
   retained typed PagedVec, its complete work accounting and general
   text rendering. The local K specialization uses 32-row leaves and
   u32 or unit values. Rust still owns generic 512-row storage and
   unsupported diagnostic shapes. Replace those loans when the typed
   store provider is available and repeat both profiles.

The lane root BLOCKERS.md includes minimal compiler probes, outputs
and authoring friction. No shared type changes are requested.
