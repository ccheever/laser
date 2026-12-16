# LLP 0038, Shaped run cache — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cache port, tests, timings and proposed port review guidance. The research records the subsequent controls and changes.
**Input:** Laser-GlyphCache.0j3gBR/panel/glyphcache.txt, SHA-256 a27dd57335828682e08c438938234f92ff0047598a2dcebaca13f28dce58d327

**LLP 0038 — Revise and retain experimentally.** Keep shipping Rust.

**Correctness.** The unordered-input test reproduces Rust’s search algorithm without establishing valid cache semantics. For `[8,5,8,4]`, sorting and deduplicating offsets leaves glyph order and safety bits untouched. With the supplied flags, both 5 and 8 appear safe, yet the cached range `5..8` can return `[8,5]`. This is inherited behavior. Specify the public contract and test selected glyphs against an independent oracle. Consider disabling reuse for unordered inputs.

**Ownership and cancellation.** The bounded windows and first-failure accounting look sound. Rust retains storage and the scratch borrow ends before suspension. The cancellation test misses dropping immediately after the *last* suspension because it always polls to completion there. Exercise that drop separately, verify resource release, and compare suspension positions against Rust. Matching final balances alone cannot establish identical work before each yield.

**Authoring.** Keep named policy records. The dummy slice, three search-mode booleans, wrapping midpoint and silent zero returns obscure the search invariant. Try separate typed search entry points and a shared bounded-search implementation. A recurring inability to prove `base + half < len` from maintained interval bounds would justify compiler proof work. This example alone warrants no syntax change.

**Performance.** Construction changes the algorithm substantially, especially the single-pass mask builder. Give optimized Rust the same mask strategy and charging windows before attributing gains to K. All eight incremental job comparisons remain unresolved. Shipping comparisons cannot isolate this cache.

Expose one borrowed lookup returning predecessor, exactness and index. Measure actual paired-request frequency, then benchmark fused K and fused Rust alongside both original APIs. Inspect linked code for repeated ABI validation, mode branches and redundant guards. Preserve boundary validation and prove internal bounds. Pursue general specialization or check elimination only if those costs recur.

**Decisive falsifier.** If an equivalent fused Rust lookup still beats fused K across both layouts beyond the repeat band, duplicate searching fails as a sufficient explanation for the query regression.

**LLP 0034 — Keep as experimental review guidance.** Preserve the idiomatic baseline, record author effort and separate algorithmic improvements from compiler effects. Continue porting independently of adoption.
