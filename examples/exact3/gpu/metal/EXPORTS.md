# Metal shared K interfaces

Import from a sibling copy of the named source, just as oracle/join.py
does. Layouts are frozen. A changed layout gets a new name. Only the
K functions below mutate the supplied storage. Returns and buffer loans
are synchronous. No retained Objective-C pointer is part of a K record.

## Presentation history

[gm_history.lsrk](shared/gm_history.lsrk) imports GmPresentationLog
from rows.lsrk, GmPresented from shared.lsrk and gm_surfaces_log from
the surface group. The overlay installs the allocator, writer and
snapshot reader together. Keep the existing mutex for each operation.

1. Allocate the row and error slots once using gm_pacing_capacity.
   Start the header at zero. Keep the lock and entries tokens opaque.
2. Ask gm_history_target for a physical slot. Values 0 through 599
   name rows. A result of 600 rejects an invalid header.
3. Lend that row and a new error buffer of exactly the input length to
   gm_history_push. Use a nonzero input error for failure, including
   an empty message. A successful push stores slot plus one for a
   failure, zero for a success, and advances the same header through
   gm_surfaces_log. Publish the new byte slot only on success. A stale
   slot or length mismatch leaves the row, header and bytes intact.
4. Lend at least count u32s to gm_history_snapshot. Clone the rows
   and error bytes in the returned order before unlocking. Reading is
   non-destructive. A full log retires its oldest entry on the next push.

All operations use the current host lock. The order buffer and error
slices have call scope. The byte column has one owned allocation per
nonempty error and retains embedded zeros. Timestamps keep all 64 bits.

## Resource directory

[gm_directory.lsrk](shared/gm_directory.lsrk) imports gm_resources_word
from [gm_resources.lsrk](resources/gm_resources.lsrk). GmDirectory holds
live and filled counts as u32. Start from zero with no slots. Lend equal
length arrays of u64 keys and u32 marks. A resource key is its kind in
the upper word and index in the lower word. Each occupied slot names
one retained host handle in a parallel array.

| Operation | Contract |
|---|---|
| gm_directory_capacity | Before insertion, return zero to keep the table or a fresh loan length. Reinsert live slots into zeroed columns and a new empty header. |
| gm_directory_edit | Insert or replace when erase is false. Remove when true. Return the slot to exchange with the host. The column length means missing or full. |
| gm_directory_find | Return the matching live slot, or the column length on a miss. |
| gm_directory_next | Return the first occupied slot at or beyond start, or the length at exhaustion. |
| gm_directory_empty | Test logical emptiness even with erased slots. |
| gm_directory_clear | Reset both counts. Discard both column loans together before reuse. |

The u32 column length is an ABI limit. A slot is stable until removal,
clear or rebuild. Erased slots are never reported during iteration.
The host can release or move a retain only at a slot K returned.

## Memory observations

[gm_accounting.lsrk](shared/gm_accounting.lsrk) imports the directory and
[the report accumulator](reports/memory.lsrk). GmMemoryWalk holds source
and slot as u32, then flight and item as u64. gm_account_open initializes
a walk over the immutable mark loan. gm_account_reply takes one raw
observation and an eight-word result loan initially filled with zeros.
The operation and cursor fields select the next request. Only terminal
code 8 publishes. Code 9 rejects an invalid source.

The live object uses the indicated slot. Bucket, flight and snapshot
probes report presence separately from a zero byte count. Inner sources
12 through 15 observe one belt chunk, flight chunk, indirect scratch
buffer or readback respectively. For a retired texture or buffer supply
the second SDK observation when K requests 11 or 10. A view owns no bytes.

## Surface directory

[gm_layers.lsrk](shared/gm_layers.lsrk) defines GmLayerIndex with a u32
count. Start empty. Lend a u32 column with ascending, unique SurfaceId
words in its live prefix. A lookup borrows its result until the next edit.

| Operation | Contract |
|---|---|
| gm_layers_capacity | Before inserting, return the next capacity, or zero if no growth is needed. Preserve the prefix when growing the loan. |
| gm_layers_find | Binary search. The column length denotes a miss. |
| gm_layers_edit | Insert or replace with erase false, remove with erase true. The result is the corresponding retain position. A length result means no space or a missing removal. A replacement preserves the count. |
| gm_layers_empty | Test whether there are any live keys. |
| gm_layers_clear | Reset the index after taking the prefix for device loss. Drop the retain at each position before retiring its key. |

The memory visitor reads the live prefix in this order. There is no
ordering dependency on the resource hash table.

## Pending display updates

[GmPacingCell and gm_pacing_exchange](pacing/gm_pacing_store.lsrk)
use GmPending and GmUpdate from [shared.lsrk](shared.lsrk). The link,
the executor's surface slot and the direct paced source each own a cell.
Use [PendingLoan](pacing/oracle/adapter/cell.rs) to keep the generated
row beside its one optional native retain. A Rust Pending carries a
single transfer between cells. Keeping distinct cells lets the link
receive a newer update while a previous frame still owns its drawable.

| Operation | Effect under the owner's lock or exclusive borrow |
|---|---|
| 0 | Take the old update and empty the cell. |
| 1 | Move an update into the cell with its existing serial. Return the displaced update. |
| 2 | Publish the callback update with the serial assigned by gm_link_deliver. |

Return 0 means the old cell was empty, 1 means an update without a
drawable and 2 means an update with a retained drawable. Any other
operation returns 3 without changing either row. The singleton uses
run 1 for occupied and 0 for empty. It never stores a native address.
The callback generation stays in GmPacingSlot. The timestamp fields
keep their raw bits. Neither a zero serial nor a missing drawable can
stand in for absence.

The executor and its binding hold the same surface slot, created on
first use. A texture read borrows that slot. A drawable acquisition
clones the retain before unlocking. Submission and binding drop take
the cell once. A return after a resize passes the saved serial back to
gm_link_slot, which rejects a stale update. Drop displaced retains
after unlocking. The direct source carries its own cell and releases
an abandoned handoff before the next wait. The host still owns Arc,
OnceLock, the mutex, the binding's live flag and the SDK retain.

## Surface state and drawable ownership

[gm_surface.lsrk](shared/gm_surface.lsrk) imports the existing acquire
and visibility policies from [gm_surfaces.lsrk](surfaces/gm_surfaces.lsrk).
GmSurfaceState holds the device surface id, width, height, shown flag,
timeout flag and mismatch count. It owns the mutable configuration.
The host keeps Format and retained drawable objects. It lends presence
and identity under the executor lock and drops the lock before Metal I/O.

| Operation | Contract |
|---|---|
| gm_surface_open | Initialize an attachment and clear the retry count. |
| gm_surface_visible, gm_surface_show | Read effective visibility or change the host flag. |
| gm_surface_resize | Commit a successful native resize. A changed extent clears the retry count. |
| gm_surface_timeout | Record a completed SDK timeout enable. |
| gm_surface_observe | Check identity and dimensions, edit the bounded retry count, return the existing acquire action. |
| gm_surface_drawable | Project executor and source loans to an absent, acquire, supplied or held drawable request. |
| gm_surface_missing | Determine a known miss before snapshot allocation. |
| gm_surface_fits | Test pending or configured extent against the frame. |

The source tag is 0 for the layer, 1 for an optional display drawable or
2 for a paced update. Held state is 0 for no update, 1 for an update
without a drawable or 2 for an update with one. A bare display miss and
a paced update without a drawable have different fallback behavior.

## Resource payloads

[gm_objects.lsrk](shared/gm_objects.lsrk) borrows GmObject from the
[frozen definitions](shared.lsrk) and uses gm_directory_find. Live and
staged directories have independent loans. A missing result is u64 MAX.
For a hit the low word is the slot and the upper word selects live (0)
or staged (1).

* gm_object_resolve checks both loan lengths and returns the staged
  hit first. The live slot is probed only on a miss.
* gm_object_write appends at the arena length or replaces an existing
  row. It reports allocation failure. Use arena_new(0) for an empty table.
* gm_object_read checks the slot, kind and index before borrowing the
  native token and the data row. A failed read preserves its result loan.

The arena is internal to a K invocation. Only the resolution operation
has a host ABI. The Rust overlay still retains the actual SDK objects,
device descriptors and manifest payloads.

## Native loans and counters

[gm_owners.lsrk](shared/gm_owners.lsrk) uses GmLayer and GmEncoding from
[shared.lsrk](shared.lsrk) and the [encoding state machine](native/native_encoding.lsrk).
GmTextureData holds native token, descriptor index and mip count.

| Operations | Use |
|---|---|
| gm_layer_open, gm_layer_raw, gm_layer_drop | Create one local retain, authorize raw access on the right thread, then select direct release or a post to main. Zero represents no retain. |
| gm_layer_claim | Exchange a nonzero claim token only when unclaimed, or release a matching token. Serialize all clones on the same owner. The Objective-C association remains authoritative for foreign owners. |
| gm_texture_open, gm_texture_end | Set the stored level count and calculate the exclusive mip bound without wrapping. |
| gm_scope_open, gm_scope_event | Retain both encoding tokens through retry and recovery. A successful close clears both. Terminal quarantine preserves both. Kind identifies the encoding family. The existing close state is in failed. |

[gm_counts.lsrk](shared/gm_counts.lsrk) uses the unchanged GmCounters
layout. gm_counts_add accepts a zero-based field in declaration order
and a u64 increment. gm_counts_since subtracts an earlier snapshot from
a later one into a distinct result row. The host keeps the release
build's zero-sized counter type.

## Typed storage

The table below lists the public operations in
[arena_ops.lsrk](shared/arena_ops.lsrk). Each row is a different
specialization. The original definitions are in [shared.lsrk](shared.lsrk).
All new definitions are in [rows.lsrk](shared/rows.lsrk). Import the
record from its definition. No type is redeclared across modules.

Create an empty arena in the caller with arena_new(0). Append adds the
given value and reports success. Keep the previous length as its slot.
Get returns a copy at a valid slot. Exchange writes the replacement and
returns the old value so that its owner can release any native tokens.
Both indexed calls require a slot strictly below the current length.
The caller can use one-based optional references, reserving zero for
absence. A loan ends with its invocation. External records belong to
their provider and travel by index, as listed in NEEDS.md.

Run python3 shared/arenas.py to regenerate the concrete K functions
from [arenas.tsv](shared/arenas.tsv). The combined check compares the
checked-in source with the generator, grows every arena, exchanges the
second row, compares every field of both rows and the displaced value,
and verifies both contract failures in wasm32.

| Rust owner | Record and definition | Append | Get | Exchange |
|---|---|---|---|---|
| transfer::Transfers | GmTransferBatch in rows.lsrk | gm_batch_append | gm_batch_get | gm_batch_exchange |
| pacing::Pending | GmPending in shared.lsrk | gm_pending_append | gm_pending_get | gm_pending_exchange |
| pacing::Shared | GmPacingShared in rows.lsrk | gm_pacing_shared_append | gm_pacing_shared_get | gm_pacing_shared_exchange |
| pacing::Slot | GmPacingSlot in rows.lsrk | gm_pacing_slot_append | gm_pacing_slot_get | gm_pacing_slot_exchange |
| transfer::PresentSnapshotReadback | GmSnapshotRead in rows.lsrk | gm_snapshot_read_append | gm_snapshot_read_get | gm_snapshot_read_exchange |
| surface::SnapshotSink | GmSnapshotSink in shared.lsrk | gm_sink_append | gm_sink_get | gm_sink_exchange |
| resources::StagedResources | GmStaged in rows.lsrk | gm_staged_append | gm_staged_get | gm_staged_exchange |
| pacing::Paced | GmPaced in rows.lsrk | gm_paced_append | gm_paced_get | gm_paced_exchange |
| surface::ExecutorSlot | GmExecutorSlot in rows.lsrk | gm_executor_slot_append | gm_executor_slot_get | gm_executor_slot_exchange |
| indirect::IndirectClamp | GmClamp in rows.lsrk | gm_clamp_append | gm_clamp_get | gm_clamp_exchange |
| ffi::LinkControl | GmLinkControl in rows.lsrk | gm_control_append | gm_control_get | gm_control_exchange |
| InFlight | GmFlight in shared.lsrk | gm_flight_append | gm_flight_get | gm_flight_exchange |
| transfer::PendingReadback | GmPendingRead in rows.lsrk | gm_read_append | gm_read_get | gm_read_exchange |
| FrameScan | GmScan in shared.lsrk | gm_scan_append | gm_scan_get | gm_scan_exchange |
| MetalFrameRecord | GmFrameRecord in shared.lsrk | gm_frame_record_append | gm_frame_record_get | gm_frame_record_exchange |
| archive::Archive | GmArchiveState in rows.lsrk | gm_archive_state_append | gm_archive_state_get | gm_archive_state_exchange |
| archive::Entry | GmArchiveEntry in shared.lsrk | gm_entry_append | gm_entry_get | gm_entry_exchange |
| host::HostLayer | GmLayer in shared.lsrk | gm_host_layer_append | gm_host_layer_get | gm_host_layer_exchange |
| resources::ViewData | GmView in shared.lsrk | gm_view_append | gm_view_get | gm_view_exchange |
| indirect::PassIndirect | GmIndirect in shared.lsrk | gm_indirect_append | gm_indirect_get | gm_indirect_exchange |
| MetalDevice.detached_layers | GmDetachedLayer in rows.lsrk | gm_detached_append | gm_detached_get | gm_detached_exchange |
| frame_executor::MetalFrameBinding | GmBinding in shared.lsrk | gm_binding_append | gm_binding_get | gm_binding_exchange |
| frame_executor::PacedSource | GmPacedSource in rows.lsrk | gm_paced_source_append | gm_paced_source_get | gm_paced_source_exchange |
| transfer::Blit | GmBlit in rows.lsrk | gm_blit_append | gm_blit_get | gm_blit_exchange |
| CheckedFrame | GmCheckedFrame in rows.lsrk | gm_checked_append | gm_checked_get | gm_checked_exchange |
| validate::Checks | GmChecks in rows.lsrk | gm_checks_append | gm_checks_get | gm_checks_exchange |
| resources::PreparedPipeline | GmPrepared in rows.lsrk | gm_prepared_append | gm_prepared_get | gm_prepared_exchange |
| resources::Bound | GmBound in shared.lsrk | gm_bound_append | gm_bound_get | gm_bound_exchange |
| resources::GroupEntries | GmGroupEntries in rows.lsrk | gm_group_append | gm_group_get | gm_group_exchange |
| ffi::TextureCopy | GmTextureCopy in rows.lsrk | gm_texture_copy_append | gm_texture_copy_get | gm_texture_copy_exchange |
| surface::Presentations | GmPresentationLog in rows.lsrk | gm_presentations_append | gm_presentations_get | gm_presentations_exchange |
| render::PassContext | GmPassContext in rows.lsrk | gm_pass_context_append | gm_pass_context_get | gm_pass_context_exchange |
| host::DeviceThread | GmDeviceThread in rows.lsrk | gm_device_thread_append | gm_device_thread_get | gm_device_thread_exchange |
| resources::Pipeline | GmPipeline in shared.lsrk | gm_pipeline_append | gm_pipeline_get | gm_pipeline_exchange |
| MetalDevice.retired | GmRetired in shared.lsrk | gm_retired_append | gm_retired_get | gm_retired_exchange |
| ffi::Job | GmLinkJob in rows.lsrk | gm_job_append | gm_job_get | gm_job_exchange |
| ffi::LinkConfig | GmLinkConfig in rows.lsrk | gm_link_config_append | gm_link_config_get | gm_link_config_exchange |
| ffi::LinkThread | GmLinkThread in rows.lsrk | gm_link_thread_append | gm_link_thread_get | gm_link_thread_exchange |
| resources::ComputeState | GmComputeState in rows.lsrk | gm_compute_state_append | gm_compute_state_get | gm_compute_state_exchange |
| transfer::Bucket | GmBeltBucket in rows.lsrk | gm_bucket_append | gm_bucket_get | gm_bucket_exchange |
| transfer::Chunk | GmUploadChunk in rows.lsrk | gm_chunk_append | gm_chunk_get | gm_chunk_exchange |
| frame_executor::MetalFrameExecutor | GmExecutor in shared.lsrk | gm_executor_append | gm_executor_get | gm_executor_exchange |
| resources::PipelineBatch | GmPipelineWork in rows.lsrk | gm_pipeline_work_append | gm_pipeline_work_get | gm_pipeline_work_exchange |
| archive::PipelineKey | GmPipelineKey in rows.lsrk | gm_pipeline_key_append | gm_pipeline_key_get | gm_pipeline_key_exchange |
| window::WindowSize | GmWindowSize in rows.lsrk | gm_window_size_append | gm_window_size_get | gm_window_size_exchange |
| PassContext.sample | GmSample in shared.lsrk | gm_sample_append | gm_sample_get | gm_sample_exchange |
| window::Session | GmSession in shared.lsrk | gm_session_append | gm_session_get | gm_session_exchange |
| archive::Origin | GmArchiveOrigin in rows.lsrk | gm_origin_append | gm_origin_get | gm_origin_exchange |
| archive::PipelineKey | GmTargetKey in rows.lsrk | gm_target_key_append | gm_target_key_get | gm_target_key_exchange |

## Ordered maps

[gm_order.lsrk](shared/gm_order.lsrk) stores sorted GmOrderedRow values
in an arena. Start GmOrder.live at zero. Set limit to the maximum number
of rows the owner can retain. The high-water length is reused after
removal. GmPrevious returns the matching or insertion slot, a presence
bit and the old u64 value. All u64 payloads, including zero and MAX, are
valid. Positions expire on edit. Keep byte spans immutable and in bounds.

| Operation | Use |
|---|---|
| gm_order_pair | Pack two ordered u32 fields into a u64, major first. |
| gm_order_compare | Compare the number then all bytes, with a shorter equal prefix first. |
| gm_order_find | Search the live prefix and return presence and insertion point. |
| gm_order_edit | Insert, replace or erase. A missing removal, quota refusal or allocation failure leaves live contents unchanged. |
| gm_library_key | In [gm_keys.lsrk](shared/gm_keys.lsrk), concatenate the 32-byte shader and 32-byte layout digest. |
| gm_collection_key | In the same module, encode the seal, shader entry strings, option tags, sample count, depth and all targets. Each blend contains both triples. A short destination publishes no key. |

Binding sizes use the group and binding pair. The discard set uses
texture and mip. A belt uses requested bytes. Texture writes use the
texture index. Those numeric maps pass an empty byte span. The library
and collection use number zero and the full encoded key as their span.
Collection order follows Rust's tuple, UTF-8 string, Option and vector
order. Embedded zeroes are data. The prefix markers delimit strings.

## Callbacks

[gm_callbacks.lsrk](shared/gm_callbacks.lsrk) imports native_host.lsrk
and native_present.lsrk from the native group. GmSignal contains a tag,
destination, ticket and pending bit. The caller holds the owning lock.
The SDK block captures a ticket and destination. It never captures a
borrowed K argument. gm_signal_open refuses to replace a pending signal.
gm_signal_finish accepts its matching ticket once. An old or duplicate
delivery leaves the current signal alone.

| Tag | Native completion | K result |
|---:|---|---|
| 0 | Presented | 1 sets the first-picture flag. |
| 1 | Presentation record | 2 delivers drawable and time, 3 delivers an error. |
| 2 | Presenting command completed | 1 sets the flag only on completed status. |
| 3 | Command completed | 4 reports successful completion, 5 reports failure. |
| 4 | Pipeline compiled | 6 moves the retain to the recipient, 3 delivers an error, 7 releases an unclaimed successful retain. |

Zero requires no further work. The host performs the requested atomic
write, send, release or SDK read after returning from K.

| Operation | Effect |
|---|---|
| gm_completion_failure | Compare Metal error domain and the full platform status code for a background refusal. |
| gm_on_main | Select immediate execution with a main-thread marker or queue the owned work. |
| gm_restore_layer | On failure request restoration and distinguish original error from failed restoration. |
| gm_serialized | Classify the write using serializer status, stage probe and consumed-payload evidence. |
| gm_discard_checked | Compare device and inode under the path lock. Run the checked hook before removal. |
| gm_open_cached | Return a usable staged native handle or the absent token. |

The [archive adapter](archive/oracle/adapter/callbacks.rs) uses open
statuses 0 for an available retain, 1 for an SDK error and 2 for an
exception. The sole candidate has token 1 during the call. K returns
0 for a cache miss. The serializer returns 0 for success, 1 for a
recognized refusal in a writable stage and 2 for a failed save.
The host retains the diagnostic and checks whether the staged payload
is gone before asking gm_archive_io for a locked discard.

[gm_visitors.lsrk](shared/gm_visitors.lsrk) imports GmPacingSlot from
rows.lsrk and gm_pacing_step from the pacing group. gm_variant_find
uses a sorted loan of complete 64-byte library keys, a 32-byte shader
and either a 32-byte layout or an empty slice for any layout. It returns
the matching ordinal, row count for a miss or u32 MAX for malformed
input. Named predicates implement the two lookup modes.

The [live selector](validation/oracle/adapter/variant.rs) lends at most
64 sorted keys at once. gm_library_key assembles each row. Pass only
the occupied prefix to gm_variant_find and advance on a row-count
miss. A shorter final window cannot expose the preceding window's
tail. A returned ordinal indexes the current loan only. Registration
uses first-match mode. A render pipeline requests its exact digest.
Compute explicitly retries with any layout after an exact miss.

gm_link_begin returns the generation to capture before SDK reads.
gm_link_deliver updates the slot under its lock and returns the existing
pause, release and wake action. The incoming reference is one-based.
After unlocking, release values displaced by the action. gm_link_detached
returns the orphan claim once on successful detach or preserves it on
failure. Complete release on the pacing thread before waking waiters.

## Check entry

[entry.lsrk](shared/entry.lsrk) exposes gm_shared_link to the joined
build. It exercises the shared providers with disposable storage and
returns a Boolean for the check. Consumers should import the individual
operations above.

## Texture copy requests

Import gm_texture_request from shared/gm_copy.lsrk, GmTextureCopy
from shared/rows.lsrk and GdRect from the unchanged device command.lsrk.
Place handle.lsrk and shader_key.lsrk alongside command.lsrk. The
rectangle index is zero-based. The request reads a slice of validated
device rectangles and borrows two nonzero object tokens for this
invocation. An absent token, bad rectangle index or fewer than 13
output words returns 0 with all words intact.

| Result | Selector | Thirteen u64 arguments in order |
|---|---|---|
| 1 | Texture to buffer | texture, layer, level, x, y, z, width, height, depth, buffer, offset, pitch, bytes per image |
| 2 | Buffer to texture | buffer, offset, pitch, bytes per image, width, height, depth, texture, layer, level, x, y, z |

For a 2D copy the origin z and bytes per image are zero and depth is one.
Native code resolves the tokens against the same borrows and issues one
message. Device validation and staging guarantee the subresource and
buffer range before calling. The request is synchronous and holds no
pointers or retained objects.
