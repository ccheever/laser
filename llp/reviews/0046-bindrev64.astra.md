# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindrev64.txt, SHA-256 a25fe1f5e951c53dc4adbe854991f70149543177847c5b1edc4451848b490661

**No demonstrated correctness blocker in the revised packet.** The export guard now follows the presence of a reverse declaration, including portable builds and mixed modules where that declaration remains unselected. That closes the previously identified gap.

Two regression tests deserve strengthening.

- **Partial overlap.** In `witness`, `shifted` is identical to `uses`. A checker that detects equal pointers but misses intersecting ranges could reject this case for the wrong reason. Give the two mutable views distinct starting addresses within one allocation, keep both immutable views separate, and assert that every backing array remains unchanged on rejection. Exercise both portable and proved exports.
- **Full-width results.** The 8,379 caller cases use small values. A bridge that accidentally truncates every lane to 32 bits could pass the entire grid. Add asymmetric high-bit patterns to state and data, including cases where the returned index selects an edited word.

**Rust comparison.** Identical words and identical proof scripts make `prior` a useful control, but forcing checks throughout the module does not isolate the cost of caller checks alone. Compare optimized Rust with equivalent ownership guarantees, range handling and observable outputs. Measure the checked foreign boundary separately from the internal typed caller. Keep shipping Rust as an independent integrated baseline.

**How K could win.** Carry validated extents and exclusive loans across consecutive sweeps, retain vector state in registers, and eliminate repeated argument packing and redundant internal guards. Require a composition proof preserving intermediate observations, invalid-span behavior and edit ordering. Give optimized Rust the same opportunity to inline and fuse, then compare paired end-to-end timings and memory costs.

No ratification.
