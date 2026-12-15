# Display inspection

This group owns the three paths in [coverage.csv](coverage.csv). The public
interface below is the implementation target. The evidence and coverage files
track which parts currently run. Shared declarations come from the lead's
[types.lsrk](../types.lsrk). Function names in the table have the prefix
`cp_` in K.

| Rust | K | State and publication |
|---|---|---|
| DisplayScope, Inputs | CpDisplayScope, display_inputs | Admission retains the borrowed plan and derive order. The scope initializes and retires readiness, body calls, fill paths and blocked arms once per admission. |
| display_in_scope | display_in_scope | Scope checks the node frame against cached inputs. |
| guard_in_scope, guard_payload | display_guard_in_scope, display_guard_payload | The call owns pending paths and duplicate marks. |
| Tier2Promotion | CpTier2Promotion | The result owns ordered node and text IDs. Dictionary strings are immutable. |
| tier2_text_promotions, needs_tier2_text | tier2_text_promotions, needs_tier2_text | K scans the borrowed bindings twice per node and publishes a complete prefix. Skip membership belongs to the caller. |
| tier2_carried_style | tier2_carried_style | Pure style predicate. |
| format_tier2_promotion_diagnostic | format_tier2_promotion_diagnostic | K writes UTF-8 to a caller loan. |
| style_operand, unread_style, unread_rows | style_operand, unread_style, unread_rows | K selects from catalogue facts and folds the plan mask. |
| unsupported_blocks | unsupported_blocks | K maintains ordered panel choices, checks edges and emits refused binding IDs. |
| plain_text_style, selection_binding, selection_boundary, outline_none | plain_text_style, selection_binding, selection_boundary, outline_none | K inspects immutable declarations and returns a predicate or optional predicate. |
| uses_text_selection, uses_selection_group, selectable_group, selectable_text, suppress_focus_ring | uses_text_selection, uses_selection_group, selectable_group, selectable_text, suppress_focus_ring | The scan borrows node, handler, binding and child tables. |
| grid_guard_in_scope, grid_style_links | grid_guard_in_scope, grid_style_links | Scope owns path traversal. The link scan borrows forest membership. |
| grid_templates, grid_template_id, grid_column_count | grid_templates, grid_template_id, grid_column_count | K returns zero to two ordered offsets into the loaded plan, resolves the first match and reduces column replies. |
| measures_typography, typography_style, stacking_style | measures_typography, typography_style, stacking_style | Immutable declaration scans. |
| centered_caption, solver_gaps | display_centered_caption, display_solver_gaps | K chooses declarations for the linked literal and solver providers. |
| percent_block_offset, needs_offset_bases | percent_block_offset, needs_offset_bases | K examines guarded parse replies and the borrowed counts. |
| OffsetBases, OffsetLink, OFFSET_BASES | display_offset_covers, display_offset_record, CpOffsetLink, CP_OFFSET_BASES | One admission owns a tri-state cache per parent. Recording consumes that cache and emits the count of proven roots. |
| paint_order_key, needs_paint_order, POSITIONED_VIEWPORT_GEOMETRY, positioned_gaps | paint_order_key, needs_paint_order, CP_POSITIONED_VIEWPORT_GEOMETRY, positioned_gaps | K owns viewport root proofs, ancestor walks, ordered gap keys and exemption count. |
| binding_name, ordinal | display_binding_name, display_ordinal | K formats a catalogue answer or an unknown ordinal into caller storage. |

All calls are synchronous. Rust owns the test plan, backing storage, foreign
callback implementations and conversion to Rust result types. K owns the
inspection decisions and the used ranges of scratch and result buffers. Discard
unpublished work after a trap. No state persists across admissions.

Run `./check.sh` with the environment in [PORTING.md](../../../PORTING.md)
and `RUST_TREE` set to the pinned workspace. Run `./check.sh bench` for paired
optimized samples of the carried-style scan over the full 16-bit ID space.
Compare elapsed nanoseconds for equal checksums, alternating order. Report
process peak RSS and working storage separately. This baseline does not
establish shipping parity.
