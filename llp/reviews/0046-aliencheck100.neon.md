# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/aliencheck100.txt, SHA-256 620016edf4a57e3892197dd9a63aab9d74db4691b54d799ed1ed6e3f89fd5418

1. **Correction:** `direct_kportable` does target `carried` (`flow::solve::<true, true>`, safe/inlinable) under `broad=true`. However, disassembly shows `control` also calls `#[inline(never)] outside`—not only `flat`—so `control` is not clean shipping Rust. Also qualify the ~4% / ~9% trail as **`live_*` only** (`emit_tuned_kportable` is inside `emit_noise`; `analysis_*` is unprinted).

2. **GO:** Restricting claims to validation, scratch outcomes, and non-sentinel coordinate counts—with negative identity checks confined to `controls()` fixtures and `swaps.cases` value-only—matches the evidence. Do not imply `chain.cases` or the 14 ignored tests were verified here.

3. **GO:** `rows_extraction` (0.990–0.997) and `rows_ordinary` (0.988–0.994) sit near `rows_noise` (0.992–1.001), and `emit_tuned_kportable` (1.000–1.011) sits inside `emit_noise` (0.994–1.013); treat ~1% differences and full emission as unresolved.

4. **Correction:** Agree against defaulting the shared loop, unknown mechanism, 5 process medians per mode/order, and no paired K/K claim. Replace "bimodal" with "high-variance regressions" (median/min/max of 5 points cannot prove bimodality) and note `480 center neon` also regresses (up to 1.403).

**Challenge & beating Rust:** `control` is tainted by `outside`, and `tuned` lacks shown code/safety parity. With identical guarantees, K could beat Rust by eliminating the C-ABI boundary (cross-language LTO inlining or whole-pass K lowering) and lowering static slice/aliasing proofs into hoisted bounds checks and auto-vectorized loops.
