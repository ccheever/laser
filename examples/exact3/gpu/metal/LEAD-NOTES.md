# Metal group handoff

Reports is done at rung 3. The lead took resources at f1b2fa18e0
and pacing at 0846c3ee3f after the two group lanes retired. The lead
also holds native and took archive in 8f16184cce and validation in
62a953493d after checking the merged directories and lane list.
The lead took passes in f624712953 after verifying the lane list.
Four groups are open and can start
against the published interfaces. All directories have landed. The pacing,
resources and surfaces decisions below answer their NOTES.md at
9103dc16d5. Use their current group implementations, vectors and
controls. The earlier lead pacing prototype is superseded.
The original inventory in [SEAMS.tsv](SEAMS.tsv)
comes from the blocker log and the eleven coverage tables.
Line counts overlap. The order covers the original waiting population,
including rows since freed. The window consumer was added to the two
layer entries after the first resource-map inventory.

## New device imports at aa4e82d684

Stage the three files from vendor/device/shared beside each other.
Use direct imports. No declarations in shared.lsrk have changed.

* Queue, resources, validation, passes and transfers can use GdHandle
  and gd_handle_check from handle.lsrk for typed generation checks.
  Preserve the generation until the device table has validated it.
  The Metal map then addresses a resource by kind and index.
* Archive, queue, validation and resources can consume GdShaderKey and
  gd_shader_key_from from shader_key.lsrk. Keep the shader bytes in
  device order for gm_library_key and gm_variant_find.
* Resources, passes, transfers, surfaces, native and validation can
  import descriptor and binding rows from command.lsrk. Its command
  functions write a frame. An existing frame still needs a reader and
  a live transaction from the device owner. See [NEEDS.md](NEEDS.md).

The shared device test checks a baked-shader command with high index
and generation bits, an exact Metal layout hit and a layout miss.

## Mutation checks

The common check verifies each saved fixed-vector refusal before it
can appear in evidence. Run `./check.sh verify-seeds` inside your group.
When K or vectors change, see the seed and kmutate instructions in
[README.md](README.md). Group overrides belong under your own oracle/seeded.
The joined report distinguishes the fresh scratch evidence digest from
the evidence the group published in its checkout.

## Linking

Use the exact files in [EXPORTS.md](EXPORTS.md) as siblings in scratch.
Compiler 3214567e permits cross-file edits, borrowed arenas, typed numeric
rows and checked arguments. Import each named type from its definition,
including nested records. The original 50 layouts in shared.lsrk stay
fixed. Public additions live in shared/. Storage is always owned by a
single K protocol. Rust can supply storage capacity and native retains.
The root check runs each group's check, shared Rust observations and K
replays, the joined native and wasm32 graphs and the Apple integration.

For each arena row below, import the record directly from shared.lsrk
or shared/rows.lsrk as listed in EXPORTS.md. Import the three operations
from shared/arena_ops.lsrk. Append at the old length. Use that slot to
read or exchange the value. Release any displaced native retain only
after the exchange. These are internal K loans. No arena crosses an SDK
callback or a new WebAssembly invocation. A published row still needs
its group's native conversion and bypass proof before promotion.

## reports

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| memory.rs | MetalDevice.layers | gm_layers.lsrk | For memory observations borrow the full ordered prefix maintained by gm_layers_edit. |
| memory.rs | surface::MetalSurface | gm_surface.lsrk | Borrow the snapshot token regardless of visibility. The memory walk charges every retained snapshot. |
| memory.rs | resources::Map | gm_directory.lsrk | Use gm_directory_find for one live key or gm_directory_next to walk occupied slots. |
| memory.rs | resources::Object | gm_objects.lsrk | Lend the raw size and kind of the object at the slot selected by gm_account_open or gm_account_reply. |
| memory.rs | transfer::Transfers | arena_ops.lsrk | GmTransferBatch with gm_batch_append, gm_batch_get and gm_batch_exchange |
| memory.rs | indirect::IndirectClamp | arena_ops.lsrk | GmClamp with gm_clamp_append, gm_clamp_get and gm_clamp_exchange |
| memory.rs | InFlight | arena_ops.lsrk | GmFlight with gm_flight_append, gm_flight_get and gm_flight_exchange |
| memory.rs | transfer::PendingReadback | arena_ops.lsrk | GmPendingRead with gm_read_append, gm_read_get and gm_read_exchange |
| memory.rs | MetalDevice.retired | arena_ops.lsrk | GmRetired with gm_retired_append, gm_retired_get and gm_retired_exchange |
| memory.rs | transfer::Bucket | arena_ops.lsrk | GmBeltBucket with gm_bucket_append, gm_bucket_get and gm_bucket_exchange |
| memory.rs | transfer::Chunk | arena_ops.lsrk | GmUploadChunk with gm_chunk_append, gm_chunk_get and gm_chunk_exchange |
| ffi/timestamps.rs | PassContext.sample | arena_ops.lsrk | GmSample with gm_sample_append, gm_sample_get and gm_sample_exchange |
| memory.rs | transfer::Belt | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use the complete request size as number and the bucket row as value. |

Keep memory.rs on the live directory only. gm_object_read in
gm_objects.lsrk checks the token before lending an object projection.

For memory.rs the snapshot token remains a raw SDK loan. Selection
ignores visibility. A hidden surface can still own a snapshot.

For src/memory.rs import gm_account_open, gm_account_reply and
GmMemoryWalk from gm_accounting.lsrk. Pass gm_directory_next the marks
from gm_directory.lsrk. This replaces the live object iterator and
all memory calculations, including the Rust idle_bytes and held_bytes
subtotals. Host calls supply one size and no policy. Layer enumeration borrows the ordered prefix produced by gm_layers_edit
in gm_layers.lsrk. This closes the 71 lines of memory.rs. The check replaces the opening
request and subsequent request and overwrites the final answer separately.

The render timestamp adapter now dispatches gm_clock_request,
gm_buffer_requests and gm_pass_requests from reports/requests.lsrk.
A group passing the native token must keep it live through the complete
batch. The optional sample loan still crosses render and compute as a
native tuple. The shared GmSample storage interface remains published.

## resources

The registry width changes from f4dbe0db71 are integrated. The group
now writes its report to metal_resources/evidence.json under its own
Cargo target. The parent removes any old copy, reads that fresh output
and copies it to the disposable group directory for the combined digest.
The historical replay lock now points to the new registry sweep. Its
original general resource program still has SHA-256 prefix 003d7e57b9a2.

Accept the generation-scoped registry. Queue owns publication and
retirement. GmPrepared.stages and GmPipeline.stages identify the same
immutable stage span. GmComputeState.slots selects its binding span.
Keep a separate byte column for names and use offsets. Pin the library
token, workgroup shape, size fields and vertex slots through the last
accepted pipeline. Abort drops the unpublished loan. Replacement and
device loss close admission before draining existing loans. Continue
using gm_resources_choose and gm_resources_probe with the existing
Rust backing until manifest supplies persistent variants and device
supplies descriptor and reflection loans in [NEEDS.md](NEEDS.md).
Keep the indirect windows and u32 request counts unchanged.

Resolved the failure at resources/oracle/sweeps.py line 80,
`AssertionError: stale mutation vendor_sha256`. Before the takeover,
the merged inventory listed 49 vendor files against the original 46.
The lead's generator had an additional archive-only branch. The old
and new programs for all 1,055 resource expressions were byte-identical.
The [replay lock](resources/oracle/replay-lock.json) pins the historical
sweep, current inventory, generator and emitted program separately.
The standalone check passed all 147 tests per arm and all 47 binding
controls after that change. [Resource research](resources/research.md)
gives the comparisons and stale-input tests.

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| resources.rs, indirect.rs | resources::Map | gm_directory.lsrk | Use gm_directory_find for one live key or gm_directory_next to walk occupied slots. |
| resources.rs, indirect.rs | resources::Object | gm_objects.lsrk | Resolve staged before live with gm_object_resolve. Verify kind and index with gm_object_read. |
| resources.rs | resources::TextureData | gm_owners.lsrk | gm_texture_open and gm_texture_end replace level and view-end arithmetic. |
| indirect.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| resources.rs, indirect.rs | MetalCounters | gm_counts.lsrk | gm_counts_add and gm_counts_since update GmCounters and compute frame deltas. |
| indirect.rs | transfer::Transfers | arena_ops.lsrk | GmTransferBatch with gm_batch_append, gm_batch_get and gm_batch_exchange |
| resources.rs | resources::StagedResources | arena_ops.lsrk | GmStaged with gm_staged_append, gm_staged_get and gm_staged_exchange |
| indirect.rs | indirect::IndirectClamp | arena_ops.lsrk | GmClamp with gm_clamp_append, gm_clamp_get and gm_clamp_exchange |
| resources.rs | archive::Archive | arena_ops.lsrk | GmArchiveState with gm_archive_state_append, gm_archive_state_get and gm_archive_state_exchange |
| resources.rs | archive::Entry | arena_ops.lsrk | GmArchiveEntry with gm_entry_append, gm_entry_get and gm_entry_exchange |
| resources.rs | resources::ViewData | arena_ops.lsrk | GmView with gm_view_append, gm_view_get and gm_view_exchange |
| indirect.rs | indirect::PassIndirect | arena_ops.lsrk | GmIndirect with gm_indirect_append, gm_indirect_get and gm_indirect_exchange |
| resources.rs | resources::PreparedPipeline | arena_ops.lsrk | GmPrepared with gm_prepared_append, gm_prepared_get and gm_prepared_exchange |
| resources.rs | resources::Bound | arena_ops.lsrk | GmBound with gm_bound_append, gm_bound_get and gm_bound_exchange |
| resources.rs | resources::GroupEntries | arena_ops.lsrk | GmGroupEntries with gm_group_append, gm_group_get and gm_group_exchange |
| resources.rs | resources::Pipeline | arena_ops.lsrk | GmPipeline with gm_pipeline_append, gm_pipeline_get and gm_pipeline_exchange |
| resources.rs | resources::ComputeState | arena_ops.lsrk | GmComputeState with gm_compute_state_append, gm_compute_state_get and gm_compute_state_exchange |
| resources.rs | resources::PipelineBatch | arena_ops.lsrk | GmPipelineWork with gm_pipeline_work_append, gm_pipeline_work_get and gm_pipeline_work_exchange |
| resources.rs | archive::PipelineKey | arena_ops.lsrk | GmPipelineKey with gm_pipeline_key_append, gm_pipeline_key_get and gm_pipeline_key_exchange and GmTargetKey with gm_target_key_append, gm_target_key_get and gm_target_key_exchange |
| resources.rs | Libraries | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_library_key in gm_keys.lsrk to concatenate all 64 bytes. |
| resources.rs | validate::BindingSizes | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_order_pair on group and binding and store the entire size. |
| resources.rs | archive::Collection | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Build the full seal and descriptor span with gm_collection_key in gm_keys.lsrk. |
| resources.rs | ffi::PipelineResult delivery | gm_callbacks.lsrk | Native uses gm_signal_open with tag 4. gm_signal_finish hands off the state or error once. Keep the receiver in the resource batch. |

In resources.rs import gm_object_resolve from gm_objects.lsrk to replace
staged.get().unwrap_or_else(live). Use gm_object_write and
gm_object_read on the frozen GmObject arena for K-only batches. Move
retains with their rows. The adapter still projects device and manifest
types.

Replace the resources.rs Map alias with the loans in
shared/adapter/directory.rs. Import GmDirectory and the six gm_directory_*
operations from gm_directory.lsrk. The live and staged maps use a
separate header each. Move retained values in gm_directory_next order
when committing or growing. Indirect.rs now resolves draw buffers via
that directory. Pipeline objects and native command issuance remain.

## validation

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| validate.rs | resources::Map | gm_directory.lsrk | Use gm_directory_find for one live key or gm_directory_next to walk occupied slots. |
| validate.rs | resources::Object | gm_objects.lsrk | Resolve staged before live with gm_object_resolve. Verify kind and index with gm_object_read. |
| validate.rs | CheckedFrame | arena_ops.lsrk | GmCheckedFrame with gm_checked_append, gm_checked_get and gm_checked_exchange |
| validate.rs | validate::Checks | arena_ops.lsrk | GmChecks with gm_checks_append, gm_checks_get and gm_checks_exchange |
| validate.rs | resources::Bound | arena_ops.lsrk | GmBound with gm_bound_append, gm_bound_get and gm_bound_exchange |
| validate.rs | resources::GroupEntries | arena_ops.lsrk | GmGroupEntries with gm_group_append, gm_group_get and gm_group_exchange |
| validate.rs | resources::Pipeline | arena_ops.lsrk | GmPipeline with gm_pipeline_append, gm_pipeline_get and gm_pipeline_exchange |
| validate.rs | resources::ComputeState | arena_ops.lsrk | GmComputeState with gm_compute_state_append, gm_compute_state_get and gm_compute_state_exchange |
| validate.rs | Libraries | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_library_key in gm_keys.lsrk to concatenate all 64 bytes. |
| validate.rs | validate::BindingSizes | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_order_pair on group and binding and store the entire size. |
| validate.rs | Checks.variants | gm_visitors.lsrk | gm_variant_find replaces the exact layout or first matching shader range lookup. The variant loan belongs to manifest. |

The registration and preflight adapters now use gm_library_key from
gm_keys.lsrk and gm_variant_find from gm_visitors.lsrk. Supply the
catalogue in ascending shader and layout order. An empty layout slice
requests the first matching shader. A 32-byte digest requests exactly
that layout, including an all-zero digest. Only the compute caller
explicitly retries a missing layout with an empty slice. Never retain
an ordinal across a changed window or a catalogue edit.

Validate.rs must pass the live loan to gm_object_read in gm_objects.lsrk
and check both kind and index. The full device view remains in NEEDS.md.

Use gm_directory_find in gm_directory.lsrk to resolve existing shader
and pipeline keys in validate.rs. The Rust Map::get bridge already
does this. The typed validation view is still requested in NEEDS.md.

## passes

The compute, vertex and fragment visitors now retain distinct length
rows. A pipeline change clears the validity word while preserving the
31 lengths. K decides when to upload again. Keep each loan local to
the pass. The resource owner must still expose live binding metadata
and retain the native resources through dispatch. The manifest supplies
field order for the SDK sizes buffer. See [the pass contract](passes/README.md).

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| render.rs, compute.rs | resources::Map | gm_directory.lsrk | Use gm_directory_find for one live key or gm_directory_next to walk occupied slots. |
| render.rs, compute.rs | resources::Object | gm_objects.lsrk | Resolve staged before live with gm_object_resolve. Verify kind and index with gm_object_read. |
| render.rs, compute.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| render.rs, compute.rs | MetalCounters | gm_counts.lsrk | gm_counts_add and gm_counts_since update GmCounters and compute frame deltas. |
| render.rs | resources::ViewData | arena_ops.lsrk | GmView with gm_view_append, gm_view_get and gm_view_exchange |
| render.rs | indirect::PassIndirect | arena_ops.lsrk | GmIndirect with gm_indirect_append, gm_indirect_get and gm_indirect_exchange |
| render.rs, compute.rs | resources::Bound | arena_ops.lsrk | GmBound with gm_bound_append, gm_bound_get and gm_bound_exchange |
| render.rs, compute.rs | resources::GroupEntries | arena_ops.lsrk | GmGroupEntries with gm_group_append, gm_group_get and gm_group_exchange |
| render.rs | render::PassContext | arena_ops.lsrk | GmPassContext with gm_pass_context_append, gm_pass_context_get and gm_pass_context_exchange |
| render.rs | resources::Pipeline | arena_ops.lsrk | GmPipeline with gm_pipeline_append, gm_pipeline_get and gm_pipeline_exchange |
| compute.rs | resources::ComputeState | arena_ops.lsrk | GmComputeState with gm_compute_state_append, gm_compute_state_get and gm_compute_state_exchange |
| render.rs, compute.rs | PassContext.sample | arena_ops.lsrk | GmSample with gm_sample_append, gm_sample_get and gm_sample_exchange |
| compute.rs | Libraries | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_library_key in gm_keys.lsrk to concatenate all 64 bytes. |
| compute.rs | validate::BindingSizes | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_order_pair on group and binding and store the entire size. |

Render.rs and compute.rs now obtain the staged or live slot from
gm_object_resolve in gm_objects.lsrk. The projected view and pipeline
data remain host borrows.

Render.rs and compute.rs use the staged map first and the live map on
a miss. Both resource accessors use gm_directory_find from
gm_directory.lsrk. Replace the retained value with its token at the
encoder boundary. Bind-group payloads still need a separate owner.

## transfers

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| transfer.rs | MetalDevice.layers | gm_layers.lsrk | Find the ordered slot with gm_layers_find. Only the directory owner calls gm_layers_edit. |
| transfer.rs | surface::MetalSurface | gm_surface.lsrk | Borrow GmSurfaceState. Check gm_surface_visible and gm_surface_fits before using its retained drawable. |
| transfer.rs | resources::Map | gm_directory.lsrk | Use gm_directory_find for one live key or gm_directory_next to walk occupied slots. |
| transfer.rs | resources::Object | gm_objects.lsrk | Resolve staged before live with gm_object_resolve. Verify kind and index with gm_object_read. |
| transfer.rs | surface::NextDrawable | gm_surface.lsrk | Pass the source tag to gm_surface_drawable. Use gm_surface_missing before reserving a snapshot. |
| transfer.rs | resources::TextureData | gm_owners.lsrk | gm_texture_open and gm_texture_end replace level and view-end arithmetic. |
| transfer.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| transfer.rs | MetalCounters | gm_counts.lsrk | gm_counts_add and gm_counts_since update GmCounters and compute frame deltas. |
| transfer.rs | ffi::FailedEncoding | gm_owners.lsrk | gm_scope_event continues the same GmEncoding through retry and quarantine. |
| transfer.rs | transfer::Transfers | arena_ops.lsrk | GmTransferBatch with gm_batch_append, gm_batch_get and gm_batch_exchange |
| transfer.rs | transfer::PresentSnapshotReadback | arena_ops.lsrk | GmSnapshotRead with gm_snapshot_read_append, gm_snapshot_read_get and gm_snapshot_read_exchange |
| transfer.rs | surface::SnapshotSink | arena_ops.lsrk | GmSnapshotSink with gm_sink_append, gm_sink_get and gm_sink_exchange |
| transfer.rs | resources::StagedResources | arena_ops.lsrk | GmStaged with gm_staged_append, gm_staged_get and gm_staged_exchange |
| transfer.rs | indirect::IndirectClamp | arena_ops.lsrk | GmClamp with gm_clamp_append, gm_clamp_get and gm_clamp_exchange |
| transfer.rs | InFlight | arena_ops.lsrk | GmFlight with gm_flight_append, gm_flight_get and gm_flight_exchange |
| transfer.rs | transfer::PendingReadback | arena_ops.lsrk | GmPendingRead with gm_read_append, gm_read_get and gm_read_exchange |
| transfer.rs | FrameScan | arena_ops.lsrk | GmScan with gm_scan_append, gm_scan_get and gm_scan_exchange |
| transfer.rs | MetalFrameRecord | arena_ops.lsrk | GmFrameRecord with gm_frame_record_append, gm_frame_record_get and gm_frame_record_exchange |
| transfer.rs | resources::ViewData | arena_ops.lsrk | GmView with gm_view_append, gm_view_get and gm_view_exchange |
| transfer.rs | indirect::PassIndirect | arena_ops.lsrk | GmIndirect with gm_indirect_append, gm_indirect_get and gm_indirect_exchange |
| transfer.rs | transfer::Blit | arena_ops.lsrk | GmBlit with gm_blit_append, gm_blit_get and gm_blit_exchange |
| transfer.rs | ffi::TextureCopy | gm_copy.lsrk | Pass the GmTextureCopy row and its borrowed device GdRect slice to gm_texture_request. It orders both upload and readback arguments. |
| transfer.rs | render::PassContext | arena_ops.lsrk | GmPassContext with gm_pass_context_append, gm_pass_context_get and gm_pass_context_exchange |
| transfer.rs | transfer::Bucket | arena_ops.lsrk | GmBeltBucket with gm_bucket_append, gm_bucket_get and gm_bucket_exchange |
| transfer.rs | transfer::Chunk | arena_ops.lsrk | GmUploadChunk with gm_chunk_append, gm_chunk_get and gm_chunk_exchange |
| transfer.rs | transfer::Belt | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use the complete request size as number and the bucket row as value. |
| transfer.rs | MetalDevice.discarded | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_order_pair on texture and mip. Presence is the set membership bit. |
| transfer.rs | transfer::TextureWrites | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use texture index as number and command ordinal as value. |
| transfer.rs | ffi::PresentedHandler | gm_callbacks.lsrk | gm_signal_open and gm_signal_finish route first-picture and recorded presentation tickets through tags 0 and 1. |
| transfer.rs | ffi::CompletedHandler | gm_callbacks.lsrk | gm_signal_open and gm_signal_finish handle first-picture completion or report delivery with tags 2 and 3. |

Use gm_object_resolve in gm_objects.lsrk for transfer.rs texture, buffer
and snapshot reads, including staged uploads.

Transfer.rs calls gm_surface_missing before snapshot allocation and
gm_surface_drawable on acquisition. Both are in gm_surface.lsrk.
Snapshot retain and blit effects remain.

Transfer.rs uses the same directory lookup for upload and render input.
Expose raw bucket, chunk, scratch and readback loans to gm_account_reply
in gm_accounting.lsrk. Do not aggregate the byte counts in Rust.
Transfer.rs resolves each present target with gm_layers_find from
gm_layers.lsrk. It still borrows a surface for drawable acquisition.

## queue

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| lib.rs | MetalDevice.layers | gm_layers.lsrk | Find the ordered slot with gm_layers_find. Only the directory owner calls gm_layers_edit. |
| lib.rs | surface::MetalSurface | gm_surface.lsrk | Borrow GmSurfaceState. Check gm_surface_visible and gm_surface_fits before using its retained drawable. |
| lib.rs | resources::Map | gm_directory.lsrk | Use gm_directory_find for one live key or gm_directory_next to walk occupied slots. |
| lib.rs | resources::Object | gm_objects.lsrk | Resolve staged before live with gm_object_resolve. Verify kind and index with gm_object_read. |
| lib.rs | ffi::Layer | gm_owners.lsrk | gm_layer_open, gm_layer_raw and gm_layer_drop replace layer lifetime and thread routing. |
| lib.rs | resources::TextureData | gm_owners.lsrk | gm_texture_open and gm_texture_end replace level and view-end arithmetic. |
| lib.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| lib.rs | MetalCounters | gm_counts.lsrk | gm_counts_add and gm_counts_since update GmCounters and compute frame deltas. |
| lib.rs | ffi::FailedEncoding | gm_owners.lsrk | gm_scope_event continues the same GmEncoding through retry and quarantine. |
| lib.rs | transfer::Transfers | arena_ops.lsrk | GmTransferBatch with gm_batch_append, gm_batch_get and gm_batch_exchange |
| lib.rs | transfer::PresentSnapshotReadback | arena_ops.lsrk | GmSnapshotRead with gm_snapshot_read_append, gm_snapshot_read_get and gm_snapshot_read_exchange |
| lib.rs | resources::StagedResources | arena_ops.lsrk | GmStaged with gm_staged_append, gm_staged_get and gm_staged_exchange |
| lib.rs | indirect::IndirectClamp | arena_ops.lsrk | GmClamp with gm_clamp_append, gm_clamp_get and gm_clamp_exchange |
| lib.rs | InFlight | arena_ops.lsrk | GmFlight with gm_flight_append, gm_flight_get and gm_flight_exchange |
| lib.rs | transfer::PendingReadback | arena_ops.lsrk | GmPendingRead with gm_read_append, gm_read_get and gm_read_exchange |
| lib.rs | FrameScan | arena_ops.lsrk | GmScan with gm_scan_append, gm_scan_get and gm_scan_exchange |
| lib.rs | MetalFrameRecord | arena_ops.lsrk | GmFrameRecord with gm_frame_record_append, gm_frame_record_get and gm_frame_record_exchange |
| lib.rs | archive::Archive | arena_ops.lsrk | GmArchiveState with gm_archive_state_append, gm_archive_state_get and gm_archive_state_exchange |
| lib.rs | archive::Entry | arena_ops.lsrk | GmArchiveEntry with gm_entry_append, gm_entry_get and gm_entry_exchange |
| lib.rs | MetalDevice.detached_layers | arena_ops.lsrk | GmDetachedLayer with gm_detached_append, gm_detached_get and gm_detached_exchange |
| lib.rs | CheckedFrame | arena_ops.lsrk | GmCheckedFrame with gm_checked_append, gm_checked_get and gm_checked_exchange |
| lib.rs | validate::Checks | arena_ops.lsrk | GmChecks with gm_checks_append, gm_checks_get and gm_checks_exchange |
| lib.rs | host::DeviceThread | arena_ops.lsrk | GmDeviceThread with gm_device_thread_append, gm_device_thread_get and gm_device_thread_exchange |
| lib.rs | MetalDevice.retired | arena_ops.lsrk | GmRetired with gm_retired_append, gm_retired_get and gm_retired_exchange |
| lib.rs | Libraries | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_library_key in gm_keys.lsrk to concatenate all 64 bytes. |
| lib.rs | validate::BindingSizes | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_order_pair on group and binding and store the entire size. |
| lib.rs | transfer::Belt | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use the complete request size as number and the bucket row as value. |
| lib.rs | MetalDevice.discarded | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_order_pair on texture and mip. Presence is the set membership bit. |
| lib.rs | archive::Collection | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Build the full seal and descriptor span with gm_collection_key in gm_keys.lsrk. |
| lib.rs | ffi::CommandBufferFailure classifier | gm_callbacks.lsrk | gm_completion_failure classifies the SDK domain and full error code after the native read. |
| lib.rs | Checks.variants | gm_visitors.lsrk | gm_variant_find replaces the exact layout or first matching shader range lookup. The variant loan belongs to manifest. |

In lib.rs use validate::selected_variant for the registration reflection
and the Checks callback. Its K imports are listed under validation.
The returned reference borrows the current catalogue. Keep staged
registrations private until verification and native loading succeed.

Use gm_object_write in gm_objects.lsrk before publishing a live payload
in lib.rs. Release the old retain after taking the old row.

Lib.rs keeps the native retains at the slot gm_layers_find selects. Do
not move a borrowed frame over an edit to GmSurfaceState in
gm_surface.lsrk.

Lib.rs uses gm_directory_edit and gm_directory_next from gm_directory.lsrk
for staged publication and removal. gm_directory_clear releases the
directory on loss. The Rust queue still retires the returned native object
at the submission serial.

In lib.rs replace the layers BTreeMap with GmLayerIndex and a loan of
sorted keys from gm_layers.lsrk. gm_layers_edit removes a key on detach.
gm_layers_empty guards the device scan. Use gm_layers_clear after taking
the live prefix for device loss. The remaining retirement queue owns
the retained layers after detach.

## surfaces

The combined check passes, but the surface_slots and surface_actions
mutation samples in surfaces/oracle/sweeps.json are historical. Both
report `different inputs or compiler, run a new sweep`. The provider
resources/gm_resources.lsrk changed after c62e1d8d8c. The other inputs
match that revision. Keep the saved digests until the next authorized
sweep of those modules or the fleet freeze. The 44 targeted refusals
and current three-build replay are independent of those samples.

The [shared presentation history](EXPORTS.md#presentation-history)
now covers both requests. The lead installs the reader and callback
writer together after both group overlays. Keep the same registration,
capacity and mutex. Remove the old deque projection only in this shared
step. Keep error strings, including empty ones, until eviction.

Keep the full u64 read ID. Presence is separate from its bits, including
zero and u64::MAX. Queue owns GmDetachedLayer retirement after last_present.
Validation owns staged descriptor columns and resources owns live keys.
Lend both to gm_object_resolve with staged precedence. Keep the two
candidate loans until their owners can lend the complete columns.
Transfer must consume the GmSnapshotRead ID and move the target and
pixels under the sink lock in the same change as the reader. Preserve
the public atomics and replaceable frame.

The joined adapter now uses GmPacingCell and gm_pacing_exchange from
pacing/gm_pacing_store.lsrk for both ExecutorSlot and NextDrawable::Paced.
The surface borrows the held drawable under the executor mutex. On a
resize, return the update to the link only after that mutex is free.
See [the transfer contract](EXPORTS.md#pending-display-updates). Native owns
signal tags 0 and 2, plus the tag 1 SDK registration. The recording
callback owns publication to its ticket and the single history shared
with pacing. A queue snapshot must preserve the newest 600 entries
in arrival order, including owned error bytes.

Keep the GmSurfacesWindow installer bit separate from hosted. For an
asynchronous resize the host must own a cancellable weak ticket, layer
retain and error bytes through dispatch. A dead target cancels publication.
GmWindowSize carries the completion only. Keep the three identity words
and installed view behind the host retain, pending the device identity
loan. Recovery must read the same GmDeviceThread.host projection before
the duplicate flag can be removed. No frozen layout changes.

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| surface.rs, window.rs | MetalDevice.layers | gm_layers.lsrk | Find the ordered slot with gm_layers_find. Only the directory owner calls gm_layers_edit. |
| surface.rs, window.rs | surface::MetalSurface | gm_surface.lsrk | Borrow GmSurfaceState. Check gm_surface_visible and gm_surface_fits before using its retained drawable. |
| surface.rs | resources::Map | gm_directory.lsrk | Use gm_directory_find for one live key or gm_directory_next to walk occupied slots. |
| surface.rs | resources::Object | gm_objects.lsrk | Resolve staged before live with gm_object_resolve. Verify kind and index with gm_object_read. |
| surface.rs | surface::NextDrawable | gm_surface.lsrk | Pass the source tag to gm_surface_drawable. Use gm_surface_missing before reserving a snapshot. |
| surface.rs | surface::held | gm_surface.lsrk | Project the held update to 0, 1 or 2 under the lock for gm_surface_drawable. |
| surface.rs, window.rs, host.rs | ffi::Layer | gm_owners.lsrk | gm_layer_open, gm_layer_raw and gm_layer_drop replace layer lifetime and thread routing. |
| surface.rs | resources::TextureData | gm_owners.lsrk | gm_texture_open and gm_texture_end replace level and view-end arithmetic. |
| surface.rs | ffi::Claim | gm_owners.lsrk | gm_layer_claim reserves or releases a matching token under the shared layer monitor. |
| surface.rs | transfer::Transfers | arena_ops.lsrk | GmTransferBatch with gm_batch_append, gm_batch_get and gm_batch_exchange |
| surface.rs | pacing::Pending | arena_ops.lsrk | GmPending with gm_pending_append, gm_pending_get and gm_pending_exchange |
| surface.rs | pacing::Shared | arena_ops.lsrk | GmPacingShared with gm_pacing_shared_append, gm_pacing_shared_get and gm_pacing_shared_exchange |
| surface.rs | pacing::Slot | arena_ops.lsrk | GmPacingSlot with gm_pacing_slot_append, gm_pacing_slot_get and gm_pacing_slot_exchange |
| surface.rs | transfer::PresentSnapshotReadback | arena_ops.lsrk | GmSnapshotRead with gm_snapshot_read_append, gm_snapshot_read_get and gm_snapshot_read_exchange |
| surface.rs | surface::SnapshotSink | arena_ops.lsrk | GmSnapshotSink with gm_sink_append, gm_sink_get and gm_sink_exchange |
| surface.rs | pacing::Paced | arena_ops.lsrk | GmPaced with gm_paced_append, gm_paced_get and gm_paced_exchange |
| surface.rs | surface::ExecutorSlot | arena_ops.lsrk | GmExecutorSlot with gm_executor_slot_append, gm_executor_slot_get and gm_executor_slot_exchange |
| host.rs, surface.rs | host::HostLayer | arena_ops.lsrk | GmLayer with gm_host_layer_append, gm_host_layer_get and gm_host_layer_exchange |
| surface.rs | MetalDevice.detached_layers | arena_ops.lsrk | GmDetachedLayer with gm_detached_append, gm_detached_get and gm_detached_exchange |
| surface.rs | frame_executor::MetalFrameBinding | arena_ops.lsrk | GmBinding with gm_binding_append, gm_binding_get and gm_binding_exchange |
| surface.rs | surface::Presentations | gm_history.lsrk | Use gm_history_target and gm_history_push under the recording lock. The latter calls gm_surfaces_log once. |
| host.rs | host::DeviceThread | arena_ops.lsrk | GmDeviceThread with gm_device_thread_append, gm_device_thread_get and gm_device_thread_exchange |
| window.rs, surface.rs | window::WindowSize | arena_ops.lsrk | GmWindowSize with gm_window_size_append, gm_window_size_get and gm_window_size_exchange |
| window.rs | window::Session | arena_ops.lsrk | GmSession with gm_session_append, gm_session_get and gm_session_exchange |
| surface.rs | ffi::PresentedHandler | gm_callbacks.lsrk | gm_signal_open and gm_signal_finish route first-picture and recorded presentation tickets through tags 0 and 1. |
| surface.rs | ffi::CompletedHandler | gm_callbacks.lsrk | gm_signal_open and gm_signal_finish handle first-picture completion or report delivery with tags 2 and 3. |
| window.rs, host.rs, surface.rs | ffi::on_main | gm_callbacks.lsrk | gm_on_main selects immediate execution or posting an owned operation on the main queue. |
| surface.rs | surface::configure rollback | gm_callbacks.lsrk | gm_restore_layer requests rollback on failure and keeps a second failure distinct from the first. |

Surface.rs uses the resolved texture from gm_object_resolve in
gm_objects.lsrk before the extent and format test.

In surface.rs import GmSurfaceState and the gm_surface_* operations from
gm_surface.lsrk. Replace the private config fields with the typed state
and a device-owned Format. Open it on attach. Call resize only after
successful size writes. The source match, held-slot predicates, visible
check, fits decision and retry counter are shared. Window.rs can read
the same state. Host locks and retained objects still surround the K
decisions.

Surface.rs resolves texture keys with gm_directory_find in
gm_directory.lsrk. Surface.rs and window.rs use gm_layers_find from
gm_layers.lsrk for shared and mutable lookups. gm_layers_capacity and
gm_layers_edit replace insertion and replacement during attachment.
The adapter shared/adapter/layers.rs holds the parallel native retain
loan. Window size, display ownership and drawable lifetimes remain.

## native

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| ffi/encode.rs | resources::Map | gm_directory.lsrk | Use gm_directory_find for one live key or gm_directory_next to walk occupied slots. |
| ffi.rs | ffi::Layer | gm_owners.lsrk | gm_layer_open, gm_layer_raw and gm_layer_drop replace layer lifetime and thread routing. |
| ffi.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| ffi.rs | ffi::FailedEncoding | gm_owners.lsrk | gm_scope_event continues the same GmEncoding through retry and quarantine. |
| ffi.rs | ffi::Claim | gm_owners.lsrk | gm_layer_claim reserves or releases a matching token under the shared layer monitor. |
| ffi/encode.rs | indirect::PassIndirect | arena_ops.lsrk | GmIndirect with gm_indirect_append, gm_indirect_get and gm_indirect_exchange |
| ffi.rs | transfer::Blit | arena_ops.lsrk | GmBlit with gm_blit_append, gm_blit_get and gm_blit_exchange |
| ffi.rs | resources::PreparedPipeline | arena_ops.lsrk | GmPrepared with gm_prepared_append, gm_prepared_get and gm_prepared_exchange |
| ffi/encode.rs | ffi::TextureCopy | gm_copy.lsrk | Pass the GmTextureCopy row and its borrowed device GdRect slice to gm_texture_request. It orders both upload and readback arguments. |
| ffi.rs | resources::PipelineBatch | arena_ops.lsrk | GmPipelineWork with gm_pipeline_work_append, gm_pipeline_work_get and gm_pipeline_work_exchange |
| ffi/compute.rs | PassContext.sample | arena_ops.lsrk | GmSample with gm_sample_append, gm_sample_get and gm_sample_exchange |
| ffi/present.rs | window::Session | arena_ops.lsrk | GmSession with gm_session_append, gm_session_get and gm_session_exchange |
| ffi.rs | ffi::CommandBufferFailure classifier | gm_callbacks.lsrk | gm_completion_failure classifies the SDK domain and full error code after the native read. |
| ffi/present.rs | ffi::PresentedHandler | gm_callbacks.lsrk | gm_signal_open and gm_signal_finish route first-picture and recorded presentation tickets through tags 0 and 1. |
| ffi/present.rs | ffi::CompletedHandler | gm_callbacks.lsrk | gm_signal_open and gm_signal_finish handle first-picture completion or report delivery with tags 2 and 3. |
| ffi/present.rs | ffi::on_main | gm_callbacks.lsrk | gm_on_main selects immediate execution or posting an owned operation on the main queue. |
| ffi.rs | ffi::PipelineResult delivery | gm_callbacks.lsrk | Native uses gm_signal_open with tag 4. gm_signal_finish hands off the state or error once. Keep the receiver in the resource batch. |

Claim and release now go through gm_layer_claim in gm_owners. Read
the live SDK association under the layer monitor every time. A clone
of a Layer does not hold a current claim. Release the expected token
before requesting its replacement in the same local GmLayer. Publish
the new association once after both operations succeed. Surface and
pacing owners can continue handing off the opaque retained Claim.

The native overlay now imports gm_callbacks for both presented and
completed SDK blocks, main-thread dispatch and command-buffer error
classification. Keep signal storage local to its registered block.
Release its guard before delivering to pacing, surfaces or transfers.
The classifier requests a code read only after a Metal domain match.
Window owners supply the real main-thread marker and execute the
selected queue operation. The pipeline block now consumes its own
tag 4 ticket. The channel send releases an undeliverable retain. The
resource batch still drains the receivers and picks the first refusal.

Use a zero-based rectangle index in GmTextureCopy. The native overlay
borrows one GdRect from command.lsrk per encode. Slots 1 and 2 are the
live buffer and texture for just that call. Transfer staging, retention
through completion and the device validation transaction stay outside
this loan. See [the selector arguments](EXPORTS.md#texture-copy-requests).

Ffi/encode.rs indirect draw lookup already reaches gm_directory_find
in gm_directory.lsrk through Resources::buffer. The SDK receives the
retained buffer in the returned slot. The encoder lifetime remains native.

## archive

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| archive.rs | archive::Archive | arena_ops.lsrk | GmArchiveState with gm_archive_state_append, gm_archive_state_get and gm_archive_state_exchange |
| archive.rs | archive::Entry | arena_ops.lsrk | GmArchiveEntry with gm_entry_append, gm_entry_get and gm_entry_exchange |
| archive.rs | resources::PreparedPipeline | arena_ops.lsrk | GmPrepared with gm_prepared_append, gm_prepared_get and gm_prepared_exchange |
| archive.rs | archive::PipelineKey | arena_ops.lsrk | GmPipelineKey with gm_pipeline_key_append, gm_pipeline_key_get and gm_pipeline_key_exchange and GmTargetKey with gm_target_key_append, gm_target_key_get and gm_target_key_exchange |
| archive.rs | archive::Origin | arena_ops.lsrk | GmArchiveOrigin with gm_origin_append, gm_origin_get and gm_origin_exchange |
| archive.rs | Libraries | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Use gm_library_key in gm_keys.lsrk to concatenate all 64 bytes. |
| archive.rs | archive::Collection | gm_order.lsrk | gm_order_find and gm_order_edit replace the ordered map. Build the full seal and descriptor span with gm_collection_key in gm_keys.lsrk. |
| archive.rs | archive::Serialize | gm_callbacks.lsrk | gm_serialized distinguishes success, a consumed payload and a write failure after the directory probe. |
| archive.rs | archive::discard_after | gm_callbacks.lsrk | gm_discard_checked selects the hook and then removal only under the lock for the same file identity. |
| archive.rs | archive::open_cached | gm_callbacks.lsrk | gm_open_cached accepts the staged handle only on successful completion. |

The archive overlay now consumes gm_open_cached and gm_serialized.
Pass one loan token for the current open attempt. Only a returned 1
authorizes moving the retain. A trapped SDK call and a returned error
are separate statuses. Keep the error text, probe the stage once on
a serializer error, and inspect the error chain only on probe success.
A disposition of 1 allows the missing-payload check. The existing
gm_archive_io continuation still owns the lock and file identity test.
Do not send a second removal request through gm_discard_checked.

Archive.rs still owns its ordered seal and pipeline descriptor collection.
It must distinguish the complete digest and target payload from the
resource directory's two-word key.

## pacing

At 2eb275736a, gm_link_slot is the only production caller of
gm_link_begin. It handles u64 MAX before calling the shared helper.
Use gm_link_slot_profile at the Rust boundary. It supplies both the
unchecked rollover and the writes visible before a checked overflow.
No other group calls gm_link_begin directly. Keep its present checked
increment and use the profile for new consumers. The display cell,
deferred release and executor handoff remain in the combined overlay.

The [shared presentation history](EXPORTS.md#presentation-history)
now covers both requests. The lead installs the reader and callback
writer together after both group overlays. Keep the same registration,
capacity and mutex. Remove the old deque projection only in this shared
step. Keep error strings, including empty ones, until eviction.

Use the five modules in [join.txt](pacing/join.txt). In place of the
old detach helpers use gm_link_slot, gm_link_take, gm_link_retire,
gm_pacing_state and gm_pacing_start from gm_pacing_owner. Keep the
join result and failed detach until the claim is resolved.

* Accepted the one-cell representation. Occupancy belongs to
  GmPacingSlot.pending. Token 1 denotes the native retain and index 0
  denotes the sole update. A tick with no drawable still occupies the
  slot. Surfaces and executor must use gm_pacing_exchange in
  gm_pacing_store under the same lock. Keep the generation, retain,
  timestamp bits and fault intact on a rejected exchange.
* Keep the stable GmPaced and reason in the run owner through join.
  GmPacingShared.slot, GmBinding, GmPacedSource and GmExecutorSlot
  must address that run. The host upgrades the weak link, lends the
  locked slot for one decision and drops displaced retains after unlock.
  The shared adapter at b055591f52 moves the update through the same
  K exchange at both ends. The existing Arc keeps that surface slot
  alive until the last binding drops. A new callback can arrive while
  the old frame still holds a different update. Keep those cells distinct.
* Keep GmLinkControl.jobs, the run loop and GmLinkThread.thread in
  the same host run. Use gm_link_post and gm_link_step for the ticket
  and operation. The host wakes that loop, delivers the matching reply,
  closes the channel and consumes the join handle once. Do not recycle
  this run's tickets into a new receiver. The weak native reference
  and thread-affine release still need the retained-object provider.
* Native now applies gm_layer_claim under the SDK monitor. Pass the
  orphan token returned by gm_link_detached to the same release path
  on success. Preserve it on failure. No second association table.
  The presentation history is shared with surfaces as described above.

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| pacing.rs | MetalDevice.layers | gm_layers.lsrk | Find the ordered slot with gm_layers_find. Only the directory owner calls gm_layers_edit. |
| pacing.rs | surface::MetalSurface | gm_surface.lsrk | Borrow GmSurfaceState. Check gm_surface_visible and gm_surface_fits before using its retained drawable. |
| pacing.rs | surface::NextDrawable | gm_surface.lsrk | Pass the source tag to gm_surface_drawable. Use gm_surface_missing before reserving a snapshot. |
| pacing.rs | ffi::Layer | gm_owners.lsrk | gm_layer_open, gm_layer_raw and gm_layer_drop replace layer lifetime and thread routing. |
| pacing.rs, ffi/link.rs | ffi::Claim | gm_owners.lsrk | gm_layer_claim reserves or releases a matching token under the shared layer monitor. |
| pacing.rs, ffi/link.rs | pacing::Pending | arena_ops.lsrk | GmPending with gm_pending_append, gm_pending_get and gm_pending_exchange |
| pacing.rs, ffi/link.rs | pacing::Shared | arena_ops.lsrk | GmPacingShared with gm_pacing_shared_append, gm_pacing_shared_get and gm_pacing_shared_exchange |
| pacing.rs, ffi/link.rs | pacing::Slot | arena_ops.lsrk | GmPacingSlot with gm_pacing_slot_append, gm_pacing_slot_get and gm_pacing_slot_exchange |
| pacing.rs | pacing::Paced | arena_ops.lsrk | GmPaced with gm_paced_append, gm_paced_get and gm_paced_exchange |
| pacing.rs | surface::ExecutorSlot | arena_ops.lsrk | GmExecutorSlot with gm_executor_slot_append, gm_executor_slot_get and gm_executor_slot_exchange |
| ffi/link.rs, pacing.rs | ffi::LinkControl | arena_ops.lsrk | GmLinkControl with gm_control_append, gm_control_get and gm_control_exchange |
| pacing.rs | frame_executor::PacedSource | arena_ops.lsrk | GmPacedSource with gm_paced_source_append, gm_paced_source_get and gm_paced_source_exchange |
| pacing.rs | surface::Presentations | gm_history.lsrk | Allocate gm_pacing_capacity slots and read oldest first with gm_history_snapshot under the original mutex. |
| ffi/link.rs, pacing.rs | ffi::Job | arena_ops.lsrk | GmLinkJob with gm_job_append, gm_job_get and gm_job_exchange |
| ffi/link.rs, pacing.rs | ffi::LinkConfig | arena_ops.lsrk | GmLinkConfig with gm_link_config_append, gm_link_config_get and gm_link_config_exchange |
| ffi/link.rs, pacing.rs | ffi::LinkThread | arena_ops.lsrk | GmLinkThread with gm_link_thread_append, gm_link_thread_get and gm_link_thread_exchange |
| pacing.rs | ffi::PresentedHandler | gm_callbacks.lsrk | gm_signal_open and gm_signal_finish route first-picture and recorded presentation tickets through tags 0 and 1. |
| ffi/link.rs, pacing.rs | ffi::LinkDelegate | gm_visitors.lsrk | gm_link_begin and gm_link_deliver capture generation and process the update under the slot lock. Release displaced drawables after unlocking. |
| pacing.rs, ffi/link.rs | pacing::Shared.detached release | gm_visitors.lsrk | gm_link_detached returns the orphan token once on success. Release it before notifying waiters. |

For pacing.rs use gm_surface_visible and gm_surface_timeout in
gm_surface.lsrk. The held update has priority over both the display and
the layer.

Pacing.rs now uses gm_layers_find in gm_layers.lsrk before borrowing a
pending update slot. The mutex and delivery protocol still belong to Rust. The
display delegate cannot retain a borrowed K slice across a callback.

## executor

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|
| frame_executor.rs | MetalDevice.layers | gm_layers.lsrk | Find the ordered slot with gm_layers_find. Only the directory owner calls gm_layers_edit. |
| frame_executor.rs | surface::MetalSurface | gm_surface.lsrk | Borrow GmSurfaceState. Check gm_surface_visible and gm_surface_fits before using its retained drawable. |
| frame_executor.rs | pacing::Pending | arena_ops.lsrk | GmPending with gm_pending_append, gm_pending_get and gm_pending_exchange |
| frame_executor.rs | pacing::Shared | arena_ops.lsrk | GmPacingShared with gm_pacing_shared_append, gm_pacing_shared_get and gm_pacing_shared_exchange |
| frame_executor.rs | pacing::Slot | arena_ops.lsrk | GmPacingSlot with gm_pacing_slot_append, gm_pacing_slot_get and gm_pacing_slot_exchange |
| frame_executor.rs | surface::SnapshotSink | arena_ops.lsrk | GmSnapshotSink with gm_sink_append, gm_sink_get and gm_sink_exchange |
| frame_executor.rs | pacing::Paced | arena_ops.lsrk | GmPaced with gm_paced_append, gm_paced_get and gm_paced_exchange |
| frame_executor.rs | surface::ExecutorSlot | arena_ops.lsrk | GmExecutorSlot with gm_executor_slot_append, gm_executor_slot_get and gm_executor_slot_exchange |
| frame_executor.rs | ffi::LinkControl | arena_ops.lsrk | GmLinkControl with gm_control_append, gm_control_get and gm_control_exchange |
| frame_executor.rs | host::HostLayer | arena_ops.lsrk | GmLayer with gm_host_layer_append, gm_host_layer_get and gm_host_layer_exchange |
| frame_executor.rs | frame_executor::MetalFrameBinding | arena_ops.lsrk | GmBinding with gm_binding_append, gm_binding_get and gm_binding_exchange |
| frame_executor.rs | frame_executor::PacedSource | arena_ops.lsrk | GmPacedSource with gm_paced_source_append, gm_paced_source_get and gm_paced_source_exchange |
| frame_executor.rs | frame_executor::MetalFrameExecutor | arena_ops.lsrk | GmExecutor with gm_executor_append, gm_executor_get and gm_executor_exchange |
| frame_executor.rs | ffi::CommandBufferFailure classifier | gm_callbacks.lsrk | gm_completion_failure classifies the SDK domain and full error code after the native read. |

For frame_executor.rs use the existing ExecutorSlot alias for both
PacedSource and MetalFrameBinding. The lead installs hold_update in
the joined workspace. Both storage paths use gm_pacing_exchange from
pacing/gm_pacing_store.lsrk. gm_surface_fits in gm_surface.lsrk selects
the measured extent or the stored configuration. Never keep a lock
across a wait. Rust still owns the binding's atomic guard and wake handle.

Frame_executor.rs resolves the binding's slot via gm_layers_find from
gm_layers.lsrk. The stable key survives index movement. Reborrow on edit. The
executor must release its pending drawable before destroying the source.
