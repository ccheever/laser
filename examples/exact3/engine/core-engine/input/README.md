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

## Current boundary

The gesture parser and height release check run entirely in K. The
bridge reads an ancestor sequence, encodes property facts and constructs
the public plan values from checked words. Each of the other files has
a remaining Rust owner.

| Module | K owns today | Rust and session owners still needed |
| --- | --- | --- |
| input | Posting, display and navigation checks, drag routing, password and mask decisions, key argument selection, event admission, link modes, dialog filtering, journal order and acknowledgement | Scene reprojection, typed event unpacking, remaining specialized handlers, actual action and route calls, journal entries and window intents |
| input_scroll | Range parsing, axis, motion, extent, clipping and corrected shifts, settlement and retry bound, observation routing and action geometry | Measurement, session mutation, window and viewport storage, edge callbacks and action dispatch |
| submit | Sorted composition rows and compacting UTF-8 pool, first-hold and retirement decisions, literal bytecode scan, field and native flags, post and shown checks, refresh and size validation | Construction authority, live epoch, refused revisions, reader and binding access, event queue, submission and publication effects |
| host_commands | Platform and arity selection, scheme, opacity, picture, reveal and ID ambiguity rules | Argument and command objects, preorder reader walk, named window and share publication, platform queues |
| reorder | Payload reader from scene, liveness gates, group uniqueness, membership and anchor choice, three ordered publication phases | Reader and slot handles, string interning, pending drops, handler invocation, publication inserts |

The top-level K sources use the lead's shared types. The standalone
test joins the base functions and the native group's local transfer
reader. It also brings in the vendored scene reader. The lead supplies
the state and viewport groups in the full join. Engine calls in the
standalone Rust harness go through the pinned reader and session.

The adapter and its installer total 805 lines. The driver, oracle,
replay and test sources total 1,367 lines including both shell scripts.
These scaffolding counts exclude generated artifacts and data vectors.
The group owns 1,073 lines in six production K files. The unchanged
vendor copies contain another 1,083 lines.

## Reproduction

Run `./check.sh` with the environment in the parent plan. It compares
the checked-in vectors with a fresh harvest, builds both targets, replays
them, runs seeded negatives, links the archive in a scratch copy of the
workspace and tests the engine and worker. The two stock failures must
match their integrated diagnostics. A successful check of that comparison
still reports `passed: false` for integration in evidence.json.
`./check.sh k` runs the K checks without a Rust tree. `./check.sh bench`
runs the separate paired baseline. To repeat the broader sampled fault
search, use `./oracle/sweep.sh *.lsrk`. It runs each source independently
and writes the observations under oracle/sweeps. Review the equivalent
case in mutation-survivors.tsv when interpreting its exit status.
