# LLP 0049.019.005, Inline machine helpers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/carrycode165.txt, SHA-256 6058a1d93aa52c6bd2d6a0a3a6aeb93b285f0df876acfa36233ca1c3733e0282

**Verdict:** No P0 soundness regressions in result propagation, scope visibility, aliasing, width views, backward CFG checking, or the Lean proof model (`ArmBlock`/`Broadcast`).

**Issues**
1. **P2 — Potential panic in `Results::view` (`result.rs:145`):** `WORDS[source.origin.slot.trailing_zeros() as usize]` indexes an 18-element array during `expand::prepare`, before `analyze()` enforces `x0..x17`.
   - *Repro:* `let a=f(out d: x19).d` then `let b=a.w` (whenever `register()` accepts `x18..x30`).
   - *Fix:* Use `WORDS.get(...)` and return `Err`.
2. **P3 — Whitespace edge case (`result.rs:18`):** `rhs.trim().rsplit_once('.')` leaves trailing whitespace on `base` (e.g., `let bias = half .w`), causing a misleading `unknown inline result` error. Trim `base`.

**Rust Comparison Challenge**
- The L=17 gain (0.94–0.97) overlaps identical-text positional variance (0.97–0.98), while L=4,096 loses ~1.3%.
- Run 1 overlapped proof tests and both runs reused seeds; no runtime win is shown, yet K pays a steep source-ergonomics cost (manual register maps vs. Rust's 6-line `#[inline(always)]` helper).

**Beating Rust (Preserving Guarantees)**
- **Overlap `Lbig` latency:** Software-pipeline the next block's `ldp` + NEON `uaddlp` across the scalar `prefix` dependency chain; preserves straight-line proof structure and linked-word Lean replay.
- **Scoped scratch allocation:** Allocate `let` connections from a declared scratch pool at expansion time—matching Rust ergonomics while still emitting fixed, verifiable words.
