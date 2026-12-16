# Core engine ownership and parallel work

The lead owns shared files and the group currently marked `lead` in
GROUPS.tsv. Paint and engine are open for separate writers. Each can
use the published interfaces in EXPORTS.md immediately.
[GROUPS.tsv](GROUPS.tsv) gives each Rust path exactly one writer at
fa6a2bcc. The 20 groups cover 116 files and 61,400 lines using the brief's
counting convention. A group writes inside its own named directory, including
its oracle, checks, evidence and coverage rows. Report changes to the common
interface to the lead. Merge evidence by path. Keep Rust tests verbatim,
including fixtures in src and tests/support. Group dependencies order the
integrated build. Independent writers can use the frozen interface now.
All production groups can start against these declarations. In particular
the engine group can check lifecycle decisions independently of input and
publish. Needs gives integration order. The four test-only groups can now exercise the
partial engine through oracle/exercise.py. The native library includes
all landed K owners and the Rust bridge still supplies missing bodies. Published file assignments stay fixed.

## Frozen interface

[types.lsrk](types.lsrk) is the sole definition of shared engine records
and tagged alternatives. Only the lead changes it. Descriptors name state
in owner tables. They never contain pointers. Private implementation
details such as the set of spent wakes, the folded delta index or a draw
record's retirement cursor stay inside the implementing owner. Use private
checked constructors for capabilities, epochs, cursor positions and keys.
A descriptor supplied by a caller must pass the owner's checks before use.
The standard dependency names and IDs come from unchanged vendor snapshots.

* Use Ce names for types, ce_ for functions, CE_ for constants and
  test_ce_ for tests. Group-private helpers include the group name.
  Methods live with the Rust file that implements them. For example
  ce_inset_rgba(rgba, shadowed) returns a u32. Use the README names.
* With 3214567e import records directly for native64 and wasm32. In
  scratch place one unchanged types.lsrk beside the consumers. Use
  `from "types.lsrk" import CeStackInput` in each file that needs that
  name and import the provider's public functions by name. Keep the
  declarations and field order unchanged. The two independent consumers
  in oracle/records.py pass and return all 70 records and check all 335
  fields. The defining module also serves callers that keep a local
  Arena[Row] and pass it to a sibling taking edit rows: Arena[Row].
  Each of the 70 records also passes an edit through an imported
  two-element FixedArray. Lend its as_mut_slice() as a direct argument.
  Keep total padded record arrays within 4096 bytes per function.
  Use these borrowed rows for internal
  transfers during one invocation. Keep opaque session payloads and
  loans that outlive the invocation in the session owner.
  Use `laser test app.lsrk` and `laser build app.lsrk --lean
  --release --target=wasm32 -o app.wasm` or the explicit native64 target.
  The public Rust ABI still uses scalar values, slices and checked handles.
* Use a scratch join for private helpers and vendored internals shared
  by several groups. The lead also produces a single archive for the
  adapter. Whole record arguments and results alone require no join.
  Order is vendored prerequisites once each, types.lsrk once, then the
  transitive groups in TSV order, then the owner and test entry. Drop
  redundant sibling import lines in that scratch join. External record
  and sum definitions are owned exclusively by their dependency.
  A group can supply join.list, one production source per line in
  dependency order relative to its directory. Include local vendor
  prerequisites. Otherwise the lead uses top-level K files, with
  types first, excluding tests. See LEAD-NOTES.md for the check contract.
* Text travels as validated UTF-8 byte slices. Persistent strings use
  handles into the writer's pool. Use u32 lengths, offsets and indexes,
  u64 total bytes and tickets, raw u32 or u64 IEEE payloads, and generation
  high for slot keys. Zero is absent only for optional pool handles.
  Explicit presence preserves zero-valued IDs. A tagged row's tag follows
  Rust declaration order, starting at zero. Store the variant fields in
  the owner's payload table. Never index a table on an unvalidated tag.
* Internal resumable calls fill CeProgress. Status 0 means success, 1
  capacity, 2 invalid input, 3 pending host operation, 4 cancelled, 5
  domain refusal with a separate verdict. Preserve completed attempts and
  remaining credits. Published counts only the committed prefix. A trap
  discards unpublished state and makes charge unknown. Public functions
  retain the API's own verdict and error domains.

## Lifetimes

One K engine per construction retains the immutable plan, links and admission
result, generation, reply epoch and at most one open session. It selects DATA,
EDITS, ROUTES and SELECT once. It owns the bounded 16-event queue. Prepare
space before transferring an event. Process older arrivals before synchronous
requests. The source owner checks ticket, construction, generation and issuer
before consuming a reply. Reserve a turn and its diagnostic before settling.
Keep a due continuation on ordinary retry. Post committed effects in turn
order. Forget only the requested prefix and its refusal payloads.

Projection builds a candidate against one reader epoch. The publisher alone
advances the revision, holds its base until acknowledgement and promotes
commands with their matching stamp. Refusal preserves the shown snapshot.
Recheck generation and liveness at dispatch. On close, invalidate ingress and
wake handles, cancel outstanding work, drain the refused launch's retirement
before the open session's, then release retained images, reader roots, app
registration and plan. A yielded job retains IDs and generations, never views.
Each retained child transfers once or is released by its originating owner.

A host call returns CeRequest with a fresh serial, owner epoch, operation,
handle, payload and capacity. The host performs that operation once and
returns CeCompletion with matching identity, status, count and any resource
or data. The owner checks identity and bounds before consuming, decides
retry, and closes acquired resources on failure or cancellation. Preserve
the first error during cleanup. Never wake under a registry lock. Platform
text measurement, clock reads, lock primitives, JS execution and OS calls
are host operations. Rust has no policy role in this design.

## Dependencies and writer interfaces

Names in this table describe the join points. Inputs are immutable unless
the writer owns them. Each group can build its own direct oracle before the
full integration tests run.

| Group | K interface and state owner |
| --- | --- |
| paint | ce_inset_rgba, ce_paint, ce_vector, ce_tint, ce_stack_read, ce_stack_publish, ce_sides. Resolve selected paint, retain per-slot inputs, emit ordered side rows to the candidate. Consume or drop scratch after projection. |
| state | ce_window_new, ce_host_new, ce_record, ce_forget, ce_reason_key, ce_post_at, ce_take_posted, ce_restore_posted. Own window defaults, arm serial and clock samples, transferred event batches, log and refusal detail. |
| windows | ce_exact_app_register_window, ce_exact_app_broadcast_fence, ce_nav_snapshot_encode and decode. Own registrations, scheme, fenced URL, digest and wake list. Close replaced handles before unlocking and drain callbacks after unlocking. |
| fields | ce_carried, ce_place, ce_windowed_children, ce_keyed_put, ce_site_read. Project committed properties by slot and hold the keyed and development indexes for the projection lifetime. |
| native | ce_navigation_extract, ce_navigation_publish, ce_dialog_entry, ce_menus, ce_publish_tab_bars. Stage native rows, ancestry and menu order on a borrowed reader. Hand completed sets to projection. |
| snapshot | ce_plan_index_new, ce_project_static_snapshot_indexed, ce_style_snapshot, ce_dev_style_snapshot_eval_at. Own lexical frames, view paths, tracked reads, collections and style tree until snapshot release. Consume a committed session view. |
| viewport | ce_resize_with_sample, ce_update_owner, ce_scroll_clearance, ce_keyboard_settled. Validate environment and constraints, update the window via exclusive loan, return layout refusal without publishing a failed sample. |
| data | ce_deliver_reply, ce_clock_due, ce_work_events, ce_publish_module_value, ce_drive_ibex_calls. Own pending tickets, kept state, effects, subscriptions and calls. Transfer committed surface messages once. |
| routes | ce_session_routes, ce_replace, ce_reset, ce_dismiss, ce_post_back_fenced, ce_select_dialog_commands. Own visits, covered mounts, inspector, guards and replay fences. Emit navigation intent to session commit. |
| input | ce_dispatch, ce_prepare_list_viewports, ce_parse_core_gesture_commit, ce_collect_host_commands, ce_dispatch_native_reorder_drop. Own captured text, receiver and composition state. Translate checked inputs to actions and retain commands until ack or drain. |
| projection | ce_sites_new, ce_project, ce_stage, ce_image_sizes, ce_image_and_vector_rows. Own numbers, structural edits, staged items, native tables, image intrinsics and retained projection roots. Transfer validated candidates to publish. |
| publish | ce_settle, ce_take_revision, ce_acknowledge, ce_refuse, ce_set_row_pairs. Own shown base, outstanding revision, behind queue and keyed fold. Drop stale holds only after checking the matching stamp. |
| engine | ce_product, ce_open, ce_post, ce_run, ce_sync, ce_retire_step and ce_lifecycle_take_publication. Own construction, turn sequencing, engine loans, foreground records, spent wakes, queued resizes and final teardown. |
| drawing | ce_core_drawing_new, ce_requires_draws, ce_draw_issue, ce_draw_settle. Own canvas identities, resources, draw and scene flight as one publication, retire stale records. |
| origin | ce_new_origin, ce_apply_origin_writes, ce_replay_journal_event, ce_take_revision_with_terminal, ce_reload_terminal_plan. Own origin hooks, companion snapshot, reload transfer and ticket drain. |
| inspect | ce_compiled_new, ce_detail, ce_excluded, ce_canonical. Own source maps, locations, diagnostic history and canonical byte projection at quiescence. |
| contracts | Replay contract and column fixtures through ce_open, ce_run, ce_sync and revision APIs. Oracle owns scene and coordinate expectations. |
| geometry | Replay viewport, owner, region and inspector traces through ce_resize_with_sample and ce_update_owner. Oracle owns placement checks. |
| scroll | Replay allocation, edge, speed, refresh and regression workloads through ce_post and ce_run. Oracle owns cost and refusal observations. |
| traces | Replay deterministic action, queue, route and note campaigns against the engine API. Keep model state and seeded defects in the oracle. |

The engine join closes cycles via ordered events and candidate transfers.
For example the viewport group consumes the result of a drain requested
from engine, and the engine group schedules that drain. The publish group
implements revision decisions. The Engine trait implementation forwards
its entry points there. Later groups' test fixtures do not constrain the
order of earlier groups' independent production builds.

## Joined session build at aa4e82d684

The immutable types file and parent directory imports remain the
source of each shared layout. Select `--target=native64` for Lean
verification and `--owner CeSnapshotMount` for the native combined
archive. Owner selection implies native and disallows a simultaneous
target flag. Keep the ordinary wasm32 build. The independent owners
for projection, commands, receiver, publisher and drawing use distinct
symbol prefixes. Apply the routes consumer conversion after staging
all group modules. The ledger, queue and bound command payloads each
have one writer across these transforms.

## Joined owner selection at 3214567e

The production graph includes the snapshot session. Verify both
targets explicitly. For the native archive use
`laser build combined.lsrk --lean --owner CeSnapshotMount --release --emit-abi abi --static-lib abi/libcombined.a`.
For Wasm use `laser build combined.lsrk --lean --target=wasm32 --release -o combined.wasm`.
Use the frozen CeProjection record name for the projection data.
Selecting the snapshot owner supplies the session family and its row
types alongside the ordinary native exports. The declaration probe
continues to import types.lsrk independently of this archive.

The projection epoch and drawing resource ledger are separate native
owners. Bind them as ledger and drawing_ledger, respectively. The
joined data bridge lends the kept-ticket prefix to shared/loans.lsrk.
The publisher installs covered header keys in shared/covered_slots.lsrk
and input removes keys from that same prefix. Keep the route coverage
index separate, since it uses a different order for packed keys.
