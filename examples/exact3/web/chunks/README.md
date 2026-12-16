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
| chunk_closure::module | web_chunks_parser_error, web_chunks_block_error | Oxc supplies parser fields and semantic facts on the general path. K locates unclosed blocks in the standalone fragment and formats the first error |
| chunk_closure::session_names | web_chunks_resolve(0), web_session_names | Partial. K collects bound and written name sets |
| analyse, Free | web_chunks_free, web_chunks_analyse | Partial. K retains byte positions, writes and shorthand flags |
| close_templates, close_with | web_chunks_resolve(1), web_close_templates | Partial. K builds the analysis batch, live names, modules and sorted context |
| missing_session_helpers | web_chunks_resolve(2), web_missing_session_helpers | Partial. K intersects unresolved names with required helpers |
| chunk_policy::digest, inline_digest | web_digest, web_inline_digest | K owns hash and encoding scratch |
| inline_scripts | web_inline_scripts | K selects ordered script body spans over borrowed HTML |
| ImportMap | WebSpan or u64 endpoints and digest row | publication lends an optional range per file |
| policies | web_policies | K builds ordered policy entries and returns the first refusal |
| Larger policy inputs and outputs | web_chunks_hash_page, web_chunks_html, web_chunks_header, web_chunks_error_page | K requests byte ranges, owns SHA state, scanning, validation, deduplication and output fragments |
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

K validates UTF-8, scans HTML, excludes the import map, checks hashes,
orders keys and selects errors. For connect origins it retains first use.
For documents it validates in input order and selects the last row per
filename. Each sort uses a heap of span descriptors with row number as
the tie breaker.

The adapter lends bytes, packs rows, grows outputs and reconstructs Rust
values. Document pages hold up to 16 MiB or 65,536 rows. K returns sorted
triples per page. The adapter inserts results into the caller's serde_json
map in page order and discards it if a later page fails. A larger row
uses 64 KiB windows with u64 coordinates. The same window protocol
handles large digests, inline scans, headers and filenames. A CSP table
uses this path when its bytes plus 16 bytes per word exceed 16 MiB.
Every individual slice fits u32. A row and its completed output can
exceed 4 GiB on a 64-bit host with sufficient memory.

The standalone JavaScript fragment supports ASCII identifiers and
retains source offsets. For arbitrary modules the integrated adapter
calls oxc_parser and oxc_semantic. It packs raw parser fields, scope
and reference rows into one batch, whose byte and word counts must each fit u32.
K selects the first function, reduces writes by binding, checks for
context declarations and destructuring, unites live names, sorts
insertion points and emits the templates and context. It also selects
the first parser error and renders its full Debug text. The adapter
decodes the result and associates templates with the caller's keys.
The test-only callback receives the session names from K. See
[the lead request](NOTES.md#for-the-lead) for the open js-ast dependency.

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
* `./check.sh large` checks a 4 GiB valid origin twice and compares the
  full CSP with Rust. Allow more than 12 GiB of free RAM for the input
  and both outputs. The ordinary gate also tests a single document
  crossing 4 GiB and an invalid 4 GiB origin using zero-filled virtual
  memory, plus a forced small-window header comparison.
* `./check.sh full` runs all of the above plus unfiltered Cargo suites for
  three packages in an adapted disposable tree. It fails on any suite
  failure. Allow space for linking the entire web suite.
* `./check.sh differential` stops after differential and bypass checks.
  This writes only the first two rungs to evidence.json. Each generated
  comparison must observe its K export return through the generated ABI.
  A test-only binding also injects corrupt return values. The integrated
  crate links the ordinary binding.
* `./check.sh replay` needs no Rust sources. It consumes committed vectors
  on optimized native, sanitized native and Pilot. `js-replay` selects
  the standalone fragment. `joined` checks the lead build with embed.
* `./check.sh mutate` uses kmutate on changed production implementations.
  The history in oracle/mutation-history.json keys each result by a
  SHA-256 digest of the sweep compiler pin and the actual replay with
  its imports. The compiler must match the running pin. A second digest
  covers the replay driver, raw tests and vectors. A change to either
  digest invalidates the corresponding entry.
  Each site runs a checked native build of the affected replay family
  from the mutated copy. Surviving sites also run laser test on that
  copy. Sweeps use two jobs and at most 40 faults per file. See [mutation-survivors.tsv](mutation-survivors.tsv) for equivalences.
* `./check.sh repro` checks the escaped binding regression against Rust.
* `./check.sh diagnostic` compares the standalone parser with Oxc for
  an unclosed function. K locates the unmatched brace and the end
  of the source independently. The normal replay also checks the
  same input through the integrated path with Oxc fields.
* `./check.sh unsupported` reproduces the remaining failure for an
  unterminated string. The standalone fragment returns -12. The
  integrated path renders the complete Oxc diagnostic.
* `./check.sh bench` prints raw pairs for ratchets256.

Outside coverage the oracle, generated-input checks and benchmark have
1,533 Rust lines, 794 Python lines, 554 K fixture lines and 14 JavaScript
lines for Wasm. The adapter has 700 Rust lines and 10 Python lines. The
three reproductions add 17 Rust and 19 K lines. Counts exclude generated
bindings, vector data and the shell launcher.
