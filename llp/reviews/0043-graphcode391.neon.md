# LLP 0043, Keeping K simple at application scale — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/graphcode391.txt, SHA-256 b0d511e5af47cf3d3e89880a9f17954fad605c13a6d94a03646d233614f7a8a7

**Regression & Correctness Gaps**
- `numbers.rs` tests only `±0` pairs and checks `>>shift` (sign bit alone), omitting NaNs, subnormals, magnitudes, evaluation order, and native binaries; non-zero values with matching signs would pass.
- The survey treats Rust’s const-vs-runtime divergence as an empirical quirk rather than unspecified `±0` tie-breaking in Rust/LLVM `minnum`/`maxnum`, making general Rust-parity unspecifiable.
- `hoist` hoists `rows[16]&2` only inside `painted_clip`, not to `painted_read`, retaining per-call checks.

**Invalid Performance Comparisons**
- Geometry’s `matched` handicaps Rust with branchy bit-twiddling instead of `f32::min`/`max` (single-instruction `fminnm`/`fmaxnm` on AArch64), invalidating the 0.704× K advantage.
- Full-projection `trial` times `wire::input(s)` serialization every iteration while Rust reads `Snapshot` directly, invalidating the 1.23–1.28× ratio.

**Faster K Preserving Guarantees**
- Lower ordered extrema (via pattern recognition or an explicit IEEE `minimumNumber`/`maximumNumber` primitive) to AArch64 `fminnm`/`fmaxnm` or branchless selects, removing the 40% zero-tie branch penalty (3.74→5.25 ns).
- Avoid `wire::input` copies and use Lean proofs to retire the 289 remaining native checks.
