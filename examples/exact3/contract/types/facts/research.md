# Research LLP on scalar refinements

**Type** Research
**Status** Draft
**Systems** Language, Compiler, Interop, Exact3
**Author** Codex
**Date** 2026-12-15

## Decision and scope

Keep shipping Rust. The lane brief prohibits reviewers. The Astra
6.3, Fable and Neon seats remain open. The comparison and the two
language proposals below have no independent review.

## What the evaluator must preserve

[observed] A true ordered comparison can establish that a previously
unknown number is not NaN. The opposite branch can only tighten a
value that already excluded NaN. Comparing a NaN with zero fails, so
taking the else branch can leave a NaN in the environment. Inverting
an interval after contradictory tests is also observable. Normalizing
every inverted pair to top lost that information on unary negation.

A second boundary is the exact integer shortcut. Sums of two integers
with magnitudes at most 2^52 are exactly representable. Products
have the analogous threshold 2^26. Elsewhere the transfer steps one
representable number outward, or widens on overflow. The implementation
uses the unchanged base integral functions and the existing standard
library rounding implementation. JavaScript and Rust formatting differ
on a negative zero and on infinities. The formatter selects its mode
before writing either endpoint.

[observed] Both the closure of a tagged enum through a list and a
self-reference in a record can revisit a shape. The visited set must
include the vertex kind. The reported set instead uses the displayed
target. A fresh root gets fresh sets. The fixture that removes each
reported target in turn caught a measurement error from comparing a
full visit sequence with an already deduplicated sink.

## Ownership and costs

[inferred] The simplest version borrowed a Rust ordered map. Moving
the bindings to K removed a second authority for key order, equality,
insertion and replacement. The current store publishes a sorted image
on each write. It can copy a long prefix and suffix to change one
word. A branch copies its complete parent, and a merge queries each
branch for each visible variable. These costs are included in timing.

The adapter still visits Rust syntax and calls the containing type
checker for inferred types. Static Plan data reuses the data group's
decoder. It validates every child, including those beyond the first,
before a nonempty list fact can be trusted. A short output during that
validation must request a retry. Substituting a type fact would lose
the precision of a valid concrete list.

## Sub-RFC 1. Mutable prefix loans

[proposed] Add `take_mut(n)` to a mutable slice, with the same checked
extent as a read-only prefix. Until the last use of the prefix, the
parent has no other borrower. On an out-of-bounds request use the
existing failure path. A zero-length prefix still carries the parent's
lifetime. Forbid returning a prefix of a local array.

[observed] `take(3)` returns a read-only slice. Lending it for output
yielded LSR0105 and LSR1003. The short-capacity formatter test now
uses distinct three-byte and four-byte arrays. A mutable prefix would
let a single array exercise several capacities. Compare code size,
bounds obligations and spills in both targets before adding syntax.

## Sub-RFC 2. Branch selection of immutable byte views

[proposed] Permit a conditional expression that chooses one of
several immutable byte slices at a single `let` binding. Its lifetime
ends at the shortest incoming lifetime. A missing alternative or an
escaping stack reference fails verification. An exclusive parent stays
unavailable through the last use of the selected view.

[observed] Reassigning a slice variable for the four ingress prefixes
hit LSR1013. Each branch now calls the same formatter. Try the single
binding on those four prefixes and on empty and non-ASCII names.
Reject the change if alias diagnostics weaken or generated code needs
an extra allocation.

## Comparison design

The section uses an already checked file with a clamping helper, a
bounded action parameter, a guarded write and an else branch. The
refusal case changes the initial percentage to 101 after resolving
the declarations. Both implementations receive the same expression
and precomputed indices. The integrated run checks the complete
valid file from its parsed syntax. Shipping Rust supplies the reference
and an identical control. The reference has the same refinement body
as the comparison implementation. No subtractive estimate is needed.

The timed sample rotates Rust, duplicate Rust and K, dropping three
warm-ups. Each of 21 paired samples contains 256 section calls or 64
integrated calls. The intervals resample paired ratios. A separate
instrumented build counts allocator requests and requested bytes
over four calls. Those are traffic measures, excluding stack storage,
allocator overhead and peak resident memory.

## Traversal protocol

The first ownership pass still chose expression and view branch
order while visiting the Rust AST. The current projection supplies
preorder rows with exclusive subtree ends. K maintains the open
frames, child ordinals and postorder actions. Scope requests carry
the parent and child indices, including an empty block token for
an absent arm. The adapter releases scopes on the matching pop.
The statement protocol schedules state writes before invalidating
derives and resets state after a helper body. An erased action
requirement gets checked but never narrows an action parameter.

## Earlier measurement

The [first sample](oracle/bench-before-store.txt) retained a Rust
ordered map and visited syntax in the adapter. Its gaps were
+234.62% for proof, +204.86% for refusal and +33.03% for the
containing checker. These are historical samples from implementation.
The later version also changes the ownership boundary and the
order in which work crosses it. A difference between those samples
cannot isolate the cost of the store.

## Paired baseline after moving all three indices

The [raw samples](oracle/bench.txt) use compiler 335a4d45. Both
isolated builds run the same refinement pass on an already checked
application with a clamped function, two states, an action parameter
and a conditional assignment. The refusal case changes the initial
state to 101 while retaining the declared 0 through 100 range.
The reference uses the original source with a public timing hook.
The comparison checks the ordered errors outside the timed region.
The checker row uses the stock release library and the public check
entry with only the refinement modules replaced.

There are three warmups and 21 rotating triples. Each arm calls
the pass 256 times or the checker 64 times. Times are per-call
medians. The change is the median of within-triple ratios and the
interval resamples those paired ratios 10,000 times. A second
optimized build counts requested bytes and allocation events over
four calls. The table divides those totals by four. It does not
measure resident or peak memory.

| Workload | Rust ns | K adapter ns | Change | 95% paired interval | Rust bytes / allocations | K bytes / allocations |
|---|---:|---:|---:|---:|---:|---:|
| proved | 2,701.2 | 16,496.4 | +483.41% | +452.89 to +524.00% | 9,051 / 115 | 57,409 / 572 |
| refused | 2,970.2 | 17,397.5 | +411.01% | +386.64 to +469.73% | 9,391 / 122 | 57,665 / 573 |
| checker-facts | 30,212.2 | 42,558.6 | +45.38% | +23.39 to +70.64% | 66,742 / 909 | 115,100 / 1,366 |

The duplicate Rust arm changed by −1.18%, −0.80% and −0.32%.
The machine had other work running. These intervals describe
variation inside this run. They exclude variation across machines
and compiler versions. Each lower endpoint for K is positive.
The memory cost also rules out attributing the whole gap to noise.
The successful pass requests 457 more allocations than the reference.

[inferred] The next experiment should reuse the result buffers and
store field spans in a single borrowed table. A single call for a
whole branch could avoid materializing each parent snapshot. Profile
the joined checker before changing that boundary. Preserve the
duplicate-target, shadowing, branch-order and short-output probes.

## Joined measurement

The [joined run](../oracle/bench-joined-facts.txt) repeats the
same checker input with all eleven groups. It measures the public
API against the stock Cargo release. The two arms allocate the same
objects visible to a caller, including the complete checked program.
Their internal temporary storage differs. The combined adapter
requested 251,401 bytes in 2,548 allocations against Rust's 66,742
in 909. The paired time gap was +165.97% with a 95% interval from
+163.29% to +250.26%. The duplicate Rust arm moved −0.84%. Keep
the original. These numbers include other groups and cannot identify
the incremental cost of moving one index.
