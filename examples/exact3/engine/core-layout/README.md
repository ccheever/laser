# Core layout driver

Experimental interface for exact-core-layout. The table names the intended K
entry points. Only implementations identified in coverage.csv have landed.
The Rust session owns the persistent job today. No shipping crate changes.

## Ownership contract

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
| `CoreLayoutDriver::with_columns` | `cl_with_columns` | Driver retains recipes |
| `templates::install` | `cl_install` | Driver retains recipes |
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

## Reproduction

Source the lane environment and set RUST_TREE to the pinned Rust root.
Run ./check.sh for evidence and ./check.sh bench for raw pairs.
Oracle and adapter code are scaffolding and excluded from port totals.

Grid templates use five input words and seven output words per track.
The header stores the fixed count, first repeat position and repeat mode.
cl_resolve_tracks returns 1 for a malformed recipe and 2 for insufficient
capacity. It borrows both slices and publishes only on success.
The initial oracle has 291 lines of Rust, K, Python and JS plus a 72-line
adapter. Vendor holds the eight production K snapshots at a4758abd.
