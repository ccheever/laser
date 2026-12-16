# game/bake in Laser K

Interface plan. See coverage.csv for what runs today. Outstanding operations and their storage remain with Rust. Run ./check.sh with RUST_TREE pointing at Exact3 and the port tool environment loaded.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| RendererKind, TargetKind | renderer and target tags | bake operation owns selection |
| TargetKind.parse, name, capabilities, target_format, metal_target | gb_parse, gb_name, gb_caps, gb_format, gb_metal | caller lends UTF-8 input and output storage |
| ProbeStep, BakeSpec, AssetBakeSpec | gb_probe and gb_capture job | job holds cursor and requests world, producer and frame effects |
| ComputeShaderDecl, RenderShaderDecl, add_compute_keys, add_render_keys | gb_declare | builder stages validated selections before publication |
| CapturedModule, CapturedShaders, expected_pairs | gb_module, gb_pairs | capture owns ordered text, layout and key sets |
| BakeReport, VerifyReport, bundle_sha256_hex, manifest_sha256_hex, hex_encode, meta_text | gb_hex, gb_meta | caller receives encoded bytes and counts |
| open_pinned_spirv_validator, open_spirv_validator_at | gb_validator | host owns environment, process and path |
| expected_table, expected_table_with_assets | gb_table | renderer supplies rows to job |
| capture_from_frames, capture_render_decls, capture_shaders, capture_shaders_with_assets | gb_capture, gb_scan | job owns ordered capture and handle map |
| bake_captured, bake_spec, bake_asset_spec | gb_bake | job releases requests after backend completion |
| verify_bundle, verify_asset_bundle, verify_bundle_with_validator, verify_bundle_with_captured, verify_bundle_structure | gb_verify | job owns variant comparison and first error |
