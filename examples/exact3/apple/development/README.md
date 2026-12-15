# Apple development

Experimental interface. Names omit exact_host_ unless specified. See coverage for integration status.

| Rust | K counterpart and owner |
|---|---|
| selections::Work, bind | dev_bind checks both digests before writing an independent publication and returns charged bytes and hashes. |
| Listener, create, free, begin, end, abort | dev_action selects work and publication. A listener retains the pending record, tickets, verdict, schema, table and output until replacement or drop. |
| routes, exact_session_plan_flags, plan_flags, PLAN_FLAG_DIALOG_COMMANDS, BACK_GUARDS, NATIVE_DIALOG_INVOKERS, AUTHORED_INERT, TEST_IDENTIFIERS, FIELD_SUBMIT | dev_flags folds binding, role and node facts. Plan decoding belongs to exact-plan. |
| scrolled, alert_action, session, styled_session | The image session owns the engine, measure callback and frame. |
| exact_app_calls_create, exact_app_calls_exchange, exact_app_calls_free, PressTurns | dev_sequence, dev_settle. The listener retains the last request, output, held capabilities and turn cursor. |
| AppCalls, AppCallRequest, AppCallExchange, AppCallWork, AppCallInspection, AppCallTurn, AppCallCause, NativeCause, NativeInput, AppCallRecord | Framed app calls. Typed wire values and their serde implementations belong to calls_wire until replaced. |

## Reproduction

Set RUST_TREE to the pinned source and use the port environment. Run `./check.sh` or `./check.sh bench` for the checks including timings. Use `./check.sh k` for the standalone K builds. To sample selection faults run `kmutate selections.lsrk --root . --run './check.sh sample'`. Scaffolding line counts are in evidence.json. The selection adapter has 28 Rust lines.
