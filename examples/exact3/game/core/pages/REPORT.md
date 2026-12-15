# Pages on compiler update 4

The full check exits 1 on two failures outside the assigned paths.
The independent review of 48057eb81 confirmed rung 2 with gaps. This
run addresses G1–G6. It has no new independent verdict. I used the
debdcaeed core archive after merging port/exact3 at 49a000de2, with
Laser 9d7587d8, Exact3 fa6a2bcc and rustc 1.100.1 on macOS arm64.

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

## Independent audit

See AUDIT-RESPONSE.md in examples/exact3/game/core/pages. The supplied
13-edit batch now runs against a map with an old key just beyond the
live rows. The inclusive-bound mutation fails in K and against Rust.
Both process all edits but the mutant returns 251800906 for key 8
where Rust returns 604510146. The original K agreed with Rust.

The numeric and typed streams now share a K live-row guard. I removed
both redundant address resets. Tests cover a cross-leaf alias under
a short loan, a short path, stale handles and exhaustion. K also now
selects typed key bindings and computes changed slots. The linked
tests require successful returns at those sites.

The clean archive ran with the two lane variables unset and an older
compiler-pin file. The receipt selected the explicit K_PIN and checked
the compiler binary hash before and after the run. No Pages base copy
is listed in STALE-BASE.tsv.

## Checks

Run ./check.sh from examples/exact3/game/core/pages with the variables
in README.md. See evidence.json for commands, hashes and counts.

* Native64 and Wasm32 release builds passed Lean verification with
  669 approved and 819 residual sites each. The combined 189-source
  core build passed with 6,550 approved and 5,314 residual sites per
  target. Both builds also ran with RUST_TREE unset. The Store fixture
  had 73 approved and 28 residual sites. The two native archives had
  110 and 10 disjoint global definitions.
* All 54 public stock tests, 56 assigned development tests and 24
  enabled release tests passed. The paging filter also selects one
  unassigned map ergonomics test. It recorded 56 distinct K returns.
  The release client matched stock answers. The gate detected 29
  individual stock substitutions and the complete replacement.
* Native optimized, ASan/UBSan and Pilot agreed on 68 Pages tests
  and 10 Store tests. The traces covered eight map histories, 672
  directory edits and 685 ordered comparisons. Native matched 34,815
  numeric operations and 36,876 typed edits. Wasm matched 672 directory
  and 18,438 typed edits.
* The new stock comparison matched 3,072 batches, 39,936 hinted edits
  and 396,288 probes. All 7,200,000 decoder inputs matched across six
  layouts, including 5,180,630 refusals with public error text.
* The native sweeps refused 600 of 614 production mutations across
  16 files and 40 of 40 Store mutations. This includes traps and loops.
  oracle/samples.py matched each of the 14 survivors to a single
  explanation. Focused checks required named test failures for 60
  Pages mutations and two Store mutations.
* npm run check passed all seven budget categories, 22 budget tests,
  issue format and 1,889 references in 299 LLP documents.

## Measurements

The 65,536-key index workload had first-pass median times of 3.66 ms
in Rust and 17.62 ms in K. Median peak RSS was 3,872 and 4,688 KiB.
The 64,000-key map retained 200 snapshots per trial. The linked median
was 15,394 bytes allocated per edit and 1,419 ns, against 663 ns on
stock. See bench.csv and the update4 rows of retained.csv. The shared
host adds timing noise. Keep the shipping Rust path.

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

K owns the directory, ticket decisions, typed row paths, numeric
codec, edit decisions and stream state machines. Rust still supplies
generic typed backing, references, user Ord and Data effects,
callbacks, unwinding and unsupported diagnostics. Update 4 supports
numeric record slices. The generic Entry declaration still fails
on line 1 with "expected fn or pub fn". The enclosing methods cover
40 of 555 map lines and up to 114 of 478 index lines. Both files
stay partial. The raw pool has u32 word and root serial limits.
Serial reuse could revive a stale handle. See the lane BLOCKERS.md
and repro/entry.lsrk. The Linux link was not rerun on this Mac.
