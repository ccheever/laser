# LLP 0049.017.014, Machine control across Laser languages — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-20
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direction267.txt, SHA-256 c1aa4390b3111ae56d4662c2fc1aaca22b0ac8cf7f6c2e83873b43860b23129b

**Blockers first**
1. **Unproved wins:** `Transfer.transfer` and `Submit.installed` only prove `k ≤ 63` (or invalid width). Every shape where `P+K` beats shipping Rust (`mixed`, `one`, `late` at `k = 1024, 4096`) is outside the proved domain. Inside it (`nine`, `max`), `P+K` loses to shipping Rust, `P+Rust`, `group4`, and `ordered`.
2. **Rust comparison is confounded:** `P+Rust` (`matched.rs`) beats or ties `P+K` on all six shapes (`mixed` 347.91 vs 443.82 ns; `late` 451.54 vs 454.6 ns). `P+K`’s gains over shipping Rust come from algorithm/contract shape, not K’s machine control.
3. **Semantic/control gaps:** `adapter.c` calls `abort()` on nonzero `laser_tally` return, but `Submit.consume` assumes `t 0 = 0` and leaves the error branch (`pc 17`) unproved. `Exterior` checks only final values, not transient writes. `Direct` forwards incoming flags, yet the proof does not quantify over arbitrary flags.

**How K could beat tuned Rust with the same guarantees**
Close the `k ≥ 64` proof gap (including removing the updater’s extrema-separation restriction), eliminate the validator’s redundant reads (e.g., two extra reads at `k = 65`), and prove fused SIMD/grouped kernels that beat `P+Rust` and `ordered`/`group4` *inside* the proved domain.

**Strategy challenge**
45% machine control is too high when `P+Rust` already beats `P+K` on P’s unchanged client and Ultra—not P—caught P’s 5,214-bit bug.
- **Allocation:** 30% machine control (gated on beating `P+Rust`), 30% executable verification (`k ≥ 64`, general ABI), 40% transfer/baselines (Ultra, Astra, O2).
- **Falsifier:** Reverse K-first if `P+Rust` or Ultra/Astra-checked Rust matches `P+K`’s speed and linked guarantees on the stateful Ibex consumer with lower proof effort.
- **Most useful correction:** Benchmark K against `P+Rust` and tuned Rust (`ordered`/`group4`) exclusively within the proved domain.

**Concrete tests**
1. Force nonzero `laser_tally` return to exercise `pc 17`/`abort()`.
2. Test/prove `k = 64, 65` with adjacent extrema (`≤ 3` apart).
3. Randomize incoming CPU flags before `bridge_submit`.
4. Log all memory writes to catch transient exterior mutations.
