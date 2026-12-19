# LLP 0049.017.011, incremental window proof, code review — Astra

**Family:** Astra
**Provider/runtime:** OpenAI gpt-6.3-astra via Codex CLI, high effort
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent code review of the same implementation and results after rebinding, additional controls and independent author submission. Final timing runs were in progress.
**Input:** Laser-Ibex3.M7rKdG/panel/increment217.txt, SHA-256 5e755aba8a226b1013743dc9185f32c79914c028f82e0260637954c25cae4167

**Resolved.** The shared-proof objection is closed for the stated Draft claim. Five replays agree outside the three literal quote lists, eight inherited objects are shared, and prior images were rebound. The frozen-author experiment supports independent K-only transfer of this cached invariant. The arithmetic, pre-clamp overflow obligation, decreasing phase rank and ordered replay composition look sound. The new edge controls, `wrongExit`, bidirectional padding and corrected `Reschedule` commentary address the earlier objections.

**Corrections.**

- Strengthen `renew.rs`’s safety comment with `limit = min(edges.len(), i + trail.len() - n)`. The stated inequalities alone cannot justify preserving the limit after scalar append when `i == limit`.
- Make `record.py` use `compare.py`’s stricter literal-only normalization. Include the private `FirLoop.log` alongside `ElmLoop.log`.
- Describe shared-block mutations as one corrupted instruction exercised through three paths. `lostPop` and `lostPair` alias `stuck`.
- Qualify the author’s branch-saving claim. Scalar removal still executes a conditional branch and an unconditional jump. Count taken branches separately.

**Rust and performance.** Incremental Renew is an appropriate direct policy control. A Rust-versus-Rust crossover is unnecessary for this claim. Optimized Rust can inline publication and combine writes, while volatile retained Rust imposes additional constraints. Neither isolates ordered-history cost. Trail lacks shipping Rust.

Prioritize long equal-pair regressions. Test a saturated-window specialization where `limit == len` remains invariant, eliminating repeated clamp updates. Cache the live top across cancellations, invalidate it on removal, and preserve every ordered store and publication. Measure isolated and integrated costs, including code size and stack usage.

Final timings remain open. No ratification.
