# Size index reassessment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler, Interop
**Author:** Codex
**Date:** 2026-12-15
**Related:** LLP 0041, LLP 0041.004, LLP 0042

## Scope and measurement plan

[observed] The lane inherits the index experiment in
[the parent study](../research.md#actionhook-lifetime-and-the-index-handoff).
The lead owns the parent harness and shared declarations. All results
here are local. The lane brief excludes independent review. Astra 6.3,
Fable and Neon seats remain open.

[inferred] Measure the inherited prefix workload through the native
adapter. For an integrated index workload use construct, replace,
measure, prefix queries and drop, including host marshaling. Use
the original optimized Rust for both comparisons. Require identical
checksums, alternate process order and discard a warm-up. Report paired
ratios, a bootstrap interval on the median, Rust repeat noise and peak
process RSS including startup. Parity requires an upper limit at or
below one on both workloads. Retain shipping Rust if unresolved.
A whole application comparison belongs to the later integration pass.

## Observer

[observed] The original trace starts sampling work after construction.
The six new cases in oracle/charges.tsv measure before the call. Rust
checks the root exactly once on success. The original K returned zero.
The first run failed test_cp_index_construct on all three arms. Charging
the root at operation 0 passed all six, with 409/992 Lean approvals.

[observed] The first baseline after the constructor repair is recorded
in this commit's baseline.json. The full lifecycle median K/Rust ratio
was 4.29 with a 95% bootstrap interval of 2.32 to 5.23. The common
checksum was 15449189655762315116. The repeated Rust control varied
widely on this shared host. Keep Rust.
