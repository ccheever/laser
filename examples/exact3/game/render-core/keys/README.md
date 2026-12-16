# Shader keys and WGSL

Use `./check.sh` for the combined adapter, `./check.sh smoke` for
the direct oracle, `./check.sh build` to verify without reading Rust,
and `./check.sh bench` for alternating optimized assembly timings.

* rc_assemble writes a complete module. The committed 4,720-byte
  prelude must equal the empty producer's output in every oracle run.
  rc_shader_line and rc_shader_origin return line positions. The Rust
  wrapper retains the producer's static name and owns the returned String.
* rc_text_digest uses game/data FNV-1a. rc_text_key selects domain 1 of
  gpu/manifest's SHA-256. rc_key_check distinguishes missing, stale and
  altered rows and the native and baked profiles.
* rc_bundle_begin and rc_bundle_append serialize a table in order.
  rc_bundle_end validates lengths, UTF-8, integer word ordering, duplicates
  and the exact byte boundary before a manifest. rc_bundle_row supplies
  word and key offsets. The host currently retains the BTreeMap, lookup,
  duplicate provenance and the result's allocation. The byte interface
  is limited to u32 lengths.
* rc_key_commit checks the renderer and slot snapshot before any
  publication. rc_prepare_keys and rc_record_selections check timing.
  rc_key_registration and rc_selected_words determine the registration
  path and the displayed tick suffix. Rust traverses registered slots,
  holds the staged result, joins diagnostics and publishes GPU state.
* rc_snippet_pack and rc_snippet_blend handle typed parameters in
  declaration order. A single 32-bit mask limits the number of fields.
  rc_next_token and rc_scope skip nested comments, honor identifier and
  line rules, find declarations and refuse shadowing. Rust supplies
  Data shape validation, token storage and the error callback. K borrows
  token ranges and flags only until it publishes the new text.
* The two definitions of shader_baked_or! remain Rust caller macros.
  Their build-time source suppression needs a separate delivery join.
  The probe in oracle/baked.py builds that profile without the prelude
  and assembly module.

The harness has 138 Rust oracle lines, 135 generated-input harness lines, 44 Rust benchmark lines, 197 K
replay lines, 106 Rust adapter lines and 94 Python setup and probe lines.
The top-level group runner and integration driver are shared.

## Public interface and publication plan

This inventory follows the frozen schema in ../types.lsrk. The ledger records
what is actually integrated. The following names include planned work.
Short ABI names in parentheses are used by the existing joined renderer.

| Rust surface | K surface | Owner and lifetime |
| --- | --- | --- |
| Selection { name, words }, PIXEL_CLEAR | RcSelection, RC_PIXEL_CLEAR | Registration owns UTF-8 and ordered u32 words. The clear has no words. |
| Row { key, text }, Row::new, text_digest, text_key | RcRow, rc_row_new, rc_text_digest, rc_text_key | Table owns the 32-byte key and digest. Hash state is local. |
| TableBuilder::default, insert, merge, table | RcTableBuilder, rc_table_builder_insert, rc_table_builder_merge, rc_table_builder_table | Builder owns ordered rows and first registration bytes until table consumes it. Conflicts preserve the winner. |
| ShaderKeys(pub BTreeMap), encode, decode, key | RcShaderKeys, rc_shader_keys_encode (rc_bundle_begin/append), rc_shader_keys_decode (rc_bundle_end/row), rc_shader_keys_key and rc_key_check | K works on the canonical table image. The Rust facade must expose the mutable tuple field. Manifest tail borrows input. |
| Shader { name, text }, assemble, assemble_with_time, line | RcShader, rc_shader_assemble, rc_shader_assemble_with_time (rc_assemble), rc_shader_line | Static name and delivered String belong to the caller. K owns prefix, splice and line mapping. |
| PreparedKeys, Renderer::prepare_shader_keys, commit_shader_keys | RcPreparedKeys, rc_renderer_prepare_shader_keys, rc_renderer_commit_shader_keys (rc_prepare_keys, rc_key_commit) | Prepared snapshot binds renderer and slot count. Renderer installs only after all rows succeed and the snapshot matches. |
| Renderer::record_selections, shader_origin | rc_record_selections, rc_shader_origin | Renderer owns recording flag and ordered source loans. First match wins. |
| Renderer::materialize_pipelines, requires_pixel_clear | rc_renderer_materialize_pipelines, rc_renderer_requires_pixel_clear | Device owns the eager bit. Renderer owns pixel attachment. |
| FieldBlend::{Blend,Step}, SnippetField { name, blend }, SnippetValue | RcFieldBlend, RcSnippetField, RcParameterReport | Static field order, tags 0 and 1. Report owns output values. |
| ShaderSnippet::keyed, new, module, source, fields, digest | RcShaderSnippet, rc_shader_snippet_keyed, rc_shader_snippet_module, rc_shader_snippet_source, rc_shader_snippet_fields, rc_shader_snippet_digest | Caller lends static source and fields. K checks ordered names against reflected Data and computes or retains digest. |
| ShaderSnippet::pack, blend | rc_shader_snippet_pack, rc_shader_snippet_blend (rc_snippet_pack, rc_snippet_blend) | K owns layout, mask and arithmetic. Caller owns returned bytes and reports. |
| ShaderSnippet::assemble, assemble_seeded | rc_scope, rc_next_token | K owns token spans, declaration flags and output sizing. Seeded behavior is for development only. |
| Registrar::shader_baked, shader_baked_or! (both definitions) | Delivery join in oracle/baked.py | No-op registration. Rust must erase the unevaluated expression at the definition site. |
