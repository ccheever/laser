# Web output

This group owns the final publication attempt. The table names the current
interface. See coverage.csv for the implemented subset. A byte writer borrows
validated inputs and returns an i64 length, or a negative refusal per PLAN.md.
Only the caller may publish a successful prefix.

| Rust item | K interface | State and lifetime |
|---|---|---|
| output::COVERING_CSS, TABPANEL_COVERING_CSS, DOCUMENT_END | WEB_OUTPUT_CSS, WEB_OUTPUT_TABS, WEB_OUTPUT_END | Immutable bytes in K. The tab rule is appended to the base rule |
| plan_has_tabpanel, is_tabpanel | web_plan_has_tabpanel, web_is_tabpanel | Borrow literal role values from projection |
| covering_css, covering_script_if | web_covering_css, web_covering_script_if | Caller retains rendered prefix |
| append_scheme, document_sheet, open_document | web_append_scheme, web_document_sheet, web_open_document | Output composes escaped page pieces into caller storage |
| folded, check_document_assets | web_output_folded, web_check_document_assets | K owns canonical keys and first conflicting name, images owns fingerprints |
| published path map and names | web_output_publication | K loads WebFile rows, merges published asset names and returns ordered spans and fingerprint handles |
| publish, publish_with_measure (tests), publish_recorded | web_output_write | K owns the sorted publication index, effects and cleanup. K writes outcome bytes and IO diagnostics via web_output_result, web_output_summary and web_output_error. Rust converts the bytes to Value and keeps file, fingerprint and receipt resources |
| output_measure::Measure::{ExactBrotli,RawOnly} | WebMeasure.tag 0, 1 | Immutable policy held by publication |
| measure_brotli_parallel, brotli_bytes | web_measure_brotli_parallel, web_brotli_bytes | K chooses unique work, order, worker cap and codec settings. K claims and retires worker jobs and expands results with web_output_step and web_output_collect. Rust supplies threads, a lock and the brotlic stream |
| agent_manifest::SIDECAR_PATH | WEB_OUTPUT_SIDECAR | Immutable path |
| build_with_agent_manifest, build_recorded_with_agent_manifest | web_build_with_agent_manifest, web_build_recorded_with_agent_manifest | K chooses options. Rust initializes census, borrows recording and invokes build_for |
| agent_manifest::attach | web_output_agent_map | K checks file keys before asset keys and returns the updated map or the full refusal with repair |
| delivery::prepare_for_build, prepare | web_delivery_prepare_for_build, web_delivery_prepare | K frames the configuration digest and skips fragments. Rust performs reads, typed decode and URL validation |
| DeliveryBootstrap canonical JSON | web_output_config | Borrow six strings, ordered grant and capability rows, numeric fields and presence flags. K writes escaped UTF-8 |
| delivery::attach_prepared | web_output_delivery_map | K replaces both reserved entries and splices tags into valid HTML. Rust converts with the shared flat and unflat functions |
| local_delivery::check | web_local_delivery_check | K owns token stream, lexical scopes and first omitted helper diagnostic, and signals Rust's bounds panic with its word count |
| local_delivery::check, script over 8 MiB | web_local_delivery_part | Resumable K lexer and scope walk over 16-byte or larger loans. K chooses each byte offset and row index. The host lends zero-filled u64 rows |

Run ./check.sh with RUST_TREE pointing to the reference checkout and LASER,
LASER_LEAN_CHECK, K_PIN, EXACT3_PIN, LASER_CACHE_DIR and CARGO_TARGET_DIR set
(source the k-port env.sh). The check names no lane path. It passes when every
integrated test that fails with K also fails, by name, on the unmodified crate
run on the same machine (oracle/gate.py). Rung 3 additionally needs both
suites to exit 0. The benchmark
workload is repeated module insertion at root and nested HTML paths. Compare
optimized runs on identical strings, checking all bytes, in alternating order
and report raw times and peak process RSS. No parity claim.

## Reproduction

Use the environment described in PORTING.md. A full run creates a
disposable Rust workspace, harvests Rust vectors and ICU tables, builds
the K archive and Wasm, links the adapter, and runs the two Cargo packages
and mutations. It records failures and exits nonzero if either suite
fails. The integration runner denies IP connections. It never enables
ignored tests. Run the following modes separately with the same pins.

| Command | Scope |
|---|---|
| `./check.sh replay` | Committed vectors and private tests on all three Laser arms |
| `./check.sh k` | Also build native64 and wasm32 with Lean and run the Wasm in Node. No Rust checkout required |
| `./check.sh record` | Regenerate the answers from pinned Rust and run native generated cases and bypass checks |
| `./check.sh bench` | Compare 1,000 root and nested HTML attachments per sample |
| `./check.sh` | Full pipeline, including both integration suites |

The standalone harness links the lead’s shared/file_map.lsrk into the
build directory with a hard link. Keep that directory on the same volume
as the checkout. The Rust harness imports shared/adapter/file_map.rs by
path. The debug and test adapters also compare results with the earlier
K entry points. Those checks never supply the returned file map.

The isolated K build borrows the style writer from the sanitize group.
The lead's joined build imports that implementation once. The adapter
adds a separate assertion against the Rust style sink. The assertion
checks the emitted document. It supplies no bytes to the result.

## Scaffolding and ownership

The 1,253 top-level K lines include two generated Unicode table lines and
the browser module literal. They exclude the shared types, base snapshot
007 and adapter dependencies. The oracle sources total 1,792 lines of
Python, Rust, JavaScript and K, plus 14 in check.sh. The adapter adds
608 lines of Python and Rust, plus 1,547 lines of unchanged vendored
Python and Rust. These counts exclude generated bindings, data and logs.
None of the harness, adapters or dependency sources counts toward the
2,370 Rust lines assigned to this group.

The caller owns all loans. Negative writer results invalidate the entire
draft. The publisher keeps one private job per attempt, retires each
request exactly once and publishes only after rename. See NOTES.md for
the word layout and BLOCKERS.md for the remaining Rust owners. All counts
in coverage.csv describe the named K portion of a row.

For the optional integrated control, point STOCK at an unmodified scratch
workspace and MIXED at the installed adapter workspace. With TMPDIR in the
scratch tree run `python3 -B oracle/publication_bench.py "$STOCK" "$MIXED"`.
It builds both library test binaries and writes publication-baseline.json.
The full check measures correctness. Timing samples are separate.

The sweep preserves the earlier compiler pin and per-file results under
oracle/pre-map. It checks source hashes and the generated text of
every earlier test. If a hash changes it sweeps the affected file. It
always sweeps the three new map implementations. The two data-only
files are checked against their source bytes. The small examples in repro
isolate the six remaining partial files and stay outside the production
join. Some intentionally fail compilation, as explained in BLOCKERS.md.
