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

Rust scaffolding comprises 138 capture lines, 26 benchmark lines and 177 adapter lines. The adapter receives trusted Plan records. K validates the JSON inputs. Numeric conversion uses the exact-num port and SHA-256 uses base snapshot 002.
