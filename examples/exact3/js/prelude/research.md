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
and 2,539,520 bytes for the whole process. The shared host, allocator
reuse and ABI overhead limit what these results establish. Keep shipping Rust.

## Verification

The [run](evidence.json) matched 1,000,041 native comparisons. All 36
tests passed on optimized native, forced-check sanitizer, Pilot and Wasm
builds. Lean approved 700 sites and kept 346 runtime checks.
The [sweep](sweep.json) rejected 3 sampled faults and the [targeted
pairs](mutations.json) rejected 9 changes. Each of the 2
native result challenges changed the observed outcome. These counts
include linked K dependencies and exclude the foreign host.

The two original tests made 17 calls through K. The Ibex compiler
dependent passed its one unmodified test. Scratch growth now saturates at
the largest accepted slice lengths. The borrowed js/admit API reserves
u32::MAX as JA_BAD for source and report length. It has no segmented
input for a larger source. Multi-gigabyte parsing remains unverified.
