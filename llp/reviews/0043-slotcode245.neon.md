# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/slotcode245.txt, SHA-256 4e02e6086b2e52f82cf82f8c7fc9892123951d43726ff68c6fd3bae1c233bce9

**Proof & runtime correctness:** Sound. Reassignment stays within `spare.bindings` before transfer or witness generation, preserving `index_vars`, unique slot ownership, and runtime checks on omitted sites. No unused parameter exception was added. Minor issues: `replaceable.pop()` is LIFO (breaking order), and a recurring evicted `LocalId` in `spare.bindings` would bypass `contains_key`.

**Observability:** `explain_operand` gives a clear limit message, but overloads `ConservativeOp` and only matches bare `PureExpr::Local`, missing compound expressions using an omitted index.

**Costs & overreach:** Negligible compile cost; tightly scoped, with no overreach into parameters, ABI, or IR.

**Missing negatives:** Tests omit (1) hot non-store temps (`SliceLoad` indices) blocking eviction, (2) an evicted cold temp dropping a dependent proof while keeping its runtime check, and (3) colliding temp names after slot reuse.

**Rust & K speed:** 50→53/83 proves nothing about speed; LLVM elides checks via range analysis without a 32-slot cap. K could run faster—preserving guarantees—via live-range slot reuse instead of function-wide packing.
