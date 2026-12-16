# Session commands

A command owns its request, current client lease and unpublished
outcome. Arguments, checkpoints, wire responses and diagnostics
borrow the current request's storage until the caller consumes or
copies them. Release the client on every terminal outcome. Only the
OS host may spawn a process, acquire a socket or perform a file
operation. The K handler chooses the next request or the refusal.

## Interface plan

Each function in a row takes the stated prefix and the Rust name.
The table covers the direct definitions in session/src/cli.rs.
The coverage row tracks which paths are actually running in K.

| Rust items | K name or prefix | Ownership |
|---|---|---|
| Done, run, acted, app, attach, attached, start, target, session_name | SesCliDone, ses_cli_ | Request owner resolves the app, attaches and saves the checkpoint on failure. |
| record, explained, not_running, internal, refused, engine_refused, reply_owner_refused, other, unrouted, conflicting | ses_cli_ | Outcome owns the first refusal and its fix. |
| authored_test | ses_cli_ | One temporary hostless run and its diagnostic output. |
| Pick, ask, asked, on, host_op, hosted, HostEdit, listed, host_requests, step | SesCliPick, ses_cli_, SesCliHostEdit | Client holds one outstanding operation, its reply and optional edit. |
| sync, find, turns, released, outstanding, verdict, settle, report_reply_refusal, settled, settled_at, input | ses_cli_ | Command saves the initial turn and pending work until settlement. |
| open, open_host, press, type_text, scroll, clock, clock_time, back, show | ses_cli_ | The input owner holds turn time, target, URL and before and after tickets. |
| requests, answer, wait, inspect, set_token, set_style, undo, reopen, style | ses_cli_ | Command retains the host and checkpoint up to the final view. |
| close, not_saved, edits_not_saved | ses_cli_ | K builds ordered findings from one borrowed Ended. The outcome owns the text until copied. |
| turns_recorded, why, leases | ses_cli_ | Read-only view of the session or process registry. |
| VERIFY_WAIT_MS, verify, handle_outcome, wait_handle, handles | SES_CLI_VERIFY_WAIT_MS, ses_cli_ | Request keeps one verifier handle and deadline through delivery. |
| lookup, provenance, deselect, select, checkpoint, studio, style_reader | Defining modules in inspect | These modules own their handlers and reexports share the same implementation. |

notes_cli.rs and support/{interfaces,mod,walk-fixtures,walk}.rs stay
Rust. Their fixture, command proxy, deliberate failures and walk
assertions are the reference for integration. The five numeric inputs
from origin_tests/closed.rs also exercise the close formatter.
