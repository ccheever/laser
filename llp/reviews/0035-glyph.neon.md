# LLP 0035 incremental line hashing — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon, no tools
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the line hash port and bounded addition proposal, research and RFC excerpts, source, tests and paired results. Dispositions are in LLP 0035.
**Input:** Laser-Glyph.hEDwQp/panel/glyph.txt, SHA-256 bbe918ad201d94b496f5bc5b666a11c3c031cd757a709c3f11c3d365e7cdc2b5

**Verdict: Keep shipping Rust; do not promote.** Ownership is sound (immutable by-ref records, zero allocations, no aliasing) and pinned outputs match, but K loses to matched Rust, the adapter is brittle, and layout evidence is inconclusive.

**1. Performance, Evidence, and .002's Incomplete Diagnosis**
K's `ship` wins on `short` (-10.17%) and `long` (-10.02%) come from zero-byte shortcuts (`k/byte` ≈ -13%); K loses to `ship` on `rich` (+3.97%) and to matched `rust` everywhere (`short` +15.48%, `long` +13.18%, `rich` +5.80%). `k/rust` is fair, and `wire/rust` (+9.50% `short`, +3.65% `rich`) confirms per-glyph ABI overhead. Yet .002 misses a larger gap: on `long`, `wire/rust` is unresolved (+1.67% [-6.26, +6.54]), while **`k/wire` is +12.98% [+2.71, +21.27]** despite 170 vs 174 instructions and zero internal calls—an undiagnosed K codegen/branching deficit. On layouts, `repeat/k` noise (+2.21% [-8.65, +7.85]) and `old/ship` regressions (+5.87%) swamp the 6.8% glyph-loop share, making parity untestable.

**2. Adapter Risks, Correctness, and Ergonomics**
Manually mirroring Rust's `#[derive(Hash)]` byte framing (array lengths, `Option` discriminant width) couples correctness to unstable stdlib internals on 64-bit little-endian—already causing the first-trace `[LayoutUnit; 2]` length bug. FFI `.unwrap()`s add panic paths. Five duplicated structs, hand-computed `ZERO4`/`ZERO8` constants (no `const` powers), and `line_window`'s contorted dead branch are ergonomically worse than derived Rust.

**3. Verifier Proposal (.003) Disposition**
Reusing `FarkasCert` and Lean replay preserves soundness, but hardcoding one 3-fact template is ad hoc. In `farkas.rs`, 1-hop relevance filtering excludes `e<=u64::MAX` for variables already in `rel`'s multi-variable facts. **Disposition: Defer .003** until a second kernel needs it, then add a capped 2-hop upper-bound closure instead of a single pattern. **Defer:** join-fact propagation, new ABIs, raw-pointer contracts, and hash intrinsics/syntax.

**Concrete Speedup and Falsifier**
First, diff `k` vs `wire` `line_glyph` assembly to eliminate the +13% `long` kernel deficit. Second, pass a stack-allocated 8-glyph batch (`count<=8`, matching 5–13 glyph traces) into one `certify no_alloc, no_trap` K call, amortizing calls without allocation or unsafe reinterpretation. **Falsified if** batched `k` stays slower than `wire` on `long` or fails to beat `ship` and reach simultaneous-CI parity (high ≤ 0%) against inlineable `rust` on `short`/`rich` at zero added allocations.
