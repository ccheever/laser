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
