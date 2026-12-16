# Shader bake in Laser K

Experimental port of exact-gpu-bake. [Coverage](coverage.csv) distinguishes
implemented operations from this interface plan. The target scope is the
build-time shader tool, including the optional Vulkan and Windows exports.

| Public Rust API | K counterpart | Ownership and publication |
|---|---|---|
| reflect_wgsl, shader_key | gb_reflect, gb_key | K parses borrowed UTF-8, tracks module usage, orders bindings and hashes the original text only after validation |
| validate_wgsl, validate_effect_snippet | gb_validate, gb_effect | K validates a complete module or extends the snippet with the signature probe and returns the first diagnostic |
| RewrittenRecording { frames, sources, metal_variants } | GBRecording | K builds private frame copies, unique sorted sources and variants. Caller receives them together on success |
| rewrite_frames_source_only, rewrite_frames | gb_rewrite_sources, gb_rewrite | K remaps ranges and commands, tracks handle generations and selects layouts across frames |
| RewrittenRecording::write_metal_manifest | gb_publish | K orders encode, exclusive create, write, sync, close, rename and cleanup. Host holds file handles |
| MetalTranslation { sources, reflection, stages } | GBTranslation | K owns parallel per-entry source and slot lists and one reflection |
| translate_metal, bake_metal | gb_translate_metal, gb_bake_metal | K selects served entries, assigns slots, generates MSL, requests compilation and verifies the sealed variant |
| compile_metal_source | gb_compile | K selects SDK, flags and operation order, owns retries, first failure and temporary cleanup. Host runs each requested operation |
| SpirvValidator, SpirvValidator::open, SpirvValidator::validate_module | GBValidator, gb_spirv_open, gb_spirv_validate | Host retains path and child handles. K checks the pinned version, orders pipe operations and selects errors |
| bake_vulkan | gb_bake_vulkan, gb_coordinate | K emits and repairs one module per entry, requests validation, orders layouts and seals the artifact |
| DxilCompiler, DxilCompiler::find, DxilCompiler::open | GBDxc, gb_dxc_find, gb_dxc_open | K selects a path and checks compiler and signing library versions. Host resolves paths and runs tools |
| translate_dxil, bake_dxil | gb_translate_dxil, gb_bake_dxil | K maps registers, rewrites samplers, chooses profiles and verifies signed containers |
| GameShaderLedger, ShaderRequest { source_sha256, wgsl, vertices } | GBRequest rows grouped by game | Caller retains the ledger and byte loans, including explicit empty games |
| GameTarget::Metal, GameTarget::Vulkan, bake_game | target tag and platform options, gb_select, gb_bake_game | K validates selected requests, deduplicates source/layout pairs and publishes a sorted manifest after all jobs succeed |

Indices and slice lengths are u32, byte totals u64. Scratch is private until
the returned status and length authorize publication. A trap discards
unpublished scratch. The caller retains immutable inputs and frees returned
buffers. Only host operations can have externally visible effects.

## Reproduction

Set RUST_TREE to the pinned Exact3 tree and supply LASER, LASER_LEAN_CHECK,
K_PIN, EXACT3_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR from the port
environment. Use the pinned Rust toolchain. Run ./check.sh for evidence,
./check.sh build for K alone and ./check.sh bench for paired measurements.
The oracle and adapter are excluded from port coverage.

## Coordinate repair

gb_coordinate operates on the writer's valid word stream. It returns the
new word count or zero on invalid framing or storage refusal. K owns
temporary ID sets, selection, insertion, reindexing and cleanup. The
adapter lends a private Vec with four spare words. See research.md.
