# exact-apple-tool in Laser K

This is the interface plan for the pinned Apple SDK tool. The [writer
plan](PLAN.md) assigns publication and release. The [aggregate ledger](aggregate.csv) combines the [control rows](controls/coverage.csv)
with each writer's coverage and marks unclaimed paths untouched. An entry in the table
reserves a name. Shipping code, host calls, application compilation and
simulator operation stay with the Rust reference until the corresponding
group supplies and verifies its replacement.

The [catalogue interface](catalogue/README.md) covers all eight store, archive, audit and test paths.

The [lead navigation checks](lead_navigation/README.md) cover controller and sheet
requests, phase walks, scrolling, tabs and capture. Use
`./lead_navigation/check.sh` for the fresh Rust comparison,
`./lead_navigation/check.sh build` to replay saved inputs and
`./lead_navigation/check.sh bench` for the Swift extraction pairs.
To test the joined library, run `./check.sh targets` with its own
`AT_WORK`. Set `AT_TARGETS` to that directory and use a separate
`AT_WORK` for `./lead_navigation/check.sh integrate`. The integration
command preserves both ratchet failures and returns a failure status.

The independent [navigation group](navigation/README.md) retains its own
test projections and coverage. The aggregate uses the stronger of the
two results for each path.

## Running the joined check

`./check.sh build` produces only the native and Wasm32 Lean builds.
See PLAN.md for the test and integration modes.

The native and Wasm graphs include every landed implementation in
manifest order. The [store adoption check](joined-store-lifecycle.json)
covers 12 groups with 341 sources, five Wasm calls and seven scoped
Rust filters. See REPORT.md for subsequent checks, the Swift ceiling
and failures in standalone group runners. The joined source normalizes pairs
of leading spaces to tabs in scratch. The original imports, vendor files
and the shared record layout stay with their owners. New group failures
stay nonzero. When the group writes fresh integration evidence the
aggregate keeps the failing commands, counts and diagnostic text.

The controls group implements all items in control_hooks.rs and
gesture_hooks.rs. The caller lends a destination and a u32 start offset.
K selects fragments, checks the whole end before the first store and
returns that end. A negative end requests a retry with enough space.
The gesture scan accepts the discriminant column of a validated plan.
A K caller can also borrow the plan lane's private tables via
the join in oracle/plan.py. Both APIs work on native and Wasm.

The [selection group](selection/README.md) implements editor, inset,
handler, literal, property, native view, image, input, scroll and required
link queries against validated plan columns. K checks accessibility roles,
state properties, native style groups, text styles and border widths.
The same archive selects hidden containers, inline paragraphs, alerts,
prompt adoption, header search, pinned headers, viewport preferences, fold geometry and
SDUI. The style iterator yields original code ranges and strings.
The clock, app source and press queries consume the core-plan bytecode
projection. K validates whole plans, filters app sources and computes all
eleven ordinary link decisions from bytes. It renders plan diagnostics.
K also groups unpresented UIKit kinds and writes the full
refusal text and site lists. K excludes accepted SVG subtrees before
it returns ordered Tier 2 promotion records. Admission excludes every
authored SVG subtree and tracks conflicts above and below text promotions. It checks translations,
scale, pan listeners and gesture datasets for the box transform gate.
K also distinguishes competing pans by product, checks reorder and drag
bindings and recognizes the six gesture styles.
K groups events by site and reports invalid height and transform handles.
The native catalogue query includes tab routes, padding, text
selection, gradients, foreground blur, press haptics and authored hints.
K applies the stamp and core-plan predicates to each UIKit style and
writes the complete ordered product-specific refusal list. K resolves theme declarations,
Web metrics, presentation policies and foreground filters. K computes
UIKit catalogue flags from the scene lists and kernel schema. K selects
SVG roots using the vector and SVG providers and publishes the
accepted root IDs. K emits the C and Swift registries for both
ordinary plans and origin envelopes. K also decides control gates,
drawer manifest requests and Canvas colour refusals. It decodes the worker's
JSON roster, preserving name bytes, order and counts. Given a roster or
worker error, K selects the ordered drawers, per-site refusals, single
refusal and GPU warnings. K orders worker requests and chooses between
an explicit target, the hourly environment override and the default.
The live adapter follows the K fetch requests and final error selection.
Rust still provides the detailed error suffix for malformed worker JSON. The ordered row
selector and registry emitter publish the C header and Swift body. The Rust adapter projects storage and calls the K archive
at run time. The K functions retain no storage between calls.

Use the pinned LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and Rust
toolchain, with RUST_TREE pointing at Exact3 and CARGO_TARGET_DIR and
LASER_CACHE_DIR pointing at scratch. The default scratch subdirectory
is at_controls. AT_WORK may name a separate, dedicated scratch directory.
The harness replaces only its private copy of the reference.
It checks vendored base files against the published snapshots. For a
standalone copy set AT_BASE_SNAPSHOTS to the directory containing the
numbered releases. All five files currently match 006. Cargo runs
offline and locked. For a nested macOS build, set AT_TEST_TMPDIR to a
short writable path for the dependent's Unix socket fixture. It defaults
to the lane scratch directory when configured. The checks also need Python 3, Node and kmutate.

| Command | What it checks |
| --- | --- |
| ./check.sh catalogue-tests | Runs all catalogue library, publication and hourly tests on stock Rust and the joined library in separate private macOS workspaces. |
| ./check.sh targets | Verifies the shared record and recipe cases and builds and exercises the native and Wasm graph without launching the separate group suites. Writes joined-targets.json under AT_WORK. |
| ./check.sh build | Verifies record imports, joins all landed groups in manifest order, invokes each group's build and runs the controls, selection and catalogue native and Wasm replays with Lean. |
| ./check.sh joined | Rebuilds the native archive and shared records, reruns the controls, selection and catalogue replays, runs the other landed checkers and tests the joined adapters. Writes joined-merge.json under AT_WORK. |
| ./check.sh | Runs the landed checkers, including [controls](controls/evidence.json) and the bounded [selection](selection/evidence.json) verify suite in private copies. It retains the supplemental [hook comparison](evidence.json), verifies run-time adapter calls and runs Apple tool and macOS library tests on the [joined archive](joined.json). |
| ./check.sh integrate | Adds the broader controls-overlay Apple tool library run, with the PID 1 test excluded. On macOS it also runs date_picker, exact-session-ios library tests and the full default exact-macos suite. Writes integration.json and exits nonzero on a failing suite. |
| ./check.sh bench | Prints raw alternating pairs and summary statistics for the gesture predicate. |

For a local incremental `./check.sh targets`, set `AT_PREVIOUS_TARGETS` to
the previous successful targets run’s separate `AT_WORK` directory. A
matching standalone native test report is checked again for its digest,
file, three arms, count and outcomes. Changing the compiler, checker,
driver, platform, relevant build settings, K sources or tests requires a
fresh run. Each interface result records `native_reused`. All Wasm tests,
record checks, vector probes and both joined builds always run again.
Omit the variable for a fresh targets check. Other modes and mutation
sweeps ignore it.

Only the constant C header comes from a build-time call to K. The
runtime Rust adapter copies the event column of a borrowed plan and
lends a temporary output buffer, then appends the exact UTF-8 result
to the caller's String. It makes no control, text or event choices.
The original Rust test in control_hooks.rs remains byte-identical in
the scratch overlay. The second overlay also replaces the
individual queries listed in the selection adapter, preserving the
surrounding original code and every Rust test body. The origin adapter
passes the immutable envelope to K for account and collection admission,
clock selection, link decisions and complete C and Swift registration.
For typed calls the caller retains its plan. K emits the exact opener,
link, argument and style spellings. The adapter interns these bytes for
the Rust reference lifetimes.

The top-level oracle has 301 Rust reference lines, 69 Rust adapter lines
and 3,088 Python, shell and JavaScript lines. The controls oracle has
668, 42 and 952 respectively. The selection oracle has 3,856, 1,602 and
4,714. Catalogue has 1,859, 2,662 and 6,786. These counts include adapter
tools and exclude vectors, evidence and generated bindings.
The vendored core-plan table adapter adds 216 upstream Rust lines.
Generated ABI bindings and compiled products stay in scratch. See
[research.md](research.md) and [selection observations](selection/research.md)
for the coverage boundary and failed checks.

## Public interface and owners

Each section is named by its defining Rust file. Reexports, including
renames, denote the same operation and owner. Modules organize functions
and have no runtime state. The table includes public items of private
submodules to make the internal boundaries explicit. Field lists use
declaration order, with `out` spelled `output` in K. See [the single
types file](types.lsrk) for field widths and variant tags. A receiver
borrows its owner's state for a query. Returning an owned result
transfers it to the calling K job. Clones retain handles or copy owned
bytes, Debug and Display borrow the receiver, equality compares values,
and serde conversion uses the owning group's codec. Drop releases all
outstanding handles once. The binary has no public API.

| Other Rust exposure | K counterpart | Owner |
| --- | --- | --- |
| failure::Failure Display, From<String>, From<&str>, String::from(Failure) | at_failure_display, at_failure_internal, at_failure_string | diagnostics |
| Publication Deref | AtPublication.product | publication |
| StagedOrderFile, Events and Simulator Drop | at_staged_order_file_release, at_events_release, at_simulator_release | ordering and devices |
| selection::format_tier2_promotion_diagnostic, tier2_carried_style, Tier2Promotion | exact-core-plan formatter, predicate and promotion rows | selection borrows core-plan data |
| build::clipboard::clipboard_writer | exact-apple-stamp writer | capture borrows stamp data |
| build::byte_specimens, carrier_bindings from apple/transport/build.rs | at_byte_specimens, at_carrier_bindings | products |
| SwiftHooks::emit_textarea_type, SwiftHooks::emit_control_hooks, gesture_hooks::emit_pan | at_emit_textarea_type, at_emit_control_hooks, at_emit_pan | controls writes into the Swift job's loan |

### src/admit.rs

| Rust | K | State owner |
| --- | --- | --- |
| `IosAdmissionRefusal { key, message, guidance, nodes, binding }` | `AtIosAdmissionRefusal` | admission |
| `IosAdmissionRefusal::sites` | `at_ios_admission_refusal_sites` | admission |
| `format_refusal_guidance` | `at_format_refusal_guidance` | admission |
| `admit_ios_plan` | `at_admit_ios_plan` | admission |
| `check_ios_plan` | `at_check_ios_plan` | admission |

### src/build.rs

| Rust | K | State owner |
| --- | --- | --- |
| `Options { simulator, development, reference }` | `AtOptions` | products |
| `Product { bundle, executable, identifier, executable_bytes, bundle_bytes, ledger }` | `AtProduct` | products |
| `prebuild` | `at_prebuild` | products |
| `prebuild_ibex_carrier` | `at_prebuild_ibex_carrier` | products |
| `use catalogue::prepare_host as prebuild_host` | `same definition as catalogue` | products |
| `use catalogue::HostInputs` | `same definition as catalogue` | products |
| `prebuild_resident` | `at_prebuild_resident` | products |
| `account_origin` | `namespace account_origin` | products |
| `clipboard` | `namespace clipboard` | products |
| `delivery` | `namespace delivery` | products |
| `native_views` | `namespace native_views` | products |
| `use canvas::typecheck_caltrain_canvas_inputs` | `same definition as canvas` | products |
| `use world_target::{build_target_world_archive, build_target_world_archive_with_options}` | `same definition as world_target` | products |
| `use captured_inputs::{CapturedInputs, LinkSelection}` | `same definition as captured_inputs` | products |
| `use core_product::{ build_app_core, build_app_core_from, build_app_core_seed, build_core, build_core_seed, build_dev_device, build_observed_pair, build_target_core_archive, build_target_dynamic_core_archive, build_tier2, core_archive_recipe, CoreArchivePlan, }` | `same definition as core_product` | products |
| `dev_host` | `namespace dev_host` | products |
| `use images::plan_uses_image_load` | `same definition as images` | products |
| `use origin::{admit_ios_collection, collection_declaration_range}` | `same definition as origin` | products |
| `use origin_product::{ build as build_origin_product, build_probe as build_origin_probe, build_target_origin_archive, build_target_origin_archive_with_options, }` | `same definition as origin_product` | products |
| `use products::{ build, build_app, build_app_from, build_image_field_probe, build_resident, build_resident_from, compile_app, compile_app_from, product_directory, }` | `same definition as products` | products |
| `prebuilt` | `namespace prebuilt` | products |
| `use publication::build_app_with_launch_audit` | `same definition as publication` | products |
| `use paths::{build_scroll_only_automation_seed, catalogue_archive, fold_sdk_source}` | `same definition as paths` | products |
| `use publication::outcome` | `same definition as publication` | products |
| `use scene_headers::scene_headers` | `same definition as scene_headers` | products |
| `use swift_hooks::window_hooks::SCROLL_EDGE_HOOKS` | `same definition as swift_hooks` | products |
| `use swift_hooks::{ emit_image_loader_hooks, emit_row_raster_list_links, scene_catalogue, TIER2_TEXT_C_HEADER, WORKER_ENGINE_C_HEADER, }` | `same definition as swift_hooks` | products |
| `resident` | `namespace resident` | products |
| `seed_patches` | `namespace seed_patches` | products |
| `use transport::{byte_specimens, carrier_bindings}` | `same definition as transport` | products |

### src/build/account_origin.rs

| Rust | K | State owner |
| --- | --- | --- |
| `selected` | `at_selected` | origin |

### src/build/canvas.rs

| Rust | K | State owner |
| --- | --- | --- |
| `typecheck_caltrain_canvas_inputs` | `at_typecheck_caltrain_canvas_inputs` | canvas |

### src/build/captured_inputs.rs

| Rust | K | State owner |
| --- | --- | --- |
| `CapturedInputs { clock, shown }` | `AtCapturedInputs` | capture |
| `LinkSelection { native, reports, development, inspect, companion, accessible, navigation, core_in_app, styled, worker }` | `AtLinkSelection` | capture |
| `CapturedInputs::for_plan` | `at_captured_inputs_for_plan` | capture |
| `CapturedInputs::emit_worlds` | `at_captured_inputs_emit_worlds` | capture |
| `CapturedInputs::emit_identifiers` | `at_captured_inputs_emit_identifiers` | capture |
| `CapturedInputs::emit` | `at_captured_inputs_emit` | capture |
| `DialogEntries::for_plan` | `at_dialog_entries_for_plan` | capture |
| `DialogEntries::emit` | `at_dialog_entries_emit` | capture |

### src/build/catalogue.rs

| Rust | K | State owner |
| --- | --- | --- |
| `prepare_host` | `at_host_build_next` | catalogue |

### src/build/catalogue_recipe.rs

| Rust | K | State owner |
| --- | --- | --- |
| `HostInputs { check, session, development }` | `AtHostInputs` | catalogue_inputs |

### src/build/catalogue_remote.rs

| Rust | K | State owner |
| --- | --- | --- |
| `prepare_host` | `at_catalogue_remote` | catalogue |

### src/build/clipboard.rs

| Rust | K | State owner |
| --- | --- | --- |
| `use exact_apple_stamp::clipboard_writer` | `same definition as exact_apple_stamp` | capture |
| `register` | `at_clipboard_register` | capture |
| `attach` | `at_clipboard_attach` | capture |

### src/build/core_product.rs

| Rust | K | State owner |
| --- | --- | --- |
| `build_core` | `at_build_core` | core |
| `build_core_seed` | `at_build_core_seed` | core |
| `build_tier2` | `at_build_tier2` | core |
| `build_app_core` | `at_build_app_core` | core |
| `build_app_core_from` | `at_build_app_core_from` | core |
| `build_app_core_seed` | `at_build_app_core_seed` | core |
| `build_dev_device` | `at_build_dev_device` | core |
| `build_observed_pair` | `at_build_observed_pair` | core |
| `CoreArchivePlan { target, deployment_target, development, catalogue, piece, images, worlds, tier2, gestures, tier2_stress_lab, literal_colours, debug_info, appkit_host, mac_reader, host_requires_std, ibex_carrier, app_modules, app_module_views, worker_haptics, clipboard_writer, bar_menus, date_picker, select_control, mac_store, mac_store_sources }` | `AtCoreArchivePlan` | core |
| `CoreArchivePlan::uses_no_std` | `at_core_archive_plan_uses_no_std` | core |
| `core_archive_recipe` | `at_core_archive_recipe` | core |
| `build_target_dynamic_core_archive` | `at_build_target_dynamic_core_archive` | core |
| `build_target_core_archive` | `at_build_target_core_archive` | core |

### src/build/delivery.rs

| Rust | K | State owner |
| --- | --- | --- |
| `prepare` | `at_delivery_prepare` | distribution |
| `record` | `at_delivery_record` | distribution |
| `target_archive` | `at_delivery_target_archive` | distribution |

### src/build/dev_host.rs

| Rust | K | State owner |
| --- | --- | --- |
| `pack_dev_sim` | `at_pack_dev_sim` | prebuilt |
| `pack_dev_device` | `at_pack_dev_device` | prebuilt |

### src/build/gesture_hooks.rs

| Rust | K | State owner |
| --- | --- | --- |
| `GESTURE_BRIDGE_C_HEADER` | `AT_GESTURE_BRIDGE_C_HEADER` via `at_gesture_bridge_c_header` | controls |
| `plan_uses_gesture_commits` | `at_plan_uses_gesture_commits` | controls |
| `is_gesture_commit` | `at_is_gesture_commit` | controls |

### src/build/images.rs

| Rust | K | State owner |
| --- | --- | --- |
| `plan_uses_image_load` | `at_plan_uses_image_load` | sources |

### src/build/native_views.rs

| Rust | K | State owner |
| --- | --- | --- |
| `calls` | `namespace calls` | packages |
| `use frameworks::sign_frameworks` | `same definition as frameworks` | packages |
| `local` | `namespace local` | packages |
| `reuse` | `namespace reuse` | packages |
| `NATIVE_VIEW_HOOKS` | `AT_NATIVE_VIEW_HOOKS` | packages |
| `discover_swift_sources` | `at_discover_swift_sources` | packages |

### src/build/native_views/calls.rs

| Rust | K | State owner |
| --- | --- | --- |
| `WORKER` | `AT_WORKER` | packages |
| `HEADER` | `AT_HEADER` | packages |
| `VIEW_ONLY_ACK` | `AT_VIEW_ONLY_ACK` | packages |

### src/build/native_views/frameworks.rs

| Rust | K | State owner |
| --- | --- | --- |
| `sign_frameworks` | `at_sign_frameworks` | packages |

### src/build/native_views/local.rs

| Rust | K | State owner |
| --- | --- | --- |
| `Packages { purposes, callbacks, views, calls }` | `AtPackages` | packages |
| `has_calls` | `at_has_calls` | packages |
| `has_views` | `at_has_views` | packages |
| `macos` | `at_macos` | packages |
| `Build { out, cache, resources, sdk, sdk_name, triple, clipboard }` | `AtPackageBuild` | packages |
| `Packages::local_views` | `at_packages_local_views` | packages |
| `Packages::selected` | `at_packages_selected` | packages |
| `Packages::attach` | `at_packages_attach` | packages |
| `Packages::can_reuse_host` | `at_packages_can_reuse_host` | packages |
| `Packages::attach_development` | `at_packages_attach_development` | packages |

### src/build/native_views/reuse.rs

| Rust | K | State owner |
| --- | --- | --- |
| `clock_object` | `at_clock_object` | packages |
| `host_object` | `at_host_object` | packages |

### src/build/native_views/routes.rs

| Rust | K | State owner |
| --- | --- | --- |
| `Packages::url_schemes` | `at_packages_url_schemes` | packages |

### src/build/order_file.rs

| Rust | K | State owner |
| --- | --- | --- |
| `MAX_ORDER_FILE_BYTES` | `AT_MAX_ORDER_FILE_BYTES` | ordering |
| `ValidatedOrderFile` | `AtValidatedOrderFile` | ordering |
| `ValidatedOrderFile::load` | `at_validated_order_file_load` | ordering |
| `ValidatedOrderFile::parse_bytes` | `at_validated_order_file_parse_bytes` | ordering |
| `ValidatedOrderFile::symbols` | `at_validated_order_file_symbols` | ordering |
| `ValidatedOrderFile::bytes` | `at_validated_order_file_bytes` | ordering |
| `ValidatedOrderFile::stage_private` | `at_validated_order_file_stage_private` | ordering |
| `ORDER_FILE_ENV` | `AT_ORDER_FILE_ENV` | ordering |
| `StagedOrderFile` | `AtStagedOrderFile` | ordering |
| `StagedOrderFile::path` | `at_staged_order_file_path` | ordering |
| `StagedOrderFile::linker_args` | `at_staged_order_file_linker_args` | ordering |
| `StagedOrderFile::verify_link_map` | `at_staged_order_file_verify_link_map` | ordering |
| `stage_optional` | `at_stage_optional` | ordering |
| `stage_if_configured` | `at_stage_if_configured` | ordering |
| `append_link_tail` | `at_append_link_tail` | ordering |
| `verify_link_map_order` | `at_verify_link_map_order` | ordering |

### src/build/origin.rs

| Rust | K | State owner |
| --- | --- | --- |
| `admit_ios_collection` | `at_admit_ios_collection` | origin |
| `collection_declaration_range` | `at_collection_declaration_range` | origin |

### src/build/origin_product.rs

| Rust | K | State owner |
| --- | --- | --- |
| `build` | `at_build_origin_product` | origin |
| `build_probe` | `at_build_origin_probe` | origin |
| `build_target_origin_archive` | `at_build_target_origin_archive` | origin |
| `build_target_origin_archive_with_options` | `at_build_target_origin_archive_with_options` | origin |

### src/build/paths.rs

| Rust | K | State owner |
| --- | --- | --- |
| `catalogue_archive` | `at_catalogue_archive` | link |
| `fold_sdk_source` | `at_fold_sdk_source` | link |
| `build_scroll_only_automation_seed` | `at_build_scroll_only_automation_seed` | link |

### src/build/prebuilt.rs

| Rust | K | State owner |
| --- | --- | --- |
| `key` | `at_prebuilt_key` | prebuilt |
| `prepare` | `at_prebuilt_prepare` | prebuilt |

### src/build/products.rs

| Rust | K | State owner |
| --- | --- | --- |
| `build` | `at_build` | products |
| `build_app` | `at_build_app` | products |
| `build_resident` | `at_build_resident` | products |
| `build_resident_from` | `at_build_resident_from` | products |
| `build_app_from` | `at_build_app_from` | products |
| `build_image_field_probe` | `at_build_image_field_probe` | products |
| `product_directory` | `at_product_directory` | products |
| `compile_app` | `at_compile_app` | products |
| `compile_app_from` | `at_compile_app_from` | products |

### src/build/publication.rs

| Rust | K | State owner |
| --- | --- | --- |
| `build_app_with_launch_audit` | `at_build_app_with_launch_audit` | publication |
| `Publication` | `AtPublication` | publication |
| `Publication::build` | `at_publication_build` | publication |
| `Publication::manifest` | `at_publication_manifest` | publication |
| `Publication::replace` | `at_publication_replace` | publication |
| `Publication::replace_in` | `at_publication_replace_in` | publication |
| `outcome` | `at_outcome` | publication |

### src/build/resident.rs

| Rust | K | State owner |
| --- | --- | --- |
| `use publication::Publication` | `same definition as publication` | publication |
| `Resident` | `AtResident` | publication |
| `Resident::app_sources` | `at_resident_app_sources` | publication |
| `Resident::check` | `at_resident_check` | publication |
| `Resident::preflight` | `at_resident_preflight` | publication |
| `Resident::launch` | `at_resident_launch` | publication |
| `Resident::launch_with` | `at_resident_launch_with` | publication |

### src/build/row_raster.rs

| Rust | K | State owner |
| --- | --- | --- |
| `WORKER_ENGINE_C_HEADER` | `AT_WORKER_ENGINE_C_HEADER` | swift |
| `emit_row_raster_list_links` | `at_emit_row_raster_list_links` | swift |

### src/build/scene_headers.rs

| Rust | K | State owner |
| --- | --- | --- |
| `scene_headers` | `at_scene_headers` | sources |

### src/build/seed_patches.rs

| Rust | K | State owner |
| --- | --- | --- |
| `SeedRegistry { schema_version, retired_seeds, patches }` | `AtSeedRegistry` | seeds |
| `SeedPatch { file, seeds, infrastructure, find, replace }` | `AtSeedPatch` | seeds |
| `SeedSelection { All, Only }` | `AtSeedSelection` | seeds |
| `registry` | `at_registry` | seeds |
| `SeedRegistry::contains_seed` | `at_seed_registry_contains_seed` | seeds |
| `SeedRegistry::files` | `at_seed_registry_files` | seeds |
| `SeedRegistry::apply_to_source` | `at_seed_registry_apply_to_source` | seeds |
| `apply_to_source` | `at_apply_to_source` | seeds |
| `stage_file` | `at_stage_file` | seeds |
| `stage_sources` | `at_stage_sources` | seeds |
| `stage_development_sources` | `at_stage_development_sources` | seeds |

### src/build/swift_hooks.rs

| Rust | K | State owner |
| --- | --- | --- |
| `use row_raster::{emit_row_raster_list_links, WORKER_ENGINE_C_HEADER}` | `same definition as row_raster` | swift |
| `IBEX_CARRIER_C_HEADER` | `AT_IBEX_CARRIER_C_HEADER` | swift |
| `emit_image_loader_hooks` | `at_emit_image_loader_hooks` | swift |
| `TIER2_TEXT_C_HEADER` | `AT_TIER2_TEXT_C_HEADER` | swift |
| `TIER2_STRESS_LAB_C_HEADER` | `AT_TIER2_STRESS_LAB_C_HEADER` | swift |
| `scene_catalogue` | `at_scene_catalogue` | swift |

### src/build/swift_link.rs

| Rust | K | State owner |
| --- | --- | --- |
| `CapturedInputs::prefix` | `at_captured_inputs_prefix` | link |
| `CapturedInputs::image_prefix` | `at_captured_inputs_image_prefix` | link |

### src/build/window_hooks.rs

| Rust | K | State owner |
| --- | --- | --- |
| `SCROLL_EDGE_HOOKS` | `AT_SCROLL_EDGE_HOOKS` | windows |

### src/build/world_target.rs

| Rust | K | State owner |
| --- | --- | --- |
| `build_target_world_archive` | `at_build_target_world_archive` | world |
| `build_target_world_archive_with_options` | `at_build_target_world_archive_with_options` | world |

### src/failure.rs

| Rust | K | State owner |
| --- | --- | --- |
| `CHECK_FAILED` | `AT_CHECK_FAILED` | diagnostics |
| `ENVIRONMENT` | `AT_ENVIRONMENT` | diagnostics |
| `Failure { Usage, Environment, Findings, Admission, Internal, Compile }` | `AtFailure` | diagnostics |
| `Result` | `AtResult` | diagnostics |
| `Failure::usage` | `at_failure_usage` | diagnostics |
| `Failure::environment` | `at_failure_environment` | diagnostics |
| `Failure::finding` | `at_failure_finding` | diagnostics |
| `Failure::compilation_refusals` | `at_failure_compilation_refusals` | diagnostics |
| `Failure::class` | `at_failure_class` | diagnostics |
| `Failure::outcome` | `at_failure_outcome` | diagnostics |
| `Failure::outcome_of` | `at_failure_outcome_of` | diagnostics |
| `check_failed` | `at_check_failed` | diagnostics |

### src/interactive.rs

| Rust | K | State owner |
| --- | --- | --- |
| `HumanSimulator { udid, name, runtime, state, device_type }` | `AtHumanSimulator` | devices |
| `HumanSimulator::is_booted` | `at_human_simulator_is_booted` | devices |
| `HumanSimulator::is_iphone` | `at_human_simulator_is_iphone` | devices |
| `HumanSimulator::os_label` | `at_human_simulator_os_label` | devices |
| `Selection { Chosen, Ambiguous, NotFound }` | `AtSelection` | devices |
| `parse_ios_version` | `at_parse_ios_version` | devices |
| `sort_candidates` | `at_sort_candidates` | devices |
| `parse_available_simulators` | `at_parse_available_simulators` | devices |
| `select_simulator` | `at_select_simulator` | devices |
| `read_remembered` | `at_read_remembered` | devices |
| `write_remembered` | `at_write_remembered` | devices |
| `parse_launch_pid` | `at_parse_launch_pid` | devices |
| `log_predicate` | `at_log_predicate` | devices |
| `read_pool_udids` | `at_read_pool_udids` | devices |
| `list_available` | `at_list_available` | devices |
| `installed_on` | `at_installed_on` | devices |
| `boot_and_raise` | `at_boot_and_raise` | devices |
| `launch_interactive` | `at_launch_interactive` | devices |
| `spawn_log_stream` | `at_spawn_log_stream` | devices |

### src/launch.rs

| Rust | K | State owner |
| --- | --- | --- |
| `ROUNDS` | `AT_ROUNDS` | measure |
| `BOUNDARY` | `AT_BOUNDARY` | measure |
| `PHONE` | `AT_PHONE` | measure |
| `REFUSED` | `AT_REFUSED` | measure |
| `Arm { Core, Current }` | `AtArm` | measure |
| `Arm::name` | `at_arm_name` | measure |
| `Arm::product` | `at_arm_product` | measure |
| `Mark { product, launch, process_start, present_target, ms }` | `AtMark` | measure |
| `Launch { round, arm, asked, mark }` | `AtLaunch` | measure |
| `Mark::read` | `at_mark_read` | measure |
| `schedule` | `at_schedule` | measure |
| `read` | `at_read` | measure |
| `statistics` | `at_statistics` | measure |
| `distribution` | `at_distribution` | measure |
| `not_slower` | `at_not_slower` | measure |
| `Command { Stage, Launch }` | `AtLaunchCommand` | measure |
| `Command::of` | `at_launch_command_of` | measure |
| `Command::verb` | `at_launch_command_verb` | measure |
| `Command::template` | `at_launch_command_template` | measure |
| `Command::run` | `at_launch_command_run` | measure |

### src/ledger.rs

| Rust | K | State owner |
| --- | --- | --- |
| `Ledger` | `AtLedger` | symbols |
| `UNOWNED` | `AT_UNOWNED` | symbols |
| `BUILD_PATHS` | `AT_BUILD_PATHS` | symbols |
| `of_bundle` | `at_ledger_of_bundle` | symbols |
| `rust_crate` | `at_ledger_rust_crate` | symbols |
| `of_link_map` | `at_ledger_of_link_map` | symbols |
| `FORBIDDEN` | `AT_FORBIDDEN` | symbols |
| `SENTINELS` | `AT_SENTINELS` | symbols |
| `Held { group, name, owned, inlined, named }` | `AtHeld` | symbols |
| `Forbidden { objects, crates, sentinels, unread }` | `AtForbidden` | symbols |
| `Forbidden::findings` | `at_forbidden_findings` | symbols |
| `Forbidden::copied_engine_findings` | `at_forbidden_copied_engine_findings` | symbols |
| `Forbidden::named_only` | `at_forbidden_named_only` | symbols |
| `Forbidden::table` | `at_forbidden_table` | symbols |
| `forbidden` | `at_ledger_forbidden` | symbols |
| `executable_bytes` | `at_ledger_executable_bytes` | symbols |
| `components` | `at_ledger_components` | symbols |
| `check` | `at_ledger_check` | symbols |
| `live_symbols` | `at_ledger_live_symbols` | symbols |
| `product_link_map` | `at_ledger_product_link_map` | symbols |

### src/lib.rs

| Rust | K | State owner |
| --- | --- | --- |
| `admit` | `namespace admit` | diagnostics |
| `build` | `namespace build` | diagnostics |
| `failure` | `namespace failure` | diagnostics |
| `interactive` | `namespace interactive` | diagnostics |
| `launch` | `namespace launch` | diagnostics |
| `ledger` | `namespace ledger` | diagnostics |
| `ratchets` | `namespace ratchets` | diagnostics |
| `selection` | `namespace selection` | diagnostics |
| `simulator` | `namespace simulator` | diagnostics |
| `use admit::{admit_ios_plan, IosAdmissionRefusal}` | `same definition as admit` | diagnostics |
| `use failure::{Failure, Result}` | `same definition as failure` | diagnostics |
| `root` | `at_root` | diagnostics |
| `run` | `at_run` | diagnostics |
| `swift_module_cache` | `at_swift_module_cache` | diagnostics |
| `run_swift` | `at_run_swift` | diagnostics |
| `sdk_tool` | `at_sdk_tool` | diagnostics |
| `terminate` | `at_terminate` | diagnostics |
| `strings` | `at_strings` | diagnostics |
| `artifact` | `at_artifact` | diagnostics |
| `envelope` | `at_envelope` | diagnostics |
| `envelope_of` | `at_envelope_of` | diagnostics |
| `build_request` | `at_build_request` | diagnostics |
| `test_request` | `at_test_request` | diagnostics |
| `qualify` | `at_qualify` | diagnostics |
| `SUITE` | `AT_SUITE` | diagnostics |
| `qualification_outcome` | `at_qualification_outcome` | diagnostics |
| `calls_wire` | `namespace calls_wire` | diagnostics |
| `order_file` | `namespace order_file` | diagnostics |
| `recorded_canvas` | `namespace recorded_canvas` | diagnostics |

### src/ratchets.rs

| Rust | K | State owner |
| --- | --- | --- |
| `EXECUTABLE_PAGE` | `AT_EXECUTABLE_PAGE` | measure |
| `BUNDLE_PAGE` | `AT_BUNDLE_PAGE` | measure |
| `check_product` | `at_ratchets_check_product` | measure |
| `check` | `at_ratchets_check` | measure |

### src/recorded_canvas.rs

| Rust | K | State owner |
| --- | --- | --- |
| `commands` | `at_recorded_canvas_commands` | canvas |
| `check_plan` | `at_recorded_canvas_check_plan` | canvas |

### src/selection.rs

| Rust | K | State owner |
| --- | --- | --- |
| `required_inputs` | `at_selection_required_inputs` | selection |
| `literal_string` | `at_selection_literal_string` | selection |
| `swift` | `at_selection_swift` | selection |
| `native_hints` | `at_selection_native_hints` | selection |
| `appearance` | `at_selection_appearance` | selection |
| `inline_paragraphs` | `at_selection_inline_paragraphs` | selection |
| `heading` | `at_selection_heading` | selection |
| `native` | `at_selection_native` | selection |
| `use fields::{growing_textarea, textarea}` | `same definition as fields` | selection |
| `text_styles` | `at_selection_text_styles` | selection |
| `use exact_core_plan::{format_tier2_promotion_diagnostic, tier2_carried_style, Tier2Promotion}` | `same definition as exact_core_plan` | selection |
| `tier2_text_promotions` | `at_selection_tier2_text_promotions` | selection |
| `needs_tier2_text` | `at_selection_needs_tier2_text` | selection |
| `style_refusals` | `at_selection_style_refusals` | selection |
| `style_refusals_for_tier` | `at_selection_style_refusals_for_tier` | selection |
| `reports` | `at_selection_reports` | selection |
| `clock` | `at_selection_clock` | selection |
| `image_roots` | `at_selection_image_roots` | selection |
| `accessibility` | `at_selection_accessibility` | selection |
| `landmarks` | `at_selection_landmarks` | selection |
| `requires_label_breaks` | `at_selection_requires_label_breaks` | selection |
| `typography` | `at_selection_typography` | selection |
| `alerts` | `at_selection_alerts` | selection |
| `colour_scopes` | `at_selection_colour_scopes` | selection |
| `scroll_indicators` | `at_selection_scroll_indicators` | selection |
| `snap` | `at_selection_snap` | selection |
| `visual_effects` | `at_selection_visual_effects` | selection |
| `appearance_effects` | `at_selection_appearance_effects` | selection |
| `autofocus` | `at_selection_autofocus` | selection |
| `pinned_headers` | `at_selection_pinned_headers` | selection |
| `navigation_chrome` | `at_selection_navigation_chrome` | selection |
| `local_drops` | `at_selection_local_drops` | selection |
| `drag_links` | `at_selection_drag_links` | selection |
| `drag_assets` | `at_selection_drag_assets` | selection |
| `spring_links` | `at_selection_spring_links` | selection |
| `hrefs` | `at_selection_hrefs` | selection |
| `viewport` | `at_selection_viewport` | selection |
| `keyboard_geometry` | `at_selection_keyboard_geometry` | selection |
| `viewport_preferences` | `at_selection_viewport_preferences` | selection |
| `fold_env` | `at_selection_fold_env` | selection |
| `vector_sites` | `at_selection_vector_sites` | selection |
| `test_identifiers` | `at_selection_test_identifiers` | selection |

### src/selection/fields.rs

| Rust | K | State owner |
| --- | --- | --- |
| `textarea` | `at_selection_textarea` | selection |
| `growing_textarea` | `at_selection_growing_textarea` | selection |

### src/simulator.rs

| Rust | K | State owner |
| --- | --- | --- |
| `Seen { App, Refusal, SystemAlert }` | `AtSeen` | devices |
| `Events` | `AtEvents` | devices |
| `Events::next` | `at_events_next` | devices |
| `simctl` | `at_simctl` | devices |
| `SimulatorPin { runtime, device_type }` | `AtSimulatorPin` | devices |
| `INVENTORY_ARGS` | `AT_INVENTORY_ARGS` | devices |
| `pin` | `at_pin` | devices |
| `SimulatorPin::validate` | `at_simulator_pin_validate` | devices |
| `dispose` | `at_dispose` | devices |
| `Simulator { id }` | `AtSimulator` | devices |
| `Simulator::create` | `at_simulator_create` | devices |
| `Simulator::named` | `at_simulator_named` | devices |
| `Simulator::fresh_named` | `at_simulator_fresh_named` | devices |
| `Simulator::named_for_automation` | `at_simulator_named_for_automation` | devices |
| `Simulator::delete` | `at_simulator_delete` | devices |
| `Simulator::install` | `at_simulator_install` | devices |
| `Simulator::start` | `at_simulator_start` | devices |
| `Simulator::documents` | `at_simulator_documents` | devices |
| `Simulator::launch` | `at_simulator_launch` | devices |
| `Simulator::tree` | `at_simulator_tree` | devices |
| `Simulator::tree_in` | `at_simulator_tree_in` | devices |
| `Simulator::free_first` | `at_simulator_free_first` | devices |
| `Simulator::content_size` | `at_simulator_content_size` | devices |
| `Simulator::events` | `at_simulator_events` | devices |
| `Simulator::open_url` | `at_simulator_open_url` | devices |
| `Simulator::adopt` | `at_simulator_adopt` | devices |
| `Simulator::restart` | `at_simulator_restart` | devices |
| `Simulator::stop` | `at_simulator_stop` | devices |
| `Simulator::screenshot` | `at_simulator_screenshot` | devices |
| `leases` | `at_leases` | devices |
| `leases_command` | `at_leases_command` | devices |
| `record_lease` | `at_record_lease` | devices |
| `claim_lease` | `at_claim_lease` | devices |

### apple/development/src/calls_wire.rs

| Rust | K | State owner |
| --- | --- | --- |
| `AppCalls { seq, app_calls }` | `AtAppCalls` | publication |
| `AppCallRequest { Take, Deliver, Inspect }` | `AtAppCallRequest` | publication |
| `AppCallExchange { released, cancelled, verdict, work, inspection }` | `AtAppCallExchange` | publication |
| `AppCallWork { keys, turns, ticket_visits }` | `AtAppCallWork` | publication |
| `AppCallInspection { calls, turns }` | `AtAppCallInspection` | publication |
| `AppCallTurn { index, cause, reads, writes, verdict, released, cancelled, url }` | `AtAppCallTurn` | publication |
| `AppCallCause { Engine, Native }` | `AtAppCallCause` | publication |
| `NativeCause { Event }` | `AtNativeCause` | publication |
| `NativeInput { Native, Submit }` | `AtNativeInput` | publication |
| `AppCallRecord { ticket, target, source, settled }` | `AtAppCallRecord` | publication |

### Tier-2 app build

On the Xcode host, after the joined check, source oracle/environment.sh
in the lane environment with the same AT_WORK and run
`python3 -B oracle/tier2.py`. It uses the previous joined archive,
compares the test file with the Rust original and runs the one ignored
app build under AT_WORK/tier-products. It inspects the resulting binary
without booting a simulator. The recorded result is in tier2.json.
