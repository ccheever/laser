# Apple development host stamping

This is a partial port of exact-apple-stamp. [Coverage](coverage.csv) distinguishes implemented calls from the public interface below. Each module corresponds to the Rust module of the same name. Prefix K functions with `ast_`. Public fields and enum variants keep their Rust meanings in declaration order. Plan, manifest and source-map inputs are loans. Only the caller retains them across calls.

## Interface and ownership

| Rust surface | K counterpart | Owner |
|---|---|---|
| build.rs main | ast_schema, ast_sha | Build driver reads both schemas and admission bytes. K validates the pinned tables and computes the digest. Regenerating other schemas remains open. |
| manifest_impact ManifestImpact, TOP_LEVEL_IMPACT, APP_KEY_IMPACT, HOST_PLATFORM_IMPACT, HOST_IOS_KEY_IMPACT, CORE_ADMISSION_DIGEST | ast_impact tags 1 through 6 in Rust order, AST_* constants | Immutable K snapshot. Zero denotes an unknown key. |
| top_level, app_key, host_platform, host_ios_key | ast_impact scopes 0 through 3 | K lookup, caller borrows key |
| SdkTarget parse, as_str, part_name, artifact_target | ast_sdk, ast_label | K selects tags and static bytes |
| Flavor as_str, StepPhase, StepEvent start and done | ast_label, ast_event | K chooses phase and optional fields. Clock and callback belong to driver. |
| StampError new, Display, Error | ast_error | K formats code and message. The Rust caller owns the error record. |
| clipboard_writer | core-link reexport | core-link |
| gesture has_gesture, needs_gesture_bridge, presentation_style | ast_dataset with core-plan, ast_bridge, ast_presentation | K reduces node, handler and binding rows |
| vectors needed, bake | ast_needed, ast_choose, ast_bake, ast_catalogue | K indexes template names, rejects conflicts and frames vector records. Vendored vector K lowers templates. The upstream Rust baker supplies the plan-site prefix. |
| fs_confined clean_relative, join_confined | ast_clean, ast_component | K owns path cursor, driver returns prefix metadata |
| read_no_follow, write_file_mode, copy_dir_confined, dir_bytes | ast_read, ast_write, ast_copy, ast_sizes | K chooses operation policy and sums bytes. Rust walks directories, sorts entries and owns handles. |
| host_manifest HOST_MANIFEST_SCHEMA_VERSION, HOST_MANIFEST_REL_PATH | ast_validate version 1 and ast_host_text field 16 | Rust retains the public constants |
| PlanFormatContract current, for_admitted_mask, admits_plan | ast_contract, ast_admit | K checks two u64 mask halves and optional digests, plan supplies table descriptors |
| current_kernel_schema_digest, sha256_hex, empty_surface_set | ast_hex, ast_sha | K formats digests. Rust creates the empty set. |
| SdkMetadata default_for, RequiredPrivacyApi | ast_host_text, category and reason spans | K defaults, caller loans strings |
| HostTemplate parse_style_column, supports_surface, has_ibex_runtime, free parse_style_column | ast_style, ast_surface | K matches template fields |
| HostPackManifest load_metadata_only, validate_schema_and_abi, select_template, load_and_verify, default_for | ast_validate, ast_template, ast_select, ast_commit, ast_host_text | K validates before returning selected index. Rust deserializes and assembles records and reads files. |
| HostPartPin, VerifiedHost | pin spans, verified template index and ledger | Caller owns pack, K sets unpinned flag |
| plist xml_escape, validate_bundle_id, validate_apple_version, minimum_os, sanitize_bundle_stem | ast_xml, ast_id, ast_version, ast_minimum, ast_stem | K validates and writes unpublished UTF-8 |
| AlternativeName, PlistOptions minimal, with_app_preferences, with_app_names, with_url_schemes, with_open_url_schemes | field spans, ast_preferences, ast_names and ast_array | Rust extracts names, schemes and defaults. K chooses orientation and emits fields in order. |
| BundleOverrides, EntitlementsOptions, render_info_plist, render_entitlements_plist, render_privacy_manifest | field spans, ast_info, ast_entitlements, ast_privacy | K merges entries and owns output cursor |
| collect_bundled_fonts, serialize_custom_font_stacks, derive_plan_grants | ast_fonts, core-link delegation, ast_grants | K orders grants and filters paths. Rust discovers and sorts fonts. |
| classify ClassifyRequest, DevelopmentHost, classify | borrowed request fields, ast_classify | Contract compiles. K checks manifest keys, scan rows, selected style decisions and the final predicate. |
| NativeReason, ClassifiedHost, PlanClassification | reason tags and spans, selected host index, classification fields | Rust assembles reasons, summary and digest. K selects the host and evaluates supplied fields. |
| ancestor_nodes, vector_sites, authored_vector_sites | core-plan reexport, ast_sites with lowered or authored roots | K propagates membership across boundaries |
| has_heading, container_nodes, uikit_node_style, uikit_style_refusals, native_row_default | ast_heading, ast_carried, ast_row_default | K combines style predicates. Rust traverses containers and emits ordered refusals. |
| stamp StampRequest, stamp, stamp_with_signer, SignBundle | borrowed request fields, ast_step, sign request | K selects the signing and publication transitions. Rust drives the stages, callbacks and cleanup. |
| CohortStamp, StampedProduct, StampResult | ast_vector_mode, ast_png, ast_charge | Rust assembles records and the ledger. K chooses vector fallback, PNG admission and signing growth. |
| private publication Staged new, path, publish | ast_publish | K decides prior output admission and rename mode. OS owns lock and atomic rename. |

Use u32 indices and u64 byte totals. K writers return an ordinary refusal or required capacity on a short loan. Discard unpublished storage after a trap. The staging directory remains private until the final rename. On refusal release it and keep the old publication.

## Checks

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN or LASER_PIN, EXACT3_PIN and the pinned RUSTUP_TOOLCHAIN in the environment. Set RUST_TREE to the corresponding Exact3 checkout or source archive. Use a dedicated writable Cargo target directory. The driver owns ast_work and replaces its overlay. The original Rust tree stays unchanged. Cargo runs offline and locked. The overlay adds a generated local ABI crate to its own lockfile.

| Command | Scope |
|---|---|
| `./check.sh` | Build the native library. Reharvest and compare the pinned Rust vectors and trace. Run three-arm K tests, Lean, Wasm and 13 independent mutations. Test the adapter with the original stamp targets and the dependent Apple Tool text_styles target. Repeat the trace and vector comparison against the adapter. Write evidence.json. |
| `./check.sh build` | Build K, emit the ABI and compile the generated bindings without reading Exact3. |
| `./check.sh portable` | Replay committed data and verify both targets without an Exact3 checkout. Write scratch evidence. |
| `./check.sh dependent` | Additionally run the full Apple Tool library test target in a fresh overlay. This takes several minutes and has two known failures here. |
| `./check.sh control` | Run those two failing tests on an unmodified copy of the pinned workspace. |
| `./check.sh bench` | Record seven optimized Rust and K lookup pairs in baseline.json. |
| `AST_ONLY=gesture ./check.sh fault` | Replay the specified module under Wasm for kmutate. The unchanged module must pass first. |

The 1,198 lines in the top-level K files exclude the vendor tree. The oracle has 1,863 lines of harness, probes and runner code outside the adapter. The adapter has 899 lines of Rust and a 202-line overlay script. The shell entry point has 16 lines. Counts exclude vectors, generated ABI bindings, generated tests and scratch copies of upstream code. Scaffolding contributes no port coverage. Read [research.md](research.md) for the ownership limits and additional failed checks.
