# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/firelast98.txt, SHA-256 caf1ec93a1e0a025a3906539acfa52e6891c10f32c1ed9fa521443ea0f17ae3e

**Verdict:** Land as Draft after four material fixes (no ratification).

**Fix:**
1. **Rust controls:** Keep safe-API Rust with internal `unsafe` intrinsics (`controls.rs` `halves`, beating K 2.9–3.3×) as primary comparators, not ceilings; reserve ceilings for unguarded assembly (`libyuv`).
2. **Pilot:** Clarify or remove "Rotate the order" for independent sessions, and require avoided reconstruction in *both* ordinary controls before expanding.
3. **Thresholds:** Resolve the hanging Bonferroni vs. intersection-union sentence by fixing one parity gate rule.
4. **Admissibility:** Price host ABI and admission parity explicitly.

**Keep:** Plain-patch control, skip rule, post-freeze faults, held-out inputs, calibration.

**Beating Rust equally safely:** Add verified lane and halving ops (`REV32`, `SHADD`, `SHSUB`), hoist admission to link time, and propagate caller facts across checked `bl` calls to eliminate wrapper overhead.
