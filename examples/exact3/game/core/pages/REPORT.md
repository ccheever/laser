# Pages audit repair

The clean check uses Laser 2f0700f0, Exact3 fa6a2bcc and rustc 1.100.1
on macOS arm64. The lane merged port/exact3 at f871cbfb9. It tested
the committed game/core tree from a scratch archive with both lane
variables unset. The K-only build also ran without RUST_TREE.
The full check exits 1 on two original suite failures. Rung 3 stays open.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 13 | 3,101 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The stream is complete (59 lines). The map and index remain partial
(1,033 lines). All ten test files were replayed (2,009 lines). The
ledger counts whole files and excludes scaffolding. The parent ledger
no longer repeats these paths. All 13 were unique across Exact3.
The lead ledger reader reproduced each status, line count and rung.

## Independent audit

See AUDIT-RESPONSE.md in examples/exact3/game/core/pages for F1–F6.
The decoder now reports the end of the slice for a partial field.
The two supplied examples failed on the old implementation. All
7,200,000 generated inputs across six layouts matched the unmodified
Rust decoder, including 5,180,630 refusals with public error text.
The empty-map and stale-root mutations fail named K tests.

Retained edits now detach bounded storage chunks. The release client
measured 1,552,192 bytes allocated per map edit at 64,000 keys on
the old adapter and 15,394 on the new one. The new median was
1,501 ns per edit against 662 ns on stock Rust. The measurement
includes 200 retained snapshots per trial. It counts allocated bytes. The earlier index-only
baseline in
bench.csv measured 4.10 ms Rust and 17.22 ms K with median peak RSS
of 3,888 and 4,704 KiB respectively. The port remains experimental.

The runtime probe required 54 distinct successful K returns in the
57 tests selected by the paged filter. Restoring all three stock files
passed those tests and failed the new probe with 49 missing calls.
A release client produced identical answers with both libraries.
All 28 individual stock substitutions and the full replacement were
detected.

## Checks

Run ./check.sh from examples/exact3/game/core/pages with the variables
in README.md. The build and bench modes run independently. See
evidence.json for actual commands, hashes and per-layout counts.

* Native64 and Wasm32 release builds passed Lean verification with
  665 approved and 819 residual sites each. The 179-source core join
  passed both builds with 6,248 approved and 5,082 residual per target.
  The Store fixture had 73 approved and 28 residual sites. Its archive
  now has a distinct prefix. The two archives have no shared exports.
* All 54 public stock cases, 56 linked development paging tests and
  24 enabled release paging tests passed. The paging filter additionally
  selects an unassigned map ergonomics test by name.
* Native optimized, ASan/UBSan and Pilot agreed on 61 Pages tests and
  10 Store tests. The traces cover 672 directory edits, eight map
  histories and 685 ordered comparisons. Native also matched 34,815
  numeric operations and 36,876 typed row edits. Wasm matched 672
  directory edits and 18,438 typed row edits.
* The 16 implementation sweeps refused 600 of 614 seeded mutations.
  The Store projection refused 40 of 40. The 14 survivors have
  equivalence explanations. Nonzero exits include traps and loops.
  The focused tests required named failures for 52 Pages mutations
  and two Store mutations.
* npm run check reported "LLP references and metadata: spawnSync
  python3 ETIMEDOUT" and "Gate exceeded its 60-second budget."
  A retry timed out during the cap tests and issue check too.
  All four commands passed separately. Budgets passed in seven
  categories, 22 budget tests passed, issue format passed and
  1,707 references in 271 documents checked with zero errors.

## Integration

| Package | Profile | Passed | Failed | Ignored |
|---|---|---:|---:|---:|
| exact-game-core | development | 886 | 1 | 19 |
| exact-game-core | release | 473 | 1 | 16 |
| exact-game-physics-kinematic | development | 116 | 0 | 0 |
| exact-game-physics-kinematic | release | 59 | 0 | 0 |

The original registration test requires the pinned Bun. Installation
is outside the lane.

```
test every_test_file_is_registered ... FAILED
error: Bun 1.4.2 is older than the pinned Bun 1.4.5; fix: install it from game/GUIDE.md under “Pinned Bun”, then run this command again
```

The unassigned release audit also fails on unmodified Rust. Running
bash oracle/reference.sh exited 101 with one pass and one failure.
game/store/src/work.rs disables counters in release.

```
test cow_paging_020::column_copy_stats_and_audit ... FAILED
core/tests/cow_paging_020.rs:101:5:
assertion `left == right` failed
  left: 0
 right: 16
```

## Remaining scope

K owns the directory, ticket recycling, typed row paths, edit and
stream decisions, numeric codec and comparison requests. Rust backs
game-defined key and value loans, handles user Ord and Data effects,
delivers callbacks and unwinds, and renders unsupported diagnostics.
The generic Entry probe fails on line 1 with "expected fn or pub fn".
The enclosing map methods cover 40 of 555 lines and the affected
index definitions and accessors up to 114 of 478 lines. Both sources
remain partial. The u32 limits on pool words and root serials also
remain. See the lane BLOCKERS.md and repro/entry.lsrk. The Linux
link fix has been checked for disjoint exports here. The cross-host
rerun and independent verdict remain with the coordinator.
