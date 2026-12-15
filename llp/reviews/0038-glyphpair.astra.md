# LLP 0038, Paired glyph searches — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the first paired implementation and preliminary replay results. See LLP 0038 for revisions and retests.
**Input:** Laser-GlyphPlans.sIZJg4/panel/glyphpair.txt, SHA-256 84991435ffda0764e02e7b8b2049f78ddec2b4fcd931c88bac4e04b616eda41c

**Revise and retain experimentally.** Keep the fused call and paired loop, remove the tiny specialization, and leave Rust shipping. Retention depends on completing release, ownership, unordered-input and integrated checks.

### Correctness and verification

- Independent bases and shared widths look sound. RTL inversion and result reversal preserve the intended predicates. Unordered compatibility depends on Rust’s particular probe schedule, which `partition_point` does not guarantee across toolchain changes.
- `direct_and_indexed_lookups` constructs its oracle with `sort_unstable()` and `dedup()`. Shipping construction collapses adjacent duplicates in traversal order. For `[8,5,8,4]`, those produce different tables. Resolve this apparent contradiction against the actual baseline before accepting regression results.
- Lean establishes bounded mathematical ranks and equivalence to separate modeled probes. It leaves wrapping arithmetic, K lowering, ABI layout, policy composition and Rust correspondence unverified. Guard failures silently become legitimate empty cached ranges. Add checked-build diagnostics for unreachable exits.
- Exhaustive ternary arrays through length eight are valuable. Extend differential testing to randomized longer unordered arrays, reversed bounds, mutated caches, duplicate sentinel offsets and simulated lengths around `u32::MAX`, including wide dispatch.

### Ergonomics and ownership

One immutable loan and a value-only result simplify ownership. Inspect generated bindings for pointer retention, layout, conversion failures and the Rust `unwrap()` contract. Portable site checks alone cannot establish those properties.

`+%` followed by carry guards, repeated empty returns, magic `33` and `(comparison)!=rtl` obscure the invariant. Document the width bound and directional truth table. Explain why reuse intentionally discards extension flags. No language change seems justified yet.

### Performance

Paired K trails shipping Rust by **46.2% / 54.4%** and paired Rust by **33.2% / 43.6%** on whole/all captures. Neither improvement over initial K clears the repeat band. The tiny branch has no demonstrated incremental benefit.

The Rust control rewrites `glyph_range` globally and applies an unseen recovery patch. Verify identical refusal behavior, callers, optimization settings and generated code. Add a fused K control with separate searches to isolate crossing savings. Replay checksums omit decision fields and can collide. Compare complete outcomes on identical serialized inputs.

Profile integrated callers first. Investigate shared initial loads, branchless base updates, proven guard elimination and amortizing crossings across adjacent decisions. Give optimized Rust the same opportunities. Report integrated uncertainty and memory costs before reconsidering adoption.
