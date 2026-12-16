# Apple development host stamping

This is a partial port of exact-apple-stamp. [Coverage](coverage.csv) distinguishes implemented calls from the public interface below. Each module corresponds to the Rust module of the same name. Prefix K functions with `ast_`. Public fields and enum variants keep their Rust meanings in declaration order. Plan, manifest and source-map inputs are loans. Only the caller retains them across calls.

The CLI can vendor [shared/stamp_loans.lsrk](shared/stamp_loans.lsrk) alone. [EXPORTS.md](EXPORTS.md) specifies the stable layouts, lifetimes, tags and functions for decoded host packs, pins, SDKs, requests and errors. The standalone client exercises this interface independently of the mixed Rust adapter.

## Interface and ownership

| Rust surface | K counterpart | Owner |
|---|---|---|
| build.rs main | ast_generate, ast_sha | The driver reads both schemas and admission bytes. K indexes objects, checks Apple keys and annotations and writes the digest and tables. K supplies scoped annotation panic messages. Malformed JSON still lacks serde line and column diagnostics. |
| manifest_impact ManifestImpact, TOP_LEVEL_IMPACT, APP_KEY_IMPACT, HOST_PLATFORM_IMPACT, HOST_IOS_KEY_IMPACT, CORE_ADMISSION_DIGEST | ast_impact tags 1 through 6 in Rust order, AST_* constants | Immutable K tables. ast_impact_index, ast_annotation and ast_impact_encode supply unit variants to the Rust serde transport. Zero denotes an unknown key. |
| top_level, app_key, host_platform, host_ios_key | ast_impact scopes 0 through 3 | K lookup, caller borrows key |
| SdkTarget parse, as_str, part_name, artifact_target | AstSdkTarget, ast_sdk, ast_label, ast_stamp_sdk, ast_stamp_label | K selects tags and static bytes |
| Flavor as_str, StepPhase, StepEvent start and done | ast_label, ast_event | K chooses phase and optional fields. Clock and callback belong to driver. |
| StampError new, Display, Error | AstStampError, ast_error, ast_stamp_error, ast_stamp_error_display, ast_stamp_error_reason | K formats code and message and routes release failures. The caller lends the text. |
| clipboard_writer | ast_clipboard | Rust transports plan arities and Value tokens. K checks grants and handles deep Values iteratively. |
| gesture has_gesture, needs_gesture_bridge, presentation_style | ast_dataset with core-plan, ast_bridge, ast_presentation | K reduces node, handler and binding rows |
| vectors needed, bake | ast_needed, ast_choose, ast_product, ast_drawings, ast_credit | K handles templates, diagnostics, growth and catalogue assembly. Vendored K bakes plan tapes from Rust lower_plan. |
| fs_confined clean_relative, join_confined | ast_clean, ast_prefix | K owns path cursor, driver returns prefix metadata |
| read_no_follow, write_file_mode, copy_dir_confined, dir_bytes | ast_io, ast_walk, ast_sort, ast_sort_paths, ast_sizes, ast_io_kind, ast_io_label, ast_io_message | K directs no-follow operations and traversal, sorts indices, totals bytes and formats failures. Rust owns paths, handle stack and system calls. |
| host_manifest HOST_MANIFEST_SCHEMA_VERSION, HOST_MANIFEST_REL_PATH | ast_validate version 1 and ast_host_text field 16 | Rust retains the public constants |
| PlanFormatContract current, for_admitted_mask, admits_plan | ast_contract, ast_admit | K checks two u64 mask halves and optional digests, plan supplies table descriptors |
| current_kernel_schema_digest, sha256_hex, empty_surface_set | ast_hex, ast_sha | K formats digests. Rust creates the empty set. |
| SdkMetadata default_for, RequiredPrivacyApi | ast_host_text, category and reason spans | K defaults, caller loans strings |
| HostTemplate parse_style_column, supports_surface, has_ibex_runtime, free parse_style_column | ast_style, ast_surface | K matches template fields |
| HostPackManifest load_metadata_only, validate_schema_and_abi, select_template, load_and_verify, default_for | AstHostPackManifest, ast_stamp_manifest, ast_stamp_select, ast_validate, ast_template, ast_select, ast_verify_host, ast_host_text | K directs validation, template selection, pin, hash and ledger requests. Rust performs I/O, typed serde and record assembly. |
| HostPartPin, VerifiedHost | AstHostPartPin, ast_stamp_pin, ast_stamp_find_pin, verified template index and ledger | Caller owns pack, K sets unpinned flag |
| plist xml_escape, validate_bundle_id, validate_apple_version, minimum_os, sanitize_bundle_stem | ast_xml, ast_id, ast_version, ast_minimum, ast_stem | K validates and writes unpublished UTF-8 |
| AlternativeName, PlistOptions minimal, with_app_preferences, with_app_names, with_url_schemes, with_open_url_schemes | field spans, ast_preferences, ast_options, ast_category, ast_family, ast_names and ast_array | Rust projects manifest fields. K chooses category, device family, orientation and flags and writes fields in order. |
| BundleOverrides, EntitlementsOptions, render_info_plist, render_entitlements_plist, render_privacy_manifest | field spans, ast_info, ast_entitlements, ast_privacy | K merges entries and owns output cursor |
| collect_bundled_fonts, serialize_custom_font_stacks, derive_plan_grants | ast_fonts, ast_stacks, ast_grants | K orders grants, filters paths and writes stack JSON using core-link. Rust discovers fonts and supplies plan rows. |
| classify ClassifyRequest, DevelopmentHost, classify | borrowed request fields, ast_classify, ast_containment, ast_reason | Rust contract compiles. K checks module containment, emits manifest reasons and evaluates scan rows, style decisions and the final predicate. |
| NativeReason, ClassifiedHost, PlanClassification | reason tags and spans, selected host index, classification fields | Rust assembles native reasons, summary and digest and owns typed serde. K selects the host and evaluates supplied fields. |
| ancestor_nodes, vector_sites, authored_vector_sites | core-plan reexport, ast_sites with lowered or authored roots | K propagates membership across boundaries |
| has_heading, container_nodes, uikit_node_style, uikit_style_refusals, native_row_default | ast_heading, ast_carried, ast_row_default | K combines style predicates. Rust traverses containers and emits ordered refusals. |
| stamp StampRequest, stamp, stamp_with_signer, SignBundle | AstStampRequest, ast_stamp_request, ast_stamp_options, ast_stamp_request_valid, ast_step, sign request | K directs seven phases and cleanup using completions. Rust executes each request including clock, callback, signer and drop. |
| CohortStamp, StampedProduct, StampResult | ast_bundle, ast_vector_mode, ast_png, ast_charge, ast_resource | Rust assembles typed records and the ledger. K chooses bundle contents, PNG admission, resource keys and signing growth. |
| private publication Staged new, path, publish | ast_publication | K orders staging, lock, prior output inspection, permission copy and rename. Rust executes OS calls and decodes StampedProduct. |

Use u32 indices and u64 byte totals. K writers return an ordinary refusal or required capacity on a short loan. Discard unpublished storage after a trap. The staging directory remains private until the final rename. On refusal release it and keep the old publication.

## Checks

Run from this directory with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN or LASER_PIN, EXACT3_PIN and the pinned RUSTUP_TOOLCHAIN in the environment. Set RUST_TREE to the corresponding Exact3 checkout or source archive. Use a dedicated writable Cargo target directory. The driver owns ast_work and replaces its overlay. The original Rust tree stays unchanged. Cargo runs offline and locked. The overlay adds a generated local ABI crate to its own lockfile.

| Command | Scope |
|---|---|
| `./check.sh` | Build the native library. Check the independent K client and compare it to Rust. Reharvest and compare the pinned Rust vectors and trace. Run three-arm K tests, Lean, Wasm and 16 independent mutations. Test the adapter with the original stamp targets and the dependent Apple Tool text_styles target. Repeat the trace and vector comparison against the adapter. Compare generated inputs against Rust and require an observed failure when withholding each runtime route. Reject separate Rust-answer substitutions for every integrated module in the [audit response](AUDIT-RESPONSE.md). Write evidence.json in the scratch directory. |
| `./check.sh shared` | Copy the published file and its client into scratch. Run three-arm and Wasm tests and build the native library without Exact3. Write shared.json in scratch. |
| `./check.sh build` | Build K, emit the ABI and compile the generated bindings without reading Exact3. |
| `./check.sh portable` | Replay committed data and verify both targets without an Exact3 checkout. Write scratch evidence. |
| `./check.sh dependent` | Additionally run the full Apple Tool library test target in a fresh overlay. This takes several minutes and has two known failures here. |
| `./check.sh control` | Run those two failing tests on an unmodified copy of the pinned workspace. |
| `./check.sh bench` | Record seven optimized Rust and K lookup pairs in scratch baseline.json. |
| `AST_ONLY=gesture ./check.sh fault` | Replay the specified module under Wasm for kmutate. The unchanged module must pass first. |

The filesystem replay always includes a slash-normalization collision. It also checks raw non-UTF-8 names when the filesystem accepts them. Both harvests must report the same result. Only EILSEQ on creating the first such file skips that additional case. The optimized comparison feeds the original and adapted dir_bytes bodies identical logical file lengths on both sides of 2^64. This avoids requiring sparse files of that size. K sums modulo 2^64, matching the optimized Rust build.

The runtime inventory distinguishes callers of the same K function. In particular, a numeric serde visitor receives unsigned indices directly, including values above u32::MAX. The check compares these results separately from JSON names. The temporary Rust-answer build runs one substituted entry per process. Only that control build links the original library into the adapter. The mutation log preserves historical compiler pins and the check validates its [input fingerprints](oracle/mutation-inputs.json).

The output directory is `$CARGO_TARGET_DIR/ast_work`. The tracked evidence and baseline are snapshots of prior runs. The check leaves the checkout untouched. Every checkout run verifies the vendored base sources against the newest local published snapshot and compares the seven vector math files to base/libm. The isolated mutation copy has only the crate. It replays its own K and committed vectors. The host ABI rejects lengths over u32 before foreign calls. The comparison uses raw words for encoded fields and tests no floating-point NaN arithmetic.

The 15 top-level K files contain 1,914 lines excluding vendor. The independent shared K module adds 198 lines. The oracle has 4,779 lines of Rust, K, Python and JavaScript outside the adapter. The adapter has 1,760 lines of Rust and 288 lines of Python. The shell entry point has 30 lines. Counts exclude data files, generated ABI bindings, generated tests and scratch copies of upstream code. Scaffolding contributes no port coverage. Read [research.md](research.md) for limitations and failed checks.
