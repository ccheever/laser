# Metal group handoff

All eleven published rows in GROUPS.tsv remain lead-owned. No separate
group notes or blocker files were present. The lane blocker log and
the eleven coverage tables are the starting inventory in [SEAMS.tsv](SEAMS.tsv).
Line counts overlap. The order covers the original waiting population,
including rows since freed. The window consumer was added to the two
layer entries after the first resource-map inventory.

## Linking

Use the exact files in [EXPORTS.md](EXPORTS.md) as siblings in scratch.
Compiler 335a4d45 permits cross-file edits, borrowed arenas, typed numeric
rows and checked arguments. Import each named type from its definition,
including nested records. The original 50 layouts in shared.lsrk stay
fixed. Public additions live in shared/. Storage is always owned by a
single K protocol. Rust can supply storage capacity and native retains.
The root check runs each group's check, shared Rust observations and K
replays, the joined native and wasm32 graphs and the Apple integration.

## reports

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

## resources

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|

In resources.rs import gm_object_resolve from gm_objects.lsrk to replace
staged.get().unwrap_or_else(live). Use gm_object_write and
gm_object_read on the frozen GmObject arena for K-only batches. Move
retains with their rows. The adapter still projects device and manifest
types.
| resources.rs | resources::TextureData | gm_owners.lsrk | gm_texture_open and gm_texture_end replace level and view-end arithmetic. |
| indirect.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| resources.rs, indirect.rs | MetalCounters | gm_counts.lsrk | gm_counts_add and gm_counts_since update GmCounters and compute frame deltas. |

Replace the resources.rs Map alias with the loans in
shared/adapter/directory.rs. Import GmDirectory and the six gm_directory_*
operations from gm_directory.lsrk. The live and staged maps use a
separate header each. Move retained values in gm_directory_next order
when committing or growing. Indirect.rs now resolves draw buffers via
that directory. Pipeline objects and native command issuance remain.

## validation

Validate.rs must pass the live loan to gm_object_read in gm_objects.lsrk
and check both kind and index. The full device view remains in NEEDS.md.

Use gm_directory_find in gm_directory.lsrk to resolve existing shader
and pipeline keys in validate.rs. The Rust Map::get bridge already
does this. The typed validation view is still requested in NEEDS.md.

## passes

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|

Render.rs and compute.rs now obtain the staged or live slot from
gm_object_resolve in gm_objects.lsrk. The projected view and pipeline
data remain host borrows.
| render.rs, compute.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| render.rs, compute.rs | MetalCounters | gm_counts.lsrk | gm_counts_add and gm_counts_since update GmCounters and compute frame deltas. |

Render.rs and compute.rs use the staged map first and the live map on
a miss. Both resource accessors use gm_directory_find from
gm_directory.lsrk. Replace the retained value with its token at the
encoder boundary. Bind-group payloads still need a separate owner.

## transfers

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|

Use gm_object_resolve in gm_objects.lsrk for transfer.rs texture, buffer
and snapshot reads, including staged uploads.
| transfer.rs | resources::TextureData | gm_owners.lsrk | gm_texture_open and gm_texture_end replace level and view-end arithmetic. |
| transfer.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| transfer.rs | MetalCounters | gm_counts.lsrk | gm_counts_add and gm_counts_since update GmCounters and compute frame deltas. |
| transfer.rs | ffi::FailedEncoding | gm_owners.lsrk | gm_scope_event continues the same GmEncoding through retry and quarantine. |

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

Use gm_object_write in gm_objects.lsrk before publishing a live payload
in lib.rs. Release the old retain after taking the old row.
| lib.rs | ffi::Layer | gm_owners.lsrk | gm_layer_open, gm_layer_raw and gm_layer_drop replace layer lifetime and thread routing. |
| lib.rs | resources::TextureData | gm_owners.lsrk | gm_texture_open and gm_texture_end replace level and view-end arithmetic. |
| lib.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| lib.rs | MetalCounters | gm_counts.lsrk | gm_counts_add and gm_counts_since update GmCounters and compute frame deltas. |
| lib.rs | ffi::FailedEncoding | gm_owners.lsrk | gm_scope_event continues the same GmEncoding through retry and quarantine. |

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

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|

Surface.rs uses the resolved texture from gm_object_resolve in
gm_objects.lsrk before the extent and format test.
| surface.rs, window.rs, host.rs | ffi::Layer | gm_owners.lsrk | gm_layer_open, gm_layer_raw and gm_layer_drop replace layer lifetime and thread routing. |
| surface.rs | resources::TextureData | gm_owners.lsrk | gm_texture_open and gm_texture_end replace level and view-end arithmetic. |
| surface.rs | ffi::Claim | gm_owners.lsrk | gm_layer_claim reserves or releases a matching token under the shared layer monitor. |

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

Ffi/encode.rs indirect draw lookup already reaches gm_directory_find
in gm_directory.lsrk through Resources::buffer. The SDK receives the
retained buffer in the returned slot. The encoder lifetime remains native.
| ffi.rs | ffi::Layer | gm_owners.lsrk | gm_layer_open, gm_layer_raw and gm_layer_drop replace layer lifetime and thread routing. |
| ffi.rs | ffi::EncoderScope | gm_owners.lsrk | gm_scope_open and gm_scope_event replace the per-encoder close state. |
| ffi.rs | ffi::FailedEncoding | gm_owners.lsrk | gm_scope_event continues the same GmEncoding through retry and quarantine. |
| ffi.rs | ffi::Claim | gm_owners.lsrk | gm_layer_claim reserves or releases a matching token under the shared layer monitor. |

## archive

Archive.rs still owns its ordered seal and pipeline descriptor collection.
It must distinguish the complete digest and target payload from the
resource directory's two-word key.

## pacing

| Rust rows | Rust owner | Import from shared/ | Replacement |
|---|---|---|---|

For pacing.rs use gm_surface_visible and gm_surface_timeout in
gm_surface.lsrk. The held update has priority over both the display and
the layer.
| pacing.rs | ffi::Layer | gm_owners.lsrk | gm_layer_open, gm_layer_raw and gm_layer_drop replace layer lifetime and thread routing. |
| pacing.rs, ffi/link.rs | ffi::Claim | gm_owners.lsrk | gm_layer_claim reserves or releases a matching token under the shared layer monitor. |

Pacing.rs now uses gm_layers_find in gm_layers.lsrk before borrowing a
pending update slot. The mutex and delivery protocol still belong to Rust. The
display delegate cannot retain a borrowed K slice across a callback.

## executor

For frame_executor.rs project the held update under its existing mutex.
gm_surface_fits in gm_surface.lsrk selects its measured extent or the
stored configuration. Never retain the loan across an executor wait.

Frame_executor.rs resolves the binding's slot via gm_layers_find from
gm_layers.lsrk. The stable key survives index movement. Reborrow on edit. The
executor must release its pending drawable before destroying the source.
