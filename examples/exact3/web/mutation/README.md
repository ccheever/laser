# Web mutation interface

This group has no externally public Rust API. The crate and parent module
call the functions below. This is the target interface. See coverage.csv
for implemented portions. A successful byte writer transfers the prefix
to the caller. A negative length leaves its entire draft unpublished.
Inputs borrow the current plan, page, census and sibling results for one
call. The caller provides scratch capacity and releases it after the call.

| Rust item | K counterpart | State and responsibility |
|---|---|---|
| mutation::script | web_mutation_emit | Choose local or delivered turns, compose activation, edits and feature deltas. Page and census owners publish. |
| request | web_mutation_request | Build method, URL substitutions, body and headers. Sources owns carried requests. |
| guarded | web_mutation_guarded | Scan active instructions for arithmetic. Plan facts retain the whole-plan answer. |
| can_cycle_gates | web_mutation_can_cycle | Test resource input walks for resource operands. |
| guard_gates | web_mutation_guard_gates | Install bounded retry and page hooks in a private script. |
| resource_gate, keyed_gate | web_mutation_gate | Choose ordinary or family closure and reset on unmount. |
| unread_router | web_mutation_unread_router | Check reads and writes in the router-excluded walk. |
| host::mutation_sends | web_mutation_sends | Classify sends, reject mixed assignments in the same action. |
| host_runtime | web_mutation_host_emit | Select development assets, stamp, selection, style, member and visit patches. |
| host_reply, reply_recovery | web_mutation_reply | Install reply observer or recovery and return the first anchor fault. |
| checkpoint | web_mutation_checkpoint | Select paired late and instance save/restore operations. |
| request_template | web_mutation_request_template | Select scheduled and writes alternatives in that order. |
| local_request_rows | web_mutation_local_rows | Refuse the first fetch, resource or mutation in that order. |
| DELIVERY_MARKERS, transaction_with_requests | web_mutation_delivery, web_mutation_transaction | Check marker counts before drawing and transport, then remove local gate end and choose delivery. |
| inspector_sites | web_mutation_inspector | Emit inline JSON or a quoted JSON.parse call. |
| transaction_template, plan_transaction, full_transaction | test driver over request_template, reply, transaction | Test-only combinations of the same writers. |

The Rust tests and helpers remain the oracle. This includes saves::blocking,
plan, compiled, reply, trace and trace_with_plan, saves_product::Scenario
(all fields), PROGRAMS, NEW_CASES, CASES, product, candidates, app, source
and refusal. The runner owns reference scheduling and observations.

Run `./check.sh` with RUST_TREE set to the pin, the compiler environment
and both cache directories set. `./check.sh bench` runs the paired closure
workload. The compatibility bridge uses the generated safe bindings. All
slice lengths and indices are u32. The caller discards the draft on any
negative status and retries only capacity (-1). Invalid UTF-8 is -2,
invalid choices are -3 and domain errors have their own codes.
