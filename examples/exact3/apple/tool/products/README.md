# Apple product entry points

This is the products group's interface for apple/tool. Names below describe the
target boundary. See coverage.csv for implemented portions. The lead owns
the record declarations in ../types.lsrk and the build order in ../PLAN.md.

| Rust item | K interface | State and lifetime |
| --- | --- | --- |
| Options { simulator, development, reference } | AtOptions | The caller copies three flags into one build. |
| Product { bundle, executable, identifier, executable_bytes, bundle_bytes, ledger } | AtProduct | The build retains the path, text and sorted ledger handles and two u64 counts. Only a successful link transfers them. The recipient releases them. |
| BuildAction | AtBuildAction | The caller retains optional audit, provider, probe and recording loans through the build. Tags follow the frozen declaration, including the test-only seed. |
| prebuild | at_prebuild | Catalogue owns preparation. The build discards its directory after success. |
| prebuild_ibex_carrier | at_prebuild_ibex_carrier | Build requests session, shown and images_shown in order, stopping on the first error. |
| prebuild_resident | at_prebuild_resident | Prebuilt owns the preparation lock and release. |
| build_preparing | at_build_preparing | Build requests the supplied prebuild only after admission. |
| build_at | at_build_at | Build owns action, plan, inputs, archive choice, output names and child leases through compile or link. Each completion retires one request. |
| build | at_build | Build selects hello. |
| build_app | at_build_app | Build owns the default app source path. |
| build_app_from | at_build_app_from | Borrow name and source for ordinary linking. |
| build_image_field_probe | at_build_image_field_probe | Borrow name and source for probe linking. |
| build_resident | at_build_resident | Build selects the notes source. |
| build_resident_from | at_build_resident_from | Lend session, output and source to stamp. Publication owns the output lock. |
| product_directory | at_product_directory | Borrow raw environment and root bytes. K selects and fills the exclusive result window, or reports required size before writing. |
| compile_app | at_compile_app | Build selects the default source. |
| compile_app_from | at_compile_app_from | Compile consumes success without a Product. |
| app_product | at_app_product | Retain caller transport and unused flags with the default source. |
| app_product_at | at_app_product_at, at_products_finish | Forward resident, canvas and action loans. On success require a linked product. |

## Other modules exposed by build.rs

These namespaces and aliases retain their defining group's implementation.
The products group owns no second copy of their state.

| Rust exports | K owner or handoff |
| --- | --- |
| prepare_catalogue, prebuild_host, HostInputs, device_cargo | Catalogue, AtHostInputs |
| core_product_tier2_plan_check, build_app_core, build_app_core_from, build_app_core_seed, build_core, build_core_seed, build_dev_device, build_observed_pair, build_target_core_archive, build_target_dynamic_core_archive, build_tier2, core_archive_recipe, CoreArchivePlan | Core, at_core_archive_recipe and at_build_target_core_archive |
| account_origin, admit_ios_collection, collection_declaration_range, build_origin_product, build_origin_probe, build_target_origin_archive, build_target_origin_archive_with_options | Origin, at_selected and at_admit_ios_collection |
| build_target_world_archive, build_target_world_archive_with_options | World, at_world_archive |
| CapturedInputs, LinkSelection, sharing | Capture, AtCapturedInputs and AtLinkSelection |
| typecheck_caltrain_canvas_inputs | Canvas, at_canvas_product |
| build_app_with_launch_audit, outcome, resident | Publication, at_outcome |
| prebuilt | Prebuilt, AtPrepared |
| seed_patches | Seeds, AtSeedRegistry |
| plan_uses_image_load, images, haptics, clipboard, delivery, native_views, dev_host | Respective feature owners under GROUPS.tsv |
| scene_headers, SCROLL_EDGE_HOOKS, emit_image_loader_hooks, emit_row_raster_list_links, scene_catalogue, TIER2_TEXT_C_HEADER, WORKER_ENGINE_C_HEADER | Swift and window emitters, AtSwiftHooks |
| build_scroll_only_automation_seed, catalogue_archive, fold_sdk_source, byte_specimens, carrier_bindings | Path and transport providers under GROUPS.tsv |
| archive_recipes.rs include | Catalogue retains recipe state. |

The five test files stay in Rust. Their fixture writers own staged source,
partitions and temporary directories. The simulator runner owns its lease
and observations. A directory calculation alone cannot replay a device test.

Run ./check.sh in a sourced lane or supply RUST_TREE, EXACT3_PIN, K_PIN,
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
