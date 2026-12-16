# Contract preflight fixtures

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

## Scope and rationale

[observed] The [lane plan](../PLAN.md) and
[parallel study](../../../../../llp/0042-parallel-exact3-port.research.md#how-the-work-is-organized)
assign the four Rust test files to this fixture group. No test file
exports a Rust API. The [current width proposal](../../../../../llp/0041.004-target-sized-integers.rfc.md#conversions)
and the lead schema agree on u32 for portable offsets. The shared
records work as direct K imports. The lexer uses the syntax team's
flattened join because its private types are shared by the scanner,
token builder and cooking helpers.

[observed] The first experiment used the unmodified contract library
and binary for both spellings of the unused roster. It added seeded
ties in each of the five fields. K orders original indices by field
bytes and removes duplicates. The host supplies Path components and
Option presence and releases dropped rows. General use of this
scratch transport would need a large-input policy and a faster sort
for large reverse-ordered batches. This operation is local to the
fixture group pending targets. Rust still owns collection of issues.

## Admission ordering baseline

[observed] The [raw measurements](baseline.json) alternate call order
after warmup. Each pair orders the same 22 diagnostics from 673 bytes
and checks the unique indices before timing. Each arm borrows 176
bytes of initialized scratch without allocating. This excludes stack
frames, path packing and reconstruction of Rust objects. The paired
median K/Rust ratio was 0.519, with range 0.283 to 0.568. Median
absolute deviation of a Rust repeat from its pair was 12.7 percent.

[inferred] The Rust comparator rebuilds five borrowed fields at each
comparison and uses the standard unstable sort. K exits early and
inserts one row at a time. The original Rust producer can compare
already owned fields. Neither a shipping comparison nor an integrated
latency measurement follows from this result. Retain shipping Rust.
Further profiling should separate field packing, comparison and
producer time on real workloads.

## Authoring

[observed] The turn imports the lead's records, diagnostic batch and
compile callbacks unchanged. The text-only warned call skips the
unresolved-use step. The adapter still invokes Rust parser and lowering
producers. Admission and warning output buffers publish only on
success. Explicit capacity and stale completion tests caught a missing
negative control for a short diagnostic batch.

[inferred] Keep the current K syntax and shared operations. No
language change or sub-RFC proposed. The missing pieces are producer
implementations. The lane brief excludes agents and reviewers.
Astra 6.3, Fable and Neon seats remain open. No independent review.

## Correctness evidence and limits

[observed] The [corpus](oracle/vectors.jsonl) records 618 lexical
observations, 269 compiler calls, 166 CLI runs, 193 manifest observations,
108 issue batches, 15 saved-plan calls and eight publication calls.
Counts overlap across categories. K matched the Rust token tags and
line and column data on 302 distinct texts. It also matched JSON bytes
on 82 distinct manifests. Each result comparison includes terminal
status. The three-arm checks do not independently compute token payloads,
all compile messages, plan bytes, package selection or saved imports.

[observed] The K diagnostic sort uses immutable input bytes, disjoint
offsets and index output and an insertion loop. No host comparator runs
inside the sort. The [seeded runs](oracle/order.sweep.json) and
[turn results](oracle/turn.sweep.json) left six equivalent edits.
See [the ledger](mutation-survivors.tsv). The first turn sweep exposed
an untested capacity path. Passing an explicit batch limit with the
output held unchanged on refusal raised rejection from 34 to 35 of 40.

[observed] Every one of the 85 assigned tests supplied a source input.
The 34 preflight cases and 18 of the 21 regressions also supplied
manifest text. The [generator](oracle/generated.rs) calls native K on
one million inputs per entry and compares token payloads and error
messages, canonical JSON bytes and the unique order prefix. Invalid
UTF-8 is checked against Rust's valid prefix length. The order oracle
uses a separate [decoder](oracle/reference.rs). It publishes no indices
on failure, even when a complete row precedes a truncated row.

[inferred] The tests that still require the compiler driver or
package admission cannot yet justify full replay. The production
interfaces for those operations remain the prerequisite. The closest
useful follow-up is to compare the complete diagnostic stream before
and after installing those producers.
