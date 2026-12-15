# Engine state group

The contract is [the lead's plan](../PLAN.md). Join dependency sources, the
lead's types once, then refusal, journal, state and clock_arm. Rows refer to
immutable external data by handle. Pool handles start at one. A slot index,
generation, turn number or timestamp can be zero.

| Rust item | K counterpart | Owns or borrows |
| --- | --- | --- |
| ShareRequest, HostCommand, PendingHostCommand | CeShareRequest, CeHostCommand | Window retains ordered targets and payloads including refused shares until input resolves them and publication hands them off. |
| RevealPosition, RevealTarget | CeRevealPosition, CeRevealTarget | Command owns alignment or offset and element or row. |
| BoxedEnv, WindowState, new, sibling | CeBoxedEnv, CeWindowState, ce_window_new, ce_window_sibling | Window owns settings and empty outbound queues. A sibling copies settings and shares the app. |
| layout_env, preferences, font_points, fold, split_geometry, split_geometry_at | ce_layout_env, ce_preferences, ce_font_points, ce_fold, ce_split_geometry, ce_split_geometry_at | Borrow window and immutable environment. |
| KeptStore, InspectionState, TestState | CeKeptStore, CeInspectionState, CeStateTest | Empty maps and counters transfer to data, inspection and tests. |
| HostConfig, new, sibling, session_inputs | CeHostConfig, ce_host_new, ce_host_sibling, ce_session_inputs | Host owns facts and measurement handles. Siblings start with fresh image and driver state. |
| TurnLog, next_index, since, forget, reason, refusal, action_refusal, resize_refusal | CeTurnLog, ce_next_index, ce_since, ce_forget, ce_reason, ce_log_refusal, ce_log_action_refusal, ce_log_resize_refusal | Log owns turn and reason rows until prefix release. The newest turn survives. |
| ClockState, ClockArm, ClockMode, PostedOrder | CeClockState, CeClockArm, mode and order in declaration order | Engine retains one live source, serial, pending source and samples. |
| PublicationState, new, delta_allowed, is_active_modal_slot, slot_inert, slot_disabled, pending_projection | CePublicationState, ce_publication_new, ce_delta_allowed, ce_is_active_modal_slot, ce_slot_inert, ce_slot_disabled, ce_pending_projection | Publication owns the scene, numbers and retained projections. Checks borrow a single reader. |
| CallMetrics, reset | CeCallMetrics, ce_call_metrics_reset | Metrics owns settlement and refusal rows. |
| ActionRefusal { action, error, retry, detail }, new, message | CeActionRefusal, ce_action_refusal_new, ce_action_refusal_message | Diagnostic retains evaluator error and optional development text. Formatting borrows plan names on demand. |
| Reason, delivery, key | CeReason, ce_delivery, ce_reason_key | Log retains diagnostic with turn. Keys borrow static names or constraints. |
| initial_writes, write, record_with_arrival | ce_initial_writes, ce_write, ce_record | Journal owns ordered root writes, names, formatted values, URL and effect handles. |
| PostedInputs, len, is_empty | CePostedInputs, ce_posted_inputs_len, ce_posted_inputs_is_empty | Carrier takes the queue, relative fences and epoch. |
| CoreEngine posted_len, posted_is_empty, take_posted, restore_posted | ce_posted_len, ce_posted_is_empty, ce_take_posted, ce_restore_posted | One queue owner. Restore consumes the carrier even on refusal. |
| set_captured_mode, set_plain_clock | ce_set_captured_mode, ce_set_plain_clock | Clock owner changes selection and receiver capture. |
| post_at, post_shown_at | ce_post_at, ce_post_shown_at | Queue owns admitted events. Shown authority belongs to input. |
| replay_event, replay_clock_step | ce_replay_event, ce_replay_clock_step | Queue and clock owner gate dispatch to engine and data. |
| retire, commit_arrival, owner, lease, clamp_clock | ce_retire_clock_arm, ce_commit_arrival, ce_clock_owner, ce_clock_lease, ce_clamp_clock | Clock owns monotone commit floor and wake serial. |
| Other private CoreEngine clock methods | ce_ followed by Rust method name | Clock sequences sampling, wake checks and settlement. Data owns schedule advancement and due work. |

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md).
The baseline workload is clamping live clock readings, alternating optimized
Rust and K on identical bits and checking each checksum. Report raw
nanoseconds and working memory, with no speed threshold.
