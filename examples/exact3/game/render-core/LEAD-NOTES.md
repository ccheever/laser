# Render core integration notes

The lead owns root files, shared/ and device. Schedule and values are done.
The keys and values handoffs landed in 9103dc16d5. Use
GROUPS.tsv for assignments. Keep prior coverage and evidence when
adding a slice. The original sync
group split at arrival.rs. Arrival owns the shelf model and readiness
tests. Schedule includes post_baseline.rs and its three replayed cases.
Sync owns the renderer, pose map and world transactions. See
[GROUPS.tsv](GROUPS.tsv) for the complete partition.

## keys

Accepted the registration loan and the atomic publication request in
keys/NOTES.md. Use shared/contracts/key_sessions.lsrk with the exact validator
in prepared.lsrk. Import RcShaderRegistration and rc_shader_read
to borrow a committed producer. Use RcKeySession, rc_key_session,
rc_key_install and rc_key_at for the resident image. The staging
recipe and the lifetimes are in [EXPORTS.md](EXPORTS.md#resident-shader-keys). A slot's selection may exist with zero words. Keep
the individual timing bit on RcRegistrationState. The device checks
made_any at preparation and the renderer checks identity and the live
slot count at commit. Do not use the earlier token-only rc_keys_ready
for an encoded image.

Both line conventions are supported. In keys/oracle/integrate.py import
manifest from aggregate alongside import join and call manifest() for
the group list. Keep the local comparison against the Rust files. No
change to the pinned group.py or join.py is required.

## values

Accepted the physical counts, the snapshot copies, both completed rows
and the equivalent edit. The root audit verifies the snapshots, excludes
the two base units from renderer mutations and includes the survivor.
Keep local corruption checks and receipts in values. The root publishes
combined evidence separately. In values/oracle/integration.py use
`from aggregate import manifest` and `join.join(manifest()[0])`.
An already normalized staged ledger and the other group's original
physical counts can coexist. The frozen file partition is unchanged.

## All groups

Keep all work in your group directory. Put one relative K source path
per line in sources.order in dependency order. Include production
sources only. Exclude the shared types file, tests, generated joins and
duplicate copies of provider sources. Use local imports from types.lsrk
for native modules. The lead stages a single copy of the schema. Use
group-specific prefixes for private helpers. Keep public names as in
the interface table. The aggregate check runs each local check.sh in
its own directory.

Use NOTES.md under the heading `## For the lead` to request a schema
change, dependency or build decision. No group requests were present
at the first merge of a4758abd.

## Compiler 378c10b8

Use the current sourced lane environment. The system ar works.
Include every function provider in the join or import its declaration.
Keep f32 literals in typed locals before arithmetic. The copies named
in SILENT-FINDINGS.md are outside the current join. Recheck reachability
before including a provider.

## Integration at e1c90be60

No additional group directories or requests were present. Math and
manifest were refreshed. The joined math subset supplies gm_admitted
and gm_pose_lerp, including their dependencies. Do not duplicate
those declarations in a group.

## Integration at ff3c572c6

The GPU device provider changed lifecycle, recorder and wire. The
vendored copies are current. No group requests or new group directories
had reached the integration branch at this merge.

## Integration at 95645d51d

The lead refreshed the five changed gpu/device copies. No render-core
group requests were present. The K tree helper through gd_op is already
in the join. Reuse these symbols if needed. The root coverage table
covers schedule alone. Each other group keeps only its own paths in
its own coverage.csv. The complete path list is in inventory.csv.
The joined check verifies group ownership, line counts and uniqueness.

## Integration at d45a2a5d3

No additional group directories or requests landed. All selected
provider files match the origin copies. The exported record probe
accepted all 98 layouts as SlabView inputs and editable Slice outputs.
Importing a function with a SlabView argument from a sibling K file
failed with LSR0203. Join that function and its caller in one unit.
See BLOCKERS.md for the minimal example and scalar control.


## Integration at aa1a78cb3

No separate group lane arrived. All twelve groups following schedule
were claimed by the lead. Each has a sources.order, its own three
check artifacts, an oracle, raw timings and research notes. The root
check compiles the unmodified test programs against the combined
library in a scratch target. The base text provider matches snapshot
006. No private patch was applied to a provider.

## Integration at f871cbfb9

The new manifest hash, Vulkan and checksum files and mesh model
are in vendor unchanged. All 64 vendor files match their providers.
The selected sections produced the same joined K source and static
archive as the preceding frame build. No group changed hands.

## Update 6 · producer registration

The initial [seam inventory](SEAMS.tsv) counts a partial path once
per type it waits on. Do not sum those totals across types. Paths
and line counts preserve the baseline so that consumers can find
adopted rows. The registration header is the first slice of
producer::Registered. See [the shared API](EXPORTS.md). No existing
record in types.lsrk changed. The original RcRegistered describes
the name and declaration offsets for the proposed resource table.
RcRegistrationState contains the live renderer id, owner and flags.

The consumers below all import RcRegistrationState,
rc_registration_new, rc_registration_set, rc_registration_has and
rc_registration_find from shared/registered.lsrk as needed. The
overlay performs the migration in producer/oracle/registration.py
after each local transformation. The full check runs both real
sibling imports and the single module that exposes the C ABI.
Paths in this section are relative to game/render-core/src.

### producer

In producer.rs use the header in Registered instead of the
renderer, owner, arrival, pose read, empty report and Y order
fields and the optional Uniform pointer. In producer/registrar.rs
replace the four assignments with rc_registration_set for selectors
2, 3 and 4. A general order rule clears the last bit. In time.rs
use selector 0 and remove Uniform, Write and both stored functions.
The K splice and frame byte encoder take their place. Only time.rs
can leave partial on this change. Dynamic producers, layouts and
resource vectors still belong to the host.

### sync

For renderer.rs create the header with rc_registration_new at the
slot selected by K. Import RcUniformState from shared/registered.lsrk
and rc_uniform_new and rc_uniform_publish from shared/binding.lsrk.
Publish only after validation succeeds. A plain registration leaves
an existing time tail active. For renderer/pose_map.rs use selectors
4 and 2. In renderer/sync.rs and renderer/world.rs use the owner
and selector 2. The slot array, seat and subscriptions remain live
Rust objects.

### frame

In frame.rs replace the writer function pointer with the session
RcUniformState from shared/registered.lsrk. The encoder in
producer/time.lsrk imports rc_uniform_timed from shared/binding.lsrk
and chooses the plain or timed payload. Forward its bytes to
Gpu::globals. In frame/report.rs query selector 3 instead of
report_empty. In frame/plan.rs use the header for slot identity
when planning batches. The plans, commands and report callbacks
still need their own owners.

### arrival

In arrival.rs set selector 1 for both registration paths. Use
the same header for the payload token. Rc identity and the shelf
callbacks still prevent completing the row.

### keys

In keyed.rs pass selector 0 to rc_selected_words. It describes
this registration even after another producer has requested the
shared time tail. PreparedKeys and resident slots remain in Rust.

### device

In gpu/pipelines.rs use header.owner for the producer index.
In buffers.rs, gpu.rs and gpu/named.rs the header can identify
a registration via rc_registration_find. Pipeline descriptors,
attachment tables and per-view buffers still need their own storage.

### passes

In batch.rs use the two identity words in rc_batch_source.
For phases.rs and post.rs rc_registration_find can resolve a slot
before asking its policy. The borrowed ordering and post callbacks
remain separate dependencies.

### spatial

Use header.renderer and header.owner for bound identity in
spatial.rs. The order observer and pending queues remain in Rust.

### assets

In layers.rs and records/geometry.rs rc_registration_find checks
the producer identity before looking up a layer or geometry. It
does not provide borrowed texture bytes or WorldUsers.

### records

In counted.rs the default row is the zero registration. For
records/seams.rs selector 4 distinguishes Y-only notification.
The store, observer lists and pose-order callback still block
those files.

## Producer subscriptions

Import RcProducerCalls, RcDeadlines and the six operations below from
shared/callbacks.lsrk. A registration starts with zeroed calls.
The two stored hook types can leave Rust. External Producer bodies
and their borrowed arguments still prevent whole-file completion.

### producer

In producer.rs remove Deadline and both optional function pointers.
Store RcProducerCalls. In producer/registrar.rs use rc_hook_install
with event 0. In adding.rs and producer/sync.rs keep the external
producer and records loan until their owners can provide them.

### sync

In renderer.rs replace the deadline vector with RcDeadlines. Call
rc_deadline_admit after the registration succeeds. If it returns a
prior tail, lend that row to rc_deadline_link. In renderer/sync.rs
keep actual producer.sync calls and the world borrow in the host.

### frame

In frame/report.rs use rc_deadline_first and rc_deadline_resume to
request one producer at a time. Do not visit idle producers. The
host supplies only the requested until answer. Frame construction
and frame/plan.rs still borrow device and producer objects.

### arrival

In arrival.rs use rc_hook_install with event 1. Replace the stored
pending function with rc_hook_pending and hand the returned tick
to the external sync call. The shelf still owns live token references.

### passes, device and assets

The subscription API supplies neither draw nor resource callbacks.
Keep batch.rs, phases.rs, post.rs, buffers.rs, gpu/named.rs,
gpu/pipelines.rs and layers.rs partial. A deadline indicates a
producer to query, never permission to evaluate a draw callback.

## Producer store and payloads

Import RcPayloadLease and rc_payload_vacant, rc_payload_extent,
rc_payload_issue and rc_payload_retire from shared/payload.lsrk.

### records

In records.rs replace the generation and length pair. Initialize
only new rows, reuse retained generations, check rc_payload_named
and retire before releasing the run. Use the K free-run operations
from storage/runs.lsrk for the store's single-record slots too.
Their high-water mark replaces a second host scan. Keep
records/seams.rs, counted.rs and clip.rs partial while they still
consume typed user lists, subscription callbacks and clip tables.

### producer

producer/sync.rs can borrow the new leases through Store. Check
owner and renderer before resolving a lease, then resolve users
by scope. The lease does not carry an Owner or a user list.

### frame

In frame.rs, frame/plan.rs, frame/report.rs and report.rs use
the mirror prefix after a release. Its extent may be less than
the number of retained lease rows. The frame still borrows the
live producer and command sink.

### sync, spatial and passes

renderer.rs, renderer/pose_map.rs, renderer/sync.rs, renderer/world.rs,
spatial.rs, spatial/store.rs and batch.rs can use the Store lookup
through the existing interface. Retain live owner maps, pose and
order observations and callbacks until their producers publish them.
The change removes two sets of host allocation decisions. It frees
no additional complete row.

## Slot routes

Import RcSlotTable, RcSlotRoute, rc_slots_new, rc_slot_bind,
rc_slot_find and rc_slot_commit from shared/slots.lsrk.

### sync

In renderer.rs replace producer_of and the independent arrival bit.
Use rc_slots_new at construction and table.slots as the next dense
index. Lend one spare route for rc_slot_bind per look. The old owner
on duplicate selects the refusal's producer name. Call rc_slot_commit
once per producer. renderer/world.rs and renderer/sync.rs resolve
look ids through rc_slot_find. The latter reads table.external on
rebuild. renderer/pose_map.rs still borrows live moved Owner values.

### producer

In rows.rs use rc_slot_find instead of the KeyMap lookup. Pass
the result to rc_row_extent. In adding.rs use the slot cursor for
leases. The table has no access to dynamic producer bodies.

### passes

In post.rs use rc_slot_find for membership before forwarding a
changed look. phases.rs still needs producer callbacks.

### frame, device, assets, keys and records

Use committed slot indices as before in frame.rs, frame/plan.rs,
frame/report.rs, buffers.rs, gpu/named.rs, gpu/pipelines.rs,
zero_base.rs, layers.rs, records/geometry.rs, keyed.rs and
records/seams.rs. Keep the host objects behind these indices.
The new table replaces the look map and cursor only.

## Device generations

Import RcDeviceEpoch, rc_device_epoch, rc_device_restore and
rc_device_retarget from shared/epoch.lsrk. Device owns the epoch.
Other consumers borrow the renderer's current device.

### device

In gpu.rs replace current, newest and the next id with the epoch.
Test rc_device_retarget before a format change. A loss followed by
a plain restore resets the cursor and preserves the high generation.
In gpu/emit.rs, gpu/msaa.rs, gpu/named.rs, gpu/pipelines.rs,
buffers.rs and zero_base.rs use the handle allocator through Gpu.
Keep actual typed device resources with their owner.

### sync

renderer.rs can restore an older generation but must preserve
the highest one for the next format change. Slot keys and resource
reconstruction are independent of that test.

### frame, assets and passes

For frame.rs, time.rs, layers.rs, phases.rs, pixel.rs and post.rs
borrow the admitted epoch via Gpu. This does not make the renderer
the owner of an external handle, a Command or the callback payload.
No additional whole file can leave partial with the epoch alone.

## Shared group contracts at 03cc742837

The directories in this section are relative to shared/contracts.
Run ./shared/check.sh at the crate root. Its scratch contracts folder
contains the unchanged schema and the exact provider copies. Import
each named record from its declaration module. See EXPORTS.md for
preconditions. Add the use to your own group ledger on integration.

### storage, records, producer, sync, spatial and frame

Use RcInstanceLook and the four rc_instance_ operations in
instance_rows.lsrk for retained (instance, look) pairs. Use the
provider comparator before comparing the look id. The scope and
canonical bytes determine ordering. Do not sort by token or borrow
a compacted byte offset. Keep separate storage for entity owners.

### frame, assets, passes, producer and device

In frame.rs, layers.rs, phases.rs, pixel.rs, post.rs and device
commands, use writer.lsrk and RcWriter for the byte and command
prefixes. Shader source costs arena space without an upload charge.
Use rc_writer_buffer for WriteBuffer and rc_writer_append for other
reservations. Discard the unpublished frame on a failed fill.

### sync, frame, assets, passes and device

For renderer.rs and renderer/sync.rs use seats.lsrk to take and
publish RcSeatSlot with the action from sync/read.lsrk. Keep the
presentation guard alive through unwind. For frames, geometry
consumers, buffers and passes, validate rc_seat_visible before
looking up view-specific resources. No view receives a restored
seat before the next successful read.

## Imports for the eleven ready groups

The frozen types are now accessible at shared/contracts/types.lsrk.
Use the declaration names in EXPORTS.md. Existing sources.order
continues to select production code. The sibling tests in
shared/contracts show imports and the exact call labels, including
how to lend local arrays. The lead integrates each consumer with the
common production join. Report new imports in NOTES.md.

| Group | Starting operations and rows |
|---|---|
| values | In refusal.rs use RcArgument and RcRefusal ranges with rc_receipt_part. Preserve the caller's error. In looks.rs RcPlace needs the store witness. |
| keys | In keys.rs and keyed.rs lend RcSelection word ranges to rc_bundle_append and validate RcPreparedKeys with rc_key_commit. Keep the public map mutation boundary visible. |
| storage | In poses.rs use RcPoseRange with rc_pose_named. In order.rs RcOrderEntry.owner indexes a live owner. Use instance_rows.lsrk for its instance component. |
| spatial | In spatial.rs use RcBox3 and RcPlacement for observer data. Reacquire RcOrderEntry after every rekey. |
| assets | In records/geometry.rs use reach.lsrk to cache rc_geometry_reach results. In layers.rs use passes.lsrk for mip selection. |
| records | In records.rs use RcRecords and RcOwnerChange with RcPayloadLease. In counted.rs read admitted pipelines from RcPipelineBook. |
| producer | In producer.rs and producer/registrar.rs replace the builder defaults, face setters, samples and dense id append with declarations.lsrk. Select post and mip operations with passes.lsrk. |
| arrival | In arrival.rs keep RcWaiting and RcRetainedDraw beside the registered owner. Resolve the pending operation via shared/callbacks.lsrk before releasing the retained draw. |
| sync | In renderer.rs and renderer/sync.rs use the seat reservation and the post and layer choices from passes.lsrk. Reject stale keys before visiting producer rows. |
| passes | In batch.rs and phases.rs give rc_plan_push validated span and clip ranges. In post.rs consume the action bits from rc_post_actions. |
| frame | Use rc_plan_draws on the exact RcPlan batch subrange in frame/plan.rs. In frame.rs use the writer, seat and post decisions. |

For device, gpu/emit.rs and zero_base.rs consume the same checked
batch rows. The frame writer forwards the device's own resource
handles. Keep ownership with the issuing device.

## Attachment, layer, record and pixel consumers

* Frame and passes can probe a sample row in attachments.lsrk before
  requesting a new view. Device maintains the reference count and
  consumes the retired pair. Never retain the index across a release.
* Producer and assets pass one layer to resources.lsrk. The stride
  includes every mip in that layer. The producer owns the bytes.
* Producer, records, arrival and sync use RcRecordLoan for the current
  callback. Report the first refusal before reading reference counts.
* Passes and frame use pixel_hook.lsrk to apply options and publish
  only fitted grids. Device uses the same hook to declare a vertex
  uniform for its owner and forget the prepared resources on rebuild.

The frame adapter and emitter now use the device fallback directly.
Pass producer and half-open instance bounds to rc_zero_lookup before
issuing a nonzero draw. Discard the temporary binding after the draw.
The frame exposes no retained loan of mapped order bytes.

## Poses, change readers and record rows

Storage supplies the lowest free index to instance_slots.lsrk. Records
and producer can check a pose loan with the same module. Sync and
producer share the order and lifetime rules in row_sessions.lsrk.
Records, storage and spatial can forward the movement bits without
re-reading the store. The slot table retains keys while occupied.
Readers borrow the change payload only during the callback.

## Provider arrivals at 31a620780c

Use [the tested provider snapshots](EXPORTS.md#upstream-interfaces-at-31a620780c)
for new work. Storage, records, producer and sync share one owner pool.
Sync, passes and frame borrow current simulation and camera state.
Producer uses the same change loans as sync. Keys uses reflected
fields and shader modules. Storage and spatial reuse sort buffers.
Values gets the listed Place witness from the simulation's registered
schema. Frame and device share the handle transaction and command
stream. Keep the original Rust control until the consumer has an
independent replay and the full join has passed.

## Per-view buffers and multisampling

Use one RcViewSweep per producer and view. Lend the 13-word rows to
rc_view_sweep until a final action. Consume each retirement before
lending the updated prefix again. After an allocation or replacement,
commit the issued handles before invoking the producer. Copy both
encoded pose keys into the cache in one rc_view_cached call.

The attachment owner pairs RcSampleMode with two GDTree roots.
Acquire only after a miss in this view. During release read the
token before compaction. A depth leak seed removes the acquisition
without decrementing the reference. A size retirement may invalidate
an old mark. Never match the index without the generation.

## Frame, phases, order and spatial

Frame and layers share rc_frame_hook. Producer and renderer use a
fresh RcAdmit cursor per registration. The renderer owns RcBlendPhase
and its revision high watermarks. Finish every rc_blend_expired
query before updating any watermark. Spatial owns RcSpatialHooks.
Order passes the first occupied slot of a touched chunk. Keep owner
comparison in the provider's order even if the slot number changes.
Records validates pose-order output before the eager check returns.
See [the interfaces](EXPORTS.md#frame-dispatch-and-ordering).

## Resource and generation loans

Frame, phases and device use the presentation loan and target
dispatch rows in target_loans.lsrk. Check the complete texture token.
For producer and records, issuer.lsrk checks the held run after the
renderer and producer checks. Keys supplies the byte ordering of
the names before comparing the recorded shader words. Renderer,
storage and sync share pose_banks.lsrk. The instance bit selects the
vector. Keep the fresh directory when swapping pending and unsettled.
See [the loan conventions](EXPORTS.md#targets-tokens-and-pose-banks).

## Geometry updates, ordered chunks and sync

Give the geometry merge sorted, distinct pairs after filtering out
non-emitting, procedural and view-local batches. Order owns the
physical chunk ids. Consumers use a list's physical spans, even
when the logical chunk order differs. Sync preserves removed keys
through the callback, then replays changes in original order.
See [the handoff](EXPORTS.md#geometry-users-order-and-change-delivery).

## Frame queues and shelf callbacks

One partially written layer can span frames. Preserve its row.
Always validate a borrowed clip id against its current generation.
During shelf sync, register fresh callbacks in a separate queue
and discard duplicates from the old queue during the merge.
See [the handoff](EXPORTS.md#layer-writes-clip-slots-subscription-changes-and-waiting-shelves).

## Producer and culling state

Move initial payloads and spatial storage once at registration.
Pipeline ids can leave gaps in the per-step table. Unregistered
steps use default requirements. A culling row can be both dirty
and scheduled for a later rotation.
See [the handoff](EXPORTS.md#change-reads-registration-storage-step-requirements-and-pending-bounds).

## Immutable and pending resources

Keep immutable image bytes for device rebuilds. Discard alternate
pipeline tables with the device. A stale generation cannot borrow
a pending pipeline in a replacement table.
See [the handoff](EXPORTS.md#immutable-images-variant-tables-and-pending-pipelines).

## Clip and pose callbacks

Keep original spans when no live clip occurs. A pose change
can update bounds without reordering or notifying the producer.
Compare semantic owner and part only when a spatial draw ties
on both depth and deferred batch.
See [the handoff](EXPORTS.md#clip-splitting-pose-users-and-semantic-draw-order).

## Registration and inspection

Check keys before publishing a new registration. Reject an
unsynchronized world before inspecting the view. Preserve
retained endpoint pairs independently of later pose rotation.
See [the handoff](EXPORTS.md#registration-frame-validation-and-report-loans).

## Key preparation

Compare numeric words after comparing producer names. Keep the
first provenance even on an identical duplicate. Check registration
count and identity at commit as well as at preparation.
See [the handoff](EXPORTS.md#shader-key-table-and-staged-installs).

## Run allocation, culling and order reuse

Converting a singleton pool is one-way. Preserve the last
representative of a dirty chunk even when it changes twice
before refitting. Sweep wrapped revisions across views before
looking up an order in one view.
See [the handoff](EXPORTS.md#allocation-hooks-culling-work-and-pass-reuse).

## Pixel registration and refusal delivery

A rebuild drops GPU state while retaining each view's grid.
A count of zero is a hit. A refusal writer stops on the first
failed callback. An overflow replaces the full receipt with
the five-byte overflow code.
See [the handoff](EXPORTS.md#pixel-view-map-counted-ranges-and-receipt-sink).

## Registering a shader

Use the provider's formats and the registry's own name ids.
Choose the source or baked entry at generation time. A baked
caller should have no expression computing a shader string.
See [the handoff](EXPORTS.md#public-names-shader-snippets-and-baked-registration).


## Keys and values integration

Both directories retain the integration branch's complete contents,
including standalone evidence and their physical line counts.
The combined run checks the inventory against the reference and
stages every group check under the build target. Root evidence
carries the new archive and reruns. The lead does not publish into
another writer's directory.

The keys mutation receipt pins oracle/group.py and oracle/join.py.
Both match the receipt. Use oracle/aggregate.py for the combined
manifest. It calls the pinned validator over a disposable copy of
the ledgers and uses the original production files for the build. Device-specific test assembly and the two
multiline edits live in oracle/device_group.py. The keys run supplies
its own checked evidence path. The root reads that fresh file.
The values numeric formatters are compared byte for byte with
the latest base snapshot before staging the join. The aggregate
survivor list includes both handoffs.

The combined entry point is the root check.sh. Use
`from aggregate import manifest` from a lead script under oracle/
to validate both line conventions. The pinned join.manifest on
its own expects every group ledger in inventory units. A group script
staging just its own ledger can still encounter a physical count in
the other group. Use the combined entry point for that integration
until both group scripts can adopt the aggregate manifest.

## Typed submission across frame and device

The frame owner still lends Writer.commands and Writer.bytes.
The device group can select the typed actions but cannot retire the
Rust command storage until the frame writer, the submitter and all
producers agree on which owner publishes the finished packet.
Keep the byte arena live while command descriptors reference ranges
within it. A cancelled frame must cancel its handle changes too.
See the [current provider entry points](EXPORTS.md#upstream-interfaces-at-31a620780c).

## frame

The device now has a K shader command path for source, keyed and
forced-text creation. Import GdStream, GdHandles and GdHandleSlot
from the upstream modules named in
[EXPORTS.md](EXPORTS.md#staging-shader-commands), and rc_module_push,
rc_module_frame and rc_module_decide from device/stream/module.lsrk.
Use one stream per frame for all producers. Do not finish the frame
at a shader boundary. A refused submit cancels handle staging with
byte and command publication. Keep the Rust path until every producer
can write into this stream.
