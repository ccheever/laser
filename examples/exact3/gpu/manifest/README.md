# GPU manifest

Experimental port of exact-gpu-manifest at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The table fixes the intended interface. See coverage.csv for implemented scope.

## Data and ownership

K uses packed values in the canonical little-endian field order of file.rs.
A vector begins with its u64 count, a blob or UTF-8 string with its u64
byte length, an option with its boolean presence byte. Indices into the
borrowed storage are u32. K constructs checked views using offsets, so moving
a packed value requires no pointer repair. K owns traversal, validation,
working storage, serialization, diagnostics, and the decision to publish.
The caller owns input and supplies a separate output loan, retains only
the published prefix and drops those buffers. No persistent references.
A trap discards the loan. No Rust in the implementation. The Rust oracle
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
| encode_metal_manifest, decode_metal_manifest | gm_encode and gm_decode, Metal format, K checks order and entries before publication |
| dxil::DXIL_SHADER_ABI, SPECIAL_CONSTANTS_SPACE | GM_DXIL_SHADER_ABI, GM_SPECIAL_CONSTANTS_SPACE in K |
| dxil::container_checksum, check_container | gm_checksum and gm_container, K digest and DXBC reader |
| dxil::BakedDxilShader, digest, verify | GMRecord over manifest_sha256, reflection, vertex_layouts, interfaces and containers, gm_digest and gm_dxil_verify |
| encode_dxil_manifest, decode_dxil_manifest | gm_encode and gm_decode, DXIL format |
| vulkan::VULKAN_SHADER_ABI, F16_CAPABILITIES | GM_VULKAN_SHADER_ABI and gm_f16 capability set in K |
| vulkan::spirv_uses_f16, spirv_compute_local_size | gm_uses_f16 and gm_local_size, K reads little-endian words |
| vulkan::Varying, ScalarKind (Float, Sint, Uint), StageInterface | K packed location, kind (0..2), components and ordered inputs, outputs |
| StageInterface::feeds, pair | gm_pair checks feeds first, then optional limits and targets |
| vulkan::BakedVulkanShader, digest, verify, requires_shader_f16 | GMRecord over manifest_sha256, reflection, vertex_layouts, interfaces and modules, gm_digest, gm_vulkan_verify and gm_requires_f16 |
| encode_vulkan_manifest, decode_vulkan_manifest | gm_encode and gm_decode, Vulkan format |

Device subset local to this crate covers ShaderKey, ShaderReflection,
ShaderEntryReflection, ShaderBindingReflection, Stages, BindingKind,
VertexLayout, VertexAttribute, VertexStep and VertexFormat.
