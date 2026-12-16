## For the lead

All nine published modules now participate in the windows unit.
The four requested rows still need the live owners below. The
standalone and joined probes pass borrowed records back to K. They
do not install a persistent device overlay.

| Rust row | What the published fields still need across owners |
|---|---|
| present_draw.rs | GvPictureEntry carries the image index but no chain ID or acquisition slot. Publish a link from picture ordinal to the chain and slot, scoped by batch and generation. The K batch currently pairs its picture and acquisition arenas by ordinal. GvEncoderLease and GvViewLease have no shared flight ID or outstanding user count. Pass the flight serial and preserve the one-to-many mapping from encoder to transient descriptors until completion. The batch tests use independent buffer loans. |
| swapchain.rs | GvSurfaceEntry holds a single retired ID. Keep a chain table behind that ID, including the slot and image fence rows, release evidence and ownership of the native handle. The exchange also needs the mapping from u32 chain row to the u64 identity in GvChainAcquisition. A touched old chain survives failed creation until acknowledgement. An untouched old chain can be destroyed immediately. |
| swapchain/surface.rs | GvFormatSnapshot combines features indexed by format with limits indexed by format and usage. Keep format features even for a failed or missing image query. K indexes both independently. Carry the physical device generation with the table and the active or retired native surface through create completion. A single snapshot has no generation or outstanding call ticket. |
| swapchain/chain.rs | GvDisplaySlot carries the pending update and last taken target. Exchange untaken count, latest callback time, rate, phase, enable time, active and terminal flags alongside it. A false publish result can mean a valid replacement or an ignored callback. The caller must retain the returned slot and route wake and resume to the worker. The clock owner still holds the thread and timeline history. |

For all four paths, GvNativeOutcome indexes a result by injection
point. Associate a generation and request ticket with each suspended
call so same-site completions cannot alias. Retain refused text in
the owner's byte arena and the submission phase with the result.
GvContextLease supplies the loss latch and idle reference, while the
device owner must keep native objects alive through the idle callback.
The local calls return the latch and release eligibility. See ABI.md
for the precise layouts.

Route checkout and recycle (50 and 65) to gv_windows_sets and pass the
selected pool to gv_windows_flight. Preserve the rows through release
and send returned handles to draw cleanup. The private GvWindowsPast
stores one Google timing record. Direct exchange would need id u32 and
desired, actual, earliest and margin u64. The current call lends five
words per record.

## Build integration

The root build stops with

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

Please reconcile combined.group_files with the workers writer's
separate owner archive. It looks for those four files at the workers
root. It also expects access/owner/order.txt, while access/join.txt
already names all six owner files. Admission has a separate owner.txt.

The windows diagnostic stages the 15 portable manifests in scratch,
includes admission's owner list and checks the access entries before
supplying an empty secondary list. It omits the additional workers
owner injection only for this exact separate layout. The native and
Wasm builds include 104 sources and 32 shared modules. The native
archive passed 43 cases, 30 bypass checks, 30 answer substitutions
and four adapter substitutions. This does not qualify the root build
or the private workers archive. No other group files were changed.
