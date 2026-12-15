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
| chunk_closure::session_names | web_session_names | Partial. K collects bound and written name sets |
| analyse, Free | web_chunks_analyse, private reference rows | Partial. K retains byte positions, writes and shorthand flags |
| close_templates, close_with | web_close_templates | Partial. K builds the analysis batch, live names, modules and sorted context |
| missing_session_helpers | web_missing_session_helpers | Partial. K intersects unresolved names with required helpers |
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

The public descriptors above are projected to flags, span lists and status
codes at the ABI. See [NOTES.md](NOTES.md) for layouts. K owns both ratchet
errors and all policy logic, including UTF-8 errors, HTML scanning, import
map exclusion, digest checks and document ordering. The adapter packs rows,
grows output buffers and reconstructs Rust values. Source and result stores
must fit the plan's u32 lengths. The JS implementation handles a limited
fragment. Production integration retains the entire Rust closure module
and its Oxc parser. See [research.md](research.md) for known differences.

## Running

Use the pinned environment from the brief. Set RUST_TREE to the Exact3
checkout. The scripts
use the configured compiler, Lean checker, Cargo target, caches, pins
and Rust toolchain. All generated source, binaries, logs and disposable
trees go under the scratch Cargo target. Run from this group directory.

* `./check.sh` regenerates and checks the oracle, runs the differential
  checks, builds with embed and runs the mutation campaign. It gates the
  claimed rungs and writes evidence.json. Any rung 3 claim automatically
  enables the full integration run.
* `./check.sh full` runs all of the above plus unfiltered Cargo suites for
  three packages in an adapted disposable tree. It fails on any suite
  failure. Allow space for linking the entire web suite.
* `./check.sh differential` stops after differential and bypass checks.
  This writes only the first two rungs to evidence.json.
* `./check.sh replay` needs no Rust sources. It consumes committed vectors
  on optimized native, sanitized native and Pilot. `js-replay` selects
  only closure tests. `joined` checks the lead build with embed.
* `./check.sh mutate` runs kmutate on every production implementation.
  Each site runs a checked native build of the affected replay family
  from the mutated copy. The clean and combined-seed replays still use
  laser test. See [mutation-survivors.tsv](mutation-survivors.tsv) for equivalences.
* `./check.sh repro` separately demonstrates the open escaped-identifier
  failure. Its Rust control passes and its K comparison fails.
* `./check.sh bench` prints raw pairs for ratchets256.

Scaffolding outside coverage includes 1,001 Rust lines for probes, oracle,
generators and benchmark, 558 Python lines for harnesses, 195 K fixture
lines, 14 JavaScript lines for Wasm, and an adapter of 190 Rust and ten
Python lines. The separate reproducer adds seven Rust and five K lines.
Counts exclude generated bindings, vector data and the shell launcher.
