# Pacing handoff

Use join.txt in order and import gm_pacing_link from the group's link
module. The shared visitor imports gm_pacing. gm_pacing_owner imports
both of them. Propagate the generated bindings for gm_pacing,
gm_pacing_jobs, gm_pacing_owner, gm_pacing_store and gm_pacing_device. The driver stages
the actual rows, shared and gm_visitors modules. Production uses no
test doubles or text join.

## For the lead

The slot wrapper now calls gm_link_slot_profile under the same lock.
The ordinary result wraps like Rust with unchecked arithmetic. K also
supplies GmPacingOverflow with the visible writes before a checked
panic. The adapter applies that state before a native increment using
the crate's arithmetic mode. The direct gm_link_slot entry still has
the same signature. At MAX it handles begin locally because the shared
gm_link_begin increments with checked K arithmetic. A consumer needing
the full counter range must use the slot entry. For the lead, please
make gm_link_begin wrap begun at MAX if other groups call it directly.

The store now holds one GmPending and its GmUpdate under the slot lock.
GmPacingSlot.pending follows gm_visitors, with 0 empty and 1 occupied.
An occupied GmPending.update is index 0 of the singleton update table.
The run-local row uses run 1 while occupied and 0 while empty. Drawable
token 1 means a native retain. A tick with no drawable is still an
update. Never infer occupancy from the serial, id or timestamp bits.

The joined overlay uses the lead's layer directory via gm_layers_find.
The surface owner's GmSurfaceState uses gm_surface_visible, timeout,
fits, drawable and missing. The native owner calls gm_layer_open, raw and
drop. Repeating any of these edits here would create two owners. The
pacing thread's begin, deliver and detached operations use gm_visitors.
GmPaced already supplies the public projection. The group hook checks
gm_pending_append, get and exchange, with a real transfer to the cell.
The live one-row cell has no per-callback arena allocation.

The following interfaces still need changes from their owners.

* The published arena_ops accessors do not give callbacks a persistent
  owner. Give GmPacingShared.slot a run-scoped handle that can upgrade
  a weak reference, acquire its lock and lend its GmPacingSlot for a
  single call. Add a release operation after the loan. The current
  shared slot still exposes paused, awaiting_resize, frame_thread and
  fault directly to frame_executor.rs. Keep the slot mutex across the
  callback decision and release retains after it unlocks.
* Route the executor's GmPacedSource and GmExecutorSlot through a
  shared pending exchange with the same retain token and raw clock bits.
  The executor takes through PendingLoan.take today, then consumes a
  Rust Pending. It still installs a separate Arc and Mutex at handoff.
  The operation must accept an empty drawable while retaining the update.
* surface.rs defines Presentations as a concrete VecDeque and calls
  pop_front and push_back in the presented handler. Change the alias and
  those two calls together. Expose a GmPresentationLog write operation
  over GmPresented rows and owned error bytes, plus an ordered snapshot
  operation, preserving 600 entries. Use gm_signal_open and finish where
  the handler is registered. The current accessors only exchange the log
  header. Neither the registration nor the deque producer is in this group.
* The native overlay still checks the Objective-C associated object with
  gm_native_claim. Provide one gm_layer_claim operation under that same
  monitor with ownership of the retained claim, including deferred orphan
  release. A second claim table at detach could release the wrong owner.
* Supply one stable owner for GmPaced.pacer and reason across the direct
  enum matches in surface.rs and the executor. Its close operation must
  wait for join before returning the claim and preserve failed detach.
  A short-lived arena cannot keep this reference between callbacks.

* GmLinkControl.jobs is an index. Supply a cross-thread owner for it
  with a wake operation on the current CFRunLoop, a close result and
  one-shot reply loans. GmLinkThread.thread needs a consumable join
  handle and a weak_link upgrade while the delegate remains alive.
  The arena operations can move the tokens but cannot keep a receiver
  or a weak native reference alive after the calling function returns.

## Link jobs

The public LinkConfig and Job values are short-lived Rust arguments.
gm_link_plan builds the generated scheduling row before spawn. It
retains the optional rate bit pattern and omits latency for a CA link.
gm_link_post builds the GmLinkJob before the message enters mpsc. The
receiver gives it directly to gm_link_step. A rate or latency message
travels with the actual private reply sender. K requires that loan and
rejects malformed tags, missing latency and unexpected payloads before
editing the record. No Rust job enum is stored in the channel.


Each pacing thread owns an independent request and channel pair. The
generation is local to that pair. Each request increments its ticket
before the SDK call. Only its matching completion clears the operation.
No reply can be delivered to a new run through an old channel. A second
Stop during destruction is harmless once the receiver is dropped.

| Operation | Host action |
|---|---|
| 1280 | Pause |
| 1281 | Resume |
| 1282 | Set preferred rate from optional binary32 words |
| 1283 | Set preferred latency from binary32 words |
| 1284 | Arm a monotonic deadline using the supplied nanoseconds |
| 1285 | Run one iteration in default mode |
| 1286 | Run once for the remaining first-update grace |
| 1287 | Invalidate, drop the retained link and report detach |

The request owns no borrowed span. Its start field tracks servicing,
draining or terminal phase. The target is a call-local reply loan.
K disallows a second outstanding operation. The SDK, clocks and receiver
run synchronously. No stale native object is returned by these unit-valued
calls. On a trap the actor must discard the unpublished request. Its
charge is unknown.

## Test ownership

The Rust test files stay intact, including seeds, waits, exception
boundaries and display availability gates. Each fixture runs in the
joined overlay. System observations such as class availability, the
child abort and the metallib header are host operations. The real
window instrument is separate from cargo test's default ignore policy.
The independent differential fixture uses extracted original bodies
and deterministic host loans. It cannot validate Objective-C ownership
or scheduler timing by itself.

## Evidence for the shared interfaces

oracle/seams_replay.lsrk exercises the published append, get and exchange
operations for shared state, slots, source and executor handles, paced
state, presentation headers, controls, threads, jobs and configurations.
It follows a delivery into a held update and a negative-zero rate into
an SDK request. This is an in-call protocol test. It does not establish
cross-thread object lifetime. The joined Rust tests exercise the live
row transfers described above. The host keeps the SDK objects,
synchronization primitives and error storage.

## Display evidence before the independent audit

The pre-audit display run failed the process thread limit during
lost-device cycles. The paired stock control also failed that limit.
Rate and occlusion failed only on the joined side of the paired run.
That run did not earn window coverage. The original output is in
oracle/window-before-audit.txt. The subsequent
paired subset is recorded separately in oracle/events-comparison.json.

## Display evidence after the audit

The isolated joined window run passed with zero failures at a
six-thread device-loss baseline. The earlier attempt at a five-thread
baseline reached only six. Neither the test nor its thresholds changed.
The successful original 535-line instrument now earns rung 3 on Apple.
See oracle/window-first-audit.txt for the earlier failure.
