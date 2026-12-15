# Sampled terrain

| Rust | K | Owner |
|---|---|---|
| lib reexports, field::register and register_rolling | hf_registration | K selects the grid recipe and rolling option. The physics registry installs it. |
| Heightfield::heightfield for TriMesh3D | hf_validate, hf_mesh | K checks in order, normalizes zero and writes vertices and winding into exclusive loans. Physics seals the mesh and owns its lifetime. |
| Grid::read, Grid::clusters | hf_read, hf_window | K recognizes topology and builds the index, retaining axes and cluster ordinals in caller storage. K emits ordered visits. The visitor consumes them synchronously. |

Benchmark the construction of a small regular mesh including sealing.

A trap discards unpublished work.

`hf_count` checks shape before the adapter lends buffers. `hf_read` returns a stride or zero, then `hf_axes` extracts the checked axes and classifies the cluster array. `hf_window` returns a visit count, a required capacity with bit 31 set, or all ones for inconsistent storage. Only a count publishes a prefix. Validation errors 1 through 8 index the original repair messages. Error 9 means the mesh loan was too short.

## Reproduction and scaffolding

Use the environment’s LASER, LASER_LEAN_CHECK and K_PIN or LASER_PIN. Set RUST_TREE to the pinned Exact3 root and EXACT3_PIN to its revision for an unpacked source tree. The full check accepts EXACT3_BASE as the reference fallback. It records the active compiler pin, binary SHA-256 and rustc version. The runner needs Python 3.9+, Node, clang, an archiver and the offline registry for the reference toolchain. CC and LLVM_AR can override native tools.

Use a dedicated CARGO_TARGET_DIR. With none set the driver creates a temporary target and prints its location. The working game copy under audit-ports/game is replaced between runs. Files generated for this crate go under `$CARGO_TARGET_DIR/audit-ports/exact-game-physics-heightfields/`. The source tree remains unchanged. The checked-in evidence, oracle/k-only.json and bench.json are copies of completed scratch runs.

- `./check.sh` verifies K, runs native and Wasm checks, compares a fresh Rust harvest with the committed vectors, runs the mutation checks and integrates the adapter. It writes scratch evidence.json.
- `./check.sh k-only` builds and runs the K suite and Wasm smoke test with no Rust tree. It writes k-only.json.
- `./check.sh harvest` regenerates only scratch vectors.lsrk for inspection.
- `./check.sh bench` writes seven alternating release pairs to scratch bench.json. The workload records elapsed nanoseconds. The driver uses wait4 for each child and converts Linux KiB to bytes. On macOS the value already counts bytes.

Compare arithmetic NaNs by class. No test treats a computed NaN payload as a bit oracle. Finite output bits, signed zeros and serialized bytes must match exactly.

The grid sample count crosses as u64 so a count above u32::MAX cannot alias a short input. The replay checks the ordered failures for zero cells, excess cells, sample count, origin, spacing, heights, X and Z coordinates and finally insufficient storage. It includes adjacent f32 values on the local range, spacing, collapse and extent boundaries.

The Rust oracle and auxiliary tests use 142 lines. The Rust adapter uses 111 lines. The benchmark adds 13 Rust lines. The shell, Python and Node drivers use 327 lines. Handwritten K test helpers use 149 lines. Scaffolding, bindings, generated vectors and vendor files are excluded from coverage.

The Wasm build needs wasm-ld on PATH or in the active Rust toolchain’s gcc-ld directory. The full check also bypasses `hf_read` in a separate scratch test after the normal runs. A compilation error cannot satisfy that negative control. The failing test names are recorded in evidence.json under skip_k. See [the audit response](AUDIT-RESPONSE.md) for the new checks.

## Mutation audit

Run from the crate directory. The replay driver joins the copy under test with its own committed vectors. See `oracle/kmutate-*.tsv` for individual outcomes.

```sh
kmutate field.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
```
