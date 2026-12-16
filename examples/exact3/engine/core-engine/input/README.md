# Core engine input group

The interface follows [PLAN.md](../PLAN.md). This table specifies the target.
[coverage.csv](coverage.csv) records the implemented subset. The session lends
a single reader epoch, the engine owns its queue and the publisher owns the
shown revision. Input never retains a borrowed row across a call.

| Rust item in CoreEngine unless qualified | K interface | Owner and effect |
| --- | --- | --- |
| app_scheme | ce_app_scheme | Window reads app or local preference |
| take_host_commands | ce_take_host_commands, CeInputCommands.drain | Input drains resolved commands only outside flight |
| take_acknowledged_host_commands | CeInputCommands.drain, ce_commands_take | Input releases matching batch then resolved tail |
| probe_window_position | ce_probe_window_position | Session lends observed offset and range |
| scroll_quiet_interval | ce_scroll_quiet_interval | Session lends window and handler facts |
| set_scroll_interactive, take_renewed_views | ce_set_scroll_interactive, ce_take_renewed_views | Stateless no-op and empty result |
| install_field_policy, install_field_submit | ce_install_field_policy, ce_install_field_submit | Input sets site policy and submit bits |
| install_key_receiver, install_hover_receiver | ce_install_key_receiver, ce_install_hover_receiver | Input sets key and hover bits |
| install_gesture_receiver | ce_install_gesture_receiver | Stateless no-op |
| key_payload_bound | ce_key_payload_bound | Input checks native key byte count |
| native_decision, live_alert_target | ce_input_record_decision, ce_native_decision, ce_live_alert_target | Input returns last decision and checks shown generation |
| set_image_intrinsic | ce_set_image_intrinsic | Input validates size before session and image table change |
| prepare_list_viewports, list_placement | ce_prepare_list_viewports, ce_list_placement | Input schedules window measurement and queries session |
| horizontal_scroll, report_scroll | ce_horizontal_scroll, ce_report_scroll | Input selects axis and decodes observations |
| ExternalHrefOutcome (External, Blocked, NotExternal), live_external_href | CeExternalHrefOutcome, ce_live_external_href | Input checks liveness and classifies URL. Text pool owns handle |
| Receiver, new, needs_text_comparison, hold_text, retire | CeReceiver, CeInputHolds.compare_text, acquire, release | Input owns epoch descriptor, captured bit, refused revisions and composition holds by node |
| ShownInputs::shown_identity, post_shown | ce_shown_identity, ce_post_shown | Input checks epoch and wraps before queue transfer |
| dispatch_published_shown | ce_dispatch_published_shown | Input checks order and generation before action or enqueue |
| dispatch, navigable, displayed, mask | ce_dispatch, ce_input_navigable, ce_input_displayed, ce_input_mask | Input routes events, guards stale work and masks journal |
| parse_core_gesture_commit, height_release_allowed, height_owner | ce_parse_core_gesture_commit, ce_input_height_release_allowed, ce_input_height_row, ce_input_height_style | K owns length refusal, numeric scratch, field order, column selection, name matching and parent traversal |
| dispatch_native_dialog | ce_input_dialog_action, ce_input_dialog, ce_input_record_decision | K chooses the event and commands to retain. Session dispatches actions and exposes its command queue |
| collect_host_commands, resolve_host_commands | ce_collect_host_commands, CeInputCommands.add, resolve, ce_input_host_project | Input stages command payloads then resolves against projection |
| dispatch_native_reorder_drop, publish_reorder | ce_dispatch_native_reorder_drop, ce_input_project_reorder, ce_input_render_reorder | Input checks list and item identity then builds ordered side rows |
| routing_tests/local_drag.rs | Rust oracle | Original two cases retain scene expectations |

Build from this directory with the port environment and RUST_TREE pointing
to the pinned Exact3 tree. Run ./check.sh for evidence and ./check.sh bench
for the timing and memory baseline. The oracle and adapter are scaffolding.

## Additional interfaces visible to sibling modules

| Rust item | K entry or pending connection | Owner boundary |
| --- | --- | --- |
| refused_at_posting | ce_input_posting | Native request checks, plus scene payload parsing |
| is_secure_slot, secure | ce_input_secure_slot, ce_input_password | Reader still obtains the semantic tag, control and shown mount |
| dispatch text and control input | ce_input_text_control, ce_input_control | Fields supplies numeric conversion and range bounds. K formats control value bytes. Rust supplies properties and delivers the typed values |
| texts | ce_input_password and ce_input_mask | Reader's shown_texts walk and role query stay in Rust |
| drain | Engine run loop | Rust repeats run to idle |
| sample_turn_clock | State clock arm | Rust picks the retained sample or invokes the clock |
| deliver_key, deliver_action | ce_input_key_args, ce_input_delivery_batch | Session supplies parameter types and performs the invocation |
| collect_window_commit, collect_surface_messages, apply_window_commit | ce_input_delivery_batch, ce_input_reuse, ce_input_window_effects | K schedules drains and fence changes. Rust transfers typed objects |
| scroll, observed | ce_input_motion, ce_input_window, ce_input_settle, ce_input_observed_shown, ce_input_observed | Session and view supply live frames and observations |
| Receiver fields epoch, captured, refused, held_visits | CeReceiver and CeInputHolds | K retains the capture flag and refused revisions. Rust retains authority and the test visit counter |
| text_record, native_flags, field_flags | ce_input_native_flags, ce_input_field_flags, ce_input_is_literal | The plan supplies handlers and selectability. Rust also sets the selectable bit |
| dispatch_native_size, live_native_slot | ce_input_size, ce_input_live_native | Reader supplies disabled and inert facts |
| dispatch_captured_key | ce_input_captures, ce_input_key_args, ce_input_live_native | Reader supplies ancestors. K stops at a modal and orders keys. Rust calls the handler |
| validate_refresh_input, dispatch_native_refresh | ce_input_validate_refresh | Session supplies the scroll site and refresh handler |
| queue_shown, admit_shown_input, field_observation | ce_post_shown, ce_input_admit, ce_input_field_observation | Engine supplies authority and queue, publisher supplies shown text |

## Current boundary

The gesture parser and height release check run entirely in K. The
bridge supplies a 64-bit byte count and the first 256 bytes. Every
longer gesture is refused in K before any further loan. K also owns a
six-word height cursor. The bridge reads the requested slot or style,
lends matching name and ID ranges of up to 4,096 bytes and constructs
public plan values from checked words. Only K advances the cursor or
decides when a style is needed. The five other production files still
depend on Rust owners.

| Module | K owns today | Rust and session owners still needed |
| --- | --- | --- |
| input | Posting, display and navigation checks, drag routing, password and mask decisions, checked and range payloads, key argument selection, event admission, link modes, dialog routing, haptic selection, native decisions, named window construction, revision search, publication order, projection validity, shown handles, turn indices and command flights | Scene reprojection, typed event unpacking, remaining specialized handlers, actual action and route calls, journal entries and window intents |
| input_scroll | Range parsing, axis, motion, extent, clipping and corrected shifts, settlement and retry bound, observation routing, argument arity and geometry, repeated write coalescing, coverage cache, header path and covered header membership (the lead's CeCoveredSlots) | Measurement, session mutation, window and viewport storage, edge callbacks and action dispatch |
| submit | Capture flag, refused revisions, sorted CeComposition rows and compacting UTF-8 pool, first-hold and retirement decisions, literal bytecode work queue, capture path, field and native flags, post and shown checks, refresh and size validation | Construction authority, live epoch, reader and binding access, event queue, submission and publication effects |
| host_commands | Platform and arity selection, scheme, opacity, picture, reveal, scroll delta, projected preorder, ID lookup, ambiguity, pending and resolved packets and receipt matching | Reader and argument conversion, Session command drain and reveal_row, application scheme effect |
| reorder | Payload reader from scene, liveness gates, group uniqueness, membership and anchor choice, slot and generation index, property equality, key prefixes, payload formatting, three ordered publication phases | Reader properties, pending drops, handler invocation, publication inserts |

The top-level K sources use the lead's shared types. The standalone
test joins the base functions, the fields group's control helpers
and the native group's local transfer reader. It also brings in the vendored scene reader. The lead supplies
the state and viewport groups in the full join. Engine calls in the
standalone Rust harness go through the pinned reader and session.

The native build emits three owner libraries alongside the portable
archive. oracle/link.py joins the imported definitions in scratch.
Each library has a separate symbol prefix. K tests use the same owners
directly, including on Wasm. oracle/stock_reorder.rs records inputs for
the unmodified publication oracle only. oracle/command_probe.py
links the pinned command types and the scratch converter against
libcommands.a. It checks all twelve resolved tags, four pending
payloads, stale acknowledgements and both refusal paths.

| Owner | Lifetime and transfer |
| --- | --- |
| CeInputHolds | One per receiver. CeComposition.text indexes a span with the presence bit encoded in its length. A separate instance retains initial scroll journal values during one settlement. |
| CeInputCommands | One per window. Pending and resolved rows each address a private byte arena. A returned batch stays readable until that queue changes. A matching refusal removes its prefix and compacts the remaining bytes. |
| CeInputStorage | Independent instances for the projection, shown batch, covered cache, turn handles and dialog commands. The Rust fixture supplies the Revision, Turn and Projection payloads. The shared helpers choose promotion, drain, retention and receipt matching. |

## Source accounting

The eleven production K files total 1,943 lines. The unchanged vendor
copies add 1,083 lines. Scaffolding consists of 1,416 lines in
oracle/adapter, 2,874 lines of harness and tests including both shell
scripts, and 33 lines of reduced examples under repro. Counts exclude
vectors, generated artifacts and documentation. Recompute with
`wc -l *.lsrk`, `wc -l oracle/adapter/*.{py,rs}`,
`wc -l check.sh oracle/*.{lsrk,sh,py,rs,js}` and `wc -l repro/*.lsrk`.

## Reproduction

Run `./check.sh` with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN,
LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE in the environment.
The full check also uses kmutate from PATH. On macOS an explicit
SDKROOT takes precedence. Otherwise the script looks for an SDK 26
sibling of the SDK selected by xcrun to avoid the unsupported
arm64e.x1 target in the SDK 27 stub.

The check compares the existing evidence with the compiler and joined
source before building. It compares all vectors with a fresh harvest,
runs native and Wasm replay, repeats every seeded fault in scratch and
links the archive in a copy of the workspace. oracle/bindings.py then
forces every K entry the engine tests reach. A million receiver steps
run against Rust after the engine and worker tests. Failure names and
diagnostics must agree with the stock control. Matching a stock failure
keeps `passed` false in evidence.json.

* `./check.sh k` builds and tests K without a Rust tree.
* `./check.sh bench` runs the paired gesture baseline.
* `./check.sh record` deliberately replaces stale identities and
  harvests vectors again. Append changed implementation filenames
  to regenerate their fault manifests and pins. The other manifests
  identify faults for live replay. Only a completed full run publishes
  evidence.json.
* `./oracle/sweep.sh gesture_commit.lsrk` runs a standalone sweep.
  input_records.lsrk has declarations only.
* `python3 -B oracle/remaining.py` measures retained Rust source lines.

The scroll oracle compares NaN results by class. It compares all other
floating results bit for bit, including signed zeros. Its optimized
Rust probe checks all four zero pairs for the selected target.
