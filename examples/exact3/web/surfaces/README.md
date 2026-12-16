# Static web SDUI

The interface follows the [web plan](../PLAN.md). Coverage records which
parts run. Each call owns its private scratch until return. The caller
lends immutable UTF-8 bytes, span rows and exclusive output storage. K
chooses the published prefix. Discard scratch on any negative result and
retry the entire call on capacity failure. No references escape the call.

| Rust item under web/src/sdui | K counterpart | State and release |
|---|---|---|
| publish, stream, webview | publish, stream and asset sources in the joined module | No module state |
| HOST_CORE_MJS, CELL_GRAPH_MJS, CHART_MJS, MATH_MJS, DIAGRAM_MJS, SURFACE_HOST_MJS | web_surfaces_asset tags 0 through 5 | Immutable source bytes |
| CHUNK1_MAX_BROTLI, CHUNK2_MAX_BROTLI, CHART_MAX_BROTLI, MATH_MAX_BROTLI, DIAGRAM_MAX_BROTLI | web_surfaces_limit tags 0 through 4 | Immutable byte ceilings |
| COMBINED_MAX_BROTLI, COMBINED_WITH_CHART_MAX_BROTLI | web_surfaces_limit tags 8 and 9 | Combined ceilings |
| emit_module_js | web_emit_module_js | K retains quote, escape and previous byte during emission |
| brotli_size | web_surfaces_brotli_size | Needs a K Brotli quality 11 encoder with window 22 |
| webview::WEBVIEW_BRIDGE_MJS, WEBVIEW_BRIDGE_MAX_BROTLI | web_surfaces_asset and web_surfaces_limit tag 6 | Immutable bridge and ceiling |
| webview::webview_bridge_brotli_bytes | web_webview_bridge_brotli_bytes | Depends on encoder |
| stream::EXACT_STREAM_MJS, EXACT_STREAM_MAX_BROTLI | web_surfaces_asset and web_surfaces_limit tag 7 | Immutable bootstrap and ceiling |
| stream::exact_stream_brotli_bytes | web_exact_stream_brotli_bytes | Depends on encoder |
| stream::sha256_b64 | web_sha256_b64 | chunks owns digest and codec scratch |
| stream::StreamingHeadConfig | WebStreamingHeadConfig | Caller lends import triples, source, optional CSS and origins |
| stream::StreamingHeadOutput | WebStreamingHeadOutput | K commits head, policy, map hash and SRI together |
| stream::emit_streaming_document_head | web_emit_streaming_document_head | K orders imports and integrity, escapes, hashes and admits CSP |
| stream::emit_deferred_slot_template | web_emit_deferred_slot_template, web_surfaces_error | K checks ID and body before emitting a template |
| publish::plan_uses_sdui | web_plan_uses_sdui | Facts lends fetch headers and semantic literals |
| publish::push_surface_attr | web_push_surface_attr | Projection appends K's selected attribute |
| publish::rewrite_dynamic_styles_to_cssom | web_rewrite_dynamic_styles_to_cssom | K owns replacements and idempotence |
| publish::attach | web_surfaces_attach | K drafts asset, region, document and manifest updates, publication retains file table |

Run `./check.sh` with RUST_TREE pointing at the pinned checkout and the
compiler and build environment in PORTING.md. Use `./check.sh bench`
for paired measurements. The three workloads below use fresh result storage on each call and
consume the entire output. The benchmark reports elapsed nanoseconds
and combined process peak RSS.

### Measurement plan

Before measuring, compare the safe-island template, a Unicode module,
and style rewriting with a fresh result on every call. Alternate Rust and
K order across seven measured pairs after warmup. Consume every byte.
Repeat the Rust workload for a noise control. Report the median paired
change and the range of the seven changes. Record combined child peak
RSS and output capacity separately. A range crossing zero cannot support
replacement. Treat integrated build costs as unresolved until measured
with the other web groups.

### Calling the writers

All span tables use pairs of u32 words (start, byte length). Slice lengths
are u32. Output lengths are i64, with -1 for capacity, -2 for malformed
UTF-8 and -3 for malformed rows or tags. CSP codes -4 and -5 mean invalid
digest and invalid frame origin. Template errors -6 through -8 have
public messages from web_surfaces_error. The adapter maps these codes
to the three static strings required by the Rust return type.

* web_emit_streaming_document_head takes spans for URL, CSS, sorted
  (specifier, URL, digest) triples and frame origins. CSS presence is a
  separate flag. Reserve at least two scratch words per script hash,
  style hash and origin. Four cumulative ends partition the output.
  Only a nonnegative length commits those fields.
* web_surfaces_attach takes a byte store, spans for each path and binary
  body, the number of files, then document paths in strictly increasing
  order at the end of the same span table. Binary files may contain
  invalid UTF-8. The K draft owns a heap, a sorted four-word file index,
  a manifest buffer, four byte workspaces, scratch spans and two rename
  tables. Each rename takes eight words. Each successful call returns
  the number of active index rows, each a path span and data span over
  the heap. Only these rows are published. The caller may discard all
  temporary buffers after consuming them. Rejected work commits nothing.
* The Rust adapter under oracle/adapter runs only on a scratch copy.
  It reconstitutes the eight immutable module files and the ceilings
  from K before the build. Runtime emission, selection and publication
  go through the K ABI. Rust still owns the surrounding web pipeline,
  plan lookups, buffers at the ABI, and the Brotli compressor. It has
  the same compression body and calls K to emit its input. No size
  lookup or Rust compression function exists in the K graph.

### Checks and scaffolding

Run from the group directory with the lane environment sourced, or
supply LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, K_PIN and EXACT3_PIN. Use Rust 1.100.1. Cargo runs offline
and locked. Keep the reference and test builds in separate directories
under CARGO_TARGET_DIR to avoid a path dependency being replaced while
the Rust oracle links. Outside a lane, the command also accepts the
shared environment with EXACT3_BASE as the read-only Rust source and
creates missing output and cache directories in temporary storage.

The probes under repro are intentionally unresolved until the output
and publication providers land. They are excluded from the source join.
Use `$LASER check repro/brotli.lsrk` and `$LASER check repro/p2.lsrk` to
see the missing names. The desired signatures are provisional.

| Command | Scope |
|---|---|
| ./check.sh | Rebuild vectors in scratch, compare with the committed answers, run differential checks and unmodified integrated suites, write evidence.json and exit nonzero on suite failure |
| ./check.sh replay | Replay committed vectors and K refusal cases without a Rust tree |
| ./check.sh portable | Also build native and Wasm with Lean, run Wasm in Node and check the combined mutation |
| ./check.sh differential | Include the pinned Rust reference, eight generated comparisons and batched publication, the adapter bypass probe and the lead join. Write differential.json in scratch |
| ./check.sh mutate | Sample five changes per production K file |
| ./check.sh audit | Apply kmutate’s default budget to each K file listed by a complete row, compare committed vectors in the copy and check the survivor ledger |
| ./check.sh bench | Rebuild the archive and print the paired samples and RSS |

The last full run is in [evidence.json](evidence.json). The earlier
replay after the chunks merge is in [merged-evidence.json](merged-evidence.json).
The initial mutation outcomes and the individual retests are in
[audit-initial.json](audit-initial.json). See [audit.json](audit.json)
for the latest default campaign.

The 1,011 top-level K lines are the implementation. The nine vendored
modules match snapshot 006 unchanged. The group check compares them
byte for byte. The harness has 1,439 top-level source lines under
oracle plus the 76-line bypass probe. The adapter has 214 lines including
the asset extractor and compiler wrapper. Generated bindings, committed
vectors, the harness and the adapter earn no implementation credit.
