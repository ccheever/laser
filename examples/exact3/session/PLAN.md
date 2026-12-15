# Resident session port

[GROUPS.tsv](GROUPS.tsv) assigns the 109 files and 46,576 physical lines in
the brief to 18 writers. Only the lead writes files at this level. Use a
directory matching the group name for K, vendor, oracle, check.sh, coverage,
evidence and notes. The lead writes checks/ and the crate entry points.
The sibling crates api/, host/ and verify/ are separate assignments.
Never take over a path from another row. Each coverage row belongs only
to its own group. Treat cfg(test) children under origin_tests and
state_tests as Rust tests even where the inventory labels them src.

## Frozen calls

Use [types.lsrk](types.lsrk) unchanged. It alone declares shared records
and tagged alternatives. Private state and checked constructors stay
with their writer. Names begin Ses, ses_, SES_ and test_ses_. Include a
group prefix on private helpers. For native and wasm32 put one identical
copy of types.lsrk beside the consumers in scratch and use e.g.
`from "types.lsrk" import SesAsked`. Compiler update 3 accepts fixed
integer record arguments and results in a module graph. External ABI
calls use scalars and slices. Use a scratch join for private routines,
owner internals, sums and records with noninteger fields that must cross
a file boundary. Order dependencies once, types once, then requested
groups in TSV order, then test entry. Strip resolved sibling imports
only in that join. A group can give a sources.order with paths from its
directory in build order. Keep dependency types in their own unchanged
vendor files. No whole-crate join is needed for ordinary record imports.

Public descriptors are projections. Tag numbers follow the corresponding
Rust enum in declaration order from zero. Payloads are local u32 pool
indices. Optional references use zero for absent and start at one.
Other scalar IDs retain zero. Validate pool, generation and tag before
use. An epoch changes on replacement. Copy data needed after suspension.
Use half-open first/count spans over borrowed storage, u32 indices, u64
byte totals and raw bits for float fields. Validate UTF-8 on ingress.
API envelopes belong to session/api, launch and selection wire values
to session/host, engine work and tickets to engine/api.

The following operations define the integration order in needs. All
writers can exercise local logic now using recorded inputs at these
boundaries. Callbacks back to a later group are payloads queued to the
resident. Keep local stand-ins minimal and list them in research.md.
No later group may mutate an earlier group's private tables.

| Group | Input and operation | Sole owner, publication and release |
|---|---|---|
| checks | ses_parse_expected(text, present), ses_matches_request(method, url, expected, issued), ses_fault_arm(step), ses_fault_select(name, method), ses_fault_finish(result) | Document tape belongs to one assertion. Discard on error or after comparison. Fault table owns selectors, replies, counts, errors and hits per run. Spend on admitted delivery. Pass or replacement retires the rule and preserves any unmet failure. |
| archive | ses_archive_put(SesAbandoned), ses_archive_find(ticket, generation), ses_archive_close | Bound the RAM ring and spill bytes. Rotate expiry filters separately from lost I/O. Only publish a completed spill. Close descriptors on eviction or end. |
| sources | ses_sources_read(app), ses_sources_resolve(identity), ses_shift_apply(identity), ses_detail(turn) | Sources owns immutable text, key index and revisions until replacement. Readers borrow provenance for one engine generation. Publish graph and shifts after validation. |
| waits | ses_compile_wait(app, expression), ses_observed(plan, paths, values), ses_evaluate(observation, answer), ses_presented(revisions, wanted) | Wait owner retains validated names, schema and plan until met, refused, timed out or closed. A probe cannot move the checkpoint. |
| carriers | ses_carrier_ask(call), ses_carrier_receive(deadline), ses_carrier_cancel(ticket), ses_carrier_retire | Channel owns lazy worker, wake state, sent keys and ordered notices. Release once on delivery, cancellation or loss. Ignore retired generations. Post wake after unlocking. |
| transport | ses_id(path), ses_socket(path), ses_client_call(op), ses_client_checkpoint() | Client owns stream halves, readers, sequence, checkpoint and refusals. Publish a matching line only. Release both halves on detach. Directory requests return canonical paths to launch. |
| jobs | ses_handle_start(work), ses_handle_finish(work, verdict), ses_handle_wait(deadline), ses_paint_offer(edit), ses_paint_publish(permit) | Work registry owns workers and waiters through join. Ingress owns one coalescing predecessor. Invalidate its permit on supersession before publication, break coalescing on barrier. |
| editing | ses_edit_apply(site, change), ses_edit_check(edit), ses_edit_stage(edit), ses_edit_commit(stage) | Edit owns candidate text, overlays, spans and temp file. Recheck preimage before rename. Release staged files on refusal or abandonment. |
| selection | ses_select_history(query, turn), ses_state_style(change), ses_studio(op, bounds) | History owns held identities and reversible shifts. Board owns configuration and generation. Publish accepted updates with their turn, release removed suffix on replay. |
| history | ses_record(range), ses_why(subject), ses_between_call(entry), ses_test_delivery(ticket, reply) | Read journal, mounts, revisions and archive by borrowed index. State alone commits between-turn changes and admitted replies. Discard reader scratch after projection. |
| resident | ses_state_new(engine), ses_state_handle(op), ses_take_asked(), ses_called(epoch, ticket, reply), ses_holds(until) | One actor owns engine, books, dispatched and saved calls, edits, tracked preimages, journal, digests and presentation. Reserve before dispatch. Record spent refusals. Reopen builds a candidate, swaps after replay and retires old work. End cancels and drains. |
| host_edits | ses_host_style(site, change), ses_host_undo(accepted, serial) | Hold staged, in-place or replay candidates and inverse inputs. Only the accepted matching reply transfers an edit to Held. Roll back or release the candidate on error. |
| hosting | ses_host_get(name), ses_host_record(name, record), ses_host_reopen(name, id), ses_host_holds(name, until), ses_host_close() | Running owns held hosts, keys, replay directories, journal points, secure cut, aliases, reads and edits. Publish checkpoint after acceptance, retain baseline on failed reopen, invalidate wake key before release. |
| origin | ses_origin_prepare(app), ses_origin_start(plan), ses_origin_pump(report), ses_origin_end(deadline) | Collection owns engine, partition writer and owed posts. Retain each capability until delivered or given back. Drain after close and preserve refused, dropped and unconfirmed counts. |
| launch | ses_start_for(dir, make, hosts), ses_serve(msg), ses_close(dir), ses_after_close(ended) | Begun owns socket, app plan, attachment streams, inbox, deadlines, held replies and close acknowledgement. Publish ready once after launch. Detach streams, release hosts, engine and socket, answer close, bound flush and join workers. |
| driver | ses_test_parse(source, mode), ses_test_run(test), ses_run_step(step), ses_settle() | One temporary app and table per run. Publish assertions, hits and unmet failures after settling. Close and release directory on abort too. |
| inspect | ses_lookup(request), ses_provenance(request), ses_select(request), ses_style_read(request) | Inspection borrows a consistent publication and validates source again before returning locations. Release temporary subject and document on every outcome. |
| commands | ses_cli_* (request) to Outcome | One request owns option decoding, client and response text through final outcome. Release transient session leases on all exits. Support fixtures remain Rust. |

## Suspensions

K issues SesRequest with fresh serial and an immutable resource and
payload reference. A shim executes one operation and returns SesCompletion
with the same session, epoch and serial. Reject stale or repeated results
before accessing data. K checks counts against capacity, decides whether
to retry, and schedules disposal of acquired resources even on cancel.
Use the operation namespace of the issuing group. A host may perform
socket, file, process, lock, thread, clock and random operations and
invoke a registered platform callback. It cannot choose a policy.

For resumable calls SesProgress.status is 0 complete, 1 needs space,
2 malformed, 3 waiting, 4 cancelled, 5 domain refusal. Detail names
the result or first error in the issuing owner. Charge attempted steps
even on later refusal. Only the published prefix survives a retry.
A trap loses the exact charge. Discard unpublished work, preserve
external commits and close resources without reissuing completed work.
