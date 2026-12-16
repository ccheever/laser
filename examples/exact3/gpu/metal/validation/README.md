# Metal preflight

| Rust entry | K owner | Host loan |
|---|---|---|
| texture_descriptor and transient uses in Checks::command | gm_validation_texture | Device usage bits, operation and attachment actions |
| SetScissor | gm_validation_clip | Rectangle and target extent |
| Checks::reflect_compute_pipeline | gm_validation_threads | Reflected workgroup dimensions and granted limits |
| Checks::draw_bounds, vertex_bytes and index_bytes | gm_validation_draw | The current index, bound lengths and ordered layouts |
| Checks::reflect_pipeline | gm_stage | A stage lookup and a reflection observation from the manifest |
| check_draw_state and check_compute_state | gm_minimum | Each bound entry in visitation order with its type and full byte length |
| Checks::new, with_compute_limits, command, minimums and compute_minimums | Checks and validation view in Rust pending device integration | Frame and borrowed resource tables |

Run ./check.sh for the isolated differential and ../check.sh for the full
device and painter adapter. The control flow for variant lookup, binding
reflection and invalidation remains in the original command visitor.

Scaffolding includes 436 Rust oracle lines and 60 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) also counts overlay edits.

The group check compiles a scratch K graph with changed replies and
extracts the ten production call sites from the actual overlay. It runs
one control per site with the K answer discarded and the original Rust
expression returned. Each must fail its own assertion. The parent check
runs the 14 cases in oracle/cases.json in isolated processes and requires
their named K calls. The initial hostile registration case reaches the
queue scan on submission. Registration itself remains in Rust.
