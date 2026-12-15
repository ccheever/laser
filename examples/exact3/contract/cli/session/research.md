# Session state across incremental compiles

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

[observed] The session group owns the five paths in coverage.csv. The
interface follows PLAN v1 and the checked loans in LLP 0041, What the
ports taught us. The portable widths follow LLP 0041.004, One decision
before verification. Scope excludes replacement of shipping Rust. The
lane fence leaves Astra, Fable and Neon seats open. No review was run.

[inferred] Measure nested path observation before widening. Use 16
pre-interned IDs with duplicates, eight in a nested frame, compare each
sorted unique result with optimized Rust using the same loan. Also run
shipping CompileSession with the corresponding Paths including conversion
back to IDs. Alternate order over 11 pairs after warm-up and include a
second Rust time as a noise control. Report median paired ratio and
range, elapsed nanoseconds and allocation costs. Require a repeatable
improvement including integrated builds before proposing adoption.

## Path observations

[observed] Seventeen deterministic traces include the empty frame and
an inner refusal. The host supplies IDs in Path order. The K suffix
uses binary insertion in one loan, 64 bytes for sixteen u32 observations.
The equivalent Rust loan has the same storage. The shipping call also
allocates the two Vecs and PathBufs. Neither loan measures interning.
The short-loan test and flipped ordering mutation are in evidence.json.

[observed] The first [paired samples](bench.csv) put K at 1.409 times
the optimized ID comparator (range 1.111 to 1.457, control median 1.003).
Shipping Rust including path conversion is a different scope. Keep the
reference. Repeated host calls and input ordering need integrated timing.

## Cache, context and retention

[observed] In the initial combined replay 28/28 passed on three native
test arms and Wasm, and five targeted mutations failed. K borrows 9+6N
u64 words per table, doubling N for the file spill. At full capacity
that is 196,824 bytes across all tables plus 56 bytes for stats and tick,
excluding payloads. The prototype reserves full backing on first use.
It scans up to 1024 live keys before looking in spill. Path interning,
ASTs and remapping are Rust costs. No end-to-end parity claim.

[inferred] Keep the private numeric tables. An index keyed by digest and
path would reduce scans. A generational artifact store should precede
optimization. The join keeps the shared schema unchanged. Base snapshot
006 supplies digest and text validation unchanged. Rust callbacks own
contract-syntax, exact-forma, contract-types and contract-lower data until
their document IDs and equality operations are available in the driver.
