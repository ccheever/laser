# Pages on compiler Update 6

All assigned tests passed. The full check exits 1 because of the
development registration check and the release column audit. The
original Rust release audit fails at the same assertion. No coverage
row was raised.

The run used Laser 335a4d45, Exact3 fa6a2bcc and rustc 1.100.1 on
macOS arm64. I merged port/exact3 at 549c1a092f. I ran the unchanged
check on the new compiler before editing and committed that receipt
at be1d5232c9. The new full run used a clean core archive at 0d690aa021.
I ran the receipt writer again on those logs to validate the final
ledger and include client hashes and a summary of the scalar trace.
The test counts and outcomes agree with the archive run.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 13 | 3,101 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

The stream is complete at 59 lines. The map and index are partial at
1,033 lines. Ten test files accounting for 2,009 lines were replayed.
The parent and sibling ledgers have no duplicate Pages paths.

## What moved into K

* In paged.rs K stores the actual u32, i32 and f32 fields in two
  GcPagesCell columns per leaf. K exchanges cells, copies detached
  columns, selects the backing address and holds pending retain
  rejections in a separate block tree. Rust supplies backing memory
  and borrows. Open game values still need a separate typed array.
* In paged_index.rs the same K record stores ticket keys and vacancy
  links. One K call updates the free head and the selected cell.
  K handles u32 and i32 ordering in search and set differences.
  Arbitrary game keys still need their own storage and Ord.
* The completed stream also uses K for the numeric reader and hint
  comparisons. The game supplies other comparison bodies and iterators.

AUDIT-RESPONSE.md covers the earlier review and its fixes. This
revision has no independent verdict.

## Checks

Run ./check.sh in examples/exact3/game/core/pages with the variables
from README.md. The group receipt is evidence.json.

* Native64 and Wasm32 each approved 683 sites and retained 818 checks.
  The imported record graph approved all six sites in both builds.
  The Store projection approved 73 and retained 28. The two native
  archives have 119 and 10 disjoint definitions. Both standalone
  and 210-source core builds passed without RUST_TREE. The combined
  build approved 6,908 sites and retained 5,639 per target. The
  parent link initially failed with SDK 27 reporting “unknown
  architecture” for arm64e.x1. I used the installed macOS 26.5 SDK.
* All 54 stock tests, 56 assigned development cases and 24 enabled
  release cases passed. The paging filter includes one extra ergonomic test.
  It recorded 63 distinct successful K returns. Two release clients
  matched on 31 operations. The gate refused all 31 individual stock
  substitutions, the whole stock trace and 117 individual omissions.
* Native optimized, ASan/UBSan and Pilot matched on 74 Pages and ten
  Store tests. The traces covered eight map histories, 672 directory
  edits and 685 ordered comparisons. Native matched 34,815 numeric
  operations and 36,876 typed edits. Wasm matched 672 directory edits,
  18,438 typed edits and 146 cell edits and refusals. The signed-key
  client checked 130 rows, retained forks, digests, encodings and f32
  bits including both zeros, infinities, NaN and subnormals.
* The stock comparison matched 3,072 batches with 39,936 hinted edits
  and 396,288 probes. All 7,200,000 decoder inputs matched across six
  layouts, including 5,180,630 refusals with public error text.
* The new cells and keycells samples refused 40 of 40 each at
  335a4d45. The other 16 files retain the 9d7587d8 sample. The
  combined result is 680 of 694 refused with 14 documented equivalents.
  Store retained 40 of 40 refused. Focused checks refused 68 Pages
  and two Store changes. The revised Wasm caller catches an initially
  surviving change that allowed arbitrary stream commands.
* npm run check passed in 42.87 seconds on retry. All seven budget
  categories, 22 budget tests, issue format and 2,233 references in
  328 LLP documents passed. The first run reported
  `LLP references and metadata: spawnSync python3 ETIMEDOUT`
  and exceeded the 60-second budget. The separate ref-check passed.
* The core ledger check passed for 166 files. The separate seams
  check failed outside Pages. Its SEAMS.tsv still lists a completed
  Archives path. The lead request is in NOTES.md.

```
AssertionError: ('sim::QueuedArgs / Args', {'game/core/src/save/autosave.rs'})
```

## Measurements

The median of seven 65,536-key first passes was 5.75 ms in Rust
and 16.77 ms in K. Median peak RSS was 3,888 and 4,704 KiB.
See bench.csv and oracle/before_cells.csv for the raw pairs.

The retained client kept 200 snapshots per trial. These medians
use three trials at 64,000 entries. Both versions ran on 335a4d45.
Stock uses unmodified Rust and linked uses the Pages adapter.

| Kind | Client | Column change | ns per edit | Bytes allocated per edit |
|---|---|---|---:|---:|
| map | stock | before | 673 | 6,671 |
| map | linked | before | 1,436 | 15,394 |
| map | stock | after | 694 | 6,671 |
| map | linked | after | 2,175 | 26,794 |
| set | stock | before | 255 | 1,941 |
| set | linked | before | 565 | 1,344 |
| set | stock | after | 264 | 1,941 |
| set | linked | after | 662 | 2,432 |

The new columns increased the bytes allocated per edit. Each cell reserves space for all three numeric fields.
The shared host adds timing noise. See retained.csv for all four
sizes. Keep the existing shipping path.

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

The missing K capability is borrowing a field of a caller-defined
Copy type. The enclosing definitions cover up to 40 of 555 map
lines and 114 of 478 index lines, including some ported work.
See BLOCKERS.md in the lane and repro/entry.lsrk and repro/borrow.lsrk.
Rust still maintains Rc backing chunks, lends references, runs user
Ord, Data, hooks and capturing closures, unwinds and formats unsupported
diagnostics. K limits raw pool length and root serials to u32.
Reusing a serial could revive a stale handle. Linux was not rerun
on this Mac. Keep both source rows partial and the group at rung 2.
