# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/worddraft57.txt, SHA-256 39a0585f2248a2888e072a97466c7b3da0f922f7a36337b7155d9e9c5a061b00

Not ratified; both need revision first.

**Rust comparisons**
- "Matched Rust" (636 bytes, autovectorized) is a weak reference. Rust NEON still leads 7–12%, and your isolation run shows load shape isn't why: 029 offers size and integer expressibility only.
- Shipping `is_empty`/`len` are `#[inline(always)]` on values; an indirect call on both sides handicaps Rust. Reference the inlined method in its `emit.rs` caller.
- Split K moved 0.67→0.80 with link order, swamping any pair effect. Pin loop-head alignment in the integrated run and predefine the parity margin.

**028**
- The guard sits outside the proof: the packet's unit is compiler-attested, so rejecting a substitution shows only consistency. Derive the C constant and packet field from one value, add `_Static_assert(sizeof *base == 8)`, and test lengths 0–3 and 4–31 on both types; bytes compared with 4 is the unsound swap.
- Identical words carry two guards; key proofs on the unit.
- `reads()` and `guarded_sites.len() * 8` are byte-specific; index sites need their own count, with exactly immutable `u64` elements.
- Alignment is an unproven export precondition; say so.

**029**
- Match bits 31–22 entirely (`0xa9400000`, `0xad400000`); mutate to STP, LDNP, LDPSW, W/D/S pairs and pre/post-index.
- imm7 scales by 8 for X, 16 for Q; Lean must reject odd X imm7 and Q pairs past chunk 3.
- Decode before `s.x n` (the base holds no value), range-check Rt2, and guard `t ≠ t2` explicitly: sequential `put` would model an UNPREDICTABLE encoding as "second wins".

**X base**

Non-writeback overlap is architecturally defined, but it makes the footprint order-dependent (against 0046.017) and saves one register that an ordinary later write to the base, already modeled by Lean's `put`, recovers anyway. Reject, with a diagnostic and negative mutation.

**Ibex sets**
- One set: `words()` into the existing 1–6 scalar ABI; no layout, no pair load.
- Batches: caller-owned `Vec<[u64; 4]>` filled through `words()`, borrowed via `as_flattened()`; price the fill.
- Zero-copy needs an upstream `repr(transparent)` contract. `compute_liveness` needs several views and writable outputs, which neither RFC provides.

**Beating Rust**

Hoist the guard from the checked `i+4 ≤ len` invariant onto one induction pointer, then prove fifteen-set byte accumulation (15×16 = 240 fits a byte) before one `uaddlv`.
