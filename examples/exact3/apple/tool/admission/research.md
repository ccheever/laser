# Admission study

## Guidance
The first comparison uses the sheet-property key from admit_tests.rs, all ten dictionary entries, overlaps, a substring, embedded NUL and missing entries. The original format_refusal_guidance returns two optional strings. K checks UTF-8, searches in dictionary order and emits a single key and hint separated by NUL. The caller lends the destination. Only the static key and hint can appear in that frame. The short-buffer test checks the original byte is unchanged.

The first replay used oracle/guidance.rs linked with the unmodified cargo test libraries. Fifteen vectors and a local boundary test passed on the three native arms and Wasm. Reversing the first return condition produced 13 failures. Base text comes from snapshot 007. The first Lean check approved 78 of 127 sites including the base functions.

The planned timing workload is guidance lookup and publication for all entries and misses. Compare paired elapsed nanoseconds over the same iteration count with both results consumed, and record allocation or high-water memory. This microbenchmark cannot establish whole-build parity.
