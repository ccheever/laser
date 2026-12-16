## For the lead

### Production imports

Please add `contracts/passes.lsrk`, `contracts/reach.lsrk` and
`contracts/writer.lsrk` to shared/sources.order and resolve
the same imports in the passes branch of oracle/group.py. The old local
provider copy has been removed. The group runner uses oracle/link.py to
resolve missing providers once from the lead's source paths before the
normal join. It uses the same linked_source visibility as oracle/join.py.
The root join will need these additional modules before it can link the
passes consumer on its own. Keep types.lsrk only once.

### phases.rs

* partition.lsrk imports RcRegistrationState and rc_registration_find
  from shared/registered.lsrk. The borrowed headers come from the real
  slot vector. Please expose a retained dense header arena to avoid
  packing the prefix on each fit. The current rc_registration_find
  accepts only an arena. RcProducerCalls has no fit or draw request,
  Fitted completion, command writer or Blended callback.
* RcPlan and RcCheckedBatch come from types.lsrk. rc_plan_new and
  rc_plan_push validate the checked batch windows before K emits either
  prefix. The frame owner needs to lend the full retained plan and its
  span and clip backing to remove repacking. RcPipeline lacks the
  shader text and canonical layout storage needed by same_depth_draws.
* The live SlotRoutes interface exposes look lookup but no borrowed
  registration table. RcSeatSlot is declared in contracts/seats.lsrk.
  The Seat overlay has no published slot generation, reservation phase
  or sync bit for rc_seat_visible. Please lend the actual slot plus
  the expected generation and read serial. Keep the current camera
  and presentation guard with it through unwind.
* Gpu holds RcDeviceEpoch privately. Expose a read loan alongside the
  typed target views. Writer has public prefixes, but the emit owner
  must supply the command payloads and canonical spatial ordering.
  RcPassHooks describes post choices and has no depth fit hook.

### pixel.rs

Add contracts/writer.lsrk to the shared source list. The consumer
streams.lsrk imports RcWriter, rc_writer_append and rc_writer_buffer.
It lends real frame prefixes and reserves bytes, commands and uploads
before handing a typed instruction to the device. The device overlay
keeps RcDeviceEpoch private. Please lend its current generation with
the clear handle table to validate resources across rebuilds.
RcSeatSlot needs the same sync handoff described above. UniformWrite
still needs a producer-owned request and completion carrying ViewMath
and its byte run. The shared writer supplies no encoder or typed
Command and Handle representation.

### batch.rs

Add contracts/reach.lsrk to shared/sources.order. admission.lsrk
resolves the real Registered header and GeometryId before a target
filter, selects the range and consumes RcReach. The cache belongs
with Geometry. Please expose its live RcReachTable and rows including
invalidation on every index write to use rc_reach_find and rc_reach_add.
RcPipelineBook does not expose the registrar's live pipelines or a
shared layout interner with Geometry. The adapter currently lends
both format runs. RcPayloadLease supplies neither the scoped order
by key nor clip split runs. Please lend those with their Store and
the typed seam checks. RcProducerCalls needs counted, ordinary and
filtered draw requests and checked plan completions. Without them
the callbacks and borrowed spans still depend on Rust.

### post.rs

routes.lsrk uses rc_post_install from contracts/passes.lsrk after
rc_phase_fit resolves the registration through rc_registration_find.
rc_post_schedule uses rc_post_actions. SlotRoutes::contains_key in
the sync overlay already delegates to rc_slot_find on its private
RcSlotTable and rows. Please lend a guarded post producer to deliver
scene and schedule requests with view, pixel size, fault and HUD flags
and an optional returned schedule. Neither RcProducerCalls nor the
post action bits supply that result or the draw callback. Seat must
publish the synchronized RcSeatSlot and lend the schedule with an
unwind guard. The direct writes on release_named are inside Gpu.
Please expose its admitted generation and typed retirement commands
with the frame writer. Neither post.rs nor phases.rs appends directly
to the writer. Their device calls still own those reservations.

### Registration and inventory

The aggregate manifest currently fails with
`AssertionError: game/render-core/src/faults.rs`. Values and keys have
already switched to physical lines per the briefs. Please subtract the
terminal empty row in inventory.csv for all 128 files and adjust the
expected total in oracle/join.py to 41,288 when all groups switch. Our
local runner uses the same group order and join, checks the nine physical
line counts against the Rust pin, and writes only passes evidence.

The new imports from types.lsrk are RcBatch, RcCheckedBatch, RcPlan,
RcPixelView and RcPassTarget. The adapter submits a checked row with
its two live ranges through rc_pass_draw and rc_plan_push before phase
processing. rc_post_schedule consumes rc_post_actions. Keep a single
copy of base_merge in the join. When expanding oracle/adapter/routes.py
include the calls from passes/oracle/direct.rs for entries without a
positive test witness, especially rc_batch_equal and rc_post_present.
rc_batch_admit, rc_batch_formats, rc_batch_validate, rc_post_pick and
rc_post_finish now call the previous leaf predicates inside K. Trace the
outer calls in the overlay and keep the leaf probes in direct.rs.

## Remaining owner boundaries

| Module | Required handoff |
|---|---|
| batch.rs | Registered and Store must lend validated geometry, reach, clip and span runs along with a live producer. The target filter and counted draw still dispatch through the host. |
| phases.rs | The frame needs fit and draw requests with producer completions. Spatial ties need the full canonical owner comparison. Rust retains the order cache, instance vectors, typed cameras and live target views. |
| pixel.rs | The seat owner must expose the live RcSeatSlot for rc_seat_visible. The uniform callback, GPU pipeline, bind groups and command handles are host objects. |
| post.rs | The renderer must lend the active seat under its unwind guard. Hook requests need a live registered producer, schedule result and retirement of device-owned named targets. |

The shared helpers alone cannot establish those lifetimes. The overlay
keeps them with the issuing owners. No synthetic seat or writer is
published. The compiler rejects a public runtime function parameter
with LSR0105. The minimal example and attempted alternatives are in
the lane's BLOCKERS.md.

## Order cache handoff

RcDeferredKey and RcMotion belong only to the passes module. They replace
the Rust tuple and movement option. Scope bit 32 distinguishes a local
view numbered zero from a global row. Please expose a guarded producer
fit request with a mutable Fitted result and a canonical owner comparison
for spatial ties. The cached path now enters rc_order_matches instead of
rc_blend_holds. When updating oracle/adapter/required.tsv, move the old
predicate to the direct witnesses and trace the new cache entry in
frame_buffers. Keep the two typed producer loans with the slot owner.
