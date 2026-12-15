# Exact-text integration report

All 24 shared interfaces are available. One has an integrated consumer
and 23 await migration. The 29 waiting paths span 14,737 distinct lines.
Only [the paint end walk](paint/coverage.csv) moved from partial to
complete at rung 3. Its 337 lines include the original Rust tests.
Keep shipping Rust.

The [dependency ranking](SEAMS.tsv) counts overlapping callers in full.
[Group instructions](LEAD-NOTES.md) map each import to its callers.
See the [fixed layouts and ownership contracts](EXPORTS.md) and
[interfaces still needed from layout](NEEDS.md).

## Coverage

The rung describes the work actually called in a file. The line
count measures the whole file. Of 24 source files, one is complete,
22 are partial and the module root remains Rust. Of 13 test files,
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

| Group | Rust vectors | Tests per native arm | Wasm tests | Targeted changes refused |
|---|---:|---:|---:|---:|
| [core](evidence.json) | 1927 | 48 | 15 | 64 |
| [flow](flow/evidence.json) | 762 | 223 | 33 | 65 |
| [bidi](bidi/evidence.json) | 3524 | 47 | 47 | 35 |
| [itemize](itemize/evidence.json) | 401 | 14 | 14 | 16 |
| [prepare](prepare/evidence.json) | 158 | 4 | 4 | 13 |
| [paint](paint/evidence.json) | 833 | 14 | 14 | 21 |
| [selection](selection/evidence.json) | 7384 | 37 | 37 | 16 |
| [walk](walk/evidence.json) | 1084 | 10 | 10 | 15 |
| [edit](edit/evidence.json) | 2033 | 19 | 19 | 16 |
| [Shared imports](shared/evidence.json) | — | 25 | 25 | — |
| Total | 18,106 | 441 | 218 | 261 |

The [combined run](evidence.json) used compiler 335a4d45 and
Exact3 fa6a2bcc. The 39 vector streams are test inputs
and answers recorded from Rust. The native arms were optimized C,
ASan/UBSan and Pilot. Each shared module also ran through the import
graph on wasm32. The complete joined build had 1,404 symbols,
1,389 Lean-approved sites and 876 residual checks on each target,
with zero counterexamples. Residual checks still execute at runtime.

The separate kmutate sample rejected 320 of 323 changes.
The three surviving changes are in [core and flow](mutation-survivors.tsv)
and [walk](walk/mutation-survivors.tsv). Their equivalence arguments
are the author's. The [shared sample](shared/mutation-sample.tsv)
rejected all 123 changes. Eight mutations of the updated paint end
walk also failed. Samples for unchanged files retain their earlier
pins. The [research log](research.md#failed-attempts-and-follow-up-checks)
records the initial timeouts, missed cases and subsequent fixes.

Stock and integrated runs each passed 81 default engine cases,
three additional release cases, three balance cases and 12 typeset
cases. Four full Unicode cases require external data. The harness
checked all 99 required native returns. [Forced early returns](skips.json)
failed 99 targeted runs, including 6 using the supplemental probe.
That probe compares 292 values separately from the stock suites.
The [native generator](generated.json) checked 1,000,137 valid inputs
and 31,378 malformed inputs. These supplemental checks do not
raise coverage.

The [repository gate](BLOCKERS.md#repository-gate-on-the-refreshed-checkout)
passed in 33.63 seconds on the final run, including 22 cap tests.
Two earlier runs timed out during metadata validation. Each
component also passed separately.

## Cost and blockers

[Paired measurements](bench.json) include 27 workloads. Each case below
uses 21 alternating triples. The bounds are the fifth and seventeenth
ordered paired changes. Peaks count requested bytes. Timing includes
the Rust caller and conversions on the K path. Shipping Rust is the
reference for these public calls.

| Case | Rust median ns | K path median ns | Change (%) | Bounds (%) | Peak Rust / K |
|---|---:|---:|---:|---:|---:|
| 512 places | 103,375 | 166,792 | +60.70 | +29.08 to +66.07 | 145,888 / 145,888 |
| Paint | 6,241,000 | 9,413,583 | +52.29 | +4.59 to +168.80 | 157,280 / 157,330 |
| Layout | 11,137,875 | 15,679,750 | +52.27 | -24.91 to +117.61 | 292,348 / 317,644 |

The complete paragraph output matched. These shared-machine measurements
do not establish parity. The [copy profile](cow-profile.json) also
shows a 6,274-byte clean-input penalty for eager allocation.

* Core and flow need persistent typed payloads and a bounded chunked
  text owner. The native scan still rejects loans beyond i32::MAX bytes.
* Bidi, itemization and preparation must migrate caller-owned tables,
  retain shape replies and release cancelled work through layout.
* Paint, selection and walk still use host emission, shapes, measurements,
  provider callbacks and visitor lifetimes.
* Edits still need durable checkpoint publication, suffix reuse,
  reclamation and rollback. The module root and fixture shapers stay Rust.
* [Compiler and input blockers](BLOCKERS.md) include the field-guard
  reproducer and missing Unicode files. The brief prohibited independent
  reviews. Astra 6.3, Fable and Neon remain open. No production replacement
  is supported.

## Files

Each group has a disjoint coverage table. Paths omit text/engine/.

| Path | Group | Kind | Lines | Status | Rung |
|---|---|---|---:|---|---:|
| `src/bidi.rs` | bidi | src | 1015 | partial | 3 |
| `src/bidi/sequence.rs` | bidi | src | 172 | partial | 3 |
| `src/edit.rs` | edit | src | 602 | partial | 3 |
| `src/edit/source.rs` | edit | src | 180 | partial | 3 |
| `src/grapheme.rs` | core | src | 119 | partial | 3 |
| `src/itemize.rs` | itemize | src | 811 | partial | 3 |
| `src/itemize/fallback_tests.rs` | itemize | test | 410 | replayed | 3 |
| `src/items.rs` | flow | src | 788 | partial | 3 |
| `src/lib.rs` | core | src | 31 | untouched | 0 |
| `src/linebreak.rs` | core | src | 338 | partial | 3 |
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
