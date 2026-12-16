# Stable session K interfaces

Consumers import every record they name directly from its defining
file. Copy the files unchanged, keeping them beside each other.
Field order and names are fixed. All sizes and offsets are bytes
unless explicitly described as rows. These modules have no Rust
dependency. The tests in shared/tests run as a separate consumer on
native and wasm32. The root suite includes those cases too.

## Source paths

Import `shared/source_path.lsrk`. A `SesSourcePath(start, size)`
is a half-open range over an owner's byte pool. Both fields are u32.
The original Unix bytes are preserved, including non-UTF-8 names.

* `ses_path_new(at)` creates an empty range at the requested offset.
* `ses_path_store(edit row, edit pool, name)` writes the exact name
  at row.start. A short loan leaves the row and contents unchanged.
* `ses_path_matches(row, pool, name)` checks the stored spelling.
  For filesystem identity use the canonical name supplied by the host.
* `ses_path_temporary(row, edit pool, edit temp)` writes the temporary
  path after the original range. It applies the added edit extension
  to the last normal component, preserving the original on absence.

## Staging

Import `shared/staged.lsrk` with `SesSourcePath` from its own file.
`SesStaged(path, temporary, before, after, end, ready)` holds two path
ranges followed by four u32 fields. The preimage occupies [before, after)
and the replacement occupies [after, end). Only ready 1 is published.

* `ses_staged_new()` returns an unpublished image.
* `ses_staged_size(path, before, after)` returns a sufficient allocation
  in u64 given the three u32 lengths. Each loan must fit u32.
* `ses_staged_store(edit image, path, before, after, edit pool)` copies
  the two names and both source versions. A short loan is retryable.
* `ses_staged_current(image, pool, read)` checks the saved preimage.

Keep the image and pool together through the last comparison and
cleanup. No source or path borrow from the original caller survives
the store. Lease and permission handles belong to the platform host.

## Source index

Import `shared/source_index.lsrk` and the SesSourcePath row from
`shared/source_path.lsrk`. SesSourceIndex(count, used) holds the two
u32 live prefix lengths. Rows are in source-name order. A table must
always travel with its byte loan and index.

* `ses_index_new()` returns an empty index.
* `ses_index_store(edit index, edit rows, edit bytes, rank, replace, key)`
  inserts at the zero-based rank or overwrites that rank. It shifts
  the suffix and adjusts every displaced offset. A short loan returns
  false before any write. Preserve the initialized prefixes on growth.
* `ses_index_find(index, rows, bytes, key)` returns the one-based first
  match or zero. `ses_index_same(left, right)` compares Unix components.
  An initial relative dot matters, a noninitial dot does not. Parent
  components are literal. A comparison does no filesystem I/O.
* `ses_component(path, cursor)` yields the next component as byte offsets
  packed start high and end low. Start at zero and pass each end as the
  next cursor. An empty span marks exhaustion.

## Parsed source bindings

Import SesSourceFile(rank, start, size, tree) from
`shared/source_files.lsrk`. An edit capture creates an empty
`Arena[SesSourceFile]` and lends it within one invocation. Ranks are
one-based and fixed after the source index has been populated. The
compiler retains each parsed tree and provides its nonzero handle.
The other fields are u32 byte coordinates in the capture.

* `ses_files_bind` inserts or updates one binding after checking its
  source extent. A failed update preserves the old binding.
* `ses_files_find` returns the one-based row at a rank or zero.
* `ses_files_tree` returns the tree handle at that rank or zero.

## Compiled nodes

Import SesCompiled(plan, source_map, nodes) and
SesMappedNode(node, rank, line, col) from `shared/compiled.lsrk`.
Use ses_compiled_new to pair the borrowed Plan and SourceMap handles
for one capture. Supply their mapped nodes to ses_compiled_bind in
strictly increasing zero-based node order. ses_compiled_next searches
by file rank and starting coordinates. Pass zero initially and the
returned one-based row to continue. Zero ends the iteration.

## Authored targets

Import SesAuthoredTarget(rank, head, at, component, argument, literal)
from `shared/targets.lsrk`. ses_targets_add appends a row in source
order. ses_targets_next walks either computed (0) or literal (1) rows
with a one-based cursor and zero for end. ses_targets_only returns
a positive ticket for a single literal, zero for no sites, -1 for
multiple literals or -2 for an unresolved computed site.

## Test ID domains

Import SesSlotText(slot, header, start, size) from `shared/slots.lsrk`.
ses_slot_begin admits a resolved nonlate, nonpersistent enum or
an unwritten literal slot. ses_slot_value adds a checked byte range
to the current domain. Complete every domain before querying.
ses_slot_excludes tests all values against an ID. An absent domain
or invalid extent cannot exclude a match.

## Authored call payloads

Import SesCallSite(file, line, col, span, first, count) from
`shared/calls.lsrk`. ses_call_save checks the extent and stores one
use in traversal order. ses_call_key projects the key to three words
with a zero-based file index. ses_call_attribute takes a one-based
ticket and zero-based argument index and returns the span handle in
the high word and the attribute index in the low word. Zero is absent.

## Call visitors

Import ses_calls_visit and ses_calls_count from `shared/visit.lsrk`
and SesCallSite from `shared/calls.lsrk`. Pass the first appended index
and the entire use arena. The production visitor ignores each entry.
The counting visitor returns the number of visited uses in the suffix.
The two named operations share a traversal.

## Edit refusals

Import SesRefusal from `types.lsrk` and SesRefusalText(row, size)
from `shared/refusal.lsrk`. ses_refusal_empty creates an empty result.
ses_refusal_write stores the message at a one-based reference and
validates the location against the tag. Type, Target, TargetAt, Compile
and Expectation use 1 through 5 respectively. ses_refusal_matches
compares message bytes. ses_refusal_rule returns 1 for refused, 2 for
no target or 3 for expectation. The diagnostic provider owns range data.
Editing now uses ses_refusal_write and ses_refusal_rule for every
Refusal diagnostic. The output borrows the message and returns the
selected rule, loss and command arguments in the same call.

## Candidate edits

Import SesEdit from `types.lsrk` and SesCandidate(edit_row, end)
from `shared/candidate.lsrk`. ses_candidate_store appends the checked
cut and both source images, setting before and after to byte offsets.
end is exclusive. ses_candidate_entry checks the entry-only host rule
by canonical path rank. ses_candidate_was matches the exact cut bytes.

## Selected sites

Import SesSite from `types.lsrk`. In `shared/selected.lsrk`
ses_site_capture chooses the held caller or the instance caller after
checking declaration and use identity. Tickets are one-based. Negative
results -1 through -5 denote changed declaration, missing revision,
changed use, missing caller and no capacity. ses_site_revalidate sets
the held reference only for a matching revision. ses_site_latest finds
the newest matching place.
Editing routes graph reads, held identity resolution and caller lookup
through ses_edit_site_step. The result uses the shared site capture.
The held caller retains its original source slice.

## Style requests

Import SesStyleTarget(test_id, place, expect, revision, component, caller)
from `shared/style_target.lsrk` and SesSite from `types.lsrk`. Use
ses_style_named for an interned test ID, ses_style_select to attach
a snapshot site and ses_style_current to guard a place with a revision.
A missing observed revision does not satisfy a specified revision.

## Location names

Import ses_name_display and ses_name_public from
`shared/target_name.lsrk`. The two named operations write a Unix path
with UTF-8 replacement or the validated public source name. Both
return a byte count or -1 on short output. Discard partial output.

## Compiler requests

Import ses_compile_plain and ses_compile_mapped from
`shared/compile_request.lsrk`. Supply ordered path/text handle pairs.
Both retain unedited overlays in order, omit every old copy of the
edited file and append the replacement. On success the five output
words give the compile operation (1 plain, 2 mapped), entry, edited
path, optional design and pair count. Discard partial pairs on failure.

## Abandoned payloads

Import SesAbandoned from `types.lsrk` and
SesArchivePages(value, words, bytes, head, count) and
SesArchivePage(first, page, size, channel) from `shared/abandoned.lsrk`.
ses_pages_begin starts at the current page count. ses_pages_extend
adds one immutable page in word channel 0 or byte channel 1.
ses_pages_address resolves a logical u64 index to a nonzero page handle
in the high word and offset in the low word. A missing address is zero.
Keep backing pages with the entry through displacement and spill.

## Retained slots

Import SesAbandoned from `types.lsrk` and
SesArchiveBorrow(entry, generation) from `shared/borrows.lsrk`.
Start each cell with ses_borrow_empty. ses_borrow_replace returns the
displaced descriptor and invalidates earlier generations. Use
ses_borrow_lookup and ses_borrow_retire with the issued generation.
A failed replacement preserves the previous slot and output.

## Spill directories

Import SesSourcePath from `shared/source_path.lsrk` and
SesSpillHandle(path, session, epoch, directory) from
`shared/spill_handle.lsrk`. Use ses_spill_empty before open,
ses_spill_bind after open, ses_spill_directory for checked lookup and
ses_spill_release at DROP_DIR. A zero token never authorizes an operation.

## Selection shifts

Import SesShift from `types.lsrk` and SesShiftCapture(row, graph_after)
from `shared/shift_capture.lsrk`. Pass the current row allowance and
the two consecutive 16-byte revisions to ses_shift_capture. The file
occupies [file, before). ses_shift_associate stores a graph revision pair
and an optional held reference. ses_shift_revision advances a matching
interned revision and leaves any other revision unchanged.

## Process builders

Import SesCarrying(kind, operation, app, state, result) from
`shared/carrying.lsrk`. ses_carry_new selects the built launcher for
operation zero or a registered launcher otherwise. ses_carry_begin
requests the selected builder once for an app with sources. Pass its
result handle to ses_carry_done. State 2 is ready, 3 is a held error.

## Process starts

Import SesCarrying from `shared/carrying.lsrk` and
SesLaunch(epoch, factory, kind, pending) from `shared/starts.lsrk`.
ses_launch_new retains a successful builder result. ses_launch_start
chooses a fresh executable (1) or registered command factory (2).
It rejects overlapping and repeated generations. ses_launch_finish
clears the pending request for the matching generation only.

## Startup dispatch

Import SesCarriers from `types.lsrk` and
SesStartupChoice(kind, operation, verifier, consumed) from
`shared/app_startup.lsrk`. ses_startup_choice retains a final process
or module choice. ses_startup_take dispatches once. Missing module
registration takes precedence over a missing collection link.

## Module factories

Import SesModuleFactory(kind, callback, app, plan, notice, state, result)
from `shared/module_factory.lsrk`. ses_factory_new selects an inline
worker (0) or registered factory (1). ses_factory_take transfers the
request once. The inline worker already owns the plan. ses_factory_finish
records an ask callback or error for the associated notice link.

## Carrier posts

Import SesAsked from `types.lsrk` and SesPost(kind, operation, current,
pending) from `shared/module_ask.lsrk`. ses_post_new selects a process
(0) or module (1). ses_post_begin takes one exclusive post for a saved
request. ses_post_finish releases it after submission with the matching
epoch and ticket. The mailbox owns the later answer.

## Carrier notices

Import SesNotice(epoch, ticket, tag, payload) from
`shared/module_notice.lsrk`. Use ses_notice_empty for a free cell and
ses_notice_bind to retain the host payload. ses_notice_take consumes
it once, returning 1 for an answer, 2 for a write failure or 3 for
termination. An epoch mismatch preserves the record. Answers also
require their transport key.

## Start counts

Import SesStartCounter(enabled, narrow, value) from
`shared/start_counter.lsrk`. ses_counter_new creates a shared observer
for a 32-bit or 64-bit target. ses_counter_commit increments only on
successful start and wraps at the selected width. ses_counter_read
requires counting to be enabled.

## Work slots

Import SesWork from `types.lsrk` and SesWorkRecord(work, kind,
started_ms, finished_ns, verdict, state) from `shared/work.lsrk`.
ses_work_add follows admission order, with open kind 0 and verify
kind 1. ses_work_finish records one verdict. ses_work_result returns
it for a finish at or before the supplied monotonic deadline. A zero
completion tick is valid.

## Wait senders

Import SesWaitSender(seq, sender, kind, checkpoint, result) from
`shared/wait_sender.lsrk`. ses_sender_new retains the sender and request
sequence. ses_sender_take consumes a sender token for rejection (1),
completion (2) or a missed bound (3). For a queued wait the verdict's
checkpoint wins when present, including a late finish.

## Verification workers

Import SesVerifyCall(verifier, app, flags, depth, states, merge, state,
verdict) from `shared/verifier.lsrk`. ses_verify_call stores the walk
bounds. Bits 0 and 1 retain depth and states presence. ses_verify_take
returns a registered verifier, -1 if unavailable or -2 for a missing
app. ses_verify_return records the unique verdict.

## Open workers

Import SesOpenWorker(task, host, url, directory, state, outcome) from
`shared/open_worker.lsrk`. ses_open_new retains a detached task.
ses_open_stage selects readoption (1) or launch (2). ses_open_return
chooses a completed verdict (3) or panic recovery at a checkpoint (4).
Zero rejects a repeated or incomplete event.

## Cached designs

Import SesSourcePath from `shared/source_path.lsrk` and
SesDesign(path, names, host) from `shared/design.lsrk`.
ses_design_empty creates a vacant cache. ses_design_bind stores the
path with a Forma name index. ses_design_get invalidates the cache for
an expired predecessor or different host. ses_design_clear detaches
the index at a barrier.

## Paint permits

Import SesPermit(generation, state, live) from `shared/permit.lsrk`.
ses_permit_new creates a preparing permit. ses_permit_claim selects
supersession (1) or publication (2) once. ses_permit_superseded checks
a live matching generation. ses_permit_drop invalidates the cell.
The host must serialize access to a shared cell.

## Fault admission

Import SesDoor(ticket, rule, reply, phase, answer) from
`shared/door.lsrk`. ses_door_new creates a request.
ses_door_request calls the named test-delivery operation once, writing
a ticket and reply reference. ses_door_complete returns the selected
rule for admission, its negation for refusal or zero for an invalid
completion.

## Fault hits

Import SesHit from `types.lsrk` and ses_hit_append and ses_hit_next
from `shared/hits.lsrk`. The admitted event number must equal the
next one-based slot. Each reader has its own zero-based observed
count. The output remains unchanged at the end of the hit list.

## Fault errors

Import SesSpan from `types.lsrk` and ses_errors_add and
ses_errors_read from `shared/fault_errors.lsrk`. Retain each rendered
message once. Read by zero-based index. Negative values -1 and -2
signal short output and absent or invalid input respectively.

## Carrier ask counts

Import SesAskCount(value) from `shared/ask_count.lsrk`. Use
ses_asks_new, ses_asks_observe and ses_asks_read under the table lock.
Count only a live unsaved call that bypassed fault delivery with a
carrier present.

## Request body views

Import SesBody from `types.lsrk` and ses_body_view and ses_body_member
from `shared/body_view.lsrk`. Use a completed parser tape with root
offset 7. Scalar tags 0 through 2 have no extent. Tags 3 and 4 carry
a byte extent, with signed scale for 4. Array and object tags 5 and 6
hold a first-child word offset and count. ses_body_member traverses
sibling links with parent validation and zero for absence.

## Request JSON errors

Import SesJsonError from `types.lsrk` and SesBodyError(error, size)
from `shared/body_error.lsrk`. ses_body_error_empty creates an
unpublished result. ses_body_error_store reads the status and byte
count from ses_body_parse. ses_body_error_display copies only the
published bytes. Invalid and unsupported use tags 1 and 2.

## Provenance readers

Import SesLocations from `types.lsrk` and SesReader(snapshot, engine,
locations, serial, method, argument, answer) from
`shared/provenance.lsrk`. ses_reader_new binds one scene.
ses_reader_ask selects a read (1) or location-cache query (2) and
returns zero for no request. ses_reader_result accepts one matching
snapshot and serial, including an absent answer. Methods 1 through 12
follow the trait in order. They are detail, declared, place, mounted,
mounted_at, enclosing_callers, development_locations, plain_mounts,
scene, selection_scene, located and excluded.

## Client refusals

Vendor `shared/client_log.lsrk`. `SesClientLog(count: u64, pages: u32)`
owns the visible prefix of `SesClientPage(first: u64, rows: u32, bytes: u32)`
descriptors. Start with `ses_log_new`. Lend the same word and byte
limits for every page. `ses_log_page` chooses a one-based page for the
next message or zero for insufficient space. After writing the triple
and bytes with `ses_client_record`, call `ses_log_publish` with the old
count. Failure leaves the prefix intact. `ses_log_find` maps a zero-based
ordinal to a one-based page in the high word and local index in the low
word. Zero means absent. Earlier snapshots still bound the visible count.

## Canonical session root

Vendor `shared/root_choice.lsrk` and `types.lsrk`. Import `SesRequest`
and `SesCompletion` directly from the latter. `SesRootCheck(request,
contained)` is terminal when its request has op zero. Pass the lexical
`ses_under_root` result to `ses_root_begin` with a fresh nonzero
serial. A direct hit returns true immediately. A miss requests op 3 on
resource 1. A zero ticket cannot request a lookup. `ses_root_finish`
takes the matching completion and the canonical `ses_under_root`
result. Errors are misses. Stale and repeated completions return false
and leave the state intact.

## exact-image-api projection for engine/core-engine

Vendor **`shared/image_projection.lsrk`** alone. Import
`SesImageProjection`, `SesImageChange`, `ses_image_add`,
`ses_image_find`, `ses_image_measure`, `ses_image_packet` and
`ses_image_changes`. The two records have fixed fields in this order.

| Record | Fields, all u64 |
|---|---|
| SesImageProjection | session, revision, identity, source, dimensions, slot |
| SesImageChange | slot, dimensions |

The projection is a transaction row. The original ImageSize and its
six-word representation belong to engine/api. Keep a fresh
`Arena[SesImageProjection]` and immutable byte pool through acceptance
or discard. Each packed pair puts the first item in the low 32 bits.

1. Call `ses_image_add` with the six engine API words (session,
   revision, node, generation, offset/count, width/height f32 bits),
   the pool and the resolved core slot/generation pair. The row packs
   node/generation as identity. Never substitute the scene generation
   for the slot generation. Append preserves input order and duplicates.
   Failure leaves the prefix intact. Discard a failed batch.
2. Before validation, `ses_image_find` searches by session, node and
   generation from a zero-based start. A one-based hit is the next
   start. Zero means absent. `ses_image_measure` accepts a one-based
   hit and replaces only dimensions when the other five report words
   still match. Begin a fresh arena for a new pool or transaction.
3. `ses_image_packet` accepts the seven-word header and nine scene
   words per input in core-engine projection order. It returns the
   initialized word count or zero on failure. Freeze the inputs and
   pass that prefix and the pool to `ce_image_sizes` or
   `ce_image_sizes_for_scene`. Core-engine validates the UTF-8,
   source match, dimensions, liveness and caption policy.
4. Only on acceptance, call `ses_image_changes` with the same arena,
   header and returned updates. Zero means failure with no writes.
   Otherwise the returned prefix contains slot and exact dimension
   bits, with zero for a clear including signed zero. Submit that
   prefix to `Session.set_intrinsic_sizes` in one turn. Commit the
   retained map only after that turn succeeds.

The consumer tracks 674 lines in `engine/core-engine/src/image_sizes.rs`.
This export contributes zero lines to session coverage.

## Resident engine registry

Import [shared/engine_registry.lsrk](shared/engine_registry.lsrk)
alongside types.lsrk. Keep one SesEngineRegistry per resident. Initialize
it with ses_engine_registry using the actor's current generation and
engine slot and a reusable factory slot. The factory outlives every
attempt. A nonzero resource names a host-owned typed engine and its
Capability, Seen, Event and Reply pools. Never overwrite an occupied
slot. The registry owns slot selection and lifetime. All operations on
one registry are serialized. A zero serial never authorizes a host call.

1. Call ses_engine_make with the new compile input. Dispatch op 48 to
   the registered factory with the current session, generation and odd
   attempt serial. Echo these keys to ses_engine_made. Success returns a
   fresh nonzero resource distinct from live. Failure returns resource
   zero after disposing of any unfinished host object. Retrying gets
   another serial even if the generation did not change.
2. Call ses_engine_lend with the make serial before borrowing the live
   and candidate pools for a journal comparison. Pass canonical byte
   slices and the typed release equality result to ses_engine_compare.
   It consumes that loan. A mismatch persists until the decision. End
   any aborted comparison with equal false. Both pool slots remain
   valid through the comparison.
3. Validate the candidate through ses_resident_rebuild only after
   all loans end and the serial, candidate engine and generation match.
   Include the registry's failed flag in the turn check. Retain the
   candidate on a capacity retry. Call ses_engine_decide once with the
   final replay, URL, release and edit checks, including successful
   resident publication in replay. On failure it returns the candidate
   for disposal. Success advances the generation and returns the old
   live slot. Dispatch op 49 and echo the request keys and retired slot
   to ses_engine_dropped. Keep the slot occupied until acknowledgment.
4. Send ses_state_handle's Post request to ses_engine_post before
   dispatch. Pass the event to the live engine and supply its verdict
   handle and size to ses_engine_posted. Pass the returned nonzero
   serial completion to ses_resident_complete. Hold the typed verdict
   until ses_engine_consumed confirms its serial and handle. The actor
   can then decide whether to Run with ses_resident_run_input. The
   actor serial must increase across rebuilds.

## Started and Handle

Import SesStarted and SesHandle from types.lsrk and the four operations
from [shared/started.lsrk](shared/started.lsrk). A single directory owner
lends an initially empty Arena[SesHandle]. Keep this arena until its
last handle has been joined or released. Never reuse a slot in that arena.

* Call ses_started_publish on successful start_chosen. A new session
  supplies two nonzero references, one to its ordered thread list and
  one to its inbox sender. An attached session supplies two zeros.
  The result has tag 1 and a one-based handle for New, or tag 2 with
  no handle for Attached. A zero tag rejected publication. The caller
  retains both resources on rejection.
* ses_started_status returns 0 for a live New, 2 for Attached and 1
  for an invalid or consumed handle. Use it as the status for driver
  operation 2 while keeping the directory in the completion resource.
* ses_started_inbox borrows the inbox for a live New. Zero means absent.
  Finish any such loan before consuming the handle.
* ses_started_take transfers the thread list and sender and clears the
  row. An invalid or repeated take returns two zeros. For a test run
  join the ordered threads on operation 6 after successful close.
  A failed close skips the join. Release the handle resources on that
  path as well. Attachments never own the session's resources.

## SavedSplice projection for hosting

The host_edits provider defines SesHostLink and SesHostVisit in
[lookup.lsrk](host_edits/lookup.lsrk). Import these from that provider.
SesHostLink.inverse is zero for a forward edit and the one-based index
of the edit it undid otherwise. Use ses_host_link to set the argument
bit only for a forward edit. SesHostVisit.present distinguishes a
missing splice from an ordinary forward splice with both fields zero.
ses_host_argument returns the first matching page slot plus one, zero
for a shadow and -1 to request another page.

## Prepared collection

[shared/prepared.lsrk](shared/prepared.lsrk) defines SesPreparedCollection.
The origin provider lends one arena to the preparing and processing
phases. It retains a compiled collection, app ID string and native Unix
data path under three nonzero handles. Keep both the authored and
default_path flags from validation. Use the preparing epoch for the
whole transfer, including when process startup has a new request epoch.

* ses_prepared_publish moves all three handles together. The returned
  SesAppPlan has tag 1 and source_map zero. A zero plan means the caller
  still owns all three handles. Otherwise return plan as the resource of
  launch operation 5.
* ses_prepared_take consumes that plan once. On launch operation 10 move
  the returned row to the engine factory. On cancellation, missing
  process link or failed startup before transfer, take and release all
  three handles. A stale epoch, wrong plan or duplicate completion
  returns a row with compiled zero and needs no release. After transfer
  the factory owns cleanup even if opening the writer fails.

## Plan and map loans for a suite

[shared/suite_loans.lsrk](shared/suite_loans.lsrk) defines SesSuiteLoan.
A single arena spans the whole test suite. Each ticket is valid only in
that arena. Keep the provider's original Plan and SourceMap immutable.

* ses_suite_save takes an ordinary SesAppPlan and publishes both
  nonzero handles together. The returned ticket belongs to the suite.
  A zero result leaves ownership with the caller. Save only the winner
  of publication in ses_launch_suite. A later candidate stays with its
  creating session.
* ses_suite_clone issues a fresh ticket for a live ticket. Give each
  run its own ticket, including the first run when the suite retains
  the original pair. ses_suite_pair resolves a ticket to both references.
  A zero plan indicates an absent or released loan.
* ses_suite_release consumes one ticket. Call it when a run ends or
  fails, then release the suite's ticket at teardown. The order can
  be reversed with tests in flight. Drop the two provider handles only
  when this call returns a nonzero plan. Retired slots stay vacant.

## Session outcomes for CLI

Vendor [shared/cli_outcome.lsrk](shared/cli_outcome.lsrk) unchanged
beside the six files in [cli/vendor/base](cli/vendor/base), or the
same files from base snapshot 007. Import SesCliOutcome, SesReplayClaim
and SesReplayField directly. This interface serves CLI verify, wait
and the session branch of why. The CLI keeps its XcliSessionReplays,
command grammar and receipt lookup. The session owns the original
result and the offsets used to read it. The CLI's two files account
for 143 external lines and give no session coverage.

1. Initialize once with ses_outcome_new. Call ses_outcome_begin with a
   strictly increasing u64 serial, the nonzero u32 request slot and the
   verb bytes. The return is 1 for verify, 2 for wait, 3 for why or 0
   on refusal. An occupied slot refuses another invocation.
2. Submit the same serial and slot to ses_outcome_store. Supply the
   exact result JSON, UTF-8 terminal text, findings JSON array, existing
   Next JSON array and artifacts JSON array, in that order. A refusal
   can have a null result or a checkpoint result. The producer owns the
   exact-op schema. The reader checks JSON syntax, array shape and UTF-8.
   Lend an editable byte pool as large as their sum, one SesReplayClaim
   row per claim or property and one u32 index per row and per input.
   A why request needs no rows. Status 1 publishes the immutable prefix,
   −1 needs more storage, and −2 rejects mismatched or invalid input.
   Discard scratch on failure. Retry with the retained response.
3. ses_outcome_range returns the exclusive end in the upper 32 bits
   and start in the lower 32 bits for field 0 through 4 in submission
   order. Zero refuses stale, unknown or unpublished reads. A present
   empty text has a nonzero pair. Append the CLI's committed commands
   after the existing Next entries. Leave the other four fields intact.
4. For verify and wait, start with the CLI's six zero cursor words.
   ses_replay_read takes the retained loans and that cursor. Pass its
   count and the first length bytes of dst to xcli_session_step in
   cli/release/session_rows.lsrk. Phases 0 through 3 read the collection
   count, verdict, fact and indexed input. Claims precede properties.
   Missing or nonstring fields yield empty text. Every input keeps its
   ordinal, so one bad input can roll back its whole claim. Length −1
   needs a larger dst and −2 rejects a stale or invalid read. Only the
   CLI advances the cursor, including on an output retry.
5. Call ses_outcome_release once after the last read or to cancel a
   pending request. It invalidates the slot and retains the high serial.
   Keep the same unmodified pool, rows and index until that point.

SesCliOutcome holds serial (u64) then ten u32 values for request,
operation, result_end, text_end, findings_end, next_end, artifacts_end,
claims, properties and used. SesReplayClaim holds verdict and fact
byte offsets, first input index and input count, all u32. SesReplayField
holds count (u32) and length (i64). Every individual buffer and the
combined pool must fit u32. The reader uses base 007's JSON depth limit.
[The CLI comparison](oracle/cli_outcome.json) runs the original Rust
results through the CLI's own K step function with both operations.

## Published dependencies

Copy each named directory under [shared/vendor](shared/vendor) as a
separate set of siblings. Keep names and layouts unchanged. Some of
these providers have different files named types.lsrk. Give each its
own import root. [The staging script](oracle/providers.py) reproduces
the copies, including generated modules. All indices and byte loans
expire with the capture unless the provider explicitly transfers them.

| Directory | Import and use |
|---|---|
| contract_cli | Source uses CliSourceUnit and CliSourceTable from source_table.lsrk with shared.lsrk. Allocate a table, append in load order, then use cli_source_find and cli_source_unit. cli_source_relocate validates the entire prefix and cli_source_resolve fills diagnostic paths. Source ID zero is valid. The absent ID is 4294967295. |
| syntax | File, Node, Attr, Expr and Span use document.lsrk, source.lsrk and grammar.lsrk. cs_source_read and cs_source_normalize need different generations. Status 4 leaves the lease empty. Use calls.lsrk for ambiguous calls, equality.lsrk for cleared-file or expression comparison, locations.lsrk and writes.lsrk for ordered span keys. guard.lsrk and guard_kernel.lsrk read route predicates on the same revision. |
| style | api.lsrk supplies KsStyleValue and KsStyleLink. Give ks_style_validate the StyleId, resolved value, source bytes, motion link and 1,305 f64 scratch elements. Use ks_style_css on a successful link. Status 9 requests another codec. |
| plan | records.lsrk holds PlanCode, PlanInstruction, PlanReader, PlanError and PlanCodeError. plan.lsrk opens one Plan and supplies plan_code_checked, plan_code_cursor, plan_code_next and plan_code_failed. tables.lsrk and rows.lsrk lend a PlanComponentUsesRow by zero-based ComponentUsesId. Retain order, parent and arm independently. plan_code_derives supplies five words per derive. |
| diag | diagnostic.lsrk supplies Diagnostic, DiagnosticText and DiagnosticRange. Construct with diagnostic_new, install with diagnostic_put and retain one UTF-8 pool through diagnostic_render. An absent offset is 4294967295. Range coordinates are u64. Command arguments use length-prefixed UTF-8. |
| lower | Use role_store.lsrk with role_ops.lsrk for cl_roles_words, cl_roles_add, cl_roles_find and cl_roles_read. For a Forma theme use theme.lsrk, types.lsrk, forma_types.lsrk, pool.lsrk, text.lsrk and checksum.lsrk. Keep the two consumers in separate modules. Intern the role and tuple values in the same generation. |
| engine | Use types.lsrk and shell.lsrk for CeEngine and CeLifecycle. ce_shell_retire returns the session whose release is pending. In views.lsrk retain each CeMountedView with its tokens, collection links, active regions and snapshot text. View IDs are one-based. A missing list differs from a mounted empty list. |
