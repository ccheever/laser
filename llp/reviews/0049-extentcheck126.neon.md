# LLP 0049.012.005, Fixed views — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/extentcheck126.txt, SHA-256 5213dc2eb25c3bd1001a656b84b167eb3650bdc3ecdf33bcb1e0d9e26c084595

**Follow-up code review**
Prior concerns are resolved: `rcases` fixes list shape before fuel independence, unrelated private names in other modules no longer collide, combined replay diagnostics distinguish `--fixed-view` failures, local specialization calls `k_local_result_*`, and `abi_verified: false` plus `.h`/`.rs` hashes bound the trusted native ABI.

No concrete false acceptance appears in the Lean proof or generated bindings. Two minor gaps remain:
1. **Conservative proof brittleness:** `fixed.lean.in` omits `suffix`, `first`, `plus`, `minus`, and `modulo` from `simp only`, so valid straight-line callers using slice or arithmetic helpers will fail replay.
2. **Boundary trust:** C callers rely on an unchecked non-null/alignment precondition (`*words`), and `native.rs` records the `abi` field with literal `[N]` rather than the concrete width.

**Challenging the Rust comparisons**
Comparing an out-of-line `extern "C"` call (`fixed_4_*`) against inline or shipping Rust is structurally asymmetric for a 4-word scan: `bl`/`ret`, caller-saved register clobbers, and materializing a `u64` before branching in the consumer outweigh a ~4-instruction body. Losing here measures FFI boundary tax, not K codegen or proof cost.

**How K can beat Rust with the same guarantees**
1. **Cross-language ThinLTO:** Emit LLVM bitcode so `rustc` inlines the proved K leaf and fuses its result directly into the consumer's branch.
2. **Move the boundary upward:** Lift the enclosing consumer/branch into K so one proved boundary amortizes over real work.
3. **Proved Arm64/NEON specialization:** Use verified `ldp`/NEON vector reductions in `unsafe asm` to beat Rust's scalar or autovectorized emission under the same equivalence proof.
