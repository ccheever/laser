# Android tool in K

**Partial experiment.** [Coverage](coverage.csv) tracks all 34 Rust files. Seventeen source rows reach differential replay. Activity compilation, Gradle resolution and the signed test fixture have whole-file K counterparts. APK verification is partial: its text checks still panic in the adapter on text of 4 GiB or more. The module registration file and all 16 Rust test rows have no whole-file replay credit. [Evidence](evidence.json) separates differential results from the mixed integration. The unmodified reference fails one scheduling assertion and the workspace has no dependent crate. Rung 3 remains open.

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
* K borrows caller arrays. The caller drops them after the call or keeps backing storage across a pending effect. Working arrays may be dirty on failure. Treat only the status, associated error details and explicitly reported output prefix as published. Validated string offsets refer to the documented input or output buffer. A u32 length limit applies to each slice. APK measurement is exempt: past 4 GiB the adapter lends K the payload below the central directory and the directory itself, both bounded by ZIP32 offsets, and K measures them (`at_footer`, `at_measure_parts`). Text checks (`attribute`, `launchable`, `native_extraction`, `no_driver`, `exports`) on text of 4 GiB or more still panic where Rust answers; `coverage.csv` names this remainder and keeps `verify.rs` partial.

## Reproduce

Export LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, CARGO_TARGET_DIR, LASER_CACHE_DIR, RUSTUP_TOOLCHAIN and RUST_TREE. Use a fresh target directory, the pinned Rust tree, its offline Cargo cache, Python 3.9 or newer, Node, Clang and the system archiver. Run from this directory. Do not run two Cargo comparisons sharing a target directory concurrently.

| Command | Scope |
|---|---|
| `./check.sh` | Build the native ABI with Lean, compare the linked Rust oracle and private helpers to committed vectors, run all three K builds and wasm32, seed faults, run original and mixed Cargo suites and write evidence.json. |
| `./check.sh build` | Build K with Lean and generated ABI without reading a Rust tree. RUST_TREE may be unset. |
| `./check.sh local` | Replay committed cases under laser test. |
| `./check.sh mutant` | Isolated replay suitable for kmutate in a copy of the crate. |
| `./check.sh compare` | Check both native Rust oracles against K and the committed vectors. Print the measured generator counts. |
| `./check.sh wiring` | Stage the mixed crate, run the unmodified Cargo suite with each K entry traced, require every K entry the staged adapter names to be called or listed in `oracle/rung3-unreached.tsv`, and require the suite to fail when each called entry alone is skipped (returning the default, then all ones). Skips are recorded in a file, so calls in CLI children count. The full command runs this after the mixed suite. |
| `./check.sh controls` | Run the native controls in isolation: early returns, a per-edge skip of each K call named in `oracle/adapter-calls.tsv`, and for each adapted function whose Rust original is reachable, a build in which that function calls K and then returns the unmodified Rust answer (`AT_RUST`). Every control must fail the comparison. The full command also runs these after the original million-input comparisons. |
| `./check.sh overflow` | Rebuild the Rust oracle with overflow checks on in the verbatim bodies, and again with them off in the crate as well, and require the committed answers and the same generator counts from both. Writes oracle/overflow.json. |
| `./check.sh bench` | Print raw paired world-stem samples and record elapsed nanoseconds and process peak RSS in oracle/bench.json. |
| `./check.sh sdk` | After the full check, run the normally ignored tests that need only the SDK and a JDK (two aapt2 library tests and the Reference APK build with module manifests) in both recorded binaries, trace the K entries they reach in the staged binaries, and require each listed unreached entry they reach to fail them when skipped. Requires ANDROID_HOME with build-tools 37.0.0 and platform 36 and JAVA_HOME with javap and javac. Writes oracle/sdk.json. |

The full command's exit status is its verdict. It exits 0 only when every K stage passed and the mixed Cargo suite failed the same tests by name as the stock suite, ran the same test binaries and passed as many. Otherwise it exits 1, and `evidence.json` records `verdict`. At the pin both suites fail `probe_schedule::ignored_probes_are_scheduled`. The loop definition appends feature flags to a command the Rust fixture expects to end immediately after its package name. Raw logs stay under CARGO_TARGET_DIR/android-tool. No check edits a test to accommodate this failure.

The public oracle links the original Cargo library. Private comparisons compile extracted bodies and test constructors with increased visibility in scratch. The overlay preserves test files and replaces selected implementations at run time. See [research](research.md) for limitations, the [paired samples](oracle/bench.json) and the [surviving mutations](mutation-survivors.tsv).

## Mutation sweep

Every implementation file is swept with no sample limit: `kmutate FILE --root . --max 100000 --timeout 120 --run 'python3 -B oracle/sample.py GROUP'` in a frozen copy of this directory. The driver joins the K in the copy with the committed vectors and K tests, builds Lean-checked wasm32 and runs every test with Node. Groups: `verify`, `manifest` and `symbols` for those files, `gradle` for `native_views/gradle.lsrk`, `fixture` for `delivery_fixture.lsrk`, and the file stem for every other file. Reports are in [oracle/mutations/sweep](oracle/mutations/sweep/). Its `MANIFEST.tsv` gives each file's group, the compiler pin it ran on and a digest of its inputs (`oracle/sweephash.py FILE GROUP`: the joined program, the K file, the driver and every vendored file). A recorded result counts only while the digest and pin match. On `3214567e`, the 20 files seeded 5,032 mutants: 4,852 were refused, none timed out and 180 survived. Each survivor has one row in [mutation-survivors.tsv](mutation-survivors.tsv), keyed by kmutate's line, `was` and `became`, saying why the changed program gives the same answers. No row lacks a survivor.

The committed corpus includes table vectors. Each record holds Rust's full answer: status, numbers and names. One K test replays a chunk of records, decoded by the `tv_*` helpers in `oracle/tables.lsrk`. The tables cover a fixture APK and ELF with each byte near a ZIP or ELF structure flipped twelve ways, and the aapt2 tree, badging dump, apksigner report and symbol listings with snippets inserted at every offset (`oracle/zip.rs`, `oracle/texts.rs`, `oracle/verify.lsrk`). Further tables cover DEX files and descriptors (`oracle/dex.rs`, `oracle/dex_table.lsrk`), crafted game archives and shader bundles (`oracle/game_cases.rs`, `oracle/game_table.lsrk`), hybrid names and vector records (`oracle/hybrid_table.lsrk`). K ABI refusals that the adapter never triggers are tested in `oracle/abi_edges.lsrk`.

The 1,742 local K implementation lines exclude all 469 vendored sources. The harness adds 4,192 Rust lines, 865 Python lines, 1,156 K test lines, 13 JavaScript lines and seven shell lines. Adapter scaffolding adds 1,144 Rust lines and 285 Python lines (`oracle/adapter/` and `oracle/overlay.py`). Generated code stays in the configured scratch directory.
