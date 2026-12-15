# GPU manifest

Experimental port of exact-gpu-manifest at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
See coverage.csv for the file inventory and evidence.json for the results.

## Data and ownership

K converts an offset-based arena of typed values to and from the packed
little-endian representation in file.rs. The packed form is also used
for intermediate calls within the K implementation.
A vector begins with its u64 count, a blob or UTF-8 string with its u64
byte length, an option with its boolean presence byte. Indices into the
borrowed storage are u32. K constructs checked views using offsets, so moving
a packed value requires no pointer repair. K owns traversal, validation,
working storage, serialization, diagnostics, and the decision to publish.
The caller owns input and supplies a separate output loan, retains only
the published prefix and drops those buffers. No persistent references.
A trap discards the loan. Duplicate checks need four scratch bytes per
name for more than 256 entries. They reuse the loan before publication.
For smaller lists K uses 1,024 stack bytes. The Rust oracle
in oracle/ is test scaffolding excluded from coverage.

| Rust public item | K counterpart and owner |
|---|---|
| MANIFEST_VERSION, SIZES_BUFFER_SLOT, BUFFER_LIMIT, TEXTURE_LIMIT, SAMPLER_LIMIT | GM_ constants of the same names, K ROM |
| MetalTarget (MacOs, Ios, IosSimulator, Tvos, TvosSimulator, VisionOs, VisionOsSimulator), MetalMathMode (DefaultFast, Safe) | checked tags 0..6 and 0..1 in K ABI view |
| MetalAbi | K record offsets to manifest_version, target, min_os, msl_version, math_mode, preserve_invariance, bounds_check_policy, translator_version, compiler_version |
| MetalBindingSlot | K slot view over group, binding, stage, buffer, texture, sampler, binding_array_size |
| MetalStageSlots | K stage view over entry_wgsl, entry_msl, stage, bindings, vertex_buffer_slots, sizes_buffer_slot, sizes_buffer_fields, needs_sizes_buffer, has_vertex_pulling, max_buffer_slot, max_texture_slot, max_sampler_slot, workgroup_size |
| MetalStageSlots::pack_sizes_buffer | gm_pack, K writes saturated words in field order from supplied slot lengths |
| BakedMetalVariant | GMRecord view over manifest_sha256, key, vertex_layouts_hash, vertex_layouts, abi, reflection, stages, libraries |
| BakedMetalVariant::new, verify | gm_new, gm_metal_verify, K derives key and digests and checks the requested target and limits |
| MetalStage, BakedMetalVariant::stage | gm_stage, K finds entry, slots and library indices |
| SourceShaderEntry | gm_source, K checks key, wgsl and reflection |
| binding_kind_compatible, serves | gm_binding_kind_compatible and gm_serves, K predicates on device tags and layouts |
| SHADER_TRANSLATOR, sha256, shader_text_key, vertex_layouts_digest | GM_SHADER_TRANSLATOR and K hashing operations over bytes, text and packed layouts |
| encode_metal_manifest, decode_metal_manifest | gm_convert, gm_encode and gm_decode, Metal format, K checks order and entries before publication |
| dxil::DXIL_SHADER_ABI, SPECIAL_CONSTANTS_SPACE | GM_DXIL_SHADER_ABI, GM_SPECIAL_CONSTANTS_SPACE in K |
| dxil::container_checksum, check_container | gm_checksum and gm_container, K digest and DXBC reader |
| dxil::BakedDxilShader, digest, verify | GMRecord over manifest_sha256, reflection, vertex_layouts, interfaces and containers, gm_digest and gm_dxil_verify |
| encode_dxil_manifest, decode_dxil_manifest | gm_convert, gm_encode and gm_decode, DXIL format |
| vulkan::VULKAN_SHADER_ABI, F16_CAPABILITIES | GM_VULKAN_SHADER_ABI and gm_f16 capability set in K |
| vulkan::spirv_uses_f16, spirv_compute_local_size | gm_uses_f16 and gm_local_size, K reads little-endian words |
| vulkan::Varying, ScalarKind (Float, Sint, Uint), StageInterface | K packed location, kind (0..2), components and ordered inputs, outputs |
| StageInterface::feeds, pair | gm_pair checks feeds first, then optional limits and targets |
| vulkan::BakedVulkanShader, digest, verify, requires_shader_f16 | GMRecord over manifest_sha256, reflection, vertex_layouts, interfaces and modules, gm_digest, gm_vulkan_verify and gm_requires_f16 |
| encode_vulkan_manifest, decode_vulkan_manifest | gm_convert, gm_encode and gm_decode, Vulkan format |

The device subset covers ShaderKey, ShaderReflection,
ShaderEntryReflection, ShaderBindingReflection, Stages, BindingKind,
VertexLayout, VertexAttribute, VertexStep and VertexFormat.

The ordered source list is in `order`. Types local to the crate live
in types.lsrk. The entry view comes from vendor/device/shader.lsrk,
copied from gpu/device at Laser commit 2a69640feab89b2cd6e46d0a0cfaaa31023416b9.
The device lane's general wire codec uses a different representation.
device.lsrk reads the fields used in the manifest. vendor/base/001/text.lsrk
is unchanged base snapshot 001. It supplies UTF-8 validation, scalar
decoding and byte ordering. The join is still needed for editable and
returned record values.

## Running the experiment

Run from this directory with Bash, Cargo and its offline cache, rustc,
clang, a Wasm linker, Node, Python 3 and gzip. Supply absolute paths for
the pinned compiler and checker in `LASER` and `LASER_LEAN_CHECK`, their
writable cache in `LASER_CACHE_DIR`, and output in `CARGO_TARGET_DIR`.
Set `RUST_TREE` to the Exact3 checkout containing gpu/Cargo.toml. The
supplementary Pilot runner builds from the enclosing Laser checkout
unless `LASER_TREE` names another checkout. Set `K_PIN` and `EXACT3_PIN`
to the supplied revisions. Use the version in the Rust tree's
rust-toolchain.toml. The check records the pins and `rustc --version`
in evidence.json and resolves libraries from Cargo's artifact messages.

- `./check.sh build` builds native K with Lean, without an Exact3 checkout.
- `./check.sh` runs the full comparison, checks the committed escape
  table against rustc and atomically replaces evidence.json on success.
- `./check.sh bench` runs the two-entry Metal round trip and reports
  elapsed nanoseconds and process peak RSS in KiB for each pair.

The joined sources, generated bindings, logs, objects and scratch copies
of the GPU workspace go under `$CARGO_TARGET_DIR/gpu-manifest`. Cargo
runs offline with locked dependencies. These checks require no GPU driver.

## Calling K

`gm_call(op, cfg, s, edit dst) -> u64` is the common exported entry.
Both slices are bytes. The high word is 0 for success, 1 for UTF-8 error
text, 2 for a short loan. The low word is the byte count to publish.
Retry a short loan with more storage and the same input. Ignore every
other byte, even on successful verification with count zero. K needs no
heap. Host-side Rust values and conversions to and from disjoint loans
belong to the adapter. Supply zero for cfg except where specified.
The packed field order follows the Rust `fields!` declarations including
the seal before the body of an artifact. A packed bundle is a counted
vector of those artifacts without a file header.

| Op | Input | Published success |
|---|---|---|
| 0 | layout and reflected binding tags | boolean byte |
| 1 | entry followed by layouts | serves byte |
| 2 | Metal variant followed by raw name bytes, stage in cfg | two u32 indices for entry and slots/library, or empty |
| 3, 4, 5 | raw bytes, counted layouts, or UTF-8 WGSL respectively | SHA-256, layout digest or shader key |
| 6, 7 | raw container or MD5 test input | 16-byte digest |
| 8 | raw container, stage in cfg | empty |
| 9, 10 | DXIL artifact | digest or verified empty |
| 11, 12 | SPIR-V words without count | F16 byte or three u32 local sizes |
| 13, 14, 15 | Vulkan artifact | F16 byte, digest or verified empty |
| 16 | two interfaces | empty on feeds |
| 17 | three u32 limits, u64 target count, vertex and optional fragment interfaces | empty on pair |
| 18 | Metal artifact, cfg bytes target, buffers, textures, samplers in low-to-high order | verified empty |
| 19 | counted optional size fields | ordered callback slot bytes, including repeats |
| 20 | same fields and counted u64 responses to op 19 | counted u32 sizes |
| 21 | Metal library | triples of u32 name offset, u32 length, stage byte (255 for unknown) |
| 22, 23 | Metal artifact | digest or constructor result replacing key and both digests |
| 24, 26, 28 | packed Metal, Vulkan, DXIL bundle | encoded file |
| 25, 27, 29 | corresponding file | validated packed bundle |
| 30 | source key, WGSL and reflection | structurally valid byte |
| 31 | arena, root type in cfg | K-written packed fields |
| 32 | packed fields, root type in cfg | arena of parsed values |
| 33 | Metal bundle arena, cfg 75 | ordered pairs of u32 span size and element minimum for corruption tests |

The scalar predicate and raw SHA-256 also have direct K exports.
All lengths must fit the portable u32 slice ABI. Counts, strides,
byte offsets and sizes on disk retain their u64 representation.
Every tag in an input record is checked on the way in. The adapter
reserves u32::MAX for the short-output sentinel. Each loan, including
the expanded arena, must fit below that limit. Oversized inputs are
outside the single-loan API. Fallible calls report capacity errors.
Infallible queries and hashes can use multiple loans. The adapter assumes
that well-formed bounded calls succeed and that host allocation succeeds.

### Streaming calls

K carries the SHA state, DXIL checksum state and SPIR-V word position
across input chunks. For typed digests, gm_request picks the next
field from the host object, gm_stream_cell encodes its scalar or length,
and gm_stream_start sets the domain separator. The adapter supplies
typed children and stages bytes in bounded buffers. The host iterates
large collections and projects references using gm_name_part and
gm_location. For large constructors it copies the reflection key and
uses K to compute both hashes. Size fields travel in groups of 65,536.
The caller still supplies the actual bound byte lengths.

### Value representation

An arena begins at slot zero. Each eight-byte slot holds a scalar, the
offset to a record's child slots, or a low u32 offset and high u32 count
for a variable-length sequence. Bytes are contiguous. Option absence
is u64::MAX, enum ordinals start at one, and record children use adapter
field indices. For example, a Metal variant's seal occupies slot 6 in
its record and K writes that field first. Vulkan and DXIL place the seal
in slot 2 and the payload before the interfaces. K reverses those last
two fields and writes the seal first. Root types 11, 12 and 13 denote
Metal, Vulkan and DXIL. A list adds 64 to its element type. See
values.lsrk for all field widths, offsets, order, option and tag rules.

The integration path for encoding is 31 then 24, 26 or 28. For decoding
it is 25, 27 or 29 then 32. Raw file framing and validation, key order
and seals precede the allocation of any Rust result objects. Only K
reads or writes the packed data in that path. The Rust bridge passes
the intermediate buffer between K calls.

## Oracle and integration

The recorder runs the Rust test functions, including the ignored
field-corruption population, against a separate process linked with the
unmodified reference. It also generates boundary, random and malformed
inputs. Private-only MD5, library listings, Metal digest and SHA
checkpoints use the pinned source. The trace of op 19 preserves ordered
callback requests, and op 20 consumes their responses. A frame in
oracle/vectors.gz holds six little-endian u32 values for op, cfg, input
length, error flag, answer length and case name length, then those
three byte strings. The regenerated trace must match byte for byte.
The million-byte input uses contiguous compression checkpoints in
`laser test` and separate unsplit comparisons in all arms.

The recording overlay keeps the original Field machinery to build
oracle inputs. The separate integration overlay removes it, checks the
test sources and embedded DXIL tests byte for byte and forwards the
crate's operations to K. Rust maps typed fields into arena slots, creates
Rust values from slots, borrows UTF-8 names at K-provided offsets and
constructs MetalStage from K-provided indices. The host executes the
sizes closure in K's requested order. The test-only Writer facade
supplies header fixture bytes and maps K's span lengths to Rust ranges.
K chooses all record spans and count minima. The dependent is
exact-gpu-bake with default features.

The native run also compares seven sets of seeded generated byte
inputs and both quoted diagnostics over all Unicode scalars. No result
has a floating-point type. The mutation runner links compare.rs,
scale.rs and typed.rs to each K archive. Integration first verifies
the unmutated runner, then forces every generated manifest binding to
return early and requires Rust test failures before restoring the bridge.
For the separate source mutation sample, set `S` to
`$CARGO_TARGET_DIR/gpu-manifest` after a full check and run
`bash oracle/campaign.sh` with kmutate on PATH.

Scaffolding excluded from coverage includes 1,994 lines of harness
code directly in oracle/, 883 lines in oracle/adapter/ including the
capture and integration generator, 70 lines in check.sh and 212 lines
in the two top-level K test files. The mutation tables and compressed
trace are data. Scratch overlays, bindings and replay batches are
build outputs.
