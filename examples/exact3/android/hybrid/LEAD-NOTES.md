# Hybrid group integration

Check [GROUPS.tsv](GROUPS.tsv) for current ownership. Each group has
one writer. Commit shared requests under `## For the lead` in your
group's NOTES.md. All 41 listed seams have K interfaces. Follow the
[group index](shared/README.md) to find the module for a Rust path.
The earlier checkpoints below describe how the group harnesses landed.
See [handoff](#handoff-after-9980dd6e74) for the current procedure.

## Shared types

All 31 public records cross sibling files on the Update 7 compiler.
Copy the common types.lsrk unchanged into scratch. Import records by
name. All four sums require a scratch join with their users. Keep
discriminants in declaration order. See PLAN.md for the build recipe.

## Group builds

Put a portable check.sh beside the group's coverage.csv. The aggregate
runs it from a scratch copy. Its outputs belong under CARGO_TARGET_DIR
and LASER_CACHE_DIR. A group can list release inputs in join.txt, one
relative path per line in dependency order. Otherwise the lead takes
the group's top-level K sources in name order, excluding test files.
Use only your assigned namespace, and keep tests under oracle/. The
lead supplies shared declarations and one copy of each common provider.

## Compiler update 4

Integration through 3b5476346 contains the lead and navigation directories.
No other group directory or shared-type request was present there.
The joined release built on native and wasm32. The compiler now permits
flat float fields and local slices of numeric records. Keep all existing
shared layouts and raw wire bits unchanged. Sum imports still give
LSR0203. A writable slice needs its own edit qualifier, even alongside
another writable slice of the same type.

## Navigation

The lead supplies all seven entries_delta functions. The frozen
AhEntryDeltaRow keeps its field layout. See [the group interface](navigation/README.md)
for the five-word loans shared by the entry points. The bit for a
placeholder comes from the route constant and the visit. The caller
must pass a captured top visit separately from selection. Pass each
scratch loan independently. No call retains a slice.

## Delta

Use the return value of ah_entries_delta_encode_entries_tail as a byte
count. Empty entries add no header. For nonempty entries reserve eight
bytes plus 36 per row. A short loan returns -1 before writing anything.
Use the revision's own columns, popped visits and selected orders for
extraction and incoming flags. The colour rotation is in delta/rgba.lsrk. The field lookup remains local
until the scene field catalogue is available.

## Joined check at 3b5476346

The 14:41 UTC merge on December 15 had no additional group directory
or notes. Both lead groups passed the combined check on compiler update
4. The joined wasm32 module matched all 768 field and 586 navigation
calls. No shared type changes were requested. The seven independent
groups are still ready. Delta, flight, session, window and JNI await
their providers as listed in GROUPS.tsv.

## Effects

At this checkpoint the lead handled each open group in turn. The K library
joins the clipboard, timer, HTTP and local ticket modules with fields
and navigation. A group using oracle/group.py can register its capture
and temporary adapter via oracle/setup.py. The combined check installs
all such adapters in the same disposable package. Each group checks its
own bypass faults separately. A published group remains responsible for
its own check and evidence. See [effects](effects/README.md) for what
still crosses the Rust session boundary.

## Joining the feature groups

The seven-group aggregate at 8c3c258d1 includes the motion provider
with its own symbol prefix. The schema declarations used by the
palette and SVG readers are joined once. The native-view additions
publish previous membership and path flags separately. The dialog
writer lends its previous wire bytes ahead of the string region.
Only a successful call may clear or replace that cache. Dropping
a dialog stack entry also invalidates the projection.

The joined hostless tests retain the device and JVM ignore attributes.
The separate JVM mode selects the four host suites by name. Its
scratch package links the same K functions. A successful Kotlin-only
case does not establish a Rust dependent or a K replay of Kotlin.

## Session and window

On update 5, delta supplies the byte rotation used by the field
hints writer. Flight owns the publication decision. The session
checks the target and chooses a drain and pump policy. Window
requests a simple or placed resize and decides when to restore
saved navigation. The window adapter can coexist with the session
adapter because the former calls the latter's resize method. The
engine and the storage backing a Rust session remain in Rust.
The shared layouts have not changed. The individual group ledgers
list the live boundaries and the tests still outside K.

## Compiler update 6

The lead implemented all 14 groups. No other group writer or change
to the shared declarations arrived through b6a8643bd7. The manifest
keeps the assigned paths and dependencies. Read the coverage tables
for the remaining Rust and platform ownership in each group.

The combined check verified all 31 imported records and four locally
joined sums on both targets. The session's material table uses the
original AhScopeKey declaration. Each group consumes the same copy
of types.lsrk. The native replacement runs the joined library.
The separate JNI check uses a mock function table on Linux.

## Node membership across groups

The [seam table](SEAMS.tsv) ranks direct users of each local Rust
store or callback by the size of their source files at inventory
time. A file can appear under multiple operations. A seam is adopted
when an integrated path has replaced the Rust owner. Other consumers
may still be waiting. See [exports](EXPORTS.md) for the layouts and
[provider requests](NEEDS.md) for types defined by other crates.

### Media

Import `shared/nodes.lsrk` through `shared/nodes_api.lsrk`.
Replace the three BTreeSet fields with independent word banks.
`ah_live_index` replaces the Rust union of changed, removed, projected
and retained IDs. `ah_live_publish` replaces clear and reinsert after
a successful frame. Use both calls even for empty output. This frees
video.rs and vectors.rs. transforms.rs still requires engine and
dialog callbacks for external hrefs.

### Session

Import `shared/nodes.lsrk`. Use `ah_nodes_create` for the live
sets in lib.rs. Keep separate storage for scrollable nodes, the
entry projection, inert nodes and cover roots. Use `ah_nodes_find`
for hit checks. The integrated media path installs its own three
loans at Session construction. The engine handle is still external.

### Delta

Import `shared/nodes.lsrk`. Use `ah_nodes_merge` with the permutation
from base_sort32 for touched scrolls, previous cover roots and inert
nodes in delta.rs. After writing the complete draft, use
`ah_nodes_commit` with one flag per sorted ID. The media tail calls
already publish this way. Side tables and the other caches remain.

### Flight

Import `shared/nodes.lsrk` and call `ah_nodes_create` for each bank
invalidated by flight.rs. The ABI equivalent is `ah_live_reset`.
The refusal path clears the three media banks through this function.
Separate caches also require invalidation on a refused revision.

### Motion

Import `shared/nodes.lsrk` for gesture_nodes in gestures.rs.
`ah_nodes_merge` combines registration keys with retained IDs and
`ah_nodes_commit` drops unregistered nodes. Gesture payloads and
the style cache are separate.

### Views

Import `shared/nodes.lsrk` for live_native_views in native_views.rs.
`ah_nodes_find` also answers membership in the supplied cover roots.
Use `ah_nodes_commit` for the new live bits. Retain the separate
inert and covered flag pair until the same frame succeeds.

### Dialogs

Import `shared/nodes.lsrk` for hidden_roots and closed_in_pending_turn
in dialogs.rs. Use `ah_nodes_find` while walking parent IDs and
`ah_nodes_commit` after reconciling the two independent projections.
The open stack remains ordered by presentation, never by ID.

### Text

Import `shared/nodes.lsrk` for seen glyph node IDs in tier2_text.rs.
Use a scratch set initialized by `ah_nodes_create` and query it with
`ah_nodes_find`. Keep the face cursor distinct from per-frame IDs.
The shaper still belongs to the Android text provider.

## Session frame bytes

### Delta

Import `shared/frame_store.lsrk` through `shared/frame_api.lsrk`.
In delta.rs use `ah_buffer_begin` for clear, `ah_buffer_reserve` for
a writable section and `ah_buffer_finish` for the emitted length.
Use `ah_buffer_write` for sections returned in a separate loan.
The integrated adapter uses this path. Its scene lookup and change
caches still need other owners.

### Session

Import `shared/frame_store.lsrk`. In lib.rs keep one
`ah_frame_create` header for delta_buf and an independent byte loan.
Preserve the used prefix when `ah_frame_request` requests growth.
The engine still owns session and snapshot objects.

### Dialogs

Import `shared/frame_api.lsrk`. In dialogs.rs keep the previous
tail independent from the current frame. Append its completed bytes
with `ah_buffer_reserve` and `ah_buffer_write`. The open stack and
cached tail remain separate pieces of state.

### Flight

Import `shared/frame_api.lsrk`. In flight.rs return only the prefix
reported by `ah_buffer_view` at offset zero. The integrated loan
performs that query for a repeat delivery as well as a fresh one.
The snapshot and engine acknowledgement are still separate calls.

### JNI

Import `shared/frame_api.lsrk`. In jni.rs use `ah_buffer_view` on
the selected flight before lending bytes to the VM. Never expose
spare capacity. Java references and copying remain host operations.

## Session diagnostics

### Effects

Import `shared/error_api.lsrk` in the deadlines.rs release.
Forward the failure slot from `ah_deadline_step` and the model
verdict to `ah_message_write`. K replaces all three formatted
messages. The clock and deadline token still need their own stores.

### Flight

Import `shared/error_api.lsrk` in flight.rs. Use
`ah_message_write` with source zero for a rejected engine revision
or snapshot, and source four for missing colour support. Engine
calls and the scene allocation remain outside this crate.

### Window

Import `shared/error_api.lsrk` in window.rs. Pass the result of
`ah_window_url_named` with the location reason and repair to
`ah_message_write` for source five. Source zero accepts the restore
failure. The registered app and intent callbacks are still external.

### Session

Import `shared/error.lsrk` for lib.rs. Keep the header created by
`ah_diagnostic_create` and its byte bank together. Read last_error
through `ah_message_view` instead of storing an owned Rust String.
The engine handle and the other caches are independent of this change.

### JNI

Import `shared/error_api.lsrk`. In jni.rs lend only the
`ah_message_view` prefix to new_jstring. Copy before the next write.
This removes the Rust-owned error string behind the current getter.
The VM owns the Java allocation.

## Gesture style cache

### Motion

Import `shared/rows_api.lsrk` for gestures.rs. Use `ah_index_get`
to lend the previous mask and six raw float words. After
`ah_gesture_tail` emits a style, commit those seven words with
`ah_index_set`. A removal uses its erase bit. This replaces
prev_gesture_styles. The engine handle and pending payloads remain.

### Delta

Import `shared/rows_store.lsrk` for delta.rs. Lend the style directory
and packed values to the gesture writer. Keep the two loans separate
from the outgoing frame. `ah_rows_edit` invalidates outstanding
ranges when a value changes size.

### Flight

Import `shared/rows_api.lsrk`. In flight.rs invalidate the gesture
cache with `ah_index_reset` on refusal. The next frame must publish
each style before consulting it again.

### Session

Import `shared/rows_store.lsrk` for lib.rs. Call `ah_rows_create` for
prev_gesture_styles. Preserve the two loans between frames and drop
both at session release. This removes one Rust map from the session.

## Ordered open dialogs

### Dialogs

Import `shared/modal_api.lsrk` for dialogs.rs. Keep the existing
open, close and reconcile drafts. Replace assignment to the retained
pair vector with `ah_modal_publish`. Read the retirement event suffix
at the returned position. Obtain the presented pairs with
`ah_modal_view`. Hidden roots, the tail cache and invoker commands
have separate lifetimes.

### Session

Import `shared/modal.lsrk` for lib.rs. Keep one
`ah_stack_create` header and a pair bank in the dialog state. The
session tests emptiness using the length from `ah_modal_view`.

### Delta

Import `shared/modal_api.lsrk` for delta.rs. When writing the
dialog projection, pass only the active prefix from `ah_modal_view`
to the tail writer. Keep the previous tail until the writer succeeds.

### Flight

Import `shared/modal_api.lsrk` for flight.rs. The dialog command
receiver reads the active prefix through `ah_modal_view` and uses
`ah_modal_publish` after settlement. Refusing a frame invalidates
the encoded projection separately from the ordered open dialogs.

## Handoff after 9980dd6e74

The lead maintains shared files. Dialogs adopted the stack, frame
store and invoker queue. Other groups can adopt them independently. Add
the named API file to your join.txt using a relative path such as
`../shared/rows_api.lsrk`. Put dependencies before their callers and
keep the current group implementation files in the list. The release
composer resolves sibling imports. Run the group check with the
original capture and replacement paths before raising coverage.
Keep the frozen declarations unchanged. Tell the lead when a shared
interface is adopted so the combined result can be recorded.

## Dynamic colour indexes

### Colours

Import `shared/rows_api.lsrk` and `shared/accent_api.lsrk` for
dynamic_colours.rs. Replace the ancestor map and reverse subscriber
sets together with `ah_accent_change`. Pass the scene's ancestor
order unchanged. Read chains through `ah_index_get` and dirty
subscribers through `ah_accent_members`. The latter returns
unique IDs ordered within each ancestor.

### Delta

Import `shared/accent_api.lsrk` in delta.rs. After a scope change
obtain the old subscribers before publishing a replacement chain.
Revision rows and the supplied scene remain external.

### Flight

Import `shared/accent_api.lsrk` in flight.rs. On invalidation use
`ah_accent_reset` once for both directories. Never clear a
single direction independently.

### Session

Import `shared/accent.lsrk` and `shared/rows_store.lsrk` for lib.rs.
Retain one ordered edge bank beside the forward directory and
packed chain words. Release all three loans with the session.

## Session handles

### JNI

Import `shared/handle_api.lsrk` for jni.rs, jni/gestures.rs and
jni/window.rs. Use `ah_handle_dispatch` before making a reference
from a raw handle. Mode one covers flight acknowledgement. Use
the reference modes for operations that also require Java objects.
The VM owns the local references and the engine owns its session.

### Session

Import `shared/handle.lsrk` for lib.rs. Keep the opaque handle in
`AhHandleCall` while binding arguments with `ah_handle_bind`. Only
a nonzero `ah_handle_find` result permits access. The caller still
has to obey the lifetime and thread rules of the session.

## Paragraph requests

### Text

Import `shared/paragraph_api.lsrk` for measure.rs.
After `ah_measure_measure_paragraph`, pass its result to
`ah_measure_start`. Follow `ah_measure_continue` for lookup, platform
callback and insertion. Drop the cache borrow while measuring.
For tier2_text.rs, keep one header per nested paragraph so the
shaper can make another request. The shaper itself belongs to
exact-text-android.

### Session

Import `shared/paragraph.lsrk` for core_engine.rs. Install the
platform bridge when creating the engine. A call to
`ah_paragraph_create` owns its own continuation. Resume with
`ah_paragraph_reply` using the current byte end after the
callback. The typed engine instance remains with its provider.

### JNI

Import `shared/paragraph_api.lsrk` in jni.rs. Enter the Java
measurer only on operation two. Pass the supplied width and run
bytes, then resume with `ah_measure_continue`. References and
VM exception checks still use the host table.

## Test names

### Delta

Import `shared/names_api.lsrk` for delta.rs. Replace the ID map
with `ah_label_reset` and one `ah_label_put` per name received
from the engine. Resolve names during encoding with
`ah_label_find`. Keep the old snapshot readable until the scan
has produced a complete new one.

### Session

Import `shared/names.lsrk` in lib.rs. Keep the two-word header
and three loans together for the session. `ah_names_find`
replaces the borrowed string lookup. Return only the named byte
interval and end the borrow before the next refresh.

### Dialogs

Import `shared/names_api.lsrk` for dialogs.rs. Use the same
snapshot as delta for `ah_label_find` while emitting host IDs.
No second map is required.

## Tier 2 face cursor

### Text

Import `shared/faces_api.lsrk` for tier2_text.rs. Ask the shaper
for entries since `ah_face_start`. Commit the count returned by
`ah_tier2_text_encode_glyph_lines_tail` through `ah_face_commit`.
The shaper owns the face entries and the shaping implementation.

### Session

Import `shared/faces.lsrk` in lib.rs. Replace the sent face count
with one `AhFaceCursor` initialized via `ah_faces_create`. Keep it
alive until the associated Tier 2 session ends.

### Delta

Import `shared/faces_api.lsrk` for delta.rs. Keep the face loan
between start and commit. A full snapshot requests the entire
table. Empty deltas keep the cursor returned by the encoder.

### Flight

Import `shared/faces_api.lsrk` for flight.rs. On resetting a
session, use `ah_face_reset` to discard the pending loan as well
as the old face count.

## Native views

### Views

Import `shared/nodes_api.lsrk`, `shared/rows_api.lsrk` and
`shared/flags_api.lsrk` for native_views.rs. Use `ah_live_index`
for the ordered union and `ah_live_publish` for its live subset.
After `ah_nv_paths`, replace the Rust ancestor map with
`ah_path_publish`. Read previous inert and covered flags through
`ah_path_mark`. The external scene lends rows without choosing
which nodes survive.

### Delta

Import `shared/flags_api.lsrk` and `shared/rows_api.lsrk` for
delta.rs. Use `ah_path_live` and `ah_index_count` to test for an
empty live set and path index. Keep `ah_path_reset` at retirement.

### Flight

Import `shared/nodes_api.lsrk` and `shared/flags_api.lsrk` for
flight.rs. Reset membership and flags together at teardown.

### Session

Import `shared/flags.lsrk` and `shared/nodes.lsrk` for lib.rs.
Retain two independent banks for the path directory and values
beside one live membership loan. Their contents can be discarded
with the session.

## Dialog projection bytes

### Dialogs

Import `shared/frame_api.lsrk` for dialogs.rs. Keep the last
tail in its own frame store. Pass the prefix from `ah_buffer_view`
to `ah_dialogs_encode_dialog_tail`. Its publication action requests
preservation, clearing via `ah_buffer_begin` or replacement via
`ah_buffer_reserve` and `ah_buffer_write`.

### Delta

Import `shared/frame_store.lsrk` in delta.rs. The dialog cache
has a distinct owner. Append only the bytes the encoder emits
in this revision to the session frame.

### Flight

Import `shared/frame_api.lsrk` in flight.rs. On invalidation,
`ah_dialogs_clear_cache` directs the host to reset the dialog
extent through `ah_buffer_begin`. Release both frame loans at
session teardown.

## Previous quiet interval

### Delta

Import `shared/retained_api.lsrk` for delta.rs. Replace the
insert and comparison of the two quiet endpoints with one
`ah_retained_update`. Pass both f32 bit patterns without
normalization. A missing row is a change.

### Flight

Import `shared/rows_api.lsrk` for flight.rs. On invalidation call
`ah_index_reset` before the next comparison.

### Session

Import `shared/rows_store.lsrk` for lib.rs. Keep a separate
`AhNodeRows` directory and two words per retained node. Discard
both with the session.

## Snapshot roots

### Delta

Import `shared/retained_api.lsrk` for delta.rs. Publish the exact
ordered root prefix with `ah_retained_update` on key zero.
`ah_index_get` lends this sequence to the traversal and encoder.

### Flight

Import `shared/rows_api.lsrk` for flight.rs. Read the stored
order with `ah_index_get` to decide whether a refresh has roots.

### Session

Import `shared/rows_store.lsrk` for lib.rs. Retain one row for
the ordered root sequence. The public roots view borrows the
published prefix until the next revision.

## Previous child sequences

### Delta

Import `shared/retained_api.lsrk` in delta.rs. Publish borrowed
child order with `ah_retained_update`. Read a preceding child
range through `ah_index_get` before computing reparenting masks.
Remove old IDs through `ah_index_set` with erase enabled.

### Flight

Import `shared/rows_api.lsrk` for flight.rs. Use `ah_index_reset`
when invalidating encoded child lists.

### Session

Import `shared/rows_store.lsrk` for lib.rs. Retain a directory
with a variable-width list for every sent parent, including
parents with an empty list.

## Sent generations

### Delta

Import `shared/retained_api.lsrk` in delta.rs. Pass the
generation as a single word to `ah_retained_update`. Use
`ah_index_get` for the preceding value and `ah_index_set`
with erase on retirement.

### Flight

Import `shared/rows_api.lsrk` in flight.rs. Invalidate retained
generations with `ah_index_reset` alongside the child directory.

### Session

Import `shared/rows_store.lsrk` for lib.rs. Keep one word per
ID for generations in an independent directory. A generation
of zero is present.

## Popped visits

Flight publishes the ordered visit bank and clears it on reset.
The lead checks both calls and connects delta's input to
`ah_popped_view` in [oracle/navigation.py](oracle/navigation.py).
Both manifests name the same source. The composer includes it once.

### Flight

Import `shared/visits_api.lsrk` for flight.rs. On operation 25
lend the returned engine visits to `ah_popped_publish`. On 26
publish an empty list. Keep the provider's order and every bit
of each opaque ID.

### Session

Import `shared/visits.lsrk` for lib.rs. Store the visit bank
with its `AhPoppedVisits` header and release them at teardown.

### Delta

Import `shared/visits_api.lsrk` for delta.rs. Lend the
`ah_popped_view` prefix to the entries encoder. The provider
owns column geometry and the visit placeholder interpretation.

## String and array loans

### JNI

Import `shared/loans_api.lsrk` for jni.rs and jni/raw.rs.
`ah_transfer_start` replaces null handling, outbound size checks
and operation selection. `ah_transfer_complete` chooses each
following call, including release on a failed array element.
Keep separate headers for the outer array and its nested string.
The VM joins hold only references and the requested buffers.
Gesture and window string arrays flow through that same writer.
For jni/layout.rs the four-word float sample still has its own
size and publication checks. The K transfer handles byte and
integer regions. The VM owns global and local reference lifetimes.
The refusal formatter is still host code.

## Local call payloads

### Effects

Import `shared/pending_api.lsrk` for local_calls.rs. Use
`ah_call_reserve` instead of sizing the pending bank from
capability map length and Rust arithmetic. Lend the returned
capacity to `ah_local_issue`. After checking admission through
the engine, use `ah_call_output` before the existing K drain.

### Session

Import `shared/pending.lsrk` for lib.rs. Keep the table and
payload together and preserve each on growth. A capability
and any script promise are still owned by the engine.

### JNI

Import `shared/pending_api.lsrk` for jni.rs. Publish exactly
the K drain result to the byte-array writer. The table and
argument bytes never become Java-owned state.

## Deadline arms

### Effects

Import `shared/arm_api.lsrk` for deadlines.rs. Compose the
EaDeadline declaration with `shared/oracle/deadline.py`.
Use `ah_alarm_stage` and `ah_alarm_read` to schedule. On action
four give the `ah_alarm_post` result and original construction
to the engine. A stale token never consumes an occupied slot.

### Session

Import `shared/arm.lsrk` for lib.rs. Keep the opaque construction
with the arm until `ah_alarm_release` or successful post. The
stamp belongs to the provider and cannot be synthesized from a
scene generation.

### JNI

Import `shared/arm_api.lsrk` in jni.rs. Keep the scheduled
token as its full u64 bit pattern until it is handed back on
wake. No Java object owns the provider construction.

## Pauseable clock

### Effects

Import `shared/clock_api.lsrk` in deadlines.rs. Supply seconds
and subsecond nanoseconds from the sampled Instant. Use the
two results from `ah_clock_sample` for live reads and pause
transitions. Pass the engine's original verdict ordinal to
`ah_clock_verdict` before `ah_deadline_step`.

### Session

Import `shared/clock.lsrk` for lib.rs. Hold the origin with the
host. Keep the K schedule words alive while the engine has a
clock callback. A stale wake preserves the original loan.

### JNI

Import `shared/clock_api.lsrk` in jni.rs. Forward lifecycle
transitions to the existing K pause operation and supply the
same clock's current duration. No Java clock offset is required.

## Pending requests

### Effects

Import `shared/packets_api.lsrk` in http.rs. Use the ID assigned
by `ah_http_start` once. Retry `ah_packet_start` with more space
as requested. Read the fields by ID and retire each delivered
record. A cancellation before dispatch also retires its packet.

### JNI

In jni.rs, use the same `ah_packet_read` ranges for conversion
to a PendingHttp value before encoding. Do not retain byte
slices across a retirement.

### Session

In lib.rs, hold the two banks with the transport and pass their
live prefix sizes to `ah_packet_start`. The loader owns Exchange
independently of the request payload.

## Abort notifications

### Effects

Import `shared/aborted_api.lsrk` in http.rs. Pass the assigned
ID and publication flag from `ah_http_retire` directly to
`ah_cancel_enqueue` for every retired exchange.

### Session

In lib.rs, use `ah_cancel_take` for the previous take of the
aborted Vec. Use the returned prefix once.

### JNI

In jni.rs, transfer that prefix to the VM as u64 IDs without
sorting or deduplication. Retiring a request before dispatch
does not generate a host cancellation.

## Deferred dialog commands

### Dialogs

Import `shared/invokers_api.lsrk` in dialogs.rs and route
`ah_dg_pressed` result 2 to `ah_invoker_defer`. Use the live
prefix from `ah_invoker_view` for pending and dismissal checks.
Detach once before delivery. This prevents a reentrant command
from being consumed in the current turn.

### Flight

Use `ah_invoker_view` in flight.rs to populate the pending flag
on the existing flight loan. Forward the normal flush to the
dialog owner after advancing the snapshot.

### Session

Hold the queue with DialogHostState in lib.rs. Keep imperative
close suppression independent of queue storage. Multiple
commands for a target must survive until the flush.

## JNI measurer lifetime

### JNI

Import `shared/measurer_api.lsrk`. In jni.rs use `ah_jm_admit` for the
VM status and handle check. In jni/window.rs keep the measurer global
reference alive for the lifetime selected by `ah_jm_begin` and
`ah_jm_complete`. The VM performs exactly the requested table calls.

### Text

The host invokes the transfer in jni_measure.rs with the existing run
loan. Supply run presence independently of whether inline text is
compiled in.

## VM attachment lifetime

### JNI

Import `shared/envguard_api.lsrk`. In jni.rs and jni/window.rs use
`ah_vm_query` and `ah_vm_complete` to drive GetEnv and
AttachCurrentThread. Pass the final tag to `ah_vm_release` from
ScopedEnv drop. A failed attach has no detach request.

### Window

Invoke the same guard for wake and release callbacks. Keep the actual VM
and environment pointers within the scope of the operation.

## Scope traversal

### Colours

Import `shared/traversal_api.lsrk` in material.rs. Pass the
scope delta action to `ah_walk_append` with masks 1 and 2
for the scheme and accent roots. Keep a separate root set
for each walk. Feed `ah_walk_next` to `ah_scope_visit` and
return its flags with mask 2 for output and 4 for children.

### Delta

Use each `ah_walk_view` prefix as the ordered list returned
from collect_scope_invalidations in delta.rs. Children are
visited last to first. Never sort or deduplicate the result
again in the encoder.

## Gesture frame callbacks

### Motion

Import `shared/drive_api.lsrk`. In gestures.rs replace the frame call
chain with `ah_motion_begin` and `ah_motion_complete`. Invoke the
requested operation on the linked motion engine and supply its actual
result. Seeding and sampling have different refusal rules from scale and
style changes.

### JNI

In jni/gestures.rs forward a frame request to the same controller.
Return the resulting frame without issuing a second advance.

## Gesture registration

### Motion

Import `shared/binding_api.lsrk`. Replace the named height and
declarative registration branches in gestures.rs with
`ah_registration_start` and `ah_registration_reply`. Use
`ah_registration_value` only for an absent property. Preserve an
existing presentation value.

### JNI

In jni/gestures.rs use the returned ID after publication. Keep the
command closure with the provider and leave the property order to K.

## Gesture commit payloads

### Motion

Import `shared/commits_api.lsrk`. In gestures.rs replace pending_commits
with `ah_commit_keep`, `ah_commit_view` and `ah_commit_retire`. Keep the
returned ID in the mixed event queue. A view is invalidated by
compaction or growth.

### JNI

For jni/gestures.rs project the payload returned by the motion drain. Do
not retain references into a bank across callbacks.

## Gesture haptic cues

### Motion

Import `shared/haptics_api.lsrk`. In gestures.rs size the mixed event
bank with `ah_event_space`, append with `ah_cue_post` and drain with
`ah_cue_take`. The queue retains commit order across a cue drain.

### JNI

In jni/gestures.rs hand off only the returned cue prefix. The code
already represents the provider cue kind.

## Android app registration

### Window

Import `shared/appslot_api.lsrk`. In window.rs replace the construction
and boot branches with `ah_app_begin`, `ah_app_reply` and
`ah_app_register`. The public AndroidApp still contains only its Arc.
Install the upstream registry with `shared/oracle/app_provider.py`.
Pass the path to `$TMPDIR/app-provider` and the scratch Rust workspace
root after the ordinary workspace setup. Keep AH_ADAPTER set to the
parent of app-provider during the build. Use a fresh oracle workspace
on each run. The script refuses to replace real engine sources.

### JNI

In jni/window.rs hand a successful plan to the same registration path.
Preserve the app and engine references and consume the measurement and
wake closures once.

## JNI wake callbacks

### JNI

Import `shared/wakebox_api.lsrk`. In jni/window.rs replace JniWakeBox
lookup and failure branches with `ah_waker_begin` and `ah_waker_next`.
Preserve the second exception sample before clearing. Pass the
attachment result to `ah_waker_use` for both wake and drop.

### Window

In window.rs lend the wake callback to the shared application boot. Keep
its VM identity alive until the release request. The callback uses the
scoped environment guard.

## Pre-open hook

### Window

Import `shared/hook_api.lsrk`. In window.rs replace the before_open
dispatch and the primary and rooted filters with `ah_window_hook_begin`
and `ah_window_hook_complete`. The plain constructor has no external
hook operation.

### JNI

In jni/window.rs select the JNI constructor and invoke the requested
shaper installer once. Propagate its refusal before opening a carrier or
restoring navigation.

## Active capability slots

### Effects

Import `shared/active_api.lsrk`. In local_calls.rs replace the active
BTreeMap with `ah_slot_find` and `ah_slot_change`. Move each opaque
capability to the returned rank. Retry an insertion after satisfying a
growth request.

### Session

In lib.rs retain the slot bank with LocalCalls. Pass fence checks to the
owning engine. Drop each removed value only after K has removed its
identity.

## Local continuations

### Effects

Import `shared/continuations_api.lsrk`. In local_calls.rs pass the
release to `ah_local_resume` once after the engine fence. Supply the
returned script and request IDs to the selected reply route.

### Session

In lib.rs retain the existing ticket table until the callback has
consumed the release. A resumed script uses the provider loan held by
LocalCalls.

## Script retirement

### Effects

Import `shared/scripts_api.lsrk`. In local_calls.rs replace the script
map with `ah_slot_change` and `ah_slot_find` from
`shared/active_api.lsrk`. Supply engine admission bytes to
`ah_script_prune`. Remove the returned IDs before releasing the
corresponding LocalCall objects.

### Session

In lib.rs keep the script bank with LocalCalls and let the engine
resolve each current capability fence. Preserve the return order during
cancellation.

## Local sample sequencing

### Effects

Import `shared/sequences_api.lsrk`. In local_calls.rs replace the
sequence map with the per-ticket sequence field. Use `ah_sample_next` to
drive decode, publish and settlement. Write the new sequence only after
the accepted verdict.

### Session

In lib.rs keep the outstanding ticket with LocalCalls until the engine
has replied. A stale sample does not schedule another decode.

### Motion provider refresh

The lead claimed motion in fb89cd75ed. The selected owner files from
aa4e82d684 are unchanged, including clock_rows and timeline_rows.
The first combined check encountered this error when both the parent
and standalone motion checks imported the provider.

```text
File "motion/vendor/motion/oracle/schemas.py", line 3
    from test_report import complete, TIMEOUT
ModuleNotFoundError: No module named 'test_report'
```

The provider needs oracle/test_report.py beside schemas.py. The lead
copied it from the owner in 3ca308c0b6. The isolated provider then built
on native and wasm32 and installed its adapter into a clean scratch
workspace. Keep that file with the assembly recipe on future refreshes.

## HTTP exchange slots

### Effects

Import `shared/exchanges_api.lsrk`. In http.rs replace the exchange map
with `ah_slot_change` and `ah_slot_find` from `shared/active_api.lsrk`.
Use `ah_exchange_size` to reserve the transport and
`ah_exchange_pending` to allocate its dispatch output.

### Session

In lib.rs retain the transport until queued start notifications and
aborts are both drained. A completed loader loan can be absent while the
corresponding notification is still queued.

## Tier 2 shaper callbacks

### Text

Import `shared/shaper_api.lsrk`. In tier2_text.rs replace
Tier2SessionOps callback selection with `ah_tier_request` and
`ah_tier_reply`. Pass the current face cursor to the entries operation
and commit the returned count only after transfer.

### JNI

In jni/tier2.rs preserve the environment and shaper handle for the
request. Perform only the returned reset, publish, entries or count
operation.

## Group handoff after the motion refresh

### Lead

The group named lead owns fields.rs and fields_1246.rs. Its
[ledger](lead/coverage.csv) supersedes both parent rows. The
group and the joined package both use the segmented field adapter.
Keep the source predicates and mirror cases separate from runtime
field calls. The 31 frozen record layouts are unchanged.

### Effects

The parent runs effects/check.sh in a private copy and leaves the
group receipt unchanged. All local requests in the shared index
are available. Keep each adopted interface in the group release
list and record new consumer requirements in NOTES.md.

### Motion

The combined run exercised registration, frame calls, pending commits
and haptics in K. The session lends one node bank and one style
directory. Keep both opaque. A whole publication rebuilds membership
from the nonempty specs and clears cached styles. Patches honor
individual empty updates before applying all tombstones. Flight's
existing clear operations now reach the K owners.

### JNI

The motion group publishes `ah_gesture_axis`, `ah_gesture_action`,
`ah_gesture_lift`, `ah_gesture_hint` and `ah_gesture_offsets` from
`motion/outputs.lsrk`. Use the session's active handle. Preserve all
64 bits of a node ID before converting to the requested array format.
The haptics and commit operations still release once per drain.

## Text integration at 5872d098cd

### Text

Use the bindings generated alongside `libfields.a`. The lead's
`ah_measure_fixed` takes `arm64: bool` between `width` and the
output loan. The [adapter](text/oracle/adapter/measure.rs) supplies
`cfg!(target_arch = "aarch64")` for signed-zero ties. The integration
build at `31a620780c` still has the earlier signature under the same
symbol. Regenerate the bindings with the archive when merging this
change. The shared record layouts are unchanged.

The feature check builds the Android text provider unchanged from
`text/vendor/android`. Its portable, TaSession and TaJni programs stay
separate. K requests the bridge and deletes the borrowed local even
after a failed constructor. The check compares a 28-session VM trace
against the original Android-only boot bodies.

### Delta and flight

Use `shared/faces_api.lsrk` for the two-word cursor. Keep one cursor
per session. A whole frame requests face index zero. Commit the new
count with the actual byte result from the glyph encoder. A failed
write releases the pending loan without advancing the cursor. A reset
is already wired in the text adapter.

### Session and window

Use `shared/paragraph_api.lsrk` to call the measurer. Each active call
needs its own six words. Release cache access before operation two.
A nested call can insert another key or publish the same key. Return
the current byte count after the platform callback to size operation
three. The original and K-backed sessions now exercise both cases.

### JNI

Use `shared/shaper_api.lsrk` for reset, revision publication, entries
and face count. The text group owns `ah_tier_jni` and `ah_tier_boot`.
The SDK and measurer-field lookups are still your operations. The
new host fixture covers null handles, exception paths, fallback SDK,
failed bridge setup and release of locals and globals. It uses a
simulated table and leaves the device journeys outstanding.

## Native view handoff

### Delta and flight

The text and native-view loans can coexist. Native view state now
uses the shared node set and path directory. Request `ah_live_index`
for the projection, publish writer marks with `ah_live_publish` and
snapshot visited rows with `ah_path_publish`. On recovery, clear
membership and the path directory. Existing session calls to clear
and is_empty forward to K in the joined adapter.

### Views

The native-view group now owns its retained flags through
`shared/flags_api.lsrk`. Missing rows return zero. A retained row
with neither property set returns four. The scene remains responsible
for parent and child links, inherited inertness and payload bytes.

## Colour subscriptions

### Colours

The release order in colours/join.txt imports the shared traversal,
node rows and accent operations before the palette, scope and event
bodies. The K store holds the forward chain in scene order and a
unique reverse edge per subscriber. It replaces both Rust indices.
The walk and the two invalidation streams use the same traversal API.

### Delta and flight

Use `ah_scope_capture` for a whole frame. A missing or inherited
scope leaves the cache alone in this operation. Use `ah_scope_remove`
for removals, including node replacement. Keep the two roles of
the same ID independent in `ah_colour_wave`. An ancestor that has
already been visited can still be a notification recipient.
Retry with the requested buffers before publishing any chain. The
session reset forwards to `ah_accent_reset`, clearing both indexes
even after a partially written draft.

## Delta storage handoff

### Delta and flight

The delta group has adopted the five previously published stores
for generations, child lists, quiet words, roots and test names.
Use `shared/retained_api.lsrk` for compare and update and
`shared/rows_api.lsrk` for presence, lookup, erase and reset.
The entry and inert sets, covered roots and scrollable IDs also
use directories with empty values. Keep them separate. Apply
`ah_delta_set_scan` with exclusive true for the changed covered
roots and false for the union of entry nodes. On refusal clear
the same stores as the original flight reset. Leave the root
row and engine identifier cursor available to recovery.

### Dialogs and native views

Read test IDs using `ah_label_find` on the published directory.
A zero-length name can be present. The dialog projection now
borrows UTF-8 bytes directly from this pool. A view path checks
covered roots using `ah_index_get` on the cover directory. All
ones indicates absence. The scratch adapter connects these two
projections without requiring changes in either provider group.

## Effects

### Decisions on the requests in a4ef697358

Both wide queue requests are accepted. I will publish the operations
in shared/ without changing the existing records or the contiguous
fast path. Use 64-bit logical offsets and request one bounded slice at
a time. The work includes a two-pass local-call cursor, a packet
directory with incremental reads and retirement by ID, and a checked
or wrapping exchange allocator with status separate from the ID.
Keep the partial claims for the two affected sources until the
adapters actually use the wider operations.

The current `ah_slot_change` already tells the caller to replace an
occupied loan. A nonzero low word is the one-based rank. A high word
of one alongside that rank means replace the object at the rank.
A zero low word requests growth. Check all ones for refusal first.
The duplicate-loan assertion in effects/oracle/adapter/loans.rs
currently rejects the replacement case. Keep strict uniqueness for
local tickets. For HTTP, replace the object and release the old
exchange at that rank. An earlier started packet with the same ID
must remain independently queued until dispatch or cancellation.

The original HTTP start reads next_id and increments it before
changing either container. Select the overflow policy from the
actual build setting. A checked overflow must leave all state
unchanged. An unchecked increment of the maximum value issues the
maximum ID, followed by a valid zero. The local serial still stops
at the maximum positive signed 64-bit value in either build.

### Segmented operations available

Both requested extensions are ready. See the [layouts and return
codes](EXPORTS.md#segmented-effects-queues). For pending local calls
add `../shared/chunks_api.lsrk`, `../shared/issue_api.lsrk` and
`../shared/dispatch_api.lsrk` to join.txt. These cover the growth
and output cases where `ah_call_reserve` or `ah_call_output` cannot
represent both sizes. Pass each release to the existing continuation
operation once. The admission snapshot survives a later release.

For started requests add the same chunks API once, then
`../shared/outbound_api.lsrk` and `../shared/rollover_api.lsrk`.
Keep the existing `../shared/active.lsrk` sibling. These replace
the bounded packet bank and zero-as-exhaustion ID result for the
wide path. Do not retry an already successful exchange allocation
when publishing its packet. The group still owns the effects adapter.

## Integration at 2eb275736a

### Fields (lead)

Accepted. The two paths belong only in [lead/coverage.csv](lead/coverage.csv).
The group check and parent joined package are separate runs. Use the
segmented adapter in both, with Cargo overflow checks matching
`AH_OVERFLOW_CHECKS`. Keep the six field cases and both checked and
wrapping boundaries. The [scene request](NEEDS.md) remains open for
a revision-scoped, ordered FieldHints loan. No downstream Cargo
consumer has appeared.

### Flight

Accepted. Preserve the 18-word session storage and the frozen header.
Use drive 5 to settle the current publication and drive 8 to copy
and settle. Flight owns publication on 25 and clearing on 26.
The joined adapter should lend the resulting prefix through
`ah_popped_view` once. The two APK rows remain partial.

On the first merge, `python3 flight/oracle/sweep.py check` stopped
with `Mutation inputs changed. Run ./check.sh audit`. Only
`GROUPS.tsv` and `oracle/integration.py` differed from the archived
inputs. Please bind the next receipt to the ordered names, paths and
dependencies it reads, and the code used by the replay. Staffing
changes and the parent package test must be independent of that
replay. Keep the existing results for unchanged K and vectors.

### Media

Keep the published order and transform layout. The six words encode
translations and angles. Use a fresh six-word u64 bank for each href
press and keep the session, revision, node and generation on every
reply. Accept the released URL exactly once. Keep the three source
and plan query cases distinct from paired runtime calls. On the next
receipt update please separate the parent orchestration from the
release composition used for the fixed Wasm replay.

### Effects

Accepted the rollover update. ID zero and replacement of a live ID
are supported in the group's transport. No further slot-table change
is needed. The [segmented operations](EXPORTS.md#segmented-effects-queues)
remain available for the two wide queues. Use chunks, issue and
dispatch for calls and chunks and outbound for started HTTP packets.

On the first merge, `python3 effects/oracle/sweep_lock.py` stopped
with `AssertionError: sweep graph changed`. The only different key
was the digest of the entire shared directory. The five segmented
operations and their standalone checks landed after the archived
inputs. Please scope the next receipt to the shared K files,
providers and scripts actually consumed. Keep checking those inputs
and the mutation result hashes. Do not sweep unchanged K for this
bookkeeping change.

### Standalone receipt replay

From the hybrid directory, use `python3 oracle/standalone.py GROUP`
for lead, flight, effects, media, text, colours and delta. See the
[standalone inputs](oracle/standalone/README.md) for the exact driver
revisions. The parent stages these automatically during `./check.sh`.
Running a child directly against the changed parent can trip a
whole-file digest or trigger an unnecessary sweep. The original
receipts and all child scripts remain unchanged. Both the single
and paired K releases must match byte for byte across staging.
Please notify the lead when a narrower receipt supersedes a pin.

### Fields (lead) and the joined Cargo target

The combined run at 09:06 UTC exposed a stale build script on
the first standalone field harvest. Cargo reported
`error: linking with cc failed: exit status: 1` and rust-lld could
not find `-lprovider`, `-lloader`, `-llaunch` or `-lvalues`.
The previous joined package requested these archives. The field
driver restores the older source timestamps on build.rs and the
harvest example. A workspace lock alone cannot invalidate those
artifacts. The parent now gives the fields check its own target
under `$CARGO_TARGET_DIR/standalone-fields` in both entry points.
No change to the group's K or vectors is needed.

## Published engine and plan providers at 6af607bf61

The [assembly](oracle/published.py) stages the owner's unchanged
files under [shared/published/vendor](shared/published/vendor).
The parent adds the interfaces after the group releases. Do not
copy declarations or include a second engine types.lsrk in the
hybrid module. The [calling conventions](EXPORTS.md#engine-and-plan-providers)
list the K operations and storage.

### Session, window, flight, dialogs, delta and media

Use `ah_core_setup` for the ordered engine configuration calls.
Use `ah_core_shell` for the publication, retirement, layout exchange
and detach of a single session. It imports the provider's CeEngine
and release operations. Keep one-based handles local to their owner.
A stale owner must fail before changing an active lease. Actual
engine projection, callbacks and revision transfer still need the
[engine requests](NEEDS.md).

### Effects, session and delta

The live data selection goes through `ah_core_shell` operation 5.
Pass the original DataPath trait ordinal, including conditional
methods. Operation 9 selects released calls. A 6 requests an empty
collection. A 1 requests the retained engine operation. The decision
does not transfer authority over a capability.

### Effects, session, window, colours and media

Use `ah_plan_read` for ordinary plan opening, local mutation and
module selection, launch derivation and validation. Supply the
encoded plan unchanged. The launch group publishes a private
production composition. Its term, header, value and row stores are
local to a derivation. Continue to use the loader for URL resolution.
The product mask and the direct loan into product construction
remain open in NEEDS.md.
