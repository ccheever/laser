# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/worddraft57.txt, SHA-256 39a0585f2248a2888e072a97466c7b3da0f922f7a36337b7155d9e9c5a061b00

**0046.028 — Revise before implementation.** Bind the unit to the resolved signature, query, selection, displaced site IDs and proof packet. A consistently relabeled packet could prove identical values while selecting an incorrect guard. Lean should require element index `j` or byte offset `8*j` for word `j`, consuming exactly `bytes/8` sites. Reject mixed read forms and unrelated displaced checks.

Audit C formals, inline operands and tail pointer arithmetic for double scaling. Guard original element length before selected access. Test every threshold ±1, addresses aligned to eight but not sixteen bytes, untouched short outputs and incomplete batch tails across all modes. Lean value equivalence leaves generated guards and borrow validity independently accountable.

**0046.029 — Revise the destination rule.** Permit the base as either destination of the final non-writeback X load. Snapshot both values before either write, invalidate the base afterward and reject subsequent memory operations. This permits a two-word leaf returning directly in `x0`. Blanket rejection simplifies validation but can force moves and increase register pressure. Verify tied input/output constraints and clobbers before enabling overlap.

Decode pairs before scalar operand lookup. Extract Rt2 independently, scale signed imm7 by eight or sixteen, reject negative and unsupported offsets, and check both destination ranges. Reserve both Q chunks atomically. Mutate addressing mode, width, second destination, immediate and unused writes. Require order-sensitive results because OR and population conceal reversal. Retain the restricted offset grammar.

**Performance and Ibex.** The isolated experiment gives no convincing instruction advantage. Prioritize proving the loop’s remaining-length bound, eliminating redundant guards and induction variables, then testing independent accumulators against equally optimized Rust NEON. Preserve overflow, tail and ownership guarantees.

Use `words()` to populate owned `[u64;4]` arrays and flatten safely. For individual sets, consider an explicit borrowed-array accessor. Contiguous bulk borrowing requires an engine-owned representation contract. Price extraction, allocation, peak memory and reuse separately.

Benchmark shipping `is_empty` in its actual inlined emitter context alongside matched-boundary Rust, optimized scalar OR and NEON. Inspect linked loops, placement and spills. Report process-level uncertainty by link order. Require demonstrated parity per primary workload and integrated caller before adoption. Keep shipping Rust unchanged.
