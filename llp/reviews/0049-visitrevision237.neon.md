# LLP 0049.017.013, Checking callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-19
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design re-review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/visitrevision237.txt, SHA-256 72376c3770b538b1c79d5991ecacabbc3277235b3b2c6b4cec497c0bedb64698

**Blockers:** None to trying this as a bounded selected entry. The revised contract closes the prior unsigned-comparison, read-after-write, and frame-ownership gaps, and `lift.lsrm` matches the stated clobbers and frame rules.

**Advice:** Explicitly test `left.len == u32::MAX` so the natural-number invariant handles the final `w6` increment without wraparound ambiguity.

**Rust control challenge:** Comparing scalar, out-of-line K against optimized inlined Rust conflates call overhead with LLVM auto-vectorization and store-forwarding elimination. Conversely, an out-of-line Rust control pays full AAPCS64 register-shuffling costs, muddying the comparison. Add a non-vectorized inlined Rust control to isolate call cost from SIMD.

**How K can beat Rust (same guarantees):**
1. **Custom ABIs:** Exploit minimal-clobber `proc` conventions on register-pressured, non-inlined calls where shipping Rust’s AAPCS64 spills.
2. **Verified scheduling:** Forward `w11` instead of reloading `right[i]` (sound under the RAW model) and fuse `sub`/`cbz` via `subs`.
3. **Deterministic SIMD:** Once NEON is modeled, emit verified unrolled vectors without relying on fragile LLVM heuristics.
