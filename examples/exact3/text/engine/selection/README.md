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
| Rust fragments in oracle/adapter | 727 |
| Rust probes, lifecycle tests and benchmark in oracle | 848 |
| Python staging, instrumentation, checks and benchmark in oracle | 1455 |
| K replay and private tests in oracle | 748 |
| check.sh and oracle/store.sh | 11 |

Python includes inline Rust edits and the fragments are staged in
sequence. Some are replaced again when installing the native owner.
These counts describe the checked-in sources, not the expanded adapter.

## Run from a checkout

Use the full checkout with Python 3, clang, ar, Node, the pinned Laser
and Lean checker, and Rust 1.100.1. Put the tools on PATH and set
LASER, LASER_LEAN_CHECK and K_PIN (or LASER_PIN). The runner checks
the actual compiler version. Set RUST_TREE to the Exact3 tree at the
revision in evidence.json for Rust comparisons. Cargo uses the local
registry with --locked --offline. Set ENGINE_SCRATCH or CARGO_TARGET_DIR
to a writable directory outside the sources. Use a separate directory
for each simultaneous run. The engine passes the scratch path in
RUSTFLAGS, so use one without spaces.

* `(unset RUST_TREE && ./check.sh build)` builds native64, Wasm and
  both native owners from the committed K.
* `./check.sh` records Rust answers, checks the compressed vectors,
  runs optimized, ASan/UBSan, Pilot and Wasm replay, and compares stock
  and adapted suites. It checks every controlled binding and both
  generated streams, then repeats integration with the producer groups.
* `./check.sh release` includes the ignored streaming and walk cases.
  Four conformance cases require external Unicode files.
* `./check.sh bench` times alternating pairs of settled offer batches.
* `./check.sh record` followed by `./check.sh test` refreshes and
  replays the scratch vectors. `./check.sh link` also runs integration.

The launcher prints its artifact directory, a selection subdirectory
of ENGINE_SCRATCH, CARGO_TARGET_DIR or a temporary directory in that
order. Check evidence.json and bench.json there. The launcher copies
the engine into scratch and uses the checkout's base snapshots read-only.
The parent runner receives evidence in its disposable group copy.
Mutation receipts in oracle/sweeps are reused only for matching inputs.

The flat-array helper te_selection_lookup reaches rung 2. Live balance
uses the native candidate table. K calls te_balance_kind and te_following
internally. A direct owner probe exercises te_selection_switch_queue.
See the per-entry controls and the three staged caller hashes in the
evidence for the scope of the binding checks.
