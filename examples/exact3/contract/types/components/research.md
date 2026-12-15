# Research LLP on component inference

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-15

**Decision** Keep shipping Rust. This experimental port covers the
four component modules. The lane brief excludes reviewers, so the
Astra 6.3, Fable and Neon seats remain open. These observations and
proposals have no independent panel review.

## Correctness and lifetime of state

[observed] A component that is eligible by itself can still be unsafe to reuse.
K checks uses against the original candidate set before pruning.
An unreachable component can disqualify a target. Depth assignment
runs for at most sixteen rounds. An edge whose destination never
becomes ready prevents acceptance, including in a cycle.

The derive walk indexes names, keeps forward and reverse edges and
stores explicit traversal frames. A singleton needs a self-edge to
be cyclic. The distinction matters because a reader of a bad derive
must not replace that derive's error. The strict pass chooses the
literal or declaration to blame. Its results precede errors held
back from body checking. A failed state write can force another
initializer pass even when the next probe is already out of budget.

K owns these stacks and decisions within exclusive scratch loans.
The host keeps the syntax tree, type objects, ordered diagnostic
sink and shared scope frames. It projects provider inputs and
services requests for neighboring checkers. Declaration selectors
expire with the projected input. Decoding a successful write
modifies the requested frame through Rust's copy-on-write API.
The API consumes well-formed projections produced from typed objects.
It is not a decoder for arbitrary bytes. The current projection
repeats allocation and name copying between phases. Graph lengths,
indices and emitted byte lengths must fit u32.

The local name table uses checks' bucket operation. The event roster
comes from events. The schedule uses calls' little-endian selector
writer. Algebra supplies formatting and comparison, and snapshot
006 supplies byte search. No external implementation of reachability,
cycle finding or name lookup is needed.

## Evidence

The Rust observer intercepts decisions in a disposable copy. Inline
tests and the application comparison run without these hooks. The
generator compares the ordered errors, component types, declaration
loans, closure selection, action calls and use checks in one binary.
It resets the observed export set on every iteration. A varying
name includes control bytes, empty strings, generated Unicode,
hygiene suffixes and the 64 and 65 byte boundary. The repeated
graph and action scaffolding keeps each operation reachable. The
million iterations do not represent a million different graph
shapes. Dedicated tests vary depth, arity, shadowing, capacity and
propagation independently.

The [seeded audit](oracle/mutation-audit.tsv) covers forty edits in
each of eighteen K files. Each initially surviving edit was replayed
after adding a distinguishing input or explained in the
[equivalence ledger](mutation-survivors.tsv). The dependency walk
had one Wasm timeout. A timeout does not establish a wrong answer.
The initial capture tests never encountered two untyped repetitions
after an arity refusal. The new test checks both the declaration
that should win and the suppression of later instances.

## Syntax and ergonomics

### Sub-RFC for diagnostics on loop proofs

[inferred] Show the first outstanding bound and the induction variable at a
failed loop cutpoint. In the capture scan, selecting typed parameters,
finding a previous spelling and emitting the diagnostic in the same
loop hid which index lost its proof. Separate helpers for silence,
earlier declarations and handoff made this verifiable. The compiler
should be able to print the missing relation without changing the
accepted programs. Check a failing nested scan and a passing split
scan on both targets. Verify unchanged generated code and proof
counts with diagnostics disabled.

### Sub-RFC for a checked word cursor

[inferred] Expose a library cursor over a single exclusive byte loan. Appending
a u32 should reserve four consecutive bytes, return the unchanged
cursor on insufficient space, and otherwise return the advanced
cursor. The operation must support little endian explicitly.
Returning a cursor with a longer lifetime than the input or keeping
an overlapping mutable view must fail. Check lengths zero through
eight, offsets near the address limit and repeated writes. Compare
the resulting instruction and residual-check counts with the current
selector helper before standardizing the operation.

## Performance

[observed] Both section inputs have twelve reverse-declared derives. One chain
ends at a numeric state. The other closes a cycle. Each section calls
the same component checker with an already parsed declaration and
the same empty type environment. The harness compares returned types
and ordered errors before timing. The public workload checks the
acyclic file using shipping Rust and the four-file adapter. It
compares the component types before measuring. Parsing is outside
the loop. Projection, inference, allocation and disposal are inside.

The [raw pairs and allocation traces](oracle/bench.txt) use compiler
91ed8193 and rustc 1.100.1. Three arms rotate across each batch
including a second Rust control. Three warmups precede 21 measured
batches of 256 section calls or 64 public calls. Times are medians
per call. Changes are medians of paired ratios with 10,000 bootstrap
resamples. Memory counts allocations and requested bytes, including
reallocations, divided by four calls. Peak live memory, stack usage
and allocator metadata remain unmeasured.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| component | 7,007.3 | 11,690.8 | +62.66% | +59.33 to +117.40% | 25,424 / 269 | 73,620 / 478 |
| cycle | 12,455.6 | 30,519.4 | +107.39% | +70.89 to +268.40% | 29,096 / 269 | 74,932 / 480 |
| checker-components | 51,365.2 | 74,157.5 | +46.93% | +24.20 to +174.00% | 57,902 / 751 | 107,862 / 971 |

The Rust controls moved by −0.47%, +7.67% and −1.28% respectively.
Shared machine load and wide intervals limit precision. Every lower
endpoint still favors Rust. The largest observed relative slowdown
was on the cycle. Those absolute times also include the creation and
destruction of the diagnostics. The measurements compare deployable
boundaries and do not isolate K execution time.

## Integrated profiling work

Measure the contribution of the two per-query scratch buffers by
tracking maximum requested lengths and retries within a checker call.
Try reusing one scratch pair per nested invocation depth. A borrowed
result must be consumed or copied before the next use, including
during recursive inference. Compare that version with batching all
declaration labels and selector writes for a component. Keep both
the success and cycle cases, empty declarations, stale-slot checks
and diagnostics after an earlier refusal. Rerun the ownership gates
and both isolated and joined pairs before considering adoption.
