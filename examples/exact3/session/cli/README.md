# Lead command comparisons

The [commands group](../commands/README.md) owns the six assigned
Rust paths. This directory preserves the earlier lead implementation,
tests and evidence. The joined library qualifies these symbols with
ses_lead_cli_ and runs their cases alongside the writer's. The saved
prior-scope.csv describes the earlier run and adds no coverage.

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

## Close findings

`ses_cli_edits_not_saved(unsaved, refused, unconfirmed, wait, edit dst)`
takes four u64 counts including the wait in milliseconds. It writes the
ordered error messages, separated by one newline, with no trailing
newline. The return is the number of bytes, or zero for no loss.

`ses_cli_not_saved(unsaved, refused, unconfirmed, wait, replies, closed,
why, edit rows, edit dst)` also accepts the u64 number of unstored
replies, a presence bit for the close error and its UTF-8 bytes.
A present empty error still emits a warning. A successful result packs
the number of findings above the low 32 bits of text length. The
request lends space for up to five findings of nine u32 words each.
The first three words are exact-diag class, severity and applicability.
The other six are successive exclusive ends in dst for ID, message,
loss, documentation, title and command arguments. Arguments have
individual little-endian u32 byte counts. An empty title and no
arguments indicate no fix. Other diagnostic fields are absent.

Both functions return -1 for short storage and -2 for inconsistent
counts or a malformed error loan. Discard the unpublished prefix on
failure. The adapter lends the complete error length plus 2,048 bytes
for bounded text and decimal numbers. Each individual loan must fit
in a u32. The decimal and UTF-8 helpers are from base snapshot 007.
The diagnostic builder is the shared record from exact-diag.

## Clock requests and observations

The command calls ses_cli_clock on a borrowed target. It receives
a nonnegative exact integer interval, -1 to seek the next deadline,
-2 for conflicting arguments or -3 for invalid UTF-8. Base 007 parses
the unsigned suffix after the first plus. Rust accepts a second plus
on an unsigned integer. The maximum interval is 9,007,199,254,740,991.

ses_cli_clock_time borrows three parallel slices. Cause tags are 0
for other events, 1 for a firing, 2 for a clock without an interval
and 3 for a clock with an interval. Each verdict is a separate 0 or 1
acceptance field. Times are binary64 bits. K publishes one binary64
word after the entire turn list validates. Firings set the time regardless
of verdict. Only accepted seeks advance it. The adapter retains the
original Turn objects until the call returns.

## Settled work

ses_cli_released captures the ticket, forced bit, method, URL, target
and body of one Work. The caller lends a scratch buffer of at most
three times the body length. K converts malformed UTF-8 by subsequence
and uses the base JSON writer to quote the resulting string. A caller
keeps the compact object bytes until settlement returns.

ses_cli_settled_at borrows the final URL and checkpoint, concatenated
released objects with exclusive ends, and cancellation tickets. Each
object is a typed Value already produced by the work projection. This
interface accepts trusted Values. It validates their byte boundaries
and UTF-8. It preserves duplicates and array order. An absent delivery
report has code 22. For a present report the code indexes the model
verdict table and an independent bit says whether a cause was supplied.
The first result size describes compact JSON, the second terminal text.
The return is zero, -1 for short storage or -2 for malformed fields.
Discard both outputs on either failure.

## Refusals

ses_cli_refused uses the session API Code ordering for tags 0 through
8. Tags 9 through 13 select an engine rejection, reply ownership
change, conflicting arguments, missing node or missing app. The number
is a verdict ordinal for 9 and a ticket for 10. Only NoHost and owner
changes use the optional host text. K writes a single diagnostic with
the same nine leading words as the close projection, then exclusive
ends for expected, actual, host and host fact. Their presence bits
occupy the low four bits of the final word, in that order. The return
is the total text length or -1 for short space or -2 for invalid input.

The model tables are read from vendor/model/tags.lsrk. The stage copies
the two original constant declarations into the command module because
the model's private tag tables are not separate imports. Vendored files
are checked against the local publications when present.

## Engine settlement

ses_cli_settle issues Turns, Record or Outstanding requests in job[0].
An adapter starts with eight zero words. Pass the previous action back
as step, retaining the job and all response loans. Actions 1, 2 and 3
request a response. Action 4 publishes the last URL ordinal, retained
work ordinals and cancellation count. Action 5 publishes the refused
turn and last matching record. Both positions count from one, with
zero for absence. Action 6 propagates the first failed call. Discard
the result on -1 for short storage or -2 for malformed loans.

Each turn contributes six words in index, verdict, delivery presence,
ticket, cumulative release count and cumulative cancellation count
order. Work ordinals preserve duplicates. The model determines whether
a reply was delivered. ses_cli_turn_refusal formats the refused index
and borrows a serialized session API Commit, empty when absent.

## Host steps

ses_cli_step requests the old work set, a host operation, the new work
set, cancellations and the URL. Retain the six-word state across calls.
The first word gives the next request or terminal action. The remaining
words track reply ticket presence, settlement verdict, payload kind,
the number of new work ordinals and whether the cancellation response
had the requested type. Keep both work loans in observation order.

An input refusal or owner change can stop the sequence at the host
operation. When the cancellation response has the wrong type the URL
is still requested. A failed URL request takes precedence in that case.
ses_cli_step_fields writes the extra fields for a scroll, clock or
input. The position and time arrive as typed JSON loans. A through
value is either the platform name or the engine prefix plus the reason.
