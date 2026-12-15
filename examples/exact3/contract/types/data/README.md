# Static data

Use ./check.sh for differential replay, suppression, seeded JSON
comparisons and original tests. The build mode uses only K input.
Use audit for independent sampling. The Rust file has no public API.

The JSON reader accepts borrowed UTF-8 and a display path. K owns
the cursor, frame stack, decoded key set, numeric conversion, error
location and JSON Pointer. A short loan discards the entire candidate.
A scalar starts with its kind. A container adds its byte size and
count as two little-endian words. Strings and object keys start with
a byte length. Floating values retain their exact bits. The projection
to JsonVal is temporary while Rust owns the validator.

## Scaffolding

These line counts exclude generated bindings and the parent runner.

| Source | Lines |
|---|---:|
| Rust oracle and generators | 334 |
| Rust projections | 237 |
| Rust adapter | 86 |
| Rust benchmarks | 0 |
| Python | 317 |
| K private probes | 77 |
| Shell | 24 |
