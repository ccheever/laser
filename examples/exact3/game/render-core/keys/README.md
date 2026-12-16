# Shader keys and WGSL

Use the pinned environment with LASER, LASER_LEAN_CHECK and their
matching K_PIN or LASER_PIN. Put LASER_CACHE_DIR and CARGO_TARGET_DIR
outside the checkout. For comparison set RUST_TREE to the pinned
Exact3 checkout and EXACT3_PIN to its commit. Use the toolchain it
requests. The runner expects Python 3.9+, Node, Cargo, rustc and the
workspace's build tools on PATH with Cargo dependencies cached. The
integration run puts `$HOME/.bun-1.4.5/bin` first and checks Bun 1.4.5
before starting. If the directory is absent, supply that Bun on PATH.
The registration test runs unchanged. On macOS the baked probe
uses the Metal tools selected by Xcode or the Rust build's
EXACT_METAL_TOOLCHAIN and EXACT_METAL_SDK_MACOSX overrides. If
xcrun cannot start Metal, the runner also checks for a mounted,
sealed, read-only Apple Metal toolchain. It installs nothing.
The check prints its staging directory. All generated evidence and
samples land under that copy of keys. To publish a run, review its
output and copy the resulting files into the checkout after it exits.

| Command | Work |
| --- | --- |
| `./check.sh` | Compare the vendored text provider, replay the unmodified oracle, run mutation controls and generated cases, then test the joined overlay and baked profile. Writes evidence.json in the staged copy. |
| `./check.sh build` | Verify and compile the native archive and Wasm module without a Rust tree. |
| `./check.sh smoke` | Compare committed vectors with linked Rust, then run optimized, sanitizer, Pilot and Wasm replay. |
| `./check.sh bench` | Alternate shipping Rust, K and flat Rust assembly, then measure peak resident bytes in separate processes. Writes staged oracle/paired.csv and oracle/memory.csv. |
| `./oracle/sweep.sh WORK builder table` | Sweep named source stems with kmutate. WORK is the absolute path after `Logs in` from smoke. Sweep only changed inputs. |

The lead's aggregate check sets RC_JOIN_CHECK=1 and performs the integration
once itself. The local check stages the same shared providers, types and
ordered sources through ../oracle/join.py. It calls ../oracle/adapter/overlay.py
on a scratch copy. The original Rust tests and provider files stay unchanged.
The standalone group stages the same three shared modules in
oracle/keys_group.py. The registration snapshot test runs both in the
join and via actual sibling imports. The integration check suppresses
each binding in a positive witness, then changes each answer after
the call succeeds. oracle/facade.rs uses the public Rust renderer and
compares its output before and after porting, so shader_origin also
has a positive call and snippet coverage works without a live GPU.
The client compares both registration refusal messages too.

The full check prints a `Clean replay in` path before its directed faults.
From the render-core directory, run
`python3 keys/oracle/mutate.py "$WORK" tokens.lsrk` with WORK set to that
path. The check repeats this command against the restored replay with
the original source and with the T3 inner comment opener fault.

The production ledger uses wc -l. The lead's older manifest counts a
terminal empty row too. The runner checks both counts against each Rust
file in each group's ledger. It supplies the inventory units only to
the temporary manifest reader and restores every staged ledger after
integration. See NOTES.md.
The macro definitions in baked.rs have no K counterpart. The baked
delivery check earns test coverage only.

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
  length before releasing keys. K also formats the missing-selection
  and unrecorded-registration diagnostics. Rust joins named part lists
  and updates live renderer and GPU slots.
* The committed 4,720-byte prelude is compared against Rust. Shape
  reflection and the static Rust source and field references are host
  inputs. K checks shape and name order, owns the snippet descriptor,
  packs raw words and interpolates. K allocates token pairs and flags,
  then reports output size or a shadowed source span. The host delivers
  String, Vec and panic values. The 32-bit step mask follows the game
  workspace's checked arithmetic in both profiles. Generated comparisons
  compare arithmetic NaNs by class. They compare all other lanes, both
  signed zeros and verbatim step words by bits.
* The shader adapter lends at most 64 KiB of source per call. K writes
  its prelude and the chunk on every call. Rust keeps one prefix, joins
  the K-written bytes and checks UTF-8 once after assembly. Total
  lengths stay host-sized. This path permits a source and result larger
  than the u32 limit on any individual K slice.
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
| Registrar::shader_baked, shader_baked_or! (both definitions) | No K counterpart | No-op registration. Rust must erase the unevaluated expression at the definition site. |


## Scaffolding

The Rust oracle has 296 lines of vector harvesting, 322 lines of
generated comparisons, 46 lines in the public facade probe and 48
benchmark lines. The adapter fragments have 339 Rust lines. The group
also has 483 K test lines, 702 Python lines and 22 shell lines including
the sweep and check entry points. No scaffolding counts toward coverage.
See research.md for the mutation protocol, failed trials and remaining
integration work.
