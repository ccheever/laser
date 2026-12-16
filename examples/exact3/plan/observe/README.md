# Plan observation

Experimental mapping at fa6a2bcc. See coverage.csv for verified scope.
Run ./check.sh with the environment below. Use ./check.sh bench for paired samples.

| Rust | K | Ownership |
|---|---|---|
| PERSIST_LIMIT, OBSERVED_MAX_BYTES, OBSERVED_MAX_VALUES | OBS_PERSIST_LIMIT, OBS_MAX_BYTES, OBS_MAX_VALUES | constants |
| quote_json | obs_quote | K validates, escapes and appends into a loan |
| encode | obs_encode | K traverses typed events, formats and decides publication |
| decode_string | obs_string | K owns cursor, Unicode and end check |
| decode, decode_observed | obs_decode | K owns type stack, output tape, limits and examined offset |
| state_schema | obs_schema | K owns ordered traversal, memo and hash state |

The adapter lends Plan columns and Value data, converts the published result
to Rust storage and invokes the observation callback only on K's signal.
All call scratch expires on return. Discard unpublished output on a trap.

The adapter receives trusted Plan records. K validates the JSON inputs. Numeric conversion uses the exact-num port and SHA-256 uses base snapshot 006.

A missing type or field is a distinct plan error. The adapter raises
a panic on that result. The input byte limit takes precedence over
plan lookup in observed mode. In the vectors a dot denotes zero bytes
and a dash denotes a refused operation.

The harness comprises 200 Rust adapter lines, 489 other Rust oracle lines,
26 benchmark lines, 425 Python lines, 127 K test lines and 16 JavaScript lines. Generated bindings live in scratch.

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
`$CARGO_TARGET_DIR/exact3-k/exact-plan-observe`.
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
Numeric comparisons treat all NaNs alike. They compare every other
number by its IEEE bits, including the sign of zero.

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

The full check also runs stock Rust and compares the integration counts,
failed names and assertion values with the overlay. Four dependent tests
fail on both sides at this pin. The final integration assertion remains
active. See AUDIT-RESPONSE.md and the stock field in evidence.json.
