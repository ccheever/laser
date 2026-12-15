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

Use the lead's appended WebExprScope beside WebScope, keyed by the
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
* Emit WebExprFact in evaluation order per body and scope, including
  nested reads at the referring instruction. PC is relative to that body.
  Do not sort or coalesce equal PCs from different frames. Value is an
  optional handle into the immutable value table, slot into plan slots,
  finite into mapped finite roots and alternatives into Entry choice
  roots. A zero-based root needs one added when stored. Record width is
  a count. Helper bits are the mask from lower, accumulated by union.
* Diagnostic is a handle into the attempt's ordered error rows. Retain
  the first cause with its source range, then each further collected
  error in encounter order. On domain refusal return that ordered slice
  to census once and discard the candidate JS, helper delta and facts.
  A capacity retry publishes nothing, including errors. On success transfer
  the immutable result and helper delta once. Only census commits findings.

Keep the existing packed web_expr_read boundary until the complete
lower_checked provider and owner tables are available. These are the
agreed handle conventions for the next join, not an integrated reader.
