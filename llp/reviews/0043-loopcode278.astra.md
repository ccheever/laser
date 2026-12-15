# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/loopcode278.txt, SHA-256 f06de15046f84342a21d5b25a7551f9a3f336a8b318c2a7e9899a3fa51d2da3f

**Remaining compiler issues**

- `operation_type` encodes edited slices as `__kEdit[dst,Slice[u32]]`, while ordinary parameters lower to `inout dst: MutSlice[u32]`. Unless `resolve_type` independently normalizes these representations, valid edited targets fail exact type matching. Add a regression asserting identical resolved types.
- Anonymous signatures leak concrete parameter names. `local_call` checks invocation labels against `sig.params`, so `f(v:x)` can succeed for `identity(v:u32)` and fail for an equivalent target named `w`. Reject explicit labels on anonymous operations.
- `order_instances` traverses outgoing edges in encounter order. With the caller declared before the template and targets, reversing first uses can reverse instance ordering. The supplied ordering test declares both targets first, masking this case. Sort traversal edges by stable declaration and pair identity.

The duplicate guard and compact marker reservation address their respective concerns.

**Rust comparison**

Match entry boundaries, observable edits, failure behavior and fuel accounting. Measure inlineable generic Rust separately. K could inline specialized predicates and eliminate independently proven redundant bounds checks while preserving contract attribution and edit order.

Static review only. No execution or ratification.
