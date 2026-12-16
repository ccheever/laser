# game/bake in Laser K

This experimental port is partial. The table covers the public Rust surface. See [coverage.csv](coverage.csv) for the highest evidence rung of each file.

| Rust interface | K counterpart | Ownership |
|---|---|---|
| RendererKind, TargetKind | Rust renderer and K target tags | bake operation owns selection |
| TargetKind.parse, name, capabilities, target_format, metal_target | gb_parse, gb_name, gb_caps, gb_format, gb_metal | caller lends UTF-8 input and output storage |
| ProbeStep, BakeSpec, AssetBakeSpec | gb_probe and gb_capture job | job holds cursor and requests world, producer and frame effects |
| ComputeShaderDecl, RenderShaderDecl, add_compute_keys, add_render_keys | gb_declare | builder stages validated selections before publication |
| CapturedModule, CapturedShaders, expected_pairs | gb_growth, gb_intern, gb_project, gb_next_layout, gb_finalize, Rust expected_pairs | capture owns ordered text, layout and key sets |
| BakeReport, VerifyReport, bundle_sha256_hex, manifest_sha256_hex, hex_encode, meta_text | gb_hex, gb_meta, gb_chunked, gb_chunk | caller receives encoded bytes and counts |
| open_pinned_spirv_validator, open_spirv_validator_at | Rust validator calls | host owns environment, process and path |
| expected_table, expected_table_with_assets | Rust renderer and TableBuilder | renderer supplies rows to job |
| capture_from_frames, capture_render_decls, capture_shaders, capture_shaders_with_assets | gb_capture, gb_range, gb_bind, gb_lookup | job owns ordered capture and handle map |
| bake_captured, bake_spec, bake_asset_spec, bake_vulkan_spec | gb_bake | job releases requests after backend completion |
| verify_bundle, verify_asset_bundle, verify_bundle_with_validator, verify_bundle_with_captured, verify_bundle_structure | gb_count, gb_missing, rc_bundle_end | job owns variant comparison and first error |
| write_bundle, write_meta, write_none_meta | gb_write, gb_temp, gb_meta, gb_none | K issues directory, write, rename and removal requests. The driver lends paths and executes filesystem calls. |

The caller zeroes a four-word capture job and a three-word bake cursor. K advances the probe, frame, module and layout indices. It returns a prefix of indices to publish only after validating selection coverage. The host drops the job and temporary objects on an operation error. Rust materializes the public maps, grows loans, retains callbacks and translates most error codes into messages. Renderer selection, WGSL reflection, some layout handling, manifest decoding, validator invocation and backend compilation still use Rust. The K render-core codec checks the table before the adapter reconstructs Rust values.

## Running

Load the pinned port environment and export RUST_TREE pointing at the Exact3 root. Run these commands from this directory. The harness writes build products under CARGO_TARGET_DIR and leaves the reference tree alone.

| Command | Purpose |
|---|---|
| `./check.sh` | Verify Lean, require exact reference vectors, run all three test builds, run wasm32 in Node, seed faults and run the adapter. Record evidence.json. |
| `./check.sh k-only` | Build and replay the committed vectors without a Rust tree. |
| `./check.sh harvest` | Refresh committed vectors from Rust and run the checks. |
| `./check.sh bench` | Print seven paired measurements and refresh baseline.json. |

The reference and adapter must agree on test totals, exit status and the names of all failed tests. The four Vulkan failures remain visible in evidence.json on a host without the pinned spirv-val.

The harness has 712 lines of Rust, Python and JavaScript, including 259 Rust lines. The adapter has 367 additional lines including its installation scripts. The committed vectors and contract probes occupy 186 lines. These counts exclude generated bindings. None count as ported code.

The shared GbEntry and GbStore records live in fields.lsrk. K owns both directories, their used lengths and offsets into the two byte loans. The adapter converts VertexLayout fields and grows the loans on request. Every directory and byte loan is limited to u32::MAX elements. The host reports exhaustion if the catalog cannot grow further. Target errors and metadata use 4 KiB field windows. The static target names come from a build of gb_name. No Rust name cache is retained.

## Audit checks

See [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) for the rerun and limits. The full check verifies the installed Rust bodies against oracle/entries.json and compiles one bypass per entry. After changing an adapter, review each changed body before updating its SHA-256 digest. The behavioral comparisons run independently. Use `./check.sh replay` for the committed K vectors alone. On macOS without Metal the default check announces the skipped Rust comparison and runs the K stages without replacing the integration evidence.
