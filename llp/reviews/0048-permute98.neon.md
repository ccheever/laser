# LLP 0048, Language design — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/permute98.txt, SHA-256 b863af9f5f3bb3de98661a933e9f6fd5a16a437f1e46e34ba43599b834a44918

**Blockers & Concrete Checks (0048.004–0048.005)**
- **`perm` expression:** Demanding raw hex opcode masks (`#0x4e403800`) is brittle and invites copy-paste drift; if the ISA model maps `(arrangement, arity, map)` to an instruction, use a symbolic disambiguator only when opcodes collide. The syntax also omits `ext` byte offsets.
- **Incomplete generalization:** Halving remains a hardcoded primitive family, and `Halves.lean` is still disconnected from decoded words and loop invariants—leaving arithmetic refinement unproved.
- **`op`/`use` leaks:** Treating all temporaries as `out` formals exposes callee internals, and trusting parser placement leaves a TCB gap where shifted invocations on identical words go undetected.
- **Concrete checks:** Reject out-of-range lane indices, opcode/map mismatches (including colliding maps), invalid `ext` immediates, nested `in`/`out` or `edit`/`out` aliasing, `edit` written before read, interior branches into expanded `op`s, and >4096-word expansions before copying. Test negative-odd `shsub` (`-32768 - 32767`), D-register upper-half zeroing, and multi-site/cross-listing `op` reuse.

**Inlining vs. Real Machine Calls**
0048.004 is checked macro expansion, not a call mechanism. It duplicates code and proves nothing about `bl`/`ret`, return continuations (`x30`), caller-private frame survival, or internal calling conventions. Do not count `op` factoring toward composable calls.

**Challenging Rust Comparisons & How K Can Beat Rust**
Current comparisons are mismatched: `controls.rs` uses `unsafe` intrinsics (dropping safe-Rust guarantees), `safe` Rust is a scalar strawman, `libyuv` omits 16B tail/shape guards, and unpinned M5 runs drifted ~30% (64→84 ns) without auditing LLVM unrolling in `halves` or shipping-level allocation/validation costs.

To beat shipping Rust *with the same guarantees*, K should exploit what safe Rust cannot: (1) propagate verified invariants (disjointness, bounds, unchanged validated data) across module boundaries to eliminate guards without `unsafe`; (2) preserve compact layouts end-to-end; and (3) combine checked internal calling conventions with explicit dual-vector unrolling to avoid AAPCS spills and LLVM schedule fragility.
