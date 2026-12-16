# exact-android in Laser K

This is the experimental Android hybrid port. [PLAN.md](PLAN.md) defines
the lifetime of each store and the handoffs between writers.
[GROUPS.tsv](GROUPS.tsv) partitions the reference. Each group owns
its coverage ledger, including [fields](lead/coverage.csv) and
[navigation](navigation/coverage.csv). The parent verifies that
their union has one row per Rust path.

## Verified scope

The 14 group ledgers cover all 74 Rust paths and 39,733 lines.
At rung 2, 45 files account for 18,167 lines. They include 18 complete
sources, 12 partial sources and 15 replayed test files. Two platform
bridges and 27 test files remain at rung 0. See the [combined check
history](research.md) for the revisions and checks behind these claims.

The complete sources cover fields, clipboard, navigation entries,
measurement, JNI measurement, Tier-2 text, gestures, layout motion,
symbols, video, vectors, native views, dialogs, dynamic colours,
material fallback, deadlines, transforms and flight.
The session, engine, snapshot and platform owners still supply parts
of the other paths.
There is no Cargo dependent to exercise this package at rung 3.

The [shared storage inventory](SEAMS.tsv) lists the original rows
waiting on each local type. The [stable exports](EXPORTS.md) and
[provider requests](NEEDS.md) separate K storage owned here from
state that other crates supply. The node bank replaces Rust live sets
and the union index for video, vectors and transforms. The dialog
controller also uses the node bank, frame store, ordered stack, row
directory and invoker queue. Motion also uses the
node bank, frame controller, registration controller, commit store
and haptic queue. Text uses paragraph callbacks, the face cursor
and shaper operations. Native views use the node set and path
directory. Colours use the traversal stack, row directory and
reverse subscription index. Delta stores sent generations, ordered
roots, child sequences, quiet bounds and identifier bytes. Effects
uses K clocks and deadlines, ticket directories, continuation slots
and HTTP queues. Flight publishes popped visits to a session bank.
Delta borrows the ordered prefix for navigation. In total 34 of the
41 shared interfaces have an integrated consumer. The [shared
index](shared/README.md) lists the imports. The effects release
handles ID rollover, including zero and replacement of a live ID.
The contiguous local and HTTP queues still limit aggregate size.
The [segmented operations](EXPORTS.md#segmented-effects-queues)
are ready for the effects adapter.

## Public interface

The table is the target interface across all build selections. Only the
coverage rows establish implemented behavior. Module names refer to src/
with the slash in jni submodules written as an underscore. Root reexports
and JNI glob reexports alias the defining row. Session methods belong to
the group implementing them. Field names map directly to the shared
declarations, with text, arrays and options represented by spans, counts
and explicit presence. AndroidApp.app is an app ID. The FlightState and
DialogPressAction tags follow AhFlightKind and AhPressKind. Variants
follow Rust declaration order. The four editor buffer lengths index
field-owned UTF-8 bytes. JNI names retain the platform ABI in the shim.
The mapped K functions decide how to service the calls.

| Rust module | Public item | K target | State owner |
|---|---|---|---|
| fields | `CAP_MASK` | `AH_CAP_MASK` | Immutable |
| fields | `KEYBOARD_SHIFT` | `AH_KEYBOARD_SHIFT` | Immutable |
| fields | `KEYBOARD_MASK` | `AH_KEYBOARD_MASK` | Immutable |
| fields | `RETURNKEY_SHIFT` | `AH_RETURNKEY_SHIFT` | Immutable |
| fields | `RETURNKEY_MASK` | `AH_RETURNKEY_MASK` | Immutable |
| fields | `CONTENT_SHIFT` | `AH_CONTENT_SHIFT` | Immutable |
| fields | `CONTENT_MASK` | `AH_CONTENT_MASK` | Immutable |
| fields | `CORRECTION_OFF_BIT` | `AH_CORRECTION_OFF_BIT` | Immutable |
| fields | `SPELLING_OFF_BIT` | `AH_SPELLING_OFF_BIT` | Immutable |
| fields | `SECURE_BIT` | `AH_SECURE_BIT` | Immutable |
| fields | `PLACEHOLDER_COLOURED_BIT` | `AH_PLACEHOLDER_COLOURED_BIT` | Immutable |
| fields | `DecodedFieldHints` | `AhDecodedFieldHints` | Caller-owned value |
| fields | `pack_traits` | `ah_fields_pack_traits` | Scalar result |
| fields | `unpack_traits` | `ah_fields_unpack_traits` | Caller-owned words |
| fields | `encode_field_hints` | `ah_fields_encode_field_hints` | Snapshot loan and delta bytes |
| fields | `decode_utf16_strict` | `ah_fields_decode_utf16_strict` | Caller-owned UTF-8 destination |
| fields | `FieldReconcileState` | `AhFieldReconcileState` | Field text and held revision |
| fields | `FieldReconcileState::on_user_type` | `ah_fields_reconcile (1)` | Field text and held revision |
| fields | `FieldReconcileState::on_engine_text` | `ah_fields_reconcile (2)` | Field text and held revision |
| fields | `FieldReconcileState::on_post_complete` | `ah_fields_reconcile (3)` | Field text and held revision |
| fields | `FieldReconcileState::on_composition_ended` | `ah_fields_reconcile (4)` | Field text and held revision |
| clipboard | `Writes::observe` | `ah_clipboard_observe` | Session clock, transport and tickets |
| clipboard | `Writes::push` | `ah_clipboard_push` | Session clock, transport and tickets |
| clipboard | `Writes::next` | `ah_clipboard_next` | Session clock, transport and tickets |
| clipboard | `Writes::active_ticket` | `ah_clipboard_active_ticket` | Session clock, transport and tickets |
| clipboard | `Writes::finish` | `ah_clipboard_finish` | Session clock, transport and tickets |
| local_calls | `Session::take_local_calls` | `ah_local_calls_take_local_calls` | Session clock, transport and tickets |
| local_calls | `Session::publish_local_sample` | `ah_local_calls_publish_local_sample` | Session clock, transport and tickets |
| local_calls | `Session::complete_local_call` | `ah_local_calls_complete_local_call` | Session clock, transport and tickets |
| http | `PendingHttp` | `AhPendingHttp` | Session clock, transport and tickets |
| http | `encode_http_requests` | `ah_http_encode_http_requests` | Session clock, transport and tickets |
| http | `decode_http_headers` | `ah_http_decode_http_headers` | Session clock, transport and tickets |
| http | `encode_http_headers` | `ah_http_encode_http_headers` | Session clock, transport and tickets |
| http | `failure_kind_from_wire` | `ah_http_failure_kind_from_wire` | Session clock, transport and tickets |
| http | `preload_stands_in` | `ah_http_preload_stands_in` | Session clock, transport and tickets |
| http | `launch_urls` | `ah_http_launch_urls` | Session clock, transport and tickets |
| http | `launch_requests` | `ah_http_launch_requests` | Session clock, transport and tickets |
| deadlines | `ScheduledDeadline` | `AhScheduledDeadline` | Session clock, transport and tickets |
| deadlines | `WakeOutcome` | `AhWakeOutcome` | Session clock, transport and tickets |
| deadlines | `Session::install_live_clock` | `ah_deadlines_install_live_clock` | Session clock, transport and tickets |
| deadlines | `Session::set_clock_paused` | `ah_deadlines_set_clock_paused` | Session clock, transport and tickets |
| deadlines | `Session::next_deadline` | `ah_deadlines_next_deadline` | Session clock, transport and tickets |
| deadlines | `Session::wake_deadline` | `ah_deadlines_wake_deadline` | Session clock, transport and tickets |
| deadlines | `Session::set_test_clock_ms` | `ah_deadlines_set_test_clock_ms` | Session clock, transport and tickets |
| deadlines | `Session::set_clock_paused_for_test` | `ah_deadlines_set_clock_paused_for_test` | Session clock, transport and tickets |
| measure | `AndroidMeasure` | `ah_measure_start`, `ah_measure_continue` | Session cache, shaper and VM guard |
| measure | `AndroidMeasure::measure` | `ah_measure_continue` platform request | Session cache, shaper and VM guard |
| measure | `AndroidMeasure::measure_styled` | `ah_measure_measure_paragraph` style words | Session cache, shaper and VM guard |
| measure | `AndroidMeasure::measure_paragraph` | `ah_measure_measure_paragraph` | Session cache, shaper and VM guard |
| measure | `FixedMeasure` | `ah_measure_fixed` | Session cache, shaper and VM guard |
| measure | `FixedMeasure::measure` | `ah_measure_fixed` | Session cache, shaper and VM guard |
| tier2_text | `GLYPH_TAIL_MAGIC` | `AH_GLYPH_TAIL_MAGIC` | Immutable |
| tier2_text | `install_with_bridge` | `ah_tier_attach`, `ah_tier_register` | Session cache, shaper and VM guard |
| tier2_text | `install_jni` | `ah_tier_jni` | Session cache, shaper and VM guard |
| tier2_text | `invalidate_env` | `ah_tier2_text_invalidate_env` | Session cache, shaper and VM guard |
| tier2_text | `Session::boot_tier2_with_bridge` | `ah_tier_boot` | Session cache, shaper and VM guard |
| tier2_text | `Session::boot_tier2_with_bridge_and_kept` | `ah_tier_boot`, `ah_tier_attach` | Session cache, shaper and VM guard |
| tier2_text | `Session::invalidate_tier2_env` | `ah_tier_request`, `ah_tier_reply`, `ah_tier2_text_invalidate_env` | Session cache, shaper and VM guard |
| gestures | `SCROLL_ALLOW_SIMULTANEOUS` | `AH_SCROLL_ALLOW_SIMULTANEOUS` | Immutable |
| gestures | `SCROLL_REQUIRE_FAILURE` | `AH_SCROLL_REQUIRE_FAILURE` | Immutable |
| gestures | `SCROLL_BLOCK_INTERCEPT` | `AH_SCROLL_BLOCK_INTERCEPT` | Immutable |
| gestures | `STATE_POSSIBLE` | `AH_STATE_POSSIBLE` | Immutable |
| gestures | `STATE_BEGAN` | `AH_STATE_BEGAN` | Immutable |
| gestures | `STATE_CHANGED` | `AH_STATE_CHANGED` | Immutable |
| gestures | `STATE_ENDED` | `AH_STATE_ENDED` | Immutable |
| gestures | `STATE_CANCELLED` | `AH_STATE_CANCELLED` | Immutable |
| gestures | `HybridGestureSession` | `AhHybridGestureSession` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::new` | `ah_gestures_new` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::register_dsl` | `ah_gestures_register_dsl` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::register_height_handle` | `ah_gestures_register_height_handle` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::set_scale` | `ah_gestures_set_scale` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::scroll_arbitration` | `ah_gestures_scroll_arbitration` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::step_pointer` | `ah_gestures_step_pointer` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::advance` | `ah_gestures_advance` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::next_deadline` | `ah_gestures_next_deadline` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::detach_node` | `ah_gestures_detach_node` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::sample_transform` | `ah_gestures_sample_transform` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::handoff_bounds` | `ah_gestures_handoff_bounds` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::observe_style` | `ah_gestures_observe_style` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::take_commits` | `ah_gestures_take_commits` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::take_haptics` | `ah_gestures_take_haptics` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::sync_reorder_bytes` | `ah_gestures_sync_reorder_bytes` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_step_pointer` | `ah_gestures_reorder_step_pointer` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_step_scroll` | `ah_gestures_reorder_step_scroll` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_reject_hold` | `ah_gestures_reorder_reject_hold` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_cancel` | `ah_gestures_reorder_cancel` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_autoscroll` | `ah_gestures_reorder_autoscroll` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_lifted` | `ah_gestures_reorder_lifted` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_sibling_offsets` | `ah_gestures_reorder_sibling_offsets` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_available_actions` | `ah_gestures_reorder_available_actions` | Gesture handle and motion runtime |
| gestures | `HybridGestureSession::reorder_step_action` | `ah_gestures_reorder_step_action` | Gesture handle and motion runtime |
| dynamic_colours | `DYNAMIC_ROLE_COUNT` | `AH_DYNAMIC_ROLE_COUNT` | Immutable |
| dynamic_colours | `DYNAMIC_PALETTE_WORDS` | `AH_DYNAMIC_PALETTE_WORDS` | Immutable |
| dynamic_colours | `MaterialRole` | `AhMaterialRole` | Palette and scope cache |
| dynamic_colours | `Session::set_dynamic_palette` | `ah_dynamic_colours_set_dynamic_palette` | Palette and scope cache |
| dynamic_colours | `DynamicPalette` | `AhDynamicPalette` | Palette and scope cache |
| dynamic_colours | `DynamicPalette::from_words` | `ah_dynamic_colours_from_words` | Palette and scope cache |
| dynamic_colours | `DynamicPalette::role` | `ah_dynamic_colours_role` | Palette and scope cache |
| video | `VIDEO_TAIL_MAGIC` | `AH_VIDEO_TAIL_MAGIC` | Immutable |
| video | `VideoTailRow` | `AhVideoTailRow` | Encoder live IDs and frame bytes |
| video | `VideoTail` | `AhTail + AhVideoTailRow` | Encoder live IDs and frame bytes |
| video | `decode_video_tail` | `ah_video_decode_video_tail` | Encoder live IDs and frame bytes |
| vectors | `VECTOR_TAIL_MAGIC` | `AH_VECTOR_TAIL_MAGIC` | Immutable |
| vectors | `VectorPartOverride` | `AhVectorPartOverride` | Encoder live IDs and frame bytes |
| vectors | `VectorTailRow` | `AhVectorTailRow` | Encoder live IDs and frame bytes |
| vectors | `VectorTail` | `AhTail + AhVectorTailRow` | Encoder live IDs and frame bytes |
| vectors | `decode_vector_tail` | `ah_vectors_decode_vector_tail` | Encoder live IDs and frame bytes |
| symbols | `VECTOR_PREFIX` | `AH_VECTOR_PREFIX` | Immutable |
| symbols | `encode_symbol` | `ah_symbols_encode_symbol` | Encoder live IDs and frame bytes |
| transforms | `TRANSFORM_TAIL_MAGIC` | `AH_TRANSFORM_TAIL_MAGIC` | Immutable |
| transforms | `TransformTail` | `AhTail + AhTransformRow` | Encoder live IDs and frame bytes |
| transforms | `decode_transform_tail` | `ah_transforms_decode_transform_tail` | Encoder live IDs and frame bytes |
| transforms | `Session::press_or_external_href` | `ah_transforms_press_or_external_href` | Fresh six-word request bank per press. Check session, revision, generation, node and operation on reply. Transfer an accepted URL once. |
| native_views | `NATIVE_VIEW_TAIL_MAGIC` | `AH_NATIVE_VIEW_TAIL_MAGIC` | Immutable |
| native_views | `NativeViewTailRow` | `AhNativeViewTailRow` | Native view paths and flags |
| native_views | `NativeViewTail` | `AhTail + AhNativeViewTailRow` | Native view paths and flags |
| native_views | `Java_exact_android_ExactNativeViewHost_nativeCapability` | `ah_jni_ExactNativeViewHost_nativeCapability` | Native view paths and flags |
| native_views | `decode_native_views_tail` | `ah_native_views_decode_native_views_tail` | Native view paths and flags |
| entries_delta | `ENTRIES_TAIL_MAGIC` | `AH_ENTRIES_TAIL_MAGIC` | Immutable |
| entries_delta | `EntryDeltaRow` | `AhEntryDeltaRow` | Captured navigation and column rows |
| entries_delta | `EntryDeltaRow::is_placeholder` | `ah_entries_delta_is_placeholder` | Captured navigation and column rows |
| entries_delta | `extract_entries_with` | `ah_entries_delta_extract_entries_with` | Captured navigation and column rows |
| entries_delta | `mark_back_incoming` | `ah_entries_delta_mark_back_incoming` | Captured navigation and column rows |
| entries_delta | `encode_entries_tail` | `ah_entries_delta_encode_entries_tail` | Captured navigation and column rows |
| entries_delta | `decode_entries_tail` | `ah_entries_delta_decode_entries_tail` | Captured navigation and column rows |
| entries_delta | `predictive_back_enabled` | `ah_entries_delta_predictive_back_enabled` | Captured navigation and column rows |
| entries_delta | `columns_disjoint_for_occlusion` | `ah_entries_delta_columns_disjoint_for_occlusion` | Captured navigation and column rows |
| dialogs | `DIALOG_TAIL_MAGIC` | `AH_DIALOG_TAIL_MAGIC` | Immutable |
| dialogs | `DialogHostState` | `AhDialogHostState` | Session dialog stack and commands |
| dialogs | `DialogTailAction` | `AhDialogTailAction` | Session dialog stack and commands |
| dialogs | `DialogTailRow` | `AhDialogTailRow` | Session dialog stack and commands |
| dialogs | `DialogTail` | `AhDialogTail` | Session dialog stack and commands |
| dialogs | `DialogHostState::is_open` | `ah_dialogs_is_open` | Session dialog stack and commands |
| dialogs | `DialogHostState::open_ids` | `ah_dialogs_open_ids` | Session dialog stack and commands |
| dialogs | `DialogHostState::clear_cache` | `ah_dialogs_clear_cache` | Session dialog stack and commands |
| dialogs | `DialogHostState::is_commanded_dialog` | `ah_dialogs_is_commanded_dialog` | Session dialog stack and commands |
| dialogs | `DialogHostState::reconcile` | `ah_dialogs_reconcile` | Session dialog stack and commands |
| dialogs | `DialogHostState::open_dialog` | `ah_dialogs_open_dialog` | Session dialog stack and commands |
| dialogs | `DialogHostState::close_dialog` | `ah_dialogs_close_dialog` | Session dialog stack and commands |
| dialogs | `DialogPressAction` | `AhDialogPressAction` | Session dialog stack and commands |
| dialogs | `classify_press` | `ah_dialogs_classify_press` | Session dialog stack and commands |
| dialogs | `decode_dialog_tail` | `ah_dialogs_decode_dialog_tail` | Session dialog stack and commands |
| dialogs | `decode_dialog_tail_prefix` | `ah_dialogs_decode_dialog_tail_prefix` | Session dialog stack and commands |
| dialogs | `Session::close_dialog_and_notify` | `ah_dialogs_close_dialog_and_notify` | Session dialog stack and commands |
| dialogs | `Session::request_close_dialog` | `ah_dialogs_request_close_dialog` | Session dialog stack and commands |
| dialogs | `Session::activate_dialog_action` | `ah_dialogs_activate_dialog_action` | Session dialog stack and commands |
| dialogs | `Session::dismiss_dialog` | `ah_dialogs_dismiss_dialog` | Session dialog stack and commands |
| delta | `wire_role` | `ah_delta_wire_role` | Snapshot encoder and dirty rows |
| flight | `FlightState` | `AhFlightState` | Single publication loan |
| flight | `FlightState::is_in_flight` | `ah_flight_is_in_flight` | Single publication loan |
| flight | `FlightState::seq` | `ah_flight_seq` | Single publication loan |
| flight | `Session::flight_state` | `AhFlightState` | Single publication loan |
| flight | `Session::in_flight_seq` | `ah_flight_step` operation 10 | Single publication loan |
| flight | `Session::has_pending_revision` | `ah_flight_has_pending_revision` | Single publication loan |
| flight | `Session::acknowledge_delta` | `ah_flight_acknowledge_delta` | Single publication loan |
| flight | `Session::refuse_delta` | `ah_flight_refuse_delta` | Single publication loan |
| flight | `Session::acknowledge_in_flight` | `ah_flight_drive` operation 5 | Single publication loan |
| flight | `Session::take_delta` | `ah_flight_take_delta` | Single publication loan |
| flight | `Session::take_and_acknowledge_delta` | `ah_flight_drive` operation 8 and `ah_flight_copy` on request 43 | Single publication loan |
| flight | `Session::set_seed_eager_ack_for_test` | `ah_flight_drive` operation 6 | Single publication loan |
| flight | `Session::set_seed_skip_encoder_reset_on_refuse_for_test` | `ah_flight_drive` operation 7 | Single publication loan |
| core_engine | `check_colour_boot_admission` | `ah_core_engine_check_colour_boot_admission` | Session engine, loader and shown identity |
| lib | `deadlines` | `ah_deadlines_*` | Session engine, loader and shown identity |
| lib | `dialogs` | `ah_dialogs_*` | Session engine, loader and shown identity |
| lib | `dynamic_colours` | `ah_dynamic_colours_*` | Session engine, loader and shown identity |
| lib | `entries_delta` | `ah_entries_delta_*` | Session engine, loader and shown identity |
| lib | `fields` | `ah_fields_*` | Session engine, loader and shown identity |
| lib | `flight` | `ah_flight_*` | Session engine, loader and shown identity |
| lib | `gestures` | `ah_gestures_*` | Session engine, loader and shown identity |
| lib | `http` | `ah_http_*` | Session engine, loader and shown identity |
| lib | `native_views` | `ah_native_views_*` | Session engine, loader and shown identity |
| lib | `symbols` | `ah_symbols_*` | Session engine, loader and shown identity |
| lib | `tier2_text` | `ah_tier2_text_*` | Session engine, loader and shown identity |
| lib | `transforms` | `ah_transforms_*` | Session engine, loader and shown identity |
| lib | `vectors` | `ah_vectors_*` | Session engine, loader and shown identity |
| lib | `video` | `ah_video_*` | Session engine, loader and shown identity |
| lib | `window` | `ah_window_*` | Session engine, loader and shown identity |
| lib | `BODY_CEILING` | `AH_BODY_CEILING` | Immutable |
| lib | `NODE_WIRE_FLAGS_MASK` | `AH_NODE_WIRE_FLAGS_MASK` | Immutable |
| lib | `FLAG_AX_SELECTED` | `AH_FLAG_AX_SELECTED` | Immutable |
| lib | `FLAG_AX_CHECKED` | `AH_FLAG_AX_CHECKED` | Immutable |
| lib | `FLAG_AX_PRESSED` | `AH_FLAG_AX_PRESSED` | Immutable |
| lib | `FLAG_AX_EXPANDED` | `AH_FLAG_AX_EXPANDED` | Immutable |
| lib | `FLAG_AX_HIDDEN` | `AH_FLAG_AX_HIDDEN` | Immutable |
| lib | `FLAG_COVERED` | `AH_FLAG_COVERED` | Immutable |
| lib | `FLAG_DIALOG_ROOT` | `AH_FLAG_DIALOG_ROOT` | Immutable |
| lib | `FLAG_AX_LIVE_POLITE` | `AH_FLAG_AX_LIVE_POLITE` | Immutable |
| lib | `FLAG_AX_LIVE_ASSERTIVE` | `AH_FLAG_AX_LIVE_ASSERTIVE` | Immutable |
| lib | `FLAG_AX_LIVE_OFF` | `AH_FLAG_AX_LIVE_OFF` | Immutable |
| lib | `FLAG_AX_INVALID` | `AH_FLAG_AX_INVALID` | Immutable |
| lib | `FLAG_AX_VALUED` | `AH_FLAG_AX_VALUED` | Immutable |
| lib | `FLAG_AX_COLLAPSED` | `AH_FLAG_AX_COLLAPSED` | Immutable |
| lib | `AX_VALUE_TAIL_MAGIC` | `AH_AX_VALUE_TAIL_MAGIC` | Immutable |
| lib | `AX_VALUE_MAX` | `AH_AX_VALUE_MAX` | Immutable |
| lib | `Session` | `AhSession` | Session engine, loader and shown identity |
| lib | `Session::boot` | `ah_lib_boot` | Session engine, loader and shown identity |
| lib | `Session::boot_with_kept` | `ah_lib_boot_with_kept` | Session engine, loader and shown identity |
| lib | `Session::boot_with_kept_and_ibc` | `ah_lib_boot_with_kept_and_ibc` | Session engine, loader and shown identity |
| lib | `Session::last_error` | `ah_lib_last_error` | Session engine, loader and shown identity |
| lib | `Session::snapshot` | `ah_lib_snapshot` | Session engine, loader and shown identity |
| lib | `Session::roots` | `ah_lib_roots` | Session engine, loader and shown identity |
| lib | `Session::set_dark` | `ah_lib_set_dark` | Session engine, loader and shown identity |
| lib | `Session::take_http_requests` | `ah_lib_take_http_requests` | Session engine, loader and shown identity |
| lib | `Session::take_aborted_http` | `ah_lib_take_aborted_http` | Session engine, loader and shown identity |
| lib | `Session::take_kept` | `ah_lib_take_kept` | Session engine, loader and shown identity |
| lib | `Session::complete_http` | `ah_lib_complete_http` | Session engine, loader and shown identity |
| lib | `Session::fail_http` | `ah_lib_fail_http` | Session engine, loader and shown identity |
| lib | `Session::fail_http_with` | `ah_lib_fail_http_with` | Session engine, loader and shown identity |
| lib | `Session::press` | `ah_lib_press` | Session engine, loader and shown identity |
| lib | `Session::text` | `ah_lib_text` | Session engine, loader and shown identity |
| lib | `Session::text_with_capture` | `ah_lib_text_with_capture` | Session engine, loader and shown identity |
| lib | `Session::submit` | `ah_lib_submit` | Session engine, loader and shown identity |
| lib | `Session::field_edit_queued` | `ah_lib_field_edit_queued` | Session engine, loader and shown identity |
| lib | `Session::native_event` | `ah_lib_native_event` | Session engine, loader and shown identity |
| lib | `Session::scroll` | `ah_lib_scroll` | Session engine, loader and shown identity |
| lib | `Session::back` | `ah_lib_back` | Session engine, loader and shown identity |
| lib | `Session::back_top_visit` | `ah_lib_back_top_visit` | Session engine, loader and shown identity |
| lib | `Session::back_if_visit` | `ah_lib_back_if_visit` | Session engine, loader and shown identity |
| lib | `Session::resize` | `ah_lib_resize` | Session engine, loader and shown identity |
| lib | `Session::viewport_cover` | `ah_lib_viewport_cover` | Session engine, loader and shown identity |
| lib | `Session::quiet_interval` | `ah_lib_quiet_interval` | Session engine, loader and shown identity |
| lib | `Session::set_surface_record` | `ah_lib_set_surface_record` | Session engine, loader and shown identity |
| lib | `Session::take_surface_message` | `ah_lib_take_surface_message` | Session engine, loader and shown identity |
| window | `AndroidApp` | `AhAndroidApp` | App directory and window auth fence |
| window | `AndroidApp::from_bytes` | `ah_window_from_bytes` | App directory and window auth fence |
| window | `AndroidApp::auth_epoch` | `ah_window_auth_epoch` | App directory and window auth fence |
| window | `AndroidApp::find_window_by_target` | `ah_window_find_window_by_target` | App directory and window auth fence |
| window | `Session::new_in_app` | `ah_window_new_in_app` | App directory and window auth fence |
| window | `Session::new_in_app_with_kept` | `ah_window_new_in_app_with_kept` | App directory and window auth fence |
| window | `Session::new_in_app_with_kept_and_ibc` | `ah_window_new_in_app_with_kept_and_ibc` | App directory and window auth fence |
| window | `Session::new_in_app_tier2_with_bridge` | `ah_window_new_in_app_tier2_with_bridge` | App directory and window auth fence |
| window | `Session::open_url` | `ah_window_open_url` | App directory and window auth fence |
| window | `Session::open_url_at` | `ah_window_open_url_at` | App directory and window auth fence |
| window | `Session::export_nav_snapshot` | `ah_window_export_nav_snapshot` | App directory and window auth fence |
| window | `Session::restore_nav_snapshot` | `ah_window_restore_nav_snapshot` | App directory and window auth fence |
| window | `Session::sync_auth_fence` | `ah_window_sync_auth_fence` | App directory and window auth fence |
| window | `Session::sync_auth_fence_at` | `ah_window_sync_auth_fence_at` | App directory and window auth fence |
| window | `Session::take_window_intents` | `ah_window_take_window_intents` | App directory and window auth fence |
| window | `Session::set_fold_geometry` | `ah_window_set_fold_geometry` | App directory and window auth fence |
| window | `Session::set_viewport_fold` | `ah_window_set_viewport_fold` | App directory and window auth fence |
| jni | `JniMeasure::measure` | `ah_jni_measure` | Session requests and VM handles |
| jni | `JniMeasure::measure_paragraph` | `ah_jni_measure_paragraph` | Session requests and VM handles |
| jni | `Java_exact_android_Native_launchUrls` | `ah_jni_Native_launchUrls` | Session requests and VM handles |
| jni | `Java_exact_android_Native_launchRequests` | `ah_jni_Native_launchRequests` | Session requests and VM handles |
| jni | `Java_exact_android_Native_create` | `ah_jni_Native_create` | Session requests and VM handles |
| jni | `Java_exact_android_Native_takeKept` | `ah_jni_Native_takeKept` | Session requests and VM handles |
| jni | `Java_exact_android_Native_createWithKept` | `ah_jni_Native_createWithKept` | Session requests and VM handles |
| jni | `Java_exact_android_IbexNative_createWithKeptAndIbc` | `ah_jni_IbexNative_createWithKeptAndIbc` | Session requests and VM handles |
| jni | `Java_exact_android_Native_viewportCover` | `ah_jni_Native_viewportCover` | Session requests and VM handles |
| jni | `Java_exact_android_Native_takeDelta` | `ah_jni_Native_takeDelta` | Session requests and VM handles |
| jni | `Java_exact_android_Native_inFlightSeq` | `ah_jni_Native_inFlightSeq` | Session requests and VM handles |
| jni | `Java_exact_android_Native_hasPendingRevision` | `ah_jni_Native_hasPendingRevision` | Session requests and VM handles |
| jni | `Java_exact_android_Native_acknowledgeDelta` | `ah_jni_Native_acknowledgeDelta` | Session requests and VM handles |
| jni | `Java_exact_android_Native_refuseDelta` | `ah_jni_Native_refuseDelta` | Session requests and VM handles |
| jni | `Java_exact_android_Native_takeHttpRequests` | `ah_jni_Native_takeHttpRequests` | Session requests and VM handles |
| jni | `Java_exact_android_Native_takeAbortedHttp` | `ah_jni_Native_takeAbortedHttp` | Session requests and VM handles |
| jni | `Java_exact_android_Native_completeHttp` | `ah_jni_Native_completeHttp` | Session requests and VM handles |
| jni | `Java_exact_android_Native_failHttp` | `ah_jni_Native_failHttp` | Session requests and VM handles |
| jni | `Java_exact_android_Native_press` | `ah_jni_Native_press` | Session requests and VM handles |
| jni | `Java_exact_android_HrefNative_pressOrExternalHref` | `ah_jni_HrefNative_pressOrExternalHref` | Session requests and VM handles |
| jni | `Java_exact_android_Native_text` | `ah_jni_Native_text` | Session requests and VM handles |
| jni | `Java_exact_android_Native_submit` | `ah_jni_Native_submit` | Session requests and VM handles |
| jni | `Java_exact_android_Native_fieldEditQueued` | `ah_jni_Native_fieldEditQueued` | Session requests and VM handles |
| jni | `Java_exact_android_NativeMeasurement_report` | `ah_jni_NativeMeasurement_report` | Session requests and VM handles |
| jni | `Java_exact_android_Native_nativeEvent` | `ah_jni_Native_nativeEvent` | Session requests and VM handles |
| jni | `Java_exact_android_Native_scroll` | `ah_jni_Native_scroll` | Session requests and VM handles |
| jni | `Java_exact_android_Native_quietInterval` | `ah_jni_Native_quietInterval` | Session requests and VM handles |
| jni | `Java_exact_android_Native_back` | `ah_jni_Native_back` | Session requests and VM handles |
| jni | `Java_exact_android_Native_resizeWindow` | `ah_jni_Native_resizeWindow` | Session requests and VM handles |
| jni | `Java_exact_android_Native_setDark` | `ah_jni_Native_setDark` | Session requests and VM handles |
| jni | `Java_exact_android_Native_lastError` | `ah_jni_Native_lastError` | Session requests and VM handles |
| jni | `Java_exact_android_Native_setSurfaceRecord` | `ah_jni_Native_setSurfaceRecord` | Session requests and VM handles |
| jni | `Java_exact_android_Native_takeSurfaceMessage` | `ah_jni_Native_takeSurfaceMessage` | Session requests and VM handles |
| jni | `Java_exact_android_Native_nextDeadline` | `ah_jni_Native_nextDeadline` | Session requests and VM handles |
| jni | `Java_exact_android_Native_wakeDeadline` | `ah_jni_Native_wakeDeadline` | Session requests and VM handles |
| jni | `Java_exact_android_Native_setClockPaused` | `ah_jni_Native_setClockPaused` | Session requests and VM handles |
| jni | `Java_exact_android_DialogNative_activateDialogAction` | `ah_jni_DialogNative_activateDialogAction` | Session requests and VM handles |
| jni | `Java_exact_android_DialogNative_dismissDialog` | `ah_jni_DialogNative_dismissDialog` | Session requests and VM handles |
| jni | `Java_exact_android_Native_destroy` | `ah_jni_Native_destroy` | Session requests and VM handles |
| jni | `Java_exact_android_LocalCalls_take` | `ah_jni_LocalCalls_take` | Session requests and VM handles |
| jni | `Java_exact_android_LocalCalls_complete` | `ah_jni_LocalCalls_complete` | Session requests and VM handles |
| jni | `Java_exact_android_LocalCalls_sample` | `ah_jni_LocalCalls_sample` | Session requests and VM handles |
| jni_clipboard | `Java_exact_android_ClipboardNative_next` | `ah_jni_ClipboardNative_next` | Session requests and VM handles |
| jni_clipboard | `Java_exact_android_ClipboardNative_finish` | `ah_jni_ClipboardNative_finish` | Session requests and VM handles |
| jni_dynamic_colours | `Java_exact_android_DynamicPaletteNative_setDynamicPalette` | `ah_jni_DynamicPaletteNative_setDynamicPalette` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureCreate` | `ah_jni_Native_gestureCreate` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureDestroy` | `ah_jni_Native_gestureDestroy` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureRegisterDsl` | `ah_jni_Native_gestureRegisterDsl` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureScrollArbitration` | `ah_jni_Native_gestureScrollArbitration` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureStepPointer` | `ah_jni_Native_gestureStepPointer` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureAdvance` | `ah_jni_Native_gestureAdvance` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureNextDeadline` | `ah_jni_Native_gestureNextDeadline` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureDetachNode` | `ah_jni_Native_gestureDetachNode` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureSampleTransform` | `ah_jni_Native_gestureSampleTransform` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureHandoffBounds` | `ah_jni_Native_gestureHandoffBounds` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureTakeHaptics` | `ah_jni_Native_gestureTakeHaptics` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureTakeCommits` | `ah_jni_Native_gestureTakeCommits` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureObserveStyle` | `ah_jni_Native_gestureObserveStyle` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureSyncReorder` | `ah_jni_Native_gestureSyncReorder` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderStepPointer` | `ah_jni_Native_gestureReorderStepPointer` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderStepScroll` | `ah_jni_Native_gestureReorderStepScroll` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderRejectHold` | `ah_jni_Native_gestureReorderRejectHold` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderCancel` | `ah_jni_Native_gestureReorderCancel` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderAutoscroll` | `ah_jni_Native_gestureReorderAutoscroll` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderLifted` | `ah_jni_Native_gestureReorderLifted` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderSiblingOffsets` | `ah_jni_Native_gestureReorderSiblingOffsets` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderActions` | `ah_jni_Native_gestureReorderActions` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureReorderStepAction` | `ah_jni_Native_gestureReorderStepAction` | Session requests and VM handles |
| jni_gestures | `Java_exact_android_Native_gestureSetScale` | `ah_jni_Native_gestureSetScale` | Session requests and VM handles |
| jni_layout | `Java_exact_android_LayoutNative_create` | `ah_jni_LayoutNative_create` | Session requests and VM handles |
| jni_layout | `Java_exact_android_LayoutNative_destroy` | `ah_jni_LayoutNative_destroy` | Session requests and VM handles |
| jni_layout | `Java_exact_android_LayoutNative_remove` | `ah_jni_LayoutNative_remove` | Session requests and VM handles |
| jni_layout | `Java_exact_android_LayoutNative_advance` | `ah_jni_LayoutNative_advance` | Session requests and VM handles |
| jni_layout | `Java_exact_android_LayoutNative_observe` | `ah_jni_LayoutNative_observe` | Session requests and VM handles |
| jni_layout | `Java_exact_android_LayoutNative_sample` | `ah_jni_LayoutNative_sample` | Session requests and VM handles |
| jni_tier2 | `Java_exact_android_Native_invalidateTier2Env` | `ah_jni_Native_invalidateTier2Env` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_appCreate` | `ah_jni_Native_appCreate` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_appDestroy` | `ah_jni_Native_appDestroy` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_appFindWindowByTarget` | `ah_jni_Native_appFindWindowByTarget` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_appAuthEpoch` | `ah_jni_Native_appAuthEpoch` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_createInApp` | `ah_jni_Native_createInApp` | Session requests and VM handles |
| jni_window | `Java_exact_android_IbexNative_createInAppWithIbc` | `ah_jni_IbexNative_createInAppWithIbc` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_open` | `ah_jni_Native_open` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_exportNav` | `ah_jni_Native_exportNav` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_restoreNav` | `ah_jni_Native_restoreNav` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_syncAuthFence` | `ah_jni_Native_syncAuthFence` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_takeWindowIntents` | `ah_jni_Native_takeWindowIntents` | Session requests and VM handles |
| jni_window | `Java_exact_android_Native_setFoldGeometry` | `ah_jni_Native_setFoldGeometry` | Session requests and VM handles |

## Lead implementation

The [field](lead/README.md) and [navigation](navigation/README.md) groups
port `src/fields.rs` and `src/entries_delta.rs`. Their
implementations share one native library and one wasm32 graph. The
adapter exercises both replacements in the same Rust process. All
74 paths, including the 42 test files, have a single writer in
GROUPS.tsv. The check compares group assignments and coverage with
the pinned Rust tree. The table above describes the target interface
of every group. Consult each writer's coverage for implementation status.

| Entry | Loans, results and failure |
|---|---|
| `ah_fields_pack_traits`, `ah_fields_unpack_traits` | Numeric arguments, four flags, a packed u32. Unpack fills nine words in AhDecodedFieldHints order or returns false without writing. |
| `ah_fields_encode_field_hints` | Borrow sorted eleven-word projections of FieldHints. Each row carries node, capitalization, keyboard, returnkey, content, correction_off, spelling_off, secure, coloured, light and dark. The snapshot owns the table. K resolves node, scheme, override and presence. Append the indicated one or nine bytes to the frame. |
| `ah_fields_decode_utf16_strict` | Borrow little-endian pairs. K validates, sizes and emits UTF-8. Publish the returned byte count. Invalid input has priority over short output. |
| `ah_fields_reconcile` | The field owns eight u64 header words in AhFieldReconcileState order and four nonoverlapping UTF-8 stores. Begin with all zeros. The first four words are committed byte lengths. The IME sets the composing flag. K handles operations 1 through 4 in table order and returns the Rust boolean as 0 or 1. |

The lender supplies physical capacity. K checks the committed ranges,
reserves all affected prefixes, copies bytes and publishes lengths,
presence and counters. A new held value replaces the previous prefix.
Cancellation resets the held length and presence. No call retains a
pointer. Return the stores to their lender on field destruction. Bytes
beyond a committed length are unspecified. Results -1 (short storage),
-2 (invalid input) and -3 (edit count overflow) preserve all previous
bytes. On -1 grow the affected loans, retain their contents and retry
the same input. Slice lengths must fit u32. Validation assumes the scene
provider's unique sorted keys. The delta group supplies the shared ARGB
conversion. The lookup over projected scene rows is still local,
as documented in [research.md](research.md).

The [segmented field adapter](lead/oracle/adapter/fields.rs) borrows
at most 4,096 sorted rows, UTF-16 units or UTF-8 bytes per window.
`ah_fields_utf16_window` keeps surrogate pairs together.
`ah_fields_differences` accumulates comparisons. `ah_fields_dispatch`
selects the four resulting strings and signals checked overflow after
publication. The joined package sets both `AH_OVERFLOW_CHECKS` and
the exact-android Cargo test setting to true. The field group checks
both checked and wrapping behavior. Runtime calls cover both Rust
`const fn` functions. Compile-time use across the ABI is unavailable.
All six cases in `tests/fields_1246.rs` replay, including the rejected
partial node and the host source predicates. See [field
verification](lead/README.md) for the distinct checks.

## Reproduction

For the fleet's joined build, run `./check.sh build` from this
directory in a clean checkout. Set `LASER`, `LASER_LEAN_CHECK`,
`LASER_CACHE_DIR` and `CARGO_TARGET_DIR` to the pinned tools and
scratch locations. The build joins all landed groups in manifest
order, runs the Lean check on native and wasm32 and exits on the
first failed target. It runs no tests and requires no Rust tree.
See [clean build measurements](research.md#clean-joined-builds).

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR, K_PIN, EXACT3_PIN and RUST_TREE in the environment.
Use the pinned Rust toolchain and a populated offline Cargo cache. The
check recreates its scratch package under CARGO_TARGET_DIR, verifies the
Rust vectors and writes [evidence.json](evidence.json) on success.
Run one mode at a time per target directory. The combined check
probes the shared declarations, builds the groups in manifest order
and runs each landed group's check in a scratch copy. Two checks
can overlap. Each Cargo workspace is locked throughout its use.
Fields has a separate Cargo target to isolate its build script.
Results are collected in manifest order. Group evidence
belongs to the group's writer. Type requests and integration failures
are tracked in [LEAD-NOTES.md](LEAD-NOTES.md).

The check also verifies every seam's readers, source line count and
provider. Two independent K modules construct and read all 39 shared
state headers. Their declarations are imported unchanged. These
checks run alongside the 31 frozen record and four sum cases.

The joined package and the standalone fields release have separate
checks. Fields and navigation also replay on the joined Wasm module.
For individual runs, see the [standalone inputs](oracle/standalone/README.md).
The original group digests cover some parent-only driver code.
Before staging those versions, the parent requires identical K
releases and checks all common helper definitions.

| Command | Work |
|---|---|
| `./check.sh` | Assignment audit, Rust harvest and reference tests, Lean on two targets, three-arm replay, wasm32 execution, native stress comparison, Rust adapter, bypass seeds, directed K mutations and review of recorded mechanical trials. |
| `python3 oracle/standalone.py GROUP` | Check one group with its recorded parent inputs in scratch. |
| `./check.sh incremental` | Same joined build, stock and integrated Rust suites, lead checks and shared tests. Uses saved standalone group evidence only for identical inputs. The first run tests every group. |
| `./check.sh audit` | All standard checks with fresh mechanical edits on the field files and each landed group. Each group records sample counts per file. |
| `./check.sh jvm` | Build the joined replacement package in a separate target directory. Explicitly select the four ignored host JVM suites for Kotlin full and stub hosts, native views, canvas hit testing and predictive Back. |
| `./check.sh build` | Native static library, bindings and wasm32 without a Rust tree. |
| `./check.sh replay` | Three-arm replay of committed Rust vectors. Append traits, hints, utf16 or reconcile to isolate a module. |
| `./check.sh bench` | One warmup and nine alternating pairs of a million packs. Columns are name, iterations, pair, Rust ns, K ns, Rust allocator bytes in each loop, checksum. |

The JVM mode needs Java 17 or newer, Kotlin with its standard library,
and Android platform 36. Set ANDROID_HOME to the SDK root and KOTLINC
to the compiler executable. It writes the Cargo log and results under
`$CARGO_TARGET_DIR/jvm/android_hybrid/` as jvm.log and, on success, jvm.json. No
device test is selected in this mode. The [disabled Back fixture](research.md#disabled-back-control)
fails in the pinned Rust package and stops the optional JVM check
before the predictive Back Kotlin assertions.

The oracle uses the Android image flags plus the Shop configuration in
`build.sh`. Cargo examples link the original library. Only the adapter
phase replaces the selected bodies of each landed group. The tests
stay unchanged. Vector tags T, H, U and R denote traits, frames, UTF-16 and reconciliation.
A dash encodes empty bytes, an exclamation mark absence or rejection.
In the native comparison pairs the first number counts inputs. The
second counts malformed streams for utf16, true transitions for
reconcile, mismatches for traits and present records for hints. The twelve ignored
Android and JVM tests retain their reference annotations. No Cargo package in this workspace depends on
exact-android, so the hostless adapter alone cannot establish rung 3.

### Scaffolding

By physical lines the Rust oracle uses 371 for harvest and 341 for
stress and timing. The fields group supplies its 196-line adapter.
The parent build script has 13 lines. Parent replay tests use 226 K
lines. The parent driver uses 1,652 Python, 95 JavaScript and 18 shell
lines. These counts exclude archived inputs, vectors, reports,
generated bindings and unchanged vendor files. None earn port
credit. The five field implementation files total 287 K lines.
Shared tracing adds 22 Rust and 15 K lines. Each group README accounts for its own implementation and scaffolding.
