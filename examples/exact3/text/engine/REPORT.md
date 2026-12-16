# Exact-text integration report

Six source files covering **2,673 physical lines** are complete at
rung 3. They cover [graphemes and line breaks](coverage.csv),
[direction, isolate sequences and CSS](bidi/coverage.csv) and the
[paint end walk](paint/coverage.csv). Keep shipping Rust. Two paired runs
of the merged owners show substantial item collection regressions.
Layout uses 230,124 more peak requested bytes.

[Assignments](GROUPS.tsv) keep core with the lead. Flow has its own
lane. The eight group directories retain their owners' files.
All 25 shared interfaces are published. Seven have completed callers.

The [dependency ranking](SEAMS.tsv) counts overlapping callers in full.
[Group instructions](LEAD-NOTES.md) map each import to its callers.
See the [fixed layouts and ownership contracts](EXPORTS.md) and
[interfaces still needed from layout](NEEDS.md).

## Coverage

The rung describes the work actually called in a file. The line
count measures the whole file using newline bytes. This removes
one terminal empty field per file from the original brief. Counts in
older group ledgers are normalized here. Six of 24 sources are
complete, 17 partial and one untouched. Of 13 test files, six are
replayed, six have partial coverage and one supplies fixtures.

| Rung | Source files | Source lines | Test files | Test lines |
|---|---:|---:|---:|---:|
| 0 | 1 | 30 | 1 | 89 |
| 1 | 0 | 0 | 0 | 0 |
| 2 | 0 | 0 | 0 | 0 |
| 3 | 23 | 12633 | 12 | 4178 |
| 4 | 0 | 0 | 0 | 0 |
| Total | 24 | 12663 | 13 | 4267 |

## Shared interfaces by dependency size

The row and line numbers show the original dependency footprint.
[Publication checks](shared/checks.tsv) give the original results in dependency order.
The latest [joined evidence](shared/evidence.json) uses the refreshed
layout dependency. The [run history](research.md) explains the costs
and includes the author's design assessment.

| Interface | Module | Waiting rows | Lines | State |
|---|---|---:|---:|---|
| Flow.cells | [flow](shared/flow.lsrk) | 17 | 10,113 | adopted |
| Flow.sources / cell_styles / indices | [columns](shared/columns.lsrk) | 12 | 7,954 | adopted |
| bidi::Paragraph | [levels](shared/levels.lsrk) | 12 | 7,751 | adopted |
| PreparedCore / PreparedRef | [prepared_refs](shared/prepared_refs.lsrk) | 13 | 7,575 | published |
| Shaper / IsolatedShape | [shape_wait](shared/shape_wait.lsrk) | 9 | 7,300 | published |
| BreakPoint / CssBreak | [breaks](shared/breaks.lsrk) | 9 | 6,767 | adopted |
| Itemization.runs / InlineBox | [runs](shared/runs.lsrk) | 9 | 6,662 | published |
| CachedRun / SafeBits | [safety](shared/safety.lsrk) | 8 | 6,523 | published |
| Work / checkpoint | [checkpoints](shared/checkpoints.lsrk) | 10 | 4,764 | adopted |
| Line / PlacedGlyph / PlacedInline | [placements](shared/placements.lsrk) | 6 | 4,257 | published |
| Items / ItemKind / AtomicCell | [item_rows](shared/item_rows.lsrk) | 7 | 3,963 | published |
| PaintJob / Ends | [paint_state](shared/paint_state.lsrk) | 5 | 3,787 | published |
| Parts&lt;T&gt; / retirement queue | [retirement](shared/retirement.lsrk) | 5 | 2,404 | published |
| SpacedHyphen / Following | [discretionary](shared/discretionary.lsrk) | 3 | 2,338 | published |
| BalanceSelector / BalanceSearch | [balance_poll](shared/balance_poll.lsrk) | 3 | 2,025 | published |
| BreakInput / strict / segmentation | [projection](shared/projection.lsrk) | 3 | 1,899 | adopted |
| Exclusions | [bands](shared/bands.lsrk) | 2 | 1,811 | published |
| Alignment.groups / by_inline | [alignment_map](shared/alignment_map.lsrk) | 2 | 1,657 | published |
| Pieces.indices / descendant_fragments | [piece_map](shared/piece_map.lsrk) | 2 | 1,642 | published |
| bidi::Status / isolate links | [isolates](shared/isolates.lsrk) | 3 | 1,414 | adopted |
| Independent source endpoints | [mapped_sources](shared/mapped_sources.lsrk) | 2 | 1,130 | published |
| ParagraphState / CachedLine / Restart | [cache_rows](shared/cache_rows.lsrk) | 3 | 1,117 | published |
| StyledSource.pieces | [source_pieces](shared/source_pieces.lsrk) | 3 | 1,117 | published |
| LineCursor / visitor | [visitor](shared/visitor.lsrk) | 1 | 751 | published |
| UTF8 scan loan | [utf8_loan](shared/utf8_loan.lsrk) | 2 | 455 | published |

The [paint adapter](paint/oracle/adapter/ends.rs) supplies the requested
flow row and existing trim lookup. K owns the cursor, work charge, trim
restoration, end selection, discretionary position and skipped space.
The [original paint-bound test](paint/evidence.json) passes the control
and fails separately for a skipped call and a replaced charge. The
direction and CSS owners also use the shared columns, level rows,
checkpoints, breaks, projection and isolate links.

The [mapped source trial](research.md#independent-source-endpoints)
preserved `100..3` for both an authored tab and a collapsed space.
All 15 seeded changes to that module were refused at the fast stage.
The [initial failures](BLOCKERS.md#mapped-sources-and-the-benchmark-link)
include a duplicate import, a Rust link mismatch and the missing
store library. Flow still uses its own append paths in the branch.

## Evidence by group

The [combined check](evidence.json) and [isolated group reruns](group-lean.json)
use compiler 3214567e and Exact3 fa6a2bcc. Each lane keeps its own
evidence. The lead builds scratch copies of all eight group directories.
Counts below separate the three native arms, optimized C, ASan/UBSan
and Pilot, from Wasm. Replaying a vector in more modes adds tests only.

| Group | Rust vectors | Tests per native arm | Wasm tests | Targeted changes refused |
|---|---:|---:|---:|---:|
| core | 1,927 | 57 | 24 | 73 |
| flow | 762 | 238 | 34 | 81 |
| bidi | 5,640 | 117 | 117 | 52 |
| itemize | 401 | 14 | 14 | 16 |
| prepare | 158 | 4 | 4 | 13 |
| paint | 833 | 14 | 14 | 21 |
| selection | 7,384 | 37 | 37 | 16 |
| walk | 1,084 | 10 | 10 | 15 |
| edit | 2,033 | 19 | 19 | 16 |
| [Lead queries](queries.json) | 256 | 46 | 46 | 5 |
| [Shared imports](shared/evidence.json) | 0 | 27 | 27 | 0 |
| [Window replay](window-replay.json) | 0 | 42 | 42 | 0 |
| [Frozen record transport](oracle/row_probe.py) | 0 | 78 | 78 | 0 |
| [Sibling smoke test](oracle/imports/native.lsrk) | 0 | 1 | 0 | 0 |
| [Arena refusal probe](oracle/budget_probe.lsrk) | 0 | 1 | 0 | 0 |
| Total | 20,478 | 705 | 466 | 308 |

The [build command](README.md#reproducing-the-combined-check)
joins six owners in one program. The [joined graph](shared/evidence.json)
has 1,507 symbols on both targets. Lean approved 2,027 sites and
kept 1,125 runtime checks per target. There were zero counterexamples.
A [clean clone](research.md#clean-integration-checkout-at-31a620780c)
at 31a620780c still emitted `usage: ./check.sh [bench]`. The integration
branch needs the lead commits. After a local fast-forward to 62589d6ef9
the guarded build took **19.48 seconds**. It called Laser verify and
build once per target with Lean. The guard blocked Cargo, rustc and
Laser tests. In that checkout the full `./check.sh` passed in
1,175.16 seconds including Rust tests, generated cases and injected
faults. It reproduced the committed evidence with a clean working
tree. The joined source, native object and Wasm binary matched the
guarded build byte for byte. All 78
frozen records crossed sibling calls as arguments, editable arguments,
results and pairs of editable rows. Both transport builds approved
838 sites with zero residuals.

[Lead query tests](queries.json) preserve 96 inline sequences of
3,120 operations and 160 public edge queries. Both recorded byte
streams matched the original SHA-256 values. The same probes exercise
changing generations, empty intervals, tied edges and full-width
keys. The integrated inline stack now lives in TeItemsOwner. The lead
uses the compact flow queries for bounded edge keys and its
[full-width cursor](core/edges.lsrk) for the wide cases.

[Targeted checks](mutation-checks.json) include the 81
[flow tests](flow-directed.json), 52 bidi changes and five lead stack
faults. Positive suites run on every check. The [historical samples](sample-inputs.json)
cover 12 stack and 16 edge changes. The saved inline sample predates
the move to core. The retained test suffix is byte-identical.
Across the root and group mutation-sample.tsv files, 421 of 426
historical changes were refused. [Core and former flow samples](mutation-survivors.tsv)
and [walk](walk/mutation-survivors.tsv) explain five equivalent
survivors. The current [flow sweep inputs](flow/oracle/sweeps/inputs.json)
use a separate ledger. These samples are separate from the directed
changes above.

Stock and integrated suites each passed 81 default engine tests,
three additional release tests, three balance tests and 12 typeset
tests. The six local Unicode tests are part of the default 81.
They now have [15 case-specific checks](skips.json) of the scanner,
direction and line calls. All 15 detected the omitted call. This
places the local portion at rung 3. The four external Unicode tests
remain unavailable, so the file stays partial.
The harness matched 325 supplemental values and observed all 139
required returns. [Fault injection](skips.json) rejected 139 skipped
calls and seven wrong answers. They cover four scanner modes, the
paragraph descriptor, the public item projection and text continuity.
The old and new scanner paths each passed eight cancellation cases.
The [trial log](BLOCKERS.md#combined-flow-and-bidi-trials) explains the
original missing calls and the change to the decoration witnesses.

The [generator](generated.json) compared 1,000,137 valid inputs and
31,378 malformed inputs. The scanner replay ran 2,479 executions
per backend from 1,611 recorded cases. The high-offset tests used
small loans with virtual positions above 4 GiB.

The [repository checks](BLOCKERS.md#repository-gate-on-3214567e)
passed together in 34.30 seconds on 0517b3b4e0. They covered seven
budget categories, 22 cap tests, issue formatting and 2,475 references
in 337 LLP documents. A later run hit the wrapper deadline during
reference validation. The same check passed alone in 38.25 seconds.
The full wrapper passed again in 56.18 seconds.
After the mapped source and allocation checks landed locally, the
wrapper passed in 47.73 seconds with 22 cap tests, 337 LLP documents,
2,475 references and zero unchecked references.
After the Unicode checks were added, reference validation exceeded
the wrapper deadline. The [standalone check](BLOCKERS.md#repository-gate-on-3214567e)
passed in 62.67 seconds. The full wrapper passed on retry in 55.93
seconds with the same 60-second budget.

## Cost and blockers

The six owner sources in the benchmark match the combined check.
The [earlier run](before-owners-bench.json) predates the merge of the
flow and bidi owners. Its timing and allocation figures are separate.
[Raw pairs](bench.json) cover 31 workloads. The bounds are the fifth
and seventeenth ordered changes among 21 pairs with alternating
execution order. Peak bytes count requested heap allocations. The
public trials include the conversion to the Rust return type.
The [study](research.md#integrated-profiling-and-repeat) also compares
equivalent Rust loops with caller-provided output buffers.

| Case | Rust median ns | K path median ns | Change (%) | Bounds (%) | Peak Rust / K |
|---|---:|---:|---:|---:|---:|
| Edge queries | 949,750 | 4,948,625 | +421.44 | +415.98 to +426.75 | 0 / 0 |
| 128 inline boxes | 634,917 | 1,297,000 | +101.89 | +57.90 to +153.06 | 161,876 / 233,096 |
| Bounded stack | 870,583 | 1,772,000 | +113.18 | +100.17 to +206.85 | 0 / 0 |
| Nested Items | 108,459 | 1,728,875 | +1469.63 | +1219.82 to +1629.47 | 349,184 / 1,385,208 |
| Text collection | 480,750 | 3,064,791 | +546.89 | +447.98 to +664.79 | 19,115 / 63,164 |
| White space | 1,301,291 | 2,405,500 | +84.76 | +53.81 to +143.94 | 67,552 / 78,312 |
| ASCII graphemes | 842,458 | 3,565,458 | +295.47 | +233.04 to +450.27 | 2,064 / 2,064 |
| Corpus graphemes | 3,395,083 | 3,532,917 | +3.19 | +2.42 to +4.49 | 24,576 / 25,344 |
| ASCII lines | 46,681,417 | 86,633,500 | +85.18 | +45.47 to +116.64 | 4,368 / 32 |
| Corpus lines | 5,244,459 | 5,036,750 | +2.30 | -19.31 to +38.73 | 149,376 / 12,672 |
| Direction | 5,769,666 | 11,285,708 | +89.70 | +57.52 to +115.08 | 208,036 / 278,960 |
| Itemization | 9,380,041 | 13,632,875 | +44.77 | -0.52 to +48.90 | 24,213 / 53,956 |
| Preparation | 34,230,333 | 60,996,208 | +72.05 | +40.20 to +124.01 | 289,692 / 522,472 |
| 512 places | 102,709 | 339,834 | +242.09 | +147.46 to +344.85 | 145,888 / 145,888 |
| Paint | 5,785,042 | 9,574,042 | +65.36 | +48.66 to +111.41 | 157,280 / 169,566 |
| Walk | 3,828,958 | 7,611,666 | +104.48 | +59.61 to +136.49 | 7,912 / 20,226 |
| 32 edits | 935,375 | 2,304,167 | +142.45 | +116.64 to +217.67 | 53,966 / 88,058 |
| Layout | 9,865,083 | 17,189,000 | +74.78 | +56.27 to +93.71 | 292,348 / 522,472 |

The [edge study](research.md#borrowed-edge-queries) compares the
bounded query with optimized Rust and the full caller with shipping
Rust. Restricting payload reads to the tie scan preserved all
outputs. Neither query nor layout timings establish parity.

The layout digest matched across 2,194 lines. The [first run](first-owners-bench.json)
showed a 24.89% paired slowdown with bounds of −24.38% to +120.09%.
The repeat was 74.78% slower with bounds of +56.27% to +93.71%.
The Rust control bounds on the repeat were −5.16% to +32.44%.
The host was busy. These observations cannot establish parity.

[Allocation tracing](research.md#cost-of-the-merged-owners) gave the
same peaks in both runs. At the layout peak CSS held 376,576 bytes
and the Rust heap held 145,896. The total was 230,124 bytes above
shipping Rust. Nested item collection also regressed, with a peak
of 1,385,208 bytes against 349,184 for Rust. The separate
[copy profile](cow-profile.json) still shows that eagerly copying
clean input adds 6,274 peak bytes. Keep shipping Rust.

* Core needs typed payload producers, generic drop, the future
  executor and the remaining module exports. Flow needs durable
  payload storage, release of public borrows and segmented maps for
  lengths beyond a single u32 loan.
* Itemization and preparation need caller-owned tables,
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
| `src/bidi.rs` | bidi | src | 1014 | complete | 3 |
| `src/bidi/sequence.rs` | bidi | src | 171 | complete | 3 |
| `src/edit.rs` | edit | src | 601 | partial | 3 |
| `src/edit/source.rs` | edit | src | 179 | partial | 3 |
| `src/grapheme.rs` | core | src | 118 | complete | 3 |
| `src/itemize.rs` | itemize | src | 810 | partial | 3 |
| `src/itemize/fallback_tests.rs` | itemize | test | 409 | replayed | 3 |
| `src/items.rs` | flow | src | 787 | partial | 3 |
| `src/lib.rs` | core | src | 30 | untouched | 0 |
| `src/linebreak.rs` | core | src | 337 | complete | 3 |
| `src/linebreak/css.rs` | bidi | src | 697 | complete | 3 |
| `src/lines.rs` | selection | src | 1210 | partial | 3 |
| `src/lines/balance.rs` | selection | src | 214 | partial | 3 |
| `src/lines/hyphen.rs` | selection | src | 156 | partial | 3 |
| `src/lines/paint.rs` | paint | src | 1276 | partial | 3 |
| `src/lines/paint/alignment.rs` | paint | src | 381 | partial | 3 |
| `src/lines/paint/ends.rs` | paint | src | 336 | complete | 3 |
| `src/lines/paint/fast.rs` | paint | src | 619 | partial | 3 |
| `src/lines/paint/tests.rs` | paint | test | 316 | replayed | 3 |
| `src/lines/pieces.rs` | paint | src | 366 | partial | 3 |
| `src/lines/prepare.rs` | prepare | src | 906 | partial | 3 |
| `src/lines/prepared.rs` | prepare | src | 493 | partial | 3 |
| `src/lines/scheduling_tests.rs` | prepare | test | 167 | partial | 3 |
| `src/lines/tests.rs` | selection | test | 266 | partial | 3 |
| `src/lines/walk.rs` | walk | src | 751 | partial | 3 |
| `src/shaping.rs` | itemize | src | 667 | partial | 3 |
| `src/whitespace.rs` | flow | src | 343 | partial | 3 |
| `src/work.rs` | core | src | 201 | partial | 3 |
| `tests/collapse_normal.rs` | flow | test | 65 | replayed | 3 |
| `tests/css_text_and_shaping.rs` | selection | test | 865 | partial | 3 |
| `tests/inline_edits.rs` | edit | test | 337 | partial | 3 |
| `tests/place_rule.rs` | selection | test | 211 | partial | 3 |
| `tests/prepared_footprint.rs` | prepare | test | 225 | replayed | 3 |
| `tests/streaming_edits.rs` | edit | test | 444 | replayed | 3 |
| `tests/support/mod.rs` | core | test | 89 | untouched | 0 |
| `tests/unicode_conformance.rs` | core | test | 229 | partial | 3 |
| `tests/walk_and_tight.rs` | walk | test | 644 | replayed | 3 |
