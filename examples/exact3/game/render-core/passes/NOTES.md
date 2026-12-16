## For the lead

The passes group will stage shared/contracts/passes.lsrk unchanged in
its sources.order until shared/sources.order includes it. When promoting
the provider, remove that local entry and include the same contract in
oracle/group.py for passes. The plan and post helpers need RcPassHooks,
rc_post_actions, rc_plan_push and rc_plan_new. No schema changes requested.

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

## Remaining owner boundaries

| Module | Required handoff |
|---|---|
| batch.rs | Registered and Store must lend validated geometry, reach, clip and span runs along with a live producer. The target filter and counted draw still dispatch through the host. |
| phases.rs | The frame needs fit and draw requests with producer completions. Spatial ties need the full canonical owner comparison. Rust retains the order cache, instance vectors, typed cameras and live target views. |
| pixel.rs | The seat owner must expose the live RcSeatSlot for rc_seat_visible. The frame needs to lend RcWriter for rc_writer_buffer and rc_writer_append. The uniform callback, GPU pipeline, bind groups and command handles are host objects. |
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
