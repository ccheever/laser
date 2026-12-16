# Solids producer

One session owns its configuration, admitted shapes and materials,
ordered pipeline handles, scoped fits, light owners and pending writes.
A typed client may lend core handles and submit the requested actions.
The producer borrows input changes for one call. Forgetting a view
retires that view's caches. Dropping the session releases its banks.

| Rust | K interface | Lifetime |
|---|---|---|
| SolidsFault and apply_shader_faults | g3_solids_inject, g3_solids_fault, g3_solids_fault_text | Freeze diagnostic flags at registration. A missing edit target fails the request. |
| Solids builders | g3_solids_new, g3_solids_config, g3_solids_shape, g3_solids_material | Configuration closes at registration. Geometry and material indices remain stable for the session. |
| Drawn, Held, Fit | g3_solids_register, g3_solids_fit, g3_solids_forget_view | K determines registration order, owned byte ranges and cache lifetime. The host keeps renderer handles alive. |
| Producer | g3_solids_sync, g3_solids_frame, g3_solids_draw, g3_solids_report, g3_solids_layer | Changes feed ordered commands to the typed callbacks. Borrowed outputs expire with their pass. |
| lit3d_frames | g3_solids_page | Return the length-prefixed frame series to the caller. |

The first eleven control words track registration, enabled hooks,
shape and material counts, index and vertex counts, mip scale,
anisotropy, the presence of panes and timber, and the sky switch.
A view owns a 71-word fit row. K compares the camera, viewport and
sun direction before requesting a new fit, writes the result, and
compacts the retained rows in order when a view is forgotten.

Each batches call creates a [G3ModelWork](../shared/model_work.lsrk)
delta. A successful submission calls g3_model_work_note with event 0.
The producer returns the resulting count to the model pass. It does
not publish a separate catalogue total.

## Registration and rendering

The K schedule consumes feature bits in shader order and issues at
most 48 registration commands. It closes the session before the first
callback. It controls the optional extensions, the two shader choices,
the winding rule, the forward and reversed geometry runs, and the
per-pass pipeline sequence. Missing geometry and missing pane support
are explicit failure commands at different points in the sequence.

The renderer retains opaque IDs and lends pose, material and record
fields to K. K returns the previous allocation action, shared or private
payload policy, new key, ownership bit and release request. A diagnostic
ownership scan compares full handle identities, including generations.
Light admission runs before the first write. Removals precede arrivals.
The adapter invokes the typed callbacks, submits the requested buffer
ranges and returns the requested layer loan.

The native example client borrows all three variants of the original
scene builder. It runs every frame through the device codec and K page
writer, then compares all bytes with the original framing loop. The
lighting witness reuses the Rust tests' quadrature and input grids.
K evaluates the two terms of direct illumination and the fitted glossy
pair. The renderer continues to consume the original shader language.

Run `./producer/check.sh` for the standalone oracle and `./check.sh`
from the parent for the joined library and unchanged test programs.

K gives the host the live byte count, index count and material word
count. Admission writes the mesh directly to those buffers. Registration
transfers them to the renderer. The producer keeps only a descriptor
per shape and the K material bank. The separate handle array holds
renderer-owned payload IDs. Each material uses 26 words in declaration
order, preserving the original bit patterns. The adapter can release
the input shape and material after admission. K updates fit and visit
counts in two unsigned 64-bit words independently of the view cache.
