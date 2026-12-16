# Shader bake in Laser K

Experimental port of exact-gpu-bake. [Coverage](coverage.csv) distinguishes
implemented operations from this interface plan. The target scope is the
build-time shader tool, including the optional Vulkan and Windows exports.

The crate is **partial**. The native library and the Wasm suite build from
K alone. The integration harness still uses Rust Naga 31.0.1 to parse and
validate shaders and emit target code. A passing mixed run cannot establish
rung 3. [Evidence](evidence.json) separates the different checks.

## Public interface plan

The following table describes the target API. The implementation table
below names the functions that exist today.

| Public Rust API | K counterpart | Ownership and publication |
|---|---|---|
| reflect_wgsl, shader_key | gb_reflect, gb_key | K parses borrowed UTF-8, tracks module usage, orders bindings and hashes the original text only after validation |
| validate_wgsl, validate_effect_snippet | gb_validate, gb_effect | K validates a complete module or extends the snippet with the signature probe and returns the first diagnostic |
| RewrittenRecording { frames, sources, metal_variants } | GBRecording | K builds private frame copies, unique sorted sources and variants. Caller receives them together on success |
| rewrite_frames_source_only, rewrite_frames | gb_rewrite_sources, gb_rewrite | K remaps ranges and commands, tracks handle generations and selects layouts across frames |
| RewrittenRecording::write_metal_manifest | gb_publish | K orders encode, exclusive create, write, sync, close, rename and cleanup. Host holds file handles |
| MetalTranslation { sources, reflection, stages } | GBTranslation | K owns parallel per-entry source and slot lists and one reflection |
| translate_metal, bake_metal | gb_translate_metal, gb_bake_metal | K selects served entries, assigns slots, generates MSL, requests compilation and verifies the sealed variant |
| compile_metal_source | gb_compile and gb_project | K selects SDK, flags and operation order, owns retries, first failure and temporary cleanup. Host runs each requested operation |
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

## Implemented operations

| File | K owns | Rust and host responsibilities |
|---|---|---|
| owned/reading | gb_reading selects seeds and paths. gb_fixture plans shader requests and orders the results | The host reads the clock, creates frames, writes files and runs tools |
| coordinate_one, owned/streaming | gb_coordinate and WordStream rewrite SPIR-V composites and the ID bound | The driver loans initialized words and truncates the result |
| compiler, route, output, owned/libraries | Library retains pending payloads and enforces ordered completion before publication. gb_compile selects operation, retry, file index and cleanup. gb_command, gb_temp, gb_version, gb_env, gb_route, gb_output and gb_metal_abi handle tool inputs and results | The shim retains OS paths, status text and transient I/O buffers. gb_project controls publication. Rust converts output values to MetalAbi and byte vectors |
| game, owned/census, owned/dxc | gb_lookup finds the game. gb_census checks and groups jobs. gb_key_order determines final order. The sibling K backend encodes manifests | Rust projects input fields and calls the selected platform |
| reflect, sampling, entries, owned/reflect_table, owned/messages | gb_fields orders bindings, inputs and interfaces. gb_conflict resolves vertex declarations. gb_stage_kind checks dimensions. gb_message renders shader and effect diagnostics, interface refusals and workgroup errors. gb_override denies constants. gb_key hashes validated text. gb_effect writes the probe. gb_filter follows calls and loads. gb_vertex_kind and gb_binding classify fields | Rust parses and validates WGSL, flattens Naga nodes, lays out types, builds reflection records and checks the effect signature. Naga supplies its diagnostic text. Rust retains binding and vertex conflict formatting |
| metal, entries, owned/pipeline | gb_pipeline selects Naga stage and pulling. gb_slot_text formats failures. gb_admit and gb_hold select entries. gb_slots and gb_mapping allocate resource slots and check layout limits | Rust packs Naga options and calls the MSL writer. The K manifest backend constructs and verifies the artifact in Cargo |
| rewrite, variants, owned/required | gb_key_order selects unique sources. gb_required checks both stage tables. gb_compact remaps live bytes. gb_handles resolves generations. gb_layout and gb_variants order and deduplicate jobs. gb_publish orders the temporary file effects | Rust traverses typed frames, gathers reflection and entry names and passes values to the K manifest backend. Host owns the file descriptor |
| vulkan, owned/diagnostic, owned/dxc | gb_target and gb_key_order choose admission and layout order. gb_validator_error formats diagnostics. gb_spirv_open, gb_spirv_args, gb_spirv_bytes and gb_spirv_validate select the version, bytes, request order and first error | Rust retains the path and child handles, requests SPIR-V and assembles module fields. The K manifest backend seals and verifies the result in Cargo |
| dxil, owned/dxc | gb_samplers rewrites HLSL. gb_dxc_open and gb_dxc_space check the SDK and bind groups. gb_target and gb_key_order select stages and order layout digests | Naga emits HLSL. Rust still drives the Windows compiler, validator, signing and packaging |

A request loop starts with a zeroed job and a zero completion. The caller
executes one requested operation and returns its completion once. It must
retain the first OS error through cleanup. Job words and temporary loans
are private to that call. A terminal success publishes the initialized
prefix. Failed work and trapped scratch must be discarded. Already
completed OS effects can remain visible. The host must avoid reissuing
them blindly. [Research](research.md) records the remaining costs and gaps.

## Reproduction

Set RUST_TREE to the pinned Exact3 tree (defaults to EXACT3_BASE).
Supply LASER, LASER_LEAN_CHECK,
K_PIN, EXACT3_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR from the port
environment. Use the pinned Rust toolchain. Run ./check.sh for evidence,
./check.sh build for K alone and ./check.sh bench for paired measurements.
The check builds the two native owner bindings and a standalone library
for the sibling K manifest backend. Cargo tests use this backend. The
separate original oracle and portable HLSL and Vulkan transport observers
link the pinned Rust manifest crate. The Windows module is enabled in
scratch with Naga hlsl-out for five tests. Two require actual signing.
The example comparison controls the clock and the validator process.
The default check rebuilds the Rust oracle offline with the lockfile,
compares committed vectors, runs the three K builds, executes Wasm in
Node, checks directed mutations and compares the stock and overlay Cargo
suites. The overlay is a scratch copy. Only generated Rust bindings are
allowed unsafe operations. The original test files stay unchanged.
The harness uses Unix process doubles. For the live macOS path it also
needs the Apple SDKs, Metal compiler and a functioning GPU. The three
ignored Vulkan cases require the pinned spirv-val.

Run `bash oracle/sweeps.sh coordinate_one.lsrk owned/streaming.lsrk`
for the two coordinate sweeps. Supply only changed file names. Each
sweep runs at most 40 faults and two jobs with fixed vectors first.
The default check audits the saved TSVs and reruns the directed faults.
The sweep driver writes to the target directory. See
[the survivor log](mutation-survivors.tsv) for equivalence arguments.
The oracle and replay scaffolding contain 4,297 lines, the bake
adapter 1,479, and check.sh 72. The vendored manifest adapter contributes
854 more lines. These counts cover K, Python, Rust, JavaScript and shell
source including blank lines. Data files, generated code and scaffolding
earn no implementation credit. The bake implementation and declarations
contain 1,492 K lines outside vendor and oracle.

## Coordinate repair

Both paths share WordStream and its two K digital search trees. Build
the joined source with ./check.sh build. The owner must precede the
ordinary wrapper, so coordinate_one.lsrk is no longer a standalone unit.
Zero is a valid ID and header bound. Four words without a schema are
unchanged. The wrapper returns the new word count, or zero on malformed
framing or storage refusal. The adapter removes the private spare words
before a panic. For loans up to 1,048,576 words it normally supplies
four spare words. Larger streams and the u32::MAX bound use the native
owner with 65,535-word instruction loans, a u64 position and backward
moves of up to 1,048,576 words. The host observes Rust overflow checks
before publishing the K-computed bound. The checked panic leaves the
same component edits visible as Rust. See [the audit response](AUDIT-RESPONSE.md)
for the four profile checks, counterexamples and measured growth costs.
