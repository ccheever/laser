# Bounded mutable row prefixes in renderer tests

**Type:** RFC
**Status:** Draft
**Systems:** Language, Verification, Exact3
**Author:** Codex
**Date:** 2026-12-15

[observed] A local FixedArray of RcLayerWrite can be lent exclusively
as a whole. Chaining take_mut fails LSR0107 on the pinned compiler.
The scalar spelling works. See BLOCKERS.md and rc_case_queue.

[inferred] Allow a temporary mutable prefix of a local numeric record
array as one direct edit argument. Evaluate the length once, retain
the exclusive root lock, and reject an excessive length before the
callee writes. Preserve writeback on false. Keep named mutable views,
overlapping arguments and escaping the loan illegal. Include arrays of
nested records already accepted by the existing lowering.

Compare the current explicit length argument, a library wrapper
checking the prefix, and the direct spelling with no change to ownership.
Test zero, exact, one past, duplicate loans, unchanged tails and a
callee that edits then refuses. Compare the native and Wasm checks,
Pilot status, object code, requested moves and frame cost before
adopting a change. A simpler diagnostic alone may suffice.
