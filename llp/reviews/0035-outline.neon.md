# LLP 0035 outlining dependency handling — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent second design review after screening and before confirmation results.
**Input:** Laser-Hot.oNVwfW/panel/outline.txt, SHA-256 7eb33061a83dca1d955418fafd12ab7a2498b7bfdc60ab40900d4b1f6aaf0e69

### Observations
- **Tail-outlining (`tail` vs `old`):** Clear wins occur only on `insert` (-4.40% [-7.34, -1.79]) and synthetic holds (`one`/`dense`/`reuse`/`shift`, -5.53% to -6.77%). `burst` (-1.89% [-6.71, +1.63]) and `layouts` (+0.17% [-2.31, +2.38]) are unresolved. `retain` accounts for just 7/5,379 samples (0.13%) on `retained`.
- **Rust baseline divergence:** On `retained`, `tail` matches `matched` Rust (+0.35% [-2.69, +3.55]), yet both trail `shipping` Rust by ~7.4% (3248/3254 µs vs 3026 µs). Conversely, on `burst`, K beats `shipping` by 16.9% (2690 vs 3256 µs) while trailing `matched` by 14.5% (2355 µs). On `dense`, `noinline` adds 16.8% to `matched`, whereas `tail` is +109.8% slower than `matched`. The Rust adapters also omit K’s session checks.

### Inference & Material Concerns
- **Rust comparisons are confounded:** Comparing K to `matched` overstates K’s codegen deficit because `matched` lacks native session/poison checks; `dense` shows most of the gap is FFI/check overhead, not `retain`’s stack frame. Meanwhile, the `layouts`/`retained` gap to `shipping` (+5.4%/+7.4%) is shared by `matched`, indicating an algorithmic or data-structure difference in the Exact3 port rather than K codegen.
- **Compiler implementation is unjustified:** The packet’s own stop rule applies—gains are confined to `insert` and synthetic holds with zero integrated `layouts` win. Special-casing `Tail`-struct outlining for nonpaged `bool`/`u32` owners without contracts adds fragile trap/drop/alias complexity for a single non-integrated caller.
- **Simplest approach:** Stop compiler work on `retain`. If an integrated hotspot later warrants frame-free fast paths, test `cold`/`noinline` callee attributes to aid Clang shrink-wrapping before adding custom IR/C lowering.
- **Where K can win safely & next priority:** Prioritize `retained` (and `layouts`) by investigating the ~7.4% `matched`-vs-`shipping` gap and the shared glyph-hashing hotspot (364/5,379 samples). Secondarily, target `burst`’s release/cleanup path, where K already beats `shipping` safely.
