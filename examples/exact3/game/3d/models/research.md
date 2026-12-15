# Model session notes

## Look overrides

The scope lends a look and three row indices. Factors use the same
presence bits as G3Override. The GPU layout uses four consecutive bits,
so K remaps them on output. Surface mode implies all materials. The
shadow flag alone requests no effect payload. Distance and translucency
share one flag in the GPU row and occupy distinct words. The grow start
uses raw words, even when they happen to be NaN encodings.

The observer compiles the original model_look.rs and encode.rs against
the unmodified crate. It appends one reader for private fields. The 320
rows cross sixteen combinations with twenty magnitude and bit boundaries.
The probe checks both the compact state and all 128 bytes after packing.
The seed 1 sweep first caught 36/40. An exactly sized buffer and disabled
fields with nonzero backing words catch the four remaining edits. The
repeat refused 40/40, with no timeouts. No provider stand-in is used.

## Fixed places

The unchanged game/asset provider checks catalogue structure, mip block
sizes and chain lengths. K counts geometry bytes, assigns part offsets,
records the first occupant of each of 1,536 layer slots and compares
digests before publishing any plan words. An identical digest at a
second handle is valid. A collision returns the original and new handle
with a slot for formatting the diagnostic in the adapter. The six empty
pools each cost one white block. K selects the corresponding device
format tag. Rust still holds typed provider entries for the draw hooks
and owns the unreplaced upload and synchronization loops.

The four setup fixtures come from tests/model_setup/mod.rs. K constructs
the catalogue at run time with the vendored writer and hashes the ordered
refusal codes. There is no Rust source dependency at K build time.

## Streaming

The unchanged game/asset provider implements sorted wanted slots, alias
admission, digests, rigid and moving validation and the all-present seal.
K retains its queue in words 0 through 15 and thirteen words per slot.
The extension retains the upload budget and continuation in words 16
through 28. A failed admission takes no byte buffer. A successful call
returns the exact slots whose opaque allocations must be filled. The
first model opens only after every dependency has arrived.

The adapter replaces model_arrival.rs in a disposable workspace. A step
runs synchronous renderer requests. K computes the byte charge, whole
vertex and paired index counts, reversed triangles, payload contents,
mip coordinates, placeholder mask and publication decisions. The adapter
retains opaque handles, materializes checked provider metadata for Rust
draw callbacks, and runs animation callbacks at the requested boundaries.
No operating-system operation is requested by these synchronous routines.

The reference observer compiles the original module with a recording
renderer in place of the device. It uses the real compressed_models.rs
builders. One non-exhaustive Material cannot be constructed by another
crate, so the observer compiles the unchanged struct and impl from lib.rs
in its own module too. Six traces include a digest refusal, delayed
dependency, all four injected faults, a previously resident layer and
normal publication. Another 32 cases select every picture-slot subset
for the private payload encoder. They exercise the encoder in isolation,
without asserting that every such assignment passes group admission.

## Rigid replacement oracle

The harness extracts the pinned sync, stand count, material index and
shader patch bodies into the observer. Its recorder returns the requested
payload ID and captures the operation, key and both words. The 384
updates vary old and new models, absence, stand-ins, readiness, casts,
override ownership, winding, pose changes, owner kind and the missing
stand fault. A second observer extracts the socket method and compares
all 16 words after traversing two parent links. The input matrices are
asymmetric and have binary-exact fractional elements.

The native test overlay still stores typed renderer handles and motion
objects with the original Rust lifetimes. It translates K actions to
renderer calls. The actual texture allocation and renderer implementation
are provider operations. The slice API is synchronous and retains no
borrow on return. Model draw and animated synchronization remain separate
groups in the manifest.
