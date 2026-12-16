# LLP 0038, Shaped run cache — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the initial cache port, tests, timings and proposed port review guidance. The research records the subsequent controls and changes.
**Input:** Laser-GlyphCache.0j3gBR/panel/glyphcache.txt, SHA-256 a27dd57335828682e08c438938234f92ff0047598a2dcebaca13f28dce58d327

**Assessment: Revise** (experimental only; keep shipping Rust; ratify neither LLP 0038 nor LLP 0034).

**Correctness, Ownership, and Cancellation:**
Functionally sound: `SafeBits::from_run`, `cache_order`, `cache_compact`, `cache_key`, `cache_glyphs`, and `cache_policy` preserve Exact3's semantics, missing-flag safety, and exact prefix charging. Ownership and cancellation boundaries are disciplined: Rust owns heap storage, scheduling, and `.await` points; K borrows bounded views synchronously, and `append`'s 1 KiB scratch stays outside the async future. Two fragilities: `strict` assumes `cache_order` never returns `0` on non-empty slices (`stop.min(take) - 1` underflows), and Lean's 932/932 checks prove only memory/trap safety, not cache semantics.

**Authoring and Syntax:**
`cache_policy` is clear and crosses to TypeScript without glue. `cache_rank` exposes real proof and syntax friction: a fixed `0..<33` loop, explicit wrapping addition with manual carry/bounds guards to appease the checker, `as_u64` noise, and an `indexed` tag plus unused `empty` slice lacking view/slice polymorphism.

**Challenging the Rust Performance Comparison:**
The benchmark violates LLP 0034's own "same algorithm" rule. K's 22–75% `build` speedup conflates language codegen with two algorithmic upgrades withheld from Rust: single-pass 64-bit `SafeBits` (vs. Rust's two-pass loop) and chunked `charge!` (4096/256 elements vs. per-element). Meanwhile, all five `query` cases regress 89–183%, yet `k` vs `forced` is flat (~0–2%), showing runtime checks aren't the bottleneck—FFI overhead and branchy, unspecialized `cache_rank` are. All eight full-job `k` vs `prior` comparisons are unresolved; `k` vs `ship` gains come from other overlay code, not the cache.

**Making K Faster (Author vs. Compiler):**
- *Author control:* Fuse `cluster_start` and `safe_at` (or batch queries) to halve FFI crossings and duplicate searches; split `cache_rank` by direction/storage to hoist branches; match Rust's `build` algorithm.
- *Compiler work:* Strengthen verifier range/invariant reasoning for `base + (width >> 1)` to remove manual guards; pursue cross-language LTO/low-overhead leaf ABI and branchless binary-search codegen.

**Decisive Falsifier:**
Port single-pass `SafeBits` and chunked `charge!` to Rust, and specialize/fuse K's query. If Rust matches K on `build`, the build win was algorithmic; if fused, specialized K still regresses on `query` with `k` vs `forced` flat, FFI and codegen—not caller structure—dominate.
