# Sampled terrain

| Rust | K | Owner |
|---|---|---|
| lib reexports, field::register and register_rolling | hf_registration | K selects the grid recipe and rolling option. The physics registry installs it. |
| Heightfield::heightfield for TriMesh3D | hf_validate, hf_mesh | K checks in order, normalizes zero and writes vertices and winding into exclusive loans. Physics seals the mesh and owns its lifetime. |
| Grid::read, Grid::clusters | hf_read, hf_window | K recognizes topology and builds the index, retaining axes and cluster ordinals in caller storage. K emits ordered visits. The visitor consumes them synchronously. |

Benchmark the construction of a small regular mesh including sealing.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for alternating optimized pairs with matching outputs. Report raw wall time and process peak RSS without a parity claim. A trap discards unpublished work.
