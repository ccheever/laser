# Native tables and presentation

This group owns the two source paths in [coverage.csv](coverage.csv).
The table gives the target interface. Coverage records what has run.

A plan owner lends decoded bindings, text, ancestor links, expressions
and handlers during a call. No borrowed view escapes. Native inspection
owns scratch, dispatch selection, validation and the command map. A session
owns mounted scene storage. Readers stage their updates there and return a
status for publication. The policy builder owns timing, rotation and handle
resolution until it publishes immutable rows in node order. The caller
releases those rows with the plan. On a trap discard unpublished results.

### `src/native_tables.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `native_tables` | `cp_native_tables module` | native |
| `appkit_settings_shortcut` | `cp_native_tables_appkit_settings_shortcut` | native |
| `appkit_window_name` | `cp_native_tables_appkit_window_name` | native |
| `is_alertdialog_role` | `cp_native_tables_is_alertdialog_role` | native |
| `is_popover_command` | `cp_native_tables_is_popover_command` | native |
| `is_popover_hide_action` | `cp_native_tables_is_popover_hide_action` | native |
| `uikit_refuses_popover_root` | `cp_native_tables_uikit_refuses_popover_root` | native |
| `uikit_admits_popover_close` | `cp_native_tables_uikit_admits_popover_close` | native |
| `literal_viewport_cover` | `cp_native_tables_literal_viewport_cover` | native |
| `selection` | `cp_native_tables_selection` | native |
| `selection_for_native` | `cp_native_tables_selection_for_native` | native |
| `NativeTables` | `CpNativeTables` | native |
| `NativeTables::field` | `CpNativeTables.field` | native |
| `NativeTables::viewport` | `CpNativeTables.viewport` | native |
| `NativeTables::title` | `CpNativeTables.title` | native |
| `NativeTables::effect` | `CpNativeTables.effect` | native |
| `NativeTables::dialog` | `CpNativeTables.dialog` | native |
| `NativeTables::dialog_part` | `CpNativeTables.dialog_part` | native |
| `NativeTables::snap` | `CpNativeTables.snap` | native |
| `NativeTables::presentation` | `CpNativeTables.presentation` | native |
| `NativeTables::UIKIT_TEST` | `CP_NATIVE_TABLES_UIKIT_TEST` | native |
| `NativeTables::select` | `cp_native_tables_select` | native |
| `NativeTables::mask` | `cp_native_tables_mask` | native |
| `CommandTargets` | `CpCommandTargets` | native |
| `CommandTargets::record` | `cp_command_targets_record` | native |
| `CommandTargets::resolve` | `cp_command_targets_resolve` | native |
| `CommandTargets::is_empty` | `cp_command_targets_is_empty` | native |
| `Reader` | `cp_reader dispatch id` | native |
| `Field` | `cp_field dispatch id` | native |
| `Effect` | `cp_effect dispatch id` | native |
| `Dialog` | `cp_dialog dispatch id` | native |
| `Part` | `cp_part dispatch id` | native |
| `Snap` | `cp_snap dispatch id` | native |
| `scroll_edges` | `cp_native_tables_scroll_edges` | native |
| `is_refresh_owner` | `cp_native_tables_is_refresh_owner` | native |
| `node_binds_refreshing` | `cp_native_tables_node_binds_refreshing` | native |
| `binding_is_refreshing` | `cp_native_tables_binding_is_refreshing` | native |

### `src/presentation.rs`

| Rust item | K destination | Writer |
|---|---|---|
| `presentation` | `cp_presentation module` | native |
| `Policies` | `CpSpan` | native |
| `Presentation` | `CpPresentation` | native |
| `Presentation::continuous` | `CpPresentation.continuous` | native |
| `Presentation::selection` | `CpPresentation.selection` | native |
| `Presentation::rotation` | `CpPresentation.rotation` | native |
| `Presentation::touch` | `CpPresentation.touch` | native |
| `Presentation::transitions` | `CpPresentation.transitions` | native |
| `Presentation::timing` | `CpPresentation.timing` | native |
| `Presentation::layout` | `CpPresentation.layout` | native |
| `Presentation::background` | `CpPresentation.background` | native |
| `Presentation::depth` | `CpPresentation.depth` | native |
| `Presentation::photo` | `CpPresentation.photo` | native |
| `Presentation::target` | `CpPresentation.target` | native |
| `hears_pan` | `cp_presentation_hears_pan` | native |
| `selects` | `cp_presentation_selects` | native |
| `Presentation::planar_rotation` | `cp_presentation_policy_planar_rotation` | native |
| `Presentation::styled` | `cp_presentation_styled` | native |
| `carries` | `cp_presentation_carries` | native |
| `uses_layout_motion` | `cp_presentation_uses_layout_motion` | native |
| `planar_rotation` | `cp_presentation_planar_rotation` | native |
| `invalid_handles` | `cp_presentation_invalid_handles` | native |
| `resolve` | `cp_presentation_resolve` | native |
| `scale_origin` | `cp_presentation_scale_origin` | native |
| `has_gesture` | `cp_presentation_has_gesture` | native |

The crate-only calls are cp_native_tables_uikit_scene, cp_native_tables_handlers,
cp_native_tables_binding, cp_native_tables_admit, cp_check_sheet,
cp_presentation_android_motion_refusal and cp_presentation_appkit_transition.

## Measurement rule

For the Settings shortcut scan, compare optimized Rust and K on identical
UTF-8 including misses and late hits. Alternate order after warmup and
include a second Rust control. Check every checksum. Report raw samples,
median paired ratio and process peak memory. This isolates the scan and
its ABI cost. It cannot establish integrated performance parity.

## Running

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE
to the pinned tools, scratch directories and unchanged Rust workspace.
Run `./check.sh` for evidence or `./check.sh bench` for the scan.
The first slice uses 91 lines of Rust oracle and 32 of benchmark, no adapter.
