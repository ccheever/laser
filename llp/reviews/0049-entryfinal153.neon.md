# LLP 0049.019.001, Public machine procedures — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/entryfinal153.txt, SHA-256 406d455c14c0ebbaa6157f4467f0486c059998569174d12c9a97e6dba9900887

**Verdict: Keep** (as an experimental opt-in) once the in-progress workspace suite passes.

**Acceptance & risk:** Proof and execution criteria are closed for straight-line, index-0 `u32` leaves. Independent author submissions built unchanged; Lean replays raw words to authored operands and proves guarded, high-bit-independent trace equivalence under standard axioms. Object, archive, linked-entry, and in-process byte/alignment checks hold; 864 `deposit` and 2,592 `mix` cases (including dirty-upper-half calls) match Pilot and Rust; 15 negative tests reject without publishing. No blocking soundness risk remains within the stated TCB (frontend/ANF lowering in `source.rs`, caller aliasing preconditions), though the unfinished workspace suite gates landing.

**Rust comparison:** The benchmark undercuts any performance claim: authored entries run 1.13x–2.79x slower than separately compiled matched Rust and ~3x–5x slower than inlined Rust (mode 3). Sub-2ns dependent loops under varying load also cannot isolate causes. Treat this strictly as an overhead diagnostic, not a speed result.

**Next transfer test:** A counted-loop or multi-element indexed slice leaf (e.g., a reduction or transform over `n` elements) to test loop/bounds proof scaling and amortize FFI overhead against optimized Rust.
