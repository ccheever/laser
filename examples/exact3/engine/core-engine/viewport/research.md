# Viewport experiment

The first slice uses the unmodified private sample function extracted at
its signature, linked with the original exact-core and exact-engine-api.
K owns quantization, refusal order and exact font reconstruction. The
vendor copies of core geometry and fonts supply their existing algorithms.
The only layout grid is 1/64 point. A tiny positive font can round to
zero units and still be a valid body. An invalid constraint wins over a
font fault. All 189 inputs matched, including nonfinite words.

The initial benchmark in oracle/baseline.txt includes the generated K
binding. The median of nine alternating batches was 3.35 ms for Rust
and 3.69 ms for K. Both calls use a fixed output row with no heap
allocation. The process peak includes the harness and both libraries.
No independent memory measurement or production speed claim follows.

The capture driver adds a delegating engine to the Rust integration test
harness in scratch. It leaves all four case modules and the linked crate
unchanged. It records 91 ordered calls in 11 tests. Layout epochs and the
oversized text fixture's refusal are session responses. K computes the
viewport verdict and the entire committed sample. Boot checks exercise the
zero-width toggle case even though its later changes use only event posting.
The integrated test checks the actual scene and session behavior behind
these responses. The first adapter run passed 79 layout tests.
