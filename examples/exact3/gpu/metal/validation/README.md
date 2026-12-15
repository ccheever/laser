# Metal preflight

| Rust entry | K owner | Host loan |
|---|---|---|
| texture_descriptor and transient uses in Checks::command | gm_validation_texture | Device usage bits, operation and attachment actions |
| SetScissor | gm_validation_clip | Rectangle and target extent |
| Checks::reflect_compute_pipeline | gm_validation_threads | Reflected workgroup dimensions and granted limits |
| Checks::draw_bounds, vertex_bytes and index_bytes | gm_validation_draw | The current index, bound lengths and ordered layouts |
| Checks::new, with_compute_limits, command, minimums and compute_minimums | Checks and validation view in Rust pending device integration | Frame and borrowed resource tables |

Run ./check.sh for the isolated differential and ../check.sh for the full
device and painter adapter. The control flow for variant lookup, binding
reflection and invalidation remains in the original command visitor.

Scaffolding includes 303 Rust oracle lines and 39 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.
