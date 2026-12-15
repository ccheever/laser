# Sampled terrain

| Rust | K | Owner |
|---|---|---|
| lib reexports, field::register and register_rolling | hf_registration | K selects the grid recipe and rolling option. The physics registry installs it. |
| Heightfield::heightfield for TriMesh3D | hf_validate, hf_mesh | K checks in order, normalizes zero and writes vertices and winding into exclusive loans. Physics seals the mesh and owns its lifetime. |
| Grid::read, Grid::clusters | hf_read, hf_window | K recognizes topology and builds the index, retaining axes and cluster ordinals in caller storage. K emits ordered visits. The visitor consumes them synchronously. |

Benchmark the construction of a small regular mesh including sealing.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for alternating optimized pairs with matching outputs. Report raw wall time and process peak RSS without a parity claim. A trap discards unpublished work.

`hf_count` checks shape before the adapter lends buffers. `hf_read` returns a stride or zero, then `hf_axes` extracts the checked axes and classifies the cluster array. `hf_window` returns a visit count, a required capacity with bit 31 set, or all ones for inconsistent storage. Only a count publishes a prefix. Validation errors 1 through 8 index the original repair messages. Error 9 means the mesh loan was too short.

## Reproduction and scaffolding

Point RUST_TREE at the pinned Exact3 root and use a dedicated CARGO_TARGET_DIR. The driver replaces its scratch copy in CARGO_TARGET_DIR/ports/game. It reads the game lockfile and needs the offline registry, Rust 1.100.1, Python 3, Node, clang and llvm-ar. The benchmark uses macOS /usr/bin/time -l. The compiler pin comes from KPORT/compiler-pin, LASER_PIN or the Git revision of the compiler checkout. The Rust pin comes from EXACT3_PIN or the reference checkout. Evidence also records the actual rustc version and compiler binary SHA-256.

The Rust oracle has 142 lines and the Rust adapter has 108 lines including declarations and comments. The benchmark adds 13 Rust lines. The shell, Python and Node drivers use 234 lines. Handwritten K test helpers use 78 lines. Generated vectors, bindings, unchanged vendor files and all scaffolding are excluded from coverage.

## Mutation audit

Run from the crate directory with the same environment and an existing Cargo target directory. The driver reads the join manifest and committed vectors in each copy. It checks duplicate declarations before testing the joined suite. Raw results are in `oracle/kmutate-*.tsv`.

```sh
kmutate field.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
```
