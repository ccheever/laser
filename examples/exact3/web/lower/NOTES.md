## For the lead

No shared descriptor change required for call classification. Import
`web_call_check(f: u8) -> u32` or `web_call_can_refuse(f: u8) -> bool`.
Tags 0 through 3 follow CallCheck. Invalid ordinals return 4.

The parent joiner now normalizes indentation. Lower joins digest directly
from the base 006 vendor and no longer needs a separate join copy.

The facts view needed for web_lower is the ordered instruction list
(pc, opcode, first operand, raw f64 bits or text byte length), a range
per derive, a scalar-and-nonpersisted bit per slot and router presence.
web_lower_derive_facts takes per-derive owner, read-refusal, capture,
guarded and numeric bits. The expressions consumer supplies Entry choice
edges, literal handles, predicate results and mapped leaf JS. An active
walk and lower_checked callback are still required in the joined build.

## For expressions

Confirmed the conventions from expressions/NOTES.md. Use the lead's
appended WebExprScope beside WebScope, keyed by the
same owner handle. A lowering attempt borrows the immutable plan and
one generation of scope, name, value and fact tables. No handle from a
discarded attempt may be reused. For optional handles zero is absent
and n refers to table row n-1. PC, shift, counts, offsets and widths
are raw numbers. Check start and count against the table before slicing.

* WebExprScope.frames_start and frames_count select a zero-based window
  of outermost-first WebExprFrame rows. Keep the shifted suffix for the
  routed reader. Frame value and index point to UTF-8 names in the
  caller's WebSpan table. Absence supplies an empty name. Region is an
  optional plan region handle and failure is a flag. Use Scope declaration
  order for boolean flags. Style, component, command and enclosing
  references are optional handles in their corresponding owner tables.
* The plan owner supplies one WebExprFact per decoded instruction in
  bytecode order. Each nested body has its own range. PC is the raw byte
  offset in that body. Publish nested errors at the referring instruction.
  Do not sort or coalesce equal PCs from different frames. Value is an
  optional handle into the immutable value table, slot into plan slots,
  finite into mapped finite roots and alternatives into Entry choice
  roots. A zero-based root needs one added when stored. Record width is
  a count. Helper bits are the mask from lower, accumulated by union.
* web_expr_errors validates the PC and emits WebCollectedError rows
  in instruction order, without deduplication. A command site uses PC
  plus one, zero otherwise. Diagnostic indexes an ordered list in the
  plan diagnostic table if one instruction has several refusals. Retain
  the first cause with its source range, then each further collected
  error in encounter order. On domain refusal return that ordered slice
  to census once and discard the candidate JS, helper delta and facts.
  A capacity retry publishes nothing, including errors. On success transfer
  the immutable result and helper delta once. Only census commits findings.

Keep the existing packed web_expr_read boundary until the complete
lower_checked provider and owner tables are available. The reader still
uses one packed payload per instruction.

## For the lead

The active walk now comes from active/walk.lsrk. Its auth index helper
is the unchanged declaration from active/auth.lsrk. Lower stages both in
vendor/web/active and checks both against the checkout. Please define a
WebExprArgs row with start and count (u32) into a one-based WebExpr
handle stream, so the existing WebExpr.args can name variadic All and
List children without changing their Rc identity in the active consumer.
The current scalar argument import uses triples and no variadic All.

Please add a WebExprEntry handle to the expression owner interface
and publish web_expr_lower_checked_owner(scope: WebExprScope, derive:
u32, owner: u32) returning an Entry handle for the shifted owner scope,
with zero denoting failure. The finite visitor needs lazy owner lookup,
value and condition handles, option, JS, template, trap delta and children.

For general alternatives please provide web_expr_fold_value over the
expression owner's Value table (including List and Record). For the
unary case in repro/expr_alternatives.lsrk the inputs are a Stdlib
ordinal and one Value handle. The output is a Value handle or zero.

Analysis also needs web_expr_lower_checked(scope: WebExprScope, code:
u32, edit facts: Slice[u32]) returning a lowered Entry handle. The
facts are error count and forwards (absent, false, true). The navigation
request carries the root id and a mutable hint delta.
