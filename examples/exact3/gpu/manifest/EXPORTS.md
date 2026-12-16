# gpu/manifest K exports

## BakedVulkanShader for gpu/vulkan

The following version 1 names, field order, widths, units and table
layout are stable. New layouts will use new names. All fields are u32
except the u64 binding minimum. Indices are zero-based.

| File to vendor | Public surface | Dependencies |
|---|---|---|
| [shared/baked_vulkan.lsrk](shared/baked_vulkan.lsrk) | GmBakedVulkanShader, GmVulkanEntry, GmVulkanBinding, GmVulkanVarying and immutable projections | None |
| [shared/retain.lsrk](shared/retain.lsrk) | gm_vk_retain, the validating writer | Append once to the manifest K sources in [order](order) |

Copy the reader unchanged. For the writer, vendor the manifest sources
listed in `order` and the two files above at the same revision. From
gpu/manifest, `VK_DIR="$CARGO_TARGET_DIR/vk" bash shared/prepare.sh`
assembles `gm.lsrk` and copies `baked_vulkan.lsrk` side by side. This
requires no Rust tree. Consumers that already join manifest K append
the writer to that join once. Readers in other modules need only the
standalone file and the retained bytes. [imports.txt](shared/imports.txt)
shows the exact imports for a K consumer of both files.

### Verify, publish and replace

`gm_vk_retain(file: Slice[u8], edit scratch: Slice[u8], edit table: Slice[u8]) -> u64`
accepts an EXVKMNF1 bundle. It calls the same verifier as gm_call op 27,
including ABI, shape, identities, key order, SPIR-V, layouts and seals.
A matching seal checks consistency. The owner still verifies provenance
and device policy before creating driver objects.

Use disjoint loans. A scratch buffer of at least the file length or
256 bytes, whichever is larger, covers both the decoded body and
diagnostics. Table space is the verified body length plus 16 bytes per
shader plus 12 per entry. Twice the file length is a conservative bound
when representable. Compute sizes in u64 and check the u32 slice limit.

| High 32 bits | Low 32 bits | Effect |
|---|---|---|
| 0 | Published byte length | The caller retains that prefix of table. Both other loans can be released immediately. |
| 1 | Diagnostic byte length | The first bytes of scratch contain the exact UTF-8 decoder error. Table is unchanged. |
| 2 | 0 | Grow the short loan and retry. Table is unchanged. |

K checks capacity for the whole index before writing table. A successful
call replaces its contents. Retire previous views before replacement
and discard the unpublished tail. On a trap discard the affected loan.
Each table is one immutable bundle. The owner can retain separate
tables for separate registrations. Queue generation, cross-registration
conflicts and GPU handles belong to the Vulkan consumer.

### Reader contract

Pass only an intact published prefix and views from that same prefix.
An empty bundle has an eight-byte publication. Never use arbitrary file
bytes as a table. For direct indexed reads the caller must first check
the corresponding count. All positions are absolute byte offsets
within table. All counts are element counts. No reference to the input
file, temporary scratch, Rust value or device object survives.

| Operation | Result |
|---|---|
| gm_vk_count(table) | Number of shaders in key order |
| gm_vk_find(table, key) | Binary search by the 32 original ShaderKey bytes. Returns index plus one, or zero on a miss or wrong key width. Use gd_shader_key_put for a device GdShaderKey. |
| gm_vk_shader(table, index) | GmBakedVulkanShader(seal, key, layouts, layout_count, entries, entry_count, requires_f16). Seal and key are 32 bytes each. The last field is 0 or 1. |
| gm_vk_has_layout(table, shader, digest) | Binary search for a 32-byte layout digest. Layout i starts at shader.layouts + 32*i. |
| gm_vk_find_entry(table, shader, stage, name) | Index plus one or zero, matching both stage and the exact UTF-8 bytes. Vertex is 0, fragment 1, compute 3. |
| gm_vk_entry(table, shader, index) | GmVulkanEntry(name, name_bytes, stage, bindings, binding_count, vertices, vertex_count, inputs, input_count, outputs, output_count, words, word_count). One index selects the reflection, interface and SPIR-V module together. |
| gm_vk_binding(table, entry, index) | GmVulkanBinding(group, binding, visibility, kind, min_binding_size) with device tags and a u64 minimum |
| gm_vk_vertex(table, entry, index) | Vertex input location |
| gm_vk_varying(table, entry, output, index) | GmVulkanVarying(location, kind, components). Select inputs with false and outputs with true. Float is 0, Sint 1, Uint 2. |
| gm_vk_words(table, entry, edit dst) | Copies little-endian module words to an aligned Slice[u32]. False leaves a short destination untouched. |

For a compute entry, lend `table.tail(entry.words).take(4*entry.word_count)`
to gm_call op 12 for its checked local size. The same word span can be
borrowed directly by a byte-oriented consumer. A key miss must be handled
before subtracting one from a search result.

### Table layout

All integer fields are little-endian. A retained table starts with the
op 27 body. The original u64 shader count becomes two u32 fields, shader
count and body length. The body length is the shader directory offset.
Each 16-byte row stores the seal offset, layout count offset, first entry
row offset and F16 flag. The key follows the seal and the reflection
entry count follows the key. Entry rows follow the shader directory in
reflection order. Each 12-byte row stores the offsets of the name length,
input varying count and module word count. The body keeps the original
u64 count prefixes. Reader projections skip those prefixes.

### Verification

Run `bash shared/check.sh` with the same environment as the crate check.
[fixture.rs](shared/fixture.rs) calls the pinned Rust encoder and decoder.
[tests.lsrk.in](shared/tests.lsrk.in) consumes the published modules from a
third K file. The suite checks byte order, all module words, same-name
stages, binding minima, interface directions, exact and short capacity,
scratch reuse and preservation after a corrupt last record. Run
`bash shared/campaign.sh` after that check to repeat the source mutation
sample. Neither test requires a GPU.
