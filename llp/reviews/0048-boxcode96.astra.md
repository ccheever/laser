# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/boxcode96.txt, SHA-256 c9c9cc3a3340d9a2e93e550f03aa66e24ba80fd73bb0d7a278595ec238d4d0a7

**Reproducibility.** The packet specifies four schedules but supplies only three listings. Include the missing listing, exact toolchain and SDK versions, build commands, rebuilt compiler digest, generated artifacts and analysis script. The replay derives its expected hash from the same build. Preserve independently frozen reference hashes.

**Correctness.** The packed arithmetic looks sound on little-endian Arm64. The timed leaf trusts a separately supplied group count. Verify its derivation against the checked caller and inspect the actual call site. Assert return values. Run zero, saturation, alternating and rounding-transition cases against linked implementations wherever supported. Destination canaries cannot detect source overreads. Add protected-boundary tests. Supply the promised memory, rounding and helper-clobber rejection results. Replay alone leaves universal equivalence unresolved.

**Comparison fairness.** Rust receives three slice lengths and computes loop bounds. K receives a precomputed quotient. Include equivalent setup in a second timed comparison. Inspect optimized Rust assembly, test normal release overflow settings, and allow an inline intrinsic tail at 961. One intrinsic implementation cannot establish a ceiling. Shipping Rust is unavailable. Keep that comparison unresolved.

**Measurement bias.** Rotating a fixed sequence preserves neighboring pairs. Shuffle independently with balanced call orders. Analyze identical-arm drift separately by execution order, since pooling can cancel bias. Verify placement variation for Rust too. Three builds per order provide weak support for bootstrap tails. Increase independent placements and preregister the estimator, stopping rule and schedule selection.

**K opportunity.** Try checked NEON widening pairwise accumulation, rounded narrowing and interleaved independent loads with bounded scalar tails. Require the same ownership, bounds and clobber guarantees. Record unsupported instructions as frozen-language limits.
