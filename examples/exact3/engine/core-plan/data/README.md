# Session data, delivery, guards and reload

This group owns five paths under engine/core-plan/src/state. The table
defines the interface target. See coverage.csv for actual implementations.
Names separated by commas correspond in order. A shared operation with
several callers takes a selector. All K function names below start with
`cp_`. The shared record names refer to the lead's types.lsrk. Standalone
entry points currently take scalars and synchronous slice loans. A
record name in this table identifies the destination in the session.
It does not certify that a live instance has moved into K.

| Rust surface | K destination | Ownership |
|---|---|---|
| data::Delivered { answer_committed, writes, refused } | CpDelivered | Session owns the receipt. Keep the first refusal and its optional action separately from answer commitment. |
| Session::retained_work, member_work, member_call_write, resource_asked | session_data_book | Book lends diagnostics, family aggregate and asked arguments. |
| Session::work_state, work_target, work_source, is_http, is_resource_current, call_type, call_page_budget, queued | session_data_book, session_data_source | Book authenticates the capability and owns ticket history. Plan lends sources. |
| Session::take_calls, take_http, take_cancelled, work_events, take_work_events | session_data_book | Book drains each issued or cancelled ticket once on transfer to caller. |
| Session::settle_answer, deliver_at, deliver_answer_at, deliver_answer_unlanded, settle_work, settle_reply | session_data_delivery, session_data_receipt, data_deliver | Session samples time, owns pending reply and commits through settlement. Refusal after consumption requests an empty settlement. |
| Session::publish_module_value | session_data_publish | Only a conforming live local resource can reach settlement. |
| Session::resource_value, queue_stall_basis | session_data_value, session_data_basis | Graph and book lend values. Caller retains the ordered snapshot. |
| Session::due, visit_due, visit_due_bounded, defer_due_mutation, run_due, run_due_at | session_data_due, session_data_visit, session_data_defer, session_data_run_due | Session merges time sources, spends firing credit and restores deferred mutations. |
| data::root_reads, failure_readers, State::failure_cell | data_root_reads, data_writes, data_failure_cell | Graph loans and opcode scanning stay in Rust. K checks alias reads and orders and finds reader ids. |
| sources, mutation_cell, stage_mutations | data_sources, data_mutation_cell | K emits ordered source requests and calculates addresses. Graph owns payloads and mutations. |
| ask, boot_question, stage_flags, stage_question, stage_reply | data_ask, data_question, data_stage_reply | K resolves the evaluator and chooses effects. Rust calls the book, reads flags and stages writes. |
| scheduled::step, deliver | data_step, data_deliver | Retain preimages until the final comparison. Retry unopened continuations at their original instant. |
| delivered::DELIVERED, DeliveredRegion | CP_DATA_DELIVERED, CpDeliveredRegion | Plan owns subject and key bytes. |
| delivered_regions, delivers, delivered_interval, admitted | data_delivered_regions, data_delivers, data_delivered_interval, data_admitted | Inspect retained regions in index order against borrowed plan facts. |
| delivering, delivered_rows, delivered_tabs | data_delivering, data_delivered_rows, data_delivered_tabs | Links retain occurrence callbacks. Forest owns the returned occurrences. |
| delivered::mutations, named, door, staged | data_mutations, data_landing, data_door, data_stage_landing | K selects source count and checks landing shape. Named values and const dispatch remain with the Rust session. |
| Door::conforms | data_door | Count only visited elements in debug builds. |
| Session::decode_http, http_answer, show, landings, landed_places, rested | session_data_decode, session_data_http_answer, session_data_show, data_landing, session_data_rested | Graph holds one decoded reply and old list by allocation identity until commit or mismatch. |
| guards::TabGuardVerdict, RouteGuardSpec, GuardEval | CpTabGuardVerdict, CpRouteGuardSpec, data_guard_result | Session owns rule order, resource latches and optional hold slot. |
| guard_resources_set, hold_slot | data_guard_resources, data_hold_slot | K orders unique resource ids and finds the first declared slot. Session owns the settled set. |
| check_all_tabs, evaluate_active_and_tabs, enforce_boot | data_check_all_tabs, data_guard_cursor, data_guard_boot | Only accepted routers reach the graph. Keep original URL through redirect chains. |
| TerminalCarry { old_plan, root_slots, open_modals, settled_resources, surface }, CarryReport { carried_slots, reset_slots, carried_resources, route_reset }, CarrySeed | CpTerminalCarry, CpCarryReport, data_seed | Snapshot retains old plan and values through staged boot. Session releases retired snapshot after commit. |
| is_carryable_root_slot, filter_open_modals, match_carried_resource | session_data_snapshot, data_modals, data_match_resource | K filters ordered ids and decides the first match. Provider tests equivalence and conformance. |
| types_compatible | data_types_compatible | Borrow both type graphs. Compare field names and types at bounded depth. |
| Session::snapshot_root_slot_inits, extract_terminal_carry | session_data_snapshot, session_data_extract | Capture only ordinary root slots and settled resources. Preserve modal order. |
| Session::queued_terminal_work_count, drain_live_tickets | session_data_terminal | Book lends live ids. Host retires them on reload commit. |
| Admitted::boot_terminal_with_carry | admitted_data_boot | Mount takes seed, returns new session, initializers and report on success. |

## Implemented boundary

The ledger covers five partial files. In particular, the following
parts of the table describe future integration.

* The Book gate covers family failure, type and HTTP selection,
  pagination and queue bounds. All ticket reads, event drains,
  diagnostic access and work transfer call the issuing Book. K orders
  the stall snapshot and selects source ids. Session still holds the
  reply, invokes transactions and publishes changes.
* CpDataJournal owns two per-delivery arenas, the unique preimage
  index and the published write prefix. Destroying the native owner
  releases both arenas. The session loans the old Values, performs
  equality and owns the error and action payloads. The cursor in
  guard_cursor.lsrk drives the candidate traversal. The session holds
  router values, staged graph, resources and evaluator.
* The delivered link constructors, occurrence callbacks and decode
  provider are Rust. The planned data_delivering, data_delivered_rows,
  data_delivered_tabs and session_data_decode entry points need the
  original region and value loans. The standalone door helper checks
  a prefix of conformance results. It has no mounted debug counter.
* The planned data_seed and admitted_data_boot need a retained plan,
  surface and slot values across mount. The live snapshot, boot
  initializer list, report, ticket enumeration and release stay in
  Rust. K consumes plan descriptors and selects compatible entries.

The oracle adapter is an experimental overlay. It still contains Rust
logic. Its native tests use admitted plans and expect successful ABI
calls. K returns a failure sentinel for malformed spans or a full
journal. The adapter does not yet map every such failure to a Rust
transaction error. See BLOCKERS.md for the missing interfaces.

## Reproduce

Use the pinned lane environment with RUST_TREE set to Exact3 and
CARGO_TARGET_DIR on a writable scratch volume. The Rust tree stays
unchanged. Cargo runs offline with the locked dependencies. All group
paths in join.txt are relative to this directory. The lead supplies
the common helpers in the combined build.

| Command | Purpose |
|---|---|
| `./check.sh` | Build both targets and the native owner, compare the recorded answers, test faults, then run stock and adapted core-plan and origin suites. Writes evidence.json and propagates the integration failure. |
| `./check.sh differential` | Regenerate evidence through rung 2 only. |
| `./check.sh replay` | Test the committed vectors against K without rebuilding Exact3. |
| `./check.sh record` | Explicitly refresh the reference vectors and differential evidence. |
| `./check.sh mutations` | Run the seed 1 sample on every file in join.txt. The sample size is at most eight per file. |
| `./check.sh bench` | Write the nine timing pairs and combined peak memory to baseline.json. |

Scaffolding consists of 652 lines in oracle/adapter, 1,088 other
oracle source lines and nine lines of shell. This excludes generated
bindings, vector data, mutation reports and unchanged vendors.
