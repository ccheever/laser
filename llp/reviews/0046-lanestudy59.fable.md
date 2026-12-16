# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/lanestudy59.txt, SHA-256 a1d763cd145c8fc90533eca0ce59b4183df4fd2c38a8f28960cb1a26b00eba8e

Packet only; nothing run.

**Comparisons**
- **Optimized:** the bar is `live_rustborrow`, and `live_kcombo` trails it by 6.9–7.8%. `rows_scalar` already wins the row and `rows_vector` flips sign with link order, yet every loop arm loses. So store shape is unproven as the loop cost. `live_rustsimd` losing to plain Rust undercuts "Q stores explain Rust".
- **Shipping:** evidence stops at emitted C, an emission interval reaches 1.199, and shipping Rust pays no per-update call. No shipping claim is supported.

**Level 1, named lanes**
- Clang still chooses the stores, so "check the link" needs level 2's decoder without level 2's guarantee.
- Field comparison forces lane extraction, so checked and unchecked shapes diverge; measure both.
- Reject lanes that don't map to adjacent little-endian offsets.

**Level 2, exact stores**
- Reads-first protects values, not ownership; disjointness must come from the borrow.
- In comparison mode the stores hit scratch and a copy follows; the benefit exists only unchecked.
- Allow only unsigned-offset STR/STP, no writeback, base never written. Mirror `loads == expected` with an exactly-once store mask.

**Recommendation:** build one store decoder with two uses: a contract on authored words and an audit on linked bytes. Default to level 1; use level 2 only where the audit fails.

**Beating Rust, same guarantees**
- Fixed-length views: zero length branches against Rust's one; four freed argument registers take the result pointer off the stack.
- Return an in-vector "changed" flag so the caller skips reload-and-compare.
- Batch in K with sets resident in V registers, traversal order preserved.

**Minimum evidence, real Ibex3**
1. Hand-written oracle row (thin pointers, two STP Q) in the loop. Stop if it loses to `live_rustborrow`.
2. Existing harness, both orders, paired with `live_rustborrow` and Cargo release. A win needs all four intervals below 1.000 at loop and analysis level.
3. Bit-equal on all 9,559 and 7,747 inputs, the exception case and the register-255 edge.
4. Decoder rejects swapped lane, overlap, gap, store-before-load, writeback and aliased base.
5. Linked disassembly: two STP Q, no UMOV, ≤104 bytes.
6. Allocation counts unchanged; clang, Lean and byte costs reported; no new persistent files.
