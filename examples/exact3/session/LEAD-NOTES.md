# Session integration

## All groups

Use compiler 3214567e and the original 49 records in [types.lsrk](types.lsrk).
The lead owns [shared](shared) and the crate entry points. Editing
is complete at rung 2. All 17 other groups have writer directories.
Keep each group's coverage, evidence and adapter in its own directory.
Use the named sections below for the pending replacements. The lead
runs independent copies of these groups for combined evidence.
[EXPORTS.md](EXPORTS.md) lists the fixed layouts, named operations and
module paths. [NEEDS.md](NEEDS.md) lists the APIs for other crate owners.
Session consumers live in shared/tests. The seven imported providers
have separate clients in oracle/test_providers.py. Retain
the exact import name. For nested fields, import the inner records too.

[SEAMS.tsv](SEAMS.tsv) lists 63 interfaces by affected Rust lines.
An adopted interface has a caller. Change coverage only after a real
caller passes the file's tests and both bypass checks. The group notes
below identify those callers or describe what to replace. Run the group
check, then the joined and k-only targets when adopting an import.
Record requests under For the lead in the group's NOTES.md.

## Handoff for the seven published dependencies

Use [the import table](EXPORTS.md#published-dependencies) and
[shared/vendor](shared/vendor). Keep the directory roots separate.
The executable examples are in [oracle/loans](oracle/loans). Run
`./check.sh providers` to compare all copies with their owners and
check each consumer.

* Sources, editing and waits can use contract_cli/source_table.lsrk
  for ordered path, origin, UTF-8 bytes and diagnostic offsets.
  Convert a ranked path to the zero-based source ID once. Keep the
  original entry name for an overlay. In syntax/source.lsrk, replace
  the raw and normalized file containers with distinct CsAstLease
  generations. Use document.lsrk and calls.lsrk for node and argument
  lookup, locations.lsrk and writes.lsrk for ordered writes and
  guard.lsrk for predicate resources. equality.lsrk keeps coordinates.
  See NEEDS.md for unsupported grammar and live compilation.
* Editing can replace the instruction reader and use records with
  plan/plan.lsrk and plan/tables.lsrk. Import records.lsrk and rows.lsrk
  too. Check plan_code_failed after exhaustion. The 77 instruction
  vectors include malformed bytecode. Store the snapshot with the
  ordinal, definition, arguments and parent. Jobs and editing can
  keep Forma names in lower/role_store.lsrk and the theme in
  lower/pool.lsrk. Stage role_ops.lsrk separately from text.lsrk.
* Jobs and editing can validate resolved values with style/api.lsrk.
  Status 9 needs another codec. The generator currently stops at
  `AssertionError: storage`. Use the checked owner bundle shipped by
  contract/lower/collections until the style storage ledger lands.
* Resident, sources and editing can use engine/shell.lsrk for pending
  retirement and engine/views.lsrk for mounted snapshot rows. Retain
  one generation through the last location or target lookup. Caller
  places, selection mounts and exclusions still need a live provider.
* Editing and jobs can construct the simple diagnostic, range,
  related note and command fix in diag/diagnostic.lsrk. Keep the
  UTF-8 pool alive until the last render. Jobs still needs multiple
  related ranges, consequences and file fixes for handles.rs.

The CLI release writer can use [the outcome protocol](EXPORTS.md#session-outcomes-for-cli)
to replace result traversal in verify.rs and build_why.rs. Keep
xcli_session_step in the CLI and release the session slot after the
last read. The live producer must supply all five outcome fields.

Checks and the lead both stage the current 3,790-byte test_steps.lsrk.
Transport imports client_log.lsrk and root_choice.lsrk. Hosting supplies
host_receive and host_problem to the join. The lead reads
transport_k/evidence.json after each run and stages shared/ for carriers,
resident and transport, along with registry_join.lsrk for resident.

## Commands and origin

The commands writer owns [commands/](commands/). The lead retained
its earlier client and settlement comparisons under [cli/](cli/).
The joined library exposes the writer's ses_cli_* symbols and gives
the earlier implementation the ses_lead_cli_* prefix. The replay runs
both sets of cases. The adapter installer applies both sets of changes
to a scratch Rust tree. Coverage comes only from commands/coverage.csv.

For the oracle-only ses_origin_sentence, use ses_cli_edits_not_saved
from cli/close.lsrk in isolation or ses_lead_cli_edits_not_saved in the
combined library. The argument names and signed result are identical.
See [the lead comparison](cli/README.md) for staging
and the additional reply and close warnings. The five original inputs
in origin_tests/closed.rs run directly through the command replay.
Use base snapshot 007 and the exact-diag shared diagnostic record.
Only the caller in origin can retire its local test helper.

## editing

The 133 lines of session/src/edit_stage.rs now have complete rung 2
coverage. The caller in editing/storage.lsrk stores the image and
supplies the writer and lease names. The staging state machine in
editing/stage.lsrk owns requests and cleanup. The other 1,959
lines in edit.rs and edit_component.rs also reached rung 2. Compare
the linked return records in editing/evidence.json.

Import SesSourcePath from shared/source_path.lsrk and SesStaged from
shared/staged.lsrk. ses_staged_new, ses_staged_size and ses_staged_store
replace Staged's PathBuf and String fields in session/src/edit_stage.rs.
Use ses_path_temporary for the exact extension rule. The writer projects
the K bytes into Path and the K requests into filesystem and lease calls.
The same storage can hold Edit.path and the path keys in SourceFiles
for session/src/edit.rs and session/src/edit_component.rs. Both still
need their checked compiler views and the target indexes.

The source index can hold the path half of SourceFiles for edit.rs
and edit_component.rs. Call ses_index_same on path bytes when normalizing
dot components. Keep the Contract file handle at the same rank.

Import SesSourceFile, ses_files_bind, ses_files_find and ses_files_tree
from shared/source_files.lsrk. In edit.rs and edit_component.rs replace
SourceFiles' map values with an arena of bindings after assigning the
path ranks. Store the source range and the Contract parser's tree handle
at each rank. Never borrow that handle after releasing the capture.
The typed parser and diagnostics still require the Contract APIs.

Editing now imports SesCompiled, SesMappedNode
and ses_compiled_new, ses_compiled_bind and ses_compiled_next from
shared/compiled.lsrk. The nodes_at scan uses a capture-local
mapping in node order. The returned row identifies the
node index. Drop the mapping with the capture. Plan instructions and
the Contract source map must come from their existing owners.

Editing's choice.lsrk uses SesAuthoredTarget and the shared target
arena to resolve the literal and computed buckets. K requests one
public name per location in the selected diagnostic. It preserves
the source order of that bucket. A single literal plus a possible
computed match is unresolved. The original source borrows, span
handles and component arguments remain with the projection.

Editing now imports SesSlotText,
ses_slot_begin, ses_slot_value and ses_slot_excludes from
shared/slots.lsrk. Pass declared only for a matched state in a reached
file. Supply the entire enum or the single string initializer before
running excludes_id. Discard an unfinished domain on failed allocation.
Use the Plan provider for writes and bytecode.

Editing now uses shared/calls.lsrk and shared/visit.lsrk. The capture
passes one row per walked node, then ses_call_save and ses_call_key
preserve each use with its one-based node ordinal and argument count.
ses_calls_count counts every use before deduplication. The bridge
discharges exactly that many callbacks and supplies the source loans
for the winning ordinal. The caller owns the borrow for the life of
the graph. See editing/capture.lsrk and editing/oracle/adapter/calls.rs.

For edit.rs and edit_component.rs use SesRefusal from types.lsrk and
SesRefusalText, ses_refusal_empty, ses_refusal_write, ses_refusal_matches
and ses_refusal_rule from shared/refusal.lsrk. Replace the enum message
payload, its range presence check and diagnostic rule selection.
Pass a range handle only for TargetAt or Expectation. Delegate the
actual diagnostic and fix to exact-diag.

For Edit in edit.rs and edit_stage.rs import SesEdit from types.lsrk
and SesCandidate, ses_candidate_store, ses_candidate_entry and
ses_candidate_was from shared/candidate.lsrk. Keep the candidate loan
until the diff and source snapshot have been released. Feed the two
stored byte ranges to ses_staged_store for an independent writer image.
Keep the diagnostic span and argument replacement separate from the cut.

For SelectedSite in edit.rs import SesSite from types.lsrk and
ses_site_capture, ses_site_revalidate and ses_site_latest from
shared/selected.lsrk. Intern references in the same source capture.
Use nonzero references even for a present raw use ID of zero.
The host validates the mounted identity and supplies the source revision.
An identity with no caller must override a current instance caller.

Replace StyleTarget::from and the place/revision check in edit.rs
with ses_style_named, ses_style_select and ses_style_current from
shared/style_target.lsrk. Import SesStyleTarget and SesSite directly.
Hold the same snapshot with every reference through locate_in_with.
Use zero only for an absent option, including the expectation.

For Targets::only in edit.rs call ses_name_display on raw path bytes
in apply and ses_name_public on the captured name in locate_in_with.
Both come from shared/target_name.lsrk. Format each at-location in
the order obtained from ses_targets_next. The graph spelling is required
for the capture variant.

For compile in edit.rs use ses_compile_plain for check_target and
ses_compile_mapped for mapped_with_design from shared/compile_request.lsrk.
These calls select the two named operations and prepare the final overlays
at the original entry. Hand the request to Contract, including omissions
for the mapped operation. Its compiler and diagnostics are still needed.

For the written attribute lookup in argument_edit in edit_component.rs,
import ses_edit_written from editing/attribute.lsrk. Place
editing/vendor/contract/syntax/shared/document.lsrk and
shared/source_files.lsrk alongside it. Use a unique nonzero syntax
generation as the tree handle. Lend the same entries, links, cells
and text tables to the lookup. It returns an original attribute ID
or 0xffffffff. Read the expression through cs_attr_read on that lease.
Retain traversal order when trying another element. The full parser,
compiler map and alias checks are still external.

## sources

The ranked path changes below are in use. See sources/paths.lsrk
and sources/oracle/adapter. The graph and publication still require
the external owners, so authored.rs and provenance.rs remain partial.

For session/src/authored.rs import SesSourcePath, ses_path_new,
ses_path_store and ses_path_matches from shared/source_path.lsrk.
Replace the adapter's Vec<PathBuf> with ranges over one byte loan.
Preserve rank order and use a canonical name for equality by identity.
File discovery and selection projections still need the owners in NEEDS.md.

Use SesSourceIndex and ses_index_store from shared/source_index.lsrk
with SesSourcePath rows. Replace the path vector insertion in authored.rs
with a store at the zero-based rank (offset - 2) / 7 from a successful
ses_sources_accept. An unchanged row count means replacement. Replace name_at's
linear search over Rust PathBuf values with ses_index_find. It returns
a one-based rank. A later store invalidates all borrowed path slices.

For Shift in authored.rs import SesShift from types.lsrk and
SesShiftCapture, ses_shift_capture, ses_shift_associate and
ses_shift_revision from shared/shift_capture.lsrk. Store the bytes and
signed delta from ses_shift_new in the same capture. Intern both graph
revisions together and keep the held host identity through revert.
Pass captured ranges to ses_shift_apply. Host identity assembly remains
in NEEDS.md.

For Provenance in provenance.rs use SesReader, ses_reader_new,
ses_reader_ask and ses_reader_result from shared/provenance.lsrk.
Keep SesLocations from types.lsrk with the matching engine snapshot.
Use ses_provenance_request to distinguish missing column from column
zero and ses_provenance_callers before returning an enclosing chain.
The engine must lend the snapshot and actual result objects.

## archive

For Abandoned in abandoned.rs use SesAbandoned from types.lsrk and
SesArchivePages, SesArchivePage, ses_pages_begin, ses_pages_extend
and ses_pages_address from shared/abandoned.lsrk. On the wide and foreign
routes of ses_archive_receive, retain the two positional tape channels
in pages and index each through K. Keep the compact spill header on the
wide route. The session API still needs to project a paged Requested and
the engine must lend the capability. No local redeclaration is needed.

For AbandonedStore.borrows in abandoned.rs use SesArchiveBorrow and
ses_borrow_empty, ses_borrow_replace, ses_borrow_lookup and
ses_borrow_retire from shared/borrows.lsrk with the one-based RAM slot.
Keep a record per slot on the original lock. Spill the displaced entry
before recycling its pages. A borrowed Rust projection must still live
until the next exclusive write. The session API owns that projection.

For SpillHandle in abandoned.rs use SesSpillHandle, ses_spill_empty,
ses_spill_bind, ses_spill_directory and ses_spill_release from
shared/spill_handle.lsrk. Keep SesSourcePath from shared/source_path.lsrk
and the path loan with the resident. Use the existing ses_archive_close
sequence. Keep the token through END and release on operation 15,
after cleanup of both segments. The OS descriptor stays with the host.

## carriers

The parent-only thread flag has landed at e8e8008207. Keep inherited
RUST_TEST_THREADS unset for children and compare complete unfiltered
failure lists separately from the child summaries.

At 549c1a092f the saved capability and source bytes have moved to
ses_carrier_save and ses_carrier_take in channel.lsrk. Keep SesCapability
as the sole published layout. Extract before reusing a freed slot and
under the same mailbox lock. The transport key and journal ticket are
independent. No layout change is needed. The opaque reply and shared
start counter are separate from that saved map.

For Carrying in carried.rs import SesCarrying, ses_carry_new,
ses_carry_begin and ses_carry_done from shared/carrying.lsrk. Replace
the builder closure with the selected tag and operation handle.
Use ses_built_carrier in startup.lsrk for a built request. Keep the
result even on failure. Only the engine or registered host performs
the build. An absent app source must issue no request.

For Starts in carried.rs import SesLaunch, ses_launch_new,
ses_launch_start and ses_launch_finish from shared/starts.lsrk.
On a start request from ses_carrier_ask, dispatch one fresh command
for the issued epoch. Complete the matching epoch before passing
the outcome to ses_carrier_started. Do not retry the same epoch.

For AppStartup in carried.rs import SesStartupChoice,
ses_startup_choice and ses_startup_take from shared/app_startup.lsrk.
Pass the final result of ses_carrier_select, or 2 for the fixed process
selector. Consume the selected operation with its verifier before
entering the ordinary or collection startup. Only deliver ready once.

For ModuleFactory in carried.rs use SesModuleFactory, ses_factory_new,
ses_factory_take and ses_factory_finish from shared/module_factory.lsrk.
Consume the registration before invoking a host. Retain the encoded plan
for a registered worker. The inline worker receives an empty plan.
Route the result to the same notice link on both outcomes.

For post and ModuleAsk in carried.rs import SesPost, ses_post_new,
ses_post_begin and ses_post_finish from shared/module_ask.lsrk.
Supply a SesAsked from types.lsrk after saving the capability. Module
posts carry epoch zero. Complete the mutable callback on return from
submission. Leave answer matching to ses_carrier_put.

For ModuleNotice in carried.rs import SesNotice, ses_notice_empty,
ses_notice_bind and ses_notice_take from shared/module_notice.lsrk.
Use the cell selected by ses_carrier_put while holding the inbox lock.
Discard the payload reference on cancellation or reset. Queue admission
and wake coalescing stay in channel.lsrk and wake.lsrk.

For CarrierStarts in carried.rs use SesStartCounter, ses_counter_new,
ses_counter_commit and ses_counter_read from shared/start_counter.lsrk.
Store a single cell per observer shared by all clones. Serialize updates
under the host lock. Commit on a successful process start only.
Use narrow on wasm32. The channel lifetime count is separate.

## jobs

The lead reserved this group at b6a8643bd7. Host edits and launch
can use the [worker and ingress calls](jobs/README.md). A ticket is
one-based, remains valid through the worker's completion and belongs
to one session. The actor must finish each wait scan before admitting
another wait. Compare resolved token spans on the same standalone
design path. The frozen SesWork and SesPaint layouts are unchanged.

For session/src/paint_requests.rs use the same path range in the design
snapshot. Import SesSourcePath, ses_path_new and ses_path_store from
shared/source_path.lsrk. Keep the exact bytes with the resolved name
index until a barrier. Record conversion and Forma roles are separate
dependencies. No change to a previously published record is needed.

For Work in handles.rs import SesWorkRecord, ses_work_add,
ses_work_finish and ses_work_result from shared/work.lsrk with SesWork
from types.lsrk. Allocate a row at the ticket from ses_handle_start.
Keep the directory and metadata handles until close. The finish flag
distinguishes an actual zero instant from a running worker. Use
OpenVerdict from exact-session-api for the returned handle.

For Wait.tell in handles.rs import SesWaitSender, ses_sender_new and
ses_sender_take from shared/wait_sender.lsrk. Store one row per parked
request. On immediate rejection or a terminal ses_handle_wake decision,
take the sender before the host send. Do not retry a disconnected
receiver. Compact the parallel rows with the existing wait table.

For Verifier in handles.rs use SesVerifyCall, ses_verify_call,
ses_verify_take and ses_verify_return from shared/verifier.lsrk.
Preserve Some(0) with the presence bits. Check the absent verifier
before the app. Launch only after the stage write succeeds. Give the
registered verifier the app and bounds without any session checkpoint.

For Worker.open in handles.rs use SesOpenWorker, ses_open_new,
ses_open_stage and ses_open_return from shared/open_worker.lsrk.
Use the stage write result before issuing an open. Keep the task
through the completion. For a panic pass the checkpoint to the
diagnostic builder. The host still performs the thread operation,
panic capture and message send.

For Queue.design in paint_requests.rs import SesDesign,
ses_design_empty, ses_design_bind, ses_design_get and ses_design_clear
from shared/design.lsrk and SesSourcePath from shared/source_path.lsrk.
Pair the path bytes with the Forma index from forma_edit_names. Use
forma_edit_resolve only on that capture. Release its owner on a cache
miss, a style request or a barrier. The role table remains in NEEDS.md.

For Permit in paint_requests.rs import SesPermit, ses_permit_new,
ses_permit_claim, ses_permit_superseded and ses_permit_drop from
shared/permit.lsrk. Replace the weak reference with a checked generation
in the predecessor. Serialize the entire claim including the state
write. An ordinary load followed by a store is insufficient. A published
request cannot be revoked.

## checks

For Table.deliver in test_faults.rs use SesDoor, ses_door_new,
ses_door_request and ses_door_complete from shared/door.lsrk.
Keep the table lock. Send the two request words to state.test_delivery
for both calls and fetches. Invoke ses_fault_finish exactly once on a
nonzero completion. Spend credit only when the rule is positive.

For Hit in test_faults.rs use SesHit from types.lsrk and
ses_hit_append and ses_hit_next from shared/hits.lsrk. Append only
on the positive event from ses_fault_finish. Keep work and reply
references together for the test driver. Read new hits with the
driver's observed count before handing off the whole arena.

For Table.errors in test_faults.rs use SesSpan, ses_errors_add and
ses_errors_read from types.lsrk and shared/fault_errors.lsrk. Append
the output from ses_fault_error before releasing the rule. The driver
drains these errors after unmet rules and before the final refusal.

For Table.carrier_asks in test_faults.rs use SesAskCount, ses_asks_new,
ses_asks_observe and ses_asks_read from shared/ask_count.lsrk.
Pass the actual carrier presence on the live fallback path from
lib.rs. Read the total with the final hits and errors.

For Body in request_json.rs use SesBody from types.lsrk and
ses_body_view and ses_body_member from shared/body_view.lsrk.
Retain the completed parser tape and data from ses_body_parse. Walk
children without building another Rust value tree for K consumers.
Preserve the original packet for ses_body_equal. Oversized public
input and the public Rust enum still need separate projections.

For Error in request_json.rs use SesJsonError from types.lsrk and
SesBodyError, ses_body_error_empty, ses_body_error_store and
ses_body_error_display from shared/body_error.lsrk. Only store error
statuses. Retry an insufficient storage request before exposing an
error. Keep the published prefix verbatim for Display.

## waits

The Contract compiler for session/src/condition.rs and the Until
representation belong to other crates. See NEEDS.md. Keep the existing
SesObservation and SesRevisions descriptors. The iOS wait case needs
a dedicated simulator. There is no session-owned missing type for it.

## Earlier coordination notes

### Coordinator merge 3b5476346

No group requests in this merge. The checks and sources providers
build together on native64 and wasm32. Both sets of Rust projections
use the same archive. The pinned checkout case passed. The stock
session and verifier failures remain unchanged with the joined adapter.
The [source interface](sources/README.md) describes the retry and
publication rules for shifts and source loans.

### Third fetch on update 4

The remote tip was still 3b5476346. There were no published requests.
The joined build covers snapshot replacement and contract ordering,
manifest names, unique-use checks and literal anchors. The adapter now
keeps physical paths alongside the byte and row loans. Group code must
not keep row offsets across an edit.

### archive

Accepted at 49a000de2. Use the existing SesCapability and carry
generation presence separately. No sentinel is reserved for a ticket
or generation. The shared kind ordinals are OneShot 0, Subscription 1,
Durable Idempotent 2 and Durable Unknown 3. Add one only for the
holder-key byte. The combined build imports types.lsrk once. Archive
filters, ring and spill built with the other groups on both targets.

### waits

The revision projection joined on both targets at 49a000de2. The
combined build treats vendor/base entries in sources.order as imported
providers. Keep number.lsrk and fields.lsrk byte-identical to snapshot
006 while it is the current snapshot. No shared layout change.

### carriers

Only README.md and coverage.csv landed at 49a000de2. There is no K
implementation or check.sh to run in that revision. Please include
the implementation, source order if needed, executable check and
its evidence in the next runnable slice. The aggregate records the
interface and keeps all coverage at zero meanwhile.

### editing

The lead reserved this row after fetching 49a000de2. Use the frozen
SesEdit for edit handles. The writer protocol and byte range interfaces
are in [editing](editing/README.md). Neither the held file nor the
private continuation can be reused after commit or cancellation.

### Coordinator merge 74a884c05

No shared layout changes requested. The root check runs every published
implementation in GROUPS.tsv order. The joined suite includes all six
sets of frozen cases. Use the exact browser package from the workspace
or existing local Bun cache when available. Do not fetch it.

#### archive

Keep the Studio member table once in the joined module. The retained
loan and pool follow the protocol in archive/NOTES.md. Grow only the
nonzero requests, preserving contents. Project a displaced chain before
another retain, and invalidate borrowed views across a suspension. The
root adapter uses the group's store and value projections over the same
ses_bindings archive as checks, sources and editing.

#### waits

Keep SesRevisions, SesObservation and the existing request and completion
fields. One ticket lasts through a matched receive. Publish the names
and augmented plan only together. The Plan reader requires base_validate
in its module for certify no_alloc. The shared assembly deduplicates
syntax and the base snapshot. The evaluator, route and codec images
remain separate in the group's own check.

#### carriers

The runnable slice supersedes the earlier interface-only entry. Keep
the mailbox storage private to a generation and invoke callbacks after
unlocking. Preserve the timeout from the repeated answers test in both
the stock and adapted controls. Its partial coverage remains at rung 1.

### Reproductions at 74a884c05

#### archive

Your evidence.json reports 103 tests and 15 seeded rejections. The
current suite ran 109 tests on all four arms and rejected 20 seeded
changes. Please regenerate the report with the current pool and codec
vectors. Keep the Cargo target's parent short enough for Unix sockets.
The lead runs the group with a resolved target inside the lane cache.

#### waits

The published portable test count is 135. The current native, sanitizer,
Pilot and wasm32 runs all passed 140 tests. The mutation run refused
198 of 200 changes, with exactly the two documented survivors. Please
regenerate evidence.json from these sources and keep the unfiltered
Rust failures visible.

### Coordinator merge 0b618a2e6

All 49 records still cross module boundaries on update 5. There are
no new type requests. All six groups passed the joined 872 cases on
native, ASan/UBSan, Pilot and wasm32. Regenerate reports at 91ed8193
when next publishing. Use the Lean checker from the same environment.

#### archive

The published report now has 109 cases and 20 targeted rejections.
This closes the earlier count discrepancy. The independent stock and
adapted sessions each reported 432 passed, 11 failed and 73 ignored
in the short-path run. The host-engine suite passed 14 on each.

#### waits

The current 140 cases agree with the updated portable report. Preserve
the comparison against the stock failures while updating Lean counts.

#### carriers

The added traces bring the portable suite to 21 tests. In
oracle/adapter/integration.py the counts function sums every libtest
summary, including filtered children. The relative-app child prints
one pass and the named-host child prints one failure. Count only
summaries with zero filtered out for unfiltered packages, preserving
the separate hourly and caltrain results. See checks/oracle/counts.py.

### Coordinator merge 513a16a27

The compiler crates now match 91ed8193. No shared layout changes.

#### carriers

The lead reads vendor/base/text.lsrk from sources.order and checks
it against the other providers. The joined suite calls replay from
oracle/render.py, including the diagnostic loan boundaries. The joined
Pilot budget is 300,000,000 to cover archive churn as well as both
carrier streams. The unmatched-answer hook stays in the test overlay.
The control now uses the same cached browser as checks, waits and
archive. Preserve the skipped-call results in the published evidence.

### Carrier integration at 513a16a27

#### carriers

Please remove RUST_TEST_THREADS=1 from oracle/adapter/integration.py.
Use `-- --test-threads=1` on the unfiltered Cargo tests to serialize
only the parent harness. Keep the existing ignored case selections.
The child output in three close tests begins with the test name
followed by `... close write`, while session/src/close_tests.rs at
211 expects a line starting with `close write`. The two notebook
cases at 264 and 276 fail with `the first launch said nothing saved:
Timeout` after waiting for a line starting with the save marker.

Stock session reports 427 passes, 16 failures and 73 ignored after
removing four passing and one failing filtered child. Your parser
reports 431 passes and 17 failures. Running the same two whole stock
targets with the parent flag alone restored all five cases. See
[the direct check](oracle/runs/stock_children.json). Count only full
targets for the package comparison, keeping all failure output.

#### carriers on Linux

The first Exact3 JS carrier control reported `missing bin/esbuild`
under the default Exact cache. The cached Linux packages here match
the two versions in js/ts-build/src/lib.rs. The lead supplies
EXACT_TS_TOOLS_DIR for your check through scratch links after checking
the native package names and versions. Preserve an explicitly configured
value. Include that setting in your reproducibility notes.

### Coordinator merge 7ed7c602af

No layout changes. The host launch provider changed outside the revision
functions. The matching copy now passes the lead's byte check.

#### archive

Keep one shared SesCapability and carry presence independently. The
new routing contract is accepted. Measure in u64 before creating any
loan. Preserve the typed slot for either nonzero route, including the
displaced value until spill. A pending 0xfffffffe needs a projected
value. A pending 0xffffffff needs the compact line with an absent
Requested. Keep both out of the block number space.

#### carriers

Use the zero-argument renderer. The joined suite includes all 24 cases.
Keep the launch completion scoped to a single invocation. The longer
channel lifetime still owns the inbox. The lead supplies the pinned
TypeScript tools via existing cache entries. On this Rust pin, the
hostless test at engine/js-carrier/tests/hostless_ibex.rs line 1122
constructs a path to ../../runner that is absent from the reference.
Keep this failure visible on each path.

#### waits

No new shared declaration is needed. The joined replay includes the
new boundaries. Keep the 14 independent audit mutations and Rust
substitution probes in the group's own check.

#### carriers with the cached TypeScript tools

The 513a16a27 comparison showed equal counts but unequal failures.
Stock and linked JS carrier suites each passed 52 and failed two.
Both lacked ../../runner. Only stock failed
`carrier_work_is_one_build_and_one_runtime_per_login` at account_ibex.rs
line 319 with empty text instead of signed-out. Only the linked module
failed `the_module_only_entry_runs_without_writer_symbols` at
module_only.rs line 116 with 1,035 writer-backed symbols instead of
zero. Keep the module-only path independent of the collection writer,
and compare the complete failure names. The 7ed7c602af adapter
needs its own run. Do not waive this link assertion.

### Coordinator merge b6a8643bd7

Compiler 335a4d45 passes all 49 shared record round trips, including
the Rust ABI. The layouts remain frozen. Import any new nested record
and its inner types directly from the defining module. Both nested
public records and scalar boolean fields now build on native and
wasm32. Keep flags numeric where rows travel in a slice. The shared
base closure is still needed for Plan's no_alloc certification.

#### archive

Your 120 portable cases and both oversized routes passed on the new
compiler. All 24 missing bindings were caught. The missing close call
left an exact-abandoned directory even though the test exited zero.
Keep the leak check. The initial isolated group did not see the helper
that reports the browser, though I verified the actual 1.65.2
workspace link. The lead now stages the helper next to your group.

#### checks

Slot zero at arm requests a K-managed payload. Save the word and
body, then append header pairs under the same exclusive borrow.
Drain any diagnostic before returning the retired slot to the K free
list. Do not retain a byte view past that release.

#### carriers on 335a4d45

The launch and inline slice passed all 19 public observations on the
lead's rerun. Both JavaScript paths now pass the module-only symbol
assertion and the account runtime assertion. Keep both tests. Each
failed only the collection launcher at hostless_ibex.rs line 1143 on
the missing runner. Stock and linked both failed defaultLocation at
calls_tests.rs line 343 and station-name at calls_cli.rs line 145.

The parent-only concurrency change is still needed. The unfiltered
runs each reported 431 passes and 17 failures in your parser, including
four passing and one failing filtered child. The whole-target totals
are 427 and 16. The two supplementary runs again restored all three
close and two notebook cases. Keep the 11 independent stock failures.

## transport

For `Line.refused` in `session/src/client.rs` (180 lines), replace
the growable Rust refusal directory with `shared/client_log.lsrk`.
Retain each page's existing triples and message bytes, growing the page
directory when needed. Use `ses_log_page` before `ses_client_record`
and `ses_log_publish` only after a successful write. Enumerate the
captured prefix through `ses_log_find`. Keep the row partial until its
adapter consumes the K directory and the remaining conditions pass.

## transport

For `under_session_root.canonical` in `session/src/directories.rs`
(72 lines), replace the Rust short circuit in
`transport/oracle/adapter/directories.rs` with `ses_root_begin` and
`ses_root_finish` from `shared/root_choice.lsrk`. Use the existing
`ses_under_root` component comparisons in K. Perform canonicalization
only on the pending request, with its ticket. A failed operation
consumes the request and ignores the comparison. Return the terminal
`contained` bit.

## engine/core-engine

For the `exact-image-api` request in projection, copy
`shared/image_projection.lsrk` unchanged. The slot is a resolved
core SlotId packed as generation above index. Keep it separate from
the image node and its displayed generation. Use `ses_image_add` for
each engine API report, including stale reports. Feed `ses_image_packet`
to the existing `ce_image_sizes` path. On acceptance,
`ses_image_changes` gives the ordered input to the single
`set_intrinsic_sizes` turn. Call the retained map's commit only on
success. See [EXPORTS.md](EXPORTS.md) for the layouts and
[the consumer test](oracle/image_projection.lsrk) for both scene
paths. The engine owns its projection reader and live map. The
core-plan owner still supplies the layout turn.

## Joining the December 16 group imports

The joined library now includes selection, history, resident, host_edits,
hosting, origin, launch, driver, inspect and commands. All 18 groups have a
K implementation. The root tests include both history
cross-group probes. The history reader must use the committed prefix of
resident's turn and call tables, borrowing mount, release and held rows
until it returns its action. Resident retains publication and retirement.
Selection must check the prefix and full identity before returning a hit
to resident. Use the continuation for another candidate on a miss.

The host writer and the launch driver both export ses_host_complete.
The root stages the launch version as ses_host_launch_complete and
renames its stale-completion test in the same pass. Hosting should use
that spelling when updating its own adapter.

Origin receives fully resolved paths. The old two-argument ses_under_root
call in policy.lsrk now needs transport's scan with two final pages.
See oracle/resolved_root.lsrk for the call with no remaining retry.
This helper is active in the joined source while origin adopts the new
signature.

The first inspect merge includes oracle/vectors.rs but lacks its capture.
The lead built inspect with the group's stage function and --release
--lean --emit-abi, used oracle/reference.py extract on the pinned tree
and linked the unchanged vectors.rs against the release dependency set
of exact-session. The 86 emitted records are in
oracle/runs/inspect-vectors.jsonl. The same binary passed one million
generated target comparisons. Use the group's vectors as soon as its
own capture lands. The root checks the studio board provider against
archive and includes it once.

## Repeatable engine creation for resident

[EngineRegistry](shared/engine_registry.lsrk) is available for state.rs.
Stage it beside types.lsrk. The factory can be invoked repeatedly.
Each make has its own serial, even across a refused replay. A disposal
acknowledgment is required before reusing a slot. The Post completion
lends its typed verdict until the caller consumes it. See
[the registry protocol](EXPORTS.md#resident-engine-registry) for request
fields, release ordering and the two operations in the factory namespace.
The standalone consumer exercises both commit and rollback. It rejected
28 of 28 sampled faults. This publishes the shared interface. The live
State adapter still needs the repeatable Rust host closure and typed pools.

[registry_join.lsrk](registry_join.lsrk) now supplies ses_registry_rebuild
when resident is in the combined library. This is the single publication
call described in step three of the registry protocol. Code 1 keeps the
candidate during a reset buffer retry. A stale key, active loan or actor
mismatch returns 2 before publication. Initialize the release output to
an empty request and dispatch only a nonzero serial. The joined test
passes an actual Post verdict through ses_resident_complete, refuses a
changed release and then accepts a fresh replay after a capacity retry.

## Driver launch outcome

[shared/started.lsrk](shared/started.lsrk) supplies the result of driver
operation 2. Keep the requested directory. ses_started_status returns 0
for New, 2 for Attached and 1 for an invalid or consumed row. New lends
the inbox until close. Use ses_started_take once to release both resources
after close and join only after successful close. The launch lane owns
the handle arena and publishes a result with ses_started_publish.

## Hosting saved edits

Use [host_edits/lookup.lsrk](host_edits/lookup.lsrk) for SavedSplice.
The host_edits installer replaces both private fields with SesHostLink.
Use the same loan as host_edits/oracle/adapter/undo.rs in argument_splice.
The owner can project that link in the undo module without exposing
either private field to the hosting adapter. The larger wire and Debug
representations for the remaining host payloads are still outstanding.

## Launch and origin storage

The [prepared collection](shared/prepared.lsrk) supplies launch's
operation 5 result and the operation 10 handoff to origin. Keep the
preparing epoch with the plan. Use ses_prepared_take on either launch
or cancellation. The returned row carries the original path byte
handle. Only a nonzero compiled field transfers resources. Contract
and the writer still supply the live resource handles.

[Suite loans](shared/suite_loans.lsrk) retain a Plan and SourceMap
together. Use ses_suite_save for the suite publication, ses_suite_clone
for an independent test and ses_suite_release for every ticket,
including failed starts. Both references expire together on the final
release. Resolve the pair with ses_suite_pair only while holding its
ticket. [EXPORTS.md](EXPORTS.md) details the operations and failure cases.
