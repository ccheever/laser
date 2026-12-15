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
for paired measurements. The named workload is deferred template generation
for the safe island fixture, with full output consumption and fresh result
storage on each call. Report elapsed nanoseconds and process peak RSS.
