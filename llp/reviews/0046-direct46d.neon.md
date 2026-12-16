# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46d.txt, SHA-256 cb93d2475c2f3fcfa8790820d35ba3dd26e487e45ffd5bcca4967e387789c963

**Blockers (Clang, Evidence, ABI)**
1. **Clang safety:** Local `register ... __asm__("xN")` variables must bind immediately before `__asm__ volatile`—after bounds checks and reference calls—or prior calls clobber them. Because `MachineLeaf::writes` records `x0..x5`, `.011` must subtract `"+r"` operands from clobbers (Clang rejects overlap) while clobbering `v0..v7` and scratch `x6..x15` so Clang preserves `out_ret` (in `x6` on 6-arg `mix`).
2. **Evidence:** A unique word substring in `_laser_<name>` weakens `.009`: it proves neither reachability nor post-bounds-check execution. `MachineLeaf::parse` must fork to reject `ret` and check block pin lengths.
3. **ABI:** Dropping `BL` still leaves a non-inlined bridge writing `*out_ret` per 16 bytes.

**Rust Comparison & How K Beats It**
Comparing to a *non-inlined* Rust status call flatters K; shipping Rust inlines NEON/popcount, returns in registers, and auto-vectorizes. With identical guarantees, K can beat shipping Rust by returning `(status, u64)` in `x0`/`x1`, inlining validated blocks at K call sites, and hoisting bounds checks over batched exact-word SIMD loops where LLVM under-vectorizes.

**Keep Conditions (No Ratification)**
Keep `.011` only if locals initialize post-check/post-call, clobbers exclude `"+r"` regs, 6-arg `out_ret` preservation is tested, bridge ordering/reachability is verified beyond substring search, and `.011` decisively clears the Rust baseline.
