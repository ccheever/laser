# Stable engine interfaces

From this crate run `python3 -B oracle/stage_shared.py DEST` to stage the
production modules in a new scratch directory. The command includes
the group-owned readers and constructors used by the sibling tests.
It refuses to overwrite an existing directory. Each staged graph
contains one unmodified copy of
[types.lsrk](types.lsrk). Import each named type from its defining file.
[shared/join.list](shared/join.list) gives production order for consumers
that still assemble one source. Tests and oracle code stay outside it.

## Engine and paint handoff

The engine group can import the committed turn store from
shared/journal_store.lsrk and the publication, receiver and data
dispatch operations from shared/services.lsrk. Keep the CeEngine,
CeLifecycle, CeTurnLog and CeRowPairConfig definitions in types.lsrk.
Use shared/shell.lsrk, shared/posted.lsrk, shared/clock_source.lsrk,
shared/hooks.lsrk and shared/dispatch.lsrk for the shell, ordered
inputs, clock, lifecycle hook and publisher calls. The staging command
above supplies their transitive readers.

The paint group can import CeStackInput and CeVectorNodeRow from
types.lsrk. Its ordered slots and vector parent reads use
shared/paint_store.lsrk. Its host effect cursor and buffer loans use
shared/build_store.lsrk. Stage the two generated readers together
with those modules. Their operations are listed below.

## Posted input

Import `CeQueuedInput` from `types.lsrk` and `CeInputRing` from
`shared/posted.lsrk`. Payload handles are scoped to one engine. The
caller owns the event, optional arrival and optional armed deadline.
A successful post transfers those references to the queue. A successful
take transfers them back. A read borrows them until the next mutation.
The cursor's `head` and `count` are u32, with head below 16 and count at
most 16. Keep the cursor and its storage together. Do not mix the two
storage forms on one cursor.

| Function in posted.lsrk | Contract |
| --- | --- |
| ce_ring_new | Construct an empty ring with head zero. |
| ce_ring_slot | Return the one-based physical slot for a zero-based logical position, or zero when absent. |
| ce_ring_vacancy | Return the next one-based slot or zero when full. No reservation survives another operation. |
| ce_ring_append, ce_ring_remove | Use a fresh K Arena[CeQueuedInput] for each cursor. Append allocates lazily and reuses released slots. Remove clears a transferred row. Keep the arena within one invocation. Read with rows.at(slot-1) after checking a nonzero slot. |
| ce_ring_post, ce_ring_take, ce_ring_read | Use a loan of at least sixteen initialized CeQueuedInput rows. Post returns the committed one-based slot. Take removes and clears the oldest row. Read returns a copy at a logical offset. |

Both append and post refuse a full ring, event handle zero or order
above three with a zero result and no cursor change. Zero event in a
returned row indicates absence. PostedOrder uses 0 for arrival, 1 for
worker with raw f64 bits in worker_ms, 2 for untimed and 3 for replay.
The present byte selects arrival_ms. The arrival and wake fields are
optional one-based handles, with zero absent. Use the same handle
namespace as the state's carrier while transferring the row.

## CoreEngine and lifecycle

Import `CeEngine` and `CeLifecycle` from types.lsrk and the following
functions from shared/shell.lsrk. Each nonzero handle selects a live
entry in its own table. The owner releases the old entry returned by
an exchange, after the last borrow. The agenda of calls comes from
the product, launch and retirement schedulers in engine/.

| Function | Contract |
| --- | --- |
| ce_shell_new | Construct the engine with its admitted dependencies and no session, URL, retirement or kept image. |
| ce_shell_add | Append one shell to a K arena. On success use the resulting length as the one-based CeLifecycle.engine. |
| ce_shell_find, ce_shell_store | Read or replace the engine at a live lifecycle slot. Store rejects a changed session_id. Keep arena positions stable. |
| ce_shell_open | Publish nonzero session and URL handles after projection succeeds. Return the previous session handle. |
| ce_shell_exchange_closed | Replace or take the queued layout retirement, including the case of a failed launch. |
| ce_shell_retire | Stop accepting a live clock immediately and return the open session handle if present. |
| ce_shell_detach | Transfer a nonzero open session out of the shell and retain its pending release queue. |

## Committed turn handles

Import CeTurnStore, ce_turn_store, ce_turn_append, ce_turn_lookup,
ce_turn_suffix and ce_turn_discard from shared/journal_store.lsrk.
Import CeTurnLog and CeSpan directly from types.lsrk. Start with a
fresh Arena[u32] and the API's turn and refusal table handles. Each
successful append transfers one nonzero turn handle into the log.
Lookup uses an absolute u64 index and returns zero for an absent turn.
The suffix is relative to the retained prefix and clamps both ends.

Discard returns the number of handles to release. If this exceeds the
loan length it made no edit. Grow and retry. On success release the
returned handles once and keep the latest turn. Use the same forgotten
index for the state group's diagnostic compaction. The row arena may
retain capacity. Only the first count rows remain live.

## Host clock requests

Import CeClockReader and ce_reader_new, ce_reader_begin and
ce_reader_complete from shared/clock_source.lsrk. Import CeRequest and
CeCompletion from types.lsrk. Stage the unchanged state reader functions
with `python3 -B oracle/clock_link.py DESTINATION` beside those files.
The combined graph already includes the state module.

Initialize the reader once per engine. Begin with the epoch, clock
handle, purpose (1 for now, 2 for raw, 3 for settlement), stamp presence,
posted order and current session floor. Zero skips the read and two
refuses it. Three issues one pending request. Invoke its host clock
once, then return the serial, epoch and handle with status, count and
sample bits in CeCompletion. A stale completion leaves the live request
intact. Read reader.reading only on success. A matching failure consumes
the request and preserves the previous result. The host keeps the
callable alive until replacement or release.

## CoreLifecycle

Import CeLifecycleTarget, CeLifecycleBorrow, ce_hook_core,
ce_hook_drawing, ce_hook_read and ce_hook_resize from shared/hooks.lsrk.
The record dependencies come from types.lsrk, posted.lsrk and
journal_store.lsrk. Import ce_shell_find from shell.lsrk.

A core selection points at its engine. A drawing selection retains the
drawing handle and resolves to that drawing's engine. Pass the engine's
own queue, timing, arm and turn table to ce_hook_read. The resulting
session, posted count, selection flag, wake handle and turn span are
valid until the next mutation. Resolve a nonzero wake in the API to get
the owner, which can itself be zero. Start ce_hook_resize with prior
zero. Action one applies the posted viewport. Feed back its acceptance.
Action two requests committed_inputs on the drawing. Zero returns the
original verdict.

## Snapshot lexical frames

Import CeDevFrame and CeFrameBinding from shared/frames.lsrk along
with ce_frame_push, ce_frame_get, ce_frame_put, ce_frame_lookup and
ce_frame_export. Start one empty arena of each record per snapshot.
A zero leaf means no frames. Push with a valid previous leaf and zero
bindings, then retain the returned one-based leaf. A zero result refuses
the push. Get and put require a live nonzero leaf. Only the two owning
arenas may supply a frame chain. Drop both after the last snapshot read.

The tags match the existing builder. When is 0, Row is 1, Bound is 2,
and ComponentUse is 3. Position is an arm or list index. Value, key_text
and key_value refer to snapshot-owned pools. Slot bindings use kind 4.
Only a component accepts code and value bindings (5 and 6). Key zero
is valid. Payload zero means missing. Successful put writes the displaced
handle to old, with zero for a fresh binding. On failure it changes
neither table. Lookup searches from the leaf to the outermost frame.
For the existing scope reader, export into seven words per frame, one
payload word per frame and four words per binding. Short loans are
untouched.

## Mounted snapshot views

Import CeMountedView, CeViewToken, CeCollectionLink and CeActiveRegion
from shared/views.lsrk and CeSpan, CeSsrCollection and CeSsrCollectionRow
from types.lsrk. Keep the four arenas and the text pool with the snapshot.

| Functions from views.lsrk | Contract |
| --- | --- |
| ce_view_new, ce_view_get, ce_view_tuple | Allocate one-based view IDs in visit order. Zero refuses allocation. Read the site, frame leaf and tuple by ID. Updating a tuple returns its previous value. |
| ce_token_put, ce_token_find | Replace a style's text and token name span or add a new style. The name span addresses the text pool. Lookup returns a one-based token link or zero. |
| ce_collection_begin, ce_collection_add, ce_collection_next | Begin a list once, even for an empty list. Retain the full item count. Append only the first mounted root of each visible item, in increasing order and below index 32. Follow links starting at collection.rows until zero. |
| ce_region_insert, ce_region_lower | Insert a region, arm and optional component into a sorted set. Presence distinguishes None from Some(0). Results are one for insertion, two for a duplicate and zero on allocation failure. Lower bound is a zero-based position. |
| ce_snapshot_note | Append a nonzero text handle in diagnostic order. |

## shared/projection_store.lsrk

CeDevBuilder owns the temporary build tables and the publication cursor.
CeDevSlotLink retains a caller leaf and optional component. CeSnapshotOwner
retains a CeDevStyleSnapshot and its evaluation state, journal, pair table
and dark flag. CeSnapshotPair holds a core node and its one-based view.

| Calls | Contract |
| --- | --- |
| ce_builder_new, ce_builder_op | Start with the handles for one candidate and append nonzero style operation handles until publication. |
| ce_slot_enter, ce_slot_find, ce_slot_caller | Append an immutable caller link. Search from a leaf, including a shadowing empty slot. Read the selected link by its one-based number. Zero means no match. |
| ce_snapshot_pair, ce_snapshot_view, ce_snapshot_node | Append a resolved correspondence. Forward lookup returns zero if absent. Reverse lookup defaults to the view number. |
| ce_builder_publish | Append the owner once, only after tree application succeeds or if there were no operations. Return zero without publishing on failure. |

## shared/evaluation.lsrk

CeEvalState owns table handles and plan identity. CeEvalResource and
CeEvalMutation hold committed resource and mutation cells. CeDevScope
borrows a state by one-based id. CeEvaluation holds one pending call.

| Calls | Contract |
| --- | --- |
| ce_eval_new, ce_eval_hold, ce_eval_scope | Retain one state and lend it with a leaf, the active plan, a per-call derive table and an optional read stream. |
| ce_eval_inner | Borrow the same lowered steps and omit tracking only in the nested call. |
| ce_eval_resource, ce_eval_mutation | Read a zero-based cell. A missing value means unit and a missing failure means none. |
| ce_eval_begin, ce_eval_complete | Start with code offset and length, an optional primary-key program and a distinct scratch table. Complete each requested operation with a borrowed result or error handle. An empty pair is a speculative miss. Actions 1 through 3 are key, list and lookup, 4 and 5 are indexed steps and foreign lowering, 6 executes steps, 7 returns a value and 8 propagates an error. |

### Posted order in shared/posted.lsrk

CeQueuedInput.order carries arrival (0), worker (1), untimed (2) or
replay (3). Only a worker has a worker_ms value, the original f64 bits.
Both ce_ring_post and ce_ring_append reject out-of-range tags.

## shared/conditional.lsrk

CeConditionalMap holds a CeKeptStore from types.lsrk and the length of
the live prefix in an Arena[CeConditional]. A row holds the u64 ticket,
resource index and four u64 words of the 32-byte image key, in order.

| Calls | Contract |
| --- | --- |
| ce_conditional_new | Bind a nonzero row table to a clean image. |
| ce_conditional_find, ce_conditional_put | Find a one-based position or zero. Insert in ticket order or replace an existing value. A failed insertion does not commit a new row. |
| ce_conditional_take | Remove once, copying the entire matched entry. A miss leaves the output and table unchanged. Unused capacity is reused. |

## shared/services.lsrk

CeEngineServices associates the frozen CePublicationState and CeReceiver
with the product's data selection. CeComposition stores a held text
handle by node, generation and interaction. Stage publication.lsrk via
oracle/publication_link.py sibling() for the state constructor. The
combined build uses the original state/state.lsrk definition.

| Calls | Contract |
| --- | --- |
| ce_services_new, ce_services_bind, ce_services_get, ce_services_update | Initialize, bind a fresh shell, borrow and replace publication and receiver state. The receiver is absent without submit support. |
| ce_register_pairs, ce_request_pairs | Register a CeRowPairConfig and return the old registration. Action 0 skips, 1 selects revision lookup, 2 selects indexed lookup, 3 invokes the registered callback. |
| ce_request_data | Select the DataPath operation in trait order. Always include the optional SSR and std members when numbering operations. Action 1 invokes the operation, 2 and 3 refuse, 4 accepts without work, 5 returns absence and 6 returns an empty collection or event set. |
| ce_composition_find, ce_composition_enter, ce_composition_end | Find a one-based index, retain the first text for an interaction, then remove by node and return the held text. Count describes the live prefix. |
| ce_receiver_refused | Query the sorted u64 revision arena by exact revision. |

## shared/scope_cache.lsrk

Stage scope.lsrk with oracle/scope_link.py source(). The joined graph
uses the selector and resource policy directly from snapshot/snapshot.lsrk.

| Calls | Contract |
| --- | --- |
| ce_tail_put, ce_tail_find, ce_tail_read | Upsert a CeTailCell by resource index, return its one-based position or zero, and read parts 4 through 8 with the tracked opcode in the high word and value handle in the low word. |
| ce_cache_init, ce_cache_steps | Initialize a fresh zeroed handle table. Retain one lowered program for reuse in the same scope. |
| ce_derive_choose | Return a CeDeriveChoice using ce_snapshot_derive_source's codes and cache destination. Pass zero for an outstanding result. A completed value updates only the selected persistent cache. |

## shared/dispatch.lsrk

CeLifePublisher uses the frozen CeLifecycle and a registration handle.
CeLifeCall identifies a selected operation. CeLifeDrive tracks a single
invocation through the engine clock cursor. For standalone imports stage
drive_clock.lsrk with the public version of oracle/clock_link.py drive().
CeLifeEntry is the engine's journal of borrowed API input handles.

| Calls | Contract |
| --- | --- |
| ce_life_publisher, ce_life_request, ce_life_present | Unit publisher zero, registered publisher otherwise. Operations 0 to 6 select run, take, acknowledge, refuse, take scene, acknowledge dialogs and set presented dialogs. Target zero means unsupported, 1 means engine and 2 means publisher. Mark presentation only after successful acknowledgement. |
| ce_life_reply | Deliver (7), replay (8) or inspect the suspended session (9). |
| ce_life_drive, ce_life_advance | Drive run (0), viewport application (10), sync (11), resize (12), recorded resize (13), insets (14) or sample (15). Use clock cursor 1 for the prior index, 2 or 3 for the call, 4 for the suffix and 5 onward for turns. Zero terminates. |
| ce_life_record, ce_life_entry | Append a nonzero API input reference. Keep full u64 turn indices and read in zero-based arrival order. Tags 0 and 1 are activities, 2 is a reply, 3 is a wake. |

## shared/paint_store.lsrk

Use one CePaintMap and an arena of CePaintEntry per set of projected
nodes, retained inputs or parent sites. Stage paint_reads.lsrk with
oracle/paint_link.py sibling(). The combined build uses paint/border.lsrk
and paint/stacking.lsrk directly.

| Calls | Contract |
| --- | --- |
| ce_paint_map, ce_paint_slot | Build an empty map. A zero counter id disables accounting. A slot key includes the full generation in the high word. |
| ce_paint_store, ce_paint_find, ce_paint_erase | Insert or replace in sorted order, find a one-based position or zero, and remove. Charge every write and no removals. |
| ce_paint_clone, ce_paint_compare | Clone the active prefix into fresh storage sharing the counter. Count both sibling comparison passes. |
| ce_paint_pack | Lend the live keys and values to ce_stack_project. Refuse an undersized loan before writing. |
| ce_vector_site, ce_vector_resolve | Read a parent declaration by slot and generation. Resolve a vector into CeVectorNodeRow using ce_vector. Status 1 indicates an unsupported colour, 2 malformed input and 3 allocation failure. |

## shared/build_store.lsrk

CeBuildBuffers owns the catalogue loan sizes, used length and status.
CeSourceJob retains one outstanding host effect. Stage build_cursor.lsrk
with the public version of oracle/paint_link.py cursor(). The combined
build uses paint/sides.lsrk directly.

| Calls | Contract |
| --- | --- |
| ce_buffers_new, ce_buffers_accept | Decode ce_build_render. Grow image bytes, offset words or output bytes on phases 1, 2 or 3. Refuse on 4. Publish exactly used bytes on 5. |
| ce_buffer_reserve, ce_buffer_publish | Reserve initialized K arena bytes. Copy only a completed visitor, leaving a short destination untouched. |
| ce_source_new, ce_source_offer, ce_source_complete | Record the action and payload length from ce_build_request. Complete only that action before offering another. Stop on 0 or 5. |

## Projection loans and route entries

Import CeProjection, CeStaged, CeSpan and CePublicationState from
types.lsrk and CeBuilt, CeProjectionLoan and the following functions
from shared/epochs.lsrk. The engine owns one arena per session. A
nonzero id identifies one immutable set of tables, row numbers, child
ranges, keyed data and native tables. The current view owns the
installed descriptor. It retains the old base until the scene accepts
the replacement. Never reuse an id in a session.

| Operation | Contract |
| --- | --- |
| ce_built_begin | Initialize empty structural ranges with the supplied CeStaged changes and removals. |
| ce_children_append, ce_children_at | Append one checked child span per node in preorder, then read by zero-based position. |
| ce_projection_offer | Stage a rooted candidate for the current generation and base. Zero means no transfer. |
| ce_projection_finish | Consume once. A return of 1 releases the candidate on refusal or stale base. A return of 2 installs it, returning ownership of the previous base to the caller for release. Zero indicates an invalid token. |
| ce_projection_active | Check that the view addresses a live, installed candidate of this generation with the same numbering. |

Import CeEntries, CeRouteFence, CeRoutesVisit and CeSpan from types.lsrk.
Use CeVisitLoan and ce_visit_bind in shared/visit_store.lsrk to bind
the prefix returned by ce_routes_index to its seven-word inspector
control block. Hold each visit's original URL in tab order through
publication. Pass the row at the current position to ce_visit_read
with its original URL spans. Codes 0, 1, 2 and 3 indicate invalid,
split placeholder, ordinary and pushed. A missing URL never updates
the output. Use ce_fence_store and ce_fence_read to move typed rows
to and from the triple loan used by ce_routes_fences. Queue order and
pop decisions remain in routes/actions.lsrk.

## Shown revisions and coverage

From shared/shown.lsrk import CeShown, ce_shown_new, ce_shown_action,
ce_shown_append and ce_shown_take. Keep the snapshot handle and an
arena of retained scene handles in the publisher. Ask for the action
before appending a delta, applying a whole revision or reading.
The original ce_publish_drain in publish/publisher.lsrk supplies
0 to defer, 1 for ordered application, 2 for folded application and
3 for an empty queue. Drain into a batch of at most 64 handles. The
required count is returned unchanged for a short destination. Release
each drained handle even when the scene rejects application.

From the same module import CeCoverStore, ce_cover_save, ce_cover_load
and ce_cover_forget. Use the private arena with ce_routes_hold's packed
order interval, change signature and sorted keys. A router change
invalidates the entire cache. A new revision retains the interval.
A load returns the required word count and leaves short loans alone.

## Commands

Import CeCommandQueue, CeCommandFlight and the following functions
from shared/commands.lsrk. Keep separate arenas of CeHostCommand from
types.lsrk for pending and resolved commands. Retain the target, text
and payload grants in the owning window. A refused share still has a
slot. The dialog owner keeps a separate flight and its own typed rows.

| Operation | Contract |
| --- | --- |
| ce_commands_new, ce_command_add | Begin empty. Append to exactly the selected pending or resolved arena. |
| ce_commands_resolve | Move the pending prefix to the resolver. Read the returned range before writing more pending commands. |
| ce_commands_bind | Freeze a nonempty resolved prefix for one revision. |
| ce_command_freeze, ce_command_ack | Stamp a batch, then take the count exactly once on a matching session, generation and revision. |
| ce_commands_take | On acknowledgement drain the matching prefix followed by later resolved commands. On mismatch drain only the latter. Refusal discards a matching prefix and keeps later commands. Read the returned span before reuse. |

## Drawing

From shared/canvas_store.lsrk use ce_drawer_add with the immutable plan
string pool and one arena of CeSpan. After the last insertion use
ce_drawer_find for stable one-based names in byte order. CeSurfaceInputs
pairs names and plan value spans with the mounted node. CeSceneHead
keeps the original header handle, its root range and both publication
clocks. ce_scene_retain replaces the roots on a new core revision and
ce_scene_roots lends the retained numbers to drawing-only revisions.
Retire this head on replacement or session close.

## Host updates

Use CeFactsUpdate in shared/facts_update.lsrk with the data group's
ce_data_fact_source and ce_update_host_facts. ce_facts_start names
one callback, clone and optional session. ce_facts_request authorizes
the callback once. ce_facts_updated consumes it and selects the
session operation. ce_facts_complete returns the clone for the store
and dirty outcomes only. Release a refused clone without replacing
the held sample. The external caller owns its captures.

## Web boot, settlement and snapshot reads

Vendor [shared/web.lsrk](shared/web.lsrk), [shared/shell.lsrk](shared/shell.lsrk),
[shared/projection_store.lsrk](shared/projection_store.lsrk) and
[types.lsrk](types.lsrk) as siblings. Import CeEngine and CeDevStyleSnapshot
from types, CeDevBuilder and CeSnapshotOwner from projection_store, and
the names below from web. The four files are also in the staged directory.
The client owns one boot's buffers. Intern equal URL bytes to the same
nonzero handle across all batches. Keep plan, evaluation, mounted data
and style tree loans alive until the last snapshot read. Release failed
candidates immediately. Start fresh buffers for the next boot.

Start with **ce_web_boot** for the admitted plan and URL. The returned
CeWebJob selects the next operation by phase. Use one of these paths.

* For live settlement create a fresh ce_shell_new with session ID 1,
  the default viewport, monospace platform and column metrics in the host
  loan, and inspection disabled. In phase 1 complete the session open
  with **ce_web_open**. Supply zero and the diagnostic on failure.
  Phase 2 appends the next ordered take_work batch to a single
  Arena[CeWebWork]. Set get to 1 only for GET. Pass the entire arena
  and a fresh per-boot URL dictionary of CeWebReply rows (one row per
  URL, answered initially zero) to **ce_web_settle** with verdict 0.
  Keep both arenas for the next call. In phase 3 deliver the indicated
  capability, status 200, no headers and the indicated body, then pass
  the resulting verdict to ce_web_settle (0 means Accepted). A take
  that appended nothing reaches phase 4. Call **ce_web_resources**
  with the failed-resource list handle, zero for none. Web owns auth
  before boot and the development census after settlement.
* For plan.rs boot with the cached index and routes, call **ce_web_static**
  in phase 1 with the ordered initializer code handles, one-based router
  slot or zero, Unit handle and writable slot array. Phase 6 requests
  launch at job.url and phase 7 requests launch at slash. Phase 8 asks
  for root evaluation of codes[job.slot] against the current slot array.
  Complete each request with **ce_web_evaluated** using the same arrays.
  Zero value indicates failure. A failed initializer preserves Unit.
  This entry is for web's empty override list.

In phase 5 build the roots with the session or initialized slots. Append
**CeWebView** rows in view ID order with **ce_web_mount** to the arena
identified by builder.views. Parents precede children. The tree producer
provides inactive from its head query, the authored site and mapped bit
(site zero is valid), instance path, property, style, text and collection
handles and the NavigationKey and Href string handles. Zero means absent
for handles, so an empty string needs its own handle. **ce_web_update**
can replace a row under the same parent until publication.
**ce_web_publish** accepts the tree, roots, pairs and read journal after
apply, or skips the apply requirement for zero operations. It returns
a one-based snapshot handle. Allocation and publication failures leave
job.snapshot zero.

Phase 9 permits **ce_web_snapshot** for the CeDevStyleSnapshot image.
Iterate **ce_web_child** with parent zero for roots, or a mounted parent
for child_nodes. Start after zero, advance after each result and stop
at zero. Read **ce_web_view_node** at a returned ID for the row,
including mapped/site and inactive. **ce_web_eval_root** returns a
CeWebEval request for exact_core_eval::run using that image's evaluation
state, the code handle and no local frames. The evaluator supplies the
value or trap. The session, route launcher, evaluator and style tree
still need their owning crates' live operations in a full K product.

Phase 0 is terminal. Error and detail pairs are 1/open diagnostic,
2/URL lacking a matching bodyless GET reply, 3/repeated URL,
4/delivery verdict, 5/failed resources, 6/fallback launch diagnostic,
7/mount allocation failure and 8/projection diagnostic.

## Loans into a retained store

Import **ce_conditional_bind** and **ce_conditional_consume** from
`shared/loans.lsrk` with CeConditionalMap and CeConditional from
`shared/conditional.lsrk`. Lend the whole mutable capacity in rows. Only
the first map.count cells are live, in strictly increasing ticket order.
Bind replaces a matching ticket even at capacity. It returns 1 for
success, 0 for an invalid grant and 2 for no space. Consume returns
1 after moving a matching cell to old, closing the gap and clearing the
retired tail. A miss returns 0 and an invalid grant returns 2, both
preserving old and the map. The engine retains the store after each call.

**ce_drawer_retained** in the same file searches the retained names
arena using CeSpan offsets into the accompanying byte arena. Register
in strict byte order. Give it a borrowed key to get a one-based rank,
or zero for a miss or an invalid span encountered during lookup.

## Covered header membership

Use **CeCoveredSlots** from `shared/covered_slots.lsrk` alongside a
mutable u64 capacity owned by publication. Start with **ce_headers_clear**.
The live prefix is in SlotId order, low 32 bits (slot) first, high 32 bits
(generation) second. Both zero and generation changes are significant.
**ce_headers_contains** tests the full key. **ce_headers_edit** inserts
or erases one key. An existing insert succeeds even when full. A missing
erase fails. A change clears the two difference counts.

**ce_headers_replace** accepts a strictly ordered new slice. Supply
separate left and joined grants sized for the old and new counts
respectively. On success, use set.leaving entries of left and set.entering
entries of joined, both ordered, and set.count live slots. Refusal leaves
the header, slots and output grants intact. The visible interval and
the host's per-header measurements are separate inputs.

## Retained arenas

Import from `shared/retained.lsrk` with `types.lsrk` and
`covered_slots.lsrk` beside it. **ce_drawer_page_rank** searches
one sealed, byte-sorted page of distinct CeSpan names in its retained
byte arena. Start prior at zero. Pass each nonfinal result into the
next page unchanged. It holds twice the number of smaller names plus
one if any page so far contained the key. On the final page set last
to true for the one-based handle or zero on a miss. Keep the text
and ordered spans valid and immutable throughout the search.

**ce_headers_arena_contains**, **ce_headers_arena_remove** and
**ce_headers_arena_replace** use the same CeCoveredSlots and SlotId
order as the slice operations. Only the live prefix participates.
Reserve at least as many arena words as proposed keys before replacing.
Removal needs no output or scratch loan. Replacement checks the proposed
order and both difference grants before writing. It leaves spare arena
words available for reuse. The owner can clear by resetting the record.

## Android Hybrid and Apple products

| Consumer | Rust request | Vendor together |
| --- | --- | --- |
| android/hybrid | CoreEngine, HostInputs, Capability, DataPath | types.lsrk, shared/shell.lsrk, shared/product.lsrk. For DataPath selection also use shared/services.lsrk and its publication dependency described above. |
| apple | CoreEngine, HostInputs, RowPairConfig | types.lsrk, shared/shell.lsrk, shared/product.lsrk. Use ce_register_pairs and ce_request_pairs from shared/services.lsrk at publication. |
| web | CoreEngine, DevStyleSnapshot | types.lsrk, shared/shell.lsrk, shared/projection_store.lsrk and shared/web.lsrk, as in the boot recipe above. |

Stage the named modules as siblings. Import CeEngine, CeSelection,
CeHostInputs, CeRowPairConfig and CeCapability from types. Use
**ce_product_bind** on a fresh ce_shell_new with the actual plan,
links, session ID and host table, before loading. Keep one **CeHostProduct**
per engine. Retain the selected viewport, platform, column and pair
collector through retirement. Zero disables the collector. Set it
to one for the default collector or to the registered callback ID.

**ce_product_request** takes an operation number and its argument
handle. Operations 1 through 7 request load of a URL, posted input,
auth synchronization, dialog delivery, diagnostic read, DataPath
dispatch and revision collection respectively. Zero refuses. Otherwise
pass the returned sequence through the indicated operation. Use
**ce_product_callback** with that sequence for measurement (true) or
row pairs (false). Dispatch DataPath through ce_request_data with the
original data and select fields. The product owns the outstanding
request. The session, host and data providers still perform their
respective operations.

Return **CeHostResult** to **ce_product_finish**. A failed open
supplies no session and a diagnostic. A successful open returns the
displaced session in previous, assigns generation equal to the request
and keeps the new URL. Other operations name the current session.
Read the diagnostic from the product. A nonzero payload names one
revision. Transfer it exactly once with **ce_product_take** using the
published generation and revision before advancing. **ce_product_close**
retires the engine, invalidates the callback loan and returns the open
session to detach after draining pending releases.

Keep an append-only Arena[**CeHostDoor**] in the owner. Never expose
its capability records across the host boundary. **ce_door_issue**
returns an opaque one-based ID. **ce_door_resolve** with operation 1
borrows the original work record for admission, 2 consumes for delivery
and 3 drops, including after reload or retirement. A stale delivery
or a second consumption returns zero. Retain the same arena until all
late drops are accounted for. The API epoch and session ticket checks
still apply to the borrowed CeCapability.

## Android Hybrid IbexAppCarrier and LocalCall

Vendor **shared/ibc.lsrk** alone for the engine side. A
**CeIbexAppCarrier** retains the admitted plan, IBC bytes and engine
config handles. **ce_ibc_open** returns phase 0 for optional absence,
1 to call the JS provider with those three handles or 3 for missing
required bytes (diagnostic 1) or an empty file (2). Answer phase 1
with **ce_ibc_opened** and exactly one of VM or diagnostic. Phase 2
is ready. Keep the two append-only arenas private to this owner.

**ce_ibc_start** retains the admitted capability ID, source and
arguments as a **CeLocalCall**. ID zero refuses. Operation 1 requests
start_local_call. For operations 1 and 3 return the same call ID and
step to **ce_ibc_advanced** with exactly one of a paused invocation or
a final reply. An immediate error is also a reply. In operation 2 use
**ce_ibc_issue** to store each **CeLocalRequest** by call and inner ID.
Give only the returned ticket to the outside caller.

**ce_ibc_resume** validates that ticket and inner ID. Supply current
admission after the auth fence. A denied completion spends the ticket.
Use **ce_ibc_take** with drop true to release the paused invocation on
cancellation. On admission, operation 3 calls complete on precisely
that invocation with its inner ID and result (zero for failure).
A paused completion keeps the same invocation. Operation 4 transfers
the final reply once via ce_ibc_take with drop false and the correct
door. Release the door on delivery. **ce_ibc_close** returns the VM
for release only after all calls have been consumed. The VM, code
validation, pending guest promises and actual execution stay with
exact-js-ibex. Its carrier.lsrk and local.lsrk provide the internal
invoke and ticket decisions.

## Apple and Android Hybrid windows

Vendor **shared/app_windows.lsrk** beside types.lsrk. Import CeExactApp,
CeWindowRegistration, CeWindowWaker, CeNavSnapshot, CeHostCommand
and CeShareRequest from types. Use **ce_app_create** with the retained
plan, slash URL and registration table. Hold the registration and waker
arenas for that app. Intern every target in one dictionary. Zero is
absence. **ce_app_attach** replaces a session in sorted order and closes
the previous waker. Save the previous callback for release on replacement.
**ce_app_target** updates the current session. **ce_app_find** returns
the lowest matching live session, including zero. **ce_app_fence** advances
the auth epoch and stores the URL. Under the registry loan use
**ce_app_collect** with space for all registrations. All ones refuses.
Release the loan, then use **ce_app_wake** before invoking each selected
callback. **ce_app_release** closes only the matching registration,
returning its callback to release. Drop app storage after the final
hold and all outstanding wake loans have ended.

Use windows/snapshot.lsrk for the NavSnapshot wire. After auth sync,
**ce_app_restore** checks schema, digest and epoch before handing
the router to route validation and all-tab guards. windows/window.lsrk
supplies ce_restore_nav_snapshot for that sequence. Use
**ce_app_send** and **ce_app_pop** over the per-window **CeAppIntent**
arena and a zero-based cursor for FIFO delivery. Synchronize before
taking. Preserve issued_epoch. The flag is reuse for Open and force
for Close. Retain the URL and target until the consumer releases them.
For HostCommand batches use shared/commands.lsrk as above.
**ce_app_share** resolves a command with the selected Share tag
against an Arena[CeShareRequest]. Keep its origin, strings and picture
table through completion. Zero payload denotes a refused share.
