# Resident session port

[GROUPS.tsv](GROUPS.tsv) assigns the 109 files and 46,576 physical lines in
the brief to 18 groups. Only the lead writes files at this level. Use a
directory matching the group name for K, vendor, oracle, check.sh, coverage,
evidence and notes. The lead maintains shared/ and the crate entry points.
The commands writer owns commands/ and its coverage. The earlier lead
implementation in cli/ supplies additional integration cases. It has
no separate group or coverage credit. Editing is done at rung 2.
GROUPS.tsv determines ownership as more groups start.
The sibling crates api/, host/, ios/ and verify/ are separate assignments.
Never take over a path from another row. Each coverage row belongs only
to its own group. Treat cfg(test) children under origin_tests and
state_tests as Rust tests even where the inventory labels them src.

## Frozen calls

Use [types.lsrk](types.lsrk) unchanged for the original 49 descriptors.
The lead publishes additional storage and operations in [shared](shared).
See [the stable interface](EXPORTS.md) for each defining file.
Keep one copy of each required module next to types.lsrk in scratch.
A new layout needs a new name. The lead tracks the dependency and
waiting paths in [SEAMS.tsv](SEAMS.tsv) and [NEEDS.md](NEEDS.md). Private state and checked constructors stay
with their writer. Names begin Ses, ses_, SES_ and test_ses_. Include a
group prefix on private helpers. For native and wasm32 put one identical
copy of types.lsrk beside the consumers in scratch and use e.g.
`from "types.lsrk" import SesAsked`. With compiler update 6, every one
of the 49 published records can travel by value across native and
wasm32 module calls. The generated Rust interface borrows 27 of the
arguments and takes 22 by value. Follow the generated signature for
each type. A group can import the same type as its caller. The test
in oracle/records.py constructs every field, relays the whole record
through another file and checks every returned field on each target.
No shared record requires a source join. Keep the published layouts.
Update 6 also accepts single boolean fields and nested public records.
Import each referenced inner type directly from its defining file.
For record slices all fields must still be numeric, including nested
ones. The existing integer flags remain unchanged. As of update 7,
a consumer can create an imported numeric row locally with fixed_new
and lend the array directly with as_mut_slice(). The large path index
still uses a caller loan. A K arena serves the growing capture.

## Joined build

Use `./check.sh build` for the production graph with Lean on both
targets. It skips the Rust adapter and test phases. Run
`./check.sh providers` for the seven independent graphs in shared/vendor.
[The import table](EXPORTS.md#published-dependencies) gives the owner
and lifetime of each borrowed value.

Use `./check.sh joined` at this level for the record experiment and
the linked session library on both targets. Root `./check.sh` also
runs each landed group check in TSV order, continuing after a failure.
The coverage row stays in its group. The root index summarizes it.
An interface-only directory is pending until its first build. The lead
runs other groups' checks in scratch with separate Cargo targets so a
reproduction cannot overwrite the group's published evidence.
For portable replay use oracle/render.py and expose a zero-argument
replay returning the test source. The root runs it with the group's
directory as its working directory. Keep test-only adapters and fault
injection out of sources.order.
A writer can publish `sources.order` listing its implementation files
relative to its directory, one per line in dependency order. Otherwise
the lead uses the top-level K files in name order. Keep tests in
oracle/. Put named public imports first in each file and use a single
unchanged copy of any dependency. The build stages dependencies and
types before group code, then emits the combined root module. Repeated
imports from the same provider are coalesced. Resolve sibling and
vendor paths relative to the importing file. Nested providers are
copied recursively into scratch with file-local imports. A conflicting
provider with the same basename fails the build. Imports of another
file in the same sources.order and cross-group imports resolved in the
root module are omitted there. Entries under vendor/ normally
remain separate providers. A private helper, private sum or owner
implementation that crosses a file boundary needs a local join. Plan's
certify no_alloc also requires the body of base_validate in scope.
In the seven-group build, first verify all matching provider bytes.
Inline the shared base files once in field, text, radix, number, pull,
JSON, ignore and digest order. Bring the common syntax closure into
the root before its raw lexer, then use the observation and Plan files
in waits/sources.order. Include the Studio board table ahead of archive.
Place jobs between carriers and editing. Its paint and handle files
use a private byte-copy routine and the common number and text providers.
Translate two-space indentation to tabs only in scratch. The shared
session records remain imports. See BLOCKERS.md for the reduced case. If
a provider requires an unusual assembly step, document its files and
order in NOTES.md for the lead. Send any request to change a shared
type under `## For the lead` there and wait for LEAD-NOTES.md.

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

## Shared owners on update 6

Keep [types.lsrk](types.lsrk) as the sole definition of the original
49 descriptors. Import the additional owners directly from their
defining modules in [shared](shared). Never redeclare an existing
descriptor. See [exports](EXPORTS.md) for layouts and lifetime rules.
The root stages each shared provider once, checks any repeated bytes
and imports only the production calls in the library. The test consumer
imports the complete interface separately. Use `./check.sh shared` for
a fast cross-file check and the root check for the linked comparison.
The inventory in SEAMS.tsv retains publication-time path counts.
