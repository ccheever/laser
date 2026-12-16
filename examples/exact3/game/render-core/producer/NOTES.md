## For the lead

Add `contracts/declarations.lsrk`, `contracts/passes.lsrk` and
`contracts/writer.lsrk` once to shared/sources.order after epoch.lsrk. The producer needs RcPipelineBook,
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

### producer/registrar.rs

issue.lsrk imports RcRegistrar, RcGeometry and RcGeometryId from types.
Registration stamps the descriptor with the dense resource index from
the producer array and returns the issuer's owner and renderer. Share
shape.elements with arrival, GPU, batch and asset consumers. The
unchanged geometry test requires fault injection and measured descending
insertion work. At N=8192 a single sorted prefix in contracts/reach.lsrk
moves 33,550,336 rows for descending distinct inserts, above the
212,992 limit in tests/unit/reaches.rs. Assets needs a bounded insertion
structure with comparisons(), moves() and the SortedVec fault before
replacing KeyMap. Also missing are typed pose-order and UniformWrite
calls and renderer-lifetime loans of vertex and index buffers. Focused
check passed 32 Rust geometry vectors, 7 mutations, 17 wrong answers
and cargo check.

### rows.rs

The existing slot adapter supplies RcSlotTable, RcSlotRoute and
rc_slot_find to RowLoans::push. Its answer goes to rc_row_extent and
rc_loan_push. Added a check of the final renderer provider and a joined
probe with an unbound slot, reverse look order, a repeated look and a
placement. The build and 19 wrong-result controls passed. The published
route carries a look id and producer only. A scoped accessor for the
private row slot and the canonical Owner remains necessary for
LookChange::value and the renderer's restart loan.

### adding.rs

Adding already derives its RcAdding from the live RcSlotTable cursor.
The check now verifies the three uses in the emitted adapter and
exercises a stale lease after a second slot commit, the post-sync
refusal and capability bits. The build and 22 wrong-result controls
passed. Remains complete. Producer::into_boxed transports the user's
implementation across the boundary as directed by the lead.

### time.rs

Use shared/contracts/writer.lsrk in the production join. The device
adapter already supplies RcDeviceEpoch. The uniform upload lends one
command and its byte tail to RcWriter. rc_writer_buffer chooses
whether to emit and updates the running upload total. Writer::arena
retains the frame offset and calls rc_frame_copy on the loan. The
foreign device handle and command remain in the GPU provider.
The focused probe rejected 24 replacements including a bad initial
command count and a lost upload total. The time row remains complete.
