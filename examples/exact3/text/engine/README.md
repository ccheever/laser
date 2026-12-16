# exact-text in Laser K

This is the interface index for the experimental engine at Exact3 fa6a2bcc.
The [aggregate report](REPORT.md#files) covers every Rust file.
The [core ledger](coverage.csv) and each group’s coverage.csv
record each assigned path once.
An entry below reserves a name and assigns ownership. A type declaration
alone earns no coverage. Shipping Rust stays in place.

[PLAN.md](PLAN.md) defines the group boundaries, the numeric tags, the
pending-work protocol and the release order. [shared.lsrk](shared.lsrk)
holds the original value schema. The [sibling modules](EXPORTS.md)
add typed storage and callbacks. The owner in each row controls writes, publication
and retirement. A scalar result transfers directly to the caller. A returned
descriptor borrows its named table unless ownership explicitly transfers.
Only the owner holds durable references. There are no process globals.

## Shared modules

The [ranked inventory](SEAMS.tsv) counts each waiting file once per
seam. The totals overlap. See [stable interfaces](EXPORTS.md),
[group instructions](LEAD-NOTES.md) and [other owners](NEEDS.md).
Run `./check.sh seams` for native and Wasm sibling tests and both
joined builds. The default run also checks the Rust callers. Stage
the named shared files beside a consumer in scratch. The compiler
requires sibling basenames. Each publication has a result in
[checks.tsv](shared/checks.tsv). The check verifies the catalog against
the group assignments, waiting paths, exports and sibling tests.
For source pairs from different fragments, use the
[mapped operations](EXPORTS.md#independent-source-endpoints).
They preserve both coordinates while enforcing byte bounds.
The paint end walk, bidi and CSS use seven shared modules in
completed source files. Use the [caller contracts](EXPORTS.md#caller-contracts)
for sibling dependencies, optional values and lifetime rules.

## Integrated scope

All nine [groups](GROUPS.tsv) have implementations and checks.
The [root check](check.sh) runs each group in a separate copy,
links the K modules and stages the integrated Rust callers. The
per-group coverage tables name the behavior exercised at each rung.
The planned interface below is wider than the current bindings.
See each group's oracle/native.txt for the measured engine exports.
Itemize lists two additional public calls in
[itemize/oracle/supplement.txt](itemize/oracle/supplement.txt).
The joined source includes all seven owners. The full check also
builds each native owner binding separately for the Rust callers.

The [record transport test](oracle/row_probe.py) writes and reads all
380 fields of the 78 frozen records across a sibling import. Use the
[explicit import recipe](PLAN.md#shared-data-and-linkage). The separate
[inline stack](core/inline.lsrk) uses its own private backing row.
The K function commits a live prefix by depth and accepts the next
operation on a fresh loan. No borrowed pointer survives a call. The integrated
item owner holds its own stack. [Query tests](queries.json) compare the
borrowed operations and full-width edges with the Rust implementation.

| Group | Work in K | Rust still needed |
|---|---|---|
| Core | Grapheme and line scans, pause, publication, work and page decisions | Module root, typed queues, future polling and projection to public vectors |
| Flow | Run splitting, inline stack, borrowed edge search, decoration, whitespace, UTF-16 and byte indexes, cell and side-table construction | Typed payloads and borrowed views |
| Bidi | Direction, sequence and isolate storage, level and visual operations, CSS projection and break decisions | Polling, typed output and external segmentation metadata |
| Itemize | Script, context, fallback, cache and isolated shape decisions, validation and glyph storage | Typed input and result loans, shaper calls and polling |
| Prepare | Paragraph splitting, intrinsic breaks and preparation decisions | Suspended preparation and typed caches |
| Paint | Piece placement, extents, end scans and cluster sums | Emission, shape replies and line construction |
| Selection | Widths, tab stops, hyphen and balance decisions | Selector, exclusion provider, prefix tables and pending measurements |
| Walk | Candidate summaries, precision guard and tight-width search | Borrowed visitor, run lookup and measurement callbacks |
| Edit | Styled splice, admission, offset shifts and convergence bounds | Restart state, rollback, suffix publication and release |

## Reproducing the combined check

Run `./check.sh build` to build just the joined K program. Supply
`LASER`, `LASER_LEAN_CHECK` and `LASER_CACHE_DIR`. This works in a
clean Laser checkout with no Rust sources. It uses the same
[assembly and build](oracle/groups.py) as the combined check. It
verifies the program with Lean and builds it in release mode for
native64 and wasm32. It compiles the native C output with Clang.
It runs no tests, invokes neither Cargo nor rustc and leaves the
evidence files unchanged. The builder checks the production sources
on disk against the files included by the core, shared and group
assemblies. An omitted group, an unlisted production file or a missing
owner declaration fails the build before compilation.

The output directory is `exact-text-build` under the first available
of `ENGINE_SCRATCH`, `CARGO_TARGET_DIR` and `TMPDIR`, falling back to
`/tmp`. Use absolute paths. Inspect `joined.lsrk`, `joined.o` and
`joined.wasm` there. The command prints the source digest and Lean
counts after both builds succeed.

Run `./check.sh` with the lane environment. Each group runs from a
scratch copy in dependency order. The group scripts regenerate the
Rust vectors and replay every positive suite. The check then builds
the joined graph, the import probes and the staged Rust suites, and
reruns the generated corpus and ABI fault controls.

Only previously refused mutations are eligible for reuse. The
[ledger](mutation-checks.json) binds the lead's results to the exact
mutant, ordered positive suites, verifier, pins, host and vendored
files. The flow check validates its own [directed tests](flow-directed.json)
against joined code and recorded inputs in scratch. Bidi compiles
each family of faults together with unchanged controls. The lead
checks the resulting program and counts from that run. Itemize checks
the original script, control and mutated source for each saved key.
The parent verifies its sample, source and rejection hashes against
the isolated run. The [frozen runners](oracle/group_fixtures/README.md)
serve only the two groups that bound evidence to them. Every positive
suite runs again. The [sample manifest](sample-inputs.json) keeps the
original flow labels for the lead's inline and edge samples. The
inline program dropped a prefix of unrelated flow declarations.
Its retained test bytes and both sets of vectors are checked again.

For a changed K file or changed vectors, set `TMPDIR` to the completed
check directory. Use `python3 oracle/mutate.py 16 core/edges` for that
file, or `python3 oracle/shared_mutate.py 5 flow` for the shared flow
module. Both drivers require explicit file names, cap each sample at
40 and use one worker. The fast stage compiles the fixed vectors with
Lean and the native development backend. It stops at the first wrong
answer. Only faults that get past this stage reach the full command.
For owner-only modules the runner compiles the Rust observer once and
links it with each changed K library. Neither path rerecords Rust.

Inspect every survivor. Extend the cases or document equivalence
before replacing the file's rows in its mutation-sample.tsv. Preserve
the first seven columns of results.tsv and prefix the path with its
group. Run `python3 oracle/sample_check.py --record core/edges` with
the same file key to check the results against the current inputs and
save their hashes. The next combined run verifies those hashes.

## Public Rust surface

Nested modules re-export into the module named in the table. Fields retain
their Rust names except that bytes, source, cells and ranges expand to
half-open start/end indices, NodeKey and FontId expand to their two words,
inline becomes inline_pos, float storage adds a bits suffix, and collections
become span IDs. Variant numbers follow Rust declaration order. Payloads
and optional rows stay in the owner's tables. Derived copy, equality and
debug formatting carry no independent state. The adapter reconstructs the
Rust view and uses the Rust test shapers, closures and fixture providers.

### bidi

| Rust item | K symbol | Owner |
|---|---|---|
| `mod bidi` | `bidi/` | Directional analysis |
| `controls` | `te_controls` | Directional analysis |
| `Checkpoint` | `TeCheckpoint` | Directional analysis |
| `Checkpoint::compatible` | `te_checkpoint_compatible` | Directional analysis |
| `Paragraph` | `TeParagraph` | Directional analysis |
| `VisualLine` | `TeVisualLine` | Directional analysis |
| `Paragraph::level` | `te_paragraph_level` | Directional analysis |
| `Paragraph::line` | `te_paragraph_line` | Directional analysis |
| `Paragraph::line_with_base` | `te_paragraph_line_with_base` | Directional analysis |
| `resolve` | `te_resolve` | Directional analysis |
| `resume` | `te_resume` | Directional analysis |

### edit

| Rust item | K symbol | Owner |
|---|---|---|
| `mod edit` | `edit/` | Editable paragraph |
| `EditReceipt` | `TeEditReceipt` | Editable paragraph |
| `ReflowMetrics` | `TeReflowMetrics` | Editable paragraph |
| `EditError` | `TeEditError` | Editable paragraph |
| `ParagraphState` | `TeParagraphState` | Editable paragraph |
| `ParagraphState::new` | `te_paragraph_state_new` | Editable paragraph |
| `ParagraphState::with_items` | `te_paragraph_state_with_items` | Editable paragraph |
| `ParagraphState::set_balance` | `te_paragraph_state_set_balance` | Editable paragraph |
| `ParagraphState::text` | `te_paragraph_state_text` | Editable paragraph |
| `ParagraphState::epoch` | `te_paragraph_state_epoch` | Editable paragraph |
| `ParagraphState::lines` | `te_paragraph_state_lines` | Editable paragraph |
| `ParagraphState::apply` | `te_paragraph_state_apply` | Editable paragraph |
| `ParagraphState::apply_in_environment` | `te_paragraph_state_apply_in_environment` | Editable paragraph |

### grapheme

| Rust item | K symbol | Owner |
|---|---|---|
| `mod grapheme` | `core/` | Grapheme scan |
| `GraphemeState` | `TeGraphemeState` | Grapheme scan |
| `GraphemeState::advance` | `te_grapheme_advance` | Grapheme scan |
| `boundaries` | `te_window_step` mode 1 and `te_grapheme_boundaries` | Grapheme scan |

### itemize

| Rust item | K symbol | Owner |
|---|---|---|
| `mod itemize` | `itemize/` | Itemization |
| `Run` | `TeRun` | Itemization |
| `Itemization` | `TeItemization` | Itemization |
| `Itemization::context` | `te_itemization_context` | Itemization |
| `InlineBox` | `TeInlineBox` | Itemization |
| `InlineEdge` | `TeInlineEdge` | Itemization |
| `InlineEdge::advance` | `te_inline_edge_advance` | Itemization |
| `Edge` | `TeEdge` | Itemization |
| `itemize` | `te_itemize` | Itemization |

### items

| Rust item | K symbol | Owner |
|---|---|---|
| `mod items` | `flow/` | Item builder and flow |
| `ItemKind` | `TeItemKind` | Item builder and flow |
| `PlaceRule` | `TePlaceRule` | Item builder and flow |
| `ItemKind::glyphless_interval` | `te_item_kind_glyphless_interval` | Item builder and flow |
| `Item` | `TeItem` | Item builder and flow |
| `Items` | `TeItems` | Item builder and flow |
| `Items::plain` | `TeItemsOwner.append` with source and style zero | Item builder and flow |
| `Items::text` | `te_items_text` | Item builder and flow |
| `Items::items` | `te_items_items` | Item builder and flow |
| `Items::utf16_offset` | `te_items_utf16_offset` | Item builder and flow |
| `Items::push_text` | `te_items_push_text` | Item builder and flow |
| `Items::push` | `TeItemsOwner.insert` | Item builder and flow |
| `Items::push_bidi_edge` | `TeItemsOwner.append` with virtual_edge and bidi controls | Item builder and flow |
| `AtomicCell` | `TeAtomicCell` | Item builder and flow |
| `Cell` | `TeCell` | Item builder and flow |
| `Cell::byte` | `te_cell_byte` | Item builder and flow |
| `Cell::ch` | `te_cell_ch` | Item builder and flow |
| `Cell::is_text` | `te_cell_is_text` | Item builder and flow |
| `Cell::is_forced_break` | `te_cell_is_forced_break` | Item builder and flow |
| `Cell::is_tab` | `te_cell_is_tab` | Item builder and flow |
| `Cell::is_soft_hyphen` | `te_cell_is_soft_hyphen` | Item builder and flow |
| `Cell::is_empty_inline` | `te_cell_is_empty_inline` | Item builder and flow |
| `Cell::is_undecorated_empty` | `te_cell_is_undecorated_empty` | Item builder and flow |
| `Cell::is_bidi_control` | `te_cell_is_bidi_control` | Item builder and flow |
| `Cell::is_atomic` | `te_cell_is_atomic` | Item builder and flow |
| `Cell::is_place` | `te_cell_is_place` | Item builder and flow |
| `Cell::is_outside_line_breaking` | `te_cell_is_outside_line_breaking` | Item builder and flow |
| `Cell::is_glyphless_interval` | `te_cell_is_glyphless_interval` | Item builder and flow |
| `Flow` | `TeFlow` | Item builder and flow |
| `Flow::source_start` | `te_flow_source_start` | Item builder and flow |
| `Flow::source_end` | `te_flow_source_end` | Item builder and flow |
| `Flow::source` | `te_flow_source` | Item builder and flow |
| `Flow::style` | `te_flow_style` | Item builder and flow |
| `Flow::atomic` | `te_flow_atomic` | Item builder and flow |
| `Flow::cell_kind` | `te_flow_cell_kind` | Item builder and flow |
| `Flow::styles_valid` | `te_flow_styles_valid` | Item builder and flow |
| `Flow::index` | `te_flow_index` | Item builder and flow |
| `Flow::byte` | `te_flow_byte` | Item builder and flow |

### linebreak

| Rust item | K symbol | Owner |
|---|---|---|
| `mod linebreak` | `core/` | Line break scan |
| `mandatory` | `te_mandatory` | Line break scan |
| `BreakState` | `TeBreakState` | Line break scan |
| `Opportunity` | `TeOpportunity` | Line break scan |
| `opportunities` | `te_window_step` mode 3 and `te_opportunities` | Line break scan |
| `boundaries` | `te_window_step` mode 2 and `te_linebreak_boundaries` | Line break scan |
| `CssLineBreakConfig` | `TeCssLineBreakConfig` | CSS break scan |
| `CssLineBreakConfig::from` | `te_css_line_break_config_from` | CSS break scan |
| `BreakKind` | `TeBreakKind` | CSS break scan |
| `CssBreak` | `TeCssBreak` | CSS break scan |
| `css_breaks` | `te_css_breaks` | CSS break scan |
| `tailored` | `te_tailored` | CSS break scan |

### lines

| Rust item | K symbol | Owner |
|---|---|---|
| `mod lines` | `selection/` | Line selection |
| `fits` | `lu_fits` | Layout units |
| `FIT_ALLOWANCE` | `LU_FIT_ALLOWANCE` | Layout units |
| `Exclusions` | `TeExclusions` | Line selection |
| `Settings` | `TeSettings` | Line selection |
| `PlacedGlyph` | `TePlacedGlyph` | Line selection |
| `PlacedAtomic` | `TePlacedAtomic` | Line selection |
| `PlacedInline` | `TePlacedInline` | Line selection |
| `PlacedTextRange` | `TePlacedTextRange` | Line selection |
| `Line` | `TeLine` | Line selection |
| `CachedRuns` | `TeCachedRuns` | Line selection |
| `Prepared::line_direction` | `te_prepared_line_direction` | Line selection |
| `Prepared::new` | `te_prepared_new` | Line selection |
| `Prepared::new_editable` | `te_prepared_new_editable` | Line selection |
| `Prepared::try_new` | `te_prepared_try_new` | Line selection |
| `Prepared::max_content_width` | `te_prepared_max_content_width` | Line selection |
| `Prepared::min_content_width` | `te_prepared_min_content_width` | Line selection |
| `Prepared::minimum_line_width` | `te_prepared_minimum_line_width` | Line selection |
| `Prepared::job` | `te_prepared_job` | Line selection |
| `Prepared::layout` | `te_prepared_layout` | Line selection |
| `LineJob` | `TeLineJob` | Line selection |
| `LineJob::next` | `te_line_job_next` | Line selection |
| `BreakPoint` | `TeBreakPoint` | Prepared core and offer |
| `BreakPoint::new` | `te_break_point_new` | Prepared core and offer |
| `BreakPoint::byte` | `te_break_point_byte` | Prepared core and offer |
| `BreakFilter` | `TeBreakFilter` | Prepared core and offer |
| `LineOffer` | `TeLineOffer` | Prepared core and offer |
| `LineOffer::width` | `te_line_offer_width` | Prepared core and offer |
| `EditState` | `TeEditState` | Prepared core and offer |
| `PreparedCore` | `TePreparedCore` | Prepared core and offer |
| `PreparedCore::estimated_bytes` | `te_prepared_core_estimated_bytes` | Prepared core and offer |
| `PreparedCore::word_segmentations` | `te_prepared_core_word_segmentations` | Prepared core and offer |
| `Prepared` | `TePrepared` | Prepared core and offer |
| `Prepared::resolve_settings` | `te_prepared_resolve_settings` | Prepared core and offer |
| `Prepared::from_core` | `te_prepared_from_core` | Prepared core and offer |
| `Prepared::offer` | `te_prepared_offer` | Prepared core and offer |
| `Prepared::set_filter` | `te_prepared_set_filter` | Prepared core and offer |
| `Preparation` | `TePreparation` | Preparation |
| `Preparation::collect_items` | `te_preparation_collect_items` | Preparation |
| `Preparation::new` | `te_preparation_new` | Preparation |
| `Preparation::step` | `te_preparation_step` | Preparation |
| `Prepared::switch_to_min_intrinsic_step` | `te_prepared_switch_to_min_intrinsic_step` | Preparation |
| `BalanceSearch` | `TeBalanceSearch` | Balance job |
| `BalanceSearch::poll` | `te_balance_search_poll` | Balance job |
| `BalanceSelector` | `TeBalanceSelector` | Balance job |
| `BalancePolicy` | `TeBalancePolicy` | Balance job |
| `BalancedLines` | `TeBalancedLines` | Balance job |
| `BalancedLines::next` | `te_balanced_lines_next` | Balance job |
| `Prepared::balanced` | `te_prepared_balanced` | Balance job |
| `Following` | `TeFollowing` | Hyphen pass |
| `following` | `te_following` | Hyphen pass |
| `Following::shows` | `te_following_shows` | Hyphen pass |
| `LineCursor` | `TeLineCursor` | Line walker |
| `LineRange` | `TeLineRange` | Line walker |
| `TextBlockMetrics` | `TeTextBlockMetrics` | Line walker |
| `WalkOutcome` | `TeWalkOutcome` | Line walker |
| `WalkOutcome::is_exact` | `te_walk_outcome_is_exact` | Line walker |
| `WalkOutcome::into_inner` | `te_walk_outcome_into_inner` | Line walker |
| `TightWidthNeedsShaper` | `TeTightWidthNeedsShaper` | Line walker |
| `PreparedCore::next_line_exact` | `te_prepared_core_next_line_exact` | Line walker |
| `PreparedCore::next_line_fast` | `te_prepared_core_next_line_fast` | Line walker |
| `PreparedCore::walk_line_ranges` | `te_prepared_core_walk_line_ranges` | Line walker |
| `PreparedCore::measure_block` | `te_prepared_core_measure_block` | Line walker |
| `PreparedCore::tight_width_exact` | `te_prepared_core_tight_width_exact` | Line walker |

### shaping

| Rust item | K symbol | Owner |
|---|---|---|
| `mod shaping` | `itemize/` | Shaper job and cache |
| `block_ellipsis` | `te_block_ellipsis` | Shaper job and cache |
| `Joining` | `TeJoining` | Shaper job and cache |
| `runs_glyph_equal` | `te_runs_glyph_equal` | Shaper job and cache |
| `joining_run` | `te_joining_run` | Shaper job and cache |
| `hidden` | `te_hidden` | Shaper job and cache |
| `Edges` | `TeEdges` | Shaper job and cache |
| `isolated` | `te_isolated` | Shaper job and cache |
| `SafeBits` | `TeSafeBits` | Shaper job and cache |
| `SafeBits::is_safe` | `te_safe_bits_is_safe` | Shaper job and cache |
| `CachedRun` | `TeCachedRun` | Shaper job and cache |
| `CachedRun::new` | `te_cached_run_new` | Shaper job and cache |
| `CachedRun::clear_safety` | `te_cached_run_clear_safety` | Shaper job and cache |
| `CachedRun::cluster_start` | `te_cached_run_cluster_start` | Shaper job and cache |
| `CachedRun::safe_at` | `te_cached_run_safe_at` | Shaper job and cache |
| `CachedRun::on_line` | `te_cached_run_on_line` | Shaper job and cache |

### whitespace

| Rust item | K symbol | Owner |
|---|---|---|
| `mod whitespace` | `flow/` | Whitespace pass |
| `collapses` | `te_collapses` | Whitespace pass |
| `wraps` | `te_wraps` | Whitespace pass |
| `phase_one` | `te_phase_one` | Whitespace pass |
| `Trailing` | `TeTrailing` | Whitespace pass |
| `phase_two` | `te_phase_two` | Whitespace pass |
| `collapse_normal` | `te_collapse_normal` | Whitespace pass |

## Reproduction

Source the lane environment and run `./check.sh` here. Use `./check.sh bench`
for paired timings and `./check.sh profile` for the separate whitespace
allocation comparison. The benchmark links the generated owners
twice. The timed executables use the ordinary allocators. The memory
runs count Rust and C requests and check return to the initial live
total. A separate scan checks the owned allocator outside the samples.
The default check also runs the seeded native
comparison in [generated.json](generated.json) and the forced early
returns in [skips.json](skips.json). Run just the generator with
`./check.sh generated`. The skip check builds its own copy of the
bindings, finds a test that reaches each entry, then makes that entry
return an error on the first call. Both the skip marker and a failed
test are required. Check all three result files after a default run.
Set ENGINE_SCRATCH to a new absolute directory
under the lane scratch root for an isolated test run with fresh caches.
The Cargo workspace in scratch isolates the pinned
packages and tests. Generated bindings, compiled outputs and caches belong
there. See [research.md](research.md) for study limits and local helpers.
The short offer buffer test compares NaN by class. Numerical replay
compares all other floating results by bits, including signed zero.
The lead counts newline bytes across all 37 paths, giving 12,663
source lines and 4,267 test lines. The inventory also accepts an older
group count with the final empty field. The [report](REPORT.md) gives
the physical line totals for every path.

The native [scanner](core/windows.lsrk) keeps its absolute byte cursor,
token offsets and counts in u64. Rust holds one immutable str for the
job. At K's requested position the adapter lends at most 4,096 bytes
and space for 264 u64 words. Mode 1 emits grapheme offsets, mode 2 line
offsets, mode 3 full opportunity histories and mode 4 CSS token pairs.
K handles ASCII detection, scalar boundaries, charges, token folding,
strictness requests and lookahead. It publishes only whole rows.
K requests one exact allocation of length plus one for an ASCII scan.
Rust appends each batch to the final return Vec. Cancelling a future
drops the private result and its K cursors. CSS answers strictness at
the requested byte.

The earlier TeScanOwner still exercises rollback, explicit cancellation,
and publication of a complete arena in the differential suite. It has
a [native loan bound](BLOCKERS.md#native-text-loan-bound). The bounded
adapter runs the same recorded inputs including scheduled calls.
A simulated high byte origin tests offsets over 4 GiB. There is no
measurement of a multi-gigabyte allocation.

TeFlowOwner processes each item loan with its style mode, byte range,
node identity and tag. The session owns the charged scratch cells,
edge queue and in-place compaction. Destruction cancels a pending job.
K chooses which side tables to publish. The host converts the packed
cells and edges to the Rust Flow layout and retrieves typed payloads
by item index. K owns the shape indices and byte index contents. Whitespace mode
and normal-collapse APIs also build using sibling imports. The normal
collapse result borrows the input or requests space for an owned string.

The integrated TeItemsOwner holds its UTF-8 bytes, TeItem rows, inline
stack and UTF-16 offsets. The owner refuses an incorrect release queue,
reserves before handoff and permits only matching retirement steps.
A failed in-progress append invalidates the private session. The Rust
integration still stores its own typed rows and borrowed views. See
[flow ownership](flow/README.md) for the exact distinction.

The Work adapter uses K charge operations, batch sizes, page transitions,
addressing and page charges. TePageVisit retains the unfinished charge
count across waits. A gather visits the tail even if it is empty. Discard
leaves that tail for drop after visiting each full page. Rust keeps its generic payloads, vectors,
drop handlers, iterators and future polling. A native K owner stores
row IDs and handles admission, gather and discard. Its paged binding
has independent tests. K uses layout's release queue to select immediate
or deferred handoff. The live Rust queue services generic drops until
the item, itemization and preparation groups supply typed K tables.

For a separate checkout running the full check, also export absolute
`RUST_TREE` and `CARGO_TARGET_DIR`. Set `LASER_PIN` to the compiler
revision outside the lane environment. Use the pinned compiler and
the locked offline registry. The full check records the commands,
input digests, both pins and the tiny-arena probe in [evidence.json](evidence.json).

Scaffolding counts exclude generated bindings, locks and copied tests.
The oracle directories contain 1,964 lines of Rust under adapter/
and 5,839 other Rust lines, including the timing harnesses. There
are 6,421 Python lines including staging templates, plus 436 lines
of [frozen group runners](oracle/group_fixtures/README.md). They also
include 3,179 K replay and probe lines, 162 native export names,
38 C header lines, 11 C lines and 34 JavaScript lines. The nine
check scripts total 188 lines. Each full run records fresh little-endian
vectors in scratch from the pin, with their digests in evidence.json.
The six local Unicode conformance tests run through the K window
scanner and direction owner. [Case-specific faults](skips.json)
exercise 15 calls across those tests. The four external tests remain
ignored in a default run. Set EXACT_UCD_DIR only with the complete
pinned external data. The check
verifies its listed digests before running the additional four cases.
