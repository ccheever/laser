# LLP 0049.012.006, Equivalent reductions — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/regroupfix127.txt, SHA-256 8c3c092d8fe5fa722f316030013636754bdda87dddece7d7b3d361ebae68ab45

**Closure**
- **Incomplete retry reports (Astra High):** Closed. `regroup::failed` validates all `0..count` declarations, axiom lines, and EOF, rejecting truncation or extra output.
- **Unchanged regressions & dropped tactics (Astra/Neon):** Closed. `identical()` skips unchanged reordered groups; `strengthen()` prepends `SOLVE` before `STANDARD`.
- **Missing operators (Astra Low):** Closed via receipt `operators`.
- **Unfold race / fuel arity (Neon):** Closed by stated invariants.

**Remaining Blockers**
No soundness blockers remain. Non-blocking limits: hitting the 64-proof cap still fails opaquely before `reduction_limit` is emitted; `regroup::failed` hardcodes one `sorryAx` axiom tuple and `STANDARD` (skipping `WIDE`); `term()` excludes shifts/masks.

**Rust Comparison**
A proved 32-byte `ldp`/`orr` block does not beat shipping or tuned Rust (`chunks_exact(4)` + NEON intrinsics), which LLVM inlines and unrolls. To beat Rust with equal guarantees, K must prove cross-iteration multi-accumulator AC folding, inline proved blocks into loops, and elide bounds checks from proved slice lengths. Keep Rust in production.
