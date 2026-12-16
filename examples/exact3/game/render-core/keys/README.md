# Shader keys and WGSL

Use the pinned environment with RUST_TREE pointing at Exact3 and
CARGO_TARGET_DIR and LASER_CACHE_DIR in scratch. Run from this directory.

| Command | Work |
| --- | --- |
| `./check.sh` | Compare the vendored text provider, replay the unmodified oracle, run mutation controls and generated cases, then test the joined overlay and baked profile. Writes evidence.json here. |
| `./check.sh build` | Verify the group with Lean on both targets without reading Rust. |
| `./check.sh smoke` | Compare committed vectors with linked Rust, then run optimized, sanitizer, Pilot and Wasm replay. |
| `./check.sh bench` | Alternate shipping Rust, K and flat Rust assembly, then measure peak resident bytes in separate processes. Updates oracle/paired.csv and oracle/memory.csv. |
| `./oracle/sweep.sh WORK builder table` | Sweep named source stems with kmutate. WORK is the absolute scratch path printed by smoke. Pass all stems from sources.order for a full sweep. |

The lead's aggregate check sets RC_JOIN_CHECK=1 and performs the integration
once itself. The local check stages the same shared providers, types and
ordered sources through ../oracle/join.py. It calls ../oracle/adapter/overlay.py
on a scratch copy. The original Rust tests and provider files stay unchanged.
The standalone group stages the same three shared modules in
oracle/keys_group.py. The registration snapshot test runs both in the
join and via actual sibling imports. The integration check suppresses
each binding in a positive witness. For keyed.rs and the selection
encoder it also changes each answer after the call succeeds.

## Ownership and limits

* Each builder has one opaque byte image. The prefix is a canonical
  EXGSKEY1 table. Each sorted row has a counted UTF-8 origin after the
  prefix. K builds candidate rows, origins and counted errors in three
  arenas, retaining the first origin for duplicates. It publishes an
  entire image and all conflicts together. Short buffers receive no writes.
* Table words compare as integers. Names compare as UTF-8 bytes. Lookup
  uses the same checked row layout as merge. The public Rust tuple field
  is still a mutable BTreeMap. Conversion to and from this ABI costs
  extra traversal and allocation. The builder does not keep a Rust map.
* A renderer lends its committed slot count and an ordered slice of
  RcRegistrationState headers. K checks the renderer, dense slot sequence
  and agreement with RcUniformState before preparing and again before
  committing. Only the individual registration's selector 0 appends
  displayed time words. An RcSelection limits each word loan to its
  checked offset and count. The host supplies one response per slot. K joins
  errors or publishes a checked table and key image with an RcPreparedKeys
  header. Commit rechecks renderer identity, slot count, offsets and
  length before releasing keys. Only the host can update live GPU slots.
* The committed 4,720-byte prelude is compared against Rust. Shape
  reflection and the static Rust source and field references are host
  inputs. K checks shape and name order, owns the snippet descriptor,
  packs raw words and interpolates. K allocates token pairs and flags,
  then reports output size or a shadowed source span. The host delivers
  String, Vec and panic values. The 32-bit step mask follows the game
  workspace's checked arithmetic in both profiles.
* The delivery join drops prelude, assembly and time splice code. Both
  Rust macro definitions and the empty baked registrar method remain.
  There is no K macro implementation. All registration images and
  contiguous slices are limited to u32 byte offsets. Never resume from
  a trapped candidate. Release local scratch at return.

## Public interface

The shared records come from ../types.lsrk. Short names in parentheses
are the ABI entries consumed by the joined Rust facade. The schema lists
the target representation even where the host still owns a field.

| Rust surface | K surface | Owner and lifetime |
| --- | --- | --- |
| Selection { name, words }, PIXEL_CLEAR | RcSelection, RC_PIXEL_CLEAR | Registration owns UTF-8 and ordered u32 words. The clear has no words. |
| Row { key, text }, Row::new, text_digest, text_key | RcRow, rc_row_new, rc_text_digest, rc_text_key | Table owns the 32-byte key and digest. Hash state is local. |
| TableBuilder::default, insert, merge, table | RcTableBuilder, rc_table_builder_insert, rc_table_builder_merge, rc_table_builder_table | Builder owns ordered rows and first registration bytes until table consumes it. Conflicts preserve the winner. |
| ShaderKeys(pub BTreeMap), encode, decode, key | RcShaderKeys, rc_shader_keys_encode (rc_bundle_begin/append), rc_shader_keys_decode (rc_bundle_end/row), rc_shader_keys_key and rc_key_check | K works on the canonical table image. The Rust facade must expose the mutable tuple field. Manifest tail borrows input. |
| Shader { name, text }, assemble, assemble_with_time, line | RcShader, rc_shader_assemble, rc_shader_assemble_with_time (rc_assemble), rc_shader_line | Static name and delivered String belong to the caller. K owns prefix, splice and line mapping. |
| PreparedKeys, Renderer::prepare_shader_keys, commit_shader_keys | RcPreparedKeys, rc_keys_snapshot, rc_renderer_prepare_shader_keys, rc_renderer_commit_shader_keys (rc_prepare_keys, rc_key_commit) | Prepared snapshot binds renderer and slot count. Renderer installs only after all rows succeed and the snapshot matches. |
| Renderer::record_selections, shader_origin | rc_record_selections, rc_shader_origin | Renderer owns recording flag and ordered source loans. First match wins. |
| Renderer::materialize_pipelines, requires_pixel_clear | Pending device and renderer ownership | Device owns the eager bit. Renderer owns pixel attachment. |
| FieldBlend::{Blend,Step}, SnippetField { name, blend }, SnippetValue | RcFieldBlend, RcSnippetField, RcParameterReport | Static field order, tags 0 and 1. Report owns output values. |
| ShaderSnippet::keyed, new, module, source, fields, digest | RcShaderSnippet, rc_shader_snippet_keyed, rc_shader_snippet_module, RcShaderSnippet.digest and count, host static accessors | Caller lends static source and fields. K checks ordered names against reflected Data and computes or retains digest. |
| ShaderSnippet::pack, blend | rc_shader_snippet_pack (rc_snippet_pack), rc_snippet_blend | K owns layout, mask and arithmetic. Caller owns returned bytes and reports. |
| ShaderSnippet::assemble, assemble_seeded | rc_scope, rc_next_token | K owns token spans, declaration flags and output sizing. Seeded behavior is for development only. |
| Registrar::shader_baked, shader_baked_or! (both definitions) | Delivery join in oracle/baked.py | No-op registration. Rust must erase the unevaluated expression at the definition site. |


## Scaffolding

The Rust oracle has 286 lines of vector harvesting, 213 lines of
generated comparisons and 48 benchmark lines. The adapter fragments
have 305 Rust lines. The group also has 479 K test lines, 403 Python
lines including the scratch overlay and 11 shell lines for the sweep.
No scaffolding is included in coverage. See research.md for the mutation
protocol, failed trials and remaining integration work.
