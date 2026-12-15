# Core engine input group

The interface follows [PLAN.md](../PLAN.md). This table specifies the target.
[coverage.csv](coverage.csv) records the implemented subset. The session lends
a single reader epoch, the engine owns its queue and the publisher owns the
shown revision. Input never retains a borrowed row across a call.

| Rust item in CoreEngine unless qualified | K interface | Owner and effect |
| --- | --- | --- |
| app_scheme | ce_app_scheme | Window reads app or local preference |
| take_host_commands | ce_take_host_commands | Input drains resolved commands only outside flight |
| take_acknowledged_host_commands | ce_take_acknowledged_host_commands | Input releases matching batch then resolved tail |
| probe_window_position | ce_probe_window_position | Session lends observed offset and range |
| scroll_quiet_interval | ce_scroll_quiet_interval | Session lends window and handler facts |
| set_scroll_interactive, take_renewed_views | ce_set_scroll_interactive, ce_take_renewed_views | Stateless no-op and empty result |
| install_field_policy, install_field_submit | ce_install_field_policy, ce_install_field_submit | Input sets site policy and submit bits |
| install_key_receiver, install_hover_receiver | ce_install_key_receiver, ce_install_hover_receiver | Input sets key and hover bits |
| install_gesture_receiver | ce_install_gesture_receiver | Stateless no-op |
| key_payload_bound | ce_key_payload_bound | Input checks native key byte count |
| native_decision, live_alert_target | ce_native_decision, ce_live_alert_target | Input returns last decision and checks shown generation |
| set_image_intrinsic | ce_set_image_intrinsic | Input validates size before session and image table change |
| prepare_list_viewports, list_placement | ce_prepare_list_viewports, ce_list_placement | Input schedules window measurement and queries session |
| horizontal_scroll, report_scroll | ce_horizontal_scroll, ce_report_scroll | Input selects axis and decodes observations |
| ExternalHrefOutcome (External, Blocked, NotExternal), live_external_href | CeExternalHrefOutcome, ce_live_external_href | Input checks liveness and classifies URL. Text pool owns handle |
| Receiver, new, needs_text_comparison, hold_text, retire | CeReceiver, ce_input_receiver_new, ce_input_needs_text_comparison, ce_input_hold_text, ce_input_retire | Input owns epoch descriptor, captured bit, refused revisions and composition holds by node |
| ShownInputs::shown_identity, post_shown | ce_shown_identity, ce_post_shown | Input checks epoch and wraps before queue transfer |
| dispatch_published_shown | ce_dispatch_published_shown | Input checks order and generation before action or enqueue |
| dispatch, navigable, displayed, mask | ce_dispatch, ce_input_navigable, ce_input_displayed, ce_input_mask | Input routes events, guards stale work and masks journal |
| parse_core_gesture_commit, height_release_allowed | ce_parse_core_gesture_commit, ce_input_height_release_allowed | Input owns numeric scratch, field order and ancestor validation |
| collect_host_commands, resolve_host_commands | ce_collect_host_commands, ce_input_resolve_host_commands | Input stages command payloads then resolves against projection |
| dispatch_native_reorder_drop, publish_reorder | ce_dispatch_native_reorder_drop, ce_input_publish_reorder | Input checks list and item identity then builds ordered side rows |
| routing_tests/local_drag.rs | Rust oracle | Original two cases retain scene expectations |

Build from this directory with the port environment and RUST_TREE pointing
to the pinned Exact3 tree. Run ./check.sh for evidence and ./check.sh bench
for the timing and memory baseline. The oracle and adapter are scaffolding.
