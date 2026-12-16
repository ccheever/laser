# Read a borrowed table while editing it

**Type:** RFC

**Status:** Draft

**Parent:** [Render core port study](research.md)

## Problem

[observed] In [slot registration](shared/slots.lsrk), lookup and
insertion both need the first route whose key is at least the new
look id. Lookup calls rc_slot_index. Insertion scans backwards
because a call to that helper rejects an editable row slice. The
[reduced case](BLOCKERS.md#reading-a-borrowed-row) still fails
on 3214567e. Work to shift the suffix remains linear either way.

## Proposed rule

[inferred] Permit an editable Slice of fixed-width numeric records
as a direct argument to a read-only Slice parameter of the same row
type. Use the existing read call spelling. The callee borrows the
same address and length until it returns. Keep the parent inaccessible
for edits, moves and release during argument evaluation from the
point of the loan and through the call. Require disjointness from
any other editable argument. Preserve the callee's length obligations.
Refuse this conversion for calls that can retain the borrowed view.

An explicit method would expose the change of permission but would
also require a rule for assigning that expression to a local. Start
with a call-only conversion, with no change to stored values or ABI.

## Acceptance

Test a local and a sibling reader on native, Pilot and Wasm. Verify
an empty table, first and last positions, duplicate look, out-of-order
insertion, a spare row and the write immediately after the read.
Reject a write through the reader, a second argument editing the
same table, an escaping loan and failure to meet the length guard.
Keep the current negative tests for overlapping writers. Inspect
the emitted call for copies and the retained guard count. Compare
rotated pairs for small, sorted, random and reverse registrations
against today's backwards scan and both Rust representations. Report
comparisons, bytes moved and time per batch. No speedup is assumed.
