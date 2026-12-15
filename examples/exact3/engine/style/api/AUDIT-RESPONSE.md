# Audit response for engine/style/api

## Final round at 95645d51d

### F9. Vendored low-surrogate bound

The original five tests passed when the vendored reader's upper bound
changed from 57343 to 57344. The style parser normally normalizes the
escapes before calling the shared reader. The collector now passes the
raw JSON strings to serde_json and records acceptance and decoded bytes
for a fixed lead surrogate followed by DBFF, DC00, DFFF or E000.

test_style_surrogate_bounds replays all four inputs through base_unquote
and base_accept. The two inner code units must succeed and consume the
entire token. The outer two must fail. The mutation list now targets
the vendored comparison directly. The snapshot remains unchanged.
The reported mutation failed one test. All 29 style mutations were refused.

## F7. Serde input and K values

The new differential vectors failed on the previous reader. The pinned
collector now tests all 19 reported disagreements, including positional
forms of records and tagged variants, missing selection, object-form
unit owners, deeply nested ignored values, isolated UTF-16 surrogates
and the three overflowing numbers in tagged content. The untagged
reader skips ignored values without applying the tagged depth limit.
The tagged reader validates buffered content with base snapshot 003
and charges outer nesting. The test also places a scalar at depth 128.

records.lsrk supplies typed views over canonical tokens, owner variants
and a StyleValue builder. The integration adapter still holds the Rust
declarations, projects values through json! and uses serde_json to
materialize the result. General creation of every variant from typed K
fields and a direct native adapter remain open. The row is partial at
rung 2. The three passing integration tests are weak evidence. Two
come from exact-session-host and one additional round trip exercises
the adapter. The style crate has no original tests.

## F9. Boundary coverage

Mandatory mutations exercise raw controls, lead and trail surrogate
edges, the second escape marker, depth, leading zero, integer digits,
null for strings and booleans, and the last valid lowercase hex digit.
The earlier hex change allowing g now returns 103 minus 87, exactly
the invalid sentinel 16. The new test checks both f and g directly.
The check changes the f boundary so the new reader must reject a
previously successful case. The equivalence is recorded separately.

## F2, F5 and F6. Reproduction

The shared driver takes the deployed pin from K_PIN or LASER_PIN,
forces Rust 1.100.1 and verifies rustc -V. Evidence
records the actual compiler version and the Laser binary SHA-256 as
well as pins. It uses the supplied tools, RUST_TREE, output directories
and Cargo cache. Offline builds require the pinned dependencies in that
cache. No script selects a lane or a private registry. The driver uses
portable copies, a native C generator harness and Python resource usage.
Without wasm-ld both targets still undergo Lean verification and the
evidence records the skipped Wasm execution. These reruns used Darwin.
Linux execution has not been independently verified here.

## Mutation replay

Run engine/wire/oracle/sweep.py with Python 3 from this directory.
It invokes kmutate on each local implementation file, including generated
K, with seed 1 and up to 40 faults per file. Its command joins sources
from the temporary copy and calls every test export in the Lean-checked
native development build. The samples exclude vendored dependencies
and standalone test files. The regular check runs the curated mutations
under all three laser test arms. The sweep is a sample, not a proof of
exhaustive branch coverage.

oracle/km-summary.tsv counts sampled faults after targeted replays
of survivors. A nonzero exit includes compiler and runtime refusals.
mutation-survivors.tsv explains equivalent cases. See evidence.json
for the full check's distinct counts.
