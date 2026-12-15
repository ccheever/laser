# Session waits

Interface for the five paths in [coverage.csv](coverage.csv). The caller lends
UTF-8 bytes and scalar tables for one synchronous step. K checks bounds before
publishing. A refused wait preserves the reader's checkpoint. No step writes
to the app, engine or journal.

| Rust in session/src | K entry | State and publication |
|---|---|---|
| condition::compile, compile_checked, operands | ses_compile_wait, ses_wait_probe, ses_wait_operands, ses_wait_admit | Wait owns the expression, probe, operand spans, declaration names and augmented text. Publish the observation only after type, schema and path checks. Discard failed candidates. |
| condition::values | ses_values | Check the wait variant before using the answer. Preserve successful ordered results or qualify the failure with the expression. |
| condition::evaluate | ses_evaluate | Evaluate a fresh answer for the retained observation. Return the last value and comparison detail on success or miss. |
| condition::observation | ses_observation | K owns formatting and exact truth recognition. The caller receives the published bytes. |
| condition::presented | ses_presented | Borrow SesRevisions, wanted and host mode. Compare the presentation revision and report all four counters. |
| observed::paths, derive | ses_wait_paths, ses_wait_derive | K owns a work stack, visited set and sorted unique slot names. Publish all paths together or the first refusal. |
| observed::observed, ObservedScope | ses_observed, ses_wait_scope | K binds slots to first matching paths, requests fresh decodes, lowerings, routes and executions, checks the first value and orders the output. Scratch dies on return. |

The resident holds the published SesObservation and its backing plan,
schema, paths, names and expression until completion, refusal, timeout
or close. The Rust integration presents that storage as Until::State.
The host reads app.contract. Contract supplies syntax and compilation.
Plan supplies wire and value operations. Plan observation supplies schema
and typed decoding. Core evaluation and routing supply execution services.
These dependency boundaries require separate evidence from session logic.

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
RUST_TREE, K_PIN and EXACT3_PIN set. The named benchmark for `./check.sh bench`
is presentation checks with full diagnostic construction, alternating Rust
and K batch order. Compare elapsed time and bytes allocated per batch, retain
raw pairs and make no shipping claim.

The interface checkpoint has zero lines of oracle or adapter code.
