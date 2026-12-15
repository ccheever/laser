# Static web chunks

This group owns the four paths in [coverage.csv](coverage.csv). The interface
follows [the web plan](../PLAN.md). The coverage table records which parts of
this design have executable evidence.

| Rust in web/src | K counterpart | State and publication |
|---|---|---|
| chunk_api::CONTEXT | WEB_CONTEXT | immutable context spelling |
| HOIST_THRESHOLD_BYTES | WEB_HOIST_THRESHOLD_BYTES | immutable byte limit |
| MAX_BODY_SPAN_RATIO_PERCENT | WEB_MAX_BODY_SPAN_RATIO_PERCENT | immutable percentage |
| MAX_SPECIALIZED_BODY_BYTES | WEB_MAX_SPECIALIZED_BODY_BYTES | immutable byte limit |
| FunctionSpan | WebFunctionSpan | caller supplies parallel nested and byte columns |
| ChunkRatchetError | WebChunkRatchetError | K writes first failure and payload |
| check_chunk_ratchets | web_check_chunk_ratchets | K accumulates nested bytes and checks exact ratio |
| chunk_closure::session_names | web_session_names | K owns bound and written name sets |
| analyse, Free | web_chunks_analyse, private reference rows | K retains byte positions, writes and shorthand flags |
| close_templates, close_with | web_close_templates | K owns the analysis batch, live names, modules and sorted context |
| missing_session_helpers | web_missing_session_helpers | K intersects unresolved names with required helpers |
| chunk_policy::digest, inline_digest | web_digest, web_inline_digest | K owns hash and encoding scratch |
| inline_scripts | web_inline_scripts | K selects ordered script body spans over borrowed HTML |
| ImportMap | WebSpan and digest row | publication lends an optional range per file |
| policies | web_policies | K builds ordered policy entries and returns the first refusal |
| ChunkCapabilities | WebChunkCapabilities | caller supplies Wasm and verified worker flags |
| CspError | WebCspError | K selects InvalidDigest or InvalidFrameOrigin |
| DocumentCspPolicy | WebDocumentCspPolicy | caller supplies script, style, frame and capability tables |
| build_document_csp | web_build_document_csp | K validates and writes the base header |
| build_document_csp_with_connect | web_build_document_csp_with_connect | K admits and deduplicates origins in first-use order |
| build_document_csp_v2 | web_build_document_csp_v2 | K validates all hashes before frame origins and emits all directives |

Use the shared declarations in ../types.lsrk once. Each call borrows input
and result storage until return. K releases private scratch on return. The
caller publishes only a successful prefix, discards rejected scratch and
can retry with more space. No operation suspends or retains a host address.

Run `./check.sh` with the port environment and RUST_TREE pointing to the
pinned Exact3 source. `./check.sh replay` needs no Rust. `./check.sh bench`
prints the ratchets256 comparison. The first slice compiles the original
ratchet definitions verbatim in a standalone harness (35 Rust lines plus
29 benchmark lines). There is no adapter in this slice.
