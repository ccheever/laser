# Projection findings

The first cut uses the unchanged base 006 text module. A single pass over
validated bytes replaces Rust's five successive string replacements. K
never feeds the replacement bytes back into the scanner. Empty links mean
no append because every admitted href begins with a slash. Exact capacity
and one byte short exercise each writer. The oracle compiles verbatim
crate-private functions in isolation. This leaves crate linkage and
projection through the public builder unproven.

The first generated test split a write and its comparison across functions
with different buffers. The result was 9 passed, 3 failed on all three
arms (test_web_projection_40, _160 and _320). Grouping complete operations
fixed that harness error. No expected output changed.

## Mixed title baseline

The native adapter offers six output bytes per input byte, which covers
the longest single replacement. Nine pairs in baseline.json include
allocation, UTF-8 validation, output checks and release. Median elapsed
time per 2,000 calls was 205.85 ms for Rust and 264.25 ms for K with
the adapter. The final String capacities were 3,328 and 6,144 bytes for
1,920 bytes of text. These are retained capacities, not peak allocation
or RSS. Under heavy machine contention one pair reversed direction.
There is no performance parity claim. The same executable also compared
one million generated inputs per writer. Node executed 316 Wasm calls.
