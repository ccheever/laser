# Contract types in K

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-15

## Context

[observed] LLP 0000#purpose-and-current-state is in foundation.
LLP 0042#how-the-work-is-organized, LLP 0041#parallel-handoff and
LLP 0040.001.000#schema-only-revision guide the experiment.
LLP 0041.004#one-decision-before-verification motivates fixed widths.
The lane brief confines research to this directory and excludes
reviewers. Astra 6.3, Fable and Neon remain open. No independent
review, adoption decision or change to production Rust.

## URL admission

[observed] The first slice imports CtUrlSink and CtUrlRefusal without
joining shared.lsrk on native. The checked native graph includes the
unchanged base snapshot 002 text module. The Wasm build joins them
once. The staged test harvests all 28 admission calls in the original
test, adds boundary and seeded inputs and compares status and folded
payload bytes, including the byte after the result. Seven wrong rules
were rejected. See [evidence](evidence.json). The sink order includes
MediaSrc. Empty and malformed transport are distinct. K owns decisions,
validation, output cursor and failure. Caller storage stays borrowed.
No local Exact3 substitute. The remaining URL writers still run in Rust.

[inferred] The schema import pays for itself by keeping one source
of tags and fields. A field loop limit needed a local for Lean.
Keep scalar calls until the full checker measures the cost. No language
change proposed for this slice. The explicit errors are useful because
a failed call cannot safely export an edited cursor.

## Measurement plan

Measure mixed-url-admission, alternating optimized Rust, a repeat Rust
control and optimized K with the same Rust-facing ownership and full
result checks. Use warmups, then 21 triples. Report the median paired
change with a seeded bootstrap interval and allocations separately.
An interval spanning parity is inconclusive. No integration speed claim
without timing the full checker. Keep shipping Rust.

[observed] At baec0184 with the first Rust-facing admission adapter the
[21 paired samples](oracle/bench.txt) show +320.62% [+288.59, +355.25]
for K, control −0.28% [−0.68, +0.20]. Rust used six allocations and 55
requested bytes per eight calls. K's adapter used 24 and 411. The
algorithm takes loans. This cost includes flattening the scheme list,
validating text again and allocating output even when none is returned.
The Rust reference and shipping body coincide. The trace counts Rust
allocator requests, excluding C runtime, stack and peak process memory.
