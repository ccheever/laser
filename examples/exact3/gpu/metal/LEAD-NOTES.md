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

For src/memory.rs import gm_account_open, gm_account_reply and
GmMemoryWalk from gm_accounting.lsrk. Pass gm_directory_next the marks
from gm_directory.lsrk. This replaces the live object iterator and
all memory calculations, including the Rust idle_bytes and held_bytes
subtotals. Host calls supply one size and no policy. This closes the 71 lines of memory.rs. The check replaces the opening
request and subsequent request and overwrites the final answer separately.

## resources

Replace the resources.rs Map alias with the loans in
shared/adapter/directory.rs. Import GmDirectory and the six gm_directory_*
operations from gm_directory.lsrk. The live and staged maps use a
separate header each. Move retained values in gm_directory_next order
when committing or growing. Indirect.rs now resolves draw buffers via
that directory. Pipeline objects and native command issuance remain.

## validation

Use gm_directory_find in gm_directory.lsrk to resolve existing shader
and pipeline keys in validate.rs. The Rust Map::get bridge already
does this. The typed validation view is still requested in NEEDS.md.

## passes

Render.rs and compute.rs use the staged map first and the live map on
a miss. Both resource accessors use gm_directory_find from
gm_directory.lsrk. Replace the retained value with its token at the
encoder boundary. Bind-group payloads still need a separate owner.

## transfers

Transfer.rs uses the same directory lookup for upload and render input.
Expose raw bucket, chunk, scratch and readback loans to gm_account_reply
in gm_accounting.lsrk. Do not aggregate the byte counts in Rust.

## queue

Lib.rs uses gm_directory_edit and gm_directory_next from gm_directory.lsrk
for staged publication and removal. gm_directory_clear releases the
directory on loss. The Rust queue still retires the returned native object
at the submission serial.

## surfaces

Surface.rs resolves texture keys with gm_directory_find in
gm_directory.lsrk. Move the separate SurfaceId index to K with ordered
iteration before retiring the Rust layer map. Preserve snapshot order.

## native

Ffi/encode.rs indirect draw lookup already reaches gm_directory_find
in gm_directory.lsrk through Resources::buffer. The SDK receives the
retained buffer in the returned slot. The encoder lifetime remains native.

## archive

Archive.rs still owns its ordered seal and pipeline descriptor collection.
It must distinguish the complete digest and target payload from the
resource directory's two-word key.

## pacing

Pacing.rs needs the SurfaceId map and its pending update slot. The
display delegate cannot retain a borrowed K slice across a callback.

## executor

Frame_executor.rs needs that same SurfaceId index for a binding. The
executor must release its pending drawable before destroying the source.
