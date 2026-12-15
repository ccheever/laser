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
