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

The harness has 138 Rust oracle lines, 135 generated-input harness lines, 42 Rust benchmark lines, 197 K
replay lines, 106 Rust adapter lines and 94 Python setup and probe lines.
The top-level group runner and integration driver are shared.
