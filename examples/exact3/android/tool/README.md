# Android tool in K

**Partial experiment.** [Coverage](coverage.csv) tracks all 34 Rust files. Seventeen source rows reach differential replay. Activity compilation, Gradle resolution, the signed test fixture and APK verification have whole-file K counterparts. The module registration file and all 16 Rust test rows have no whole-file replay credit. [Evidence](evidence.json) separates differential results from the mixed integration. The unmodified reference fails one scheduling assertion and the workspace has no dependent crate. Rung 3 remains open.

## Public interface and ownership

The table maps the planned interface. K names omit the prefix `at_`. See the per-file notes for what actually runs. Public items in tool.rs include the reexports below. The executable has no public items.

| Rust item | K destination | Intended owner |
|---|---|---|
| Result<T> | status and result storage | K selects the first failure and diagnostic. Caller publishes only successful values. |
| Product::{Hello, Reference} | product tag 0 or 1 | K validates the product. |
| Product::package, Product::apk_name | product_text | K owns constant bytes and selects a view. |
| Sizes { apk, library, dex, resources, plan, signature, zip_overhead } | sizes, check_sizes | K accumulates u64 counters in field order and checks every ceiling. |
| preflight | preflight | K orders probes and consumes results. Host owns OS handles. |
| build | build_step | K owns stage and release transitions, product policy, component paths and charges. |
| GameSizes { apk, library, dex, resources, shaders[2], signature, zip_overhead } | game | K partitions bytes and orders shader slots. |
| build_game, build_game_with_key | game_step | K chooses key, checks aliasing and requests publication. The OS retains key material. |
| game_signer | signer | K accepts one distinct digest from certificate output. |
| verify_bundles | bundles_step | K requests the host bake command and handles its completion. |
| verify_game_apk | game and SDK checks | K owns ZIP cursor, seen set, DEX names and SDK inspection order. |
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

## What runs

* K validates app world declarations, returns byte spans for names and preserves the last value of duplicate JSON keys. Rust owns files, workspace discovery, Cargo generation, materialized strings and diagnostic rendering.
* K parses ZIP32 and ELF structures, counts Hello, Reference and game payloads, validates game bundles, decodes DEX classes and checks the single-file class set. K selects the first failure. The runtime adapter reconstructs Rust views from the reported offsets. Hybrid still uses a Rust set across DEX files.
* K orders APK inspection, chooses all inspection arguments, checks Android manifest attributes and signing reports, sorts export diagnostics and implements selected symbol policies and vector record aliases. Rust retains the full hybrid scan, decoded plan, IBC verification, canonical bake, external tools and portions of the diagnostics.
* K selects build stages, SDK and Gradle probes, delivery requests, product text and command dispatch. It generates the base Activity and manifest, invokes the vendored manifest merger, reads ledger tables, checks ceilings, digests provider bytes, quotes Kotlin literals and checks certain resource and pin rules. Rust retains the host handles, temporary directory lifetime, subprocesses, bootstrap verification, receipt storage and provider graph. Embedded Python still inspects archives.
* The test fixture uses the shared experimental Ed25519 signer on the public seed in the original tests. It constructs the signed root and escaped bootstrap document in K. The signer is variable-time and restricted to public test inputs. Production bootstrap verification is still Rust.
* K borrows caller arrays. The caller drops them after the call or keeps backing storage across a pending effect. Working arrays may be dirty on failure. Treat only the status, associated error details and explicitly reported output prefix as published. Validated string offsets refer to the documented input or output buffer. A u32 length limit applies to each slice. Oversized or exhausted inputs have no end-to-end compatibility claim.

## Reproduce

Export LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, CARGO_TARGET_DIR, LASER_CACHE_DIR, RUSTUP_TOOLCHAIN and RUST_TREE. Use a fresh target directory, the pinned Rust tree, its offline Cargo cache, Python 3.9 or newer, Node, Clang and the system archiver. Run from this directory. Do not run two Cargo comparisons sharing a target directory concurrently.

| Command | Scope |
|---|---|
| `./check.sh` | Build the native ABI with Lean, compare the linked Rust oracle and private helpers to committed vectors, run all three K builds and wasm32, seed faults, run original and mixed Cargo suites and write evidence.json. |
| `./check.sh build` | Build K with Lean and generated ABI without reading a Rust tree. RUST_TREE may be unset. |
| `./check.sh local` | Replay committed cases under laser test. |
| `./check.sh mutant` | Isolated replay suitable for kmutate in a copy of the crate. |
| `./check.sh compare` | Check both native Rust oracles against K and the committed vectors. Print the measured generator counts. |
| `./check.sh controls` | Run the extra native early-return checks in isolation. The full command also runs these after the original million-input comparisons. |
| `./check.sh bench` | Print raw paired world-stem samples and record elapsed nanoseconds and process peak RSS in oracle/bench.json. |
| `./check.sh sdk` | After the full check, run the two normally ignored aapt2 library tests in both recorded binaries. Requires ANDROID_HOME with build-tools 37.0.0 and platform 36 and JAVA_HOME with javap and javac. Writes oracle/sdk.json. |

The full command exits 1 after recording the two failing Cargo runs. Both hit `probe_schedule::ignored_probes_are_scheduled`. The loop definition appends feature flags to a command the Rust fixture expects to end immediately after its package name. Raw logs stay under CARGO_TARGET_DIR/android-tool. No check edits a test to accommodate this failure.

The public oracle links the original Cargo library. Private comparisons compile extracted bodies and test constructors with increased visibility in scratch. The overlay preserves test files and replaces selected implementations at run time. See [research](research.md) for limitations, the [paired samples](oracle/bench.json) and the [surviving mutations](mutation-survivors.tsv).

## Focused mutation checks

For each row in the table use `kmutate FILE --root . --run 'python3 -B oracle/sample.py GROUP'`. Run inside the same environment as the full check. The driver reads the joined program and committed inputs in the copy, builds a Lean-checked Wasm module and runs the tests with Node. The signed fixture also probes the last byte needed for the JSON suffix. The archived reports are under [oracle/mutations/full](oracle/mutations/full/).

| FILE | GROUP |
|---|---|
| activity.lsrk | activity |
| native_views/gradle.lsrk | gradle |
| delivery_fixture.lsrk | fixture |
| verify.lsrk | verify |
| manifest.lsrk | manifest |
| symbols.lsrk | symbols |
| tool.lsrk | tool |

The 1,691 local K implementation lines exclude all 469 vendored sources. The harness adds 2,252 Rust lines, 553 Python lines, 350 K test lines, 13 JavaScript lines and seven shell lines. Adapter scaffolding adds 1,058 Rust lines and 176 Python lines. Generated code stays in the configured scratch directory.
