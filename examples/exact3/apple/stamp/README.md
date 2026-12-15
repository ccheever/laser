# Apple development host stamping

This experiment targets exact-apple-stamp. [Coverage](coverage.csv) distinguishes implemented calls from the interface plan below. Each module corresponds to the Rust module of the same name. Prefix K functions with `ast_`. Public fields and enum variants keep their Rust meanings in declaration order. Plan, manifest and source-map inputs are loans. Only the caller retains them across calls.

## Interface and ownership plan

| Rust surface | K counterpart | Owner |
|---|---|---|
| build.rs main | ast_schema, ast_sha | Build driver reads both schemas and admission bytes. K checks annotations and produces the table and digest. |
| manifest_impact ManifestImpact, TOP_LEVEL_IMPACT, APP_KEY_IMPACT, HOST_PLATFORM_IMPACT, HOST_IOS_KEY_IMPACT, CORE_ADMISSION_DIGEST | ast_impact tags 1 through 6 in Rust order, AST_* constants | Immutable K snapshot. Zero denotes an unknown key. |
| top_level, app_key, host_platform, host_ios_key | ast_impact scopes 0 through 3 | K lookup, caller borrows key |
| SdkTarget parse, as_str, part_name, artifact_target | ast_sdk, ast_label | K selects tags and static bytes |
| Flavor as_str, StepPhase, StepEvent start and done | ast_label, ast_event | K chooses phase and optional fields. Clock and callback belong to driver. |
| StampError new, Display, Error | ast_error | K selects refusal, caller owns returned message |
| clipboard_writer | core-link reexport | core-link |
| gesture has_gesture, needs_gesture_bridge, presentation_style | core-plan reexport, ast_bridge, ast_presentation | K reduces node, handler and binding rows |
| vectors needed, bake | ast_needed, ast_catalogue | K indexes template names, rejects conflicts and frames vector records. Vector owns lowering. |
| fs_confined clean_relative, join_confined | ast_clean, ast_component | K owns path cursor, driver returns prefix metadata |
| read_no_follow, write_file_mode, copy_dir_confined, dir_bytes | ast_read, ast_write, ast_copy, ast_sizes | K requests file operations. Host owns handles and OS errors. |
| host_manifest HOST_MANIFEST_SCHEMA_VERSION, HOST_MANIFEST_REL_PATH | AST_SCHEMA_VERSION, AST_MANIFEST | Immutable bytes |
| PlanFormatContract current, for_admitted_mask, admits_plan | ast_contract, ast_admit | K checks two u64 mask halves and optional digests, plan supplies table descriptors |
| current_kernel_schema_digest, sha256_hex, empty_surface_set | ast_kernel, ast_sha, ast_surface | K formats digests and initializes surface |
| SdkMetadata default_for, RequiredPrivacyApi | ast_metadata, category and reason spans | K defaults, caller loans strings |
| HostTemplate parse_style_column, supports_surface, has_ibex_runtime, free parse_style_column | ast_style, ast_supports, ast_ibex | K matches template fields |
| HostPackManifest load_metadata_only, validate_schema_and_abi, select_template, load_and_verify, default_for | ast_load, ast_validate, ast_select, ast_verify, ast_default | K validates before returning selected index. Host reads files. |
| HostPartPin, VerifiedHost | pin spans, verified template index and ledger | Caller owns pack, K sets unpinned flag |
| plist xml_escape, validate_bundle_id, validate_apple_version, minimum_os, sanitize_bundle_stem | ast_xml, ast_id, ast_version, ast_minimum, ast_stem | K validates and writes unpublished UTF-8 |
| AlternativeName, PlistOptions minimal, with_app_preferences, with_app_names, with_url_schemes, with_open_url_schemes | field spans, ast_minimal, ast_preferences, ast_names, ast_schemes, ast_query | K chooses defaults and first occurrence order |
| BundleOverrides, EntitlementsOptions, render_info_plist, render_entitlements_plist, render_privacy_manifest | field spans, ast_info, ast_entitlements, ast_privacy | K merges entries and owns output cursor |
| collect_bundled_fonts, serialize_custom_font_stacks, derive_plan_grants | ast_fonts, core-link delegation, ast_grants | K filters and orders grants and font paths. Host lists directories. |
| classify ClassifyRequest, DevelopmentHost, classify | borrowed request fields, ast_classify | Contract owns compilation. K owns refusal decisions. |
| NativeReason, ClassifiedHost, PlanClassification | reason tags and spans, selected host index, classification fields | K orders reasons before deciding stampability |
| ancestor_nodes, vector_sites, authored_vector_sites | core-plan reexport, ast_sites with lowered or authored roots | K propagates membership across boundaries |
| has_heading, container_nodes, uikit_node_style, uikit_style_refusals, native_row_default | ast_heading, ast_containers, ast_carried, ast_refusals, ast_row_default | K owns style policy and ordered refusal list |
| stamp StampRequest, stamp, stamp_with_signer, SignBundle | borrowed request fields, ast_step, sign request | K advances after completion. Driver executes callbacks and retains staging handle. |
| CohortStamp, StampedProduct, StampResult | ast_cohort, ast_product, ast_result | K selects outputs and computes resource charges, caller retains published result |
| private publication Staged new, path, publish | ast_publish | K decides prior output admission and rename mode. OS owns lock and atomic rename. |

Use u32 indices and u64 byte totals. K writers return an ordinary refusal or required capacity on a short loan. Discard unpublished storage after a trap. The staging directory remains private until the final rename. On refusal release it and keep the old publication.

## Checks

Run `./check.sh` with the port environment and RUST_TREE pointing at the pinned Exact3 source. Run `./check.sh bench` for alternating pairs of optimized manifest lookups, comparing identical answers and reporting elapsed time and process peak RSS. Timing is descriptive. Shipping Rust remains in place.

The manifest slice has 141 lines of Rust oracle and 62 lines of adapter Rust plus the 42-line overlay script. The scaffolding is excluded from coverage. The portable replay uses committed vectors, while the default check also links the Rust crate and compares freshly harvested answers.
