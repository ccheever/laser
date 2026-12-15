# exact-game-mesh-gen in Laser K

| Rust API | K interface | Ownership |
|---|---|---|
| linear_rgba | mg_rgba | Packed RGBA result |
| MeshBuilder, new, default | mg_init | One builder owns vertex and index cursors and first refusal. Caller lends backing words |
| add_shape, add_height_grid | mg_shape, mg_grid | K appends transformed or painted vertices and rebased indices. 3D supplies heightfields. Caller supplies callbacks |
| add_box, add_oriented_box | mg_box | Builder appends six faces from local corners |
| add_gabled_roof, add_arched_roof | mg_gable, mg_arch | Builder owns cap and slope order |
| add_tapered_cylinder, add_sagging_wire | mg_cylinder, mg_wire | Builder owns ring frames and winding |
| add_foliage_cluster | mg_foliage | Local seeded generator, no persistent RNG |
| finish | mg_finish | Consumes builder. Publishes validated shape or first error and discards loans |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, RUST_TREE, CARGO_TARGET_DIR
and LASER_CACHE_DIR set. The test overlay uses exact-game-storm.
Run `./check.sh bench` for six alternating optimized pairs measuring oriented box
with matching checksums and process peak RSS. Compare medians descriptively.
See coverage.csv for implementation status. A trap discards unpublished work.

mg_plan requests exact detached tails. mg_emit writes them, advancing
both counts together. Short backing can retry. mg_finish validates the
published prefix and returns an error with the first offending ordinal.
The adapter supplies resizable storage, renders status messages and calls
the 3D heightfield dependency and user closures. Imported shape loans
must fit in a u32 count of words, with seven words per vertex.
