# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/wordstudy57.txt, SHA-256 dd36fef1dbfe5aa7d20efe04e755acd49e44d677ab777c4a093d73ef6a40b139

**Verdict: price the instruction before admitting it.** Read-only review of the packet only; nothing here ratifies anything.

**Challenges**
- "It used a pair load" is juxtaposition. Results say the spans cannot price an instruction. The `ldp` may simply be LLVM pairing two written loads, and `fmov` and the 84-byte loop shell differ too.
- Split K moved 0.67→0.80 on link order. That placement effect exceeds the 7–12% gap being chased.
- Matched Rust (636 bytes) and by-value, inlined `RegSet::len` are weak references. Rust NEON is the shipping bar, and K loses to it.
- `Slice[u64]` does not supply the representation agreement; `&[RegSet]`→words is equally unspecified. That contract moved 0.56 versus 1.3–1.4, more than any load shape.
- X pairs don't reach `compute_liveness`. It needs several bases and eight result words; one read-only base and six outputs is the real limit.

**Ranked next steps**
1. **Assembly-only ablation, no grammar.** One `.s` file with identical loop shell, toggling `ldr`×2/`ldp` and `umov`/`fmov`, swept over loop-head alignments. It is small on disk and adds no compiler latency. Stop if the effect is under placement noise.
2. **Generic non-writeback LDP Q and X.** Prove once that a pair refines two single loads (distinct destinations, base read before either write). Existing proofs then transfer with no per-algorithm theorem.
   - Decode with mask `0xffc00000` against `0xad400000` and `0xa9400000`.
   - Reject writeback, LDNP, STP, LDPSW, negative imm7 and `Rt==Rt2`.
   - An X destination equal to the base invalidates the base.
   - Make the footprint bitmask word-granular, since X pairs at `#8` straddle chunks.
   - Popcount and union are commutative, so add an order-sensitive control (`a & !b`) to catch swapped destinations.
3. **`Slice[u64]` fixed and inline.** This is frontend-only with the same machine model: guard in elements, indexed-read sites replacing `read_u64_le` in displaced-check accounting, little-endian stated as a proof assumption. Evidence: identical linked words and digests against the byte build, and which guards survive in `total`.
4. **Multi-base views with record output**, proved against `union`/`difference`. Only this gives X pairs a consumer.

**Beating Rust with the same guarantees**

Rust NEON presumably rests on hand-argued `unsafe` loads; K has one proved guard. To close the speed gap:
- Use `ldp` plus `fmov w,s`, with the model knowing a defined halfword implies zero upper bits.
- Replace `tail(i)` with a pointer-bump shell.
- Add proved `uadalp` accumulation once a consumer wants totals.

Compare only against equally batched Rust NEON.
