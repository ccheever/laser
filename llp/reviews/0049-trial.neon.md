# LLP 0049, independent language trial — Google Gemini 4 Neon

**Family:** Google Gemini 4 Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent advisory design review of the trial before results. Same prompt, first three sections of the draft, brief and transfer for each seat.
**Input:** SHA-256 cc39f78feaa4942972cd5a7635b2861fd0b7f745c1d19c175606dc18b36ad965

**1. Leaf-kernel blind spot caps what simplification this trial can prove.**
This trial can find a radical simplification only for flat leaf kernels, not a systems language. Its largest blind spot is task homogeneity: `window`, `carry`, and `unfold` are non-allocating, single-loop leaves over caller-borrowed buffers. A narrow DSL or whole-function checker can halve tokens by sidestepping modular verification, cross-call aliasing, resource ownership, and scale. The most decisive falsifier outside either frozen compiler is a post-freeze **modular composition test**: have the fresh author write a non-leaf caller chaining two tasks over reborrowed, read-overlapping sub-slices, then swap the callee's register or schedule choice while keeping the caller unedited and independently verified. Thus, the trial legitimately supports only a Stage-1 existence proof for cleaner verified leaf control, never a general simplicity or replacement claim.

**2. The Rust comparison is asymmetric; K can accelerate while keeping guarantees.**
Comparing verified code against "optimized Rust" conflates unverified LLVM heuristics with proven control. Rust provides zero post-link instruction or schedule proof, can silently lower `window` to `memcmp` or speculative vector loops, and relies on `unsafe` C-ABI casts without verifying ABI compliance; at L1 sizes (256 bytes, 1,024 words), call glue and optimizer luck dominate. K can run much faster with identical guarantees by hoisting bound, `UINT32_MAX` overflow, divisibility, and disjointness proofs into one zero-conversion C-ABI prologue (removing wrapper cost and inner-loop checks) and emitting verified arm64 NEON—128-bit `BIC`/`ORR` lanes for `carry` and 16-byte compares for `window`—under the same linked-code verifier.

**3. Recommended direction (Confidence: 0.80).**
Finish the isolated trial untouched, add the post-freeze composition falsifier, treat Rust strictly as an unverified speed ceiling, and promote winning ideas only to a Stage-2 multi-caller and ownership trial, while pursuing verified NEON and zero-conversion prologues in K in parallel.
