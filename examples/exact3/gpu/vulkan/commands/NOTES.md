## For the lead

The immutable device command cursor mentioned in LEAD-NOTES is needed
for the joined recording loop. It must expose the wire tag, typed
operands and descriptor spans at an admitted command index, without
advancing the caller. Until then the command group accepts typed loans
from a scratch adapter. The exchange schema stays unchanged.

At 2eb275736a the parent build stops with
`workers/join.txt omits ['workers/owner/compiler.lsrk', 'workers/owner/compiler_owner.lsrk', 'workers/owner/handoff.lsrk', 'workers/owner/warm_queue.lsrk']`.
The worker files moved to owner/, access now includes owner/ directly
in join.txt and windows imports surface.lsrk as surface_entry.lsrk.
The command graph stages those paths in scratch. Please reconcile the
inventory and alias in the parent builder.

For encode, render and compute the new immutable descriptors work on
loaned rows. To populate them on the live path please expose the sorted
GvMinimum span, original binding number, kind, handle generation,
offset and bytes per GvBindingView before the runtime Group projection
loses them. Group.buffers only has index, access scope and write flag.
Keep the registry generation and first owner error through that call.
The staging and timestamp owners must also supply the current idle
lists, destination readback slots and completed serial for each actual
flight. The isolated handoff checks one offered pool and ordered reads.
Hazard history, legacy cache eviction and allocation drops remain with
their respective owners. The recording path needs their live handles
and ordered results to run its requests.

The command join needs core slots and the vendored device geometry
functions gd_pixel, gd_bytes, gd_row, gd_rows and gd_compressed. The
current parent provider order already supplies them. The other imports
include GvView, GvViewLease, GvEncoderLease, GvPictureEntry and
GvFlightEntry with the release, presentation and prefix helpers.
The published radix formatter is used for unknown signed results.
All command exports and gv_preflight_begin are called directly on
both manifest builds. The separate replay
writes oracle/joined.json.

A queue integration needs the command cursor plus a loan of resolved
views, pipeline layouts and groups keyed by generation. It must keep
the current encoder, pending reservation, picture and retirement data
alive across every outstanding call. Keep the existing shared records.
The projections here are local until an owner can supply those loans
and execute the effects in order. Operation numbers 1793 to 1806 are
listed in README.md.

The pass walk now takes GvView rows with a separate view identity and
attachment handle. To connect the legacy path, please supply the
compatible render-pass and framebuffer handles from legacy::Passes::begin
on a miss in GvPassCacheRow. Reuse the published records. The lending
queue can pass completed serials to gv_commands_view_retire, then
dispatch each returned destination and transient resource drop in order.

For render the legacy lookup takes separate pending and live cache rows.
Please lend a stable identity for each canonical PassKey and ordered
Views key, the image's device generation, and the two real miss replies.
The key must include the color, resolve and depth formats, layout, load,
store and sample count. A hash collision cannot identify two passes.
The legacy owner retains each live use and owns creation and eviction.
The transient owner keeps LazyMemory and destroys the image before
releasing it. The command reader only borrows the image handle.

The encoder session now consumes the original pool and dedicated bit on
every return. The queue should echo them in words 4 and 5 of its
seven-word release row. It keeps the original native object alive
through completion. Only ffi/commands dispatches its native destructor.

Borrowed submission requires a single SharedTexture. Surface targets
are rejected before acquisition, so there is no GvPictureEntry to take
for this path. The borrowed view release reads flights in serial order.
The queue retains the encoder and supplies admission and reap results.

The admitted compute access list supplies resource IDs and access
masks, with descriptor generation and optional owner errors. Its local
dependency ordinal and tag do not recover shader binding numbers.
The preflight minimum reader must receive the original registry before
that projection. No new fields are requested in GvBindingView.
