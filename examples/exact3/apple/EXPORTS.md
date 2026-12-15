# Stable Apple K interfaces

Vendor [types.lsrk](types.lsrk) and the modules you use unchanged as siblings. Import the frozen records directly from types.lsrk. Import each additional record and function from the module that defines it. Each existing record name fixes its layout. New layouts get new names. Indices and borrowed spans expire on owner edits. Handles to engine, motion, VM and scene values stay with their provider.

## Frozen records

`AppleSpan`, `AppleRequest`, `AppleCompletion`, `AppleProgress`, `AppleRegistry`, `AppleIdentifier`, `AppleCursor`, `AppleRevision`, `AppleSession`, `AppleExchange`, `AppleTarget`, `AppleViewport`, `AppleColumnRect`, `AppleWindowIo`, `AppleApp`, `AppleCommand`, `AppleWake`, `AppleHeld`, `ApplePixelRect`, `AppleReorderRow`, `AppleGesture`, `AppleMetrics`, `AppleMeasure`, `AppleLabel`, `AppleFont`, `AppleDrawing`, `AppleFrame`, `AppleRowInfo`, `AppleDrawCommand`, `ApplePending`, `AppleNotice`, `AppleCall`, `AppleWorker`.

## calls

[shared/calls.lsrk](shared/calls.lsrk) · [Client](shared/tests/calls.lsrk)

Keep tickets sorted. Propose before delivery and commit only on acceptance. Take removes the row before completion or cancellation.

```text
pub pub record AppleLiveCall:
	ticket: u64
	call: AppleCall
pub pub fn apple_shared_call_find(rows: Arena[AppleLiveCall], ticket: u64) -> u32:
pub pub fn apple_shared_call_start(edit owner: ApplePending, edit rows: Arena[AppleLiveCall], capability: u64, shape: u32, completion: u64) -> u64:
pub pub fn apple_shared_call_propose(rows: Arena[AppleLiveCall], ticket: u64) -> u64:
pub pub fn apple_shared_call_commit(edit rows: Arena[AppleLiveCall], ticket, sequence: u64, accepted: bool) -> bool:
pub pub fn apple_shared_call_take(edit owner: ApplePending, edit rows: Arena[AppleLiveCall], ticket: u64, edit result: AppleCall) -> bool:
```

## columns

[shared/columns.lsrk](shared/columns.lsrk) · [Client](shared/tests/columns.lsrk)

Copy settled columns in engine order up to the smaller of the loan length and capacity. Never write the unused suffix.

```text
pub pub fn apple_shared_column_push(edit rows: Arena[AppleColumnRect], column, x_px, width_px: u32, visible: bool) -> bool:
pub pub fn apple_shared_column_at(rows: Arena[AppleColumnRect], index: u32) -> AppleColumnRect:
	requires index<rows.len
pub pub fn apple_shared_column_copy(session, output, loaded, supported: bool, rows: Arena[AppleColumnRect], cap: u64, edit dst: Arena[AppleColumnRect]) -> u32:
```

## completions

[shared/completions.lsrk](shared/completions.lsrk) · [Client](shared/tests/completions.lsrk)

Bind a ticket, inner ID and worker handle once. Consume before sending success, failure or cancellation to the worker.

```text
pub pub record AppleNestedCompletion:
	worker: u64
	ticket: u64
	id: u64
	kind: u32
	payload: u64
pub pub fn apple_shared_nested_bind(worker, ticket, id: u64) -> AppleNestedCompletion:
pub pub fn apple_shared_nested_finish(edit slot: AppleNestedCompletion, ticket, id: u64, kind: u32, payload: u64, edit send: AppleNestedCompletion) -> bool:
```

## exchanges

[shared/exchanges.lsrk](shared/exchanges.lsrk) · [Client](shared/tests/exchanges.lsrk)

Replace by name in byte order and return the previous loan for release. Cancellation looks up the first name for the ticket.

```text
pub pub record AppleCarried:
	exchange: AppleExchange
	ticket: u64
pub pub fn apple_shared_exchange_find(rows: Arena[AppleCarried], data: Arena[u8], key: Slice[u8]) -> u32:
pub pub fn apple_shared_exchange_cancel(rows: Arena[AppleCarried], ticket: u64) -> u32:
pub pub fn apple_shared_exchange_put(edit rows: Arena[AppleCarried], edit data: Arena[u8], key: Slice[u8], handle, ticket: u64, edit previous: u64) -> bool:
```

## frames

[shared/frames.lsrk](shared/frames.lsrk) · [Client](shared/tests/frames.lsrk)

Frame rows point into the command arena. An error row owns no commands. A pending draw token settles once.

```text
pub pub record AppleFrameRow:
	meta: AppleRowInfo
	first: u32
	count: u32
	error: u32
pub pub fn apple_shared_frame_begin(rows: Arena[AppleFrameRow], scene: u64, whole, only: bool) -> AppleFrame:
pub pub fn apple_shared_frame_append(edit frame: AppleFrame, edit rows: Arena[AppleFrameRow], commands: Arena[AppleDrawCommand], meta: AppleRowInfo, first, error: u32) -> bool:
pub pub fn apple_shared_frame_find(frame: AppleFrame, rows: Arena[AppleFrameRow], node, generation: u32) -> u32:
pub pub fn apple_shared_frame_settle(edit owner: AppleDrawing, token: u64) -> bool:
```

## hooks

[shared/hooks.lsrk](shared/hooks.lsrk) · [Client](shared/tests/hooks.lsrk)

The operation constants select the host effect. Begin checks the input span. Finish consumes only a matching operation, session, generation and ticket.

```text
pub pub fn apple_shared_hook_settings() -> u32:
pub pub fn apple_shared_hook_clipboard() -> u32:
pub pub fn apple_shared_hook_haptic() -> u32:
pub pub fn apple_shared_hook_settle() -> u32:
pub pub fn apple_shared_hook_row_pairs() -> u32:
pub pub fn apple_shared_hook_reorder_visit() -> u32:
pub pub fn apple_shared_hook_measure() -> u32:
pub pub fn apple_shared_hook_styled_measure() -> u32:
pub pub fn apple_shared_hook_draw_reply() -> u32:
pub pub fn apple_shared_hook_receive() -> u32:
pub pub fn apple_shared_hook_cancel() -> u32:
pub pub fn apple_shared_hook_wake() -> u32:
pub pub fn apple_shared_hook_release() -> u32:
pub pub fn apple_shared_hook_begin(edit pending: AppleRequest, request: AppleRequest, capacity: u32) -> bool:
pub pub fn apple_shared_hook_finish(edit pending: AppleRequest, reply: AppleCompletion) -> bool:
```

## jobs

[shared/jobs.lsrk](shared/jobs.lsrk) · [Client](shared/tests/jobs.lsrk)

Retain opaque engine and VM loans under the outer ticket. Return replaced loans and detach before resuming a job.

```text
pub pub record ApplePausedJob:
	ticket: u64
	capability: u64
	call: u64
pub pub fn apple_shared_job_find(rows: Arena[ApplePausedJob], ticket: u64) -> u32:
pub pub fn apple_shared_job_put(edit worker: AppleWorker, edit rows: Arena[ApplePausedJob], value: ApplePausedJob, edit prior: ApplePausedJob) -> u32:
pub pub fn apple_shared_job_take(edit worker: AppleWorker, edit rows: Arena[ApplePausedJob], ticket: u64, edit job: ApplePausedJob) -> bool:
```

## labels

[shared/labels.lsrk](shared/labels.lsrk) · [Client](shared/tests/labels.lsrk)

Store validated run bytes and span offsets in paired arenas. Keep the oldest-first cache policy within each eligible bucket.

```text
pub pub fn apple_shared_label_find(rows: Arena[AppleLabel], data: Arena[u8], text: Slice[u8], paragraph, offer, width: u32) -> u32:
pub pub fn apple_shared_label_insert(edit rows: Arena[AppleLabel], edit data: Arena[u8], edit answers: Arena[AppleMetrics], text: Slice[u8], paragraph, offer, width: u32, answer: AppleMetrics) -> bool:
pub pub fn apple_shared_measure_append(edit request: AppleMeasure, edit spans: Arena[AppleSpan], edit bytes: Arena[u8], text: Slice[u8]) -> bool:
```

## mailbox

[shared/mailbox.lsrk](shared/mailbox.lsrk) · [Client](shared/tests/mailbox.lsrk)

Store owned request handles in send order. The receiver takes a request before performing its selected operation.

```text
pub pub record AppleWorkerPacket:
	tag: u32
	handle: u64
pub pub record AppleMailbox:
	nested: bool
	store: bool
	closed: bool
pub pub fn apple_shared_mailbox_open(nested, store: bool) -> AppleMailbox:
pub pub fn apple_shared_mailbox_send(box: AppleMailbox, edit rows: Arena[AppleWorkerPacket], packet: AppleWorkerPacket) -> bool:
pub pub fn apple_shared_mailbox_receive(box: AppleMailbox, edit rows: Arena[AppleWorkerPacket], edit packet: AppleWorkerPacket) -> i32:
pub pub fn apple_shared_mailbox_close(edit box: AppleMailbox) -> unit:
```

## notices

[shared/notices.lsrk](shared/notices.lsrk) · [Client](shared/tests/notices.lsrk)

Copy targets and argument bytes into one owned slab. Dispatch a start or cancellation from its stored kind and release the batch after delivery.

```text
pub pub record AppleOwnedNotice:
	header: AppleNotice
	target: AppleSpan
	args: AppleSpan
pub pub fn apple_shared_notice_start(edit rows: Arena[AppleOwnedNotice], edit data: Arena[u8], id, session, generation, holder: u64, stream, gesture: bool, target, args: Slice[u8]) -> bool:
pub pub fn apple_shared_notice_cancel(edit rows: Arena[AppleOwnedNotice], id: u64) -> bool:
pub pub fn apple_shared_notice_operation(rows: Arena[AppleOwnedNotice], index: u32) -> u32:
	requires index<rows.len
pub pub fn apple_shared_notice_clear(edit rows: Arena[AppleOwnedNotice], edit data: Arena[u8]) -> unit:
```

## queues

[shared/queues.lsrk](shared/queues.lsrk) · [Client](shared/tests/queues.lsrk)

Append motion loans for each batch, preserving the previous pending order. Detach filters only old rows. Take transfers a bounded prefix to the caller.

```text
pub pub record AppleGestureLoan:
	tag: u32
	node: u64
	payload: u64
pub pub fn apple_shared_gesture_record(edit g: AppleGesture, edit events: Arena[AppleGestureLoan], edit cues: Arena[AppleGestureLoan], edit commits: Arena[AppleGestureLoan], batch: Arena[AppleGestureLoan], detach: bool, node: u64) -> bool:
pub pub fn apple_shared_gesture_at(rows: Arena[AppleGestureLoan], index: u32) -> AppleGestureLoan:
	requires index<rows.len
pub pub fn apple_shared_gesture_take(edit g: AppleGesture, edit rows: Arena[AppleGestureLoan], tag, cap: u32, edit output: Arena[AppleGestureLoan]) -> bool:
```

## reorder

[shared/reorder.lsrk](shared/reorder.lsrk) · [Client](shared/tests/reorder.lsrk)

Collect synchronous UTF-8 loans before returning to the visitor. Keep the suffix when the ID ends before a group name.

```text
pub pub record AppleVisited:
	row: AppleReorderRow
	text: AppleSpan
pub pub fn apple_shared_reorder_collect(edit rows: Arena[AppleVisited], edit data: Arena[u8], row: AppleReorderRow, text: Slice[u8]) -> bool:
pub pub fn apple_shared_reorder_id(item: AppleVisited, data: Arena[u8]) -> AppleSpan:
pub pub fn apple_shared_reorder_find(rows: Arena[AppleVisited], node, role: u32) -> u32:
pub pub fn apple_shared_reorder_clear(edit rows: Arena[AppleVisited], edit data: Arena[u8]) -> bool:
```

## retirements

[shared/retirements.lsrk](shared/retirements.lsrk) · [Client](shared/tests/retirements.lsrk)

Keep recorder IDs in order. A full worker retains the front and disconnection clears all remaining IDs.

```text
pub pub record AppleRetirement:
	recorder: u64
pub pub fn apple_shared_retire_extend(edit drawing: AppleDrawing, edit rows: Arena[AppleRetirement], ids: Slice[u64]) -> bool:
pub pub fn apple_shared_retire_front(rows: Arena[AppleRetirement]) -> u64:
	requires rows.len>0
pub pub fn apple_shared_retire_post(edit drawing: AppleDrawing, edit rows: Arena[AppleRetirement], recorder: u64, status: u32) -> i32:
```

## revisions

[shared/revisions.lsrk](shared/revisions.lsrk) · [Client](shared/tests/revisions.lsrk)

Find by identity and generation. A release consumes the loan. Replace the held scene and its rows together.

```text
pub pub fn apple_shared_revision_find(rows: Arena[AppleRevision], handle: u64) -> u32:
pub pub fn apple_shared_revision_lend(edit rows: Arena[AppleRevision], item: AppleRevision) -> bool:
pub pub fn apple_shared_revision_live(rows: Arena[AppleRevision], item: AppleRevision) -> bool:
pub pub fn apple_shared_revision_drop(edit rows: Arena[AppleRevision], item: AppleRevision) -> bool:
pub pub fn apple_shared_held_install(edit held: AppleHeld, scene, grid: u64) -> bool:
```

## sessions

[shared/sessions.lsrk](shared/sessions.lsrk) · [Client](shared/tests/sessions.lsrk)

One session arena owns identity, generation and turn retention. Controller inputs are word loans for one dispatch. See window/README.md for the layout.

```text
pub pub fn apple_shared_session_find(rows: Arena[AppleSession], identity, generation: u64) -> u32:
pub pub fn apple_shared_session_open(edit rows: Arena[AppleSession], item: AppleSession) -> bool:
pub pub fn apple_shared_session_turn(edit rows: Arena[AppleSession], identity, generation: u64, action: u32) -> bool:
pub pub fn apple_shared_session_take(edit rows: Arena[AppleSession], identity, generation: u64, edit detached: AppleSession) -> bool:
pub pub record AppleControllerRequest:
	entry: u32
	canvas: u32
	sample: u32
	keyboard: u32
	regions: u32
pub pub fn apple_shared_session_controller(request: AppleControllerRequest, src: Slice[u32], edit dst: Slice[u32]) -> i32:
	requires src.len>=33 and dst.len>=34
```

## wakes

[shared/wakes.lsrk](shared/wakes.lsrk) · [Client](shared/tests/wakes.lsrk)

Hold through notification and return the release operation only for the last reference.

```text
pub pub fn apple_shared_wake_open(handle: u64, notify, release: bool) -> AppleWake:
pub pub fn apple_shared_wake_hold(edit wake: AppleWake) -> bool:
pub pub fn apple_shared_wake_signal(wake: AppleWake) -> u32:
pub pub fn apple_shared_wake_drop(edit wake: AppleWake) -> u32:
```

## windows

[shared/windows.lsrk](shared/windows.lsrk) · [Client](shared/tests/windows.lsrk)

Own URL, target and navigation bytes until replacement. Keep one app hold per window and release the last handle once.

```text
pub pub fn apple_shared_window_intent(edit io: AppleWindowIo, edit data: Arena[u8], url, target: Slice[u8], limit: u32) -> bool:
pub pub fn apple_shared_window_span(io: AppleWindowIo, target: bool) -> AppleSpan:
pub pub fn apple_shared_window_nav(edit io: AppleWindowIo, edit data: Arena[u8], bytes: Slice[u8]) -> bool:
pub pub fn apple_shared_app_open(plan, epoch: u64) -> AppleApp:
pub pub fn apple_shared_app_retain(edit app: AppleApp, window: bool) -> bool:
pub pub fn apple_shared_app_release(edit app: AppleApp, window: bool) -> u32:
```
