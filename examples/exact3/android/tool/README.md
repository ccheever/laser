# Android tool in K

This is an experimental interface plan. [Coverage](coverage.csv) distinguishes implemented functions from destinations. The Rust crate remains the reference. Run `RUST_TREE=/path/to/exact3 ./check.sh` with LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, CARGO_TARGET_DIR and LASER_CACHE_DIR exported. Use `./check.sh bench` for paired samples.

## Public interface and ownership

K names have the prefix `at_`. Public items in tool.rs include the reexports below. The executable has no public items.

| Rust item | K destination | Intended owner |
|---|---|---|
| Result<T> | status and result storage | K selects the first failure and diagnostic. Caller publishes only successful values. |
| Product::{Hello, Reference} | product tag 0 or 1 | K validates the product. |
| Product::package, Product::apk_name | product_text | K owns constant bytes and selects a view. |
| Sizes { apk, library, dex, resources, plan, signature, zip_overhead } | sizes, check_sizes | K accumulates u64 counters in field order and checks every ceiling. |
| preflight | sdk_step | K orders probes and consumes results. Host owns OS handles. |
| build | build_step | K owns stage and release transitions, product policy, component paths and charges. |
| GameSizes { apk, library, dex, resources, shaders[2], signature, zip_overhead } | game_sizes | K partitions bytes and orders shader slots. |
| build_game, build_game_with_key | game_step | K chooses key, checks aliasing and requests publication. The OS retains key material. |
| game_signer | signer | K accepts one distinct digest from certificate output. |
| verify_bundles | bundles_step | K requests the host bake command and handles its completion. |
| verify_game_apk | verify_game | K owns ZIP cursor, seen set, DEX names and SDK inspection order. |
| HybridVerifyOptions { apk, app_dir, package_override, world_override, unstripped_android, unstripped_surface, allow_cleartext, expect_dynamic_colours, expect_native_views } | options | K stores argument indices and flags, including unset and explicit absence. Caller retains argv. |
| parse_verify_hybrid_args | parse_args | K owns option order, replacement, conflict checks and refusal. |
| HybridSizes { apk, android_library, surface_library, dex, resources, plan, shaders, signature, zip_overhead } | hybrid_sizes | K owns u64 counters, media totals and entry budget. |
| verify_hybrid_apk | verify_hybrid | K owns expectation, archive scan and feature isolation. OS executes tool calls. |
| stage_android_native_views | stage_views | K owns provider maps, pins, routes, resources and generated text. Host runs Gradle and SDK commands. |
| WorldSpec { package, stem } | world_spec | K selects UTF-8 spans in input storage. |
| GeneratedWorldTable { spec, package_dir, manifest } | world_table | K chooses package and output paths. Host performs requested file operations. |
| world_stem | world_stem | K validates the Cargo name and chooses the stem. |
| parse_app_worlds | app_worlds | K owns the read decision, JSON and single-world rule. |
| generate_world_table | generate_world_table | K owns discovery order, templates and lockfile selection. |

The internal world_table module also declares TABLE_PACKAGE and parse_worlds_value (K table_package and worlds_value). Its AppWorld declaration is output text. The test-only delivery fixture owns a temporary directory and a test key.

Inputs are borrowed synchronously. Indices are u32 and byte counts are u64. Text must pass UTF-8 validation. OS paths may contain arbitrary bytes. The host retains any backing storage across pending requests. An operation consumes its own completion once. On trap discard unpublished output, treat work as unknown and never retry an already published effect implicitly. See LLP 0041, Parallel handoff, and LLP 0041.004, Why reopen this.

## Measurement plan

Measure world stem validation and extraction on a mixed corpus of actual names, whitespace, invalid names and prefix boundaries. Compare optimized Rust and native K on identical strings with owned success strings and formatted refusals, alternating pair order. Retain raw elapsed nanoseconds and peak process RSS. This is a diagnostic baseline only.

## Running boundary

The world name adapter returns a String or formats the selected error. K returns the span as two 32-bit halves or a reversed range for invalid package, empty stem or invalid UTF-8. Test inputs come from the Rust source at the pin. The public oracle links Cargo's unmodified library. `./check.sh mutant` runs only the K replay against committed vectors, for use by kmutate. See [research](research.md) for the scope and baseline.

Scaffolding at the first checkpoint comprises 122 lines of Rust oracle, 14 lines of Rust adapter, 156 lines of Python and 13 lines of JS. Generated ABI bindings are build output.
