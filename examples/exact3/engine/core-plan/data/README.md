# Session data, delivery, guards and reload

This group owns five paths under engine/core-plan/src/state. The table
defines the interface target. See coverage.csv for actual implementations.
Names separated by commas correspond in order. A shared operation with
several callers takes a selector. All K function names below start with
`cp_`. Shared records are imported from the lead's types.lsrk.

| Rust surface | K destination | Ownership |
|---|---|---|
| data::Delivered { answer_committed, writes, refused } | CpDelivered | Session owns the receipt. Keep the first refusal and its optional action separately from answer commitment. |
| Session::retained_work, member_work, member_call_write, resource_asked | session_data_book | Book lends diagnostics, family aggregate and asked arguments. |
| Session::work_state, work_target, work_source, is_http, is_resource_current, call_type, call_page_budget, queued | session_data_book, session_data_source | Book authenticates the capability and owns ticket history. Plan lends sources. |
| Session::take_calls, take_http, take_cancelled, work_events, take_work_events | session_data_book | Book drains each issued or cancelled ticket once on transfer to caller. |
| Session::settle_answer, deliver_at, deliver_answer_at, deliver_answer_unlanded, settle_work | session_data_delivery, session_data_receipt, data_deliver | Session samples time, owns pending reply and commits through settlement. Refusal after consumption requests an empty settlement. |
| Session::publish_module_value | session_data_publish | Only a conforming live local resource can reach settlement. |
| Session::resource_value, queue_stall_basis | session_data_value, session_data_basis | Graph and book lend values. Caller retains the ordered snapshot. |
| Session::due, visit_due, visit_due_bounded, defer_due_mutation, run_due, run_due_at | session_data_due, session_data_visit, session_data_defer, session_data_run_due | Session merges time sources, spends firing credit and restores deferred mutations. |
| scheduled::step, deliver | data_step, data_deliver | Retain preimages until the final comparison. Retry unopened continuations at their original instant. |
| delivered::DELIVERED, DeliveredRegion | CP_DATA_DELIVERED, CpDeliveredRegion | Plan owns subject and key bytes. |
| delivered_regions, delivers, delivered_interval, admitted | data_delivered_regions, data_delivers, data_delivered_interval, data_admitted | Inspect retained regions in index order against borrowed plan facts. |
| delivering, delivered_rows, delivered_tabs | data_delivering, data_delivered_rows, data_delivered_tabs | Links retain occurrence callbacks. Forest owns the returned occurrences. |
| Door::conforms | data_door | Count only visited elements in debug builds. |
| Session::decode_http, http_answer, show, landings, landed_places, rested | session_data_decode, session_data_http_answer, session_data_show, data_landing, session_data_rested | Graph holds one decoded reply and old list by allocation identity until commit or mismatch. |
| guards::TabGuardVerdict, RouteGuardSpec, GuardEval | CpTabGuardVerdict, CpRouteGuardSpec, data_guard_result | Session owns rule order, resource latches and optional hold slot. |
| check_all_tabs, evaluate_active_and_tabs, enforce_boot | data_check_all_tabs, data_guard_advance, data_guard_boot | Only accepted routers reach the graph. Keep original URL through redirect chains. |
| TerminalCarry { old_plan, root_slots, open_modals, settled_resources, surface }, CarryReport { carried_slots, reset_slots, carried_resources, route_reset }, CarrySeed | CpTerminalCarry, CpCarryReport, data_seed | Snapshot retains old plan and values through staged boot. Session releases retired snapshot after commit. |
| types_compatible | data_types_compatible | Borrow both type graphs. Compare field names and types at bounded depth. |
| Session::snapshot_root_slot_inits, extract_terminal_carry | session_data_snapshot, session_data_extract | Capture only ordinary root slots and settled resources. Preserve modal order. |
| Session::queued_terminal_work_count, drain_live_tickets | session_data_terminal | Book lends live ids. Host retires them on reload commit. |
| Admitted::boot_terminal_with_carry | admitted_data_boot | Mount takes seed, returns new session, initializers and report on success. |

Run `RUST_TREE=/path/to/Exact3 ./check.sh` with the pinned environment.
Use `./check.sh bench` for a paired baseline. No production Rust changes.
Oracle and adapter scaffolding currently total zero lines.
