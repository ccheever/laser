# Line selection

Run `./check.sh` for the stock oracle, three-way replay, Lean builds,
Wasm execution and native integration with exact-text and exact-text-balance.
Use `./check.sh bench` for paired samples. The parent provides the frozen
schema, layout units, base libm and shared oracle infrastructure. Only the
files in join.txt enter the combined K library.

## Interface and ownership

This is the target interface. See coverage.csv for the subset verified at
runtime. Fields of public records travel in the corresponding frozen Te
rows. A plural field identifies an owner span. Absence uses 0xffffffff.
Rust retains the types behind foreign IDs while the providers are linked.

| Rust item | K counterpart | Owner |
|---|---|---|
| Settings, Default, applies, admit, admit_style, resolve_indent | TeSettings, te_settings_admit | Selection checks styles in order and commits indent after layout resolution. Layout owns properties and calc storage. |
| Exclusions | TeExclusions, TeExclusionBand, te_band_probe | Host supplies intervals. Selection retries height and chooses the first fit. |
| PlacedGlyph, PlacedAtomic, PlacedInline, PlacedTextRange | TePlacedGlyph, TePlacedAtomic, TePlacedInline, TePlacedTextRange | Paint stages rows and the accepted line owns their spans. |
| Line | TeLine | Selection releases rejected paints and transfers one result to the reader. |
| CachedRuns, IntoIterator, Deref, DerefMut, Debug, Drop | TeCachedRuns, TeCachedRun, retirement queue | Prepared core holds runs. Rust provides borrowed access, formatting and FragmentArena destruction. |
| Prepared::line_direction | te_line_direction | Selection borrows the resolved base at the first cell. |
| Prepared::new, new_editable, try_new | te_settings_admit, te_preparation_step | Selection admits settings before preparation allocates the core and optional edit state. |
| Prepared::min_content_width, max_content_width, minimum_line_width | te_intrinsic_step, te_minimum_width | Selection accumulates measured or painted contributions and rounds once. |
| Prepared::job, layout, LineJob, Default, next | TeLineJob, te_line_job_next | Selection owns the cursor, scan, retries and suspended paint. Synchronous layout drains the same job. |
| Measure, TabStop, CandidateAction | TeMeasure, te_tab_advance, te_classify_candidate | Selection updates only charged tabs and commits one action per candidate. |
| following, Following, Following::shows | te_hyphen_step, TeFollowing, te_following, te_shows | Selection consumes flow and level loans. |
| SpacedHyphen, selection_extension, shows, hidden_piece, decoration_displaces | TeSpacedHyphen, te_extension, te_shows, te_hidden_piece, te_displace | The prepared table owns the glyph handle. Selection returns visibility, range and signed advances. |
| BalanceSearch::poll, BalanceSelector, BalancePolicy | TeBalanceSearch, TeBalanceSelector, TeBalancePolicy, te_pair_begin, te_pair_ready | External selector owns search. Selection pins one outstanding measurement. |
| BalancedLines, Default, next, Prepared::balanced | TeBalancedLines, te_balanced_lines_next | Selection owns greedy fallback, forced prefixes, output order and paint cursor. |
| fits, FIT_ALLOWANCE | lu_fits, LU_FIT_ALLOWANCE | layout/unit |
| BreakFilter, BreakPoint, EditState, LineOffer, Prepared, PreparedCore, Preparation | TeBreakFilter, TeBreakPoint, TeEditState, TeLineOffer, TePrepared, TePreparedCore, TePreparation | prepare reexports |
| LineCursor, LineRange, TextBlockMetrics, TightWidthNeedsShaper, WalkOutcome | TeLineCursor, TeLineRange, TeTextBlockMetrics, TeWalkOutcome and tight width status | walk reexports |

## Measurement rule

The primary microbenchmark is a batch of settled offers including soft
edges and discretionary endings. Compare optimized Rust and checked native
K on identical rows, retaining raw alternating samples, checksums and peak
process RSS. Include boundary costs. This does not establish whole-engine
parity.
