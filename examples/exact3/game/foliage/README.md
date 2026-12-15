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
| shader_source, Producer::register | fl_source, fl_shader, fl_register | K embeds the terrain road and foliage shaders, orders the shader parts and pipeline requests. Registrar owns GPU resources. |
| Producer::sync, until, report, draw | fl_phase, fl_sync, fl_commit, fl_until, fl_report, fl_draw | K controls retirement, replacement, payload reuse, deadlines, empty reports and pass selection. The renderer applies commands. |

Benchmark validation of a lit default field with changing counts.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for alternating optimized pairs with matching outputs. Report raw wall time and process peak RSS without a parity claim. A trap discards unpublished work.

The state loan contains held and payload flags, wind and cloud speed bits, and a development seed. The adapter keeps opaque IDs, names and owner equality in the engine. `fl_phase` orders two visits to the changes, and `fl_commit` updates the flags after the renderer accepts each change. A validation or duplicate-owner refusal prevents a new publication. The registrar owns cleanup. The baked-shader path uses the engine macro and has no source concatenation. Only the normal configuration was run.

## Reproduction and scaffolding

Point RUST_TREE at the pinned Exact3 root and use a dedicated CARGO_TARGET_DIR. The driver replaces its scratch copy in CARGO_TARGET_DIR/ports/game. It reads the game lockfile and needs the offline registry, Rust 1.100.1, Python 3, Node, clang and llvm-ar. The renderer tests require a working GPU. The benchmark uses macOS /usr/bin/time -l. The compiler pin comes from KPORT/compiler-pin, LASER_PIN or the Git revision of the compiler checkout. The Rust pin comes from EXACT3_PIN or the reference checkout. Evidence also records the actual rustc version and compiler binary SHA-256.

The Rust oracle has 164 lines and the Rust adapter has 407 lines including declarations and comments. The benchmark adds 20 Rust lines. The shell, Python and Node drivers use 233 lines. Handwritten K test helpers use 115 lines. Generated vectors, bindings, unchanged vendor files and all scaffolding are excluded from coverage.

## Mutation audit

Run from the crate directory with the same environment and an existing Cargo target directory. The driver reads the join manifest and committed vectors in each copy. It checks duplicate declarations before testing the joined suite. Raw results are in `oracle/kmutate-*.tsv`.

```sh
kmutate field.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
kmutate producer.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
kmutate shader.lsrk --root . --seed 1 --max 40 --timeout 45 --run 'python3 -B oracle/replay.py'
```
