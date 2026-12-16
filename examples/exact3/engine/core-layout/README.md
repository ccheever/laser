# Core layout driver

Experimental partial port of exact-core-layout. The table names the intended K
entry points. Only implementations identified in coverage.csv have landed.
The Rust session owns the persistent job today. No shipping crate changes.

## Target ownership contract

A driver belongs to one session. Slot and generation identify each mounted node.
The driver owns the two key maps, roots in order, absolute and covered sets, styles,
captions, table formation, environment, queries, buttons and leaf caches. Its job
owns solver nodes, interned calculations, boundaries, receipts and fragment holds.
An open turn saves the prior metadata once. Commit releases old snapshots and
rollback restores them in reverse order. Retirement transfers pending releases
to the arena. A text edit retains its own unpublished prefix and histogram.
The caller keeps the same input and identity across polls. A flush borrows the
measurement source and emitter, spends checkpoint credit and publishes accepted
deltas in order. An unexpected trap discards unpublished work with unknown charge.
The host owns shaper and resolver implementations and the destination for deltas.

## Public surface

Names include reexports. Inherited trait methods on both driver forms use
the same operations with terminal policy where applicable. Each row gives
the proposed K owner or the lifetime of a loan.

| Rust | K | Owner or loan |
|---|---|---|
| `CoreLayoutDriver` | `ClDriver` | Session owns one driver, including Drop |
| `driver_block_without_inline` | `cl_driver_block_without_inline` | Session takes new driver and solver set |
| `driver_flex_without_inline` | `cl_driver_flex_without_inline` | Session takes new driver and solver set |
| `driver_block_buttons_without_inline` | `cl_driver_block_buttons_without_inline` | Session takes new driver and solver set |
| `driver_flex_buttons_without_inline` | `cl_driver_flex_buttons_without_inline` | Session takes new driver and solver set |
| `driver_grid_without_inline` | `cl_driver_grid_without_inline` | Session takes new driver and solver set |
| `driver_grid_flex_without_inline` | `cl_driver_grid_flex_without_inline` | Session takes new driver and solver set |
| `driver_grid_buttons_without_inline` | `cl_driver_grid_buttons_without_inline` | Session takes new driver and solver set |
| `driver_all_without_inline` | `cl_driver_all_without_inline` | Session takes new driver and solver set |
| `inspectable_driver` | `cl_inspectable_driver` | Session takes new driver and solver set |
| `CoreLayoutDriver::retire` | `cl_retire` | Transfer job releases to caller |
| `CoreLayoutDriver::commit_step` | `cl_commit_step` | Driver |
| `CoreLayoutDriver::rollback_step` | `cl_rollback_step` | Driver |
| `driver_block_with_inline` | `cl_driver_block_with_inline` | Session takes new driver and solver set |
| `driver_block_tier2` | `cl_driver_block_tier2` | Session takes new driver and solver set |
| `driver_flex_tier2` | `cl_driver_flex_tier2` | Session takes new driver and solver set |
| `driver_rows_tier2` | `cl_driver_rows_tier2` | Session takes new driver and solver set |
| `driver_block_buttons_tier2` | `cl_driver_block_buttons_tier2` | Session takes new driver and solver set |
| `driver_flex_buttons_tier2` | `cl_driver_flex_buttons_tier2` | Session takes new driver and solver set |
| `driver_rows_buttons_tier2` | `cl_driver_rows_buttons_tier2` | Session takes new driver and solver set |
| `driver_grid_tier2` | `cl_driver_grid_tier2` | Session takes new driver and solver set |
| `driver_grid_flex_tier2` | `cl_driver_grid_flex_tier2` | Session takes new driver and solver set |
| `driver_grid_rows_tier2` | `cl_driver_grid_rows_tier2` | Session takes new driver and solver set |
| `driver_grid_buttons_tier2` | `cl_driver_grid_buttons_tier2` | Session takes new driver and solver set |
| `driver_grid_rows_buttons_tier2` | `cl_driver_grid_rows_buttons_tier2` | Session takes new driver and solver set |
| `driver_all_tier2` | `cl_driver_all_tier2` | Session takes new driver and solver set |
| `attach_shaper` | `cl_attach_shaper` | Driver retains shared shaper |
| `attach_shaper_with_label_breaks` | `cl_attach_shaper_with_label_breaks` | Driver retains shared shaper |
| `driver_all_with_inline` | `cl_driver_all_with_inline` | Session takes new driver and solver set |
| `driver_rows_without_inline` | `cl_driver_rows_without_inline` | Session takes new driver and solver set |
| `driver_rows_buttons_without_inline` | `cl_driver_rows_buttons_without_inline` | Session takes new driver and solver set |
| `driver_grid_rows_without_inline` | `cl_driver_grid_rows_without_inline` | Session takes new driver and solver set |
| `driver_grid_rows_buttons_without_inline` | `cl_driver_grid_rows_buttons_without_inline` | Session takes new driver and solver set |
| `CoreLayoutDriver::solver_box` | `cl_solver_box` | Read-only driver view or owned diagnostic |
| `CoreLayoutDriver::state_text` | `cl_state_text` | Read-only driver view or owned diagnostic |
| `CoreLayoutDriver::flush_at` | `cl_flush_at` | Driver owns resumable flush |
| `with_typography` | `cl_with_typography` | Driver |
| `mod templates` | `templates.lsrk` | Module namespace |
| `CoreLayoutDriver::with_columns` | `cl_columns_install` | Driver retains recipes |
| `templates::install` | `cl_columns_install` | Driver retains recipes |
| `mod terminal` | `terminal.lsrk` | Module namespace |
| `terminal::driver_terminal` | `cl_driver_terminal` | Session takes new driver and solver set |
| `terminal::with_typography` | `cl_terminal_with_typography` | Driver |
| `terminal::install_grid_templates` | `cl_terminal_install_grid_templates` | Driver |
| `mod math` | `math.lsrk` | Module namespace |
| `math::eval_font_ops` | `cl_eval_font_ops` | Borrow expression and environment, job interns results |
| `math::MathTable::font` | `cl_font` | Borrow expression and environment, job interns results |
| `math::eval_ops` | `cl_eval_ops` | Borrow expression and environment, job interns results |
| `math::eval_table` | `cl_eval_table` | Borrow expression and environment, job interns results |
| `math::with_math` | `cl_with_math` | Borrow expression and environment, job interns results |
| `LayoutDriver::retire` | `cl_driver_retire` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_text_source` | `cl_driver_set_text_source` | Driver, terminal delegates after conversion |
| `LayoutDriver::begin` | `cl_driver_begin` | Driver, terminal delegates after conversion |
| `LayoutDriver::commit` | `cl_driver_commit` | Driver, terminal delegates after conversion |
| `LayoutDriver::rollback` | `cl_driver_rollback` | Driver, terminal delegates after conversion |
| `LayoutDriver::mount` | `cl_driver_mount` | Driver, terminal delegates after conversion |
| `LayoutDriver::unmount` | `cl_driver_unmount` | Driver, terminal delegates after conversion |
| `LayoutDriver::place_before` | `cl_driver_place_before` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_style` | `cl_driver_set_style` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_text` | `cl_driver_set_text` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_text_runs` | `cl_driver_set_text_runs` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_kind` | `cl_driver_set_kind` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_intrinsic_size` | `cl_driver_set_intrinsic_size` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_text_reservation` | `cl_driver_set_text_reservation` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_table_span` | `cl_driver_set_table_span` | Driver, terminal delegates after conversion |
| `LayoutDriver::scroll_padding` | `cl_driver_scroll_padding` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_root_font` | `cl_driver_set_root_font` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_insets` | `cl_driver_set_insets` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_env` | `cl_driver_set_env` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_owner` | `cl_driver_set_owner` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_covered` | `cl_driver_set_covered` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_native_button_sizing` | `cl_driver_set_native_button_sizing` | Driver, terminal delegates after conversion |
| `LayoutDriver::remeasure_text` | `cl_driver_remeasure_text` | Driver, terminal delegates after conversion |
| `LayoutDriver::constrain_root` | `cl_driver_constrain_root` | Driver, terminal delegates after conversion |
| `LayoutDriver::flush` | `cl_driver_flush` | Driver, terminal delegates after conversion |
| `LayoutDriver::flush_sync` | `cl_driver_flush_sync` | Driver, terminal delegates after conversion |
| `LayoutDriver::glyph_lines` | `cl_driver_glyph_lines` | Driver, terminal delegates after conversion |
| `LayoutDriver::glyph_lines_styled` | `cl_driver_glyph_lines_styled` | Driver, terminal delegates after conversion |
| `LayoutDriver::set_env_revision` | `cl_driver_set_env_revision` | Driver, terminal delegates after conversion |
| `LayoutDriver::tight_text_width` | `cl_driver_tight_text_width` | Driver, terminal delegates after conversion |
| `math::MathOp` | `ClMathOp` | Plan owns immutable data |
| `math::MathEnv` | `ClMathEnv` | Borrowed document and driver read flags (From, Deref) |
| `math::ViewportAxis` | `ClViewportAxis` | Plan owns immutable data |
| `math::MathTable` | `ClMathTable` | Plan owns immutable data |
| `math::MathResolver` | `ClMathResolver` | Host resolver loan |
| `templates::Breadth` | `ClBreadth` | Plan owns immutable data |
| `templates::Track` | `ClTrack` | Plan owns immutable data |
| `math::AuthoredPercentage` | `LaAuthoredPercentage` | layout/api reexport |
| `math::CalcExpression` | `LaCalcExpression` | layout/api reexport |
| `math::CalcFunction` | `LaCalcFunction` | layout/api reexport |
| `math::CalcId` | `LaCalcId` | layout/api reexport |
| `math::CalcOperator` | `LaCalcOperator` | layout/api reexport |
| `math::CalcValue` | `LaCalcValue` | layout/api reexport |
| `math::LengthValue` | `LaLengthValue` | layout/api reexport |

MathTable.roots and MathTable.ops borrow static plan spans. Tags follow Rust
declaration order, with payloads in adjacent words. Breadth covers Auto,
MinContent, MaxContent, Px, Rem, Percent, Fr, FitPx, FitRem and FitPercent.
Track covers Size, MinMax, AutoFill and AutoFit. ViewportAxis covers Width,
Height, Min and Max. MathOp covers Auto, InputPx, Points, Percent, Number,
Calc, Env, Viewport, Rem, Px, PercentF64, ViewportF64, Container, EnvInset,
LocalInset, LocalRegion, KeyboardBottom, Region, RegionPlus, Segment,
SegmentPlus, Sum, Product, Negate, Invert, Min, Max and Clamp. Reexports
with_math, MathResolver and driver_terminal retain their module owner.

## Implemented boundaries

The library has 51 ordinary K exports and two native owner methods.
Each slice loan ends when the call returns. Rust holds the solver job,
host objects and the right to publish results. No K entry point calls back into a Rust implementation.

| Rust module | K entry points | What K decides or writes |
|---|---|---|
| templates | cl_columns_install, cl_columns_query, cl_resolve_tracks | Driver check, sorted directory, dynamic lookup, track sizes and repeats |
| table | cl_table_part, cl_table_context, cl_order, cl_form_group, cl_place | Classification, context, caption and section order, row runs, sparse downward spans, coverage and capped lines |
| terminal | cl_snap_cell, cl_quantize_terminal_style, cl_terminal_kind | Cell rounding, border and kind conversion |
| inline | cl_face_font_id, cl_paragraph, ClLines.step | Font selection, paragraph routing, settled lines and rollback |
| leaf | cl_measured, cl_natural_final, ClSizes.step | Measurement policy, size validation, storage and refresh requests |
| leaf/reservation | cl_res_page, cl_res_find, cl_res_index, cl_res_change, cl_res_chunk, cl_reserve_action, cl_reservation_at, cl_reservation_write | Radix index, snapshot request, stale key, refresh and packed interchange |
| leaf/select | cl_option_labels, cl_label_chunk, cl_select_refresh, cl_select_measure, cl_select_width | Caption order, title fallback, parent refresh and measurement cache |
| modal | cl_interior, cl_scroll_bounds | Field insets, scroll padding and saturated overflow bottom |
| observations | cl_keyboard_depth, cl_shift | Occlusion gap and expansion shift |
| math | cl_eval_font_ops | Scalar font math, read flags and explicit stack |
| text_edit | cl_edit_poll, cl_compare_edit, cl_hist_words, cl_copy_edit, cl_edit_window, cl_copy_window, cl_window_slots, cl_text_work, cl_summary | Short and resumed edits, validated chunks, compaction, retire and summary requests |
| lib | cl_drain_undo, ClSizes.step | Undo quota and intrinsic snapshot settlement |
| undo | cl_undo_cursor, cl_undo_transfer, cl_undo_settle | Chunk transitions, record storage and indexed transfers, directory release |
| unmount | cl_orphans | Number of children promoted this poll |
| state | cl_root_meta, ClSizes.step | Root fields, sorted intrinsic keys and snapshot presence |
| convert | cl_leaf_sizing, cl_overflow | Initial leaf policy and validated overflow axes |
| flush | cl_delta_frame, ClSizes.step | Withdrawal, baseline clamp and symbol size lookup |

ClLines and ClSizes have independent typed arenas. Each table is ordered
by slot then generation. The first effective write in a transaction
saves its table, commit discards that copy and rollback restores it.
A line ID has a separate presence bit. Zero is a valid ID. Natural
sizes store two exact f32 bit patterns in one u64. No positive finite
pair can equal the absent word. The driver owns the generated session
handles. K performs all searches, inserts, erases and snapshots.

ClSection is a public K record used by the generated Rust binding.
The table driver supplies visible kinds, direct child counts and IDs.
K emits caption indexes followed by each group's index, length and row
indexes. Only the first header and footer move to the ends. Empty
groups remain in the stream. A direct row run has an anonymous owner.

Grid templates use five input words and seven output words per track.
The header stores the fixed count, first repeat position and repeat mode.
cl_resolve_tracks returns 1 for a malformed recipe and 2 for insufficient
capacity. It publishes only on success. The text copy cursor has six
u64 words and the undo cursor has three. Copies up to 4,096 bytes
use the compact path. Larger copies lend K the next block with one
lookahead byte, retaining absolute offsets and histogram counts in u64. They belong to one open operation.
Release both the cursor and its storage on cancellation. Only the Rust
session can retire holds, restore typed payloads or commit a driver turn.
The directory loan for grid templates stays immutable after installation.
It distinguishes missing IDs from empty recipes.
K assigns a reservation to one sparse page using the high 18 bits
of each key component. The host allocates four levels of 512 possible
loan addresses lazily. Each page holds at most 2^28 distinct keys.
Including the header and all binary branches this needs at most 2^29
three-word records. The last doubling therefore fits in a u32 word count.
Each page holds a three-word header and three words per node. K follows decreasing branch bits in the 64-bit slot and generation
key. The caller retains one Rc at the returned leaf index and clones
the loans once on the first save request of a turn. Packed export and
lookup operate on a separate contiguous interchange format.

For live strings longer than 4,096 bytes, K compares reservation
windows and emits select labels a chunk at a time. A long aggregate
also switches to windows before either the byte or row loan overflows.
Byte slices can end inside a scalar. They borrow from valid Rust
strings, and the adapter materializes a string only after K finishes.
K carries a match bit across captions and a mismatch bit across windows.
A final lookahead byte catches a longer current value without scanning
the rest of that value for every short caption.
Undo chunks use 64 rows of eight words. Positions for removal tags 2
and 4 use words 3 and 6 for the high and low halves of usize.
The adapter keeps a metadata hold at the row index
returned by K and takes it once on rollback or retirement. It also
materializes typed strings, supplies TextSource and applies accepted
requests to the live Rust job. See coverage.csv for each boundary and
BLOCKERS.md for the missing operations.

## Reproduction

Supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN
and RUST_TREE, the root of the pinned Rust workspace. Use the matching
Rust toolchain, Python 3, Node, kmutate and the platform linker.
In a sourced lane set RUST_TREE to the local Rust checkout. Optionally
provide K_SHELL_ENV for child shells that need the same environment.
All temporary working trees and compiler products go under the parent of
CARGO_TARGET_DIR. Use a separate target for each checkout and pin.

Run `./check.sh k-only` with RUST_TREE unset to verify, build and
test the committed K without access to the Rust sources. Run
`./check.sh` for the full comparison. It verifies the standalone K join
on both targets, emits native bindings, records Rust vectors, compares
all non-NaN answers bit for bit, tests native and Wasm, and requires
each hand edit to fail at least one test. Only typed floating outputs
may match by NaN class. Signed zeros and integer payloads are exact.
Math header word zero stores the u16 root and a bit at position 16
for the x86-64 second-operand tie rule. Without that bit the IEEE
min/max zero rule applies. Both tie modes run on every K target.
An optimized Rust probe measures min and max on all four signed-zero
pairs. Its signs must predict the 24 viewport and container inversion
vectors selected for this host.

The generator in oracle/generated.rs compares a million inputs per
byte entry. It also checks the reservation index under ordered growth,
deletion and reuse. A separate recorder exercises the real substitutions.
The ordinary recorder and the traced adapter must agree on every
native record and the supplementary table and wide-string observations.
The check extracts the adapter entries from the actual substitutions
and compares them with oracle/adapter/entries.txt. It adds the standalone
track resolver. For each entry the bridge first skips the call. Next,
after a successful K return, it changes a valid answer. The recorder
must exit normally and report a different value. Selected outputs get
independent challenges for each of several fields.

For each entry a separately linked caller selects the stock answer at
the observation following that call. Emitted rows come from the current
Rust recording and require equal inputs. Private field probes supply
typed reference values, including explicit bounds for K-only storage.
The detector must reject each fallback. A separate select control
recomputes the width inside the adapter using the Rust formula. Only
these test callers use the traced library. The integrated packages
use the normal bindings.

The targeted edits run alongside kmutate and the stock and mixed
package runs. F11 and N11 run separately as reviewed equivalences.
The comparison fails on a difference in target counts, pass, failure
or ignore totals, failing names, or exit status. A matching nonempty
failure set still blocks rung 3. Full Cargo output stays in
`study/{stock-,}exact-core-*.log` beside the target directory. Run `./check.sh bench`
for the paired grid-template measurements. After a full run use
`./check.sh paired` for release timings of table sections, sizes, lines, undo, grid text, scroll interiors, reservation,
select, mount plus rollback and three bulk insertion sizes in stock and
mixed drivers. Both print
CSV. Use `python3 oracle/timing.py` to summarize both saved samples. To repeat only the dependency probes run `python3 repro/check.py`.

Inline capture runs only in the reference tree. It instruments the
private operations temporarily, verifies the 12 test bodies against
the pinned source and restores the module after capture. The stock
and mixed Cargo packages use a separate package-target directory.
The harness rejects inline trace markers in their logs. Run
`python3 repro/tests/check.py` for the test scope index and probes.

The reference copy exposes private calls with appended probes. Its Rust
algorithms are unchanged. The separate adapter copy replaces only the
listed bodies. Its successes exercise a mixed driver. The select control
is conditional in the original build. The oracle includes the original
select module directly in that case. An additional build compiles the
adapter with exact_select_control.

The implementation has 1,652 lines of local K including declarations.
The remaining K under vendor is copied from eight dependencies at
49a000de2. The base files also match snapshot 007. The layout join order is committed
in vendor/layout/join.txt. The oracle has 5,248 lines of executable scaffolding outside
oracle/adapter, which has 1,633 more. Those counts exclude vectors,
mutation lists, sample data, the top-level script and generated files. The adapter count includes its entry list.

## Mutation receipts

A clean check runs kmutate on every implementation file. The committed
oracle/sweeps.json is output only. The previous receipts remain in
oracle/sweeps-update6.json as history. To run the two long stages
separately use `./check.sh sweep` and `./check.sh targeted`.

An ordinary repeat check uses verified local results in the same
checkout and scratch directory. Set `CL_RESUME=0` to force a new run.
The keys cover the pin, compiler and Lean checker bytes, tools, all
vendored files, committed vectors and the joined tests and code. The
sweep also checks the fault log, source lines and survivor ledger.
Evidence distinguishes resumed work and records the targeted hashes.

The per-file command runs only its K slice, guard tests and committed
vectors in Wasm. It stops on a build error or the first bad answer.
No Rust rebuild or generated corpus runs inside it. The scheduler
allows at most two jobs and samples at most 40 faults per file.
