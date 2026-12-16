# exact-core-engine in Laser K

This is an experimental interface for the engine at Exact3 fa6a2bcc.
[Plan](PLAN.md) defines lifetimes and [groups](GROUPS.tsv) assigns writers.
The lead maintains the [geometry](geometry/coverage.csv),
[traces](traces/coverage.csv), [scroll](scroll/coverage.csv)
and [contracts](contracts/coverage.csv) checks. The [paint](coverage.csv) and
[engine](engine/coverage.csv) handoffs are open for separate writers.
Each group has one ledger. The table covers the union of product, development, native, web, SSR,
drawing, JS and no-std configurations. The pin's Rust implementation is
the reference for all unported behavior.

## Boundary

The engine owns its document, queue, log, window, session and outstanding
publication. A named group below is the only writer on the loan specified
in the plan. Inputs are borrowed through return. Return descriptors belong
to the writer until accepted, then the recipient releases them. Preserve
distinct refusal, retry, cancellation and pending states. App, drawing,
snapshot and lifecycle handles have independent lifetimes. Rust projects
ABI values, calls the requested host primitives and owns the test oracle.
Generated trait conveniences inherit the value's semantics. Debug and
Display projections return UTF-8. Clone retains handles or copies owned
rows. Equality and ordering compare values, and Default uses checked initial
state. Field and variant names below follow the Rust declarations.

## Public types, constants and modules

| Rust item and public fields or alternatives | K representation | Owner |
| --- | --- | --- |
| `NAV_SNAPSHOT_SCHEMA` | `CE_NAV_SNAPSHOT_SCHEMA` | windows |
| `WindowWaker` | `CeWindowWaker` | windows |
| `ExactApp` | `CeExactApp` | windows |
| `NavSnapshot` (schema_version, plan_route_digest, auth_epoch, router) | `CeNavSnapshot` | windows |
| `CanonicalCoreOptions` (include_raw_epoch_seed, omit_stamp_relation_seed, omit_first_slot_seed, omit_cached_resources_seed, force_opaque_seed, quadratic_rescan_seed) | `CeCanonicalCoreOptions` | inspect |
| `CanonicalCore` (bytes, opaque, boundary_violations, work_items, work_bytes) | `CeCanonicalCore` | inspect |
| `PostedInputs` | `CePostedInputs` | state |
| `Capability` | `CeCapability` | data |
| `DataPath` | `ce_data_path_* dispatch` | data |
| `SurfaceMessage` (target, text) | `CeSurfaceMessage` | data |
| `Detail` (target, handler, old, refusal) | `CeDetail` | inspect |
| `Declaration` (Slot, Resource, Action) | `CeDeclaration` | inspect |
| `Place` (file, line, col) | `CePlace` | inspect |
| `SelectionMount` | `CeSelectionMount` | inspect |
| `Exclusion` (site, use_id, caller, region, kind, now, reads) | `CeExclusion` | inspect |
| `Compiled` | `CeCompiled` | inspect |
| `DrawingCapability` | `CeDrawingCapability` | drawing |
| `CoreDrawing` | `CeCoreDrawing` | drawing |
| `ImageNodeRow` (node, kind, source, fit, extend, tint, tint_role, symbol_rendering, palette, lazy) | `CeImageNodeRow` | projection |
| `VectorNodeRow` (node, site, current, fill, stroke) | `CeVectorNodeRow` | projection |
| `app` | `ce_app_* namespace` | engine |
| `style_snapshot` | `ce_style_snapshot_* namespace` | engine |
| `ibex_carrier` | `ce_ibex_carrier_* namespace` | engine |
| `Counters` | `CeCounters` | engine |
| `CoreEngine` | `CeEngine` | engine |
| `RowPairConfig` (collect) | `CeRowPairConfig` | engine |
| `HostInputs` (viewport, platform, column) | `CeHostInputs` | engine |
| `Lifecycle` | `CeLifecycle` | engine |
| `CoreLifecycle` | `ce_core_lifecycle_* dispatch` | engine |
| `LifecyclePublisher` | `ce_lifecycle_publisher_* dispatch` | engine |
| `LifecycleDialogs` | `ce_lifecycle_dialogs_* dispatch` | engine |
| `ActionRefusal` (action, error, retry, detail) | `CeActionRefusal` | state |
| `ShareRequest` (origin, title, text, url, pictures) | `CeShareRequest` | state |
| `HostCommand` (SetScheme, Focus, Blur, FocusWindow, HideWindow, SetWindowOpacity, ExitFullscreen, RevealInsets, Reveal, Share, ScrollBy, OpenUrl) | `CeHostCommand` | state |
| `RevealPosition` (Align, Offset) | `CeRevealPosition` | state |
| `PlanIndex` | `CePlanIndex` | snapshot |
| `SsrInstanceStep` (Row, Arm) | `CeSsrInstanceStep` | snapshot |
| `SsrCollectionRow` (index, root) | `CeSsrCollectionRow` | snapshot |
| `SsrCollection` (count, rows) | `CeSsrCollection` | snapshot |
| `SsrEvalOutcome` (value, reads) | `CeSsrEvalOutcome` | snapshot |
| `SsrViewId` | `u32` | snapshot |
| `SsrNode` | `style tree node handle` | snapshot |
| `DevStyleSnapshot` | `CeDevStyleSnapshot` | snapshot |
| `ExternalHrefOutcome` (External, Blocked, NotExternal) | `CeExternalHrefOutcome` | input |
| `TerminalNodeMeta` (id, test_id, href, placeholder, value, image_source, semantic_tag, aria_keyshortcuts, secure, role_log, aria_busy, markup_markdown, has_press, has_key, negative_tab_index, border_style, opacity, text_decoration_line, font_slant, white_space, text_overflow, content_bottom) | `CeTerminalNodeMeta` | origin |
| `TerminalCompanion` (revision, open_modals, nodes) | `CeTerminalCompanion` | origin |
| `KeyboardPolicy` (ResizeContent, ResizeVisual, Overlay) | `CeKeyboardPolicy` | viewport |
| app_sources, back_guards_required, derive_evaluation_order, dialog_commands_required, has_app_sources, never_wakes, resource_evaluation_order, ActionHook, CarryReport | core-plan exports of the same names | immutable plan and caller's hook |
| DEFAULT_VIEWPORT | engine-api viewport constant | engine-api |
| TerminalSurfaceSample | core-plan terminal_surface.Sample | origin |
| ibex_carrier::{IbexAppCarrier, LocalCall, LocalRequest} | js-ibex handles of the same names | data |
| session_routes (routing::checked) | ce_session_routes | routes |

## Public methods, functions and trait members

Module paths are relative to src. Each grouped row maps names in order.
Repeated cfg alternatives and DATA specializations share one checked
entry. The same item re-exported at the root and through a public
module has one implementation. Associated types describe handle domains.

| Rust scope | Rust members | K entries | Writer and module |
| --- | --- | --- | --- |
| `WindowWaker` | `new`, `close`, `is_closed`, `wake` | `ce_window_waker_new`, `ce_window_waker_close`, `ce_window_waker_is_closed`, `ce_window_waker_wake` | windows · `app.rs` |
| `ExactApp` | `new`, `app_scheme`, `set_app_scheme`, `plan` | `ce_exact_app_new`, `ce_exact_app_app_scheme`, `ce_exact_app_set_app_scheme`, `ce_exact_app_plan` | windows · `app.rs` |
| `ExactApp` | `auth_epoch`, `fence_snapshot`, `register_window`, `update_window_target` | `ce_exact_app_auth_epoch`, `ce_exact_app_fence_snapshot`, `ce_exact_app_register_window`, `ce_exact_app_update_window_target` | windows · `app.rs` |
| `ExactApp` | `unregister_window`, `find_window_by_target`, `window_count`, `broadcast_fence` | `ce_exact_app_unregister_window`, `ce_exact_app_find_window_by_target`, `ce_exact_app_window_count`, `ce_exact_app_broadcast_fence` | windows · `app.rs` |
| `NavSnapshot` | `route_table_digest`, `encode`, `decode` | `ce_nav_snapshot_route_table_digest`, `ce_nav_snapshot_encode`, `ce_nav_snapshot_decode` | windows · `app.rs` |
| `CoreEngine as Drop` | `drop` | `ce_drop` | windows · `app.rs` |
| `CoreEngine` | `set_modal_container_bounds`, `set_dual_screen`, `set_fold_geometry`, `column_rects` | `ce_set_modal_container_bounds`, `ce_set_dual_screen`, `ce_set_fold_geometry`, `ce_column_rects` | windows · `app.rs` |
| `CoreEngine` | `set_webpage_origin`, `set_window_name`, `attach_app`, `take_window_intents` | `ce_set_webpage_origin`, `ce_set_window_name`, `ce_attach_app`, `ce_take_window_intents` | windows · `app.rs` |
| `CoreEngine` | `pop_window_intent`, `target_content_identifier`, `sync_auth_fence`, `seen_auth_epoch` | `ce_pop_window_intent`, `ce_target_content_identifier`, `ce_sync_auth_fence`, `ce_seen_auth_epoch` | windows · `app.rs` |
| `CoreEngine` | `export_nav_snapshot`, `restore_nav_snapshot` | `ce_export_nav_snapshot`, `ce_restore_nav_snapshot` | windows · `app.rs` |
| `crate` | `inset_rgba` | `ce_inset_rgba` | paint · `border.rs` |
| `CoreEngine` | `canonical` | `ce_canonical` | inspect · `canonical.rs` |
| `CoreEngine` | `journal_lines`, `retained_strings`, `carried`, `place` | `ce_journal_lines`, `ce_retained_strings`, `ce_carried`, `ce_place` | fields · `carried.rs` |
| `CoreEngine` | `windowed_children` | `ce_windowed_children` | fields · `carried.rs` |
| `PostedInputs` | `len`, `is_empty` | `ce_posted_inputs_len`, `ce_posted_inputs_is_empty` | state · `clock_arm.rs` |
| `CoreEngine` | `posted_len`, `posted_is_empty`, `take_posted`, `restore_posted` | `ce_posted_len`, `ce_posted_is_empty`, `ce_take_posted`, `ce_restore_posted` | state · `clock_arm.rs` |
| `CoreEngine` | `set_captured_mode`, `set_plain_clock`, `post_at`, `post_shown_at` | `ce_set_captured_mode`, `ce_set_plain_clock`, `ce_post_at`, `ce_post_shown_at` | state · `clock_arm.rs` |
| `CoreEngine` | `replay_event`, `replay_clock_step` | `ce_replay_event`, `ce_replay_clock_step` | state · `clock_arm.rs` |
| `Capability` | `ticket`, `info` | `ce_capability_ticket`, `ce_capability_info` | data · `data.rs` |
| `DataPath` | `deliver_reply`, `deliver_reply_unlanded`, `check_reply_admitted`, `replay_delivered` | `ce_data_path_deliver_reply`, `ce_data_path_deliver_reply_unlanded`, `ce_data_path_check_reply_admitted`, `ce_data_path_replay_delivered` | data · `data.rs` |
| `DataPath` | `issued_deadline`, `clock_due`, `clock_due_armed`, `live_due` | `ce_data_path_issued_deadline`, `ce_data_path_clock_due`, `ce_data_path_clock_due_armed`, `ce_data_path_live_due` | data · `data.rs` |
| `DataPath` | `released_http`, `released_calls`, `cancelled_work`, `work_events` | `ce_data_path_released_http`, `ce_data_path_released_calls`, `ce_data_path_cancelled_work`, `ce_data_path_work_events` | data · `data.rs` |
| `CoreEngine as DataPath` | `deliver_reply`, `deliver_reply_unlanded`, `check_reply_admitted`, `replay_delivered` | `ce_deliver_reply`, `ce_deliver_reply_unlanded`, `ce_check_reply_admitted`, `ce_replay_delivered` | data · `data.rs` |
| `CoreEngine as DataPath` | `issued_deadline`, `clock_due`, `clock_due_armed`, `live_due` | `ce_issued_deadline`, `ce_clock_due`, `ce_clock_due_armed`, `ce_live_due` | data · `data.rs` |
| `CoreEngine as DataPath` | `released_http`, `released_calls`, `cancelled_work`, `work_events` | `ce_released_http`, `ce_released_calls`, `ce_cancelled_work`, `ce_work_events` | data · `data.rs` |
| `CoreEngine` | `set_window_page`, `set_window_focus`, `set_surface_record`, `take_clipboard_writes` | `ce_set_window_page`, `ce_set_window_focus`, `ce_set_surface_record`, `ce_take_clipboard_writes` | data · `data.rs` |
| `CoreEngine` | `take_haptics`, `take_surface_messages`, `pop_surface_message`, `accepts_reply` | `ce_take_haptics`, `ce_take_surface_messages`, `ce_pop_surface_message`, `ce_accepts_reply` | data · `data.rs` |
| `CoreEngine` | `update_host_facts`, `set_time`, `set_place`, `set_delivery` | `ce_update_host_facts`, `ce_set_time`, `ce_set_place`, `ce_set_delivery` | data · `data.rs` |
| `CoreEngine` | `set_activities` | `ce_set_activities` | data · `data.rs` |
| `CoreEngine` | `publish_module_value` | `ce_publish_module_value` | data · `data/subscriptions.rs` |
| `Place as Display` | `fmt` | `ce_place_fmt` | inspect · `development/mod.rs` |
| `Compiled` | `new`, `with_refusal`, `with_session`, `for_verification` | `ce_compiled_new`, `ce_compiled_with_refusal`, `ce_compiled_with_session`, `ce_compiled_for_verification` | inspect · `development/mod.rs` |
| `Compiled` | `verification_with_refusal`, `plan`, `mapped` | `ce_compiled_verification_with_refusal`, `ce_compiled_plan`, `ce_compiled_mapped` | inspect · `development/mod.rs` |
| `CoreEngine` | `from_app`, `compiled`, `compiled_with_accounts`, `compiled_for_test` | `ce_from_app`, `ce_compiled`, `ce_compiled_with_accounts`, `ce_compiled_for_test` | inspect · `development/mod.rs` |
| `CoreEngine` | `read_development`, `walk`, `screen`, `state` | `ce_read_development`, `ce_walk`, `ce_screen`, `ce_state` | inspect · `development/mod.rs` |
| `CoreEngine` | `state_schema`, `detail`, `declared`, `source_place` | `ce_state_schema`, `ce_detail`, `ce_declared`, `ce_source_place` | inspect · `development/mod.rs` |
| `CoreEngine` | `located`, `enclosing_callers`, `development_locations`, `check_contract_revision` | `ce_located`, `ce_enclosing_callers`, `ce_development_locations`, `ce_check_contract_revision` | inspect · `development/mod.rs` |
| `CoreEngine` | `take_development_visits`, `scene`, `selection_scene`, `mounted` | `ce_take_development_visits`, `ce_scene`, `ce_selection_scene`, `ce_mounted` | inspect · `development/mod.rs` |
| `CoreEngine` | `mounted_at`, `plain_mounts`, `excluded`, `replace_design_plan` | `ce_mounted_at`, `ce_plain_mounts`, `ce_excluded`, `ce_replace_design_plan` | inspect · `development/mod.rs` |
| `CoreEngine` | `replay_design_token`, `pending_more`, `failure_read`, `forget_input_stamp_for_test` | `ce_replay_design_token`, `ce_pending_more`, `ce_failure_read`, `ce_forget_input_stamp_for_test` | inspect · `development/mod.rs` |
| `CoreEngine` | `select_dialog_commands`, `take_companion_dialog_commands`, `has_pending_dialog_show`, `back_top_is_guarded` | `ce_select_dialog_commands`, `ce_take_companion_dialog_commands`, `ce_has_pending_dialog_show`, `ce_back_top_is_guarded` | routes · `dialogs.rs` |
| `CoreEngine as DialogCommands` | `acknowledge_dialogs`, `set_presented_dialogs` | `ce_acknowledge_dialogs`, `ce_set_presented_dialogs` | routes · `dialogs.rs` |
| `crate` | `requires_draws` | `ce_requires_draws` | drawing · `drawing.rs` |
| `CoreDrawing as Deref` | `Target`, `deref` | `CE_CORE_DRAWING_TARGET`, `ce_core_drawing_deref` | drawing · `drawing.rs` |
| `CoreDrawing as DerefMut` | `deref_mut` | `ce_core_drawing_deref_mut` | drawing · `drawing.rs` |
| `CoreDrawing` | `calling`, `new`, `set_platform_dark`, `draw_surface` | `ce_core_drawing_calling`, `ce_core_drawing_new`, `ce_core_drawing_set_platform_dark`, `ce_core_drawing_draw_surface` | drawing · `drawing.rs` |
| `CoreDrawing` | `draw_queue_room`, `waiting_on_canvas_mount`, `drawing_only`, `image_sizes` | `ce_core_drawing_draw_queue_room`, `ce_core_drawing_waiting_on_canvas_mount`, `ce_core_drawing_drawing_only`, `ce_core_drawing_image_sizes` | drawing · `drawing.rs` |
| `CoreDrawing` | `acknowledge_canvas_dialogs`, `finish_journal_replay`, `draw_counts`, `draw_visits` | `ce_core_drawing_acknowledge_canvas_dialogs`, `ce_core_drawing_finish_journal_replay`, `ce_core_drawing_draw_counts`, `ce_core_drawing_draw_visits` | drawing · `drawing.rs` |
| `CoreDrawing` | `seed_retained_draw_scan`, `resize_placed`, `keyboard_settled` | `ce_core_drawing_seed_retained_draw_scan`, `ce_core_drawing_resize_placed`, `ce_core_drawing_keyboard_settled` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `Capability`, `info`, `post`, `post_worker` | `CE_CORE_DRAWING_CAPABILITY`, `ce_core_drawing_info`, `ce_core_drawing_post`, `ce_core_drawing_post_worker` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `run`, `sync`, `deliver`, `take_work` | `ce_core_drawing_run`, `ce_core_drawing_sync`, `ce_core_drawing_deliver`, `ce_core_drawing_take_work` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `take_cancelled`, `resize`, `acknowledge`, `refuse` | `ce_core_drawing_take_cancelled`, `ce_core_drawing_resize`, `ce_core_drawing_acknowledge`, `ce_core_drawing_refuse` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `take_revision`, `open`, `url`, `turns` | `ce_core_drawing_take_revision`, `ce_core_drawing_open`, `ce_core_drawing_url`, `ce_core_drawing_turns` | drawing · `drawing.rs` |
| `CoreDrawing as Engine` | `next_turn_index`, `forget_turns` | `ce_core_drawing_next_turn_index`, `ce_core_drawing_forget_turns` | drawing · `drawing.rs` |
| `CoreDrawing as InsetViewport` | `resize_with_insets` | `ce_core_drawing_resize_with_insets` | drawing · `drawing.rs` |
| `CoreDrawing as EnvViewport` | `resize_with_sample` | `ce_core_drawing_resize_with_sample` | drawing · `drawing.rs` |
| `CoreDrawing as Draws` | `take_draws`, `take_draw_retirements`, `draw_failure`, `acknowledge_canvas` | `ce_core_drawing_take_draws`, `ce_core_drawing_take_draw_retirements`, `ce_core_drawing_draw_failure`, `ce_core_drawing_acknowledge_canvas` | drawing · `drawing.rs` |
| `CoreDrawing as Draws` | `refuse_canvas`, `take_canvas_revision` | `ce_core_drawing_refuse_canvas`, `ce_core_drawing_take_canvas_revision` | drawing · `drawing.rs` |
| `CoreDrawing as Calls` | `take_calls` | `ce_core_drawing_take_calls` | drawing · `drawing.rs` |
| `CoreDrawing as Deadlines` | `live_clock`, `deadline`, `armed_deadline`, `post_deadline` | `ce_core_drawing_live_clock`, `ce_core_drawing_deadline`, `ce_core_drawing_armed_deadline`, `ce_core_drawing_post_deadline` | drawing · `drawing.rs` |
| `CoreDrawing as ShownInputs` | `shown_identity`, `post_shown` | `ce_core_drawing_shown_identity`, `ce_core_drawing_post_shown` | drawing · `drawing.rs` |
| `CoreDrawing as CoreLifecycle` | `lifecycle_session`, `lifecycle_posted_len`, `lifecycle_clock_selected`, `lifecycle_queued_wake_owner` | `ce_core_drawing_lifecycle_session`, `ce_core_drawing_lifecycle_posted_len`, `ce_core_drawing_lifecycle_clock_selected`, `ce_core_drawing_lifecycle_queued_wake_owner` | drawing · `drawing.rs` |
| `CoreDrawing as CoreLifecycle` | `lifecycle_turns_from_mut`, `apply_posted_viewport` | `ce_core_drawing_lifecycle_turns_from_mut`, `ce_core_drawing_apply_posted_viewport` | drawing · `drawing.rs` |
| `Lifecycle as Draws` | `take_draws`, `take_draw_retirements`, `draw_failure`, `take_canvas_revision` | `ce_lifecycle_take_draws`, `ce_lifecycle_take_draw_retirements`, `ce_lifecycle_draw_failure`, `ce_lifecycle_take_canvas_revision` | drawing · `drawing.rs` |
| `Lifecycle as Draws` | `acknowledge_canvas`, `refuse_canvas` | `ce_lifecycle_acknowledge_canvas`, `ce_lifecycle_refuse_canvas` | drawing · `drawing.rs` |
| `Lifecycle` | `acknowledge_canvas_dialogs` | `ce_lifecycle_acknowledge_canvas_dialogs` | drawing · `drawing.rs` |
| `ibex_carrier` | `drive_ibex_calls`, `drive_ibex_calls_with_fence` | `ce_drive_ibex_calls`, `ce_drive_ibex_calls_with_fence` | data · `ibex_carrier.rs` |
| `CoreEngine` | `open_ibex_carrier` | External JS constructor | js-ibex · data borrows the resulting carrier |
| `CoreEngine` | `webview_policy`, `webview_grant`, `webview_size_for_source`, `webview_size` | `ce_webview_policy`, `ce_webview_grant`, `ce_webview_size_for_source`, `ce_webview_size` | projection · `image_sizes.rs` |
| `CoreEngine` | `has_image_nodes`, `project_tables`, `project_companion_snapshot`, `image_and_vector_rows` | `ce_has_image_nodes`, `ce_project_tables`, `ce_project_companion_snapshot`, `ce_image_and_vector_rows` | projection · `image_sizes.rs` |
| `CoreEngine` | `image_sizes`, `image_sizes_for_scene`, `image_sizes_raw`, `node_generation` | `ce_image_sizes`, `ce_image_sizes_for_scene`, `ce_image_sizes_raw`, `ce_node_generation` | projection · `image_sizes.rs` |
| `CoreEngine` | `image_scroll_visible`, `image_scroll` | `ce_image_scroll_visible`, `ce_image_scroll` | projection · `image_sizes.rs` |
| `CoreEngine` | `app_scheme`, `take_host_commands`, `take_acknowledged_host_commands`, `probe_window_position` | `ce_app_scheme`, `ce_take_host_commands`, `ce_take_acknowledged_host_commands`, `ce_probe_window_position` | input · `input.rs` |
| `CoreEngine` | `scroll_quiet_interval`, `set_scroll_interactive`, `take_renewed_views`, `install_field_policy` | `ce_scroll_quiet_interval`, `ce_set_scroll_interactive`, `ce_take_renewed_views`, `ce_install_field_policy` | input · `input.rs` |
| `CoreEngine` | `install_field_submit`, `install_key_receiver`, `install_hover_receiver`, `install_gesture_receiver` | `ce_install_field_submit`, `ce_install_key_receiver`, `ce_install_hover_receiver`, `ce_install_gesture_receiver` | input · `input.rs` |
| `CoreEngine` | `key_payload_bound`, `native_decision`, `live_alert_target`, `set_image_intrinsic` | `ce_key_payload_bound`, `ce_native_decision`, `ce_live_alert_target`, `ce_set_image_intrinsic` | input · `input.rs` |
| `CoreEngine` | `prepare_list_viewports`, `list_placement` | `ce_prepare_list_viewports`, `ce_list_placement` | input · `input_scroll.rs` |
| `crate` | `edits`, `routes`, `collect_core_row_pairs` | `ce_edits`, `ce_routes`, `ce_collect_core_row_pairs` | engine · `lib.rs` |
| `RowPairConfig` | `DEFAULT` | `CE_ROW_PAIR_CONFIG_DEFAULT` | engine · `lib.rs` |
| `RowPairConfig as Debug` | `fmt` | `ce_row_pair_config_fmt` | engine · `lib.rs` |
| `CoreEngine` | `new`, `new_with_mask`, `selected`, `take_layout_retirement` | `ce_new`, `ce_new_with_mask`, `ce_selected`, `ce_take_layout_retirement` | engine · `lib.rs` |
| `CoreEngine` | `product`, `set_native_intrinsic`, `set_border_grid`, `set_root_settings` | `ce_product`, `ce_set_native_intrinsic`, `ce_set_border_grid`, `ce_set_root_settings` | engine · `lib.rs` |
| `CoreEngine` | `set_native_button_sizing`, `set_rooted`, `open_rooted`, `select_back_guards` | `ce_set_native_button_sizing`, `ce_set_rooted`, `ce_open_rooted`, `ce_select_back_guards` | engine · `lib.rs` |
| `CoreEngine` | `set_portable_symbols`, `open_kept_for_account`, `resize_refusal`, `refusal` | `ce_set_portable_symbols`, `ce_open_kept_for_account`, `ce_resize_refusal`, `ce_refusal` | engine · `lib.rs` |
| `CoreEngine` | `action_refusal` | `ce_action_refusal` | engine · `lib.rs` |
| `CoreEngine as Engine` | `Capability`, `info`, `post`, `post_worker` | `CE_CAPABILITY`, `ce_info`, `ce_post`, `ce_post_worker` | engine · `lib.rs` |
| `CoreEngine as Engine` | `run`, `sync`, `deliver`, `replay_delivery` | `ce_run`, `ce_sync`, `ce_deliver`, `ce_replay_delivery` | engine · `lib.rs` |
| `CoreEngine as Engine` | `take_work`, `take_cancelled`, `resize`, `resize_recorded` | `ce_take_work`, `ce_take_cancelled`, `ce_resize`, `ce_resize_recorded` | engine · `lib.rs` |
| `CoreEngine as Engine` | `acknowledge`, `refuse`, `take_revision`, `open` | `ce_acknowledge`, `ce_refuse`, `ce_take_revision`, `ce_open` | engine · `lib.rs` |
| `CoreEngine as Engine` | `url`, `turns`, `next_turn_index`, `forget_turns` | `ce_url`, `ce_turns`, `ce_next_turn_index`, `ce_forget_turns` | engine · `lib.rs` |
| `CoreEngine as Engine` | `retire_step` | `ce_retire_step` | engine · `lib.rs` |
| `CoreEngine as Calls` | `take_calls` | `ce_take_calls` | engine · `lib.rs` |
| `CoreEngine as Deadlines` | `live_clock`, `deadline`, `armed_deadline`, `post_deadline` | `ce_live_clock`, `ce_deadline`, `ce_armed_deadline`, `ce_post_deadline` | engine · `lib.rs` |
| `CoreEngine as KeptAnswers` | `open_kept`, `take_kept` | `ce_open_kept`, `ce_take_kept` | engine · `lib.rs` |
| `Lifecycle` | `select`, `with_publisher`, `session_records`, `engine` | `ce_lifecycle_select`, `ce_lifecycle_with_publisher`, `ce_session_next`, `ce_lifecycle_engine` | engine · `lifecycle.rs` |
| `Lifecycle` | `engine_mut`, `take_publication` | `ce_lifecycle_engine_mut`, `ce_lifecycle_take_publication` | engine · `lifecycle.rs` |
| `CoreLifecycle` | `lifecycle_session`, `lifecycle_posted_len`, `lifecycle_clock_selected`, `lifecycle_queued_wake_owner` | `ce_core_lifecycle_lifecycle_session`, `ce_core_lifecycle_lifecycle_posted_len`, `ce_core_lifecycle_lifecycle_clock_selected`, `ce_core_lifecycle_lifecycle_queued_wake_owner` | engine · `lifecycle.rs` |
| `CoreLifecycle` | `lifecycle_turns_from_mut`, `apply_posted_viewport` | `ce_core_lifecycle_lifecycle_turns_from_mut`, `ce_core_lifecycle_apply_posted_viewport` | engine · `lifecycle.rs` |
| `CoreEngine as CoreLifecycle` | `lifecycle_session`, `lifecycle_posted_len`, `lifecycle_clock_selected`, `lifecycle_queued_wake_owner` | `ce_lifecycle_session`, `ce_lifecycle_posted_len`, `ce_lifecycle_clock_selected`, `ce_lifecycle_queued_wake_owner` | engine · `lifecycle.rs` |
| `CoreEngine as CoreLifecycle` | `lifecycle_turns_from_mut`, `apply_posted_viewport` | `ce_lifecycle_turns_from_mut`, `ce_apply_posted_viewport` | engine · `lifecycle.rs` |
| `LifecyclePublisher` | `Publication`, `SCOPED_INPUT`, `run`, `take` | `CE_LIFECYCLE_PUBLISHER_PUBLICATION`, `CE_LIFECYCLE_PUBLISHER_SCOPED_INPUT`, `ce_lifecycle_publisher_run`, `ce_lifecycle_publisher_take` | engine · `lifecycle.rs` |
| `LifecyclePublisher` | `acknowledge`, `refuse`, `take_scene` | `ce_lifecycle_publisher_acknowledge`, `ce_lifecycle_publisher_refuse`, `ce_lifecycle_publisher_take_scene` | engine · `lifecycle.rs` |
| `() as LifecyclePublisher` | `Publication`, `SCOPED_INPUT`, `run`, `take` | `CE_UNIT_PUBLISHER_PUBLICATION`, `CE_UNIT_PUBLISHER_SCOPED_INPUT`, `ce_unit_publisher_run`, `ce_unit_publisher_take` | engine · `lifecycle.rs` |
| `() as LifecyclePublisher` | `acknowledge`, `refuse`, `take_scene` | `ce_unit_publisher_acknowledge`, `ce_unit_publisher_refuse`, `ce_unit_publisher_take_scene` | engine · `lifecycle.rs` |
| `LifecycleDialogs` | `acknowledge_dialogs`, `set_presented_dialogs` | `ce_lifecycle_dialogs_acknowledge_dialogs`, `ce_lifecycle_dialogs_set_presented_dialogs` | engine · `lifecycle.rs` |
| `() as LifecycleDialogs` | `acknowledge_dialogs`, `set_presented_dialogs` | `ce_unit_publisher_acknowledge_dialogs`, `ce_unit_publisher_set_presented_dialogs` | engine · `lifecycle.rs` |
| `Lifecycle as SessionLifecycle` | `post_session_activity`, `post_viewport` | `ce_lifecycle_post_session_activity`, `ce_lifecycle_post_viewport` | engine · `lifecycle.rs` |
| `Lifecycle as Engine` | `Capability`, `info`, `post`, `post_worker` | `CE_LIFECYCLE_CAPABILITY`, `ce_lifecycle_info`, `ce_lifecycle_post`, `ce_lifecycle_post_worker` | engine · `lifecycle.rs` |
| `Lifecycle as Engine` | `run`, `sync`, `completions_held`, `deliver` | `ce_lifecycle_run`, `ce_lifecycle_sync`, `ce_lifecycle_completions_held`, `ce_lifecycle_deliver` | engine · `lifecycle.rs` |
| `Lifecycle as Engine` | `replay_delivery`, `take_work`, `take_cancelled`, `resize` | `ce_lifecycle_replay_delivery`, `ce_lifecycle_take_work`, `ce_lifecycle_take_cancelled`, `ce_lifecycle_resize` | engine · `lifecycle.rs` |
| `Lifecycle as Engine` | `resize_recorded`, `acknowledge`, `refuse`, `take_revision` | `ce_lifecycle_resize_recorded`, `ce_lifecycle_acknowledge`, `ce_lifecycle_refuse`, `ce_lifecycle_take_revision` | engine · `lifecycle.rs` |
| `Lifecycle as Engine` | `open`, `url`, `turns`, `next_turn_index` | `ce_lifecycle_open`, `ce_lifecycle_url`, `ce_lifecycle_turns`, `ce_lifecycle_next_turn_index` | engine · `lifecycle.rs` |
| `Lifecycle as Engine` | `forget_turns`, `retire_step` | `ce_lifecycle_forget_turns`, `ce_lifecycle_retire_step` | engine · `lifecycle.rs` |
| `Lifecycle as Calls` | `take_calls` | `ce_lifecycle_take_calls` | engine · `lifecycle.rs` |
| `Lifecycle as ShownInputs` | `shown_identity`, `post_shown` | `ce_lifecycle_shown_identity`, `ce_lifecycle_post_shown` | engine · `lifecycle.rs` |
| `Lifecycle as Deadlines` | `live_clock`, `deadline`, `armed_deadline`, `post_deadline` | `ce_lifecycle_live_clock`, `ce_lifecycle_deadline`, `ce_lifecycle_armed_deadline`, `ce_lifecycle_post_deadline` | engine · `lifecycle.rs` |
| `Lifecycle as DialogCommands` | `acknowledge_dialogs`, `set_presented_dialogs` | `ce_lifecycle_acknowledge_dialogs`, `ce_lifecycle_set_presented_dialogs` | engine · `lifecycle.rs` |
| `Lifecycle as InsetViewport` | `resize_with_insets` | `ce_lifecycle_resize_with_insets` | engine · `lifecycle.rs` |
| `Lifecycle as EnvViewport` | `resize_with_sample` | `ce_lifecycle_resize_with_sample` | engine · `lifecycle.rs` |
| `CoreEngine` | `new_with_accounts`, `new_origin`, `has_app_sources`, `session` | `ce_new_with_accounts`, `ce_new_origin`, `ce_has_app_sources`, `ce_session` | origin · `origin_hooks.rs` |
| `CoreEngine` | `is_open`, `plan`, `own_app_sources`, `now_ms` | `ce_is_open`, `ce_plan`, `ce_own_app_sources`, `ce_now_ms` | origin · `origin_hooks.rs` |
| `CoreEngine` | `set_boot_clock`, `lend_uncaptured_clock`, `wall_time`, `set_action_hook` | `ce_set_boot_clock`, `ce_lend_uncaptured_clock`, `ce_wall_time`, `ce_set_action_hook` | origin · `origin_hooks.rs` |
| `CoreEngine` | `enable_accounts`, `account_seal`, `act_by_name`, `slot_by_name` | `ce_enable_accounts`, `ce_account_seal`, `ce_act_by_name`, `ce_slot_by_name` | origin · `origin_hooks.rs` |
| `CoreEngine` | `derive_by_name`, `resource_by_name`, `failed_resources`, `push_log` | `ce_derive_by_name`, `ce_resource_by_name`, `ce_failed_resources`, `ce_push_log` | origin · `origin_hooks.rs` |
| `CoreEngine` | `apply_origin_writes`, `clock_to`, `admits_reply`, `deliver_recorded` | `ce_apply_origin_writes`, `ce_clock_to`, `ce_admits_reply`, `ce_deliver_recorded` | origin · `origin_hooks.rs` |
| `CoreEngine` | `type_from_host`, `scrollable`, `image_nodes`, `replay_journal_event` | `ce_type_from_host`, `ce_scrollable`, `ce_image_nodes`, `ce_replay_journal_event` | origin · `origin_hooks.rs` |
| `CoreEngine` | `scene_generation`, `restore_scene_generation`, `finish_journal_replay`, `development_sites` | `ce_scene_generation`, `ce_restore_scene_generation`, `ce_finish_journal_replay`, `ce_development_sites` | origin · `origin_hooks.rs` |
| `CoreEngine` | `test_identifiers`, `field_edit_queued`, `post_observation`, `call_turn_heads` | `ce_test_identifiers`, `ce_field_edit_queued`, `ce_post_observation`, `ce_call_turn_heads` | origin · `origin_hooks.rs` |
| `CoreEngine` | `call_turns`, `latest_turn`, `call_refusal`, `take_ticket_visits` | `ce_call_turns`, `ce_latest_turn`, `ce_call_refusal`, `ce_take_ticket_visits` | origin · `origin_hooks.rs` |
| `CoreEngine` | `set_platform_dark`, `platform_dark`, `record_external_delivery`, `take_posted_events` | `ce_set_platform_dark`, `ce_platform_dark`, `ce_record_external_delivery`, `ce_take_posted_events` | origin · `origin_hooks.rs` |
| `CoreEngine` | `restore_posted_events` | `ce_restore_posted_events` | origin · `origin_hooks.rs` |
| `CoreEngine` | `set_row_pairs` | `ce_set_row_pairs` | publish · `publish.rs` |
| `ActionRefusal` | `message` | `ce_action_refusal_message` | state · `refusal.rs` |
| `CoreEngine` | `replace`, `reset`, `attach_inspector`, `dismiss_modal` | `ce_replace`, `ce_reset`, `ce_attach_inspector`, `ce_dismiss_modal` | routes · `routing.rs` |
| `CoreEngine` | `dismiss`, `selected_tab_orders`, `set_back_to_first_tab`, `back_top_visit` | `ce_dismiss`, `ce_selected_tab_orders`, `ce_set_back_to_first_tab`, `ce_back_top_visit` | routes · `routing.rs` |
| `CoreEngine` | `back_popped_visits`, `post_back_fenced`, `last_dispatch_verdict`, `fence_last_queued_for_dialog` | `ce_back_popped_visits`, `ce_post_back_fenced`, `ce_last_dispatch_verdict`, `ce_fence_last_queued_for_dialog` | routes · `routing.rs` |
| `CoreEngine` | `dispatch_node_event`, `dispatch_test_id_event`, `dispatch_node_event_args`, `drain_session_commands` | `ce_dispatch_node_event`, `ce_dispatch_test_id_event`, `ce_dispatch_node_event_args`, `ce_drain_session_commands` | snapshot · `style_snapshot/harness.rs` |
| `CoreEngine` | `host_navigate_go`, `host_navigate_back`, `set_committed_router`, `committed_router` | `ce_host_navigate_go`, `ce_host_navigate_back`, `ce_set_committed_router`, `ce_committed_router` | snapshot · `style_snapshot/harness.rs` |
| `CoreEngine` | `defer_due_mutation`, `queue_stall_basis`, `land_due_now`, `deliver_unlanded` | `ce_defer_due_mutation`, `ce_queue_stall_basis`, `ce_land_due_now`, `ce_deliver_unlanded` | snapshot · `style_snapshot/harness.rs` |
| `CoreEngine` | `resource_args_by_name` | `ce_resource_args_by_name` | snapshot · `style_snapshot/harness.rs` |
| `PlanIndex` | `new` | `ce_plan_index_new` | snapshot · `style_snapshot/index.rs` |
| `crate` | `project_static_snapshot_at`, `project_static_snapshot_indexed`, `project_static_snapshot` | `ce_project_static_snapshot_at`, `ce_project_static_snapshot_indexed`, `ce_project_static_snapshot` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `plan`, `viewport_dark`, `tree`, `tree_mut` | `ce_dev_style_snapshot_plan`, `ce_dev_style_snapshot_viewport_dark`, `ce_dev_style_snapshot_tree`, `ce_dev_style_snapshot_tree_mut` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `roots`, `view_node`, `select_chosen`, `find_views_by_test_id` | `ce_dev_style_snapshot_roots`, `ce_dev_style_snapshot_view_node`, `ce_dev_style_snapshot_select_chosen`, `ce_dev_style_snapshot_find_views_by_test_id` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `head`, `inactive`, `view_site`, `view_site_path` | `ce_dev_style_snapshot_head`, `ce_dev_style_snapshot_inactive`, `ce_dev_style_snapshot_view_site`, `ce_dev_style_snapshot_view_site_path` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `view_sites_all`, `collection`, `node`, `map_back` | `ce_dev_style_snapshot_view_sites_all`, `ce_dev_style_snapshot_collection`, `ce_dev_style_snapshot_node`, `ce_dev_style_snapshot_map_back` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `site_of`, `sites_all`, `row_token`, `view_row_token` | `ce_dev_style_snapshot_site_of`, `ce_dev_style_snapshot_sites_all`, `ce_dev_style_snapshot_row_token`, `ce_dev_style_snapshot_view_row_token` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `node_tokens`, `tuple_at`, `view_tuple_at`, `modes` | `ce_dev_style_snapshot_node_tokens`, `ce_dev_style_snapshot_tuple_at`, `ce_dev_style_snapshot_view_tuple_at`, `ce_dev_style_snapshot_modes` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `modes_of_view`, `active_regions`, `journal`, `slot` | `ce_dev_style_snapshot_modes_of_view`, `ce_dev_style_snapshot_active_regions`, `ce_dev_style_snapshot_journal`, `ce_dev_style_snapshot_slot` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `derive`, `resource`, `resource_is_placeholder`, `route_top_value` | `ce_dev_style_snapshot_derive`, `ce_dev_style_snapshot_resource`, `ce_dev_style_snapshot_resource_is_placeholder`, `ce_dev_style_snapshot_route_top_value` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `route_matches`, `visit_location`, `location_beneath`, `eval_root` | `ce_dev_style_snapshot_route_matches`, `ce_dev_style_snapshot_visit_location`, `ce_dev_style_snapshot_location_beneath`, `ce_dev_style_snapshot_eval_root` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `eval_root_tracking`, `eval_at`, `eval_at_view`, `find_by_test_id` | `ce_dev_style_snapshot_eval_root_tracking`, `ce_dev_style_snapshot_eval_at`, `ce_dev_style_snapshot_eval_at_view`, `ce_dev_style_snapshot_find_by_test_id` | snapshot · `style_snapshot/mod.rs` |
| `DevStyleSnapshot` | `handlers_of_view` | `ce_dev_style_snapshot_handlers_of_view` | snapshot · `style_snapshot/mod.rs` |
| `CoreEngine` | `style_snapshot` | `ce_style_snapshot` | snapshot · `style_snapshot/mod.rs` |
| `CoreEngine as ShownInputs` | `shown_identity`, `post_shown` | `ce_shown_identity`, `ce_post_shown` | input · `submit.rs` |
| `CoreEngine` | `live_external_href`, `dispatch_published_shown` | `ce_live_external_href`, `ce_dispatch_published_shown` | input · `submit.rs` |
| `CoreEngine` | `open_terminal`, `open_modals`, `update_terminal_surface`, `take_revision_with_terminal` | `ce_open_terminal`, `ce_open_modals`, `ce_update_terminal_surface`, `ce_take_revision_with_terminal` | origin · `terminal_companion.rs` |
| `CoreEngine` | `drain_terminal_commands`, `dispatch_terminal_key`, `close_terminal_modal_silently`, `dismiss_terminal_modal` | `ce_drain_terminal_commands`, `ce_dispatch_terminal_key`, `ce_close_terminal_modal_silently`, `ce_dismiss_terminal_modal` | origin · `terminal_companion.rs` |
| `CoreEngine` | `open_terminal_with_surface`, `refresh_terminal_sources`, `reload_terminal_plan`, `drain_terminal_live_tickets` | `ce_open_terminal_with_surface`, `ce_refresh_terminal_sources`, `ce_reload_terminal_plan`, `ce_drain_terminal_live_tickets` | origin · `terminal_reload.rs` |
| `CoreEngine` | `set_text_scale`, `update_owner`, `update_owner_with_keyboard`, `update_controller` | `ce_set_text_scale`, `ce_update_owner`, `ce_update_owner_with_keyboard`, `ce_update_controller` | viewport · `viewport.rs` |
| `CoreEngine` | `update_controller_regions`, `keyboard_policy`, `scroll_padding`, `scroll_clearance` | `ce_update_controller_regions`, `ce_keyboard_policy`, `ce_scroll_padding`, `ce_scroll_clearance` | viewport · `viewport.rs` |
| `CoreEngine` | `scroll_terms`, `local_safe_area`, `resize_with_sample`, `resize_placed` | `ce_scroll_terms`, `ce_local_safe_area`, `ce_resize_with_sample`, `ce_resize_placed` | viewport · `viewport.rs` |
| `CoreEngine` | `keyboard_settled`, `viewport_sample`, `viewport_fold`, `navigation_scroll_clearances` | `ce_keyboard_settled`, `ce_viewport_sample`, `ce_viewport_fold`, `ce_navigation_scroll_clearances` | viewport · `viewport.rs` |
| `CoreEngine` | `viewport_cover`, `viewport_layout_pass`, `set_tier2_layout_factory`, `set_tier2_shaper_attach` | `ce_viewport_cover`, `ce_viewport_layout_pass`, `ce_set_tier2_layout_factory`, `ce_set_tier2_shaper_attach` | viewport · `viewport.rs` |
| `CoreEngine` | `tier2_host_handle`, `set_layout_env_revision`, `table_work`, `work` | `ce_tier2_host_handle`, `ce_set_layout_env_revision`, `ce_table_work`, `ce_work` | viewport · `viewport.rs` |
| `CoreEngine as EnvViewport` | `resize_with_sample` | `ce_resize_with_sample` | viewport · `viewport.rs` |
| `CoreEngine as InsetViewport` | `resize_with_insets` | `ce_resize_with_insets` | viewport · `viewport.rs` |

## Engine, paint and web interfaces

For web, [shared/web.lsrk](shared/web.lsrk) owns the boot cursor,
snapshot reply admission, per-batch delivery order and publication
gate. [EXPORTS.md](EXPORTS.md) gives the four-file vendor list, phase
numbers and view iteration contract. The named session, route, tree
and evaluator operations still need live providers. No consumer gets
engine coverage credit from publishing the interface.

The [engine directory](engine/README.md) owns the input ring and lifecycle
loans, launch and retirement decisions, turn scheduling, row-pair lookups
synchronous query selection and saved-image codecs. The bridge
still supplies typed payloads, clock and publication calls,
plan and route lookups, the sorted saved-entry map, the
session and event handlers. Engine rows are partial. See the group
README for request codes and storage lifetimes.

The paint directory implements border shading, row selection and refusal,
vector inheritance, raster tint, literal diagnostics, the scene visitor,
stacking input storage, sibling ranks and the empty no-std operations.
The adapter supplies plan and reader lookups, storage, shared debug
accounting and conversion into the Rust scene container. See
[research](research.md) for what has independent Rust vectors.

* The visitor owner starts with cursor 0. Call ce_build_request, perform
  exactly the returned operation, and pass the completion to ce_build_next.
  The high half gives the message length. Request 1 prints a line, 2 reads
  variable presence, 3 reads the catalogue and calls ce_build_render, 4 writes
  its successful prefix, and 7 acquires the output directory. Request 6
  advances without an effect. Request 5 finishes and 0 aborts. A missing
  optional variable is a negative completion. Failure stays terminal.
  Start a render with empty image, offset and output loans. The high
  word selects the loan to grow on 1, 2 and 3 respectively. The low
  word gives the new element count. Retry with the same input bytes.
  Only 0 publishes the low word's visitor length. On 4 fail the read.
  On abort call ce_build_message_room with the debug text of any
  failed I/O and the unpublished output loan. Resize the image to
  the returned length. Pass the cursor, text and output loan to
  ce_build_failure to write the diagnostic into the expired image.
* ce_paint borrows 44 input words and 31 result words. Read bits 0
  and 1 of a successful result for paint and role presence. Values 4
  and 5 refuse colour roles and 6 refuses malformed storage.
* ce_vector_next retains one twelve-word row, starting with the
  header, current fill and current stroke. Lend a separate six-word
  parent row and pass cursor zero with parent availability. Requests
  1, 2 and 3 obtain the parent, its site and its paint. Return presence
  after each operation. Request 4 advances the parent cursor and
  5 resolves the retained channels with ce_vector. ce_paint_failure
  renders border, vector or tint refusals in a fresh UTF-8 loan.
* Start ce_colour_step with action zero and four zero cursor words.
  Lend the range for node cursor[0] on 4, the binding at cursor[2]
  on 5 and the string at cursor[2] on 1. Keep the range until the
  next node request. Publish the current string for background on 2
  and text on 3. Stop on 0. SC_NONE invalidates the candidate list.
* ce_stack_extra requests a semantic tag on 1, a popover presence
  read on 2 and neither on 0. Keep each string loan live only through
  the resulting ce_stack_read call.
* Start ce_stack_query with a declaration and cursor zero. Request 2
  borrows its binding range. For each later request of 4 or above,
  lend the binding at that value minus 4 and its original code pool.
  Answer 0 preserves stacking and 1 invalidates it. Discard a malformed
  loan on 3. The packed ce_stack_bindings entry remains available.
* ce_stack_put edits a counted sorted map. Supply one zero word for
  empty. A positive response requests a new word count. Retry on the
  same contents after growth. The u32 maximum signals invalid storage.
  ce_stack_get reserves the u64 maximum for a miss. Mixed-generation
  slots with the same index remain distinct.
* ce_stack_room takes preorder node and cumulative-end pairs plus
  the flat child count. Reject the u64 maximum. The low word sizes
  both the u32 flags and the byte mask for the widest sibling group.
  The high word sizes the u64 output for triples. The live adapter
  calls ce_stack_export with an exclusive candidate map, the same
  pairs, mutable child IDs and the output. K restores the IDs on
  success and releases its byte arena at return. For immutable IDs
  use ce_stack_publish and provide separate flag and mask loans.
  Only the returned prefix contains published rows. Each triple
  holds the node, signed rank bits and flags (isolation bit 0,
  policy bit 1). The projection owner publishes these keyed by
  node. Discard all scratch and the candidate on failure.

## Checks

Set RUST_TREE to the Exact3 checkout, or supply EXACT3_BASE outside
a lane. Provide EXACT3_PIN, K_PIN or LASER_PIN for the compiler, LASER
and LASER_LEAN_CHECK. The check uses CARGO_TARGET_DIR and LASER_CACHE_DIR
when provided and creates temporary defaults otherwise. Run `./check.sh` here for all checks,
`./check.sh differential` for the vector suite or `./check.sh bench` for
paired raw samples. The full command exits unsuccessfully on the pinned
contract fixture's missing Links.clipboard. It verifies the stock failure
and separately runs a diagnostic with the external fixture regenerated
in scratch. Each non-benchmark mode writes its own results to evidence.json.
The root runner snapshots all inputs in scratch to isolate the archive
and Rust bridges from coordinator merges. If the checkout changes during
the run, evidence remains in TMPDIR and the check exits unsuccessfully.
Set CE_CHECK_RUN to a new name to retain a separate tree and logs under
CARGO_TARGET_DIR/core-engine/runs. Named runs share one Cargo cache
for the joined Rust adapter. Its lock covers the entire package check.
The generated build script tracks the combined archive and separate
prefixed providers. The data, routes, input, projection, publish,
drawing, origin and inspect bridges are loaded with oracle/adapter/landed.py. The engine
reader and the window router have independent tables and entry points.
The root serializes group checks across runs because groups share
Cargo's default artifact directory. The lead probes and integrated
fixture comparison use a separate stock target.

Run `./check.sh seams` to build the complete production graph, verify it
on native64 and wasm32 and exercise the shared modules as siblings.
It writes [shared/evidence.json](shared/evidence.json). This mode leaves
the full result and its integration failures in evidence.json intact.
Run `python3 -B oracle/seams.py` afterward to compare this evidence with
the current join order and digest, module and test hashes, mutation
reports, the public names in
[EXPORTS.md](EXPORTS.md) and the waiting paths in [SEAMS.tsv](SEAMS.tsv).
For a changed shared module, run `shared/mutations.sh NAME`. It
runs the sibling Wasm tests first, then the full module check on
survivors. Review all survivors and copy NAME.tsv and NAME.json
from the core-engine/shared-mutations directory under CARGO_TARGET_DIR
to shared/NAME-mutations.tsv and shared/NAME-mutations.json. The latter
binds the report to the compiler pin, scripts, tests and transitive
sibling sources including generated files. The combined check verifies
these inputs. Older reports without these hashes are historical.
The current module check records the implementation and test digests
separately.
[LEAD-NOTES.md](LEAD-NOTES.md) gives the changes by consumer.
[NEEDS.md](NEEDS.md) lists outstanding owner interfaces.

Use `./check.sh joined` to run the production join and integrated Rust
checks without repeating each individual group check.

The full check builds the production join in manifest order and tests
the shared declarations. On success it saves that stage alone in the
run directory as seams-evidence.json. It then copies each landed group
to scratch and runs its check. The root runs paint directly and also checks a standalone paint
driver when one is present. Group evidence is embedded under
combined.groups. A zero exit still fails the aggregate when a group
or rung explicitly reports failure or the fresh evidence is missing.
The bridge uses the joined library. The differential
mode runs the paint and URL comparisons and joined build. Use `engine/check.sh`
for the engine replay alone and `oracle/mutations.sh` for the additional
sampled mutation audit. Use `oracle/web/check.sh` for the products fixture
and `traces/check.sh` for the generated turn campaigns.
Use `geometry/check.sh` for the layout suites, `scroll/check.sh` for
scroll, scene and refresh cases and `contracts/check.sh` for contracts,
column and the two support modules. The last two compare known native
failures by name and diagnostic. The contracts check also requires the
stock E0063 before comparing a separate regenerated fixture.

The lead oracle contains 5,354 lines of scaffolding, excluding the
3,346 lines in oracle/adapter. The engine oracle has 4,990 lines.
Shared drivers, tests and mutation tooling account for another 2,384
lines. Geometry adds 1,322 lines under geometry/oracle. The traces
runner adds 85 lines under traces/oracle. Scroll and contracts add
685 and 407 lines under their respective oracle directories. These totals count Rust, K, Python, JavaScript and shell code.
They exclude generated bindings and data files. The lead and engine
check.sh scripts add 14 and 10 lines respectively.

The combined graph uses each group's join.list and shares identical
vendor files by content hash. The root selects base 006 for text,
number, radix, fields, pull, checksum, digest and libm. Each run compares
the original vendored copies with every published snapshot and refuses
a source that matches none. CE_BASE_SNAPSHOTS defaults to the checkout's
examples/exact3/base/snapshot directory. When testing an isolated copy
point it at that same directory. The evaluator span stays private. One engine types.lsrk
precedes all group implementations. Run `python3 -B oracle/inventory.py`
for crate totals. The inventory in oracle/inventory.tsv fixes all 116
paths and the brief's line counts. A group without a directory contributes
only untouched rows. Each landed ledger must cover its assigned paths once.

Run `python3 -B oracle/exercise.py --test multi_window_1212` from here
to build the joined targets and exercise an unchanged Rust suite in
scratch. Substitute `--lib fuzz_tests` to select library cases. The command
accepts Cargo test arguments after the selector. It never rewrites the
external fixture. It gives no coverage credit by itself. Verify which
functions reach K, vectorize their inputs, and retain mutation checks.

The colour transfer check generates the 256 binary32 words in Wasm with
the vendored base 006 libm. It checks every word against the locked
Rust libm 0.2.16 reference and reports platform powf differences in ULPs.
The production lookup table has no Rust or libm build dependency.
Use `./check.sh joined` for the joined archive, paint and URL suites and scratch
integration while independent group checks run. The default command
also runs every landed group check.

When running independent mutation samples set CE_MUTATION_RUN to a
distinct directory name for each sample. The default is mutations
under the core-engine target directory. Only letters, digits,
underscores and hyphens are accepted. Start with a letter or digit.

### Standalone group checks and unchanged sweeps

The aggregate runs each group in a disposable copy. In the Windows
copy it selects the existing sampling.sample verifier with rerun=False
after comparing the sources with [the input hashes](oracle/windows-sweep.json).
At replay it checks the compiler, Rust inputs, joined programs, regenerated
vectors, sampled mutations and survivor list. The report labels the earlier
sweep and the current verification separately. For native, the runner
calls the group's oracle, k, join, generated and integrated modes and
the fixed semantic tests. The native group's separate sampling command
remains with its writer. Neither path changes the group's checkout.

Input also reads its committed evidence.json to authenticate the
receiver against the production source, compiler and Exact3 revision.
The aggregate includes it in the source fingerprint and keeps it in
the disposable copy. It requires the check to replace or rewrite
the file before accepting the new report.

The aggregate verifies the Input group's ten recorded sweeps against
[the input hashes](oracle/input-sweep.json), the full joined source
and the replay rebuilt from the group vectors. It checks each manifest,
original compiler identity, source line and refusal total. The group
still runs its fixed negative tests, stock comparison and million-step
campaigns. The verifier replaces only the unconditional queue of new
samples in the disposable copy. Changed inputs require fresh evidence.
