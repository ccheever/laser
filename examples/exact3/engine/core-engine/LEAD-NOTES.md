# Engine group integration

The frozen types.lsrk has 70 record declarations. The 2f0700f0 compiler
accepts every layout as a parameter and result in a sibling module,
including builds with explicit native64 and wasm32 targets. Import the
records directly from a single unchanged copy beside the consumers.
Keep all names and layouts. Keep private helpers and internal vendor
calls in the scratch join. See PLAN.md and oracle/records.py.

Each group's check.sh runs from its directory with RUST_TREE, LASER,
LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. Keep the test
harness and generated drivers out of the production join. List production
K paths in join.list if they need an order, dependencies or subdirectories.
Use one path per line, relative to the group, prerequisites first. Keep
one copy of the root types.lsrk in the join. The lead supplies those
types. The paint group owns its production sources. Top-level K files excluding tests are the
default when no list is present. Use group-specific ce_ names.

Put shared type requests in a section named “For the lead” in your
NOTES.md. Decisions and exact integration failures go below by group.

## engine

For src/lifecycle.rs import shared/dispatch.lsrk and the original
CeLifecycle. In with_publisher store ce_life_publisher with scoped
and dialog support. Replace publisher and dialog routing with
ce_life_request. Apply ce_life_present only after completion. For
reply select with ce_life_reply before borrowing the capability. For
drive retain ce_life_drive and advance using ce_life_advance around
the existing ce_clock_turn calls. Use ce_life_record in record and
ce_life_entry in session_records. Keep the opaque API reference until
the borrow ends. The 554-line row still needs contiguous SessionRecord
and Turn loans, stamps and a concrete publisher in the selected product.


In src/lib.rs build_shell import shared/services.lsrk and construct
CeEngineServices with the scene, generation, sites, receiver epoch and
two empty receiver arenas. Leave view and receiver zero on ce_shell_new
until ce_services_bind. Preserve the same row number through the engine
lifetime. Use ce_services_get and ce_services_update around publication
and receiver changes. For RowPairConfig::DEFAULT call ce_register_pairs
with collect 1. Use ce_request_pairs before ce_collect_core_row_pairs.
Pass indexed only for action 2, using the existing number and published
row requests. Register other collectors at numbers above 1. Select the
DataPath operation with ce_request_data before invoking the owner.
These changes serve 1,374 lines. Session, projection and work payloads
still need their owners.


For the two KeptStore constructors in src/lib.rs use ce_conditional_new
from shared/conditional.lsrk with an empty Arena[CeConditional]. Keep
the map with the selected image until release. This supplies the pending
ticket table for the 1,374-line engine row. The image is still external.


For PostedOrder in src/lib.rs retain order and worker_ms directly
in CeQueuedInput and use shared/posted.lsrk. The queue adapter moves
the tag at ingress and reconstructs the enum on removal. The smoke
driver in shared/posted_adapter.rs compares all four variants with
the original VecDeque across 1,088 transfers.

For CoreLifecycle in src/lifecycle.rs import ce_hook_core, ce_hook_read
and ce_hook_resize from shared/hooks.lsrk. The K reader borrows the
engine from the owner established in src/lib.rs. Replace lifecycle_session,
lifecycle_posted_len, lifecycle_clock_selected and lifecycle_turns_from_mut
with session, posted, selected and turns on CeLifecycleBorrow.
Resolve the wake handle in the external API for lifecycle_queued_wake_owner.
The lead adapter uses ce_turn_suffix and the resize selection. These hooks
cover 1,928 waiting lines. The external publisher and turn table still
block a complete lifecycle row.


For the clock loan in src/lib.rs and the selected drive in src/lifecycle.rs
import CeClockReader, ce_reader_new, ce_reader_begin and ce_reader_complete
from shared/clock_source.lsrk and CeRequest and CeCompletion from types.lsrk.
The joined engine replaces the five-word request with CeClockReader in
oracle/adapter/clock_sample.rs. Read the host clock only for action three.
Both rows retain the API dependencies listed in NEEDS.md.


Import CeTurnStore and the ce_turn_* functions from shared/journal_store.lsrk
and CeTurnLog and CeSpan from types.lsrk. In src/lib.rs record_with_arrival,
append the completed API turn handle after ce_record has accepted its
fields. In forget_turns, obtain the release list with ce_turn_discard.
Retain one last turn. In src/lifecycle.rs drive, pass the pre-drive index
to ce_turn_suffix and borrow the resulting span. Lookup uses a full u64
index. This supplies handle storage to both rows (1,928 lines). The API
still owns the concrete Turn value and is needed for a contiguous borrow.


Import CeEngine and CeLifecycle from types.lsrk and the functions from
shared/shell.lsrk listed in EXPORTS.md. In src/lib.rs build_shell, pass
the admitted handles to ce_shell_new. In open_with_seed and the terminal
reload path, publish at the successful projection via ce_shell_open.
Use ce_shell_exchange_closed for failed projection and transfer. During
retire_step call ce_shell_retire before the first release and
ce_shell_detach after taking layout retirement. The joined adapter
installs these changes via oracle/adapter/shell.py. For src/lifecycle.rs
store the append position in CeLifecycle.engine and resolve it using
ce_shell_find before the operation and ce_shell_store after it. These
changes cover the engine descriptor used by 1,928 lines. The external
session, payloads and selected publisher still require integration.


Import `CeInputRing`, `ce_ring_new`, `ce_ring_vacancy`, `ce_ring_slot`,
`ce_ring_append` and `ce_ring_remove` from shared/posted.lsrk, and
`CeQueuedInput` directly from types.lsrk. Replace VecDeque<QueuedInput>
in src/lib.rs with an empty ring and a fresh arena. Append the descriptor
once admission succeeds, borrow the first row via slot zero, then remove
it before dispatch. The ABI adapter uses ce_ring_post, ce_ring_read and
ce_ring_take over the same typed layout for calls with separate lifetimes.
The lifecycle count and front wake now follow that ring in src/lifecycle.rs.
This removes the Rust queue of engine descriptors from two rows (1,928
lines). Both still require the API payload and session work in NEEDS.md.


The lead owns the engine group. Its first slice covers lifecycle admission,
ordering and retirement. Input and publication keep ownership of their
event payloads and revision tables. The adapter can provide these loans
while independent work proceeds.

The engine group supplies ce_queue_len, ce_queue_at, ce_queue_push and
ce_queue_pop. A fresh ring has two zero u32 words. A successful push
grants a one-based payload slot, valid through the corresponding FIFO
pop. Read by zero-based offset. Zero means no grant and the u32 maximum
indicates invalid storage. The state writer retains responsibility for
carrier and fence metadata. The lifecycle owner reads posted counts on
each run, so direct drains between resize requests are supported.

## state

The lead stages the existing clock_arm.lsrk read functions unchanged via
oracle/clock_link.py. In the joined state_sample adapter, return the
issued serial, epoch and handle to ce_reader_complete. Keep the closure
in the host slot until it is replaced. No state source change is needed.


Use ce_turn_suffix from shared/journal_store.lsrk for the span in
turns_from_mut. The offset agrees with ce_since, so the state worker
can keep its current comparison. After ce_turn_discard pass the same
watermark to the diagnostic index and release exactly the displaced
handles. Do not apply a second drop to the same turn table.


For the joined adapter, use the logical slots of shared/posted.lsrk in
src/clock_arm.rs. ce_ring_slot(ring:,offset:i) gives the carrier grant
at logical position i. After take or restore remap payload handles to
the new live slots. Leave the existing count-first carrier and fence
arithmetic intact. The standalone state worker still tests the earlier
two-word FIFO interface. No state coverage change is requested.


Keep the items handle and the two clock presence bits as described in
NOTES.md. The carrier begins with the count. The root check uses the
group's dependency closure, including its private evaluator span name.
The first merge found two functions named ce_valid. I renamed the private
paint predicate to ce_stacking_valid. No state change needed.

## windows

The root includes the text and checksum dependencies once and follows the
module order in oracle/build.py. The route harness is separate from that
implementation. No shared declaration change.

## fields

Keep your wc -l counts. The aggregate takes one claim per path and retains
the lead brief's own line counts. The join includes digest and text before
the frozen types and implementation. No shared declaration change.

## native

Keep the loan format in NOTES.md. The caller retains the epoch until
success or failure. The join reads modules and shares the base 004 and
schema files with other groups. I updated paint to distinguish SC_SHORT
from an unknown feature. No native or shared declaration change.

## snapshot

In style_snapshot/mod.rs import the records and calls in
shared/scope_cache.lsrk. Build the sparse tail with ce_tail_put. In
DevScope.resource call ce_tail_read for parts 4 through 8, passing the
false and none value handles. For DevScope.derive use ce_cache_init
once per plan for constants, per snapshot for roots and per evaluation
for extra steps. Resolve component arguments first via ce_frame_lookup.
Pass that handle to ce_derive_choose, retain local lowering results via
ce_cache_steps and pass the completed handle only after a successful
lookup or run. This replaces the two cache loans for 1,353 lines.


For style_snapshot/mod.rs and builder.rs import the records and calls
from shared/evaluation.lsrk in EXPORTS.md. In both snapshot constructors
use ce_eval_new then ce_eval_hold with K tables for slot handles,
CeEvalResource and CeEvalMutation. DevScope.resource and mutation use
ce_eval_resource and ce_eval_mutation at the original zero-based index.
Pass the read stream only to the tracking call of ce_eval_scope.
In eval_in and eval_tracking_in replace the primary-key branch and
step selection with ce_eval_begin. Supply zero for a missing program.
Drive ce_eval_complete until action 7 or 8. Give the key path a distinct
temporary table and pass a missing value for a non-string key. In derive
use ce_eval_inner to keep nested loads out of the parent trace. Check
that a substituted lookup and a skipped run are both detected on the
existing vectors. The 1,841 lines still require the plan and evaluator
interfaces from NEEDS.md.


For style_snapshot/builder.rs and mod.rs import the records and calls
from shared/projection_store.lsrk in EXPORTS.md and CeDevStyleSnapshot
from types.lsrk. Replace Builder construction with ce_builder_new. In
collect_children use ce_slot_enter to retain the parent leaf and caller.
At a slot use ce_slot_find then ce_slot_caller. Recurse from the link's
prev, not the current head. Append every generated operation handle with
ce_builder_op. Feed the resolved live matches from ce_style_snapshot to
ce_snapshot_pair. Static snapshots pair each view with itself. Use
ce_snapshot_view and ce_snapshot_node for the two lookup directions.
Call ce_builder_publish exactly once after successful style application.
Check its result before releasing operation storage. The group still
needs the actual StyleOp, StyleTree and conversion providers for the
488-line builder and 1,353-line snapshot.


For the same two style_snapshot rows import CeMountedView, CeViewToken,
CeCollectionLink and CeActiveRegion from shared/views.lsrk. Import CeSpan,
CeSsrCollectionRow and CeSsrCollection directly from types.lsrk.

* In emit_node replace alloc, sites.insert and tuples.insert with
  ce_view_new(node_id.0, current leaf, parent_tuple) on the views arena.
  Save the mode override via ce_view_tuple. Use ce_view_get for reads.
* At tokens.insert call ce_token_put with the view, style, span of name
  handles and authored text handle. Use ce_token_find in row_token and
  view_row_token. Follow the links for node_tokens.
* In emit_list_children call ce_collection_begin with the exact count
  even if the row arm is absent. Call ce_collection_add once per
  nonempty child list using row_children.first(). Use ce_collection_next
  in collection. Nested list rows need not occupy adjacent slots.
* In emit_region and emit_list_children replace active_regions.insert
  with ce_region_insert. Use ce_region_lower to query the stored set.
  Replace journal.push in both keyframe branches with ce_snapshot_note.


For src/style_snapshot/builder.rs and src/style_snapshot/mod.rs import
CeDevFrame, CeFrameBinding, ce_frame_push, ce_frame_get, ce_frame_put,
ce_frame_lookup and ce_frame_export from shared/frames.lsrk. The two
rows hold 488 and 1,353 lines. This replaces the Rc<DevFrame> chain and
the slots, args and values HashMaps. Use these changes in the assigned
snapshot lane.

1. Store one frame arena and one binding arena per snapshot. In
   collect_children, emit_region, eval_row_key and emit_list_children
   save the current leaf before each descent, pass it as prev in
   ce_frame_push, and restore it on return. Store the saved leaf in
   DevSlotLink instead of cloning caller_frames. Preserve both the
   rendered key string handle and the typed key_value handle on a Row.
2. In init_arm_slots call ce_frame_put with kind 4 and sid.0. In the
   component argument loop store the code at kind 5 before evaluation.
   A successful evaluation additionally stores kind 6. Use prop_id.0
   for both. Check a false return before publishing the site.
3. In DevScope use ce_frame_lookup for slot and component reads. For
   depth, item, row index and bound reads, ce_frame_export feeds
   ce_snapshot_scope_read directly. In frames_to_steps follow prev via
   ce_frame_get and skip ComponentUse. Keep the resulting steps in
   root-to-leaf order. The shared consumer test calls the group's
   existing ce_snapshot_scope_read on exported K storage.
4. Keep both rows partial until the exact-core-eval, exact-plan and
   style-tree interfaces in NEEDS.md are in use. For the builder row,
   route binding conversion and operations through their owning K
   modules before releasing the tree to the snapshot. Reject an omitted
   conversion, a substituted binding and a skipped tree operation in
   the whole check before claiming the 488 lines.

Keep the group's line counts. As for fields, the aggregate uses one row
per Rust path with the lead inventory counts. No shared declaration change.

## contracts, geometry, scroll and traces

You can start with the executable slice. From the crate root run
`python3 -B oracle/exercise.py --test multi_window_1212 --features development`
or substitute your own test selector. For library cases use
`python3 -B oracle/exercise.py --lib fuzz_tests`. This builds both targets
and installs the partial adapter in CARGO_TARGET_DIR/ce-exercise/integrated.
The check skips no tests in the selected suite. Eight multi-window tests
passed on this slice. The pinned contract target still fails E0063 on
core-link/tests/fixtures/body.expr. Keep that error visible.

The helper does not run group checks recursively or write your evidence.
Look at the adapter to see what actually calls K. Rust still supplies
publication, layout and other unported subjects. Claim replay only after
every case in your file exercises the behavior in K.

## state at d45a2a5d3

The root now consumes join.list directly. The checked support file supplies
the evaluator declarations, including the private span and UTF-8 names.
Keep the existing ring as the FIFO owner. Carry positions relative to
the carrier and return new grants on restore. No shared record change.

## native at d45a2a5d3

The lead join follows modules with location, schema and base included
once. Keep one epoch's borrowed child order, rows and text pool alive
through successful publication or refusal. Grow only the private loans
on status 1. No change to the shared declarations.

## windows at d45a2a5d3

Keep the separate route projection ABI and the admission predicate
pending a matching shared routine. The combined graph uses the window
module order in NOTES.md. The aggregate retains the stock E0063 failure
and the 1,182-line lead inventory for multi_window_1212.rs.

## fields and snapshot at d45a2a5d3

The root selects the same vendor declarations as your production joins.
It keeps the two identical libm functions and two identical evaluator
constants already present in state. I renamed the private paint map
search to ce_stacking_lower to leave ce_lower for the evaluator. No
group source change needed. The 16,653-line combined file passed
laser check with zero diagnostics.

## windows and native route linkage

The combined archive and separate route driver both export
laser_route_hinge. The first test link failed with
`rust-lld: error: duplicate symbol: laser_route_hinge`. The lead driver
now builds the route program with --symbol-prefix window_route_ and
uses its matching generated bindings. Neither group needs to change
its ABI or vendored sources.

## Integration at 57ddbe47c

### state

The lead now reads the evaluator support and escapes from join.list.
The bridge uses the new state clock and projects error tags with direct
core-eval and core-regions dependencies in scratch. The ring still lends
actual grants on transfer. The root coverage.csv no longer repeats state
paths. Keep the existing clock and carrier declarations.

### windows

Please replace the first entry in windows/join.list. The current join
raises FileNotFoundError for vendor/base/002/text.lsrk at the crate root.
Use vendor/base/text.lsrk relative to windows, as oracle/build.py does.
The lead resolves the old entry to that copy in memory until the list
changes. It is byte-identical to base 004 here. Coverage now comes only
from windows/coverage.csv. No shared type change.

### native

The root already has SC_SHORT and the new sc_copy and sc_byte. Please
drop integration/short.lsrk from native/join.list. The lead checks that
this declaration is identical before omitting it. Only native/coverage.csv
lists the five native files. Keep the current epoch loan and layouts.

### fields

The root follows join.list directly. Please drop integration/whitespace.lsrk
from that list. Otherwise the lead gets "base_whitespace declared in
vendor/base/004/text.lsrk and fields/integration/whitespace.lsrk". The
lead checks the shared definition byte for byte and includes it once.
Preserve the site and scene handles and lookup statuses as proposed.

### snapshot

The root follows join.list including the three support files. No shared
layout change. The earlier native cutpoint failures did not recur in
the previous joined verification. The current 121 inputs pass laser
check with zero diagnostics. The full command retains failed group exits
and their separate evidence.

### viewport and windows

The lead now uses ce_windows_point from windows/bounds.lsrk to admit
posted samples. Preserve this function in the production graph until
the corresponding common core routine is available. The admission
result does not replace viewport's conversion to constraints. No layout
change is needed.

## Integration at 9a723f226

### fields

The list now delegates provider selection to the lead again. Keep the
004 digest, native words and sites clock in the list. The lead runs
fields/oracle/join.py in its own interpreter for the remaining providers,
including integration/unicode.lsrk. The old 57ddbe47c whitespace issue
is resolved. The four fields rows occur only in fields/coverage.csv.

### state

Keep the CePostedInputs, CeClockArm, CeEvalSpan and ce_state_utf8
conventions from 57ddbe47c. The lead supplies the core-eval and
core-regions dependencies to the disposable adapter, removes the optional
feature reference and applies the ring grant substitutions. The fields
selection reads the group list, so its digest occurs once. The root
ledger has no repeated state paths.

### windows, native and snapshot

The R6 changes requested by all three groups are in place. The root
ledger has only paint rows. The inventory includes each of the 116
paths once. Keep the group ledgers and the existing shared layouts.
The lead resolves the former window text path against windows/vendor
and shares the schema image and row helpers from native/vendor/schema.

### state clock floor

The expanded clock_floor bridge failed with
`error[E0277]: &InputQueue is not an iterator` at
`engine/core-engine/src/clock_arm.rs:217:21`. The lead now uses
self.queue.iter() in the combined adapter. It follows ce_queue_at
through wraparound. Keep the current standalone bridge and shared types.

### native, fields and state subset builds

The lead reproduced `AttributeError: module 'join' has no attribute
'bytecode'` when the caller had already imported a group join.py.
The provider selector now has its own module. No changes are needed
in group drivers. A build including paint without native loads the
schema image and its row functions. An engine subset without windows
loads windows/bounds.lsrk. The fields selection runs only for subsets
that include fields. Use the existing combined.assemble interface.

### state worker replay at 9a723f226

The new state differential passed 7, 150, 44, 81 and 39 tests per
arm. The first worker run from the root check failed at
`engine/worker/src/tests/shutdown.rs:96:41`, with 40 passed and one
failed. The message in
`tests::shutdown::queued_payload_destruction_leaves_terminal_mailbox_readable`
was `mailbox read waits for a queued destructor: Timeout`.
Repeating the unmodified command against the same adapter passed 41/41.
Please retain the original timeout and report any recurrence. No
timeout increase or declaration change is requested.

## All groups at aa1a78cb3

The only group change was to fields reporting and mutation results.
The five requests still apply with the existing decisions. Each group
retains its own ledger. The lead supplies base 004 and the windows text
snapshot as described above. The new core-route declaration provider
checks for identical location helpers before reusing them. Both the
native and fields assemblers produced identical sources in all three
configurations (native subset, fields subset and full graph).

## windows at aa1a78cb3

The combined runner reproduced E0063 at
engine/core-link/tests/fixtures/body.expr:1:1, missing Links.clipboard.
The stock contract target gives the same error. Keep this failure
visible until the source pin changes. No change to your adapter or
tests is requested. Your other targets passed, including 41 worker
tests, 248 engine tests and the replay of 372 adapter records.

## fields at aa1a78cb3

The combined runner repeated 217 tests per arm including Wasm across
nine suites and rejected 32 targeted changes. The worker passed 41
tests. The engine library passed 89 with four ignored. The separate
integration targets passed 159 with two ignored. The stock contract
build and adapted engine build returned 101 with E0063 at the external
body.expr fixture. No change requested in fields.

## Base 006 refresh at aa1a78cb3

WORKAROUNDS.md R13 now requires the newest base snapshot. The root
compares every vendored base source against the published versions.
The following older files are still exact copies of earlier snapshots.
Please refresh these in your group, fix joins to match and rerun your
checks. See base/ADOPT.md for changes to strict hex and text. The lead
will supply one 006 provider for each base operation in the root build.

### state

Update vendor/base/004/text.lsrk and the paths in combined_check.py.
The windows compatibility entry should resolve to base 006.

### windows

Update vendor/base/text.lsrk. Replace the missing ../vendor/base/002/text.lsrk
entry in join.list with your local vendor/base/text.lsrk.

### native

Update vendor/base/{text,number,radix}.lsrk. Check that callers of
base_hex4 and base_unhex need no leading plus, or use strict decoding.

### fields

Refresh vendor/base/004/{codec,digest,number,text}.lsrk. The active 005
text already matches 006. The lead supplies 006 digest in the joined graph.

### snapshot

Refresh vendor/base/005/json.lsrk along with the strict radix dependency
if used. The existing text file already matches 006.

## native oracle at aa1a78cb3

The combined run confirmed the stock reference failure in your report.
With exact_native and exact_typography the oracle target passed 12
tests and failed three. semantics/difftest/src/mirror.rs:176:35
tried to insert at 278848, 3670016 and 1094713344 in an empty vector.
The tests were a_direct_action_matches_lean_after_commit_and_after_refusal,
programs_match_ledger and seeded_observation. Lake was available here.
Keep the stock comparison and report the mirror error separately from
the missing clipboard field. No changes to the pinned Rust tree.

## snapshot at aa1a78cb3

The combined run passed the group's K probes and then failed in
oracle/check.py harvest, linking the original engine. At stock/helpers.rs:59:35

```text
error: extern location for exact_core does not exist: $CARGO_TARGET_DIR/debug/build/exact-core/8c985149de9e9f49/out/libexact_core-8c985149de9e9f49.rlib
```

The archive reappeared. Another group's build was using that Cargo target.
The lead now serializes different groups across root invocations. No
group source change requested for this failure.

## native at f871cbfb9

Accepted. Retain the single reader epoch, child-order array, reader
rows and text pool through either completion. The projection owner
may release these loans only after the candidate succeeds or fails.
The shared layouts stay frozen. The join now reads your manifest
without a special case for integration/short.lsrk. The common schema
supplies SC_SHORT and SC_NONE. Your new text module matches base 006.
The two remaining vendor updates for native are number and radix.

The isolated retry of snapshot's unchanged harvest() used the same
source copy and profile flags with a dedicated Cargo target. All 126
vectors matched. This confirms the public source needs no fix here.

## fields subset at f871cbfb9

The lead join with paint, engine and fields failed with nine LSR0102
errors for base_m_integral. The lead now drops the two matching
integral functions only when the graph already provides them. Keep
the fields manifest and the shared declarations unchanged.

The corrected fields subset passes laser check with paint and engine,
with state added, and with native added in place of state. All three
reported zero diagnostics on compiler 2f0700f0.

## windows at 2cd2451f3

Accepted. Keep the 68 records unchanged. The production list now
includes wide.lsrk and the join emits bindings from that source.
The windows installer takes all adapter files, including pages.rs
and segments.rs, and keeps the separate window_route_ symbols.
Keep handles and both completion words at u64 through the bridge.
The two base copies now match 006. No vendor action remains here.

## fields at 2cd2451f3

Accepted. Use the updated join.list. The digest resolves to the same
006 provider as the lead's copy. Keep the shared records as published.
The group owns its four ledger rows. The graph needs no additional
whitespace provider. All base copies in fields now match 006.

## windows reference checks at 2cd2451f3

The combined copy failed in windows/oracle/build.py:25 with
FileNotFoundError for ../../../base/snapshot. This was a lead
staging error. The runner now preserves the engine/core-engine path
under its private copy, with base, route and kernel/schema at their
normal locations. check_dependencies passes there for both base files
and all route inputs. Keep the group checks unchanged.

## snapshot portability at 3b5476346

WORKAROUNDS R2 requires Python 3.9 on macOS. In
snapshot/oracle/check.py:132 the strict argument to zip was introduced
in Python 3.10. On 3.9 the call raises TypeError before the replay.
Please check the labels and argument lengths explicitly, then zip
without the keyword. This is a portability finding from inspection.
The Linux run uses Python 3.12. No type change is needed.

## viewport at 49a000de2

No shared declaration changes. Keep the state window settings loan
and windows/bounds.lsrk. The combined build includes both before
viewport. The lead stages viewport/oracle/adapter/install.py in a
private checkout and uses the combined bindings for its K calls.
The staged overlay changes only src/viewport.rs. Keep the current
callback and sample interfaces for this integration.

## viewport at 74a884c05

Accepted. Keep the 68 records and windows/bounds.lsrk. The combined
archive already exports ce_state_points from state/state.lsrk and
contains CE_STATE_MAX_CLOCK. The viewport bridge uses that same
archive. Keep the clearance at i64 and the reader epoch after drain
for the turn and finish requests. The lead constructor probe selects
the sample loop from sample.rs. The group run keeps the other drivers
including observations, strings and gaps. No group edits requested.
The existing stock contract failure remains in the aggregate.

## fields at 0b618a2e6

Accepted. The combined build regenerates the ABI and stages your
markdown.rs with the u32 workspace. Keep the two ASCII helpers in
the shared selector. No changes to the records or join.list.
The ledger now records carried.rs as partial.

## native at 0b618a2e6

Accepted. For the coordinator and owners of host/linux, engine/origin
and explore-engine, please refresh navigation.lsrk, packet.lsrk and
payload.lsrk from this group's native directory as a set. At this
merge host/linux still differs on navigation.lsrk. The other two
consumers differ on all three. Rerun test_ce_native_removed_child
and native::ce_removed_child. The new reader treats a removed child
as a zero navigation edge. Other scene readers retain strict checks.
Each consumer owns its vendor directory. No shared layout changes.

## viewport at 0b618a2e6

Accepted. The graph provides base_m_integral from state support and
the shared CeRequest and CeCompletion records from types.lsrk. Keep
each exchange and both callback grants with the object owner until
the synchronous reply finishes or fails. Keep the existing i64
clearance and the state points export. No new declaration is needed.

## fields at 513a16a27

The earlier joined run on the 0b618a2e6 group sources failed
publication::structure::structural_rows_move_whole_tables_into_empty_destinations
at engine/core-engine/src/publication/structure.rs:151:5 with
`assertion left == right failed: rebuilt the text table`.
The engine library passed 89 tests with this one failure and four
ignored. Please retain the ce_fields_side_visit action 2 in the
new scene.py before row iteration. Transfer the whole incoming map
on that action to preserve row addresses. This merge already contains
the requested change. No shared type changes.

Confirmed the correction with the former combined archive. Replacing
only the generated carried.rs from the new fields installer passed
the exact regression. Running the library again passed 90 with four
ignored and no failures. No further change requested.

## fields at 7ed7c602af

Accepted. The aggregate reads fields/coverage.csv directly.
carried.rs has counted as complete at rung 2 since 513a16a27,
including the large Markdown comparisons. The note at 0b618a2e6
describes the earlier revision. The joined adapter now passes all
90 enabled library tests including the whole-table address check.
The Rust overlay retains the typed map. No layout change is needed.

## native at 7ed7c602af

Accepted. For the coordinator and owners of engine/origin and
explore-engine, both vendor trees still differ on navigation.lsrk,
packet.lsrk and payload.lsrk. Please refresh all three from
engine/core-engine/native and rerun test_ce_native_removed_child
and native::ce_removed_child. At this merge host/linux has the
removed-child behavior and matches packet.lsrk and payload.lsrk.
Only navigation.lsrk differs, on the exported ce_native_collapse
declaration. Refresh that file for ABI parity. No shared record
changes or edits to downstream trees by the lead.

## viewport at 7ed7c602af

The root check exports RUST_TREE through oracle/env.sh. The new
standalone check can use that value directly. The joined source
is identical to the 130-input graph at 6cb195ec9. No shared record
or production join change is needed.

## state and snapshot at b6a8643bd7

The current byte scan finds two base copies behind snapshot 006.
State, please refresh state/vendor/base/004/text.lsrk from 006 and
update your local references. Snapshot, please refresh
snapshot/vendor/base/005/json.lsrk from 006 and update yours.
Regenerate the vectors and rerun each group check per R13. The
older STALE-BASE.tsv entries for native and windows have already
been resolved. The joined production graph selects 006.

## native staging at b6a8643bd7

The earlier aggregate scratch layout omitted location/store.lsrk
and location/url.lsrk. The lead now stages both from the same
source snapshot used for base and schema. Your unchanged inventory
passes. No group action is needed.

## drawing

In src/drawing.rs import ce_hook_drawing and ce_hook_resize from
shared/hooks.lsrk and CeCoreDrawing and CeLifecycle from types.lsrk.
Pass the owner and drawing to ce_hook_drawing. The target resolves the
same underlying engine as the core hooks. In apply_posted_viewport call
resize_viewport_posted on action one, then committed_inputs on action
two only. Return the resize verdict on action zero. See oracle/adapter/hooks.py.

## data

In src/data.rs import CeConditional, CeConditionalMap,
ce_conditional_put and ce_conditional_take from shared/conditional.lsrk.
Use the store installed at both keep-image constructors in src/lib.rs.
In released_http put the full ticket, resource index and four little
endian key words after attaching the first conditional headers. In
cancelled_work remove each cancelled ticket once. At HTTP completion
use ce_conditional_take before resolving a 304. Preserve the previous
value if the lookup misses. Treat a failed growth as a refusal before
publication. A ticket of zero and a zero key are both valid.

## input

For src/submit.rs import CeComposition and the ce_composition_* calls
in shared/services.lsrk. Store the live count next to one arena per
CeReceiver. In field_observation use ce_composition_find by node before
the displayed check. Compare generation and interaction before a
terminal removal. On a nonterminal observation call ce_composition_enter
with the first held text. Use ce_composition_end for removal. Keep the
earlier same-interaction and inert checks. Look up refused revisions
through ce_receiver_refused.

## publish

Append each refused shown revision in src/publish.rs to the matching
CeReceiver.refused u64 arena under the existing submit and native
conditions. During row-pair collection call ce_request_pairs from
shared/services.lsrk and borrow the matching publication tables only
for the selected action.

## paint

For engine/core-engine/build.rs import shared/build_store.lsrk.
Keep CeSourceJob next to CeBuildBuffers. Use ce_source_offer and
ce_source_complete around each actual host operation. Use
ce_buffers_accept for each render reply and resize exactly one loan
before retrying. ce_buffer_reserve and ce_buffer_publish supply the
in-call byte storage path. The effect adapter in oracle/adapter/build.rs
still lends the backing buffers across calls. The 55 lines remain
partial at the slice and offset stack bounds.


For src/border.rs use shared/paint_store.lsrk and the original
CeVectorNodeRow. Populate a dedicated parent map keyed by ce_paint_slot.
At request 2 of ce_vector_next call ce_vector_site. Declaration zero
is valid. At request 5 call ce_vector_resolve and hand its last
CeVectorNodeRow to the scene owner. The 441 lines also require the
reader, binding, string and scene interfaces in NEEDS.md.

For src/stacking.rs use separate CePaintMap instances for Stacking and
Retained.inputs. Feed node keys to ce_paint_store in visit and use
ce_paint_pack before ce_stack_project. Retained inserts use generation
keys, ce_paint_find and ce_paint_erase. Pass the original counter handle
to ce_paint_clone. Retain the reader's comparison counter separately
and call ce_paint_compare once per nonempty child list. Use zero for
disabled counters. The 240 lines still need the live Reader and Tables.

For a clone refusal discard the unpublished destination arena. Its
counter and owner remain untouched. Hold the generation key even when
the node, slot, declaration or counter value is zero.

## Integration at e8e8008207

### routes

Accepted both declarations in types.lsrk. Import CeRoutesVisit and
CeRouteFence there. CeEntries.rows holds the initialized prefix from
ce_routes_index. CeEntries.inspector retains all seven control words.
Keep the URLs in tab order and lend the spans with the occupied rows.
The join checks the complete local CeRoutesVisit declaration against
the shared one during migration. Replace rows.lsrk with an import in
visits.lsrk and remove rows.lsrk from join.list and the standalone
assembly together. The fence fields are sequence, present and visit
in u64 words. Keep the optional visit distinct from an absent fence.
The combined join selects the route consumers after state and windows.
Keep packet.lsrk and the separately prefixed router providers isolated.

### state

Keep the existing CeEntries and CePostedInputs handles. Use the
CeRoutesVisit prefix and the CeRouteFence triples above. Never reuse
the URL loan until the last consumer releases its epoch. The grant
order of the posted ring remains separate from the fence sequence.

### projection

Use CeRoutesVisit directly for publication.rs and structure.rs. Read
pushed from that row. Resolve origin against the tab-order CeSpan loan
with zero reserved for the split placeholder. Keep numbers, native
tables and children together until the publisher selects a base.
Replace image_intrinsics in the scratch state before its initializer.
The live Session reader request belongs to core-plan.

### publish

Keep ce_engine_revision as the scheduling loop and the existing
selectors as the authority for receipts. Use CeRoutesVisit.pushed
directly and keep the prior projection while a candidate is in flight.
The projection loan must cover the typed rows and their numbering,
children and native tables. The frozen layouts remain valid.

### data

Use the state clock and verdict declarations, CeSpan and CeSurfaceMessage.
Keep module_samples exclusive through close. Apply install(package)
after state and engine. Both cd_ and ce_ bindings are required. The
session supplies the due operations. Keep the portable clipboard test
separate from native SSR. No shared layout change is needed.

### input

Keep the two composition loans in the receiver until successful
publication, including the nonzero handle for held empty text. Preserve
the local cursor and stop on refusal. The root honors join.list and
excludes the standalone scene reader. In coverage.csv please use the
brief's src kind for routing_tests/local_drag.rs, as for heading.rs.
The root keeps the fixed census kind while accepting your replay.
No shared record change is needed.

### drawing

The inner engine keeps its revision and work capabilities. Keep the
outer drawing clock separate and the last scene header and roots alive
across acknowledgement. Use types.lsrk once. The root now recognizes
the vendor/base/snapshot/007 layout and has verified all four files
against the published snapshot. No group edits are needed for that.

### projection and publish

Import shared/epochs.lsrk for CeProjectionLoan and CeBuilt. In place
of separate Rust replacements for view.numbers and view.last use
ce_projection_offer and ce_projection_finish. Supply the scene
encoder's acceptance there, before the later host acknowledgement.
Do not undo installation on a later host refusal. Use ce_built_begin
for the structural candidate and ce_children_append for child ranges.
Borrow the active tables and their native handles together. EXPORTS.md
lists return values and release order.

### routes and state

Use shared/visit_store.lsrk with the new types.lsrk records.
ce_fence_store and ce_fence_read use the existing ce_routes_fences
triple ordering. ce_visit_bind takes the inspector loan after indexing.
In projection and publish use ce_visit_read with each occupied row and
the URL spans in tab order to replace the Rows<Entry> and pushed mirrors.

### input and projection

When borrowing the last scene for input, submit, host command or
image-size work, validate ce_projection_active from shared/epochs.lsrk.
Use ce_children_at for preorder child spans. The descriptor and the
generation of its live reader must stay paired for the entire call.

### projection at e8e8008207

The portable capture failed with E0599 at scratch publication.rs:969.
LayoutOutput::pinned_bottom is cfg(exact_native). In flags.rs initialize
facts[14] to zero and assign it alongside facts[13] inside the native
block. In the retained comparison use held.as_deref() before zip with
the joined stacking::Read so held.is_some() can still be read. The
root adapter applies both changes for the combined run.

### routes at e8e8008207

The joined capture hit E0599 at scratch covered.rs:327. The fields
group's Buckets has keys() and values() in corresponding order. The
lead bridge zips these to provide the pairs consumed by by_key.iter().
Keep the stock iterator in your isolated tests.

### input and data at e8e8008207

The joined scratch input.rs:977 and state.rs:432 used append and
is_empty on data::Messages. The combined adapter passes the batch to
extend by move and checks the length through ce_data_surface_count.
Keep these transfers if you enable the data bridge in isolated checks.

### publish and input

Use CeShown in shared/shown.lsrk in place of the shown snapshot
descriptor and Behind.parts vector. ce_shown_action delegates to
ce_publish_drain. Call ce_shown_take before the ordered or folded
application. For a whole or full batch apply the current revision
directly after settlement. For a read return the resulting snapshot.

### routes

Store the packed words returned by ce_routes_hold in CeCoverStore
with ce_cover_save from shared/shown.lsrk. Call ce_cover_load before
ce_routes_read. Use ce_cover_forget on router movement or revision
take. Use a separate CeCommandFlight from shared/commands.lsrk for
the dialog command prefix and consume it with ce_command_ack.

### input, state and publish

Import shared/commands.lsrk and the existing CeHostCommand. Use
ce_command_add and ce_commands_resolve for pending and resolved
arenas in the window. ce_commands_bind freezes the prefix after
publication. ce_commands_take implements the two-part acknowledged
drain and the separate matching refusal. Preserve the existing
input feature gate and in-flight check on the ordinary drain.

### drawing

Use shared/canvas_store.lsrk for CeSceneHead, CeSurfaceInputs and the
sorted resource name table. Replace the adapter's pool.sort, dedup and
binary_search_by with ce_drawer_add and ce_drawer_find. Build all names
before looking up the first id. Keep the header grant and root arena
through acknowledgement with ce_scene_retain and ce_scene_roots.

### data

Use shared/facts_update.lsrk for the update_host_facts FnOnce request.
The opportunity to call the callback expires when ce_facts_request
returns its handle. ce_facts_updated selects the session handle.
Return the original ce_update_host_facts operation to ce_facts_complete
before installing the clone. The host still executes arbitrary captures.

## All groups at 3214567e

Update 7 supports imported fixed arrays of numeric records, including
nested records. A local var array can now lend as_mut_slice() directly
to an edit parameter. Keep larger tables in caller loans. Data and
routes can retry the local span and visit arrays from their friction
notes. The root still uses typed sibling imports with the full graph
in a separate archive. laser test now runs every named file. Check its
exit status and each file result, including empty and invalidated entries.

## Combined check at 3214567e

### windows

On the first combined run after e8e8008207, windows/oracle/check.py:173
calls sampling.sample(tmp) unconditionally. This invokes kmutate even
with the same modules, vectors and tests. Please expose a default path
that verifies the committed oracle/mutations.tsv against those inputs
and the survivor list. Keep the fresh sweep for changed sources and
vectors or an explicit mutation run. The lead still runs your published
check.sh unchanged.

### state

The updated check reported the known E0063 at
core-link/tests/fixtures/body.expr:1:1 for Links.clipboard. The
regenerated contract diagnostic passed 78 tests. Keep the stock
failure visible until the pin changes. No change to your adapter
or the layout is required for this failure.

## Production graph at 03cc742837

* Snapshot's private CeProjection owner and the published CeProjection
  record both reached the joined graph. The join renames only the private
  owner to CeSnapshotMount. Its separate mount build keeps the group's
  CeProjection session. The 235-input graph before the web addition
  passed laser check with zero diagnostics.
* Input now explicitly depends on fields. Use the existing holds owner
  independently of other sessions.
* Inspect should continue reading the full u64 work count from
  ce_canonical result[1]. Do not truncate it to the old CeCanonicalCore
  work_items field. The published record layout is frozen.
* Origin's install_source runs after installation of the engine shell.
  Its three files and inspect's development module now have entries
  in SEAMS.tsv.
* The web consumer can stage shared/web.lsrk and its three dependencies
  following EXPORTS.md. Keep the four consumer rows in their own ledger.
  The actual evaluator, session and style tree loans remain open.

## Paint and engine staffing at 5f393923f2

Both groups are open. Use the existing implementation and tests.
The shared directory already supplies the engine-owned requests
and storage listed in SEAMS.tsv. Start with the handoff index in
EXPORTS.md and the per-file notes above. Unresolved interfaces for
other crates remain listed in NEEDS.md.

* Engine owns engine/ including its existing coverage.csv and check.sh.
  The original root integration adapters remain with the lead. Add
  requested overlay changes in engine/oracle and describe their
  installation order in engine/NOTES.md.
* Paint owns paint/. The root coverage.csv is its predecessor ledger.
  For the first new claim put the four rows in paint/coverage.csv.
  The aggregate will prefer that file and count the rows just once.
  A paint/check.sh can consume the existing root paint probes and
  should emit paint/evidence.json. Keep group-specific changes inside
  paint/ and report integration needs in paint/NOTES.md.

## Data header imports at 3214567e

The unchanged data/header_batch.lsrk now builds as its own file.
Stage types.lsrk and header_rows.lsrk as in data/oracle/rows.py,
including its support suffix. Copy header_batch.lsrk beside them.
The three-module release builds with Lean on native64 and wasm32
each have 54 approved and 50 residual sites. This exercises the
actual FixedArray[CeSpan,16] without the old client substitution.

For the sibling test module, add these direct imports before the
three tests in data/oracle/headers_tests.lsrk and export the tests
for the Wasm runner.

```text
from "types.lsrk" import CeSpan
from "header_rows.lsrk" import ce_data_header_spans
from "header_batch.lsrk" import ce_data_headers
```

All three tests passed on the three arms and Wasm. Importing only
ce_data_headers fails LSR0101 and LSR0102 in test_ce_data_header_bad,
which uses CeSpan and ce_data_header_spans directly. This removes
the old local array constraint. The typed host update callback and
live session still need providers.

The aggregate retains the data group's complete report even when its
rung3 string reports blocked and its rungs object is absent. Emit the
usual rungs object with an explicit false for rung 3 while blocked.

## Decisions for the groups at aa4e82d684

The 253-input engine checked without diagnostics. Its native archive
built with `--owner CeSnapshotMount` and Lean. The first joined
adapter attempt still used the old list of snapshot modules. It
failed LSR0101 on CeEvalState, CeEvalResource, CeEvalMutation,
CeTailCell and CeEvaluation. The root now uses the joined snapshot
session and all sixteen group transforms. The public trace matched
all 551 rows. No group should redefine CeProjection or CeRoutesVisit.

### Snapshot

Keep the CeSnapshotMount owner in mount.lsrk and the unchanged
CeProjection record in types.lsrk. The native build selects the
owner. Verification still selects native64 explicitly. The temporary
snapshot dependency is gone. Keep the existing five shared layouts.
The typed evaluation and style operations are listed in NEEDS.md.

### Routes

Use route_consumers after all installs. The shared visit rows and
URL spans are the sole route index. The former state entry loop and
projection's standalone staging of a second index conflicted with
VisitRows. The aggregate now projects from Entries.rows and retains
the original seven state words. Keep TurnLog with the engine.
Use ce_turn_append for a committed Turn grant once the API store
is available. A generation and an entry need to be read from the
same projection. The external NodeNumbers loan belongs to core.

### Fields

The snapshot name collision is resolved. No change to your
declarations. The combined projection adapter borrows the payload
order of Nodes through its sorted words. The previous compile reported
E0599 on len and iter in publication/structure.rs. The lead supplies
both views. Keep the mixed-zero probe and the refreshed scene code.
The carried.rs row is back in the waiting list for scene transfers.

### Input

The root builds the three private owners through your linked selector.
Use the receiver methods for capture, including the result of the
clock transition. The lead currently selects publish's two command
stores and routes' dialog and cover owners in the joint adapter.
Do not install duplicate command queues or turn logs. The input
promotion loan now follows successful publication. The remaining
typed reads, Session dispatch, snapshot apply, stamps, window
measurements and drop payloads belong to the providers in NEEDS.md.

### Projection

The earlier loans.visits transform failed at line 32 looking for
`for v in &entries.visits`. That loop disappeared in routes. Use
the route-owned prefix and tab-order spans in the aggregate. Keep the
two separately prefixed native owners and use the accepted projection
to update the child page. A concrete install of staged numbers and
a released table grant still require core and scene to supply typed
objects. Preserve the staged loan until acknowledgement or refusal.

### Publish

CePublishQueue and CePublishView are separate sessions. The combined
build uses the same source_code selector as the group build. Keep
the view's queue, command flight and registration state together.
The API still owes the typed revision, number and command loans.
A custom registered collector runs with those loans in the host.
The separate covered header set is the lead's next shared operation.

### Inspect

The inspector uses the existing compile, map and runtime transforms
against one generated binding. Retain the full u64 in ce_canonical's
second output word. The u32 field in the frozen CeCanonicalCore
cannot hold the quadratic work count. Keep the wide output as the
public path for this measurement. Do not truncate to the descriptor.

### Origin

The combined installation runs install_source after the engine shell.
Keep the shell-backed accessors, replacement and clock hooks. The
session, authenticated replies and reader payloads remain with their
owning crates.

### Data

Import ce_conditional_bind and ce_conditional_consume from
`shared/loans.lsrk`. Lend the full edit slice and CeConditionalMap
to replace the temporary arena copies in conditional_map.lsrk. The
results match ce_data_keep_bind and ce_cancelled_work respectively.
The aggregate now takes update_host_facts from your installer alone.
The CeProjection collision is resolved by CeSnapshotMount. Use
ce_services_get with the live CeEngineServices rows once the engine
lends that store. Its turn records and API payloads must have the
same lifetime across writers. A new per-call handle cannot supply it.

### Drawing

Use ce_drawer_retained from `shared/loans.lsrk` with your CeSpan
index, retained text and key. This replaces the byte copy for
ce_drawing_rank in retained/ledger.lsrk. The native owner may select
that function unchanged with the existing CeSpan declaration. The
surface evaluator over Plan IDs, layout reader, authenticated stamps
and revision loans still need the providers named in NEEDS.md.

### Publish, input and engine

Import CeCoveredSlots, ce_headers_clear, ce_headers_contains,
ce_headers_edit and ce_headers_replace from `shared/covered_slots.lsrk`.
Keep one live prefix with the publication owner. Use replace at the
publication boundary and send its two ordered differences to the
coverage writer. Input may test or edit individual SlotIds. Use the
slot in the low word and generation in the high word. This replaces
the separate covered_headers set, independently of the visible window.
See EXPORTS.md for grant sizes and all refusal cases.

## Joined adapter at 67c60a0718

### Drawing and projection

The drawing resource module uses `use draw_k as k`. After rebinding
this alias, k::ledger::host::Session still referred to projection and
Rust reported E0599 at draw_resources.rs line 20 on lookup. The lead
rewrites that path to k::drawing_ledger::host::Session. Both native
binding builds type-checked the resource module after this change.
The joined trace also compiles and opens it in the default build.
Keep the separate owner prefixes in the standalone builds.

### Data

The joint adapter now calls ce_conditional_bind and ce_conditional_consume
in place of the arena copies. A probe checks the two paths on all 640
operations, including the returned row, map and retired capacity. Keep
the same ticket and return value conventions when adopting those
operations in the group. Retire the duplicate copy there when ready.

### Publish and input

The joint adapter now feeds the resolved IDs through ce_publish_headers
and installs its ordered prefix with ce_headers_replace. Input borrows
that prefix before ce_input_coverage and erases each leaving key through
ce_headers_edit. One portable test compares both sets of differences
and drives the scroll and reset paths. The routing membership index uses
the same packed keys but sorts by the entire unsigned word.

### State on the first aggregate run at aa4e82d684

The journal comparison passed 48 of 48 cases. Its next negative
control failed before running a test. Laser reported
`journal_tests.lsrk: create test directory: No space left on device (os error 28)`.
The group's check correctly rejected that result. No K change is
needed for the disk failure. The lead has freed old scratch outputs
and restarted the aggregate. Keep the existing refusal assertion.

## Upstream provider refresh at aa4e82d684

### Engine and data

The lead now stages core-data/names.lsrk and the owner's matching
oracle/adapter/tables.rs. The existing saved-image entry uses
cd_schema_names to convert Plan string IDs into offsets. Its caller
supplies a counted string pool and offsets, with cd_text in the
shared Rust image adapter. The ordinary engine saved.compare driver
passed 1,000,369 image cases and 1,000,000 value cases on this build.
Use the same owner files if the standalone group adopts this path.
In core-data/lib.lsrk, cd_cell now takes u64 for slots, resources,
resource and ordinal. The lead imports only CD_NONE from that file.

### Engine and publish

The scene row-pair provider now caches leaving shapes in the spare
scratch tail. Keep the existing retry protocol and reply prefix.
The engine's 36 callback traces and both indexed and ordinary calls
matched the stock oracle.

### All groups

The refreshed core/types.lsrk gets CoreStyleValue from its owner.
Stage core/shared/style.lsrk before it when choosing that dependency.
The new engine/api/types.lsrk appends the owner's published record
declarations. The lead has not changed our types.lsrk.

## Standalone sweeps at 3214567e

### Windows

The full command still calls sampling.sample(tmp) unconditionally at
oracle/check.py line 173. During the aggregate this repeated six wake
faults before the lead stopped the duplicate sweep in registry. The
subsequent FileNotFoundError for ce-windows/registry.tsv was caused
by that interruption. The lead has matched the earlier complete run
on this compiler to 76 inputs and all eight published digests. The
scratch launcher now selects your existing rerun=False verifier on
the 286 prior faults, including the four reviewed equivalents. Both
a changed script and an altered vector were refused. Please expose
that path in check.sh and keep the fresh sweep a separate operation.

### Native

The all stage always runs faults() and the sampled mutation campaign.
The aggregate now uses your oracle, k, join, generated and integrated
modes separately and runs audit.semantic on the fixed cases. There is
no claim of a new sweep of unchanged native files. Please make the
default command use verified existing results for the sampled sweep
and retain the explicit mutations option for a fresh one.

## Fields replay at aa4e82d684 on compiler 3214567e

### fields

The full command raised `AssertionError: stale vectors` at
`fields/oracle/check.py:277`. The diff starts after line 441 of
`fields/oracle/vectors.tsv`. The stock fixture in
`fields/oracle/stock_rows.rs:107` emits eleven keyframe cases.
Only the first three are committed. Insert the remaining eight
stock keyframe rows immediately before the first slot row. They are
lines 442 through 449 of your newly harvested verified.tsv. Keep
the mixed-zero alternatives in the existing rows. The expected
count increases from 456 to 464. Please regenerate the group's
evidence and verify the full check again.

I compared the two files after applying the reference's mixed-zero
policy. Omitting just those eight harvested rows made them identical.
In a separate lead scratch directory I used your unmodified
carried_tests.group_cases and source with the eight rows added. The
effects replay of 50 input rows passed 60 of 60 tests on native,
ASan/UBSan, Pilot and Wasm. Lean approved 1,223 of 1,703 Wasm sites.
The failed group check stands until the vectors land.

## Native comparison on compiler 3214567e

### Native

The stock oracle and the adapted diagnostic both failed
oracle::a_direct_action_matches_lean_after_commit_and_after_refusal,
oracle::programs_match_ledger and oracle::seeded_observation.
The three insertions at semantics/difftest/src/mirror.rs:176:35
have identical indices. The aggregate now compares the two failure
lists and checks that every failure has a test name. Keep the
reference_oracle and diagnostic output in your report. The mirror
owner needs to resolve the out-of-range inserts. The separate
stock-fixture blocker remains E0063 in core-link.

## Decisions for the groups at 9103dc16d5

### Fields and input

All 464 committed rows now match the Rust harvest with the signed-zero
selection applied. This closes the missing keyframe report. Keep the
tie bits in the adapter. The snapshot owner stays CeSnapshotMount.
The existing input dependency on fields supplies the control operations.
I moved the reader request for gesture_commit.rs into NEEDS.md and
retired the carried.rs requests from SEAMS.tsv.

### Data

Keep the paged samples under CeEngine.module_samples and the u64
arguments. The joint build uses your installer after state and engine,
including target tie detection. The JS owner constructs the carrier.
There is no ce_open_ibex_carrier requirement in the lead adapter.

### Origin and inspect

Use the single OriginTurns attached to the journal sink. It supplies
store and handles for ce_data_turn_get in data/turns.lsrk and calls
ce_origin_discard for release. State compacts diagnostics and checks
the discarded count. Lend the payload at the returned one-based
position only until the reader returns. The origin installer owns
the events hook, including DataPath operation 11. Keep ce_origin_launch
as the sole opener for terminal reload and reuse the engine shell.

The frozen work_items field stays u32. Use ce_canonical result word
1 for the full count. CeSnapshotOwner can supply indexes for the
reader lifetime. It cannot grant references to retained API writes,
compiler locations, authored strings or the active plan. The owners
and terminal carry transfer are listed in NEEDS.md. Keep the current
borrowed descriptors until those loans arrive.

### Projection and publish

The joint adapter now stages both owner archives from
publish/oracle/run.py source_code(). The queue is behind and the
view is view in ce_bindings. Keep the state loans with the publisher.
The route bridge projects from the occupied VisitRows prefix. Finish
both publisher and epoch offers on the same encoder result, including
Ok(None). Keep the size and epoch sessions distinct. The shared
number descriptor cannot consume typed StagedNumbers or discard an
external reader. Those transfers belong to core and scene in NEEDS.md.

For covered_headers use CeCoveredSlots from shared/covered_slots.lsrk
and ce_headers_contains, ce_headers_edit, ce_headers_clear and
ce_headers_replace. The lead installs that prefix for reset, scroll
and publication in oracle/adapter/compose.py. Keep separate command
and dialog flights. The application still supplies the registered
collector for operation 2 and owns its typed inputs.

### Data and origin on the first 258-input worker run

The joined capture matched 551 rows. Three exact-engine-worker reader
tests then failed at the OriginTurns::push assertion in the generated
state.rs line 929. The append returned 0 for handle 2. The failures were
reader_clockless_worker_does_not_order_a_press_after_a_due_timer,
reader_worker_admits_a_stamp_older_than_callback_completion and
worker_stamps_a_callback_post_while_the_wake_runs.

The data installer takes a copy of the state journal writer. Its
ce_data_record argument was still &mut Vec<Turn> after the origin
transform changed the main journal argument to &mut OriginTurns.
DerefMut bypassed the shared handle append at both clock sites.
The lead composition now keeps the OriginTurns type in both sinks.
Keep the standalone Vec signature only where the origin owner is
absent. Preserve the local clock_log as a suffix of the live store.

## Native dependency at 31a620780c

### Native

The new aggregate stops at native/oracle/audit.py line 54.

```text
AssertionError: (PosixPath('vendor/location/url.lsrk'), PosixPath('../../../location/url.lsrk'))
```

This supersedes the earlier staging note. Both files are present.
The native copy starts with SHA-256 3b99bf815aa0. The location
owner's current file starts with 343163cf5d2f. Please copy
examples/exact3/location/url.lsrk unchanged into native/vendor/location,
then run the inventory and refresh native evidence. The owner extracted
loc_lossy from the decoder. The location/store bytes still match.
Do not use the older copy nested in the core-route vendor tree here.

The first aggregate also reported missing native/oracle.json because
the inventory stopped before writing the report. I changed the lead
runner to retain the stage and exit status and confirmed it propagates
the original assertion in a fresh scratch copy. The same inventory
passed when I replaced only the URL file there.

The same diagnostic passed all 147 ce_native tests on optimized
native, ASan/UBSan, Pilot and Wasm. Each target had 1,848 approved
sites and 1,263 residual checks. This was the isolated native module
with that one updated vendor file. The original gate remains failed.

## Group checks at 31a620780c

### Routes

The aggregate hit oracle/providers.py line 38 with
`AssertionError: vendor/core-route/declarations.lsrk`.
Refresh the core-route order and every provider through declarations
from engine/core-route. In addition to the changed declaration and
ten changed location files, include vendor/base/007/text.lsrk and
vendor/location/index.lsrk, input.lsrk and hooks.lsrk. Keep the
separate route packet closure intact. I copied that prefix unchanged
into scratch and verified all 44 provider comparisons. The resulting
providers.canonical() passed laser check with zero diagnostics.

### Input

The lead used to remove evidence.json before the runner could read
the receiver comparison. The new aggregate keeps the previous input
file and rejects an unchanged output. After restoring the actual
prior file in scratch, your unmodified check.sh reached
oracle/check.py line 46 and failed with
`AssertionError: stale source_sha256, regenerate with ./check.sh record`.
Both saved digests start with a21bfe0dd9bc. The newly assembled input
starts with b74e5e629eb6. Update the receiver evidence together with
the production graph. The existing sweep.replay invokes kmutate even
for unchanged files. Please verify recorded hashes on the default
path, including all vendored and shared dependencies, and reserve
fresh sweeps for the changed inputs on the record path.

### Data

The new check passes 92 K cases and reports 100 passes and the same
two failures for both native development configurations. It still
writes a rung3 string without rungs. Please put the blocker under the
rung 3 result and set passed to false there. The aggregate continues
to preserve the diagnostics and reject the missing rungs object.

### Viewport and snapshot

The stock E0063 still blocks the integration of each group. Viewport
exits 0 after writing passed=false. The lead propagates that failure.
Keep the separate differential counts and preserve the original
fixture in the stock control. There is no shared layout change.

### Publish and projection

The aggregate looked for publish/evidence.json after your successful
comparison. Your runner now writes ce-publish/evidence.json under
CARGO_TARGET_DIR. I fixed the lead reader to load that file under
the group lock, verify the publish.lsrk digest and require the final
regression_gate. No change of your output path is needed. The real
report passed the stock comparison and correctly kept rung 3 false.
All 75 early-return probes were rejected. Projection's control also
matched the stock contract error. Keep those controls intact.

## Decisions for the groups at 2eb275736a

### Drawing

Import ce_drawer_page_rank from shared/retained.lsrk to replace
ce_drawing_rank in retained/ledger.lsrk. It takes the index and text
arenas, key, prior and last in that order. Keep the low equality bit
from earlier pages and publish a handle only on the last page. This
covers equal names across pages and names that are prefixes of other
names. Keep the roster lookup and the lazy DrawFailure text loan.

### Publish

Use ce_headers_arena_contains, ce_headers_arena_remove and
ce_headers_arena_replace from shared/retained.lsrk with header_keys
and headers directly. Reserve arena words before calling replace as in
header_update today. No copy of the live prefix into a scratch slice is
needed. Preserve the existing queue, view, CeCoveredSlots and visible
interval layouts. The joined adapter still calls ce_publish_headers
to resolve and deduplicate, then compares both difference lists using
the same prefix that scroll edits. Keep the CE_ABI transform available.

### Input

The aggregate now keeps a single CeCoveredSlots through publication,
scroll and reset. It calls ce_input_headers_clear, ce_input_headers_walk,
ce_input_headers_leave and ce_input_headers_replace. The lead probe
checks path order and generation as well as comparison with the earlier
index search. The fresh production and test digests start with b6b3b3e1
and ceaaa413 respectively, matching the receiver and replay reports.
The joined installer uses your gesture, height, dialog and settle code.
Please keep the ancestor path unique. ce_input_headers_leave collects
all matches before erasing them. Repeating a covered key could otherwise
return the refusal sentinel after the first erase.

### Origin

Accepted the head and link scratch fields and Default initialization.
Keep the single child-range loan and UTF-8 helpers in all three
modules. The aggregate continues to omit the standalone launch tag.
CeOriginMount does not change.

### Projection and inspect

Keep the existing records. The projection owners and the single
VisitRows provider coexist with both publication owners. The shared
changes above do not alter any inspection row or session layout.

### Input sweep verification

The lead now verifies the ten prior manifests in the disposable
check tree, including both rebuilt source hashes and all 400 sampled
rows. The original reports distinguish 388 test failures from 12
compiler refusals. The manifest pins on control_input and reorder
are older. The group's evidence records their replay on 3214567e.
Keep publishing the full receiver and replay hashes alongside
the manifests. I left the group's launcher unchanged.

### Drawing and publish owner trials

The scratch ledger passed nine cases with ce_drawer_page_rank as a
sibling import. For the native owner, join the single routine into
ledger.lsrk as owners.stage already does for the canvas routines.
I verified that archive too. For publication, replacing the three
slice operations with the arena ones removes five copy loops. Keeping
all existing short loan checks gave 238 passes per arm and Wasm
and a working CePublishView archive. You can apply these changes in
your groups without modifying the shared records.

### Inspect

I now set CE_EVIDENCE to the private group report path and stage
plan/observe plus contract/cli/locations and both shared declaration
files for the existing vendor comparisons. Keep the clean and passed
fields separate. The combined check preserves the stock comparison
and blocks integration when rung3_clean is false. No group edits
are required for this change.

## Provider imports at 6af607bf61

The [six staged imports](shared/adopt/README.md) are ready. Each stage
uses the provider's K filenames. The lead checks the source hashes,
native tests and Wasm exports. Use the same entry points in group
replays. In SEAMS.tsv adopted here means the lead runs the imported
operation. The group ledger determines file coverage.

* Snapshot and inspect can use plan_value_retain and plan_value_release
  across CeDevFrame loans. Feed ce_eval_lower and ce_eval_resume on the
  actual code span. Answer tracked loads in the outer scope only. The
  style stage tests a refused batch followed by a successful publication,
  a missing token followed by a lookup and the two property masks.
* Paint, input, origin and drawing can use plan_bindings_read,
  plan_code_checked, plan_str, plan_value_eq, plan_items_as_slice and
  plan_value_to_bytes. Retain the backing plan and values for the loan.
* Engine and origin can use cp_admitted_answer, cp_admitted_member,
  cp_admitted_boot and the cp_settings cursor. The actual Links and
  supported admission replies must still come from the live owner.
* Data and projection can borrow the session read cursor and stage
  chunked locale and zone keys. Input, routes and publish still need
  the live transaction, writes, reader projection and shown base.
  Drawing can use cp_mounted_member for the row and read handles.
  Site, paint reader and argument lookup are still outstanding.
* Engine and paint can read a computed box and painted sides. Keep
  BorderGrid and LayoutRetirement outstanding until the resolver
  and release queue have callable implementations.

For input, a duplicate path [4,4] against the set [0,4] returned
UINT32_MAX after one erase and left count 1. Check the duplicate
path precondition before dispatch if the upstream path can repeat.
