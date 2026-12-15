# Apple world build

This group covers the six paths in coverage.csv. PLAN.md defines the shared
job records. The following interface is the port plan. Coverage records
which bodies have actually moved. All K names in the table take the prefix
`at_world_` except the two full names starting with `at_` and the At type.

| Rust item | K | State and lifetime |
| --- | --- | --- |
| header, session_bridge_header, contact_header | header | immutable UTF-8 bytes in K |
| swift_source, audio_swift_source, attach | attach | build owns the bridge and source list, appended in order |
| contact_surfaces | contacts | manifest loan and ordered world map, temporary set until validation |
| emit_view_hooks, emit_swift_hooks | hooks | exclusive output window, caller adopts the complete Swift prefix |
| ENTRY | entry | immutable apple_world name |
| link_if_selected | link | job owns selected target and arguments through archive completion |
| table_crate, table_crate_with_dirs, table_source, table_source_with_shaders | table, source | table job owns dependency paths, patches, lock choice and source |
| darwin_platform, ld_r_args | platform, ld | build owns tuple and argument bytes |
| build_archive, build_archive_with_options | archive | build owns staging directory, bake results, tool requests and isolated product |
| build_target_world_archive, build_target_world_archive_with_options | at_build_target_world_archive | job reads app.json, retains ordered string entries, delegates to archive if nonempty |
| WorldRendererPolicy::{Baked,None}, resolve_renderer_policy | AtWorldRendererPolicy, renderer | immutable tag after manifest validation |
| world_requires_assets | assets | same TOML loan, independently validated flag |
| bake_target_name | target | borrowed triple and constant selection |
| shader_bundle_filename, asset_bundle_filename | filename | caller adopts formatted index, independent of surface |
| verify_asset_bundle_magic, require_verifier_success | magic, verifier | build holds unpublished bundles until accepted |
| merged_encoded_rustflags | flags | borrow environment and extra arguments, output owned by command |
| expected_world_exports, verify_isolated_exports | exports, verify | local sorted sets, publish only complete set or ordered refusal |
| audit_archive_symbols | symbols | local count, ordered first eight violations |
| derive_world_dev_markers | markers | job owns directory walk, unique sorted topics |
| find_embedded_ranges, audit_object_bytes | ranges, at_world_audit | immutable object and verified blobs, local offset pairs, first unexcluded hit |

The caller discards failed candidates. A trap invalidates all unpublished
work. Filesystem and process primitives belong to the host. Build and test
with `./check.sh` after setting RUST_TREE and sourcing the lane environment.
The benchmark compares the same asset bundle admission inputs on optimized
K and Rust, alternating order and retaining raw elapsed time and memory.
