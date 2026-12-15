# Research LLP on typed holes and verification

**Type** Research
**Status** Draft
**Systems** Language, Compiler, Interop, Exact3
**Author** Codex
**Date** 2026-12-15

## Decision

Keep shipping Rust. The lane brief prohibits reviewers, so the
Astra 6.3, Fable and Neon seats remain open. Neither the comparison
nor the language proposals has independent review.

## Correctness and ownership

[observed] In the [diagnostic grammar](parse.lsrk), scope entries
split on commas only at depth zero and outside quotes. The three
bracket kinds share a counter. The parser must accept mixed closes
and unmatched punctuation as the pinned implementation does.
A candidate name instead splits on comma and space without a depth
check. Rust starts with a valid string. The byte interface adds
validation before scanning. The [generator](oracle/generated.rs)
compares malformed bytes at that boundary and valid input with
`HoleInfo::from_message`. A round trip alone would miss the
ambiguity of unescaped delimiters.

[observed] [Scope selection](scope.lsrk) must hide an outer name
even if its inner binding fails the candidate test. The table stores
indices into the loan. The output preserves the encounter order.
[Publication](publish.lsrk) merges span runs stably. A fallback
location loses to a recorded location, and the first authored
occurrence wins over an expanded root. The host constructs the
public Rust map after K selects the winners. The [plan](plan.lsrk)
orders requests and preserves the boundary before root expansion.
It requests child policy checks before component inference. The
first matching declaration is used for a written argument, while
the last typed callback declaration replaces earlier ones.

[observed] The first mutation run missed a two-underscore binding,
an incomplete last merge run and a suppressed error without any
request. A field whose declared type is unknown still supplies a
field expectation. An absent field supplies a different expectation.
An `includes` receiver that calls `map` can borrow a list expectation
from the needle. The nested callback, a bounded list and two-argument
action signatures now exercise decisions that single examples missed.
See [private state tests](oracle/cases.lsrk), [expression cases](oracle/expect_cases.rs)
and [verification fixtures](oracle/verify_cases.rs).

## Sub-RFC 1. A checked mutable prefix

[proposed] Add a fallible operation that returns a mutable slice of
length `n` when the caller owns at least `n` elements. It consumes
the exclusive loan for the lifetime of the returned slice. Failure
must publish no change. Overlapping edits remain illegal, including
use of the original slice through a callback. A return through a
short-output branch ends the loan. This would let a single fixed
buffer exercise every capacity boundary.

Test zero, exact, one past the end and the maximum representable
length, then check rejection of a second mutable borrow and of a
read through a stale parent. Compare native and Wasm range checks
and measure whether one entry guard suffices for a counted copy.
The current short-buffer probes use distinct fixed arrays.

## Sub-RFC 2. A diagnostic for nested loop proofs

[proposed] When the proof of a loop cutpoint fails, identify the
first missing bound, its source expression and the nearest loop
that changes a dependent variable. Preserve proof requirements.
In the visit planner a counted loop over `p[kind]` inside a larger
dispatcher failed. A smaller function binding `count` once before
the loop verified on both targets. The diagnostic should distinguish
a missing index bound from a failure to recover an invariant.

Test the original nested form, a bound captured by a local, a
mutating alias and a one-past-end case. Report proof time and
residual checks separately from run time. The alias and overrun
cases must retain checks or be rejected.

## Performance hypothesis

[inferred] Materializing a fresh workspace for small requests and
copying displayed types can dominate a lookup. A reusable workspace
must have a distinct loan per active recursion level. Reusing an
outer loan during nested inference would invalidate pending slices.
Compare the unmodified Rust oracle, the equivalent isolated Rust
hook and the shipping checker with the same parsed input. Report the
allocation cost of all projections and error objects. A faster parser
alone would not establish a faster checker.
