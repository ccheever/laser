# Engine state group

The contract is [the lead's plan](../PLAN.md). Join dependency sources, the
lead's types once, then refusal, journal, state and clock_arm. Rows refer to
immutable external data by handle. Pool handles start at one. A slot index,
generation, turn number or timestamp can be zero.

| Rust item | K counterpart | Owns or borrows |
| --- | --- | --- |
| ShareRequest, HostCommand, PendingHostCommand | CeShareRequest, CeHostCommand, ce_state_share, ce_state_command | Window retains ordered targets and payloads including refused shares until input resolves them and publication hands them off. |
| RevealPosition, RevealTarget | CeRevealPosition, CeRevealTarget, ce_state_reveal, ce_state_target | Command owns alignment or offset and element or row. |
| BoxedEnv, WindowState, new, sibling | CeBoxedEnv, CeWindowState, ce_window_new, ce_window_sibling | Window owns settings and empty outbound queues. A sibling copies settings and shares the app. |
| layout_env, preferences, font_points, fold, split_geometry, split_geometry_at | ce_layout_env, ce_preferences, ce_font_points, ce_fold, ce_split_geometry, ce_split_geometry_at | Borrow window and immutable environment. |
| KeptStore, InspectionState, TestState | CeKeptStore, CeInspectionState, CeStateTest | Empty maps and counters transfer to data, inspection and tests. |
| HostConfig, new, sibling, session_inputs | CeHostConfig, ce_host_new, ce_host_sibling, ce_session_inputs, ce_state_hook_begin, ce_state_hook_finish | Host owns facts and measurement handles. Siblings start with fresh image and driver state. |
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
| Other private CoreEngine clock methods | ce_ followed by Rust method name, with ce_state_arm_change, ce_state_bind_clock, ce_state_read_begin and ce_state_read_complete at the ABI | Clock sequences sampling, wake checks and settlement. Data owns schedule advancement and due work. |

Run `./check.sh` with the environment in [PORTING](../../../PORTING.md).
The baseline workload is clamping live clock readings, alternating optimized
Rust and K on identical bits and checking each checksum. Report raw
nanoseconds and working memory, with no speed threshold.

## Running the checks

Set `RUST_TREE` to the pinned Exact3 tree. The toolchain, caches and target
directory come from the environment described in PORTING.md. The K build
uses this directory, the lead's `types.lsrk` and the published base snapshots.

| Command | What it does |
| --- | --- |
| `./check.sh build` | Build and verify the joined native64 library and wasm32 module without reading Rust source. |
| `./check.sh replay` | Check the source identities, replay the saved vectors and require targeted faults to fail. Save replay.json in scratch. |
| `./check.sh differential` | Reharvest the vectors with locked offline Cargo and compare a million generated journal values against the Rust evaluator. Write results in scratch. |
| `./check.sh` | Run the differential checks, compile the stock contract test, install the adapter in scratch and test the worker and engine. Write evidence.json. A blocked rung 3 returns nonzero. |
| `./check.sh mutations` | Audit another 40 faults per source with kmutate and require a reason for every survivor. |
| `./check.sh combined` | Assemble the lead graph, test native record imports and FIFO wraparound, and build both targets. |
| `./check.sh ring-worker` | After the combined build, link its archive to the lead FIFO and state adapters in a separate scratch copy and test the worker. |
| `./check.sh bench` | Print paired optimized clamp times, including a repeated Rust control. |

With only the shared environment, the check uses EXACT3_BASE unless
RUST_TREE is set. If CARGO_TARGET_DIR is absent it creates and prints a
temporary directory. Use the same CARGO_TARGET_DIR for the combined
and ring-worker commands. The default Laser cache lives below that
directory when LASER_CACHE_DIR is absent.

Cargo runs in a disposable copy below `$CARGO_TARGET_DIR/ce-state`.
The oracle adds a private test module and a libm dev dependency. The
stock build restores the manifest, library and all four original modules.
The adapter adds a static library dependency there. On the known E0063
failure the harness rebuilds only the external links fixture with the
pinned emitter, tests the contract target and restores the fixture. It runs the other
19 targets on their original fixtures with `--no-fail-fast` first.
That diagnostic cannot qualify the group for rung 3.

The native replay compares a million generated Debug names and a million
navigation keys, including malformed keys and neighboring IDs. The full
check also replays the fixed harvest through the adapter, byte compares
its output and requires each seeded early return to alter the result
or fail an assertion. These probes run after the unmodified suites.
The clean run and each mutant use the same test binary. Cargo reports
its path through JSON compiler artifacts.

## Ownership at the group boundary

* Journal has two phases. K selects the roots in plan order. The session
  supplies borrowed names and tagged values for those indices. K formats
  them and returns ranges for slot and value plus a zero source handle.
  The same batch writer handles a single write. A K arena stores pending
  sibling counts as the writer descends into nested lists and records. On a short buffer the
  caller discards both candidate loans and retries. Each committed turn
  occupies eleven words and a URL loan. The cause, write list and effect
  lists move by handle. The adapter projects the borrowed session and
  converts the K rows into Rust API values.
* The log preflights storage for both release lists, compacts the turn
  and diagnostic handles and advances the watermark as one operation.
  Readers borrow the suffix or look up the retained reason by turn.
  K materializes window and host rows in shared declaration order. A
  sibling retains settings and app registration, starts with empty
  queues, and omits image and driver grants. In the adapter,
  Rust maps returned grants to typed API objects. Ordered commands are
  triples of tag, target and payload. A structured payload references an
  eight-word row. A refused share has payload zero and keeps its position.
  The input and publication groups own resolution and delivery.
* A session row selects the host measure and driver, optional environment
  and preferences. The callback protocol keeps serial, epoch, operation
  and handle until completion. Only the matching reply spends the request.
  AppKit measurement rounds the width using the K libm implementation.
  Tier-two installation lends the session to the selected external hook.
  The Linux runs test those transitions directly, without an Apple host.
* K selects no change, updates or a full delta. Reader properties, held
  nodes and visit entries are borrowed rows. K parses navigation keys,
  decides whether to follow the parent and requests a stacking check
  when a structural edit has a prior projection. The publication owner
  supplies the resulting stacking list.
* The clock stores ingress and observation as complemented IEEE bits in
  transfer rows. Zero means absent. A packet holds three header words,
  sixteen ten-word events and sixteen three-word fence entries. Lifecycle
  owns FIFO slots. State owns transfer order, relative fence keys and
  epoch checks. Restore consumes a refused carrier. K selects a clock
  source and sampling policy and matches the completion to its request.
  The driver lends event payloads, calls the clock and invokes external
  session, authentication and due-work operations as directed.
* K chooses the refusal verdict, retry, router detail, key and message.
  The adapter lends plan names and typed event, core fault and trap rows.
  K renders the nested variants. The pinned Rust oracle generates the
  Unicode Debug intervals in `support/escapes.lsrk`. The check compares
  the committed bytes and evaluates all 1,112,064 scalars against Rust.
  The development router owns the detail text. Rust interns static keys.

## Reproduction details

The default check requires Rust 1.100.1. The standalone build uses the
checked dependency selection in `support/prerequisites.lsrk`. K source
builds do not need a Rust checkout. The reference supplies original Rust
inputs and answers only during differential checks. A NaN result matches
by class, irrespective of sign or payload. Other floating results match
bit for bit, including signed zero. Raw input and passthrough bits keep
their full payload. Scaled measurements compare to libm 0.2.16 and
separately record platform differences in evidence.json.

The four implementation modules contain 1,399 K lines. The harness has
1,509 lines (886 Rust), the adapter has 1,598 lines (994 Rust), and
K tests have 900 lines. Counts exclude the shell entry point, generated
bindings, vendor copies, support tables and reproductions. Coverage
counts only the four Rust source paths. The unmodified engine contract
and four Lean reference cases remain blocked as recorded in BLOCKERS.md.
