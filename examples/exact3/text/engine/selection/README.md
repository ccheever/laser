# Line selection

Run `./check.sh` for the stock oracle, three-way replay, Lean builds,
Wasm execution and native integration with exact-text and exact-text-balance.
Use `./check.sh bench` for paired samples. The parent provides the frozen
schema, layout units, base libm and shared oracle infrastructure. The portable join follows
join.txt. The native join also reads native.txt. The invocation-scoped owners
TeSelectionOwner and TeSelectionLines are built separately by oracle/owner.py.

## Interface and ownership

The table includes the frozen target rows. See coverage.csv for the
subset verified at runtime. Fields of public records travel in the corresponding frozen Te
rows. A plural field identifies an owner span. Absence uses 0xffffffff.
Rust retains the types behind foreign IDs while the providers are linked.

| Rust item | K counterpart | Owner |
|---|---|---|
| Settings, Default, applies, admit, admit_style, resolve_indent | TeSettings, te_settings_default, te_settings_admit, te_selection_applies | K admits styles in order. Rust retains the resolved indent and the settings handle. Layout owns properties and calc storage. |
| Exclusions | TeExclusions, TeExclusionBand, te_band_probe | Host supplies intervals. Selection retries height and chooses the first fit. |
| PlacedGlyph, PlacedAtomic, PlacedInline, PlacedTextRange | TePlacedGlyph, TePlacedAtomic, TePlacedInline, TePlacedTextRange | K stores payloads and contiguous placement spans for refits and synchronous output. |
| Line | TeLine | K chooses a winner and retains sealed frames. Rust converts the public result. |
| CachedRuns, IntoIterator, Deref, DerefMut, Debug, Drop | TeCachedRuns, TeCachedRun, retirement queue | Prepared core holds runs. Rust provides borrowed access, formatting and FragmentArena destruction. |
| Prepared::line_direction | te_line_direction | Selection borrows the resolved base at the first cell. |
| Prepared::new, new_editable, try_new | te_settings_admit, te_preparation_step | Selection admits settings before preparation allocates the core and optional edit state. |
| Prepared::min_content_width, max_content_width, minimum_line_width | te_intrinsic_step, te_minimum_width | K projects dense cell and style columns, clips cached run ranges, accumulates widths and rounds once. |
| Prepared::job, layout, LineJob, Default, next | TeLineJob, te_line_job_next, te_selection_seek, te_selection_break | K drives publication, break lookup, candidate queues and refits. Rust holds the paint and drains the synchronous job. |
| Measure, TabStop, CandidateAction | TeMeasure, te_tab_advance, te_classify_candidate | Selection updates only charged tabs and commits one action per candidate. |
| following, Following, Following::shows | te_hyphen_step, TeFollowing, te_following, te_shows | Selection consumes flow and level loans. |
| SpacedHyphen, selection_extension, shows, hidden_piece, decoration_displaces | TeSpacedHyphen, te_extension, te_shows, te_hidden_piece, te_displace | TeDiscretionary stores the ordinal of the prepared glyph handle. Selection returns visibility, range and signed advances. |
| BalanceSearch::poll, BalanceSelector, BalancePolicy | TeBalanceSearch, TeBalanceSelector, TeBalancePolicy, te_selection_pair | External selector owns search. Selection pins one outstanding measurement. |
| BalancedLines, Default, next, Prepared::balanced | TeBalancedLines, te_balanced_lines_next, TeSelectionOwner | K owns greedy lines, output batches, TeBreakEntry prefixes, selected ends and the live TeMeasurePair. Rust polls the search and paint providers. |
| unit, height | te_selection_unit, te_selection_height | K converts and rounds supplied metrics. |
| fits, FIT_ALLOWANCE | lu_fits, LU_FIT_ALLOWANCE | layout/unit |
| BreakFilter, BreakPoint, EditState, LineOffer, Prepared, PreparedCore, Preparation | TeBreakFilter, TeBreakPoint, TeEditState, TeLineOffer, TePrepared, TePreparedCore, TePreparation | prepare reexports |
| LineCursor, LineRange, TextBlockMetrics, TightWidthNeedsShaper, WalkOutcome | TeLineCursor, TeLineRange, TeTextBlockMetrics, TeWalkOutcome and tight width status | walk reexports |

## Measurement rule

The primary microbenchmark is a batch of settled offers including soft
edges and discretionary endings. Compare optimized Rust and checked native
K on identical rows, retaining raw alternating samples, checksums and peak
process RSS. Include boundary costs. This does not establish whole-engine
parity.


## Verified boundary

K allocates numeric queues, bands, greedy endpoints, candidate rows,
forced prefixes and chosen ends in a native session. Its portable cursor
decides whether to retry, resume or publish. Glyphs and other foreign
payloads stay with their provider. The extension reads TeSpacedHyphen
as a borrowed row. Its glyph ID is local to the one borrowed run and is never
dereferenced. The prepared table and the shaper own that run.

Rust still reads the prepared flow, styles, filters, boxes, runs and
glyphs. It drives the provider calls, charges shared budgets, keeps
PaintJob values across yields, and retires CachedRuns. The
callback and storage limits are recorded in NOTES.md. The rows for
lines.rs and lines/balance.rs remain partial.

A TeSelectionLines session owns either one intrinsic projection, a discretionary table,
a refit cache or an output batch. The projection walks TeFlowSlot, TeCellColumn
and TeRunRange arenas. Each published TeLine has a sealed TePlacementSpan.
The adapter passes one placement per call. It preserves original source
offsets as u64 and glyph floats by bits. The final text-range group
reserves its exact count when returning to Rust.

The measurement cursor builds the discretionary table once. The hidden
piece query uses a short-lived table. Widths preserve their source bits.
The ordinal of each glyph run refers back to the borrowed shaping table.

## Scaffolding

Physical line counts exclude the parent's tools, generated bindings,
vendor code and shared records. Only the eight production K files count
toward the implementation. All entries below are scaffolding.

| Source | Lines |
|---|---:|
| Rust fragments in oracle/adapter | 723 |
| Rust probes, lifecycle tests and benchmark in oracle | 813 |
| Python staging, instrumentation, checks and benchmark in oracle | 1284 |
| K replay and private tests in oracle | 672 |
| check.sh and oracle/store.sh | 33 |

Python includes inline Rust edits and the fragments are staged in
sequence. Some are replaced again when installing the native owner.
These counts describe the checked-in sources, not the expanded adapter.

Run from this directory with the lane environment loaded. Outside the
lane use RUST_TREE, CARGO_TARGET_DIR, LASER, LASER_LEAN_CHECK,
LASER_CACHE_DIR, LASER_PIN and the pinned Rust toolchain. The default
check records fresh answers, compares the compressed vectors, checks
three native test arms and Wasm, runs the stock and adapted Cargo suites,
and repeats integration with the producer groups. The mutation receipts
in oracle/sweeps are reused only for matching inputs. The default run
writes evidence.json. For iteration, run `./check.sh record` before
`./check.sh test` to refresh the scratch vectors.
