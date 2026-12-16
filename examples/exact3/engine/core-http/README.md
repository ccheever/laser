# Core HTTP

Experimental mapping at fa6a2bcc. See coverage.csv for verified scope.
Run ./check.sh with the environment below. Use ./check.sh bench for paired samples.

| Rust | K | Ownership |
|---|---|---|
| Tokens (Json), new, bytes | http_cursor, http_string_poll | K owns the pending byte and observed count. Host pulls one byte per request |
| peek, next, space, take, expect, literal | http_token, http_space, http_word, http_literal | K lookahead and consumption |
| string, name, string_bounded | http_string, http_name, http_append, http_inline | K Unicode and bounded token storage. Caller receives chunks |
| value, skip | http_value, http_byte, http_number, http_skip, http_skip_gate | K typed numbers, bytes and nested validation |
| IngestionCounters (bytes, fields, old_rows, order_steps, key_operations, comparisons, fallback_entries), operations | http_operations, http_counts, http_difference | K charges work, core supplies order and index observations |
| StreamingJsonDecoder, new | http_schema | K validates borrowed schema and derives limits |
| ingest_body, ingest | http_rows | K controls parsing and edits. Host drives iterator and sink |
| decode, decode_stream | http_rows, http_hold, http_resolve, http_slot, http_index, http_collect | K holds row indices and schedules publication. Caller owns sealed receipt |
| deliver | http_turn, http_deliver | Core session owns capability, collection and transaction. K checks base before decode |
| test-only peak_token_capacity, seed_input_sized_token | http_peak, http_seed | private test instrumentation |

A dot in the string vector output represents no emitted chunks.

The example maps probe and main to http_probe. K supplies the session steps,
field descriptor, name, body, budget and terminal status. The host owns
the process and the external core session.

Abort unpublished work on trap. Refusal stops consumption and preserves
the source. Earlier successful sink calls are externally visible.

The implementation uses http_token for the small cursor operations,
http_room for bounded writes, http_rows for collection and http_resolve
for moves and deletes. The counter and decoder state are loans. The
adapter holds typed Rust buffers, iterator and callbacks. See research.md
for the remaining work and the failed stock test.

## Effect boundary

The host lends storage and projects typed values. http_cursor caches
one byte or EOF, charging only a committed byte. The string and byte
writers request more space with 6 and retry the same chunk. http_slot
accepts one completion per order cursor request. The matcher keeps
its pending rank until that completion. Core supplies the actual row,
membership and logical select calls. No borrow survives a call.

http_rows drains destination indices only after validation and final
deletions. The host pairs each index with its typed payload. A failing
external sink ends ingestion immediately. http_collect cancels the
tentative receipt on any failure. http_turn issues collection, decode
and apply requests inside core's capability check.

The unmodified debug and release suites run first. A separate companion
uses the private cost fixture builders for both schemas at every size,
including inputs after the stock assertion. Compare 58 counter rows
between stock and adapter. The original debug failure still fails the gate.

The harness comprises 781 Rust adapter lines, 837 other Rust oracle lines,
47 benchmark lines, 414 Python lines, 490 K test lines and 16 JavaScript lines. Generated bindings live in scratch.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
For the full check set RUST_TREE to the pinned Exact3 checkout and
RUSTUP_TOOLCHAIN to 1.100.1. Set K_PIN or LASER_PIN to the compiler revision. The driver checks
it against the compiler checkout when available and records the executable
SHA-256 and rustc version. Set EXACT3_PIN for a Rust archive.
Provide Python 3, Clang, Node and ar on PATH. AR may name a different
archiver. Use a separate output directory per reference checkout.

Run `./check.sh build` for native64 and wasm32 without RUST_TREE.
Run `./check.sh` for the full gate. It compares fresh Rust answers
with committed vectors, tests K and runs the unmodified suites in
a disposable overlay. It reports integration failures after writing
the results. Use `./check.sh harvest` to inspect fresh vectors.
Outputs including evidence.json, vectors.txt and bench.csv go under
`$CARGO_TARGET_DIR/exact3-k/exact-core-http`.
In evidence commands this directory is K_OUT and the source is CRATE.
Run `python3 -B oracle/reach.py` to log entry to local K functions
in a diagnostic copy of the generated C. Results go in
`$CARGO_TARGET_DIR/exact3-k/reach`.

## Generated comparisons

The full check includes `./check.sh generated`. It links stock Rust
and a separate adapter against the native K build. A counter advances
after successful K calls in the scratch bindings. For every entry the
driver also substitutes the stock answer without calling K and requires
the call check to reject it. See `evidence.json` for the measured
comparison and bypass counts. The fixed seed is in `oracle/generated.rs`.
The driver reports the entry, iteration and input on disagreement.

## Per-entry K controls

That substituted answer skips K, so it cannot catch an entry that calls
K and then returns Rust's answer. `./check.sh entries`, also part of the
full check, builds the same probe again with a guard on every public
function of `oracle/adapter/` and bindings that flip the low bit of every
K result, both the return value and each `edit` buffer, while the
selected entry is on the stack. One run per entry, chosen by
`ENTRY_CONTROL`. Each entry ends `refused` (the comparison failed),
`accessor` (no K call happens under it; it reads state that another
entry built in K), `not reached` or `BYPASS`. A bypass fails the check.
The table is `oracle/entries.tsv`. The counts are in `evidence.json`
under `entry_controls`.

A missing wasm-ld skips linking and execution of wasm32. Lean verification
still runs on both targets. The recorded runs include wasm execution.
The check prints matching base snapshots and requires every vendored
base file to match the newest published bytes in the checkout.
The cursor starts with one packed head on the stack. K requests queue
storage after charging the first fallback entry. The adapter uses
fallible reservations. On fallback the slabs still scale with old rows.
The generator refuses large allocations on a 512-row fixture and checks
fast-path success, budget failure and allocation refusal.

## Mutation audit

Run this from the crate directory with the check environment loaded.
Set TMPDIR to a writable scratch directory outside the crate.

```sh
for file in *.lsrk; do
    kmutate "$file" --root . --run 'python3 -B oracle/check.py mutate' --out "$TMPDIR/$file.tsv"
done
```

Each copy joins the implementation and builds a native Lean-checked
test library. A generated driver requires every committed vector and
private test to pass. The regular check also runs the optimized,
sanitizer, Pilot and wasm suites. The current sample is in
`oracle/kmutate.tsv`. The earlier pre-audit baseline is retained in
`oracle/kmutate-before.tsv`. Edits to the source can change the sample.
`mutation-survivors.tsv` explains equivalent changes across audits.
A refusal can occur during checking, compilation or replay, including
a replay that exceeds the four-second execution limit.

The full check compares the unmodified stock Rust debug suites against
the overlay. The extra_linear_row_work layout assertion fails on both
sides at this pin. It remains a failing gate. See AUDIT-RESPONSE.md
and the stock field in evidence.json.
