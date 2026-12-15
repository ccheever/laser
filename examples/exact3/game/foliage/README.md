# Instanced foliage

| Rust | K | Owner |
|---|---|---|
| MAX_BLADE_COUNT | FL_MAX | K constant |
| FoliageField::from_lighting | fl_field | K constructs one field. The world owns its lifetime. |
| toward_sun, sun_illuminance, sun_colour, fill_toward, fill_illuminance, fill_colour, zenith, ambient, horizon, ground, wind, cloud_packed, road | fl_field words 0..51 | K normalizes the directions. The 3D API provides the cloud projection. |
| bounds_min_xz, bounds_max_xz, focus_xz, blade_count, seed, blade_height, blade_width, translucency, vortex_pull, vortex_xz, hero_extent_xz, exclude_yard, base_colour, tip_colour | fl_field words 52..79 | K sets defaults and preserves integer count and seed until encoding. |
| FoliageField::validate and encode | fl_validate, fl_encode, tr_validate, tr_pack | K checks road, counts, bounds and sizes and emits the 320 byte payload. |
| list, foliage_list | fl_register | K requests the look. Engine macros bind the Rust schema. |
| FoliageFieldProducer::new and seeded_excess_work | fl_new, fl_seed, fl_extra | K owns cascade admission and upload policy. Host holds opaque resource handles. |
| shader_source, Producer::register | fl_source_size, fl_source, fl_shader, fl_register | K embeds the terrain road and foliage shaders, orders the shader parts and pipeline requests. Registrar owns GPU resources. |
| Producer::sync, until, report, draw | fl_phase, fl_sync, fl_commit, fl_until, fl_report, fl_draw | K controls retirement, replacement, payload reuse, deadlines, empty reports and pass selection. The renderer applies commands. |

Benchmark validation of a lit default field with changing counts.

A trap discards unpublished work.

The state loan contains held and payload flags, wind and cloud speed bits, and a development seed. The adapter keeps opaque IDs, names and owner equality in the engine. `fl_phase` orders two visits to the changes, and `fl_commit` updates the flags after the renderer accepts each change. A validation or duplicate-owner refusal prevents a new publication. The registrar owns cleanup. The baked-shader path uses the engine macro and has no source concatenation. Both the normal and `exact_baked_shaders` configurations are tested.

## Reproduction and scaffolding

Use the environment’s LASER, LASER_LEAN_CHECK and K_PIN or LASER_PIN. Set RUST_TREE to the pinned Exact3 root and EXACT3_PIN to its revision for an unpacked source tree. The full check accepts EXACT3_BASE as the reference fallback. It records the active compiler pin, binary SHA-256 and rustc version. The runner needs Python 3.9+, Node, clang, an archiver and the offline registry for the reference toolchain. CC and LLVM_AR can override native tools. The native pixel test requires a working wgpu device on Metal or Vulkan.

Use a dedicated CARGO_TARGET_DIR. With none set the driver creates a temporary target and prints its location. The working game copy under audit-ports/game is replaced between runs. Files generated for this crate go under `$CARGO_TARGET_DIR/audit-ports/exact-game-foliage/`. The source tree remains unchanged. The checked-in evidence, oracle/k-only.json and bench.json are copies of completed scratch runs.

- `./check.sh` verifies K, runs native and Wasm checks, compares a fresh Rust harvest with the committed vectors, runs the mutation checks and integrates the adapter. It writes scratch evidence.json.
- `./check.sh k-only` builds and runs the K suite and Wasm smoke test with no Rust tree. It writes k-only.json.
- `./check.sh harvest` regenerates only scratch vectors.lsrk for inspection.
- `./check.sh bench` writes seven alternating release pairs to scratch bench.json. The workload records elapsed nanoseconds. The driver uses wait4 for each child and converts Linux KiB to bytes. On macOS the value already counts bytes.

Compare arithmetic NaNs by class. No test treats a computed NaN payload as a bit oracle. Finite output bits, signed zeros and serialized bytes must match exactly.

The adapter checks each shader length and the assembled output length before allocation. In K the field loan must fit before road checks, blade count, bounds and blade dimensions, in that order. The replay repairs one invalid input at a time and covers signed zero, subnormals, adjacent values around the motion threshold, field padding, loan sizes and payload clamps. The K admission and sync results select the original Rust panic paths.

The Rust oracle and auxiliary tests use 297 lines. The Rust adapter uses 411 lines. The benchmark adds 20 Rust lines. The shell, Python and Node drivers use 354 lines. Handwritten K test helpers use 175 lines. Scaffolding, bindings, generated vectors and vendor files are excluded from coverage.

The Wasm build needs wasm-ld on PATH or in the active Rust toolchain’s gcc-ld directory. The full check also compares `fl_shader` and `fl_source` on one million generated inputs each, tests `exact_baked_shaders` registration, and bypasses a K call in a separate scratch test after the normal runs. A compilation error cannot satisfy that negative control. The failing test names are recorded in evidence.json under skip_k. See [the audit response](AUDIT-RESPONSE.md) for the new checks.

## Mutation audit

Run from the crate directory. The replay driver joins the copy under test with its own committed vectors. See `oracle/kmutate-*.tsv` for individual outcomes.

```sh
kmutate field.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
kmutate producer.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
kmutate shader.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
```
