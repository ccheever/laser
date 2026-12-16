# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/families322.txt, SHA-256 8440ec11692e1bfda62df77cb878a2a8b8bfa71dcb6ca86a26ec717cf105ef8b

**Record generics are not earned as a standalone feature on this evidence.**

**Evidence gaps**
- The scan measures repeated field shapes, not need. Request 16's 74 directories cite traits *or* generic types and are never reconciled with the 14 private groups.
- The pages map stays blocked on loans and open key storage after `Entry[K, V]` parses.
- The repro reports line 2, but the doc says the header fails. Establish which.

**Wrong-code risks**
- Lowering is token-based (`ty.concat()`, exact `[kind, id, ":"]`), so brackets collide with indexing and fixed-width fields.
- `Entry[u32, u32]` lets swapped constructor arguments type-check.
- `SourceMap::origin` has no end check, so synthesized instances inherit the previous row's location.
- Instance names enter interface hashes, and padding varies with `T` across the Rust ABI.

**Rust comparisons**
- Typed/Rust 1.289 with a range of 0.47–3.62 supports no ordering. Overflow checks and no allocation are not shipping conditions.
- Rust's parameter buys trait-bounded impls; without generic functions, K gets declaration dedup only.
- The fair baseline uses newtypes, since named forms stay nominal.

**Faster K, same guarantees**
- All 14 groups are private, so mandating field order and padding forfeits scalar replacement and packing where no ABI is exposed.
- Specialize on constant flags, as `origin.rs` does.

**Falsifiers**
- Adapted inputs yield negligible edits, remove no bug class and unblock no program.
- The 74 directories mostly need operations rather than records.

**Direction**
- Classify the 74 by blocker.
- Build the pages map end to end, loans first.
- Admit only named specializations, and only when 0043.028 operations require them.
