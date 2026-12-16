# Pacing handoff

Use join.txt in order and import gm_pacing_link from the group's link
module. The shared visitor imports gm_pacing. gm_pacing_owner imports
both of them. Propagate the generated bindings for gm_pacing,
gm_pacing_jobs, gm_pacing_owner and gm_pacing_device. The driver stages
the actual rows, shared and gm_visitors modules. Production uses no
test doubles or text join.

## For the lead

No change to the shared declarations is required. GmPacingSlot.pending
uses zero for empty and one for the one occupied retain slot, following
rows.lsrk and gm_visitors. Never derive presence from a serial or an
Objective-C drawable ID. GmPending.update in the frozen schema still
uses the separate row-index convention.

The K row lives inside the mutex. Its numeric counters and timestamps
are available to the executor through the original field names. The
executor writes idle and takes pending and fault directly. Keep a single
writer under this mutex. To remove those projections, coordinate a change
to frame_executor.rs to take FFI payloads only after gm_link_take, and
to surface.rs to replace Presentations with GmPresentationLog backed by
GmPresented and error rows. Do not drop the live Rust deque while the
surface handler still writes it.

The group's live check uses the lead's joined graph. It therefore also
exercises the native claim comparison, surface visibility, timeout and
ordered layer index in their owning overlays. No changes to those
providers are included here.

## Link jobs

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
