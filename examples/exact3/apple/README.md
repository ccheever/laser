# exact-apple-session in Laser K

Experimental work at the pinned Exact3 revision. [PLAN.md](PLAN.md) describes
the lifetime of every shared store. [GROUPS.tsv](GROUPS.tsv) assigns the
47 files. Root [coverage.csv](coverage.csv) covers the seven lead files.
The eight other groups, including the staffed [snapshot](snapshot/README.md)
group, are ready and open. Each has landed work and its own ledger. The
combined check stages a copy of each landed group regardless of staffing
state. Group evidence from this run stays in the scratch workspace and
[combined-evidence.json](combined-evidence.json). Shipping Rust stays in
place. The interface below includes planned work.

## Shared Apple state

[SEAMS.tsv](SEAMS.tsv) ranks 34 named Rust responsibilities. Eighteen have a
checked consumer and 16 are published for adoption. The [path map](shared/waiting.tsv)
has 26 distinct waiting paths and 11,974 Rust lines. A file can need several
interfaces. These numbers include work outside the shared modules.

[EXPORTS.md](EXPORTS.md) lists 33 frozen records, 12 additional records and
76 public functions across 17 modules. [LEAD-NOTES.md](LEAD-NOTES.md) gives
the replacements by group. [NEEDS.md](NEEDS.md) identifies provider-owned
types with exact waiting paths and file lengths. Use the staging recipe in
[PLAN.md](PLAN.md) and keep each row arena and its data slab together.

The [controller](window/README.md) now delegates both public entry points
to the shared session request. The caller lends the engine payload for one
dispatch. The check compares all fields and both status paths, then requires
both a skipped call and a replaced answer to change the observations. The
engine and resize recorder retain their own separate responsibilities.

Run `python3 -B oracle/seams.py` with the lane environment for just the
shared clients. Each runs in native O3, ASan/UBSan, Pilot and Wasm.
The root build tests them individually and with all 17 modules imported
together. The full check also compares the turn, intent and wake traces
with Rust. After editing a shared K module
run `python3 -B oracle/seams.py mutate windows`, substituting its stem.
The check verifies saved sample inputs by SHA-256. Shared samples retain
their original compiler pin. The lead runs its extra gesture tests
and bounded allocation probes in an independent scratch module. The
[gesture samples](gestures/evidence.json) retain the group’s unmodified
inputs. The check verifies the seed, compiler, per-file limit, fingerprints
and raw results for all 176 faults. The [earlier joined samples](oracle/gesture-sweeps.json)
document the previous 24-per-file experiment.

## Interface

The tables include feature-gated items and macro expansions. In each row
functions correspond left to right. C entries lose the exact_ prefix and
gain apple_. Captured archives reuse the same operation with their own
engine handle. References into an owner expire on its next corresponding
edit or release. Callbacks receive a synchronous loan unless the owner has
explicitly retained the callback. C shims convert pointers and perform
operations K requests. No pointer is a portable identifier.

| Rust types, fields and exports | K representation | Owner |
|---|---|---|
| links::Registry, FixedRegistry, Default, core, into_raw, take | AppleRegistry, apple_links_create, apple_links_transfer. open_at_creation, accessible, requests, account_requests, lists, list_seek, router, transport, settings and row_pairs are flag bits 0..9. border_grid is grid. | Creator transfers one box to boot. Null selects core. |
| links::{requests, requests_account, transport, router, settings, lists, list_seek, canvas, format, geometry, surface, keyframes, components}::select and exact_links_ exports | apple_links_select, in link_table order. The account and seek variants refine request and list. | Exclusive selection before transfer |
| identifiers::Cursor, Default, Receive | AppleCursor, AppleIdentifier and synchronous visitor | Cursor owns names, callback borrows one update |
| Held, ExactPixelRect, ExactReorderRow, ExactReorderRowEmit, ExactReorderVisit | AppleHeld, ApplePixelRect, AppleReorderRow (node, role, parent_list, row_node, flags, index, id_len, row_y, row_height), visit request | Snapshot lends rows, visitor copies ID bytes |
| Session, SessionState, SessionLoader, captured_session::Session, CoreEngine, canvas::Interim | AppleSession with loader and engine handles | Session owns loaded engine and optional children |
| BODY_CEILING, PAGE_LINKED | APPLE_BODY_CEILING, APPLE_PAGE_LINKED | Immutable build selection |
| Measure, PlatformMeasure, StyledMeasure, PlatformStyledMeasure, Platform::measure, StyledPlatform::measure | AppleMeasure, apple_measure, AppleMetrics | Platform lends callback until close |
| ClipboardEmit, HapticEmit | AppleRequest delivery operations | Caller owns callback context |
| WindowIo (intent_url, intent_target, nav_bytes), AppHandle, ColumnRectC (column, x_px, width_px, visible), HostCommand | AppleWindowIo, AppleApp, AppleColumnRect, AppleCommand | Window owns output buffers and an app hold |
| app_modules::Pending, Inbox, Notice::{Cancel, Start}, Receive, Cancel | ApplePending, inbox handles, AppleNotice, AppleCall and callback requests | Pending owns live completions and argument bytes |
| AppleIbexCarrier, IbexAppCarrier | AppleWorker.runtime | Carrier holds VM until close |
| AppleGestureSession, Default, ExactGestureCommitEmit, ExactReorderOffsetEmit, ExactReorderTargetEmit, ExactReorderListQuery, ExactReorderHandleEmit | AppleGesture, AppleRequest and AppleCompletion | Motion owner drains one queue per request |
| SCROLL_ALLOW_SIMULTANEOUS, SCROLL_REQUIRE_FAILURE, SCROLL_BLOCK_INTERCEPT, BRIDGE_STATE_POSSIBLE, BRIDGE_STATE_BEGAN, BRIDGE_STATE_CHANGED, BRIDGE_STATE_ENDED, BRIDGE_STATE_CANCELLED | Same names with APPLE_ prefix, scroll bits 1/2/4 and states 0..4 | Immutable wire constants |
| canvas::RowInfo, Command (op, operands), REPLAY | AppleRowInfo, AppleDrawCommand, APPLE_REPLAY | Frame owns rows and command slabs |
| tier2_text::appkit::DrawFonts | AppleFont rows | Window retains faces |
| ImageSize, ContentOwnerId, LayoutRegions, OwnerSample, ScrollClearance, ScrollTerms, ViewportSample, RowPairConfig, ImageNodeRow, VectorNodeRow, Lifecycle, LifecyclePublisher, DEFAULT_VIEWPORT, ListPlacement | Borrow corresponding image API, engine API, core engine and core plan projections unchanged | Defining dependency owns the underlying value |
| input_constructors!, styled_input_constructors!, core_entries!, drive_entries!, native_entries!, native_input_installers!, window_entries!, controller_entry!, apple_scroll_query!, viewport_entries! | Per-archive exports of the operations below. Installer takes a selected engine operation. | Build selects namespace. No second runtime owner. |

Public modules accessibility, identifiers, links, window, app_modules, canvas,
captured_session, gestures, ibex_carrier, mac_calls and tier2_text (including
appkit) map to their source rows. Root and launch glob reexports refer to
the same entries. The Rust tests retain their original symbols.

| Rust module and functions | K targets | State or output owner |
|---|---|---|
| `src/links` — `core`, `into_raw`, `take`, `select_requests` | `apple_links_create`, `apple_links_transfer`, `apple_links_transfer`, `apple_links_select` | Exclusive registry |
| `src/links` — `select_account_requests`, `configure`, `select_lists`, `select_seek` | `apple_links_select`, `apple_links_configure`, `apple_links_select`, `apple_links_select` | Exclusive registry |
| `src/links` — `check_session_bytes`, `check_origin_plan`, `exact_links_border_grid`, `exact_links_create` | `apple_links_session / apple_admit`, `apple_links_scan / apple_links_origin`, `apple_links_grid`, `apple_links_create` | Exclusive registry |
| `src/links` — `exact_links_create_deferred` | `apple_links_create` | Exclusive registry |
| `src/accessibility` — `exact_links_accessibility_walk`, `exact_links_accessibility_receipts`, `exact_links_accessibility_row_pairs` | `apple_accessibility`, `apple_accessibility`, `apple_accessibility` | Exclusive registry |
| `src/identifiers` — `read_test_identifiers`, `read`, `exact_identifier_cursor_free`, `exact_session_identifiers` | `apple_identifier_visit / apple_identifier_finish`, `apple_identifier_read`, `apple_identifier_cursor_free`, `apple_session_identifiers` | Cursor |
| `src/revision` — `exact_revision_header`, `exact_revision_rows`, `exact_revision_release` | `apple_revision_header`, `apple_revision_rows / apple_revision_loan`, `apple_revision_release` | Revision reader |
| `src/snapshot` — `exact_snapshot_grid_update`, `exact_snapshot_pixel_rect`, `exact_snapshot_create`, `exact_snapshot_admits_canvas` | `apple_snapshot_grid_update`, `apple_snapshot_pixel_rect`, `apple_snapshot_create`, `apple_snapshot_admits_canvas` | Held scene |
| `src/snapshot` — `exact_snapshot_apply`, `exact_snapshot_header`, `exact_snapshot_node`, `exact_snapshot_parent` | `apple_snapshot_apply`, `apple_snapshot_header`, `apple_snapshot_node`, `apple_snapshot_parent` | Held scene |
| `src/snapshot` — `exact_snapshot_font`, `exact_snapshot_text`, `exact_snapshot_name`, `exact_snapshot_role` | `apple_snapshot_font`, `apple_snapshot_text`, `apple_snapshot_name`, `apple_snapshot_role` | Held scene |
| `src/snapshot` — `exact_snapshot_inert`, `exact_snapshot_accepts_target`, `exact_snapshot_order`, `exact_snapshot_has_modal` | `apple_snapshot_inert`, `apple_snapshot_accepts_target`, `apple_snapshot_order`, `apple_snapshot_has_modal` | Held scene |
| `src/snapshot` — `exact_snapshot_scroll_extent`, `exact_snapshot_entries`, `exact_snapshot_error`, `exact_snapshot_free` | `apple_snapshot_scroll_extent`, `apple_snapshot_entries`, `apple_snapshot_error`, `apple_snapshot_free` | Held scene |
| `src/snapshot` — `exact_snapshot_seed_base`, `exact_revision_wrong_base`, `exact_snapshot_whole`, `exact_revision_fixture` | `apple_snapshot_seed_base`, `apple_revision_wrong_base`, `apple_snapshot_whole`, `apple_revision_fixture` | Held scene |
| `src/snapshot` — `exact_snapshot_all`, `exact_snapshot_place`, `exact_snapshot_children`, `exact_snapshot_row` | `apple_snapshot_all`, `apple_snapshot_place`, `apple_snapshot_children`, `apple_snapshot_row` | Held scene |
| `src/snapshot` — `exact_snapshot_node_table_mask`, `exact_snapshot_side_text`, `exact_snapshot_visit_reorders`, `exact_snapshot_title` | `apple_snapshot_node_table_mask`, `apple_snapshot_side_text`, `apple_snapshot_visit_reorders`, `apple_snapshot_title` | Held scene |
| `src/snapshot` — `exact_snapshot_apply_measured` | `apple_snapshot_apply_measured` | Held scene |
| `src/observation` — `exact_snapshot_observe` | `apple_snapshot_render`, `apple_snapshot_observe`, `apple_snapshot_publish` | Held lends its scene. K derives the probe order and writes a complete document if it fits. |
| `src/gestures` — `new`, `observe`, `register_dsl`, `sample_transform` | `apple_gestures_new`, `apple_gestures_observe`, `apple_gestures_register_dsl`, `apple_gestures_sample_transform` | Gesture session |
| `src/gestures` — `handoff_bounds`, `primary_gesture_id`, `remove`, `scroll_arbitration` | `apple_gestures_handoff_bounds`, `apple_gestures_primary_gesture_id`, `apple_gestures_remove`, `apple_gestures_scroll_arbitration` | Gesture session |
| `src/gestures` — `step_pointer`, `advance`, `next_deadline`, `detach_node` | `apple_gestures_step_pointer`, `apple_gestures_advance`, `apple_gestures_next_deadline`, `apple_gestures_detach_node` | Gesture session |
| `src/gestures` — `observe_when_idle`, `take_haptics`, `take_commits`, `last_events` | `apple_gestures_observe_when_idle`, `apple_gestures_take_haptics`, `apple_gestures_take_commits`, `apple_gestures_last_events` | Gesture session |
| `src/gestures` — `exact_gesture_session_create`, `exact_gesture_session_free`, `exact_gesture_register_dsl`, `exact_gesture_scroll_arbitration` | `apple_gesture_session_create`, `apple_gesture_session_free`, `apple_gesture_register_dsl`, `apple_gesture_scroll_arbitration` | Gesture session |
| `src/gestures` — `exact_gesture_step_pointer`, `exact_gesture_advance`, `exact_gesture_next_deadline`, `exact_gesture_detach_node` | `apple_gesture_step_pointer`, `apple_gesture_advance`, `apple_gesture_next_deadline`, `apple_gesture_detach_node` | Gesture session |
| `src/gestures` — `exact_gesture_sample_transform`, `exact_gesture_handoff_bounds`, `exact_gesture_take_haptics`, `exact_gesture_take_commits` | `apple_gesture_sample_transform`, `apple_gesture_handoff_bounds`, `apple_gesture_take_haptics`, `apple_gesture_take_commits` | Gesture session |
| `src/gestures` — `exact_gesture_reorder_sync_snapshot`, `exact_gesture_reorder_step_pointer`, `exact_gesture_reorder_refresh`, `exact_gesture_reorder_reject_hold` | `apple_gesture_reorder_sync_snapshot`, `apple_gesture_reorder_step_pointer`, `apple_gesture_reorder_refresh`, `apple_gesture_reorder_reject_hold` | Gesture session |
| `src/gestures` — `exact_gesture_reorder_cancel`, `exact_gesture_reorder_autoscroll`, `exact_gesture_reorder_lifted`, `exact_gesture_reorder_sibling_offsets` | `apple_gesture_reorder_cancel`, `apple_gesture_reorder_autoscroll`, `apple_gesture_reorder_lifted`, `apple_gesture_reorder_sibling_offsets` | Gesture session |
| `src/gestures` — `exact_gesture_reorder_available_actions`, `exact_gesture_reorder_step_action`, `exact_gesture_observe_style` | `apple_gesture_reorder_available_actions`, `apple_gesture_reorder_step_action`, `apple_gesture_observe_style` | Gesture session |
| `src/text` — `boot_styled`, `boot_styled_inputs`, `create_styled`, `exact_session_create_styled` | `apple_text_boot_styled`, `apple_boot_styled_inputs`, `apple_text_create_styled`, `apple_session_create_styled` | Window measurer |
| `src/tier2_text` — `project`, `get`, `exact_session_font_ref`, `exact_session_tier2_invalidate_env` | `apple_tier2_text_project`, `apple_tier2_text_get`, `apple_session_font_ref`, `apple_session_tier2_invalidate_env` | Window font state |
| `src/tier2_text` — `exact_session_tier2_benchmark`, `exact_tier2_benchmark_into`, `exact_session_stress_prepare`, `exact_session_stress_reflow` | `apple_session_tier2_benchmark`, `apple_tier2_benchmark_into`, `apple_session_stress_prepare`, `apple_session_stress_reflow` | Window font state |
| `canvas/commands` — `validate`, `records`, `lower` | `apple_commands_validate`, `apple_commands_records`, `apple_commands_lower` | Drawing session |
| `canvas/session` — `create`, `exact_canvas_take`, `exact_canvas_scene`, `exact_canvas_row` | `apple_session_create`, `apple_canvas_take`, `apple_canvas_scene`, `apple_canvas_row` | Drawing session |
| `canvas/session` — `exact_canvas_row_error`, `exact_canvas_free`, `exact_canvas_settle`, `exact_canvas_appearance` | `apple_canvas_row_error`, `apple_canvas_free`, `apple_canvas_settle`, `apple_canvas_appearance` | Drawing session |
| `canvas/session` — `exact_canvas_test_node`, `exact_canvas_work`, `exact_canvas_apply_drawing`, `exact_canvas_backing_limit` | `apple_canvas_test_node`, `apple_canvas_work`, `apple_canvas_apply_drawing`, `apple_canvas_backing_limit` | Drawing session |
| `canvas/session` — `exact_canvas_waiting_on_mount`, `exact_canvas_image_sizes`, `exact_canvas_shown_identity`, `exact_canvas_shown_identity_same` | `apple_canvas_waiting_on_mount`, `apple_canvas_image_sizes`, `apple_canvas_shown_identity`, `apple_canvas_shown_identity_same` | Drawing session |
| `canvas/session` — `exact_canvas_shown_identity_release`, `exact_canvas_post_press`, `exact_canvas_post_text`, `exact_canvas_post_submit` | `apple_canvas_shown_identity_release`, `apple_canvas_post_press`, `apple_canvas_post_text`, `apple_canvas_post_submit` | Drawing session |
| `canvas/session` — `exact_canvas_post_native`, `exact_canvas_run_native`, `exact_canvas_post_text_with_capture`, `exact_canvas_field_edit_queued` | `apple_canvas_post_native`, `apple_canvas_run_native`, `apple_canvas_post_text_with_capture`, `apple_canvas_field_edit_queued` | Drawing session |
| `src/app_modules` — `send`, `append`, `take_ordinary`, `collect` | `apple_app_modules_send`, `apple_app_modules_append`, `apple_app_modules_take_ordinary`, `apple_app_modules_collect` | Pending and inbox |
| `src/app_modules` — `publish`, `complete`, `exact_app_modules_take`, `exact_app_modules_live` | `apple_app_modules_publish`, `apple_app_modules_complete`, `apple_app_modules_take`, `apple_app_modules_live` | Pending and inbox |
| `src/app_modules` — `exact_app_modules_publish`, `exact_app_modules_reply` | `apple_app_modules_publish`, `apple_app_modules_reply` | Pending and inbox |
| `src/ibex_carrier` — `pump_session_calls`, `open`, `call`, `carrier` | `apple_ibex_carrier_pump_session_calls`, `apple_ibex_carrier_open`, `apple_ibex_carrier_call`, `apple_ibex_carrier_carrier` | Carrier |
| `src/ibex_carrier` — `exact_ibex_carrier_create`, `exact_ibex_carrier_call`, `exact_ibex_carrier_error`, `exact_ibex_carrier_free` | `apple_ibex_carrier_create`, `apple_ibex_carrier_call`, `apple_ibex_carrier_error`, `apple_ibex_carrier_free` | Carrier |
| `src/ibex_carrier` — `exact_ibex_carrier_pump_session` | `apple_ibex_carrier_pump_session` | Carrier |
| `src/mac_calls` — `take_worker_modules`, `exchange_worker_calls`, `exact_mac_calls_start`, `exact_mac_calls_pump` | `apple_mac_calls_take_worker_modules`, `apple_mac_calls_exchange_worker_calls`, `apple_mac_calls_start`, `apple_mac_calls_pump` | Pending calls and worker |
| `src/mac_calls` — `exact_mac_calls_idle`, `exact_mac_calls_discard`, `exact_mac_calls_close` | `apple_mac_calls_idle`, `apple_mac_calls_discard`, `apple_mac_calls_close` | Pending calls and worker |
| `src/window` — `read_optional_utf8`, `read_utf8_slice`, `write_target_id_out`, `write_window_intent_out` | `apple_window_read_optional_utf8`, `apple_window_read_utf8_slice`, `apple_window_write_target_id_out`, `apple_window_write_window_intent_out` | Window or app hold |
| `src/window` — `write_export_nav_out`, `write_surface_message_out`, `build_core_in_app`, `build_core_styled_in_app` | `apple_window_write_export_nav_out`, `apple_window_write_surface_message_out`, `apple_window_build_core_in_app`, `apple_window_build_core_styled_in_app` | Window or app hold |
| `src/window` — `exact_session_set_webpage_origin`, `exact_session_set_dual_screen`, `exact_session_set_fold_geometry`, `exact_session_set_modal_bounds` | `apple_session_set_webpage_origin`, `apple_session_set_dual_screen`, `apple_session_set_fold_geometry`, `apple_session_set_modal_bounds` | Window or app hold |
| `src/window` — `exact_session_attach_inspector`, `exact_session_update_owner`, `exact_session_update_owner_with_keyboard`, `exact_session_target_id` | `apple_session_attach_inspector`, `apple_session_update_owner`, `apple_session_update_owner_with_keyboard`, `apple_session_target_id` | Window or app hold |
| `src/window` — `exact_session_sync_auth_fence`, `exact_session_take_window_intent`, `exact_session_export_nav`, `exact_session_restore_nav` | `apple_session_sync_auth_fence`, `apple_session_take_window_intent`, `apple_session_export_nav`, `apple_session_restore_nav` | Window or app hold |
| `src/window` — `exact_app_create`, `exact_app_destroy`, `exact_app_find_window_by_target`, `exact_app_auth_epoch` | `apple_app_create`, `apple_app_destroy`, `apple_app_find_window_by_target`, `apple_app_auth_epoch` | Window or app hold |
| `src/window` — `exact_app_scheme`, `deliver_host_commands`, `exact_session_take_host_commands`, `exact_session_acknowledge_host_commands` | `apple_app_scheme`, `apple_window_deliver_host_commands`, `apple_session_take_host_commands`, `apple_session_acknowledge_host_commands` | Window or app hold |
| `src/window` — `exact_session_app_scheme`, `exact_session_create_in_app`, `exact_session_create_styled_in_app`, `exact_session_set_surface_record` | `apple_session_app_scheme`, `apple_session_create_in_app`, `apple_session_create_styled_in_app`, `apple_session_set_surface_record` | Window or app hold |
| `src/window` — `exact_session_take_surface_message`, `host_command_wire` | `apple_session_take_surface_message`, `apple_host_command_wire` | Window or app hold |
| `src/window/controller` — `exact_session_update_controller`, `exact_session_update_controller_regions` | `apple_control_update`, `apple_shared_session_controller` | K chooses the controller operation and marshals the optional layout. The session executes the engine request. |
| `src/window/launch` — `retain_app`, `styled_window`, `exact_app_for_window` | `apple_launch_retain_app`, `apple_launch_styled_window`, `apple_app_for_window` | Window or app hold |
| `src/viewport` — `record_resize_with_insets`, `exact_session_resize_with_insets`, `exact_session_resize_with_sample`, `exact_session_resize_placed` | `apple_viewport_record_resize_with_insets`, `apple_session_resize_with_insets`, `apple_session_resize_with_sample`, `apple_session_resize_placed` | Session viewport |
| `src/viewport` — `exact_session_keyboard_settled`, `exact_session_column_rects`, `exact_session_viewport_cover`, `exact_session_viewport_layout_pass` | `apple_session_keyboard_settled`, `apple_session_column_rects`, `apple_session_viewport_cover`, `apple_session_viewport_layout_pass` | Session viewport |
| `src/viewport` — `exact_session_scroll_terms`, `exact_session_scroll_padding`, `exact_session_scroll_clearance` | `apple_session_scroll_terms`, `apple_session_scroll_padding`, `apple_session_scroll_clearance` | Session viewport |
| `src/lib` — `strip_app_scheme`, `prepared`, `prepare`, `prepare_with_url` | `apple_session_strip_app_scheme`, `apple_session_prepared`, `apple_session_prepare`, `apple_session_prepare_with_url` | Session loader |
| `src/lib` — `failed`, `output`, `image_error`, `window_io` | `apple_session_failed`, `apple_session_output`, `apple_session_image_error`, `apple_session_window_io` | Session loader |
| `src/lib` — `advance_live_clock`, `engine`, `resize`, `open` | `apple_session_advance_live_clock`, `apple_session_engine`, `apple_session_resize`, `apple_session_open` | Session loader |
| `src/lib` — `open_bytes`, `settler`, `run`, `keep_turns` | `apple_session_open_bytes`, `apple_session_settler`, `apple_session_run`, `apple_session_keep_turns` | Session loader |
| `src/lib` — `read_turns`, `finish_reading_turns`, `record`, `record_acknowledgement` | `apple_session_read_turns`, `apple_session_finish_reading_turns`, `apple_session_record`, `apple_session_record_acknowledgement` | Session loader |
| `src/lib` — `acknowledge_revision`, `refuse_revision`, `dismiss_modal`, `error_output` | `apple_session_acknowledge_revision`, `apple_session_refuse_revision`, `apple_session_dismiss_modal`, `apple_session_error_output` | Session loader |
| `src/lib` — `take`, `post`, `boot`, `boot_inputs` | `apple_session_take`, `apple_session_post`, `apple_session_boot`, `apple_boot_inputs` | Session loader |
| `src/lib` — `boot_core`, `boot_core_styled`, `create`, `exact_session_open` | `apple_session_boot_core`, `apple_session_boot_core_styled`, `apple_session_create`, `apple_session_open` | Session loader |
| `src/lib` — `exact_session_resize`, `exact_session_press`, `exact_session_text`, `exact_session_back` | `apple_session_resize`, `apple_session_press`, `apple_session_text`, `apple_session_back` | Session loader |
| `src/lib` — `exact_session_dismiss_modal`, `exact_session_run`, `exact_session_take_clipboard`, `exact_session_take_haptics` | `apple_session_dismiss_modal`, `apple_session_run`, `apple_session_take_clipboard`, `apple_session_take_haptics` | Session loader |
| `src/lib` — `exact_session_keep_turns`, `exact_session_acknowledge`, `exact_session_error`, `exact_session_take` | `apple_session_keep_turns`, `apple_session_acknowledge`, `apple_session_error`, `apple_session_take` | Session loader |
| `src/lib` — `exact_session_free`, `exact_session_refuse`, `exact_mac_text_scale`, `exact_mac_window_page` | `apple_session_free`, `apple_session_refuse`, `apple_mac_text_scale`, `apple_mac_window_page` | Session loader |
| `src/lib` — `default_row_pairs`, `plan_has_list`, `core_engine`, `core_styled_engine` | `apple_session_default_row_pairs`, `apple_session_plan_has_list`, `apple_session_core_engine`, `apple_session_core_styled_engine` | Session loader |
| `src/lib` — `exact_session_image_sizes`, `field_edit_queued`, `exact_session_create` | `apple_session_image_sizes`, `apple_session_field_edit_queued`, `apple_session_create` | Session loader |
| `src/captured_session` — `read`, `exact_session_identifiers`, `exact_session_open`, `exact_session_resize` | `apple_captured_session_read`, `apple_session_identifiers`, `apple_session_open`, `apple_session_resize` | Session loader |
| `src/captured_session` — `exact_session_back`, `exact_session_dismiss_modal`, `exact_session_run`, `exact_session_take_clipboard` | `apple_session_back`, `apple_session_dismiss_modal`, `apple_session_run`, `apple_session_take_clipboard` | Session loader |
| `src/captured_session` — `exact_session_take_haptics`, `exact_session_keep_turns`, `exact_session_acknowledge`, `exact_session_error` | `apple_session_take_haptics`, `apple_session_keep_turns`, `apple_session_acknowledge`, `apple_session_error` | Session loader |
| `src/captured_session` — `exact_session_take`, `exact_session_free`, `exact_session_refuse` | `apple_session_take`, `apple_session_free`, `apple_session_refuse` | Session loader |
| `src/drive` — `drive`, `drive_json`, `url_output`, `install_fixtures` | `apple_drive_drive`, `apple_drive_drive_json`, `apple_drive_url_output`, `apple_drive_install_fixtures` | Carried exchanges |
| `src/drive` — `exact_session_drive`, `exact_session_url`, `exact_session_fixtures`, `exact_session_development_sites` | `apple_session_drive`, `apple_session_url`, `apple_session_fixtures`, `apple_session_development_sites` | Carried exchanges |
| `src/native` — `native_input`, `exact_session_native`, `exact_session_native_decision`, `exact_session_webview_policy` | `apple_native_native_input`, `apple_session_native`, `apple_session_native_decision`, `apple_session_webview_policy` | Session loader |
| `src/native` — `exact_session_webview_sizes` | `apple_session_webview_sizes` | Session loader |
| `src/mac_markdown` — `exact_mac_markdown`, `exact_mac_markdown_free` | `apple_mac_markdown`, `apple_mac_markdown_free` | Session loader |
| `src/no_std_rt` — `System::{alloc, alloc_zeroed, dealloc, realloc}` | `apple_session_allocator` | K selects each request and release order. The host owns the pointers. |
| `src/no_std_rt` — `rust_eh_personality` | `apple_no_std_rt_rust_eh_personality` | Platform runtime |

## Implemented lead boundary

The native AppleNames owner holds the slot index, name bytes, current
marks, retirement cursor and optional epoch. The host supplies one
exclusive handle and an engine availability result. apple_cursor_request
chooses create, borrow, keep or release. apple_cursor_since determines
whether to ask for a delta. A visit suppresses, publishes, removes or
reports exhaustion before a write becomes visible. On a completed turn,
call finish until zero. A nonzero value is one plus the slot to remove.
Incarnation zero clears the previous epoch. No pointer into an arena is
lent to a callback.

The C registry exposes eight mutable Boolean fields, a grid and two
callback slots. On entry `apple_registry_read` reads the public fields,
including changes by other consumers. `apple_registry_write` publishes
the resulting flags. `apple_registry_hook` requests the shared row-pair
or settings operation. The host supplies callback addresses and performs
the requested engine calls. Request 16 asks for one account classification.
The wire decoder requests scratch before publishing a verdict.
`apple_rejection` resolves numeric labels and uses the plan provider's
K formatter. The Rust renderer runs only to harvest reference strings.
The K catalogue supplies constant link export names at adapter build time.

The scene owns the revision's vectors. The shim lends exposed addresses
and counts in that scene's catalogue order. K selects a pair or clears
both output words for an unknown or reserved ordinal. A valid empty
vector retains its address. Header and release requests use the same
physical owner. This costs a projection of the entire descriptor list
for each row lookup. The native check compares both providers in the
same image with the original public Rust accessors.

## Running the joined checks

Use the pinned Laser environment and Python 3.9 or later. The fleet build
requires the compiler, Lean checker and native C toolchain. With no
CARGO_TARGET_DIR it prints the temporary build directory it creates.
LASER_CACHE_DIR defaults to a cache there. For the full suite also set
CARGO_TARGET_DIR, LASER_CACHE_DIR and RUST_TREE and provide the pinned
Rust toolchain, offline Cargo cache and Node. Keep all outputs outside
the reference checkout.

* `./check.sh build` compiles all nine groups in dependency order. It
  force-loads 20 native archives and builds the joined K for native64
  and wasm32 with release optimization and Lean. Look under
  `$CARGO_TARGET_DIR/apple-joined/fleet` for `libjoined.a` and
  `joined.wasm`. The command runs no tests or Rust builds. Source or
  link errors and either failed target return nonzero. The build removes
  previous binary outputs and its receipt before checking the groups.
  It checks the paths of all 20 fresh archives against the
  [group inventory](oracle/group_stage.py). Missing, duplicate or
  substituted archives stop the join before the native link. Run
  `python3 -B oracle/group_stage.py` separately to check those refusals
  against the saved group manifests. See the
  [clean build results](build-evidence.json). Six copied dependencies
  from 31a620780c and aa4e82d684 differ from the current upstream tree. The runner
  [checks their release hashes](oracle/provider-pins.json) and stages
  matching snapshots for the affected groups in scratch.
* `./check.sh differential` regenerates and compares the Rust answers,
  runs three-arm replay, exercises the persistent native owner, runs
  all 372 lead Wasm tests in Node, seeds source faults, compares a
  million wire inputs and challenges the adapter one call at a time.
  The driver separately omits the call, alters its result after a real
  completion and discards that alteration by forwarding the original
  stock-matching answer. Check the vectors, exit or observed host
  operations. A completion trace alone cannot pass the comparison.
* `./check.sh` also builds the combined K on both targets. A stock
  failure match requires a nonempty Lean-checked output from each.
  The suite checks the owner bindings and executes the native link
  smoke test. All 33 shared records cross a module boundary
  in both directions. The relay checks edits and caller-owned arenas.
  A native driver checks read-only slices, edited slices and a guard row.
  The command also runs the full stock and adapted default Cargo suites
  for exact-apple-session and exact-apple-origin with the available adapters in
  one image. It continues through landed group checks if a suite fails.
  [Combined evidence](combined-evidence.json) records each exit, the
  native link, import test and coverage totals. The lead run writes
  [evidence.json](evidence.json) and preserves the Cargo exit codes.
  The outer command reports comparison status separately. Matching stock
  failures require the same failed test names, target counts, messages
  and compiler diagnostics in the two trees. A matching failure still
  blocks rung 3. Missing evidence or any additional failure fails the
  comparison. At the
  pin, two Swift source-contract tests fail in both trees. The full log
  files are stock.log and adapted.log under CARGO_TARGET_DIR/apple-check.
* The same command runs the native gesture profile with all nine groups
  staged together. The full session and images test build fails in the
  original image tests on six type mismatches and one borrow conflict.
  The session library tests, native event tests and image ABI target
  run independently. The visitor check skips each of its two K calls
  in turn and requires the live session case to fail. The catalogue
  check compares both scene schemas with their Rust providers. Logs
  for these commands are in CARGO_TARGET_DIR/apple-joined/native.
* `./check.sh mutate` samples at most 40 faults per implementation
  with seed 1 and two jobs. Add a file stem to select just one. A
  portable fault first runs the matching Wasm replay. Only survivors
  need the native replay. The persistent cursor uses its native owner.
  Reuse requires the same compiler, file and dependency hashes, test
  scripts, vectors and raw result in the local scratch directory.
  The ordinary check lists verified local digests in its evidence.
  The sample and its resolutions are in [mutations.tsv](oracle/mutations.tsv)
  and [mutation-survivors.tsv](mutation-survivors.tsv).
* `./check.sh bench` prints nine alternating pairs for one million calls
  to the walk selection. See [research.md](research.md) for raw results,
  accuracy limits, ownership and compiler issues.

The root harness comprises 2,615 Python lines, 331 Rust vector lines,
58 Rust catalogue comparison lines, 67 Rust storage comparison lines,
58 Rust generator lines, seven shared vector helper lines, 47 benchmark
lines, 271 Rust adapter and projection lines, 142 private K test lines,
631 shared K test lines and 46 K storage comparison lines,
88 gesture client lines, 76 Node lines and 19 shell lines. The session provider clients add 17 Rust and 32 K test lines.
The window suite has 325 Python, 71 Rust driver, 61 Rust adapter and 26 K
test lines. Other groups list their own scaffolding counts. Generated bindings and scratch code earn no credit.

## Additional groups

Each link leads to the group's commands, ownership limits and evidence.
Run ./check.sh inside a group to compare with the pinned Rust expressions
and pass the changed file stem to its mutation command where supported. The three native and
interpreter arms and the separate Wasm run use the same fixed inputs.

| Group | K operations | Fixed comparisons | Seeded faults | Bypasses |
| --- | --- | ---: | ---: | ---: |
| [Snapshot](snapshot/README.md) | Forest, publication, cache state, geometry, accessible nodes, catalogue and tiers | 285 | 26 | 17 |
| [Text](text/README.md) | Offers, spans, cache guards, limits, viewport | 509 | 8 | 8 |
| [Calls](calls/README.md) | Stream admission, provider routing, worker decisions | 155 | 7 | 7 |
| [Contracts](contracts/README.md) | Ordered Swift filename exclusions | 126 | 3 | 1 |
| [Canvas](canvas/README.md) | Command validity, backing policy, segment boundaries, surface requests and preflight | 557 | 8 | 6 |
| [Window](window/README.md) | Share word stream, UTF-8 admission, resize outcomes | 217 | 8 | 6 |
| [Session](session/README.md) | URLs, keys, dispatch, verdicts and allocator requests | 621 | 15 | 14 |

Snapshot runs 253 vectors plus private cases. Its result controls check
changed and restored answers for 17 entries. The text total includes
359 scalar, 65 portable, one bucket, 26 wire and 58 ASCII cases. Canvas
adds 217 extended cases to 340 scalar cases. The last two columns count
the primary seeded faults and bypasses. See the group reports for
separate owner and substitution controls.

The Window row above counts the original wire suite. Its separate
controller client adds 65 tests per backend, 128 Rust traces and four
negative controls. The [session provider clients](session/README.md)
add seven tests on each backend. [Shared check history](shared/checks.tsv)
records the no-reference build after each change.

Run python3 -B oracle/features.py calls or python3 -B oracle/features.py
canvas here for the opt-in Cargo comparisons. The platform configuration
and release archives are independent of the default Cargo run. The [gestures group](gestures/README.md)
compares 191 adapted observations. The joined replay exercises 221 group
tests and three lead boundary cases on four backends. An additional Wasm
client checks allocation failure and retry, failed cue storage and failed
commit-row pushes. The text sample validator reads the original lead
driver in scratch. The current Canvas sample and both regular replays
use the v2 driver.
[Driver selection](oracle/sample_driver.py) verifies both hashes.
The combined check copies all independently maintained sources to
scratch before running them and preserves each writer's ledger.
