# Web records experiments

## Publication names

The first oracle covers the three nested and literal path cases in
provenance_tests.rs. It adds empty, Unicode, incomplete and malformed
names and 24 deterministic byte sequences. The adapter can pass an OS
path as bytes. K chooses the replacement character, consumes malformed
runs according to base_scalar from base 006, and maps separators only for
Windows. No pointer outlives the writer. On a short buffer the caller
discards all scratch bytes. The Windows flag has a K test only.

The first run of [the benchmark](bench.json) gave median times of
10.5 ms in Rust and 47.6 ms in K for 500,000 calls after one warmup.
Rust borrows valid UTF-8. K validates and copies to a reused 128-byte
array. Each sample checks output bytes before timing and accumulates the
length and first byte in the loop. The raw wait4 peak includes launcher
memory and does not resolve the small buffer. There is no integrated
performance claim. This comparison does not justify replacing Rust.
