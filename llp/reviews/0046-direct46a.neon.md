# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46a.txt, SHA-256 bc3aa83b344ec271896707f6da3b956897741eb15b46160d786fb2163c59fdad

**Overall & Implementation Plan (LLP 0046)**
LLP 0046’s evidence does not justify jumping to handwritten machine leaves. Neither Exact3 nor Ibex blames missing instructions; the listing shows `decode_all` fails to inline `decode_inst`, constructing and copying a 40-byte stack `Instruction`. Yet the plan puts fixed assembly (`0046.002`) in P0 while deferring its prerequisites—footprints (`0046.006`) and register ABI (`0046.007`)—to P1. **Blocking:** Reorder P0 to fix inlining, in-place construction, and representation first; move `0046.006`/`0046.007` ahead of `0046.002`. Moreover, `emit_assembly` bans `certify` module-wide, rejects non-scalar locals, and forces `force_all_checks=true`, conflicting with `certify no_alloc` callers and `Slice[u8]` leaves.

**Rust Comparisons & Beating Rust with Equal Guarantees**
Comparing narrowed K output (`0046.008`) to shipping Rust measures a workload change, not codegen parity; comparing K’s non-inlined C output with FFI bridges against LLVM-optimized Rust penalizes emitter bugs. To beat Rust *with identical safety guarantees*, K should exploit what Rust lacks:
1. **Guaranteed inlining and write-only views (`OutSlice`)** eliminating stack copies without `unsafe`.
2. **Verified precondition/range hoisting** proving slice bounds once per loop/block via K’s verifier to emit unchecked accesses, beating LLVM’s heuristic bounds-check elimination.
3. **Lexical loan-proven `restrict` emission** and static capacity proofs enabling alias-free auto-vectorization.

**Sub-RFC Review & Better Alternatives**
- **0046.000 (Layout):** Natural-offset assertions cannot solve packed/aligned storage. *Fix:* Emit C `_Static_assert` and Rust `const` checks for size/align/offsets, plus explicit padding fields.
- **0046.001 (Scratch):** Two-pass sizing+fill doubles decode work; partial writes on error risk exposing uninitialized data. *Fix:* Use typestate `OutSlice` (splitting initialized prefix from uninitialized tail) and derive stack bounds from linked object metadata, not manual callee summaries.
- **0046.002 (Machine leaf):** *Blocking performance/scope:* Straight-line 1–64 instruction leaves with a bridge call cannot express loops/stores and will lose to inlined Rust via call overhead. *Alternative:* Target inlinable intrinsics/IR or batched loops before fixed leaves; scope trust boundaries per-function, not per-module.
- **0046.003 (Inspect):** Pre-link listings miss LTO/linker changes. *Fix:* Inspect post-link symbols and surface Clang `-Rpass-missed` remarks for inlining, spills, and vectorization.
- **0046.004 (Compare):** Bounded differential tests miss rare bugs and shared spec errors. *Fix:* Match Rust flags/ABI strictly and add SMT bit-vector equivalence (e.g., Z3) for leaf bodies.
- **0046.005 (Lanes):** 16-byte popcnt has no measured Ibex/Exact3 bottleneck. *Alternative:* Add portable typed SIMD (`v128[u8]`) lowered to Clang vector builtins so vector ops inline seamlessly.
- **0046.006 (Footprint):** *Blocking soundness:* Inferring `[0,16)` from the portable body’s "first operations" is syntactically brittle and breaks under IR reordering. *Fix:* Derive footprints from explicit `requires len >= 16` contracts and capability tokens; update `validate()` to admit slices.
- **0046.007 (Registers):** A custom private ABI forces call-site adapters and blocks inlining. *Fix:* Reuse standard AAPCS64 (`x0–x7`) for zero-adapter calls, or emit constrained inline asm inside inlinable functions.
- **0046.008 (Storage):** Valuable architecture win; keep full-row benchmarks separate so workload changes never masquerade as compiler wins.
- **0046.009 (Exact words):** *Blocking soundness:* Runtime text reads crash under execute-only memory (XOM) and break with BTI/PAC/linker veneers. *Fix:* Verify linked words offline against the final binary, not at runtime.
