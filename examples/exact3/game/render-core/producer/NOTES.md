## For the lead

Add `contracts/declarations.lsrk` and `contracts/passes.lsrk` once to
shared/sources.order after epoch.lsrk. The producer needs RcPipelineBook,
rc_pipeline_book, rc_pipeline_new, rc_pipeline_bias, rc_pipeline_faces,
rc_pipeline_sample, rc_pipeline_register and the RcPassHooks operations.
Use a scratch staging directory for this addition until the lead merges it.
The group uses the 3,010 lines in inventory.csv. BRIEF.md lists 2,998
physical lines without the twelve terminal empty rows.

The upstream join.manifest() currently raises
`AssertionError: game/render-core/src/faults.rs` because values lists
237 vs inventory 238. Reconcile line conventions in the root.
The producer driver uses the GROUPS.tsv order and checks its own inventory.

Include the producer/oracle/adapter/direct.rs block inside the shared
direct.rs main function. The ordinary positive trace misses
rc_pipeline_bias and rc_post_multi. The local driver adds the include
to the scratch copy, with no edits to the Rust tests.

The producer overlay uses the shared RcImage inside RcProducerUpload.
It removes the MakeImage and PixelInit fields and replaces Array.length
with RcArrayMeasure. The device upload methods, pixel runtime and
external uniform writer remain with their owners. The records consumer
takes the RcDrawSubscription bits and post queries RcSceneBook.
Keep the producer callback_adapter after the passes and frame adapters.

Rows now publishes a flat foreign-value buffer with K RcSpan entries.
Renderer sync uses rc_loan_group to obtain an empty range when it has
no look. During world restart the consumer still compares opaque game
core Owners and lends the retained length to rc_loan_shrink. Keep the
shared slot adapter after these rewrites. Game core would need to
offer a checked scoped borrow of LookChange and its private row slot
for a user-defined look type to remove the remaining foreign call.

### producer/sync.rs

Access imports RcPayloadId and RcGeometryId from types.lsrk, RcPayloadLease
from shared/payload.lsrk and rc_payload_named from records/records.lsrk.
The records provider still owns issue and retirement. Hold the renderer
and owner checks ahead of the lease loan. The numeric counts cross after
the generation and length match. A complete Records path needs a
Store operation taking scope, canonical Owner, part and RcDraw, returning
updated user counts and the scope wake list. The published lease has
neither typed users nor a scoped LookChange accessor. RcProducerCalls
covers pending and deadline dispatch only. The pending event already
uses rc_hook_pending before invoking the producer.

### producer.rs

Registered now keeps only RcPassHooks for post and layer dispatch.
Use rc_post_actions for filter, step and draw selection. Resolve the
foreign function table at invocation. Keep shared/contracts/passes.lsrk
and declarations.lsrk in the join. The focused joined probe rejected
15 replaced results and the overlay passed cargo check. Remaining
needs are a renderer-lifetime name, layout and texture table for the
publicly writable Pipeline fields and a scoped call for Producer::layer
and other external producer methods. RcProducerCalls stores neither.
