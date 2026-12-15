# Apple inputs in Laser K

This is the interface plan for exact-apple-inputs. See [coverage](coverage.csv)
for the implemented subset. All entries below describe the intended boundary.
The archive retains its C names. The C bridge borrows slices only during
one call, performs requested engine operations and releases transferred
handles. No raw pointer or callback crosses into portable K. The session
owns the engine and its turn log. The worker owns admitted commands until
drain. A failed admission restores the payload queue. A trap discards
unpublished output with unknown charge.

## Interface and ownership

Names in a row share the listed K entry family. Braces expand each
alternative. The captured exports use the prefix exact_clock_shown_.
Indices and slice lengths are u32, identities, sequences and byte charges
are u64. Text is UTF-8. The host serializes each state transition under
the corresponding session or metadata lock and invokes callbacks after
unlocking. K returns a request or terminal result, the bridge returns
the completion with its original identity.

| Rust modules and items | K interface | Owner |
|---|---|---|
| lib.rs captured, entries, worker | ai_ exports of the named modules | Build selects the archive and feature set |
| transport | apple/transport/carrier.rs, external to the 17 rows | Apple session owns transport |
| captured Selected, both::E, shown::E, ArchiveRegistry, Now | engine handle, registry handle, clock request | Apple session holds objects, host supplies time |
| exact_links_create, exact_links_create_deferred, exact_links_lists, exact_links_list_seek | ai_links | Registry transfers once to constructor |
| unstyled_engine_with, unstyled_engine, unstyled_engine_paired, styled_engine_with, styled_engine, styled_engine_paired | ai_plan | K checks plan and measurer, Apple session constructs engine |
| both, shown plain, styled, plain_scroll, styled_scroll (create, create_styled, create_inputs, create_styled_inputs), corresponding _dialogs and _back_guards exports | ai_plan, ai_open | Session publishes loaded engine or boot error |
| create_in_app, create_styled_in_app, select_dialog_carrier, select_back_guard_carrier | ai_open, ai_select | Window owns initial location and engine selections |
| both and shown core_entries, drive_entries, window_entries, viewport_entries, native_entries and native_input_installers expansions | apple-session dependency | Session owns these macro bodies and native callbacks |
| capture_shown, shown_identity, exact_shown_identity_release, exact_shown_identity_same, live_alert_target, alert_target | ai_identity | Caller holds snapshot until release |
| press, text, exact_clock_shown_submit, exact_clock_shown_text_with_capture | ai_post_shown | Session queues one capture with its privacy flag |
| run_captured, run_recorded, drain, run_shown | ai_recorded, ai_turn | K decides settlement and continuation, loader owns log |
| lend, live_clock, deadline, read_deadline, fire, run_wake | ai_clock, ai_arm, ai_wake | Session drains before posting one retained token |
| exact_armed_deadline_same, exact_armed_deadline_release | ai_same_arm, ai_release | Caller releases each retained arm |
| scrolled, scroll_quiet, scroll_interactive, take_renewed, list_placement (list_placement_v2), image_sizes | ai_scroll, ai_projection, ai_image | Engine owns current node and source revision |
| carrier_poll, carrier_deliver, carrier_open_kept, carrier_take_kept | ai_transport | Loader owns work and cancellations, caller owns taken bytes |
| deliver_dialog_commands, acknowledge_dialogs, set_presented_dialogs | ai_dialog | K validates whole batch before first delivery |
| exact_clock_shown_field_edit_queued, exact_clock_shown_field_completed, exact_clock_shown_field_completed_with_cursor, exact_clock_shown_field_verdict | ai_field, ai_head | Session pins history on admission, releases on matching verdict or refusal |
| entries arm | ai_arm | K publishes due time and leeway together |
| exact_session_scrolled, exact_session_scroll_quiet, exact_session_scroll_interactive, exact_session_take_renewed | ai_session | Engine supplies scroll observations and renewed IDs |
| exact_session_live_clock, exact_session_deadline, exact_session_wake, exact_canvas_deadline, exact_canvas_wake | ai_clock, ai_arm, ai_wake | Host retains callback, K selects clock and wake operations |

The following table omits the exact_worker_ prefix on C exports.

| Rust worker items | K interface | Owner |
|---|---|---|
| WorkerSession | ai_worker | One worker per session, one shared publication and one consumer |
| WorkerStyledMeasure, WorkerPlainMeasure, WorkerCtxCreate, WorkerCtxDrop | ai_measure request | Host holds context and invokes callbacks during loan |
| create_styled_ctx_inputs, create_inputs, create_styled_inputs, create_mac_fonts, create_mac_window | ai_plan, ai_start | Worker takes plan copy and platform context on start |
| set_wake, take, acknowledge, refuse, free | ai_notify, ai_wait, ai_recovery, ai_close | K sequences wake replacement, drain, close and join |
| scrolled, scroll_quiet, scroll_interactive, take_renewed | ai_scroll, ai_nodes | K tracks live nodes, offsets and next take budget. Last two exports are inert |
| fixtures, open, resize | ai_fixture, ai_open, ai_height | Worker consumes pending fixtures and kept seed once |
| run, run_shown, shown_identity, press, text, back, dismiss_modal | ai_input | Mailbox owns accepted event, identity side queue rolls back on refusal |
| error, url | ai_output | Consumer owns borrowed result until next output |
| carrier_poll, carrier_release, carrier_deliver | ai_retire, ai_retry | Consumer matches cancellations before callbacks, retains undelivered suffix |
| carrier_ticket, carrier_url, carrier_method, carrier_request_body, carrier_header_count, carrier_header_name, carrier_header_value, carrier_request_debug | ai_request | Host borrows work fields or takes allocated JSON |
| carrier_open_kept, carrier_take_kept | ai_kept | Consumer transfers kept bytes once |
| live_clock, deadline, wake | ai_origin, ai_sample, ai_arm, ai_signal | Shared clock owns monotone time and epoch |
| image_sizes, image_sizes_try | ai_image | K validates source ranges before admission |
| commands::exact_worker_take_clipboard, take_haptics | ai_commands, ai_take | K owns ordered cue and text queues, callback receives drained batch |
| take_window_intent, text_scale, window_page, shortcut, take_window_updates, set_presented_dialogs, key_needs_wake | ai_window, ai_key | Worker owns pending window effects, keys and acknowledgements |
| webview_policy, webview_sizes | ai_reader | Visible frame owns document identity and revision interval |
| font_ref, list_placement_v2, identifiers (also carrier fallback), field_settled, draft_ready | ai_projection, ai_edit, ai_ready | Projection owns visible frame, pending edits and identifier rows |
| mac_calls_pump, native, submit | ai_calls, ai_input | Worker owns leases and reply queue |
| resize_with_insets, viewport_cover, frame_resized, scroll_clearance, update_owner | ai_window, ai_projection | K checks revision and admission before exposing geometry |
| app_modules_take, app_modules_live, app_modules_publish, app_modules_reply | ai_modules | Worker owns live stamps, FIFO notices and completion transfer |

## Reproduce

Set RUST_TREE to the pinned Rust checkout and supply LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, EXACT3_PIN and
K_PIN. Run ./check.sh for evidence or ./check.sh bench for paired
deadline samples. Benchmark the same deadline mix in optimized builds,
alternating order, checking the whole output, and report raw times and
memory without a parity claim.

Use ./check.sh build to verify and compile K without Rust and ./check.sh
local for the isolated comparison, wasm32 and mutations. Only the full
run asks Cargo for the linked library. The first slice uses 245 lines of
oracle scaffolding including the portable wasm runner from engine/worker,
50 vector rows and no adapter. The build joins the frozen engine API types
because EaDeadline contains floating fields.
