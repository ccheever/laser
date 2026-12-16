# Android hybrid ownership and integration

[GROUPS.tsv](GROUPS.tsv) assigns each of the 74 files at the Exact3 pin
once, including inline tests with their source. It is in dependency order.
The lead maintains this directory, the public map, [types.lsrk](types.lsrk)
and [shared/](shared/README.md). The source files for fields,
navigation, dialogs, motion, text, views and colours have passed
verification. Effects has also published its deadline and clipboard
owners. The separate fields lane can continue on the open group named lead. Device journeys,
source checks and unreplayed integration tests keep their own lower
coverage. After checking upstream at aa4e82d684 the lead claimed
motion in fb89cd75ed. Motion feeds delta and JNI. No other branch
had contributed motion files or left a request in that directory.
The lead subsequently completed text, native views and colours.
The delta group depends on the scene and feature providers. After confirming
that every previous delta contribution came from this branch, the
lead claimed it in 722a0e886b. GROUPS.tsv records current ownership.
The group named lead holds the field sources.
Its original ledger and harness remain in the parent directory.
The fields lane can record stronger evidence in lead/coverage.csv.
Each group lane edits its named subdirectory, including its own oracle,
check, evidence and coverage rows. Request parent ledger edits in
NOTES.md instead of duplicating rows. Read "needs" as integration
dependencies. Groups marked ready can start against settled input rows,
recorded engine replies and the shared declarations. Downstream tests
use the real providers before claiming integration. Keep test fixtures
out of the release graph.

## Joined build and verification

After merging, use `./check.sh build` at the hybrid root for the
fleet build. Keep group release inputs in `join.txt`, with each
imported module available beside its consumer. The parent composes
one `hybrid.lsrk` in scratch and builds it twice with
`--release --lean`. The native archive and generated bindings go to
`libfields.a` and `abi/`. The Wasm module goes to `fields.wasm`.
All three paths are under `$CARGO_TARGET_DIR/android_hybrid/`.
Both targets must succeed within twenty minutes in a clean clone.
Keep tests and Rust compilation in the separate combined check.

For development sweeps, select only files with changed K or vectors. Use `kmutate --fast` for the cheapest fixed-vector replay
and `--run` for the surviving edits, with `--max 40 --jobs 2`.
Check recorded input hashes before reusing a result. The full audit
mode requests fresh sweeps and is separate from build verification.

## Common contract

[types.lsrk](types.lsrk) is frozen. It defines the original records and sums.
The later state owners have one defining module each under shared/.
[EXPORTS.md](EXPORTS.md) lists the stable layouts and imports. Copy
`types.lsrk` unchanged into scratch beside consumers and
import flat records by name, e.g. `from "types.lsrk" import AhSpan`.
All fields are public fixed-width integers. Use raw IEEE bits for float
payloads, u8 or u32 0/1 for flags, explicit presence for optional values,
and check tags and ranges on admission. Keep representations with private
invariants inside the writer. Use `Ah`, `ah_<module>_`, `AH_` prefixes
and `test_ah_` in tests. See README for the public mapping.

The cross-module probe passes all 31 records as typed arguments
between two siblings on Update 7. Each consumer imports the names it uses directly
from the unchanged types.lsrk. Keep scalar and slice exports for the Rust
ABI. All four sums fail as imports with LSR0203. For a graph using a
sum, join its consumers with the original declarations once in scratch.
Other graphs import only their records. Public record layouts and names
remain frozen. The private scene helpers require a join with their users.
The compiler also rejects unused imports as a library re-export, so a
single archive joins group bodies in GROUPS.tsv order. Use join.txt in
a group for explicit release inputs, one relative path per line. The
fallback is sorted top-level K files excluding tests. Coalesce imports
satisfied by the join, include each provider once and keep tests separate.
The root check runs landed group checks in that same order. See
[LEAD-NOTES.md](LEAD-NOTES.md) for integration decisions.

Supply host operations as values so a callback never needs a loan into
a paused owner. See LLP 0041, Parallel handoff and Module graph targets.

The app owns plan, auth epoch and window directory. Each live window
retains one app reference and one owner-thread session. AhSession is the
header of the session store. Session opens engine, loader, snapshot,
feature stores and scratch, and is the sole publisher to the host.
Pass each feature its own writable store and read-only views of the
others. Release canceled tickets, pending jobs and any frozen frame
before dropping feature arenas, snapshot, engine and app reference.
The last reference frees the app. No process-wide mutable state.

Use UTF-8 bytes checked on entry, u32 offsets and element counts, u64
byte totals, revisions, sequence numbers and tickets. Spans are
half-open within the named owner's arrays. Never retain a slice across
a return. A writer reserves before editing retained state. Report
attempted work, remaining credit and storage needed in AhProgress
(status 0 success, 1 short storage, 2 invalid, 3 stale, 4 pending,
5 canceled) alongside domain outcomes. A trap discards the unpublished
job with unknown charge. Preserve the first failure through cleanup.

## Groups and call boundaries

| Wave / directory | K contract | State, publication and retirement |
|---|---|---|
| 1 lead | ah_fields_pack_traits, unpack_traits, encode_field_hints, decode_utf16_strict and reconcile | The field owns live, dispatched, applied and optional held UTF-8, edit count and composition flags. Supersede or cancel a hold on new engine text. Publish when unblocked. Delta lends the sorted field table and a byte destination. |
| 1 effects | ah_http_encode_http_requests, decode_http_headers, launch_requests, ah_deadlines_next_deadline, wake_deadline, ah_clipboard_next, finish, ah_local_calls_complete_local_call | Session transport owns IDs, outstanding exchanges, starts and aborts. Loader pump drains in order. Retire on cancellation or completion. One clock and arm per session. Pause clears the arm, stale wake preserves it, early wake restores it. Clipboard and local call owners retire tickets on remount and reject duplicate completions. |
| 1 text | ah_measure_measure_paragraph, ah_jni_measure_guarded_measure, ah_tier2_text_encode_glyph_lines_tail | The session owns clocked style cache, run bytes, shaper, environment revision and sent face cursor. Release entries at eviction, reset face cursor on whole recovery. Request metrics with AhMeasureRequest, receive AhMetrics. |
| 1 motion | ah_gestures_step_pointer, advance, take_commits, take_haptics, encode_gesture_tail, ah_layout_motion_observe | One gesture runtime per handle owns height handles, styles, recognizers and reorder state. Drain cues once. Detach releases node state. Observe committed geometry before sampling motion. |
| 1 colours | ah_dynamic_colours_set_dynamic_palette, apply_paint_roles, apply_text_roles, ah_material_collect_scope_invalidations | Palette owner copies both role arrays and tracks accent descendants and inverse edges. Scope cache belongs to encoder. Remove stale links on replacement and reset on refused frames. |
| 1 media | ah_symbols_encode_symbol, ah_video_encode_video_tail, ah_vectors_encode_vector_tail, ah_transforms_encode_transform_tail, press_or_external_href | Per-session live IDs drive upserts and removals. Each AhTail indexes its own rows. Freeze bytes with the frame. Resolve links against live engine and auth epoch. |
| 1 views | ah_native_views_encode_native_views_tail, decode_native_views_tail, live_native_view_payload | Own path flags and mounted IDs, retire removed and replaced nodes. Stage payload and flag changes together. The platform supplies capability results. |
| 1 navigation | ah_entries_delta_extract_entries_with, mark_back_incoming, encode_entries_tail, decode_entries_tail, predictive_back_enabled, columns_disjoint_for_occlusion, is_placeholder | Own ordered AhEntryDeltaRow output and temporary coverage walks. Borrow columns, popped visits and selected orders from the captured revision, discard temporary rows after encoding. |
| 1 dialogs | ah_dialogs_classify_press, reconcile, encode_dialog_tail, request_close_dialog | Session dialog store owns ordered stack, hidden roots, deferred invokers, closed set, request counter and last tail. Queue commands until acknowledged. Retire stale generations and clear cache on refusal. |
| 2 delta | ah_delta_encode_delta, encode_whole_from_snapshot, wire_role, rgba_to_argb | Encoder applies validated scene rows to the working snapshot, tracks roots, sent generations, children, inert, entries, quiet intervals, gestures, test IDs, scrolling and feature caches. Assemble in Rust wire order, return a length to flight. Invalidate all affected caches on refusal. |
| 3 flight | ah_flight_take_delta, acknowledge_delta, refuse_delta, has_pending_revision | Own one AhFlightState and byte loan. Coalesce pending turns behind a fresh sequence. Match sequence, revision and generation before settlement. Accepted engine ack releases loan, then flushes dialogs. Refusal invalidates caches and requests whole recovery. Theme-only publication settles locally. |
| 4 session | ah_lib_boot_with_kept_and_ibc, press, text_with_capture, submit, native_event, scroll, back_if_visit, pump_loader and ah_core_engine_boot | Session owns engine and loader, shown identity, error bytes, dark state, surface messages and optional carrier. Check the captured AhTarget before posting. Drain engine and pump loader. Publish the last completed turn even when later work refuses. |
| 5 window | ah_window_from_bytes, new_in_app, open_url_at, restore_nav_snapshot, sync_auth_fence_at, set_fold_geometry | App owns window names and wake registrations. The session owns its navigation snapshot, fold geometry and last seen epoch. Check fences before restoration, unregister on close. |
| 6 jni | ah_jni_* dispatch and AhRequest / AhCompletion | K owns operation order, refusal, cleanup and handle generation. The shim performs one requested VM operation. Release local refs per call, global refs on teardown and detach only a thread attached by this call. Pure VM table plumbing may remain untouched under PORTING.md. |

Break the engine/session cycle by lending a settled input snapshot and
returning explicit commands for the enclosing session to execute. The
session captures back top, guarded bit, popped visits, column rectangles
and selected orders when applying the revision. Delta observes those
values until the next take. The flight writer asks feature owners to
reset their caches. It never writes their private tables directly.
An unavailable dependency needs a named local K implementation, replaced
with an unchanged vendor copy when available. Delta now supplies the RGBA
rotation to the field writer from `delta/rgba.lsrk`.

The navigation manifest contributes `shared/visits_api.lsrk` to the
joined build. After flight installs its adapter, the lead connects
its snapshot publication and reset to `ah_popped_publish` and the
entry encoder's input to `ah_popped_view`. K owns the published
count and sequence. Session supplies the backing words and releases
them at teardown.

## Queue extensions

The effects release uses the current contiguous stores. For the
[segmented operations](EXPORTS.md#segmented-effects-queues), add the
chunks, issue, dispatch, outbound and rollover API files after the
existing active directory. Each is a single source. The root check
builds the proposed composition separately in scratch and compares
local-call output and HTTP unpacking against the existing release.
The group can then migrate callers without changing the frozen
record declarations or any other group's build order.

## Host protocol

As in delivery and filesystem, keep the operation cursor, budget, input
and scratch in K. Emit one AhRequest with operation, opaque handle,
range, flags and identity. The driver executes only that effect. Resume
with AhCompletion plus borrowed bytes. Require the issued session,
generation, ticket and operation before accepting a result. Read the
completed prefix once, retain any committed progress, never replay a
finished effect, and issue cleanup requests even after cancellation.
Test short output, stale completion, partial progress, failure, cancel
and retry. Android VM and device trials need their actual host. The
hostless path alone cannot qualify those tests.
