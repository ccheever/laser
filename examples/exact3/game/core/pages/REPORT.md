# Game core pages

The 13 assigned files reached differential evidence on macOS arm64 with
Laser 378c10b8, Exact3 fa6a2bcc and rustc 1.100.1. The lane last merged
port/exact3 at 57ddbe47c. The full integration check exits 1. Rung 3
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
requests. It owns the 32-way retained row tree, including selection
of 64 or 512 cells per leaf, reservations, first-write detachment,
hash caching, paired comparisons and tail retirement. Rust lends the
concrete Copy cells and executes the user effects. Only compile-time
ids and INLINE are queried ahead of time.

## Verification

Run ./check.sh from examples/exact3/game/core/pages with the environment
in README.md. Use ./check.sh build for K and ./check.sh bench for the
paired measurement. See evidence.json for commands, pins and outcomes,
coverage.csv for individual rows and research.md for the methods and
failed experiments.

* The Pages join passed Lean verification and release builds on both
  native64 and wasm32 with 658 approved and 816 residual sites each.
  The ordered core join through Pages built on both targets with 1,224
  approved and 1,284 residual. The store fixture had 73 approved and
  28 residual sites.
* All 54 public stock cases passed. The linked development run passed
  all 56 paging cases including both internal registration tests. All
  24 paging cases compiled for release passed in that profile.
* Optimized native, ASan/UBSan and Pilot agreed on 53 Pages tests and
  10 store fixture tests. The replay used 672 index edits, eight map
  histories and 685 ordered comparisons. Wasm matched 672 edits. The
  native numeric comparison matched 34,815 edits and a signed boundary
  round trip. The comparison with stock keyed PagedVec matched 36,876 typed
  edits at both page widths. The separate Wasm row replay matched
  18,438 edits on the same release module. After the boundary sweep,
  all 53 tests passed again in a fresh workspace.
* The native sweep refused 600 of 614 changes across all 16 K
  implementation files and 40 of 40 store projection changes.
  Nonzero exits include traps and nontermination. See mutation-sample.tsv
  for counts and mutation-survivors.tsv for the 14 equivalences plus
  one earlier equal-length tie. The separate focused runs observed
  named failures on all 48 Pages seeds and two store seeds.
* npm run check passed 22 budget tests and verified 1,538 references
  in 271 LLP documents.
* Seven alternating pairs on 65,536 ascending keys gave first-run
  medians of 4.10 ms Rust and 17.22 ms K. Median peak process memory
  was 3,888 KiB Rust and 4,704 KiB K. K lost all seven pairs. This measures
  an index including ABI traffic on a busy machine. See bench.csv.

## Integration and blockers

The scratch build replaces all three assigned modules and uses the K
store projection for the relevant comparisons and supported text.
Cargo ran offline and locked with the unmodified test sources.
An edit to the running check script caused Bash to print
`./check.sh: line 86: -a: command not found` after Cargo. The mutation
and receipt steps were run against those finished logs. A clean rerun
of the final script produced a byte-identical evidence.json. It exited
1 after the two core suite failures below.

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
   and the same failure. game/store/src/work.rs disables counting
   in release. The unmodified assertion still expects 16.

```
test cow_paging_020::column_copy_stats_and_audit ... FAILED
core/tests/cow_paging_020.rs:101:5:
assertion `left == right` failed
  left: 0
 right: 16
```

3. The full 119-source core join failed outside Pages. Tree consumes
   the old return type in batch.lsrk:114 and frames.lsrk:57. NOTES.md
   gives the lead the two sites and the proposed field handling.

```
LSR0105 line 11839:4 (393564..393662)
type mismatch: expected `u64`, found `GcPoseCount`
```

4. The remaining map capability is a generic typed field loan. The
   probe repro/entry.lsrk produces `K line 1: expected fn or pub fn`.
   The enclosing declarations and accessors account for 40 of 555
   lines (7.2%). The ledger keeps the entire source partial. Callbacks
   now use request and reply states, including poisoning on unwind.
   K controls typed block ownership. Rust still provides the concrete
   references, user codecs, effect delivery and general diagnostics.
   The key buffer and the array of block bindings can copy on a first
   fork edit outside the page work counts.
5. The lead aggregate repeats all 13 Pages paths at 57ddbe47c and
   includes stale rung claims. The group ledger lists them once.
   NOTES.md asks the lead to change both aggregate readers and leave
   only lead-owned rows in the root table.

The lane root BLOCKERS.md includes the compiler probe, affected ranges
and authoring friction. No shared type changes are requested.
