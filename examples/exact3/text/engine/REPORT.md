# Exact-text integration report

The [core ledger](coverage.csv) now records two more completed files.
K scans graphemes and line breaks with bounded input loans and u64
positions. With the [paint end walk](paint/coverage.csv), **three
source files covering 794 lines are complete at rung 3**. Keep
shipping Rust. The measured layout still regresses.

[Assignments](GROUPS.tsv) leave core with the lead. All eight other
groups are open and ready. Each has its own directory and existing
partial work. No unstarted directory is available to claim.
All 24 shared interfaces are published. One has a completed caller.
The bounded scanner can retain the original str and does not require
the snapshot module. The 29 paths in the original inventory cover
14,737 distinct lines.

The [dependency ranking](SEAMS.tsv) counts overlapping callers in full.
[Group instructions](LEAD-NOTES.md) map each import to its callers.
See the [fixed layouts and ownership contracts](EXPORTS.md) and
[interfaces still needed from layout](NEEDS.md).

## Coverage

The rung describes the work actually called in a file. The line
count measures the whole file. Of 24 source files, three are complete,
20 are partial and the module root remains Rust. Of 13 test files,
six are replayed, six have partial coverage and one supplies fixtures.

| Rung | Source files | Source lines | Test files | Test lines |
|---|---:|---:|---:|---:|
| 0 | 1 | 31 | 1 | 90 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 1 | 230 |
| 3 | 23 | 12656 | 11 | 3960 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 24 | 12687 | 13 | 4280 |

## Shared interfaces by dependency size

The row and line numbers show the original dependency footprint.
[Publication checks](shared/checks.tsv) record each build in order.
The latest [joined evidence](shared/evidence.json) uses the refreshed
layout dependency. The [run history](research.md) explains the costs
and includes the author's design assessment.

| Interface | Module | Waiting rows | Lines | State |
|---|---|---:|---:|---|
| Flow.cells | [flow](shared/flow.lsrk) | 17 | 10,130 | adopted |
| Flow.sources / cell_styles / indices | [columns](shared/columns.lsrk) | 12 | 7,966 | published |
| bidi::Paragraph | [levels](shared/levels.lsrk) | 12 | 7,763 | published |
| PreparedCore / PreparedRef | [prepared_refs](shared/prepared_refs.lsrk) | 13 | 7,588 | published |
| Shaper / IsolatedShape | [shape_wait](shared/shape_wait.lsrk) | 9 | 7,309 | published |
| BreakPoint / CssBreak | [breaks](shared/breaks.lsrk) | 9 | 6,776 | published |
| Itemization.runs / InlineBox | [runs](shared/runs.lsrk) | 9 | 6,671 | published |
| CachedRun / SafeBits | [safety](shared/safety.lsrk) | 8 | 6,531 | published |
| Work / checkpoint | [checkpoints](shared/checkpoints.lsrk) | 10 | 4,774 | published |
| Line / PlacedGlyph / PlacedInline | [placements](shared/placements.lsrk) | 6 | 4,263 | published |
| Items / ItemKind / AtomicCell | [item_rows](shared/item_rows.lsrk) | 7 | 3,970 | published |
| PaintJob / Ends | [paint_state](shared/paint_state.lsrk) | 5 | 3,792 | published |
| Parts&lt;T&gt; / retirement queue | [retirement](shared/retirement.lsrk) | 5 | 2,409 | published |
| SpacedHyphen / Following | [discretionary](shared/discretionary.lsrk) | 3 | 2,341 | published |
| BalanceSelector / BalanceSearch | [balance_poll](shared/balance_poll.lsrk) | 3 | 2,028 | published |
| BreakInput / strict / segmentation | [projection](shared/projection.lsrk) | 3 | 1,902 | published |
| Exclusions | [bands](shared/bands.lsrk) | 2 | 1,813 | published |
| Alignment.groups / by_inline | [alignment_map](shared/alignment_map.lsrk) | 2 | 1,659 | published |
| Pieces.indices / descendant_fragments | [piece_map](shared/piece_map.lsrk) | 2 | 1,644 | published |
| bidi::Status / isolate links | [isolates](shared/isolates.lsrk) | 3 | 1,417 | published |
| ParagraphState / CachedLine / Restart | [cache_rows](shared/cache_rows.lsrk) | 3 | 1,120 | published |
| StyledSource.pieces | [source_pieces](shared/source_pieces.lsrk) | 3 | 1,120 | published |
| LineCursor / visitor | [visitor](shared/visitor.lsrk) | 1 | 752 | published |
| UTF8 scan loan | [utf8_loan](shared/utf8_loan.lsrk) | 2 | 457 | published |

The [paint adapter](paint/oracle/adapter/ends.rs) supplies the requested
flow row and existing trim lookup. K owns the cursor, work charge, trim
restoration, end selection, discretionary position and skipped space.
The [original paint-bound test](paint/evidence.json) passes the control
and fails separately for a skipped call and a replaced charge. The
other interfaces have import tests and no new completed caller claim.

## Evidence by group

The [combined check](evidence.json) and [isolated group reruns](group-lean.json)
use compiler 3214567e and Exact3 fa6a2bcc. Individual group
directories keep their authors' evidence. The rerun hashes for all
eight groups match. The native arms are optimized C, ASan/UBSan and
Pilot. Replaying the same vectors in more modes adds tests only.

| Group | Rust vectors | Tests per native arm | Wasm tests | Targeted changes refused |
|---|---:|---:|---:|---:|
| core | 1,927 | 57 | 24 | 73 |
| flow | 762 | 223 | 33 | 65 |
| bidi | 3,524 | 47 | 47 | 35 |
| itemize | 401 | 14 | 14 | 16 |
| prepare | 158 | 4 | 4 | 13 |
| paint | 833 | 14 | 14 | 21 |
| selection | 7,384 | 37 | 37 | 16 |
| walk | 1,084 | 10 | 10 | 15 |
| edit | 2,033 | 19 | 19 | 16 |
| [Shared imports](shared/evidence.json) | 0 | 25 | 25 | 0 |
| [Window replay](window-replay.json) | 0 | 42 | 42 | 0 |
| Total | 18,106 | 492 | 269 | 270 |

The joined build has 1,419 symbols on both targets. Lean approved
1,444 sites and retained 934 runtime checks per target. There were
zero counterexamples. Four flow builds gained one approval each.
The paragraph owner gained five approvals and four residual checks
after the final work-queue changes.

The kmutate sample refused 353 of 358 changes across all ledgers.
[Core and flow](mutation-survivors.tsv) and [walk](walk/mutation-survivors.tsv)
explain five equivalent survivors. That total includes all 123
[shared changes](shared/mutation-sample.tsv) and the eight changes
to the [paint end walk](paint/mutation-sample.tsv). Unchanged files retain their original samples. See the
[study](research.md#failed-and-inconclusive-checks-on-3214567e)
for the interrupted run, missed cases, fixes and reassessment.

Stock and integrated suites each passed 81 default engine tests,
three additional release tests, three balance tests and 12 typeset
tests. The four external Unicode tests remain unavailable.
The harness matched 292 supplemental values. All 104 required
native returns were observed. [Fault injection](skips.json) refused
104 skipped calls and four incorrect scanner answers. The old and
new scanner paths each passed eight cancellation cases.

The [generator](generated.json) compared 1,000,137 valid inputs and
31,378 malformed inputs. The scanner replay ran 2,479 executions
per backend from 1,611 recorded cases. The high-offset tests used
small loans with virtual positions above 4 GiB.

The [repository checks](BLOCKERS.md#repository-gate-on-3214567e)
passed individually, including all 22 cap tests. The wrapper timed
out twice during reference validation at 60.02 and 60.01 seconds.

## Cost and blockers

[Raw pairs](bench.json) cover 27 workloads. The bounds are the fifth
and seventeenth ordered changes among 21 pairs with alternating
execution order. Peak bytes count requested heap allocations. The
public trials include the conversion to the Rust return type.
The [study](research.md#integrated-profiling-and-repeat) also compares
equivalent Rust loops with caller-provided output buffers.

| Case | Rust median ns | K path median ns | Change (%) | Bounds (%) | Peak Rust / K |
|---|---:|---:|---:|---:|---:|
| ASCII graphemes | 775,292 | 2,830,541 | +269.64 | +243.28 to +1030.48 | 2,064 / 2,064 |
| Corpus graphemes | 3,427,333 | 3,512,959 | +2.34 | +0.18 to +3.26 | 24,576 / 25,344 |
| ASCII lines | 63,257,042 | 107,879,625 | +54.32 | +34.14 to +128.10 | 4,368 / 32 |
| Corpus lines | 4,782,916 | 5,328,250 | +3.22 | -4.86 to +89.82 | 149,376 / 12,672 |
| 512 places | 102,583 | 166,416 | +62.40 | +59.52 to +120.80 | 145,888 / 145,888 |
| Paint | 7,023,167 | 9,347,792 | +56.49 | +24.13 to +109.18 | 157,280 / 157,330 |
| Layout | 11,112,042 | 16,852,208 | +47.72 | +5.51 to +202.69 | 292,348 / 323,220 |

The layout digest matched across 2,194 lines. The optimized ASCII
grapheme scan removed a reallocation and still takes more time than
shipping Rust. Layout uses 30,872 more peak bytes. Parity remains
unproven. The [copy profile](cow-profile.json) found that eagerly
copying clean input adds 6,274 peak bytes.

* Core needs typed payload producers, generic drop, the future
  executor and the remaining module exports. Flow needs durable
  payload storage, projection, compaction and wide byte maps.
* Bidi, itemization and preparation need caller-owned tables,
  shaper replies and cancellation through layout.
* Paint, selection and walk still need emission, shape handling,
  measurements, exclusion providers and visitor lifetimes.
* Edits need durable checkpoint publication, suffix reuse,
  reclamation and rollback. The fixture shapers remain Rust.
* [Blockers](BLOCKERS.md) include the compiler probes and missing
  full Unicode files. The brief prohibited independent reviews.
  Astra 6.3, Fable and Neon remain open.

## Next work

The next producer is flow. It needs the typed item and whitespace
tables described in [the group instructions](LEAD-NOTES.md#flow).
The lead can remove Rust page payloads once the producers can hand
over owned rows. Leave the open groups available for assignment.

## Files

Each group has a disjoint coverage table. Paths omit text/engine/.

| Path | Group | Kind | Lines | Status | Rung |
|---|---|---|---:|---|---:|
| `src/bidi.rs` | bidi | src | 1015 | partial | 3 |
| `src/bidi/sequence.rs` | bidi | src | 172 | partial | 3 |
| `src/edit.rs` | edit | src | 602 | partial | 3 |
| `src/edit/source.rs` | edit | src | 180 | partial | 3 |
| `src/grapheme.rs` | core | src | 119 | complete | 3 |
| `src/itemize.rs` | itemize | src | 811 | partial | 3 |
| `src/itemize/fallback_tests.rs` | itemize | test | 410 | replayed | 3 |
| `src/items.rs` | flow | src | 788 | partial | 3 |
| `src/lib.rs` | core | src | 31 | untouched | 0 |
| `src/linebreak.rs` | core | src | 338 | complete | 3 |
| `src/linebreak/css.rs` | bidi | src | 698 | partial | 3 |
| `src/lines.rs` | selection | src | 1211 | partial | 3 |
| `src/lines/balance.rs` | selection | src | 215 | partial | 3 |
| `src/lines/hyphen.rs` | selection | src | 157 | partial | 3 |
| `src/lines/paint.rs` | paint | src | 1277 | partial | 3 |
| `src/lines/paint/alignment.rs` | paint | src | 382 | partial | 3 |
| `src/lines/paint/ends.rs` | paint | src | 337 | complete | 3 |
| `src/lines/paint/fast.rs` | paint | src | 620 | partial | 3 |
| `src/lines/paint/tests.rs` | paint | test | 317 | replayed | 3 |
| `src/lines/pieces.rs` | paint | src | 367 | partial | 3 |
| `src/lines/prepare.rs` | prepare | src | 907 | partial | 3 |
| `src/lines/prepared.rs` | prepare | src | 494 | partial | 3 |
| `src/lines/scheduling_tests.rs` | prepare | test | 168 | partial | 3 |
| `src/lines/tests.rs` | selection | test | 267 | partial | 3 |
| `src/lines/walk.rs` | walk | src | 752 | partial | 3 |
| `src/shaping.rs` | itemize | src | 668 | partial | 3 |
| `src/whitespace.rs` | flow | src | 344 | partial | 3 |
| `src/work.rs` | core | src | 202 | partial | 3 |
| `tests/collapse_normal.rs` | flow | test | 66 | replayed | 3 |
| `tests/css_text_and_shaping.rs` | selection | test | 866 | partial | 3 |
| `tests/inline_edits.rs` | edit | test | 338 | partial | 3 |
| `tests/place_rule.rs` | selection | test | 212 | partial | 3 |
| `tests/prepared_footprint.rs` | prepare | test | 226 | replayed | 3 |
| `tests/streaming_edits.rs` | edit | test | 445 | replayed | 3 |
| `tests/support/mod.rs` | core | test | 90 | untouched | 0 |
| `tests/unicode_conformance.rs` | core | test | 230 | partial | 2 |
| `tests/walk_and_tight.rs` | walk | test | 645 | replayed | 3 |
