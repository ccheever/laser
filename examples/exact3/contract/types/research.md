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

## URL policy and origins

[observed] The widened oracle runs the original admission test body
and contract-lower's origin test body with recording forwards. It checks
347 vectors, including ordered normalized lists, rendered JS and regex
text, static raster strings, all URL errors and origin text. A first
run reported `12/24 passed`. Two diagnostics printed escaped bytes
literally. Fixing the K literals restored all 24 cases without changing
the oracle. The unmodified suites run in a scratch overlay with every
URL function replaced. Rust retains the two public enum declarations.
Constants are materialized from K, not copied from the reference.
The reference and overlay both pass 78 types, 2 analyze and 205 lower
tests, with three lower tests ignored by the reference.

[observed] [Repeat after completing URL](oracle/bench-url.txt) on the
same input and timing rule gave +369.26% [+361.30, +390.24], Rust
control −0.01% [−0.11, +0.19]. Requested bytes stayed 55 versus
411. Timing includes the adapter. Passing the full dependent suite
is correctness evidence only. No shipping change.

[inferred] If profiling the integrated checker shows URL traffic
matters, try a borrowed scheme list flattened once per configuration.
Measure Rust with the same reuse and include both configuration setup
and hits. Defer syntax changes. A dedicated language construct is
unjustified by the cost of one adapter.

## Scope frames measurement plan

Measure frame-find-64 with eight fixed hit, miss, duplicate, non-ASCII
and late-insertion queries per batch. The reference is the private
shipping Frame source compiled without edits. The Rust and K adapters
both borrow query strings, return the first matching position and
check every answer. Warm both indexes and append a key before timing.
Use the same rule and Rust repeat control as for URL admission. Trace
allocation for construction plus first lookup and for warm calls
separately. No claim about integrated checker speed follows.

## Integrated measurement plan

Measure checker-actions-32 as a separate integrated workload. Parse once.
Check a component with 32 numeric state declarations and 16 actions,
each reading a parameter and a slot. Compare the pinned check_all against
the same Rust checker with all three lead bodies swapped for the adapter.
Build both with the same dependencies and release settings. Validate the
inferred component before timing and compare every slot and parameter
on each invocation. Include destruction. Time 64 complete checks per
arm with the same three warmup rounds, 21 rotating triples, control and
interval rule. Count allocator requests separately. This measures the
scope path. URL handling is a separate consumer path.

[observed] The [integrated run](oracle/bench-integrated.txt) took
21.41% longer with the K adapter [20.85, 21.76]. The Rust repeat
changed −0.24% [−0.43, +0.26]. Rust requested 166,300 bytes in 1,732
allocations per check. The adapter path requested 203,124 in 1,850.
The measured path is check_all through inference, scopes, publication
and drop. Parsing was common setup. The generated component exercises
repeated lookup and parameter frames. It makes no URL calls. The same
release libraries and parser feed both implementations. Rustc builds
the overlay with one codegen unit, abort on panic and optimization level
3. Thin LTO links the executable. The reference uses the shipping Cargo
release profile. Code placement, the FFI and the extra host payloads
remain confounders.
