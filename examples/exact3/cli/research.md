# The Exact command manual in K

**Type:** Research  
**Status:** Draft  
**Systems:** Exact3, Language, Compiler, Interop  
**Author:** Codex  
**Date:** 2026-12-15  

This is the CLI lane's supplement to [LLP 0042](../../../llp/0042-parallel-exact3-port.research.md).
Shipping Rust stays. The lane permits crate-local work only. Astra 6.3,
Fable and Neon seats are open because the brief excludes reviewers and
remote calls. Findings below are the author's own.

## Method fixed before measuring

[observed] The table budget and reference test in cli/tests/table.rs
use all operations. Profile two primary workloads on that same table.
Render all verbs to fresh UTF-8 strings, first on a prepared grammar,
then charging the adapter's projection per row. Compare bytes before
timing. Each timed call owns and drops its output. Use release Rust
with LTO off for linking and Lean-checked release K. Alternate which
runs first, retain the raw pairs and a repeated Rust control. Report
the median paired K/Rust change with a seeded 95% bootstrap interval
and peak resident memory. A win requires an interval strictly below
zero and larger than control noise on both paths. A noisy tie, a loss
or an unresolved shipping comparison keeps the experiment out of
production. Profile the integrated path separately after baseline.

## Boundaries

[observed] The declaring file is imported by name. No second declaration
of a grammar row is needed. Private writer helpers still compile together.
The grammar adapter projects immutable typed Rust fields, including
string lengths, as read-only bytes. K chooses the spellings and the
output positions. An invalid word tag returns length zero. A short
loan returns the full required count, with no published bytes. The
caller drops or retries using fresh space. No OS operation, cancellation
or destructive commit occurs in this group.

[observed] The unmodified debug CLI suite failed its push.evolution-refused
fixture. Two downstream Notes cases also failed on the stock binary.
Neither suite is eligible for rung 3 on this run.

## Full manual baseline

[observed] All 52 operation rows and 32 seeded synthetic rows agree on
writes, usage and complete help bytes in the native, forced-check and
Pilot runs. The reference page matches the committed Rust fixture.
No local substitutes for Exact3 functions were needed. The adapter reads
only fields of the Rust Id and Handler types. JSON formatting uses the
six unchanged dependencies from base 006. The spec and help code never
reads arbitrary argv bytes. Its strings enter as typed Rust str or
validated constants.

[observed] The first 15 pairs in oracle/bench.json gave median changes
of −73.97% on prepared rows and −38.83% including the typed projection.
This is an optimized Rust library comparison, with application LTO
disabled. It says nothing yet about an installed CLI invocation, or
about the cost of integrating the other groups.
