# Audit response for engine/style/api

## Round 3 follow-up on F7

The independent audit did not recheck this partial row. The local run
replays the earlier Serde disagreements with snapshot 007. It compares
8,000,000 generated JSON inputs over eight roots and 4,131 further
results. K now packs and unpacks StyleCell rows and writes JSON. The
adapter projects typed fields and transports RawValue. The reach test
rejects skipping either binding or discarding its result. General Serde
visitors and format-specific diagnostics remain open, so the row stays
partial at rung 2. The following older implementation notes predate
these changes.

## Earlier round at 95645d51d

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

### F7. Serde input and K values

The new differential vectors failed on the previous reader. The pinned
collector now tests all 19 reported disagreements, including positional
forms of records and tagged variants, missing selection, object-form
unit owners, deeply nested ignored values, isolated UTF-16 surrogates
and the three overflowing numbers in tagged content. The untagged
reader skips ignored values without applying the tagged depth limit.
The tagged reader validates buffered content with base snapshot 003
and charges outer nesting. The test also places a scalar at depth 128.

records.lsrk supplies typed views over canonical tokens, owner variants
and a StyleValue builder. The earlier integration adapter held the Rust
declarations, projected values through json! and used serde_json to
materialize the result. The current typed row projection is described above. The row is partial at
rung 2. The three passing integration tests are weak evidence. Two
come from exact-session-host and one additional round trip exercises
the adapter. The style crate has no original tests.

### F9. Boundary coverage

Mandatory mutations exercise raw controls, lead and trail surrogate
edges, the second escape marker, depth, leading zero, integer digits,
null for strings and booleans, and the last valid lowercase hex digit.
The earlier hex change allowing g now returns 103 minus 87, exactly
the invalid sentinel 16. The new test checks both f and g directly.
The check changes the f boundary so the new reader must reject a
previously successful case. The equivalence is recorded separately.

### F2, F5 and F6. Reproduction

The shared driver takes the deployed pin from K_PIN or LASER_PIN,
forces Rust 1.100.1 and verifies rustc -V. Evidence
records the actual compiler version and the Laser binary SHA-256 as
well as pins. It uses the supplied tools, RUST_TREE, output directories
and Cargo cache. Offline builds require the pinned dependencies in that
cache. No script selects a lane or a private registry. The driver uses
portable copies, a native C generator harness and Python resource usage.
Without wasm-ld both targets still undergo Lean verification and the
evidence records the skipped Wasm execution. These reruns used Darwin.

## Mutation replay

The mandatory checks replay the committed vectors in a native development
build, stopping each mutant on its first failing test. A survivor goes
through laser test. The unchanged input must pass first. The independent
sample in oracle/km-summary.tsv records compiler pins by file. Historical
samples retain their original pins and are separate from current checks.

To sweep a changed file, run the shared engine/wire/oracle/sweep.py with
Python 3 from the crate directory, passing the affected filenames. It
uses kmutate with seed 1, at most 40 faults and two jobs. The fast stage
runs the joined native development tests. Survivors run all three test
arms. New samples include a digest in oracle/km-cache.json covering the
compiler pin, sources, tests, vectors, vendored K and replay scripts.
The check verifies these digests. mutation-survivors.tsv gives the
reason for each equivalent edit.
