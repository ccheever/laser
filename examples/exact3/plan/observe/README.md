# Plan observation

Experimental mapping at fa6a2bcc. See coverage.csv for verified scope.
Run ./check.sh with the lane environment. Use ./check.sh bench for paired samples.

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

Rust scaffolding comprises 188 capture lines, 26 benchmark lines and 177 adapter lines. The adapter receives trusted Plan records. K validates the JSON inputs. Numeric conversion uses the exact-num port and SHA-256 uses base snapshot 002.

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

The Python driver, integration and replay scripts total 224 lines.
The wasm harness adds 16 JavaScript lines.
