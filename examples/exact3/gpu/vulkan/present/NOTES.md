## For the lead

`gpu/vulkan/src/present.rs` remains partial at rung 2. The portable
adapter uses the published native result, context, surface, swapchain,
presentation and queued fault modules. It borrows the loss flag and
surface rows for one operation at a time. The queue still owns the
Rust maps, context, native resources and outstanding replies.

Please connect the following storage to the generation owner.

- Keep the conversion flag from `GvSurface.convert` with each
  `GvSurfaceEntry`. The published entry lacks it. Window recovery and
  configuration must preserve this flag even if creation fails.
  Give `chain` and `retired` stable indices into the generation's chain
  table. Resolve these to full u64 handles, per-image fence state and
  three acquisition slots. A retired index must survive a failed
  replacement and stay valid through the release acknowledgement.
- Provide a generation-owned readback table for the u32 indices in
  `GvSurfaceEntry` and `GvPictureEntry`. The Rust identity can be
  UINT64_MAX. The frame currently keeps it in a separate K arena.
  Keep a generation byte bank for `GvQueuedFault.reason_start` and
  `reason_count` until publication. The current frame uses word tokens
  and hands the bytes to Rust when the generation must retain a reply.
- Bind `GvContextLease` to the live idle ticket, device and loss event
  sink. Keep the native wait alive until the matching generation and
  ticket complete. Connect the per-view `GvTiming` and `GvPending`
  queues to clock polling and teardown. The display callback slot
  cannot identify a presentation receipt by view, tag and submission.

The only direct flight access in present.rs is the test seed WrongFault
at lines 1031–1032. K selects the redirected submission from the supplied
front flight. `src/lib.rs` owns completed-prefix advancement, and
`src/transfer.rs` owns belt recycling. Callback posting and display
updates belong to `src/pacing.rs`. Keep those four production owners
with queue, access and clock per PLAN.md. The two tests in
`oracle/handoffs.lsrk` exercise those interfaces together with this
group. They confer no completion credit for the other owners.

The frame ABI now uses 30 words. Call `gv_present_step` before dispatch
and resume after status 1 or 2. The latter requests a timing tag.
See README.md for fault trace inputs and surface queries.

The unmodified root `./check.sh build` stopped with

    workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']

In `oracle/combined.py`, resolve the four WORKER_OWNER files under
`workers/owner/`. Access lists all owner files in `access/join.txt`
and has no additional `access/owner/order.txt`. Resolve the
`surface_entry.lsrk` alias used by windows/live.lsrk to shared/surface.lsrk
as windows/oracle/run.py does. With these paths resolved only in scratch,
`./check.sh manifest` builds all 116 sources on native64 and Wasm32.
The root and sibling files are unchanged.
