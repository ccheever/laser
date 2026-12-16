# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/indexfollow75.txt, SHA-256 b3cc50441fc44ef1fa28785f41bf0c8ecd57969b9780fd3ddd5f8d520145e02e

**Verdict:** No blocking defect found in the supplied revisions. Both earlier findings appear resolved.

- **Early predicates.** `Unequal` and `AtLeast` now select distinct proof constructors and matching unsigned 32-bit C expressions. The four kernel examples exercise both acceptance and cross-rejection. The test comment is inaccurate, though. `0x42 ^ 0x41 = 0x03`, so HS and NE differ by two bits.
- **Independent bounds.** Lean’s `support` preserves the old derivation alongside fresh comparison evidence. Rust likewise retains unaffected `Below` facts before inserting new ones. Both invalidate evidence when either operand changes. Add a focused regression that establishes two bounds, consumes the first after establishing the second, then independently overwrites each operand.
- **Block extent.** The arithmetic is sound under the stated premises, including a stride smaller than the block width. `coverAt` establishes conditional containment and permission. Its quantified extent conclusion still depends on the concrete index and allocation premises.
- **Cycle and 64-bit guard.** The schedule preserves the full-width limit, rejects the all-ones sentinel, and checks equality before either countdown expires. The positive-multiple argument handles a cycle beginning at the start. The widened entry-clock conversion preserves `2⁶⁴−2`. The alternate schedule’s equivalence remains an informal argument, as documented.

**Rust comparison.** The 144 additional Rust calls strengthen correctness evidence. They establish no performance comparison. The alternate schedule increases guarded steps by 4,632, approximately 6.4%. Compare optimized Rust and K on identical inputs, separating guard cost from execution and reporting paired timings and memory costs.

**Faster K experiment.** Peel the first round. Both pointers initially name the same element, so load its successor once, retain it as the slow position, validate it, and load the fast successor. Join the existing equality and countdown sequence. This removes a redundant indexed load and address calculation while preserving invalid-hop detection and last-round equality. Recheck path evidence and clock coverage, then measure short walks separately because peeling increases code size.
