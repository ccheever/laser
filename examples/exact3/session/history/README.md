# Session history

The reader borrows a single resident generation. It cannot run a turn or
advance a checkpoint. Payload references are one-based within that loan.
A zero optional reference means absent, even when the underlying ticket,
generation, arrival or node has value zero. See [the lead plan](../PLAN.md).

| Rust surface | K interface | State, publication and release |
|---|---|---|
| Between::Call, Resize, ResetPresentation | SesBetween, ses_between_new | The resident appends the descriptor with its op, optional arrival and edit references. It drops the suffix on restore. |
| SourceEdit::Declaration, Argument | ses_history_source, SesResult | An edit owns the place and optional argument replacement together until retirement. |
| Between::call, edit | ses_between_call, ses_between_edit | The reader lends the selected reference for this call only. |
| State::layout | ses_history_find, ses_history_layout | Resolve and absorb each find before reading the scene. Stage measurements privately, publish all after the last success. |
| State::answer_report | ses_history_report, ses_history_match | Search only new turns, taking the first matching delivery. Engine owns detail. |
| State::answer, land | ses_history_answer, ses_history_land | State owns authorization, outstanding work, journal and admission callback. Charge admitted replies once. A refused delivery can still advance the engine. |
| State::test_delivery | ses_test_delivery | Lend held work, publish it after an admitted verdict. |
| State::record, edited, recorded, input | ses_record, ses_history_input, ses_history_commit | Scan journal and between-turn rows in order. Resolve provenance only for selected rows and borrow prior turn context for edits. |
| State::abandoned_requests | ses_history_abandoned | Project omitted releases before the resident transfers them to archive. |
| State::why, abandoned_reference | ses_why, ses_history_reference | Classify a subject before querying archive or current provenance. An exact qualified test ID can shadow an archived generation. |
| shown_node, State::node, absent, state | ses_history_shown, ses_history_mount, ses_history_write | Keep scene order, latest mount and reverse turn order for writes. Exclusion reads borrow the same record. |
| request, is_edit, declared_target | ses_history_request, ses_history_is_edit, ses_history_declared | A door refusal can be superseded. A completion or cancellation closes the request. |

The table names the intended interface. [Coverage](coverage.csv) records
what has run. No shipping Rust changes. Use `./check.sh` for a fresh
oracle and integration, `./check.sh replay` for frozen tests and
`./check.sh bench` for paired samples. Build products go to CARGO_TARGET_DIR.
