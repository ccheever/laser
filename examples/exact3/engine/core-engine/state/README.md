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

## Running the checks

Set `RUST_TREE` to the pinned Exact3 tree. The toolchain, caches and target
directory come from the environment described in PORTING.md. The K build
reads only this directory and the lead's `types.lsrk`.

| Command | What it does |
| --- | --- |
| `./check.sh build` | Build and verify the joined native64 library and wasm32 module without reading Rust source. |
| `./check.sh replay` | Check the source identities, replay the saved vectors and require targeted faults to fail. |
| `./check.sh differential` | Also reharvest the vectors with locked offline Cargo. Write the result in the scratch directory. |
| `./check.sh` | Run the differential checks, compile the stock contract test, install the adapter in scratch and test the worker and engine. Write evidence.json. A blocked rung 3 returns nonzero. |
| `./check.sh mutations` | Audit another 40 faults per source with kmutate and require a reason for every survivor. |
| `./check.sh combined` | Check native record imports and wrapped FIFO transfer, then build all landed groups on both targets. |
| `./check.sh bench` | Print paired optimized clamp times, including a repeated Rust control. |

Cargo runs in a disposable copy below `$CARGO_TARGET_DIR/ce-state`.
The oracle adds a private test module and a libm dev dependency. The
stock build restores the manifest, library and all four original modules.
The adapter adds a static library dependency there. On the known E0063
failure the harness rebuilds only the external links fixture with the
pinned emitter, tests the contract target and restores the fixture. It runs the other
19 targets on their original fixtures with `--no-fail-fast` first.
That diagnostic cannot qualify the group for rung 3.

## Ownership at the group boundary

* Journal has two phases. K selects the roots in plan order. The session
  supplies borrowed names and tagged values for those indices. K formats
  them and returns ranges for slot and value plus a zero source handle.
  The same batch writer handles a single write. On a short buffer the
  caller discards both candidate loans and retries. Each committed turn
  occupies eleven words and a URL loan. The cause, write list and effect
  lists move by handle. The adapter projects the borrowed session and
  converts the K rows into Rust API values.
* The log preflights storage for both release lists, compacts the turn
  and diagnostic handles and advances the watermark as one operation.
  Readers borrow the suffix or look up the retained reason by turn.
  The new window and host records retain immutable settings. Counters and
  pending commands start empty. The driver, app registration, scene
  tables, stacked projection and storage pools remain external. Rust
  still constructs the live session and owns the Rust API containers.
* The clock stores ingress and observation as complemented IEEE bits in
  transfer rows. Zero means absent. A packet holds three header words,
  sixteen ten-word events and sixteen three-word fence entries. The
  lifecycle ring owns FIFO slots. State owns transfer order, relative
  fence keys and epoch checks. Empty the source once on transfer.
  Discard a refused carrier and release its payloads through their owner.
  The adapter still retains Rust events, invokes clocks and drives
  sessions, authentication fence synchronization and scheduled work.
* K chooses the verdict, retry, optional router detail, key and lazy
  message. The adapter lends plan names and typed trap rows. It still
  obtains the external Debug payloads for Event and Core and interns
  static keys. The development router owns the actual detail string.

There are 902 implementation lines in the four K modules. The dependency
selection in `support/prerequisites.lsrk` is checked against unchanged
vendor files by the joiner. Scaffolding totals 958 lines of harness code
(433 Rust), 814 adapter lines (466 Rust) and 560 lines of K tests. These
counts exclude generated bindings, data, vendor code and the shell entry
point. Only paths in coverage.csv contribute to the port total.

The plain combined check reports missing dependencies from sibling groups
at integration revision 95645d51d. `./check.sh combined --vendors` is a
separate diagnostic that reads their local vendor snapshots. See NOTES.md.
