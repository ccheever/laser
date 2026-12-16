# Apple integration notes

The frozen record file and the 47 path assignments are unchanged.
Commit ba7a3ec489 opened every group except lead. The lead yielded
snapshot to its landed writer at 9103dc16d5. Each group directory has its own ledger and check. Use that work when taking a group.
The lead runs the combined tests in scratch. Only a group writer updates
that group's implementation or report.

## Current handoff

The previous lead work landed on the shared branch. Its clean build at
2eb275736a stopped on the lead topology, snapshot grid and Canvas text
providers after 11.777 seconds. Merge the current `lane/apple-lead` branch
for the new provider checks and the complete snapshot assembly. A clean
local clone of port/exact3 with d30ebcf770 passed in 58.088 seconds.
It linked all 20 archives and exported 776 functions on each target.
The [build receipt](build-evidence.json) records both runs.

### Provider revisions

The lead uses plan/semantics/topology.lsrk, snapshot uses
scene/pixel_grid.lsrk and Canvas uses num/text.lsrk from 31a620780c.
Session still uses location/url.lsrk and the two plan/observe/vendor/num
files from aa4e82d684. The earlier Canvas list now agrees with upstream.
The lead checks the six published hashes and exposes those group releases
in scratch. Refresh each copy and its evidence together on adoption.

## Images

Keep the live `Session<CoreEngine>` with the captured callback and loader
in the provider. The producer that walked the image tables must also
supply the scoped `exact_scene_images::Snapshot` borrow. The current K
session, revision and target fields can check identity and generation.
They cannot lend either Rust value or extend its lifetime. No new numeric
record is warranted. Keep the existing provider calls until both owners
can lend their typed values. See [the provider request](NEEDS.md).

## Inputs

Keep AiRow private to the worker maps. The frozen records suffice.
Inputs and images are separate packages outside the 47 assigned sources.
Keep the two input archives in the input package's own manifest. The
session check exercises the dependent through Cargo.

## Imports by group

Use [EXPORTS.md](EXPORTS.md) for signatures and [NEEDS.md](NEEDS.md) for provider work. Each row below gives the Rust responsibility to replace, its shared K module and the affected file lengths. Paths are relative to the Exact3 root. A file may need several replacements. The new ledgers close four Canvas paths and two text tests. Adopted means one checked consumer uses the interface. Waiting counts exclude a path once its entire obligation is met.

## Lead

### Registry hooks

The lead imports the row-pair and settings operation tags from
[shared/hooks.lsrk](shared/hooks.lsrk) into the K dispatch code. These
two selectors are synchronous. Their native pointers stay in the public
registry. Pending engine and settings consumers remain listed separately.

### Revision reader

The C reader now selects descriptor pairs in `revision.lsrk`. It borrows
the provider's live scene. Session retention and acknowledgement are
separate operations in [shared/revisions.lsrk](shared/revisions.lsrk).

## Snapshot

Keep the two existing archives. The joined build uses observed_source()
for the raw table catalogue and the provider tier rules. Both
`apple_snapshot_tables` and `apple_snapshot_uikit` are present on both
targets. Lend the raw keys, table flags and spelling with PaintOrder, kind
and flags. K computes the tier. Typed field values, serde rules and stable
name storage are still needed. Report the focused tests separately from
the unfiltered suites. No frozen record change is needed.

Keep both libshot.a and libbranches.a, the existing frozen fields,
operation 310 and the UTF-8 visit completion. The joint check continues
to suppress each side independently. Use the shared revisions module
for identity, generation and release, and the reorder module for the
callback payload. A numeric handle cannot keep a typed array alive.
The scene provider must expose typed table loans, complete candidates,
failure diagnostics, whole revisions and fixture ownership. The
provider requests are recorded in [NEEDS.md](NEEDS.md). A name request
must expire the last name independently of the other loans. Keep the C
callback on the host.

### hooks

Import from [shared/hooks.lsrk](shared/hooks.lsrk). The operation constants select the host effect. Begin checks the input span. Finish consumes only a matching operation, session, generation and ticket.

`apple_shared_hook_reorder_visit`, `apple_shared_hook_begin`, `apple_shared_hook_finish`.

- `apple/src/snapshot.rs` (805) — `ExactReorderVisit`

### reorder

Import from [shared/reorder.lsrk](shared/reorder.lsrk). Collect synchronous UTF-8 loans before returning to the visitor. Keep the suffix when the ID ends before a group name.

`AppleVisited`, `apple_shared_reorder_collect`, `apple_shared_reorder_id`, `apple_shared_reorder_find`, `apple_shared_reorder_clear`.

- `apple/src/snapshot.rs` (805) — `ExactReorderRow`, `ExactReorderRowEmit`

### revisions

Import from [shared/revisions.lsrk](shared/revisions.lsrk). Find by identity and generation. A release consumes the loan. Replace the held scene and its rows together.

`apple_shared_revision_find`, `apple_shared_revision_lend`, `apple_shared_revision_live`, `apple_shared_revision_drop`, `apple_shared_held_install`.

- `apple/src/observation.rs` (80) — `Held`
- `apple/src/snapshot.rs` (805) — `RevisionLoan`, `Held`

## Gestures

Use the group's per-file limits. The bridge and store each have 40
refused faults. The other four files each have 24. The lead verifies
the 176 rows against the original fingerprints, seed, compiler pin and
result hashes. The extra three cases and Wasm allocation probes now run
in a separate scratch module. Keep the bounded owner and mutation inputs
unchanged. The frame and pending commit bytes stay in K. The provider
retains the original typed event batch until the next publish or drop.

The group runner calls `rustc --version` and builds a Rust motion rlib.
The native owner driver also invokes rustc for binding metadata.
The root fleet path now uses the existing gesture join and motion
schema separator directly. Keep the typed facade in the full suite.
If the group changes its source assembly, update those same helpers so
the aggregate continues to compile exactly the group’s K.

**Decision on the typed batch request at aa4e82d684.** Keep
`AppleGestureLoan` unchanged. The provider must lend the original
`&[GestureProgramEvent]`, including string-bearing commits, from publication
until the next publish or drop. Continue using the zero-based IDs for K
queue and visitor operations. Do not turn those IDs into addresses or keep
the visitor's borrowed bytes after callback return. The [motion request](NEEDS.md)
is still open. Its private sum and per-variant records in motion/types.lsrk
do not expose a contiguous borrowed Rust slice. I built
[the numeric reproducer](gestures/repro/event_loan.lsrk) on 3214567e.
The compiler rejected line 8 with `a borrowed slice cannot escape an owner method`.
Keep the typed batch loan and foreign callbacks in the provider facade and
the row partial until the provider and owner ABI can supply that view.
The full image test build reports E0308 in input_order_tests.rs at
105, 194, 252, 336, 420 and 498. The six calls pass None where take
expects a bool. navigation_tests.rs:127 reports E0502. These are
stock exact-apple-images test errors. Keep the unfiltered run and the
separate ABI test. No gesture adapter change is indicated.
The separate image consumer and both visitor tests passed with all nine
adapters in the joined profile. No change to the frozen records is needed.

The gesture adapter now uses the shared tags for haptic emission and
reorder visits. It passes the real row callback to the host visitor.
Each callback calls `collect_row`, which checks the nine fields and UTF-8,
then calls `apple_shared_reorder_collect` with owned row and byte arenas.
The K owner plans visits, projects IDs and clears both arenas. The host
still lends the C pointers and invokes the callbacks. Keep the visitor
ABI and node zero. The gesture lane owns its implementation and ledger.

`AppleGestureStore.publish_loans` imports the shared queue module as
`gesture_loans.lsrk`. It tags event references to avoid enqueuing cues
or commits a second time. `loan_id` reads the captured event index. The
typed event slice and the motion invocation remain in the host facade.

Run the root check to include the lead's additional tests. In the first
24-per-file sample, two exact-capacity comparisons, a success reply, two
viewport conditions, an incomplete row and a failed arena push survived.
The extra client tests both full queues, the publication count, invalid
viewport input and a partial row with an untouched output. The Wasm
client checks a 65,537-byte payload, then limits the allocator to one
page and requires a smaller retry on the same node to succeed.

### hooks

Import from [shared/hooks.lsrk](shared/hooks.lsrk). The operation constants select the host effect. Begin checks the input span. Finish consumes only a matching operation, session, generation and ticket.

`apple_shared_hook_haptic`, `apple_shared_hook_reorder_visit`, `apple_shared_hook_begin`, `apple_shared_hook_finish`.

- `apple/src/gestures.rs` (1500) — `ExactReorderVisit`, `HapticEmit`

### queues

Import from [shared/queues.lsrk](shared/queues.lsrk). Append motion loans for each batch, preserving the previous pending order. Detach filters only old rows. Take transfers a bounded prefix to the caller.

`AppleGestureLoan`, `apple_shared_gesture_record`, `apple_shared_gesture_at`, `apple_shared_gesture_take`.

- `apple/src/gestures.rs` (1500) — `AppleGestureSession.queues`

### reorder

Import from [shared/reorder.lsrk](shared/reorder.lsrk). Collect synchronous UTF-8 loans before returning to the visitor. Keep the suffix when the ID ends before a group name.

`AppleVisited`, `apple_shared_reorder_collect`, `apple_shared_reorder_id`, `apple_shared_reorder_find`, `apple_shared_reorder_clear`.

- `apple/src/gestures.rs` (1500) — `ExactReorderRow`, `ExactReorderRowEmit`

## Text

In the merged check, `stamps.validated("measure")` fell through to
`FileNotFoundError: text/lib/measure.lsrk`. The actual source is
`text/measure.lsrk`. Its published hash includes the earlier lead
driver. The lead now stages the recorded driver for sample validation
and executes the current v2 checks separately. On the next change to
the vectors, please fingerprint the rendered mutation input and handle
a mismatch at the root source path explicitly.

Keep the frozen layouts and publish all six archives in APPLE_LIBRARIES.
Retain the shaper and CTFont loans with the host, and the hash provider
request for RandomState. The bucket owner decides the selected slot.

### hooks

Import from [shared/hooks.lsrk](shared/hooks.lsrk). The operation constants select the host effect. Begin checks the input span. Finish consumes only a matching operation, session, generation and ticket.

`apple_shared_hook_styled_measure`, `apple_shared_hook_begin`, `apple_shared_hook_finish`.

- `apple/src/mac_text.rs` (213) — `StyledMeasure`
- `apple/src/text.rs` (253) — `StyledMeasure`

### labels

Import from [shared/labels.lsrk](shared/labels.lsrk). Store validated run bytes and span offsets in paired arenas. Keep the oldest-first cache policy within each eligible bucket.

`apple_shared_label_find`, `apple_shared_label_insert`, `apple_shared_measure_append`.

- `apple/src/mac_text.rs` (213) — `Labels.entries`
- `apple/src/text.rs` (253) — `PlatformStyledMeasure.runs`

### revisions

Import from [shared/revisions.lsrk](shared/revisions.lsrk). Find by identity and generation. A release consumes the loan. Replace the held scene and its rows together.

`apple_shared_revision_find`, `apple_shared_revision_lend`, `apple_shared_revision_live`, `apple_shared_revision_drop`.

- `apple/src/tier2_text.rs` (864) — `RevisionLoan`

### sessions

Import from [shared/sessions.lsrk](shared/sessions.lsrk). One session arena owns identity, generation and turn retention. Controller inputs are word loans for one dispatch. See window/README.md for the layout.

`apple_shared_session_find`, `apple_shared_session_open`, `apple_shared_session_turn`, `apple_shared_session_take`.

- `apple/src/text.rs` (253) — `SessionState`
- `apple/src/tier2_text.rs` (864) — `SessionState`

## Canvas

Keep `apple_canvas_surfaces` and `apple_canvas_preflight` in the
portable archive. Both are present in the native and Wasm builds. Use
the one-based drawing requests in plan order and validate all list loans
before delivery. The current sample uses the live v2 driver. The earlier
driver mismatch is resolved. No new archive or shared record is needed.

Keep the current shared layouts and worker-local acknowledgement slot.
The slot cannot replace the issued capability. Keep the live scene,
engine, loader, typed input, plan and carrier requirements for session.rs.
The waiting ledger counts only its outstanding work. Retain the eight
shared interfaces already in use.

### frames

Import from [shared/frames.lsrk](shared/frames.lsrk). Frame rows point into the command arena. An error row owns no commands. A pending draw token settles once.

`AppleFrameRow`, `apple_shared_frame_begin`, `apple_shared_frame_append`, `apple_shared_frame_find`, `apple_shared_frame_settle`.

- `apple/canvas/session.rs` (751) — `Frame.rows`, `SessionDrawing.acknowledgement`

### hooks

Import from [shared/hooks.lsrk](shared/hooks.lsrk). The operation constants select the host effect. Begin checks the input span. Finish consumes only a matching operation, session, generation and ticket.

`apple_shared_hook_styled_measure`, `apple_shared_hook_begin`, `apple_shared_hook_finish`.

- `apple/canvas/session.rs` (751) — `StyledMeasure`

### labels

Import from [shared/labels.lsrk](shared/labels.lsrk). Store validated run bytes and span offsets in paired arenas. Keep the oldest-first cache policy within each eligible bucket.

`apple_shared_measure_append`.

- `apple/canvas/session.rs` (751) — `PlatformStyledMeasure.runs`

### retirements

Import from [shared/retirements.lsrk](shared/retirements.lsrk). Keep recorder IDs in order. A full worker retains the front and disconnection clears all remaining IDs.

`AppleRetirement`, `apple_shared_retire_extend`, `apple_shared_retire_front`, `apple_shared_retire_post`.

- `apple/canvas/session.rs` (751) — `SessionDrawing.retirements`

### revisions

Import from [shared/revisions.lsrk](shared/revisions.lsrk). Find by identity and generation. A release consumes the loan. Replace the held scene and its rows together.

`apple_shared_revision_find`, `apple_shared_revision_lend`, `apple_shared_revision_live`, `apple_shared_revision_drop`.

- `apple/canvas/session.rs` (751) — `RevisionLoan`

### sessions

Import from [shared/sessions.lsrk](shared/sessions.lsrk). One session arena owns identity, generation and turn retention. Controller inputs are word loans for one dispatch. See window/README.md for the layout.

`apple_shared_session_find`, `apple_shared_session_open`, `apple_shared_session_turn`, `apple_shared_session_take`.

- `apple/canvas/session.rs` (751) — `SessionState`

### wakes

Import from [shared/wakes.lsrk](shared/wakes.lsrk). Hold through notification and return the release operation only for the last reference.

`apple_shared_wake_open`, `apple_shared_wake_hold`, `apple_shared_wake_signal`, `apple_shared_wake_drop`.

- `apple/canvas/session.rs` (751) — `Worker.Wake`

## Calls

### calls

Import from [shared/calls.lsrk](shared/calls.lsrk). Keep tickets sorted. Propose before delivery and commit only on acceptance. Take removes the row before completion or cancellation.

`AppleLiveCall`, `apple_shared_call_find`, `apple_shared_call_start`, `apple_shared_call_propose`, `apple_shared_call_commit`, `apple_shared_call_take`.

- `apple/src/app_modules.rs` (411) — `Pending.live`
- `apple/src/ibex_carrier.rs` (175) — `Pending.live`
- `apple/src/mac_calls.rs` (382) — `Pending.live`
- `apple/src/mac_calls/modules.rs` (106) — `Pending.live`
- `apple/tests/ibex_carrier.rs` (580) — `Pending.live`

### completions

Import from [shared/completions.lsrk](shared/completions.lsrk). Bind a ticket, inner ID and worker handle once. Consume before sending success, failure or cancellation to the worker.

`AppleNestedCompletion`, `apple_shared_nested_bind`, `apple_shared_nested_finish`.

- `apple/src/app_modules.rs` (411) — `Nested.complete`
- `apple/src/mac_calls/modules.rs` (106) — `Nested.complete`
- `apple/tests/ibex_carrier.rs` (580) — `Nested.complete`

### hooks

Import from [shared/hooks.lsrk](shared/hooks.lsrk). The operation constants select the host effect. Begin checks the input span. Finish consumes only a matching operation, session, generation and ticket.

`apple_shared_hook_receive`, `apple_shared_hook_cancel`, `apple_shared_hook_begin`, `apple_shared_hook_finish`.

- `apple/src/app_modules.rs` (411) — `Cancel`, `Receive`
- `apple/src/mac_calls.rs` (382) — `Cancel`, `Receive`
- `apple/tests/ibex_carrier.rs` (580) — `Cancel`, `Receive`

### jobs

Import from [shared/jobs.lsrk](shared/jobs.lsrk). Retain opaque engine and VM loans under the outer ticket. Return replaced loans and detach before resuming a job.

`ApplePausedJob`, `apple_shared_job_find`, `apple_shared_job_put`, `apple_shared_job_take`.

- `apple/src/mac_calls.rs` (382) — `Jobs.live`
- `apple/src/mac_calls/modules.rs` (106) — `Jobs.live`
- `apple/tests/ibex_carrier.rs` (580) — `Jobs.live`

### mailbox

Import from [shared/mailbox.lsrk](shared/mailbox.lsrk). Store owned request handles in send order. The receiver takes a request before performing its selected operation.

`AppleWorkerPacket`, `AppleMailbox`, `apple_shared_mailbox_open`, `apple_shared_mailbox_send`, `apple_shared_mailbox_receive`, `apple_shared_mailbox_close`.

- `apple/src/mac_calls.rs` (382) — `Worker.requests`
- `apple/src/mac_calls/modules.rs` (106) — `Worker.requests`
- `apple/tests/ibex_carrier.rs` (580) — `Worker.requests`

### notices

Import from [shared/notices.lsrk](shared/notices.lsrk). Copy targets and argument bytes into one owned slab. Dispatch a start or cancellation from its stored kind and release the batch after delivery.

`AppleOwnedNotice`, `apple_shared_notice_start`, `apple_shared_notice_cancel`, `apple_shared_notice_operation`, `apple_shared_notice_clear`.

- `apple/src/app_modules.rs` (411) — `Notice`
- `apple/src/mac_calls.rs` (382) — `Notice`
- `apple/src/mac_calls/modules.rs` (106) — `Notice`
- `apple/tests/ibex_carrier.rs` (580) — `Notice`

### revisions

Import from [shared/revisions.lsrk](shared/revisions.lsrk). Find by identity and generation. A release consumes the loan. Replace the held scene and its rows together.

`apple_shared_revision_find`, `apple_shared_revision_lend`, `apple_shared_revision_live`, `apple_shared_revision_drop`.

- `apple/tests/ibex_carrier.rs` (580) — `RevisionLoan`

### sessions

Import from [shared/sessions.lsrk](shared/sessions.lsrk). One session arena owns identity, generation and turn retention. Controller inputs are word loans for one dispatch. See window/README.md for the layout.

`apple_shared_session_find`, `apple_shared_session_open`, `apple_shared_session_turn`, `apple_shared_session_take`.

- `apple/src/app_modules.rs` (411) — `SessionState`
- `apple/src/ibex_carrier.rs` (175) — `SessionState`
- `apple/src/mac_calls.rs` (382) — `SessionState`
- `apple/tests/ibex_carrier.rs` (580) — `SessionState`

### wakes

Import from [shared/wakes.lsrk](shared/wakes.lsrk). Hold through notification and return the release operation only for the last reference.

`apple_shared_wake_open`, `apple_shared_wake_hold`, `apple_shared_wake_signal`, `apple_shared_wake_drop`.

- `apple/src/mac_calls.rs` (382) — `Worker.Wake`
- `apple/tests/ibex_carrier.rs` (580) — `Worker.Wake`

## Window

The controller consumer in `apple/src/window/controller.rs` (76 lines) now uses `window/controller/entry.lsrk` and `apple_shared_session_controller` from `shared/sessions.lsrk`. Replace both macro bodies with the call in `window/oracle/controller_shim.rs`. K selects the operation, keyboard presence, layout defaults and payload. Keep the engine operation and resize recorder in their own rows. See the skip and replacement results in window/evidence.json.

### columns

Import from [shared/columns.lsrk](shared/columns.lsrk). Copy settled columns in engine order up to the smaller of the loan length and capacity. Never write the unused suffix.

`apple_shared_column_push`, `apple_shared_column_at`, `apple_shared_column_copy`.

- `apple/src/viewport.rs` (359) — `ColumnRectC`
- `apple/tests/layout_env_abi_1245.rs` (354) — `ColumnRectC`

### hooks

Import from [shared/hooks.lsrk](shared/hooks.lsrk). The operation constants select the host effect. Begin checks the input span. Finish consumes only a matching operation, session, generation and ticket.

`apple_shared_hook_measure`, `apple_shared_hook_styled_measure`, `apple_shared_hook_begin`, `apple_shared_hook_finish`.

- `apple/src/window.rs` (1491) — `StyledMeasure`, `PlatformMeasure`
- `apple/src/window/launch.rs` (61) — `StyledMeasure`
- `apple/tests/window_abi_1212.rs` (379) — `PlatformMeasure`

### labels

Import from [shared/labels.lsrk](shared/labels.lsrk). Store validated run bytes and span offsets in paired arenas. Keep the oldest-first cache policy within each eligible bucket.

`apple_shared_measure_append`.

- `apple/src/window.rs` (1491) — `PlatformStyledMeasure.runs`

### revisions

Import from [shared/revisions.lsrk](shared/revisions.lsrk). Find by identity and generation. A release consumes the loan. Replace the held scene and its rows together.

`apple_shared_revision_find`, `apple_shared_revision_lend`, `apple_shared_revision_live`, `apple_shared_revision_drop`, `apple_shared_held_install`.

- `apple/src/viewport.rs` (359) — `RevisionLoan`
- `apple/src/window.rs` (1491) — `Held`
- `apple/tests/layout_env_abi_1245.rs` (354) — `RevisionLoan`, `Held`
- `apple/tests/window_abi_1212.rs` (379) — `RevisionLoan`, `Held`

### sessions

Import from [shared/sessions.lsrk](shared/sessions.lsrk). One session arena owns identity, generation and turn retention. Controller inputs are word loans for one dispatch. See window/README.md for the layout.

`AppleControllerRequest`, `apple_shared_session_find`, `apple_shared_session_open`, `apple_shared_session_turn`, `apple_shared_session_take`, `apple_shared_session_controller`.

- `apple/src/viewport.rs` (359) — `SessionState`, `ControllerRequest`
- `apple/src/window.rs` (1491) — `SessionState`, `ControllerRequest`
- `apple/tests/layout_env_abi_1245.rs` (354) — `SessionState`, `ControllerRequest`
- `apple/tests/window_abi_1212.rs` (379) — `SessionState`, `ControllerRequest`

### wakes

Import from [shared/wakes.lsrk](shared/wakes.lsrk). Hold through notification and return the release operation only for the last reference.

`apple_shared_wake_open`, `apple_shared_wake_hold`, `apple_shared_wake_signal`, `apple_shared_wake_drop`.

- `apple/src/window.rs` (1491) — `WakeBox`
- `apple/src/window/launch.rs` (61) — `WakeBox`
- `apple/tests/window_abi_1212.rs` (379) — `WakeBox`

### windows

Import from [shared/windows.lsrk](shared/windows.lsrk). Own URL, target and navigation bytes until replacement. Keep one app hold per window and release the last handle once.

`apple_shared_window_intent`, `apple_shared_window_span`, `apple_shared_window_nav`, `apple_shared_app_open`, `apple_shared_app_retain`, `apple_shared_app_release`.

- `apple/src/window.rs` (1491) — `WindowIo`, `AppHandle`
- `apple/src/window/launch.rs` (61) — `AppHandle`
- `apple/tests/window_abi_1212.rs` (379) — `AppHandle`

## Session

The controller consumer in `apple/src/window/controller.rs` (76 lines) now uses `window/controller/entry.lsrk` and `apple_shared_session_controller` from `shared/sessions.lsrk`. Replace both macro bodies with the call in `window/oracle/controller_shim.rs`. K selects the operation, keyboard presence, layout defaults and payload. Keep the engine operation and resize recorder in their own rows. See the skip and replacement results in window/evidence.json.

### calls

Import from [shared/calls.lsrk](shared/calls.lsrk). Keep tickets sorted. Propose before delivery and commit only on acceptance. Take removes the row before completion or cancellation.

`AppleLiveCall`, `apple_shared_call_find`, `apple_shared_call_start`, `apple_shared_call_propose`, `apple_shared_call_commit`, `apple_shared_call_take`.

- `apple/src/lib.rs` (1039) — `Pending.live`

### exchanges

Import from [shared/exchanges.lsrk](shared/exchanges.lsrk). Replace by name in byte order and return the previous loan for release. Cancellation looks up the first name for the ticket.

`AppleCarried`, `apple_shared_exchange_find`, `apple_shared_exchange_cancel`, `apple_shared_exchange_put`.

- `apple/src/drive.rs` (278) — `SessionState.carried`
- `apple/src/lib.rs` (1039) — `SessionState.carried`
- `apple/src/tests.rs` (909) — `SessionState.carried`

### frames

Import from [shared/frames.lsrk](shared/frames.lsrk). Frame rows point into the command arena. An error row owns no commands. A pending draw token settles once.

`AppleFrameRow`, `apple_shared_frame_begin`, `apple_shared_frame_append`, `apple_shared_frame_find`, `apple_shared_frame_settle`.

- `apple/src/lib.rs` (1039) — `Frame.rows`, `SessionDrawing.acknowledgement`

### hooks

Import from [shared/hooks.lsrk](shared/hooks.lsrk). The operation constants select the host effect. Begin checks the input span. Finish consumes only a matching operation, session, generation and ticket.

`apple_shared_hook_settings`, `apple_shared_hook_clipboard`, `apple_shared_hook_haptic`, `apple_shared_hook_settle`, `apple_shared_hook_row_pairs`, `apple_shared_hook_reorder_visit`, `apple_shared_hook_measure`, `apple_shared_hook_styled_measure`, `apple_shared_hook_begin`, `apple_shared_hook_finish`.

- `apple/src/captured_session.rs` (151) — `SessionState.settle`
- `apple/src/core_product.rs` (229) — `StyledMeasure`, `PlatformMeasure`, `SessionState.settle`, `Registry.settings`, `Registry.row_pairs`
- `apple/src/lib.rs` (1039) — `StyledMeasure`, `PlatformMeasure`, `ExactReorderVisit`, `HapticEmit`, `SessionState.settle`, `ClipboardEmit`, `Registry.settings`, `Registry.row_pairs`
- `apple/src/settings.rs` (100) — `Registry.settings`
- `apple/src/tests.rs` (909) — `PlatformMeasure`, `SessionState.settle`, `ClipboardEmit`
- `apple/tests/core_product.rs` (165) — `PlatformMeasure`

### labels

Import from [shared/labels.lsrk](shared/labels.lsrk). Store validated run bytes and span offsets in paired arenas. Keep the oldest-first cache policy within each eligible bucket.

`apple_shared_label_find`, `apple_shared_label_insert`, `apple_shared_measure_append`.

- `apple/src/core_product.rs` (229) — `Labels.entries`
- `apple/src/lib.rs` (1039) — `PlatformStyledMeasure.runs`

### reorder

Import from [shared/reorder.lsrk](shared/reorder.lsrk). Collect synchronous UTF-8 loans before returning to the visitor. Keep the suffix when the ID ends before a group name.

`AppleVisited`, `apple_shared_reorder_collect`, `apple_shared_reorder_id`, `apple_shared_reorder_find`, `apple_shared_reorder_clear`.

- `apple/src/lib.rs` (1039) — `ExactReorderRow`, `ExactReorderRowEmit`

### revisions

Import from [shared/revisions.lsrk](shared/revisions.lsrk). Find by identity and generation. A release consumes the loan. Replace the held scene and its rows together.

`apple_shared_revision_find`, `apple_shared_revision_lend`, `apple_shared_revision_live`, `apple_shared_revision_drop`, `apple_shared_held_install`.

- `apple/src/lib.rs` (1039) — `RevisionLoan`
- `apple/src/native.rs` (193) — `RevisionLoan`
- `apple/src/tests.rs` (909) — `RevisionLoan`, `Held`
- `apple/tests/core_product.rs` (165) — `RevisionLoan`
- `apple/tests/native.rs` (146) — `RevisionLoan`

### sessions

Import from [shared/sessions.lsrk](shared/sessions.lsrk). One session arena owns identity, generation and turn retention. Controller inputs are word loans for one dispatch. See window/README.md for the layout.

`apple_shared_session_find`, `apple_shared_session_open`, `apple_shared_session_turn`, `apple_shared_session_take`.

- `apple/src/captured_session.rs` (151) — `SessionState`, `TurnRetention`
- `apple/src/core_product.rs` (229) — `SessionState`
- `apple/src/drive.rs` (278) — `SessionState`, `TurnRetention`
- `apple/src/lib.rs` (1039) — `SessionState`, `TurnRetention`
- `apple/src/native.rs` (193) — `SessionState`
- `apple/src/tests.rs` (909) — `SessionState`, `TurnRetention`
- `apple/tests/core_product.rs` (165) — `SessionState`
- `apple/tests/native.rs` (146) — `SessionState`

### wakes

Import from [shared/wakes.lsrk](shared/wakes.lsrk). Hold through notification and return the release operation only for the last reference.

`apple_shared_wake_open`, `apple_shared_wake_hold`, `apple_shared_wake_signal`, `apple_shared_wake_drop`.

- `apple/src/lib.rs` (1039) — `WakeBox`

### windows

Import from [shared/windows.lsrk](shared/windows.lsrk). Own URL, target and navigation bytes until replacement. Keep one app hold per window and release the last handle once.

`apple_shared_window_intent`, `apple_shared_window_span`, `apple_shared_window_nav`, `apple_shared_app_open`, `apple_shared_app_retain`, `apple_shared_app_release`.

- `apple/src/core_product.rs` (229) — `AppHandle`
- `apple/src/lib.rs` (1039) — `WindowIo`

## Contracts

No shared storage import. Keep both checks against the pinned files.
The stock and adapted suites each fail
`applier_and_swift_stay_within_their_ceilings` with 23,066 Swift lines
against 23,000, and `source_limits_and_session_ownership_hold` with
`apple/native-views/ModuleCarrier.swift contains process state: static var`.
These require a change in the upstream Swift sources. Preserve the
original limits and checks on this pin.

## Shared storage on 3214567e

See SEAMS.tsv and shared/waiting.tsv for every affected path. Copy the named
shared module and the frozen types.lsrk unchanged into the same scratch
directory as the importing K file. Import each frozen type from types.lsrk.
Import each added row directly from its defining module.
Keep the arenas with the caller. A returned index is valid until the next
edit. A published interface is ready to import. Coverage stays partial until
the caller and its Rust comparison use it.

| Group | Modules in shared/ |
| --- | --- |
| calls | calls, completions, hooks, jobs, mailbox, notices, revisions, sessions, wakes |
| canvas | frames, hooks, labels, retirements, revisions, sessions, wakes |
| gestures | hooks, queues, reorder |
| lead | hooks |
| session | calls, exchanges, frames, hooks, labels, reorder, revisions, sessions, wakes, windows |
| snapshot | hooks, reorder, revisions |
| text | hooks, labels, revisions, sessions |
| window | columns, hooks, labels, revisions, sessions, wakes, windows |
| contracts | No shared type change. The tests inspect source directly. |

### Session, window, calls, text and canvas

Import AppleSession from types.lsrk and apple_shared_session_open,
apple_shared_session_find, apple_shared_session_turn and
apple_shared_session_take from sessions.lsrk. Replace the separate
SessionState identity, turn-retention mode and optional owner slots with one
row. Use a fresh generation on reuse. Detach once before dropping the loader,
window, modules and drawing resources. A failed boot can retain an error with
no engine. Keeping turns survives a read and finish pair.

### Lead, session, snapshot, gestures, text, canvas, calls and window

Import AppleRequest and AppleCompletion. Use apple_shared_hook_begin and
apple_shared_hook_finish from hooks.lsrk for the pending callback and its
completion. Choose apple_shared_hook_settle, apple_shared_hook_row_pairs,
apple_shared_hook_settings, apple_shared_hook_clipboard,
apple_shared_hook_haptic, apple_shared_hook_reorder_visit,
apple_shared_hook_measure, apple_shared_hook_styled_measure,
apple_shared_hook_draw_reply, apple_shared_hook_receive,
apple_shared_hook_cancel, apple_shared_hook_wake or apple_shared_hook_release
for the host operation. These replace stored C function pointers in K. The
shim maps handles to the host operations. It must copy borrowed bytes during
the call. Visit remains operation 310. A failed reply consumes a matching
request.

### Lead, session, snapshot, window, canvas, calls and text

Import AppleRevision and AppleHeld with apple_shared_revision_lend,
apple_shared_revision_find, apple_shared_revision_live,
apple_shared_revision_drop and apple_shared_held_install from revisions.lsrk.
Use the arena for outstanding revision loans and the Held ready bits for both
lazy orders. Drop only the exact issued tuple. Several loans can name the same
revision. The scene owner still lends the typed data.

### Window, session, canvas and calls

Import AppleWake and apple_shared_wake_open, apple_shared_wake_hold,
apple_shared_wake_signal and apple_shared_wake_drop from wakes.lsrk. Replace
the retained wake and release decision in WakeBox and worker Wake. Serialize
edits with the owning queue. Keep one hold per in-flight wake. Save the handle
before dropping and call release only for operation 701. The K row does not
synchronize threads.

### Text, session, canvas and window

Import AppleLabel and AppleMetrics with apple_shared_label_find and
apple_shared_label_insert from labels.lsrk. Each hash bucket owns three K
arenas for labels, bytes and answers. Replace the eight-entry VecDeque with
these arenas. Pass a canonical paragraph equality key, never the bucket hash.
Only admit eligible runs. A hit returns the answer index, a miss rows.len.
Hits leave order unchanged. Finite results evict the oldest at eight. For
styled measurement, import AppleMeasure and AppleSpan as well. Use
apple_shared_measure_append from labels.lsrk in place of separate text offset
and byte slab appends. runs is the first span index. A refused append leaves
both arenas and the run count unchanged.

### Window and session

Import AppleWindowIo and AppleSpan with apple_shared_window_intent,
apple_shared_window_span and apple_shared_window_nav from windows.lsrk. Use
one K byte arena for the URL and target and a separate one for exported
navigation. The three u32 fields are byte lengths. Replace the two retained
strings and Vec. Pass the available byte limit to apple_shared_window_intent.
A failed replacement leaves every previously published byte intact. For the
app handle import AppleApp and apple_shared_app_open, apple_shared_app_retain
and apple_shared_app_release from windows.lsrk. Count one app hold per
attached window. Release operation 2 frees the last plan handle.

### Canvas and session

Import AppleFrame, AppleRowInfo, AppleDrawCommand and AppleDrawing from
types.lsrk. Import AppleFrameRow, apple_shared_frame_begin,
apple_shared_frame_append, apple_shared_frame_find and
apple_shared_frame_settle from frames.lsrk. Replace Frame.rows and each
command Vec with the K row arena and a single command arena. Stage a command
run before appending the row. Pass its starting index. Error rows have no
commands. Keep the paired acknowledgements with the engine and clear the
pending token once on settlement.

### Gestures, snapshot and session

Import AppleReorderRow and AppleSpan from types.lsrk. Import AppleVisited,
apple_shared_reorder_collect, apple_shared_reorder_find,
apple_shared_reorder_id and apple_shared_reorder_clear from reorder.lsrk.
Replace the visitor's Vec of row and string pairs with the two K arenas.
Validate the complete UTF-8 loan before collection. The id_len field splits
the ID from its optional group. It does not limit the number of bytes to
retain. A failed append rolls back both arenas. Clear after the descriptor
projection finishes. This does not change the visitor ABI, the gesture
operation range or the frozen row.

### Calls and session

Import AppleCall and ApplePending from types.lsrk. Import AppleLiveCall,
apple_shared_call_start, apple_shared_call_find, apple_shared_call_propose,
apple_shared_call_commit and apple_shared_call_take from calls.lsrk. Replace
Pending.live, next and the stream sequence with the K ticket arena. Ask the
engine to accept the proposed sequence before committing it. A nested
completion cannot publish. Detach before dispatching a completion or
cancellation. The engine still owns the actual capability and the shape owner
supplies the shape ID.

### Session and drive

Import AppleExchange from types.lsrk. Import the AppleCarried row,
apple_shared_exchange_put, apple_shared_exchange_find and
apple_shared_exchange_cancel from exchanges.lsrk. Replace the carried BTreeMap
with a label arena and a sorted row arena. The old handle is returned for
release on replacement. Cancellation finds the first name in byte order for a
ticket. Neither lookup consumes a row. Loaders still translate the handle to
the live exchange.

## Integration history

The following results describe earlier compiler pins and group revisions.
Use the current group sections above for imports.

### Initial group conventions

All 33 frozen records passed cross-module calls by value on compiler
2f0700f0. Both modules must import the canonical file. See PLAN.md for
the exceptions. Keep native exports distinct across groups, including
transitive vendor exports. Use the Laser symbol prefix option when needed.

The aggregate check runs a landed group's check.sh from its own directory,
with the shared types one directory up. A default run should leave its
release archives under CARGO_TARGET_DIR. To identify them unambiguously
write their paths, one per line, to APPLE_LIBRARIES when that variable
is set. Paths may be absolute or relative to CARGO_TARGET_DIR.
For `./check.sh build`, publish every archive in the
[manifest inventory](oracle/group_stage.py). If output paths change,
list the replacements in your notes for the lead. The default suite
can also discover archives outside Cargo's debug and release trees.
Keep build output and generated bindings in scratch.

The pinned Swift ceiling and ModuleCarrier state checks fail on stock and
adapted default Cargo runs. Keep both diagnostics visible.

### Snapshot history

Snapshot is the lead's second group. Consumers may use the preorder,
parent, place, extent and reorder operations described in the snapshot
directory. Use a separate parent-presence bit. Node zero and u32 maximum
are valid identifiers. Reorder callbacks receive a synchronous row loan.

### Integration at 3b5476346

The checkout's compiler crates match update 4, 9d7587d8. All 33 shared
records passed the four-backend probe again. Plain float fields now
compile too. Keep all shared names and layouts unchanged. Native owners
still require a standalone source and edited record arguments still
cannot cross modules. Internal arenas now work in the lead's Wasm replay.

The four lead and snapshot archives link together. No other published
group directory or pending type request was present on the integration
branch. Apple auth, inputs, stamp, tool and world are separate Rust
packages outside the published 47 paths.

### Gestures history

At 7ed7c602a I reviewed the request in gestures/NOTES.md. Keep
AppleReorderRow and the other shared records unchanged. Operations
310 through 315 fit the reserved gesture range. Keep the cursor local
to the session and the row and ID loans synchronous. Preserve both
zero and u32 maximum as node IDs and the u64 maximum display tick.

The independent gesture run used the original snapshot producer for
the two native visitor tests and the image consumer. The lead owns the
additional check pairing the snapshot adapter with the gesture and
motion libraries. Leave the gesture ledger with its current writer.

The first independent replay in this lane failed while linking arm 1
with ld64.lld. The Xcode SDK's libm.tbd and libSystem.tbd both reported
`4:20: error: unknown target` for arm64e.x1-macos. The aggregate driver
now supplies `CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld` to the gesture check
on Darwin so Clang uses Apple ld. Please use the same environment for
the standalone `laser test` invocation on Darwin if your launcher does
not already supply it. Keep all three native and interpreter arms.

The retry passed 187 cases on all four backends and matched all 179
adapted observations. The lead corrected the exported viewport macro,
the generated image revision import and the image ordinal projection.
The nine-adapter run now passes both visitor cases and the image ABI
consumer. The original Apple images lib test build fails on six
`session.take(None)` calls in input_order_tests.rs (E0308, expected
bool) and navigation_tests.rs:127 (E0502, conflicting borrows). The
unmodified workspace has the same errors. Keep the full run red and
the focused comparison separate. No gesture source change is needed.

### Compiler 335a4d45

At ae77a21b1 the shared types and assignments are unchanged. Import
all required records from types.lsrk, including for native owners.
All 33 passed by value, by edit, through edited arenas and through
native read-only and writable slices. The owner still needs its
executable helpers in the entry module. See PLAN.md. Gestures has no
additional type request. Keep the application-specific role and kind
catalogues distinct from the image schema.
