# exact-static-web in Laser K

This is an experimental group port. [PLAN.md](PLAN.md) assigns state,
publication and release. [GROUPS.tsv](GROUPS.tsv) gives the complete file
partition. [coverage.csv](coverage.csv) tracks embed and the other
owners keep one ledger each. [facts](facts/README.md) is the lead's
second group. The motion subcrate has its own manifest.

The first ten owners in [the joined build](joined.json) account for
63 paths. The combined check verifies every public web function in
both the native library and Wasm exports. A build proves linkage.
Behavioral coverage comes from the respective group ledgers.

The lead source web/src/route_embed.rs is complete at rung 2. All seven
original tests in web/tests/multi_window_1212.rs passed. Only two
exercise embed, so the file is still at rung 0. [Integration results](research.md#whole-package-integration)
include failures in both packages. No crate-wide replacement is claimed.

## Public interface at the Rust pin

These are target names. Only rows with evidence in a coverage file describe
running K. The module paths below include hidden public reexports. Public
fields keep their names in [types.lsrk](types.lsrk), except Build.out
becomes destination. Tagged payloads use the corresponding fields in the
row, with nested_bytes in ChunkRatchetError.bytes and limit_percent in
limit. Struct and enum copies transfer values, never borrowed pointers.
Owner-backed values share immutable rows until released. All URL types
and timing operations belong to the named dependency.

| Rust path | K counterpart | Owner and state |
|---|---|---|
| `Build` | `WebBuild` | Publication owns options, compiler session and pending result |
| `ColdEntries` | `WebColdEntries` | Publication owns options, compiler session and pending result |
| `Measure` | `WebMeasure` | Publication owns options, compiler session and pending result |
| `DevSession` | `WebDevSession` | Publication owns options, compiler session and pending result |
| `DevSession::default` | `web_dev_session_default` | Publication owns options, compiler session and pending result |
| `DevSession::build_observed` | `web_dev_session_build_observed` | Publication owns options, compiler session and pending result |
| `build` | `web_build` | Publication owns options, compiler session and pending result |
| `build_dev` | `web_build_dev` | Publication owns options, compiler session and pending result |
| `build_in_session` | `web_build_in_session` | Publication owns options, compiler session and pending result |
| `build_recorded` | `web_build_recorded` | Publication owns options, compiler session and pending result |
| `build_recorded_with_measure` | `web_build_recorded_with_measure` | Publication owns options, compiler session and pending result |
| `build_unmeasured` | `web_build_unmeasured` | Publication owns options, compiler session and pending result |
| `build_with_cold_entries` | `web_build_with_cold_entries` | Publication owns options, compiler session and pending result |
| `build_with_page_drawer_for_lab` | `web_build_with_page_drawer_for_lab` | Publication owns options, compiler session and pending result |
| `build_embed` | `web_build_embed` | Publication owns options, compiler session and pending result |
| `build_recorded_embed` | `web_build_recorded_embed` | Publication owns options, compiler session and pending result |
| `check` | `web_check` | Publication owns options, compiler session and pending result |
| `build_with_agent_manifest` | `web_build_with_agent_manifest` | Output stages the sidecar with the site |
| `build_recorded_with_agent_manifest` | `web_build_recorded_with_agent_manifest` | Output stages the sidecar with the site |
| `check_session` | `web_check_session` | Census owns diagnostics and plan admission |
| `check_source` | `web_check_source` | Census owns diagnostics and plan admission |
| `usage` | `web_usage` | Records owns findings and input ranges |
| `why` | `web_why` | Records owns findings and input ranges |
| `RustBakeEntry` | `WebRustBakeEntry` | Data owns read order, known values and refusal text |
| `RustBakeRefusal` | `WebRustBakeRefusal` | Data owns read order, known values and refusal text |
| `RustBakeEntry::new` | `web_rust_bake_entry_new` | Data pins the plan during evaluation |
| `RustBakeEntry::names` | `web_rust_bake_entry_names` | Data pins the plan during evaluation |
| `RustBakeEntry::evaluate` | `web_rust_bake_entry_evaluate` | Data pins the plan during evaluation |
| `RustBakeEntry::fold` | `web_rust_bake_entry_fold` | Data pins the plan during evaluation |
| `RustBakeRefusal::new` | `web_rust_bake_refusal_new` | Data owns error fields and source |
| `RustBakeRefusal::at` | `web_rust_bake_refusal_at` | Data owns error fields and source |
| `Design` | `WebDesign` | Design owns accepted, launch and candidate revisions |
| `SourceEdit` | `WebSourceEdit` | Design owns accepted, launch and candidate revisions |
| `TokenEdit` | `WebTokenEdit` | Design owns accepted, launch and candidate revisions |
| `Design::read` | `web_design_read` | Design pins sources, paint and assets until reset or replacement |
| `Design::launch_copy` | `web_design_launch_copy` | Design pins sources, paint and assets until reset or replacement |
| `Design::accepted_copy` | `web_design_accepted_copy` | Design pins sources, paint and assets until reset or replacement |
| `Design::replacement` | `web_design_replacement` | Design pins sources, paint and assets until reset or replacement |
| `Design::read_session` | `web_design_read_session` | Design pins sources, paint and assets until reset or replacement |
| `Design::read_fragment` | `web_design_read_fragment` | Design pins sources, paint and assets until reset or replacement |
| `Design::publish` | `web_design_publish` | Design pins sources, paint and assets until reset or replacement |
| `Design::prepare` | `web_design_prepare` | Design pins sources, paint and assets until reset or replacement |
| `Design::prepare_token_edit` | `web_design_prepare_token_edit` | Design pins sources, paint and assets until reset or replacement |
| `Design::prepare_ranged_token_edit` | `web_design_prepare_ranged_token_edit` | Design pins sources, paint and assets until reset or replacement |
| `Design::accept_token_edit` | `web_design_accept_token_edit` | Design pins sources, paint and assets until reset or replacement |
| `Design::selected_design` | `web_design_selected_design` | Design pins sources, paint and assets until reset or replacement |
| `Design::source` | `web_design_source` | Design pins sources, paint and assets until reset or replacement |
| `Design::app` | `web_design_app` | Design pins sources, paint and assets until reset or replacement |
| `Design::source_at` | `web_design_source_at` | Design pins sources, paint and assets until reset or replacement |
| `Design::source_overlays` | `web_design_source_overlays` | Design pins sources, paint and assets until reset or replacement |
| `Design::check_imports` | `web_design_check_imports` | Design pins sources, paint and assets until reset or replacement |
| `Design::prepare_source` | `web_design_prepare_source` | Design pins sources, paint and assets until reset or replacement |
| `Design::prepare_source_edit` | `web_design_prepare_source_edit` | Design pins sources, paint and assets until reset or replacement |
| `Design::prepare_checked_source_edit` | `web_design_prepare_checked_source_edit` | Design pins sources, paint and assets until reset or replacement |
| `Design::accept_source` | `web_design_accept_source` | Design pins sources, paint and assets until reset or replacement |
| `Design::reset` | `web_design_reset` | Design pins sources, paint and assets until reset or replacement |
| `TokenEdit::design` | `web_token_edit_design` | Design lends the checked candidate |
| `TokenEdit::requires_reopen` | `web_token_edit_requires_reopen` | Design lends the checked candidate |
| `edit_timing` | `host_timing` | Session host owns timing requests and append |
| `edit_timing::start` | `host_timing` | Session host owns timing requests and append |
| `edit_timing::finish` | `host_timing_json` | Session host owns timing requests and append |
| `build_record` | `records` | Module namespace |
| `chunk_api` | `chunks` | Module namespace |
| `drawing_layout` | `draw` | Module namespace |
| `route_embed` | `embed` | Module namespace |
| `sanitize` | `sanitize` | Module namespace |
| `sdui` | `surfaces` | Module namespace |
| `witness` | `lower` | Module namespace |
| `build_record::Recording` | `WebRecording` | Records validates prior receipt and returns a report |
| `build_record::why` | `web_build_record_why` | Records validates prior receipt and returns a report |
| `build_record::refusal` | `web_build_record_refusal` | Records validates prior receipt and returns a report |
| `chunk_api::CONTEXT` | `WEB_CONTEXT` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::HOIST_THRESHOLD_BYTES` | `WEB_HOIST_THRESHOLD_BYTES` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::MAX_BODY_SPAN_RATIO_PERCENT` | `WEB_MAX_BODY_SPAN_RATIO_PERCENT` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::MAX_SPECIALIZED_BODY_BYTES` | `WEB_MAX_SPECIALIZED_BODY_BYTES` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::FunctionSpan` | `WebFunctionSpan` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::ChunkRatchetError` | `WebChunkRatchetError` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::check_chunk_ratchets` | `web_check_chunk_ratchets` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::close_templates` | `web_close_templates` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::missing_session_helpers` | `web_missing_session_helpers` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::session_names` | `web_session_names` | Chunks owns closure analysis, limits and failure payloads |
| `chunk_api::ChunkCapabilities` | `WebChunkCapabilities` | Chunks owns ordered policy and digest bytes |
| `chunk_api::DocumentCspPolicy` | `WebDocumentCspPolicy` | Chunks owns ordered policy and digest bytes |
| `chunk_api::CspError` | `WebCspError` | Chunks owns ordered policy and digest bytes |
| `chunk_api::build_document_csp` | `web_build_document_csp` | Chunks owns ordered policy and digest bytes |
| `chunk_api::build_document_csp_v2` | `web_build_document_csp_v2` | Chunks owns ordered policy and digest bytes |
| `chunk_api::build_document_csp_with_connect` | `web_build_document_csp_with_connect` | Chunks owns ordered policy and digest bytes |
| `chunk_api::digest` | `web_digest` | Chunks owns ordered policy and digest bytes |
| `chunk_api::inline_digest` | `web_inline_digest` | Chunks owns ordered policy and digest bytes |
| `drawing_layout::Layout` | `WebLayout` | Draw owns surface shapes and writer output |
| `drawing_layout::Layout::from_contract` | `web_layout_from_contract` | Draw owns surface shapes and writer output |
| `drawing_layout::Layout::rust` | `web_layout_rust` | Draw owns surface shapes and writer output |
| `EmbedBuild` | `WebEmbedBuild` | Embed value, also exported at the crate root |
| `route_embed::HistoryMode` | `WebHistoryMode` | Embed owns defaults and mode tags. Caller owns optional tag text |
| `route_embed::HistoryMode::default` | `web_history_default` | Embed owns defaults and mode tags. Caller owns optional tag text |
| `route_embed::EmbedBuild` | `WebEmbedBuild` | Embed owns defaults and mode tags. Caller owns optional tag text |
| `route_embed::EmbedBuild::default` | `web_embed_default` | Embed owns defaults and mode tags. Caller owns optional tag text |
| `route_embed::embed_adapter` | `web_embed_adapter` | Embed selects templates and writes one private result |
| `route_embed::shadow_css` | `web_shadow_css` | Embed selects templates and writes one private result |
| `route_embed::light_scope_css` | `web_light_scope_css` | Embed selects templates and writes one private result |
| `sanitize::admit_url_scheme` | `ct_admit_url_scheme` | Contract types owns URL rules |
| `sanitize::allowed_schemes` | `ct_allowed_schemes` | Contract types owns URL rules |
| `sanitize::allowed_schemes_pattern` | `ct_allowed_schemes_pattern` | Contract types owns URL rules |
| `sanitize::runtime_safe_href_js` | `ct_runtime_safe_href_js` | Contract types owns URL rules |
| `sanitize::UrlRefusal` | `CtUrlRefusal` | Contract types owns URL rules |
| `sanitize::UrlSink` | `CtUrlSink` | Contract types owns URL rules |
| `sanitize::RASTER_DATA_IMAGE_PATTERN` | `CT_RASTER_DATA_IMAGE_PATTERN` | Contract types owns URL rules |
| `sanitize::escape_inline_script` | `web_escape_inline_script` | Sanitize owns sink selection, output or refusal |
| `sanitize::escape_inline_style` | `web_escape_inline_style` | Sanitize owns sink selection, output or refusal |
| `sanitize::image_runtime_js` | `web_image_runtime_js` | Sanitize owns sink selection, output or refusal |
| `sanitize::media_runtime_js` | `web_media_runtime_js` | Sanitize owns sink selection, output or refusal |
| `sanitize::href_runtime_js` | `web_href_runtime_js` | Sanitize owns sink selection, output or refusal |
| `sanitize::route_href_runtime_js` | `web_route_href_runtime_js` | Sanitize owns sink selection, output or refusal |
| `sanitize::fragment_href_runtime_js` | `web_fragment_href_runtime_js` | Sanitize owns sink selection, output or refusal |
| `sanitize::DynamicSanitizeRefusal` | `WebDynamicSanitizeRefusal` | Sanitize owns sink selection, output or refusal |
| `sanitize::DYNAMIC_SVG_CORE_TAGS` | `WEB_DYNAMIC_SVG_CORE_TAGS` | Sanitize owns sink selection, output or refusal |
| `sanitize::DYNAMIC_SVG_LOCAL_DEFS_TAGS` | `WEB_DYNAMIC_SVG_LOCAL_DEFS_TAGS` | Sanitize owns sink selection, output or refusal |
| `sanitize::MATHML_CORE_TAGS` | `WEB_MATHML_CORE_TAGS` | Sanitize owns sink selection, output or refusal |
| `sanitize::admit_dynamic_svg_tag` | `web_admit_dynamic_svg_tag` | Sanitize owns sink selection, output or refusal |
| `sanitize::namespace_svg_def_id` | `web_namespace_svg_def_id` | Sanitize owns sink selection, output or refusal |
| `sanitize::svg_local_ref` | `web_svg_local_ref` | Sanitize owns sink selection, output or refusal |
| `sanitize::admit_dynamic_svg_attr` | `web_admit_dynamic_svg_attr` | Sanitize owns sink selection, output or refusal |
| `sanitize::admit_dynamic_css_value` | `web_admit_dynamic_css_value` | Sanitize owns sink selection, output or refusal |
| `sanitize::admit_mathml_tag_and_attr` | `web_admit_mathml_tag_and_attr` | Sanitize owns sink selection, output or refusal |
| `sdui::publish` | `surfaces` | Surfaces owns immutable modules and measured sizes |
| `sdui::stream` | `surfaces` | Surfaces owns immutable modules and measured sizes |
| `sdui::webview` | `surfaces` | Surfaces owns immutable modules and measured sizes |
| `sdui::HOST_CORE_MJS` | `WEB_HOST_CORE_MJS` | Surfaces owns immutable modules and measured sizes |
| `sdui::CELL_GRAPH_MJS` | `WEB_CELL_GRAPH_MJS` | Surfaces owns immutable modules and measured sizes |
| `sdui::CHART_MJS` | `WEB_CHART_MJS` | Surfaces owns immutable modules and measured sizes |
| `sdui::MATH_MJS` | `WEB_MATH_MJS` | Surfaces owns immutable modules and measured sizes |
| `sdui::DIAGRAM_MJS` | `WEB_DIAGRAM_MJS` | Surfaces owns immutable modules and measured sizes |
| `sdui::SURFACE_HOST_MJS` | `WEB_SURFACE_HOST_MJS` | Surfaces owns immutable modules and measured sizes |
| `sdui::CHUNK1_MAX_BROTLI` | `WEB_CHUNK1_MAX_BROTLI` | Surfaces owns immutable modules and measured sizes |
| `sdui::CHUNK2_MAX_BROTLI` | `WEB_CHUNK2_MAX_BROTLI` | Surfaces owns immutable modules and measured sizes |
| `sdui::COMBINED_MAX_BROTLI` | `WEB_COMBINED_MAX_BROTLI` | Surfaces owns immutable modules and measured sizes |
| `sdui::CHART_MAX_BROTLI` | `WEB_CHART_MAX_BROTLI` | Surfaces owns immutable modules and measured sizes |
| `sdui::COMBINED_WITH_CHART_MAX_BROTLI` | `WEB_COMBINED_WITH_CHART_MAX_BROTLI` | Surfaces owns immutable modules and measured sizes |
| `sdui::MATH_MAX_BROTLI` | `WEB_MATH_MAX_BROTLI` | Surfaces owns immutable modules and measured sizes |
| `sdui::DIAGRAM_MAX_BROTLI` | `WEB_DIAGRAM_MAX_BROTLI` | Surfaces owns immutable modules and measured sizes |
| `sdui::emit_module_js` | `web_emit_module_js` | Surfaces owns immutable modules and measured sizes |
| `sdui::brotli_size` | `web_brotli_size` | Surfaces owns immutable modules and measured sizes |
| `sdui::stream::EXACT_STREAM_MJS` | `WEB_EXACT_STREAM_MJS` | Surfaces owns stream ordering, templates, policy and integrity |
| `sdui::stream::EXACT_STREAM_MAX_BROTLI` | `WEB_EXACT_STREAM_MAX_BROTLI` | Surfaces owns stream ordering, templates, policy and integrity |
| `sdui::stream::sha256_b64` | `web_sha256_b64` | Surfaces owns stream ordering, templates, policy and integrity |
| `sdui::stream::StreamingHeadConfig` | `WebStreamingHeadConfig` | Surfaces owns stream ordering, templates, policy and integrity |
| `sdui::stream::StreamingHeadOutput` | `WebStreamingHeadOutput` | Surfaces owns stream ordering, templates, policy and integrity |
| `sdui::stream::emit_streaming_document_head` | `web_emit_streaming_document_head` | Surfaces owns stream ordering, templates, policy and integrity |
| `sdui::stream::emit_deferred_slot_template` | `web_emit_deferred_slot_template` | Surfaces owns stream ordering, templates, policy and integrity |
| `sdui::stream::exact_stream_brotli_bytes` | `web_exact_stream_brotli_bytes` | Surfaces owns stream ordering, templates, policy and integrity |
| `sdui::webview::WEBVIEW_BRIDGE_MJS` | `WEB_WEBVIEW_BRIDGE_MJS` | Surfaces owns bridge and measured size |
| `sdui::webview::WEBVIEW_BRIDGE_MAX_BROTLI` | `WEB_WEBVIEW_BRIDGE_MAX_BROTLI` | Surfaces owns bridge and measured size |
| `sdui::webview::webview_bridge_brotli_bytes` | `web_webview_bridge_brotli_bytes` | Surfaces owns bridge and measured size |
| `witness::canonical_artifact_bytes` | `web_canonical_artifact_bytes` | Lower owns canonical bytes, body hashes and validation order |
| `witness::BodyWitness` | `WebBodyWitness` | Lower owns canonical bytes, body hashes and validation order |
| `witness::LoweringWitness` | `WebLoweringWitness` | Lower owns canonical bytes, body hashes and validation order |
| `witness::canonical_artifact_digest` | `web_canonical_artifact_digest` | Lower owns canonical bytes, body hashes and validation order |
| `witness::build_witness_for_files` | `web_build_witness_for_files` | Lower owns canonical bytes, body hashes and validation order |
| `witness::build_witness` | `web_build_witness` | Lower owns canonical bytes, body hashes and validation order |
| `witness::validate_witness` | `web_validate_witness` | Lower owns canonical bytes, body hashes and validation order |

## Lead boundary

The embed writer API uses u32 history tags (Document 0, Memory 1, Hash 2),
UTF-8 byte slices and an exclusive output slice. HistoryMode defaults to 0.
EmbedBuild defaults to history 1 and absent custom element. The caller
retains text. Each call returns an i64 prefix length or an ordinary negative
status as described in PLAN.md. The caller discards the buffer on failure.
A trap loses the draft and the charge. The browser runs the generated JS.

K selects the standalone and mounted defaults, quotes URLs, chooses the
script, rewrites selectors and owns the output size and all splice points.
The Rust compatibility enums and option fields transport tags and owned
text. The adapter loans initialized storage and moves the approved prefix
into a String. For a long host string, web_embed_offer grants up to 65,536
bytes at a time. web_embed_piece returns a length and two u32 words giving
input consumed and output start. The adapter advances by those counts.
K writes the light hash in phase 5 and its rules in phase 4. Phases 0–2
write the corresponding history adapter and 3 writes shadow CSS. A bad
phase, undersized progress array or incomplete nonfinal loan returns -3.
Keep all pieces private until the last succeeds. Release a failed draft
in full. There is no filesystem, network or browser request in this owner.

## Reproduction

Set LASER, LASER_LEAN_CHECK, K_PIN or LASER_PIN, EXACT3_PIN, RUST_TREE,
CARGO_TARGET_DIR and LASER_CACHE_DIR. Use the Rust tree's pinned toolchain.
The standalone oracle links release rlibs with CARGO_PROFILE_RELEASE_LTO
disabled, as required for linking with rustc on macOS. K and the Rust
code retain release optimization. Build outputs go under CARGO_TARGET_DIR/webcheck. The commands require
Python 3, Node, kmutate, the K toolchain and the local Cargo cache. The
original integration tests have further tool and platform requirements.

* `./check.sh` checks the inventory and interfaces, runs all landed
  groups in dependency order and builds one native library and one Wasm
  module. Group failures survive in combined.json and the exit code.
  Other writers' checks run in scratch mirrors. The combined build
  replays the embed ABI from the same Wasm module as the other groups.
  `./check.sh joined` runs the inventory, interface and combined build
  steps alone. Its log is under CARGO_TARGET_DIR/webcheck/joined.json.
  `./check.sh groups chunks styles` runs a named subset in dependency
  order. It retains all exit codes in a checks-*.json file under the
  same scratch directory. The default runs every group.
* The embed check verifies native64 and wasm32 with Lean, links stock Rust,
  regenerates and checks vectors, runs native comparisons and bypass
  controls, replays all three K arms, runs Wasm and sweeps mutations. It
  also links the adapter into a scratch copy of exact-static-web and runs
  its original tests and exact-web-routes-check. Failures return nonzero
  and stay in evidence.json. On this offline Linux lane use
  `WEB_NO_NETWORK=1 ./check.sh` to deny Internet sockets with libseccomp.
  There are no test filters in this full run. The Node fixture's fixed
  temporary path is redirected into the assigned temporary directory.
  On failures the command retains each package's original result and
  separately reruns the failed cases against stock Rust in another copy.
  See stock.json and oracle/failures. An unsuccessful doc target also gets
  an isolated retry. Neither comparison can turn a failure into a pass.
* `./check.sh vectors` checks through the fixed mutation suite and Wasm,
  writing differential evidence only. `./check.sh k` builds and replays
  with no Rust source tree. `./check.sh mutations` runs the exhaustive K
  sweep separately against mutation-survivors.tsv.
* `./check.sh interfaces` exercises imports of every frozen record in two
  K modules, checks every field after a round trip and records the three
  K arms and Wasm in interfaces.json. The full command also runs this.
* `./check.sh capture` obtains the build-time stylesheet inputs from the
  five original tests calling the writers. `./check.sh harvest` then
  records the answers from the original release library. The normal check
  compares the observed calls and the regenerated answers with both files.
  The TSVs carry byte strings in hex. A terminal tab encodes a final
  empty field for a blank stylesheet or a zero-byte Document result.
* `./check.sh bench` prints one warm pair and nine alternating pairs over
  the history and stylesheet batch. Each arm returns owned strings and
  consumes the same bytes. A separate set of nine Rust against Rust pairs
  measures host variation. See baseline.json for raw timing and memory.

The Rust adapter is 126 lines. The three Rust oracle drivers are 448 lines
including the bypass probe. The private K replay is 156 lines, Python
orchestration is 1,134, the Wasm and Node probes are 84 and the shell entry
is 14. Generated bindings and temporary test sources stay in scratch.
All of this scaffolding is excluded from coverage.
