# Sampled terrain

| Rust | K | Owner |
|---|---|---|
| lib reexports, field::register and register_rolling | hf_registration | K selects the grid recipe and rolling option. The physics registry installs it. |
| Heightfield::heightfield for TriMesh3D | hf_validate, hf_mesh | K checks in order, normalizes zero and writes vertices and winding into exclusive loans. Physics seals the mesh and owns its lifetime. |
| Grid::read, Grid::clusters | hf_read, hf_window | K recognizes topology and builds the index, retaining axes and cluster ordinals in caller storage. K emits ordered visits. The visitor consumes them synchronously. |

Benchmark the construction of a small regular mesh including sealing.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for alternating optimized pairs with matching outputs. Report raw wall time and process peak RSS without a parity claim. A trap discards unpublished work.

`hf_count` checks shape before the adapter lends buffers. `hf_read` returns a stride or zero, then `hf_axes` extracts the checked axes and classifies the cluster array. `hf_window` returns a visit count, a required capacity with bit 31 set, or all ones for inconsistent storage. Only a count publishes a prefix. Validation errors 1 through 8 index the original repair messages. Error 9 means the mesh loan was too short.
