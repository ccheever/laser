# Core HTTP

Experimental mapping at fa6a2bcc. See coverage.csv for verified scope.
Run ./check.sh with the lane environment. Use ./check.sh bench for paired samples.

| Rust | K | Ownership |
|---|---|---|
| Tokens (Json), new, bytes | http_token, http_string_poll | K decides consumption and remaining budget. Host holds iterator and observed bytes |
| peek, next, space, take, expect, literal | http_token, http_space, http_literal | K lookahead and consumption |
| string, name, string_bounded | http_string, http_name, http_bound | K Unicode and bounded token storage. Caller receives chunks |
| value, skip | http_value, http_number, http_skip, http_skip_gate | K typed numbers, bytes and nested validation |
| IngestionCounters (bytes, fields, old_rows, order_steps, key_operations, comparisons, fallback_entries), operations | http_operations, http_difference | K charges work, core supplies order and index observations |
| StreamingJsonDecoder, new | http_schema | K validates borrowed schema and derives limits |
| ingest_body, ingest | http_rows | K controls parsing and edits. Host drives iterator and sink |
| decode, decode_stream | http_rows, http_hold, http_resolve, http_index | K schedules ordered edits. Host stages typed edits and owns published receipt |
| deliver | http_deliver | Core session owns capability, collection and transaction. K checks base before decode |
| test-only peak_token_capacity, seed_input_sized_token | scratch high water and external seed | private test instrumentation |

The example maps probe and main to http_probe. K supplies the session steps,
field descriptor, name, body, budget and terminal status. The host owns
the process and the external core session.

Abort unpublished work on trap. Refusal stops consumption and preserves
the source. Earlier successful sink calls are externally visible.

The implementation uses http_token for the small cursor operations,
http_room for bounded writes, http_rows for collection and http_resolve
for moves and deletes. The counter and decoder state are loans. The
adapter holds typed Rust buffers, iterator and callbacks. See research.md
for the remaining work and the failed stock test. Rust scaffolding is
225 lines of harvesting, 51 of benchmarking, 609 of adapter and 79 for the example driver.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE to the tools, caches and pinned Exact3 checkout. The lane
environment supplies defaults. The recorded compiler pin is dc92ac9b
unless overridden with LASER_PIN. The evidence also identifies the
executable by SHA-256. Use ./check.sh build for standalone native64 and
wasm32 builds without Rust sources. In the commands in evidence.json,
CRATE is this directory and K_OUT is CARGO_TARGET_DIR/exact3-k followed
by the package name. The scratch workspace replaces the original body
and retains the original tests. The gate exits with failure if any
required Rust test fails, after writing the results.
