# Exact-text integration report

The [core ledger](coverage.csv) now records two more completed files.
K scans graphemes and line breaks with bounded input loans and u64
positions. With the [paint end walk](paint/coverage.csv), **three
source files covering 794 lines are complete at rung 3**. Keep
shipping Rust. The measured layout still regresses.

[Assignments](GROUPS.tsv) assign core and flow to the lead. All seven other
groups are open and ready. Each has its own directory and existing
partial work. No published path has moved.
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
| flow | 1,018 | 269 | 79 | 70 |
| bidi | 3,524 | 47 | 47 | 35 |
| itemize | 401 | 14 | 14 | 16 |
| prepare | 158 | 4 | 4 | 13 |
| paint | 833 | 14 | 14 | 21 |
| selection | 7,384 | 37 | 37 | 16 |
| walk | 1,084 | 10 | 10 | 15 |
| edit | 2,033 | 19 | 19 | 16 |
| [Shared imports](shared/evidence.json) | 0 | 25 | 25 | 0 |
| [Window replay](window-replay.json) | 0 | 42 | 42 | 0 |
| [Frozen record transport](oracle/row_probe.py) | 0 | 78 | 78 | 0 |
| [Sibling smoke test](oracle/imports/native.lsrk) | 0 | 1 | 0 | 0 |
| [Arena refusal probe](oracle/budget_probe.lsrk) | 0 | 1 | 0 | 0 |
| Total | 18,362 | 618 | 393 | 275 |

The [build command](README.md#reproducing-the-combined-check)
includes all four owner declarations in the same program. With only
dc6c57eaec applied to aa4e82d684f, the [clean builds](research.md#joined-production-build-on-3214567e)
took 17.11 seconds in the full clone and 17.74 seconds with just
this crate. Both produced identical native and Wasm binaries without
Rust compilation or tests. The lane also includes the inline stack
and edge cursor. Its joined build took 20.17 seconds and has 1,430
symbols on both targets. Lean approved
1,496 sites and retained 943 runtime checks per target. There were
zero counterexamples. All 78 frozen records crossed sibling calls
as arguments, editable arguments, results and pairs of editable rows.
The two transport builds each approved 838 sites with no remaining
runtime checks. The transport, smoke and probe rows count executable tests
separately from the recorded Rust vectors.

The flow group now includes 96 sequences of 3,120 total operations.
K matches opening and closing edges by index and generation, maintains
the live prefix and distinguishes plain and decorated empty boxes.
The [edge cursor](flow/edges.lsrk) additionally matched 160 stock
queries over the public vector. These include ties, empty intervals,
style changes and offsets through the native maximum. Rust supplies
initialized slots, lends the typed rows and stores the output.
The file remains partial.

The [targeted checks](mutation-checks.json) keep exact input digests
for all 275 refusals. A positive test runs regardless of the cache.
The separate kmutate sample refused 381 of 386 changes across all
ledgers, including [12 stack and 16 edge changes](sample-inputs.json).
The final 16 edge faults were refused in the fast stage. The first
pass missed three faults. The [flow notes](BLOCKERS.md#flow-limitations)
describe the additional checks.
[Core and flow](mutation-survivors.tsv) and [walk](walk/mutation-survivors.tsv)
explain five equivalent survivors. That total includes all 123
[shared changes](shared/mutation-sample.tsv) and the eight changes
to the [paint end walk](paint/mutation-sample.tsv). Unchanged files retain their original samples. See the
[study](research.md#failed-and-inconclusive-checks-on-3214567e)
for the interrupted run, missed cases, fixes and reassessment.

Stock and integrated suites each passed 81 default engine tests,
three additional release tests, three balance tests and 12 typeset
tests. The four external Unicode tests remain unavailable.
The harness matched 321 supplemental values. Reusing four stack
slots across six generations required four extensions, including
cloning while open. All 110 required
native returns were observed. [Fault injection](skips.json) refused
110 skipped calls and six wrong answers. Four corrupted scanner
results, one incorrect decoration and a reversed text-continuity
decision each failed their witness. The old and
new scanner paths each passed eight cancellation cases.

The [generator](generated.json) compared 1,000,137 valid inputs and
31,378 malformed inputs. The scanner replay ran 2,479 executions
per backend from 1,611 recorded cases. The high-offset tests used
small loans with virtual positions above 4 GiB.

The [repository checks](BLOCKERS.md#repository-gate-on-3214567e)
passed individually, including all 22 cap tests and 2,371 references
across 337 LLP documents. The wrapper expired during the cap tests
at 60.15 seconds. The blocker log also preserves earlier timeouts.

## Cost and blockers

[Raw pairs](bench.json) cover 31 workloads. The bounds are the fifth
and seventeenth ordered changes among 21 pairs with alternating
execution order. Peak bytes count requested heap allocations. The
public trials include the conversion to the Rust return type.
The [study](research.md#integrated-profiling-and-repeat) also compares
equivalent Rust loops with caller-provided output buffers.

| Case | Rust median ns | K path median ns | Change (%) | Bounds (%) | Peak Rust / K |
|---|---:|---:|---:|---:|---:|
| Edge queries | 952,541 | 4,801,667 | +394.98 | +375.07 to +420.96 | 0 / 0 |
| 128 inline boxes | 636,333 | 1,080,834 | +71.05 | +64.74 to +76.38 | 161,876 / 161,876 |
| Bounded stack | 869,167 | 1,738,458 | +100.01 | +97.01 to +143.88 | 0 / 0 |
| Nested Items | 109,416 | 174,708 | +58.53 | +43.31 to +65.31 | 349,184 / 350,336 |
| Text collection | 472,708 | 1,283,416 | +173.71 | +146.91 to +251.85 | 19,115 / 19,139 |
| White space | 1,292,958 | 2,170,917 | +67.36 | +46.81 to +79.73 | 67,552 / 73,864 |
| ASCII graphemes | 775,750 | 2,673,125 | +246.16 | +240.46 to +289.97 | 2,064 / 2,064 |
| Corpus graphemes | 3,414,750 | 3,433,292 | +0.43 | -15.57 to +1.25 | 24,576 / 25,344 |
| ASCII lines | 36,944,375 | 70,199,375 | +82.89 | +70.62 to +108.97 | 4,368 / 32 |
| Corpus lines | 4,732,042 | 4,869,667 | +2.86 | -24.72 to +4.81 | 149,376 / 12,672 |
| 512 places | 103,916 | 165,208 | +56.80 | +26.38 to +63.06 | 145,888 / 145,888 |
| Paint | 5,857,333 | 8,943,000 | +55.80 | +28.31 to +103.32 | 157,280 / 157,330 |
| Layout | 9,730,375 | 14,697,833 | +46.61 | -3.17 to +59.68 | 292,348 / 323,220 |

The [edge study](research.md#borrowed-edge-queries) compares the
bounded query with optimized Rust and the full caller with shipping
Rust. Restricting payload reads to the tie scan preserved all
outputs. Neither query nor layout timings establish parity.

The layout digest matched across 2,194 lines. The integrated median
was 46.61% slower by paired change and peak requested memory rose
by 30,872 bytes. The Rust control bounds were −42.83% to +41.99%.
The size of the slowdown is uncertain. The [copy profile](cow-profile.json)
found that eagerly copying clean input adds 6,274 peak bytes.
Keep shipping Rust.

* Core needs typed payload producers, generic drop, the future
  executor and the remaining module exports. Flow needs durable
  payload storage, release of public borrows and segmented maps for
  lengths beyond a single u32 loan.
* Bidi, itemization and preparation need caller-owned tables,
  shaper replies and cancellation through layout.
* Paint, selection and walk still need emission, shape handling,
  measurements, exclusion providers and visitor lifetimes.
* Edits need durable checkpoint publication, suffix reuse,
  reclamation and rollback. The fixture shapers remain Rust.
* [Blockers](BLOCKERS.md) include the compiler probes, the
  incomplete layout services and missing full Unicode files.
  The brief prohibited independent reviews. Astra 6.3, Fable
  and Neon remain open.

## Next work

Flow now matches inline boxes by full node key. Replacing the
remaining typed tables requires the paragraph loans and release
operations described in [the group instructions](LEAD-NOTES.md#flow).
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
