# Apple development

Experimental interface. Names omit exact_host_ unless specified. See coverage for integration status.

| Rust | K counterpart and owner |
|---|---|
| selections::Work, bind | dev_bind checks both digests before writing an independent publication and returns charged bytes and hashes. dev_window selects the path. dev_wide directs dev_stream and dev_write for large publications. dev_bind_error writes the exact public diagnostic. |
| Listener, create, free, begin, end, abort | dev_design orders design replacement and dev_candidate checks reply identity. TicketHistory stores DevIssued rows, searches them in issue order and owns retired tickets and cancellation notifications. The host retains the record, Work payloads, verdict, schema, table and output until replacement or drop. |
| routes, exact_session_plan_flags, plan_flags, PLAN_FLAG_DIALOG_COMMANDS, BACK_GUARDS, NATIVE_DIALOG_INVOKERS, AUTHORED_INERT, TEST_IDENTIFIERS, FIELD_SUBMIT | dev_flags folds binding, role and node facts. Plan decoding belongs to exact-plan. |
| scrolled, alert_action, session, styled_session | dev_disposition checks the native alert verdict. The image session owns the engine, measure callback and frame. |
| exact_app_calls_create, exact_app_calls_exchange, exact_app_calls_free, PressTurns | dev_sequence and dev_settle select the transition. CallIndex owns sorted DevTicket rows and supplies stable handles in inspection order. dev_slot, dev_rebuild and dev_order are the separately tested flat-table comparison. Rust stores the payloads, last request, output and turn cursor. |
| AppCalls, AppCallRequest, AppCallExchange, AppCallWork, AppCallInspection, AppCallTurn, AppCallCause, NativeCause, NativeInput, AppCallRecord | dev_batch writes the app-call envelope and work counters. dev_tickets writes cancellations in their original order. Rust still decodes requests and encodes nested values. |

## Reproduction

Set RUST_TREE to the pinned source and use the port environment. Run `./check.sh` or `./check.sh bench` for the checks including timings. Use `./check.sh k` for the standalone K builds. Scaffolding line counts are in evidence.json.

For a changed implementation set `file` to its filename and run
`kmutate "$file" --root . --max 40 --jobs 2 --fast "./check.sh sample $file" --run './check.sh sample' --out "oracle/${file%.lsrk}.tsv"`.
The focused stage selects Wasm tests that call the file directly or through helpers. The second stage runs the whole Wasm replay on survivors. The compiler and replay input hashes are in oracle/samples.json.

See [the audit response](AUDIT-RESPONSE.md) for the boundary checks, mutation results and mixed binary controls.

## Scaffolding

Adapter total 303 physical lines. `calls.py` (48), `flags.rs` (27), `history.rs` (44), `ledger.rs` (32), `lookup.rs` (11), `overlay.py` (47), `selections.rs` (38), `stream.rs` (44), `writer.rs` (12).

Harness and tests total 1114 physical lines. `check.sh` (6), `check.py` (274), `history.rs` (79), `history_tests.lsrk` (25), `index.rs` (31), `index_tests.lsrk` (26), `integration.py` (62), `probe.rs` (184), `sweep.py` (39), `tests.lsrk` (337), `tickets_tests.lsrk` (12), `wasm.js` (14), `wire_probe.rs` (25).

The driver records each test binary’s peak resident set in bytes. This includes the harness, fixtures and linked dependencies. It excludes the separate compiler processes. The mutation samples are separate runs. See `oracle/samples.json` for the compiler and input hashes of each sweep. The full check verifies the sample rows against the source and reruns the faults in `oracle/faults`.
