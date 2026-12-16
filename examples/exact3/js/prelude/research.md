# Prelude

The existing js/admit K report interleaves admitted probes, bridges, traps
and refusals. Only the last category belongs to the Rust findings vector.
The K filter visits the ordered stream once. It returns a borrowed offset
and length because slice results cannot cross the ABI. K owns retry progress.
Rust grows scratch on demand and materializes the public error String.
The lexer and admission code is vendored unchanged. Base text comes from
snapshot 007. The harness harvests the calls by linking the original seeded
tests with a recording pass-through to the original crate. Measure 10,000
sources cyclically, including report allocation. The short sources and
shared machine cannot establish production latency.

The first four targeted fault tests used the source declaration order.
Libtest harvests escaped-quote cases first. All four witnesses failed
because they exercised the wrong name. The corrected seeds use the four
adjacent unguarded reads in the recorded stream (13 through 16). No
Rust input or expected answer changed.

## Baseline

[Raw samples](bench.json) are [Rust, K] in nanoseconds per batch. A zero in
a single-arm run denotes an unmeasured column. Median paired times were
131,809,041 ns and 264,701,959 ns. Separate high-water marks were 2,342,912
and 2,539,520 bytes for the whole process. Shared-machine contention,
allocator reuse and the ABI limit interpretation. Keep shipping Rust.
