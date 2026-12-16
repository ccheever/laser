# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode381.txt, SHA-256 7047d66cac08b3347a6dd66a7ae33d5530f3fdb93459ba8b74453a5b3811ab54

**Remaining verification gap.** Match analysis joins actual arms, while Lean serialization includes an opaque alternative. The new spill test checks absence of havoc and runtime overflow, but never tests this divergence. Add an exhaustive payload match where every arm assigns `d=1`, followed by `1/d`. Compare site-specific proof decisions and retained checks before and after slot exhaustion. Unchanged aggregate Lean counts cannot establish agreement.

The prior declaration, missing-binding, argument-mode and duplicate-slot defects appear addressed. Witness range substring assertions still cannot establish which binding received each range.

**Rust comparison.** Owned K remains 1.48–1.57× slower on numeric inputs and 1.59–1.65× slower on names against matched Rust. Verify identical UTF-8 validation, scratch writes on failure, allocation costs and memory usage. Shipping Rust measures a different implementation.

**Optimization.** Scalar-replace nonescaping private sums and eliminate captures of immutable locals when subsequent expressions cannot alter them. Preserve source-order traps, edits and active-field access.

Keep Rust in place.
