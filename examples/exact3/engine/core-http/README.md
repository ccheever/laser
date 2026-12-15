# Core HTTP

Experimental mapping at fa6a2bcc. See coverage.csv for verified scope.
Run ./check.sh with the lane environment. Use ./check.sh bench for paired samples.

| Rust | K | Ownership |
|---|---|---|
| Tokens (Json), new, bytes | HttpTokens, http_init | K cursor, remaining token budget, byte count. Host lends input |
| peek, next, space, take, expect, literal | http_peek, http_next, http_space, http_take, http_expect, http_literal | K lookahead and consumption |
| string, name, string_bounded | http_string, http_name, http_bounded | K Unicode and bounded token storage. Caller receives chunks |
| value, skip | http_value, http_skip | K typed numbers, bytes and nested validation |
| IngestionCounters (bytes, fields, old_rows, order_steps, key_operations, comparisons, fallback_entries), operations | HttpCounts, http_operations | K charges work, core supplies order and index observations |
| StreamingJsonDecoder, new | HttpDecoder, http_schema | K validates borrowed schema and derives limits |
| ingest_body, ingest | http_rows | K controls parsing and edits. Host drives iterator and sink |
| decode, decode_stream | http_collect | K stages ordered edits against old collection. Caller owns published receipt |
| deliver | http_deliver | Core session owns capability, collection and transaction. K checks base before decode |
| test-only peak_token_capacity, seed_input_sized_token | scratch high water and external seed | private test instrumentation |

Abort unpublished work on trap. Refusal stops consumption and preserves
the source. Earlier successful sink calls are externally visible.

The implementation uses http_token for the small cursor operations,
http_room for bounded writes, http_rows for collection and http_resolve
for moves and deletes. The counter and decoder state are loans. The
adapter holds typed Rust buffers, iterator and callbacks. See research.md
for the remaining work and the failed stock test. Rust scaffolding is
178 lines of harvesting, 51 of benchmarking and 610 of adapter.
