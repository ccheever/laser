# LLP 0035 local branch hints — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the local code generation controls, alternatives, source, RFC excerpts and measurements. Dispositions are in LLP 0035.002.
**Input:** Laser-Branches.rwaBiu/panel/branches.txt, SHA-256 b68a83e53af19fea62094c12543932fd448d7cd82fde3364c21dc5d7e2ced038

**Recommendation:** **No**—do not expose either hint to authors on the opt-in CLI now.

### Material Findings

1. **Brittle, function-wide ergonomics with unmeasured downside:** Injecting empty `asm volatile("")` into *every* two-arm conditional in a function is AArch64-Clang-specific, relies on an undocumented optimizer barrier, and cannot distinguish predictable shortcuts from unpredictable branches where `csel` wins. Likewise, `always_inline` nearly tripled the caller's static frame (336 → 960–1,008 bytes) while stock-graph layout mean (−0.65% [−3.24, +1.55]) spanned zero. Although correctness, ABI, and Lean checks stay intact, exposing toolchain-coupled CLI knobs now risks drift and regressions.

2. **Undiagnosed root cause vs. equivalent Rust:** Equivalent Rust branches naturally under the unchanged linker using `#[inline]` and identical conditionals, whereas inlined K C still if-converts (+38.42% on mixed). Both target the same LLVM backend, so the gap likely reflects Clang's C-to-IR lowering versus `rustc`'s—not an unavoidable ARM64 limitation. Adding an inline-asm barrier skips checking for a portable C-emission fix.

3. **Insufficient evidence:** Current wins come from one hash kernel on one M5 Ultra host via a whole-program linker flag, with no linked-consumer data for the empty-asm hint, no second kernel, and no unpredictable-branch or cross-target tests. Empty `asm volatile` may also inhibit adjacent scalar optimizations.

### Simpler Alternative & Stop Rule

Run a **private emitter-only experiment** (internal harness, no public CLI flags): first diff pre-isel LLVM IR of inlined K vs. equivalent Rust for a portable C-lowering fix; then test all four hint combinations across two kernels (predictable and unpredictable branches), full-graph layouts, and stack budgets under unchanged links.

**Evidence to change decision:** No portable C fix exists, and the harness shows zero-excluding wins on ≥2 kernels and full-graph layouts without unpredictable-branch regressions or excessive stack growth.

**Stop rule:** Drop the `asm volatile` hint if IR diffing yields a portable C fix, if unpredictable branches or another ARM64 target/Clang version regress >5%, or if full-graph intervals still span zero.
