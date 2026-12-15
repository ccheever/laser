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

The adapter receives trusted Plan records. K validates the JSON inputs. Numeric conversion uses the exact-num port and SHA-256 uses base snapshot 002.

A missing type or field is a distinct plan error. The adapter raises
a panic on that result. The input byte limit takes precedence over
plan lookup in observed mode. In the vectors a dot denotes zero bytes
and a dash denotes a refused operation.

The harness comprises 200 Rust adapter lines, 236 other Rust oracle lines,
26 benchmark lines, 342 Python lines, 101 K test lines, 16 JavaScript
lines. Generated bindings live in scratch.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
For the full check set RUST_TREE to the pinned Exact3 checkout and
RUSTUP_TOOLCHAIN to 1.100.1. The driver records the compiler checkout
revision, executable SHA-256 and rustc version. Set EXACT3_PIN for
a Rust archive and LASER_PIN for a compiler outside a Git checkout.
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
sanitizer, Pilot and wasm suites. The two sampled runs are in
`oracle/kmutate-before.tsv` and `oracle/kmutate.tsv`. They use the same
faults before and after test additions. `mutation-survivors.tsv`
explains each remaining survivor. A refusal can occur during checking,
compilation or execution.
