# Stable render-core imports

Keep the sibling files together. Import each type from its declaring
module. Changing a field or its order requires a new record name.
All operations below use fixed widths on native64 and wasm32.

## shared/registered.lsrk

| Symbol | Contract |
|---|---|
| RcRegistrationState | renderer u64, owner u32, flags u32, in that order. The owner is the slot in this renderer. |
| RcUniformState | mode u32. Zero is plain. One requests the displayed tick. |
| rc_registration_new | Takes renderer and owner. Returns a clear row with that identity. |
| rc_registration_find | Borrows an editable Arena of registration rows for the call. Returns true only for an in-range slot with matching owner and renderer. K callers only. |
| rc_registration_set | Edits one selector in the borrowed row to the requested Boolean value. Repeats are idempotent. |
| rc_registration_has | Tests one selector without consuming the row. |

Both selector operations require field < 5. Fields 0 through 4 select
displayed tick, external arrival, pose reads, reports for empty records
and Y-only order. Clearing one field preserves all others. The caller
owns storage and retains the row between calls.

## shared/binding.lsrk

| Symbol | Contract |
|---|---|
| rc_uniform_new | Returns a plain writer state for a new renderer. |
| rc_uniform_publish | Takes an editable writer, a registration and base byte width no larger than 4,294,967,279. Returns the total width. |
| rc_uniform_timed | True for a writer with the displayed tick tail enabled. |

Publish after successful admission. Rejected registrations cannot
change the writer. A timed admission extends the base width by 16
bytes once. Later plain registrations and device rebuilds preserve
that choice. The shader and selection use the individual row, while
frame encoding uses the session writer.

## shared/callbacks.lsrk

| Symbol | Contract |
|---|---|
| RcProducerCalls | until u32, pending u32, next u64. The zero record has no subscription. |
| RcDeadlines | first u64, last u64. The zero record is empty. |
| rc_hook_install | Event 0 enables deadline calls, 1 enables pending sync. Either is repeatable. Other events fail before editing the record. |
| rc_hook_pending | Lend one u64. Returns false without editing for an unsubscribed producer. Otherwise stores the previous tick to pass to sync. |
| rc_deadline_admit | Once per admitted producer in slot order, append a subscriber to the list. Returns the prior tail or zero. |
| rc_deadline_link | For a nonzero prior tail, edit that subscriber to point to the new last row. Returns false for a nonmember or a used link. |
| rc_deadline_first | Select the first subscriber, or skip the query when paused or a forced schedule already requires a frame. |
| rc_deadline_resume | Supply the requested producer's answer. The end tick counts as active. An absent or expired deadline advances to the next subscriber. |

List references encode owner plus one in u64. Zero ends a walk
without a match. A result of u64::MAX from resume ends it with a
match. A subscription never stores a host function address.

## shared/payload.lsrk

| Symbol | Contract |
|---|---|
| RcPayloadLease | generation u32, length u32. A zero length is vacant. Only the start of a run owns a lease. |
| rc_payload_vacant | Initialize a new row once with generation zero. |
| rc_payload_extent | Retain at least the previous backing length and cover the run. Requires a nonzero count and an end representable in u32. |
| rc_payload_issue | Lend a free run's first row and a positive count. Writes length and returns the retained generation. |
| rc_payload_retire | After validating the handle and users, lend the first row and the widened successor generation. Reject exhaustion and a mismatched successor without editing. On success advance the generation and clear the length. |

Use rc_payload_named and rc_next_generation in records/records.lsrk
for the identity check and the full-width successor. Releasing a
run can trim the mirror. Its generation storage persists.

## shared/slots.lsrk

| Symbol | Contract |
|---|---|
| RcSlotTable | renderer u64, slots u64, used u32, external u32. The next slot is the count of committed producers. |
| RcSlotRoute | look u64, owner u32, reserved u32. Only the used prefix is live. |
| rc_slots_new | Start with no slots or routes, tied to the supplied renderer. |
| rc_slot_bind | Supply a mutable prefix with at least one spare row and a registration for the next slot. A duplicate returns its prior owner unchanged. Returns 2^32 on insertion, 2^32 + 1 for foreign or stale headers. |
| rc_slot_find | Supply at least the live prefix. Return the matching owner or 2^32 for no match. |
| rc_slot_commit | After validation, advance the cursor once and remember whether any producer requires external arrivals. Reject stale and foreign headers unchanged. |

The table and registration use the same renderer id. Admit producers
serially, bind their looks in order and commit one producer before
beginning another. Keys sort as unsigned u64. Never sort the slot
array itself. Clients lend row storage without retaining pointers
in K. The host owns the producer implementation at the returned index.

## shared/epoch.lsrk

| Symbol | Contract |
|---|---|
| RcDeviceEpoch | current u32, newest u32, next u32. All values are internal to one renderer. |
| rc_device_epoch | Start at the supplied generation and reserve device ids below 1,048,576 for the host. |
| rc_device_restore | On a plain rebuild set current, reset the id cursor and retain the maximum generation ever held. Returns that maximum. |
| rc_device_retarget | Check the proposed generation and the two admissible target formats before changing anything. Return 1 for unsupported, 2 for a reused generation, 0 for permission. The in_place parameter carries the original seeded fault and is false in normal calls. |

Lend next and current to rc_gpu_handle in device/gpu.lsrk.
The actual handle representation, the format enum and the command
executor belong to gpu/device.

## Published modules for group consumers

Run `./shared/check.sh` to stage these files as siblings. Copy the
[original declarations](types.lsrk) unchanged beside modules that
import types.lsrk. They are the single source of the 98 common
layouts including RcWriter, RcSeat, RcPipeline, RcRegistrar,
RcGeometry, RcPlan, RcCheckedBatch and RcSelection. Keep provider
payload.lsrk separate from the render payload lease module. The
new modules below export K operations for group consumers.
Publication alone confers no integrated ownership credit.

### shared/contracts/instance_rows.lsrk

Use instance.lsrk and payload.lsrk from vendor/game/core/shared.
RcInstanceLook retains one GcInstanceKey and a u64 look id.
rc_instance_vacant creates an empty destination. rc_instance_hold
retains an existing live key in a vacant row. rc_instance_compare
uses provider order then the look id, returning 0 stale, 1 less,
2 equal or 3 greater. rc_instance_release consumes a valid claim
and clears the row. All calls use the same pool and two arenas.
A copied key is only a borrow. The entity branch remains in NEEDS.md.

### shared/contracts/writer.lsrk

rc_writer_new initializes the RcWriter entry for two storage ids.
rc_writer_append reserves size bytes and optionally a command and
an upload charge. rc_writer_buffer handles zero-length buffer writes
as no-ops. Both return a u64 byte offset or 2^32 if either prefix
would exceed capacity or the u64 charge would overflow. The existing
prefix must fit. Make capacity available first and publish to the
device only after the stores are filled. The writer does not own
the device's Command enum.

### shared/contracts/seats.lsrk

RcSeatSlot nests RcSeat and keeps phase, serial and a sync bit.
rc_seat_vacant initializes a slot. rc_seat_take reserves a new view
or borrows an existing one exclusively. rc_seat_publish consumes
the generation and rc_seat_finish action. An empty first read can
be discarded, a completed one is published, and unwinding forces a
reread. rc_seat_visible validates view, generation, state and serial.
rc_seat_forget retires a published view without resetting its
generation. Exhaustion refuses reuse. Keep the slot index stable.

### shared/contracts/types.lsrk

The module links to the frozen declaration file. It has no second
copy. Stage one types.lsrk with the consumer. All 98 records below
are importable. A layout does not confer access to a live resource.
In particular RcHandle is a renderer-local reference. GPU handles
and Command values belong to gpu/device.

| Area | Frozen imports |
|---|---|
| Status and keys | RcSpan, RcProgress, RcRefusal, RcArgument, RcScope, RcHandle |
| Session | RcRenderer, RcProducer, RcSeat, RcStamp, RcLookRow, RcChanges, RcOrderedChange, RcRecords, RcRegistrar, RcAdding |
| Identity | RcPlace, RcPosePair, RcPoseRange, RcGeometryId, RcPayloadId, RcBoundId, RcClipId, RcPipelineId |
| Records | RcRecord, RcDraw, RcOrderEntry, RcOwnerChange, RcGeometry, RcIndexRange, RcMirror, RcDirtyRun, RcLayerWrite, RcWaiting, RcRetainedDraw |
| Visibility | RcBox3, RcCell, RcPlacement |
| Passes | RcRole, RcBlend, RcSampled, RcSample, RcStepPipeline, RcStepPipelines, RcPipeline, RcRegistered, RcBatch, RcCheckedBatch, RcPass, RcPlan, RcOrder |
| Schedule | RcExtent, RcTile, RcPassCamera, RcPassTarget, RcPostDraw, RcScheduledPass, RcFrameAt, RcDepthTarget, RcDepthTile, RcFitted |
| View | RcFramePosePair, RcFrameData, RcFacts, RcPixelView, RcViewMath, RcPixelMath |
| Shaders | RcShader, RcShaderSnippet, RcSnippetField, RcFieldBlend, RcSelection, RcRow, RcTableBuilder, RcShaderKeys, RcPreparedKeys |
| Device | RcWriter, RcTargetKey, RcTarget, RcNamed, RcAttachment, RcMadePipeline, RcImage, RcGpu, RcEmit |
| Reports | RcReported, RcPosed, RcPlaced, RcSeen, RcRejected, RcCapacity, RcParameterReport, RcEffectReport, RcTotals, RcLookReport, RcParticlePlace, RcRenderCounters, RcRenderFault |

### shared/contracts/declarations.lsrk

RcPipelineBook holds an RcRegistrar and the number of published
RcPipeline rows. rc_pipeline_book and rc_pipeline_new initialize the
book and one pipeline. Set raw bias with rc_pipeline_bias and the
last winning face choice with rc_pipeline_faces. rc_pipeline_sample
appends RcSample into the current private range. Use a fresh range
per declaration. rc_pipeline_register returns the new index or
2^32 plus 0 for a foreign registrar, 1 for a target mismatch, 2 for
a missing fragment or 3 for insufficient storage. The published
prefix remains unchanged on failure.

### shared/contracts/reach.lsrk

RcReachTable holds an RcGeometryId and a live prefix of RcReach
rows. rc_reach_table starts empty. rc_reach_find returns an ordered
row index or the prefix length. rc_reach_add checks the range against
RcGeometry.elements and rejects conflicting duplicates and full
storage. rc_reach_clear accepts the original renderer, producer and
index. Clear before changing the indices, after validating the edit.

### shared/contracts/passes.lsrk

RcPassHooks starts empty via rc_pass_hooks. rc_post_install stores
the lit and multi-step choice. rc_post_multi preserves the filter.
rc_post_actions returns bits for filter, schedule and enabled.
rc_layer_install selects ordinary arrays or mip chains. Mips stay
enabled once selected. rc_plan_new starts an RcPlan at an offset.
rc_plan_push appends a checked RcCheckedBatch only if its live
spans and any parallel clips fit. rc_plan_draws tests for an
emitting triangle batch in that plan's prefix.

### shared/contracts/attachments.lsrk

Use one RcAttachmentSize per target size. rc_size_new clears both depth
tokens and the live prefix. Store the compact prefix of RcSampleTarget
rows in the size's own storage. rc_sample_find returns the format's
position or the live count. After checking this view has no acquisition
of the texture, rc_sample_pin takes one reference. On false, leave the
acquisitions unchanged. A new format requires room in the prefix.

rc_sample_drop returns 0 for a stale texture, 1 for a surviving texture
and 2 for the last reference. On 2 consume the pair at the new live count
before another pin. Destroy the view before the texture. Use both words
of each GPU identity. Tokens are opaque and zero is vacant. rc_depth_publish
installs the first live depth pair. Before calling rc_depth_release retain
the old pair locally. Supply the action returned by rc_gpu_users. Destroy
the pair on true and erase the size on action 3.

### shared/contracts/resources.lsrk

RcLayerArray records the validated array declaration. Use rc_register_array
from producer/registrar.lsrk and the offset at level count from rc_mip_offset
in producer/pipeline.lsrk for the byte stride. rc_array_bytes compares that
stride with the single layer supplied by the producer. Use rc_array_offset
before writing. It checks slot, array, layer, mip and layer length. It returns
the offset in the borrowed layer or u64::MAX on refusal. Use the block and
rectangle checks in assets/layers.lsrk for the remaining range.

RcRecordLoan borrows an RcRecords session for one producer callback.
rc_record_payload_size checks a nonempty, exact-length payload.
rc_record_payload and rc_record_poses return 1 for a foreign renderer,
2 for a foreign owner, 3 for a stale allocation and 0 for success.
Pass the allocating store's generation-aware lookup result as held.
Only the unchecked-free fault supplies true for unchecked.

### shared/contracts/pixel_hook.lsrk

Keep RcPixelHook on the registered producer. rc_pixel_options applies
the producer's options before fitting. Give rc_pixel_publish the fitted
result and the previous row of the view table. On 0 refuse a zero
virtual dimension, on 1 refuse the fit, on 2 keep the existing entry,
on 3 publish the new row. rc_pixel_uniform selects no command (0),
a vertex uniform declaration (1) or binding the prepared buffer (2).
rc_pixel_rebuild forgets the cached clear and buffer and returns whether
either existed. The declaration and view table survive device loss.

### Device instance fallback

Import the zero_base and zero_resources sources listed in
[device/sources.order](device/sources.order) together. The GPU keeps
one RcZeroBase and lends its RcZeroGroup prefix to the frame. Call
rc_zero_begin even on disabled frames. Destroy the returned prefix
before reusing those slots. Pack distinct nonempty spans in first-use
order. The storage decision precedes installation and publication.
Use rc_zero_lookup only in the current frame. Carry the enabled bit
across a rebuild and leave the old device to retire its resources.

### shared/contracts/instance_slots.lsrk

Store an RcInstanceSlot at each occupied scope and owner key. On a
miss reserve the lowest free index. rc_instance_take returns 0 for
refusal, 1 for an added reference and 2 for a new slot. Only 2 marks
the slot fresh and publishes the retained key. rc_instance_give
returns the freed index or u32::MAX when there is none. Retire the
generation at the tagged slot before recycling the index.

RcRunClock belongs to the same instance store. rc_pose_issue writes
the frozen RcPoseRange for a reserved run. Exhaustion or an extent
outside the instance half leaves the loan and clock unchanged. Cancel
the reservation on failure. Use rc_pose_matches after a lookup by
first slot to reject a stale generation, length or owner.

### shared/contracts/row_sessions.lsrk

Supply the provider's owner order to rc_change_order. Equal owners
compare by look id and then by kind, with a change before a known key.
rc_change_read returns 0 for no value, 1 for direct access to the change
and 2 for a seeded search. The change owns its value until sync returns.

The record store owns RcStoreRow. Its owner and scope are retained
indices. RcRow in types.lsrk is the shader table row. rc_watch refuses
to watch unordered draws. rc_enqueue_view suppresses duplicates.
On movement, rc_row_moved consumes the pending flag for a view update
and returns a revision increment in bit 0 and a rekey request in bit 1.

Keep one RcRestartCursor per reader. rc_restart_since accepts provider
lifetime equality and writes the serial only on a hit. A serial of zero
is valid. Retain the incoming lifetime before rc_restart_record. Release
the returned lifetime exactly once when its valid bit is set.

## Upstream interfaces at 31a620780c

Use the exact files under [shared/vendor](shared/vendor/sources.json).
Stage the siblings for each package together. The manifest pins the
upstream revision and SHA-256 of every source and test. Run
`./shared/providers.sh` for these providers alone. The checked
[results](shared/providers.json) cover original provider tests.
Integration credit requires retiring the consumer's prior code.

### game/core/shared

* Store a GcRenderOwner per retained key. Construct an entity from
  its index and generation or intern an instance in the shared pool.
  gc_owner_clone takes a reference into an empty destination.
  gc_owner_release ends the reference. Use gc_owner_key to look up
  a scoped owner and gc_owner_order to compare. Keep the pool and
  backing bytes live across every loan and every outstanding claim.
* Stage GcRenderRead, append changed or marked pages, then put pose
  samples before gc_simread_begin. Lend one GcSimLoan across the
  phase. Validate the loan on every read. gc_simread_finish commits
  the successful cursor or allows a failed phase to retry.
* Make GcCameraFrame from exact pose and lens words. Supply view
  lifetime and generation to gc_camera_history. Update both sides
  with gc_camera_update. Read endpoints through gc_camera_borrow
  and gc_camera_read. Never retain a loan past a history change.
* Build and seal a GcChangeBatch for one world or view loan.
  gc_change_at supplies a loan to the ordered entry. Resolve its
  owner with gc_change_notice and the typed payload with
  gc_change_value. Use gc_change_search only for the search seed.
  The scope retains the payload cells and look boxes.

### gpu/device/shared

* GdHandle carries kind, index and generation. Keep a GdHandles
  header and its slot storage for the device generation. Take and
  create are separate operations. Check the slot on use and use
  release or replace on retirement. Commit or cancel the staged
  rows with the frame. Reset on a device generation change.
* GdStream owns the used lengths in two borrowed byte arrays.
  Encode descriptors and commands with gd_cmd_* in issue order.
  Grow the appropriate array on 112 or 113 and retry the same
  command. Keep both loans alive through gd_stream_finish and
  submission. Use gd_stream_cancel on abandonment.
* GdShaderKey holds four little-endian words. Use gd_shader_key_order
  for byte order. Bind and retrieve a validated module from
  GdShaderModules. Use gd_shader_modules_rebuild on a reset.

### game/data/shared and game/store/shared

* Sort with gds_sort_by_key or resume a comparison with
  gds_order_step. Lend two 2n-word buffers plus n destinations.
  Apply the old-to-new permutation once, preserving equal-key order.
* Query gds_field in declaration order on the retained shape graph.
  gds_fields_match checks ordered names against the same graph.
  Keep both the word and name arenas alive.
* Register the Place type with gs_listed_register using the actual
  schema identity and list bases. Resolve the exact same declaration
  with gs_listed_query. A failed lookup leaves the previous loan live.

### Device emitter

Link device/emit.lsrk and device/emission.lsrk together. The pass
owns the current clip and bind state. Consume the low nibble of
rc_emit_queue first, stopping at zero. rc_emit_batch initializes
the cursor. For each rc_emit_pull result, resolve only requested
scissors, apply rc_emit_clip and commit with rc_emit_submit. A
successful request may require a temporary zero-base group.

### Device view buffers and sample cache

device/view_buffers.lsrk supplies buffer declarations and Step decisions.
For each rc_view_begin, a zero rc_view_sweep action exposes one old row
for destruction. The terminal actions 1, 2 and 3 request new buffers,
a replacement group or reuse. Lend a complete 13-word row to
rc_view_commit. Forgetting invalidates the key without freeing handles
during a read. The next sweep drains those handles.

device/sample_mode.lsrk accepts physical sample counts 1, 2 and 4.
Pass actual counts at the boundary. A Rust enum discriminant can differ.
Use rc_index_need before inserting through device/resource_map.lsrk.
It preserves a retired payload slot on the detached AVL node. The high
word of rc_msaa_target charges inspected formats. Its low word selects
the retained slot or the current live count for a miss. rc_msaa_seen
checks the acquisition within one view. rc_msaa_action and
rc_msaa_compact implement targeted retirement, stale marks and the
seeded faults. Issue a release on bit zero. A last reference returns
the retired view and texture just after the new live prefix. Destroy
in that order. Rebuild with the selected sample mode and empty roots.

### Frame dispatch and ordering

Import frame_hooks.lsrk from shared/contracts. RcPlainFrame holds
nonzero table indices for drawing and upload preparation. Supply the
plain and post tables to rc_frame_hook. Select post only when installed.
An idle upload returns zero. Zero on a draw or active upload reports
missing registration. RcAdmit holds the three registration slots.
Start next at zero. Call rc_admit_next until zero, dispatching each
returned hook before pixel initialization.

RcBlendPhase holds draw, count, forget and work callbacks. Pair each
successful rc_blend_take with rc_blend_restore of that exact draw id.
Run rc_blend_expired on each deferred order before rc_blend_rebase
lowers any high watermark. Missing producers have revision zero.
The rebase result reports whether any high watermark fell. Pass
the removed and visited counts to rc_blend_forget with the walk seed.

Import observer.lsrk beside types.lsrk. Pass the provider's owner
comparison into rc_entry_order. The RcOrderEntry slot never breaks
a tie. RcSpatialHooks installs write_run, plan, report, sort and sync
as a set. A false rc_observer_install result leaves the unit observer
in place. Lend only the used prefix to rc_observer_touch. An empty
or invalid prefix gives the absent row sentinel. rc_observer_changed
requests queueing on bit zero, extension of all four columns on bit
one and an id reset on bit two. rc_observer_moved requests queueing
only for a tracked row outside its fitted cell. Pass the registered
pose rule's result to rc_pose_result. Zero refuses the reserved key,
one keeps the order, two asks the list to rekey the surviving record.

### Targets, tokens and pose banks

Use shared/contracts/target_loans.lsrk for a presentation loan.
rc_target_loan produces an RcTargetLoan from the issued texture
and view tokens and the image extent. Only reuse rc_target_read
when it returns a nonzero view. The surface key is insufficient
when a supplied texture has changed.

RcNamedTargets pairs the renderer's live view root with the optional
retirement callback index. Install it with rc_named_enable and read
it with rc_named_detach. A zero result requests no action.
RcMsaaOps supplies five typed callbacks. Requests 1 through 5 to
rc_msaa_hook select attach, release, size retirement, post depth or
renewal in that order. Zero for post depth on a renderer without
post means to keep the pass's declared depth.

Use shared/contracts/issuer.lsrk after validating renderer and owner.
rc_payload_held matches RcPayloadId against the held index, length
and generation. Length zero denotes a free slot. rc_selection_order
compares two RcSelection loans to one word table. Supply the UTF-8
comparison of the names as 1, 2 or 3 for less, equal or greater.
An invalid span returns zero. Symbol ids do not order the names.

Use shared/contracts/pose_banks.lsrk for logical poses. RcPoseMap
holds the two live lengths. rc_pose_address returns an RcPoseAddress
with the selected bank, untagged index, missing flag and required
length. Fill a gap with identities, then call rc_pose_publish with
the granted capacity before releasing the write loan. Read a missing
pose as identity. RcGenerationBanks names the three sparse directories
in one physical range. After finishing the prior tick, pass the
rc_poses_turn result to rc_pose_rotate. Save the old pending id for
release only after a successful reallocation. Zero rejects without
changing the directories.

### Geometry users, order and change delivery

In shared/contracts/geometry_users.lsrk start RcGeometryViews at
zero for each pair of sorted, distinct producer and geometry keys.
Call rc_geometry_change until zero. Actions 1, 2, 3 and 4 remove,
insert, keep or rebuild membership. Tracking off leaves both indices
and the visit count unchanged. Publish the new row after consuming
all actions. RcWorldUsers keeps the first view inline. rc_world_insert
returns the number of set writes. Two means to move the saved inline
view and the new view into a set. Give rc_world_remove the count and
first view after a removal. A true result releases the set. A scoped
payload or pose loan uses rc_scope_use on its own reference count.
A zero status refuses the update, one stores the count and two drops
this scope from the map.

In order_loans.lsrk RcChunks belongs to the producer. Before calling
storage/directory.lsrk rc_chunks_take reserve room for the full
512-word chunk. rc_chunk_base consumes the result and returns a
word offset. A bad grant returns the maximum u32. Each RcListChunk
lends a count and id to rc_list_span. Read the start from the high
word and the exclusive end from the low word. Zero is no span.
Call rc_list_prefix on the next RcOrderEntry returned by lower
bound. Keep the next prefix in u64 so the final u32 cannot wrap.

In sync_rows.lsrk start RcRows empty for one read. rc_route_look
returns 1 for a Place owner, 2 for a producer and 0 for an ignored
change. A 3 refuses an exhausted count or invalid producer id.
RcKnownPass belongs to a single normal sync attempt. Call
rc_known_edit with kinds 1 added, 2 removed and 3 changed.
Outputs 1 and 2 request insertion and removal. Deliver the rows
before replaying the ordered edits when a removal occurred.
On unwind discard the attempt and run the restart protocol.

### Per-view targets and sample groups

Use device/name_index.lsrk with device/resource_map.lsrk. The renderer
owns one AVL root per map. rc_name_find returns the payload slot in
the low word and the comparison count above it. RcNameProbe borrows
the half-open range of a view's static names. rc_name_probe selects a
candidate and rc_name_step compares the two UTF-8 loans. Equal strings
keep the same row. Prefixes sort before longer strings and a miss gives
the insertion index. rc_name_after enumerates view ids for retirement.

device/sampling.lsrk supplies rc_sampling_reuse and rc_sampling_equal
for ordered view tokens. rc_sampling_group selects sampler insertion
and replacement of old groups. rc_sampling_release decides which
groups reference a retiring view or depth attachment. Destroy the
groups before their underlying resources. rc_named_depth and
rc_named_drop cover depth ownership and final release.

### Layer writes, clip slots, subscription changes and waiting shelves

In shared/contracts/frame_queues.lsrk, give rc_layer_commit the
head RcLayerWrite and its RcLayerBatch after the writer accepts
the bytes. Keep partly written requests in place. Drain exactly
done entries after the batch and advance the epoch if advance is
set. A false return leaves both inputs unchanged.

RcClipTable describes one producer's 385 words. rc_clip_loan
returns the generation word offset or zero for an invalid address.
Check the live bit and generation with records/clip.lsrk
rc_clip_valid before using any rectangle. RcPoseSubscription
carries a scoped binding to a bound index or a break notification.
Read rc_subscription_requests from the low nibble first. One
removes a bound, two drops a break subscription and three adds one.

In shelf_tokens.lsrk, keep one RcWaits per scope. Each RcWaitTicket
pairs a frozen RcWaiting with a nonzero callback id. Intern shelf
identity for as long as any ticket refers to it. rc_wait_publish
returns zero for a bad loan, one for a duplicate, two for insertion
and three for a capacity retry. Only insertion transfers ownership.
Call rc_wait_cancel_one until zero to forget matching claims.
Release each returned callback once. At sync, merge retained
tickets into the new queue after the producers run.

### Change reads, registration storage, step requirements and pending bounds

In producer_sessions.lsrk RcChangeRead lends RcChanges for one
sync. A zero pose id denotes a shelf-only notification. Pass the
provider's history replacement id to rc_change_restart. Iterate
rc_change_at in declaration order. Even removed rows carry keys.
An RcInitial moves once into an empty store with rc_initial_move.
Use the returned byte count and the destination count to account
for the payloads before installing its spatial observer.

In pipeline_loans.lsrk give RcTargetFilter a range of RcVariantPair
entries in registration order. rc_find_variant returns the first
linear id, 2^32 if absent or 2^32 + 1 on an invalid loan. Send that result to passes/post.lsrk
rc_post_variant, then validate the selected pipeline through
producer/registrar.lsrk rc_pipeline_target. Limit the mutable step
loan to the end of the current producer's reservation. rc_step_insert
fills sparse gaps with rc_default_step and returns false on exhaustion.
Reject an invalid range before any draw. An invalid step loan
refuses insertion and reads as default. Use a zero count for the absent table when calling rc_step_get.

In spatial_work.lsrk, initialize RcSpatialPending empty per row.
Only append to changed when rc_spatial_enqueue returns true.
rc_spatial_dequeue clears just the dirty flag. If rc_spatial_schedule
returns true, append the index to the opposite pose bank. When that
bank becomes current, call rc_spatial_due on every listed row and
append to changed only on true. Reuse the emptied list.

### Immutable images, variant tables and pending pipelines

In image_loans.lsrk an RcImageLoan holds the producer's RcImage,
byte count and creation callback. RcImage.rgba is the retained
owner id. Supply the actual owner and byte length to rc_image_make
each generation. Zero refuses a stale loan. Only mip textures go
through producer/registrar.lsrk rc_mip_texture at registration.
A one-level chain still uses the mip creator if registered that way.

RcPipelineVariants holds one shader, the plain layout and four
alternate table ids. Indices 0 and 1 are depth-capable single and
multisampled tables. Indices 2 and 3 are colour-only. rc_variant_loan
returns zero if absent. Call rc_variant_publish after cloning the
default table, once per alternate. A pending row uses RcPendingSlot
and rc_pending_loan to check producer, generation and index before
consumption. Rebuilding the device invalidates all four tables and
all pending slots. It leaves the producer's image loan intact.

### Clip splitting, pose users and semantic draw order

In clip_runs.lsrk RcClipHooks holds the split, fixed, dynamic,
reset and reference-change entry ids. Skip the split for empty
input or zero references. Start RcClipRun.end at each original
span's start. Call rc_clip_run through that span's exclusive end,
keeping any_clipped across spans. If it stays false retain the
original list. rc_clip_draw selects the draw callback or zero
for ordinary emission.

In pose_users.lsrk RcNotifyPose carries the effective equal flag
after fault selection and the producer's order policy. One
RcPoseUser retains the subscription and its multiplicity.
Pass sync/pose_map.lsrk rc_notify_order and rc_notify_extra
results into rc_pose_dispatch. Order, bound, sync and break use
kinds 0 through 3. Actions 1, 2 and 3 respectively reorder,
update bounds and mark a producer moved. Zero does nothing.
For action 3 supply the lower bound by provider scope and owner
to rc_moved_insert. Reserve one spare cell before a new insertion.

In seam_rows.lsrk RcSeamRecords stores the optional observer and
counted list. Call rc_counted_change on transitions including
removal. RcRecordKey keeps scope, owner and a full u32 part.
Use RcOrderHooks with rc_order_action operations 1 set, 2 remove
and 3 reorder. A zero result means no valid callback.

Sort RcSpatialDraw rows with rc_spatial_order. Results 1, 2 and
3 are less, equal and greater. On 4 fetch each instance's
semantic key through the order mirror, then use rc_semantic_order
with the provider's owner comparison.

### Registration, frame validation and report loans

In registration.lsrk use RcRegistration with a scoped RcAdding.
Call rc_register_begin before invoking the producer. Status 1
indicates a stale session or epoch, 2 a previous sync and 3 an
exhausted owner range. A zero grants a candidate owner equal to
slots. Validate shader keys before changing the renderer. Call
rc_register_publish only for a fully admitted RcRegistered. A
refusal leaves the slot count and capability flags unchanged.
Give rc_frame_read the RcFacts and the results of lifetime, tick
and serial checks. Refusals 1 through 4 identify the simulation,
view, absent camera and empty size in that order.

In retained_loans.lsrk create one RcShelfRef per shelf with a
nonzero id and a live owner. rc_shelf_share returns 0 for refusal,
1 for a retained allocation and 2 for the final release. Copy
the owner, record and pose pair into the snapshot's own tables.
rc_snapshot_find returns the first matching RcRetainedDraw index
or 2^32. For a live report, pass a row with live ids and the
RcReported scope to rc_pose_loan. The resulting RcPosed keeps
the endpoint pair and bone reader separate. Use frame/report.lsrk
rc_report_bone to check a run index. rc_report_place initializes
a white RcPlaced at layer zero. The frozen width and height fields
contain right and bottom coordinates here.

### Shader key table and staged installs

In shader_table.lsrk compare selection names by borrowed UTF-8
bytes, then pass that comparison to rc_selection_cmp with each
word range when the inputs use separate storage. For one
shared word pool use issuer.lsrk rc_selection_order. Values 1 through 3 mean less, equal and greater.
The key index in RcRow names an interned full key. Supply the
RcTableBuilder and the matching row, if any, to rc_table_entry.
Zero refuses an invalid builder. One inserts both row and origin.
Two preserves the existing row. Three reports a conflict with
the first origin. Continue after a conflict during a merge.

Transfer a resolved RcShaderKeys to RcPreparedKeys only on
rc_keys_ready success. Preserve the renderer and count stamp
until installation. Check both again with keys/keyed.lsrk
rc_key_commit before publishing any resolved key.

### Allocation hooks, culling work and pass reuse

Use RcRunHooks in settle_hooks.lsrk to direct allocation.
rc_runs_route returns 0 invalid, 1 singleton, 2 convert, 3
already converted. Under 2, feed the sorted singleton free
list to storage/runs.lsrk rc_runs_activate. Only release that
list after rc_runs_install succeeds. Later singletons use the
same run allocator. The give entry is release_id.

RcBoxes borrows two distinct arrays. rc_box_touch stores a new
representative on every visit. It appends to the dirty queue only
on the first edit. Drain that queue, call rc_box_clean on each
RcChunkBox and return the updated row before refitting its bounds.
An absent representative is 2^32.

In order_cache.lsrk pass the remaining per-view RcOrder list to
rc_order_find after the revision sweep. The missing pass is 2^32.
Supply passes/phases.lsrk rc_blend_holds to rc_order_plan.
Actions 0 through 4 skip, remove, append, replace and reuse.

RcSeated holds a previous and a tentative presentation id. Feed
sync/read.lsrk rc_seat_finish to rc_seated_end and rc_seat_publish
exactly once. On a failed read discard the empty loan or restore
the previous presentation and invalidate the serial before reuse.

### Pixel view map, counted ranges and receipt sink

In runtime_books.lsrk RcPixelRuntime tracks the view map and
its hook. Forward rc_pixel_publish's action to rc_pixel_commit.
An existing key changes in place. Call rc_pixel_remove after a
successful erase. Keep the map on device loss and invalidate
the hook resources with rc_pixel_rebuild. RcCounts borrows the
ordered index from records/counted.lsrk rc_count_index. For
each span initialize at and end. Give rc_counts_consume the
found and old fields from rc_count_next. Zero is a valid count.
2^32 means exhausted. The maximum u64 refuses a stale result.

In receipt_sink.lsrk call rc_receipt_ready before writing a
RcRefusal. Each argument row uses the frozen RcArgument layout.
Start each values/refusal.lsrk rc_receipt_part result with a fresh
RcReceiptCursor at zero. Pass true to rc_receipt_slice initially
and then the previous callback status. Read the start in the high
word and the exclusive end in the low word. A maximum u64 stops
the walk. Deliver the last range even if empty. On immediate abort
only, use rc_receipt_store with a locked 1024-byte slot and an
empty RcLastReceipt. A failed append writes E0002. Stop immediately
and raise the original refusal via the provider. The host retains
the lock, panic and trap responsibilities.

### Public names, shader snippets and baked registration

The [public interface](README.md#public-interface-contract)
maps the crate exports to their defining units. Use the frozen
shared/contracts/types.lsrk records above. For the device enums
use the unchanged gpu/device provider declarations. In public_api.lsrk
rc_render_defaults returns RcRenderDefaults with both formats
supplied by the provider. The pixel key name is `pixel-clear`.
Use values/looks.lsrk rc_place_list for the look list identity,
the schedule module for SCHEDULE and keys for text_key and text_digest.

For an RcShaderSnippet supply the compiled digest to
rc_snippet_baked or the source id and computed digest to
rc_snippet_text. In checked builds call rc_snippet_shape with
the RcSnippetField range and interned names in declaration order.
Statuses 1 through 3 flag a non-record type, different fields
and an invalid range. The build chooses the call site. In a
source build, rc_shader_baked_or transfers the RcShader text and
returns its old id for release. A baked registration calls
rc_registrar_shader_baked without a text argument. The Rust macro
continues to select Rust callers at compile time.

### Device preparation and lazy pipeline entry points

In device/lazy.lsrk keep one RcLazyTable counter per device.
RcLazy rows hold layout and shader ids. Tag 0 marks a vacant
entry, 1 a regular pipeline and 2 a colour-only pipeline. Call
rc_lazy_register once per pending row. rc_lazy_hint is read-only.
Call rc_lazy_take under an exclusive row loan, then issue a
pipeline creation only for a nonzero tag. In pipeline_state.lsrk
rc_pipe_select returns 4 for the default table. rc_pipe_variant
chooses which resources to prepare. Use rc_pipe_inputs,
rc_pipe_sampler, rc_pipe_indices, rc_pipe_layout and rc_pipe_attribute
when translating a registration.

In device/device_requests.lsrk consume rc_pipe_requests and
rc_prepare_slot from the low nibble until zero. rc_prepare_layout
chooses both physical generations. Use rc_prepare_extent before
rc_prepare_pose. The RcPoseGrowth and RcMirrorGrowth results
in preparation.lsrk describe replacement capacity and bytes.
rc_prepare_mirror, rc_prepare_groups, rc_prepare_widen,
rc_prepare_bindings, rc_prepare_keyed and rc_prepare_upload
supply the remaining upload and rebind actions.

In device/presentation.lsrk rc_present_key separates the surface
and shared texture namespaces. rc_present_store returns one
RcPresentation for the exact view. rc_present_depth exchanges
one RcDepthPair for a retained size. Resolve arrays through
rc_present_array. Reserve bytes before initializing RcImageLevel.
Call rc_present_level once for each of rc_present_levels levels.
A failed level does not advance the cursor.

### Device reset and hint order

In device/lifecycle.lsrk rc_device_policy returns bit zero for
eager pipelines and bit one for zero-base emulation. A rebuild
preserves the previous choices. A fresh device uses the simulator
default. The producer and requested names are immutable UTF-8
loans to rc_hint_order. Consume low nibbles first. Zero ends the
walk. One asks rc_lazy_hint for preferred entries and two for the
rest. Neither call consumes a pending layout or shader.

## Resident shader keys

The keys, producer, sync and device groups can use
[shared/contracts/key_sessions.lsrk](shared/contracts/key_sessions.lsrk).
This is a tested handoff. The Rust renderer still owns the live store.
Keep `keyed::PreparedKeys` published until the consumer switches.

For a standalone build stage the sibling modules with
`from contracts import stage` from the root oracle directory, then
call `stage(folder)` on a fresh directory. This stages the frozen
types, registered and slots, and a key_codec.lsrk with the exact
keys/ and vendor functions. In the production join the validator
is already present in keys/prepared.lsrk. Do not add a second codec.

* Each committed slot has one RcShaderRegistration. The producer
  owns name, original source, assembled current text and all named
  part bytes in a single immutable text buffer. The named range
  selects descriptors in the parts array. Each descriptor indexes
  that same text buffer. RcSelection selects a word range and the
  registered name id. rc_shader_read checks route membership,
  renderer, owner, flags and the ranges before publishing a row.
  Only read the selection when selected is one. A recorded registration
  can have no selection. An empty selection still has selected equal
  to one. Read header selector zero for this registration's timing.
  Release the loan before the producer, text or word store changes.
* The renderer creates an RcKeySession with rc_key_session. Pass the
  current device made_any to rc_prepare_keys before preparation.
  Keep eager and pixel in sync with the device and renderer. The
  pixel-clear table row is optional regardless of pixel membership.
* Use rc_renderer_prepare_shader_keys to obtain the stamp and image.
  Protect that pair from edits until consumed. After the outside
  device accepts the manifest, lend the live RcSlotTable, the stamp,
  the exact valid image prefix, the session and disjoint resident
  capacity to rc_key_install. It checks the live identity, count,
  encoding, pixel key and byte extents before any write. The renderer
  grants exclusive access during publication. On refusal both session
  and resident bytes remain unchanged. Discard a consumed stamp.
* Read the canonical table through table_end. Use rc_key_at with
  the installed session, slot number and valid byte count. Zero
  means missing. Borrow 32 bytes at a nonzero offset. Device pixel
  lookups use pixel_key with the same convention. Stop all reads
  before the next installation. Bytes beyond table_end + 32 times
  slots are spare capacity, including after a shorter replacement.

## Staging shader commands

The device group links three unmodified sibling modules from the
GPU provider. See shared/vendor/gpu/device/shared/handle.lsrk for
GdHandles and GdHandleSlot, shared/vendor/gpu/device/shared/shader_key.lsrk
for GdShaderKey and shared/vendor/gpu/device/shared/command.lsrk for
GdStream. Keep a single stream and two disjoint backing buffers for
the lifetime of the frame. Never edit the provider files here.

In device/stream/module.lsrk, rc_module_push takes the current handle
table and its rows, the stream, command storage, byte storage, shader
text and a borrowed key. An empty key selects source. A present key
has 32 bytes. The text fault forces source. For an installed key, use
the offset from rc_key_at or the nonzero pixel_key in RcKeySession.
Pass the empty key for the page executor. On success, the new handle
is staged. A refusal leaves the old handle, rows, command storage
and arena unchanged. Return codes 112 and 113 request more storage,
114 flags an invalid key or exhausted counter and 115 a closed frame.
A duplicate handle reports the provider's 41.

Use rc_module_frame to finish and encode the complete stream as a
recording or a live handoff. Keep the frame and its storage unchanged
until submission returns. Use rc_module_decide once with that result.
Success requires a finished frame. Cancellation clears staged resources
and both lengths. It does not reissue indices. The frame owner still
needs all command producers on that same stream before switching the
host submission path.
