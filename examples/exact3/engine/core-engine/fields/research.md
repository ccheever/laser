# Projection fields study

## Video flags

The test harness executes the video test body with a recording call
around the private Rust function compiled verbatim from the pin. It
links the unmodified engine and uses its actual column dependencies.
The three writes read back as 29, 61 and 29. The 128 seeded inputs also
include missing and wrong-typed columns. K owns the flag computation.
Rust still owns the immutable column set and packs six optional Booleans
for the ABI. No point in either computation allocates heap storage.
The K call takes a four-byte word and a Boolean and writes four bytes.
Both timings include the column lookups. The first run used an optimized
Rust driver and debug dependencies. See bench.tsv for raw samples.
The dependency build and shared host limit performance conclusions.

The K video replay ran with the initial offline build's cached dependency
paths while Cargo compiled stock integration tests. Clean verification
rediscovers the artifacts via Cargo JSON. Multiple versions of serde in
the same build require retaining all search paths including proc macros.
